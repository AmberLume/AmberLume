use legacy_render_graph::VirtualData;
use legacy_render_graph::Pass;
use legacy_render_graph::FrameContext;
use crate::legacy_render::pass_resources::pass_resources::PassResources;
use anyhow::{bail, Result};
use ash::vk::{Offset2D, Extent2D, AccessFlags, Format, ImageLayout, Pipeline, PipelineBindPoint, PipelineLayout, PipelineStageFlags};
use std::collections::HashMap;
use std::sync::Arc;
use logger::info;
use gpu::ResourceFactories;
use crate::legacy_render::pass::ui::render_mode::RenderMode;
use crate::legacy_render::pass::ui::yakui_push_constants::YakuiPushConstants;
use crate::resource_manifest::shaders;
use render::{UiDrawLayer, UiFrame, UiImageId};
use legacy_render_graph::PassResourceDeclaration;
use legacy_render_graph::PrepareScopes;
use legacy_render_graph::RecordScopes;
use legacy_render_graph::DataResourceScope;
use legacy_render_graph::{ColorTarget, RenderTargets};
use legacy_render_graph::VirtualBuffer;
use legacy_render_graph::VirtualImage;
use resource_residency::ResRef;
use gpu::PipelineLayoutType;
use pipeline_store::BlendConfig;
use pipeline_store::PipelineConfig;
use pipeline_store::PipelineStageConfig;
use gpu::BufferRange;

pub struct UiPass {
    _handle: Arc<ResRef>,
    
    pipeline: Pipeline,
    pipeline_layout: PipelineLayout,

    ui_frame: VirtualData<UiFrame>,
    ui_textures: VirtualData<HashMap<UiImageId, u32>>,

    target_image: VirtualImage,

    ui_index_buffer: VirtualBuffer,
    ui_vertex_buffer: VirtualBuffer,
}

impl UiPass {
    pub fn create(
        resources: &PassResources,
        ui_index_buffer: VirtualBuffer,
        ui_vertex_buffer: VirtualBuffer,
        color_format: Format,
        target_image: VirtualImage,
        ui_frame: VirtualData<UiFrame>,
        ui_textures: VirtualData<HashMap<UiImageId, u32>>,
    ) -> Result<Self> {
        let pipeline_config = PipelineConfig {
            label: "ui".to_string(),
            stages: vec![
                PipelineStageConfig::vertex(shaders::YAKUI),
                PipelineStageConfig::fragment(shaders::YAKUI),
            ],
            color_formats: vec![color_format],
            blend_enabled: true,
            color_blend: Some(BlendConfig::premultiplied_alpha()),
            alpha_blend: Some(BlendConfig::premultiplied_alpha()),
            ..PipelineConfig::fullscreen()
        };

        let _handle = resources.pipeline_provider.acquire_sync(pipeline_config)?;
        let Some(pipeline) = resources.pipeline_provider.with_resource(_handle.id, |pipeline| *pipeline) else {
            bail!("Failed to acquire Pipeline");
        };

        Ok(Self {
            _handle,

            pipeline,
            pipeline_layout: resources.pipeline_layout_registry.get(PipelineLayoutType::General),

            ui_frame,
            ui_textures,

            target_image,

            ui_index_buffer,
            ui_vertex_buffer,
        })
    }
}

pub struct UiRenderPassData {
    indices: BufferRange,
    vertices: BufferRange,

    ui_draw_layers: Vec<UiDrawLayer>,
    texture_indices: HashMap<UiImageId, u32>,
}

impl Pass for UiPass {
    type PassData = UiRenderPassData;

    fn name(&self) -> String {
        String::from("ui")
    }
    
    fn is_enabled(&self, _data_scope: &DataResourceScope) -> bool {
        true
    }

    fn prepare_data(
        &self,
        scopes: &mut PrepareScopes,
        _frame_context: &FrameContext,
    ) -> Result<Self::PassData> {
        let ui_frame = scopes.data.get(self.ui_frame);

        self.ui_index_buffer.stage_slice(scopes.buffer, &ui_frame.indices)?;
        self.ui_vertex_buffer.stage_slice(scopes.buffer, &ui_frame.vertices)?;

        let indices = scopes.buffer.get_physical_buffer(self.ui_index_buffer);
        let vertices = scopes.buffer.get_physical_buffer(self.ui_vertex_buffer);

        Ok(UiRenderPassData {
            indices: indices.range,
            vertices: vertices.range,

            ui_draw_layers: ui_frame.draw_layers.clone(),
            texture_indices: scopes.data.get(self.ui_textures).clone(),
        })
    }

    fn declare_resources(&self, declaration: &mut PassResourceDeclaration) {
        declaration
            .consume(self.ui_frame)
            .consume(self.ui_textures)
            .write_buffer(
                self.ui_index_buffer,
                AccessFlags::HOST_WRITE,
                PipelineStageFlags::HOST,
            )
            .write_buffer(
                self.ui_vertex_buffer,
                AccessFlags::HOST_WRITE,
                PipelineStageFlags::HOST,
            )
            .read_buffer(
                self.ui_index_buffer,
                AccessFlags::INDEX_READ,
                PipelineStageFlags::VERTEX_INPUT,
            )
            .read_buffer(
                self.ui_vertex_buffer,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::VERTEX_SHADER,
            )
            .read_image(
                self.target_image,
                ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                AccessFlags::COLOR_ATTACHMENT_READ,
                PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            )
            .write_image(
                self.target_image,
                ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                AccessFlags::COLOR_ATTACHMENT_WRITE,
                PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            );
    }

    fn render_targets(&self) -> Option<RenderTargets> {
        Some(RenderTargets {
            color: vec![ColorTarget { image: self.target_image, mip: None, clear: None }],
            depth: None,
            view_mask: 0,
        })
    }

    fn record_commands(
        &self,
        context: &FrameContext,
        scopes: &RecordScopes,
        data: Self::PassData,
    ) -> Result<()> {
        let target_image = scopes.image.get_physical_image(self.target_image);

        context.bind_pipeline(PipelineBindPoint::GRAPHICS, self.pipeline);

        context.bind_index_buffer(data.indices);

        data.ui_draw_layers.iter().for_each(|draw_layer| {
            draw_layer.draw_calls.iter().for_each(|draw_call| {
                if let Some(clip_area) = &draw_call.clip {
                    context.set_scissor(
                        Offset2D { x: clip_area.position[0], y: clip_area.position[1] },
                        Extent2D { width: clip_area.size[0], height: clip_area.size[1] },
                    );
                } else {
                    context.set_scissor(Offset2D { x: 0, y: 0 }, target_image.extent);
                }

                let texture_index = draw_call
                    .image
                    .and_then(|image| data.texture_indices.get(&image).copied());

                let (texture_index, render_mode) = match texture_index {
                    Some(texture_index) => (texture_index, RenderMode::Texture),
                    None => (0, RenderMode::Solid),
                };

                context.push_constants(
                    self.pipeline_layout,
                    &YakuiPushConstants::create(
                        data.vertices,
                        texture_index,
                        render_mode as u32,
                    ),
                );

                context.draw_indexed(
                    draw_call.index_count,
                    draw_call.index_offset,
                    draw_call.vertex_offset,
                );
            });
        });

        Ok(())
    }
    
    fn destroy(self, _resource_factories: &ResourceFactories) -> Result<()> {
        info!("UiPass destroyed");

        Ok(())
    }
}
