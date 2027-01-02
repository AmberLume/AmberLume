struct Camera {
    float4x4 view_projection;
    float4x4 inverse_view_projection;

    float3 position;
    float near;

    float far;
    uint _pad0[3];
};

struct Scene {
    float3 light_direction;
    float light_intensity;

    float3 light_color;
    uint _pad0;
};

struct CullingView {
    float4 frustum_planes[6];
};

struct Entity {
    float4x4 transform;
    uint mesh_index;
    uint _pad0[3];
};

struct Mesh {
    uint submesh_offset;
    uint submesh_count;
};

struct Submesh {
    uint index_offset;
    uint index_count;
    uint vertex_offset;
    uint uv_offset;
    uint material_index;
    uint bounds_index;
};

struct Material {
    float4 base_color_factor;
    float roughness_factor;
    float metallic_factor;

    uint color_texture_index;
    uint normal_texture_index;
    uint occlusion_roughness_metallic_texture_index;

    uint flags;
    float alpha_cutoff;

    uint _pad0;
};

static const uint MATERIAL_FLAG_ALPHA_OPAQUE = 1 << 0;
static const uint MATERIAL_FLAG_ALPHA_MASK = 1 << 1;
static const uint MATERIAL_FLAG_ALPHA_BLEND = 1 << 2;

struct SubmeshBounds {
    float3 min;
    float3 max;
};

struct VertexPosition {
    float3 position;
};

struct VertexUv {
    float2 uv;
};

struct VertexNormalTangent {
    float3 normal;
    float4 tangent;
};

struct DrawSubmesh {
    uint entity_index;
    uint submesh_index;
    uint view_mask;
};

struct DrawIndexedIndirectCommand {
    uint index_count;
    uint instance_count;
    uint first_index;
    int vertex_offset;
    uint first_instance;
};
