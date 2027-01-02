import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/buffers.slang";
import "cascade_shadows.slang";

struct ShadowResolvePushConstants {
    ReadBuffer<Scene> scene;
    ReadBuffer<Camera> camera;
    ReadBuffer<ShadowCascade> cascades;

    uint depth;
    uint normal;
    uint shadow_maps;
    uint shadow;
    uint sampler;

    uint cascade_count;
    uint shadow_pcf_sample_count;
    uint frame_index;

    float shadow_bias;
    float shadow_normal_bias;
    float shadow_pcf_world_radius;
    float shadow_cascade_blend_range;
};

[[vk::push_constant]] ConstantBuffer<ShadowResolvePushConstants> push_constants;
