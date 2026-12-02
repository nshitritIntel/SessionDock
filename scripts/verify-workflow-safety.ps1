$ErrorActionPreference = "Stop"

$workflowDirectory = Join-Path $PSScriptRoot "..\.github\workflows"
$workflows = Get-ChildItem $workflowDirectory -Filter "*.yml" -File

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

$publicationMatches = @($workflows | ForEach-Object {
  [regex]::Matches((Get-Content $_.FullName -Raw), 'gh\s+release\s+edit[^\r\n]*--draft=false')
})
if ($publicationMatches.Count -ne 1 -or $publish -notmatch 'gh\s+release\s+edit[^\r\n]*--draft=false') {
  throw "Exactly one production publication command must exist in publish-release.yml."
}

Write-Host "Workflow safety checks passed for $($workflows.Count) workflows."
