import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/buffers.slang";
import "cascade_shadows.slang";

struct CascadeShadowsPushConstants {
    ReadBuffer<DrawSubmesh> draw_submeshes;
    ReadBuffer<Entity> entities;
    ReadBuffer<VertexPosition> positions;
    ReadBuffer<ShadowCascade> cascades;

    uint cascade_index;
};

[[vk::push_constant]] ConstantBuffer<CascadeShadowsPushConstants> push_constants;
