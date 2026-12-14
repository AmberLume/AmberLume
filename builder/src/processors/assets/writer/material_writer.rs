use crate::build_task::{BuildTask, TextureType};
use crate::dispatcher::Dispatcher;
use bytemuck::bytes_of;
use std::sync::Arc;
use crate::build_target::BuildTarget;
use resource_data::material_layout::MaterialLayout;
use resource_data::resource_key::ResourceKey;
use crate::processors::assets::adapter::material_adapter::Material;
use crate::processors::assets::writer::image_writer::{default_image_path, write_image};
use crate::processors::utils::resource_path;
use crate::resource_key::resource_key;

pub fn write_material_data(
    dispatcher: Arc<Dispatcher>,
    build_target: &BuildTarget,
    material: &Material,
) -> ResourceKey {
    let color_texture = material.base
        .as_ref()
        .and_then(|texture| write_image(dispatcher.clone(), build_target, texture, TextureType::Color))
        .unwrap_or_else(|| resource_key(&default_image_path(&TextureType::Color)));

    let normal_texture = material.normal
        .as_ref()
        .and_then(|texture| write_image(dispatcher.clone(), build_target, texture, TextureType::Normal))
        .unwrap_or_else(|| resource_key(&default_image_path(&TextureType::Normal)));

    let occlusion_roughness_metallic_texture = material.orm
        .as_ref()
        .and_then(|texture| write_image(dispatcher.clone(), build_target, texture, TextureType::OcclusionRoughnessMetallic))
        .unwrap_or_else(|| resource_key(&default_image_path(&TextureType::OcclusionRoughnessMetallic)));

    let layout = MaterialLayout {
        color_texture,
        normal_texture,
        occlusion_roughness_metallic_texture,

        base_color_factor: material.base_color_factor,
        roughness_factor: material.roughness_factor,
        metallic_factor: material.metallic_factor,

        alpha_mode: material.alpha_mode,
        alpha_cutoff: material.alpha_cutoff,
    };

    let resource_path = resource_path(build_target, &material.name, "MATERIAL");
    dispatcher.dispatch(BuildTask::archive(
        build_target,
        &resource_path,
        bytes_of(&layout).to_vec(),
    ));

    resource_key(&resource_path)
}
