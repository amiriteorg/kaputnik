//! Worlds: a round body with gravity, a spin and maybe an atmosphere. Read from `data/worlds.toml`.

use glam::DVec3;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    pub name: String,
    /// Metres from the middle to sea level.
    pub radius: f64,
    /// Gravity at sea level, m/s².
    pub gravity: f64,
    /// Seconds for one turn. Every world turns around its y axis.
    pub day: f64,
    pub air: Option<Air>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Air {
    /// kg/m³ at sea level.
    pub density: f64,
    /// Metres of height in which the air gets 2.718 times thinner.
    pub scale_height: f64,
    /// Above this height there is none.
    pub top: f64,
}

pub fn worlds(text: &str) -> Result<BTreeMap<String, World>, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

impl World {
    /// The gravitational parameter, m³/s².
    pub fn mu(&self) -> f64 {
        self.gravity * self.radius * self.radius
    }

    pub fn height(&self, at: DVec3) -> f64 {
        at.length() - self.radius
    }

    /// How fast the ground and the air move at a place, because the world turns.
    pub fn spin(&self, at: DVec3) -> DVec3 {
        DVec3::Y.cross(at) * (std::f64::consts::TAU / self.day)
    }

    /// The air at a height as a share of the air at sea level.
    pub fn thickness(&self, height: f64) -> f64 {
        match &self.air {
            Some(air) if height < air.top => (-height.max(0.0) / air.scale_height).exp(),
            _ => 0.0,
        }
    }

    pub fn density(&self, height: f64) -> f64 {
        self.air.as_ref().map_or(0.0, |air| air.density) * self.thickness(height)
    }

    /// The height at which nothing slows an orbit down.
    pub fn space(&self) -> f64 {
        self.air.as_ref().map_or(0.0, |air| air.top)
    }
}
