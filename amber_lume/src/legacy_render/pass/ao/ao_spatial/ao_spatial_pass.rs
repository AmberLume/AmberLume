use legacy_render_graph::VirtualData;
use settings::LegacyRenderSettings;
use gpu::ResourceFactories;
use legacy_render_graph::FrameContext;
use crate::legacy_render::pass_resources::pass_resources::PassResources;
use crate::legacy_render::pass::ao::ao_spatial::ao_spatial_push_constants::AoSpatialPushConstants;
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

pub struct AoSpatialPass {
    _handle: Arc<ResRef>,

    pipeline: Pipeline,
    pipeline_layout: PipelineLayout,

    render_settings: VirtualData<LegacyRenderSettings>,

    noisy_image: VirtualImage,
    guide: [VirtualImage; 2],
    ao_image: VirtualImage,

    camera_buffer: VirtualBuffer,
}

impl AoSpatialPass {
    pub const BLUR_RADIUS: f32 = 5.0;
    pub const PLANE_SENSITIVITY: f32 = 0.02;
    pub const NORMAL_THRESHOLD: f32 = 0.8;

    pub fn create(
        resources: &PassResources,
        noisy_image: VirtualImage,
        guide: [VirtualImage; 2],
        ao_image: VirtualImage,
        camera_buffer: VirtualBuffer,
        render_settings: VirtualData<LegacyRenderSettings>,
    ) -> Result<Self> {
        let compute_pipeline_config = ComputePipelineConfig {
            shader_name: shaders::AO_SPATIAL,
            fn_name: String::from("main"),
            specialization_entries: Vec::new(),
        };

        let _handle = resources.compute_pipeline_provider.acquire_sync(compute_pipeline_config)?;
        let Some(pipeline) = resources.compute_pipeline_provider.with_resource(_handle.id, |pipeline| *pipeline) else {
            bail!("Failed to acquire ComputePipeline for AoSpatial");
        };

        Ok(Self {
            _handle,

            pipeline,
            pipeline_layout: resources.pipeline_layout_registry.get(PipelineLayoutType::General),

            render_settings,

            noisy_image,
            guide,
            ao_image,

            camera_buffer,
        })
    }
}

pub struct AoSpatialPassData;

impl Pass for AoSpatialPass {
    type PassData = AoSpatialPassData;

    fn name(&self) -> String {
        String::from("ao_spatial")
    }

    fn is_enabled(&self, data_scope: &DataResourceScope) -> bool {
        data_scope.get(self.render_settings).ao_enabled.value
    }

    fn prepare_data(
        &self,
        _scopes: &mut PrepareScopes,
        _frame_context: &FrameContext,
    ) -> Result<Self::PassData> {
        Ok(AoSpatialPassData)
    }

    fn declare_resources(&self, declaration: &mut PassResourceDeclaration) {
        declaration
            .consume(self.render_settings)
            .read_image(
                self.noisy_image,
                ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_image(
                self.guide[0],
                ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_image(
                self.guide[1],
                ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .write_image(
                self.ao_image,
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
        let guide_handle = self.guide[context.history_write_index as usize];

        let noisy_image = scopes.image.get_physical_image(self.noisy_image);
        let guide_image = scopes.image.get_physical_image(guide_handle);
        let ao_image = scopes.image.get_physical_image(self.ao_image);

        let noisy_descriptor_id = noisy_image
            .descriptors
            .full
            .expect("AoSpatial noisy image must have a sampled descriptor");

        let guide_descriptor_id = guide_image
            .descriptors
            .full
            .expect("AoSpatial guide image must have a sampled descriptor");

        let ao_storage_id = ao_image
            .descriptors
            .storage_mips
            .as_ref()
            .and_then(|mips| mips.first().copied())
            .expect("AoSpatial ao image must have a storage descriptor");

        let camera_buffer = scopes.buffer.get_physical_buffer(self.camera_buffer);

        let width = ao_image.extent.width;
        let height = ao_image.extent.height;

        context.bind_pipeline(PipelineBindPoint::COMPUTE, self.pipeline);
        context.push_constants(
            self.pipeline_layout,
            &AoSpatialPushConstants::create(
                camera_buffer.range,
                noisy_descriptor_id.inner,
                guide_descriptor_id.inner,
                ao_storage_id.inner,
                width,
                height,
                Self::PLANE_SENSITIVITY,
                Self::NORMAL_THRESHOLD,
                Self::BLUR_RADIUS,
                context.frame_number,
            ),
        );

        context.dispatch_2d(width, height);

        Ok(())
    }

    fn destroy(self, _resource_factories: &ResourceFactories) -> Result<()> {
        Ok(())
    }
}
