<#
.SYNOPSIS
    Installs the AI Usage Rainmeter skin (Card.ini & Bar.ini) into the user's Rainmeter skins directory.

.DESCRIPTION
    Detects the Rainmeter skin directory from %APPDATA%\Rainmeter\Rainmeter.ini or My Documents,
    copies rainmeter-skin/AIUsage, and refreshes/activates the skin in Rainmeter.
#>

[CmdletBinding()]
param(
    [ValidateSet("Card", "Bar", "Both", "None")]
    [string]$Activate = "Card"
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$SourceSkinDir = Join-Path $ScriptDir "AIUsage"

if (-not (Test-Path $SourceSkinDir)) {
    Write-Error "Source skin directory not found: $SourceSkinDir"
}

# 1. Detect Rainmeter Skins Directory
$SkinsBaseDir = $null
$RainmeterIni = Join-Path $env:APPDATA "Rainmeter\Rainmeter.ini"

if (Test-Path $RainmeterIni) {
    $iniContent = Get-Content $RainmeterIni -ErrorAction SilentlyContinue
    foreach ($line in $iniContent) {
        if ($line -match '^\s*SkinPath\s*=\s*(.+)$') {
            $candidate = $matches[1].Trim()
            if (Test-Path $candidate) {
                $SkinsBaseDir = $candidate
                break
            }
        }
    }
}

if (-not $SkinsBaseDir) {
    $docsPath = [Environment]::GetFolderPath('MyDocuments')
    $defaultCandidate = Join-Path $docsPath "Rainmeter\Skins"
    $SkinsBaseDir = $defaultCandidate
}

$TargetSkinDir = Join-Path $SkinsBaseDir "AIUsage"

Write-Host "Installing AI Usage Rainmeter skin..." -ForegroundColor Cyan
Write-Host "  Source: $SourceSkinDir"
Write-Host "  Target: $TargetSkinDir"

# 2. Copy skin files
if (-not (Test-Path $TargetSkinDir)) {
    New-Item -ItemType Directory -Path $TargetSkinDir -Force | Out-Null
}

# Clean up any legacy loose .ini in root directory
Get-ChildItem -Path $TargetSkinDir -Filter "*.ini" -File -ErrorAction SilentlyContinue | Remove-Item -Force

Copy-Item -Path "$SourceSkinDir\*" -Destination $TargetSkinDir -Recurse -Force

Write-Host "Files copied successfully!" -ForegroundColor Green

# 3. Detect Rainmeter Executable
$RainmeterExe = $null
$possibleExes = @(
    "C:\Program Files\Rainmeter\Rainmeter.exe",
    "$env:ProgramFiles\Rainmeter\Rainmeter.exe",
    "$env:ProgramFiles(x86)\Rainmeter\Rainmeter.exe",
    (Get-Process Rainmeter -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Path -First 1)
)

foreach ($exe in $possibleExes) {
    if ($exe -and (Test-Path $exe)) {
        $RainmeterExe = $exe
        break
    }
}

if (-not $RainmeterExe) {
    Write-Warning "Rainmeter executable not found in standard paths. Please open Rainmeter manually and load AIUsage\Card.ini or AIUsage\Bar.ini."
    exit 0
}

# 4. Refresh & Activate Skin
$isProcessRunning = [bool](Get-Process Rainmeter -ErrorAction SilentlyContinue)

if (-not $isProcessRunning) {
    Write-Host "Starting Rainmeter..." -ForegroundColor Cyan
    Start-Process -FilePath $RainmeterExe
    Start-Sleep -Seconds 2
} else {
    Write-Host "Refreshing Rainmeter..." -ForegroundColor Cyan
    & $RainmeterExe "!RefreshApp"
    Start-Sleep -Milliseconds 600
}

switch ($Activate) {
    "Card" {
        Write-Host "Activating AIUsage\Card..." -ForegroundColor Green
        & $RainmeterExe "!DeactivateConfig" "AIUsage"
        & $RainmeterExe "!ActivateConfig" "AIUsage\Card" "Card.ini"
    }
    "Bar" {
        Write-Host "Activating AIUsage\Bar..." -ForegroundColor Green
        & $RainmeterExe "!DeactivateConfig" "AIUsage"
        & $RainmeterExe "!ActivateConfig" "AIUsage\Bar" "Bar.ini"
    }
    "Both" {
        Write-Host "Activating both AIUsage\Card and AIUsage\Bar..." -ForegroundColor Green
        & $RainmeterExe "!DeactivateConfig" "AIUsage"
        & $RainmeterExe "!ActivateConfig" "AIUsage\Card" "Card.ini"
        & $RainmeterExe "!ActivateConfig" "AIUsage\Bar" "Bar.ini"
    }
    "None" {
        Write-Host "Skipping auto-activation (manual load in Rainmeter Manage)."
    }
}

Write-Host "AI Usage Rainmeter skin installed and ready!" -ForegroundColor Green
