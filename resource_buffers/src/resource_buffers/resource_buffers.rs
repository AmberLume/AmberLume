use crate::resource_buffers::resource_buffer_limits::ResourceBufferLimits;
use gpu_layout::Mesh;
use gpu_layout::SubmeshBounds;
use gpu_layout::Submesh;
use gpu_layout::VertexNormalTangent;
use gpu_layout::VertexPosition;
use gpu_layout::VertexUv;
use rhi::{Buffer, BufferDescription, BufferError, BufferUsage, MemoryLocation, Rhi};
use utils::Original;

pub struct ResourceBuffers<R: Rhi> {
    pub meshes: Original<R::Buffer>,
    pub submeshes: Original<R::Buffer>,
    pub submesh_bounds: Original<R::Buffer>,
    pub indices: Original<R::Buffer>,
    pub positions: Original<R::Buffer>,
    pub normal_tangents: Original<R::Buffer>,
    pub uvs: Original<R::Buffer>,
}

impl<R: Rhi> ResourceBuffers<R> {
    pub fn create(device: &Original<R::Device>, limits: &ResourceBufferLimits) -> Result<Self, BufferError> {
        let usage = BufferUsage {
            storage: true,
            index: false,
            indirect: false,
            copy_source: false,
            copy_destination: true,
        };

        let description = BufferDescription {
            size: limits.meshes as u64 * size_of::<Mesh>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let meshes = R::Buffer::create(device, description, "meshes")?;

        let description = BufferDescription {
            size: limits.submeshes as u64 * size_of::<Submesh>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let submeshes = match R::Buffer::create(device, description, "submeshes") {
            Ok(submeshes) => submeshes,
            Err(error) => {
                meshes.destroy();

                return Err(error);
            }
        };

        let description = BufferDescription {
            size: limits.submesh_bounds as u64 * size_of::<SubmeshBounds>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let submesh_bounds = match R::Buffer::create(device, description, "submesh bounds") {
            Ok(submesh_bounds) => submesh_bounds,
            Err(error) => {
                submeshes.destroy();
                meshes.destroy();

                return Err(error);
            }
        };

        let description = BufferDescription {
            size: limits.indices as u64 * size_of::<u32>() as u64,
            usage: BufferUsage { index: true, ..usage },
            location: MemoryLocation::GpuOnly,
        };
        let indices = match R::Buffer::create(device, description, "indices") {
            Ok(indices) => indices,
            Err(error) => {
                submesh_bounds.destroy();
                submeshes.destroy();
                meshes.destroy();

                return Err(error);
            }
        };

        let description = BufferDescription {
            size: limits.vertices as u64 * size_of::<VertexPosition>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let positions = match R::Buffer::create(device, description, "positions") {
            Ok(positions) => positions,
            Err(error) => {
                indices.destroy();
                submesh_bounds.destroy();
                submeshes.destroy();
                meshes.destroy();

                return Err(error);
            }
        };

        let description = BufferDescription {
            size: limits.vertices as u64 * size_of::<VertexNormalTangent>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let normal_tangents = match R::Buffer::create(device, description, "normal tangents") {
            Ok(normal_tangents) => normal_tangents,
            Err(error) => {
                positions.destroy();
                indices.destroy();
                submesh_bounds.destroy();
                submeshes.destroy();
                meshes.destroy();

                return Err(error);
            }
        };

        let description = BufferDescription {
            size: limits.uvs as u64 * size_of::<VertexUv>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let uvs = match R::Buffer::create(device, description, "uvs") {
            Ok(uvs) => uvs,
            Err(error) => {
                normal_tangents.destroy();
                positions.destroy();
                indices.destroy();
                submesh_bounds.destroy();
                submeshes.destroy();
                meshes.destroy();

                return Err(error);
            }
        };

        Ok(Self {
            meshes: Original::create(meshes),
            submeshes: Original::create(submeshes),
            submesh_bounds: Original::create(submesh_bounds),
            indices: Original::create(indices),
            positions: Original::create(positions),
            normal_tangents: Original::create(normal_tangents),
            uvs: Original::create(uvs),
        })
    }

    pub fn destroy(self) {
        self.meshes.unwrap().destroy();
        self.submeshes.unwrap().destroy();
        self.submesh_bounds.unwrap().destroy();
        self.indices.unwrap().destroy();
        self.positions.unwrap().destroy();
        self.normal_tangents.unwrap().destroy();
        self.uvs.unwrap().destroy();
    }
}
