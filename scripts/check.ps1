# Tidies the code, looks for mistakes, then runs the tests. Stops at the first failure.
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
try {
    foreach ($step in 'fmt', 'clippy --locked --all-targets', 'test --locked') {
        Write-Host "`n== cargo $step" -ForegroundColor Cyan
        cargo @($step -split ' ')
        if ($LASTEXITCODE) { Write-Host "Failed: cargo $step" -ForegroundColor Red; exit 1 }
    }
    Write-Host "`nAll checks passed." -ForegroundColor Green
}
finally {
    Pop-Location
}
