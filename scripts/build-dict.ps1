param(
    [ValidateSet("dev", "full", "ultra")]
    [string]$Profile = "full"
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot
Push-Location $RootDir

try {
    Write-Host "[DickMyVocab] Biên dịch kho từ điển đa nguồn (profile = $Profile)..." -ForegroundColor Cyan
    cargo run --release -j 3 -p dict-builder -- --profile $Profile --output "src-tauri/resources/dictionary.db.zst"
    if ($LASTEXITCODE -ne 0) {
        throw "dict-builder thất bại với mã lỗi $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}
