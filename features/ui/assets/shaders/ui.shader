import "../../../../gpu_layout/assets/shaders/bindless.slang";
import "ui.slang";
import "ui_push_constants.slang";

struct VertexOutput {
    float4 position : SV_Position;
    float4 color : COLOR;
    float2 texture_coordinates : TEXTURE_COORDINATES;
    nointerpolation uint draw_index : DRAW_INDEX;
};

[shader("vertex")]
VertexOutput main(uint vertex_index : SV_VulkanVertexID, uint instance_index : SV_VulkanInstanceID) {
    UiVertex vertex = push_constants.vertices.value[vertex_index];

    VertexOutput output;
    output.position = float4(vertex.position * 2.0 - 1.0, 0.0, 1.0);
    output.color = vertex.color;
    output.texture_coordinates = vertex.texture_coordinates;
    output.draw_index = instance_index;

    return output;
}

[shader("fragment")]
float4 main(VertexOutput input) : SV_Target0 {
    UiDraw draw = push_constants.draws.value[input.draw_index];

    if (draw.mode == UiDrawMode.Color) {
        return input.color;
    }

    float4 texel = textures[NonUniformResourceIndex(draw.image)].Sample(samplers[push_constants.sampler], input.texture_coordinates);

    if (draw.mode == UiDrawMode.Text) {
        return input.color * texel.r;
    }

    return input.color * texel;
}
