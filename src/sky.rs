//! The galaxy as seen from anywhere: a ray-marched volume lit by a baked map of its arms and
//! dust, plus its brightest stars as screen-facing points.

use crate::cam::View;
use crate::{gfx, SCENE};
use cosmos_core::billboard;
use cosmos_core::galaxy::{self, GalaxyStar};
use fowlr::prelude::*;
use fowlr::glam::Mat4;
use fowlr::{Mesh, MeshBlend, MeshImage, View3};

const MAP_SIZE: usize = 2048;
const GALAXY_STARS: usize = 60_000;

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
}

fn ensure(ctx: &mut Ctx) {
    if ctx.world.res::<Sky>().map != Image::NONE {
        return;
    }
    let seed = cosmos_core::UNIVERSE_SEED as u32;
    let started = std::time::Instant::now();
    let rgba = galaxy::bake(MAP_SIZE, seed);
    let map = ctx.host.make_image("cosmos/galaxy-map", MAP_SIZE as u32, MAP_SIZE as u32, &rgba);
    let stars = galaxy::sample_stars(GALAXY_STARS, cosmos_core::UNIVERSE_SEED);
    let fullscreen = gfx::fullscreen(ctx);
    ctx.host.log(&format!(
        "galaxy baked: {MAP_SIZE}px map and {} stars in {} ms",
        stars.len(),
        started.elapsed().as_millis()
    ));
    let mut sky = ctx.world.res_mut::<Sky>();
    sky.map = map;
    sky.stars = stars;
    sky.indices = billboard::indices(GALAXY_STARS);
    sky.fullscreen = fullscreen;
}

pub fn draw(ctx: &mut Ctx, view: &View, exposure: f32) {
    ensure(ctx);
    let time = ctx.time;
    let rows = gfx::camera_rows(view, time, exposure);
    let sky_shader = ctx.shader("shaders/sky.wgsl");
    let star_shader = ctx.shader("shaders/points.wgsl");

    let (map, fullscreen) = {
        let sky = ctx.world.res::<Sky>();
        (sky.map, sky.fullscreen)
    };

    // The volume.
    let mut volume = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    volume.clear = Some(Color::BLACK);
    volume.numbers = rows.clone();
    let mut cmd = gfx::fullscreen_cmd(fullscreen, Material::new(sky_shader));
    cmd.images[0] = MeshImage { image: map, smooth: true, ..Default::default() };
    volume.meshes.push(cmd);
    ctx.draw.view3(volume);

    // The brightest stars, as points.
    let vp = view.view_projection(1e-9);
    // The sampled stars stand in for the galaxy's light from afar; up close the real
    // neighbours take over.
    let far = cosmos_core::galaxy::smoothstep(1.5, 6.0, (view.dist / cosmos_core::units::M_PER_KLY) as f32);
    let settings = billboard::Settings {
        eye: view.eye.galaxy().to_array(),
        view_projection: vp.to_cols_array(),
        px: [view.px.x, view.px.y],
        reference: 40.0,
        gain: 0.5 * far,
        near_fade: 0.0,
    };
    let mesh = {
        let mut sky = ctx.world.res_mut::<Sky>();
        let Sky { stars, verts, .. } = &mut *sky;
        verts.clear();
        let quads = billboard::build(stars, &settings, verts);
        let verts = std::mem::take(&mut sky.verts);
        let indices = std::mem::take(&mut sky.indices);
        drop(sky);
        let mesh = ctx.host.make_mesh("cosmos/galaxy-stars", gfx::as_vertices(&verts), &indices[..quads * 6]);
        let mut sky = ctx.world.res_mut::<Sky>();
        sky.verts = verts;
        sky.indices = indices;
        mesh
    };
    let mut points = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    points.keep_depth = true;
    points.numbers = rows;
    let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(star_shader));
    cmd.blend = MeshBlend::Additive;
    points.meshes.push(cmd);
    ctx.draw.view3(points);
}
