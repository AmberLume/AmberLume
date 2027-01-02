import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/buffers.slang";
import "cascade_shadows.slang";

struct CascadeComputePushConstants {
    ReadBuffer<Scene> scene;
    ReadBuffer<Camera> camera;
    ReadBuffer<DepthReduceResult> depth_reduce_result;
    ReadWriteBuffer<CullingView> culling_views;
    ReadWriteBuffer<ShadowCascade> cascades;
    ReadWriteBuffer<CascadeStatistics> statistics;

    uint cascade_count;
    uint shadow_resolution;

    float shadow_max_distance;
    float split_lambda;
    float shadow_caster_extension;
};

[[vk::push_constant]] ConstantBuffer<CascadeComputePushConstants> push_constants;
