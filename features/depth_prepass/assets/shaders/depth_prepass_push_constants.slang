import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/buffers.slang";

struct DepthPrepassPushConstants {
    ReadBuffer<Camera> camera;

    ReadBuffer<Entity> entities;
    ReadBuffer<DrawSubmesh> draw_submeshes;
    ReadBuffer<VertexPosition> positions;
    ReadBuffer<VertexNormalTangent> normal_tangents;
};

[[vk::push_constant]] ConstantBuffer<DepthPrepassPushConstants> push_constants;
