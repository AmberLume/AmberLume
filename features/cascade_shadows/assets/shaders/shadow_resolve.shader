import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "../../../../gpu_layout/assets/shaders/bindless.slang";
import "../../../../gpu_layout/assets/shaders/math.slang";
import "cascade_shadows.slang";
import "shadow_resolve_push_constants.slang";

static const float SILVER_RATIO = 0.4142135623730950488;
static const uint MAX_PCF_SAMPLES = 16u;
static const uint TEMPORAL_PERIOD = 64u;

float interleaved_gradient_noise(int2 coord) {
    return frac(52.9829189 * frac(0.06711056 * (float(coord.x) + 0.5) + 0.00583715 * (float(coord.y) + 0.5)));
}

float sample_cascade(
    Ptr<ShadowCascade, Access.Read> cascades,
    uint cascade_index,
    float3 shadow_position,
    float3 geometry_normal,
    float angle,
    float radial_offset
) {
    float4x4 light_matrix = cascades[cascade_index].view_projection;
    float4 light_clip = mul(light_matrix, float4(shadow_position, 1.0));
    float3 light_ndc = light_clip.xyz / light_clip.w;
    float2 shadow_uv = light_ndc.xy * 0.5 + 0.5;
    float receiver_z = light_ndc.z;

    if (any(shadow_uv < 0.0) || any(shadow_uv > 1.0)) {
        return 1.0;
    }

    Texture2DArray shadow_array = texture_arrays[push_constants.shadow_maps];
    SamplerComparisonState shadow_sampler = comparison_samplers[push_constants.sampler];

    int sample_count = int(min(push_constants.shadow_pcf_sample_count, MAX_PCF_SAMPLES));
    if (push_constants.shadow_pcf_world_radius <= 0.0 || sample_count <= 1) {
        return shadow_array.SampleCmpLevelZero(shadow_sampler, float3(shadow_uv, float(cascade_index)), receiver_z);
    }

    float3x3 light_to_world = inverse((float3x3)light_matrix);
    float3 world_per_u = mul(light_to_world, float3(2.0, 0.0, 0.0));
    float3 world_per_v = mul(light_to_world, float3(0.0, 2.0, 0.0));
    float3 world_per_z = mul(light_to_world, float3(0.0, 0.0, 1.0));

    float2 depth_slope = -float2(dot(geometry_normal, world_per_u), dot(geometry_normal, world_per_v))
        / dot(geometry_normal, world_per_z);

    float uv_radius = push_constants.shadow_pcf_world_radius / (2.0 * cascades[cascade_index].world_radius);
    float sum = 0.0;
    for (int i = 0; i < sample_count; i++) {
        float r = sqrt((float(i) + radial_offset) / float(sample_count));
        float theta = float(i) * GOLDEN_ANGLE + angle;
        float2 offset = r * float2(cos(theta), sin(theta)) * uv_radius;
        float sample_z = receiver_z + dot(offset, depth_slope);
        sum += shadow_array.SampleCmpLevelZero(shadow_sampler, float3(shadow_uv + offset, float(cascade_index)), sample_z);
    }
    return sum / float(sample_count);
}

[shader("compute")]
[numthreads(16, 16, 1)]
void main(uint3 global_invocation_id : SV_DispatchThreadID) {
    uint width;
    uint height;
    storage_images_r16f[push_constants.shadow].GetDimensions(width, height);

    int2 coord = int2(global_invocation_id.xy);
    int2 size = int2(width, height);
    if (any(coord >= size)) {
        return;
    }

    float depth = textures[push_constants.depth].Load(int3(coord, 0)).r;
    if (depth <= 0.0) {
        storage_images_r16f[push_constants.shadow][coord] = 1.0;
        return;
    }

    Ptr<Scene, Access.Read> scene = push_constants.scene.value;
    Ptr<Camera, Access.Read> camera = push_constants.camera.value;
    Ptr<ShadowCascade, Access.Read> cascades = push_constants.cascades.value;

    float3 world_position = world_position_from_depth(camera.inverse_view_projection, coord, size, depth);
    float3 geometry_normal = normalize(textures[push_constants.normal].Load(int3(coord, 0)).xyz);
    float view_z = linear_view_z(camera, depth);

    uint cascade_count = push_constants.cascade_count;
    uint cascade_index = 0u;
    for (uint i = 0u; i < cascade_count - 1u; ++i) {
        if (view_z > cascades[i].split) {
            cascade_index = i + 1u;
        }
    }

    float3 sun_direction = normalize(-scene.light_direction);
    float n_dot_l = clamp(dot(geometry_normal, sun_direction), 0.0, 1.0);

    float3 shadow_position = world_position
        + geometry_normal * push_constants.shadow_normal_bias * (1.0 - n_dot_l)
        + sun_direction * push_constants.shadow_bias;

    float noise = interleaved_gradient_noise(coord);
    float rotation_phase = float(push_constants.frame_index % TEMPORAL_PERIOD);
    float angle = frac(noise + rotation_phase * GOLDEN_RATIO) * TWO_PI;
    float radial_offset = frac(noise + rotation_phase * SILVER_RATIO);

    float shadow = sample_cascade(cascades, cascade_index, shadow_position, geometry_normal, angle, radial_offset);

    float blend_range = push_constants.shadow_cascade_blend_range;
    if (blend_range > 0.0 && cascade_index + 1u < cascade_count) {
        float current_split = cascades[cascade_index].split;
        float previous_split = cascade_index > 0u ? cascades[cascade_index - 1u].split : camera.near;
        float fade_start = current_split - (current_split - previous_split) * blend_range;
        float fade = smoothstep(fade_start, current_split, view_z);
        if (fade > 0.0) {
            float next_shadow = sample_cascade(cascades, cascade_index + 1u, shadow_position, geometry_normal, angle, radial_offset);
            shadow = lerp(shadow, next_shadow, fade);
        }
    }

    storage_images_r16f[push_constants.shadow][coord] = shadow;
}
