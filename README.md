# Kaputnik

Build a rocket out of parts. Launch it. Find out why it broke. Then reach orbit.

Kaputnik will be a free, open game about building spacecraft and flying them with real orbital mechanics, for people who
love games like Kerbal Space Program. It will run on Mac, Windows and Linux, work offline, and keep every part, rocket
and world in a text file you can change.

**There is no game yet.** What exists is the flight core: it reads a rocket from a file and flies it to orbit, in text.
[PLAN.md](PLAN.md) says what comes next.

## Try the flight core

You need [Rust](https://rustup.rs).

```sh
git clone https://github.com/amiriteorg/kaputnik.git
cd kaputnik
cargo run -- rockets/first-try.toml     # stays on the pad
cargo run -- rockets/second-try.toml    # reaches orbit
```

```
Second Try, 18.3 t on the pad at Oops

Stage   Mass     Thrust to weight   Change of speed
1        18.3 t               1.25          3125 m/s
2         4.0 t               1.01          3018 m/s

  Time     Height      Speed
   0 s      0.0 km      0 m/s   Ignition
  77 s     11.8 km    571 m/s   The air pushes hardest, 37 kPa
 136 s     42.8 km   1999 m/s   Stage separation
 291 s    100.0 km   3385 m/s   Engine off, coasting up
 484 s    120.0 km   3335 m/s   Burn to make the orbit round
 498 s    120.0 km   3570 m/s   In orbit
```

Now copy `rockets/second-try.toml`, change the stack and fly your own. The parts are in
[data/parts.toml](data/parts.toml).

## The name

On 6 December 1957 the United States tried to launch its first satellite. The rocket
[rose about four feet, fell back and exploded](https://www.nasa.gov/feature/60-years-ago-vanguard-fails-to-reach-orbit).
The newspapers called it Flopnik and Kaputnik. The satellite was thrown clear of the fire, and is in a museum today. Three
months later its twin reached orbit. It is still up there, the oldest satellite we have.

That is the game.

## Help

The most useful thing now is to read [the plan](PLAN.md) and
[say what is wrong with it](https://github.com/amiriteorg/kaputnik/issues).

If you want to play something open today, try [Starwright](https://github.com/jsmith0475/Starwright). It runs in your
browser.

## Licence

The code is under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever you prefer. Pictures, models and sounds
will be under [CC0](https://creativecommons.org/publicdomain/zero/1.0/).

Kaputnik is an [openclone](https://openclone.sh) project, built with AI. It isn't connected to Kerbal Space Program or
its makers.
