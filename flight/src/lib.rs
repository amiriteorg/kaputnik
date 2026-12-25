//! The physics of Kaputnik. Everything is in SI units: metres, kilograms, seconds, newtons.
//! This crate draws nothing and reads no clock, so a flight can be tested without a window.

pub mod autopilot;
pub mod orbit;
pub mod rocket;
pub mod vessel;
pub mod world;

/// Standard gravity, which turns a specific impulse in seconds into a speed.
pub const G0: f64 = 9.806_65;
