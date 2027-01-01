# Football: how it stands and how to go on

Last updated 2027-01-01. Player-facing controls are in the [README](../README.md); this is for whoever works on it next.

## What it is meant to be

A five-a-side match inside the farm game, reached by talking to Rafi at the court on the shore road. The look, camera and pace follow **https://bicycle-kicks-e179jl.uat.rive.to/**. Play that before changing anything here. Take its ideas, not its logo or art, and keep our own teams: Blaze (orange, the player) against Town (blue).

The owner has asked for these, so keep them even where the reference differs: 5v5, four difficulty levels, power-ups, dash, taunts, funny celebrations, bicycle kick and knuckleball. An earlier version with a walnut HUD, a high camera and a separate sprint key was turned down as "whack" and unlike the reference.

The HUD is the owner's own choice of 2026-12-28, a slim television look: a thin score bar, names over heads, the shot bar at the player's feet and a faint green line to where the shot is aimed. It replaced the torn paper and comic lettering, and a ring round the feet as the shot bar was turned down. The goal caption and the cards show the players themselves (`scripts/render-football-portraits.py`) on the crowd's checks, with who scored and when. By touch, the stick is a ball in a chalked circle and the buttons are the stitched panels of another: the shot fills up round its button, and Dash fills as the breath comes back. The keys are shown through the first match, and later only while paused.

Tricks are one button, and the way the player pushes picks which (`Play::trick` in `play.rs`): on is scissors, aside a body feint, back a cut, and standing still or a second press a spin. The nearest defender may fall for it, less often the harder the level (`Level::falls_for`), and goes the wrong way for a moment. The page names the trick that would come. While a shot fills up, the lob button makes it a curved one, which bows out round whoever is in the way (`SWERVE`), and the target line bends with it. A lob toward somebody near the goal is put where they can head it: shoot while it is in the air. By touch the thumb slides from Shoot to Curve or Knuckle, and the controls turn see-through while they are used.

Pass, through ball and lob go when the button is let go (`Play::wind_up`). A tap is a plain one; held, it goes harder and to somebody further off. When the player's keeper has the ball they wait up to four seconds (`ASKED`) to be told: pass from the ground, throw, or a long kick. Left alone, a keeper of either side picks one.

House rules: Rust only, football effects follow Master volume, nothing Filipino, no helper text a better layout would make needless.

## The clubs

Five clubs have a clubhouse in the valley, and four of them players to win over.

1. Talk to a club's player and press F, or to Rafi, to play that club in its own strip. The match card lists all four clubs. Summit only play once the other three are beaten.
2. A first win opens that club: its players offer to join, and F beside them takes them in. Nico joins whoever asks, Tove after any first win.
3. Whoever joins puts on orange at once, and stands by the Blaze clubhouse the next time the farmer is well away. A town without that clubhouse leaves them where they were.
4. They start in place of Kaia, Juna, Otis or Theo. With anybody on the bench the match card shows the line-up, and a click on a place brings on the next. Only keepers play in goal.
5. Beating Summit makes Blaze champions.

Each player who can be recruited has one gift: `pace`, `shot`, `tackle` or `gloves` (`Gift` in `play.rs`). Some of Summit's others have one too. A club that has lost players fields the next in its `squad`. The rules are in `src/football/league.rs`, and the farm saves them as `league`.

Table on the match card shows the league (`League::table`): everybody plays everybody once, three points a win, and only Blaze's best result against each club counts. The other clubs' results are fixed (`ELSEWHERE`) and come in as Blaze meet more of them. Level on points, the holders of the cup stay ahead. Once Blaze beat Summit the cup leaves their roof and stands by the Blaze clubhouse door (`src/farm/cup.rs`, `club-cup` in `scripts/model-clubhouses.py`).

The visitors in the crowd have flags and scarves in the colour of their club. In the pictures those scarves are a pure green, which `crowd.wesl` dyes.

| Club | Strip | Players | Clubhouse (`assets/farm/town/`) |
| --- | --- | --- | --- |
| Blaze, ours | orange, teal chevron | the farmer, Kaia 7, Juna 5, Otis 4, Theo 1 | `club-blaze`: a patched shed under a fire lookout, by the court |
| Harbour Rovers | green and cream hoops | Finn 8 (captain), Marina 9, Boone 1 | `club-harbour`: an upturned hull for a roof, by the piers |
| Foundry Athletic | black and amber halves | Rocco 5 (captain), Petra 6 | `club-foundry`: a brick works with a chimney, west end of the south street |
| Town | blue and cream stripes | Elise 10, Jonah 7 | `club-town`: a social club with a scoreboard, south street |
| Summit United, champions | burgundy, gold sash | Magnus 10 (captain), Ingrid 4, Cassius 1 | `club-summit`: white towers and a golden cup, by the mayor's |
| No club | grey | Nico 11, Tove 3 (a retired champion) | |

Strips and players are in `assets/farm/people/cast.json`: see [characters.md](characters.md#football-clubs). ![The clubhouses](../design/clubhouses.png) They are built by `scripts/model-clubhouses.py`.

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

The approved patch crests are shared by the desktop and browser: `crest-blaze`, `crest-town`, `crest-harbour` (Rovers), `crest-foundry` and `crest-summit`. Club IDs and saved league records are unchanged. `sponsor-boards.png` repeats four fictional sponsors at their original 3:1 proportions; `SIGNS` in `pitch.rs` matches the strip's 12:1 ratio. The generated HUD frames use nine-slicing rather than stretching their ends.

`assets/farm/football/art.json` lists the action/management icons, HUD cuts and five neutral embroidered badge sheets (6×6, 209 px cells). The latter are a prepared asset library, not an enabled player badge editor. Additional scarf/pennant and management icons are imported for future club screens; existing crowd sprites still carry their own recolorable scarves. Reimport the approved sources with `python scripts/import-football-art.py H:/Football-Club-Art/Blaze-Town-01 H:/Football-Club-Art/Badge-Creator-01` (Pillow required). Keep the source packs outside the shipped asset directory.

`node scripts/test-football-art.cjs` checks image decoding, badge proportions, touch targets and compact layouts at three viewport sizes, with Playwright and the same browser overrides as `test-market-hud.cjs`. It stubs only the simulation; also check the rebuilt game at the address above.

| File | What it holds |
| --- | --- |
| `src/football.rs` | `Kickabout`: runs the steps, kick-off waiting, replay, cards, commands from the page |
| `src/football/play.rs` | The rules, 60 steps a second, seeded. Knows nothing of drawing |
| `src/football/play/mind.rs` | The AI and its levels (`Skill`) |
| `src/football/play/power.rs`, `show.rs` | Power-ups; dash, taunts and celebrations |
| `src/football/ball.rs`, `field.rs` | How the ball flies; the size of the pitch |
| `src/football/replay.rs` | The tape of the last four seconds, and playing it back |
| `src/football/stage.rs` | Camera (`Look`, `Cut`), light, and the drums the backdrop hangs on |
| `src/football/pitch.rs`, `turf.rs`, `paint.rs` | Grass, lines, goals, the cage, and the materials |
| `assets/farm/ui/football-replay.js` | The camcorder or the television a replay comes in through |
| `assets/farm/ui/football-touch.js` | The stick and buttons for touch screens, which `controls.rs` reads |
| `src/football/crowd.rs` | Who watches, and the stand and benches |
| `src/football/squad.rs`, `marks.rs`, `sparks.rs` | Players and their clips; rings and arrows; effects |
| `src/football/sound.rs` | Contact sounds, footsteps, whistle, crowd and replay transport |
| `src/football/league.rs` | Who has been beaten, who has joined, the line-up, and both sides of a match |
| `src/football/hud.rs`, `controls.rs` | Fills the page's HUD; keys for both hands |
| `src/football/court.rs` | The small court in town, and Rafi |
| `assets/shaders/backdrop.wesl`, `crowd.wesl`, `turf.wesl`, `pitch.wesl` | Backdrop, crowd, ground with tree shade, everything else |
| `web/index.html` (`#football-ui`), `assets/farm/ui/football.css` | The HUD itself |
| `scripts/football.py` | Poses for the clips in `assets/farm/people/football.glb` |

Bodies 0 to 3 are Blaze outfield, 4 their keeper, 5 to 8 Town outfield, 9 their keeper. +X runs toward Town's goal and +Y (z in the world) toward the camera. Code for either side runs through `facing`, which turns the pitch round, so write it as if attacking +X.

## How a goal goes

1. `Phase::Goal` begins. The camera cuts to the net (`Cut::Net`), then in front of the scorer (`Cut::Close`). The banner shows from 0.9 to 2.7 seconds.
2. When the celebration ends or is skipped, `Kickabout::show_again` puts the real match aside in `Replay::live` and feeds recorded steps into `before` and `now`.
3. The tape rewinds, then plays at half speed up to the shot and quarter speed after it, seen from `Cut::Behind`.
4. `live` comes back: a kick-off, or the result card if that was the third goal or time is up.

The page asks for a skip with `data-ask="skip"`. The kick-off step must stay off the tape, or the goal on it is lost; `Reel::keep` sees to that.

## Match effects

Shot charge fills 40% faster (0.464 seconds rather than 0.65); the timing zones stay proportional. Clean knuckleballs use stronger lateral air force and paired slipstreams. Passes, throws and lobs have contact wakes and short flight trails; slides throw turf and leave ground streaks. Frost marks the affected side, quick boots trail gold, fire stays on the ball, and giant keepers carry a shield-like air ring. All effects share the existing capped particle mesh and expire normally.

## Receiving and passing

Steer as a ground pass arrives to take the first touch in that direction; queued first-time shots keep their shooting pose. Support runners step out of moving defenders' shadows and avoid teammates' lanes while retaining a player behind the ball. For outfield players, holding Pass, Through or Lob shows the projected destination and a ground guide; the receiver stays marked during the kicking animation. The lob preview shares its target calculation with the kick.

## Tackling

Slides can clear a low loose ball as well as dispossess a carrier. Ball-first contact leaves the carrier standing; body-first contact calls a foul and gives the carrier 0.9 seconds of advantage without cancelling a prepared pass or shot. Misses throw a final turf puff, clean contact has the ball impact, and fouls have a red ground warning and the existing whistle. Slides last 1.10 seconds with contact only from 0.04 to 0.46 seconds; fouls add another 0.25 seconds before the tackler can tackle again. If possession is lost during advantage, play returns to a free kick with three metres of space. Moving or passing takes it immediately. A taunter caught on the ball still tumbles.

## Upgrade progress

All twelve upgrade areas are implemented. Existing goal replays remain in place.

| # | Area | Implemented |
| --- | --- | --- |
| 1 | Ball control | Directional first touches |
| 2 | Teammate movement | Support spacing, passing lanes, call-for-a-run |
| 3 | Passing targets | Receiver and projected destinations |
| 4 | Tackling | Clearances, ball-first contact, misses, advantage and free kicks |
| 5 | Goalkeepers | Anticipation, safer parries, distribution into open lanes |
| 6 | Tactical power-ups | Two-second spawn warnings; quick boots soften frost |
| 7 | Opponent tactics | Town balanced, Harbour Rovers press, Foundry counter, Summit possession |
| 8 | Match presentation | Skippable introduction, actual match statistics and existing replays |
| 9 | Season mode | The league of [the clubs](#the-clubs), with the last meeting against each |
| 10 | Practice challenges | Timed shooting, passing and tackling drills with personal bests |
| 11 | Controls and accessibility | Remapping, gamepad, aim assist, reduced motion and effects |
| 12 | Local two-player | Shared-camera co-op, independent players, keyboard or gamepads |

`matchday.rs` owns modes, tactics and practice records; `league.rs` owns the league, which the farm saves. Season and Two players both count in it. `setup.rs` owns menu transitions and saving. Football progress and options use separate keys, with `-dev` keys for `?dev` and native `--dev`. Farm save formats are unchanged. Invalid/future records are preserved and not written over. Records from before the two leagues were joined still load; their separate season is dropped. Concurrent profile changes are detected before saving.

Practice lasts 60 seconds, ending at five successes or ten attempts. Shooting marks alternating corners; passing uses the marked teammate; tackling uses a stationary carrier. Practice never grants farm trust. Each completed mode remembers whether its first-match controls have been shown.

Free kicks is a separate 90-second challenge: five marked-corner goals from at most ten kicks, cycling five left, right and central positions (roughly 12–18 metres). Two to four defenders form a solid wall 4.8 metres from the ball, scaled for this small pitch. Selected walls jump for half a second after contact. Swept ball/body collision prevents fast shots tunnelling through; blocked kicks count as misses. The keeper uses the selected difficulty. The taker cannot dribble or pass. The camera frames taker, wall and goal before aiming.

The browser challenge has Normal, Curve and Low power selectors and pre-aim before charging. Its SVG overlay projects a representative flight from the actual ball solver, including curve, a ground trace, the valid scoring strip, an aim reticle and a swept-wall warning. The guide assumes gold timing while planning; once released it uses the queued release quality. It excludes keeper saves and does not promise an exact result. A timed knuckleball shows a flight corridor. The expensive flight calculation is cached until the ball, aim, technique, release quality or wall geometry changes.

In Free kicks, release Shoot to begin a 0.62-second wind-up, then press Shoot once more during the final 0.14 seconds. Good/gold initial releases can become knuckleballs; early, late or weak second presses keep the selected shot, and only one timing attempt is allowed per kick. Animation time maps the foot contact to the timing window. Knuckleballs have stronger lateral flutter and a slightly longer keeper read delay. The old Trick modifier remains unchanged in ordinary matches. Web UI is the current review target; the Vulkan build is deferred.

Hold Shoot with Lob for a curve or Through for a low power shot. Low shots use `Style::Drive`, stay near the turf and can pass below a jumping wall. They also work in ordinary matches. `play/free_kick.rs` owns positions, wall geometry, jumps and collision; `modes.rs` owns attempts and results. `Profile.free_kick_best` is additive with a zero default so existing three-drill records retain their format.

Local co-op controls two Blaze players. Player 1 uses WASD and J/U/K/L/I/Space/T/Q; Player 2 uses arrows and Num0–7 (pass, shoot, through/slide, lob/switch, trick, dash, call run, taunt). Connected controllers use left stick or D-pad, A pass, B shoot, X through/slide, Y lob/switch, LB trick, RB dash, L3 call run, R3 taunt and Start pause. Custom Player 1 bindings cannot reserve the arrow keys in co-op. Options and bindings are shared by web and native UI; system reduced motion is always respected.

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

There are two ways into a replay, picked under Goal replay in the settings: the camcorder, the television, or each in turn.

The camcorder lies on a bench with its screen folded out square to its side, the match on that screen, and the view turns slowly to face it and moves in until it is the whole window. The tape runs back meanwhile, and then the goal plays in slow motion. The owner asked for exactly this on 2026-12-28, after turning down a pocket player, slim bars, a bare viewfinder and a camcorder seen flat on. `scripts/render-football-camcorder.py` renders the turn into `turn-wide.bin` and `turn-tall.bin` (60 pictures each, and where the corners of the screen are in them), and `football-replay.js` bends the game's canvas onto the screen in each picture. `REWIND` in `replay.rs` and `TURN` there are the same length. Without the pictures, or with reduced motion, it starts full screen. The goal is one take from the touchline that zooms in slowly (`Cut::Filmed` in `stage.rs`). Live match sounds stop during playback.

The television is an old mustard-coloured one on the referee's table, with a cup, a ball, cards, a whistle and so on. The view goes back from the match on its screen until the table shows, then comes in to the front of the set and stays there while the goal plays, dials and all. `scripts/render-football-tv.py` renders it into `tv-wide.bin` and `tv-tall.bin`; the tall one has its dials under the screen. It is never blue: the owner's reference was, and they asked for another colour.

On the desktop, `screen.rs` and `assets/shaders/replay.wesl` bend the match onto the screen in the same pictures, and Goal replay is in the same settings, which also open from the match card.

The raised broadcast camera tracks both touchlines and leads loose balls by up to 2.5 metres. The staggered opening wings keep the default pass in frame. The pitch camera uses neutral colour grading independently of the farm.

In `sparks.rs`, the impact burst faces the camera and the slide arc lies along the grass. `Slide(who)` starts the sweep and `SlideHit` marks a successful tackle. Headers have their own blue impact ring at head height.

## The backdrop

The match is the subject, so hardly anything behind the pitch is a model. Focus falls off step by step, never all at once:

1. The cage, sharp: painted boards (`pitch::cage`) with wire over them. The camera's side has boards only, and the close views leave out whatever side is in the way.
2. The crowd, sharp (`crowd.rs`): pictures of the villagers that turn to the camera, all in one mesh. Two in three are for Blaze, the rest for the visitors. `Feeling` in `crowd.rs` turns what happens into moods: a side jumps up for its goals, puts its hands to its cheeks for its misses, and claps saves, slides and tricks. At the end the winners cheer and the rest clap. Some wear scarves, which are in the pictures, and seven wave a flag, which `crowd.wesl` draws.
3. The green, nearly sharp, then the village, softer, then the hills and sky, softest. Each is a picture on a drum of its own, so that they slide past one another as the camera moves.

There is no out: this is futsal in a cage (the owner's rule, 2026-12-28). The boards and the wire send the ball back on all sides at any height, over the crossbar too, and play goes on. The camera's side has wire for the ball though none is drawn.

| To change | Edit, then run |
| --- | --- |
| What stands where behind the pitch, and the blur (`LENS`) | `scripts/render-football-backdrop.py` |
| How the crowd looks, sits and poses (four minutes) | `scripts/render-football-crowd.py` |
| The signs on the boards | `python scripts/draw-football-boards.py` |

The signs hold the place of real ads, which the owner plans to put on the boards later. They are one picture, `assets/farm/football/boards.png`, 2048 by 76 pixels with six signs side by side, each about 2.3 by 0.5 metres on the pitch. Keep them easy to swap: put no meaning for the match in them.

The first two run in Blender. The sizes in `stage.rs` and `crowd.rs` must match theirs. It is always summer in the pictures.

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" -b --factory-startup --python-exit-code 1 -P scripts/render-football-backdrop.py
```

## State on 2026-12-26

Checked: every test passes; played in the browser at 1280×760 with goals for both sides, the replay, skipping, a draw, a loss and a rematch; the layout was looked at in 768×1024, 1024×768 and 1920×1080; about 160 frames a second in full graphics on the owner's PC.

Not checked:

- How the levels feel to a person. Only simulated matches have been compared.
- The "BLAZE WIN!" screen in play. It shares its layout with the draw and the loss.
- Low graphics beyond the kick-off, and slow computers.
- A real phone. Touch has only been tried with a browser's pretend touches.

Known rough edges:

- S and W belong to both key layouts. Pressing one before any arrow key picks WASD, until an arrow is pressed.

Ideas not started: leaves hanging into the top of the picture, more celebrations.

Scoring tuning on 2026-12-27 widens gold to 56–89% and good to 32–100%. Player good shots travel faster and retain more of their aimed corner. Easy and Normal defenders press less aggressively. The HUD reads its meter boundaries from the simulation.
