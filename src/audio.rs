//! Sound: two ambient beds that cross-fade with scale, and cues for what the game, the camera
//! and the pointer do. Everything is synthesised by `tools/sfx/make.py`. `GALAXY_MUTE`
//! silences the game entirely (used by every automated run).

use crate::cam::Cam;
use crate::pick::Picks;
use crate::state::Sim;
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
    /// When a battle in view next fires.
    pub next_shot: f32,
    /// The sound button: everything off.
    pub silenced: bool,
    /// Sounds asked for this frame, by name.
    #[fowlr(skip)]
    pub cues: Vec<&'static str>,
    #[fowlr(skip)]
    pub prev: Option<State>,
}

/// What the interface sounds react to, as of the last frame.
#[derive(Clone, Copy, PartialEq)]
pub struct State {
    hover: Option<Focus>,
    travelling: bool,
    focus: Focus,
}

const BED_VOLUME: f32 = 0.5;

fn muted() -> bool {
    std::env::var_os("GALAXY_MUTE").is_some()
}

fn bed(ctx: &mut Ctx, id: u32, path: &str) -> u32 {
    if id != 0 && !ctx.host.voice_done(Voice(id)) {
        return id;
    }
    let sound = ctx.sound(path);
    ctx.host.voice(sound, VoiceOptions { volume: 0.0, looped: true, ..Default::default() }).0
}

fn play(ctx: &mut Ctx, name: &str, volume: f32, pitch: f32) {
    let sound = ctx.sound(&format!("sounds/{name}.ogg"));
    ctx.host.play(sound, volume, pitch);
}

pub fn update(ctx: &mut Ctx) {
    let world = ctx.world;
    let mut cues = std::mem::take(&mut world.res_mut::<Audio>().cues);
    if muted() {
        return;
    }
    let dt = ctx.dt.min(0.1);
    let (focus, travelling) = {
        let c = world.res::<Cam>();
        (c.focus, c.pivot_on)
    };
    let now = State { hover: world.res::<Picks>().hover, travelling, focus };
    let (space, system) = {
        let a = world.res::<Audio>();
        (a.space, a.system)
    };
    let space = bed(ctx, space, "sounds/ambient_space.ogg");
    let system = bed(ctx, system, "sounds/ambient_system.ogg");
    // A battle in view keeps firing.
    let fight = {
        let sim = world.res::<Sim>();
        sim.pid(&focus).is_some_and(|p| sim.game().battle_at(p).is_some())
    };
    let (mix, master, prev, last_hover, shot) = {
        let mut a = world.res_mut::<Audio>();
        a.space = space;
        a.system = system;
        let goal = if focus.kind >= STAR { 1.0 } else { 0.0 };
        a.mix += (goal - a.mix) * (1.0 - (-dt * 0.6).exp());
        a.master = if a.silenced { (a.master - dt * 2.0).max(0.0) } else { (a.master + dt / 4.0).min(1.0) };
        let shot = fight && ctx.time >= a.next_shot;
        if shot {
            a.next_shot = ctx.time + 0.16 + 0.3 * (ctx.time * 37.0).sin().abs();
        }
        let prev = a.prev.replace(now);
        (a.mix, a.master, prev, a.last_hover_sound, shot)
    };
    // Equal-power cross-fade between the beds.
    let (a, b) = ((mix * std::f32::consts::FRAC_PI_2).cos(), (mix * std::f32::consts::FRAC_PI_2).sin());
    ctx.host.voice_set(Voice(space), a * BED_VOLUME * master, false);
    ctx.host.voice_set(Voice(system), b * BED_VOLUME * master, false);

    let Some(prev) = prev else { return };
    if master < 0.05 {
        return;
    }
    // Each cue once a frame, however many things asked for it.
    cues.sort_unstable();
    cues.dedup();
    let wobble = 0.92 + 0.16 * (ctx.time * 91.0).sin().abs();
    for name in cues {
        match name {
            "boom" => play(ctx, name, 0.55, wobble),
            "laser" => play(ctx, name, 0.4, wobble),
            _ => play(ctx, name, 0.8, 1.0),
        }
    }
    if shot {
        play(ctx, "laser", 0.3, 0.8 + 0.5 * (ctx.time * 53.0).sin().abs());
    }
    if now.travelling && !prev.travelling {
        play(ctx, "travel", 0.6, 1.0);
    } else if !now.travelling && prev.travelling {
        play(ctx, "arrive", 0.7, 1.0);
    } else if now.hover != prev.hover && now.hover.is_some() && ctx.time - last_hover > 0.08 {
        play(ctx, "hover", 0.3, 1.0);
        world.res_mut::<Audio>().last_hover_sound = ctx.time;
    }
}
