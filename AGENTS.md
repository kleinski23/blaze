# Blaze Valley

A cozy farming game in Rust with Bevy 0.20.1, for the browser (WebGL 2) and the desktop. "Blaze Valley" is a working title. Old names, such as `bevy-horde` and "Orchard Farm", are still in the code.

## Read first

- [README.md](README.md): running, controls and building.
- [doc/football.md](doc/football.md): the football match, with where it stands and what is next.
- [doc/art-style.md](doc/art-style.md): how things should look.
- [doc/workspace-guidelines.md](doc/workspace-guidelines.md): saving map prototypes and the modular hedge asset contract.
- [doc/task.md](doc/task.md): the wider plan.
- [doc/handover-codex.md](doc/handover-codex.md) is an old handover from 2026-12-12, kept for history.

## Rules

- Keep existing saves loading. Never touch the player's save at `http://127.0.0.1:8037/`; test with `?dev`, which has its own.
- Do not commit, push or deploy unless asked. Never push `backup/main-before-sync-2026-12-26`.
- Other worktrees under `.claude/worktrees` hold unfinished work. Leave them alone, and never use a bare `git stash`.
- Never format the whole repository. Use `rustfmt --edition 2024` on the files you changed.
- The game is set in 1998. Sound effects are limited to football. Nothing Filipino in names, story or art.
- List new hand-drawn SVGs in [doc/art-to-replace.md](doc/art-to-replace.md).
- For HUD and UI design, start with illustrated objects, distinctive silhouettes and compositions rooted in the game. Avoid generic boxes, rounded panels and palette-only variants. Judge each direction at gameplay scale.
- Paper is the HUD style in every build: `assets/farm/ui/paper.css` in the browser, `src/farm/hud.rs` on the desktop. Dark wood is legacy. Change both together.
- Keep HUDs compact and consistent with inventory, menus, fishing and football. Never stretch artwork. Preserve intrinsic proportions, reflow controls and tile textures as the viewport changes.
- When a HUD reference is supplied, use it directly for image generation. Preserve its objects, materials, proportions and layout. Never substitute generic icons, redraws or placeholders for requested artwork. Compare the generated assets against the reference at gameplay size and disclose any differences.

## Before saying it is done

Run `cargo test --locked` and `cargo clippy --locked --all-targets`, build with `scripts/build-web.ps1 -Quick`, and look at the change in the running game.
