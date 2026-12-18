# Working on a Mac

Checked against the Windows setup only. Fix anything here that turns out different on your Mac, in the same change.

## Install once

```bash
xcode-select --install
brew install git gh python node
brew install --cask powershell google-chrome
curl https://sh.rustup.rs -sSf | sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
pip3 install playwright
gh auth login
```

- `wasm-bindgen-cli` must match `Cargo.lock` (0.2.130 today). A mismatch fails at the bindgen step.
- Blender 5.3 is only needed to regenerate models (`scripts/model-*.py`).
- Node is only for the desktop workspace under `desktop/`.

## Get the code

```bash
git clone https://github.com/kleinski23/blaze.git
cd blaze
```

`main` holds everything merged. Unfinished work sits on `claude/...` branches; the two saved as work in progress (snow footprints, greenhouse) were not built or tested when saved.

## Build and run

```bash
pwsh -File scripts/build-web.ps1 -Quick
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/web
```

Open http://127.0.0.1:8000/?dev in Chrome. `-Quick` is the everyday build; leave it off for a build to share. The first build compiles Bevy and takes several minutes.

WebGPU build, written to `target/web/pkg-gpu` beside the WebGL 2 one. The page loads WebGL 2 by default; add `?renderer=webgpu` to try WebGPU, and it falls back to WebGL 2 where the browser has no WebGPU adapter:

```bash
pwsh -File scripts/build-web.ps1 -Quick -WebGpu
```

Open http://127.0.0.1:8000/?dev&renderer=webgpu. Chrome on macOS has WebGPU. Safari and Firefox may not.

Native build: `cargo run --locked -- --dev`.

Checks before any commit: `pwsh -File scripts/check.ps1`.

## Benchmark

```bash
python3 scripts/bench-farm.py --headless --runs 3
python3 scripts/bench-farm.py --headless --runs 3 --webgpu
```

Frame times depend on the machine. Compare builds on the same Mac, and do not compare against the Windows numbers in [farm performance](farm-performance.md).

## Windows only

`Orchard Farm Workspace.cmd` and the desktop workspace launcher. Everything else is meant to run on both.

## Working with Claude and Codex

- One branch per task, merged through GitHub. Do not let both tools edit the same files at once.
- Keep decisions in `doc/`, not in a chat: the plan, the [performance tracker](farm-performance-tasks.md) and handover notes carry the context across machines.
- The repo is public. Keep keys, tokens, saves and personal notes out of it.
