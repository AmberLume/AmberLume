use crate::mesh::mesh_placement::MeshPlacement;
use crate::range_allocator::range_allocator::RangeAllocator;
use anyhow::Result;
use bytemuck::{bytes_of, cast_slice, from_bytes};
use bytes::Bytes;
use dashmap::DashMap;
use gpu_layout::Mesh;
use gpu_layout::SubmeshBounds;
use gpu_layout::Submesh;
use gpu_layout::VertexNormalTangent;
use gpu_layout::VertexPosition;
use gpu_layout::VertexUv;
use gpu_stores::ResourceBackend;
use logger::info;
use metric_store::MetricScope;
use resource_buffers::ResourceBufferLimits;
use resource_buffers::ResourceBuffers;
use resource_data::chunk::chunk;
use resource_data::mesh_layout::MeshLayout;
use resource_data::submesh_layout::SubmeshLayout;
use rollback::rollback;
use rhi::AtomicWrites;
use rhi::DirectStorage;
use rhi::Rhi;
use stores::{ResourceId, Store};
use utils::Duplicate;

pub struct MeshBackend<R: Rhi> {
    direct_storage: Duplicate<R::DirectStorage>,
    atomic_writes: Duplicate<R::AtomicWrites>,

    materials: Duplicate<Store>,

    meshes: Duplicate<R::Buffer>,
    submeshes: Duplicate<R::Buffer>,
    submesh_bounds: Duplicate<R::Buffer>,
    indices: Duplicate<R::Buffer>,
    positions: Duplicate<R::Buffer>,
    normal_tangents: Duplicate<R::Buffer>,
    uvs: Duplicate<R::Buffer>,

    submesh_allocator: RangeAllocator,
    submesh_bounds_allocator: RangeAllocator,
    index_allocator: RangeAllocator,
    vertex_allocator: RangeAllocator,
    uv_allocator: RangeAllocator,

    placements: DashMap<ResourceId, MeshPlacement>,
}

impl<R: Rhi> MeshBackend<R> {
    pub fn create(
        direct_storage: Duplicate<R::DirectStorage>,
        atomic_writes: Duplicate<R::AtomicWrites>,
        limits: &ResourceBufferLimits,
        materials: Duplicate<Store>,
        resource_buffers: &ResourceBuffers<R>,
    ) -> Self {
        let meshes = resource_buffers.meshes.duplicate("mesh backend");

        atomic_writes.write_buffer(bytes_of(&Mesh::EMPTY).repeat(limits.meshes as usize), &meshes, 0);

        let submesh_allocator = RangeAllocator::create(0, limits.submeshes);
        let submesh_bounds_allocator = RangeAllocator::create(0, limits.submesh_bounds);
        let index_allocator = RangeAllocator::create(0, limits.indices);
        let vertex_allocator = RangeAllocator::create(0, limits.vertices);
        let uv_allocator = RangeAllocator::create(0, limits.uvs);

        Self {
            direct_storage,
            atomic_writes,

            materials,

            meshes,
            submeshes: resource_buffers.submeshes.duplicate("mesh backend"),
            submesh_bounds: resource_buffers.submesh_bounds.duplicate("mesh backend"),
            indices: resource_buffers.indices.duplicate("mesh backend"),
            positions: resource_buffers.positions.duplicate("mesh backend"),
            normal_tangents: resource_buffers.normal_tangents.duplicate("mesh backend"),
            uvs: resource_buffers.uvs.duplicate("mesh backend"),

            submesh_allocator,
            submesh_bounds_allocator,
            index_allocator,
            vertex_allocator,
            uv_allocator,

            placements: DashMap::new(),
        }
    }
}

impl<R: Rhi> ResourceBackend for MeshBackend<R> {
    #[rollback]
    fn write(&self, id: ResourceId, bytes: Bytes) -> Result<()> {
        let layout = from_bytes::<MeshLayout>(&bytes[..size_of::<MeshLayout>()]);
        let table = chunk::<SubmeshLayout>(&bytes, layout.submeshes_offset, layout.submesh_count);

        let materials = table
            .iter()
            .map(|submesh| self.materials.load(submesh.material.value))
            .collect::<Result<Vec<_>, _>>()?;

        let submeshes = rollback!(
            self.submesh_allocator.allocate(layout.submesh_count)?,
            self.submesh_allocator.release(submeshes)
        );
        let submesh_bounds = rollback!(
            self.submesh_bounds_allocator.allocate(layout.submesh_count)?,
            self.submesh_bounds_allocator.release(submesh_bounds)
        );
        let indices = rollback!(
            self.index_allocator.allocate(layout.index_count)?,
            self.index_allocator.release(indices)
        );
        let vertices = rollback!(
            self.vertex_allocator.allocate(layout.vertex_count)?,
            self.vertex_allocator.release(vertices)
        );
        let uvs = rollback!(
            self.uv_allocator.allocate(layout.vertex_count)?,
            self.uv_allocator.release(uvs)
        );

        let records = (submesh_bounds.offset..)
            .zip(table)
            .zip(&materials)
            .map(|((bounds_index, submesh), material)| {
                Submesh::create(
                    submesh.index_count,
                    indices.offset + submesh.index_offset,
                    vertices.offset + submesh.vertex_offset,
                    uvs.offset + submesh.vertex_offset,
                    material.id.index,
                    bounds_index,
                )
            })
            .collect::<Vec<_>>();

        let tokens = [
            self.direct_storage.write_buffer(
                bytes.slice(layout.indices_offset as usize..).slice(..layout.index_count as usize * size_of::<u32>()),
                &self.indices,
                indices.offset as u64 * size_of::<u32>() as u64,
            ),
            self.direct_storage.write_buffer(
                bytes.slice(layout.positions_offset as usize..).slice(..layout.vertex_count as usize * size_of::<VertexPosition>()),
                &self.positions,
                vertices.offset as u64 * size_of::<VertexPosition>() as u64,
            ),
            self.direct_storage.write_buffer(
                bytes.slice(layout.normal_tangents_offset as usize..).slice(..layout.vertex_count as usize * size_of::<VertexNormalTangent>()),
                &self.normal_tangents,
                vertices.offset as u64 * size_of::<VertexNormalTangent>() as u64,
            ),
            self.direct_storage.write_buffer(
                bytes.slice(layout.uvs_offset as usize..).slice(..layout.vertex_count as usize * size_of::<VertexUv>()),
                &self.uvs,
                uvs.offset as u64 * size_of::<VertexUv>() as u64,
            ),
            self.direct_storage.write_buffer(
                bytes.slice(layout.submesh_bounds_offset as usize..).slice(..layout.submesh_count as usize * size_of::<SubmeshBounds>()),
                &self.submesh_bounds,
                submesh_bounds.offset as u64 * size_of::<SubmeshBounds>() as u64,
            ),
            self.direct_storage.write_buffer(
                cast_slice::<Submesh, u8>(&records).to_vec(),
                &self.submeshes,
                submeshes.offset as u64 * size_of::<Submesh>() as u64,
            ),
        ];

        for token in tokens {
            self.direct_storage.wait(token)?;
        }

        for material in &materials {
            material.wait()?;
        }

        let record = Mesh::create(submeshes.offset, submeshes.size);

        self.atomic_writes.write_buffer(
            bytes_of(&record).to_vec(),
            &self.meshes,
            id.index as u64 * size_of::<Mesh>() as u64,
        );

        self.placements.insert(id, MeshPlacement {
            submeshes,
            submesh_bounds,
            indices,
            vertices,
            uvs,

            materials,
        });

        info!("Uploaded mesh: index: {}, data: {:?}", id.index, record);

        Ok(())
    }

    fn erase(&self, id: ResourceId) {
        self.atomic_writes.write_buffer(bytes_of(&Mesh::EMPTY), &self.meshes, id.index as u64 * size_of::<Mesh>() as u64);

        if let Some((_, placement)) = self.placements.remove(&id) {
            self.submesh_allocator.release(placement.submeshes);
            self.submesh_bounds_allocator.release(placement.submesh_bounds);
            self.index_allocator.release(placement.indices);
            self.vertex_allocator.release(placement.vertices);
            self.uv_allocator.release(placement.uvs);

            info!(
                "Destroyed mesh: index: {}, materials: {:?}",
                id.index,
                placement.materials.iter().map(|material| material.id.index).collect::<Vec<_>>(),
            );
        }
    }

    fn write_metrics(&self, metric_scope: &mut MetricScope<'_>) {
        self.submesh_allocator.write_metrics(&mut metric_scope.open_scope("submesh allocator"));
        self.submesh_bounds_allocator.write_metrics(&mut metric_scope.open_scope("submesh bounds allocator"));
        self.index_allocator.write_metrics(&mut metric_scope.open_scope("index allocator"));
        self.vertex_allocator.write_metrics(&mut metric_scope.open_scope("vertex allocator"));
        self.uv_allocator.write_metrics(&mut metric_scope.open_scope("uv allocator"));
    }

    fn destroy(self) {}
}
