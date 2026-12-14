struct Camera {
    float4x4 view_projection;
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

struct SubmeshBounds {
    float3 min;
    float3 max;
};

struct VertexPosition {
    float3 position;
};

struct VertexNormalTangent {
    float3 normal;
    float4 tangent;
};

struct DrawSubmesh {
    uint entity_index;
    uint submesh_index;
};

struct DrawIndexedIndirectCommand {
    uint index_count;
    uint instance_count;
    uint first_index;
    int vertex_offset;
    uint first_instance;
};
