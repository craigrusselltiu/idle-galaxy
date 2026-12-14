//! The galaxy as seen from anywhere. Its glow is a ray-marched volume lit by a baked map of
//! its arms and dust. From outside the galaxy that is marched every frame; from inside, where
//! the game is played, the glow barely changes as the eye moves, so it is kept as a panorama
//! and redrawn only after the eye has gone far enough to tell.

use crate::cam::View;
use crate::{gfx, PANO, SCENE};
use fowlr::glam::{DVec3, Mat4};
use fowlr::prelude::*;
use fowlr::{Mesh, MeshBlend, MeshImage, View3, Wrap};
use galaxy_core::billboard;
use galaxy_core::galaxy::{self, GalaxyStar};
use galaxy_core::units::M_PER_KLY;

const MAP_SIZE: usize = 2048;
const GALAXY_STARS: usize = 24_000;
const PANO_SIZE: [u32; 2] = [2048, 1024];
/// Beyond this distance from its pivot (kly) the camera is looking at the galaxy from outside.
const OUTSIDE: f64 = 1.2;

/// Generated once per run; rebuilt after a code reload.
#[derive(Component, Default)]
pub struct Sky {
    #[fowlr(skip)]
    pub map: Image,
    #[fowlr(skip)]
    pub stars: Vec<GalaxyStar>,
    #[fowlr(skip)]
    pub indices: Vec<u32>,
    #[fowlr(skip)]
    pub verts: Vec<[f32; 12]>,
    #[fowlr(skip)]
    pub fullscreen: Mesh,
    /// Where the panorama was last drawn from (kly) and how bright.
    #[fowlr(skip)]
    pub kept: Option<([f64; 3], f32)>,
}

fn ensure(ctx: &mut Ctx) {
    if ctx.world.res::<Sky>().map != Image::NONE {
        return;
    }
    let seed = galaxy_core::UNIVERSE_SEED as u32;
    let rgba = galaxy::bake(MAP_SIZE, seed);
    let map = ctx.host.make_image("ig/galaxy-map", MAP_SIZE as u32, MAP_SIZE as u32, &rgba);
    let fullscreen = gfx::fullscreen(ctx);
    let mut sky = ctx.world.res_mut::<Sky>();
    sky.map = map;
    sky.stars = galaxy::sample_stars(GALAXY_STARS, galaxy_core::UNIVERSE_SEED);
    sky.indices = billboard::indices(GALAXY_STARS);
    sky.fullscreen = fullscreen;
}

pub fn draw(ctx: &mut Ctx, view: &View, exposure: f32) {
    ensure(ctx);
    let outside = view.dist / M_PER_KLY > OUTSIDE;
    let mut rows = gfx::camera_rows(view, ctx.time, exposure);
    rows[4][2] = outside as u32 as f32;
    let (map, fullscreen, kept) = {
        let sky = ctx.world.res::<Sky>();
        (sky.map, sky.fullscreen, sky.kept)
    };
    let map_image = MeshImage { image: map, smooth: true, ..Default::default() };

    ctx.draw.offscreen_raw(PANO, PANO_SIZE);
    let eye = view.eye.galaxy();
    let gain = rows[4][1];
    let stale = kept.is_none_or(|(at, g)| (DVec3::from_array(at) - eye).length() > 0.15 || (g / gain - 1.0).abs() > 0.04);
    if !outside && stale {
        let mut pano = View3::new(PANO, Mat4::IDENTITY, Vec3::ZERO);
        pano.clear = Some(Color::BLACK);
        pano.numbers = rows.clone();
        let mut cmd = gfx::fullscreen_cmd(fullscreen, Material::new(ctx.shader("shaders/pano.wgsl")));
        cmd.images[0] = map_image;
        pano.meshes.push(cmd);
        ctx.draw.view3(pano);
        ctx.world.res_mut::<Sky>().kept = Some((eye.to_array(), gain));
    } else {
        ctx.draw.hold(PANO);
    }

    let mut sky_view = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    sky_view.clear = Some(Color::BLACK);
    sky_view.numbers = rows.clone();
    let mut cmd = gfx::fullscreen_cmd(fullscreen, Material::new(ctx.shader("shaders/sky.wgsl")));
    cmd.images[0] = map_image;
    cmd.images[1] = MeshImage { layer: Some(PANO), smooth: true, wrap: Wrap::Repeat, ..Default::default() };
    sky_view.meshes.push(cmd);
    ctx.draw.view3(sky_view);

    // The galaxy's brightest stars as points, which stand in for its light from afar. Up
    // close the real neighbours take over, and these are not built at all.
    let far = galaxy::smoothstep(1.5, 6.0, (view.dist / M_PER_KLY) as f32);
    if far <= 0.0 {
        return;
    }
    let settings = billboard::Settings {
        eye: eye.to_array(),
        view_projection: view.view_projection(1e-9).to_cols_array(),
        px: [view.px.x, view.px.y],
        reference: 40.0,
        gain: 0.8 * far,
        near_fade: 0.0,
    };
    let (verts, indices, quads) = {
        let mut sky = ctx.world.res_mut::<Sky>();
        let Sky { stars, verts, .. } = &mut *sky;
        verts.clear();
        let quads = billboard::build(stars, &settings, verts);
        (std::mem::take(&mut sky.verts), std::mem::take(&mut sky.indices), quads)
    };
    let mesh = ctx.host.make_mesh("ig/galaxy-stars", gfx::as_vertices(&verts), &indices[..quads * 6]);
    {
        let mut sky = ctx.world.res_mut::<Sky>();
        sky.verts = verts;
        sky.indices = indices;
    }
    let mut points = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    points.keep_depth = true;
    let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(ctx.shader("shaders/points.wgsl")));
    cmd.blend = MeshBlend::Additive;
    points.meshes.push(cmd);
    ctx.draw.view3(points);
}
