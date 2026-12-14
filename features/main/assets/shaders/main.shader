import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/bindless.slang";

struct PushConstants {
    Ptr<Camera, Access.Read> camera;

    Ptr<Entity, Access.Read> entities;
    Ptr<DrawSubmesh, Access.Read> draw_submeshes;
    Ptr<Submesh, Access.Read> submeshes;
    Ptr<Material, Access.Read> materials;
    Ptr<VertexPosition, Access.Read> positions;
    Ptr<VertexUv, Access.Read> uvs;

    uint sampler;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;

struct VertexOutput {
    float4 position : SV_Position;
    float2 uv : UV;
    nointerpolation uint material_index : MATERIAL;
};

[shader("vertex")]
VertexOutput main(uint vertex_index : SV_VulkanVertexID, uint instance_index : SV_VulkanInstanceID) {
    DrawSubmesh draw_submesh = push_constants.draw_submeshes[instance_index];
    Entity entity = push_constants.entities[draw_submesh.entity_index];
    Submesh submesh = push_constants.submeshes[draw_submesh.submesh_index];

    float3 position = push_constants.positions[vertex_index].position;
    float2 uv = push_constants.uvs[submesh.uv_offset + vertex_index - submesh.vertex_offset].uv;

    VertexOutput output;
    output.position = mul(push_constants.camera.view_projection, mul(entity.transform, float4(position, 1.0)));
    output.uv = uv;
    output.material_index = submesh.material_index;

    return output;
}

[shader("fragment")]
float4 main(VertexOutput input) : SV_Target0 {
    Material material = push_constants.materials[input.material_index];

    Texture2D color_texture = textures[NonUniformResourceIndex(material.color_texture_index)];
    float4 color = color_texture.Sample(samplers[push_constants.sampler], input.uv) * material.base_color_factor;

    if ((material.flags & MATERIAL_FLAG_ALPHA_MASK) != 0 && color.a < material.alpha_cutoff) {
        discard;
    }

    return color;
}
