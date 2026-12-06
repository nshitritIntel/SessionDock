$ErrorActionPreference = "Stop"

$workflowDirectory = Join-Path $PSScriptRoot "..\.github\workflows"
$workflows = Get-ChildItem $workflowDirectory -Filter "*.yml" -File
$packageJson = Get-Content (Join-Path $PSScriptRoot "..\package.json") -Raw | ConvertFrom-Json
$packageLockPath = Join-Path $PSScriptRoot "..\package-lock.json"
Add-Type -AssemblyName System.Web.Extensions
$jsonSerializer = New-Object System.Web.Script.Serialization.JavaScriptSerializer
$jsonSerializer.MaxJsonLength = [int]::MaxValue
$packageLock = $jsonSerializer.DeserializeObject((Get-Content $packageLockPath -Raw))
$lockedCliVersion = $packageLock['packages']['node_modules/@tauri-apps/cli']['version']

if ($packageJson.devDependencies.'@tauri-apps/cli' -cne '2.13.0' -or
  $lockedCliVersion -cne '2.13.0') {
  throw "The Tauri CLI must remain pinned to the version-bound updater signer."
}

if ($workflows.Count -eq 0) {
  throw "No GitHub Actions workflows were found."
}

foreach ($workflow in $workflows) {
  $content = Get-Content $workflow.FullName -Raw
  $references = [regex]::Matches($content, '(?m)^\s*(?:-\s*)?uses:\s*[^@\s]+@([^\s#]+)')
  foreach ($reference in $references) {
    if ($reference.Groups[1].Value -cnotmatch '^[0-9a-f]{40}$') {
      throw "$($workflow.Name) contains an action that is not pinned to a 40-character SHA: $($reference.Value.Trim())"
    }
  }
}

$dev = Get-Content (Join-Path $workflowDirectory "dev-build.yml") -Raw
if ($dev -notmatch '(?m)^permissions:\s*\r?\n\s+contents:\s*read\s*$') {
  throw "Dev build workflow must keep read-only repository permission."
}
foreach ($forbidden in @('secrets\.', 'contents:\s*write', 'gh\s+release', 'TAURI_SIGNING_PRIVATE_KEY', 'latest\.json')) {
  if ($dev -match $forbidden) {
    throw "Dev build workflow contains forbidden production capability: $forbidden"
  }
}
if ($dev -notmatch 'retention-days:\s*30' -or $dev -notmatch 'Get-FileHash' -or $dev -notmatch 'shasum -a 256') {
  throw "Dev build workflow must retain checksummed platform artifacts for 30 days."
}
if ($dev -notmatch "github\.event_name == 'workflow_dispatch'.*inputs\.platform.*macos") {
  throw "Automatic develop builds must not start macOS packaging."
}

$devPublish = Get-Content (Join-Path $workflowDirectory "publish-dev-release.yml") -Raw
if ($devPublish -notmatch '(?m)^on:\s*\r?\n\s+workflow_dispatch:' -or $devPublish -match '(?m)^\s+(?:push|pull_request|release|schedule):') {
  throw "Private Dev publication must remain manual workflow_dispatch only."
}
foreach ($required in @(
  'environment:\s*development-distribution',
  'github\.ref',
  'refs/heads/develop',
  'nshitritIntel/SessionDock-Dev-Releases',
  'secrets\.TAURI_DEV_SIGNING_PRIVATE_KEY',
  'secrets\.TAURI_DEV_SIGNING_PRIVATE_KEY_PASSWORD',
  'secrets\.DEV_DISTRIBUTION_TOKEN',
  'vars\.TAURI_DEV_SIGNING_PUBLIC_KEY',
  '--features dev-updater',
  'gh\s+release\s+view[^\r\n]*--json\s+isDraft,tagName',
  'gh\s+release\s+delete[^\r\n]*--yes',
  'gh\s+release\s+view[^\r\n]*--json\s+databaseId',
  '\$publishedInstallerName\s*=\s*\$installer\.Name\s+-replace',
  'SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY:\s*\$\{\{\s*vars\.TAURI_DEV_SIGNING_PUBLIC_KEY\s*\}\}',
  'cargo\s+run[^\r\n]*--locked[^\r\n]*--example\s+verify_updater_signature[^\r\n]*\$env:DEV_VERSION',
  'gh\s+api[^\r\n]*--method PATCH[^\r\n]*releases/\$releaseId',
  'draft=false'
)) {
  if ($devPublish -notmatch $required) {
    throw "Private Dev publication is missing required control: $required"
  }
}
if ($devPublish -match 'secrets\.GITHUB_TOKEN' -or $devPublish -match 'SessionDock/releases') {
  throw "Private Dev publication must not use production release credentials or endpoints."
}
if ($devPublish -notmatch "(?s)- name: Refuse duplicate or out-of-order release.*?\`$existingReleaseExit = \`$LASTEXITCODE.*?\`$latestReleaseExit = \`$LASTEXITCODE.*?\`$ErrorActionPreference = \`$previousErrorPreference.*?exit 0\s*\r?\n\s*- name: Build signed Windows updater artifacts") {
  throw "Private Dev publication must handle an empty release feed without propagating an expected native exit code."
}

$productionFiles = @("release.yml", "publish-release.yml", "release-macos.yml")
foreach ($name in $productionFiles) {
  $content = Get-Content (Join-Path $workflowDirectory $name) -Raw
  if ($content -notmatch '(?m)^on:\s*\r?\n\s+workflow_dispatch:') {
    throw "$name must remain manual workflow_dispatch only."
  }
  if ($content -match '(?m)^\s+(?:push|pull_request|release|schedule):') {
    throw "$name contains an unauthorized automatic trigger."
  }
  if ($content -notmatch 'origin/master' -or $content -match 'origin/main') {
    throw "$name must verify the authoritative production branch master."
  }
}

$release = Get-Content (Join-Path $workflowDirectory "release.yml") -Raw
$publish = Get-Content (Join-Path $workflowDirectory "publish-release.yml") -Raw
$macos = Get-Content (Join-Path $workflowDirectory "release-macos.yml") -Raw
if ($release -notmatch 'environment:\s*production-build' -or $macos -notmatch 'environment:\s*production-build') {
  throw "Production build jobs must use the production-build environment."
}
if ($publish -notmatch 'environment:\s*production-release') {
  throw "Production publication must use the production-release environment."
}

$productionPublicationMatches = @(@($release, $publish, $macos) | ForEach-Object {
  [regex]::Matches($_, 'gh\s+release\s+edit[^\r\n]*--draft=false')
})
if ($productionPublicationMatches.Count -ne 1 -or $publish -notmatch 'gh\s+release\s+edit[^\r\n]*--draft=false') {
  throw "Exactly one production publication command must exist in publish-release.yml."
}

Write-Host "Workflow safety checks passed for $($workflows.Count) workflows."
