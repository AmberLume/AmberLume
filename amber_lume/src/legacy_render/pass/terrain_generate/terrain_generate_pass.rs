use crate::legacy_render::pass::terrain_generate::gpu::terrain_generate_request_gpu::TerrainGenerateRequestGPU;
use crate::legacy_render::pass_resources::pass_resources::PassResources;
use crate::legacy_render::pass::terrain_generate::terrain_generate_push_constants::TerrainGeneratePushConstants;
use crate::resource_manifest::shaders;
use anyhow::{bail, Result};
use ash::vk::{AccessFlags, Pipeline, PipelineBindPoint, PipelineLayout, PipelineStageFlags};
use gpu::PipelineLayoutType;
use gpu::ResourceFactories;
use pipeline_store::ComputePipelineConfig;
use legacy_render_graph::PrepareScopes;
use legacy_render_graph::RecordScopes;
use legacy_render_graph::DataResourceScope;
use legacy_render_graph::FrameContext;
use legacy_render_graph::Pass;
use legacy_render_graph::PassResourceDeclaration;
use legacy_render_graph::VirtualBuffer;
use legacy_render_graph::VirtualData;
use render_snapshot::TerrainFrame;
use resource_residency::ResRef;
use std::sync::Arc;
use terrain::ChunkGeometry;
use logger::info;

pub struct TerrainGeneratePass {
    _handle: Arc<ResRef>,

    pipeline: Pipeline,
    pipeline_layout: PipelineLayout,

    terrain_frame: VirtualData<TerrainFrame>,

    terrain_generate_request: VirtualBuffer,
    terrain_height: VirtualBuffer,
    mesh_buffer: VirtualBuffer,
    submesh_buffer: VirtualBuffer,
    vertex_position_buffer: VirtualBuffer,
    vertex_normal_tangent_buffer: VirtualBuffer,
}

impl TerrainGeneratePass {
    pub fn create(
        resources: &PassResources,
        terrain_generate_request: VirtualBuffer,
        terrain_height: VirtualBuffer,
        terrain_frame: VirtualData<TerrainFrame>,
    ) -> Result<Self> {
        let compute_pipeline_config = ComputePipelineConfig {
            shader_name: shaders::TERRAIN_GENERATE,
            fn_name: String::from("main"),
            specialization_entries: Vec::new(),
        };

        let _handle = resources.compute_pipeline_provider.acquire_sync(compute_pipeline_config)?;
        let Some(pipeline) = resources.compute_pipeline_provider.with_resource(_handle.id, |pipeline| *pipeline) else {
            bail!("Failed to acquire ComputePipeline for TerrainGenerate");
        };

        Ok(Self {
            _handle,

            pipeline,
            pipeline_layout: resources.pipeline_layout_registry.get(PipelineLayoutType::General),

            terrain_frame,

            terrain_generate_request,
            terrain_height,
            mesh_buffer: resources.resource_buffer_handles.mesh_buffer,
            submesh_buffer: resources.resource_buffer_handles.submesh_buffer,
            vertex_position_buffer: resources.resource_buffer_handles.vertex_position_buffer,
            vertex_normal_tangent_buffer: resources.resource_buffer_handles.vertex_normal_tangent_buffer,
        })
    }
}

pub struct TerrainGeneratePassData {
    node_count: u32,
}

impl Pass for TerrainGeneratePass {
    type PassData = TerrainGeneratePassData;

    fn name(&self) -> String {
        String::from("terrain_generate")
    }

    fn is_enabled(&self, _data_scope: &DataResourceScope) -> bool {
        true
    }

    fn declare_resources(&self, declaration: &mut PassResourceDeclaration) {
        declaration
            .consume(self.terrain_frame)
            .write_buffer(
                self.terrain_generate_request,
                AccessFlags::HOST_WRITE,
                PipelineStageFlags::HOST,
            )
            .read_buffer(
                self.terrain_generate_request,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .write_buffer(
                self.terrain_height,
                AccessFlags::HOST_WRITE,
                PipelineStageFlags::HOST,
            )
            .read_buffer(
                self.terrain_height,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .write_buffer(
                self.vertex_position_buffer,
                AccessFlags::SHADER_WRITE,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .write_buffer(
                self.vertex_normal_tangent_buffer,
                AccessFlags::SHADER_WRITE,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_buffer(
                self.submesh_buffer,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            )
            .read_buffer(
                self.mesh_buffer,
                AccessFlags::SHADER_READ,
                PipelineStageFlags::COMPUTE_SHADER,
            );
    }

    fn prepare_data(
        &self,
        scopes: &mut PrepareScopes,
        _frame_context: &FrameContext,
    ) -> Result<Self::PassData> {
        let terrain_frame = scopes.data.get(self.terrain_frame);

        let mut requests = Vec::with_capacity(terrain_frame.generate_requests.len());
        let mut heights = Vec::with_capacity(
            terrain_frame.generate_requests.len() * ChunkGeometry::WINDOW_LENGTH,
        );

        for terrain_generate_request in terrain_frame.generate_requests.iter() {
            requests.push(TerrainGenerateRequestGPU::create(
                terrain_generate_request.mesh_id.inner,
                heights.len() as u32,
                terrain_generate_request.cell_size,
            ));

            heights.extend_from_slice(&terrain_generate_request.heights);
        }

        self.terrain_generate_request.stage_slice(scopes.buffer, &requests)?;
        self.terrain_height.stage_slice(scopes.buffer, &heights)?;

        Ok(Self::PassData {
            node_count: requests.len() as u32 * ChunkGeometry::NODE_COUNT,
        })
    }

    fn record_commands(
        &self,
        context: &FrameContext,
        scopes: &RecordScopes,
        data: Self::PassData,
    ) -> Result<()> {
        let mesh_buffer = scopes.buffer.get_physical_buffer(self.mesh_buffer);
        let vertex_position_buffer = scopes.buffer.get_physical_buffer(self.vertex_position_buffer);
        let vertex_normal_tangent_buffer = scopes.buffer.get_physical_buffer(self.vertex_normal_tangent_buffer);
        let submesh_buffer = scopes.buffer.get_physical_buffer(self.submesh_buffer);

        let node_count = data.node_count;
        if node_count == 0 {
            return Ok(());
        }

        let terrain_generate_request = scopes.buffer.get_physical_buffer(self.terrain_generate_request);
        let terrain_height = scopes.buffer.get_physical_buffer(self.terrain_height);

        context.bind_pipeline(PipelineBindPoint::COMPUTE, self.pipeline);

        context.push_constants(
            self.pipeline_layout,
            &TerrainGeneratePushConstants::create(
                terrain_generate_request.range,
                terrain_height.range,
                vertex_position_buffer.range,
                vertex_normal_tangent_buffer.range,
                mesh_buffer.range,
                submesh_buffer.range,
                node_count,
                ChunkGeometry::NODES,
                ChunkGeometry::WINDOW_STRIDE,
            ),
        );

        context.dispatch(node_count);

        Ok(())
    }

    fn destroy(self, _resource_factories: &ResourceFactories) -> Result<()> {
        info!("{} destroyed", self.name());

        Ok(())
    }
}
