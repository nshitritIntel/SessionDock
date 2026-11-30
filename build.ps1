# SessionDock local validation build.
# Published installers are built, signed, and stored only by GitHub Actions.

Write-Host "=== SessionDock Build ===" -ForegroundColor Cyan
Write-Host ""

# Set proxy if on Intel network
if (-not $env:HTTPS_PROXY) {
    $env:HTTPS_PROXY = "http://proxy-iil.intel.com:912"
    $env:HTTP_PROXY = "http://proxy-iil.intel.com:912"
}

# Ensure Rust is in PATH
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
}

Write-Host "Building SessionDock..." -ForegroundColor Yellow
npx tauri build --no-bundle
$buildExitCode = $LASTEXITCODE
if ($buildExitCode -ne 0) {
    Write-Host "Build FAILED" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "=== LOCAL BUILD SUCCESSFUL ===" -ForegroundColor Green
Write-Host "Release installers are produced and stored by GitHub Actions." -ForegroundColor Green
