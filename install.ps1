#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$Version = "latest"
)

$ErrorActionPreference = "Stop"
$Repo = "HoaPham98/tokendash"
$ApiUrl = if ($Version -eq "latest") {
    "https://api.github.com/repos/$Repo/releases/latest"
} else {
    $Tag = if ($Version.StartsWith("v")) { $Version } else { "v$Version" }
    "https://api.github.com/repos/$Repo/releases/tags/$Tag"
}

Write-Host "==> Fetching TokenDash release metadata ($Version)..." -ForegroundColor Cyan
$Headers = @{ "User-Agent" = "tokendash-installer" }
$Release = Invoke-RestMethod -Uri $ApiUrl -Headers $Headers

$Asset = $Release.assets | Where-Object {
    $_.name -match '.*-setup\.exe$' -and $_.name -notmatch '\.sig$'
} | Select-Object -First 1

if (-not $Asset) {
    throw "Could not find a Windows NSIS setup executable (*-setup.exe) in release $($Release.tag_name)."
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("tokendash-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null
$InstallerPath = Join-Path $TempDir $Asset.name

try {
    Write-Host "==> Downloading $($Asset.name) ($($Release.tag_name))..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $Asset.browser_download_url -OutFile $InstallerPath -Headers $Headers -UseBasicParsing

    Write-Host "==> Installing TokenDash silently..." -ForegroundColor Cyan
    $Process = Start-Process -FilePath $InstallerPath -ArgumentList "/S" -Wait -PassThru
    if ($Process.ExitCode -ne 0) {
        throw "Installer exited with code $($Process.ExitCode)."
    }

    $LocalInstall = Join-Path $env:LOCALAPPDATA "TokenDash\tokendash.exe"
    $ProgramInstall = Join-Path $env:ProgramFiles "TokenDash\tokendash.exe"
    $ExePath = if (Test-Path $LocalInstall) {
        $LocalInstall
    } elseif (Test-Path $ProgramInstall) {
        $ProgramInstall
    } else {
        $null
    }

    Write-Host "==> TokenDash $($Release.tag_name) installed successfully!" -ForegroundColor Green
    if ($ExePath) {
        Write-Host "    Binary: $ExePath" -ForegroundColor Gray
        Write-Host "    Launch TokenDash from the Start Menu or run: & `"$ExePath`"" -ForegroundColor Gray
    } else {
        Write-Host "    Launch TokenDash from the Windows Start Menu." -ForegroundColor Gray
    }
    Write-Host "    Web dashboard (when running): http://127.0.0.1:3848" -ForegroundColor Gray
}
finally {
    if (Test-Path $TempDir) {
        Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
