use legacy_render_graph::VirtualData;
use settings::LegacyRenderSettings;
use gpu::ResourceFactories;
use legacy_render_graph::FrameContext;
use crate::legacy_render::pass_resources::pass_resources::PassResources;
use crate::legacy_render::pass::shadows::rt_shadow::rt_shadow_push_constants::RTShadowPushConstants;
use legacy_render_graph::Pass;
use legacy_render_graph::PassResourceDeclaration;
use legacy_render_graph::VirtualAccelerationStructure;
use legacy_render_graph::VirtualBuffer;
use legacy_render_graph::VirtualImage;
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

pub struct RTShadowPass {
    _handle: Arc<ResRef>,

    pipeline: Pipeline,
    pipeline_layout: PipelineLayout,

    render_settings: VirtualData<LegacyRenderSettings>,

    tlas: VirtualAccelerationStructure,
    blas: VirtualAccelerationStructure,

    depth_image: VirtualImage,
    normal_image: VirtualImage,
    visibility_image: VirtualImage,

    scene_buffer: VirtualBuffer,
    camera_buffer: VirtualBuffer,
}

impl RTShadowPass {
    pub fn create(
        resources: &PassResources,
        depth_image: VirtualImage,
        normal_image: VirtualImage,
        visibility_image: VirtualImage,
        scene_buffer: VirtualBuffer,
        camera_buffer: VirtualBuffer,
        tlas: VirtualAccelerationStructure,
        blas: VirtualAccelerationStructure,
        render_settings: VirtualData<LegacyRenderSettings>,
    ) -> Result<Self> {
        let compute_pipeline_config = ComputePipelineConfig {
            shader_name: shaders::RT_SHADOW,
            fn_name: String::from("main"),
            specialization_entries: Vec::new(),
        };

        let _handle = resources.compute_pipeline_provider.acquire_sync(compute_pipeline_config)?;
        let Some(pipeline) = resources.compute_pipeline_provider.with_resource(_handle.id, |pipeline| *pipeline) else {
            bail!("Failed to acquire ComputePipeline for RTShadow");
        };

        Ok(Self {
            _handle,

            pipeline,
            pipeline_layout: resources
                .pipeline_layout_registry
                .get(PipelineLayoutType::General),

            render_settings,

            tlas,
            blas,

            depth_image,
            normal_image,
            visibility_image,

            scene_buffer,
            camera_buffer,
        })
    }
}

pub struct RTShadowPassData {
    sun_angular_radius: f32,
    sample_count: u32,
}

impl Pass for RTShadowPass {
    type PassData = RTShadowPassData;

    fn name(&self) -> String {
        String::from("rt_shadow")
    }

    fn is_enabled(&self, data_scope: &DataResourceScope) -> bool {
        data_scope.get(self.render_settings).shadow_enabled.value
    }

    fn prepare_data(
        &self,
        scopes: &mut PrepareScopes,
        _frame_context: &FrameContext,
    ) -> Result<Self::PassData> {
        let settings = scopes.data.get(self.render_settings);

        Ok(RTShadowPassData {
            sun_angular_radius: settings.shadow_softness.value.to_radians(),
            sample_count: settings.shadow_samples.value.round().max(1.0) as u32,
        })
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
            .read_image(
                self.normal_image,
                ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .write_image(
                self.visibility_image,
                ImageLayout::GENERAL,
                AccessFlags::SHADER_WRITE,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_buffer(
                self.scene_buffer,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_buffer(
                self.camera_buffer,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_acceleration_structure(
                self.tlas,
                AccessFlags::ACCELERATION_STRUCTURE_READ_KHR,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_acceleration_structure(
                self.blas,
                AccessFlags::ACCELERATION_STRUCTURE_READ_KHR,
                PipelineStageFlags::COMPUTE_SHADER,
            );
    }

    fn record_commands(
        &self,
        context: &FrameContext,
        scopes: &RecordScopes,
        data: Self::PassData,
    ) -> Result<()> {
        let scene_buffer = scopes.buffer.get_physical_buffer(self.scene_buffer);
        let camera_buffer = scopes.buffer.get_physical_buffer(self.camera_buffer);
        let depth_image = scopes.image.get_physical_image(self.depth_image);
        let normal_image = scopes.image.get_physical_image(self.normal_image);
        let visibility_image = scopes.image.get_physical_image(self.visibility_image);

        let depth_descriptor_id = depth_image
            .descriptors
            .full
            .expect("RTShadow depth image must have a sampled descriptor");

        let normal_descriptor_id = normal_image
            .descriptors
            .full
            .expect("RTShadow normal image must have a sampled descriptor");

        let visibility_storage_id = visibility_image
            .descriptors
            .storage_mips
            .as_ref()
            .and_then(|mips| mips.first().copied())
            .expect("RTShadow visibility image must have a storage descriptor");

        let width = visibility_image.extent.width;
        let height = visibility_image.extent.height;

        let tlas_descriptor_id = scopes.acceleration_structure
            .get_physical_acceleration_structure(self.tlas)
            .descriptor_id;

        context.bind_pipeline(PipelineBindPoint::COMPUTE, self.pipeline);
        context.push_constants(
            self.pipeline_layout,
            &RTShadowPushConstants::create(
                scene_buffer.range,
                camera_buffer.range,
                depth_descriptor_id.inner,
                normal_descriptor_id.inner,
                visibility_storage_id.inner,
                tlas_descriptor_id,
                data.sun_angular_radius,
                data.sample_count,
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
