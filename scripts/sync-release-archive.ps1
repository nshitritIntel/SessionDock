param(
  [Parameter(Mandatory = $true)]
  [ValidatePattern('^v\d+\.\d+\.\d+$')]
  [string]$Tag,

  [string]$Repository = "nshitritIntel/SessionDock",

  [string]$ReleaseDirectory = (Join-Path $PSScriptRoot "..\release")
)

$ErrorActionPreference = "Stop"
$version = $Tag.Substring(1)
$installerName = "SessionDock_${version}_x64-setup.exe"
$signatureName = "$installerName.sig"
$tempDirectory = Join-Path ([IO.Path]::GetTempPath()) "sessiondock-release-archive-$([guid]::NewGuid().ToString('N'))"

$release = gh release view $Tag --repo $Repository --json isDraft,isPrerelease,assets | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw "Unable to read release $Tag." }
if ($release.isDraft -or $release.isPrerelease) { throw "Only a published stable release can enter the archive." }

$assetNames = @($release.assets | ForEach-Object name)
foreach ($name in @($installerName, $signatureName)) {
  if (@($assetNames | Where-Object { $_ -ceq $name }).Count -ne 1) {
    throw "Expected exactly one release asset named $name."
  }
  if (Test-Path (Join-Path $ReleaseDirectory $name)) {
    throw "Archive file already exists; refusing to replace it: $name"
  }
}

New-Item -ItemType Directory -Path $tempDirectory | Out-Null
try {
  foreach ($name in @($installerName, $signatureName)) {
    gh release download $Tag --repo $Repository --pattern $name --dir $tempDirectory
    if ($LASTEXITCODE -ne 0) { throw "Unable to download $name." }
  }

  New-Item -ItemType Directory -Path $ReleaseDirectory -Force | Out-Null
  Copy-Item (Join-Path $tempDirectory $installerName) $ReleaseDirectory
  Copy-Item (Join-Path $tempDirectory $signatureName) $ReleaseDirectory

  $hash = (Get-FileHash (Join-Path $ReleaseDirectory $installerName) -Algorithm SHA256).Hash.ToLowerInvariant()
  Write-Host "Added $installerName and $signatureName to the release archive."
  Write-Host "Installer SHA-256: $hash"
  Write-Host "Review and commit these files through a pull request; this script does not stage, commit, push, or publish."
}
finally {
  Remove-Item $tempDirectory -Recurse -Force -ErrorAction SilentlyContinue
}