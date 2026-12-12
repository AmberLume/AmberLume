macro_rules! resource_handle {
    ($name:ident) => {
        use resource_data::resource_key::ResourceKey;

        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct $name {
            pub key: ResourceKey,
        }
    };
}

pub(crate) mod animation_resource;
pub(crate) mod material_resource;
pub(crate) mod mesh_resource;
pub(crate) mod physical_body_resource;
pub(crate) mod scene_resource;
pub(crate) mod shader_resource;
pub(crate) mod skeleton_resource;
pub(crate) mod texture_resource;
