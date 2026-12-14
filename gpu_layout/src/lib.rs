#[cfg(target_endian = "big")]
compile_error!("gpu_layout copies data as it lies in memory, so only little-endian targets are supported");

mod animation;
mod camera;
mod culling;
mod draw;
mod entity;
mod material;
mod mesh;
mod scene;
mod skeleton;
mod vertex;

pub use animation::animation::Animation;
pub use animation::animation_frame::AnimationFrame;
pub use camera::camera::Camera;
pub use culling::culling_view::CullingView;
pub use draw::draw_indexed_indirect_command::DrawIndexedIndirectCommand;
pub use draw::draw_submesh::DrawSubmesh;
pub use entity::entity::Entity;
pub use material::material::Material;
pub use mesh::mesh::Mesh;
pub use mesh::mesh_binding::MeshBinding;
pub use mesh::submesh::Submesh;
pub use mesh::submesh_bounds::SubmeshBounds;
pub use scene::scene::Scene;
pub use skeleton::skeleton::Skeleton;
pub use skeleton::skeleton_bone::SkeletonBone;
pub use vertex::mesh_vertex_skin::MeshVertexSkin;
pub use vertex::vertex_normal_tangent::VertexNormalTangent;
pub use vertex::vertex_position::VertexPosition;
pub use vertex::vertex_uv::VertexUv;
