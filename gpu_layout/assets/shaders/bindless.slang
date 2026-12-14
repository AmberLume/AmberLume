static const uint BINDLESS_SET = 0;

static const uint BINDING_SAMPLERS = 0;
static const uint BINDING_SAMPLED_IMAGES = 1;
static const uint BINDING_STORAGE_IMAGES = 2;

[[vk::binding(BINDING_SAMPLERS, BINDLESS_SET)]] SamplerState samplers[];
[[vk::binding(BINDING_SAMPLERS, BINDLESS_SET)]] SamplerComparisonState comparison_samplers[];

[[vk::binding(BINDING_SAMPLED_IMAGES, BINDLESS_SET)]] Texture2D textures[];
[[vk::binding(BINDING_SAMPLED_IMAGES, BINDLESS_SET)]] Texture2D<uint> uint_textures[];
[[vk::binding(BINDING_SAMPLED_IMAGES, BINDLESS_SET)]] Texture2DArray texture_arrays[];

[[vk::binding(BINDING_STORAGE_IMAGES, BINDLESS_SET)]] [[vk::image_format("r16f")]] RWTexture2D<float> storage_images_r16f[];
[[vk::binding(BINDING_STORAGE_IMAGES, BINDLESS_SET)]] [[vk::image_format("rgba16f")]] RWTexture2D<float4> storage_images_rgba16f[];
[[vk::binding(BINDING_STORAGE_IMAGES, BINDLESS_SET)]] [[vk::image_format("r32ui")]] RWTexture2D<uint> storage_images_r32ui[];
