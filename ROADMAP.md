# LMBplus roadmap

**Status on 21 December 2026** · [Project overview](README.md) · [Change history](CHANGELOG.md)

The local Zen 5 build reaches gameplay. The next milestone is a reproducible release candidate with a measured memory advantage, consistent tail latency and a documented compatibility boundary. Priority reflects the risk to that milestone.

## P0 release blockers

### Establish the test baseline

Both release builds and the diagnostics check succeeded. The full suites still have failures. Counts below describe the initial complete engine run and the complete launcher run after the signed checkout correction. Targeted reruns are listed separately to keep the totals auditable.

| Suite | Passed | Failed | Ignored | Follow-up |
|---|---:|---:|---:|---|
| Engine workspace | 5,866 | 18 | 179 | The same 16 failures recurred on the fork baseline and the candidate in serial runs with matching Agility DLLs. The other two passed separately. |
| Launcher workspace | 637 | 5 | 2 | Two launch-lock failures passed serially. Three items remain open. |

| Start here | Symptom and next action | Acceptance check |
|---|---|---|
| `crates/larp-gpu/src/texture.rs`, `alias_refresh_tests::read_uniform_word` and `hudless.rs` | Seven alias tests and one HUD-less PQ readback report an invalid mapping parameter. Compare the readback range, footprint, buffer size and fence completion under the same runtime. | Read back the expected pixels with the matching D3D12 runtime present. Run the Debug Layer and retain the invalid-range case as a regression test. |
| `crates/larp-gpu/src/rt.rs`, `invalidate_refused_tlas` and `refused_blas_propagates_only_to_snapshot_dependent_tlas_by_job_index` | A newer refit owner disappears in a refusal test. Trace the snapshot job index and ownership changes before altering invalidation. | Preserve a later valid owner while invalidating only dependent structures. Check reflections, shadows and device removal reports in the same scene. |
| `crates/larp-gpu/src/gut_uma.rs` and `hot_swap.rs` | An unwritten range is recopied. Two live-setting tests fail around acknowledgement and scale selection. Isolate dirty-page state, temporary paths and test lifetimes. | A repeated read copies no untouched bytes. Changing the upscaler produces one acknowledgement and a consistent RR scale across restarts. |
| `crates/larp-gpu/src/pipeline/dual.rs`, `rr_raw_siblings_match_the_stock_abi_for_every_keep_mask` | A local shader corpus was unavailable. Configure `LARP_CORPUS_DXBC_DIR` on an authorized test machine. Keep the corpus out of Git. | Compare every mask with its original ABI. Report missing inputs separately from execution failures. |
| `apps/larp/src/settings_schema.rs`, `apps/larp/src/run.rs`, `crates/larp-hle/src/settings` and `crates/larp-core/src/i18n.rs` | Reconcile `fg_camera` with the startup rows, inspect the settings audit fixture and complete the German catalogue, which currently covers 481 of 487 keys. | Check launcher and F10 round trips. Validate all UTF-8 catalogues, placeholders and the rendered audit without suppressing mismatches. |
| `crates/larp-recomp/src/check.rs` and `crates/larp-shader/tests/w5_gpu_structural.rs`, `find_tool` | One byte-offset test passed in isolation. The structural test searches for `dxc` literally on Windows. The four structural cases passed with the signed compiler available under that name. | Make the fixture deterministic and verify executable discovery on a fresh Windows checkout with `dxc.exe`. |
| `launcher/apps/larp-launcher/src/preflight.rs`, `pagefile_check`, `launch.rs`, `gui/smoke.rs` and the `home_quick_pill_toggles_the_beer_rr_combo_for_rtx_owners` test | Check the pagefile-warning fixture, isolate launcher locks, run the Steam-dependent smoke test on a dedicated host and inspect RR quick-control visibility. | Test both parallel and serial execution. Use simulated system states for preflight tests. Verify setup, Play, F10, close and restart with a disposable profile. |

Sixteen cases failed on both `68ca327` and the candidate with the same Agility DLLs. The byte-offset case passed serially on both builds. The DXC case passed separately once the compiler was discoverable. The missing corpus is a test dependency. The observed readback failures warrant investigation even though the game reached the world.

### Verify the final package under sustained load

1. Build `68ca327` and the candidate with the same compiler, profile, CPU flags, driver and runtime files. Keep the original application cache and saves untouched. Use independent copies of one cache snapshot for warm runs and an empty directory for cold runs.
2. Compare four combinations of original and updated code with original and selected settings. Record which settings the older binary actually understands. Isolate the `bakes` policy from existing switches. Alternate order for at least three matched pairs and report the spread, rejected runs and first-driver-run costs.
3. Hold output, HDR, RR, DLSS mode, Reflex, frame limit and weather fixed. Keep Frame Generation off. Use the same camera path, validate position and window focus, and separate transitions from moving intervals. Collect mean FPS, slowest 1% mean converted to FPS, p50/p95/p99, stalls over 33.3 and 50 ms, missed draws and PSO waits.
4. Run each build for 30–60 minutes. Compare private working set and commit at equal points on each lap, local and non-local GPU memory, cache churn, loading stalls and shutdown. A one-time working-set reduction cannot establish a leak fix.
5. Repeat full Debug Layer and DRED validation on the shipping binary. The earlier zero-error results apply to B14. Investigate warning IDs 820, 989 and 1356. Preserve pipeline blob isolation by adapter, driver and PIX state.

## P1 performance and image quality

| Area and starting points | Evidence and next decision | How to verify |
|---|---|---|
| RAM · `crates/larp-gpu/src/draw.rs`, `State::resolve_static_views`, `StaticViewPool` | The optional 64-entry pool reduced table capacity in diagnostic runs. Small pools created allocation churn. Evaluate it separately from compiler collection and avoid sharing live descriptors. | Measure active and idle sets, allocation volume, private working set, commit and p99. Include wraparound, list reset and concurrent reuse tests. |
| RAM · `apps/larp/src/main.rs`, `post_warmup_mimalloc_collect` and `pipeline/make.rs`, `CompileQueue::next` | Some compiler-owned memory stayed committed after warmup. Non-forcing collection is opt-in. Measure when the memory returns and whether new compilation requests wait. | Compare disabled and enabled with the same warm cache. Inspect worker completion, queue priority, load time and late stalls. Keep forced collection out of gameplay. |
| CPU and 1% lows · `apps/larp/src/subrender.rs`, `lpt_ema_slot` and `lpt_exec_task`, `hooks.rs`, `phase_subrender_task` and `sysdep_worker_wait` | Phase-cost estimates collide for distinct tasks. RT work often finishes last. Compare separate histories, then profile the longest task before changing worker counts. | Correlate phase spans with long frames. Capture scheduler switches and ready intervals where ETW is available. Thread totals alone cannot identify concurrent physical cores. |
| Presentation · `crates/larp-gpu/src/host.rs`, `pace_presents` and `Meter::report_second`, `reflex.rs` | One Reflex-off run was faster. Its end-to-end latency is unknown. Keep Boost in the current profile. | Compare identical workloads at fixed queue depth and record the time from simulation to completion. Use physical latency instrumentation for input-to-display claims. |
| Streaming · `crates/larp-hle/src/modules/dstorage/inflate_cache.rs`, `Miss::decode`, `crates/larp-gpu/src/mips.rs`, `Memory::for_read` and `parts_by_slice` | The smaller zlib cache can increase repeated decompression. Two-hit admission and adaptive mip read-buffer retention still need live comparisons. | Report bytes decoded, hits by request size, queue p99, CPU time, resident mip detail and camera return-path stalls. Compare CPU and GPU detiling byte for byte. |
| GPU and RT · `crates/larp-gpu/src/host/submit_batch.rs`, `rt.rs`, `pipeline/make.rs` | Late submission and first-use pipeline creation can leave the GPU waiting or skip draws. Distinguish application-cache hits from driver work. | Record queue timestamps, copy waits, draw omissions, pipeline creation time and DRED data. Recheck after a new binary and with a warm driver cache. |
| RR and temporal stability · `crates/larp-gpu/src/dlss.rs`, `dispatch_recorded`, `list/thin.rs`, `finish_rr_prefix`, `rrraw.rs`, `input_binding` and `snapshot_source_layout` | Deferred translation made more glass and water guides available. Some raw motion samples were non-finite at night. The reflection motion probe remains diagnostic. | Match camera, exposure and weather. Review wet roads, glass, signs, foliage, disocclusion and fast turns in consecutive frames. Check guide ownership, dimensions, motion conventions and finite values before wiring new inputs. |

## P2 compatibility and maintenance

- **Guest memory and layouts.** Extend `crates/larp-hle/src/modules/xmem.rs` around `XMemAllocatePhysicalPages`, `XMemMapPhysicalPages` and `XMemGetWorkingSetStatistics`. Test clustered mappings, aliases, failures and field sizes. Expand `xg.rs::suggested` coverage for unsupported resource classes with independent reference cases.
- **Metadata and allocator prototypes.** Profile `crates/larp-gpu/src/descriptor.rs` around `Views::shape`. Smaller index pages, alternative view-key layouts, direct heap construction and phase-cost remapping remain laboratory work. Verify full-capacity collisions, memory ordering and wall time before adoption.
- **Other systems.** Validate AMD hardware separately and gate vendor or Wine-specific changes. Test SDR, HDR, different aspect ratios, lower memory budgets and a CPU outside Zen 5. Treat Frame Generation as a separate presentation test and always disclose the underlying render rate.
- **Release identity.** Keep LMBplus package versions, update sources and checksums separate from upstream before offering downloadable builds. Audit all redistribution permissions and supply the matching source and notices. Keep local launch profiles, caches and proprietary dependencies outside the repository.

## Verification commands

Run these from a clean source checkout with the dependencies described in the [build instructions](README.md#build-from-source).

```powershell
cargo test --workspace --locked --no-fail-fast
cargo test --locked -p larp-gpu --lib -- legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory
cargo check --workspace --locked --features diagnostics
cargo build --release --locked -p larp
cargo test --manifest-path launcher/Cargo.toml --workspace --locked --no-fail-fast
```

Record the source revision, compiler, driver, runtime DLL versions, effective configuration and test exclusions. Keep diagnostic captures separate from scored performance runs.
