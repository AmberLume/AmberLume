use crate::data::main_timestamps::MainTimestamps;
use crate::push_constants::MainPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use gpu_layout::DrawIndexedIndirectCommand;
use logger::info;
use metric_store::MetricNode;
use math::Offset2D;
use render::{FrameSnapshot, RenderFormats};
use render_graph::{FeatureContext, DrawList, Feature, Graph, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    Buffer, BufferAccess, ColorAttachment, ColorWriteMask, CompareOp, CullMode, DepthAttachment,
    FrontFace, ImageAccess, LoadOp, Pass, Pipeline, PipelineDescription, PipelineStage,
    PolygonMode, PrimitiveTopology, Rhi, SampleCount, SamplerIndex, ShaderStage, StoreOp,
    TimelineScope, TimestampStage,
};
use utils::{Original, Stopwatch};

pub struct MainFeature<R: Rhi> {
    pipeline: R::Pipeline,

    target: VirtualImage,
    depth: VirtualImage,
    shadow: VirtualImage,
    sampler: SamplerIndex,

    camera: VirtualSlice,
    scene: VirtualSlice,
    entities: VirtualSlice,
    submeshes: VirtualSlice,
    materials: VirtualSlice,
    positions: VirtualSlice,
    normal_tangents: VirtualSlice,
    uvs: VirtualSlice,
    indices: VirtualSlice,
    timestamps: VirtualSlice,
    draw_list: DrawList,
}

impl<R: Rhi> MainFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        render_graph: &mut Graph<R, FrameSnapshot>,
        formats: &RenderFormats,
        reader: &dyn ResourceReader,
        target: VirtualImage,
        depth: VirtualImage,
        shadow: VirtualImage,
        sampler: SamplerIndex,
        camera: VirtualSlice,
        scene: VirtualSlice,
        entities: VirtualSlice,
        submeshes: VirtualSlice,
        materials: VirtualSlice,
        positions: VirtualSlice,
        normal_tangents: VirtualSlice,
        uvs: VirtualSlice,
        indices: VirtualSlice,
        draw_list: DrawList,
    ) -> Result<Self> {
        let code = reader.get_resource(shaders::MAIN.key)?;

        let description = PipelineDescription {
            label: "main".to_string(),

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
            depth_write: false,
            depth_compare_op: CompareOp::GreaterOrEqual,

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

        let timestamps = render_graph
            .buffer_slice_scope()
            .get_gpu_to_cpu_placeholder("main timestamps");

        info!("Main feature created");

        Ok(Self {
            pipeline,

            target,
            depth,
            shadow,
            sampler,

            camera,
            scene,
            entities,
            submeshes,
            materials,
            positions,
            normal_tangents,
            uvs,
            indices,
            timestamps,
            draw_list,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for MainFeature<R> {
    fn name(&self) -> &'static str {
        "main feature"
    }

    fn execute(&mut self, context: &mut FeatureContext<'_, R, FrameSnapshot>) -> Result<()> {
        let target = context.image_scope.get_physical(self.target);
        let depth = context.image_scope.get_physical(self.depth);
        let shadow = context.image_scope.get_physical(self.shadow);
        let size = target.size();

        let camera = context.buffer_slice_scope.get_physical(self.camera);
        let scene = context.buffer_slice_scope.get_physical(self.scene);
        let entities = context.buffer_slice_scope.get_physical(self.entities);
        let draw_submeshes = context
            .buffer_slice_scope
            .get_physical(self.draw_list.draw_submeshes);
        let submeshes = context.buffer_slice_scope.get_physical(self.submeshes);
        let materials = context.buffer_slice_scope.get_physical(self.materials);
        let positions = context.buffer_slice_scope.get_physical(self.positions);
        let normal_tangents = context.buffer_slice_scope.get_physical(self.normal_tangents);
        let uvs = context.buffer_slice_scope.get_physical(self.uvs);
        let indices = context.buffer_slice_scope.get_physical(self.indices);
        let commands = context
            .buffer_slice_scope
            .get_physical(self.draw_list.commands);
        let draw_count = context
            .buffer_slice_scope
            .get_physical(self.draw_list.draw_count);
        let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

        let written_timestamps = context.readback_scope.get::<MainTimestamps>(self.timestamps);

        let max_draw_count =
            (commands.size() / size_of::<DrawIndexedIndirectCommand>() as u64) as u32;

        timestamps.reserve(size_of::<MainTimestamps>() as u64);

        context.readback_scope.bind(self.timestamps, timestamps);

        commands.buffer().access(
            context.command_buffer,
            commands.offset(),
            commands.size(),
            BufferAccess::IndirectRead,
        );
        draw_count.buffer().access(
            context.command_buffer,
            draw_count.offset(),
            draw_count.size(),
            BufferAccess::IndirectRead,
        );
        indices.buffer().access(
            context.command_buffer,
            indices.offset(),
            indices.size(),
            BufferAccess::IndexRead,
        );
        shadow.access(context.command_buffer, ImageAccess::GraphicsRead);

        let push_constants = MainPushConstants {
            camera,
            scene,

            entities,
            draw_submeshes,
            submeshes,
            materials,
            positions,
            normal_tangents,
            uvs,

            shadow: shadow.sampled().index,
            sampler: self.sampler.index,
        };

        let colors = [ColorAttachment {
            layer: &target.layers()[0],
            load: LoadOp::Load,
            store: StoreOp::Store,
        }];

        let depth = DepthAttachment {
            layer: &depth.layers()[0],
            load: LoadOp::Load,
            store: StoreOp::DontCare,
        };

        context.timeline_scope.write::<MainTimestamps>(
            context.command_buffer,
            TimestampStage::Top,
            timestamps.buffer(),
            timestamps.offset(),
            |timestamps| &timestamps.start,
        );

        let mut pass_scope = context.metric_scope.open_scope("main pass");
        let stopwatch = Stopwatch::start();

        let pass = R::Pass::create();

        pass.push_constants(context.command_buffer, &push_constants);
        pass.begin(context.command_buffer, &colors, Some(depth));

        pass.set_viewport(
            context.command_buffer,
            Offset2D { x: 0, y: 0 },
            size,
            0.0,
            1.0,
        );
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

        if let Some(written_timestamps) = written_timestamps {
            let start = context.timeline_scope.milliseconds(written_timestamps.start.value);
            let end = context.timeline_scope.milliseconds(written_timestamps.end.value);

            pass_scope.push(MetricNode::Timestamp {
                name: "gpu execute".into(),
                value: end - start,
            });
        }

        context.timeline_scope.write::<MainTimestamps>(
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

        info!("Main feature destroyed");
    }
}
