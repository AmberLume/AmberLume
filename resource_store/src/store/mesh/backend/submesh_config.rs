use math::{Vec2, Vec3, Vec4};
use gpu_layout::MeshVertexSkin;
use gpu_layout::VertexNormalTangent;
use gpu_layout::VertexPosition;
use gpu_layout::VertexUv;
use resource_data::submesh_data::ArchivedSubmeshData;
use resource_residency::ResRef;
use std::sync::Arc;

#[derive(Clone)]
pub struct SubmeshConfig {
    pub indices: Vec<u32>,

    pub positions: Vec<VertexPosition>,
    pub normal_tangents: Vec<VertexNormalTangent>,
    pub uvs: Vec<VertexUv>,
    pub skins: Vec<MeshVertexSkin>,

    pub material: Arc<ResRef>,
    pub bounds: [f32; 6],
}

impl SubmeshConfig {
    pub(crate) fn from_archived(
        submesh_data: &ArchivedSubmeshData,
        skinned: bool,
        material: Arc<ResRef>,
    ) -> Self {
        let vertex_count = submesh_data.positions.len();

        let indices = submesh_data.indices.iter()
            .map(|v| v.to_native())
            .collect::<Vec<_>>();
        let positions = (0..vertex_count).map(|index| {
            VertexPosition::new(Vec3::from_array(submesh_data.positions[index].map(|v| v.into())))
        }).collect::<Vec<_>>();
        let normal_tangents = (0..vertex_count).map(|index| {
            VertexNormalTangent::new(
                Vec3::from_array(submesh_data.normals[index].map(|v| v.into())),
                Vec4::from_array(submesh_data.tangents[index].map(|v| v.into())),
            )
        }).collect::<Vec<_>>();
        let uvs = (0..vertex_count).map(|index| {
            VertexUv::new(Vec2::from_array(submesh_data.uvs[index].map(|v| v.into())))
        }).collect::<Vec<_>>();
        let skins = if skinned {
            (0..vertex_count).map(|index| {
                let bone_indices = &submesh_data.bone_indices[index];

                MeshVertexSkin::new(
                    [
                        (bone_indices[0].to_native() as u32) | ((bone_indices[1].to_native() as u32) << 16),
                        (bone_indices[2].to_native() as u32) | ((bone_indices[3].to_native() as u32) << 16),
                    ],
                    submesh_data.bone_weights[index].map(|v| v.into()),
                )
            }).collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        Self {
            indices,

            positions,
            normal_tangents,
            uvs,
            skins,

            material,
            bounds: submesh_data.bounds.map(|v| v.into()),
        }
    }
}
