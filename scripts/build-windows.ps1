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

$repkgProj = Join-Path $repoRoot 'repkg\RePKG\RePKG.csproj'
$weRepkgDir = Join-Path $repoRoot 'we_repkg'
$repkgStage = Join-Path $OutputDir '_repkg_build'
$bundleDir = Join-Path $OutputDir 'repkg-studio-windows-x64'
$zipPath = Join-Path $OutputDir 'repkg-studio-windows-x64.zip'

Write-Host '==> [1/4] Building RePKG CLI...' -ForegroundColor Cyan
if (Test-Path $repkgStage) {
    Remove-Item -Recurse -Force $repkgStage
}
New-Item -ItemType Directory -Force -Path $repkgStage | Out-Null

& dotnet.exe build $repkgProj -c $Configuration -o $repkgStage
if ($LASTEXITCODE -ne 0) {
    throw "RePKG build failed with exit code $LASTEXITCODE"
}

Write-Host '==> [2/4] Building WeRePKG Flutter + Rust Windows app...' -ForegroundColor Cyan
Push-Location $weRepkgDir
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

Write-Host '==> [3/4] Assembling integrated Windows bundle...' -ForegroundColor Cyan
$flutterRunnerOut = Join-Path $weRepkgDir "build\windows\x64\runner\$Configuration"
if (-not (Test-Path $flutterRunnerOut)) {
    throw "Flutter build output not found: $flutterRunnerOut"
}

if (Test-Path $bundleDir) {
    Remove-Item -Recurse -Force $bundleDir
}
New-Item -ItemType Directory -Force -Path $bundleDir | Out-Null

Copy-Item -Path (Join-Path $flutterRunnerOut '*') -Destination $bundleDir -Recurse -Force

# Copy RePKG executable and managed runtime dependencies beside we_repkg.exe
Get-ChildItem -Path $repkgStage -File | Where-Object {
    $_.Extension -in @('.exe', '.dll', '.config', '.txt')
} | ForEach-Object {
    Copy-Item -Path $_.FullName -Destination (Join-Path $bundleDir $_.Name) -Force
}

Remove-Item -Recurse -Force $repkgStage

if (-not $SkipZip) {
    Write-Host '==> [4/4] Creating ZIP archive...' -ForegroundColor Cyan
    if (Test-Path $zipPath) {
        Remove-Item -Force $zipPath
    }
    Compress-Archive -Path (Join-Path $bundleDir '*') -DestinationPath $zipPath -CompressionLevel Optimal
    Write-Host "Bundle archive created: $zipPath" -ForegroundColor Green
}
else {
    Write-Host '==> [4/4] Skipped ZIP archive creation (-SkipZip).' -ForegroundColor Yellow
}

Write-Host "Build complete! Output directory: $bundleDir" -ForegroundColor Green
