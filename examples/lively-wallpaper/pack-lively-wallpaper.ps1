param (
    [string]$OutputDir = "$PSScriptRoot\..\..\dist"
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$sourceDir = "$PSScriptRoot"
$zipPath = "$OutputDir\lively-25th-hour-aiusage.zip"

Write-Host "🎨 Packaging Lively Wallpaper: The 25th Hour with AI Usage HUD..." -ForegroundColor Cyan

# 1. Verify Source Files
$requiredFiles = @(
    "index.html",
    "LivelyInfo.json",
    "LivelyProperties.json",
    "preview.png",
    "js\25th-hour.js",
    "js\aiusage-hud.js",
    "css\25th-hour.css",
    "css\aiusage-hud.css"
)

foreach ($file in $requiredFiles) {
    $fullPath = Join-Path $sourceDir $file
    if (-not (Test-Path $fullPath)) {
        Write-Error "Missing required wallpaper file: $file"
        exit 1
    }
}

# 2. Ensure Output Directory
if (-not (Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
}

if (Test-Path $zipPath) {
    Remove-Item -Path $zipPath -Force
}

# 3. Compress Archive
Write-Host "📦 Compressing files into $zipPath..." -ForegroundColor Yellow

# Compress the contents of lively-wallpaper directly at root of the zip archive
Compress-Archive -Path "$sourceDir\*" -DestinationPath $zipPath -Force

$zipInfo = Get-Item $zipPath
Write-Host "✅ Lively Wallpaper bundle created successfully!" -ForegroundColor Green
Write-Host "   Path: $($zipInfo.FullName)" -ForegroundColor White
Write-Host "   Size: $([math]::Round($zipInfo.Length / 1KB, 1)) KB" -ForegroundColor Gray
Write-Host ""
Write-Host "💡 To use in Lively Wallpaper:" -ForegroundColor Cyan
Write-Host "   1. Open Lively Wallpaper"
Write-Host "   2. Click 'Add Wallpaper' (+ icon)"
Write-Host "   3. Drag & drop '$($zipInfo.Name)' into Lively"
Write-Host "   4. Right-click wallpaper -> 'Customize' to configure HUD settings"
