//! Orbits around one world. No steps in time are needed: a place on an orbit is worked out directly, so time can
//! run a hundred thousand times faster without an error that grows.

use glam::DVec3;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    /// Half the long axis. Negative for a path that never comes back.
    pub semi_major: f64,
    pub eccentricity: f64,
    /// Lowest and highest distance from the world's middle. The highest is infinite for a path that never comes back.
    pub periapsis: f64,
    pub apoapsis: f64,
    /// Seconds for one round, infinite for a path that never comes back.
    pub period: f64,
}

impl Orbit {
    pub fn of(at: DVec3, velocity: DVec3, mu: f64) -> Orbit {
        let energy = velocity.length_squared() / 2.0 - mu / at.length();
        let semi_major = -mu / (2.0 * energy);
        let eccentricity = (velocity.cross(at.cross(velocity)) / mu - at.normalize()).length();
        let closed = energy < 0.0;
        Orbit {
            semi_major,
            eccentricity,
            periapsis: semi_major * (1.0 - eccentricity),
            apoapsis: if closed {
                semi_major * (1.0 + eccentricity)
            } else {
                f64::INFINITY
            },
            period: if closed {
                TAU * (semi_major.powi(3) / mu).sqrt()
            } else {
                f64::INFINITY
            },
        }
    }

    /// Seconds until the highest point, from a place on the orbit. Infinite for a path that never comes back.
    pub fn to_apoapsis(&self, at: DVec3, velocity: DVec3) -> f64 {
        if !self.period.is_finite() {
            return f64::INFINITY;
        }
        let e = self.eccentricity;
        let angle = ((1.0 - at.length() / self.semi_major) / e.max(1e-12))
            .clamp(-1.0, 1.0)
            .acos();
        let since_low = (angle - e * angle.sin()) / TAU * self.period;
        if at.dot(velocity) >= 0.0 {
            self.period / 2.0 - since_low
        } else {
            self.period / 2.0 + since_low
        }
    }
}

/// Stumpff's functions C and S, which let one formula serve ellipses and hyperbolas.
fn stumpff(z: f64) -> (f64, f64) {
    if z > 1e-6 {
        let s = z.sqrt();
        ((1.0 - s.cos()) / z, (s - s.sin()) / (s * z))
    } else if z < -1e-6 {
        let s = (-z).sqrt();
        ((s.cosh() - 1.0) / -z, (s.sinh() - s) / (s * -z))
    } else {
        (0.5 - z / 24.0, 1.0 / 6.0 - z / 120.0)
    }
}

/// Where something that only falls will be after `dt` seconds, and how fast it moves there.
///
/// Kepler's problem in universal variables. The time grows steadily with `x`, so the answer is first fenced in and
/// then found with Newton's steps, halving the fence whenever a step would leave it.
pub fn coast(at: DVec3, velocity: DVec3, mu: f64, dt: f64) -> (DVec3, DVec3) {
    let r0 = at.length();
    let alpha = 2.0 / r0 - velocity.length_squared() / mu;
    let dt = if alpha > 0.0 {
        dt % (TAU / (mu * alpha.powi(3)).sqrt())
    } else {
        dt
    };
    if dt == 0.0 {
        return (at, velocity);
    }
    if dt < 0.0 {
        let (p, v) = coast(at, -velocity, mu, -dt);
        return (p, -v);
    }
    let root = mu.sqrt();
    let radial = at.dot(velocity) / root;
    // The time to reach x, and the distance from the middle there, which is also how fast that time grows.
    let time = |x: f64| {
        let (c, s) = stumpff(alpha * x * x);
        let t = radial * x * x * c + (1.0 - alpha * r0) * x.powi(3) * s + r0 * x;
        let r = radial * x * (1.0 - alpha * x * x * s) + (1.0 - alpha * r0) * x * x * c + r0;
        (t - root * dt, r)
    };
    let (mut low, mut high) = (0.0, root * dt / r0);
    while time(high).0 < 0.0 {
        low = high;
        high *= 2.0;
    }
    let mut x = (low + high) / 2.0;
    for _ in 0..200 {
        let (miss, r) = time(x);
        if miss > 0.0 {
            high = x
        } else {
            low = x
        }
        let step = x - miss / r;
        let next = if step > low && step < high {
            step
        } else {
            (low + high) / 2.0
        };
        if (next - x).abs() <= 1e-14 * x.abs() {
            break;
        }
        x = next;
    }
    let (c, s) = stumpff(alpha * x * x);
    let f = 1.0 - x * x / r0 * c;
    let g = dt - x.powi(3) / root * s;
    let place = at * f + velocity * g;
    let r = place.length();
    let df = root / (r * r0) * x * (alpha * x * x * s - 1.0);
    let dg = 1.0 - x * x / r * c;
    (place, at * df + velocity * dg)
}
