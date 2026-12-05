use crate::processors::assets::utils::aabb_utils::calculate_bone_aabbs;
use crate::processors::assets::utils::aabb_utils::calculate_global_aabb;
use resource_data::mesh_layout::MeshLayout;
use resource_data::resource_key::ResourceKey;
use resource_data::submesh_layout::SubmeshLayout;
use crate::dispatcher::Dispatcher;
use crate::processors::assets::writer::material_writer::write_material_data;
use std::sync::Arc;
use anyhow::{bail, Context, Result};
use bytemuck::{bytes_of, cast_slice, Pod, Zeroable};
use gpu_layout::MeshBinding;
use gpu_layout::MeshVertexSkin;
use gpu_layout::SubmeshBounds;
use gpu_layout::VertexNormalTangent;
use gpu_layout::VertexPosition;
use gpu_layout::VertexUv;
use math::{Mat4, Vec2, Vec3, Vec4};
use crate::build_target::BuildTarget;
use crate::build_task::BuildTask;
use crate::processors::utils::resource_path;
use crate::processors::assets::adapter::mesh_adapter::Mesh;

pub fn write_mesh_data_flat(
    dispatcher: Arc<Dispatcher>,
    build_target: &BuildTarget,
    meshes: Vec<Mesh>,
    skeleton: Option<ResourceKey>,
) -> Result<()> {
    let name = build_target.name.clone();

    let mut submeshes = Vec::new();
    let mut inverse_bind_matrices = Vec::new();

    for mesh in meshes {
        if !mesh.inverse_bind_matrices.is_empty() {
            if !inverse_bind_matrices.is_empty() && inverse_bind_matrices != mesh.inverse_bind_matrices {
                bail!("Skinned meshes of {} have different bind poses", name);
            }

            inverse_bind_matrices = mesh.inverse_bind_matrices;
        }

        submeshes.extend(mesh.submeshes);
    }

    let bounds = calculate_global_aabb(submeshes.iter().map(|m| m.bounds));

    let bindings = if skeleton.is_none() || inverse_bind_matrices.is_empty() {
        Vec::new()
    } else {
        let bone_bounds = calculate_bone_aabbs(&submeshes, &inverse_bind_matrices)?;

        inverse_bind_matrices.into_iter()
            .zip(bone_bounds)
            .map(|(inverse_bind_matrix, bounds)| MeshBinding::create(Mat4::from_cols_array_2d(&inverse_bind_matrix), bounds))
            .collect()
    };

    let mut submesh_layouts = Vec::new();
    let mut submesh_bounds = Vec::new();
    let mut indices = Vec::new();
    let mut positions = Vec::new();
    let mut normal_tangents = Vec::new();
    let mut uvs = Vec::new();
    let mut vertex_skins = Vec::new();

    for submesh in &submeshes {
        let material = write_material_data(dispatcher.clone(), build_target, &submesh.material)
            .with_context(|| format!("Failed to write a material of {}", name))?;

        submesh_layouts.push(SubmeshLayout {
            material,

            index_offset: indices.len() as u32,
            index_count: submesh.indices.len() as u32,
            vertex_offset: positions.len() as u32,
            vertex_count: submesh.positions.len() as u32,
        });
        submesh_bounds.push(SubmeshBounds::create(submesh.bounds));

        indices.extend_from_slice(&submesh.indices);
        positions.extend(submesh.positions.iter().map(|position| VertexPosition::new(Vec3::from_array(*position))));
        normal_tangents.extend(submesh.normals.iter().zip(&submesh.tangents).map(|(normal, tangent)| {
            VertexNormalTangent::new(Vec3::from_array(*normal), Vec4::from_array(*tangent))
        }));
        uvs.extend(submesh.uvs.iter().map(|uv| VertexUv::new(Vec2::from_array(*uv))));

        if !bindings.is_empty() {
            vertex_skins.extend(submesh.bone_indices.iter().zip(&submesh.bone_weights).map(|(bone_indices, bone_weights)| {
                MeshVertexSkin::new(
                    [
                        (bone_indices[0] as u32) | ((bone_indices[1] as u32) << 16),
                        (bone_indices[2] as u32) | ((bone_indices[3] as u32) << 16),
                    ],
                    *bone_weights,
                )
            }));
        }
    }

    let mut blob = vec![0; size_of::<MeshLayout>()];

    let submeshes_offset = push_chunk(&mut blob, &submesh_layouts);
    let submesh_bounds_offset = push_chunk(&mut blob, &submesh_bounds);
    let indices_offset = push_chunk(&mut blob, &indices);
    let positions_offset = push_chunk(&mut blob, &positions);
    let normal_tangents_offset = push_chunk(&mut blob, &normal_tangents);
    let uvs_offset = push_chunk(&mut blob, &uvs);
    let vertex_skins_offset = push_chunk(&mut blob, &vertex_skins);
    let bindings_offset = push_chunk(&mut blob, &bindings);

    let layout = MeshLayout {
        skeleton: skeleton.unwrap_or(ResourceKey::zeroed()),

        bounds,

        submesh_count: submesh_layouts.len() as u32,
        index_count: indices.len() as u32,
        vertex_count: positions.len() as u32,
        binding_count: bindings.len() as u32,

        submeshes_offset,
        submesh_bounds_offset,
        indices_offset,
        positions_offset,
        normal_tangents_offset,
        uvs_offset,
        vertex_skins_offset,
        bindings_offset,
    };

    blob[..size_of::<MeshLayout>()].copy_from_slice(bytes_of(&layout));

    let resource_path = resource_path(build_target, &name, "MESH");
    dispatcher.dispatch(BuildTask::archive(
        build_target,
        &resource_path,
        blob,
    ));

    Ok(())
}

fn push_chunk<T: Pod>(blob: &mut Vec<u8>, items: &[T]) -> u32 {
    let offset = blob.len().next_multiple_of(align_of::<T>());

    blob.resize(offset, 0);
    blob.extend_from_slice(cast_slice(items));

    offset as u32
}
