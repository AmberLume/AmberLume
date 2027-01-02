import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "culling.slang";
import "bucket_commands_push_constants.slang";

[vk::constant_id(0)] const uint GROUP_SIZE = 256;

[shader("compute")]
[numthreads(GROUP_SIZE, 1, 1)]
void count_instances(uint3 id : SV_DispatchThreadID) {
    if (id.x >= push_constants.entity_count) {
        return;
    }

    Entity entity = push_constants.entities.value[id.x];
    Mesh mesh = push_constants.meshes.value[entity.mesh_index];

    for (uint local = 0; local < mesh.submesh_count; local++) {
        uint slot = mesh.submesh_offset + local;
        Submesh submesh = push_constants.submeshes.value[slot];

        if (!is_opaque(push_constants.materials.value[submesh.material_index])) {
            continue;
        }

        SubmeshBounds bounds = push_constants.submesh_bounds.value[submesh.bounds_index];

        float3 world_min;
        float3 world_max;
        transform_aabb(entity.transform, bounds.min, bounds.max, world_min, world_max);

        uint view_mask = visible_views(push_constants.views.value, push_constants.view_count, world_min, world_max);

        if (view_mask == 0) {
            InterlockedAdd(push_constants.metrics.value.culled, 1);

            continue;
        }

        uint visible_index;
        InterlockedAdd(*push_constants.visible_count.value, 1, visible_index);

        if (visible_index >= push_constants.draw_capacity) {
            return;
        }

        InterlockedAdd(push_constants.metrics.value.rendered, 1);

        uint index_in_slot;
        InterlockedAdd(push_constants.commands.value[slot].instance_count, 1, index_in_slot);

        VisibleSubmesh visible_submesh;
        visible_submesh.entity_index = id.x;
        visible_submesh.submesh_index = slot;
        visible_submesh.index_in_slot = index_in_slot;
        visible_submesh.view_mask = view_mask;

        push_constants.visible_submeshes.value[visible_index] = visible_submesh;
    }
}

[shader("compute")]
[numthreads(1, 1, 1)]
void build_commands() {
    uint first = 0;

    for (uint slot = 0; slot < push_constants.command_count; slot++) {
        uint instance_count = push_constants.commands.value[slot].instance_count;

        DrawIndexedIndirectCommand command;
        command.index_count = 0;
        command.instance_count = instance_count;
        command.first_index = 0;
        command.vertex_offset = 0;
        command.first_instance = first;

        if (instance_count > 0) {
            Submesh submesh = push_constants.submeshes.value[slot];

            command.index_count = submesh.index_count;
            command.first_index = submesh.index_offset;
            command.vertex_offset = int(submesh.vertex_offset);
        }

        push_constants.commands.value[slot] = command;

        first += instance_count;
    }
}

[shader("compute")]
[numthreads(GROUP_SIZE, 1, 1)]
void write_draw_submeshes(uint3 id : SV_DispatchThreadID) {
    if (id.x >= min(*push_constants.visible_count.value, push_constants.draw_capacity)) {
        return;
    }

    VisibleSubmesh visible_submesh = push_constants.visible_submeshes.value[id.x];

    DrawSubmesh draw_submesh;
    draw_submesh.entity_index = visible_submesh.entity_index;
    draw_submesh.submesh_index = visible_submesh.submesh_index;
    draw_submesh.view_mask = visible_submesh.view_mask;

    uint position = push_constants.commands.value[visible_submesh.submesh_index].first_instance + visible_submesh.index_in_slot;

    push_constants.draw_submeshes.value[position] = draw_submesh;
}
