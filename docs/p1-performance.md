# P1 rendering and memory measurements

The goals are to keep required draw commands visible, reduce process memory and improve the slowest frames. This document distinguishes first-use behavior from steady gameplay. The measurements cover one Windows machine.

## Test conditions

| Item | Value |
|---|---|
| Hardware | GeForce RTX 5090, driver 621.47, Ryzen 7 9800X3D, 64 GiB RAM |
| Baseline / candidate | `bb6ee5e` / `ca608e5`, both with the Zen 5 release profile |
| Output | 3440 × 1440, HDR, 120 FPS limit, VSync off, frame generation off |
| Render input | DLSS Balanced and Ray Reconstruction, 2000 × 832, raw reflection guides, Reflex Boost unless specified |
| Application cache | Independent, hash-checked copies of the same shader, recipe and native pipeline cache |
| Driver cache | Shared across runs. Each new executable can still incur driver compilation work. No cache purge or driver profile changes. |
| Route | Fixed 20 ms camera steps, 56° field of view, scripted weather and clock. Canal, city street, rainy night, vegetation and a city return. The eight-scene route revisits the first three locations. The test window remained in focus and both display power notifications stayed off during the matched runs. |

Average FPS is the number of recorded moving-camera frames divided by their total duration. The 1% low is 1000 divided by the mean duration in milliseconds of the slowest 1% of frames, rounding the count up. p99 uses the nearest rank. Loading, settling and transitions are excluded from these frame statistics. Session command counts include transitions. Private working set and private commit are route means in MiB, including transitions. A sum of CPU waits can exceed a frame's wall time when several threads wait together.

An empty history clears only the draw, quad and compute histories on the test copy. Recipes and shader data are required for prewarming. A draw-history key identifies a pipeline in the application. The native driver blob name is a separate identifier. Windows cache scoping by adapter, driver and PIX state stays intact.

## Matched gameplay runs

P1 reduced private working set in all three pairs. The mean reduction was **392 MiB (3.77%)**, with private commit down 287 MiB. DXGI reported 85 MiB more local and 92 MiB more nonlocal memory on average. These counters have different scopes and cannot be added to the process totals. The reference profile retains the 64-table limit for this system. No global pool default changed.

**The clearest frame-time improvement was at first use.** On the eight-scene route with empty history, the first-run worst interval was 376.37 ms in the baseline, 26.80 ms with the first 95 additions and 33.71 ms on the final build. The [startup comparison](#first-use) includes both first launches and repeats. The matched runs below use a learned history. They show similar average throughput, a slightly lower 1% low and a slightly shorter p99. The mean worst frame increased by 0.87 ms. Neither version exceeded 33.3 ms during camera motion in these six runs.

A is the pre-P1 build. B is the 95-key P1 candidate at `ca608e5` with `LARP_STATIC_VIEW_POOL=64`. Both retain previously drawn pipelines and baking pipelines, shed reloadable DXIL, and limit the inflate cache to 384 MiB. The [final single-key change](#final-night-mesh-check) has a separate verification. The profile files differ only in the table pool. Run order was A1, B1, B2, A2, A3, B3. Each pair used fresh copies of the same 21 cache files. The brackets show observed ranges. The differences use unrounded inputs. Three pairs on a single route are insufficient to establish a small sustained FPS gain or loss.

| Measurement | Before, mean [range] | P1, mean [range] | Mean paired difference | Change |
|---|---:|---:|---:|---:|
| Private working set (MiB) | 10,401 [10,374–10,435] | 10,009 [9,958–10,055] | -392 | -3.77% |
| Private commit (MiB) | 28,311 [28,202–28,429] | 28,024 [27,970–28,129] | -287 | -1.01% |
| Local DXGI usage (MiB) | 13,592 [13,476–13,703] | 13,677 [13,617–13,730] | +85 | +0.63% |
| Nonlocal DXGI usage (MiB) | 961 [949–972] | 1,054 [978–1,114] | +92 | +9.59% |
| Base FPS | 54.57 [54.48–54.68] | 54.54 [54.44–54.59] | -0.03 | -0.06% |
| 1% low (FPS) | 41.06 [41.01–41.09] | 40.92 [40.70–41.28] | -0.14 | -0.33% |
| p50 (ms) | 18.16 [18.13–18.21] | 18.18 [18.17–18.19] | +0.02 | +0.09% |
| p95 (ms) | 21.55 [21.41–21.67] | 21.59 [21.43–21.75] | +0.03 | +0.15% |
| p99 (ms) | 23.41 [23.32–23.53] | 23.30 [23.12–23.40] | -0.10 | -0.45% |
| Longest interval (ms) | 27.39 [26.94–28.23] | 28.26 [28.15–28.43] | +0.87 | +3.18% |
| Return p99 (ms) | 22.52 [22.09–23.01] | 21.81 [21.58–22.15] | -0.72 | -3.19% |
| Over 33.3 ms per minute | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | +0.00 | — |
| Over 50 ms per minute | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | +0.00 | — |
| CPU time per second (s) | 10.14 [10.06–10.25] | 10.19 [10.13–10.25] | +0.05 | +0.50% |
| GPU utilization (%) | 76.92 [76.46–77.72] | 77.23 [76.92–77.74] | +0.32 | +0.41% |
| PSO wait sum (ms) | 2.41 [0.21–4.96] | 3.48 [0.00–8.38] | +1.07 | +44.67% |
| Omissions in motion | 2.00 [0.00–5.00] | 2.67 [0.00–8.00] | +0.67 | — |
| Session omissions | 2.00 [0.00–5.00] | 2.67 [0.00–8.00] | +0.67 | — |
| Session mesh omissions | 2.00 [0.00–5.00] | 2.67 [0.00–8.00] | +0.67 | — |
| Warmup complete (s) | 11.47 [10.63–13.14] | 10.82 [10.71–10.88] | -0.65 | -5.69% |
| World entry (s) | 21.82 [20.66–23.74] | 20.87 [20.74–21.01] | -0.95 | -4.36% |

| Run | Frames | FPS | 1% low | p99 (ms) | Max (ms) | Private WS (MiB) | Commit (MiB) | Omissions in motion / session |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A1 | 3937 | 54.48 | 41.01 | 23.38 | 27.00 | 10,435 | 28,202 | 1 / 1 |
| B1 | 3950 | 54.44 | 40.79 | 23.39 | 28.43 | 10,015 | 27,970 | 0 / 0 |
| A2 | 3960 | 54.68 | 41.08 | 23.32 | 26.94 | 10,395 | 28,304 | 0 / 0 |
| B2 | 3970 | 54.59 | 41.28 | 23.12 | 28.15 | 10,055 | 28,129 | 8 / 8 |
| A3 | 3950 | 54.56 | 41.09 | 23.53 | 28.23 | 10,374 | 28,429 | 5 / 5 |
| B3 | 3974 | 54.59 | 40.70 | 23.40 | 28.21 | 9,958 | 27,974 | 0 / 0 |

The private working set differences were −421, −340 and −416 MiB. The 1% low differences were −0.22, +0.20 and −0.39 FPS. Those changes do not demonstrate a sustained gain from enabling the pool. CPU time per second sums the process's thread time. It does not identify physical cores.

The six sessions missed **six mesh commands in A and eight in B**. A1 missed `22946a27…` on the canal at step 116. B2 and A3 both encountered a new night variant, `53923417…`, outside the starting history. The former missed eight commands at steps 919–920 and the latter five at 1020–1021. The other three runs missed none. No B run in this group drew the three original targets. The separate first-use tests and the release runs where those targets did appear are important for interpreting these totals.

### Higher-throughput profile

One additional P1 run with Reflex off and two native buffers recorded 61.65 FPS, 45.46 FPS for the 1% low, 20.78 ms p99 and zero missed commands. Average CPU usage rose to 12.23 seconds per second. The draw history included both original night variants for the first time in this group. The two second-candidate runs with empty histories used the original canal variant without reporting an omission for it. These observations supplement the controlled replay. The higher-throughput profile is optional because the [latency comparison](#presentation-and-latency) showed a longer interval to GPU completion.

## First use

The canal return and night street traces placed three missing mesh pipelines in adjacent frame windows. Two local D3D12 replay pairs used the same cached recipes in opposite orders. None of the three were ready before the first request with the old list. All three were ready with the additions. On a replay of 26 requests with a 1 ms wait budget, the old list served 0 and 22 requests. The expanded list served 26 in each order. The Debug Layer reported no errors. Replay only checks availability.

The first candidate also added 68 recipes seen on both control runs and associated with omissions on at least one. After the first candidate, two street stalls remained despite no omitted commands in those frames. A local replay matched driver creation records to the application's history keys. Eleven blocking shadow pipelines were requested across all four runs. Their driver calls exceeded 100 ms on at least one first start, at camera steps where both first starts had long frames and pipeline waits. A second candidate moved those eleven creations into warmup and covered three additional repeated misses. All fourteen were ready before their first request in an isolated D3D12 test.

| Build and cache state | Resident graphics PSOs | Warmup end (s) | Motion omissions | Session omissions | Session mesh | Motion waits (ms) | FPS | 1% low | p99 (ms) | Worst (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Baseline, first | 2182 | 26.23 | 238 | 2278 | 1730 | 2031.07 | 54.56 | 23.14 | 23.30 | 376.37 |
| First candidate, first | 2252 | 26.42 | 7 | 7 | 4 | 2025.95 | 54.50 | 23.80 | 23.27 | 508.04 |
| Second candidate, first | 2266 | 26.59 | 4 | 4 | 4 | 386.03 | 55.30 | 36.95 | 22.93 | 120.46 |
| Baseline, repeat | 2182 | 10.81 | 50 | 137 | 95 | 129.97 | 55.28 | 41.74 | 23.00 | 27.00 |
| First candidate, repeat | 2252 | 10.64 | 0 | 97 | 1 | 89.90 | 55.36 | 42.12 | 22.74 | 26.32 |
| Second candidate, repeat | 2266 | 10.64 | 6 | 8 | 4 | 119.35 | 55.43 | 42.05 | 22.78 | 27.10 |

Each executable ran first, then again with fresh empty histories. All six runs had foreground focus, stable display state and continuous frame records. Driver state and visible vehicles or characters can change with run order. The selected keys came from these routes. The observed FPS differences cannot establish a general speedup.

At street steps 137–143 and 329–343, the worst intervals in the first candidate were 508.04 and 350.60 ms. In the second candidate they fell to 21.56 and 24.16 ms. All eleven slow native creations were logged during warmup on the second candidate's first start. None of the eleven were logged as slow during gameplay. Step 456 in the vegetation scene still took 120.46 ms.

Two newly encountered indexed variants accounted for 87 omissions in the night transition of the first candidate's repeat. Neither recipe was present in the starting cache. A prewarm list alone cannot create a missing recipe. Counts do not establish how many pixels or visible objects were affected.

### Validating the startup list

The three original traces cover the canal character material at steps 490 and 395–396 (`22946a27…`) and two night variants at steps 440 and 522–529 (`0ec4e1a2…` and `b16c285c…`). Each omission occurred while its pipeline was being made. The windows span two presentations on either side. The two night keys did not appear on every replay. The controlled D3D12 request test above is the direct coverage check for rare variants.

The next revision added six recurring omissions and the blocking pipeline at vegetation step 456. Seven requests that were previously unavailable were ready on the D3D12 replay. With empty history it recorded 55.03 FPS, a 38.80 FPS 1% low, a 68.51 ms maximum interval and one mesh omission. An opt-in trace then identified waits of 52.87, 30.62 and 56.71 ms at street steps 108, 298 and 300. Earlier runs had shown stalls within one step of these locations. All three pipelines were ready before first use after adding their keys.

This candidate contains **2,504 graphics keys**, up from 2,409. The 283 quad keys and the original draw wait budget are unchanged. Loading more existing recipes at startup can cost extra work even if a particular run never draws those objects.

| 95 added keys, eight scenes | Resident graphics PSOs | Warmup end (s) | Motion omissions | Session omissions | Session mesh | Motion waits (ms) | FPS | 1% low | p99 (ms) | Worst (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Empty history, first | 2,276 | 27.20 | 0 | 0 | 0 | 135.47 | 55.13 | 41.68 | 22.90 | 26.80 |
| Empty history, repeat | 2,276 | 10.57 | 0 | 84 | 0 | 95.36 | 55.41 | 42.41 | 22.78 | 26.32 |
| Learned history, separate run | 3,238 | 12.77 | 22 | 22 | 22 | 19.29 | 54.95 | 41.42 | 22.96 | 33.10 |

Only the first two rows use the same starting files as the empty-history baseline. That baseline missed 2,278 commands on first use and 137 on repeat. The 95 additions covered all 2,278 first-run omissions and 135 of 137 on repeat. Both runs with 95 added keys and empty histories actually used 84 and 87 of the 95 additions. No added key was reported missing. The worst frame in the two previously slow street windows (steps 106–110 and 294–301) fell from 68.51 and 66.84 ms in the preceding revision to 26.18 and 20.41 ms on first use. Neither empty-history run in this pair logged an individual blocking wait of at least 8 ms during camera motion.

On first use the application reported 4,869 pipelines loaded with native blobs before the change and 4,963 after it. Both reported zero created without blobs at warmup. The driver still logged 893 and 942 slow creations during warmup, and 45 and 19 in motion. An application cache hit cannot guarantee quick driver work. The increase from 2,182 to 2,276 resident graphics PSOs also has a memory cost.

All 84 omissions on repeat were indexed draws at the transition into the rainy night (71 and 13 for two keys). Neither recipe was present in the starting cache. A separate local D3D12 replay prepared 0/2 with the earlier snapshot and 2/2 with one containing both recipes. On the route with that learned cache, neither indexed omission recurred. Two different night mesh variants then accounted for 21 and 1 omissions at steps 279–289 and 794. The first was already on the built-in list. A clean session covers only the objects present in that run.

The follow-up D3D12 replay distinguished two causes. The earlier snapshot had no recipe for `f5755891…`. It had a recipe for `7ee88f50…` but the retention policy did not select it. With the newer snapshot all four requested pipelines, including the two indexed variants, were ready before use. The Debug Layer reported no errors in either replay. The matched five-scene tests used independent copies of this newer snapshot with 2,935 graphics history entries. It contained no history entry for the three original canal and night keys.

### Final night mesh check

The last change in `84580a3` adds `53923417…`, taking the built-in set from 2,409 to 2,505. The same variant accounted for five missed mesh commands in A3 and eight in B2. It had a recipe in both the earlier and the later snapshot. Neither draw history included it. A D3D12 replay on each snapshot held the recipe and hardware fixed. Without the additional history key the pipeline was absent at the end of startup. Adding only that key made it ready in both replays. A separate replay of the complete set on the later snapshot prepared all eight selected pipelines before play.

Each empty-history row below starts with the same recipes and empty draw, quad and compute histories. Each learned-history row starts with the same 2,935 graphics history entries. The final learned pair ran P1 first, then the baseline. This pair uses the same five scenes as the three pairs above. The comparison of first launches uses eight scenes and disables the static table pool in every build. The PSO wait column sums blocking time in motion. Session counts include transitions and startup.

| Run | Warmup (s) | FPS | 1% low | p99 (ms) | Max (ms) | Private WS (MiB) | Commit (MiB) | PSO waits (ms) | Motion / session omissions | Session mesh |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| First, baseline | 26.23 | 54.56 | 23.14 | 23.30 | 376.37 | 10,786 | 28,996 | 2,031.07 | 238 / 2278 | 1730 |
| First, +95 | 27.20 | 55.13 | 41.68 | 22.90 | 26.80 | 10,811 | 29,001 | 135.47 | 0 / 0 | 0 |
| First, +96 | 27.34 | 54.95 | 41.64 | 22.78 | 33.71 | 10,701 | 28,932 | 132.21 | 6 / 6 | 0 |
| Repeat, baseline | 10.81 | 55.28 | 41.74 | 23.00 | 27.00 | 10,372 | 28,379 | 129.97 | 50 / 137 | 95 |
| Repeat, +95 | 10.57 | 55.41 | 42.41 | 22.78 | 26.32 | 10,580 | 28,757 | 95.36 | 0 / 84 | 0 |
| Repeat, +96 | 10.64 | 55.29 | 41.86 | 22.76 | 25.75 | 10,461 | 28,508 | 91.43 | 0 / 0 | 0 |
| Learned, baseline | 11.13 | 55.01 | 40.99 | 23.36 | 29.21 | 10,392 | 28,299 | 10.98 | 0 / 0 | 0 |
| Learned, +96 | 13.00 | 54.17 | 40.91 | 23.48 | 27.31 | 9,964 | 27,901 | 0.00 | 0 / 0 | 0 |

The two empty-history launches of the final executable each put 2,277 graphics pipelines in memory during startup. Both drew 85 of the 96 additions. Neither missed a mesh command or reported a blocking PSO wait of at least 8 ms in motion. The first launch missed six indexed draws for `00bfa39a…` in a single frame on the city return. The worst frame was elsewhere, at night, without a recorded PSO wait. The repeat missed nothing. The learned snapshot already includes that indexed key. A final D3D12 replay added it to the eight earlier checks and confirmed readiness for all nine pipelines. The six draws do not justify adding an unconfirmed key to every installation.

The first-launch comparison is sensitive to driver state and scene contents. Both launch pairs show why startup coverage matters. The repeat baseline was already much faster. Neither final empty-history pass drew the new night variant. The controlled replay establishes its startup readiness. The tests cannot guarantee that a given pedestrian or vehicle will appear.

In the final learned pair the P1 profile used 428 MiB less private working set and 398 MiB less private commit. DXGI local usage rose by 62 MiB and nonlocal usage fell by 6 MiB. CPU time rose from 10.04 to 10.40 seconds per second. Blocking wait counters accumulated 10.98 ms in motion on the baseline and zero on P1. Neither session dropped a command. P1 averaged 0.84 FPS less, its 1% low fell by 0.09 FPS, and its longest frame was 1.91 ms shorter. Warmup ended 1.86 s later. First gameplay was detected after 23.85 s on P1 and 24.95 s on the baseline. This is one additional pair. It supports the working set observation. It does not show a sustained frame rate increase or establish a change in startup time.

## Isolating memory settings

These are five-scene runs in execution order with the second candidate, a 384 MiB inflate cache, retained drawn pipelines, `bakes` retention and bytecode shedding. Each trial changed one setting from the control. The first control had a longer load. Only the pool has a reversed pair.

| Trial | World entry (s) | Private WS (MiB) | Commit (MiB) | FPS | 1% low | p99 (ms) | Return p99 / worst (ms) | Omissions | Motion waits (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Control A | 28.09 | 10,418 | 28,312 | 55.07 | 40.71 | 23.36 | 22.13 / 24.89 | 0 | 0.00 |
| 64 idle view tables | 20.73 | 9,834 | 27,888 | 55.15 | 41.66 | 23.17 | 21.64 / 23.78 | 3 | 5.14 |
| Idle worker cleanup | 20.99 | 10,199 | 27,936 | 55.18 | 41.34 | 23.24 | 22.27 / 25.40 | 1 | 1.68 |
| Adaptive mip trim | 21.02 | 10,451 | 28,498 | 54.47 | 41.16 | 23.42 | 22.04 / 24.28 | 0 | 8.56 |
| Two-hit inflate admission | 20.59 | 10,373 | 28,381 | 54.58 | 40.90 | 23.49 | 22.55 / 25.75 | 26 | 26.73 |
| 64 idle view tables, repeat | 20.81 | 10,002 | 28,059 | 55.02 | 41.22 | 23.27 | 22.19 / 25.01 | 1 | 15.64 |
| Control A, repeat | 20.77 | 10,477 | 28,307 | 55.23 | 41.16 | 23.12 | 21.96 / 26.63 | 0 | 0.96 |

The pool reduced private working set by 584 and 475 MiB, and commit by 424 and 248 MiB. The two FPS differences were +0.08 and −0.21. The 1% low differences were +0.95 and +0.06 FPS. This is a reason to test `LARP_STATIC_VIEW_POOL=64` on this system. It does not justify changing the engine default.

Each pool run encountered a different pipeline missing from the starting history. The two-hit trial encountered two more. One of those also missed in the baseline, where its native creation took 115 ms. Changes in visible objects can alter these totals. These runs cannot attribute a missing draw to an allocation or admission policy. Worker cleanup, adaptive trim and two-hit admission remain opt-in.

## Mechanism checks

- The static view pool shares only empty CPU backing arrays. The concurrent test runs eight threads through 128 reuse cycles per thread. Generation wrap, command list reset, stale handles and overflow have separate checks.
- With `LARP_PSO_WORKER_COLLECT=1`, all 15 distinct worker callbacks finished 487–488 ms after warmup. The median duration was 79 µs and the longest took 105 µs. A request already in the queue has priority. The queue tests also check that both lanes wake and work is rechecked after releasing the lock. A request arriving during a callback can still wait for it.
- At about 2 seconds after warmup the cleanup run showed 4,574 MiB private working set and 10,694 MiB commit, down from 5,203 and 11,718 MiB. The first control changed from 5,248 and 11,748 to 4,922 and 11,345 MiB. The process was still loading. At 1 Hz these samples cannot isolate the allocator from other work.
- Adaptive trimming targets idle read buffers of at least 1 MiB. When their pool exceeds 96 MiB it can release eligible blocks after 10 seconds toward a 64 MiB target. Small, recently used and checked-out buffers are protected. The last periodic sample near 131 s showed 68.8 MiB of idle buffers versus 127.9 MiB in the first control. Process memory did not fall in this trial.
- Two D3D12 detiling tests compared 48 textures across 12 formats and 648 subresources, including 400 mip tails. The direct and background compute cases matched the CPU reference byte for byte over 16,028,416 and 13,894,000 bytes respectively. This checks layout conversion, independently of timing in the game.

## CPU scheduling

With dynamic scheduling enabled, two pairs of tasks shared their moving cost estimates. The optional `LARP_LPT_SEPARATE_COSTS=1` assigns each phase and function a stable table entry. A bounded lookup that cannot reserve an entry uses the initial cost. The dedicated split-task entries stay independent.

| Phase | Original slot | Samples | Mean absolute prediction error, shared (µs) | Separate (µs) |
|---|---:|---:|---:|---:|
| 40 | 3 | 11,834 | 530.66 | 12.43 |
| 73 | 3 | 11,833 | 536.65 | 81.03 |
| 68 | 465 | 10,951 | 1,378.68 | 53.76 |
| 76 | 465 | 11,833 | 1,282.17 | 182.13 |

Those are sample-weighted replays of three older traces. A replay can test estimation accuracy without predicting how changed execution order affects gameplay.

The live pair kept eight subrender workers, sampled scheduling and recorded identical phase counters. All 3,920 and 3,946 motion frames matched presentation and draw counts. The slow group uses intervals at or above the p99 threshold, including ties. An individual system thread query took about 3.3–3.4 ms on average, so these are diagnostic runs.

| Metric | Shared, all | Separate, all | Shared, slow | Separate, slow |
|---|---:|---:|---:|---:|
| Frames | 3,920 | 3,946 | 40 | 41 |
| Mean interval (ms) | 18.43 | 18.25 | 24.48 | 24.22 |
| First to last subrender task (ms) | 11.62 | 11.44 | 14.60 | 14.96 |
| Longest task (ms) | 8.67 | 8.45 | 11.04 | 10.78 |
| Worker finish spread (ms) | 2.25 | 2.20 | 3.57 | 4.17 |
| Phase 78 longest | 2,322 | 2,224 | 16 | 12 |
| Phase 25 longest | 443 | 532 | 16 | 14 |
| Mean running threads sampled | 9.55 | 9.59 | 9.93 | 10.34 |
| Mean ready threads sampled | 0.37 | 0.35 | 0.50 | 0.47 |
| Ready threads p95 | 3 | 3 | 4 | 4 |

The first-to-last task span correlated with frame duration (Pearson r = 0.53 and 0.54). Average FPS moved from 54.26 to 54.80 and 1% low from 40.85 to 41.23. The spread between worker finishes increased in the slow group. The optional path stays off pending repeated measurements without profiling.

The batch context sampler observed a maximum of 2 in use out of 12. The system denied performance tracing privileges for ETW. Point samples include 3,878 and 3,915 motion frames with at least one observation. They miss short state changes and cannot identify simultaneous physical core usage. There is no evidence that increasing worker count would shorten the longest task.

### Where the longest tasks spent time

Two extra diagnostic passes used an earlier instrumented executable with its matching symbol map. Their throughput is excluded from all FPS comparisons. Each pass sampled one phase, discarded samples that changed phase during collection, and aligned the remaining samples to the motion windows. The following percentages describe stack samples. Inclusive shares overlap and do not add up to elapsed time.

| Phase | Stable samples | Discarded | Host / guest at top | Frequent host calls on stack |
|---|---:|---:|---|---|
| 78, RT | 19,261 | 32 | 28.83% / 54.27% | `bvh::build` 19.52%, `rt::record` 13.98%, `rt::record_jobs` 13.78% |
| 25, indirect drawing | 11,663 | 23 | 64.19% / 18.48% | `list::execute_indirect` 59.50%, `State::bind_stages` 49.71% |

Phase 25 was the longest task in 15 of the first control's slow vegetation frames. The most common named host functions at the top of its stacks were `State::stage_lists` (4.21%) and `State::rebuild_table_list` (3.39%). Further work should measure repeated descriptor creation and table invalidation on this path. Preserve the heap, resource, offset, length and generation checks that protect reuse.

## Presentation and latency

Both passes requested two native buffers, disabled frame generation and Frame Warp, and used the same route, application cache and 64-entry view pool. A local measurement build sent passive NVAPI markers even with low latency disabled. It did not issue Reflex sleep calls in that mode. The normal executable does not contain this extra measurement path. Driver status confirmed the requested mode throughout all retained windows. The driver accepted the native markers in both passes.

| Measurement | Reflex Boost | Reflex off |
|---|---:|---:|
| Base FPS | 54.82 | 63.20 |
| 1% low (FPS) | 41.07 | 46.14 |
| p99 interval (ms) | 23.62 | 20.59 |
| Reported frames / retained windows | 3,638 / 66 | 3,386 / 55 |
| Simulation to GPU completion, p50 / p95 (ms) | 34.39 / 36.79 | 41.28 / 44.37 |
| Simulation, p50 (ms) | 9.28 | 14.68 |
| GPU rendering, p50 (ms) | 14.06 | 13.92 |
| Reflex sleep, p50 (ms) | 7.96 | 0.00 |
| Motion / session omissions | 0 / 0 | 0 / 154 |

Each latency column summarizes one pass. Each percentile is the median of per-window percentiles at 1 Hz, excluding the first 1.1 seconds of each scene. The simulation-to-GPU interval excludes physical input, scanout and panel response. The apparent throughput gain came with a 6.89 ms longer median interval. Keep Boost for latency-sensitive play. Two indexed pipelines missing from the starting cache accounted for all 154 transition omissions in the second pass. These omissions cannot be attributed to Reflex.

A separate swap-chain test submitted real clears, barriers and presents. Native timing worked. In the out-of-band queue probe, queue notification succeeded but the driver rejected asynchronous markers and returned no timed frames. Asynchronous latency remains unverified.

## Streaming and GPU diagnostics

Two instrumented runs used the same five locations, with shorter camera segments and a four-second settling interval. A used the control settings. B enabled 64 idle view tables, two-hit admission for the inflate cache and adaptive trimming. This pair measures how the mechanisms work together. Use the single-setting trials above to assess their individual effects. Both diagnostic runs reported resource lifetime errors. Neither qualifies as a clean validation or an FPS benchmark.

| Counter | A | B |
|---|---:|---:|
| Mean held / idle CPU tables | 408.54 / 0 | 34.25 / 30.79 |
| Peak backing capacity (MiB) | 77.66 | 12.85 |
| Cumulative allocated (MiB) | 77.66 | 13.95 |
| Allocations / reuses / overflows | 423 / 0 / 0 | 76 / 166,099 / 11 |
| First published mip level 0 | 55.68% | 55.39% |
| Mean handles below requested detail | 0.136 | 0.045 |
| Mean handles without any published level | 1.08 | 1.74 |
| Mean idle read buffers (MiB) | 86.17 | 56.66 |
| Buffer misses by capacity (MiB) | 1,734.6 | 1,806.1 |
| zlib hits / lookups on route | 32,926 / 148,540 | 37,467 / 148,137 |
| Requested output on zlib misses (MiB) | 10,377.93 | 10,271.69 |
| Reused zlib output (MiB) | 4,337.99 | 4,474.19 |
| Estimated inflate worker time (s) | 23.35 | 25.31 |
| Storage requests in route windows | 198,480 | 215,035 |
| Worst window queue p99 / maximum (ms) | 35.8 / 44.3 | 45.2 / 57.0 |
| Storage failures / staging refusals | 0 / 0 | 0 / 0 |

Backing capacity accounts for about 65 MiB of peak reduction. The larger differences in process memory also include the rest of the allocator, runtime and scene. Held tables can be empty, and list-local handles stay with their owning list. The mip sampler counts handles with a published view. This does not measure screen area, image quality or hardware residency. Samples skip contended locks.

| Requested output (KiB) | A hits / requests | B hits / requests |
|---|---:|---:|
| Up to 4 | 500 / 5,393 | 780 / 5,255 |
| Over 4 through 16 | 8,838 / 59,505 | 10,933 / 58,922 |
| Over 16 through 64 | 16,462 / 58,806 | 18,144 / 58,714 |
| Over 64 through 256 | 3,511 / 13,365 | 3,974 / 13,799 |
| Over 256 through 1,024 | 2,876 / 8,898 | 2,886 / 8,854 |
| Over 1,024 through 4,096 | 739 / 2,573 | 750 / 2,593 |

The cache hit rate increased from 22.17% to 25.29%. Output bytes use the requested destination size, which can include a short tail. The worker time estimate sums rounded per-request timings times counts across storage windows. Worker spans can overlap. Storage windows and individual zlib accesses use different boundaries. Queue p99 is the highest reported window value. The data do not establish a lower overall CPU cost.

### Queue timing and RT

| GPU timestamps in motion windows | A | B |
|---|---:|---:|
| Frames represented | 2,411 | 2,199 |
| Graphics execution (ms) | 50.36 | 50.96 |
| Gap between lists (ms) | 5.00 | 5.00 |
| Submission not yet sent (ms) | 3.73 | 3.69 |
| Submitted but not started (ms) | 0.57 | 0.60 |
| Gap within one submission (ms) | 0.70 | 0.71 |
| Behind copy queue wait (ms) | 0.109 | 0.103 |
| RT structure builds (ms) | 0.92 | 0.88 |
| DLSS (ms) | 1.47 | 1.48 |
| Missed timestamp markers | 0 | 0 |

Late submission dominated the measured gaps. The copy wait overlaps a gap category. Profiling overhead and the window boundaries prevent extrapolating these timings to normal play. The final RT snapshots reported 32,735 / 34,353 builds, 702,988 / 709,452 updates, 9,406 / 9,972 rehydrations and 24,443 / 25,496 compactions. Neither run missed a direct command during camera motion. B missed one during a transition.

### Descriptor lifetime remains open

`shows::gone` reported 375 and 301 destruction events covering 3,669 and 2,771 descriptor slots. The examples, capped at twelve per event, referenced single list slots and other heaps. No `shows::listed` error was observed. An earlier diagnostic trace also contained this pattern. The counts alone cannot determine whether a descriptor was already retired or still reachable.

A separate instrumented build traced releases at `HostHeap::release`, `Staged::drop` and `Ended::drop`. It kept the destruction and bind checks intact. A successful D3D12 run cannot establish the safety of every list or heap lifetime.

The five-scene probe finished 2,502 moving frames without device removal, RR fallback or direct omissions. It produced 292 destruction reports covering 3,236 slots. Every reported slot had a release marker for the recorded descriptor. Of these, 3,040 were list slots and 196 were CPU shadow entries. For 907 slots destruction occurred in the frame that recorded release. The host completion serial was lower than the serial sampled at release for 92 slots, by at most seven. No bind error was logged.

The probe tagged release intent before returning storage to the allocator. A host serial is shared across work and cannot identify the last GPU use of an individual descriptor. These measurements do not prove a use-after-free or exclude one. Match descriptor copies and final list submission to queue-specific completion fences before changing lifetime tracking. This validation remains open. The additional tracing was confined to the probe.

### Descriptor lifetime follow-up

`LARP_DESCRIPTOR_LIFETIME=1` in a diagnostics build now records, for each descriptor write, whether the queue fence behind its list had been reached before the slot was given back. It also checks every source of a staged or static descriptor copy. It observes only and never changes when a slot is freed.

| Run | Destruction reports | Slots | List slots, fence reached | CPU shadow entries | Copy sources checked |
|---|---:|---:|---:|---:|---:|
| Short route, RR off | 138 | 708 | 522 | 186 | 40.9 M |
| Short route, Debug Layer, RR off | 134 | 250 | 77 | 173 | 47.2 M |
| Short route, Debug Layer, RR on | 151 | 245 | 51 | 194 | 38.8 M |
| Seven unfamiliar scenes, RR on | 378 | 2,982 | 2,660 | 322 | 86.0 M |

No slot was unreleased, unsampled or released before its fence. No copy read a released or destroyed source and no bind named a destroyed resource. The GPU does not read the CPU shadow entries directly, and the copy check covers them. Copy counts are lower bounds because they are logged at intervals. The reports therefore describe retired descriptors on these routes, and lifetime tracking is unchanged. T4 submissions are excluded from the completion sample, and four short runs cannot cover every path.

### Diagnostic constant reads

The same probe produced 36 rate-limited log entries for a different error. They all came from `draw::describe` reading a 16-byte constant preview from CPU memory after GPU takeover. The last logged threshold was 16,777,216 reads. This function exists only in diagnostics builds. The gameplay executables were built from `84580a3` without it.

The diagnostics change in `b5d621a` checks for any overlap with GPU-owned bytes before reading. The log shows the address, size and ownership instead of old constant values. A failed read is labeled unavailable. This check is a snapshot. The lower-level read still checks ownership and reports stale accesses if ownership changes concurrently. A test transfers only the last byte to the GPU ownership map, then restores CPU ownership and verifies the preview.

A short hardware rerun compared startup through camera step 299 at the canal, including 300 moving frames in each run. Both used the same learned snapshot, DRED, GPU timing and mip diagnostics. The earlier probe also included the temporary release markers. The old preview logged 34 stale-read reports up to the 4,194,304-read threshold in this interval. The revised preview logged zero. No direct command was lost. Descriptor destruction reports persisted (57 and 70 in this interval). The shorter rerun did not recheck the other four scenes.

## Image quality and motion

Three passes used the same six scripted locations and camera steps, including two fast turns on a rainy street at 22:20. The first dispatch reported RR preset E, unit motion scale and pre-exposure 1.0, with no exposure texture. Each pass produced 15 full-resolution PNG and JXR pairs and 15 HDR calibration files at 203 nits paper white and 1,000 nits peak. Both planes in each calibration file contained finite values. Moving vehicles, signals, foliage and exposure during the route can still differ between runs.

The motion monitor used a 960 × 540 sample grid. Frames near screenshots and resets were excluded from the following rates. The bright A–B–A and two-frame A–B–B–A counters flag short changes per million tracked valid samples. They can include real scene motion and occlusion.

| Metric | Balanced | Quality | Balanced with deferred lists |
|---|---:|---:|---:|
| Render dimensions | 2000 × 832 | 2288 × 960 | 2000 × 832 |
| Analyzed motion frames | 4,159 | 4,187 | 4,135 |
| Mean valid fraction | 83.15% | 83.32% | 83.13% |
| Bright A–B–A per million | 163.10 | 165.85 | 163.22 |
| Dark A–B–A per million | 11.57 | 8.83 | 15.20 |
| Two-frame changes per million | 29.23 | 31.43 | 29.30 |
| Night bright A–B–A per million | 229.87 | 211.49 | 222.11 |
| Fast-turn bright A–B–A per million | 432.86 | 473.33 | 466.79 |
| Motion validity alerts | 1 | 2 | 1 |
| Non-finite motion samples reported | 0 | 0 | 0 |
| Black frame alerts | 0 | 0 | 0 |
| Water guides recorded / captured in motion windows | 1,608 / 1,614 | 1,469 / 1,507 | 1,496 / 1,496 |
| Glass guides recorded / captured in motion windows | 2,459 / 3,720 | 2,432 / 3,600 | 3,720 / 3,720 |
| Matched stamp reports during motion | 19 / 19 | 20 / 21 | 25 / 25 |

Guide counts use complete 120-present telemetry intervals inside one moving scene (31, 30 and 31 intervals). The Quality pass rejected 33 water and 72 glass records in those windows. The log identified missing source layouts. The runtime logs selected stamp verdicts, including failures, so these fractions cannot estimate a per-frame failure rate. The mismatch near step 93 of the turn had one completed layer, one attempted layer and raw use marked false. The stamp guard remained active. No owner drop or full RR fallback was recorded. Missing, unused and rejected guides are distinct. The safety checks for ownership, overlapping views, shape, layout and reprojection remain in place. The optional reflection motion input is still diagnostic.

At night step 456, both modes showed illuminated signs, storefront glazing, road markings and reflections in dark areas. Traffic differed, as did some foliage and occlusion over the signs. The Quality pass reduced bright night changes but increased fast-turn changes. At street and return steps 293–294 the alert corresponded to low valid coverage with mean motion over 130 pixels. This is different from the non-finite motion seen in earlier night tests. A finite sample grid cannot rule out errors elsewhere.

The Balanced capture omitted 63 mesh commands associated with a key already on the startup list. Replaying the starting cache found no recipe for it. The application saved one during the pass and the same startup key then produced a ready pipeline. The deferred pass missed 331 commands, including 330 from two other keys at night. The Quality pass missed none. These scenes did not request the same draw set. Capture stalls and those differences preclude FPS comparisons or claims that changing translation mode caused the omissions. Balanced and immediate translation remain the reference choices.

### Consecutive HDR10 previews

Numbered preview capture now accepts HDR10 and uses the existing SDR tone mapper for the PNG. Full-resolution HDR screenshots remain separate. The Zen 5 release produced eight runs of ten consecutive 1720 × 720 previews. A second x64 release produced 24 on the street. All 104 numbered frames had valid PNG signatures, sizes and end markers. Saving the previews interrupted rendering for hundreds of milliseconds. These runs are excluded from performance results. The images stay local.

At steps 293–295, foreground leaves and branches crossed the camera and occluded much of the street. In both captures, valid motion coverage briefly fell to about 13–15% with mean motion near 140 pixels. Several consecutive night frames retained visible signs, windows and road markings. The samples do not establish that all fine detail was stable.

The additional Zen 5 run reported **four non-finite motion samples in one analyzed night frame** at step 564. Motion coverage was 85.07% in that frame. The three presentations immediately before and after each reported zero non-finite samples. The color counter stayed at zero. The first saved preview of that burst came one presentation later. The x64 motion pass recorded no non-finite motion in the analyzed intervals. Several runs had additional non-finite values in excluded reset frames. The earlier three-way comparison uses only analyzed motion frames and cannot rule out this separate event. Keep the optional reflection motion input disconnected while tracing the source.

## Performance boundary follow-up

These runs used the same computer and driver, the reference profile and a new route: hills, airport, desert at dusk, forest, town at night in rain, pier and a street. None of the scenes except the street appears in the earlier routes. Each run had a fresh copy of one warmed cache, and runs were sequential on an otherwise idle computer. The baseline is close to `84580a3`. The candidate adds the opaque black clear fix.

The game showed a black screen for about two seconds during the first scene in every run, which makes its rate meaningless. The first scene is excluded everywhere below.

### Unfamiliar scenes and scheduling

Order: baseline, candidate, candidate, baseline, separate costs, candidate, candidate, separate costs. Values are means with the observed range.

| Measurement | Baseline (2) | Candidate (4) | Candidate with `LARP_LPT_SEPARATE_COSTS=1` (2) |
|---|---:|---:|---:|
| Presented FPS | 78.62 [78.27–78.96] | 78.26 [77.59–78.78] | 78.34 [78.11–78.58] |
| 1% low (FPS) | 51.42 [50.26–52.58] | 51.53 [51.01–52.33] | 51.63 [51.34–51.91] |
| p99 (ms) | 18.52 [18.20–18.83] | 18.53 [18.30–18.77] | 18.38 [18.17–18.59] |
| Longest interval (ms) | 22.77 [22.48–23.07] | 22.47 [21.36–23.44] | 22.44 [22.31–22.58] |
| Simulation steps per second | 77.54 | 77.37 | 77.29 |

The differences are within the spread between runs. Neither the clear fix nor separate cost estimates changed throughput, so separate costs stay off by default. No presented interval exceeded 33.3 ms. Missed direct commands during motion were 0 or 4 per run. The first visit to the route, made before the cache was warmed and while builds were running, missed 46 and is not scored.

Presentation and simulation differ on the pier. It presented about 5% more frames than it simulated, and its slowest simulation steps took 34 to 49 ms while presented intervals stayed under 24 ms. This occurred on both builds. The cause is not known.

### Restricted card budget

Each run made three laps of the route, about six minutes including startup.

| Run | Presented FPS by lap | Local memory by lap (MiB) | Private commit by lap (MiB) | Raw guides |
|---|---:|---:|---:|---|
| No limit | 78.2 / 76.4 / 75.6 | 12,635 / 12,887 / 12,878 | 25,883 / 26,197 / 26,106 | on |
| `--card-budget 10000` | 81.0 / 78.7 / 78.8 | 10,310 / 10,314 / 10,305 | 23,446 / 23,552 / 23,624 | **off** |
| `--card-budget 10000`, `LARP_ALIAS_SHARE=0` | 78.4 / 76.3 / 76.0 | 11,208 / 11,215 / 11,209 | 24,038 / 24,160 / 24,145 | on |

Below 10,240 MB the renderer shares alias memory by default. Sharing disables the raw reflection guides, logged only as `reason=alias_pool_shared`. The second row is therefore a different image workload and is not a speedup. With the guides on, the smaller budget matched the unlimited run. Neither restricted run stayed under 10,000 MB. The budget is a target and the excess was 3% and 12%. Local memory did not grow after the first lap with a limit, or after the second without one. There were no errors, device removal or full RR fallback. Texture detail was not compared. Each configuration ran once.

### Guide stability

One run enabled `LARP_MV_FLICKER=1`. After the first scene it analyzed 2,427 frames with no non-finite motion samples and no black frames. All 52 event frames were in the rainy night town, where moving lights and rain can trigger them. In every scored run and in this one, all sampled stamp verdicts matched. The longer unlimited run logged 3 mismatches in 62 samples, and raw use was off in all three. Water guide records rejected for an undefined layout numbered 62 to 90 per run, against about 4,300 captured. This does not cover the earlier night sample with four non-finite values.

### Not measured

Physical click-to-display latency needs a high-speed camera or a photodiode. Sessions of an hour or more, other adapters and ETW scheduling traces were not run.

## Release validation

A separate 95-key release run on the street and at night used the D3D12 Debug Layer and DRED. It covered 1,923 moving frames and closed normally. No D3D12 errors, device removal, RR fallback or direct omissions were observed. The Debug Layer logged 67 warnings. This run used the 64-table profile and the earlier learned snapshot, before the final two night variants were added locally.

| Warning ID | Count | When |
|---|---:|---|
| 989, feature support | 48 | Startup |
| 1356, barrier-only work | 17 | Startup |
| 820, optimized clear value | 2 | Day street |

The [earlier investigation](../ROADMAP.md#d3d12-warning-investigation) describes the remaining paths. The Debug Layer and the engine's own descriptor lifetime checks are independent. Results on this machine do not establish support on AMD, Wine, other drivers, or long sessions.

The final release executable with the 96th key and the packaged cache completed 1,920 moving frames with DRED and the Debug Layer enabled. It reported no errors, removal, RR fallback or missed commands. Of 52 warnings, 39 were ID 989, 11 were ID 1356 and two were ID 820. The counts varied between runs. Neither change to startup coverage fixes these warnings.

## Regression coverage and limits

The workspace compiled with the diagnostics feature. The final library and application test runs covered these targets.

| Test target | Passed | Ignored |
|---|---:|---:|
| GPU library | 2,469 | 124 |
| Application | 473 | 4 |
| Game library | 78 | 0 |

An additional filtered run passed 50 GPU cases with DRED and debug settings, including the adapter, driver and PIX cache boundary test. It overlaps the GPU library total. Three diagnostics tests covered the preview and ownership tracking. Earlier hardware checks exercised two detiling cases and three RT scratch barrier and compaction cases. The native Reflex test returned timing reports. Its asynchronous path remains unverified.

An earlier full workspace attempt required reruns. The Zen 5 function boundary check failed before a source layout fix and passed afterward. The slow unoptimized shader library run was stopped. A release rerun passed 778 tests with nine ignored using the local shader corpus. There was no single complete green workspace test run at the final revision. Scripted gameplay, GPU debug runs and the extra instrumented probes are separate checks. They do not establish long-session stability or behavior on other drivers and platforms.

### Follow-up test runs

On the final follow-up source, the GPU library passed 2,469 tests with one failure and 126 ignored, the application passed 473 with 4 ignored and the HLE library passed 874 with 7 ignored. The failure is `rr_raw_siblings_match_the_stock_abi_for_every_keep_mask`, which needs the private shader corpus. The hardware tests for the opaque black clear and the direct present queue passed with the Debug Layer. `cargo check --workspace --features diagnostics` passed. Launcher and shader library tests were not rerun.

An earlier parallel run of the GPU library aborted twice with a panic in a thread-local destructor, where `allocators::allocator_recycle_on` first writes to the log. This follow-up does not touch that code. It did not recur in the final run and is not fixed.

## Reproducing a comparison

1. Build the baseline and candidate with the same Rust toolchain, profile and CPU target. Keep the executable SHA-256 for each run. Keep graphics settings and the native driver constant.
2. Copy the application cache into a private directory per run. Compare file hashes before launch. For an empty-history test, empty only `drawn-pipelines.txt`, `quad-pipelines.txt` and `dispatched-compute.txt` in the copy.
3. Point `LARP_BENCH_ROUTE` at a private, versioned route and set `LARP_BENCH_LOCK_CONDITIONS=1`. Reuse the same input script, scene order, weather, camera steps, output settings and settling intervals. Avoid focus or monitor power changes. Keep the paired order in the record.
4. Set `LARP_TRACE_DIRECT_DROPS=1` for direct command IDs and reasons. Use `LARP_TRACE_PSO_WAITS_MS=8` to log individual blocking waits during play. Check the two preceding and following presentations. Confirm whether each pipeline was requested. Keep the first use of each executable separate from later runs.
5. For memory comparisons, change one option at a time. Compare private working set, commit, allocation volume and the return to a previous scene. Use a diagnostics build for backing array capacity and `LARP_MIP_RESIDENCY_STATS=1` for visible mip levels.
6. For CPU profiling, align `LARP_PHASE_LOG` with presentation numbers and verify the draw count. Sample readiness separately. For GPU diagnostics use `LARP_CARD_TIMES=1` and `LARP_CARD_CLOCK=1`. Run the Debug Layer and DRED separately from performance tests.
7. Keep capture runs separate. Match camera position, time and weather. Review adjacent frames and input validity before changing motion or reflection guides.
