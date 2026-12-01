use std::sync::Arc;
use index_allocator::DeferredDestroy;
use anyhow::Result;
use ash::vk::{Extent2D, Format, ImageCreateFlags, ImageUsageFlags};
use crate::limits::RenderLimits;
use gpu::ImageViewDescription;
use gpu::ResourceFactories;
use legacy_render_graph::PassGraphState;
use legacy_render_graph::ImageBlueprint;
use legacy_render_graph::ImageSize;
use legacy_render_graph::VirtualImage;
use legacy_render_graph::ImageResourceScope;
use gpu::BindingLayout;
use gpu::Bindless;
use ray_tracing::RayTracing;

pub struct RenderState {
    pub image_scope: ImageResourceScope,
    pub bindless: Bindless,
    pub pass_graph_state: Option<PassGraphState>,

    pub brdf_lut_image: VirtualImage,
    pub sh_image: VirtualImage,

    pub ray_tracing: Option<RayTracing>,
}

impl RenderState {
    pub fn new(
        resource_factories: Arc<ResourceFactories>,
        limits: &RenderLimits,
        binding_layout: &BindingLayout,
        deferred_destroy: Arc<DeferredDestroy>,
    ) -> Result<Self> {
        let bindless = Bindless::new(
            &binding_layout.descriptor_set_manager,
            &limits.resource_limits,
            deferred_destroy,
        );

        let mut image_scope = ImageResourceScope::new();

        let brdf_lut_image = image_scope.create_image(
            "brdf_lut",
            ImageBlueprint {
                size: ImageSize::absolute(256, 256),
                format: Format::R16G16_SFLOAT,
                usage: ImageUsageFlags::SAMPLED | ImageUsageFlags::COLOR_ATTACHMENT | ImageUsageFlags::TRANSFER_DST,
                array_layers: 1,
                flags: ImageCreateFlags::empty(),
                image_view_description: ImageViewDescription::default_2d_color(),
                sampled: true,
            },
        );

        let sh_image = image_scope.create_image(
            "sh",
            ImageBlueprint {
                size: ImageSize::absolute(9, 1),
                format: Format::R16G16B16A16_SFLOAT,
                usage: ImageUsageFlags::SAMPLED | ImageUsageFlags::COLOR_ATTACHMENT | ImageUsageFlags::TRANSFER_DST,
                array_layers: 1,
                flags: ImageCreateFlags::empty(),
                image_view_description: ImageViewDescription::default_2d_color(),
                sampled: false,
            },
        );

        image_scope.build(
            Extent2D::default(),
            Extent2D::default(),
            &resource_factories.managed_image_factory,
            &bindless.graph_textures,
            &bindless.storage_images,
        )?;

        Ok(Self {
            image_scope,
            brdf_lut_image,
            sh_image,
            bindless,
            pass_graph_state: Some(PassGraphState::create(
                resource_factories.clone(),
                limits.resource_limits,
                limits.frames_in_flight,
            )?),

            ray_tracing: None,
        })
    }

    pub fn destroy(
        self,
        resource_factories: &ResourceFactories,
    ) -> Result<()> {
        if let Some(pass_graph_state) = self.pass_graph_state {
            pass_graph_state.destroy(
                &resource_factories.managed_image_factory,
                &resource_factories.buffer_factory,
            )?;
        }
        self.image_scope.destroy(&resource_factories.managed_image_factory)?;

        if let Some(ray_tracing) = self.ray_tracing {
            ray_tracing.destroy(resource_factories)?;
        }

        Ok(())
    }
}
