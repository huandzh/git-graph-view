# git-graph-view Install Script (PowerShell)
# Run: powershell -ExecutionPolicy Bypass -File install.ps1

$RepoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$TargetDir = "$env:USERPROFILE\.local\bin"

Write-Host "Building git-graph..." -ForegroundColor Cyan
Set-Location $RepoRoot
cargo build --release

if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed!" -ForegroundColor Red
    exit 1
}

if (-not (Test-Path $TargetDir)) {
    New-Item -ItemType Directory -Path $TargetDir -Force | Out-Null
}

Copy-Item "$RepoRoot\target\release\git-graph.exe" "$TargetDir\git-graph.exe" -Force
Write-Host "Installed to $TargetDir\git-graph.exe" -ForegroundColor Green

# Add to PATH if not already
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$TargetDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$TargetDir", "User")
    Write-Host "Added $TargetDir to user PATH" -ForegroundColor Yellow
    Write-Host "Restart your terminal or run: `$env:Path = [Environment]::GetEnvironmentVariable('Path','User')" -ForegroundColor Yellow
}

Write-Host "Done! Run 'git-graph --help' to verify." -ForegroundColor Green