#!/usr/bin/env pwsh
[CmdletBinding()]
param(
    [ValidateSet('Release', 'Debug')]
    [string]$Configuration = 'Release',
    [string]$OutputDir = '',
    [switch]$SkipZip
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($OutputDir)) {
    $OutputDir = Join-Path $repoRoot 'dist'
}

$bundleDir = Join-Path $OutputDir 'repkg-studio-windows-x64'
$zipPath = Join-Path $OutputDir 'repkg-studio-windows-x64.zip'

Write-Host '==> [1/3] Building RePKG Studio (Flutter + built-in Rust engine)...' -ForegroundColor Cyan
Push-Location $repoRoot
try {
    & flutter pub get
    if ($LASTEXITCODE -ne 0) {
        throw "flutter pub get failed with exit code $LASTEXITCODE"
    }

    $flutterMode = if ($Configuration -eq 'Release') { '--release' } else { '--debug' }
    & flutter build windows $flutterMode
    if ($LASTEXITCODE -ne 0) {
        throw "flutter build windows failed with exit code $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}

Write-Host '==> [2/3] Assembling Windows bundle...' -ForegroundColor Cyan
$flutterRunnerOut = Join-Path $repoRoot "build\windows\x64\runner\$Configuration"
if (-not (Test-Path $flutterRunnerOut)) {
    throw "Flutter build output not found: $flutterRunnerOut"
}

if (Test-Path $bundleDir) {
    Remove-Item -Recurse -Force $bundleDir
}
New-Item -ItemType Directory -Force -Path $bundleDir | Out-Null

Copy-Item -Path (Join-Path $flutterRunnerOut '*') -Destination $bundleDir -Recurse -Force

if (-not $SkipZip) {
    Write-Host '==> [3/3] Creating ZIP archive...' -ForegroundColor Cyan
    if (Test-Path $zipPath) {
        Remove-Item -Force $zipPath
    }
    Compress-Archive -Path (Join-Path $bundleDir '*') -DestinationPath $zipPath -CompressionLevel Optimal
    Write-Host "Bundle archive created: $zipPath" -ForegroundColor Green
}
else {
    Write-Host '==> [3/3] Skipped ZIP archive creation (-SkipZip).' -ForegroundColor Yellow
}

Write-Host "Build complete! Output directory: $bundleDir" -ForegroundColor Green
