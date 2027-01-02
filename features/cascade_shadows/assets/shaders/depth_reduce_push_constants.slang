import "../../../../gpu_layout/assets/shaders/buffers.slang";
import "cascade_shadows.slang";

struct DepthReducePushConstants {
    ReadWriteBuffer<DepthReduceResult> result;

    uint depth;
    uint depth_width;
    uint depth_height;
    uint stride;
};

[[vk::push_constant]] ConstantBuffer<DepthReducePushConstants> push_constants;
