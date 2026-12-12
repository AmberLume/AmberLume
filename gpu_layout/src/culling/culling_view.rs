use bytemuck::{Pod, Zeroable};
use math::{Mat4, Vec4};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct CullingView {
    pub frustum_planes: [Vec4; 6],
}

impl CullingView {
    pub fn create(view_projection: Mat4) -> Self {
        let planes = [
            view_projection.row(3) + view_projection.row(0),
            view_projection.row(3) - view_projection.row(0),
            view_projection.row(3) + view_projection.row(1),
            view_projection.row(3) - view_projection.row(1),
            view_projection.row(2),
            view_projection.row(3) - view_projection.row(2),
        ];

        Self {
            frustum_planes: planes.map(|plane| plane / plane.truncate().length()),
        }
    }
}
