# LMBplus

**LMBplus is an independent Windows x64 distribution of [LarpMoreBetter](https://github.com/larp-more-better/larp-more-better), maintained by [mmtszk](https://github.com/mmtszk).** It runs Xbox Series software through a compatibility runtime with a Direct3D 12 translation layer. Its first target is a Zen 5 desktop with a high-end NVIDIA GPU and a 3440 × 1440 display.

The priorities are lower resident memory, consistent frame times in busy scenes, correct rendering and a reliable way back to a known configuration. LMBplus keeps the upstream executable names, configuration format and 0.8.1 compatibility identifier so the existing desktop launcher and F10 menu can work together.

[Changes since the fork](CHANGELOG.md) · [Measurements](docs/p1-performance.md) · [Runtime switches](docs/environment-variables.md) · [Original credits](CREDITS.md) · [GPL-3.0-or-later](LICENSE)

> **P1 development build · 22 December 2026**
>
> The largest frame-time improvement occurred at [first use](docs/p1-performance.md#first-use). Across three paired runs with a learned history, private working set fell by 392 MiB on average and base FPS fell by 0.03. In a separate pair after the last pipeline addition, the decreases were 428 MiB and 0.84 FPS. The [P1 report](docs/p1-performance.md) records 1% lows, remaining draw omissions and validation limits. This repository distributes source code. You supply your own legally obtained title files and any required third-party runtime components.

## What changed

| Area | LMBplus changes | Practical effect |
|---|---|---|
| System memory | Added a `bakes` graphics pipeline retention policy. The local profile combines it with existing drawn-pipeline history, bytecode eviction and a smaller decompression cache. | Keeps one-time draws available while reducing the number of compiled pipelines retained after warmup. |
| Startup and frame pacing | Added 96 observed graphics keys, threshold logging for blocking waits and optional per-task cost histories. | More first uses can finish during startup when local recipes exist. |
| Texture streaming | Groups upload parts by slice in place, iterates CPU copies without a temporary vector per slice and avoids unsuitable small-alignment requests for known tile shapes. | Removes temporary allocations from the upload path. GPU detiling remains configurable. |
| View translation | Shares format checks, stores compact placed-view shapes and uses byte-offset RGB32 views where the device supports them. | Reduces metadata overhead and avoids overlapping heap placements on supported adapters. |
| Rendering | Honors ordered resource transitions for raw reflection guides, preserves water depth and separates submissions when a later list reuses a texture after a sync-none barrier. | Addresses concrete Direct3D 12 validation errors in water, glass and ray-traced scenes. |
| Compatibility | Accounts for guest memory separately, validates clustered physical page requests and corrects selected 2D and volume texture layouts. | Host-only allocations no longer inflate the default guest usage report in the allocation probe. |
| Runtime and launcher | Shares missing-method logging, samples repetitive reflection success messages, removes unused direct dependencies and preserves the exact signed launcher data at checkout. | Smaller engine image, less repeated logging and working launcher verification with Windows Git settings. |

## Hardware and software

These are the conditions under which this revision was checked. They do not establish minimum specifications.

| Component | Checked configuration | Other configurations |
|---|---|---|
| OS | Windows 11 Pro x64, build 26300 | Other Windows versions and Wine remain unverified for this revision. |
| CPU | Ryzen 7 9800X3D, 8 cores and 16 logical processors | Use the standard build outside Zen 5. The optional Zen 5 binary requires a compatible processor. |
| GPU | GeForce RTX 5090, 32 GB, driver 621.47 | The measured DLSS and Ray Reconstruction configuration requires compatible NVIDIA hardware. No cross-vendor performance claim is made. |
| Memory and storage | 64 GB RAM, SSD, warm local cache | Leave room for the shader and pipeline caches. Lower-memory systems need separate validation. |
| Display | 3440 × 1440, HDR, high refresh | Disable HDR on SDR displays. Keep the output mode identical for comparisons. |
| Runtime | Series X profile, Direct3D 12 Agility 1.620.2, SDL 3.4.20 | Keep the D3D12 runtime beside each engine executable in its `D3D12` subdirectory. |

## Install and run

### Prepared local package

1. Keep the package separate from the original installation. Confirm that the title directory in `lmb.toml` belongs to your installation.
2. Run `Start.cmd` for the tested Zen 5 configuration. The first launch can spend time rebuilding driver pipelines even with a populated disk cache.
3. Open `larp-launcher.exe` to edit settings or press **F10** in game. The desktop launcher and the normal startup script share `lmb.toml`. The **Play** path through the GUI has separate preflight checks.
4. In the local P1 package, `Standard.cmd` starts the regular x64 build with the primary settings. `FPS.cmd` selects Balanced without Reflex. `Quality.cmd` selects Quality for both DLSS and RR with Boost. All three use the normal P1 save directory. Close the runtime before changing profiles.
5. To roll back, close the runtime and run `Baza.cmd`. It uses the pre-P1 engine in the P1 package, its own configuration, data and cache. Saves diverge after the initial copy. Back up the active data directory before transferring progress.

The package is a private local installation. The startup scripts, local configuration, DLLs, caches, captures and saves are excluded from this source distribution. An upstream updater can replace customized files. Install upstream releases separately.

### Build from source

Use the MSVC x64 toolchain, Visual Studio 2022 C++ Build Tools, a Windows SDK with DXC and the Rust version in [rust-toolchain.toml](rust-toolchain.toml). The tested Rust version was 1.98.1. Set `DXC` if the compiler cannot be discovered. Run these commands from the repository root in PowerShell.

```powershell
cargo build --locked --release -p larp
Push-Location launcher
cargo build --locked --release -p larp-launcher
Pop-Location
```

For the additional Zen 5 executable, use a fresh PowerShell session. The Cargo profile and the CPU target are both necessary.

```powershell
$env:RUSTFLAGS = "-C target-cpu=znver5"
cargo build --locked --profile release-znver5 -p larp
```

Use a **copy** of the LMBplus 0.9.3 package directory for the supporting files. Keep its matching `bin/version.json`, `bin/D3D12/`, SDL3, presets and notices. Place independently obtained, compatible DLSS libraries in `bin/dlss/` when using the NVIDIA path. Keep the recorded runtime version consistent with the engine and select a CPU target supported by the machine.

| Build output | Destination in the separate runtime directory |
|---|---|
| `target/release/larp.exe` | `bin/larp.exe` |
| `target/release-znver5/larp.exe` | `bin/larp-znver5.exe`, optional on supported CPUs |
| `launcher/target/release/larp-launcher.exe` | `larp-launcher.exe` |

Remove a stale specialized executable from the **copy** if you built only the standard engine. From that directory, run `.\larp-launcher.exe --self-test` and `.\larp-launcher.exe --inventory`. Confirm that inventory reports a verified build and the expected CPU variant. Open the launcher, select the directory containing the title executable or `MicrosoftGame.config` and choose **Play**. See the [launcher guide](launcher/README.md) for controls and recovery.

## Configuration used for the local build

The reference profile starts from High End PC with the Series X console setting. Output is 3440 × 1440, DLSS Balanced renders at 2000 × 832, raw reflections and Ray Reconstruction are enabled, Reflex Boost is retained, VSync is off and the configured frame limit is 120. Frame Generation is off. The render size is the observed value on this system.

| Setting in `[overrides]` | Local value | Purpose |
|---|---|---|
| `LARP_SHED_DXIL` | `"1"` | Release reloadable translated bytecode after warmup. |
| `LARP_KEEP_DRAWN_PIPELINES` | `"1"` | Keep pipelines identified by previous draws. |
| `LARP_KEEP_LASTING_PIPELINES` | `"bakes"` | Retain one-time baking work without keeping all blocking graphics pipelines. |
| `LARP_INFLATE_CACHE_MB` | `"384"` | Limit the decompression cache to 384 MiB on the test system. |
| `LARP_STATIC_VIEW_POOL` | `"64"` | Reuse empty CPU table storage between command lists in the local P1 Balanced profile. |

Removing an override restores its normal policy. The global pool default is zero. Compiler collection, adaptive mip trimming, separate task cost histories, two-hit cache admission and deferred list translation stay off in this profile. See the [P1 report](docs/p1-performance.md) for individual trials.

### Trace a missing draw

For a short diagnostic run, set `LARP_TRACE_DIRECT_DROPS=1` and `LARP_LOG=info` in the process environment. Search the runtime log for `LARP_DIRECT_DROP`. Each entry includes a cumulative event number, the command kind, reason, pipeline key, first shader hash, title frame and the presentation counter sampled at recording time. Recording and presentation can overlap, so use the cumulative event number to match the QA counter. Remove the trace flag for normal play.

The `being_made` reason identifies a lookup that missed a pending pipeline. A failed pipeline, a missing handle and a failure during draw preparation have separate labels. The counter covers direct commands. Indirect execution has separate diagnostics. A missing command can affect a small part of an image even when the frame time is normal.

## Validation and measured results

### P1 on a Ryzen 7 9800X3D and RTX 5090

| Measurement | Before P1 | P1 |
|---|---:|---:|
| Private working set, mean of three runs | 10,401 MiB | 10,009 MiB |
| Private commit, mean of three runs | 28,311 MiB | 28,024 MiB |
| Base FPS, mean of three runs | 54.57 | 54.54 |
| 1% low, mean of three runs | 41.06 FPS | 40.92 FPS |
| p99, mean of three runs | 23.41 ms | 23.30 ms |
| Mesh omissions, sum of three runs | 6 | 8 |
| Separate first start with empty history, 1% low | 23.14 FPS | 41.68 FPS |
| Separate first start with empty history, worst frame | 376.37 ms | 26.80 ms |

These timings cover the 95-key build immediately before the final single-key change. The three pairs used the same five scenes, learned cache, HDR output and Reflex Boost. The two first starts used eight scenes and empty draw histories with recipes preserved. Driver state and visible objects varied. The [complete results](docs/p1-performance.md) include repeat starts, per-run ranges, latency and independent settings trials. The 64-table pool remains a local choice.

The [final build with 96 additions](docs/p1-performance.md#final-night-mesh-check) recorded 41.64 FPS for its first-start 1% low and a worst interval of 33.71 ms. It missed six indexed commands on first use and none on repeat, with zero mesh omissions in both runs. In one additional learned-history pair, private working set was 10,392 MiB before P1 and 9,964 MiB after. Base FPS was 55.01 and 54.17, with 1% lows of 40.99 and 40.91 FPS. Neither side dropped a command.

One separate run of the 95-key build with Reflex off reached 61.65 FPS and 45.46 FPS for the 1% low. In a separate marker comparison, disabling Reflex increased the median interval from simulation to GPU completion by 6.89 ms. The local package keeps Boost as its default.

### Confirmed checks

| Check | Observation | Scope |
|---|---|---|
| P0 update | The Zen 5 build reached 3440 × 1440 gameplay with HDR and RR active. It closed normally after 21 seconds in the world. The Debug Layer recorded 0 errors and 4,864 warnings. DRED was enabled. | An isolated copy of the updated package ran through `Start.cmd`. The check covers startup and shutdown. |
| Readback and settings | The eight previously failing pixel tests passed. The RR check covered five programs and five masks each. All ten translations have 492 matching keys. | Agility 1.620.2, local shader inputs and automated menu tests. |
| Initial startup and rollback | Both `Start.cmd` and `Baza.cmd` reached the playing state, produced frames with HDR and RR active and exited with code 0. | Short local gameplay checks with independent data directories. |
| Launcher | Self-test passed. Inventory identified `0.8.1 (znver5)`. | Signed compatibility data verified. The checks did not exercise every GUI action. |
| Direct3D 12 | Two five-section validation runs after the barrier fixes recorded zero errors across 7,729 and 7,793 world presentations. Warnings remained. | Intermediate B14 build with direct and deferred translation respectively, Debug Layer and DRED enabled. |
| Texture data | Direct and background detiling each matched the CPU reference for 648 subresources across 12 formats, including 400 packed mip tails. | RTX 5090 hardware tests. |
| Memory accounting | A host-only 64 MiB allocation changed guest usage by 0 bytes. Allocating 16 guest pages raised it by 1,048,576 bytes. | Synthetic accounting probe. |
| Layouts | All 96 constrained 2D Layout 2 cases and all 18 volume cases agreed with the local reference. | Tested cases only. Other formats, multisampling and mapping combinations need broader coverage. |

### Earlier preliminary performance measurements

The table shows two comparisons used to choose the memory profile. **These are individual runs on intermediate builds.** The P0 gameplay check used the debug runtime and contributes no FPS, 1% low or RAM comparison. No sustained FPS increase has been established.

| Run | Base FPS | 1% low FPS | p99 frame time | Private working set | Private commit |
|---|---:|---:|---:|---:|---:|
| Reference, fixed conditions · s01 | 54.31 | 40.22 | 23.54 ms | 11,883 MiB | 29,985 MiB |
| Memory profile · b5a | 54.48 | 40.67 | 23.56 ms | 10,512 MiB | 28,609 MiB |
| Reference with CPU tracing · p0trace | 54.49 | 40.81 | 23.50 ms | 11,961 MiB | 29,935 MiB |
| Memory profile with CPU tracing · b5trace | 54.50 | 41.61 | 23.23 ms | 10,490 MiB | 28,526 MiB |

Private working set fell by **1,371 MiB** in the first comparison and **1,471 MiB** in the traced comparison. The modest FPS differences overlap the variation between reference runs. Code and configuration changed together, so these rows cannot attribute the savings to one patch.

Each run started from a separate copy of the same warm cache. The scripted camera crossed water, a dense street, a rainy night scene and vegetation, then revisited the street. Frame timings cover the moving sections. Memory averages include transitions. FPS uses counted presentation intervals divided by elapsed time. The 1% low is 1,000 divided by the mean duration in milliseconds of the slowest 1% of intervals, rounded up to a whole number of intervals. Frame Generation was disabled throughout.

### Known issues

- A first driver pipeline build can stall or skip draws even with a warm application cache. Heavy city and ray-tracing tasks still dominate some long frames.
- Direct list translation can miss water and glass guides in time for reconstruction. Deferred translation improved guide availability in instrumented runs. Its performance and latency trade-offs still need measurement.
- The Quality input reduced short brightness changes at night and increased them on the fast turn in one comparison. An additional night run detected four non-finite motion samples in one frame. That event and low coverage near foreground foliage still warrant investigation.
- The final P1 Debug Layer run reported 39 warnings with ID 989, 11 with ID 1356 and two with ID 820. The engine's instrumented descriptor tracker separately flagged resource destruction while slots still described the objects. [Details and open checks](docs/p1-performance.md#descriptor-lifetime-remains-open) are in the P1 report.
- The new measurements cover one Windows machine. AMD, Wine, live Frame Generation and long-session stability remain outside this P1 comparison.

## Origin, authors and license

LMBplus starts from [LarpMoreBetter 0.8.1](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.8.1), with the original history retained through [the fork baseline](https://github.com/mmtszk/LMBplus/commit/68ca327ccb66d313eae543ba9244524360506d09). LarpMoreBetter derives from [CuddlyBlanket's larp-frontier](https://git.gtahub.st/cuddlyblanket/larp-frontier). LMBplus is independently maintained and has no official upstream release status.

Credit for the earlier work belongs to the LarpMoreBetter team, CuddlyBlanket, skodar, Beer, Vodka, dualsense-ps5-compatibility, DualSense PS5 Parity, SAxense, RenoDX (`clshortfuse`), alfredhermesthethird, EmanuelErnesto, plt-ops, Feroz, @Phantom, moistman7, clank, reium, dabiin, pawl, zecadinha and the wider contributor community. [CREDITS.md](CREDITS.md) preserves the detailed lineage and release history.

The project carries the [GNU General Public License, version 3 or later](LICENSE). See [third-party notices](packaging/frontier-launcher/THIRD-PARTY.txt) for separately licensed components. Original notices and authorship remain in place. The license for the runtime does not grant rights to proprietary title files or separately supplied libraries.
