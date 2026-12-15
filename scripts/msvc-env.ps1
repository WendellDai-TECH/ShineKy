# ShineKy · MSVC 构建环境初始化
# 本机 VS2022 Community 的 MSVC 组件损坏（缺 include / msvcrt.lib），BuildTools 完整。
# 本脚本强制工具链指向 BuildTools，并剔除 Git usr/bin 里的 GNU link.exe。
# 用法：powershell -NoProfile -ExecutionPolicy Bypass -File scripts/msvc-env.ps1 [-Command "cargo test"]
param(
  [Parameter(Position = 0)]
  [string]$Command = "cargo check"
)

$msvc = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207'
$sdk  = 'C:\Program Files (x86)\Windows Kits\10'
$sdkv = '10.0.26100.0'

if (-not (Test-Path "$msvc\include\excpt.h")) { Write-Error "BuildTools MSVC include 缺失：$msvc"; exit 1 }

$env:VSINSTALLDIR     = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\'
$env:VCToolsInstallDir = "$msvc\"
$env:INCLUDE = @(
  "$msvc\include"
  "$sdk\Include\$sdkv\ucrt"
  "$sdk\Include\$sdkv\um"
  "$sdk\Include\$sdkv\shared"
  "$sdk\Include\$sdkv\winrt"
  "$sdk\Include\$sdkv\cppwinrt"
) -join ';'
$env:LIB = @(
  "$msvc\lib\x64"
  "$sdk\Lib\$sdkv\ucrt\x64"
  "$sdk\Lib\$sdkv\um\x64"
) -join ';'
$env:Path = (@("$msvc\bin\HostX64\x64") + ($env:Path -split ';' | Where-Object { $_ -and $_ -notmatch 'Git\\usr\\bin' })) -join ';'

Set-Location "$PSScriptRoot\..\src-tauri"
Write-Host "== ShineKy MSVC env ready (BuildTools 14.44.35207 / SDK $sdkv)"
Invoke-Expression $Command
Write-Host "EXIT=$LASTEXITCODE"
