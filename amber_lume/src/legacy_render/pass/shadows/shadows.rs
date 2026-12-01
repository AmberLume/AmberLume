use legacy_render_graph::VirtualReadback;
use statistics::CascadeStatisticsGPU;
use statistics::CullingIndirectRequestStatisticsGPU;
use legacy_render_graph::VirtualData;
use render_snapshot::RenderSnapshot;
use gpu_data::MaterialGPU;
use anyhow::Result;
use ash::vk::Format;
use std::array::from_fn;
use crate::limits::RenderLimits;
use gpu::FrameProfiler;
use crate::legacy_render::pass::temporal_denoise::denoise_signal::DenoiseSignal;
use crate::legacy_render::pass::temporal_denoise::temporal_denoise_pass::TemporalDenoisePass;
use crate::legacy_render::pass::culling_indirect::cull_request::CullRequest;
use legacy_render_graph::DrawBucket;
use crate::legacy_render::draw_pool::draw_pool::DrawPool;
use crate::legacy_render::pass::culling_indirect::culling_indirect_pass::CullingIndirectPass;
use crate::legacy_render::pass_resources::pass_resources::PassResources;
use crate::legacy_render::pass_resources::ray_tracing_handles::RayTracingHandles;
use crate::legacy_render::pass::shadows::cascade_compute::cascade_compute_pass::CascadeComputePass;
use crate::legacy_render::pass::shadows::depth_reduce::depth_reduce_pass::DepthReducePass;
use crate::legacy_render::pass::shadows::rt_shadow::rt_shadow_pass::RTShadowPass;
use crate::legacy_render::pass::shadows::rt_transmissive_shadow::rt_transmissive_shadow_pass::RTTransmissiveShadowPass;
use crate::legacy_render::pass::shadows::shadow_resolve::shadow_resolve_pass::ShadowResolvePass;
use crate::legacy_render::pass::shadows::cascade_shadows::cascade_shadows_pass::CascadeShadowsPass;
use legacy_render_graph::PassGraph;
use legacy_render_graph::VirtualBuffer;
use legacy_render_graph::ImageBlueprint;
use legacy_render_graph::ImageSize;
use legacy_render_graph::VirtualImage;
use settings::LegacyRenderSettings;

pub struct Shadows {
    pub history: [VirtualImage; 2],
    pub colored: bool,
}

impl Shadows {
    pub fn build(
        pass_graph: &mut PassGraph,
        resources: &PassResources,
        profiler: &FrameProfiler,
        settings: &LegacyRenderSettings,
        limits: &RenderLimits,
        depth_image: VirtualImage,
        normal_image: VirtualImage,
        velocity_image: VirtualImage,
        scene_buffer: VirtualBuffer,
        camera_buffer: VirtualBuffer,
        entity_buffer: VirtualBuffer,
        draw_pool: DrawPool,
        shadow_bucket: DrawBucket,
        cascade_cull_requests_buffer: VirtualBuffer,
        guide_a: VirtualImage,
        guide_b: VirtualImage,
        ray_tracing_handles: Option<RayTracingHandles>,
        shared_render_settings: VirtualData<LegacyRenderSettings>,
        shared_render_snapshot: VirtualData<RenderSnapshot>,
        cascade_culling_statistics: VirtualReadback<CullingIndirectRequestStatisticsGPU>,
        cascade_compute_statistics: VirtualReadback<CascadeStatisticsGPU>,
    ) -> Result<Self> {
        let shadow_enabled = settings.shadow_enabled.value;
        let transmissive = ray_tracing_handles.is_some() && settings.transmissive_shadows.value;
        let denoise = settings.shadow_denoise.value;

        let shadow_raw_image = pass_graph.create_image(
            "shadow_raw",
            ImageBlueprint::storage(
                ImageSize::render_full(),
                if transmissive {
                    Format::R16G16B16A16_SFLOAT
                } else {
                    Format::R16_SFLOAT
                },
            ),
        );

        let Some(ray_tracing_handles) = ray_tracing_handles else {
            let shadow_map_image = pass_graph.create_image(
                "global_shadow_array",
                ImageBlueprint::shadow_map(
                    ImageSize::absolute(
                        limits.shadow_map_limits.resolution,
                        limits.shadow_map_limits.resolution,
                    ),
                    limits.shadow_map_limits.format.vulkan(),
                    limits.shadow_map_limits.cascade_count,
                ),
            );
            let shadow_cascades_buffer = pass_graph.create_device_buffer("shadow_cascades", false);

            if shadow_enabled {
                let depth_reduce_result_buffer = pass_graph.create_upload_buffer("depth_reduce_result", false);
                let cascade_culling_views_buffer = pass_graph.create_device_buffer("cascade_culling_views", false);

                pass_graph.add_pass(
                    DepthReducePass::create(
                        resources,
                        depth_image,
                        depth_reduce_result_buffer,
                        limits.shadow_map_limits.z_far_sample_stride,
                    )?,
                    profiler,
                );
                pass_graph.add_pass(
                    CascadeComputePass::create(
                        resources,
                        limits.shadow_map_limits,
                        scene_buffer,
                        camera_buffer,
                        depth_reduce_result_buffer,
                        cascade_culling_views_buffer,
                        shadow_cascades_buffer,
                        cascade_compute_statistics,
                    )?,
                    profiler,
                );
                pass_graph.add_pass(
                    CullingIndirectPass::create(
                        resources,
                        "cascade_culling_indirect",
                        limits.shadow_map_limits.cascade_count,
                        true,
                        camera_buffer,
                        entity_buffer,
                        cascade_culling_views_buffer,
                        draw_pool,
                        vec![
                            CullRequest { accept_mask: MaterialGPU::FLAG_ALPHA_OPAQUE | MaterialGPU::FLAG_ALPHA_MASK, bucket: shadow_bucket },
                        ],
                        cascade_cull_requests_buffer,
                        shared_render_snapshot,
                        cascade_culling_statistics,
                    )?,
                    profiler,
                );
                pass_graph.add_pass(
                    CascadeShadowsPass::create(
                        resources,
                        limits.shadow_map_limits.cascade_count,
                        limits.shadow_map_limits.format.vulkan(),
                        shadow_map_image,
                        entity_buffer,
                        shadow_cascades_buffer,
                        draw_pool,
                        shadow_bucket,
                    )?,
                    profiler,
                );
            }

            pass_graph.add_pass(
                ShadowResolvePass::create(
                    resources,
                    depth_image,
                    normal_image,
                    shadow_map_image,
                    shadow_raw_image,
                    scene_buffer,
                    camera_buffer,
                    shadow_cascades_buffer,
                    limits.shadow_map_limits,
                    shared_render_settings,
                )?,
                profiler,
            );

            return Ok(Self {
                history: [shadow_raw_image, shadow_raw_image],
                colored: false,
            });
        };

        if transmissive {
            pass_graph.add_pass(
                RTTransmissiveShadowPass::create(
                    resources,
                    depth_image,
                    normal_image,
                    shadow_raw_image,
                    scene_buffer,
                    camera_buffer,
                    entity_buffer,
                    ray_tracing_handles.tlas,
                    ray_tracing_handles.blas,
                    shared_render_settings,
                )?,
                profiler,
            );
        } else {
            pass_graph.add_pass(
                RTShadowPass::create(
                    resources,
                    depth_image,
                    normal_image,
                    shadow_raw_image,
                    scene_buffer,
                    camera_buffer,
                    ray_tracing_handles.tlas,
                    ray_tracing_handles.blas,
                    shared_render_settings,
                )?,
                profiler,
            );
        }

        if !denoise {
            return Ok(Self {
                history: [shadow_raw_image, shadow_raw_image],
                colored: transmissive,
            });
        }

        let history: [VirtualImage; 2] = from_fn(|index| {
            pass_graph.create_image(
                if index == 0 {
                    "shadow_history_a"
                } else {
                    "shadow_history_b"
                },
                ImageBlueprint::storage(ImageSize::render_full(), Format::R16G16B16A16_SFLOAT),
            )
        });

        pass_graph.add_pass(
            TemporalDenoisePass::create(
                resources,
                shadow_raw_image,
                velocity_image,
                guide_a,
                guide_b,
                history[0],
                history[1],
                DenoiseSignal::Shadow { colored: transmissive },
                shared_render_settings,
            )?,
            profiler,
        );

        Ok(Self { history, colored: transmissive })
    }
}
