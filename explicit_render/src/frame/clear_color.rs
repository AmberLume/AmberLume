use explicit_rhi::ClearColor;
use std::f32::consts::TAU;

const PERIOD: f32 = 6.0;

pub(crate) fn clear_color(time: f32) -> ClearColor {
    let phase = time / PERIOD * TAU;

    ClearColor {
        red: 0.5 + 0.5 * phase.sin(),
        green: 0.5 + 0.5 * (phase + TAU / 3.0).sin(),
        blue: 0.5 + 0.5 * (phase + TAU * 2.0 / 3.0).sin(),
        alpha: 1.0,
    }
}
