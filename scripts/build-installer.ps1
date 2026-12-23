# Packs the browser game, its launcher and an installer into one file:
# target/installer/Blaze Valley Setup.exe
# -Package and -GpuPackage name finished wasm-bindgen folders to pack instead of building the
# release game: the WebGL 2 one, and the WebGPU one that low graphics runs on.
param([string]$Package, [string]$GpuPackage)

$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$out = Join-Path $project 'target/installer'
$stage = Join-Path $out 'stage'
$game = Join-Path $stage 'game'
Push-Location -LiteralPath $project
try {
    if (!$Package) {
        cargo build --locked --release --target wasm32-unknown-unknown
        if ($LASTEXITCODE) { throw 'cargo build failed' }
        $Package = Join-Path $out 'pkg'
        wasm-bindgen --target web --out-name bevy_horde --out-dir $Package --remove-name-section 'target/wasm32-unknown-unknown/release/bevy-horde.wasm'
        if ($LASTEXITCODE) { throw 'wasm-bindgen failed' }
    }
    if (!$GpuPackage) {
        # A folder of its own: these flags would otherwise rebuild every dependency each time.
        $gpu = Join-Path $out 'gpu'
        cargo build --locked --release --target wasm32-unknown-unknown --target-dir $gpu --features webgpu --config "target.wasm32-unknown-unknown.rustflags=['--cfg=web_sys_unstable_apis']"
        if ($LASTEXITCODE) { throw 'cargo build failed for WebGPU' }
        $GpuPackage = Join-Path $out 'pkg-gpu'
        wasm-bindgen --target web --out-name bevy_horde --out-dir $GpuPackage --remove-name-section (Join-Path $gpu 'wasm32-unknown-unknown/release/bevy-horde.wasm')
        if ($LASTEXITCODE) { throw 'wasm-bindgen failed for WebGPU' }
    }
    # Without --locked: the package has no dependencies to pin.
    cargo build --release --manifest-path installer/Cargo.toml --target-dir (Join-Path $out 'build')
    if ($LASTEXITCODE) { throw 'cargo build failed for the installer' }

    # The stage is this script's own, made afresh each time.
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $game | Out-Null
    Copy-Item -LiteralPath 'web/index.html' -Destination $game
    Copy-Item -LiteralPath $Package -Destination (Join-Path $game 'pkg') -Recurse
    Copy-Item -LiteralPath $GpuPackage -Destination (Join-Path $game 'pkg-gpu') -Recurse
    # The street models are parked and the game does not load them.
    robocopy assets (Join-Path $game 'assets') /E /XD (Join-Path $project 'assets\farm\street') /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw 'copying the assets failed' }
    # The game's Town button opens the editor in here, which needs three.js from desktop/node_modules.
    & (Join-Path $PSScriptRoot 'copy-workspace.ps1') -WebOutput $game
    if (!(Test-Path -LiteralPath (Join-Path $game 'workspace/vendor/three'))) {
        Write-Warning 'desktop/node_modules has no three.js, so the Town editor will not open in this package.'
    }
    Copy-Item -LiteralPath (Join-Path $out 'build/release/launcher.exe') -Destination (Join-Path $stage 'Blaze Valley.exe')

    $packed = Join-Path $out 'game.tar.gz'
    & "$env:SystemRoot\System32\tar.exe" -czf $packed -C $stage 'Blaze Valley.exe' game
    if ($LASTEXITCODE) { throw 'packing failed' }

    $setup = Join-Path $out 'Blaze Valley Setup.exe'
    $file = [IO.File]::Create($setup)
    try {
        foreach ($part in (Join-Path $out 'build/release/setup.exe'), $packed) {
            $source = [IO.File]::OpenRead($part)
            try { $source.CopyTo($file) } finally { $source.Dispose() }
        }
        $length = [BitConverter]::GetBytes([uint64](Get-Item -LiteralPath $packed).Length)
        $file.Write($length, 0, 8)
        $file.Write([Text.Encoding]::ASCII.GetBytes('BLAZEPAK'), 0, 8)
    } finally { $file.Dispose() }
    Remove-Item -LiteralPath $packed
    '{0} ({1:N0} MB)' -f $setup, ((Get-Item -LiteralPath $setup).Length / 1MB)
}
finally {
    Pop-Location
}
