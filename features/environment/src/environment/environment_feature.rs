use std::f32::consts::TAU;
use anyhow::Result;
use logger::info;
use render_graph::{Context, Feature, VirtualImage};
use rhi::{ClearColor, LoadOp, Pass, Rhi, StoreOp};

pub struct EnvironmentFeature {
    target: VirtualImage,
}

impl EnvironmentFeature {
    pub fn create(target: VirtualImage) -> Self {
        info!("Environment feature created");

        Self { target }
    }

    fn clear<R: Rhi>(&self, context: &mut Context<'_, R>) {
        let phase = context.snapshot.snapshot.time / 6.0 * TAU;

        let color = ClearColor {
            red: 0.5 + 0.5 * phase.sin(),
            green: 0.5 + 0.5 * (phase + TAU / 3.0).sin(),
            blue: 0.5 + 0.5 * (phase + TAU * 2.0 / 3.0).sin(),
            alpha: 1.0,
        };

        let image = context.image.get_physical_image(self.target);

        let pass = R::Pass::begin(
            context.command_buffer,
            image,
            LoadOp::Clear(color),
            StoreOp::Store,
        );

        pass.end(context.command_buffer);
    }
}

impl<R: Rhi> Feature<R> for EnvironmentFeature {
    fn execute(&mut self, context: &mut Context<'_, R>) -> Result<()> {
        self.clear(context);

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        info!("Environment feature destroyed");
    }
}
