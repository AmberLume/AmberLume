import "../../../../gpu_layout/assets/shaders/buffers.slang";
import "ui.slang";

struct UiPushConstants {
    ReadBuffer<UiVertex> vertices;
    ReadBuffer<UiDraw> draws;

    uint sampler;
};

[[vk::push_constant]] ConstantBuffer<UiPushConstants> push_constants;
