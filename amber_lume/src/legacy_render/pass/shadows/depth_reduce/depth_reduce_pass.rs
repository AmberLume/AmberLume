use anyhow::{bail, Result};
use ash::vk::{
    AccessFlags, ImageLayout, Pipeline, PipelineBindPoint, PipelineLayout, PipelineStageFlags,
};
use std::sync::Arc;
use logger::info;
use gpu::ResourceFactories;
use crate::legacy_render::pass::shadows::depth_reduce::gpu::depth_reduce_result_gpu::DepthReduceResultGPU;
use legacy_render_graph::FrameContext;
use crate::legacy_render::pass_resources::pass_resources::PassResources;
use crate::legacy_render::pass::shadows::depth_reduce::depth_reduce_push_constants::DepthReducePushConstants;
use legacy_render_graph::Pass;
use legacy_render_graph::PassResourceDeclaration;
use legacy_render_graph::PrepareScopes;
use legacy_render_graph::RecordScopes;
use legacy_render_graph::DataResourceScope;
use legacy_render_graph::VirtualBuffer;
use legacy_render_graph::VirtualImage;
use gpu::PipelineLayoutType;
use pipeline_store::ComputePipelineConfig;
use resource_residency::ResRef;
use crate::resource_manifest::shaders;

pub struct DepthReducePass {
    _handle: Arc<ResRef>,

    pipeline: Pipeline,
    pipeline_layout: PipelineLayout,

    depth_image: VirtualImage,

    result_buffer: VirtualBuffer,

    stride: u32,
}

impl DepthReducePass {
    pub fn create(
        resources: &PassResources,
        depth_image: VirtualImage,
        result_buffer: VirtualBuffer,
        stride: u32,
    ) -> Result<Self> {
        let compute_pipeline_config = ComputePipelineConfig {
            shader_name: shaders::DEPTH_REDUCE,
            fn_name: String::from("main"),
            specialization_entries: Vec::new(),
        };

        let _handle = resources.compute_pipeline_provider.acquire_sync(compute_pipeline_config)?;
        let Some(pipeline) = resources.compute_pipeline_provider.with_resource(_handle.id, |pipeline| *pipeline) else {
            bail!("Failed to acquire ComputePipeline for DepthReduce");
        };

        Ok(Self {
            _handle,

            pipeline,
            pipeline_layout: resources.pipeline_layout_registry.get(PipelineLayoutType::General),

            depth_image,

            result_buffer,

            stride: stride.max(1),
        })
    }
}

impl Pass for DepthReducePass {
    type PassData = ();

    fn name(&self) -> String {
        String::from("depth_reduce")
    }

    fn is_enabled(&self, _data_scope: &DataResourceScope) -> bool {
        true
    }

    fn prepare_data(
        &self,
        scopes: &mut PrepareScopes,
        _frame_context: &FrameContext,
    ) -> Result<Self::PassData> {
        self.result_buffer.stage_slice(scopes.buffer, &[DepthReduceResultGPU::default()])?;

        Ok(())
    }

    fn declare_resources(&self, declaration: &mut PassResourceDeclaration) {
        declaration
            .read_image(
                self.depth_image,
                ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .write_buffer(
                self.result_buffer,
                AccessFlags::SHADER_READ | AccessFlags::SHADER_WRITE,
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
        let result_buffer = scopes.buffer.get_physical_buffer(self.result_buffer);

        let depth_descriptor_id = depth_image
            .descriptors
            .full
            .expect("DepthReduce depth image must have a sampled descriptor");

        let depth_width = depth_image.extent.width;
        let depth_height = depth_image.extent.height;

        context.bind_pipeline(PipelineBindPoint::COMPUTE, self.pipeline);

        context.push_constants(
            self.pipeline_layout,
            &DepthReducePushConstants::create(
                result_buffer.range,
                depth_descriptor_id.inner,
                depth_width,
                depth_height,
                self.stride,
            ),
        );

        let strided_width = (depth_width + self.stride - 1) / self.stride;
        let strided_height = (depth_height + self.stride - 1) / self.stride;

        context.dispatch_2d(strided_width, strided_height);

        Ok(())
    }

    fn destroy(self, _resource_factories: &ResourceFactories) -> Result<()> {
        info!("DepthReducePass destroyed");

        Ok(())
    }
}
