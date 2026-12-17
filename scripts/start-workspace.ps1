$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$project = Split-Path -Parent $PSScriptRoot
$desktop = Join-Path $project 'desktop'
$web = Join-Path $project 'target/web'
$electron = Join-Path $desktop 'node_modules/electron/dist/electron.exe'
if (!(Test-Path -LiteralPath (Join-Path $desktop 'node_modules/node-pty/package.json'))) {
    Push-Location -LiteralPath $desktop
    try { npm ci --no-audit --no-fund }
    finally { Pop-Location }
}
if (!(Test-Path -LiteralPath $electron)) {
    Push-Location -LiteralPath $desktop
    try {
        if (!(Test-Path -LiteralPath 'node_modules/electron/install.js')) {
            npm ci --no-audit --no-fund
        }
        node node_modules/electron/install.js
    }
    finally { Pop-Location }
}
$wasm = Get-Item -LiteralPath (Join-Path $web 'pkg/bevy_horde_bg.wasm') -ErrorAction SilentlyContinue
$inputs = 'src', 'Cargo.toml', 'Cargo.lock', 'web/index.html' | ForEach-Object { Join-Path $project $_ }
if (!$wasm -or (Get-ChildItem -LiteralPath $inputs -File -Recurse |
    Where-Object { $_.LastWriteTimeUtc -gt $wasm.LastWriteTimeUtc } | Select-Object -First 1)) {
    & (Join-Path $PSScriptRoot 'build-web.ps1') -Quick
} else {
    & (Join-Path $PSScriptRoot 'copy-workspace.ps1') -WebOutput $web
}
if (!(Get-NetTCPConnection -LocalPort 8037 -State Listen -ErrorAction SilentlyContinue)) {
    $python = (Get-Command python -CommandType Application).Source
    Start-Process -FilePath $python -ArgumentList '-m','http.server','8037','--bind','127.0.0.1' -WorkingDirectory $web -WindowStyle Hidden
}
for ($attempt = 0; $attempt -lt 10; $attempt++) {
    try {
        $page = Invoke-WebRequest 'http://127.0.0.1:8037/workspace/' -UseBasicParsing -TimeoutSec 2
        if ($page.Content.Contains('<title>Orchard Farm Workspace</title>')) {
            Start-Process -FilePath $electron -ArgumentList '.' -WorkingDirectory $desktop
            return
        }
    } catch {
        if ($attempt -eq 9) { throw }
    }
    Start-Sleep -Milliseconds 250
}
throw 'Port 8037 is serving a different application. Close that server and try again.'
