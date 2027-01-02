use crate::data::culling_metrics::CullingMetrics;
use crate::data::culling_timestamps::CullingTimestamps;
use crate::push_constants::EntityCommandsPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use gpu_layout::{DrawIndexedIndirectCommand, DrawSubmesh};
use logger::info;
use metric_store::MetricNode;
use render::FrameSnapshot;
use render_graph::{FeatureContext, DrawList, Feature, Graph, VirtualSlice};
use resources::ResourceReader;
use rhi::{Buffer, ComputePass, ComputePipeline, ComputePipelineDescription, Rhi, SpecializationConstant, TimelineScope, TimestampStage};
use utils::{Original, Stopwatch};

pub struct EntityCommandsFeature<R: Rhi> {
    pipeline: R::ComputePipeline,

    name: &'static str,

    compute_group_size: u32,
    draws: u32,
    view_index: u32,

    views: VirtualSlice,
    entities: VirtualSlice,
    meshes: VirtualSlice,
    submeshes: VirtualSlice,
    submesh_bounds: VirtualSlice,
    materials: VirtualSlice,
    draw_list: DrawList,
    metrics: VirtualSlice,
    timestamps: VirtualSlice,
}

impl<R: Rhi> EntityCommandsFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        name: &'static str,
        compute_group_size: u32,
        draws: u32,
        view_index: u32,
        reader: &dyn ResourceReader,
        views: VirtualSlice,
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

        let metrics = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("culling metrics");
        let timestamps = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("culling timestamps");

        info!("Entity commands feature created");

        Ok(Self {
            pipeline,

            name,

            compute_group_size,
            draws,
            view_index,

            views,
            entities,
            meshes,
            submeshes,
            submesh_bounds,
            materials,
            draw_list,
            metrics,
            timestamps,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for EntityCommandsFeature<R> {
    fn name(&self) -> &'static str {
        self.name
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let entity_count = context.snapshot.snapshot.entities.len() as u32;

        let views = context.buffer_slice_scope.get_physical(self.views);
        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let meshes = context.buffer_slice_scope.get_physical(self.meshes);
        let submeshes = context.buffer_slice_scope.get_physical(self.submeshes);
        let submesh_bounds = context.buffer_slice_scope.get_physical(self.submesh_bounds);
        let materials = context.buffer_slice_scope.get_physical(self.materials);
        let commands = context.buffer_slice_scope.get_physical(self.draw_list.commands);
        let draw_count = context.buffer_slice_scope.get_physical(self.draw_list.draw_count);
        let draw_submeshes = context.buffer_slice_scope.get_physical(self.draw_list.draw_submeshes);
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

        commands.reserve(self.draws as u64 * size_of::<DrawIndexedIndirectCommand>() as u64);
        draw_count.reserve(size_of::<u32>() as u64);
        draw_submeshes.reserve(self.draws as u64 * size_of::<DrawSubmesh>() as u64);
        metrics.reserve(size_of::<CullingMetrics>() as u64);
        timestamps.reserve(size_of::<CullingTimestamps>() as u64);

        context.readback_scope.bind(self.metrics, metrics);
        context.readback_scope.bind(self.timestamps, timestamps);

        commands.buffer().fill(context.command_buffer, commands.offset(), commands.size(), 0);

        draw_count.buffer().fill(context.command_buffer, draw_count.offset(), draw_count.size(), 0);

        let push_constants = EntityCommandsPushConstants {
            views,
            entities,
            meshes,
            submeshes,
            submesh_bounds,
            materials,
            commands,
            draw_count,
            draw_submeshes,
            metrics,

            view_index: self.view_index,
            entity_count,
            draw_capacity: self.draws,
        };

        context.timeline_scope.write::<CullingTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("entity commands pass");
        let stopwatch = Stopwatch::start();

        let pass = R::ComputePass::create();

        pass.begin(context.command_buffer);

        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, entity_count.div_ceil(self.compute_group_size), 1, 1);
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
        self.pipeline.destroy();

        info!("Entity commands feature destroyed");
    }
}
