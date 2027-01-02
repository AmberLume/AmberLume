import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct DepthReduceResult {
    uint farthest_depth_bits;
};

struct ShadowCascade {
    float4x4 view_projection;
    float split;
    float world_radius;
    uint _pad0[2];
};

struct CascadeStatistics {
    float range_start;
    float range_end;
    float world_radius;
    float z_max;
};

float linear_view_z(Ptr<Camera, Access.Read> camera, float depth) {
    return (camera.near * camera.far) / (camera.near + depth * (camera.far - camera.near));
}

float3 world_position_from_depth(float4x4 inverse_view_projection, int2 coord, int2 size, float depth) {
    float2 uv = (float2(coord) + 0.5) / float2(size);
    float2 ndc = uv * 2.0 - 1.0;
    float4 world_homogeneous = mul(inverse_view_projection, float4(ndc, depth, 1.0));

    return world_homogeneous.xyz / world_homogeneous.w;
}
