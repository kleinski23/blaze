$ErrorActionPreference = 'Stop'

$project = Split-Path -Parent $PSScriptRoot
$web = Join-Path $project 'target/web'
$url = 'http://127.0.0.1:8037/'
try {
    if (!(Test-Path -LiteralPath (Join-Path $web 'pkg/bevy_horde_bg.wasm'))) {
        & (Join-Path $PSScriptRoot 'build-web.ps1')
    }
    if (!(Get-NetTCPConnection -LocalPort 8037 -State Listen -ErrorAction SilentlyContinue)) {
        $python = (Get-Command python -CommandType Application | Select-Object -First 1).Source
        Start-Process -FilePath $python -ArgumentList '-m','http.server','8037','--bind','127.0.0.1' -WorkingDirectory $web -WindowStyle Hidden
    }
    for ($attempt = 0; ; $attempt++) {
        try {
            $page = Invoke-WebRequest $url -UseBasicParsing -TimeoutSec 2
            break
        } catch {
            if ($attempt -eq 9) { throw }
            Start-Sleep -Milliseconds 250
        }
    }
    if (!$page.Content.Contains('<canvas id="yard"')) {
        throw 'Port 8037 is serving a different application. Close that server and try again.'
    }
    # Its own window, not a Chrome one, so the game has its own volume slider and save.
    $desktop = Join-Path $project 'desktop'
    $electron = Join-Path $desktop 'node_modules/electron/dist/electron.exe'
    if (!(Test-Path -LiteralPath $electron)) {
        throw 'The game window is not installed. Open Bevy Workspace once, then try again.'
    }
    Start-Process -FilePath $electron -ArgumentList 'game.cjs' -WorkingDirectory $desktop
} catch {
    $null = (New-Object -ComObject WScript.Shell).Popup("Orchard Farm could not start.`n`n$_", 0, 'Orchard Farm', 16)
    exit 1
}
