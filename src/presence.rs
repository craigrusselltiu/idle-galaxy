//! Other pilots and their claims, drawn over the scene: each pilot a light gliding between
//! syncs with a fading trail and a call sign, each claimed system a ring in its owner's colour.
//! Clicking a pilot selects what they are looking at.

use crate::cam::View;
use crate::frontier::Frontier;
use crate::hud::{describe, named, ui_point, DIM, FAINT};
use crate::pick::Picks;
use crate::ui;
use crate::universe::{Focus, Universe};
use crate::UI;
use cosmos_core::address::Address;
use cosmos_core::units::Place;
use fowlr::glam::DVec3;
use fowlr::prelude::*;
use fowlr::Ui;
use std::collections::{HashMap, VecDeque};

const TRAIL: usize = 28;
const TRAIL_STEP: f32 = 0.12;

/// A pilot as drawn: eased toward the last synced position, with where it has been.
pub struct Ghost {
    pos: DVec3,
    trail: VecDeque<DVec3>,
    step: f32,
}

fn rgb(c: [f32; 3], a: f32) -> Color {
    Color::rgba(c[0], c[1], c[2], a)
}

fn focus_of(addr: &str) -> Option<Focus> {
    let a = Address::decode(addr)?;
    Some(match a.planet {
        Some(p) => Focus::planet(a.star, p as usize),
        None => Focus::star(a.star),
    })
}

fn on_screen(view: &View, kly: DVec3) -> Option<Vec2> {
    view.to_screen(Place::at_kly(kly).minus(&view.eye))
}

/// Returns the space the pilots' labels take, so planet labels can stay clear of it.
pub fn draw(ctx: &mut Ctx, (reg, bold): (Font, Font), view: &View, focus: &Focus) -> Vec<Rect> {
    let dt = ctx.dt.min(0.1) as f32;
    let time = ctx.time as f32;
    let ease = 1.0 - (-dt * 2.5).exp() as f64;

    // Claimed systems, one ring per star, except the one you are in.
    let here = (focus.kind >= crate::universe::STAR).then(|| Address::star(focus.star_id()).encode());
    let claims: Vec<(DVec3, [f32; 3])> = {
        let fr = ctx.world.res::<Frontier>();
        let mut stars: HashMap<&str, (DVec3, [f32; 3])> = HashMap::new();
        for p in fr.places.values() {
            let (Some(o), Some(star)) = (p.owner.as_ref(), p.addr.get(..12)) else { continue };
            if here.as_deref() != Some(star) {
                stars.entry(star).or_insert((DVec3::from(p.pos), o.colour));
            }
        }
        stars.into_values().collect()
    };
    for (pos, colour) in claims {
        if let Some(at) = on_screen(view, pos) {
            let at = ui_point(ctx, at);
            ui::dot(ctx, at, 16.0, rgb(colour, 0.16));
            ui::ring(ctx, at, 6.5, 1.4, rgb(colour, 0.75), rgb(colour, 0.08));
        }
    }

    // Ease every pilot toward where the server last saw them.
    let pilots = {
        let mut fr = ctx.world.res_mut::<Frontier>();
        let live: Vec<u32> = fr.pilots.iter().map(|p| p.pilot).collect();
        fr.ghosts.retain(|id, _| live.contains(id));
        let pilots = fr.pilots.clone();
        for p in &pilots {
            let target = DVec3::from(p.pos);
            let g = fr.ghosts.entry(p.pilot).or_insert_with(|| Ghost { pos: target, trail: VecDeque::new(), step: 0.0 });
            g.pos += (target - g.pos) * ease;
            g.step += dt;
            if g.step >= TRAIL_STEP {
                g.step = 0.0;
                g.trail.push_back(g.pos);
                if g.trail.len() > TRAIL {
                    g.trail.pop_front();
                }
            }
        }
        pilots
    };

    let mut taken = Vec::new();
    for p in pilots {
        let (pos, trail): (DVec3, Vec<DVec3>) = {
            let fr = ctx.world.res::<Frontier>();
            let g = &fr.ghosts[&p.pilot];
            (g.pos, g.trail.iter().copied().collect())
        };
        // The trail thins and fades toward its tail.
        let n = trail.len().max(1) as f32;
        for (i, t) in trail.iter().enumerate() {
            if let Some(at) = on_screen(view, *t) {
                let k = (i + 1) as f32 / n;
                ui::dot(ctx, ui_point(ctx, at), 1.5 + 2.5 * k, rgb(p.colour, 0.35 * k * k));
            }
        }
        let Some(at) = on_screen(view, pos) else { continue };
        let at = ui_point(ctx, at);
        let pulse = 0.5 + 0.5 * (time * 2.4 + p.pilot as f32).sin();
        let hit = ctx.ui.hit(ctx.input, Ui::id(("pilot", p.pilot)), UI, Rect::new(at.x - 14.0, at.y - 14.0, 28.0, 28.0), 0.5);
        ui::dot(ctx, at, 22.0 + 6.0 * pulse, rgb(p.colour, 0.18));
        ui::dot(ctx, at, 6.0, rgb(p.colour, 1.0));
        ui::ring(ctx, at, 10.0 + 3.0 * pulse, 1.2, rgb(p.colour, if hit.hovered { 0.9 } else { 0.5 }), rgb(p.colour, 0.0));
        ctx.draw.text(UI, at + vec2(16.0, -16.0), 13.0, rgb(p.colour, 1.0), p.callsign.as_str()).font(bold);
        taken.push(Rect::new(at.x - 12.0, at.y - 18.0, 140.0, 36.0));
        let target = p.at.as_deref().and_then(focus_of);
        if let Some(f) = target {
            let label = {
                let fr = ctx.world.res::<Frontier>();
                let mut uni = ctx.world.res_mut::<Universe>();
                named(&fr, &f, describe(&mut uni, &f)).0
            };
            let x = at.x + 16.0;
            ctx.draw.text(UI, vec2(x, at.y + 1.0), 11.0, if hit.hovered { DIM } else { FAINT }, format!("at {label}")).font(reg);
            if hit.hovered {
                ctx.draw.text(UI, vec2(x, at.y + 16.0), 11.0, FAINT, "click to look").font(reg);
            }
        }
        if hit.clicked {
            if let Some(f) = target {
                ctx.world.res_mut::<Picks>().selected = Some(f);
            }
        }
    }
    taken
}
