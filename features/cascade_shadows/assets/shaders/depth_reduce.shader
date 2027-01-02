import "../../../../gpu_layout/assets/shaders/bindless.slang";
import "cascade_shadows.slang";
import "depth_reduce_push_constants.slang";

groupshared uint group_min;

[shader("compute")]
[numthreads(16, 16, 1)]
void main(uint3 global_invocation_id : SV_DispatchThreadID, uint local_invocation_index : SV_GroupIndex) {
    if (local_invocation_index == 0u) {
        group_min = asuint(1.0);
    }
    GroupMemoryBarrierWithGroupSync();

    uint2 coord = global_invocation_id.xy * push_constants.stride;
    float depth = 1.0;
    if (all(coord < uint2(push_constants.depth_width, push_constants.depth_height))) {
        float sampled = textures[push_constants.depth].Load(int3(int2(coord), 0)).r;
        if (sampled > 0.0) {
            depth = sampled;
        }
    }

    InterlockedMin(group_min, asuint(depth));
    GroupMemoryBarrierWithGroupSync();

    if (local_invocation_index == 0u) {
        InterlockedMin(push_constants.result.value.farthest_depth_bits, group_min);
    }
}
