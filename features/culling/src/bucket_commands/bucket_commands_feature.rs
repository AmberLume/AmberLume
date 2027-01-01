use crate::bucket_commands::visible_submesh::VisibleSubmesh;
use crate::data::culling_metrics::CullingMetrics;
use crate::data::culling_timestamps::CullingTimestamps;
use crate::push_constants::BucketCommandsPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use bytemuck::{bytes_of, cast_slice};
use gpu_layout::{CullingView, DrawIndexedIndirectCommand, DrawSubmesh, Entity};
use logger::info;
use metric_store::MetricNode;
use render::{view_projection, FrameSnapshot};
use render_graph::{FeatureContext, DrawList, Feature, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    Buffer, ComputePass, ComputePipeline, ComputePipelineDescription, Image, Rhi,
    SpecializationConstant, TimelineScope, TimestampStage,
};
use rollback::rollback;
use utils::{Original, Stopwatch};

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
    metrics: VirtualSlice,
    timestamps: VirtualSlice,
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
        let metrics = render_graph
            .buffer_slice_scope()
            .get_gpu_to_cpu_placeholder("culling metrics");
        let timestamps = render_graph
            .buffer_slice_scope()
            .get_gpu_to_cpu_placeholder("culling timestamps");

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
            metrics,
            timestamps,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for BucketCommandsFeature<R> {
    fn name(&self) -> &'static str {
        "bucket commands feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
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
            depth.image().size(),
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
        let metrics = context.buffer_slice_scope.get_physical(self.metrics);
        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        if let Some(written_metrics) = context.readback_scope.get::<CullingMetrics>(self.metrics) {
            context.metric_scope.push(MetricNode::Count {
                name: "rendered".into(),
                value: written_metrics.rendered,
            });
            context.metric_scope.push(MetricNode::Count {
                name: "culled".into(),
                value: written_metrics.culled,
            });
        }

        let written_timestamps = context.readback_scope.get::<CullingTimestamps>(self.timestamps);

        culling_view.write(bytes_of(&view));
        entities.write(cast_slice(&records));
        commands.reserve(self.command_count as u64 * size_of::<DrawIndexedIndirectCommand>() as u64);
        visible_submeshes.reserve(self.draws as u64 * size_of::<VisibleSubmesh>() as u64);
        visible_count.reserve(size_of::<u32>() as u64);
        draw_count.reserve(size_of::<u32>() as u64);
        draw_submeshes.reserve(self.draws as u64 * size_of::<DrawSubmesh>() as u64);
        metrics.reserve(size_of::<CullingMetrics>() as u64);
        timestamps.reserve(size_of::<CullingTimestamps>() as u64);

        context.readback_scope.bind(self.metrics, metrics);
        context.readback_scope.bind(self.timestamps, timestamps);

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
            culling_view,
            entities,
            meshes,
            submeshes,
            submesh_bounds,
            materials,
            commands,
            visible_submeshes,
            visible_count,
            draw_submeshes,
            metrics,

            entity_count: records.len() as u32,
            command_count: self.command_count,
            draw_capacity: self.draws,
        };

        context.timeline_scope.write::<CullingTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("bucket commands pass");
        let stopwatch = Stopwatch::start();

        let pass = R::ComputePass::create();

        pass.begin(context.command_buffer);

        pass.bind_pipeline(context.command_buffer, &self.count_instances);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, groups, 1, 1);

        pass.bind_pipeline(context.command_buffer, &self.build_commands);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, 1, 1, 1);

        pass.bind_pipeline(context.command_buffer, &self.write_draw_submeshes);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, visible_groups, 1, 1);

        pass.end(context.command_buffer);

        let execute = stopwatch.stop();

        pass_scope.push(MetricNode::Measurement {
            name: "execute".into(),
            range: execute,
        });

        if let Some(written_timestamps) = written_timestamps {
            let start = context.timeline_scope.milliseconds(written_timestamps.start.value);
            let end = context.timeline_scope.milliseconds(written_timestamps.end.value);

            pass_scope.push(MetricNode::Timestamp {
                name: "gpu execute".into(),
                value: end - start,
            });
        }

        context.timeline_scope.write::<CullingTimestamps>(
            context.command_buffer,
            TimestampStage::Bottom,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.end,
        );

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        self.write_draw_submeshes.destroy();
        self.build_commands.destroy();
        self.count_instances.destroy();

        info!("Bucket commands feature destroyed");
    }
}
