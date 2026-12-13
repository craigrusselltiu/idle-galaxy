//! Meshes made once: a unit sphere and a flat ring. Vertices are the twelve floats of a Fowlr
//! `MeshVertex` (position, normal, uv, colour).

/// A unit sphere with `lon` segments around and `lat` from pole to pole. Faces wind
/// anticlockwise seen from outside.
pub fn sphere(lon: u32, lat: u32) -> (Vec<[f32; 12]>, Vec<u32>) {
    let mut v = Vec::with_capacity(((lon + 1) * (lat + 1)) as usize);
    for j in 0..=lat {
        let theta = std::f32::consts::PI * j as f32 / lat as f32;
        let (st, ct) = theta.sin_cos();
        for i in 0..=lon {
            let phi = std::f32::consts::TAU * i as f32 / lon as f32;
            let (sp, cp) = phi.sin_cos();
            let n = [st * cp, ct, st * sp];
            v.push([n[0], n[1], n[2], n[0], n[1], n[2], i as f32 / lon as f32, j as f32 / lat as f32, 1.0, 1.0, 1.0, 1.0]);
        }
    }
    let mut idx = Vec::with_capacity((lon * lat * 6) as usize);
    let row = lon + 1;
    for j in 0..lat {
        for i in 0..lon {
            let a = j * row + i;
            let b = a + row;
            idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    (v, idx)
}

/// A flat ring in the x-z plane from radius `inner` to 1, `segments` around, both faces.
/// `uv.x` runs from the inner edge (0) to the outer (1).
pub fn ring(inner: f32, segments: u32) -> (Vec<[f32; 12]>, Vec<u32>) {
    let mut v = Vec::new();
    for i in 0..=segments {
        let phi = std::f32::consts::TAU * i as f32 / segments as f32;
        let (s, c) = phi.sin_cos();
        for (r, u) in [(inner, 0.0), (1.0, 1.0)] {
            v.push([c * r, 0.0, s * r, 0.0, 1.0, 0.0, u, i as f32 / segments as f32, 1.0, 1.0, 1.0, 1.0]);
        }
    }
    let mut idx = Vec::new();
    for i in 0..segments {
        let a = i * 2;
        idx.extend_from_slice(&[a, a + 2, a + 1, a + 1, a + 2, a + 3]);
    }
    (v, idx)
}
