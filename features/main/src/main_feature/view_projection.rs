use math::{Extent2D, Mat4, Vec3, Vec4};
use render_snapshot::CameraView;

pub(crate) fn view_projection(camera: &CameraView, size: Extent2D) -> Mat4 {
    let aspect_ratio = size.width as f32 / size.height as f32;

    let view = Mat4::look_at_rh(camera.position, camera.position + camera.forward(), Vec3::Y);
    let projection = Mat4::perspective_rh(camera.fov.to_radians(), aspect_ratio, camera.far, camera.near);
    let flip = Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, -1.0, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 1.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    );

    flip * projection * view
}
