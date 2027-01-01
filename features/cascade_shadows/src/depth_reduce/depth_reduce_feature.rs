use crate::data::depth_reduce_result::DepthReduceResult;
use crate::data::depth_reduce_timestamps::DepthReduceTimestamps;
use crate::push_constants::DepthReducePushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use logger::info;
use metric_store::MetricNode;
use render::{FrameSnapshot, ShadowSettings};
use render_graph::{Feature, FeatureContext, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    Buffer, ComputePass, ComputePipeline, ComputePipelineDescription, Image, ImageAccess, Rhi, TimelineScope,
    TimestampStage,
};
use utils::{Original, Stopwatch};

const GROUP_SIZE: u32 = 16;

pub struct DepthReduceFeature<R: Rhi> {
    pipeline: R::ComputePipeline,

    settings: ShadowSettings,

    depth: VirtualImage,

    result: VirtualSlice,
    timestamps: VirtualSlice,
}

impl<R: Rhi> DepthReduceFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        settings: &ShadowSettings,
        reader: &dyn ResourceReader,
        depth: VirtualImage,
        result: VirtualSlice,
    ) -> Result<Self> {
        let description = ComputePipelineDescription {
            label: "depth reduce".to_string(),
            code: reader.get_resource(shaders::DEPTH_REDUCE.key)?,
            fn_name: "main".to_string(),
            specialization_constants: Vec::new(),
        };

        let pipeline = R::ComputePipeline::create(device, description)?;

        let timestamps = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("depth reduce timestamps");

        info!("Depth reduce feature created");

        Ok(Self {
            pipeline,

            settings: *settings,

            depth,

            result,
            timestamps,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for DepthReduceFeature<R> {
    fn name(&self) -> &'static str {
        "depth reduce feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let depth = context.image_scope.get_physical(self.depth);
        let size = depth.image().size();

        let result = context.buffer_slice_scope.get_physical(self.result);
        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        let written_timestamps = context.readback_scope.get::<DepthReduceTimestamps>(self.timestamps);

        let stride = self.settings.z_far_sample_stride;

        result.reserve(size_of::<DepthReduceResult>() as u64);
        timestamps.reserve(size_of::<DepthReduceTimestamps>() as u64);

        context.readback_scope.bind(self.timestamps, timestamps);

        result.buffer().fill(context.command_buffer, result.offset(), result.size(), 1.0f32.to_bits());

        depth.image().access(context.command_buffer, ImageAccess::ComputeRead);

        let push_constants = DepthReducePushConstants {
            result,

            depth: depth.sampled().index,
            depth_width: size.width,
            depth_height: size.height,
            stride,
        };

        context.timeline_scope.write::<DepthReduceTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("depth reduce pass");
        let stopwatch = Stopwatch::start();

        let pass = R::ComputePass::create();

        pass.begin(context.command_buffer);

        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(
            context.command_buffer,
            size.width.div_ceil(stride).div_ceil(GROUP_SIZE),
            size.height.div_ceil(stride).div_ceil(GROUP_SIZE),
            1,
        );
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

        context.timeline_scope.write::<DepthReduceTimestamps>(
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

        info!("Depth reduce feature destroyed");
    }
}
