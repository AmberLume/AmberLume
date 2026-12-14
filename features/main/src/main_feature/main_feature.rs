use crate::main_feature::main_push_constants::MainPushConstants;
use crate::resource_manifest::shaders;
use anyhow::Result;
use gpu_layout::DrawIndexedIndirectCommand;
use logger::info;
use math::Offset2D;
use render::{FrameSnapshot, RenderFormats};
use render_graph::{Context, DrawList, Feature, VirtualImage, VirtualSlice};
use resources::ResourceReader;
use rhi::{
    Buffer, BufferAccess, ColorAttachment, ColorWriteMask, CompareOp, CullMode, DepthAttachment,
    FrontFace, Image, LoadOp, Pass, Pipeline, PipelineDescription, PipelineStage,
    PolygonMode, PrimitiveTopology, Rhi, SampleCount, SamplerIndex, ShaderStage, StoreOp,
};
use utils::Original;

pub struct MainFeature<R: Rhi> {
    pipeline: R::Pipeline,

    target: VirtualImage,
    depth: VirtualImage,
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
}

impl<R: Rhi> MainFeature<R> {
    pub fn create(
        device: &Original<R::Device>,
        formats: &RenderFormats,
        reader: &dyn ResourceReader,
        target: VirtualImage,
        depth: VirtualImage,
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

        info!("Main feature created");

        Ok(Self {
            pipeline,

            target,
            depth,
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
            draw_list,
        })
    }
}

impl<R: Rhi> Feature<R, FrameSnapshot> for MainFeature<R> {
    fn execute(&mut self, context: &mut Context<'_, R, FrameSnapshot>) -> Result<()> {
        let target = context.image_scope.get_physical(self.target);
        let depth = context.image_scope.get_physical(self.depth);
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

        let max_draw_count =
            (commands.size() / size_of::<DrawIndexedIndirectCommand>() as u64) as u32;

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
        camera.buffer().access(
            context.command_buffer,
            camera.offset(),
            camera.size(),
            BufferAccess::GraphicsRead,
        );
        scene.buffer().access(
            context.command_buffer,
            scene.offset(),
            scene.size(),
            BufferAccess::GraphicsRead,
        );
        draw_submeshes.buffer().access(
            context.command_buffer,
            draw_submeshes.offset(),
            draw_submeshes.size(),
            BufferAccess::GraphicsRead,
        );
        entities.buffer().access(
            context.command_buffer,
            entities.offset(),
            entities.size(),
            BufferAccess::GraphicsRead,
        );
        submeshes.buffer().access(
            context.command_buffer,
            submeshes.offset(),
            submeshes.size(),
            BufferAccess::GraphicsRead,
        );
        materials.buffer().access(
            context.command_buffer,
            materials.offset(),
            materials.size(),
            BufferAccess::GraphicsRead,
        );
        positions.buffer().access(
            context.command_buffer,
            positions.offset(),
            positions.size(),
            BufferAccess::GraphicsRead,
        );
        normal_tangents.buffer().access(
            context.command_buffer,
            normal_tangents.offset(),
            normal_tangents.size(),
            BufferAccess::GraphicsRead,
        );
        uvs.buffer().access(
            context.command_buffer,
            uvs.offset(),
            uvs.size(),
            BufferAccess::GraphicsRead,
        );
        indices.buffer().access(
            context.command_buffer,
            indices.offset(),
            indices.size(),
            BufferAccess::IndexRead,
        );

        let push_constants = MainPushConstants {
            camera: camera.buffer().address() + camera.offset(),
            scene: scene.buffer().address() + scene.offset(),

            entities: entities.buffer().address() + entities.offset(),
            draw_submeshes: draw_submeshes.buffer().address() + draw_submeshes.offset(),
            submeshes: submeshes.buffer().address() + submeshes.offset(),
            materials: materials.buffer().address() + materials.offset(),
            positions: positions.buffer().address() + positions.offset(),
            normal_tangents: normal_tangents.buffer().address() + normal_tangents.offset(),
            uvs: uvs.buffer().address() + uvs.offset(),

            sampler: self.sampler.index,

            _pad0: [0; 13],
        };

        let colors = [ColorAttachment {
            image: target,
            mip: 0,
            load: LoadOp::Load,
            store: StoreOp::Store,
        }];

        let depth = DepthAttachment {
            image: depth,
            load: LoadOp::Load,
            store: StoreOp::DontCare,
        };

        let pass = R::Pass::begin(context.command_buffer, &colors, Some(depth));

        pass.set_viewport(
            context.command_buffer,
            Offset2D { x: 0, y: 0 },
            size,
            0.0,
            1.0,
        );
        pass.set_scissor(context.command_buffer, Offset2D { x: 0, y: 0 }, size);
        pass.bind_pipeline(context.command_buffer, &self.pipeline);
        pass.push_constants(context.command_buffer, &push_constants);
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

        Ok(())
    }

    fn destroy(self: Box<Self>) {
        self.pipeline.destroy();

        info!("Main feature destroyed");
    }
}
