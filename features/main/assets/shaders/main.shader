import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "math.slang";
import "pbr.slang";
import "sun.slang";
import "material.slang";

struct PushConstants {
    Ptr<Camera, Access.Read> camera;
    Ptr<Scene, Access.Read> scene;

    Ptr<Entity, Access.Read> entities;
    Ptr<DrawSubmesh, Access.Read> draw_submeshes;
    Ptr<Submesh, Access.Read> submeshes;
    Ptr<Material, Access.Read> materials;
    Ptr<VertexPosition, Access.Read> positions;
    Ptr<VertexNormalTangent, Access.Read> normal_tangents;
    Ptr<VertexUv, Access.Read> uvs;

    uint sampler;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;

struct VertexOutput {
    float4 position : SV_Position;
    float3x3 tbn : TBN;
    float2 uv : UV;
    float3 world_position : WORLD_POSITION;
    nointerpolation uint material_index : MATERIAL;
};

[shader("vertex")]
VertexOutput main(uint vertex_index : SV_VulkanVertexID, uint instance_index : SV_VulkanInstanceID) {
    DrawSubmesh draw_submesh = push_constants.draw_submeshes[instance_index];
    Entity entity = push_constants.entities[draw_submesh.entity_index];
    Submesh submesh = push_constants.submeshes[draw_submesh.submesh_index];

    float3 position = push_constants.positions[vertex_index].position;
    VertexNormalTangent normal_tangent = push_constants.normal_tangents[vertex_index];
    float2 uv = push_constants.uvs[submesh.uv_offset + vertex_index - submesh.vertex_offset].uv;

    float4 world_position = mul(entity.transform, float4(position, 1.0));

    float3 world_normal = normalize(mul(normal_matrix(entity.transform), normal_tangent.normal));
    float3 world_tangent = normalize(mul((float3x3)entity.transform, normal_tangent.tangent.xyz));
    world_tangent = normalize(world_tangent - dot(world_tangent, world_normal) * world_normal);
    float3 world_bitangent = cross(world_normal, world_tangent) * normal_tangent.tangent.w;

    VertexOutput output;
    output.position = mul(push_constants.camera.view_projection, mul(entity.transform, float4(position, 1.0)));
    output.tbn = float3x3(world_tangent, world_bitangent, world_normal);
    output.uv = uv;
    output.world_position = world_position.xyz;
    output.material_index = submesh.material_index;

    return output;
}

[shader("fragment")]
[earlydepthstencil]
float4 main(VertexOutput input) : SV_Target0 {
    Ptr<Camera, Access.Read> camera = push_constants.camera;
    Ptr<Scene, Access.Read> scene = push_constants.scene;
    Material material = push_constants.materials[input.material_index];

    MaterialSurface surface = sample_material_surface(material, push_constants.sampler, input.uv, input.tbn);

    if ((material.flags & MATERIAL_FLAG_ALPHA_MASK) != 0 && surface.albedo.a < material.alpha_cutoff) {
        discard;
    }

    float3 view_direction = normalize(camera.position - input.world_position);
    float3 sun_direction = normalize(-scene.light_direction);
    float n_dot_l = max(dot(surface.normal, sun_direction), 0.0);

    PbrResponse direct = pbr_direct(surface.normal, view_direction, sun_direction, surface.albedo.rgb, surface.roughness, surface.metallic);

    float3 light = (direct.diffuse + direct.specular) * sun_irradiance(scene, n_dot_l);

    return float4(light, surface.albedo.a);
}
