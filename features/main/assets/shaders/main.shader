import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct PushConstants {
    Ptr<Camera, Access.Read> camera;

    Ptr<Entity, Access.Read> entities;
    Ptr<DrawSubmesh, Access.Read> draw_submeshes;
    Ptr<VertexPosition, Access.Read> positions;
    Ptr<VertexNormalTangent, Access.Read> normal_tangents;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;

struct VertexOutput {
    float4 position : SV_Position;
    float3 normal : NORMAL;
};

[shader("vertex")]
VertexOutput main(uint vertex_index : SV_VulkanVertexID, uint instance_index : SV_VulkanInstanceID) {
    DrawSubmesh draw_submesh = push_constants.draw_submeshes[instance_index];
    Entity entity = push_constants.entities[draw_submesh.entity_index];

    float3 position = push_constants.positions[vertex_index].position;
    float3 normal = push_constants.normal_tangents[vertex_index].normal;

    VertexOutput output;
    output.position = mul(push_constants.camera.view_projection, mul(entity.transform, float4(position, 1.0)));
    output.normal = normalize(mul((float3x3)entity.transform, normal));

    return output;
}

[shader("fragment")]
float4 main(VertexOutput input) : SV_Target0 {
    return float4(normalize(input.normal) * 0.5 + 0.5, 1.0);
}
