import "../../../../gpu_layout/assets/shaders/gpu_layout.slang";
import "culling.slang";
import "entity_commands_push_constants.slang";

[vk::constant_id(0)] const uint GROUP_SIZE = 256;

[shader("compute")]
[numthreads(GROUP_SIZE, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= push_constants.entity_count) {
        return;
    }

    Entity entity = push_constants.entities.value[id.x];
    Mesh mesh = push_constants.meshes.value[entity.mesh_index];

    for (uint local = 0; local < mesh.submesh_count; local++) {
        uint submesh_index = mesh.submesh_offset + local;
        Submesh submesh = push_constants.submeshes.value[submesh_index];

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

        uint slot;
        InterlockedAdd(*push_constants.draw_count.value, 1, slot);

        if (slot >= push_constants.draw_capacity) {
            return;
        }

        InterlockedAdd(push_constants.metrics.value.rendered, 1);

        DrawIndexedIndirectCommand command;
        command.index_count = submesh.index_count;
        command.instance_count = 1;
        command.first_index = submesh.index_offset;
        command.vertex_offset = int(submesh.vertex_offset);
        command.first_instance = slot;

        DrawSubmesh draw_submesh;
        draw_submesh.entity_index = id.x;
        draw_submesh.submesh_index = submesh_index;
        draw_submesh.view_mask = view_mask;

        push_constants.commands.value[slot] = command;
        push_constants.draw_submeshes.value[slot] = draw_submesh;
    }
}
