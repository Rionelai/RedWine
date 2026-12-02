# RedWine

A Windows compatibility layer that runs **your own copy** of the Xbox Series
version of the title (package 1.0.2.1) on a PC with an NVIDIA card.

The console's CPU is x86-64 like a PC's, so the game's own code runs natively.
The console's system libraries are reimplemented, its Direct3D 12.X calls are
translated to PC Direct3D 12, and its RDNA2 GPU shaders are recompiled to DXIL
as the game loads them.

> **No game files are in this repository or in its releases**, and nothing
> extracted or derived from the game. You need your own legally obtained copy.
> See [docs/asset-policy.md](docs/asset-policy.md).

## Built from many projects

This is not one fork. It combines the work of the community projects below,
with their attributions kept, plus our own changes on top. The 399 people who
wrote its code are listed in [AUTHORS.md](AUTHORS.md).

| Project | What came from it |
| --- | --- |
| [VIctory](https://github.com/Marvisak/VIctory) (Marvisak and contributors) | The loader, runtime services, Direct3D 12 back end and shader recompiler |
| VIctory-NVIDIA (trustno1-coder and contributors) | The NVIDIA base: DLSS, frame generation, the F1 menu, and its last code from 2026-11-30 as this project's base |
| [foxhound](https://github.com/readmet3xt-lab/foxhound) (readmet3xt-lab) | VIctory-NVIDIA's own base; half-streamed texture fix, write-watch overlap |
| victory-fork (fxceless), [cool_fox](https://github.com/codec-d/cool_fox) (codec-d), DexNom, VIctory-7900XTX (avatarmanz), VIctory-Belobug-AMD | Through VIctory-NVIDIA and foxhound |
| [cold-project-vi](https://github.com/edupode/cold-project-vi) (edupode) | VRAM reserve, texture size cap, game graphics-detail patches, helper threads by cores |
| [VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra) (ToLIManl) | Tree and volumetric quality patches, title submit merge, small-view ambient skip, AES-NI texture checks, the face fix |
| [VIctory-Neo](https://github.com/KyleS98/VIctory-Neo) (Kyle Soderlund), via [Project-VIsion](https://github.com/Tejvardhan-717/Project-VIsion) | The dust light cap |
| [ReVIctory](https://github.com/ReTerryDavis/ReVIctory) | The submit merge Hydra built on |
| [mandy](https://github.com/ProjectLeonida/mandy) (ProjectLeonida) | BCPack scheduler and fixes (via VIctory-NVIDIA) |

Each change names its source in the code and in [CREDITS-PORTS.txt](CREDITS-PORTS.txt);
this repository starts from a single snapshot, so the per-change history lives in those projects;
the earlier README of the base is kept in [docs/README-upstream.md](docs/README-upstream.md).

## What this version adds

- **Game graphics patches**, byte-checked against the 1.0.2.1 executable, each in F1:
  detail distance, small-object cull, shadow size, volumetrics, vehicle LOD,
  and tree and fog/light-shaft quality tiers that can go above the console's.
- **Faces on, heat haze off**: the face-relocation pass runs, the heat haze
  (which smears) stays out.
- **Half-streamed textures shown blurry, not black.**
- **Raw mouse input** for the camera, with separate vertical sensitivity and invert.
- **VRAM reserve and texture size cap** for 8 GB cards.
- **Dust light cap** against white specks indoors.
- **Logs that say why**: blocking fence waits by where they came from, and
  why draws went without a pipeline.
- **Preload fix**: a closed preload window no longer marks pipelines as bad.

## Running it

1. Put `victory.exe` from a release in the game's folder, beside
   `game_scarlett_master.exe`.
2. Run `victory.exe` (or `victory.exe play`).
3. **The first start is long: about 30 minutes before the game opens** (measured
   on an i7-12700F). It translates every shader and builds the pipelines the
   game needs while loading, in a console window, using most of the CPU and up
   to about 10 GB of memory. It is working, not frozen. What is done is kept:
   closed early, the next start carries on. Later starts take seconds.
4. In the game: **F1** settings, **F3** stats panel, **F2** what limits the frame rate.

## Reporting a problem or sharing results

Close the game and double-click **`Report-Logs.cmd`** (beside `victory.exe`). It
puts the newest logs, your F1 settings and your PC's specs (Windows, CPU, RAM
and GPU models) in a zip on your Desktop, with your
Windows user name and PC name taken out, and opens the
[new issue](https://github.com/Rionelai/RedWine/issues/new/choose) page: pick the
kind of report and drag the zip in. Nothing is uploaded unless you attach it.
Logs from good runs on other PCs help as much as crash reports.

## Tested on

| PC | Settings | Result |
| --- | --- | --- |
| RTX 3070 8 GB, i7-12700F, 32 GB RAM, Windows 11 | Series S, 540p with DLSS Performance, FSR 3 frame generation 2x, tree and fog quality high | About 13-23 fps rendered (twice that shown with frame generation); 43 minutes without a crash |

The rest of the frame-rate work is shared with every VIctory-based project: on
most PCs the submitting thread's CPU work, on 8 GB cards also video memory.
Logs and measurements from other PCs are welcome.

DLSS and frame generation need NVIDIA's own files, which `victory.exe`
offers to download from NVIDIA's GitHub at the first start. They are NVIDIA's,
under NVIDIA's licences, and not part of this project.

## Building from source

Windows 11, Rust (rustup installs the pinned toolchain), Visual Studio C++
build tools and the Windows SDK:

```powershell
cargo build --release --locked -p victory
```

## License

GPL-3.0-or-later, as VIctory and every project above. See [LICENSE](LICENSE).
