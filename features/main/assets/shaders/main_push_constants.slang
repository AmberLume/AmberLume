import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/buffers.slang";

struct MainPushConstants {
    ReadBuffer<Camera> camera;
    ReadBuffer<Scene> scene;

    ReadBuffer<Entity> entities;
    ReadBuffer<DrawSubmesh> draw_submeshes;
    ReadBuffer<Submesh> submeshes;
    ReadBuffer<Material> materials;
    ReadBuffer<VertexPosition> positions;
    ReadBuffer<VertexNormalTangent> normal_tangents;
    ReadBuffer<VertexUv> uvs;

    uint shadow;
    uint sampler;
};

[[vk::push_constant]] ConstantBuffer<MainPushConstants> push_constants;
