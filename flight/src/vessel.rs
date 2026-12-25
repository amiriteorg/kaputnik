//! One rocket in flight: where it is, how fast it goes, what is left in the tanks and what pushes on it.
//!
//! For now a rocket is a point that turns at once to where it is told. It can't tumble, bend or burn up yet.

use crate::orbit::{self, Orbit};
use crate::rocket::Rocket;
use crate::world::World;
use glam::{DQuat, DVec3};
use std::f64::consts::{PI, TAU};

/// Seconds between two steps under power or in air.
pub const STEP: f64 = 0.05;

#[derive(Clone, Debug)]
pub struct Vessel<'a> {
    pub world: &'a World,
    pub rocket: &'a Rocket,
    /// Seconds since ignition.
    pub time: f64,
    /// Metres from the world's middle, and m/s, seen by somebody who doesn't turn with the world.
    pub at: DVec3,
    pub velocity: DVec3,
    /// The stage that works now, and kg of propellant left in it.
    pub stage: usize,
    pub propellant: f64,
    /// From 0 to 1.
    pub throttle: f64,
    /// The direction the nose points in, of length 1.
    pub nose: DVec3,
}

impl<'a> Vessel<'a> {
    /// On the pad, at the equator.
    pub fn on_pad(rocket: &'a Rocket, world: &'a World) -> Vessel<'a> {
        let at = DVec3::X * world.radius;
        Vessel {
            world,
            rocket,
            time: 0.0,
            at,
            velocity: world.spin(at),
            stage: 0,
            propellant: rocket.stages[0].propellant(),
            throttle: 0.0,
            nose: DVec3::X,
        }
    }

    pub fn mass(&self) -> f64 {
        let above = if self.stage + 1 < self.rocket.stages.len() {
            self.rocket.mass_from(self.stage + 1)
        } else {
            0.0
        };
        self.rocket.stages[self.stage].dry() + self.propellant + above
    }

    pub fn height(&self) -> f64 {
        self.world.height(self.at)
    }

    pub fn up(&self) -> DVec3 {
        self.at.normalize()
    }

    /// The way the ground moves, which is the cheapest way to orbit.
    pub fn east(&self) -> DVec3 {
        DVec3::Y.cross(self.at).normalize()
    }

    /// m/s through the air.
    pub fn airspeed(&self) -> DVec3 {
        self.velocity - self.world.spin(self.at)
    }

    /// How hard the air pushes, in pascals.
    pub fn dynamic_pressure(&self) -> f64 {
        self.world.density(self.height()) * self.airspeed().length_squared() / 2.0
    }

    pub fn orbit(&self) -> Orbit {
        Orbit::of(self.at, self.velocity, self.world.mu())
    }

    /// Newtons, with the throttle where it is.
    pub fn thrust(&self) -> f64 {
        if self.propellant <= 0.0 {
            return 0.0;
        }
        self.rocket.stages[self.stage].thrust_in(self.world.thickness(self.height()))
            * self.throttle
    }

    /// Drop the lowest stage. False when there is no other.
    pub fn separate(&mut self) -> bool {
        if self.stage + 1 >= self.rocket.stages.len() {
            return false;
        }
        self.stage += 1;
        self.propellant = self.rocket.stages[self.stage].propellant();
        true
    }

    /// What the air does to the rocket: the drag of the part in front on the widest part's area.
    fn drag(&self, at: DVec3, velocity: DVec3) -> DVec3 {
        let wind = velocity - self.world.spin(at);
        let parts = || {
            self.rocket.stages[self.stage..]
                .iter()
                .flat_map(|s| &s.parts)
        };
        let widest = parts().map(|p| p.diameter).fold(0.0, f64::max);
        let front = self
            .rocket
            .stages
            .last()
            .and_then(|s| s.parts.first())
            .map_or(0.0, |p| p.drag);
        let area = PI * widest * widest / 4.0;
        -wind * wind.length() * (self.world.density(self.world.height(at)) / 2.0 * front * area)
    }

    fn pull(&self, at: DVec3, velocity: DVec3, mass: f64) -> DVec3 {
        let thickness = self.world.thickness(self.world.height(at));
        let push = if self.propellant > 0.0 {
            self.nose * self.rocket.stages[self.stage].thrust_in(thickness) * self.throttle
        } else {
            DVec3::ZERO
        };
        -at * (self.world.mu() / at.length().powi(3)) + (push + self.drag(at, velocity)) / mass
    }

    /// Move on by up to `dt` seconds, and stop early when the tank runs dry. Runge and Kutta's fourth-order method.
    pub fn step(&mut self, dt: f64) {
        let flow = self.rocket.stages[self.stage].flow() * self.throttle;
        let dt = if flow > 0.0 && self.propellant > 0.0 {
            dt.min(self.propellant / flow)
        } else {
            dt
        };
        let (p, v, m) = (self.at, self.velocity, self.mass());
        let burnt = if self.propellant > 0.0 {
            flow * dt
        } else {
            0.0
        };
        let a1 = self.pull(p, v, m);
        if self.on_ground() && a1.dot(self.up()) <= 0.0 {
            // Too heavy to lift off: the pad carries it, and turns with the world.
            self.at = DQuat::from_rotation_y(TAU / self.world.day * dt) * self.at;
            self.velocity = self.world.spin(self.at);
            self.burn(burnt, dt);
            return;
        }
        let (v2, a2) = (
            v + a1 * dt / 2.0,
            self.pull(p + v * dt / 2.0, v + a1 * dt / 2.0, m - burnt / 2.0),
        );
        let (v3, a3) = (
            v + a2 * dt / 2.0,
            self.pull(p + v2 * dt / 2.0, v + a2 * dt / 2.0, m - burnt / 2.0),
        );
        let (v4, a4) = (v + a3 * dt, self.pull(p + v3 * dt, v + a3 * dt, m - burnt));
        self.at = p + (v + (v2 + v3) * 2.0 + v4) * dt / 6.0;
        self.velocity = v + (a1 + (a2 + a3) * 2.0 + a4) * dt / 6.0;
        self.burn(burnt, dt);
    }

    fn burn(&mut self, burnt: f64, dt: f64) {
        self.propellant = if self.propellant - burnt < 1e-9 {
            0.0
        } else {
            self.propellant - burnt
        };
        self.time += dt;
    }

    /// Standing still at the height of the ground.
    pub fn on_ground(&self) -> bool {
        self.height() < 0.01 && self.airspeed().length() < 0.01
    }

    /// Fall for `dt` seconds with the engine off. Only above the air.
    pub fn coast(&mut self, dt: f64) {
        (self.at, self.velocity) = orbit::coast(self.at, self.velocity, self.world.mu(), dt);
        self.time += dt;
    }
}
