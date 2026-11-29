#Requires -PSEdition Core
# Formatmos release 构建脚本（PowerShell 7）
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$ProjectRoot = $PSScriptRoot
$TargetExe = Join-Path $ProjectRoot 'target\release\formatmos.exe'
$DistDir = Join-Path $ProjectRoot 'dist'
$DistExe = Join-Path $DistDir 'Formatmos.exe'

# 检查 cargo 是否在 PATH 中
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if ($null -eq $cargo) {
    Write-Host '错误：未找到 cargo 命令。请先安装 Rust 工具链（rustup），并确认 cargo 已加入 PATH。' -ForegroundColor Red
    exit 1
}

Write-Host '正在以 release 模式构建 Formatmos…'
& cargo build --release

if ($LASTEXITCODE -ne 0) {
    Write-Host "错误：cargo build --release 失败，退出码 $LASTEXITCODE。" -ForegroundColor Red
    exit $LASTEXITCODE
}

if (-not (Test-Path -LiteralPath $TargetExe)) {
    Write-Host "错误：未找到构建产物：$TargetExe" -ForegroundColor Red
    exit 1
}

if (-not (Test-Path -LiteralPath $DistDir)) {
    New-Item -ItemType Directory -Path $DistDir | Out-Null
}

Copy-Item -LiteralPath $TargetExe -Destination $DistExe -Force

$item = Get-Item -LiteralPath $DistExe
if ($item.Length -ge 1MB) {
    $sizeText = '{0:N2} MB' -f ($item.Length / 1MB)
} else {
    $sizeText = '{0:N1} KB' -f ($item.Length / 1KB)
}

Write-Host "构建完成，产物路径：$($item.FullName)"
Write-Host "文件大小：$sizeText"
