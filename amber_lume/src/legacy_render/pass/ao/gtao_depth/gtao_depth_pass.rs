use legacy_render_graph::VirtualData;
use settings::LegacyRenderSettings;
use gpu::ResourceFactories;
use legacy_render_graph::FrameContext;
use crate::legacy_render::pass_resources::pass_resources::PassResources;
use crate::legacy_render::pass::ao::gtao_depth::gtao_depth_push_constants::GtaoDepthPushConstants;
use legacy_render_graph::Pass;
use legacy_render_graph::PassResourceDeclaration;
use legacy_render_graph::VirtualImage;
use legacy_render_graph::VirtualBuffer;
use legacy_render_graph::PrepareScopes;
use legacy_render_graph::RecordScopes;
use legacy_render_graph::DataResourceScope;
use gpu::PipelineLayoutType;
use crate::resource_manifest::shaders;
use pipeline_store::ComputePipelineConfig;
use resource_residency::ResRef;
use anyhow::{bail, Result};
use ash::vk::{
    AccessFlags, ImageLayout, Pipeline, PipelineBindPoint, PipelineLayout, PipelineStageFlags,
};
use std::sync::Arc;

pub struct GtaoDepthPass {
    _handle: Arc<ResRef>,

    pipeline: Pipeline,
    pipeline_layout: PipelineLayout,

    render_settings: VirtualData<LegacyRenderSettings>,

    depth_image: VirtualImage,
    view_z_image: VirtualImage,

    camera_buffer: VirtualBuffer,
}

impl GtaoDepthPass {
    pub fn create(
        resources: &PassResources,
        depth_image: VirtualImage,
        view_z_image: VirtualImage,
        camera_buffer: VirtualBuffer,
        render_settings: VirtualData<LegacyRenderSettings>,
    ) -> Result<Self> {
        let compute_pipeline_config = ComputePipelineConfig {
            shader_name: shaders::GTAO_DEPTH,
            fn_name: String::from("main"),
            specialization_entries: Vec::new(),
        };

        let _handle = resources.compute_pipeline_provider.acquire_sync(compute_pipeline_config)?;
        let Some(pipeline) = resources.compute_pipeline_provider.with_resource(_handle.id, |pipeline| *pipeline) else {
            bail!("Failed to acquire ComputePipeline for GtaoDepth");
        };

        Ok(Self {
            _handle,

            pipeline,
            pipeline_layout: resources.pipeline_layout_registry.get(PipelineLayoutType::General),

            render_settings,

            depth_image,
            view_z_image,

            camera_buffer,
        })
    }
}

pub struct GtaoDepthPassData;

impl Pass for GtaoDepthPass {
    type PassData = GtaoDepthPassData;

    fn name(&self) -> String {
        String::from("gtao_depth")
    }

    fn is_enabled(&self, data_scope: &DataResourceScope) -> bool {
        data_scope.get(self.render_settings).ao_enabled.value
    }

    fn prepare_data(
        &self,
        _scopes: &mut PrepareScopes,
        _frame_context: &FrameContext,
    ) -> Result<Self::PassData> {
        Ok(GtaoDepthPassData)
    }

    fn declare_resources(&self, declaration: &mut PassResourceDeclaration) {
        declaration
            .consume(self.render_settings)
            .read_image(
                self.depth_image,
                ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .write_image_mip(
                self.view_z_image,
                0,
                ImageLayout::GENERAL,
                AccessFlags::SHADER_WRITE,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_buffer(
                self.camera_buffer,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            );
    }

    fn record_commands(
        &self,
        context: &FrameContext,
        scopes: &RecordScopes,
        _data: Self::PassData,
    ) -> Result<()> {
        let depth_image = scopes.image.get_physical_image(self.depth_image);
        let view_z_image = scopes.image.get_physical_image(self.view_z_image);
        let camera_buffer = scopes.buffer.get_physical_buffer(self.camera_buffer);

        let depth_descriptor_id = depth_image
            .descriptors
            .full
            .expect("GtaoDepth depth image must have a sampled descriptor");

        let view_z_storage_id = view_z_image
            .descriptors
            .storage_mips
            .as_ref()
            .and_then(|mips| mips.first().copied())
            .expect("GtaoDepth view z image must have a storage descriptor");

        let width = view_z_image.extent.width;
        let height = view_z_image.extent.height;

        context.bind_pipeline(PipelineBindPoint::COMPUTE, self.pipeline);
        context.push_constants(
            self.pipeline_layout,
            &GtaoDepthPushConstants::create(
                camera_buffer.range,
                depth_descriptor_id.inner,
                view_z_storage_id.inner,
                width,
                height,
            ),
        );

        context.dispatch_2d(width, height);

        Ok(())
    }

    fn destroy(self, _resource_factories: &ResourceFactories) -> Result<()> {
        Ok(())
    }
}
