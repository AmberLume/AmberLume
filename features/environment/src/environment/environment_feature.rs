use crate::data::environment_timestamps::EnvironmentTimestamps;
use std::f32::consts::TAU;
use anyhow::Result;
use logger::info;
use metric_store::MetricNode;
use render::FrameSnapshot;
use render_graph::{FeatureContext, Feature, Graph, VirtualImage, VirtualSlice};
use rhi::{ClearColor, ColorAttachment, LoadOp, Pass, Rhi, StoreOp, TimelineScope, TimestampStage};
use utils::Stopwatch;

pub struct EnvironmentFeature {
    target: VirtualImage,

    timestamps: VirtualSlice,
}

impl EnvironmentFeature {
    pub fn create<R: Rhi>(render_graph: &mut Graph<R, FrameSnapshot>, target: VirtualImage) -> Self {
        let timestamps = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("environment timestamps");

        info!("Environment feature created");

        Self {
            target,

            timestamps,
        }
    }

    fn clear<R: Rhi>(&self, context: &mut FeatureContext<'_, R, FrameSnapshot>) {
        let phase = context.snapshot.snapshot.time / 6.0 * TAU;

        let color = ClearColor {
            red: 0.5 + 0.5 * phase.sin(),
            green: 0.5 + 0.5 * (phase + TAU / 3.0).sin(),
            blue: 0.5 + 0.5 * (phase + TAU * 2.0 / 3.0).sin(),
            alpha: 1.0,
        };

        let image = context.image_scope.get_physical(self.target).image();

        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        let written_timestamps = context.readback_scope.get::<EnvironmentTimestamps>(self.timestamps);

        timestamps.reserve(size_of::<EnvironmentTimestamps>() as u64);

        context.readback_scope.bind(self.timestamps, timestamps);

        let attachment = ColorAttachment {
            image,
            mip: 0,
            load: LoadOp::Clear(color),
            store: StoreOp::Store,
        };

        context.timeline_scope.write::<EnvironmentTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("clear pass");
        let stopwatch = Stopwatch::start();

        let pass = R::Pass::create();

        pass.begin(context.command_buffer, &[attachment], None);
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

        context.timeline_scope.write::<EnvironmentTimestamps>(
            context.command_buffer,
            TimestampStage::Bottom,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.end,
        );
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for EnvironmentFeature {
    fn name(&self) -> &'static str {
        "environment feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        self.clear(context);

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        info!("Environment feature destroyed");
    }
}
