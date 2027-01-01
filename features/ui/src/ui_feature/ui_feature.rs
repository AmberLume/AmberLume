use crate::data::ui_timestamps::UiTimestamps;
use crate::push_constants::UiPushConstants;
use crate::resource_manifest::shaders;
use crate::ui_feature::ui_draw::UiDraw;
use crate::ui_feature::ui_draw_mode::UiDrawMode;
use anyhow::Result;
use bytemuck::cast_slice;
use logger::info;
use metric_store::MetricNode;
use math::{Extent2D, Offset2D};
use render::{FrameSnapshot, RenderFormats, UiPaint};
use render_graph::{FeatureContext, Feature, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    BlendConfig, BlendFactor, BlendOp, Buffer, BufferAccess, ColorAttachment, ColorWriteMask, CompareOp, CullMode,
    FrontFace, Image, LoadOp, Pass, Pipeline, PipelineDescription, PipelineStage, PolygonMode, PrimitiveTopology, Rhi,
    SampleCount, SamplerIndex, ShaderStage, StoreOp, TimelineScope, TimestampStage,
};
use utils::{Original, Stopwatch};

pub struct UiFeature<R: Rhi> {
    pipeline: R::Pipeline,

    target: VirtualImage,
    sampler: SamplerIndex,

    vertices: VirtualSlice,
    indices: VirtualSlice,
    draws: VirtualSlice,
    timestamps: VirtualSlice,
}

impl<R: Rhi> UiFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        formats: &RenderFormats,
        reader: &dyn ResourceReader,
        target: VirtualImage,
        sampler: SamplerIndex,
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
        let timestamps = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("ui timestamps");

        info!("UI feature created");

        Ok(Self {
            pipeline,

            target,
            sampler,

            vertices,
            indices,
            draws,
            timestamps,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for UiFeature<R> {
    fn name(&self) -> &'static str {
        "ui feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let frame = &context.snapshot.ui;

        context.metric_scope.push(MetricNode::Count {
            name: "vertices".into(),
            value: frame.vertices.len() as u32,
        });
        context.metric_scope.push(MetricNode::Count {
            name: "indices".into(),
            value: frame.indices.len() as u32,
        });

        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        let written_timestamps = context.readback_scope.get::<UiTimestamps>(self.timestamps);

        timestamps.reserve(size_of::<UiTimestamps>() as u64);

        context.readback_scope.bind(self.timestamps, timestamps);

        if frame.draw_calls.is_empty() {
            return Ok(());
        }

        let records = frame
            .draw_calls
            .iter()
            .map(|draw_call| match draw_call.paint {
                UiPaint::Color => UiDraw {
                    image: 0,
                    mode: UiDrawMode::Color as u32,
                },
                UiPaint::Image { place } => UiDraw {
                    image: place.index,
                    mode: UiDrawMode::Image as u32,
                },
                UiPaint::Text { place } => UiDraw {
                    image: place.index,
                    mode: UiDrawMode::Text as u32,
                },
            })
            .collect::<Vec<_>>();

        let target = context.image_scope.get_physical(self.target);
        let size = target.image().size();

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
            image: target.image(),
            mip: 0,
            load: LoadOp::Load,
            store: StoreOp::Store,
        }];

        context.timeline_scope.write::<UiTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("ui pass");
        let stopwatch = Stopwatch::start();

        let pass = R::Pass::create();

        pass.push_constants(context.command_buffer, &push_constants);
        pass.begin(context.command_buffer, &colors, None);

        pass.set_viewport(context.command_buffer, Offset2D { x: 0, y: 0 }, size, 0.0, 1.0);
        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.bind_index_buffer(context.command_buffer, indices.buffer(), indices.offset());

        for (index, draw_call) in frame.draw_calls.iter().enumerate() {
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
                draw_call.index_count,
                1,
                draw_call.index_offset,
                draw_call.vertex_offset as i32,
                index as u32,
            );
        }

        pass.end(context.command_buffer);

        let execute = stopwatch.stop();

        pass_scope.push(MetricNode::Measurement {
            name: "execute".into(),
            range: execute,
        });

        if let Some(written_timestamps) = written_timestamps {
            let start = context.timeline_scope.milliseconds(written_timestamps.start.value);
            let end = context.timeline_scope.milliseconds(written_timestamps.end.value);

            pass_scope.push(MetricNode::Timestamp {
                name: "gpu execute".into(),
                value: end - start,
            });
        }

        context.timeline_scope.write::<UiTimestamps>(
            context.command_buffer,
            TimestampStage::Bottom,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.end,
        );

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        let Self { pipeline, .. } = *self;

        pipeline.destroy();

        info!("UI feature destroyed");
    }
}
