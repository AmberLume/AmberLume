import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "culling.slang";

struct PushConstants {
    Ptr<CullingView, Access.Read> culling_view;
    Ptr<Entity, Access.Read> entities;
    Ptr<Mesh, Access.Read> meshes;
    Ptr<Submesh, Access.Read> submeshes;
    Ptr<SubmeshBounds, Access.Read> submesh_bounds;
    Ptr<Material, Access.Read> materials;
    Ptr<DrawIndexedIndirectCommand> commands;
    Ptr<uint> draw_count;
    Ptr<DrawSubmesh> draw_submeshes;

    uint entity_count;
    uint draw_capacity;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;

[vk::constant_id(0)] const uint GROUP_SIZE = 256;

[shader("compute")]
[numthreads(GROUP_SIZE, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= push_constants.entity_count) {
        return;
    }

    CullingView view = push_constants.culling_view[0];
    Entity entity = push_constants.entities[id.x];
    Mesh mesh = push_constants.meshes[entity.mesh_index];

    for (uint local = 0; local < mesh.submesh_count; local++) {
        uint submesh_index = mesh.submesh_offset + local;
        Submesh submesh = push_constants.submeshes[submesh_index];

        if (!is_opaque(push_constants.materials[submesh.material_index])) {
            continue;
        }

        SubmeshBounds bounds = push_constants.submesh_bounds[submesh.bounds_index];

        float3 world_min;
        float3 world_max;
        transform_aabb(entity.transform, bounds.min, bounds.max, world_min, world_max);

        if (!is_visible(view, world_min, world_max)) {
            continue;
        }

        uint slot;
        InterlockedAdd(push_constants.draw_count[0], 1, slot);

        if (slot >= push_constants.draw_capacity) {
            return;
        }

        DrawIndexedIndirectCommand command;
        command.index_count = submesh.index_count;
        command.instance_count = 1;
        command.first_index = submesh.index_offset;
        command.vertex_offset = int(submesh.vertex_offset);
        command.first_instance = slot;

        DrawSubmesh draw_submesh;
        draw_submesh.entity_index = id.x;
        draw_submesh.submesh_index = submesh_index;

        push_constants.commands[slot] = command;
        push_constants.draw_submeshes[slot] = draw_submesh;
    }
}
