import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/buffers.slang";
import "culling.slang";

struct BucketCommandsPushConstants {
    ReadBuffer<CullingView> views;
    ReadBuffer<Entity> entities;
    ReadBuffer<Mesh> meshes;
    ReadBuffer<Submesh> submeshes;
    ReadBuffer<SubmeshBounds> submesh_bounds;
    ReadBuffer<Material> materials;
    ReadWriteBuffer<DrawIndexedIndirectCommand> commands;
    ReadWriteBuffer<VisibleSubmesh> visible_submeshes;
    ReadWriteBuffer<uint> visible_count;
    ReadWriteBuffer<DrawSubmesh> draw_submeshes;
    ReadWriteBuffer<CullingMetrics> metrics;

    uint view_index;
    uint entity_count;
    uint command_count;
    uint draw_capacity;
};

[[vk::push_constant]] ConstantBuffer<BucketCommandsPushConstants> push_constants;
