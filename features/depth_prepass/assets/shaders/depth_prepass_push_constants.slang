import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct PushConstants {
    Ptr<Camera, Access.Read> camera;

    Ptr<Entity, Access.Read> entities;
    Ptr<DrawSubmesh, Access.Read> draw_submeshes;
    Ptr<VertexPosition, Access.Read> positions;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;
