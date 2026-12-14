import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "culling.slang";

struct VisibleSubmesh {
    uint entity_index;
    uint submesh_index;
    uint index_in_slot;
};

struct PushConstants {
    Ptr<CullingView, Access.Read> culling_view;
    Ptr<Entity, Access.Read> entities;
    Ptr<Mesh, Access.Read> meshes;
    Ptr<Submesh, Access.Read> submeshes;
    Ptr<SubmeshBounds, Access.Read> submesh_bounds;
    Ptr<Material, Access.Read> materials;
    Ptr<DrawIndexedIndirectCommand> commands;
    Ptr<VisibleSubmesh> visible_submeshes;
    Ptr<uint> visible_count;
    Ptr<DrawSubmesh> draw_submeshes;

    uint entity_count;
    uint command_count;
    uint draw_capacity;
};

[[vk::push_constant]] ConstantBuffer<PushConstants> push_constants;

[vk::constant_id(0)] const uint GROUP_SIZE = 256;

[shader("compute")]
[numthreads(GROUP_SIZE, 1, 1)]
void count_instances(uint3 id : SV_DispatchThreadID) {
    if (id.x >= push_constants.entity_count) {
        return;
    }

    CullingView view = push_constants.culling_view[0];
    Entity entity = push_constants.entities[id.x];
    Mesh mesh = push_constants.meshes[entity.mesh_index];

    for (uint local = 0; local < mesh.submesh_count; local++) {
        uint slot = mesh.submesh_offset + local;
        Submesh submesh = push_constants.submeshes[slot];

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

        uint visible_index;
        InterlockedAdd(push_constants.visible_count[0], 1, visible_index);

        if (visible_index >= push_constants.draw_capacity) {
            return;
        }

        uint index_in_slot;
        InterlockedAdd(push_constants.commands[slot].instance_count, 1, index_in_slot);

        VisibleSubmesh visible_submesh;
        visible_submesh.entity_index = id.x;
        visible_submesh.submesh_index = slot;
        visible_submesh.index_in_slot = index_in_slot;

        push_constants.visible_submeshes[visible_index] = visible_submesh;
    }
}

[shader("compute")]
[numthreads(1, 1, 1)]
void build_commands() {
    uint first = 0;

    for (uint slot = 0; slot < push_constants.command_count; slot++) {
        uint instance_count = push_constants.commands[slot].instance_count;

        DrawIndexedIndirectCommand command;
        command.index_count = 0;
        command.instance_count = instance_count;
        command.first_index = 0;
        command.vertex_offset = 0;
        command.first_instance = first;

        if (instance_count > 0) {
            Submesh submesh = push_constants.submeshes[slot];

            command.index_count = submesh.index_count;
            command.first_index = submesh.index_offset;
            command.vertex_offset = int(submesh.vertex_offset);
        }

        push_constants.commands[slot] = command;

        first += instance_count;
    }
}

[shader("compute")]
[numthreads(GROUP_SIZE, 1, 1)]
void write_draw_submeshes(uint3 id : SV_DispatchThreadID) {
    if (id.x >= min(push_constants.visible_count[0], push_constants.draw_capacity)) {
        return;
    }

    VisibleSubmesh visible_submesh = push_constants.visible_submeshes[id.x];

    DrawSubmesh draw_submesh;
    draw_submesh.entity_index = visible_submesh.entity_index;
    draw_submesh.submesh_index = visible_submesh.submesh_index;

    uint position = push_constants.commands[visible_submesh.submesh_index].first_instance + visible_submesh.index_in_slot;

    push_constants.draw_submeshes[position] = draw_submesh;
}
