# Blaze Valley

A cozy farming game in Rust with Bevy 0.20.1, for the browser (WebGL 2) and the desktop. "Blaze Valley" is a working title. Old names, such as `bevy-horde` and "Orchard Farm", are still in the code.

## Read first

- [README.md](README.md): running, controls and building.
- [doc/football.md](doc/football.md): the football match, with where it stands and what is next.
- [doc/art-style.md](doc/art-style.md): how things should look.
- [doc/task.md](doc/task.md): the wider plan.
- [doc/handover-codex.md](doc/handover-codex.md) is an old handover from 2026-12-12, kept for history.

## Rules

- Keep existing saves loading. Never touch the player's save at `http://127.0.0.1:8037/`; test with `?dev`, which has its own.
- Do not commit, push or deploy unless asked. Never push `backup/main-before-sync-2026-12-26`.
- Other worktrees under `.claude/worktrees` hold unfinished work. Leave them alone, and never use a bare `git stash`.
- Never format the whole repository. Use `rustfmt --edition 2024` on the files you changed.
- The game is set in 1998. Sound effects are limited to football. Nothing Filipino in names, story or art.
- List new hand-drawn SVGs in [doc/art-to-replace.md](doc/art-to-replace.md).

## Before saying it is done

Run `cargo test --locked` and `cargo clippy --locked --all-targets`, build with `scripts/build-web.ps1 -Quick`, and look at the change in the running game.
