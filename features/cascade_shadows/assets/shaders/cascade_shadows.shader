import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "cascade_shadows.slang";
import "cascade_shadows_push_constants.slang";

[shader("vertex")]
float4 main(uint vertex_index : SV_VulkanVertexID, uint instance_index : SV_VulkanInstanceID) : SV_Position {
    DrawSubmesh draw_submesh = push_constants.draw_submeshes.value[instance_index];
    Entity entity = push_constants.entities.value[draw_submesh.entity_index];
    float4 world_position = mul(entity.transform, float4(push_constants.positions.value[vertex_index].position, 1.0));

    return mul(push_constants.cascades.value[push_constants.cascade_index].view_projection, world_position);
}
