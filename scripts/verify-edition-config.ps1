$ErrorActionPreference = "Stop"

function Assert-Equal($Actual, $Expected, [string]$Message) {
  if ($Actual -cne $Expected) {
    throw "$Message Expected '$Expected', found '$Actual'."
  }
}

$stable = Get-Content "src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json
$dev = Get-Content "src-tauri/tauri.dev.conf.json" -Raw | ConvertFrom-Json

Assert-Equal $stable.productName "SessionDock" "Stable product name changed."
Assert-Equal $stable.identifier "com.sessiondock.app" "Stable identifier changed."
Assert-Equal $stable.plugins.updater.endpoints[0] "https://github.com/nshitritIntel/SessionDock/releases/latest/download/latest.json" "Stable updater endpoint changed."

Assert-Equal $dev.productName "SessionDock Dev" "Dev product name is not isolated."
Assert-Equal $dev.identifier "com.sessiondock.app.dev" "Dev identifier is not isolated."
Assert-Equal $dev.app.windows[0].title "SessionDock Dev" "Dev window title is not distinguishable."
Assert-Equal $dev.bundle.createUpdaterArtifacts $false "Dev updater artifacts must remain disabled."
Assert-Equal $dev.plugins.updater.pubkey "" "Dev must not inherit the Stable updater public key."

if ($dev.plugins.updater.endpoints -contains $stable.plugins.updater.endpoints[0]) {
  throw "Dev must not reference the Stable updater endpoint."
}

$expectedDevIcons = @($stable.bundle.icon | ForEach-Object { $_ -replace '^icons/', 'icons/dev/' })
if (Compare-Object @($dev.bundle.icon) $expectedDevIcons) {
  throw "Dev must use its edition-specific application icons."
}

foreach ($icon in @($stable.bundle.icon) + @($dev.bundle.icon)) {
  $iconPath = Join-Path "src-tauri" $icon
  if (-not (Test-Path $iconPath -PathType Leaf)) {
    throw "Application icon is missing: $iconPath"
  }
}

$vaultSource = Get-Content "src-tauri/src/credential_vault/platform.rs" -Raw
if ($vaultSource -notmatch 'feature = "dev-edition"' -or $vaultSource -notmatch '"sessiondock-dev"') {
  throw "Dev credential-vault isolation is missing."
}

$librarySource = Get-Content "src-tauri/src/lib.rs" -Raw
if ($librarySource -notmatch 'not\(feature = "dev-edition"\)' -or $librarySource -notmatch 'tauri_plugin_updater') {
  throw "Dev updater exclusion is missing."
}

Write-Host "Stable and Dev identities, storage roots, vault namespaces, and updater channels are isolated; application icons are preserved."