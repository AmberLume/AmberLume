use crate::entity_commands::entity_commands_push_constants::EntityCommandsPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use bytemuck::{bytes_of, cast_slice};
use gpu_layout::{CullingView, DrawIndexedIndirectCommand, DrawSubmesh, Entity};
use logger::info;
use render::{FrameSnapshot, view_projection};
use render_graph::{Context, DrawList, Feature, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{Buffer, BufferAccess, ComputePass, ComputePipeline, ComputePipelineDescription, Image, Rhi, SpecializationConstant};
use utils::Original;

pub struct EntityCommandsFeature<R: Rhi> {
    pipeline: R::ComputePipeline,

    compute_group_size: u32,
    draws: u32,

    depth: VirtualImage,

    culling_view: VirtualSlice,
    entities: VirtualSlice,
    meshes: VirtualSlice,
    submeshes: VirtualSlice,
    submesh_bounds: VirtualSlice,
    materials: VirtualSlice,
    draw_list: DrawList,
}

impl<R: Rhi> EntityCommandsFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        compute_group_size: u32,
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
        let description = ComputePipelineDescription {
            label: "entity commands".to_string(),
            code: reader.get_resource(shaders::ENTITY_COMMANDS.key)?,
            fn_name: "main".to_string(),
            specialization_constants: vec![SpecializationConstant {
                id: 0,
                value: compute_group_size,
            }],
        };

        let pipeline = R::ComputePipeline::create(device, description)?;

        let culling_view = render_graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("culling view");

        info!("Entity commands feature created");

        Ok(Self {
            pipeline,

            compute_group_size,
            draws,

            depth,

            culling_view,
            entities,
            meshes,
            submeshes,
            submesh_bounds,
            materials,
            draw_list,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for EntityCommandsFeature<R> {
    fn execute(&mut self, context: &mut Context<'_, R, FrameSnapshot>) -> Result<()> {
        let records = context
            .snapshot
            .snapshot
            .entities
            .iter()
            .map(|entity| Entity::create(entity.transform_matrix, entity.mesh_id))
            .collect::<Vec<_>>();

        let depth = context.image_scope.get_physical(self.depth);

        let view = CullingView::create(view_projection(&context.snapshot.snapshot.camera, depth.size()));

        let culling_view = context.buffer_slice_scope.get_physical(self.culling_view);
        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let meshes = context.buffer_slice_scope.get_physical(self.meshes);
        let submeshes = context.buffer_slice_scope.get_physical(self.submeshes);
        let submesh_bounds = context.buffer_slice_scope.get_physical(self.submesh_bounds);
        let materials = context.buffer_slice_scope.get_physical(self.materials);
        let commands = context.buffer_slice_scope.get_physical(self.draw_list.commands);
        let draw_count = context.buffer_slice_scope.get_physical(self.draw_list.draw_count);
        let draw_submeshes = context.buffer_slice_scope.get_physical(self.draw_list.draw_submeshes);

        culling_view.write(bytes_of(&view));
        entities.write(cast_slice(&records));
        commands.reserve(self.draws as u64 * size_of::<DrawIndexedIndirectCommand>() as u64);
        draw_count.reserve(size_of::<u32>() as u64);
        draw_submeshes.reserve(self.draws as u64 * size_of::<DrawSubmesh>() as u64);

        commands.buffer().fill(context.command_buffer, commands.offset(), commands.size(), 0);

        draw_count.buffer().fill(context.command_buffer, draw_count.offset(), draw_count.size(), 0);

        culling_view.buffer().access(context.command_buffer, culling_view.offset(), culling_view.size(), BufferAccess::ComputeRead);
        entities.buffer().access(context.command_buffer, entities.offset(), entities.size(), BufferAccess::ComputeRead);
        meshes.buffer().access(context.command_buffer, meshes.offset(), meshes.size(), BufferAccess::ComputeRead);
        submeshes.buffer().access(context.command_buffer, submeshes.offset(), submeshes.size(), BufferAccess::ComputeRead);
        submesh_bounds.buffer().access(context.command_buffer, submesh_bounds.offset(), submesh_bounds.size(), BufferAccess::ComputeRead);
        materials.buffer().access(context.command_buffer, materials.offset(), materials.size(), BufferAccess::ComputeRead);
        commands.buffer().access(context.command_buffer, commands.offset(), commands.size(), BufferAccess::ComputeWrite);
        draw_count.buffer().access(context.command_buffer, draw_count.offset(), draw_count.size(), BufferAccess::ComputeWrite);
        draw_submeshes.buffer().access(context.command_buffer, draw_submeshes.offset(), draw_submeshes.size(), BufferAccess::ComputeWrite);

        let push_constants = EntityCommandsPushConstants {
            culling_view: culling_view.buffer().address() + culling_view.offset(),
            entities: entities.buffer().address() + entities.offset(),
            meshes: meshes.buffer().address() + meshes.offset(),
            submeshes: submeshes.buffer().address() + submeshes.offset(),
            submesh_bounds: submesh_bounds.buffer().address() + submesh_bounds.offset(),
            materials: materials.buffer().address() + materials.offset(),
            commands: commands.buffer().address() + commands.offset(),
            draw_count: draw_count.buffer().address() + draw_count.offset(),
            draw_submeshes: draw_submeshes.buffer().address() + draw_submeshes.offset(),

            entity_count: records.len() as u32,
            draw_capacity: self.draws,

            _pad0: [0; 12],
        };

        let pass = R::ComputePass::begin(context.command_buffer);

        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, (records.len() as u32).div_ceil(self.compute_group_size), 1, 1);
        pass.end(context.command_buffer);

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        self.pipeline.destroy();

        info!("Entity commands feature destroyed");
    }
}
