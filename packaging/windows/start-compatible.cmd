@echo off
setlocal
set "WGPU_BACKEND=dx12"
set "WGPU_FORCE_FALLBACK_ADAPTER=1"
start "" /D "%~dp0" "%~dp0shogun.exe"
endlocal
