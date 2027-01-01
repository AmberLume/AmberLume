use crate::data::cascade_compute_timestamps::CascadeComputeTimestamps;
use crate::data::cascade_statistics::CascadeStatistics;
use crate::data::shadow_cascade::ShadowCascade;
use crate::push_constants::CascadeComputePushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use gpu_layout::CullingView;
use logger::info;
use metric_store::MetricNode;
use render::{FrameSnapshot, ShadowSettings};
use render_graph::{Feature, FeatureContext, Graph, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    ComputePass, ComputePipeline, ComputePipelineDescription, Rhi, SpecializationConstant, TimelineScope,
    TimestampStage,
};
use utils::{Original, Stopwatch};

pub struct CascadeComputeFeature<R: Rhi> {
    pipeline: R::ComputePipeline,

    settings: ShadowSettings,

    scene: VirtualSlice,
    camera: VirtualSlice,
    depth_reduce_result: VirtualSlice,
    culling_views: VirtualSlice,
    cascades: VirtualSlice,
    statistics: VirtualSlice,
    timestamps: VirtualSlice,
}

impl<R: Rhi> CascadeComputeFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        settings: &ShadowSettings,
        reader: &dyn ResourceReader,
        scene: VirtualSlice,
        camera: VirtualSlice,
        depth_reduce_result: VirtualSlice,
        culling_views: VirtualSlice,
        cascades: VirtualSlice,
    ) -> Result<Self> {
        let description = ComputePipelineDescription {
            label: "cascade compute".to_string(),
            code: reader.get_resource(shaders::CASCADE_COMPUTE.key)?,
            fn_name: "main".to_string(),
            specialization_constants: vec![SpecializationConstant {
                id: 0,
                value: settings.cascade_count,
            }],
        };

        let pipeline = R::ComputePipeline::create(device, description)?;

        let statistics = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("cascade statistics");
        let timestamps = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("cascade compute timestamps");

        info!("Cascade compute feature created");

        Ok(Self {
            pipeline,

            settings: *settings,

            scene,
            camera,
            depth_reduce_result,
            culling_views,
            cascades,
            statistics,
            timestamps,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for CascadeComputeFeature<R> {
    fn name(&self) -> &'static str {
        "cascade compute feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let scene = context.buffer_slice_scope.get_physical(self.scene);
        let camera = context.buffer_slice_scope.get_physical(self.camera);
        let depth_reduce_result = context.buffer_slice_scope.get_physical(self.depth_reduce_result);
        let culling_views = context.buffer_slice_scope.get_physical(self.culling_views);
        let cascades = context.buffer_slice_scope.get_physical(self.cascades);
        let statistics = context.buffer_slice_scope.get_physical(self.statistics);
        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        if let Some(written_statistics) = context.readback_scope.get_array::<CascadeStatistics>(self.statistics) {
            if let Some(cascade) = written_statistics.first() {
                context.metric_scope.push(MetricNode::Number {
                    name: "z max".into(),
                    value: cascade.z_max,
                });
            }

            for (index, cascade) in written_statistics.iter().enumerate() {
                let mut cascade_scope = context.metric_scope.open_scope(format!("cascade {}", index));

                cascade_scope.push(MetricNode::Number {
                    name: "range start".into(),
                    value: cascade.range_start,
                });
                cascade_scope.push(MetricNode::Number {
                    name: "range end".into(),
                    value: cascade.range_end,
                });
                cascade_scope.push(MetricNode::Number {
                    name: "radius".into(),
                    value: cascade.world_radius,
                });
            }
        }

        let written_timestamps = context.readback_scope.get::<CascadeComputeTimestamps>(self.timestamps);

        let cascade_count = self.settings.cascade_count as u64;

        culling_views.reserve(cascade_count * size_of::<CullingView>() as u64);
        cascades.reserve(cascade_count * size_of::<ShadowCascade>() as u64);
        statistics.reserve(cascade_count * size_of::<CascadeStatistics>() as u64);
        timestamps.reserve(size_of::<CascadeComputeTimestamps>() as u64);

        context.readback_scope.bind(self.statistics, statistics);
        context.readback_scope.bind(self.timestamps, timestamps);

        let push_constants = CascadeComputePushConstants {
            scene,
            camera,
            depth_reduce_result,
            culling_views,
            cascades,
            statistics,

            cascade_count: self.settings.cascade_count,
            shadow_resolution: self.settings.resolution,

            shadow_max_distance: self.settings.max_distance,
            split_lambda: self.settings.split_lambda,
            shadow_caster_extension: self.settings.shadow_caster_extension,
        };

        context.timeline_scope.write::<CascadeComputeTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("cascade compute pass");
        let stopwatch = Stopwatch::start();

        let pass = R::ComputePass::create();

        pass.begin(context.command_buffer);

        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(context.command_buffer, 1, 1, 1);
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

        context.timeline_scope.write::<CascadeComputeTimestamps>(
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

        info!("Cascade compute feature destroyed");
    }
}
