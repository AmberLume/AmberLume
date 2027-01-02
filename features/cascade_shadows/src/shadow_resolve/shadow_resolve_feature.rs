use crate::data::shadow_resolve_timestamps::ShadowResolveTimestamps;
use crate::push_constants::ShadowResolvePushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use logger::info;
use metric_store::MetricNode;
use render::{FrameSnapshot, ShadowSettings};
use render_graph::{Feature, FeatureContext, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    ComputePass, ComputePipeline, ComputePipelineDescription, ImageAccess, Rhi, SamplerIndex, TimelineScope,
    TimestampStage,
};
use utils::{Original, Stopwatch};

const GROUP_SIZE: u32 = 16;

pub struct ShadowResolveFeature<R: Rhi> {
    pipeline: R::ComputePipeline,

    settings: ShadowSettings,

    depth: VirtualImage,
    normal: VirtualImage,
    shadow_maps: VirtualImage,
    shadow: VirtualImage,
    sampler: SamplerIndex,

    scene: VirtualSlice,
    camera: VirtualSlice,
    cascades: VirtualSlice,
    timestamps: VirtualSlice,
}

impl<R: Rhi> ShadowResolveFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        settings: &ShadowSettings,
        reader: &dyn ResourceReader,
        depth: VirtualImage,
        normal: VirtualImage,
        shadow_maps: VirtualImage,
        shadow: VirtualImage,
        sampler: SamplerIndex,
        scene: VirtualSlice,
        camera: VirtualSlice,
        cascades: VirtualSlice,
    ) -> Result<Self> {
        let description = ComputePipelineDescription {
            label: "shadow resolve".to_string(),
            code: reader.get_resource(shaders::SHADOW_RESOLVE.key)?,
            fn_name: "main".to_string(),
            specialization_constants: Vec::new(),
        };

        let pipeline = R::ComputePipeline::create(device, description)?;

        let timestamps = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("shadow resolve timestamps");

        info!("Shadow resolve feature created");

        Ok(Self {
            pipeline,

            settings: *settings,

            depth,
            normal,
            shadow_maps,
            shadow,
            sampler,

            scene,
            camera,
            cascades,
            timestamps,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for ShadowResolveFeature<R> {
    fn name(&self) -> &'static str {
        "shadow resolve feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let depth = context.image_scope.get_physical(self.depth);
        let normal = context.image_scope.get_physical(self.normal);
        let shadow_maps = context.image_scope.get_physical(self.shadow_maps);
        let shadow = context.image_scope.get_physical(self.shadow);
        let size = shadow.size();

        let scene = context.buffer_slice_scope.get_physical(self.scene);
        let camera = context.buffer_slice_scope.get_physical(self.camera);
        let cascades = context.buffer_slice_scope.get_physical(self.cascades);
        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        let written_timestamps = context.readback_scope.get::<ShadowResolveTimestamps>(self.timestamps);

        timestamps.reserve(size_of::<ShadowResolveTimestamps>() as u64);

        context.readback_scope.bind(self.timestamps, timestamps);

        depth.access(context.command_buffer, ImageAccess::ComputeRead);
        normal.access(context.command_buffer, ImageAccess::ComputeRead);
        shadow_maps.access(context.command_buffer, ImageAccess::ComputeRead);
        shadow.access(context.command_buffer, ImageAccess::ComputeWrite);

        let push_constants = ShadowResolvePushConstants {
            scene,
            camera,
            cascades,

            depth: depth.sampled().index,
            normal: normal.sampled().index,
            shadow_maps: shadow_maps.sampled().index,
            shadow: shadow.storage(0, 0).index,
            sampler: self.sampler.index,

            cascade_count: self.settings.cascade_count,
            shadow_pcf_sample_count: self.settings.pcf_sample_count,
            frame_index: context.snapshot.frame_number as u32,

            shadow_bias: self.settings.bias,
            shadow_normal_bias: self.settings.normal_bias,
            shadow_pcf_world_radius: self.settings.pcf_world_radius,
            shadow_cascade_blend_range: self.settings.cascade_blend_range,
        };

        context.timeline_scope.write::<ShadowResolveTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("shadow resolve pass");
        let stopwatch = Stopwatch::start();

        let pass = R::ComputePass::create();

        pass.begin(context.command_buffer);

        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.push_constants(context.command_buffer, &push_constants);
        pass.dispatch(
            context.command_buffer,
            size.width.div_ceil(GROUP_SIZE),
            size.height.div_ceil(GROUP_SIZE),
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

        context.timeline_scope.write::<ShadowResolveTimestamps>(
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

        info!("Shadow resolve feature destroyed");
    }
}
