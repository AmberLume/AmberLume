import "../../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct PushConstants {
    Ptr<Entity, Access.Read> entities;
    Ptr<Mesh, Access.Read> meshes;
    Ptr<Submesh, Access.Read> submeshes;
    Ptr<DrawIndexedIndirectCommand> commands;
    Ptr<uint> cursors;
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

    Mesh mesh = push_constants.meshes[push_constants.entities[id.x].mesh_index];

    for (uint local = 0; local < mesh.submesh_count; local++) {
        InterlockedAdd(push_constants.commands[mesh.submesh_offset + local].instance_count, 1);
    }
}

[shader("compute")]
[numthreads(1, 1, 1)]
void build_commands() {
    uint first = 0;

    for (uint slot = 0; slot < push_constants.command_count; slot++) {
        uint instance_count = min(push_constants.commands[slot].instance_count, push_constants.draw_capacity - first);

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
        push_constants.cursors[slot] = first;

        first += instance_count;
    }
}

[shader("compute")]
[numthreads(GROUP_SIZE, 1, 1)]
void write_draw_submeshes(uint3 id : SV_DispatchThreadID) {
    if (id.x >= push_constants.entity_count) {
        return;
    }

    Mesh mesh = push_constants.meshes[push_constants.entities[id.x].mesh_index];

    for (uint local = 0; local < mesh.submesh_count; local++) {
        uint slot = mesh.submesh_offset + local;
        DrawIndexedIndirectCommand command = push_constants.commands[slot];

        uint position;
        InterlockedAdd(push_constants.cursors[slot], 1, position);

        if (position < command.first_instance + command.instance_count) {
            DrawSubmesh draw_submesh;
            draw_submesh.entity_index = id.x;
            draw_submesh.submesh_index = slot;

            push_constants.draw_submeshes[position] = draw_submesh;
        }
    }
}
