import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/math.slang";
import "depth_prepass_push_constants.slang";

struct VertexOutput {
    float4 position : SV_Position;
    float3 world_normal : WORLD_NORMAL;
};

[shader("vertex")]
VertexOutput main(uint vertex_index : SV_VulkanVertexID, uint instance_index : SV_VulkanInstanceID) {
    DrawSubmesh draw_submesh = push_constants.draw_submeshes.value[instance_index];
    Entity entity = push_constants.entities.value[draw_submesh.entity_index];

    float3 position = push_constants.positions.value[vertex_index].position;
    float3 normal = push_constants.normal_tangents.value[vertex_index].normal;

    VertexOutput output;
    output.position = mul(push_constants.camera.value.view_projection, mul(entity.transform, float4(position, 1.0)));
    output.world_normal = normalize(mul(normal_matrix(entity.transform), normal));

    return output;
}

[shader("fragment")]
float4 main(VertexOutput input) : SV_Target0 {
    return float4(normalize(input.world_normal), 0.0);
}
