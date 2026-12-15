import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct PushConstants {
    Ptr<Camera, Access.Read> camera;
    Ptr<Scene, Access.Read> scene;

    Ptr<Entity, Access.Read> entities;
    Ptr<DrawSubmesh, Access.Read> draw_submeshes;
    Ptr<Submesh, Access.Read> submeshes;
    Ptr<Material, Access.Read> materials;
    Ptr<VertexPosition, Access.Read> positions;
    Ptr<VertexNormalTangent, Access.Read> normal_tangents;
    Ptr<VertexUv, Access.Read> uvs;

    uint sampler;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;
