import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct PushConstants {
    Ptr<CullingView, Access.Read> culling_view;
    Ptr<Entity, Access.Read> entities;
    Ptr<Mesh, Access.Read> meshes;
    Ptr<Submesh, Access.Read> submeshes;
    Ptr<SubmeshBounds, Access.Read> submesh_bounds;
    Ptr<Material, Access.Read> materials;
    Ptr<DrawIndexedIndirectCommand> commands;
    Ptr<uint> draw_count;
    Ptr<DrawSubmesh> draw_submeshes;

    uint entity_count;
    uint draw_capacity;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;
