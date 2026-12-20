use std::f32::consts::TAU;
use anyhow::Result;
use logger::info;
use metric_store::MetricNode;
use render::FrameSnapshot;
use render_graph::{FeatureContext, Feature, VirtualImage};
use rhi::{ClearColor, ColorAttachment, LoadOp, Pass, Rhi, StoreOp};
use utils::Stopwatch;

pub struct EnvironmentFeature {
    target: VirtualImage,
}

impl EnvironmentFeature {
    pub fn create(target: VirtualImage) -> Self {
        info!("Environment feature created");

        Self { target }
    }

    fn clear<R: Rhi>(&self, context: &mut FeatureContext<'_, R, FrameSnapshot>) {
        let phase = context.snapshot.snapshot.time / 6.0 * TAU;

        let color = ClearColor {
            red: 0.5 + 0.5 * phase.sin(),
            green: 0.5 + 0.5 * (phase + TAU / 3.0).sin(),
            blue: 0.5 + 0.5 * (phase + TAU * 2.0 / 3.0).sin(),
            alpha: 1.0,
        };

        let image = context.image_scope.get_physical(self.target);

        let attachment = ColorAttachment {
            image,
            mip: 0,
            load: LoadOp::Clear(color),
            store: StoreOp::Store,
        };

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
