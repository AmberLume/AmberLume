use anyhow::Result;
use bytemuck::bytes_of;
use gpu_layout::Camera;
use logger::info;
use render::{view_projection, FrameSnapshot};
use render_graph::{Context, Feature, VirtualImage, VirtualSlice};
use rhi::{Image, Rhi};

pub struct FrameStagingFeature {
    depth: VirtualImage,

    camera: VirtualSlice,
}

impl FrameStagingFeature {
    pub fn create(depth: VirtualImage, camera: VirtualSlice) -> Self {
        info!("Frame staging feature created");

        Self { depth, camera }
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for FrameStagingFeature {
    fn execute(&mut self, context: &mut Context<'_, R, FrameSnapshot>) -> Result<()> {
        let depth = context.image_scope.get_physical(self.depth);
        let camera = context.buffer_slice_scope.get_physical(self.camera);

        let record = Camera {
            view_projection: view_projection(&context.snapshot.snapshot.camera, depth.size()),
        };

        camera.write(bytes_of(&record));

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        info!("Frame staging feature destroyed");
    }
}
