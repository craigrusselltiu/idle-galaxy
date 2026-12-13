//! Interface shapes drawn with `shaders/ui.wgsl`: panels, ring markers, glow dots, bars.
//! Colours are written as on screen (sRGB) and decoded here, since the interface blends in
//! linear light.

use crate::UI;
use fowlr::prelude::*;
use fowlr::{Hit, Ui};

const PANEL: f32 = 0.0;
const RING: f32 = 1.0;
const DOT: f32 = 2.0;
const BAR: f32 = 3.0;

fn linear(c: Color) -> [f32; 4] {
    let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    [f(c.r), f(c.g), f(c.b), c.a]
}

fn shape(ctx: &mut Ctx, rect: Rect, kind: f32, radius: f32, fill: Color, edge: Color, width: f32, progress: f32) {
    let mut m = Material::new(ctx.shader("shaders/ui.wgsl"));
    m.params[0] = [rect.w, rect.h, radius, kind];
    m.params[1] = linear(fill);
    m.params[2] = linear(edge);
    m.params[3] = [width, 0.9, progress, 0.0];
    ctx.draw.rect(UI, rect, Color::WHITE).material(m);
}

/// A rounded glass panel with a hairline edge.
pub fn panel(ctx: &mut Ctx, rect: Rect, radius: f32, fill: Color, edge: Color) {
    shape(ctx, rect, PANEL, radius, fill, edge, 1.0, 0.0);
}

/// A circle outline around `at`.
pub fn ring(ctx: &mut Ctx, at: Vec2, r: f32, width: f32, edge: Color, fill: Color) {
    let s = r * 2.0 + 4.0;
    shape(ctx, Rect::new(at.x - s * 0.5, at.y - s * 0.5, s, s), RING, 0.0, fill, edge, width, 0.0);
}

/// A soft glowing dot.
pub fn dot(ctx: &mut Ctx, at: Vec2, r: f32, color: Color) {
    let s = r * 2.0;
    shape(ctx, Rect::new(at.x - r, at.y - r, s, s), DOT, 0.0, color, color, 0.0, 0.0);
}

/// Covers a rectangle so the scene under it is not hovered or clicked.
pub fn block(ctx: &mut Ctx, rect: Rect) {
    ctx.ui.block(ctx.input, UI, rect, 0.0);
}

/// A button: a rounded pill with a centred label, lit on hover. Clicks count only when
/// `enabled`.
pub fn button(ctx: &mut Ctx, key: &str, rect: Rect, label: &str, font: Font, enabled: bool, alpha: f32) -> Hit {
    let id = Ui::id(key);
    let mut hit = ctx.ui.hit(ctx.input, id, UI, rect, 1.0);
    let accent = Color::rgba(0.48, 0.78, 1.0, 1.0);
    let (fill, edge, text) = if !enabled {
        (Color::rgba(1.0, 1.0, 1.0, 0.03 * alpha), Color::rgba(1.0, 1.0, 1.0, 0.08 * alpha), Color::rgba(0.7, 0.75, 0.85, 0.35 * alpha))
    } else if hit.held {
        (Color::rgba(0.48, 0.78, 1.0, 0.32 * alpha), Color::rgba(0.48, 0.78, 1.0, 0.8 * alpha), Color::rgba(1.0, 1.0, 1.0, alpha))
    } else if hit.hovered {
        (Color::rgba(0.48, 0.78, 1.0, 0.2 * alpha), Color::rgba(0.48, 0.78, 1.0, 0.65 * alpha), Color::rgba(1.0, 1.0, 1.0, alpha))
    } else {
        (Color::rgba(0.48, 0.78, 1.0, 0.1 * alpha), Color::rgba(0.48, 0.78, 1.0, 0.35 * alpha), Color { a: alpha, ..accent })
    };
    panel(ctx, rect, rect.h * 0.5, fill, edge);
    ctx.draw.text(UI, vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5 - 7.5), 13.0, text, label).align(0.5).font(font);
    hit.clicked &= enabled;
    hit
}

/// A thin bar filled to `progress` (0 to 1).
pub fn bar(ctx: &mut Ctx, rect: Rect, progress: f32, track: Color, fill: Color) {
    shape(ctx, rect, BAR, rect.h * 0.5, track, fill, 0.0, progress.clamp(0.0, 1.0));
}
