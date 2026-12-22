use crate::material::material_placement::MaterialPlacement;
use anyhow::Result;
use bytemuck::{bytes_of, from_bytes};
use bytes::Bytes;
use dashmap::DashMap;
use gpu_layout::Material;
use gpu_stores::ResourceBackend;
use logger::info;
use metric_store::MetricScope;
use math::Vec4;
use resource_buffers::ResourceBufferLimits;
use resource_buffers::ResourceBuffers;
use resource_data::alpha_mode::AlphaMode;
use resource_data::material_layout::MaterialLayout;
use rhi::AtomicWrites;
use rhi::Rhi;
use stores::{ResourceId, Store};
use utils::Duplicate;

pub struct MaterialBackend<R: Rhi> {
    atomic_writes: Duplicate<R::AtomicWrites>,

    textures: Duplicate<Store>,

    materials: Duplicate<R::Buffer>,

    placements: DashMap<ResourceId, MaterialPlacement>,
}

impl<R: Rhi> MaterialBackend<R> {
    pub fn create(
        atomic_writes: Duplicate<R::AtomicWrites>,
        limits: &ResourceBufferLimits,
        textures: Duplicate<Store>,
        resource_buffers: &ResourceBuffers<R>,
    ) -> Self {
        let materials = resource_buffers.materials.duplicate("material backend");

        atomic_writes.write_buffer(bytes_of(&Material::DEFAULT).repeat(limits.materials as usize), &materials, 0);

        Self {
            atomic_writes,

            textures,

            materials,

            placements: DashMap::new(),
        }
    }
}

impl<R: Rhi> ResourceBackend for MaterialBackend<R> {
    fn write(&self, id: ResourceId, bytes: Bytes) -> Result<()> {
        let layout = from_bytes::<MaterialLayout>(&bytes[..size_of::<MaterialLayout>()]);

        let color_texture = self.textures.load(layout.color_texture.value)?;
        let normal_texture = self.textures.load(layout.normal_texture.value)?;
        let occlusion_roughness_metallic_texture = self.textures.load(layout.occlusion_roughness_metallic_texture.value)?;

        color_texture.wait()?;
        normal_texture.wait()?;
        occlusion_roughness_metallic_texture.wait()?;

        let flags = match layout.alpha_mode {
            AlphaMode::OPAQUE => Material::FLAG_ALPHA_OPAQUE,
            AlphaMode::MASK => Material::FLAG_ALPHA_MASK,
            AlphaMode::BLEND => Material::FLAG_ALPHA_BLEND,
            AlphaMode { value } => unreachable!("Unknown alpha mode {}", value),
        };

        let material = Material::create(
            Vec4::from_array(layout.base_color_factor),
            layout.roughness_factor,
            layout.metallic_factor,
            flags,
            layout.alpha_cutoff,
            color_texture.id.index,
            normal_texture.id.index,
            occlusion_roughness_metallic_texture.id.index,
        );

        self.atomic_writes.write_buffer(
            bytes_of(&material).to_vec(),
            &self.materials,
            id.index as u64 * size_of::<Material>() as u64,
        );

        self.placements.insert(id, MaterialPlacement {
            color_texture,
            normal_texture,
            occlusion_roughness_metallic_texture,
        });

        info!("Uploaded material: index: {}, data: {:?}", id.index, material);

        Ok(())
    }

    fn erase(&self, id: ResourceId) {
        self.atomic_writes.write_buffer(bytes_of(&Material::DEFAULT), &self.materials, id.index as u64 * size_of::<Material>() as u64);

        if let Some((_, placement)) = self.placements.remove(&id) {
            info!(
                "Destroyed material: index: {}, textures: {} {} {}",
                id.index,
                placement.color_texture.id.index,
                placement.normal_texture.id.index,
                placement.occlusion_roughness_metallic_texture.id.index,
            );
        }
    }

    fn write_metrics(&self, _metric_scope: &mut MetricScope<'_>) {}

    fn destroy(self) {}
}
