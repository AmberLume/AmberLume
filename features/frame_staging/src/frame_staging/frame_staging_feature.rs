use anyhow::Result;
use bytemuck::bytes_of;
use gpu_layout::{Camera, Scene};
use logger::info;
use render::{view_projection, FrameSnapshot};
use render_graph::{FeatureContext, Feature, VirtualImage, VirtualSlice};
use rhi::{Image, Rhi};

pub struct FrameStagingFeature {
    depth: VirtualImage,

    camera: VirtualSlice,
    scene: VirtualSlice,
}

impl FrameStagingFeature {
    pub fn create(depth: VirtualImage, camera: VirtualSlice, scene: VirtualSlice) -> Self {
        info!("Frame staging feature created");

        Self { depth, camera, scene }
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for FrameStagingFeature {
    fn name(&self) -> &'static str {
        "frame staging feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let snapshot = &context.snapshot.snapshot;

        let depth = context.image_scope.get_physical(self.depth);
        let camera = context.buffer_slice_scope.get_physical(self.camera);
        let scene = context.buffer_slice_scope.get_physical(self.scene);

        let camera_record = Camera::create(
            view_projection(&snapshot.camera, depth.image().size()),
            snapshot.camera.position,
            snapshot.camera.near,
            snapshot.camera.far,
        );
        let scene_record = Scene::create(
            snapshot.global_shadows_direction,
            snapshot.global_shadows_color,
            snapshot.global_shadows_intensity,
        );

        camera.write(bytes_of(&camera_record));
        scene.write(bytes_of(&scene_record));

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        info!("Frame staging feature destroyed");
    }
}
