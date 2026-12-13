//! Sound: two ambient beds that cross-fade with scale, and interface sounds that follow what
//! the camera and the pointer do. Everything is synthesised by `tools/sfx/make.py`.
//! `COSMOS_MUTE` silences the game entirely (used by every automated run).

use crate::cam::Cam;
use crate::pick::Picks;
use crate::universe::{Focus, STAR};
use fowlr::prelude::*;

#[derive(Component, Default)]
#[fowlr(default)]
pub struct Audio {
    /// Voice ids of the beds, kept across reloads so they are not started twice.
    pub space: u32,
    pub system: u32,
    /// 0 deep space bed, 1 star system bed.
    pub mix: f32,
    /// Fades everything in at start.
    pub master: f32,
    pub last_hover_sound: f32,
    /// M toggles every sound off and on.
    pub silenced: bool,
    #[fowlr(skip)]
    pub prev: Option<State>,
}

/// What the interface sounds react to, as of the last frame.
#[derive(Clone, Copy, PartialEq)]
pub struct State {
    hover: Option<Focus>,
    selected: Option<Focus>,
    travelling: bool,
    focus: Focus,
}

const BED_VOLUME: f32 = 0.5;

fn muted() -> bool {
    std::env::var_os("COSMOS_MUTE").is_some()
}

fn bed(ctx: &mut Ctx, id: u32, path: &str) -> u32 {
    if id != 0 && !ctx.host.voice_done(Voice(id)) {
        return id;
    }
    let sound = ctx.sound(path);
    ctx.host
        .voice(sound, VoiceOptions { volume: 0.0, looped: true, ..Default::default() })
        .0
}

fn play(ctx: &mut Ctx, name: &str, volume: f32) {
    let sound = ctx.sound(&format!("sounds/{name}.ogg"));
    ctx.host.play(sound, volume, 1.0);
}

pub fn update(ctx: &mut Ctx) {
    if muted() {
        return;
    }
    let dt = ctx.dt.min(0.1);
    if ctx.input.pressed(Key::M) && !ctx.ui.keyboard_owned() {
        let mut a = ctx.world.res_mut::<Audio>();
        a.silenced = !a.silenced;
    }
    let (focus, travelling) = {
        let c = ctx.world.res::<Cam>();
        (c.focus, c.pivot_on)
    };
    let (hover, selected) = {
        let p = ctx.world.res::<Picks>();
        (p.hover, p.selected)
    };
    let now = State { hover, selected, travelling, focus };

    let (space, system) = {
        let a = ctx.world.res::<Audio>();
        (a.space, a.system)
    };
    let space = bed(ctx, space, "sounds/ambient_space.ogg");
    let system = bed(ctx, system, "sounds/ambient_system.ogg");
    let (mix, master, prev, last_hover) = {
        let mut a = ctx.world.res_mut::<Audio>();
        a.space = space;
        a.system = system;
        let goal = if focus.kind >= STAR { 1.0 } else { 0.0 };
        a.mix += (goal - a.mix) * (1.0 - (-dt * 0.6).exp());
        a.master = if a.silenced { (a.master - dt * 2.0).max(0.0) } else { (a.master + dt / 4.0).min(1.0) };
        let prev = a.prev.replace(now);
        (a.mix, a.master, prev, a.last_hover_sound)
    };
    // Equal-power cross-fade between the beds.
    let (a, b) = ((mix * std::f32::consts::FRAC_PI_2).cos(), (mix * std::f32::consts::FRAC_PI_2).sin());
    ctx.host.voice_set(Voice(space), a * BED_VOLUME * master, false);
    ctx.host.voice_set(Voice(system), b * BED_VOLUME * master, false);

    let Some(prev) = prev else {
        return;
    };
    if master < 0.05 {
        return;
    }
    // Frontier events: claims, builds, collections, discoveries, refusals, finished modules.
    let cue = ctx.world.res_mut::<crate::frontier::Frontier>().cue.take();
    if let Some(name) = cue {
        play(ctx, name, 0.8);
    }
    if now.travelling && !prev.travelling {
        play(ctx, "travel", 0.7);
    } else if !now.travelling && prev.travelling {
        play(ctx, "arrive", 0.8);
    } else if !now.travelling && now.focus.kind < prev.focus.kind {
        play(ctx, "back", 0.7);
    }
    // Arriving selects where you arrived; the arrival sound covers it.
    if now.selected != prev.selected && now.selected.is_some() && !now.travelling && !prev.travelling {
        play(ctx, "select", 0.6);
    } else if now.hover != prev.hover && now.hover.is_some() && ctx.time - last_hover > 0.08 {
        play(ctx, "hover", 0.35);
        ctx.world.res_mut::<Audio>().last_hover_sound = ctx.time;
    }
}
