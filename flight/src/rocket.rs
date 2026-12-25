//! Parts and rockets, both read from plain text files so that anybody can add one.

use crate::G0;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    /// kg, without propellant.
    pub mass: f64,
    /// kg
    #[serde(default)]
    pub propellant: f64,
    /// Metres.
    pub diameter: f64,
    /// How much the shape resists the air when it is the front of the rocket.
    #[serde(default = "blunt")]
    pub drag: f64,
    /// The rocket comes apart above this part, and the part falls away with the lower stage.
    #[serde(default)]
    pub separates: bool,
    /// Somebody or something inside can steer.
    #[serde(default)]
    pub steers: bool,
    pub engine: Option<Engine>,
}

fn blunt() -> f64 {
    0.8
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engine {
    /// Newtons in a vacuum.
    pub thrust: f64,
    /// Specific impulse in seconds, in sea-level air and in a vacuum.
    pub isp_sea: f64,
    pub isp_vacuum: f64,
}

impl Engine {
    /// kg/s at full throttle. The same everywhere: air pressure costs thrust, not propellant.
    pub fn flow(&self) -> f64 {
        self.thrust / (self.isp_vacuum * G0)
    }

    /// Newtons where the air is `thickness` times as thick as at the home world's sea level.
    pub fn thrust_in(&self, thickness: f64) -> f64 {
        self.flow() * G0 * (self.isp_vacuum + (self.isp_sea - self.isp_vacuum) * thickness)
    }
}

/// The parts that work and fall away together.
#[derive(Clone, Debug)]
pub struct Stage {
    pub parts: Vec<Part>,
}

impl Stage {
    pub fn dry(&self) -> f64 {
        self.parts.iter().map(|p| p.mass).sum()
    }
    pub fn propellant(&self) -> f64 {
        self.parts.iter().map(|p| p.propellant).sum()
    }
    fn engines(&self) -> impl Iterator<Item = &Engine> {
        self.parts.iter().filter_map(|p| p.engine.as_ref())
    }
    pub fn flow(&self) -> f64 {
        self.engines().map(Engine::flow).sum()
    }
    pub fn thrust_in(&self, thickness: f64) -> f64 {
        self.engines().map(|e| e.thrust_in(thickness)).sum()
    }
}

#[derive(Clone, Debug)]
pub struct Rocket {
    pub name: String,
    /// The first one to burn comes first.
    pub stages: Vec<Stage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RocketFile {
    name: String,
    /// Part ids from the top down.
    stack: Vec<String>,
}

pub type Catalogue = BTreeMap<String, Part>;

pub fn catalogue(text: &str) -> Result<Catalogue, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

impl Rocket {
    pub fn read(text: &str, parts: &Catalogue) -> Result<Rocket, String> {
        let file: RocketFile = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut stages = vec![Stage { parts: Vec::new() }];
        for id in &file.stack {
            let part = parts.get(id).ok_or_else(|| {
                let known: Vec<_> = parts.keys().map(String::as_str).collect();
                format!(
                    "There is no part called \"{id}\". The parts are: {}.",
                    known.join(", ")
                )
            })?;
            if part.separates {
                stages.push(Stage { parts: Vec::new() });
            }
            stages
                .last_mut()
                .expect("there is always a stage")
                .parts
                .push(part.clone());
        }
        stages.reverse();
        let rocket = Rocket {
            name: file.name,
            stages,
        };
        if !rocket
            .stages
            .iter()
            .any(|s| s.parts.iter().any(|p| p.steers))
        {
            return Err("Nothing on this rocket can steer it. Add a capsule or a probe.".into());
        }
        Ok(rocket)
    }

    /// kg of everything from this stage up, full.
    pub fn mass_from(&self, stage: usize) -> f64 {
        self.stages[stage..]
            .iter()
            .map(|s| s.dry() + s.propellant())
            .sum()
    }

    /// How much each stage can change the speed in a vacuum, m/s. Tsiolkovsky's rocket equation.
    pub fn delta_v(&self, stage: usize) -> f64 {
        let (s, full) = (&self.stages[stage], self.mass_from(stage));
        if s.flow() == 0.0 {
            return 0.0;
        }
        s.thrust_in(0.0) / s.flow() * (full / (full - s.propellant())).ln()
    }
}
