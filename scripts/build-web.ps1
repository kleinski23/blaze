# -Quick is the everyday build. Leave it off for the one to share, which also gets small copies to download.
# -WebGpu builds the WebGPU version into target/web/pkg-gpu beside the WebGL 2 one in pkg. The page picks it with ?renderer=webgpu.
param([switch]$Profile, [switch]$Quick, [switch]$WebGpu)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$project = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $project
try {
    $mode = if ($Quick) { 'web-quick' } else { 'release' }
    $build = @('build', '--locked', '--profile', $mode, '--target', 'wasm32-unknown-unknown')
    if ($WebGpu) {
        # The browser's WebGPU bindings are unstable in web-sys. This adds to the flags in .cargo/config.toml.
        $build += @('--features', 'webgpu', '--config', "target.wasm32-unknown-unknown.rustflags=['--cfg=web_sys_unstable_apis']")
    }
    cargo @build
    if ($LASTEXITCODE) { throw "cargo build failed" }
    $webOutput = Join-Path $project 'target/web'
    $package = if ($WebGpu) { 'pkg-gpu' } else { 'pkg' }
    $wasm = Join-Path $project "target/wasm32-unknown-unknown/$mode/bevy-horde.wasm"
    $bindgenOptions = @('--target', 'web', '--out-name', 'bevy_horde', '--out-dir', (Join-Path $webOutput $package))
    if (-not $Profile) {
        $bindgenOptions += '--remove-name-section'
    }
    wasm-bindgen @bindgenOptions $wasm
    if ($LASTEXITCODE) { throw "wasm-bindgen failed" }
    Copy-Item -LiteralPath 'web/index.html' -Destination $webOutput
    & (Join-Path $PSScriptRoot 'copy-workspace.ps1') -WebOutput $webOutput
    Copy-Item -LiteralPath 'assets' -Destination $webOutput -Recurse -Force
    if (-not $Quick) {
        node (Join-Path $PSScriptRoot 'pack-web.mjs') $webOutput
        if ($LASTEXITCODE) { throw "pack-web failed" }
    }
}
finally {
    Pop-Location
}
