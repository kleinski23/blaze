# Football: how it stands and how to go on

Last updated 2026-12-26. Player-facing controls are in the [README](../README.md); this is for whoever works on it next.

## What it is meant to be

A five-a-side match inside the farm game, reached by talking to Rafi at the court on the shore road. The look, camera, pace and HUD follow **https://bicycle-kicks-e179jl.uat.rive.to/**. Play that before changing anything here. Take its ideas, not its logo or art, and keep our own teams: Blaze (orange, the player) against Town (blue).

The owner has asked for these, so keep them even where the reference differs: 5v5, four difficulty levels, power-ups, dash, taunts, funny celebrations, bicycle kick and knuckleball. An earlier version with a walnut HUD, a high camera and a separate sprint key was turned down as "whack" and unlike the reference.

House rules: Rust only, football effects follow Master volume, nothing Filipino, no helper text a better layout would make needless.

## See it

```powershell
.\scripts\build-web.ps1 -Quick
python -m http.server 8053 --bind 127.0.0.1 --directory target/web
```

Open `http://localhost:8053/?dev&play=football`. `?dev` uses its own save, so the real farm is untouched. Add `&graphics=low` for low graphics.

- Do not send the build script's output to `*> $null` or use `2>$null`: the build then reports failure. `| Out-Null` is fine.
- Shader, CSS and page changes need only be copied into `target/web`; Rust changes need the build. Raise the `?v=` on `football.css` in `web/index.html` whenever the CSS changes.
- Many 404s for `.wesl` files in the console are the shader loader probing for modules, not a fault.
- A browser tab that is hidden slows the game down.

## Where things are

| File | What it holds |
| --- | --- |
| `src/football.rs` | `Kickabout`: runs the steps, kick-off waiting, replay, cards, commands from the page |
| `src/football/play.rs` | The rules, 60 steps a second, seeded. Knows nothing of drawing |
| `src/football/play/mind.rs` | The AI and its levels (`Skill`) |
| `src/football/play/power.rs`, `show.rs` | Power-ups; dash, taunts and celebrations |
| `src/football/ball.rs`, `field.rs` | How the ball flies; the size of the pitch |
| `src/football/replay.rs` | The tape of the last four seconds, and playing it back |
| `src/football/stage.rs` | Camera (`Look`, `Cut`), light, houses and trees |
| `src/football/pitch.rs`, `turf.rs`, `paint.rs` | Grass, lines, goals, and the materials |
| `src/football/squad.rs`, `marks.rs`, `sparks.rs` | Players and their clips; rings and arrows; effects |
| `src/football/sound.rs` | Contact sounds, footsteps, whistle, crowd and replay transport |
| `src/football/hud.rs`, `controls.rs` | Fills the page's HUD; keys for both hands |
| `src/football/court.rs` | The small court in town, and Rafi |
| `assets/shaders/sky.wesl`, `turf.wesl`, `pitch.wesl` | Sky, ground with tree shade, everything else |
| `web/index.html` (`#football-ui`), `assets/farm/ui/football.css` | The HUD itself |
| `scripts/football.py` | Poses for the clips in `assets/farm/people/football.glb` |

Bodies 0 to 3 are Blaze outfield, 4 their keeper, 5 to 8 Town outfield, 9 their keeper. +X runs toward Town's goal and +Y (z in the world) toward the camera. Code for either side runs through `facing`, which turns the pitch round, so write it as if attacking +X.

## How a goal goes

1. `Phase::Goal` begins. The camera cuts to the net (`Cut::Net`), then in front of the scorer (`Cut::Close`). The banner shows from 0.9 to 2.7 seconds.
2. When the celebration ends or is skipped, `Kickabout::show_again` puts the real match aside in `Replay::live` and feeds recorded steps into `before` and `now`.
3. The tape rewinds, then plays at half speed up to the shot and quarter speed after it, seen from `Cut::Behind`.
4. `live` comes back: a kick-off, or the result card if that was the third goal or time is up.

The page asks for a skip with `data-ask="skip"`. The kick-off step must stay off the tape, or the goal on it is lost; `Reel::keep` sees to that.

## Tuning

| To change | Where |
| --- | --- |
| Running speed | `RUN` in `play.rs` (the player), `SPRINT` and `JOG` (everyone else) |
| Match length, goals to win | `MATCH`, `FIRST_TO` in `play.rs` |
| Shot bar | `FILL`, `GOLD`, `GOOD` in `play.rs` |
| Poke, slide, through ball | `POKE*`, `SLIDE*`, `THROUGH` in `play.rs` |
| How hard Town are | `Skill` in `mind.rs`: `pace`, `think`, `steal`, `eager` (how often they step in) |
| Crowding round the ball | `ROOM` in `mind.rs` |
| Camera | `FOV`, `AWAY`, `HIGH`, `END` and `Look::side` in `stage.rs` |
| Replay | `LEAD_UP`, `REWIND`, `PACE` in `replay.rs` |

After touching speeds or the AI, look at the balance over eight simulated matches a level:

```powershell
cargo test --locked --bin bevy-horde the_harder_the_level -- --nocapture
```

Goals over eight matches with the three-goal limit lifted, on 2026-12-26:

| Level | Town, nobody playing | Blaze – Town, a simple bot playing |
| --- | --- | --- |
| Easy | 1 | 30 – 3 |
| Normal | 12 | 23 – 14 |
| Hard | 32 | 12 – 21 |
| Legend | 61 | 10 – 45 |

## Checks

```powershell
cargo test --locked --bin bevy-horde football
cargo test --locked
cargo clippy --locked --all-targets
```

Format only the files you changed: `rustfmt --edition 2024 <file>`. Running `cargo fmt` or `scripts/check.ps1` also reformats unrelated files. Clippy has a few warnings outside football that were there before.

To rebuild the clips after editing `scripts/football.py`, using Blender 5.3:

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --football
```

For passing decisions, `mind.rs` projects each defender along their current velocity for 0.48 seconds, then holds that position for the rest of the pass. A through ball also needs a forward run and a head start over the closest defender. The receiving point is shared with manual through balls in `play.rs`.

The replay is framed by the PV-98 pocket player, with its display centred on the ball. Live match sounds stop during playback.

The raised broadcast camera tracks both touchlines and leads loose balls by up to 2.5 metres. The staggered opening wings keep the default pass in frame. The pitch camera uses neutral colour grading independently of the farm.

In `sparks.rs`, the impact burst faces the camera and the slide arc lies along the grass. `Slide(who)` starts the sweep and `SlideHit` marks a successful tackle. Headers have their own blue impact ring at head height.

## State on 2026-12-26

Checked: every test passes; played in the browser at 1280×760 with goals for both sides, the replay, skipping, a draw, a loss and a rematch; the layout was looked at in 768×1024, 1024×768 and 1920×1080; about 160 frames a second in full graphics on the owner's PC.

Not checked:

- How the levels feel to a person. Only simulated matches have been compared.
- The "BLAZE WIN!" screen in play. It shares its layout with the draw and the loss.
- Low graphics beyond the kick-off, and slow computers.
- Phones. There are no touch controls.

Known rough edges:

- S and W belong to both key layouts. Pressing one before any arrow key picks WASD, until an arrow is pressed.

Ideas not started: leaves hanging into the top of the picture, more celebrations.

Scoring tuning on 2026-12-27 widens gold to 56–89% and good to 32–100%. Player good shots travel faster and retain more of their aimed corner. Easy and Normal defenders press less aggressively. The HUD reads its meter boundaries from the simulation.
