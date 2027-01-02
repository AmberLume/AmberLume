import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "sky.slang";
import "environment_push_constants.slang";

struct FullscreenVertexOutput {
    float4 position : SV_Position;
    float2 uv : UV;
};

float2 fullscreen_uv(uint vertex_index) {
    return float2(float((vertex_index << 1) & 2), float(vertex_index & 2));
}

FullscreenVertexOutput fullscreen_vertex(uint vertex_index) {
    float2 uv = fullscreen_uv(vertex_index);

    FullscreenVertexOutput output;
    output.position = float4(uv * 2.0 - 1.0, 0.0, 1.0);
    output.uv = uv;

    return output;
}

float3 view_ray_direction(float4x4 inverse_view_projection, float2 ndc) {
    float4 near_point = mul(inverse_view_projection, float4(ndc, 1.0, 1.0));
    float4 far_point = mul(inverse_view_projection, float4(ndc, 0.0, 1.0));

    return normalize(far_point.xyz / far_point.w - near_point.xyz / near_point.w);
}

[shader("vertex")]
FullscreenVertexOutput main(uint vertex_index : SV_VulkanVertexID) {
    return fullscreen_vertex(vertex_index);
}

[shader("fragment")]
float4 main(FullscreenVertexOutput input) : SV_Target0 {
    Ptr<Scene, Access.Read> scene = push_constants.scene.value;
    Ptr<Camera, Access.Read> camera = push_constants.camera.value;

    float2 ndc = input.uv * 2.0 - 1.0;

    float3 direction = view_ray_direction(camera.inverse_view_projection, ndc);
    float3 sun_direction = normalize(-scene.light_direction);

    return float4(procedural_sky(direction, sun_direction, scene.time) + procedural_sun(direction, sun_direction), 1.0);
}
