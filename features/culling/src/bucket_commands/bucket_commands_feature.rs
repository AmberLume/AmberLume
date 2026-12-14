use crate::bucket_commands::bucket_commands_push_constants::BucketCommandsPushConstants;
use crate::bucket_commands::visible_submesh::VisibleSubmesh;
use crate::resource_manifest::shaders;
use anyhow::Result;
use bytemuck::{bytes_of, cast_slice};
use gpu_layout::{CullingView, DrawIndexedIndirectCommand, DrawSubmesh, Entity};
use logger::info;
use render::{view_projection, FrameSnapshot};
use render_graph::{Context, DrawList, Feature, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    Buffer, BufferAccess, ComputePass, ComputePipeline, ComputePipelineDescription, Image, Rhi,
    SpecializationConstant,
};
use rollback::rollback;
use utils::Original;

pub struct BucketCommandsFeature<R: Rhi> {
    count_instances: R::ComputePipeline,
    build_commands: R::ComputePipeline,
    write_draw_submeshes: R::ComputePipeline,

    compute_group_size: u32,
    command_count: u32,
    draws: u32,

    depth: VirtualImage,

    culling_view: VirtualSlice,
    entities: VirtualSlice,
    meshes: VirtualSlice,
    submeshes: VirtualSlice,
    submesh_bounds: VirtualSlice,
    materials: VirtualSlice,
    draw_list: DrawList,
    visible_submeshes: VirtualSlice,
    visible_count: VirtualSlice,
}

impl<R: Rhi> BucketCommandsFeature<R> {
    #[rollback]
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        compute_group_size: u32,
        command_count: u32,
        draws: u32,
        reader: &dyn ResourceReader,
        depth: VirtualImage,
        entities: VirtualSlice,
        meshes: VirtualSlice,
        submeshes: VirtualSlice,
        submesh_bounds: VirtualSlice,
        materials: VirtualSlice,
        draw_list: DrawList,
    ) -> Result<Self> {
        let code = reader.get_resource(shaders::BUCKET_COMMANDS.key)?;

        let count_instances = rollback!(
            R::ComputePipeline::create(
                device,
                ComputePipelineDescription {
                    label: "bucket commands: count instances".to_string(),
                    code,
                    fn_name: "count_instances".to_string(),
                    specialization_constants: vec![SpecializationConstant {
                        id: 0,
                        value: compute_group_size,
                    }],
                },
            )?,
            count_instances.destroy(),
        );

        let build_commands = rollback!(
            R::ComputePipeline::create(
                device,
                ComputePipelineDescription {
                    label: "bucket commands: build commands".to_string(),
                    code,
                    fn_name: "build_commands".to_string(),
                    specialization_constants: Vec::new(),
                },
            )?,
            build_commands.destroy(),
        );

        let write_draw_submeshes = rollback!(
            R::ComputePipeline::create(
                device,
                ComputePipelineDescription {
                    label: "bucket commands: write draw submeshes".to_string(),
                    code,
                    fn_name: "write_draw_submeshes".to_string(),
                    specialization_constants: vec![SpecializationConstant {
                        id: 0,
                        value: compute_group_size,
                    }],
                },
            )?,
            write_draw_submeshes.destroy(),
        );

        let culling_view = render_graph
            .buffer_slice_scope()
            .get_cpu_to_gpu_placeholder("culling view");
        let visible_submeshes = render_graph
            .buffer_slice_scope()
            .get_gpu_only_placeholder("visible submeshes");
        let visible_count = render_graph
            .buffer_slice_scope()
            .get_gpu_only_placeholder("visible count");

        info!("Bucket commands feature created");

        Ok(Self {
            count_instances,
            build_commands,
            write_draw_submeshes,

            compute_group_size,
            command_count,
            draws,

            depth,

            culling_view,
            entities,
            meshes,
            submeshes,
            submesh_bounds,
            materials,
            draw_list,
            visible_submeshes,
            visible_count,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for BucketCommandsFeature<R> {
    fn execute(&mut self, context: &mut Context<'_, R, FrameSnapshot>) -> Result<()> {
        let records = context
            .snapshot
            .snapshot
            .entities
            .iter()
            .map(|entity| Entity::create(entity.transform_matrix, entity.mesh_id))
            .collect::<Vec<_>>();
        let groups = (records.len() as u32).div_ceil(self.compute_group_size);
        let visible_groups = self.draws.div_ceil(self.compute_group_size);

        let depth = context.image_scope.get_physical(self.depth);

        let view = CullingView::create(view_projection(
            &context.snapshot.snapshot.camera,
            depth.size(),
        ));

        let culling_view = context.buffer_slice_scope.get_physical(self.culling_view);
        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let meshes = context.buffer_slice_scope.get_physical(self.meshes);
        let submeshes = context.buffer_slice_scope.get_physical(self.submeshes);
        let submesh_bounds = context.buffer_slice_scope.get_physical(self.submesh_bounds);
        let materials = context.buffer_slice_scope.get_physical(self.materials);
        let commands = context
            .buffer_slice_scope
            .get_physical(self.draw_list.commands);
        let visible_submeshes = context
            .buffer_slice_scope
            .get_physical(self.visible_submeshes);
        let visible_count = context.buffer_slice_scope.get_physical(self.visible_count);
        let draw_count = context
            .buffer_slice_scope
            .get_physical(self.draw_list.draw_count);
        let draw_submeshes = context
            .buffer_slice_scope
            .get_physical(self.draw_list.draw_submeshes);

        culling_view.write(bytes_of(&view));
        entities.write(cast_slice(&records));
        commands.reserve(self.command_count as u64 * size_of::<DrawIndexedIndirectCommand>() as u64);
        visible_submeshes.reserve(self.draws as u64 * size_of::<VisibleSubmesh>() as u64);
        visible_count.reserve(size_of::<u32>() as u64);
        draw_count.reserve(size_of::<u32>() as u64);
        draw_submeshes.reserve(self.draws as u64 * size_of::<DrawSubmesh>() as u64);

        commands.buffer().fill(
            context.command_buffer,
            commands.offset(),
            commands.size(),
            0,
        );
        visible_count.buffer().fill(
            context.command_buffer,
            visible_count.offset(),
            visible_count.size(),
            0,
        );
        draw_count.buffer().fill(
            context.command_buffer,
            draw_count.offset(),
            draw_count.size(),
            self.command_count,
        );

        let push_constants = BucketCommandsPushConstants {
            culling_view: culling_view.buffer().address() + culling_view.offset(),
            entities: entities.buffer().address() + entities.offset(),
            meshes: meshes.buffer().address() + meshes.offset(),
            submeshes: submeshes.buffer().address() + submeshes.offset(),
            submesh_bounds: submesh_bounds.buffer().address() + submesh_bounds.offset(),
            materials: materials.buffer().address() + materials.offset(),
            commands: commands.buffer().address() + commands.offset(),
            visible_submeshes: visible_submeshes.buffer().address() + visible_submeshes.offset(),
            visible_count: visible_count.buffer().address() + visible_count.offset(),
            draw_submeshes: draw_submeshes.buffer().address() + draw_submeshes.offset(),

            entity_count: records.len() as u32,
            command_count: self.command_count,
            draw_capacity: self.draws,

            _pad0: [0; 9],
        };

        let pass = R::ComputePass::begin(context.command_buffer);

        culling_view.buffer().access(
            context.command_buffer,
            culling_view.offset(),
            culling_view.size(),
            BufferAccess::ComputeRead,
        );
        entities.buffer().access(
            context.command_buffer,
            entities.offset(),
            entities.size(),
            BufferAccess::ComputeRead,
        );
        meshes.buffer().access(
            context.command_buffer,
            meshes.offset(),
            meshes.size(),
            BufferAccess::ComputeRead,
        );
        submeshes.buffer().access(
            context.command_buffer,
            submeshes.offset(),
            submeshes.size(),
            BufferAccess::ComputeRead,
        );
        submesh_bounds.buffer().access(
            context.command_buffer,
            submesh_bounds.offset(),
            submesh_bounds.size(),
            BufferAccess::ComputeRead,
        );
        materials.buffer().access(
            context.command_buffer,
            materials.offset(),
            materials.size(),
            BufferAccess::ComputeRead,
        );
        commands.buffer().access(
            context.command_buffer,
            commands.offset(),
            commands.size(),
            BufferAccess::ComputeWrite,
        );
        visible_submeshes.buffer().access(
            context.command_buffer,
            visible_submeshes.offset(),
            visible_submeshes.size(),
            BufferAccess::ComputeWrite,
        );
        visible_count.buffer().access(
            context.command_buffer,
            visible_count.offset(),
            visible_count.size(),
            BufferAccess::ComputeWrite,
        );

        pass.bind_pipeline(context.command_buffer, &self.count_instances);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, groups, 1, 1);

        commands.buffer().access(
            context.command_buffer,
            commands.offset(),
            commands.size(),
            BufferAccess::ComputeWrite,
        );

        pass.bind_pipeline(context.command_buffer, &self.build_commands);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, 1, 1, 1);

        commands.buffer().access(
            context.command_buffer,
            commands.offset(),
            commands.size(),
            BufferAccess::ComputeRead,
        );
        visible_submeshes.buffer().access(
            context.command_buffer,
            visible_submeshes.offset(),
            visible_submeshes.size(),
            BufferAccess::ComputeRead,
        );
        visible_count.buffer().access(
            context.command_buffer,
            visible_count.offset(),
            visible_count.size(),
            BufferAccess::ComputeRead,
        );
        draw_submeshes.buffer().access(
            context.command_buffer,
            draw_submeshes.offset(),
            draw_submeshes.size(),
            BufferAccess::ComputeWrite,
        );

        pass.bind_pipeline(context.command_buffer, &self.write_draw_submeshes);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, visible_groups, 1, 1);

        pass.end(context.command_buffer);

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        self.write_draw_submeshes.destroy();
        self.build_commands.destroy();
        self.count_instances.destroy();

        info!("Bucket commands feature destroyed");
    }
}
