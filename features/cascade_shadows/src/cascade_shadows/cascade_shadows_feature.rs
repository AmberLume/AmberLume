use crate::data::cascade_shadows_timestamps::CascadeShadowsTimestamps;
use crate::push_constants::CascadeShadowsPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use gpu_layout::DrawIndexedIndirectCommand;
use logger::info;
use math::Offset2D;
use metric_store::MetricNode;
use render::{FrameSnapshot, RenderFormats};
use render_graph::{DrawList, Feature, FeatureContext, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    Buffer, BufferAccess, ColorWriteMask, CompareOp, CullMode, DepthAttachment, FrontFace, Image, LoadOp, Pass,
    Pipeline, PipelineDescription, PipelineStage, PolygonMode, PrimitiveTopology, Rhi, SampleCount, ShaderStage,
    StoreOp, TimelineScope, TimestampStage,
};
use utils::{Original, Stopwatch};

pub struct CascadeShadowsFeature<R: Rhi> {
    pipeline: R::Pipeline,

    shadow_maps: Vec<VirtualImage>,

    entities: VirtualSlice,
    positions: VirtualSlice,
    indices: VirtualSlice,
    cascades: VirtualSlice,
    timestamps: VirtualSlice,
    draw_lists: Vec<DrawList>,
}

impl<R: Rhi> CascadeShadowsFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        formats: &RenderFormats,
        reader: &dyn ResourceReader,
        shadow_maps: Vec<VirtualImage>,
        entities: VirtualSlice,
        positions: VirtualSlice,
        indices: VirtualSlice,
        cascades: VirtualSlice,
        draw_lists: Vec<DrawList>,
    ) -> Result<Self> {
        let description = PipelineDescription {
            label: "cascade shadows".to_string(),

            stages: vec![PipelineStage {
                code: reader.get_resource(shaders::CASCADE_SHADOWS.key)?,
                fn_name: "main".to_string(),
                stage: ShaderStage::Vertex,
            }],

            color_formats: vec![],
            depth_format: Some(formats.shadow_map),
            view_mask: 0,

            cull_mode: CullMode::Back,
            polygon_mode: PolygonMode::Fill,
            front_face: FrontFace::CounterClockwise,
            primitive_topology: PrimitiveTopology::TriangleList,

            depth_bias_enable: true,
            depth_bias_constant_factor: 1.5,
            depth_bias_slope_factor: 2.0,

            depth_test: true,
            depth_write: true,
            depth_compare_op: CompareOp::LessOrEqual,

            msaa_samples: SampleCount::One,

            blend_enabled: false,
            color_blend: None,
            alpha_blend: None,
            color_write_mask: ColorWriteMask {
                red: true,
                green: true,
                blue: true,
                alpha: true,
            },
        };

        let pipeline = R::Pipeline::create(device, description)?;

        let timestamps = render_graph.buffer_slice_scope().get_gpu_to_cpu_placeholder("cascade shadows timestamps");

        info!("Cascade shadows feature created");

        Ok(Self {
            pipeline,

            shadow_maps,

            entities,
            positions,
            indices,
            cascades,
            timestamps,
            draw_lists,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for CascadeShadowsFeature<R> {
    fn name(&self) -> &'static str {
        "cascade shadows feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let positions = context.buffer_slice_scope.get_physical(self.positions);
        let indices = context.buffer_slice_scope.get_physical(self.indices);
        let cascades = context.buffer_slice_scope.get_physical(self.cascades);
        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        let written_timestamps = context.readback_scope.get::<CascadeShadowsTimestamps>(self.timestamps);

        timestamps.reserve(size_of::<CascadeShadowsTimestamps>() as u64);

        context.readback_scope.bind(self.timestamps, timestamps);

        indices.buffer().access(context.command_buffer, indices.offset(), indices.size(), BufferAccess::IndexRead);

        context.timeline_scope.write::<CascadeShadowsTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("cascade shadows pass");
        let stopwatch = Stopwatch::start();

        for (cascade_index, (shadow_map, draw_list)) in self.shadow_maps.iter().zip(&self.draw_lists).enumerate() {
            let shadow_map = context.image_scope.get_physical(*shadow_map);
            let size = shadow_map.image().size();

            let draw_submeshes = context.buffer_slice_scope.get_physical(draw_list.draw_submeshes);
            let commands = context.buffer_slice_scope.get_physical(draw_list.commands);
            let draw_count = context.buffer_slice_scope.get_physical(draw_list.draw_count);

            let max_draw_count = (commands.size() / size_of::<DrawIndexedIndirectCommand>() as u64) as u32;

            commands.buffer().access(context.command_buffer, commands.offset(), commands.size(), BufferAccess::IndirectRead);
            draw_count.buffer().access(context.command_buffer, draw_count.offset(), draw_count.size(), BufferAccess::IndirectRead);

            let push_constants = CascadeShadowsPushConstants {
                draw_submeshes,
                entities,
                positions,
                cascades,

                cascade_index: cascade_index as u32,
            };

            let depth = DepthAttachment {
                image: shadow_map.image(),
                load: LoadOp::Clear(1.0),
                store: StoreOp::Store,
            };

            let pass = R::Pass::create();

            pass.push_constants(context.command_buffer, &push_constants);
            pass.begin(context.command_buffer, &[], Some(depth));

            pass.set_viewport(context.command_buffer, Offset2D { x: 0, y: 0 }, size, 0.0, 1.0);
            pass.set_scissor(context.command_buffer, Offset2D { x: 0, y: 0 }, size);
            pass.bind_pipeline(context.command_buffer, &self.pipeline);
            pass.bind_index_buffer(context.command_buffer, indices.buffer(), indices.offset());
            pass.draw_indexed_indirect_count(
                context.command_buffer,
                commands.buffer(),
                commands.offset(),
                draw_count.buffer(),
                draw_count.offset(),
                max_draw_count,
            );
            pass.end(context.command_buffer);
        }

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

        context.timeline_scope.write::<CascadeShadowsTimestamps>(
            context.command_buffer,
            TimestampStage::Bottom,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.end,
        );

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        self.pipeline.destroy();

        info!("Cascade shadows feature destroyed");
    }
}
