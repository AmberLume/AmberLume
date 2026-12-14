import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/bindless.slang";
import "pbr.slang";

struct MaterialSurface {
    float3 normal;
    float4 albedo;
    float roughness;
    float metallic;
};

MaterialSurface sample_material_surface(Material material, uint sampler_index, float2 uv, float3x3 tbn) {
    SamplerState material_sampler = samplers[sampler_index];

    float4 color = textures[NonUniformResourceIndex(material.color_texture_index)].Sample(material_sampler, uv);
    float3 normal_sample = textures[NonUniformResourceIndex(material.normal_texture_index)].Sample(material_sampler, uv).rgb;
    float4 occlusion_roughness_metallic = textures[NonUniformResourceIndex(material.occlusion_roughness_metallic_texture_index)].Sample(material_sampler, uv);

    MaterialSurface surface;
    surface.normal = normalize(mul(normal_sample * 2.0 - 1.0, tbn));
    surface.albedo = color * material.base_color_factor;
    surface.roughness = max(occlusion_roughness_metallic.g * material.roughness_factor, PBR_MIN_ROUGHNESS);
    surface.metallic = occlusion_roughness_metallic.b * material.metallic_factor;

    return surface;
}
