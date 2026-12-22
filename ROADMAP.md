# LMBplus roadmap

**Status on 22 December 2026** · [Project overview](README.md) · [Change history](CHANGELOG.md)

The local Zen 5 build reaches gameplay. The next milestone is a reproducible release candidate with a measured memory advantage, consistent tail latency and a documented compatibility boundary. Priority reflects the risk to that milestone.

## TODO

### Completed in P0

- [x] Fix the original engine and launcher regressions and record the [validation results and exclusions](#validation-record).
- [x] Add optional direct-command tracing and three graphics pipeline keys to the startup list. Verify that native Windows caches remain isolated by adapter, driver and PIX state.
- [x] Run the [short pipeline comparison](#first-use-pipeline-observations) and repeat the final three scenes. The local comparison included two extra keys learned during the control run.
- [x] Investigate the 160.48 ms frame and repeat both full routes with stable display state and foreground focus. See the [event timeline and results](#display-wake-and-frame-pacing). Capture a scheduler trace if the stall recurs.
- [x] Test the [three built-in PSOs](#three-built-in-psos) without the two local additions. Verify first-use readiness on D3D12 and compare two pairs of five-scene runs in opposite orders.
- [x] Run [short release validation](#short-release-validation) for F10, frame generation, RT captures and D3D12 warnings. Fix the overlay errors exposed by the direct queue test.
- [x] Trace warnings 820, 989 and 1356 and validate the [D3D12 fixes](#d3d12-warning-investigation) on the street and night route.
- [x] [Check the street and night mesh PSOs](#street-and-night-mesh-pipelines) from D3D12 validation and make all three available at first use with the measured cache.

### P1 measurements completed

- [x] [Trace remaining mesh omissions](docs/p1-performance.md#validating-the-startup-list). Check the canal material on the second lap, both night keys and their neighboring frames. Replay the requests on D3D12 and compare release builds with empty histories.
- [x] [Measure RAM and frame pacing](docs/p1-performance.md). Check table reuse, compiler collection, CPU scheduling, presentation latency, streaming, GPU and RT timing, and temporal reconstruction with controlled camera routes. Record residual risks and inconclusive results below.

### Next tasks in priority order

- [x] **P0 - Check the remaining D3D12 warnings.** The [follow-up](#follow-up-on-the-remaining-warnings) fixes the opaque black sRGB clear, attributes the remaining 1356 messages and repeats the checks with the release profile. Recheck 989 whenever the NVIDIA runtimes change.
- [x] **P1 follow-up - Check descriptor lifetimes.** [Queue completion and later copies](docs/p1-performance.md#descriptor-lifetime-follow-up) were traced for every reported slot outside T4 submissions. No early release was found.
- [ ] **P1 follow-up - Finish the performance boundary.** [Unfamiliar scenes, a restricted card budget, separate scheduling costs and guide stability](docs/p1-performance.md#performance-boundary-follow-up) are measured. Physical click-to-display latency needs external hardware, and sessions longer than about six minutes are untested. Do not widen the profile before both are checked.
- [ ] **P2 - Extend compatibility coverage.** Follow the [platform and packaging checks](#p2-compatibility-and-maintenance) before a wider release.

## P0 release blockers

### P0 regression status

The previous package used source revision `1b1ea32`. Its initial workspace logs recorded 5,866 passing, 18 failing and 179 ignored engine results, plus 637 passing, 5 failing and 2 ignored launcher results. Those totals include child-process summaries. The checks below refer to the P0 update.

| Item | Change and evidence | Still to check |
|---|---|---|
| 1. GPU readback | `capture.rs::rgba32_read_range` bounds single-slice reads. The 4 × 4 test buffer ended at byte 784 and the 48 × 40 buffer at byte 10,176. All seven alias cases and HUD-less PQ passed with Agility, Debug Layer and DRED. A short buffer is rejected before mapping. | Exercise additional non-32-bit diagnostic captures. |
| 2. RT ownership | `rt.rs::refit_note` skips registration when refits are disabled. The fixture now registers both owners, drops the cancelled recording and checks its tokens. The newer owner survives. The separate device-only heap detachment test also passed. | Compare reflections and shadow edges in aligned captures. The cancellation test gives no visual guarantee. |
| 3. Memory and live settings | `gut_uma.rs` tests fault in demand-zero pages before sampling. Clean full ranges copy zero bytes and later writes stay bounded. `hot_swap.rs` supplies deterministic world and frame state to the real controller. All five RR scales and delayed ACK checks passed. | First access can still populate pages. A partially covered edge page may still be recopied. Verify live FG transitions on a dedicated run. |
| 4. RR ABI | `pipeline/dual.rs` compared five original programs from the local cache with each of five keep masks. All 25 ABI checks passed, including the negative controls for changed inputs. | Keep the external corpus private and supply it when repeating the checks. |
| 5. Settings | `settings/extra.rs` and `layout.rs` expose the three FG camera tokens. Launcher persistence, F10 storage and restart tests passed. All ten catalogues have 492 matching keys and placeholder checks. The LF audit fixture matches the rendered bytes. | Check the physical F10 interaction during a manual game session. Scripted input disables the overlay. |
| 6. Recompiler and DXC | `larp-recomp/src/check.rs` serializes writers of the last-mismatch diagnostic. Offsets 37 and 5 passed. `w5_gpu_structural.rs::find_tool` finds the installed Windows SDK compiler. All five cases passed without a shim. | Repeat native tool discovery on another SDK installation. |
| 7. Launcher | Tests isolate pagefile plans, GPU identity, mock Steam state and launch locks. Independent test installations can run together. Overlapping launches in the same fixture still fail until the guard is dropped. | Test the real Steam integration separately. Keep the current user's client and library untouched during automated tests. |

### Validation record

The P0 engine workspace run recorded **5,880 passed, 6 failed and 179 ignored** using the same counting method as the baseline. All 18 original failures passed. Two other tests require the info-level FG writer and four require external shader inputs beyond the five RR programs. The first run inherited a warning-only log filter and started with just those five programs. Use `LARP_LOG=info` and an authorized local corpus when reproducing these checks. Totals for the first run remain separate from the reruns.

| Follow-up | Result |
|---|---|
| GPU library | 2,458 passed, 124 ignored after restoring the info-level writer. The 89-case Debug Layer subset passed and the one skipped heap test passed separately on the adapter. |
| External shader checks | After adding the required inputs, all 12 RR sibling tests passed. The two sun tests and the flat-table case passed in release mode. The slower duplicate debug rerun was stopped. All six initial failures from this P0 run passed separately. There was no second full engine run. |
| Menu and restart | 45 checks passed after adding the two-store F10 round trip. |
| Launcher workspace | 643 passed, 0 failed and 2 ignored in each full run, at four threads and one thread. |
| Local build | Standard and Zen 5 release builds, the diagnostics check, launcher release build, self-test and inventory passed. The Zen 5 package reached gameplay on the RTX 5090 and closed normally. The short validation session logged 4,788 warnings with ID 1356, 53 with ID 989 and 23 with ID 820. It logged zero Debug Layer errors and no device removal. |

The launcher totals include a nested child test. Counting only top-level summaries gives 5,768 passing and six failing cases for the engine and 642 passing cases for each launcher run. Ignored tests are outside the coverage totals.

### Short release validation

On the RTX 5090, the isolated overlay test with the Debug Layer initially reported 19 resource binding errors (538) and two transition errors (527). The atlas and glass textures now enter the combined shader read state used by the shared descriptor table. Matching the ten-bit tile's optimized clear to its transparent clear removed ten warnings (820) in this test. The final queue report contained zero errors and zero warnings. All 86 selected GPU tests and 72 UI tests passed.

- **Live controls.** Four F10 open/close cycles passed across three B33 sessions, including one at 2x. Win32 sent keys to the focused game. The settings inbox applied temporary FG requests. With Auto starting off, 2x required a restart. Starting with Auto at 2x or explicitly selecting native NGX allowed live changes. Each response was checked over 60 consecutive frames. A control without F10 also dropped to one presentation per frame for 1.74 s during startup (`paused_no_inputs`). Rendering continued. Physical input and clicking FG controls remain manual checks.
- **B34 retest.** The packaged Zen 5 build reached gameplay via the startup script, passed F10 and reproduced the Auto restart requirement. In a separate native NGX profile, enabling 2x took 116 ms and disabling it took 83 ms. F10 passed in both states. Both sessions exited normally with the Debug Layer and DRED enabled, zero validation errors and no device removal. The native run recorded 81 warnings with ID 989, including 27 near enabling FG and one near disabling it. The later investigation identified startup callers. Reset-specific calls were not traced.
- **RT images.** B31 and B33 produced 11 paired captures across four scenes at 3440 x 1440, with 2000 x 832 rendering, HDR and RR enabled and FG disabled. The wall shadow region had a mean absolute luma difference of 4.45/255 and the same mean edge strength (6.48). Water reached 10.62/255. Motion and lighting differ between runs. Still images cannot establish temporal stability or isolate RT.
- **Gameplay validation.** B33 completed five scenes with the Debug Layer and DRED, 4,350 moving frames, zero telemetry gaps, zero validation errors and no device removal. The archived B14 run used the same route with different settings. The rates below use moving frames only (4,406 on B14). Log timestamps approximate the source frame.

| ID | Total B14 / B33 | Per 1,000 moving frames B14 / B33 | Original investigation plan |
| --- | ---: | ---: | --- |
| 820 | 40 / 45 | 3.86 / 4.60 | Match optimized colors in `resource.rs` to actual colors in `barriers.rs::clear_range_cached` and its fallback. The gameplay mismatch differs from the missing overlay clear. |
| 989 | 53 / 53 | 0 / 0 | All occurred during the startup phase of these two route runs. Identify the caller of the legacy feature query before changing the fallback in `feature_support.rs::check`. |
| 1356 | 8,234 / 6,098 | 466.41 / 503.22 | Trace barrier-only lists from `host.rs::prelude` through submission. Preserve synchronization and queue ordering. |

### D3D12 warning investigation

The two-scene check ran on the RTX 5090 with the Debug Layer and DRED, the same control inputs, profile and initial cache, 3440 x 1440 output, 2000 x 832 rendering, RR on and FG off. Counts cover each whole session, including loading. The first two builds used temporary call stack instrumentation. Frame counts cover camera motion only. All six runs reached both scenes and exited normally without device removal, validation errors or gaps in moving-frame telemetry.

| Build | Moving frames | 820 | 989 | 1356 |
| --- | ---: | ---: | ---: | ---: |
| Baseline with tracing | 1,963 | 33 | 53 | 5,981 |
| Versioned allocator queries with tracing | 2,038 | 33 | 48 | 6,131 |
| Zero initialization and single replay removal | 1,993 | 4 | 39 | 32 |
| Final candidate, including groups of replayed waits | 1,949 | 1 | 39 | 18 |
| RC1 source, direct command tracing | 1,990 | 32 | 44 | 6,140 |
| Final candidate, direct command tracing | 2,053 | 4 | 39 | 18 |

- **820.** In the traced baseline, 30 warnings came from zeroing placed render targets and three from title clears. `placedrt.rs` now copies zeros from the shared 8 MiB buffer when the optimized color has nonzero channels. The original RTV clear remains available if the buffer cannot be obtained. A hardware test checked 33 cases, including arrays, mip chains and a target spanning two copies. Its separate test fills intentionally use different colors. The initialization check isolates messages from these later writes.
- **989.** Five calls in `D3D12MA::AllocatorPimpl::Init` used legacy feature checks with older build headers. They now use `feature_support.rs` to query the runtime. In the traced retest all 48 remaining calls were inside NVIDIA DLLs (38 RR, nine SR and one FG). Library activity varied between sessions. Only the five allocator calls are directly attributable to the fix.
- **1356.** The graphics path skips a submission's command lists only if they consist entirely of synthetic global waits with no other work or instrumentation. Queue waits and signals still run. The decision uses the [ExecuteCommandLists scope defined by Microsoft](https://microsoft.github.io/DirectX-Specs/d3d/D3D12EnhancedBarriers.html). The moving sections logged 805 warnings on the first baseline and zero in both final candidate sessions.

The last two runs used `LARP_TRACE_DIRECT_DROPS=1` without stack instrumentation. Warnings across the three IDs fell from 6,216 to 61 (99.02% fewer). During camera motion, ID 1356 fell from 819 to zero. RC1 skipped one mesh command at night (`8f0f8ded`). The candidate skipped six on the daytime street (`7b3dc0e7` twice and `ea51693b` four times). All seven had reason `being_made`. The differing keys and a single pair leave the cause of the increase unresolved. The first run of the final candidate recorded nine omissions in motion. The intermediate single-wait version recorded 52 during a transition and none in motion. Direct command omissions are tracked separately from validation messages and missed benchmark frames.

The checks used optimized x64 development builds with validation enabled. They do not measure release FPS, long-session stability, or the effect on other adapters. No validation messages were suppressed.

### Follow-up on the remaining warnings

These checks used driver 621.47 and the same RTX 5090.

- **820.** The title clears sRGB targets through a linear view, so the view format differs from the format of the optimized clear value. `list.rs::clear_rtv` now uses the sRGB view when the requested and optimized colors are both exactly opaque black, whose stored bytes are identical in both formats. Every other color keeps the title's view. In a hardware test the linear view raised 820, the sRGB view raised nothing and both stored the same bytes. The short gameplay route raised no 820 on either the baseline or the candidate, so gameplay does not demonstrate this fix.
- **1356.** One session with an instrumented build logged 51 messages. By log order and time, 46 followed a submission holding one synthetic global wait and one prelude list, and five followed a single title list. The prelude and title lists carry layout transitions and must run. Removing only the wait would leave the message in place. Most messages come in a burst of about a second when the camera is first placed. The text describes an optimization hint. Submission is unchanged. When a queue is waiting on a fence, the runtime reports the message later from its own worker thread, so a call stack or a message count around `ExecuteCommandLists` misses most of them.
- **989.** Release runs logged 18 messages on both the baseline and the candidate. The callers were not traced again. The earlier trace placed the remaining calls inside NVIDIA DLLs.
- **Release profile.** The Zen 5 candidate completed the short route with the Debug Layer and DRED: 18 messages with ID 989, 43 with 1356, none with 820, no errors and no missed direct commands. The baseline logged 18, 44 and none.
- **Cost of copying zeros.** Median time to initialize a target on an idle GPU, view clear against copied zeros: 47 and 77 µs at 512 × 512, 58 and 89 µs at 3440 × 1440, 67 and 102 µs at 3840 × 2160, 107 and 156 µs for four 3840 × 2160 slices. The extra 30 to 49 µs applies once per target creation.

### Street and night mesh pipelines

The two runs with direct command tracing requested different pipelines. The RC1 history included only `8f0f8ded` of the three. The D3D12 candidate requested only `7b3dc0e7` and `ea51693b`. This comparison alone cannot establish a regression from the D3D12 changes.

The starting cache contained the recipes and device-specific blobs for all three keys. None was in the prior draw history or the built-in list. Warmup could skip creating live graphics pipelines. On first use, `pipeline/make.rs::ready` exhausted the shared 1 ms frame budget while creation was still in progress. This accounts for multiple mesh omissions per PSO.

| Key prefix | Original mesh omissions | First request before / after |
| --- | ---: | --- |
| `7b3dc0e7` | 2 in street frame 300 | unavailable / ready |
| `ea51693b` | 4 in street frames 351 and 353 | unavailable / ready |
| `8f0f8ded` | 1 in night frame 854 | unavailable / ready |

A local RTX 5090 D3D12 test used copies of the same cache and held the previous list constant. It checked the three keys independently. A second test replayed the six street lookups with approximate trace timing and added the night lookup separately. Across three pairs, the previous list served 18 of 21 requests (7, 7, 4) and the new list served all 21 (7, 7, 7). The driver cache was shared. The test exercised pipeline lookups in isolation. The Debug Layer reported zero errors.

The new list increased resident graphics pipelines from 3,215 to 3,218. The follow-up street and night route recorded 1,954 moving frames with no direct omissions or validation errors. The draw history contained none of the three targets, so only the isolated checks verified their readiness. The wait budget, low-memory guard and native blob scoping are unchanged. The keys alone cannot supply absent recipes or shaders. The tests do not establish an FPS benefit or eliminate omissions for unseen pipelines.

### Deferred checks

The short PSO comparison is complete. The full baseline comparison and sustained-load checks below remain open.

1. Build `68ca327` and the candidate with the same compiler, profile, CPU flags, driver and runtime files. Keep the original application cache and saves untouched. Use independent copies of one cache snapshot for warm runs and an empty directory for cold runs.
2. Compare four combinations of original and updated code with original and selected settings. Record which settings the older binary actually understands. Isolate the `bakes` policy from existing switches. Alternate order for at least three matched pairs and report the spread, rejected runs and first-driver-run costs.
3. Hold output, HDR, RR, DLSS mode, Reflex, frame limit and weather fixed. Keep Frame Generation off. Use the same camera path, validate position and window focus, and separate transitions from moving intervals. Collect mean FPS, slowest 1% mean converted to FPS, p50/p95/p99, stalls over 33.3 and 50 ms, missed draws and PSO waits.
4. Run each build for 30–60 minutes. Compare private working set and commit at equal points on each lap, local and non-local GPU memory, cache churn, loading stalls and shutdown. A one-time working-set reduction cannot establish a leak fix.
5. Extend Debug Layer and DRED coverage to a sustained run with multiple scenes. Repeat the five-scene warning analysis after any changes. Preserve pipeline blob isolation by adapter, driver and PIX state.
6. **Deferred by request.** Trace the remaining 1% low difference. After the [idle desktop repeat](#idle-desktop-repeat), capture CPU scheduling and GPU queues on the street and night sections. Match gameplay requests for `52612…8f76` and `d20e0…32ef` within each pair before attributing the difference to residency.

## P1 performance and image quality

The [22 December P1 measurements](docs/p1-performance.md) supersede the earlier comparisons below for the current profile. With an empty history, the worst first-run interval was 376.37 ms on the baseline, 26.80 ms with 95 additions and 33.71 ms with the final 96. In three pairs with the 95 additions and a learned history, private working set fell by 392 MiB on average. Base FPS moved from 54.57 to 54.54 and 1% low from 41.06 to 40.92. Use [the remaining work table](#remaining-work) for current priorities.

### First-use pipeline observations

On the RTX 5090, two runs of the same Zen 5 executable used separate copies of the initial cache. Both used the same three laps of five scripted scenes at 3440 by 1440, with HDR and RR enabled and frame generation off. A reconstructed the previous startup set. B added three shipped keys and two locally learned keys. The latter two remain local. The driver cache could carry over from A to B.

| Metric | A | B |
|---|---:|---:|
| Resident graphics PSOs after warmup | 3,212 | 3,217 |
| Direct commands omitted in measured scenes | 24 | 1 |
| Direct commands omitted including transitions | 25 | 1 |
| Total pipeline waits in measured scenes | 22.81 ms | 12.42 ms |
| Average FPS | 54.44 | 54.22 |
| 1% low | 41.00 | 37.36 |
| Frame time p99 | 23.39 ms | 23.56 ms |
| Mean private working set across the route | 10,845 MiB | 10,782 MiB |

All observed omissions were mesh dispatches waiting for a pipeline. The same position-only pipeline was requested in both runs and missed three commands in A and zero in B. Different objects appeared on the route. The history file cannot establish whether the two locally seeded pipelines were requested again. These measurements do not isolate the effect of the three shipped keys or establish an FPS improvement.

Two earlier frame intervals are missing from the B time series, with no change in the cumulative drop counter across that gap. Verify comparable requests in both runs before expanding the list. Start with `draw.rs` (`note_dropped`), `pipeline/make.rs` (`ready`, `keep_for_draws`) and `pipeline/created.rs` (`note_drawn`).

The targeted rerun covered night, the green area and the return to the city with the window in the foreground. All 2,695 measured frames were recorded, with zero direct omissions. The longest frame in the green area took 28.19 ms. The rerun did not reproduce the stall and omitted the first two laps.

For the PSO update, 78 game-library tests and 2,459 GPU-library tests passed with the local shader corpus and info logging. The GPU suite skipped 124 cases. The separate Debug Layer subset passed 89 tests with one ignored, and all 11 selected hardware cases passed. These suites overlap.

### Three built-in PSOs

The same Zen 5 executable ran one five-scene lap per trial in A1, B1, B2, A2 order. A used the previous startup list. B added only the three shipped keys. All four application cache copies had identical initial file hashes. Neither local addition was present. The driver cache was shared. Focus and display state stayed stable throughout the routes, with no gaps in the 15,792 measured frames.

| Trial | Resident graphics PSOs | Warmup end (s) | Gameplay (s) | Mean private working set (MiB) | FPS | 1% low | p99 (ms) | Target / other omissions |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A1 | 3,212 | 11.31 | 21.12 | 10,267 | 54.17 | 41.16 | 23.46 | 2 / 0 |
| B1 | 3,215 | 10.94 | 20.58 | 10,513 | 54.46 | 39.43 | 23.55 | 0 / 1 |
| B2 | 3,215 | 11.06 | 20.66 | 10,465 | 54.46 | 40.54 | 23.63 | 0 / 3 |
| A2 | 3,212 | 10.97 | 20.56 | 10,469 | 55.11 | 41.29 | 23.08 | 0 / 0 |

**Confirmed readiness.** A separate local D3D12 test used the same three cached recipes and shaders in each process. After `Pending::make`, B had all three pipelines ready and A had none. The first `make::ready` call succeeded for each key in B and returned no pipeline for each in A. All subsequent requests after compilation succeeded. The Debug Layer reported no errors in either test. This checks availability before drawing. The four gameplay runs used the performance executable.

**Gameplay coverage.** The draw history recorded `06ba6…0679` in A1 and B1. A1 omitted two mesh commands in one frame for this key and B1 omitted zero. Only A1 requested `d20e0…32ef`, without omissions. None requested `52612…8f76`. B2 and A2 requested none of the three. An unused key provides no evidence of prevented omissions.

**Preliminary timing.** Mean 1% low fell from 41.23 to 39.99 FPS. Neither B run recorded pipeline waits or omissions in its slowest 1% of frames. Other desktop activity was possible and one-second system samples cannot resolve brief contention. Scene content varied. These runs establish neither an FPS gain nor the cause of the lower 1% lows. Keep the three entries pending a matched follow-up.

### Idle desktop repeat

The same A1, B1, B2, A2 sequence used fresh copies of the original application cache. All four runs held foreground focus and display state, with 15,770 measured frames and no gaps. Estimated CPU use outside the game fell from about 4.3% to 2.8% of system capacity.

| Metric | A1 | B1 | B2 | A2 |
|---|---:|---:|---:|---:|
| 1% low (FPS) | 41.23 | 40.46 | 40.32 | 41.07 |
| Mean FPS | 54.48 | 54.51 | 54.72 | 54.52 |
| Frame time p99 (ms) | 23.27 | 23.72 | 23.35 | 23.48 |
| Worst frame (ms) | 27.94 | 27.49 | 29.11 | 26.55 |

The 1% low deficit in B narrowed from 1.24 FPS to 0.77 FPS (1.86%, calculated before rounding). It persisted in both orders. None of the slowest 40 frames in each run recorded pending pipelines, additional pipeline wait or direct omissions. Only B1 and A2 requested `d20e0…32ef`, in separate pairs. The other two keys went unused.

The street and night sections had lower 1% lows in both B runs. The green section changed direction between pairs. Restricting the comparison to matching camera steps reduced the gap to 0.16–0.53 FPS depending on how repeated steps were counted. This subset can exclude stalls that skip steps. Keep the full runs as the primary result. The cause remains open.

### Display wake and frame pacing

The 160.48 ms interval in scene 14 of the original B run ended about 2 ms after Windows recorded an input wake (Kernel-Power 566). Audio event 179 reported the display on about 23 ms later. Audio device changes continued until about 778 ms after presentation. No pipeline was pending and neither pipeline waits nor direct omissions increased across the 34 presentations in that interval. Foreground focus returned 6.53 seconds after the long frame.

The repeat used the same executable, route and settings with fresh copies of the initial application cache, in B then A order. Both runs stayed in the foreground with no display transitions or missing samples. Metrics cover all recorded frames in the 15 measured scenes, excluding transitions.

| Repeat | Frames | Mean FPS | 1% low (FPS) | p99 (ms) | Worst (ms) | Direct omissions |
|---|---:|---:|---:|---:|---:|---:|
| A, previous list | 12,029 | 54.62 | 41.45 | 23.20 | 30.91 | 40 |
| B, five extra keys | 11,965 | 54.77 | 41.55 | 23.19 | 26.83 | 0 |

The omission counter rose in 18 frames in A. None of those frames or their two nearest presentations on either side fell in the slowest 1%. This comparison does not assess missing geometry.

At camera step 87 in scene 14, B took 19.19 ms on the repeat. The timing points to a display wake as the likely trigger. The exact blocking operation remains unknown. The repeat did not reproduce the original 1% low loss. A single pair with variable scene content and a shared driver cache cannot isolate the effect of the five keys.

Use the optional [Windows display guard](tools/frame-report/README.md#check-display-state-before-a-windows-benchmark) and verify foreground focus separately. Keep runs with transitions for diagnosis. If the stall returns, capture ETW thread scheduling, GPU queues, DPC and audio activity against the presentation timestamps before changing the renderer.

### Remaining work

The [P1 report](docs/p1-performance.md) separates startup, repeated runs, diagnostic observations and visual checks. These are the next decisions after those measurements.

| Area and starting points | Result | Next check |
|---|---|---|
| RAM · `crates/larp-gpu/src/draw.rs`, `State::resolve_static_views`, `StaticViewPool` | Reuse of empty CPU tables reduced allocation volume. The 64-table limit is local. Wrap, reset, overflow and concurrent reuse tests passed. | Stress varied content for longer periods. Correlate private commit, working set and table capacity with p99. Keep all live handles list-local. |
| Descriptor lifetime · `shows.rs::gone`, `descriptor/host.rs::HostHeap::release`, `descriptor/stage.rs::static_view_cpu` | Four audited runs classified 4,185 reported slots. The 3,310 list slots had passed their queue fence before release and the other 875 were CPU shadow entries. No copy read a released or destroyed source. | T4 submissions are excluded from the completion sample. Add them before relying on the audit for that path. |
| Card budget and guides · `cardmem.rs::share_pool`, `rrtitle.rs::startup_backend` | A budget under 10,240 MB turns on shared alias memory, which disables the raw reflection guides. With sharing forced off, a 10,000 MB budget kept the guides and the frame rate and used about 11.2 GB. | Decide whether smaller cards should keep the guides or the memory saving, and tell the user which one is active. |
| Compiler memory · `apps/larp/src/main.rs::post_warmup_mimalloc_collect` and `pipeline/make.rs::CompileQueue::next` | All 15 worker callbacks completed in the idle window. The cleanup run did not isolate a persistent benefit. | Leave collection opt-in. Repeat with pressure on both queues and measure waiting requests arriving during a callback. |
| CPU · `apps/larp/src/subrender.rs::lpt_ema_slot`, `lpt_exec_task`, `hooks.rs::phase_subrender_task` and `sysdep_worker_wait` | Separate estimates corrected collisions. Worker finish times were more dispersed on slow frames. | Profile phases 78 and 25 at `bvh::build`, `rt::record_jobs`, `list::execute_indirect` and `State::bind_stages`. Capture ETW ready intervals and context switches with the required privileges. |
| Presentation · `host.rs::pace_presents`, `Meter::report_second`, `reflex.rs` | Disabling Reflex improved throughput in a short comparison and lengthened the simulation-to-GPU interval. Boost remains the primary profile. | Test physical click-to-display latency. Repeat asynchronous marker validation on a driver that accepts them. |
| Streaming · `crates/larp-hle/src/modules/dstorage/inflate_cache.rs::Miss::decode`, `crates/larp-gpu/src/mips.rs::Memory::for_read` and `parts_by_slice` | Two-hit admission and earlier trimming remain opt-in. Both GPU detiling paths matched the CPU reference. | Repeat one change at a time on a longer return path. Check decode time, queue p99 and published detail per request size before changing retention. |
| GPU and RT · `host/submit_batch.rs`, `rt.rs`, `draw.rs::note_dropped`, `pipeline/make.rs` | Late submission dominated list gaps. The enlarged list helped first use on the test route. Two indexed recipes were absent from the older cache. | Test unfamiliar routes and a new driver with existing native cache boundaries. Separate missing recipes from slow creation and collect DRED on any removal. |
| RR and motion · `dlss.rs::dispatch_recorded`, `list/thin.rs::finish_rr_prefix`, `rrraw.rs::input_binding` and `snapshot_source_layout` | More complete guide coverage with deferred lists did not establish better temporal stability. | Recheck the street turn around steps 293–294 and the mismatched stamp on the turn at step 93. Verify layouts, reset state, occlusion, vectors and exposure before extending RR inputs. |

## P2 compatibility and maintenance

- **Guest memory and layouts.** Extend `crates/larp-hle/src/modules/xmem.rs` around `XMemAllocatePhysicalPages`, `XMemMapPhysicalPages` and `XMemGetWorkingSetStatistics`. Test clustered mappings, aliases, failures and field sizes. Expand `xg.rs::suggested` coverage for unsupported resource classes with independent reference cases.
- **Metadata and allocator prototypes.** Profile `crates/larp-gpu/src/descriptor.rs` around `Views::shape`. Smaller index pages, alternative view-key layouts, direct heap construction and phase-cost remapping remain laboratory work. Verify full-capacity collisions, memory ordering and wall time before adoption.
- **Other systems.** Validate AMD hardware separately and gate vendor or Wine-specific changes. Test SDR, HDR, different aspect ratios, lower memory budgets and a CPU outside Zen 5. Treat Frame Generation as a separate presentation test and always disclose the underlying render rate.
- **Release identity.** Keep LMBplus package versions, update sources and checksums separate from upstream before offering downloadable builds. Audit all redistribution permissions and supply the matching source and notices. Keep local launch profiles, caches and proprietary dependencies outside the repository.

## Verification commands

Run these from a clean source checkout with the dependencies described in the [build instructions](README.md#build-from-source). Set `LARP_CORPUS_DXBC_DIR` to an authorized directory of original, hash-named DXBC inputs outside Git. Supplying only the five programs used in `pipeline::dual` leaves other corpus tests without their inputs. Place matching Agility and SDK Layers DLLs next to the GPU test binary under `D3D12/`. Run the Debug Layer subset in a separate shell with `LARP_D3D12_DEBUG=1` and `LARP_D3D12_DRED=1`.

```powershell
$env:LARP_LOG = 'info'
cargo test --workspace --locked --no-fail-fast -- --test-threads=2
cargo test --locked -p larp-gpu --lib -- legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory
cargo check --workspace --locked --features diagnostics
cargo build --release --locked -p larp
cargo test --manifest-path launcher/Cargo.toml --workspace --locked --no-fail-fast -- --test-threads=4
cargo test --manifest-path launcher/Cargo.toml --workspace --locked --no-fail-fast -- --test-threads=1
```

Record the source revision, compiler, driver, runtime DLL versions, effective configuration and test exclusions. Keep diagnostic captures separate from scored performance runs.
