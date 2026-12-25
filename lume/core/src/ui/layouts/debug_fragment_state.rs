use yakui::{checkbox, column, pad, text, Color, Constraints, CrossAxisAlignment, MainAxisAlignment, Vec2};
use yakui::widgets::{ConstrainedBox, List, Pad, Slider, Text};
use gpu::{CpuMetaEntry, ZoneEntry};
use gpu::MetaValue;
use gpu::ZoneKind;
use statistics::CullingIndirectRequestStatisticsGPU;
use statistics::DrawSortStatisticsGPU;
use statistics::CascadeStatisticsGPU;
use index_allocator::IndexManagerStatistics;
use index_allocator::RangeAllocatorStatistics;
use metric_store::MetricNode;
use settings::{ChoiceSetting, RangeSetting, SwitchSetting};
use settings::EngineSettingsHandler;
use statistics::AmberLumeStatistics;
use statistics::MetricSnapshots;
use ui::Theme;
use crate::ui::widgets::tabs::tabs;

const BUFFER_META_PREFIX: &str = "heap.";

pub struct DebugFragmentState;

impl DebugFragmentState {
    pub fn create() -> Self {
        Self {}
    }

    pub fn render(
        &mut self,
        theme: &Theme,
        settings_handler: &EngineSettingsHandler,
        statistics: &AmberLumeStatistics,
        metric_snapshots: &MetricSnapshots,
    ) {
        tabs(&theme, &[
            ("Resource", &|| {
                pad(Pad::all(12.0), || {
                    let passes = &statistics.resources;
                    column(|| {
                        resource_usage_statistics("Pipeline", &statistics.pipelines.pipeline_provider.index);
                        resource_usage_statistics("Compute pipeline", &statistics.pipelines.compute_pipeline_provider.index);

                        resource_usage_statistics("Mesh", &passes.mesh_provider.index);
                        range_allocator_statistics("Indices", &passes.mesh_provider.backend.index);
                        range_allocator_statistics("Vertices", &passes.mesh_provider.backend.vertex);
                        range_allocator_statistics("Vertex uvs", &passes.mesh_provider.backend.vertex_uv);
                        range_allocator_statistics("Vertex skins", &passes.mesh_provider.backend.vertex_skin);
                        range_allocator_statistics("Submeshes", &passes.mesh_provider.backend.submesh);
                        range_allocator_statistics("Submesh bounds", &passes.mesh_provider.backend.submesh_bounds);
                        resource_usage_statistics("Skeleton", &passes.skeleton_provider.index);
                        range_allocator_statistics("Bones", &passes.skeleton_provider.backend.bone);
                        resource_usage_statistics("Animation", &passes.animation_provider.index);
                        range_allocator_statistics("Animation frame", &passes.animation_provider.backend.frames);
                        resource_usage_statistics("Material", &passes.material_provider.index);
                        resource_usage_statistics("Image", &passes.image_provider.index);

                        metric_nodes(&metric_snapshots.resources.nodes, 0);
                    });
                });
            }),
            ("CPU", &|| {
                pad(Pad::all(12.0), || {
                    column(|| {
                        for zone in statistics.frame_profile.zones.iter().filter(|z| z.kind == ZoneKind::Cpu) {
                            let depth = zone_depth(&statistics.frame_profile.zones, zone);
                            let indent: String = "  ".repeat(depth);

                            statistic_clipped_time(&format!("{}{}", indent, zone.name), zone.duration_ns);
                        }

                        metric_nodes(&metric_snapshots.render.nodes, 0);
                    });
                });
            }),
            ("GPU", &|| {
                pad(Pad::all(12.0), || {
                    column(|| {
                        for zone in statistics.frame_profile.zones.iter().filter(|z| z.kind == ZoneKind::Gpu) {
                            statistic_clipped_time(zone.name, zone.duration_ns);
                        }
                    });
                });
            }),
            ("Meta", &|| {
                pad(Pad::all(12.0), || {
                    column(|| {
                        let entries = statistics.frame_profile.cpu_meta.iter()
                            .filter(|entry| !entry.name.starts_with(BUFFER_META_PREFIX));

                        for entry in entries {
                            cpu_meta_entry(entry);
                        }

                        culling_meta("Main culling", statistics.render.main_culling.as_deref());
                        culling_meta("Cascade culling", statistics.render.cascade_culling.as_deref());
                        draw_sort_meta(statistics.render.draw_sort.as_ref());
                        cascade_compute_meta(statistics.render.cascade_compute.as_deref());
                    });
                });
            }),
            ("Buffers", &|| {
                pad(Pad::all(12.0), || {
                    column(|| {
                        let entries = statistics.frame_profile.cpu_meta.iter()
                            .filter(|entry| entry.name.starts_with(BUFFER_META_PREFIX));

                        for entry in entries {
                            buffer_meta_entry(entry);
                        }
                    });
                });
            }),
            ("Render", &|| {
                pad(Pad::all(12.0), || {
                    tabs(theme, &[
                        ("General", &|| {
                            column(|| {
                                choice_option(settings_handler.settings().render.present_mode, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.present_mode.set(new_value);
                                    });
                                });
                                switch_option(settings_handler.settings().render.fsr_enabled, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.fsr_enabled.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.render_scale, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.render_scale.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.exposure, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.exposure.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.saturation, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.saturation.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.contrast, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.contrast.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.offset_r, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.offset_r.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.offset_g, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.offset_g.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.offset_b, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.offset_b.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.gamma_r, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gamma_r.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.gamma_g, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gamma_g.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.gamma_b, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gamma_b.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.gain_r, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gain_r.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.gain_g, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gain_g.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.gain_b, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gain_b.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.bloom_intensity, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.bloom_intensity.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.bloom_threshold, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.bloom_threshold.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.sharpness, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.sharpness.set(new_value);
                                    });
                                });
                                choice_option(settings_handler.settings().render.debug_layer, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.debug_layer.set(new_value);
                                    });
                                });

                                let debug_layer_value = settings_handler.settings().render.debug_layer.value;
                                if debug_layer_value == 5 || debug_layer_value == 6 {
                                    slider_option(settings_handler.settings().render.hiz_mip, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.hiz_mip.set(new_value);
                                        });
                                    });
                                }

                                if statistics.render.hdr_supported {
                                    switch_option(settings_handler.settings().render.hdr, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.hdr.set(new_value);
                                        });
                                    });

                                    if settings_handler.settings().render.hdr.value {
                                        slider_option(settings_handler.settings().render.paper_white, |new_value| {
                                            settings_handler.update(|settings| {
                                                settings.render.paper_white.set(new_value);
                                            });
                                        });
                                        slider_option(settings_handler.settings().render.hdr_peak, |new_value| {
                                            settings_handler.update(|settings| {
                                                settings.render.hdr_peak.set(new_value);
                                            });
                                        });
                                    }
                                } else {
                                    let mut text = Text::new(16.0, String::from("HDR: not supported"));
                                    text.style.color = Color::rgb(128, 128, 128);
                                    text.show();
                                }
                            });
                        }),
                        ("Shadows", &|| {
                            column(|| {
                                switch_option(settings_handler.settings().render.shadow_enabled, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.shadow_enabled.set(new_value);
                                    });
                                });

                                if !settings_handler.settings().render.shadow_enabled.value {
                                    return;
                                }

                                let ray_tracing_supported = statistics.ray_tracing_supported;

                                if ray_tracing_supported {
                                    switch_option(settings_handler.settings().render.rt_shadows, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.rt_shadows.set(new_value);
                                        });
                                    });
                                } else {
                                    let mut text = Text::new(16.0, String::from("RT shadows: not supported"));
                                    text.style.color = Color::rgb(128, 128, 128);
                                    text.show();
                                }

                                let rt_shadows_active = ray_tracing_supported
                                    && settings_handler.settings().render.rt_shadows.value;

                                if rt_shadows_active {
                                    switch_option(settings_handler.settings().render.transmissive_shadows, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.transmissive_shadows.set(new_value);
                                        });
                                    });
                                    slider_option(settings_handler.settings().render.shadow_softness, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.shadow_softness.set(new_value);
                                        });
                                    });
                                    slider_option(settings_handler.settings().render.shadow_samples, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.shadow_samples.set(new_value);
                                        });
                                    });
                                    switch_option(settings_handler.settings().render.shadow_denoise, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.shadow_denoise.set(new_value);
                                        });
                                    });

                                    if settings_handler.settings().render.shadow_denoise.value {
                                        slider_option(settings_handler.settings().render.denoise_history, |new_value| {
                                            settings_handler.update(|settings| {
                                                settings.render.denoise_history.set(new_value);
                                            });
                                        });
                                    }
                                }
                            });
                        }),
                        ("AO", &|| {
                            column(|| {
                                switch_option(settings_handler.settings().render.ao_enabled, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.ao_enabled.set(new_value);
                                    });
                                });

                                if !settings_handler.settings().render.ao_enabled.value {
                                    return;
                                }

                                let ray_tracing_supported = statistics.ray_tracing_supported;

                                if ray_tracing_supported {
                                    switch_option(settings_handler.settings().render.rt_ao, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.rt_ao.set(new_value);
                                        });
                                    });
                                } else {
                                    let mut text = Text::new(16.0, String::from("RT AO: not supported"));
                                    text.style.color = Color::rgb(128, 128, 128);
                                    text.show();
                                }

                                switch_option(settings_handler.settings().render.ao_spatial, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.ao_spatial.set(new_value);
                                    });
                                });

                                let rt_ao_active = ray_tracing_supported
                                    && settings_handler.settings().render.rt_ao.value;

                                slider_option(settings_handler.settings().render.gtao_radius, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gtao_radius.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.gtao_power, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.gtao_power.set(new_value);
                                    });
                                });
                                slider_option(settings_handler.settings().render.denoise_history, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.denoise_history.set(new_value);
                                    });
                                });

                                if rt_ao_active {
                                    slider_option(settings_handler.settings().render.ao_samples, |new_value| {
                                        settings_handler.update(|settings| {
                                            settings.render.ao_samples.set(new_value);
                                        });
                                    });
                                }
                            });
                        }),
                        ("Terrain", &|| {
                            column(|| {
                                switch_option(settings_handler.settings().render.terrain_freeze_observer, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.terrain_freeze_observer.set(new_value);
                                    });
                                });
                                switch_option(settings_handler.settings().render.terrain_vertex_points, |new_value| {
                                    settings_handler.update(|settings| {
                                        settings.render.terrain_vertex_points.set(new_value);
                                    });
                                });
                            });
                        }),
                    ], 0);
                });
            }),
            ("Light", &|| {
                pad(Pad::all(12.0), || {
                    column(|| {
                        switch_option(settings_handler.settings().light.auto_day_night, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.auto_day_night.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.direction_x, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.direction_x.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.direction_y, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.direction_y.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.direction_z, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.direction_z.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.color_r, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.color_r.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.color_g, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.color_g.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.color_b, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.color_b.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.intensity, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.intensity.set(new_value);
                            });
                        });
                        slider_option(settings_handler.settings().light.ibl_intensity, |new_value| {
                            settings_handler.update(|settings| {
                                settings.light.ibl_intensity.set(new_value);
                            });
                        });
                    });
                });
            }),
            ("Physics", &|| {
                pad(Pad::all(12.0), || {
                    column(|| {
                        switch_option(settings_handler.settings().render.collider_rendering, |new_value| {
                            settings_handler.update(|settings| {
                                settings.render.collider_rendering.set(new_value);
                            })
                        });
                        switch_option(settings_handler.settings().debug.physics_interpolation, |new_value| {
                            settings_handler.update(|settings| {
                                settings.debug.physics_interpolation.set(new_value);
                            })
                        });
                        switch_option(settings_handler.settings().debug.physics_paused, |new_value| {
                            settings_handler.update(|settings| {
                                settings.debug.physics_paused.set(new_value);
                            });
                        });
                    });
                });
            }),
        ], 0);
    }
}

fn resource_usage_statistics(title: &str, value: &IndexManagerStatistics) {
    let capacity = value.capacity;
    let used = value.used;

    let percentage = used as f32 / capacity as f32 * 100.0;

    let mut text = Text::new(16.0, format!("{} indices: {}/{} ({:.3}%)", title, used, capacity, percentage));
    text.style.color = Color::WHITE;
    text.show();
}

fn range_allocator_statistics(title: &str, value: &RangeAllocatorStatistics) {
    let percentage = value.used as f32 / value.capacity as f32 * 100.0;
    
    let mut text = Text::new(16.0, format!(
        "{} used {}/{} ({:.3}%), largest {}, fragmentation: {}",
        title,
        value.used,
        value.capacity,
        percentage,
        value.largest_free,
        value.fragmentation,
    ));
    text.style.color = Color::WHITE;
    text.show();
}

fn statistic_clipped_time(title: &str, value: u64) {
    let mut text = Text::new(16.0, format!(
        "{}: {:.3}ms",
        title,
        from_ns_to_ms(value),
    ));
    text.style.color = Color::WHITE;
    text.show();
}

fn switch_option(setting: SwitchSetting, on_change: impl FnOnce(bool)) {
    let value = format!("{}: ", setting.title);

    let mut row = List::row();
    row.main_axis_alignment = MainAxisAlignment::Start;
    row.cross_axis_alignment = CrossAxisAlignment::Center;

    row.show(|| {
        text(16.0, value);

        pad(Pad::all(4.0), || {
            let checkbox = checkbox(setting.value);

            if checkbox.checked != setting.value {
                on_change(checkbox.checked);
            }
        });
    });
}

fn choice_option(setting: ChoiceSetting, on_change: impl FnOnce(usize)) {
    text(16.0, format!("{}:", setting.title));

    let mut selected = None;

    for (index, option) in setting.options.iter().enumerate() {
        let mut row = List::row();
        row.main_axis_alignment = MainAxisAlignment::Start;
        row.cross_axis_alignment = CrossAxisAlignment::Center;

        row.show(|| {
            pad(Pad::all(4.0), || {
                let check = checkbox(setting.value == index);

                if check.checked && setting.value != index {
                    selected = Some(index);
                }
            });

            text(16.0, option.to_string());
        });
    }

    if let Some(index) = selected {
        on_change(index);
    }
}

fn slider_option(setting: RangeSetting, on_change: impl FnOnce(f32)) {
    let value = format!("{}: {:.2}", setting.title, setting.value);

    let mut row = List::row();
    row.main_axis_alignment = MainAxisAlignment::Start;
    row.cross_axis_alignment = CrossAxisAlignment::Center;

    row.show(|| {
        ConstrainedBox::new(Constraints {
            min: Vec2::new(140.0, 0.0),
            max: Vec2::new(140.0, f32::INFINITY),
        }).show(|| {
            text(16.0, value);
        });

        pad(Pad::all(4.0), || {
            ConstrainedBox::new(Constraints {
                min: Vec2::new(450.0, 0.0),
                max: Vec2::new(450.0, f32::INFINITY),
            }).show(|| {
                let slider = Slider::new(
                    setting.value as f64,
                    setting.min as f64,
                    setting.max as f64,
                ).show();

                if let Some(new_value) = slider.value {
                    on_change(new_value as f32);
                }
            });
        });
    });
}

fn from_ns_to_ms(ns: u64) -> f32 {
    ns as f32 / 1_000_000.0
}

fn culling_meta(title: &str, requests: Option<&[CullingIndirectRequestStatisticsGPU]>) {
    let Some(requests) = requests.filter(|requests| !requests.is_empty()) else {
        return;
    };

    let mut header = Text::new(16.0, format!("{}:", title));
    header.style.color = Color::WHITE;
    header.show();

    for (index, request) in requests.iter().enumerate() {
        if request.submeshes_rendered == 0 && request.submeshes_culled == 0 && request.submeshes_dropped == 0 {
            continue;
        }

        let mut text = Text::new(16.0, format!(
            "  request {}: rendered {}, culled {}, dropped {}",
            index,
            request.submeshes_rendered,
            request.submeshes_culled,
            request.submeshes_dropped,
        ));
        text.style.color = Color::WHITE;
        text.show();
    }
}

fn buffer_meta_entry(entry: &CpuMetaEntry) {
    let value = match entry.value {
        MetaValue::U32(v) => grouped(v as u64),
        MetaValue::U64(v) => grouped(v),
        MetaValue::F32(v) => format!("{:.3}", v),
        MetaValue::F64(v) => format!("{:.3}", v),
    };

    let name = entry.name.strip_prefix(BUFFER_META_PREFIX).unwrap_or(entry.name);

    let mut text = Text::new(16.0, format!("{}: {}", name, value));
    text.style.color = Color::WHITE;
    text.show();
}

fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(' ');
        }

        grouped.push(digit);
    }

    grouped
}

fn cpu_meta_entry(entry: &CpuMetaEntry) {
    let value = match entry.value {
        MetaValue::U32(v) => format!("{}", v),
        MetaValue::U64(v) => format!("{}", v),
        MetaValue::F32(v) => format!("{:.3}", v),
        MetaValue::F64(v) => format!("{:.3}", v),
    };

    let mut text = Text::new(16.0, format!("{}: {}", entry.name, value));
    text.style.color = Color::WHITE;
    text.show();
}

fn draw_sort_meta(sort: Option<&DrawSortStatisticsGPU>) {
    let Some(sort) = sort else {
        return;
    };

    let mut text = Text::new(16.0, format!(
        "Transparent sort: {} sorted, {} unsorted",
        sort.sorted_count,
        sort.unsorted_count,
    ));
    text.style.color = if sort.unsorted_count > 0 { Color::RED } else { Color::WHITE };
    text.show();
}

fn cascade_compute_meta(cascades: Option<&[CascadeStatisticsGPU]>) {
    let Some(cascades) = cascades.filter(|cascades| !cascades.is_empty()) else {
        return;
    };

    let z_max = cascades.first().map(|c| c.z_max).unwrap_or(0.0);

    let mut header = Text::new(16.0, format!("SDSM: max distance {:.2}m", z_max));
    header.style.color = Color::WHITE;
    header.show();

    let mut cascades_header = Text::new(16.0, String::from("Cascades:"));
    cascades_header.style.color = Color::WHITE;
    cascades_header.show();

    for (index, cascade) in cascades.iter().enumerate() {
        let mut text = Text::new(16.0, format!(
            "  {}: {:.2}m -> {:.2}m, radius {:.2}m",
            index,
            cascade.range_start,
            cascade.range_end,
            cascade.world_radius,
        ));
        text.style.color = Color::WHITE;
        text.show();
    }
}

fn metric_nodes(nodes: &[MetricNode], depth: usize) {
    let indent = "  ".repeat(depth);

    for node in nodes {
        let line = match node {
            MetricNode::Container { name, .. } => format!("{}{}", indent, name),
            MetricNode::Measurement { name, range } => {
                let duration = from_ns_to_ms(range.duration().as_nanos() as u64);

                format!("{}{}: {:.3}ms", indent, name, duration)
            }
            MetricNode::Count { name, value } => format!("{}{}: {}", indent, name, value),
            MetricNode::Number { name, value } => format!("{}{}: {:.3}", indent, name, value),
            MetricNode::Boolean { name, value } => format!("{}{}: {}", indent, name, value),
            MetricNode::Bytes { name, value } => format!("{}{}: {}", indent, name, grouped(*value)),
            MetricNode::Timestamp { name, value } => format!("{}{}: {}", indent, name, grouped(*value)),
        };

        let mut text = Text::new(16.0, line);
        text.style.color = Color::WHITE;
        text.show();

        if let MetricNode::Container { children, .. } = node {
            metric_nodes(children, depth + 1);
        }
    }
}

fn zone_depth(zones: &[ZoneEntry], zone: &ZoneEntry) -> usize {
    let mut depth = 0;
    let mut current = zone.parent;
    while let Some(parent_id) = current {
        depth += 1;
        current = zones.iter().find(|z| z.id == parent_id).and_then(|z| z.parent);
    }
    depth
}
