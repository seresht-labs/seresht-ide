@echo off
setlocal
cd /d "%~dp0"
if not "%~1"=="" set "SERESHT_ROOT=%~f1"
cargo run
if errorlevel 1 pause
