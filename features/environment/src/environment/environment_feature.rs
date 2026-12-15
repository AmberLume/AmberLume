use std::f32::consts::TAU;
use anyhow::Result;
use logger::info;
use render::FrameSnapshot;
use render_graph::{Context, Feature, VirtualImage};
use rhi::{ClearColor, ColorAttachment, LoadOp, Pass, Rhi, StoreOp};

pub struct EnvironmentFeature {
    target: VirtualImage,
}

impl EnvironmentFeature {
    pub fn create(target: VirtualImage) -> Self {
        info!("Environment feature created");

        Self { target }
    }

    fn clear<R: Rhi>(&self, context: &mut Context<'_, R, FrameSnapshot>) {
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

        let pass = R::Pass::create();

        pass.begin(context.command_buffer, &[attachment], None);
        pass.end(context.command_buffer);
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for EnvironmentFeature {
    fn execute(&mut self, context: &mut Context<'_, R, FrameSnapshot>) -> Result<()> {
        self.clear(context);

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        info!("Environment feature destroyed");
    }
}
