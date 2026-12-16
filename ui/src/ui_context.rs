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
use yakui::paint::{TextureChange, TextureFormat};
use input::{HardwarePointerKeyCodes, InputHandler};
use logger::warn;
use render::{ClipArea, UiDrawCall, UiDrawLayer, UiFrame, UiImageChange, UiImageId, UiVertex};
use rhi::Format;
use crate::theme::Theme;
use crate::ui_renderer::UiRenderer;
use statistics::UiStatistics;

pub struct UiContext {
    handle: Yakui,

    ui_renderer: Arc<dyn UiRenderer>,

    image_ids: HashMap<ManagedTextureId, UiImageId>,
    next_image_index: u32,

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

            image_ids: HashMap::new(),
            next_image_index: 0,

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

    pub fn build_ui_frame(&mut self) -> UiFrame {
        let paint_dom = self.handle.paint();

        let mut image_changes = Vec::new();

        for (texture_id, change) in paint_dom.texture_edits() {
            match change {
                TextureChange::Added | TextureChange::Modified => {
                    let texture = paint_dom.texture(texture_id).expect("Texture must exist");
                    let size = texture.size();

                    let format = match texture.format() {
                        TextureFormat::R8 => Format::R8Unorm,
                        TextureFormat::Rgba8Srgb => Format::Rgba8UnormSrgb,
                        _ => unimplemented!(),
                    };

                    let id = *self.image_ids.entry(texture_id).or_insert_with(|| {
                        let id = UiImageId { index: self.next_image_index };

                        self.next_image_index += 1;

                        id
                    });

                    image_changes.push(UiImageChange::Write {
                        id,
                        size: Extent2D { width: size.x, height: size.y },
                        format,
                        pixels: texture.data().to_vec(),
                    });
                }
                TextureChange::Removed => {
                    if let Some(id) = self.image_ids.remove(&texture_id) {
                        image_changes.push(UiImageChange::Remove { id });
                    }
                }
            }
        }

        let mut draw_layers = Vec::new();

        let mut indices = Vec::new();
        let mut vertices = Vec::new();

        for layer in paint_dom.layers().iter() {
            let mut draw_calls = Vec::new();

            for call in layer.calls.iter() {
                let image = if let Some(texture_id) = call.texture {
                    match texture_id {
                        TextureId::Managed(managed_texture_id) => {
                            let image = self.image_ids.get(&managed_texture_id).copied();

                            if image.is_none() {
                                warn!("Texture id expected, but not found");
                            }

                            image
                        }
                        TextureId::User(_id) => {
                            warn!("User images are not yet supported");

                            continue;
                        }
                    }
                } else {
                    None
                };

                draw_calls.push(UiDrawCall {
                    index_count: call.indices.len(),
                    index_offset: indices.len(),
                    vertex_offset: vertices.len(),

                    clip: call.clip.map(|clip| {
                        ClipArea {
                            position: clip.pos().to_array().map(|x| x as i32),
                            size: clip.size().to_array().map(|x| x as u32),
                        }
                    }),

                    image,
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

            draw_layers.push(UiDrawLayer {
                draw_calls,
            })
        }

        self.index_used = indices.len() as u32;
        self.vertex_used = vertices.len() as u32;

        UiFrame {
            indices,
            vertices,

            draw_layers,

            image_changes,
        }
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
