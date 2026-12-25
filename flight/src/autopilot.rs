//! Flies a rocket to a round orbit. The tests use it to prove that a rocket and a world fit together, and the game
//! will offer it as a helper.

use crate::rocket::Rocket;
use crate::vessel::{STEP, Vessel};
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Orbit,
    /// The thrust never beat the weight.
    StayedOnPad,
    /// It flew and hit the ground.
    CameDown,
    /// It neither reached orbit nor came down within a day.
    Lost,
}

/// Something worth telling: when, how high, how fast through the air.
#[derive(Clone, Debug)]
pub struct Event {
    pub time: f64,
    pub height: f64,
    pub speed: f64,
    pub what: String,
}

impl Event {
    fn now(v: &Vessel, what: &str) -> Event {
        Event {
            time: v.time,
            height: v.height(),
            speed: v.airspeed().length(),
            what: what.into(),
        }
    }
}

pub struct Report<'a> {
    pub end: End,
    pub events: Vec<Event>,
    pub vessel: Vessel<'a>,
}

/// How long the engines need to change the speed by `delta_v` in a vacuum, over as many stages as it takes.
fn burn_time(v: &Vessel, mut delta_v: f64) -> f64 {
    let (mut mass, mut propellant, mut time) = (v.mass(), v.propellant, 0.0);
    for n in v.stage..v.rocket.stages.len() {
        let stage = &v.rocket.stages[n];
        if n > v.stage {
            (mass, propellant) = (v.rocket.mass_from(n), stage.propellant());
        }
        if stage.flow() == 0.0 {
            continue;
        }
        let exhaust = stage.thrust_in(0.0) / stage.flow();
        let needed = mass * (1.0 - (-delta_v / exhaust).exp());
        if needed <= propellant {
            return time + needed / stage.flow();
        }
        time += propellant / stage.flow();
        delta_v -= exhaust * (mass / (mass - propellant)).ln();
    }
    time
}

#[derive(PartialEq)]
enum Phase {
    Climb,
    Coast,
    MakeRound,
}

/// Climb and lean over, burn until the top of the path is `target` metres high, coast there and make the path round.
pub fn to_orbit<'a>(rocket: &'a Rocket, world: &'a World, target: f64) -> Report<'a> {
    let mut v = Vessel::on_pad(rocket, world);
    let mut events = vec![Event::now(&v, "Ignition")];
    let mut hardest = (0.0, events[0].clone());
    let mut phase = Phase::Climb;
    let round = (world.mu() / (world.radius + target)).sqrt();
    let end = loop {
        let path = v.orbit();
        let (top, bottom) = (path.apoapsis - world.radius, path.periapsis - world.radius);
        if bottom > world.space() && bottom >= target * 0.98 {
            v.throttle = 0.0;
            events.push(Event::now(&v, "In orbit"));
            break End::Orbit;
        }
        if v.height() < 0.0 {
            events.push(Event::now(&v, "Hit the ground"));
            break End::CameDown;
        }
        if v.time > 86_400.0 {
            break End::Lost;
        }
        if v.propellant <= 0.0 && phase != Phase::Coast {
            if v.on_ground() {
                events.push(Event::now(&v, "Out of propellant, still on the pad"));
                break End::StayedOnPad;
            }
            if v.separate() {
                events.push(Event::now(&v, "Stage separation"));
            }
        }
        match phase {
            Phase::Climb => {
                // Straight up at first, nearly flat where the air ends.
                let lean = (v.height() / (world.space().max(10_000.0) * 0.6))
                    .clamp(0.0, 1.0)
                    .powf(0.45);
                let tilt = lean * 88_f64.to_radians();
                v.nose = v.up() * tilt.cos() + v.east() * tilt.sin();
                v.throttle = 1.0;
                if top >= target {
                    v.throttle = 0.0;
                    // The last of the air takes a little off the top. Look again above it.
                    if v.height() > world.space() {
                        events.push(Event::now(&v, "Engine off, coasting up"));
                        phase = Phase::Coast;
                    }
                }
            }
            Phase::Coast => {
                v.throttle = 0.0;
                // Half of the burn before the top, half after it.
                let speed_there = v.at.cross(v.velocity).length() / path.apoapsis;
                if path.to_apoapsis(v.at, v.velocity) <= burn_time(&v, round - speed_there) / 2.0 {
                    events.push(Event::now(&v, "Burn to make the orbit round"));
                    phase = Phase::MakeRound;
                }
            }
            Phase::MakeRound => {
                // Flat along the ground, and just enough up or down to stop climbing or sinking.
                let level = v.velocity.reject_from(v.up()).normalize();
                v.nose = (level - v.up() * (v.velocity.dot(v.up()) / 200.0).clamp(-0.5, 0.5))
                    .normalize();
                v.throttle = 1.0;
            }
        }
        v.step(STEP);
        if v.dynamic_pressure() > hardest.0 {
            hardest = (v.dynamic_pressure(), Event::now(&v, ""));
        }
    };
    if hardest.0 > 100.0 {
        hardest.1.what = format!("The air pushes hardest, {:.0} kPa", hardest.0 / 1000.0);
        let place = events
            .iter()
            .position(|e| e.time > hardest.1.time)
            .unwrap_or(events.len());
        events.insert(place, hardest.1);
    }
    Report {
        end,
        events,
        vessel: v,
    }
}
