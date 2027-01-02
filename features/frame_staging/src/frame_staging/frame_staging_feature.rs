use anyhow::Result;
use bytemuck::{bytes_of, cast_slice};
use gpu_layout::{Camera, CullingView, Entity, Scene};
use logger::info;
use render::{view_projection, FrameSnapshot};
use render_graph::{FeatureContext, Feature, VirtualImage, VirtualSlice};
use rhi::Rhi;

pub struct FrameStagingFeature {
    depth: VirtualImage,

    camera: VirtualSlice,
    scene: VirtualSlice,
    entities: VirtualSlice,
    culling_view: VirtualSlice,
}

impl FrameStagingFeature {
    pub fn create(
        depth: VirtualImage,
        camera: VirtualSlice,
        scene: VirtualSlice,
        entities: VirtualSlice,
        culling_view: VirtualSlice,
    ) -> Self {
        info!("Frame staging feature created");

        Self {
            depth,

            camera,
            scene,
            entities,
            culling_view,
        }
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
        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let culling_view = context.buffer_slice_scope.get_physical(self.culling_view);

        let camera_view_projection = view_projection(&snapshot.camera, depth.size());

        let camera_record = Camera::create(
            camera_view_projection,
            snapshot.camera.position,
            snapshot.camera.near,
            snapshot.camera.far,
        );
        let scene_record = Scene::create(
            snapshot.global_shadows_direction,
            snapshot.global_shadows_color,
            snapshot.global_shadows_intensity,
            snapshot.time,
        );
        let entity_records = snapshot
            .entities
            .iter()
            .map(|entity| Entity::create(entity.transform_matrix, entity.mesh_id))
            .collect::<Vec<_>>();
        let culling_view_record = CullingView::create(camera_view_projection);

        camera.write(bytes_of(&camera_record));
        scene.write(bytes_of(&scene_record));
        entities.write(cast_slice(&entity_records));
        culling_view.write(bytes_of(&culling_view_record));

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        info!("Frame staging feature destroyed");
    }
}
