# Test script for PortManager
Write-Host "🧪 Testing PortManager..." -ForegroundColor Green

$portmgr = ".\target\debug\portmgr.exe"

if (!(Test-Path $portmgr)) {
    Write-Host "❌ portmgr.exe not found. Run 'cargo build' first." -ForegroundColor Red
    exit 1
}

Write-Host "📋 Testing help command..." -ForegroundColor Cyan
& $portmgr --help
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "`n🔍 Testing scan command..." -ForegroundColor Cyan
& $portmgr scan
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "`n📊 Testing summary command..." -ForegroundColor Cyan
& $portmgr summary
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "`n✅ All tests passed!" -ForegroundColor Green