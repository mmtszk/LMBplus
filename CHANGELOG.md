# Changelog

This log covers changes maintained by LMBplus. Earlier releases, authors and the original build lineage are preserved in [CREDITS.md](CREDITS.md) and Git history.

## 0.9.3 - 2026-12-22

Fixes ported from [VODKA](https://github.com/skuza-oss/vodka) (GPL-3.0-or-later). Shader translation and cache keys are unchanged, so existing caches are kept.

- Lighting: with the lighting phase split across threads, the part that lights reflections now waits until the first part has set up their shared views. Without a mirror on screen it could set them itself in the middle of its pass, which can make building glass flicker at night (VODKA `7de8424`, cause traced by @Baboi2).
- Distant windows: added a barrier between their culling and the indirect draws that read its results. Reported on AMD as windows that stay white or flash at night. `LARP_WINDOW_FENCE=0` turns it off (@BUZZARDGTA and @Obuk0, #4360 there).
- Hair: the two small hair color textures are copied when the title records the copy. The title can reuse the source before submission, most often at 30 FPS, and hair then flashed grey for a frame (@pedrovl97-netizen and @fromthemoonx, #1881 there).
- Pipelines: the first `SetPipelineState` of a pipeline no longer overlaps with another thread's. Overlapping first binds match a reported crash inside the NVIDIA driver. `LARP_PSO_FIRST_BIND_LOCK=0` turns it off (@HombaGay420, #2656 there).
- Ray-traced local shadows: changes apply at the next start, as the menu already said. Turning them down to Low during play could corrupt memory. Turning them up from Low was already held back (@man4red, #5185 there).
- Mouse: raw input taken by an overlay is taken back once the overlay lets go and the game has focus. Before, mouse look stayed on the slower window path until a restart (@Gaetarra, #4069 there).

Other fixes:

- A thread that ends after recording could log from its cleanup when the logger was already gone, which ends the whole process. Seen as a rare abort of the GPU test suite. Added a regression test.
- Made six GPU tests independent of machine load and of tests running beside them.

## 0.9.2 - 2026-12-22

- Fixed updates failing with "File in use: bin\larp.exe" where the launcher selects a CPU-specific engine, such as Zen 5. The launcher kept the standard engine open for as long as its window was. Added a regression test.

## 0.9.1 - 2026-12-22

- The launcher checks this repository for updates and no longer falls back to the upstream project or its mirror. It reads `lmbplus-v*` release tags. Crash report links also open here.
- Renamed the launcher to LMBplus in the window, setup, shortcuts and file properties. File names, `lmb.toml` and the cache location are unchanged. An existing desktop shortcut keeps its old name.

## 0.9.0 - 2026-12-22

First LMBplus release with its own version number. It collects the work below since 0.8.1 RC1. Shader translation and the cache identifier are unchanged, so existing shader caches, settings and saves are kept.

### Launcher

- The launcher accepts 0.9.x runtimes alongside 0.8.x, 0.7.x and 0.6.x. It still refuses later series.
- Shader replacement packs made for 0.8.x are moved to quarantine on 0.9.x, as with any other change of series.

### D3D12 and descriptor follow-up

- Clear sRGB targets through their optimized sRGB view when the title asks for exactly opaque black. The stored bytes are identical and warning 820 no longer appears in the hardware test. Other colors keep the title's view.
- Added `LARP_DESCRIPTOR_LIFETIME` to diagnostics builds. It checks queue completion before descriptor slots are released and looks for later copies from released sources.
- Fixed the direct present queue hardware test, which lost its device when the Debug Layer was enabled after the device had been created.
- Documented the origin of the remaining 1356 messages and [new measurements](docs/p1-performance.md#performance-boundary-follow-up) on unfamiliar scenes and with a restricted card budget.

### P1 rendering and memory

- Added 96 keys to the built-in graphics startup list after checking repeated omissions, slow blocking requests and recipe availability. The last key covered the same mesh variant in both a control and a candidate. This takes the list from 2,409 to 2,505. No translated shaders, native cache keys or draw wait limits changed.
- Added optional blocking PSO wait traces keyed by draw history. Worker cleanup reports when each callback finishes.
- Tested empty CPU view-table reuse across concurrent command lists. Added diagnostics for backing capacity and cumulative allocations. The local memory profile uses 64 idle tables. The runtime default stays unchanged.
- Added optional per-task timing histories for dynamic subrender scheduling and an optional early trim policy for large idle mip read buffers. Added pool miss volume and diagnostic sampling of published mip detail. The alternative policies remain disabled by default.
- Added HDR10 support to the numbered PNG capture path, reusing the existing SDR tone mapping. Tested the native and out-of-band Reflex measurement paths with real swap-chain work.
- In diagnostics builds, `draw::describe` checks the whole 16-byte range before displaying constant values. Partial GPU ownership yields an ownership label. Failed reads no longer appear as zero values. Added a regression test for ownership of the final byte and subsequent release.
- Restored the existing Zen 5 function-boundary regression check by keeping a function's attributes together. See [measurements and limitations](docs/p1-performance.md) for what changed on the test computer.

### D3D12 warnings

- Add three street and night mesh PSO keys to the built-in draw history. With cached recipes, the renderer can prepare these pipelines before their first draw.
- Use versioned feature checks for the texture allocator when the build headers lack Device16.
- Preserve the optimized clear color of placed targets while initializing their contents to zero.
- Skip isolated replays of global waits on the graphics queue while preserving fence signals, mixed command lists and timestamp instrumentation.

## 2026-12-21 - D3D12 overlay

- Corrected the shader read states of glyph and glass textures used by the overlay. The ten-bit surface now declares the same transparent color used for clearing it.
- Added regression checks for the combined shader read state and unexpected clear warnings when switching between staging and direct queues.

## 2026-12-21 - Direct GPU commands

- Added opt-in `LARP_TRACE_DIRECT_DROPS` logging for direct draws, indexed draws, mesh dispatches and compute dispatches. The log captures the command, rejection reason and pipeline identity without requesting a second pipeline compilation.
- Added three graphics pipeline keys to the existing startup list. This uses the existing residency policy and preserves the 1 ms worker wait budget, shader translations and adapter, driver and PIX cache boundaries.
- Added regression coverage for drop classification and updated the sorted seed list check.

## 2026-12-21 · P0 regression fixes

Compared with the [first LMBplus build](https://github.com/mmtszk/LMBplus/commit/1b1ea32d121f21eb1f6c17154b998898c9203209), the performance profile and shader translation policy are unchanged.

### Runtime and settings

- Bounded screenshot and diagnostic readbacks by the actual buffer size. The 32-bit image path accounts for the footprint offset and the last row's texels. The alias and HUD-less tests now use the same checked range and still compare pixel values.
- Added the missing startup row for the existing frame generation camera modes. The menu exposes Projection, Synced (GPU) and Real (CPU). Changes apply on restart. The default remains Projection.
- Completed the ambient lighting, particle lighting and volumetric quality strings in nine translations. Added camera labels and descriptions in all ten catalogues. Pinned the audit fixture to LF so the byte comparison survives a Windows checkout.

### Test coverage

- Made cancellation tests seed both refit owners when host refits are disabled. Kept native driver defaults and PSO identity checks intact.
- Distinguished initial demand-zero page faults from repeated copies. The promoted buffer test now requires zero bytes copied on a repeated clean, fully covered range.
- Simulated a live world for settings acknowledgements, including generated frame counts. Real request parsing, deduplication, delayed acknowledgement and timeout checks still run.
- Serialized the two tests that publish to the same mismatch diagnostic. Added Windows executable discovery and a Windows Kits fallback to the structural shader tests.
- Isolated launcher tests from the installed GPU, configured pagefile, running Steam client and unrelated test installations. Added a check for same-root contention and successful retry. The shipping launch mutex and real Steam client checks remain in place.
- Added a restart test for all three camera values in both the legacy F10 store and the unified configuration. Automated checks and gameplay observations are recorded separately.

## 2026-12-21 · First LMBplus development build

**Comparison point** · [LarpMoreBetter 0.8.1 fork baseline `68ca327`](https://github.com/mmtszk/LMBplus/commit/68ca327ccb66d313eae543ba9244524360506d09). The compatibility identifier remains 0.8.1. This entry describes the source delta and a private Windows package. It does not announce a public binary release.

### Memory and streaming

- Added `LARP_KEEP_LASTING_PIPELINES=bakes` to keep one-time graphics work alongside previously drawn pipelines. The policy respects low-commit hysteresis. Existing default retention rules remain in place when the option is absent.
- Grouped texture upload parts in place and passed slices through an iterator to CPU detiling. This removes a set and temporary per-slice vectors while retaining original upload offsets and sparse slices.
- Shared constant format-family classification and device format-support checks. Removed redundant padding from stored placed-view shapes. The measured slot size fell from 120 to 96 bytes.
- Added optional reuse of invalidated CPU view-table storage. Raw descriptor heaps and live resource ownership stay with the command list.
- Added opt-in, one-time cleanup for idle pipeline compiler threads after warmup. The callback runs outside the queue lock and checks for newly queued work before parking.
- Added optional two-hit admission for eligible large file-backed zlib blocks. A first miss can decode directly to the destination without filling the cache.

### Rendering and compatibility

- Routed supported device feature queries through the versioned Direct3D 12 interface with a fallback for older interfaces. Checked shader-visible heap limits and skipped unsuitable small-alignment probes for known texture shapes.
- Used byte offsets for supported RGB32 buffer views and kept the existing fallback. Created ordinary ray-tracing UAV buffers in the common initial state.
- Split command submissions when texture reuse requires a boundary after sync-none. Corrected transitions for reconstruction layers, material reads, water parameter buffers and private depth and reflection guides. Retained the correct ray-data owner through reconstruction.
- Replaced host process usage in the default guest working-set report with guest allocation accounting. Preserved `legacy` and `shadow` modes for comparison. Checked physical page cluster size and alignment before charging the guest.
- Corrected volume mip offsets and mip-tail metadata. Honored constrained 64 KiB layouts for supported single-sample color textures.
- Kept display-related messages available when a benchmark isolates physical input.

### Runtime, diagnostics and launcher

- Shared the missing-method reporting path across vtable slots. Sampled repeated successful raw-reflection messages outside diagnostics. Retained failure and state-change reporting.
- Limited view-lookup timing to reporting mode while keeping bounded lookup protection active. Counted pipeline drops and slow write-watch requests over the complete reporting window.
- Added opt-in measurements for memory queries, view storage, texture residency, decompression reuse, bytecode reloads, task timing, dependency waits, completion signals and reflection motion. The camera-motion probe supplies diagnostics only.
- Added repeatable weather and time controls and selected-tick image captures for scripted routes. Consolidated pipeline enforcement for benchmark and normal startup.
- Removed unused direct dependencies on `larp-tracy` from the loader, `unicode-ident` from the GPU build and `flate2` from the launcher. The import test exercises deflate through the existing ZIP implementation.
- Pinned LF endings for the signed launcher index and its referenced JSON files. This preserves the committed bytes on Windows without changing the signature, public key or verification logic.

### Local package choices

The tested profile combines existing `LARP_SHED_DXIL=1`, `LARP_KEEP_DRAWN_PIPELINES=1` and `LARP_INFLATE_CACHE_MB=384` with the new `bakes` policy. It keeps DLSS Balanced, raw Ray Reconstruction, Reflex Boost and HDR. Frame Generation, optional table pooling, compiler-worker collection, two-hit cache admission and deferred list translation remain disabled.

The private package contains separate startup and rollback paths. The [README](README.md#validation-and-measured-results) distinguishes measured intermediate results from the final gameplay check.

### Compatibility boundaries

The change set leaves translated shader sources, shader cache keys and native Windows pipeline blob scoping unchanged. It introduces no game content, SDK, local profiles or executable artifacts into the Git changes. Original licensing and third-party notices continue to apply.
