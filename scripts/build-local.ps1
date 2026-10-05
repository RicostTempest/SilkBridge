param([switch]$Desktop)
$ErrorActionPreference = 'Stop'
$repositoryRoot = Split-Path -Parent $PSScriptRoot
Push-Location (Join-Path $repositoryRoot 'local')
try {
    & cargo test --locked
    if ($LASTEXITCODE -ne 0) { throw "Local tests failed ($LASTEXITCODE)." }
    & cargo build --release --locked --bins
    if ($LASTEXITCODE -ne 0) { throw "Local build failed ($LASTEXITCODE)." }
    Push-Location 'desktop/ui'
    try {
        & npm.cmd ci
        if ($LASTEXITCODE -ne 0) { throw "Desktop dependency installation failed ($LASTEXITCODE)." }
        & npm.cmd run build
        if ($LASTEXITCODE -ne 0) { throw "Desktop UI build failed ($LASTEXITCODE)." }
    } finally { Pop-Location }
    if ($Desktop) {
        Push-Location 'desktop'
        try {
            & cargo tauri build
            if ($LASTEXITCODE -ne 0) { throw "Desktop bundle failed ($LASTEXITCODE)." }
        } finally { Pop-Location }
    }
} finally { Pop-Location }
