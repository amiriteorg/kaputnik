//! `kaputnik rockets/second-try.toml`: read a rocket, show its stages, fly it, tell what happened.

use kaputnik_flight::autopilot::{self, End};
use kaputnik_flight::rocket::{self, Rocket};
use kaputnik_flight::{G0, world};
use std::process::ExitCode;

const PARTS: &str = include_str!("../../data/parts.toml");
const WORLDS: &str = include_str!("../../data/worlds.toml");
/// Metres above the ground.
const TARGET: f64 = 120_000.0;

fn main() -> ExitCode {
    let Some(file) = std::env::args().nth(1) else {
        eprintln!("Which rocket? For example: kaputnik rockets/second-try.toml");
        return ExitCode::from(2);
    };
    match fly(&file) {
        Ok(End::Orbit) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(why) => {
            eprintln!("{file}: {why}");
            ExitCode::from(2)
        }
    }
}

fn fly(file: &str) -> Result<End, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let parts = rocket::catalogue(PARTS)?;
    let worlds = world::worlds(WORLDS)?;
    let home = &worlds["home"];
    let rocket = Rocket::read(&text, &parts)?;

    println!(
        "{}, {:.1} t on the pad on {}\n",
        rocket.name,
        rocket.mass_from(0) / 1000.0,
        home.name
    );
    println!("Stage   Mass     Thrust to weight   Change of speed");
    for (n, stage) in rocket.stages.iter().enumerate() {
        let mass = rocket.mass_from(n);
        let air = if n == 0 { 1.0 } else { 0.0 };
        println!(
            "{:<7} {:>5.1} t   {:>16.2}   {:>11.0} m/s",
            n + 1,
            mass / 1000.0,
            stage.thrust_in(air) / (mass * G0),
            rocket.delta_v(n)
        );
    }

    let flight = autopilot::to_orbit(&rocket, home, TARGET);
    println!("\n  Time     Height      Speed");
    for e in &flight.events {
        println!(
            "{:>4.0} s   {:>6.1} km  {:>5.0} m/s   {}",
            e.time,
            e.height / 1000.0,
            e.speed,
            e.what
        );
    }
    let left = flight.vessel.propellant;
    println!();
    match flight.end {
        End::Orbit => {
            let o = flight.vessel.orbit();
            println!(
                "Orbit: {:.0} by {:.0} km, once round in {:.0} minutes. {left:.0} kg of propellant left.",
                (o.periapsis - home.radius) / 1000.0,
                (o.apoapsis - home.radius) / 1000.0,
                o.period / 60.0
            );
        }
        End::StayedOnPad => println!("Kaputt. The engine is weaker than the rocket is heavy."),
        End::CameDown => println!("Kaputt. It ran out of speed before it reached orbit."),
        End::Lost => println!("Nobody knows where it went."),
    }
    Ok(flight.end)
}
