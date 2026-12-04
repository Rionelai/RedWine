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

This is not one fork. Since v0.2.0 it is built on **Darner**, the continuation
of VIctory-NVIDIA by its author, which merges the work of many forks; our own
changes are carried on top. The people who wrote its code are listed in
[CREDITS.md](CREDITS.md) (Darner's list) and [AUTHORS.md](AUTHORS.md).

| Project | What came from it |
| --- | --- |
| [Darner](https://codefloe.com/TrustNo1/Darner) (trustno1-coder and contributors) | The base since v0.2.0 (2026-12-02, de8d4200): everything not listed below, including preload, ray tracing, presets, HDR, PlayStation and keyboard prompts, the F2 advisor and the 8 GB card tuning. Its full README is in [docs/README-darner.md](docs/README-darner.md) |
| [VIctory](https://github.com/Marvisak/VIctory) (Marvisak and contributors) | The loader, runtime services, Direct3D 12 back end and shader recompiler (through Darner) |
| VIctory-NVIDIA (trustno1-coder and contributors) | Darner's earlier name; RedWine v0.1.0's base |
| [foxhound](https://github.com/readmet3xt-lab/foxhound) (readmet3xt-lab) | Half-streamed texture fix, write-watch overlap |
| victory-fork (fxceless), [cool_fox](https://github.com/codec-d/cool_fox) (codec-d), DexNom, VIctory-7900XTX (avatarmanz), VIctory-Belobug-AMD | Through VIctory-NVIDIA and foxhound |
| [cold-project-vi](https://github.com/edupode/cold-project-vi) (edupode) | VRAM reserve, game graphics-detail patches, helper threads by cores |
| [VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra) (ToLIManl) | Tree and volumetric quality patches, title submit merge, small-view ambient skip, AES-NI texture checks, the face fix |
| [VIctory-Neo](https://github.com/KyleS98/VIctory-Neo) (Kyle Soderlund), via [Project-VIsion](https://github.com/Tejvardhan-717/Project-VIsion) | The dust light cap |
| [ReVIctory](https://github.com/ReTerryDavis/ReVIctory) | The submit merge Hydra built on |
| [mandy](https://github.com/ProjectLeonida/mandy) (ProjectLeonida) | BCPack scheduler and fixes (via VIctory-NVIDIA) |

Each of our changes names its source in the code and in [CREDITS-PORTS.txt](CREDITS-PORTS.txt).

## What RedWine adds to Darner

All off by default unless said; each is in the F1 menu.

- **Game graphics patches**, byte-checked against the 1.0.2.1 executable:
  detail distance, small-object cull, shadow size, volumetrics, vehicle LOD,
  and tree and fog/light-shaft quality tiers that can go above the console's.
- **Game speed at low frame rates**: below 15 fps the game's clock slows down
  (at 12 fps, 80 % speed); patched, it keeps real time down to 4 fps
  (`DARNER_MAX_STEP_MS=250`; idea from foxhound, frame-timer site after mandy).
- **Faces on, heat haze off**: the face-relocation pass runs, the heat haze
  (which smears) stays out.
- **Half-streamed textures shown blurry, not black** (`DARNER_PARTLY_CLAMP`).
- **Raw mouse input** for the camera, with separate vertical sensitivity and
  invert (`InvertY`, `SensitivityY`, `RawInput` in `bindings.ini`).
- **VRAM reserve** for 8 GB cards (`DARNER_VRAM_RESERVE`). For smaller
  textures use Darner's own TEXTURE QUALITY.
- **Dust light cap** against white specks indoors (`DARNER_AMBIENT_ALPHA`).
- **Logs that say why**: blocking fence waits by where they came from, and
  why draws went without a pipeline.
- **Preload fix**: a closed preload window no longer marks pipelines as bad.
- **Report-Logs.cmd**: logs, settings and PC specs in one zip, names taken out.

## Running it

1. Put `darner.exe` from a release in the game's folder, beside
   `game_scarlett_master.exe`.
2. Double-click `darner.exe`.
3. The first start offers to fetch NVIDIA's DLSS files (and AMD's FSR 3
   files on cards without DLSS frame generation) from their makers' own GitHub.
   They are theirs, under their licences, and not part of this project.
4. **Shaders**: the very first run builds shaders while you play (the game has
   not recorded its list yet), so expect stutters. After that, press
   F1, TOOLS, PRELOAD SHADERS once (about 30 minutes on an i7-12700F) and
   later starts are smooth.
5. In the game: **F1** settings, **F3** stats panel, **F2** what limits the frame rate.

Settings, saves, caches and logs are in `%LOCALAPPDATA%\darner`.

### With XSEmu

RedWine can be added to [XSEmu](https://github.com/zortos293/XSEmu) as a custom runner:
in XSEmu, add a custom runner with `https://github.com/Rionelai/RedWine`. XSEmu builds
RedWine from this repository's source (as `victory.exe`, the name XSEmu builds; the
same program as `darner.exe`) (it needs Git, Rust and the Visual Studio C++
tools, as its card says), then starts the game with `darner play` and fills the shader
cache with `darner shaders` and `darner warm --used`. `apps/victory` builds the same
`main.rs` under that name, and `crates/victory-formats` is only a marker XSEmu looks for.
XSEmu keeps its own settings and cache for the runner, apart from `%LOCALAPPDATA%\darner`.

## Reporting a problem or sharing results

Close the game and double-click **`Report-Logs.cmd`** (beside `darner.exe`). It
puts the newest logs, your F1 settings and your PC's specs (Windows, CPU, RAM
and GPU models) in a zip on your Desktop, with your
Windows user name and PC name taken out, and opens the
[new issue](https://github.com/Rionelai/RedWine/issues/new/choose) page: pick the
kind of report and drag the zip in. Nothing is uploaded unless you attach it.
Please report RedWine problems here, not to Darner.

## Tested on

| PC | Version | Settings | Result |
| --- | --- | --- | --- |
| RTX 3070 8 GB, i7-12700F, 32 GB RAM, Windows 11 | v0.1.0 | Series S, 540p with DLSS Performance, FSR 3 frame generation 2x | About 13-23 fps rendered; 43 minutes without a crash |
| same | Darner de8d4200 | Series S, 360p with DLSS Ultra Performance, FSR 3 frame generation 2x | About 25 fps rendered in quiet areas (close to 60 shown); 11 fps with ray tracing on |

## Building from source

Windows 11, Rust (rustup installs the pinned toolchain), Visual Studio C++
build tools and the Windows SDK:

```powershell
cargo build --release --locked -p darner
```

## License

GPL-3.0-or-later, as VIctory, Darner and every project above. See [LICENSE](LICENSE).
