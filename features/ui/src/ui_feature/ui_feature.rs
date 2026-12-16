use crate::push_constants::UiPushConstants;
use crate::resource_manifest::shaders;
use crate::ui_feature::pixel_upload::PixelUpload;
use crate::ui_feature::retired_image::RetiredImage;
use crate::ui_feature::ui_draw::UiDraw;
use crate::ui_feature::ui_draw_mode::UiDrawMode;
use crate::ui_feature::ui_image::UiImage;
use anyhow::Result;
use bytemuck::cast_slice;
use logger::info;
use math::{Extent2D, Offset2D};
use render::{FrameSnapshot, RenderFormats, UiImageChange, UiImageId};
use render_graph::{Context, Feature, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    Bindless, BlendConfig, BlendFactor, BlendOp, Buffer, BufferAccess, ColorAttachment, ColorWriteMask, CompareOp,
    CullMode, FrontFace, Image, ImageAccess, ImageDescription, ImageUsage, LoadOp, Pass, Pipeline,
    PipelineDescription, PipelineStage, PolygonMode, PrimitiveTopology, Rhi, SampleCount, SampledImageIndex,
    SamplerIndex, ShaderStage, StoreOp,
};
use std::collections::HashMap;
use utils::{Duplicate, Original};

const PIXEL_ALIGNMENT: u64 = 16;

pub struct UiFeature<R: Rhi> {
    pipeline: R::Pipeline,

    device: Duplicate<R::Device>,
    bindless: Duplicate<R::Bindless>,
    frames_in_flight: u32,

    target: VirtualImage,
    sampler: SamplerIndex,

    vertices: VirtualSlice,
    indices: VirtualSlice,
    draws: VirtualSlice,
    pixels: VirtualSlice,

    images: HashMap<UiImageId, UiImage<R>>,
    retired: Vec<RetiredImage<R>>,
    free_places: Vec<SampledImageIndex>,
    next_place: u32,
}

impl<R: Rhi> UiFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        bindless: &Original<R::Bindless>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        frames_in_flight: u32,
        formats: &RenderFormats,
        reader: &dyn ResourceReader,
        target: VirtualImage,
        sampler: SamplerIndex,
        first_place: SampledImageIndex,
    ) -> Result<Self> {
        let code = reader.get_resource(shaders::UI.key)?;

        let premultiplied_alpha = BlendConfig {
            blend_op: BlendOp::Add,
            src_blend: BlendFactor::One,
            dst_blend: BlendFactor::OneMinusSrcAlpha,
        };

        let description = PipelineDescription {
            label: "ui".to_string(),

            stages: vec![
                PipelineStage {
                    code,
                    fn_name: "main".to_string(),
                    stage: ShaderStage::Vertex,
                },
                PipelineStage {
                    code,
                    fn_name: "main".to_string(),
                    stage: ShaderStage::Fragment,
                },
            ],

            color_formats: vec![formats.target],
            depth_format: None,
            view_mask: 0,

            cull_mode: CullMode::None,
            polygon_mode: PolygonMode::Fill,
            front_face: FrontFace::CounterClockwise,
            primitive_topology: PrimitiveTopology::TriangleList,

            depth_bias_enable: false,
            depth_bias_constant_factor: 0.0,
            depth_bias_slope_factor: 0.0,

            depth_test: false,
            depth_write: false,
            depth_compare_op: CompareOp::Always,

            msaa_samples: SampleCount::One,

            blend_enabled: true,
            color_blend: Some(premultiplied_alpha),
            alpha_blend: Some(premultiplied_alpha),
            color_write_mask: ColorWriteMask {
                red: true,
                green: true,
                blue: true,
                alpha: true,
            },
        };

        let pipeline = R::Pipeline::create(device, description)?;

        let vertices = render_graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("ui vertices");
        let indices = render_graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("ui indices");
        let draws = render_graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("ui draws");
        let pixels = render_graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("ui pixels");

        info!("UI feature created");

        Ok(Self {
            pipeline,

            device: device.duplicate("ui feature"),
            bindless: bindless.duplicate("ui feature"),
            frames_in_flight,

            target,
            sampler,

            vertices,
            indices,
            draws,
            pixels,

            images: HashMap::new(),
            retired: Vec::new(),
            free_places: Vec::new(),
            next_place: first_place.index,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for UiFeature<R> {
    fn execute(&mut self, context: &mut Context<'_, R, FrameSnapshot>) -> Result<()> {
        let snapshot = context.snapshot;
        let frame = &snapshot.ui;
        let frames_in_flight = self.frames_in_flight as u64;

        for retired in self.retired.extract_if(.., |retired| snapshot.frame_number >= retired.frame_number + frames_in_flight) {
            retired.image.image.destroy();

            self.free_places.push(retired.image.place);
        }

        let mut uploads = Vec::new();
        let mut pixels_size: u64 = 0;

        for change in &frame.image_changes {
            match change {
                UiImageChange::Write { id, size, format, pixels } => {
                    let reused = self
                        .images
                        .get(id)
                        .is_some_and(|image| image.image.size() == *size && image.image.format() == *format);

                    if !reused {
                        let place = self.free_places.pop().unwrap_or_else(|| {
                            let place = SampledImageIndex { index: self.next_place };

                            self.next_place += 1;

                            place
                        });

                        let description = ImageDescription {
                            format: *format,
                            extent: *size,
                            usage: ImageUsage {
                                color_attachment: false,
                                depth_attachment: false,
                                copy_destination: true,
                                upload: false,
                                sampled: true,
                                storage: false,
                            },
                            mip_levels: 1,
                            array_layers: 1,
                        };

                        let image = R::Image::create(&self.device, description, &format!("ui image {}", id.index))?;

                        self.bindless.bind_sampled(&image, place);

                        if let Some(image) = self.images.insert(*id, UiImage { image, place }) {
                            self.retired.push(RetiredImage {
                                image,
                                frame_number: snapshot.frame_number,
                            });
                        }
                    }

                    let offset = pixels_size.next_multiple_of(PIXEL_ALIGNMENT);

                    pixels_size = offset + pixels.len() as u64;

                    uploads.push(PixelUpload {
                        id: *id,
                        offset,
                        rows: size.height,
                        pixels,
                    });
                }
                UiImageChange::Remove { id } => {
                    if let Some(image) = self.images.remove(id) {
                        self.retired.push(RetiredImage {
                            image,
                            frame_number: snapshot.frame_number,
                        });
                    }
                }
            }
        }

        if !uploads.is_empty() {
            let pixels = context.buffer_slice_scope.get_physical(self.pixels);

            pixels.reserve(pixels_size);

            for upload in &uploads {
                let Some(image) = self.images.get(&upload.id) else {
                    continue;
                };

                pixels.buffer().write(pixels.offset() + upload.offset, upload.pixels);
                pixels.buffer().copy_to_image(
                    context.command_buffer,
                    pixels.offset() + upload.offset,
                    &image.image,
                    0,
                    0..upload.rows,
                );

                image.image.access(context.command_buffer, ImageAccess::GraphicsRead);
            }
        }

        let draw_calls = frame
            .draw_layers
            .iter()
            .flat_map(|layer| &layer.draw_calls)
            .collect::<Vec<_>>();

        if draw_calls.is_empty() {
            return Ok(());
        }

        let records = draw_calls
            .iter()
            .map(|draw_call| match draw_call.image.and_then(|image| self.images.get(&image)) {
                Some(image) => UiDraw {
                    image: image.place.index,
                    mode: UiDrawMode::Texture as u32,
                },
                None => UiDraw {
                    image: 0,
                    mode: UiDrawMode::Solid as u32,
                },
            })
            .collect::<Vec<_>>();

        let target = context.image_scope.get_physical(self.target);
        let size = target.size();

        let vertices = context.buffer_slice_scope.get_physical(self.vertices);
        let indices = context.buffer_slice_scope.get_physical(self.indices);
        let draws = context.buffer_slice_scope.get_physical(self.draws);

        vertices.write(cast_slice(&frame.vertices));
        indices.write(cast_slice(&frame.indices));
        draws.write(cast_slice(&records));

        indices.buffer().access(context.command_buffer, indices.offset(), indices.size(), BufferAccess::IndexRead);

        let push_constants = UiPushConstants {
            vertices,
            draws,

            sampler: self.sampler.index,
        };

        let colors = [ColorAttachment {
            image: target,
            mip: 0,
            load: LoadOp::Load,
            store: StoreOp::Store,
        }];

        let pass = R::Pass::create();

        pass.push_constants(context.command_buffer, &push_constants);
        pass.begin(context.command_buffer, &colors, None);

        pass.set_viewport(context.command_buffer, Offset2D { x: 0, y: 0 }, size, 0.0, 1.0);
        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.bind_index_buffer(context.command_buffer, indices.buffer(), indices.offset());

        for (index, draw_call) in draw_calls.iter().enumerate() {
            match draw_call.clip {
                Some(clip) => pass.set_scissor(
                    context.command_buffer,
                    Offset2D { x: clip.position[0], y: clip.position[1] },
                    Extent2D { width: clip.size[0], height: clip.size[1] },
                ),
                None => pass.set_scissor(context.command_buffer, Offset2D { x: 0, y: 0 }, size),
            }

            pass.draw_indexed(
                context.command_buffer,
                draw_call.index_count as u32,
                1,
                draw_call.index_offset as u32,
                draw_call.vertex_offset as i32,
                index as u32,
            );
        }

        pass.end(context.command_buffer);

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        let Self { pipeline, images, retired, .. } = *self;

        for image in images.into_values() {
            image.image.destroy();
        }

        for retired in retired {
            retired.image.image.destroy();
        }

        pipeline.destroy();

        info!("UI feature destroyed");
    }
}
