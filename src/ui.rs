//! What the interface is drawn with: rounded panels the colour of cocoa, stitched inside
//! their edges, with a shadow under each; keys that sink when pressed; stroke icons; and
//! text in one round, friendly face. Shapes come from `shaders/ui.wgsl`. Colours are written
//! as on screen (sRGB) and decoded for the shader here, since the interface blends in linear
//! light.

use fowlr::prelude::*;
use fowlr::{Hit, Ui};

pub const TEXT: Color = Color::rgb(1.0, 0.955, 0.87);
pub const DIM: Color = Color::rgb(0.8, 0.71, 0.63);
pub const FAINT: Color = Color::rgb(0.55, 0.46, 0.43);
pub const ACCENT: Color = Color::rgb(0.52, 0.8, 1.0);
pub const GOOD: Color = Color::rgb(0.56, 0.88, 0.55);
pub const WARN: Color = Color::rgb(1.0, 0.66, 0.34);
/// Windfalls: salvage, a surge, stars.
pub const GOLD: Color = Color::rgb(1.0, 0.83, 0.38);
pub const BAD: Color = Color::rgb(1.0, 0.46, 0.5);
pub const PLATE: Color = Color::rgba(0.17, 0.118, 0.125, 0.95);
pub const RAISED: Color = Color::rgba(0.255, 0.18, 0.175, 0.97);
pub const LIT: Color = Color::rgba(0.36, 0.26, 0.24, 0.98);
pub const LINE: Color = Color::rgba(1.0, 0.92, 0.8, 0.16);
/// What is written on a key.
pub const INK: Color = Color::rgb(0.2, 0.12, 0.11);
/// Ore, food, energy.
pub const RES: [Color; 3] = [Color::rgb(0.96, 0.66, 0.44), Color::rgb(0.6, 0.88, 0.48), Color::rgb(1.0, 0.85, 0.4)];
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

/// Room left round a panel or a key for its shadow.
const MARGIN: f32 = 12.0;

#[allow(clippy::too_many_arguments)]
fn shape(ctx: &mut Ctx, layer: Layer, rect: Rect, kind: f32, cut: f32, fill: Color, edge: Color, width: f32, amount: f32, icon: u32) {
    shaped(ctx, layer, rect, kind, cut, fill, edge, width, amount, icon, 0.0);
}

#[allow(clippy::too_many_arguments)]
fn shaped(ctx: &mut Ctx, layer: Layer, rect: Rect, kind: f32, cut: f32, fill: Color, edge: Color, width: f32, amount: f32, icon: u32, margin: f32) {
    let rect = Rect::new(rect.x - margin, rect.y - margin, rect.w + margin * 2.0, rect.h + margin * 2.0);
    let mut m = Material::new(ctx.shader("shaders/ui.wgsl"));
    m.params[0] = [rect.w, rect.h, cut, kind];
    m.params[1] = linear(fill);
    m.params[2] = linear(edge);
    m.params[3] = [width, margin, amount, icon as f32];
    ctx.draw.rect(layer, rect, Color::WHITE).material(m);
}

/// A panel: rounded by `cut`, lit from above, with a shadow under it. The larger ones are
/// stitched inside their edges.
pub fn plate(ctx: &mut Ctx, layer: Layer, rect: Rect, cut: f32, fill: Color, edge: Color) {
    shaped(ctx, layer, rect, 0.0, cut * 1.5, fill, edge, 1.6, if cut >= 14.0 { 1.0 } else { 0.0 }, 0, MARGIN);
}

/// A flat fill.
pub fn fill(ctx: &mut Ctx, layer: Layer, rect: Rect, color: Color) {
    shape(ctx, layer, rect, 0.0, rect.w.min(rect.h) * 0.5, color, Color::CLEAR, 0.0, 0.0, 0);
}

/// A four-pointed sparkle `r` across, turned by `turn` radians.
pub fn sparkle(ctx: &mut Ctx, layer: Layer, at: Vec2, r: f32, color: Color, turn: f32) {
    shape(ctx, layer, Rect::new(at.x - r, at.y - r, r * 2.0, r * 2.0), 8.0, 0.0, color, color, 0.0, turn, 0);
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

/// An icon `size` across. Its quad is a little larger, for the shadow under it.
pub fn icon(ctx: &mut Ctx, layer: Layer, at: Vec2, size: f32, index: u32, color: Color) {
    let size = size * 1.24;
    shape(ctx, layer, Rect::new(at.x - size * 0.5, at.y - size * 0.5, size, size), 4.0, 0.0, color, color, 0.0, 0.0, index);
}

/// A round stud with a rim: a place on the map.
pub fn stud(ctx: &mut Ctx, layer: Layer, at: Vec2, r: f32, fill: Color, edge: Color) {
    shape(ctx, layer, Rect::new(at.x - r, at.y - r, r * 2.0, r * 2.0), 5.0, 0.0, fill, edge, 1.6, 0.0, 0);
}

pub fn font(ctx: &mut Ctx, bold: bool) -> Font {
    ctx.font(if bold { "fonts/Fredoka-SemiBold.ttf" } else { "fonts/Fredoka-Medium.ttf" })
}

/// The face is a wide one: sizes are asked for as if it were not, and brought down here.
const FIT: f32 = 0.95;

/// Text with its top-left (or, by `align`, its top-middle or top-right) at `pos`.
pub fn text(ctx: &mut Ctx, layer: Layer, pos: Vec2, size: f32, color: Color, bold: bool, align: f32, s: &str) {
    let f = font(ctx, bold);
    ctx.draw.text(layer, pos, size * FIT, color, s).align(align).font(f);
}

/// Text centred up and down on `y`.
pub fn label(ctx: &mut Ctx, layer: Layer, x: f32, y: f32, size: f32, color: Color, bold: bool, align: f32, s: &str) {
    text(ctx, layer, vec2(x, y - size * FIT * 0.64), size, color, bold, align, s);
}

pub fn width(ctx: &mut Ctx, layer: Layer, size: f32, bold: bool, s: &str) -> f32 {
    let f = font(ctx, bold);
    // Plain text draws wider than a shaped block measures by the layer's scale (seen at 1600
    // by 900, where the scale is 0.83), so the measure is put right here.
    ctx.text_size(layer, &fowlr::TextBlock::new(s, f, size * FIT, Color::WHITE), f32::INFINITY).x / ctx.input.text_scale(layer)
}

/// Covers a rectangle so the scene under it is not hovered or clicked.
pub fn block(ctx: &mut Ctx, layer: Layer, rect: Rect) {
    ctx.ui.block(ctx.input, layer, rect, 0.0);
}

pub fn hit(ctx: &mut Ctx, layer: Layer, key: impl std::hash::Hash, rect: Rect) -> Hit {
    ctx.ui.hit(ctx.input, Ui::id(key), layer, rect, 1.0)
}

/// A colour mixed `k` of the way to another.
pub fn mix(a: Color, b: Color, k: f32) -> Color {
    Color { r: a.r + (b.r - a.r) * k, g: a.g + (b.g - a.g) * k, b: a.b + (b.b - a.b) * k, a: a.a + (b.a - a.a) * k }
}

/// A key in `tone`: its face `fill` standing on a darker lip, swelling a little under the
/// pointer and sinking when held. Returns how far its face has sunk, for what is drawn on it.
fn key(ctx: &mut Ctx, layer: Layer, rect: Rect, fill: Color, h: &Hit, enabled: bool) -> f32 {
    let (grow, down) = if !enabled { (0.0, 0.5) } else if h.held { (0.0, 1.0) } else if h.hovered { (2.0, 0.0) } else { (0.0, 0.0) };
    let rect = Rect::new(rect.x - grow, rect.y - grow, rect.w + grow * 2.0, rect.h + grow * 2.0);
    let lip = mix(fill, Color::rgba(0.1, 0.05, 0.08, fill.a), 0.42);
    shaped(ctx, layer, rect, 7.0, (rect.h * 0.34).min(13.0), fill, lip, 0.0, down, 0, if enabled { MARGIN } else { 0.0 });
    -1.5 + 3.0 * down
}

/// A button: a key with a centred label, in `tone`. Clicks count only when `enabled`.
pub fn button(ctx: &mut Ctx, layer: Layer, key_: impl std::hash::Hash, rect: Rect, label_text: &str, tone: Color, enabled: bool) -> Hit {
    let mut h = hit(ctx, layer, key_, rect);
    let fill = if !enabled { mix(PLATE, DIM, 0.22).alpha(0.9) } else if h.hovered { mix(tone, Color::WHITE, 0.25) } else { tone };
    let sunk = key(ctx, layer, rect, fill, &h, enabled);
    label(ctx, layer, rect.x + rect.w * 0.5, rect.y + rect.h * 0.5 + sunk, (rect.h * 0.54).clamp(15.0, 24.0), if enabled { INK } else { FAINT }, true, 0.5, label_text);
    h.clicked &= enabled;
    h
}

/// A square key holding an icon.
pub fn icon_button(ctx: &mut Ctx, layer: Layer, key_: impl std::hash::Hash, rect: Rect, index: u32, tone: Color) -> Hit {
    let h = hit(ctx, layer, key_, rect);
    let sunk = key(ctx, layer, rect, if h.hovered { mix(LIT, tone, 0.35) } else { RAISED }, &h, true);
    icon(ctx, layer, rect.center() + vec2(0.0, sunk), rect.h * 0.58, index, if h.hovered { Color::WHITE } else { tone });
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
