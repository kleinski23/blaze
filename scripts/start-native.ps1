param(
    [ValidateSet('vulkan', 'dx12')]
    [string]$Backend = 'vulkan',
    [switch]$Dev
)

$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $project 'target/release/bevy-horde.exe'
$log = Join-Path $project "target/native-$Backend.log"
try {
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {
        throw 'The native game is missing. Run cargo build --locked --release in the project folder.'
    }
    $env:BEVY_ASSET_ROOT = $project
    $env:WGPU_BACKEND = $Backend
    $options = @{
        FilePath = $exe
        WorkingDirectory = $project
        WindowStyle = 'Hidden'
        RedirectStandardError = $log
        PassThru = $true
    }
    if ($Dev) { $options.ArgumentList = '--dev' }
    $game = Start-Process @options
    # Windows PowerShell needs a live process handle to retain the exit code.
    $null = $game.Handle
    $game.WaitForExit()
    if ($game.ExitCode -ne 0) {
        throw "Blaze Valley stopped on $Backend. Try the other native shortcut. Details are in $log."
    }
} catch {
    if ($Dev) { throw }
    Add-Type -AssemblyName PresentationFramework
    [void][System.Windows.MessageBox]::Show($_.Exception.Message, 'Blaze Valley')
    exit 1
}
