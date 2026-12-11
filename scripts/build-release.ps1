param(
    [ValidateSet("dev", "full", "ultra")]
    [string]$Profile = "full",
    [switch]$CleanAfter
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot
Push-Location $RootDir

try {
    $DictZst = Join-Path $RootDir "src-tauri\resources\dictionary.db.zst"
    if (-not (Test-Path $DictZst) -or (Get-Item $DictZst).Length -lt 100000) {
        & (Join-Path $PSScriptRoot "build-dict.ps1") -Profile $Profile
    } else {
        $sizeMb = [Math]::Round((Get-Item $DictZst).Length / 1MB, 1)
        Write-Host "[DickMyVocab] Đã có sẵn dictionary.db.zst ($sizeMb MB)." -ForegroundColor Green
    }

    Write-Host "[DickMyVocab] Đang build giao diện React..." -ForegroundColor Cyan
    npm run build
    if ($LASTEXITCODE -ne 0) { throw "Frontend build thất bại" }

    Write-Host "[DickMyVocab] Đang đóng gói Tauri release (.exe + NSIS installer)..." -ForegroundColor Cyan
    $env:CARGO_BUILD_JOBS = "3"
    npx tauri build --bundles nsis
    if ($LASTEXITCODE -ne 0) { throw "Tauri build thất bại" }

    $DistDir = Join-Path $RootDir "dist-release"
    $PortableDir = Join-Path $DistDir "DickMyVocab-Portable"
    $PortableResDir = Join-Path $PortableDir "resources"
    New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
    New-Item -ItemType Directory -Force -Path $PortableResDir | Out-Null

    $TargetPortableExe = Join-Path $PortableDir "DickMyVocab.exe"
    Get-Process -Name "DickMyVocab" -ErrorAction SilentlyContinue | Where-Object {
        $_.Path -eq $TargetPortableExe
    } | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 300

    # Copy file chạy trực tiếp (Portable .exe)
    $ExeSrc = Join-Path $RootDir "target\release\dickmyvocab.exe"
    if (-not (Test-Path $ExeSrc)) {
        $ExeSrc = Join-Path $RootDir "src-tauri\target\release\dickmyvocab.exe"
    }
    if (-not (Test-Path $ExeSrc)) {
        throw "Không tìm thấy binary release dickmyvocab.exe"
    }
    Copy-Item -Path $ExeSrc -Destination (Join-Path $PortableDir "DickMyVocab.exe") -Force
    Copy-Item -Path $DictZst -Destination (Join-Path $PortableResDir "dictionary.db.zst") -Force

    # Đọc version từ Cargo.toml để đặt tên file zip Portable đồng bộ
    $cargoToml = Get-Content (Join-Path $RootDir "src-tauri\Cargo.toml") -Raw
    $ver = "0.1.0"
    if ($cargoToml -match 'version\s*=\s*"([^"]+)"') {
        $ver = $matches[1]
    }
    $PortableZip = Join-Path $DistDir "DickMyVocab_${ver}_x64-portable.zip"
    Compress-Archive -Path "$PortableDir\*" -DestinationPath $PortableZip -Force

    # Copy NSIS Installer .exe
    $BundleNsisDirs = @(
        (Join-Path $RootDir "target\release\bundle\nsis"),
        (Join-Path $RootDir "src-tauri\target\release\bundle\nsis")
    )
    foreach ($dir in $BundleNsisDirs) {
        if (Test-Path $dir) {
            Get-ChildItem -Path $dir -Filter "*.exe" | ForEach-Object {
                Copy-Item -Path $_.FullName -Destination (Join-Path $DistDir $_.Name) -Force
            }
        }
    }

    if ($CleanAfter) {
        Write-Host "[DickMyVocab] Đang dọn build cache (target/, data-cache/, dist/) để giảm dung lượng..." -ForegroundColor Cyan
        cargo clean
        Remove-Item -Path (Join-Path $RootDir "data-cache") -Recurse -Force -ErrorAction SilentlyContinue
        Remove-Item -Path (Join-Path $RootDir "dist") -Recurse -Force -ErrorAction SilentlyContinue
    }

    Write-Host "`n[DickMyVocab] Đóng gói thành công vào: $DistDir" -ForegroundColor Green
    Get-ChildItem -Path $DistDir | Select-Object Name, Length
}
finally {
    Pop-Location
}
