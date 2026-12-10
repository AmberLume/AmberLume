use crate::bucket_commands::bucket_commands_push_constants::BucketCommandsPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use gpu_layout::{DrawIndexedIndirectCommand, DrawSubmesh, Entity};
use logger::info;
use render::FrameSnapshot;
use render_graph::{BufferSliceScope, Context, Feature, VirtualSlice};
use resources::ResourceReader;
use rhi::{Buffer, BufferAccess, ComputePass, ComputePipeline, ComputePipelineDescription, Rhi, SpecializationConstant};
use rollback::rollback;
use utils::Original;

pub struct BucketCommandsFeature<R: Rhi> {
    count_instances: R::ComputePipeline,
    build_commands: R::ComputePipeline,
    write_draw_submeshes: R::ComputePipeline,

    compute_group_size: u32,
    command_count: u32,
    draws: u32,

    entities: VirtualSlice,
    meshes: VirtualSlice,
    submeshes: VirtualSlice,
    commands: VirtualSlice,
    cursors: VirtualSlice,
    draw_count: VirtualSlice,
    draw_submeshes: VirtualSlice,
}

impl<R: Rhi> BucketCommandsFeature<R> {
    #[rollback]
    pub fn create(
        device: &Original<R::Device>,
        buffer_slice_scope: &mut BufferSliceScope<R>,
        compute_group_size: u32,
        command_count: u32,
        draws: u32,
        reader: &dyn ResourceReader,
        entities: VirtualSlice,
        meshes: VirtualSlice,
        submeshes: VirtualSlice,
        commands: VirtualSlice,
        draw_count: VirtualSlice,
        draw_submeshes: VirtualSlice,
    ) -> Result<Self> {
        let code = reader.get_resource(shaders::BUCKET_COMMANDS.key)?;
        let push_constants_size = size_of::<BucketCommandsPushConstants>() as u32;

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
                    push_constants_size,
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
                    push_constants_size,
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
                    push_constants_size,
                },
            )?,
            write_draw_submeshes.destroy(),
        );

        let cursors = buffer_slice_scope.get_gpu_only_placeholder("cursors");

        info!("Bucket commands feature created");

        Ok(Self {
            count_instances,
            build_commands,
            write_draw_submeshes,

            compute_group_size,
            command_count,
            draws,

            entities,
            meshes,
            submeshes,
            commands,
            cursors,
            draw_count,
            draw_submeshes,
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

        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let meshes = context.buffer_slice_scope.get_physical(self.meshes);
        let submeshes = context.buffer_slice_scope.get_physical(self.submeshes);
        let commands = context.buffer_slice_scope.get_physical(self.commands);
        let cursors = context.buffer_slice_scope.get_physical(self.cursors);
        let draw_count = context.buffer_slice_scope.get_physical(self.draw_count);
        let draw_submeshes = context.buffer_slice_scope.get_physical(self.draw_submeshes);

        entities.write(&records);
        commands.reserve(self.command_count as u64 * size_of::<DrawIndexedIndirectCommand>() as u64);
        cursors.reserve(self.command_count as u64 * size_of::<u32>() as u64);
        draw_count.reserve(size_of::<u32>() as u64);
        draw_submeshes.reserve(self.draws as u64 * size_of::<DrawSubmesh>() as u64);

        commands.buffer().fill(context.command_buffer, commands.offset(), commands.size(), 0);
        draw_count.buffer().fill(context.command_buffer, draw_count.offset(), draw_count.size(), self.command_count);

        let push_constants = BucketCommandsPushConstants {
            entities: entities.buffer().address() + entities.offset(),
            meshes: meshes.buffer().address() + meshes.offset(),
            submeshes: submeshes.buffer().address() + submeshes.offset(),
            commands: commands.buffer().address() + commands.offset(),
            cursors: cursors.buffer().address() + cursors.offset(),
            draw_submeshes: draw_submeshes.buffer().address() + draw_submeshes.offset(),

            entity_count: records.len() as u32,
            command_count: self.command_count,
            draw_capacity: self.draws,
            _pad0: 0,
        };

        let pass = R::ComputePass::begin(context.command_buffer);

        entities.buffer().access(context.command_buffer, entities.offset(), entities.size(), BufferAccess::ComputeRead);
        meshes.buffer().access(context.command_buffer, meshes.offset(), meshes.size(), BufferAccess::ComputeRead);
        commands.buffer().access(context.command_buffer, commands.offset(), commands.size(), BufferAccess::ComputeWrite);

        pass.bind_pipeline(context.command_buffer, &self.count_instances);
        pass.push_constants(context.command_buffer, &self.count_instances, &push_constants);
        pass.dispatch(context.command_buffer, groups, 1, 1);

        submeshes.buffer().access(context.command_buffer, submeshes.offset(), submeshes.size(), BufferAccess::ComputeRead);
        commands.buffer().access(context.command_buffer, commands.offset(), commands.size(), BufferAccess::ComputeWrite);
        cursors.buffer().access(context.command_buffer, cursors.offset(), cursors.size(), BufferAccess::ComputeWrite);

        pass.bind_pipeline(context.command_buffer, &self.build_commands);
        pass.push_constants(context.command_buffer, &self.build_commands, &push_constants);
        pass.dispatch(context.command_buffer, 1, 1, 1);

        commands.buffer().access(context.command_buffer, commands.offset(), commands.size(), BufferAccess::ComputeRead);
        cursors.buffer().access(context.command_buffer, cursors.offset(), cursors.size(), BufferAccess::ComputeWrite);
        draw_submeshes.buffer().access(context.command_buffer, draw_submeshes.offset(), draw_submeshes.size(), BufferAccess::ComputeWrite);

        pass.bind_pipeline(context.command_buffer, &self.write_draw_submeshes);
        pass.push_constants(context.command_buffer, &self.write_draw_submeshes, &push_constants);
        pass.dispatch(context.command_buffer, groups, 1, 1);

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
