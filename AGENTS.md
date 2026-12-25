# Kaputnik

Read [PLAN.md](PLAN.md) first: what the game is, what it isn't, and the milestones.

- `flight/` is the physics, a library. It must not draw, read a clock or use the network.
- `cli/` flies a rocket file in the terminal. `data/` holds parts and worlds, `rockets/` the rockets.
- Check everything: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`

## Rules a change must not break

- Clean room: work from public pages about the paid game. Never read or copy its code, data, names, pictures or looks.
- A physics test compares with something from outside: a formula, a slower calculation, or another program.
- One stage must not reach orbit from the home world, and Second Try must. The tests check both. If they fail, fix the
  parts or the physics, not the test.
- SI units everywhere: metres, kilograms, seconds, newtons.
- Code taken from another project keeps its licence and its author's name.
- Say in the README what doesn't work yet.
