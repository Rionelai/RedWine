@echo off
setlocal
if not exist "%~dp0game_scarlett_master.exe" (
  echo Copy this file and the matching victory.exe into your game folder first.
  pause
  exit /b 1
)
rem Codex's shader fixes, without folding the programs upstream VIctory-NVIDIA keeps unfolded (light atlas #3896; reflections and screen probes 947159697: specks, grey ceilings, wrong colours)
"%~dp0victory.exe" play "%~dp0game_scarlett_master.exe" --set VICTORY_WAVE_FOLDED=1 --set VICTORY_DESCRIPTOR_ADDRESS=1 --set VICTORY_MESH_LINK=1 --set VICTORY_WAVE_FOLDED_SKIP=lightAtlas,sr_tracing:CS_RayPrePass_Opaque_SSR,sr_denoising:CS_TemporalResolve,CS_ScreenProbes_TraceRays_,CS_DeferredGather_,CS_VarianceFilterAlpha
