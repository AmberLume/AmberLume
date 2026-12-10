import "../../../../../gpu_layout/assets/shaders/gpu_layout.slang";

struct PushConstants {
    Ptr<Entity, Access.Read> entities;
    Ptr<Mesh, Access.Read> meshes;
    Ptr<Submesh, Access.Read> submeshes;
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

    Mesh mesh = push_constants.meshes[push_constants.entities[id.x].mesh_index];

    for (uint local = 0; local < mesh.submesh_count; local++) {
        uint submesh_index = mesh.submesh_offset + local;
        Submesh submesh = push_constants.submeshes[submesh_index];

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
