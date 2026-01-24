# Build script for PortManager
Write-Host "🔨 Building PortManager..." -ForegroundColor Green

# Build in release mode
cargo build --release

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Build successful!" -ForegroundColor Green
    Write-Host "📦 Binary location: target\release\portmgr.exe" -ForegroundColor Cyan
    
    # Optional: Copy to a directory in PATH
    $installDir = "$env:USERPROFILE\.local\bin"
    if (!(Test-Path $installDir)) {
        New-Item -ItemType Directory -Path $installDir -Force | Out-Null
    }
    
    Copy-Item "target\release\portmgr.exe" "$installDir\portmgr.exe" -Force
    Write-Host "📋 Copied to: $installDir\portmgr.exe" -ForegroundColor Cyan
    Write-Host "💡 Add $installDir to your PATH to use 'portmgr' from anywhere" -ForegroundColor Yellow
} else {
    Write-Host "❌ Build failed!" -ForegroundColor Red
    exit 1
}