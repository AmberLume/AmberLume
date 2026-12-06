use crate::store::mesh::backend::geometry_range::GeometryRange;
use crate::store::mesh::backend::managed_mesh::ManagedMesh;
use crate::store::mesh::backend::managed_mesh_instance::ManagedMeshInstance;
use crate::store::mesh::backend::managed_mesh_skeletal::ManagedMeshSkeletal;
use crate::store::mesh::backend::mesh_backend_statistics::MeshBackendStatistics;
use crate::store::mesh::backend::mesh_config::MeshConfig;
use crate::store::vertex_allocation::VertexAllocation;
use anyhow::{bail, Context, Result};
use dashmap::DashMap;
use gpu::RangeAllocation;
use gpu::ResourceTransfer;
use gpu::SingleAllocation;
use gpu_layout::MeshBinding;
use crate::store::mesh::backend::mesh::Mesh;
use gpu_layout::MeshVertexSkin;
use gpu_layout::SubmeshBounds;
use gpu_layout::Submesh;
use gpu_layout::VertexNormalTangent;
use gpu_layout::VertexPosition;
use gpu_layout::VertexUv;
use index_allocator::Allocation;
use index_allocator::ResourceId;
use resource_residency::ResourceBackend;
use std::sync::Arc;
use logger::info;

pub struct MeshBackend {
    resource_transfer: Arc<ResourceTransfer>,

    mesh: Arc<SingleAllocation<Mesh>>,
    submesh: Arc<RangeAllocation<Submesh>>,

    index: Arc<RangeAllocation<u32>>,
    vertex: Arc<VertexAllocation>,
    vertex_uv: Arc<RangeAllocation<VertexUv>>,
    submesh_bounds: Arc<RangeAllocation<SubmeshBounds>>,
    mesh_vertex_skin: Arc<RangeAllocation<MeshVertexSkin>>,
    mesh_binding: Arc<RangeAllocation<MeshBinding>>,

    meshes: DashMap<ResourceId, ManagedMesh>,
    instances: DashMap<ResourceId, ManagedMeshInstance>,
}

impl MeshBackend {
    pub(crate) fn new(
        resource_transfer: Arc<ResourceTransfer>,
        mesh: Arc<SingleAllocation<Mesh>>,
        submesh: Arc<RangeAllocation<Submesh>>,
        index: Arc<RangeAllocation<u32>>,
        vertex: Arc<VertexAllocation>,
        vertex_uv: Arc<RangeAllocation<VertexUv>>,
        submesh_bounds: Arc<RangeAllocation<SubmeshBounds>>,
        mesh_vertex_skin: Arc<RangeAllocation<MeshVertexSkin>>,
        mesh_binding: Arc<RangeAllocation<MeshBinding>>,
    ) -> Self {
        Self {
            resource_transfer,

            mesh,
            submesh,

            index,
            vertex,
            vertex_uv,
            submesh_bounds,
            mesh_vertex_skin,
            mesh_binding,

            meshes: DashMap::new(),
            instances: DashMap::new(),
        }
    }

    pub fn with_mesh<R>(&self, id: ResourceId, action: impl FnOnce(&ManagedMesh) -> R) -> Option<R> {
        self.meshes.get(&id).map(|mesh| action(mesh.value()))
    }

    pub fn with_instance<R>(&self, id: ResourceId, action: impl FnOnce(&ManagedMeshInstance) -> R) -> Option<R> {
        self.instances.get(&id).map(|instance| action(instance.value()))
    }

    fn release_mesh(&self, mesh: ManagedMesh) {
        self.index.allocator.release(mesh.indices_allocation);
        self.vertex.allocator.release(mesh.vertices_allocation);
        self.vertex_uv.allocator.release(mesh.uvs_allocation);
        self.submesh.allocator.release(mesh.submeshes_allocation);
        self.submesh_bounds.allocator.release(mesh.bounds_allocation);

        if let Some(skeletal) = mesh.skeletal {
            self.mesh_vertex_skin.allocator.release(skeletal.vertex_skins_allocation);
            self.mesh_binding.allocator.release(skeletal.bindings_allocation);
        }
    }

    fn release_instance(&self, instance: ManagedMeshInstance) {
        self.vertex.allocator.release(instance.vertices_allocation);
        self.submesh.allocator.release(instance.submeshes_allocation);
        self.submesh_bounds.allocator.release(instance.bounds_allocation);
    }

    fn upload_mesh(
        &self,
        id: ResourceId,
        mesh: &ManagedMesh,
        submesh_bounds: &[SubmeshBounds],
        indices: &[u32],
        positions: &[VertexPosition],
        normal_tangents: &[VertexNormalTangent],
        uvs: &[VertexUv],
        vertex_skins: &[MeshVertexSkin],
        bindings: &[MeshBinding],
    ) -> Result<()> {
        self.resource_transfer.load_buffer_at(
            self.index.slice(mesh.indices_allocation.offset, indices.len() as u32),
            indices,
        )?;
        self.resource_transfer.load_buffer_at(
            self.vertex.position_slice(mesh.vertices_allocation.offset, positions.len() as u32),
            positions,
        )?;
        self.resource_transfer.load_buffer_at(
            self.vertex.normal_tangent_slice(mesh.vertices_allocation.offset, normal_tangents.len() as u32),
            normal_tangents,
        )?;
        self.resource_transfer.load_buffer_at(
            self.vertex_uv.slice(mesh.uvs_allocation.offset, uvs.len() as u32),
            uvs,
        )?;
        self.resource_transfer.load_buffer_at(
            self.submesh_bounds.slice(mesh.bounds_allocation.offset, submesh_bounds.len() as u32),
            submesh_bounds,
        )?;

        if let Some(skeletal) = &mesh.skeletal {
            self.resource_transfer.load_buffer_at(
                self.mesh_vertex_skin.slice(skeletal.vertex_skins_allocation.offset, vertex_skins.len() as u32),
                vertex_skins,
            )?;
            self.resource_transfer.load_buffer_at(
                self.mesh_binding.slice(skeletal.bindings_allocation.offset, skeletal.bindings_allocation.size),
                bindings,
            )?;
        }

        self.write_record(
            id,
            mesh.submeshes_allocation,
            &mesh.submeshes,
            mesh.skeletal.as_ref().map_or(0, |skeletal| skeletal.bindings_allocation.offset),
            mesh.vertex_slice_stride,
            mesh.vertex_slice_count,
        )
    }

    fn upload_instance(
        &self,
        id: ResourceId,
        instance: &ManagedMeshInstance,
        binding_offset: u32,
        bounds: Option<[f32; 6]>,
    ) -> Result<()> {
        if let Some(bounds) = bounds {
            self.resource_transfer.load_buffer_at(
                self.submesh_bounds.slice(instance.bounds_allocation.offset, 1),
                &[SubmeshBounds::create(bounds)],
            )?;
        }

        self.write_record(
            id,
            instance.submeshes_allocation,
            &instance.submeshes,
            binding_offset,
            instance.vertex_slice_stride,
            instance.vertex_slice_count,
        )
    }

    fn write_record(
        &self,
        id: ResourceId,
        submeshes_allocation: Allocation,
        submeshes: &[Submesh],
        binding_offset: u32,
        vertex_slice_stride: u32,
        vertex_slice_count: u32,
    ) -> Result<()> {
        let record = Mesh::create(
            submeshes_allocation.offset,
            submeshes_allocation.size,
            binding_offset,
            vertex_slice_stride,
            vertex_slice_count,
        );

        self.resource_transfer.load_buffer_at(
            self.submesh.slice(submeshes_allocation.offset, submeshes_allocation.size),
            submeshes,
        )?;

        self.resource_transfer.load_buffer_at(
            self.mesh.at(id.inner),
            &[record],
        )?;
        info!("Uploaded mesh: index: {}, data: {:?}", id.inner, record);

        Ok(())
    }
}

impl ResourceBackend for MeshBackend {
    type Config = MeshConfig;
    type Output = ();
    type Statistics = MeshBackendStatistics;

    fn reserve(&self, id: &ResourceId) -> Result<()> {
        self.erase(id)
    }

    fn create(
        &self,
        id: &ResourceId,
        config: Self::Config,
    ) -> Result<Self::Output> {
        match config {
            MeshConfig::Data {
                submeshes,
                submesh_bounds,

                indices,
                positions,
                normal_tangents,
                uvs,
                vertex_skins,
                bindings,

                skeleton,
            } => {
                if submeshes.is_empty() {
                    bail!("Mesh has no submeshes");
                }

                let index_count = indices.len() as u32;
                let vertex_count = positions.len() as u32;
                let uv_count = uvs.len() as u32;
                let vertex_skin_count = vertex_skins.len() as u32;
                let binding_count = bindings.len() as u32;
                let submesh_count = submeshes.len() as u32;

                let mesh_indices = self.index.allocator.allocate(index_count);
                let vertices = self.vertex.allocator.allocate(vertex_count);
                let vertex_uvs = self.vertex_uv.allocator.allocate(uv_count);
                let mesh_vertex_skins = match skeleton {
                    Some(_) => self.mesh_vertex_skin.allocator.allocate(vertex_skin_count).map(Some),
                    None => Some(None),
                };
                let mesh_bindings = match skeleton {
                    Some(_) => self.mesh_binding.allocator.allocate(binding_count).map(Some),
                    None => Some(None),
                };
                let submesh_records = self.submesh.allocator.allocate(submesh_count);
                let bounds = self.submesh_bounds.allocator.allocate(submesh_count);

                let (
                    Some(indices_allocation),
                    Some(vertices_allocation),
                    Some(uvs_allocation),
                    Some(vertex_skins_allocation),
                    Some(bindings_allocation),
                    Some(submeshes_allocation),
                    Some(bounds_allocation),
                ) = (mesh_indices, vertices, vertex_uvs, mesh_vertex_skins, mesh_bindings, submesh_records, bounds) else {
                    if let Some(mesh_indices) = mesh_indices {
                        self.index.allocator.release(mesh_indices);
                    }
                    if let Some(vertices) = vertices {
                        self.vertex.allocator.release(vertices);
                    }
                    if let Some(vertex_uvs) = vertex_uvs {
                        self.vertex_uv.allocator.release(vertex_uvs);
                    }
                    if let Some(Some(mesh_vertex_skins)) = mesh_vertex_skins {
                        self.mesh_vertex_skin.allocator.release(mesh_vertex_skins);
                    }
                    if let Some(Some(mesh_bindings)) = mesh_bindings {
                        self.mesh_binding.allocator.release(mesh_bindings);
                    }
                    if let Some(submesh_records) = submesh_records {
                        self.submesh.allocator.release(submesh_records);
                    }
                    if let Some(bounds) = bounds {
                        self.submesh_bounds.allocator.release(bounds);
                    }

                    bail!(
                        "Failed to allocate mesh: {} indices, {} vertices, {} uvs, {} vertex skins, {} bindings, {} submeshes",
                        index_count, vertex_count, uv_count, vertex_skin_count, binding_count, submesh_count,
                    );
                };

                let mut records = Vec::with_capacity(submeshes.len());
                let mut geometry_ranges = Vec::with_capacity(submeshes.len());
                let mut materials = Vec::with_capacity(submeshes.len());

                for (bounds_index, submesh) in (bounds_allocation.offset..).zip(&submeshes) {
                    let index_offset = indices_allocation.offset + submesh.index_offset;
                    let vertex_offset = vertices_allocation.offset + submesh.vertex_offset;

                    records.push(Submesh::create(
                        submesh.index_count,
                        index_offset,
                        vertex_offset,
                        uvs_allocation.offset + submesh.vertex_offset,
                        submesh.material.id.inner,
                        bounds_index,
                    ));
                    geometry_ranges.push(GeometryRange {
                        index_count: submesh.index_count,
                        index_offset,
                        vertex_offset,
                        vertex_count: submesh.vertex_count,
                    });
                    materials.push(submesh.material.clone());
                }

                let skeletal = skeleton
                    .zip(vertex_skins_allocation)
                    .zip(bindings_allocation)
                    .map(|((skeleton, vertex_skins_allocation), bindings_allocation)| ManagedMeshSkeletal {
                        vertex_skins_allocation,
                        bindings_allocation,

                        skeleton,
                    });

                let mesh = ManagedMesh {
                    indices_allocation,
                    vertices_allocation,
                    uvs_allocation,
                    submeshes_allocation,
                    bounds_allocation,

                    submeshes: records,
                    geometry_ranges,
                    vertex_slice_stride: vertex_count,
                    vertex_slice_count: 1,

                    skeletal,
                    materials,
                };

                if let Err(error) = self.upload_mesh(
                    *id,
                    &mesh,
                    &submesh_bounds,
                    &indices,
                    &positions,
                    &normal_tangents,
                    &uvs,
                    &vertex_skins,
                    &bindings,
                ) {
                    self.release_mesh(mesh);

                    return Err(error);
                }

                self.meshes.insert(*id, mesh);
            }
            MeshConfig::Instance {
                original,

                vertex_slice_count,
                bounds,
            } => {
                let original_mesh = self.meshes
                    .get(&original.id)
                    .with_context(|| format!("Original mesh {} of the instance is not resident", original.id.inner))?;

                let original_vertices = original_mesh.vertices_allocation;
                let vertex_count = original_vertices.size * vertex_slice_count;
                let submesh_count = original_mesh.submeshes.len() as u32;

                let vertices = self.vertex.allocator.allocate(vertex_count);
                let submesh_records = self.submesh.allocator.allocate(submesh_count);
                let instance_bounds = self.submesh_bounds.allocator.allocate(1);

                let (Some(vertices_allocation), Some(submeshes_allocation), Some(bounds_allocation)) =
                    (vertices, submesh_records, instance_bounds)
                else {
                    if let Some(vertices) = vertices {
                        self.vertex.allocator.release(vertices);
                    }
                    if let Some(submesh_records) = submesh_records {
                        self.submesh.allocator.release(submesh_records);
                    }
                    if let Some(instance_bounds) = instance_bounds {
                        self.submesh_bounds.allocator.release(instance_bounds);
                    }

                    bail!("Failed to allocate mesh instance: {} vertices, {} submeshes", vertex_count, submesh_count);
                };

                let records = original_mesh.submeshes
                    .iter()
                    .map(|submesh| {
                        Submesh::create(
                            submesh.index_count,
                            submesh.index_offset,
                            vertices_allocation.offset + (submesh.vertex_offset - original_vertices.offset),
                            submesh.uv_offset,
                            submesh.material_index,
                            bounds_allocation.offset,
                        )
                    })
                    .collect();
                let geometry_ranges = original_mesh.geometry_ranges
                    .iter()
                    .map(|geometry_range| GeometryRange {
                        vertex_offset: vertices_allocation.offset + (geometry_range.vertex_offset - original_vertices.offset),
                        ..*geometry_range
                    })
                    .collect();
                let binding_offset = original_mesh.skeletal.as_ref().map_or(0, |skeletal| skeletal.bindings_allocation.offset);

                drop(original_mesh);

                let instance = ManagedMeshInstance {
                    vertices_allocation,
                    submeshes_allocation,
                    bounds_allocation,

                    submeshes: records,
                    geometry_ranges,
                    vertex_slice_stride: original_vertices.size,
                    vertex_slice_count,

                    original,
                };

                if let Err(error) = self.upload_instance(*id, &instance, binding_offset, bounds) {
                    self.release_instance(instance);

                    return Err(error);
                }

                self.instances.insert(*id, instance);
            }
        }

        Ok(())
    }

    fn erase(&self, id: &ResourceId) -> Result<()> {
        if let Some((_, mesh)) = self.meshes.remove(id) {
            self.release_mesh(mesh);

            info!("Destroyed mesh: index: {}", id.inner);
        }
        if let Some((_, instance)) = self.instances.remove(id) {
            self.release_instance(instance);

            info!("Destroyed mesh: index: {}", id.inner);
        }

        self.resource_transfer.load_buffer_at(
            self.mesh.at(id.inner),
            &[Mesh::EMPTY],
        )
    }

    fn statistics(&self) -> Self::Statistics {
        Self::Statistics {
            index: self.index.allocator.statistics(),
            vertex: self.vertex.allocator.statistics(),
            vertex_uv: self.vertex_uv.allocator.statistics(),
            vertex_skin: self.mesh_vertex_skin.allocator.statistics(),
            submesh: self.submesh.allocator.statistics(),
            submesh_bounds: self.submesh_bounds.allocator.statistics(),
        }
    }
}
