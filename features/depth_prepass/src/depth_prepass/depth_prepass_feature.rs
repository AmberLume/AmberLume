use crate::push_constants::DepthPrepassPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use gpu_layout::DrawIndexedIndirectCommand;
use logger::info;
use metric_store::MetricNode;
use math::Offset2D;
use render::{FrameSnapshot, RenderFormats};
use render_graph::{FeatureContext, DrawList, Feature, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{Buffer, BufferAccess, ColorWriteMask, CompareOp, CullMode, DepthAttachment, FrontFace, Image, LoadOp, Pass, Pipeline, PipelineDescription, PipelineStage, PolygonMode, PrimitiveTopology, Rhi, SampleCount, ShaderStage, StoreOp};
use utils::{Original, Stopwatch};

pub struct DepthPrepassFeature<R: Rhi> {
    pipeline: R::Pipeline,

    depth: VirtualImage,

    camera: VirtualSlice,
    entities: VirtualSlice,
    positions: VirtualSlice,
    indices: VirtualSlice,
    draw_list: DrawList,
}

impl<R: Rhi> DepthPrepassFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        formats: &RenderFormats,
        reader: &dyn ResourceReader,
        depth: VirtualImage,
        camera: VirtualSlice,
        entities: VirtualSlice,
        positions: VirtualSlice,
        indices: VirtualSlice,
        draw_list: DrawList,
    ) -> Result<Self> {
        let description = PipelineDescription {
            label: "depth prepass".to_string(),

            stages: vec![PipelineStage {
                code: reader.get_resource(shaders::DEPTH_PREPASS.key)?,
                fn_name: "main".to_string(),
                stage: ShaderStage::Vertex,
            }],

            color_formats: vec![],
            depth_format: Some(formats.depth),
            view_mask: 0,

            cull_mode: CullMode::Back,
            polygon_mode: PolygonMode::Fill,
            front_face: FrontFace::CounterClockwise,
            primitive_topology: PrimitiveTopology::TriangleList,

            depth_bias_enable: false,
            depth_bias_constant_factor: 0.0,
            depth_bias_slope_factor: 0.0,

            depth_test: true,
            depth_write: true,
            depth_compare_op: CompareOp::Greater,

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

        info!("Depth prepass feature created");

        Ok(Self {
            pipeline,

            depth,

            camera,
            entities,
            positions,
            indices,
            draw_list,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for DepthPrepassFeature<R> {
    fn name(&self) -> &'static str {
        "depth prepass feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let depth = context.image_scope.get_physical(self.depth);
        let size = depth.size();

        let camera = context.buffer_slice_scope.get_physical(self.camera);
        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let draw_submeshes = context.buffer_slice_scope.get_physical(self.draw_list.draw_submeshes);
        let positions = context.buffer_slice_scope.get_physical(self.positions);
        let indices = context.buffer_slice_scope.get_physical(self.indices);
        let commands = context.buffer_slice_scope.get_physical(self.draw_list.commands);
        let draw_count = context.buffer_slice_scope.get_physical(self.draw_list.draw_count);

        let max_draw_count = (commands.size() / size_of::<DrawIndexedIndirectCommand>() as u64) as u32;

        commands.buffer().access(context.command_buffer, commands.offset(), commands.size(), BufferAccess::IndirectRead);
        draw_count.buffer().access(context.command_buffer, draw_count.offset(), draw_count.size(), BufferAccess::IndirectRead);
        indices.buffer().access(context.command_buffer, indices.offset(), indices.size(), BufferAccess::IndexRead);

        let push_constants = DepthPrepassPushConstants {
            camera,

            entities,
            draw_submeshes,
            positions,
        };

        let depth = DepthAttachment {
            image: depth,
            load: LoadOp::Clear(0.0),
            store: StoreOp::Store,
        };

        let mut pass_scope = context.metric_scope.open_scope("depth pass");
        let stopwatch = Stopwatch::start();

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

        let execute = stopwatch.stop();

        pass_scope.push(MetricNode::Measurement {
            name: "execute".into(),
            range: execute,
        });

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        self.pipeline.destroy();

        info!("Depth prepass feature destroyed");
    }
}
