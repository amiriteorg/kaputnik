//! Each test compares the simulation with something that doesn't come from it: a formula, a much slower calculation,
//! or what has to happen to a rocket.

use glam::DVec3;
use kaputnik_flight::autopilot::{End, to_orbit};
use kaputnik_flight::orbit::{Orbit, coast};
use kaputnik_flight::rocket::{Catalogue, Rocket, catalogue};
use kaputnik_flight::vessel::Vessel;
use kaputnik_flight::world::{World, worlds};

fn home() -> World {
    worlds(include_str!("../../data/worlds.toml"))
        .unwrap()
        .remove("home")
        .unwrap()
}

fn parts() -> Catalogue {
    catalogue(include_str!("../../data/parts.toml")).unwrap()
}

fn rocket(stack: &[&str]) -> Rocket {
    Rocket::read(&format!("name = \"Test\"\nstack = {stack:?}"), &parts()).unwrap()
}

/// Falling, worked out in tiny steps.
fn slowly(mut at: DVec3, mut velocity: DVec3, mu: f64, dt: f64, steps: usize) -> (DVec3, DVec3) {
    let h = dt / steps as f64;
    let pull = |p: DVec3| -p * (mu / p.length().powi(3));
    for _ in 0..steps {
        let (v1, a1) = (velocity, pull(at));
        let (v2, a2) = (velocity + a1 * h / 2.0, pull(at + v1 * h / 2.0));
        let (v3, a3) = (velocity + a2 * h / 2.0, pull(at + v2 * h / 2.0));
        let (v4, a4) = (velocity + a3 * h, pull(at + v3 * h));
        at += (v1 + (v2 + v3) * 2.0 + v4) * h / 6.0;
        velocity += (a1 + (a2 + a3) * 2.0 + a4) * h / 6.0;
    }
    (at, velocity)
}

#[test]
fn burning_far_from_everything_gives_what_the_rocket_equation_says() {
    let nowhere = World {
        name: "Nowhere".into(),
        radius: 1.0,
        gravity: 0.0,
        day: 1e12,
        air: None,
    };
    let rocket = rocket(&["capsule", "tank-small", "engine-space"]);
    let mut v = Vessel::on_pad(&rocket, &nowhere);
    v.at = DVec3::X * 1e9;
    v.velocity = DVec3::ZERO;
    v.throttle = 1.0;
    while v.propellant > 0.0 {
        v.step(0.05);
    }
    // 1,100 + 140 + 250 kg empty, 1,200 kg of propellant, 340 s.
    let expected = 340.0 * 9.80665 * (2690.0_f64 / 1490.0).ln();
    assert!(
        (v.velocity.length() - expected).abs() < 0.01,
        "{} instead of {expected}",
        v.velocity.length()
    );
    assert!((rocket.delta_v(0) - expected).abs() < 1e-6);
}

#[test]
fn an_orbit_worked_out_at_once_ends_where_tiny_steps_end() {
    let mu = home().mu();
    let at = DVec3::new(1_800_000.0, 100_000.0, -40_000.0);
    let round = (mu / at.length()).sqrt();
    // Nearly round, long, and fast enough to leave for good.
    for speed in [1.0, 1.35, 1.6] {
        let velocity = DVec3::new(0.2, 0.1, 1.0).normalize() * round * speed;
        for dt in [30.0, 1_500.0, 6_000.0] {
            let (p, v) = coast(at, velocity, mu, dt);
            let (slow_p, slow_v) = slowly(at, velocity, mu, dt, 60_000);
            assert!(
                (p - slow_p).length() < 0.01,
                "{speed} {dt}: {} m apart",
                (p - slow_p).length()
            );
            assert!(
                (v - slow_v).length() < 1e-5,
                "{speed} {dt}: {} m/s apart",
                (v - slow_v).length()
            );
        }
    }
}

#[test]
fn time_can_run_fast_without_an_error_that_grows() {
    let mu = home().mu();
    let (at, velocity) = (DVec3::X * 1_800_000.0, DVec3::new(100.0, 300.0, -3_900.0));
    let year = 365.0 * 86_400.0;
    let at_once = coast(at, velocity, mu, year);
    let mut by_day = (at, velocity);
    for _ in 0..365 {
        by_day = coast(by_day.0, by_day.1, mu, 86_400.0);
    }
    assert!(
        (at_once.0 - by_day.0).length() < 10.0,
        "{} m apart after a year",
        (at_once.0 - by_day.0).length()
    );
    let there_and_back = coast(at_once.0, at_once.1, mu, -year);
    assert!((there_and_back.0 - at).length() < 10.0);
}

#[test]
fn the_highest_point_is_where_and_when_it_is_said_to_be() {
    let mu = home().mu();
    let (at, velocity) = (DVec3::X * 1_800_000.0, DVec3::new(400.0, 0.0, -4_200.0));
    for (at, velocity) in [(at, velocity), coast(at, velocity, mu, 5_000.0)] {
        let orbit = Orbit::of(at, velocity, mu);
        let (top, there) = coast(at, velocity, mu, orbit.to_apoapsis(at, velocity));
        assert!((top.length() - orbit.apoapsis).abs() < 0.01);
        assert!(
            top.normalize().dot(there).abs() < 1e-3,
            "still going up or down"
        );
    }
}

#[test]
fn the_second_try_reaches_orbit_and_stays_there() {
    let (home, parts) = (home(), parts());
    let rocket = Rocket::read(include_str!("../../rockets/second-try.toml"), &parts).unwrap();
    let flight = to_orbit(&rocket, &home, 120_000.0);
    assert_eq!(flight.end, End::Orbit);
    let mut v = flight.vessel;
    // Ten days later it is still above the air.
    for _ in 0..1_000 {
        v.coast(864.0);
        assert!(v.height() > home.space());
    }
}

#[test]
fn the_first_try_stays_on_the_pad_and_turns_with_the_world() {
    let (home, parts) = (home(), parts());
    let rocket = Rocket::read(include_str!("../../rockets/first-try.toml"), &parts).unwrap();
    let flight = to_orbit(&rocket, &home, 120_000.0);
    assert_eq!(flight.end, End::StayedOnPad);
    let v = flight.vessel;
    assert!(v.on_ground() && v.propellant == 0.0);
    let turned = v.at.angle_between(DVec3::X);
    assert!((turned - v.time / home.day * std::f64::consts::TAU).abs() < 1e-9);
}

/// The home world is made for this: were it smaller, one stage would do and staging would be decoration.
#[test]
fn one_stage_is_not_enough_however_many_tanks_it_has() {
    let home = home();
    for tanks in 1..=5 {
        let mut stack = vec!["capsule"];
        stack.extend(vec!["tank"; tanks]);
        stack.push("engine-lift");
        assert_eq!(
            to_orbit(&rocket(&stack), &home, 120_000.0).end,
            End::CameDown,
            "{tanks} tanks"
        );
    }
}

#[test]
fn the_same_flight_is_the_same_to_the_last_bit() {
    let home = home();
    let rocket = rocket(&[
        "capsule",
        "tank-small",
        "tank-small",
        "engine-space",
        "ring",
        "tank",
        "tank",
        "tank",
        "engine-lift",
    ]);
    let (a, b) = (
        to_orbit(&rocket, &home, 120_000.0).vessel,
        to_orbit(&rocket, &home, 120_000.0).vessel,
    );
    assert_eq!(
        (a.at, a.velocity, a.time, a.propellant),
        (b.at, b.velocity, b.time, b.propellant)
    );
}

#[test]
fn a_rocket_that_cannot_be_built_says_why() {
    let read = |text: &str| Rocket::read(text, &parts()).unwrap_err();
    assert!(
        read("name = \"X\"\nstack = [\"capsul\"]")
            .contains("no part called \"capsul\". The parts are: capsule")
    );
    assert!(read("name = \"X\"\nstack = [\"tank\", \"engine-lift\"]").contains("can steer"));
    assert!(read("name = \"X\"\nstack = []").contains("can steer"));
    assert!(read("name = \"X\"\nstak = []").contains("stak"));
}
