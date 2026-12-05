macro_rules! resource_handle {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct $name(pub &'static str);

        impl $name {
            pub const fn key(&self) -> &'static str {
                self.0
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.0
            }
        }
    };
}

pub(crate) mod animation_resource;
pub(crate) mod key_hash;
pub(crate) mod material_resource;
pub(crate) mod mesh_resource;
pub(crate) mod physical_body_resource;
pub(crate) mod scene_resource;
pub(crate) mod shader_resource;
pub(crate) mod skeleton_resource;
pub(crate) mod texture_resource;
