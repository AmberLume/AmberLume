import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "depth_prepass_push_constants.slang";

[shader("vertex")]
float4 main(uint vertex_index : SV_VulkanVertexID, uint instance_index : SV_VulkanInstanceID) : SV_Position {
    DrawSubmesh draw_submesh = push_constants.draw_submeshes.value[instance_index];
    Entity entity = push_constants.entities.value[draw_submesh.entity_index];

    float3 position = push_constants.positions.value[vertex_index].position;

    return mul(push_constants.camera.value.view_projection, mul(entity.transform, float4(position, 1.0)));
}
