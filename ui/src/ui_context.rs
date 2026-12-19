use settings::EngineSettingsHandler;
use statistics::AmberLumeStatistics;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use yakui::{Color, ManagedTextureId, Rect, TextureId, Vec2, Yakui};
use anyhow::Result;
use math::{Extent2D, Vec4};
use yakui::event::Event;
use yakui::input::MouseButton as YakuiMouseButton;
use yakui::paint::{Pipeline, TextureChange};
use input::{HardwarePointerKeyCodes, InputHandler};
use render::{ClipArea, UiDrawCall, UiFrame, UiPaint, UiVertex};
use rhi::SampledImageIndex;
use stores::{Resource, Store};
use utils::Duplicate;
use crate::texture::texture_bytes::texture_bytes;
use crate::theme::Theme;
use crate::ui_renderer::UiRenderer;
use statistics::UiStatistics;

pub struct UiContext {
    handle: Yakui,

    ui_renderer: Arc<dyn UiRenderer>,

    textures: HashMap<ManagedTextureId, Vec<Duplicate<Resource>>>,

    index_used: u32,
    vertex_used: u32,

    time: Instant,

    pub theme: Theme,

    pub delta_time: f32,
}

impl UiContext {
    pub fn new(ui_renderer: Arc<dyn UiRenderer>) -> Result<Self> {
        let handle = Yakui::new();

        Ok(Self {
            handle,

            ui_renderer,

            textures: HashMap::new(),

            index_used: 0,
            vertex_used: 0,

            time: Instant::now(),

            theme: Theme {
                background: Color::BLACK,
                surface: Color::rgba(50, 50, 50, 255),
            },

            delta_time: 0.0,
        })
    }

    pub fn resize(&mut self, size: Extent2D) {
        let size = Vec2::new(size.width as f32, size.height as f32);

        self.handle.set_surface_size(size);
        self.handle.set_unscaled_viewport(Rect::from_pos_size(Vec2::ZERO, size));
    }

    pub fn render_ui(
        &mut self,
        input: &mut InputHandler,
        settings_handler: &EngineSettingsHandler,
        statistics: &AmberLumeStatistics,
        picked_entity: Option<u32>,
    ) {
        let now = Instant::now();
        let delta_time = now - self.time;

        self.time = now;
        self.delta_time = delta_time.as_secs_f32();

        self.handle.start();

        self.ui_renderer.render(&self, input, settings_handler, statistics, picked_entity);

        self.handle.finish();
    }

    pub fn build_ui_frame(&mut self, textures: &Store) -> Result<UiFrame> {
        let paint_dom = self.handle.paint();

        for (texture_id, change) in paint_dom.texture_edits() {
            match change {
                TextureChange::Added | TextureChange::Modified => {
                    let texture = paint_dom.texture(texture_id).expect("Texture must exist");
                    let version = textures.insert(texture_bytes(texture))?;

                    self.textures.entry(texture_id).or_default().push(version);
                }
                TextureChange::Removed => {
                    self.textures.remove(&texture_id);
                }
            }
        }

        for versions in self.textures.values_mut() {
            if let Some(loaded) = versions.iter().rposition(|version| version.is_loaded()) {
                versions.drain(..loaded);
            }
        }

        let mut draw_calls = Vec::new();

        let mut indices = Vec::new();
        let mut vertices = Vec::new();

        for call in paint_dom.layers().iter().flat_map(|layer| &layer.calls) {
            let paint = match call.texture {
                Some(texture_id) => {
                    let place = match texture_id {
                        TextureId::Managed(managed_texture_id) => {
                            let loaded = self
                                .textures
                                .get(&managed_texture_id)
                                .and_then(|versions| versions.first())
                                .filter(|version| version.is_loaded());

                            let Some(version) = loaded else {
                                continue;
                            };

                            SampledImageIndex { index: version.id.index }
                        }
                        TextureId::User(index) => SampledImageIndex { index: index as u32 },
                    };

                    match call.pipeline {
                        Pipeline::Main => UiPaint::Image { place },
                        Pipeline::Text => UiPaint::Text { place },
                        pipeline => unimplemented!("Unsupported paint pipeline {:?}", pipeline),
                    }
                }
                None => UiPaint::Color,
            };

            draw_calls.push(UiDrawCall {
                index_count: call.indices.len() as u32,
                index_offset: indices.len() as u32,
                vertex_offset: vertices.len() as u32,

                clip: call.clip.map(|clip| {
                    ClipArea {
                        position: clip.pos().to_array().map(|x| x as i32),
                        size: clip.size().to_array().map(|x| x as u32),
                    }
                }),

                paint,
            });

            indices.extend(call.indices.iter().map(|i| *i as u32));
            vertices.extend(call.vertices.iter().map(|vertex| {
                UiVertex {
                    position: math::Vec2::from_array(vertex.position.to_array()),
                    tex_coords: math::Vec2::from_array(vertex.texcoord.to_array()),
                    color: Vec4::from_array(vertex.color.to_array()),
                }
            }));
        }

        self.index_used = indices.len() as u32;
        self.vertex_used = vertices.len() as u32;

        Ok(UiFrame {
            indices,
            vertices,

            draw_calls,
        })
    }

    pub fn handle_input(&mut self, input: &mut InputHandler) {
        if let Some(position) = input.position(false) {
            let sunk = self.handle.handle_event(Event::CursorMoved(Some(Vec2::new(position.x, position.y))));

            if sunk {
                input.position(true);
            }
        }

        if let Some(scroll) = input.scroll(false) {
            let sunk = self.handle.handle_event(Event::MouseScroll {
                delta: Vec2::new(scroll.x, scroll.y),
            });

            if sunk {
                input.scroll(true);
            }
        }

        for index in 0..HardwarePointerKeyCodes::Count as u32 {
            let code = HardwarePointerKeyCodes::from_index(index);

            let button = match code {
                HardwarePointerKeyCodes::Left => YakuiMouseButton::One,
                HardwarePointerKeyCodes::Right => YakuiMouseButton::Two,
                HardwarePointerKeyCodes::Middle => YakuiMouseButton::Three,
                _ => continue,
            };

            if input.button(code, false).is_just_pressed() {
                let sunk = self.handle.handle_event(Event::MouseButtonChanged { button, down: true });

                if sunk {
                    input.button(code, true);
                }
            }

            if input.button(code, false).is_just_released() {
                let sunk = self.handle.handle_event(Event::MouseButtonChanged { button, down: false });

                if sunk {
                    input.button(code, true);
                }
            }
        }
    }
    
    pub fn statistics(&self) -> UiStatistics {
        UiStatistics {
            index_used: self.index_used,
            vertex_used: self.vertex_used,
        }
    }
}
