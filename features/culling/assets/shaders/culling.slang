import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct VisibleSubmesh {
    uint entity_index;
    uint submesh_index;
    uint index_in_slot;
    uint view_mask;
};

struct CullingMetrics {
    uint rendered;
    uint culled;
};

void transform_aabb(float4x4 transform, float3 local_min, float3 local_max, out float3 transformed_min, out float3 transformed_max) {
    float3 local_center = (local_min + local_max) * 0.5;
    float3 local_extents = (local_max - local_min) * 0.5;

    float3 center = mul(transform, float4(local_center, 1.0)).xyz;
    float3 extents = mul(abs((float3x3)transform), local_extents);

    transformed_min = center - extents;
    transformed_max = center + extents;
}

bool is_opaque(Material material) {
    return (material.flags & (MATERIAL_FLAG_ALPHA_OPAQUE | MATERIAL_FLAG_ALPHA_MASK)) != 0;
}

bool is_visible(CullingView view, float3 bounds_min, float3 bounds_max) {
    for (int i = 0; i < 6; i++) {
        float3 normal = view.frustum_planes[i].xyz;
        float3 point = select(normal >= 0.0, bounds_max, bounds_min);

        if (dot(normal, point) + view.frustum_planes[i].w < 0.0) {
            return false;
        }
    }
    return true;
}

uint visible_views(Ptr<CullingView, Access.Read> views, uint view_count, float3 bounds_min, float3 bounds_max) {
    uint view_mask = 0;

    for (uint view = 0; view < view_count; view++) {
        if (is_visible(views[view], bounds_min, bounds_max)) {
            view_mask |= (1u << view);
        }
    }

    return view_mask;
}
