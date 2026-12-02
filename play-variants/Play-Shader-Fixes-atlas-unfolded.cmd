@echo off
setlocal
if not exist "%~dp0game_scarlett_master.exe" (
  echo Copy this file and the matching victory.exe into your game folder first.
  pause
  exit /b 1
)
"%~dp0victory.exe" play "%~dp0game_scarlett_master.exe" --set VICTORY_WAVE_FOLDED=1 --set VICTORY_DESCRIPTOR_ADDRESS=1 --set VICTORY_MESH_LINK=1 --set VICTORY_WAVE_FOLDED_SKIP=lightAtlas
