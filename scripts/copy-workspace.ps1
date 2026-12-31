param([Parameter(Mandatory)][string]$WebOutput)

$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
node (Join-Path $project 'scripts/asset-inventory.mjs')
if ($LASTEXITCODE) { throw 'Asset inventory failed' }
node (Join-Path $project 'scripts/world.mjs') export-town-assets
if ($LASTEXITCODE) { throw 'Town asset catalogue failed' }
Copy-Item -LiteralPath (Join-Path $project 'web/workspace') -Destination $WebOutput -Recurse -Force
$plants = Join-Path $WebOutput 'assets/farm/plants'
New-Item -Type Directory -Force -Path $plants | Out-Null
Copy-Item -LiteralPath (Join-Path $project 'assets/farm/icons') -Destination (Split-Path -Parent $plants) -Recurse -Force
foreach ($model in 'lantern-outrigger', 'luzon-terrace', 'cape-beacon', 'sailboat') {
    Copy-Item -LiteralPath (Join-Path $project "assets/farm/$model.glb") -Destination (Split-Path -Parent $plants) -Force
}
Copy-Item -LiteralPath (Join-Path $project 'assets/farm/upgrades') -Destination (Split-Path -Parent $plants) -Recurse -Force
Copy-Item -Path (Join-Path $project 'assets/farm/supplier-*.glb') -Destination (Split-Path -Parent $plants) -Force
Copy-Item -LiteralPath (Join-Path $project 'assets/farm/supplier.glb') -Destination (Split-Path -Parent $plants) -Force
Copy-Item -Path (Join-Path $project 'assets/farm/plants/*.glb') -Destination $plants -Force
$strains = Join-Path (Split-Path -Parent $plants) 'strains'
$crops = Join-Path (Split-Path -Parent $plants) 'crops'
New-Item -Type Directory -Force -Path $crops | Out-Null
Copy-Item -Path (Join-Path $project 'assets/farm/crops/filipino-*.glb'), (Join-Path $project 'assets/farm/crops/hang-krarok-*.glb') -Destination $crops -Force
New-Item -Type Directory -Force -Path $strains | Out-Null
Copy-Item -Path (Join-Path $project 'assets/farm/strains/*.glb') -Destination $strains -Force
# Module Lab and Town Editor palettes draw on these kits.
foreach ($kit in 'flora', 'world', 'reef', 'catch', 'yard', 'sdf', 'town') {
    Copy-Item -LiteralPath (Join-Path $project "assets/farm/$kit") -Destination (Split-Path -Parent $plants) -Recurse -Force
}
# The Town Editor's layout and the loose models its palette lists.
Copy-Item -LiteralPath (Join-Path $project 'assets/farm/town.json') -Destination (Split-Path -Parent $plants) -Force
Get-ChildItem -Path (Join-Path $project 'assets/farm/*.glb') -Exclude 'farmer-*', 'supplier*' | Copy-Item -Destination (Split-Path -Parent $plants) -Force
$packages = Join-Path $project 'desktop/node_modules'
if (!(Test-Path -LiteralPath (Join-Path $packages 'three/build/three.module.js'))) { return }

$vendor = Join-Path $WebOutput 'workspace/vendor'
$files = @{
    '@xterm/xterm/lib/xterm.mjs' = 'xterm.mjs'
    '@xterm/xterm/css/xterm.css' = 'xterm.css'
    '@xterm/addon-fit/lib/addon-fit.mjs' = 'addon-fit.mjs'
    '@xterm/xterm/LICENSE' = 'xterm-LICENSE.txt'
    '@xterm/addon-fit/LICENSE' = 'addon-fit-LICENSE.txt'
    'three/LICENSE' = 'three/LICENSE'
    'three/build/three.module.js' = 'three/three.module.js'
    'three/build/three.core.js' = 'three/three.core.js'
    'three/examples/jsm/loaders/GLTFLoader.js' = 'three/addons/loaders/GLTFLoader.js'
    'three/examples/jsm/controls/OrbitControls.js' = 'three/addons/controls/OrbitControls.js'
    'three/examples/jsm/utils/BufferGeometryUtils.js' = 'three/addons/utils/BufferGeometryUtils.js'
    'three/examples/jsm/utils/SkeletonUtils.js' = 'three/addons/utils/SkeletonUtils.js'
}
foreach ($file in $files.GetEnumerator()) {
    $output = Join-Path $vendor $file.Value
    New-Item -Type Directory -Force -Path (Split-Path -Parent $output) | Out-Null
    Copy-Item -LiteralPath (Join-Path $packages $file.Key) -Destination $output -Force
}
Copy-Item -Path (Join-Path $project 'assets/farm/*-tree.glb') -Destination (Split-Path -Parent $plants) -Force
