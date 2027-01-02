static const float PI = 3.14159265359;

float3x3 normal_matrix(float4x4 transform) {
    float3x3 axes = transpose((float3x3)transform);
    float3x3 cofactor = float3x3(
        cross(axes[1], axes[2]),
        cross(axes[2], axes[0]),
        cross(axes[0], axes[1])
    );
    float handedness = dot(axes[0], cofactor[0]) < 0.0 ? -1.0 : 1.0;

    return transpose(cofactor) * handedness;
}
