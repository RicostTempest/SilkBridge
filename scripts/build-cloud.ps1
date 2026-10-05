param([string]$JavaHome)
$ErrorActionPreference = 'Stop'
$repositoryRoot = Split-Path -Parent $PSScriptRoot
if ($JavaHome) {
    if (-not (Test-Path -LiteralPath (Join-Path $JavaHome 'bin/java.exe'))) {
        throw "Invalid JDK directory: $JavaHome"
    }
    $env:JAVA_HOME = $JavaHome
    $env:Path = (Join-Path $JavaHome 'bin') + [IO.Path]::PathSeparator + $env:Path
}
Push-Location (Join-Path $repositoryRoot 'cloud')
try {
    & mvn.cmd --batch-mode clean package
    if ($LASTEXITCODE -ne 0) { throw "Cloud build failed ($LASTEXITCODE)." }
} finally { Pop-Location }
