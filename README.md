# VIctory NVIDIA Reviewed

An experimental Windows/NVIDIA fork based on [CHECK6960/Victory-Nvidia-optimized](https://github.com/CHECK6960/Victory-Nvidia-optimized), with a pinned selection of reviewed renderer, shader, and warm-up corrections.

This repository contains translator source, documentation, and format constants permitted by the [asset policy](docs/asset-policy.md). Supply your own legally obtained game dump outside the repository. No game files, saves, shader caches, proprietary SDK binaries, or compiled executables are included. This project is not affiliated with the game developer, publisher, or NVIDIA.

## Changes in this snapshot

- Retains the earlier native 1440p UI correction (#541).
- Normalizes valid mesh dispatch dimensions and rejects oversized dispatches (#996).
- Publishes updated depth planes before later draws in the same command list (#1018).
- Corrects backward lane permutation within a 32-lane half and inactive-lane handling (#1019).
- Retries upload allocation after reclaiming spare scratch buffers, retaining CHECK's existing cleanup (#953, adapted).
- Removes stale promoted pipeline queue references while retaining FIFO ordering (#1104).
- Checks shader optimizer constant indices before reading them (#1088).
- Makes `warm` use the same saved shader settings as `play`, including explicit OFF values; explicit environment overrides still win (local adaptation informed by #1001).

See [review notes and exact source pins](docs/reviewed-fixes.md). The existing CHECK optimizations and DLSS/Frame Generation support are retained. No new frame-rate cap is imposed by these changes. Performance and visual improvements have not been established by gameplay benchmarks.

## Build on Windows

Requirements: Windows x64, an AVX2-capable CPU, a compatible NVIDIA RTX GPU and driver, Rust via rustup, and Visual Studio's Desktop development with C++ workload. The repository pins Rust 1.98.1 and the MSVC x64 target. Use a Developer PowerShell or terminal with the C++ build tools available.

```powershell
git clone https://github.com/ItsYungFlexer/VIctory-NVIDIA-Reviewed.git
cd VIctory-NVIDIA-Reviewed
cargo build --release --locked -p victory --bin victory --target x86_64-pc-windows-msvc
```

Output: `target\x86_64-pc-windows-msvc\release\victory.exe`.

For a build optimized only for your current CPU, optionally set `$env:RUSTFLAGS = '-C target-cpu=native'` before building. Such binaries can require CPU features absent on other machines. The local validation binary used this option; rebuilding with different flags or toolchains need not produce the same hash.

Optional NVIDIA SDK setup is documented in [docs/dlss.md](docs/dlss.md) and the existing `Get-NVIDIA-DLSS.cmd` helper. SDK downloads are separate from the source build. Keep all downloaded third-party binaries outside commits.

## Play and warm used shaders

Run the executable with your own external game path:

```powershell
& '.\target\x86_64-pc-windows-msvc\release\victory.exe' play 'D:\Games\MyDump\game_scarlett_master.exe'
```

After playing through representative scenes, close the game and warm its recorded pipelines with the same executable:

```powershell
$env:VICTORY_CACHE_DIR = "$env:LOCALAPPDATA\victory\cache"
& '.\target\x86_64-pc-windows-msvc\release\victory.exe' warm --used --jobs 4
```

F1 settings are saved under `%LOCALAPPDATA%\victory\victory-settings.txt`. The warm command now loads the relevant saved shader settings. Use the same executable location, settings, and cache directory when playing and warming. This precompiles recorded pipelines; it does not repair all rendering defects.

## Validation and limits

The reviewed local candidate built successfully and passed **47 targeted tests, with zero failures or ignored tests**. These included actual Wave32 GPU readbacks with 64 and 128 threads, mesh/WARP, depth/stencil, upload retry, queue, optimizer, launcher, and display-image checks. The display-image checks read and patched image copies in memory; they did not execute the game. See [validation-summary.json](docs/validation-summary.json).

Gameplay, FPS, crash-free operation, and visual correctness remain unverified for this snapshot. Review found no new malicious behavior in the selected changes; source review and matching hashes do not prove the whole dependency stack or executable harmless. The attempted Defender scan did not complete (HRESULT `0x80004005`), so there is no antivirus clearance.

The inherited Windows CI workflow is manual in this publication. Full tests include GPU requirements that hosted runners may not satisfy. No successful GitHub CI run is claimed.

The recorded local binary is unsigned, 11,288,576 bytes, SHA-256:

```text
413124d67ee5756591a65d9f89e7c1de4499c291c949952d3e33cab1199b9a43
```

It is not included in the Git repository. [The source manifest](docs/reviewed-source-manifest.json) records the 286-file build input before publication-only README and workflow edits. All runtime source and dependency manifests remain identical to that input.

## Credits and license

The snapshot is an import of existing work with selected adaptations, not a claim of authorship over the underlying project. Credit to [CHECK6960](https://github.com/CHECK6960/Victory-Nvidia-optimized), [fxceless](https://github.com/fxceless/victory-fork), [trustno1-coder](https://github.com/trustno1-coder/VIctory-NVIDIA), [readmet3xt-lab](https://github.com/readmet3xt-lab/foxhound), [Marvisak](https://github.com/Marvisak/VIctory), their contributors, and the authors of the pinned pull requests linked in the review notes. Original source attribution and license notices are retained.

GPL-3.0-or-later; see [LICENSE](LICENSE). Third-party terms and binary/asset restrictions remain applicable.
