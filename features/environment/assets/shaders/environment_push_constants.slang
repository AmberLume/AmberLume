import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/buffers.slang";

struct EnvironmentPushConstants {
    ReadBuffer<Scene> scene;
    ReadBuffer<Camera> camera;
};

[[vk::push_constant]] ConstantBuffer<EnvironmentPushConstants> push_constants;
