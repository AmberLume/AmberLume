import "../../../../gpu_layout/assets/shaders/math.slang";

static const float PBR_MIN_ROUGHNESS = 0.045;

struct PbrResponse {
    float3 diffuse;
    float3 specular;
};

float3 pbr_f0(float3 albedo, float metallic) {
    return lerp(float3(0.04), albedo, metallic);
}

float3 fresnel_schlick(float cos_theta, float3 f0, float3 f90) {
    return f0 + (f90 - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

PbrResponse pbr_direct(float3 n, float3 v, float3 l, float3 albedo, float roughness, float metallic) {
    float3 h = normalize(v + l);

    float3 f0 = pbr_f0(albedo, metallic);

    float a2 = pow(roughness, 4.0);
    float n_dot_h = max(dot(n, h), 0.0);
    float n_dot_v = max(dot(n, v), 0.0);
    float n_dot_l = max(dot(n, l), 0.0);

    float denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    float ndf = a2 / (PI * denom * denom);

    float k = pow(roughness + 1.0, 2.0) / 8.0;
    float g = (n_dot_v / (n_dot_v * (1.0 - k) + k)) * (n_dot_l / (n_dot_l * (1.0 - k) + k));

    float3 f = fresnel_schlick(max(dot(h, v), 0.0), f0, float3(1.0));

    float3 k_d = (float3(1.0) - f) * (1.0 - metallic);

    PbrResponse response;
    response.diffuse = k_d * albedo / PI;
    response.specular = (ndf * g * f) / (4.0 * n_dot_v * n_dot_l + 0.0001);

    return response;
}
