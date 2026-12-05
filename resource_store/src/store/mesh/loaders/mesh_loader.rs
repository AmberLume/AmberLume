use crate::store::material::loaders::material_loader::MaterialLoader;
use crate::store::mesh::backend::mesh_backend::MeshBackend;
use crate::store::mesh::backend::mesh_config::MeshConfig;
use crate::store::mesh::backend::submesh_config::SubmeshConfig;
use crate::store::skeleton::loaders::skeleton_loader::SkeletonLoader;
use anyhow::Result;
use bytemuck::{cast_slice, from_bytes, Pod};
use resource_data::mesh_layout::MeshLayout;
use resource_data::submesh_layout::SubmeshLayout;
use resources::ResourceKey;
use resources::ResourceReader;
use resource_residency::ResRef;
use resource_residency::ResourceProvider;
use std::sync::Arc;

pub struct MeshLoader {
    resource_reader: Arc<dyn ResourceReader>,

    mesh_provider: Arc<ResourceProvider<MeshBackend>>,

    material_loader: Arc<MaterialLoader>,
    skeleton_loader: Arc<SkeletonLoader>,
}

impl MeshLoader {
    pub fn new(
        resource_reader: Arc<dyn ResourceReader>,
        mesh_provider: Arc<ResourceProvider<MeshBackend>>,
        material_loader: Arc<MaterialLoader>,
        skeleton_loader: Arc<SkeletonLoader>,
    ) -> Self {
        Self {
            resource_reader,

            mesh_provider,

            material_loader,
            skeleton_loader,
        }
    }

    pub fn load(self: &Arc<Self>, resource_key: ResourceKey) -> Result<Arc<ResRef>> {
        let loader = self.clone();

        self.mesh_provider.get_or_load(&resource_key, move || loader.read(resource_key))
    }

    fn read(&self, resource_key: ResourceKey) -> Result<MeshConfig> {
        let mesh_bytes = self.resource_reader.get_resource(resource_key)?;
        let layout = from_bytes::<MeshLayout>(&mesh_bytes[..size_of::<MeshLayout>()]);

        let submeshes = chunk::<SubmeshLayout>(mesh_bytes, layout.submeshes_offset, layout.submesh_count)
            .iter()
            .map(|submesh| Ok(SubmeshConfig {
                material: self.material_loader.load(submesh.material)?,

                index_offset: submesh.index_offset,
                index_count: submesh.index_count,
                vertex_offset: submesh.vertex_offset,
                vertex_count: submesh.vertex_count,
            }))
            .collect::<Result<Vec<_>>>()?;

        let (skeleton, vertex_skin_count) = match layout.binding_count {
            0 => (None, 0),
            _ => (Some(self.skeleton_loader.load(layout.skeleton)?), layout.vertex_count),
        };

        Ok(MeshConfig::Data {
            submeshes,
            submesh_bounds: chunk(mesh_bytes, layout.submesh_bounds_offset, layout.submesh_count).to_vec(),

            indices: chunk(mesh_bytes, layout.indices_offset, layout.index_count).to_vec(),
            positions: chunk(mesh_bytes, layout.positions_offset, layout.vertex_count).to_vec(),
            normal_tangents: chunk(mesh_bytes, layout.normal_tangents_offset, layout.vertex_count).to_vec(),
            uvs: chunk(mesh_bytes, layout.uvs_offset, layout.vertex_count).to_vec(),
            vertex_skins: chunk(mesh_bytes, layout.vertex_skins_offset, vertex_skin_count).to_vec(),
            bindings: chunk(mesh_bytes, layout.bindings_offset, layout.binding_count).to_vec(),

            skeleton,
        })
    }
}

fn chunk<T: Pod>(bytes: &[u8], offset: u32, count: u32) -> &[T] {
    cast_slice(&bytes[offset as usize..][..count as usize * size_of::<T>()])
}
