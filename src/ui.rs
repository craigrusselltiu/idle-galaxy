//! What the interface is drawn with: plates with two corners cut, hairlines, stroke icons and
//! text in one condensed face. Shapes come from `shaders/ui.wgsl`. Colours are written as on
//! screen (sRGB) and decoded for the shader here, since the interface blends in linear light.

use fowlr::prelude::*;
use fowlr::{Hit, Ui};

pub const TEXT: Color = Color::rgb(0.91, 0.93, 0.96);
pub const DIM: Color = Color::rgb(0.58, 0.63, 0.69);
pub const FAINT: Color = Color::rgb(0.36, 0.41, 0.47);
pub const ACCENT: Color = Color::rgb(0.42, 0.74, 1.0);
pub const GOOD: Color = Color::rgb(0.45, 0.86, 0.56);
pub const WARN: Color = Color::rgb(1.0, 0.72, 0.3);
/// Windfalls: salvage, a surge, stars.
pub const GOLD: Color = Color::rgb(1.0, 0.82, 0.32);
pub const BAD: Color = Color::rgb(1.0, 0.36, 0.39);
pub const PLATE: Color = Color::rgba(0.04, 0.048, 0.06, 0.92);
pub const RAISED: Color = Color::rgba(0.08, 0.095, 0.115, 0.96);
pub const LIT: Color = Color::rgba(0.13, 0.16, 0.2, 0.98);
pub const LINE: Color = Color::rgba(1.0, 1.0, 1.0, 0.1);
/// Ore, food, energy.
pub const RES: [Color; 3] = [Color::rgb(0.87, 0.63, 0.42), Color::rgb(0.55, 0.83, 0.45), Color::rgb(0.99, 0.83, 0.38)];
/// Their icons.
pub const RES_ICON: [u32; 3] = [0, 1, 3];

/// Icon numbers in `shaders/ui.wgsl`.
pub mod icons {
    pub const SKULL: u32 = 24;
    pub const TRADE: u32 = 25;
    pub const POINT: u32 = 26;
    pub const TROOPS: u32 = 4;
    pub const SHIPS: u32 = 5;
    pub const SHIELD: u32 = 6;
    pub const ATTACK: u32 = 7;
    pub const HOME: u32 = 8;
    pub const FLAG: u32 = 9;
    pub const CLOCK: u32 = 10;
    pub const WARN: u32 = 11;
    pub const SOUND: u32 = 12;
    pub const MUTED: u32 = 13;
    pub const FULL: u32 = 14;
    pub const PLUS: u32 = 15;
    pub const MINUS: u32 = 16;
    pub const CLOSE: u32 = 17;
    pub const STAR: u32 = 18;
    pub const NEXT: u32 = 19;
    pub const LOOT: u32 = 20;
    pub const BUILD: u32 = 21;
    pub const MAP: u32 = 22;
    pub const BACK: u32 = 23;
}

pub fn linear(c: Color) -> [f32; 4] {
    let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    [f(c.r), f(c.g), f(c.b), c.a]
}

#[allow(clippy::too_many_arguments)]
fn shape(ctx: &mut Ctx, layer: Layer, rect: Rect, kind: f32, cut: f32, fill: Color, edge: Color, width: f32, amount: f32, icon: u32) {
    let mut m = Material::new(ctx.shader("shaders/ui.wgsl"));
    m.params[0] = [rect.w, rect.h, cut, kind];
    m.params[1] = linear(fill);
    m.params[2] = linear(edge);
    m.params[3] = [width, 0.7, amount, icon as f32];
    ctx.draw.rect(layer, rect, Color::WHITE).material(m);
}

/// A plate: a rectangle with its top-right and bottom-left corners cut, and a hairline edge.
pub fn plate(ctx: &mut Ctx, layer: Layer, rect: Rect, cut: f32, fill: Color, edge: Color) {
    shape(ctx, layer, rect, 0.0, cut, fill, edge, 1.0, 0.0, 0);
}

/// A flat fill.
pub fn fill(ctx: &mut Ctx, layer: Layer, rect: Rect, color: Color) {
    shape(ctx, layer, rect, 0.0, 0.0, color, Color::CLEAR, 0.0, 0.0, 0);
}

/// The first `amount` of a ring round `at`, clockwise from the top.
pub fn arc(ctx: &mut Ctx, layer: Layer, at: Vec2, r: f32, width: f32, color: Color, amount: f32) {
    let s = r * 2.0 + 2.0;
    shape(ctx, layer, Rect::new(at.x - s * 0.5, at.y - s * 0.5, s, s), 1.0, 0.0, Color::CLEAR, color, width, amount, 0);
}

/// A soft glowing dot.
pub fn dot(ctx: &mut Ctx, layer: Layer, at: Vec2, r: f32, color: Color) {
    shape(ctx, layer, Rect::new(at.x - r, at.y - r, r * 2.0, r * 2.0), 2.0, 0.0, color, color, 0.0, 0.0, 0);
}

/// A bar filled to `amount` (0 to 1) from the left.
pub fn bar(ctx: &mut Ctx, layer: Layer, rect: Rect, amount: f32, track: Color, fill: Color) {
    shape(ctx, layer, rect, 3.0, 0.0, track, fill, 0.0, amount.clamp(0.0, 1.0), 0);
}

pub fn icon(ctx: &mut Ctx, layer: Layer, at: Vec2, size: f32, index: u32, color: Color) {
    shape(ctx, layer, Rect::new(at.x - size * 0.5, at.y - size * 0.5, size, size), 4.0, 0.0, color, color, 0.0, 0.0, index);
}

pub fn diamond(ctx: &mut Ctx, layer: Layer, at: Vec2, r: f32, fill: Color, edge: Color) {
    shape(ctx, layer, Rect::new(at.x - r, at.y - r, r * 2.0, r * 2.0), 5.0, 0.0, fill, edge, 1.6, 0.0, 0);
}

pub fn font(ctx: &mut Ctx, bold: bool) -> Font {
    ctx.font(if bold { "fonts/BarlowCondensed-SemiBold.ttf" } else { "fonts/BarlowCondensed-Medium.ttf" })
}

/// Text with its top-left (or, by `align`, its top-middle or top-right) at `pos`.
pub fn text(ctx: &mut Ctx, layer: Layer, pos: Vec2, size: f32, color: Color, bold: bool, align: f32, s: &str) {
    let f = font(ctx, bold);
    ctx.draw.text(layer, pos, size, color, s).align(align).font(f);
}

/// Text centred up and down on `y`.
pub fn label(ctx: &mut Ctx, layer: Layer, x: f32, y: f32, size: f32, color: Color, bold: bool, align: f32, s: &str) {
    text(ctx, layer, vec2(x, y - size * 0.62), size, color, bold, align, s);
}

pub fn width(ctx: &mut Ctx, layer: Layer, size: f32, bold: bool, s: &str) -> f32 {
    let f = font(ctx, bold);
    // Plain text draws wider than a shaped block measures by the layer's scale (seen at 1600
    // by 900, where the scale is 0.83), so the measure is put right here.
    ctx.text_size(layer, &fowlr::TextBlock::new(s, f, size, Color::WHITE), f32::INFINITY).x / ctx.input.text_scale(layer)
}

/// Covers a rectangle so the scene under it is not hovered or clicked.
pub fn block(ctx: &mut Ctx, layer: Layer, rect: Rect) {
    ctx.ui.block(ctx.input, layer, rect, 0.0);
}

pub fn hit(ctx: &mut Ctx, layer: Layer, key: impl std::hash::Hash, rect: Rect) -> Hit {
    ctx.ui.hit(ctx.input, Ui::id(key), layer, rect, 1.0)
}

/// A button: a small plate with a centred label, in `tone`. Clicks count only when `enabled`.
pub fn button(ctx: &mut Ctx, layer: Layer, key: impl std::hash::Hash, rect: Rect, label_text: &str, tone: Color, enabled: bool) -> Hit {
    let mut h = hit(ctx, layer, key, rect);
    let (fill, edge, ink) = if !enabled {
        (Color::rgba(1.0, 1.0, 1.0, 0.03), Color::rgba(1.0, 1.0, 1.0, 0.08), FAINT)
    } else if h.held {
        (tone.alpha(0.42), tone, Color::WHITE)
    } else if h.hovered {
        (tone.alpha(0.26), tone.alpha(0.9), Color::WHITE)
    } else {
        (tone.alpha(0.13), tone.alpha(0.5), tone)
    };
    plate(ctx, layer, rect, 7.0, fill, edge);
    label(ctx, layer, rect.x + rect.w * 0.5, rect.y + rect.h * 0.5, (rect.h * 0.46).clamp(13.0, 18.0), ink, true, 0.5, label_text);
    h.clicked &= enabled;
    h
}

/// A square button holding an icon.
pub fn icon_button(ctx: &mut Ctx, layer: Layer, key: impl std::hash::Hash, rect: Rect, index: u32, tone: Color) -> Hit {
    let h = hit(ctx, layer, key, rect);
    let (fill, edge) = if h.held { (tone.alpha(0.35), tone) } else if h.hovered { (tone.alpha(0.2), tone.alpha(0.8)) } else { (PLATE, LINE) };
    plate(ctx, layer, rect, 6.0, fill, edge);
    icon(ctx, layer, rect.center(), rect.h * 0.56, index, if h.hovered { Color::WHITE } else { tone });
    h
}

/// An amount in few characters: 842, 1,204, 12.3k, 1.2M.
pub fn num(v: f64) -> String {
    let v = v.max(0.0);
    if v < 1000.0 {
        format!("{}", v.floor() as u32)
    } else if v < 10_000.0 {
        let n = v.floor() as u32;
        format!("{},{:03}", n / 1000, n % 1000)
    } else if v < 1.0e6 {
        format!("{:.1}k", v / 1000.0)
    } else {
        format!("{:.1}M", v / 1.0e6)
    }
}

/// Seconds as m:ss, or h:mm:ss.
pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0).ceil() as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}
