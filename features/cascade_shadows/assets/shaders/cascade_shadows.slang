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
