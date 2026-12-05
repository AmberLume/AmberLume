use crate::store::mesh::backend::submesh_config::SubmeshConfig;
use gpu_layout::MeshBinding;
use gpu_layout::MeshVertexSkin;
use gpu_layout::SubmeshBounds;
use gpu_layout::VertexNormalTangent;
use gpu_layout::VertexPosition;
use gpu_layout::VertexUv;
use resource_residency::ResRef;
use std::sync::Arc;

#[derive(Clone)]
pub enum MeshConfig {
    Data {
        submeshes: Vec<SubmeshConfig>,
        submesh_bounds: Vec<SubmeshBounds>,

        indices: Vec<u32>,
        positions: Vec<VertexPosition>,
        normal_tangents: Vec<VertexNormalTangent>,
        uvs: Vec<VertexUv>,
        vertex_skins: Vec<MeshVertexSkin>,
        bindings: Vec<MeshBinding>,

        skeleton: Option<Arc<ResRef>>,
    },
    Instance {
        original: Arc<ResRef>,

        vertex_slice_count: u32,
        bounds: Option<[f32; 6]>,
    },
}
