//! Shared drawing helpers: the full-screen triangle pair, the camera rows every shader reads,
//! and the made meshes the game keeps.

use crate::cam::View;
use fowlr::prelude::*;
use fowlr::glam::{DQuat, DVec3, Mat4, Quat};
use fowlr::{Mesh, MeshCmd, MeshVertex};

/// Rows 0 to 4 of every view's numbers, read by `shaders/lib/cam.wgsl`:
/// 0 eye (kly) and time, 1 right and tan x, 2 up and tan y, 3 forward and exposure,
/// 4 galaxy map extent, the eye's adaptation, and whether the sky is marched afresh (src/sky.rs).
pub fn camera_rows(view: &View, time: f32, exposure: f32) -> Vec<[f32; 4]> {
    let eye = view.eye.galaxy();
    vec![
        [eye.x as f32, eye.y as f32, eye.z as f32, time],
        [view.right.x, view.right.y, view.right.z, view.tan_x],
        [view.up.x, view.up.y, view.up.z, view.tan_y],
        [view.fwd.x, view.fwd.y, view.fwd.z, exposure],
        [galaxy_core::galaxy::MAP_EXTENT, sky_gain(view), 0.0, 0.0],
    ]
}

/// How bright the galaxy's diffuse light is drawn: the eye adapts to the light around it, so
/// the core does not blind and the band seen from inside the disc stays faint.
pub fn sky_gain(view: &View) -> f32 {
    let e = view.eye.galaxy();
    let ambient = galaxy_core::galaxy::ambient(e.x as f32, e.y as f32, e.z as f32, galaxy_core::UNIVERSE_SEED as u32);
    1.0 / (1.0 + 0.6 * ambient)
}

/// Places a made mesh: `at` metres from the eye, turned by `rot`, `scale` metres to its unit.
pub fn placed(at: DVec3, rot: DQuat, scale: f64) -> Mat4 {
    let q = Quat::from_xyzw(rot.x as f32, rot.y as f32, rot.z as f32, rot.w as f32);
    Mat4::from_scale_rotation_translation(Vec3::splat(scale as f32), q, at.as_vec3())
}

/// Two triangles covering clip space, for passes that draw every pixel.
pub fn fullscreen(ctx: &mut Ctx) -> Mesh {
    let v = |x: f32, y: f32| MeshVertex {
        pos: [x, y, 0.0],
        normal: [0.0, 0.0, 1.0],
        uv: [x * 0.5 + 0.5, 0.5 - y * 0.5],
        color: [1.0; 4],
    };
    let verts = [v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)];
    ctx.host.make_mesh("ig/fullscreen", &verts, &[0, 1, 2, 0, 2, 3])
}

/// A command that draws every pixel once with `shader`, ignoring depth.
pub fn fullscreen_cmd(mesh: Mesh, material: Material) -> MeshCmd {
    let mut cmd = MeshCmd::new(mesh, Mat4::IDENTITY);
    cmd.material = material;
    cmd.cull = fowlr::Cull::None;
    cmd.depth_test = false;
    cmd.depth_write = false;
    cmd
}

/// A vertex as `galaxy_core` writes it: the same twelve floats as `MeshVertex`.
pub fn as_vertices(raw: &[[f32; 12]]) -> &[MeshVertex] {
    const _: () = assert!(size_of::<MeshVertex>() == size_of::<[f32; 12]>());
    const _: () = assert!(align_of::<MeshVertex>() == align_of::<f32>());
    // SAFETY: MeshVertex is repr(C) with exactly twelve f32 fields and no padding (checked
    // above), so a [f32; 12] has the same layout and every bit pattern is valid for both.
    unsafe { std::slice::from_raw_parts(raw.as_ptr().cast::<MeshVertex>(), raw.len()) }
}
