# CLI Commands & Environment Variables Reference

---

## 1. CLI Subcommands (`larp.exe`)

| Command | Description |
|---|---|
| `larp.exe run "<game_exe>" --execute [--console series-x\|series-s] [--stream-budget <MB>]` | Runs the title (normally invoked via `series-s.cmd` / `series-x.cmd`). |
| `larp.exe nv-profile` | Shows the current NVIDIA driver shader heap (`0x001ABC0F`) setting for `larp.exe` (no Admin needed). |
| `larp.exe nv-profile --mb 2048` *(or `1024`)* | Creates/updates the `"Larp (shader heap)"` NVIDIA driver profile (run from **Administrator** PowerShell/CMD). |
| `larp.exe nv-profile --remove` | Removes the `"Larp (shader heap)"` NVIDIA profile (requires Administrator). |
| `larp.exe zip-logs` | Bundles `logs/*.log`, `options.ini`, `controls.ini`, `crashes.log`, and `settings.ini` into `Larp\logs\larp-logs-<timestamp>.zip` with your Windows username stripped out. |
| `larp.exe config` | Displays active `LARP_GAME_DIR`, `LARP_CACHE_DIR`, and `LARP_DATA_DIR` paths. |

---

## 2. Environment Variables (`LARP_*`)

Set these in `Larp\bin\launch.ps1` (or in your shell before running `larp.exe run`):

### Input, Mouse & DualSense
| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_CONTROLS` | `auto`, `mnk`, `pad` | `auto` | `mnk` forces PC Mouse & Keyboard mode; `pad` disables Raw Input mouse capture; `auto` uses KB+M until a gamepad is used. |
| `LARP_MOUSE_SENS` | float | `1.0` (controls.ini mouse) / `0.0015` (mouse and keyboard mode) | Mouse look sensitivity. Read with two scales: as a multiplier (`> 0.05`, default `1.0`) by the `controls.ini` mouse path, and as a raw value (`0.00005`–`0.05`, default `0.0015`) by mouse-and-keyboard mode (`LARP_MNK`, `F10`), where a multiplier like `1.5` is clamped to `0.05`. |
| `LARP_MOUSE_INVERT_Y` | `0`, `1` | `0` | Inverts vertical mouse look when `1`. |
| `LARP_WHEEL_SCROLL_INVERT` | `0`, `1` | `0` | Inverts scroll-wheel weapon/radio cycling direction. |
| `LARP_VEHICLE_AUTO_CENTER` | `0`, `1` | `1` | Set `0` to keep the vehicle camera where you left it (no auto-center; build 1.0.2.1). Also `vehicle_auto_center` in `controls.ini`. |
| `LARP_PROMPTS` | `auto`, `playstation`, `keys`, `xbox` | `auto` | In-game button icon style, chosen once at start. `auto` = key caps with `LARP_CONTROLS=mnk` or when no controller is connected, PlayStation symbols if a DualSense/DS4 is connected, otherwise Xbox; `keys` = PC keyboard key caps. |
| `LARP_DS_TRIGGERS` | `0`, `1` | `0` (`1` in `launch.ps1`) | Enables DualSense adaptive triggers over USB & Bluetooth. |
| `LARP_DS_LIGHTBAR` | `RRGGBB` hex or `off` | blue | Custom DualSense LED lightbar color (e.g. `FF0080`) or `off`. |

### Display, HDR, Upscaling & Frame Generation
| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_DISPLAY_MODE` | `windowed`, `borderless`, `fullscreen` | `windowed` | Automatically enters Borderless or Exclusive Fullscreen at startup. |
| `LARP_DARK_TITLE` | `auto`, `1`, `0` | `auto` | Applies Windows 10/11 dark title bar (`auto` follows system theme). |
| `LARP_EXPOSURE` | `-2.0` .. `+2.0` | `0.0` | Live brightness offset in EV (also adjustable live in the `F10` menu). |
| `LARP_HDR` | `0`, `1` | `0` | Enables native HDR10 (`DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020`) when Windows HDR is on. |
| `LARP_HDR_MAX_NITS` | `200..10000` | EDID | Overrides display peak luminance reported to the title in HDR10 mode. |
| `LARP_HDR_PAPER_WHITE` | `80..500` | `150` | SDR HUD / UI brightness in nits when `LARP_HDR=1`. |
| `LARP_MFG_UNLOCKER` | `0`, `1` *(or `true`, `on`)* | `0` | Enables the built-in native MFG unlocker (`2x`–`6x` on RTX 40 Ada with DLSS-G 310.7+ and RTX 50 Blackwell; also the `F10` **Start → MFG Unlocker** row) and loads `winmm.dll` / `MFGUnlocker.dll` from `mfg\` before D3D12/NGX init if present (for RTX 30/20-series GPUs). When an external DLL is used and `LARP_FG_BACKEND` is unset, `streamline` is picked automatically if `sl.interposer.dll`, `sl.common.dll`, `sl.dlss_g.dll`, `sl.reflex.dll`, and `sl.pcl.dll` are found (see `LARP_STREAMLINE_DIR`). |
| `LARP_MFG_UNLOCKER_DLL` | `<path>` | unset | Explicit path to an external MFG Unlocker DLL (`winmm.dll` or `MFGUnlocker.dll`). |

### Mods, AMD Workarounds, Performance & Diagnostics
| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_NO_MODS` | `0`, `1` | `0` | Skips loading `.dll`/`.asi` files from `mods\` when `1`. |
| `LARP_TRAINER` | `0`, `1` | `0` | Maps Z-ROX shared controller-hold page at `0x5A52_4F58_0000`. |
| `LARP_AMD_GLASS_PREPASS` | `0`, `1` | `0` | Keeps breakable-glass shader `cad3ecfdcdcf2a7d` on AMD GPUs when `1` (skipped by default on AMD to prevent `amdxc64` crash). |
| `LARP_LEAVE_OUT` | `<hash1>,<hash2>` | unset | Comma-separated 16-hex-char shader hashes whose pipelines should be skipped. |
| `LARP_AMD_LEAVE_OUT` | `default`, `off`, `on`, `default,<hash>,...` | `default` | AMD cards only. `default`: mesh program `06a8af4c912176a2` is skipped on an RX 9000 card (known by its PCI device id 0x75xx; the driver loses the device at its dispatch), drawn on other cards. `off` draws it. `on` skips it on any AMD card (RX 7000 testers). Hashes add programs, e.g. `default,4cc64e0e379e2541` (the mesh program of a second crash record). The start log says which pipelines are left out and why. |
| `LARP_PRELOAD_THREADS` | `low`, `medium`, `high`, `max`, `<1..32>` | 75% of the logical processors (2 to 24), at most 8 on AMD | Worker thread count for background shader/pipeline compilation. The AMD cap of 8 is there because `amdxc64` crashed under parallel load; a value here (also `compile_threads` in `options.ini`, `max` by default in the larp-amd package) wins over it. |
| `LARP_PIPELINE_WAIT_MS` | `<ms>` (e.g. `8`) | `0` (off) | Opt-in per-frame wait budget (ms) for non-lasting graphics pipelines to eliminate shader-compilation hitches while driving. |
| `LARP_LANGUAGE` | `auto`, `en`, `de`, `fr`, `pl`, `tr`, `zh-CN`, `zh-TW` | `auto` (OS UI) | UI/overlay/CLI language (also switchable live in the `F10` menu or via `--lang`). |
| `LARP_DSTORAGE_WORKERS` | `<1..64>` | logical cores | Worker thread count for DirectStorage decompression. |
| `LARP_DSTORAGE_FILE_READS` | `<1..64>` | worker count | Caps simultaneous DirectStorage archive reads independently of decompression. Try `2` for a game installed on a slow SSD or hard disk. |
| `LARP_DSTORAGE_STAGING_MB` | `<16..512>` | `32` | DirectStorage staging buffer size in MiB for fast NVMe drives. |
| `LARP_STACKS_AT_KILL` | `0`, `1` | `0` | `1` prints every thread's stack when the title's 30 s watchdog kills the run (write to address 0, `+0x23cf683`), to name what the frame loop was stuck in. |
| `LARP_TITLE_WATCHDOG` | `0` | unset (left alone) | `0` tells the title's 30 s watchdog to quit (1.0.2.1 only), so a long stall is not ended as a crash at `+0x23cf683`. A real hang then stays a hang. |
| `LARP_MEMORY_ORPHANS` | `0`, `1` | `0` | Experimental (#468): releases the host copies of buffers the game has freed that only the address table of memory-reading shaders still holds, once idle for 8 frames, instead of keeping them until all 1,023 numbers are in use. Not yet checked in play; the `memory:` lines in the log (once a minute) show what it lets go. |
| `LARP_NO_ADVISOR` | `0`, `1` | `0` | Silences startup NVIDIA shader heap and XMP/EXPO RAM speed warnings. |
| `LARP_D3D12_DEBUG` | `0`, `1` | `0` | Enables the Windows D3D12 debug layer (requires Graphics Tools optional feature). |
| `LARP_OWNERLESS_VIEWS` | `<n>`, `0` | `1048576` | How many view-table entries with no resource to free them are kept. A placed view that no longer fits a shape record becomes one, and nothing else frees it: about 15,000 a second once the shapes are full, 16.7 GB after 70 minutes, and the frame time doubles. `0` keeps them all, as before. The oldest past the cap are dropped. A slot still naming a dropped entry reads as no view until the title writes that slot again. |
| `LARP_KEPT_MIPS_MB` | `<MiB>` | unset (as much as the card's budget leaves) | The most memory of the card the store of kept texture mip levels may hold. Unset, kept levels are only dropped when the texture heaps have less free space than the budget asks for, and that free space counts holes a texture may not fit (#889: growth to the ceiling on 8-12 GB cards). `512` is a reasonable value to try on such a card; too low and textures are read again when an area is revisited. |
| `LARP_FAST_HEAP_TABLES` | `0`/`off` to disable (takes effect on restart) | on | Fast-path `(list.id(), heaps)` cache check in `draw::State::heap_buffers` and `view_shifts`. |
| `LARP_OPT_COPY_BATCH` | `0`/`off` to disable (takes effect on restart) | on | Unifies disjoint `pieces_send` + `small_send` + `heapfeed` copies into one `copy_send`, sorts/coalesces contiguous copies, and orders overlapping runs on one `ID3D12GraphicsCommandList7` with a `COPY_DEST` global enhanced barrier. |
| `LARP_OPT_VIEW_MIRROR` | `0`/`off` to disable (takes effect on restart) | on | Skips redundant `null_for` D3D12 calls via per-slot `null_kind`, shadows `strides` to avoid no-op WC GPU memory flushes, and uses a lock-free `is_buffer` bitset in `HostHeap::note_buffer` (on top of 64-stripe `HostHeap::made`). |
| `LARP_OPT_LIST_REUSE` | `0`/`off` to disable (takes effect on restart) | on | Skips redundant `HostList::clear()` in `HostList::reset()` on already-released lists, guards empty `own_back()`, and batches `SPARE_STATES`/`IDLE` locks in `list::recycle()`. |
| `LARP_OPT_RELEASE_HELD` | `0`/`off` to disable (takes effect on restart) | on | Skips contending on `RELEASING` during speculative `queue::release_held` calls (`try_lock` + `RECHECK` handoff), and drops completed release-only COM uploads/shadows on a bounded low-priority `larp-reaper` thread. |
| `LARP_KEEP_DRAWN` | `0`/`off` to disable (takes effect on restart) | on | Lists the graphics pipelines draws ask for in `cache\pipelines\drawn-pipelines.txt` (beside the blobs; at most 6,000, the most recently drawn, an entry dropped after 10 sessions without a draw) and keeps each listed one once made at the next start, instead of releasing it and making it again from its blob on the game's thread at the first draw (world entry, scene cuts). Costs host memory for the kept pipelines. Not part of the shader cache key. |
| `LARP_NO_LIVE_QUADS` | `0`, `all`, `<hash1>,<hash2>` | on AMD cards the five shaders device-removed reports name (`35dff73759428365`, `43fc2af1f70920f1`, `59b1ba494f18c894`, `b37565055f2f7d3b`, `c10e7d95d8266d2a`), `0` elsewhere; also every pixel shader an earlier run on this PC lost the device at | larp-amd 4.4: `all` makes AMD's driver compile for hours on a first start, so the default is the list. Shader translation: a pixel shader whose discarded pixels would stay with their 2x2 quad until the end (about 3,400 of this title's pixel shaders) is translated with them leaving at the discard instead. On AMD cards under Windows the first form removed the device seconds after entering the world (`0x887A0006`, exit `-2005270523`; #353, #430): found and fixed by Dyll-Dot on an RX 6800 XT, confirmed on RX 6950 XT, RX 6600 and RX 9070 XT. Texture detail right at the edge of alpha-tested surfaces can differ slightly. `0` turns it off, `all` turns it on for any card, a list of 16-digit shader hashes limits it to those. Part of the shader cache key: changing it translates the shaders again and recompiles the pipelines of the pixel shaders it changes. |
| `LARP_DEFER_DISCARDS` | `0`, `1` | `0` | Shader translation: a pixel shader's discard exits are made one exit (larp-amd pull request 61), an alternative to `LARP_NO_LIVE_QUADS`. Off by default: on AMD its shaders still make the driver compile for over an hour on a first start (measured 6 December 2026). Part of the shader cache key. |
| `LARP_AUDIO_LOCK` | `1` to enable, `0`/`off` to disable | off | Locks APU heap pages (XMA input and rings) in the process's working set, up to 1 GiB, so a long session that has paged most of larp's committed memory out does not make a burst of new voices wait on those pages and miss the mixer's deadline. |
| `LARP_DSP_GAIN` | `0`..`4` | `1` | Volume of the computed DSP convolutions (TVs, phone calls and other speakers in the world) on top of the game's own gains. Below `1` against loud or clipping, crackling sound. |
| `LARP_DSP_CONVOLVE` | `0` | unset (on) | `0` skips the DSP convolutions: speakers in the world (TVs, phone calls) go silent, as before the DSP was computed. Against crackling sound. |
| `LARP_EVEN_PACING` | `0`, `1` | `0` | Frame pacing: a frame begins at least one frame interval after the last one began, and is never begun early to catch up after a late one (otherwise a 45 ms frame at a 33 ms cap is followed by one 14 ms later, which frame generation shows as judder). From Zelbrad/VIda-LARP; not yet measured here. |
| `LARP_KEEP_GAME_TAA` | `1` / `true` / `on` / `yes` | off | Keeps the title's built-in TAA pass enabled when DLSS, FSR, or DittoSR is active instead of bypassing it (`taa=0`) to prevent double temporal filtering. |
| `LARP_RESOLUTION` | `<WxH>`, `4k`/`2160p`, `1440p`, `1080p`, `936p`, `720p` | title default | Selects the output size at startup (`3840x2160`, `2560x1440`, `1920x1080`, `1664x936`, `1280x720`; lowers Series X VRAM usage below 4K while auto-patching the UI pool). On retail build 1.0.2.1, `3440x1440` and `5120x1440` enable native ultrawide output. `LARP_NATIVE_OUTPUT` and `LARP_NATIVE_SIZE` take precedence, in that order. |
| `LARP_DLSS_LOG` | `0`, `1` | `0` | For `1`, include NVIDIA NGX library log messages in `play.log` at info level (also works in ordinary release builds). |
| `LARP_FRAME_GENERATOR` | `dlss`, `fsr`, `mvfg`, `ditto` (or `1`..`4`, in that order) | unset: DLSS where it can generate, else FSR | What generates the frames between the title's (also the `F10` **Frame generator** row; the variable wins over it): NVIDIA DLSS frame generation, AMD FSR's, MVFG (the layer's own, any card) or DittoSR's. A generator named here is not replaced when it fails: frame generation then stays off for the run. |
| `LARP_FSR_FG_PROXY` | `1` | off | Only with the FSR3 Frame Generator: hands the layer's swap chain to AMD's own frame generation swap chain — the FidelityFX runtime releases the layer's chain and makes its own for the same window, and the FG presents through it instead of the layer generating and pacing. Asked for with no FidelityFX runtime: the layer keeps its own chain. |
| `LARP_FSR_FG_VERSION` | a version name (`3.1`, `4.0`, `3.1.6`) | the newest the card offers; with the proxy: `3.1` | Pins which FSR FG component gets injected: the first version the runtime offers whose name holds what's asked. Unset (or `default`) takes the newest — but with `LARP_FSR_FG_PROXY=1` the FG of the same line is pinned to `3.1` unless asked: on an RX 9070 XT the 4.0 FG took the card down. Names nothing the card offers: the newest is taken. |
| `LARP_FSR_SWAPCHAIN_VERSION` | a version name (`3.1`, `4.0`) | the first offered starting with `3` (`3.1.7` is the tested one) | Only with `LARP_FSR_FG_PROXY=1`: which version of AMD's FG swap chain the runtime wraps, chosen the same way as the FG pin. The default dodges the 4.0 chain: on an RX 9070 XT it took the card down as its frame generation context was made (a player's log, 4.5). |
| `LARP_XESS_FG` | `2`..`4` (a trailing `x` is allowed) | off | Intel's XeSS frame generation at that multiplier (2x through 4x, within what the card offers): the layer loads Intel's `libxess_fg.dll` and `libxell.dll` from `LARP_XESS_PATH` and lets them generate and pace, rather than pacing itself. Anything outside 2..4: off. |
| `LARP_XESS_PATH` | folder path | unset | The folder holding Intel's `libxell.dll` and `libxess_fg.dll`; both are loaded from it, so `LARP_XESS_FG` needs it set: unset, the dlls cannot be found and the XeSS FG request fails. |
| `LARP_FG_HUDLESS` | `0`, `off`, `false`, `no` to disable | on | Frame generation excludes the title's interface (DLSS-G `HUDLess` / FSR `HUDLessColor`) by capturing the frame before the UI composite. Set to `0` only if that capture misbehaves; frame generation then works as before it existed. |
| `LARP_DLSS_PATH` | `<folder>` | unset (the launchers set `bin\dlss`) | The model folder: where NGX looks for DLSS's models (`nvngx_dlss.dll`, and `nvngx_dlssg.dll` for DLSS frame generation) after `larp.exe`'s own folder. Also one of the folders Streamline is looked for in (`LARP_STREAMLINE_DIR`). |
| `LARP_FIRST_PERSON` | `0`, `1` | `0` | The title's own first-person view (also the `F10` `first_person` row and `F7` in game). Game build 1.0.2.1 only. |
| `LARP_PRELOAD` | `0`, `1` | `0` | Pipeline preload run: makes the pipelines earlier runs listed, saves the list and blobs, then exits before any input, so the next start's menu hold is short. `LARP_PRELOAD_FLUSH_S` (default `120`) is the longest wait for the blob writer before exiting; the run leaves as soon as every blob is written. |
| `LARP_WORKER_STACK_MB` | `0`, `<1..1024>` | `64` under Wine, Rust default elsewhere | Stack size of the pipeline worker threads. Under Wine, vkd3d-proton's DXIL to SPIR-V translation can recurse past the 2 MiB default. Reserved, not committed. `0` = Rust default (2 MiB). |
| `LARP_GUARD_HOT` | `<ms>`, `0` | `20` under Wine, `0` elsewhere | A guarded memory block the title writes again within this time of its guarding stays unguarded that long and is re-copied at each refresh instead. Fewer write faults and protection changes, which are far more costly under Wine. `0` = off. |
| `LARP_WINE_NO_SPARSE` | `0`, `1` | `1` under Wine, `0` elsewhere | No reserved (tiled) buffers: ray tracing structure memory, the positions pool and streamed geometry buffers are made whole. Works around an NVIDIA driver GPU VA mapping failure under Proton + vkd3d-proton (`intermapRegisterDmaMapping: Failed to insert new mapping node`) that took the whole PC down. `0` = keep reserved buffers. |
| `LARP_ANTILAG2` | `0`, `1` | `0` | AMD Radeon Anti-Lag 2 (AMD driver only): the driver paces each frame's start just before the title reads input. Off while frame generation runs. |
| `LARP_D3D12_DRED` | set / unset | unset | Device-removed data: on a device removal the log names the command each list stopped at and the faulting GPU address. Small CPU cost. |
| `LARP_SHADER_REPLACE` | `<folder>`, `0` | `bin\shader-replace` | Folder of replacement shaders; `0` runs every shader as translated (no folder needed). For bisecting `0x887A0005`. |
| `LARP_HEAP_FIRST_LANE` | `0`, `1` | `1` on Windows AMD (every AMD card), `0` on NVIDIA | Shader translation: scalarizes non-constant, uniform pixel-shader descriptor heap indices via `WaveReadLaneFirst` before the view/sampler heap clamp. Fixes `0x887A0006` (`DXGI_ERROR_DEVICE_HUNG`) view-heap page faults on Windows AMD (`amdxc64.dll`, RDNA 2/3/4 — #151, #636) without touching compute shaders (no green water/lights). Part of the shader cache key. |
| `LARP_HEAP_NONUNIFORM` | unset/`default`, `on`/`1`, `off`/`0`/`none`, `<hash1>,<hash2>` | compute shader `3e28ebd6128bd351` on AMD RX 6000 (RDNA 2) cards, none elsewhere | Shader translation: marks every non-constant descriptor heap index of the listed shaders non-uniform (`NonUniformResourceIndex`). Fixes the RX 6000 first-cutscene and damage-effect crash (#13). `on` uses the default list on any card, `off` marks none, a list of 16-digit hashes (`0x` allowed) replaces the list (`default` in it adds the default list). Kept short on purpose: marking every compute index crashed `amdxc64` on an RX 7800 XT. Also `heap_nonuniform` in `options.ini`. Part of the shader cache key. |
| `LARP_MESH_COUNTS` | `exact` | unset (off) | Shader translation test switch, ported from Darner (`DARNER_MESH_COUNTS`): mesh shaders declare the output counts they request instead of the declared maxima, and write each primitive once. Did not fix the RX 6000 crash it was tried for. Part of the shader cache key. |
| `LARP_PIPELINE_HOLD` | `all`, `drawn` | `all` | What the game is held at its menu for (the "compiling pipelines" count). `all`: every pipeline of the list of earlier runs. `drawn`: only the pipelines draws and dispatches asked for in earlier runs (`cache\pipelines\drawn-pipelines.txt` and `dispatched-pipelines.txt`, written with `LARP_KEEP_DRAWN`; every compute pipeline while no dispatch is listed); the rest is made after that in the background, beside the game, by fewer workers at a lower priority, and is not shown. A draw whose pipeline is not made yet waits for it as with `all` (with `LARP_PIPELINE_WAIT_MS` it is skipped for a frame instead; one-time draws and dispatches always wait). Falls back to `all` when the drawn list has fewer than 200 entries (first run, `LARP_KEEP_DRAWN=0`). Not part of the shader cache key. |
| `LARP_PIPELINE_BACKGROUND_THREADS` | `<1..32>` | `2` | With `LARP_PIPELINE_HOLD=drawn`: the workers that make the rest in the background once the game has its input. One more worker makes only what the game waits for; the others end. |
| `LARP_COMPILER_GUARD` | `0`/`off`, `1`/`on` | `1` on AMD GPUs, `0` elsewhere | Wraps host D3D12 `Create*PipelineState` calls in an MSVC SEH guard (`seh_guard.c`) that catches driver shader-compiler faults (access violation, illegal instruction, uncaught C++ exception), logs the faulting `module+rva` along with the exact title pipeline key, blob key, and shader stage hashes, and returns `E_FAIL` so compilation continues instead of crashing the process. Not part of the shader cache key. |
| `LARP_LOG_PIPELINE_COMPILE` | `1`/`stderr` or `<file path>` | unset (off) | Writes and flushes a `pipeline-compile` line (thread ID, mode, kind, title pipeline key, blob key, and shader stage hashes) immediately before every host `Create*PipelineState` call, plus `pipeline-compile-CRASH` lines when `LARP_COMPILER_GUARD` catches a fault. Useful for deterministic crash-hash identification with `LARP_PIPELINE_WORKERS=1`. |
| `LARP_PIPELINE_WORKERS` | `low`, `medium`, `high`, `max`, `<1..32>` | unset (alias for `LARP_PRELOAD_THREADS`) | Alias for `LARP_PRELOAD_THREADS` (checked first when set). |


## More switches found in code


Switches the code reads that were not listed above (mostly diagnostics and tuning). Values and defaults as the code reads them.


### Input, Mouse & DualSense

| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_MNK` | `1` (any other value or unset: off) | off | Mouse and keyboard on from the start; the `F10` menu switch can change it later. Also settable as the `darner_mouse` option, where the variable wins over the settings file; `0`/`1`/`off`/`on` are accepted there. |
| `LARP_NATIVE_MOUSE` | `0` | on | `0` never lets the mouse turn the camera and does not put the camera hook and raw mouse input in place at start. |
| `LARP_MNK_BINDINGS` | `<path to a bindings file>` | `bindings.ini` in the package folder (beside `series-x.cmd`), then in `bin\`, else Darner's built-in defaults | Bindings file for mouse and keyboard. A file that cannot be read falls back to the defaults with a warning. |
| `LARP_WHEEL_SENS` | float (`0.0005..0.1`, clamped) | `0.008` | Scroll-wheel sensitivity for mouse and keyboard mode. |
| `LARP_CONTROLS_INI` | `<path>` | `controls.ini` searched beside the package, in `bin\`, under `data\7952987A\`, then the working directory | Explicit `controls.ini` to read first. |
| `LARP_DUALSENSE` | `0`, `1`, anything else | auto | `0` reads no PlayStation pad; `1` reads PlayStation pads beside XInput pads; any other value or unset reads them only while XInput lists none. Also applies to DualShock 4. |
| `LARP_SDL_PATH` | `<folder>` | folder of the executable | Folder from which `SDL3.dll` is loaded. |
| `LARP_INPUT_SCRIPT` | `<path to a script file>` | unset (host input only) | Plays a scripted input on controller slot 0 on top of the host's input. Unset, unreadable or a bad line: the host's input alone. |

### Display, Presentation, Upscaling & Frame Generation

| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_FRAME_RATE` | integer `1..1000` (menu offers `30`, `40`, `60`) | settings file, else the title's | Frame-rate cap the title aims for. |
| `LARP_UPSCALER` | `off`, `dlss`, `fsr` (or `0`, `1`, `2`) | on (DLSS path is wanted unless `off`) | `off` leaves the title's own upscaler unhooked; `dlss`/`fsr` pick NVIDIA DLSS or AMD FSR in place of the title's. Changing it takes a reset (`When::Reset`). |
| `LARP_UPSCALER_SCALE` | float `0.33..1.0` | settings file, else the title's | Render size as a fraction of the output side while DLSS or FSR upscales. Menu names: native `1`, quality `0.667`, balanced `0.58`, performance `0.5`, ultra performance `0.333`. |
| `LARP_SHARPENING` | `off` or `0..1` | settings file, else the title's | Sharpening strength. |
| `LARP_BORDERLESS` | `0`, `1`, `off`, `on` | settings file | Borderless window setting. |
| `LARP_FRAME_GENERATION` | `off`, `2x`, `3x`, `4x`, or `0..4` (`0` off, `1`/`2` 2x, `3` 3x, `4` 4x) | settings file | Frame generation level. |
| `LARP_REFLEX` | `off`, `on`, `boost` | settings file | NVIDIA Reflex mode, matched by text only. |
| `LARP_TEXTURE_DETAIL` | `0`, `1`, `2` or `full`, `1 level down`, `2 levels down` | settings file | Texture mip levels dropped. |
| `LARP_NO_TEARING` | `1`, `on`, `true` | off | Turns off the tearing-allowed swap chain. Also makes borderless mode use the 1 px taller window that stays in DWM composed flip. |
| `LARP_BORDERLESS_COMPOSED` | `1`, `on`, `true` | off | Borderless window made 1 px taller than the monitor to stay in DWM Composed Flip, always topmost while active. Also happens automatically when the swap chain is larger than the monitor. |
| `LARP_BORDERLESS_EXACT` | `1`, `on`, `true` | off | Opts out of the 1 px adjustment above, keeping the window exactly monitor-sized even with an oversized swap chain or the two switches above. |
| `LARP_SWAP_BUFFERS` | `2..4` | `3` | Swap chain buffer count. Out of range: warns and uses 3. Frame generation presents several pictures per title frame, which is why 2 can stall. |
| `LARP_STRETCH` | `1` | off | `1` stretches the picture to the window instead of keeping the aspect ratio. |
| `LARP_FSR_PATH` | `<folder with amd_fidelityfx_loader_dx12.dll>` | unset: FSR cannot load (error `LARP_FSR_PATH unset`) | Where the FidelityFX loader is loaded from. |
| `LARP_FSR_VERSION` | upscaler version name (e.g. a version string the FidelityFX loader lists; matched exactly or as a prefix before `.`) | unset: the version the title asks for | Overrides the FSR upscaler version. |
| `LARP_DLSS_PRESET` | letter `A..O` or a number | `M` | DLSS preset. Letter maps A=1 ... O=15; anything else is M. |
| `LARP_DLSS_JITTER` | `negate` | unset (jitter as given) | `negate` negates the jitter handed to DLSS. |
| `LARP_PERF_OVERLAY` | anything except empty or `0` | off | Shows the performance panel from the start. |

### Shader & Pipelines

| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_BVH_FENCES` | `0`, `1` | `1` on AMD, `0` elsewhere | UAV device-memory fence after BVH-builder atomics. Part of the shader-cache key. |
| `LARP_MESH_EDGE_FLAGS` | `1` | off | Only exactly `1` counts; selects the corner-index-mask form of mesh translation (see `corner_index_mask`). Part of the shader-cache key. |
| `LARP_SHADER_OPT` | unset, `0`, or a number (decimal or `0x` hex) | unset: every clean-up pass | Which translated-program clean-up passes run: `0` none, otherwise bit set (1 dead code, 2 constants and identities, 4 one instruction for one value, 8 what a taken branch says, 16 one read per place in a block, 32 first-lane read of two host waves, 64 one read per place of an unchangeable buffer). Part of the shader-cache key. |
| `LARP_SHADER_LOOP_LIMIT` | integer >= 1 (decimal or `0x` hex) | built-in loop limit (`lower::LOOP_LIMIT`) | Per-lane iteration limit of translated loops. Read only in `diagnostics` builds. Part of the shader-cache key. |
| `LARP_LOOP_REPORT` | anything except `0` | off | `diagnostics` builds only: a lane stopped by the loop limit reports the program hash and loop offset, said once per loop. Part of the shader-cache key. |
| `LARP_HOST_MAX_WAVE` | `32`, `64` (must be a width the card supports) | the card's widest wave | Wave width shaders are translated for; the `larp translate` command accepts any integer. |
| `LARP_VIEW_HEAP` | `uncapped` | portable size | `uncapped` keeps the larger view heap where the card takes it; default is the portable size because AMD RDNA3 drew black with the larger one. |
| `LARP_VIEW_LIMIT` | integer (the null slot) | unset | `larp translate` only: translate as for a host whose view heap is capped at that slot. |
| `LARP_SKIP_PIPELINES` | comma-separated 16-hex-digit shader hashes | unset | Pipelines using any of these shaders are skipped. A non-16-digit entry is ignored with a warning. |
| `LARP_SHADER_SAVE` | `<folder>` | unset | Writes each shader as given (`.cdxil`) and as translated (`.dxil`), named `<hash>.<stage>`. |
| `LARP_SHADER_NAMES` | `<file of lines hash<TAB>name>` | unset | Names programs in card-time marks. |
| `LARP_DXIL` | `<path to dxil.dll>` | newest `x64\dxil.dll` under the Windows Kits `bin` folder | Where the DXIL validator is loaded from. |
| `LARP_PRELOAD_CPU` | same as `LARP_PRELOAD_THREADS` | unset | Older name for `LARP_PRELOAD_THREADS`; read only when that is unset. |
| `LARP_SUBRENDER_WORKERS` | integer between the title's built-in count and the most the build supports (up to 8) | the most the build supports | Number of recording threads. Out of range: warns and keeps the title's own. |
| `LARP_BCPACK_OLD_BC7` | `1` | off | A/B switch: reads BC7 BCPack data the pre-fix way (skip the word after the widths, 31 indices). Differs from the console decoder. |

### Memory, Streaming & Host Resources

| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_HOST_RAM_FLOOR_MB` | MiB; `0` turns it off | `768` | Least free physical RAM for making optional host copies (card-side shadow copies). Junk reads as the default. |
| `LARP_ALIAS_SHARE` | `0`, `1` | automatic: shares when the card's memory budget is under the built-in threshold | Whether host copies of the title's alias pool share memory as the title's resources share pages. |
| `LARP_DSTORAGE_CACHE_GB` | integer GiB | `256` | Size cap of the persistent DirectStorage decode cache; once reached, the store stops taking entries. |
| `LARP_RT_POSITIONS_MB` | `1..4095` MiB | `512` | Size of the ray-tracing positions pool; out-of-range or junk uses 512. |
| `LARP_RT_WHOLE` | any value (set) | unset | Makes ray-tracing structure memory and the positions pool whole buffers instead of reserved (tiled) ones even when the device has tiled resources, for frame captures. |
| `LARP_XMA_PRIORITY` | integer `-2..2` | `1` | Thread priority of the XMA audio decoder; `0` leaves it unchanged. |

### Debugging & Diagnostics

| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_LOG` | a `tracing` filter (e.g. `debug`, `larp_gpu=trace`) | `RUST_LOG`, then the built-in default | Log filter. |
| `LARP_STALL_S` | seconds; `0` never | `20` | Seconds without a new frame after which the stall is reported. |
| `LARP_STACKS` | comma-separated seconds from start (e.g. `60,120`) | unset | Prints every thread's stack at each listed time. |
| `LARP_D3D12_GBV` | any value (set) | unset | With `LARP_D3D12_DEBUG` also set: D3D12 GPU-based validation (state tracking off). |
| `LARP_NAME_OBJECTS` | any value (set) | unset | Names D3D12 objects (also on with DRED or Aftermath). |
| `LARP_NOTE_BUFFERS` | `1` | off | Logs host buffers and textures of 1 MiB or more when made and freed. |
| `LARP_ONE_QUEUE` | `1` | off | Runs the title's compute-queue submissions on the graphics host queue, in submit order, to tell whether a fault needs two queues. |
| `LARP_PIX` | any value (set) | unset | Loads PIX's capture libraries from the newest `%ProgramFiles%\Microsoft PIX` folder so PIX can attach. |
| `LARP_AFTERMATH` | `<folder>` (not under Wine) | unset (off) | Enables NVIDIA Aftermath GPU crash dumps into this folder; build with the `aftermath` feature. |
| `LARP_AFTERMATH_PATH` | `<folder holding the Aftermath DLL>` | the DLL name resolved by the normal DLL search | Where the Aftermath DLL is loaded from. |
| `LARP_CAPTURE` | `<folder>` | unset (off) | Saves every power-of-two-numbered presented frame as `frame-<n>.png` at half size; frames asked for on demand (F7 in diagnostics builds) are captured whole. |
| `LARP_CAPTURE_FRAMES` | integer count, or a comma list of frame numbers | `1` | With an on-demand capture: how many consecutive frames are captured; the same variable also lists frame numbers to save. |
| `LARP_CAPTURE_WORLD` | any value (set) | unset | With `LARP_CAPTURE`: saves every 16th frame before the world draws and, once a frame draws 500 or more, every nth frame after it. |
| `LARP_CAPTURE_WORLD_EVERY` | integer >= 1 | `8` | The `n` in the line above. |
| `LARP_DUMP_TARGETS` | any value (set) | unset | Diagnostics builds: dumps the render targets of the frames `LARP_CAPTURE_FRAMES` lists. |
| `LARP_DUMP_DRAW_BYTES` | `<hash>[:<follow>...][,...]` | unset | Diagnostics builds: dumps bytes a draw of that program reads, following pointers as the grammar in  describes. |
| `LARP_CARD_TIMES` | anything except empty or `0` | off | Sums the card's time by what ran, per list/program. |
| `LARP_GPU_TIMING` | any value (set) | unset | Diagnostics builds: runs and times each list of a submission separately, logging slow ones. Also turns off the late-present path. |
| `LARP_ASK_WHY` | `1` | off | Diagnostics: classifies every refresh of a host copy by who asked for it. |
| `LARP_WRITERS` | `1` | off | Names the first write to each 64 KiB block of write-watched title memory; costs a fault per write, so frame times mean nothing with it. |
| `LARP_WATCH_PICKS` | `<hash>:u<n>:s<slot>+<dword>:<offset>[,<offset>...][:s<slot>+<dword>@<byte>]` | unset | Logs the slots a program's draws pick by index when they change. Bad text: warns and is not watched. |
| `LARP_HEAP_CHECK` | `1` | off | Diagnostics builds: checks what went up against title memory at each flip and list submission. |
| `LARP_KEPT_CHECK` | `1` | off | Diagnostics builds: still detiles changes answered from the kept-mip store and compares hashes. |
| `LARP_STREAMED_FINAL_CHECK` | `1` | off | Diagnostics builds: checksums streamed-chunk final ranges at first copy and again once a frame. |
| `LARP_WCHEAP_FINAL_CHECK` | `1` | off | Same for the write-combined heap. |
| `LARP_DSTORAGE_CACHE_CHECK` | `1` | off | Diagnostics builds: decodes a DirectStorage cache hit as well and compares. |
| `LARP_VOICE_LOG` | `<ms>` (> 0) | off | Diagnostics builds: every `ms`, one line per enabled voice with samples decoded and taken. |
| `LARP_XMA_DUMP` | `<folder>` | unset | Diagnostics builds: dumps XMA contexts and input data to files there. |
| `LARP_TRACY_WAIT` | seconds | unset (no wait) | `tracy` builds: waits up to this long for a Tracy profiler to connect before starting. |
| `LARP_TRACY_FINE` | `1` | off | `tracy` builds: records the zones in the hottest paths. |
| `LARP_RECORD` | comma list of 8 or 16 hex digit program hash prefixes, each optionally `:c` (constants only, no textures) | unset (recorder off) | Pass recorder: saves the textures and constants a watched program's draws use. Names no valid program: off with a warning. |
| `LARP_RECORD_CROP` | `x,y,w,h` as fractions `0..1` | unset (whole textures) | Crops recorded textures of 64 texels or more a side. |
| `LARP_RECORD_FIRST` | integer >= 1 | `4` | Executions of a watched program recorded in full per frame. |
| `LARP_RECORD_COPIES` | integer | `64` | Texture copies a frame. |
| `LARP_RECORD_CONSTANTS` | integer | `512` | Constant ranges recorded a frame. |
| `LARP_RECORD_RING_MB` | MiB >= 1 | `2048` | Size of the ring of recent frames kept. |
| `LARP_RECORD_FLASH` | `1` | off | Detects a flash in the presented picture and saves the ring. |
| `LARP_RECORD_DEPTH` | `0`, other number | `1` | `0` leaves depth textures out of the copies. |
| `LARP_RECORD_POOL_MB` | MiB >= 1 | `1024` | Pool size for the recorder's copies. |
| `LARP_RECORD_CHUNK_MB` | MiB >= 1 | `128` | Size of a read-back chunk file. |
| `LARP_RECORD_BACKLOG_MB` | MiB >= 1 | `1536` | Most unwritten recorder data held. |
| `LARP_RECORD_TOGGLE_GB` | GiB >= 1 | `40` | Cap on one toggled recording session. |

### Offline tools & ignored tests (need a private cache or reference files)

| Variable | Values | Default | Description |
|---|---|---|---|
| `LARP_EMIT_DUMP` | `<folder>` | unset | `larp translate --list`: writes every emitted shader as a `.dxil` file there. |
| `LARP_WARP` | `1` | off | Shader-emit test host uses the WARP adapter instead of the default one. |
| `LARP_TEST_GBV` | any value (set) | unset | Shader-emit buffer tests: debug layer and GPU-based validation. |
| `LARP_LIST_BENCH_DIR` | `<private pipeline cache folder>` | unset (tests return early) | Input of the ignored offline tests in `larp-. |
| `LARP_DUMP_OUT` | `<folder>` | unset | Output folder of the offline translation-dump test. |
| `LARP_DUMP_PROGRAMS` | `all`, `all-compute`, or comma list of short hashes | empty (dumps none) | Which programs that test translates. |
| `LARP_DUMP_WAVE` | `32`, `64` | `64` | Wave width for that test; `32` is the RX 9000 workaround form. |
| `LARP_CHECK_DIR` | `<folder>` | `larp-shader-check` in local application data | Folder of the shader translation check tool. |
| `LARP_CHECK_CORPUS` | `<path to a cache's pipelines\created-shaders.bin>` | required on the first run | Source corpus the check freezes into `corpus.bin`. |
| `LARP_CHECK_PROFILE`, `LARP_CHECK_CORPUS_FILE`, `LARP_CHECK_OUT` | internal | set by the check tool for its own child process | Not for the user. |
| `LARP_XMA_REFERENCE` | `<folder>` | none | Ignored test: XMA decoder against reference files. |
| `LARP_XMA_STREAMS` | `<folder>` | none | Ignored test: walks saved XMA streams. |

