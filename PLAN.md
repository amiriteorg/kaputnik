# The plan

Written on 25 December 2026. Change it when a test proves it wrong.

## What it is for

Kerbal Space Program taught many people how rockets and orbits work. It is closed, and
[the studio behind its sequel was reportedly shut down in 2024](https://en.wikipedia.org/wiki/Kerbal_Space_Program_2).
A game like it should belong to its players, so that nobody can switch it off.

Kaputnik is that game: build a rocket from parts, fly it by hand, learn from what breaks, land on another world and
come home. A person who has never heard of orbital mechanics should reach orbit on their first evening.

## What exists already

Checked on 25 December 2026, from each project's own pages. We haven't played them.

| Project | What it does | Why it isn't enough |
| --- | --- | --- |
| [Starwright](https://github.com/jsmith0475/Starwright), MIT | By its own account almost everything: 202 parts, 19 worlds, docking, landing, a career | It runs in a browser. It is five weeks old and has one developer. A desktop app, sharing rockets and add-on parts are on its list, not built |
| [Orbiter](https://github.com/orbitersim/orbiter), MIT | Flies real spacecraft, very precisely | You don't build your own from parts, and it is for Windows |
| [Open Space Program](https://github.com/TheOpenSpaceProgram/osp-magnum), MIT | An engine for a game like this, started in 2020 | Its last change was in November 2025. Its page says that the game itself "will practically be a separate project" |
| [Kitten Space Agency](https://kittenspaceagency.wiki.gg/wiki/Frequently_asked_questions) | A new game by a professional studio, free for now | It isn't open source and isn't expected to be. Officially it supports only Windows |

**Starwright is the reason to be careful.** openclone doesn't build a second version of something that is already
being built in the open. Kaputnik is worth making only if it is different where it counts:

1. **A program on your computer**, not a page in a browser. It has its own window, works offline and saves files you can see.
2. **Made to be changed.** Parts, rockets and worlds are text files from the first day.
3. **Big ships.** Hundreds of parts without a slideshow. We expect native code to allow this, and haven't measured it.

After milestone 1 we compare the two honestly. If Starwright can have these three things sooner, we help there and stop
here.

Starwright's licence lets us use its code and numbers, with credit. Its physics checks are a good second opinion for
ours. Nothing has been taken from it so far.

## What it has to do

The ten main jobs of the original, each from a public page. We work from public pages only, and use none of its code,
names, pictures or looks.

| | Job | Milestone |
| --- | --- | --- |
| 1 | [Build a rocket from parts](https://wiki.kerbalspaceprogram.com/wiki/Vehicle_Assembly_Building), and see what it weighs and how far it can go | 2 |
| 2 | [Launch it and fly it by hand](https://wiki.kerbalspaceprogram.com/wiki/SAS), with help to hold it steady | 1 |
| 3 | [See your path on a map](https://wiki.kerbalspaceprogram.com/wiki/Map_view), and what it will meet | 3 |
| 4 | [Plan a burn](https://wiki.kerbalspaceprogram.com/wiki/Maneuver_node) before you spend the fuel | 3 |
| 5 | [Speed up time](https://wiki.kerbalspaceprogram.com/wiki/Time_warp) on long trips | 3 |
| 6 | [Come home through the air](https://wiki.kerbalspaceprogram.com/wiki/Re-entry) and land in one piece | 4 |
| 7 | [Dock two ships](https://wiki.kerbalspaceprogram.com/wiki/Docking), and move fuel and crew between them | 5 |
| 8 | [Step outside](https://wiki.kerbalspaceprogram.com/wiki/EVA), walk, and pick things up | 5 |
| 9 | [Run a space program](https://wiki.kerbalspaceprogram.com/wiki/Career): missions, research, money | 6 |
| 10 | [Add parts and worlds that others made](https://wiki.kerbalspaceprogram.com/wiki/Addon) | 7 |

**Not in the first version:** aeroplanes, playing together, phones, consoles and headsets.

## Milestones

Each one ends with something a person can do, and a check that can fail.

| | You can | It is done when |
| --- | --- | --- |
| **0. Flight core** | Fly a rocket file to orbit, in text | **Done.** 9 tests compare it with formulas and with a slower calculation |
| **1. First launch** | Fly Second Try by hand from a pad you can see | Three people who never played such a game reach orbit within an hour, without help from us. It runs at 60 pictures a second with 100 parts on a five-year-old laptop. *Then we compare with Starwright* |
| **2. Assembly hall** | Build your own rocket with the mouse | The same three people build one that reaches orbit. What the hall promises about speed is what the flight gives, within 1% |
| **3. Another world** | Plan a trip to the moon, speed up time, and land | A planned burn brings the ship within 1 km of what the map showed |
| **4. Home again** | Survive the heat, open a parachute, walk away | A round trip to the moon works from start to end. **First public version, for Mac, Windows and Linux** |
| **5. Meeting in orbit** | Dock two ships and step outside | 1,000 dockings by a script, and no ship shakes itself apart |
| **6. A space program** | Play from the first hop to the far worlds with a goal each time | A new player always knows what to try next |
| **7. Open house** | Add somebody else's parts and worlds by dropping a folder in | A person outside the project makes a parts pack from the guide alone |
| **8. Finished** | Recommend it to a friend | It meets [openclone's five points](https://github.com/amiriteorg/openclone#when-a-release-counts), checked by five outside testers |

## How it is built

| Decision | Why |
| --- | --- |
| **The physics is a library of its own**, in Rust. It draws nothing | Every flight can be tested without a window. Open Space Program put its years into an engine; we want them in the game |
| **The game is made in [Godot](https://godotengine.org) 4.8**, joined to the physics with [gdext](https://github.com/godot-rust/gdext) | Free, open, runs on all three systems, and many people who make add-ons know it. gdext's support for phones and browsers is experimental, so those wait |
| **Positions are 64-bit numbers, and the picture is drawn around the camera** | With 32-bit numbers a ship 1,600 km from the middle of a world moves in steps of 12 cm, and everything shakes |
| **A ship is one solid body.** The load on each joint is calculated, and a joint that carries too much breaks | A hundred separate bodies on springs wobble, and cost time. Two bodies touch only when ships dock or crash |
| **Above the air, orbits are worked out directly**, not step by step | A year passes at once. The test's two answers for a year ahead lie less than 10 m apart |
| **Gravity comes from one world at a time**, at first | It is what makes orbits easy to learn. Every world pulling at once can be an option later |
| **Files are text**, in TOML, and models are glTF | You can read them, change them, and see what changed |
| **No account, no tracking, no network** | It is your game |

## The worlds

The home world is **a quarter of Earth's size**. This is measured, not chosen by taste. The autopilot flew rockets with
one to five tanks under one engine, and Second Try with its two stages, on worlds of four sizes:

| Radius | One stage | Two stages | Time to orbit with two |
| --- | --- | --- | --- |
| 800 km | reaches orbit | reaches orbit | 6 minutes |
| 1,300 km | just reaches orbit | reaches orbit | 7 minutes |
| **1,600 km** | **falls back** | **reaches orbit with fuel to spare** | **8 minutes** |
| 2,000 km | falls back | reaches orbit with little left | 17 minutes |

On a smaller world one stage is enough, and nobody needs to learn why rockets have more.

Each world has a plain name that says what it is:

| | |
| --- | --- |
| **Pond** | Home. Blue, wet, with air you can breathe |
| **Pebble** | Its moon. Grey, small, no air. The first place to land |
| **Rust** | A cold red desert with thin air |
| **Bubble** | A giant made of gas. Nothing to stand on |
| **Kettle** | A moon of Bubble, full of volcanoes |

The crew are **rubber ducks** in space helmets. They float after a splashdown, squeak when they land hard, and never get
hurt.

## What can go wrong

| Risk | What we do |
| --- | --- |
| It turns into a second Starwright | The comparison after milestone 1, with stopping as a real answer |
| A free game by a professional studio looks better | It will. We don't compete on looks. We compete on being open, small, easy to change, and running on a Mac |
| Ground that looks right both from orbit and under your feet is hard | Milestone 1 needs only the pad and the view from above. The first real landing is on a grey moon without air, plants or water |
| Three new people can't fly it | Then the teaching is wrong, and we fix that before we add anything |
| AI writes code that passes its own tests and is still wrong | Each test compares with something from outside: a formula, a slower calculation, Starwright's numbers, or a person playing |
| Somebody else owns the name | We found no game, Rust crate or npm package called Kaputnik. We haven't searched the trademark registers. kaputnik.com and kaputnik.org are taken |

## Who builds it

openclone's way: [Craft Anything](https://github.com/storytold/craft-anything) builds one milestone at a time from
[a written brief](https://github.com/amiriteorg/openclone/blob/main/docs/engines.md), and a person plays the result before
the next one starts. The flight core was written directly with Claude Code.

## Next

1. Build milestone 1, the first launch by hand.
2. Find the three people who have never played a game like this.
