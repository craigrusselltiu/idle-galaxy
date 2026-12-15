//! Units and places. A place is a star-anchored position: the star's position in the galaxy
//! (kly) plus an offset from it in metres. Differences between places are taken part by part,
//! so a planet's surface and a star a thousand light years away keep full precision together.

use glam::DVec3;

pub const M_PER_KLY: f64 = 9.460_730_472_580_8e18;
pub const M_PER_LY: f64 = 9.460_730_472_580_8e15;
pub const M_PER_AU: f64 = 1.495_978_707e11;
pub const SUN_RADIUS_M: f64 = 6.957e8;
pub const EARTH_RADIUS_M: f64 = 6.371e6;

/// Game seconds per real second: a day on an Earth-like world lasts 24 real minutes.
pub const TIME_SCALE: f64 = 60.0;

/// A position: a galaxy part in kly and a local part in metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub kly: DVec3,
    pub m: DVec3,
}

impl Place {
    pub const ORIGIN: Place = Place { kly: DVec3::ZERO, m: DVec3::ZERO };

    pub fn at_kly(kly: DVec3) -> Place {
        Place { kly, m: DVec3::ZERO }
    }

    /// `self - other`, in metres.
    pub fn minus(&self, other: &Place) -> DVec3 {
        (self.kly - other.kly) * M_PER_KLY + (self.m - other.m)
    }

    /// This place moved by `d` metres.
    pub fn plus(&self, d: DVec3) -> Place {
        let mut p = Place { kly: self.kly, m: self.m + d };
        // Fold large local offsets into the galaxy part so the metres stay small.
        if p.m.length_squared() > (1.0e15f64).powi(2) {
            let carry = p.m / M_PER_KLY;
            p.kly += carry;
            p.m = DVec3::ZERO;
        }
        p
    }

    /// The galaxy-scale position in kly (for the sky).
    pub fn galaxy(&self) -> DVec3 {
        self.kly + self.m / M_PER_KLY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differences_keep_precision() {
        let star = Place::at_kly(DVec3::new(27.31, 0.02, -8.77));
        let a = star.plus(DVec3::new(1.5e11, 0.0, 0.0));
        let b = star.plus(DVec3::new(1.5e11 + 2.0, 0.0, 0.0));
        assert!((b.minus(&a).x - 2.0).abs() < 1e-3);
    }
}
