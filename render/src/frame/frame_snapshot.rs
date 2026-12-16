use crate::ui::ui_frame::UiFrame;
use render_snapshot::{RenderSnapshot, TerrainFrame};

pub struct FrameSnapshot {
    pub frame_number: u64,

    pub snapshot: RenderSnapshot,
    pub terrain: TerrainFrame,
    pub ui: UiFrame,
}
