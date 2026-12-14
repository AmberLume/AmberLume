use crate::resource_buffers::resource_buffer_limits::ResourceBufferLimits;
use gpu_layout::Material;
use gpu_layout::Mesh;
use gpu_layout::Submesh;
use gpu_layout::SubmeshBounds;
use gpu_layout::VertexNormalTangent;
use gpu_layout::VertexPosition;
use gpu_layout::VertexUv;
use rhi::{Buffer, BufferDescription, BufferError, BufferUsage, MemoryLocation, Rhi};
use rollback::rollback;
use utils::Original;

pub struct ResourceBuffers<R: Rhi> {
    pub meshes: Original<R::Buffer>,
    pub submeshes: Original<R::Buffer>,
    pub materials: Original<R::Buffer>,
    pub submesh_bounds: Original<R::Buffer>,
    pub indices: Original<R::Buffer>,
    pub positions: Original<R::Buffer>,
    pub normal_tangents: Original<R::Buffer>,
    pub uvs: Original<R::Buffer>,
}

impl<R: Rhi> ResourceBuffers<R> {
    #[rollback]
    pub fn create(
        device: &Original<R::Device>,
        limits: &ResourceBufferLimits,
    ) -> Result<Self, BufferError> {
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
        let meshes = rollback!(
            R::Buffer::create(device, description, "meshes")?,
            meshes.destroy(),
        );

        let description = BufferDescription {
            size: limits.submeshes as u64 * size_of::<Submesh>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let submeshes = rollback!(
            R::Buffer::create(device, description, "submeshes")?,
            submeshes.destroy(),
        );

        let description = BufferDescription {
            size: limits.materials as u64 * size_of::<Material>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let materials = rollback!(
            R::Buffer::create(device, description, "materials")?,
            materials.destroy(),
        );

        let description = BufferDescription {
            size: limits.submesh_bounds as u64 * size_of::<SubmeshBounds>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let submesh_bounds = rollback!(
            R::Buffer::create(device, description, "submesh bounds")?,
            submesh_bounds.destroy(),
        );

        let description = BufferDescription {
            size: limits.indices as u64 * size_of::<u32>() as u64,
            usage: BufferUsage {
                index: true,
                ..usage
            },
            location: MemoryLocation::GpuOnly,
        };
        let indices = rollback!(
            R::Buffer::create(device, description, "indices")?,
            indices.destroy(),
        );

        let description = BufferDescription {
            size: limits.vertices as u64 * size_of::<VertexPosition>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let positions = rollback!(
            R::Buffer::create(device, description, "positions")?,
            positions.destroy(),
        );

        let description = BufferDescription {
            size: limits.vertices as u64 * size_of::<VertexNormalTangent>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let normal_tangents = rollback!(
            R::Buffer::create(device, description, "normal tangents")?,
            normal_tangents.destroy(),
        );

        let description = BufferDescription {
            size: limits.uvs as u64 * size_of::<VertexUv>() as u64,
            usage,
            location: MemoryLocation::GpuOnly,
        };
        let uvs = rollback!(
            R::Buffer::create(device, description, "uvs")?,
            uvs.destroy(),
        );

        Ok(Self {
            meshes: Original::create(meshes),
            submeshes: Original::create(submeshes),
            materials: Original::create(materials),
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
        self.materials.unwrap().destroy();
        self.submesh_bounds.unwrap().destroy();
        self.indices.unwrap().destroy();
        self.positions.unwrap().destroy();
        self.normal_tangents.unwrap().destroy();
        self.uvs.unwrap().destroy();
    }
}
