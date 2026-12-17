# -Quick is the everyday build. Leave it off for the one to share.
param([switch]$Profile, [switch]$Quick)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$project = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $project
try {
    $mode = if ($Quick) { 'web-quick' } else { 'release' }
    cargo build --locked --profile $mode --target wasm32-unknown-unknown
    $webOutput = Join-Path $project 'target/web'
    $wasm = Join-Path $project "target/wasm32-unknown-unknown/$mode/bevy-horde.wasm"
    $bindgenOptions = @('--target', 'web', '--out-name', 'bevy_horde', '--out-dir', (Join-Path $webOutput 'pkg'))
    if (-not $Profile) {
        $bindgenOptions += '--remove-name-section'
    }
    wasm-bindgen @bindgenOptions $wasm
    Copy-Item -LiteralPath 'web/index.html' -Destination $webOutput
    & (Join-Path $PSScriptRoot 'copy-workspace.ps1') -WebOutput $webOutput
    Copy-Item -LiteralPath 'assets' -Destination $webOutput -Recurse -Force
}
finally {
    Pop-Location
}
