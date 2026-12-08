# Linux (Wine / Proton + vkd3d-proton)

larp runs on Linux through Wine with **vkd3d-proton** as the D3D12 implementation. Any Vulkan GPU with
the features the title needs (NVIDIA, AMD, Intel) works; only an NVIDIA RTX 5070 Ti (32-lane waves) has been tested.

## Requirements

- Proton Experimental (Steam) or another recent Wine (`ntsync` helps), and a prefix with vkd3d-proton installed.
  With Proton's wine, `scripts/run-linux.sh` creates the prefix (`WINEPREFIX`, default
  `~/.local/share/larp/pfx`) and copies Proton's vkd3d-proton `d3d12`/`d3d12core` and DXVK `dxgi` into it;
  without them the log says `host device: no D3D12 device`.
- A current Vulkan driver (Mesa RADV or NVIDIA proprietary).
- The same game folder and `Larp\` layout as on Windows ([setup](setup-and-quickstart.md)).

## Build

```bash
sudo pacman -S directx-shader-compiler        # or any native `dxc`; or set DXC=/path/to/dxc
cargo install cargo-xwin
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release -p larp --target x86_64-pc-windows-msvc --locked
```

Copy `target/x86_64-pc-windows-msvc/release/larp.exe` to `Larp/bin/` and
`target/shader-replace/` to `Larp/bin/shader-replace/` (build.rs compiles the replacements there).

## Launcher (graphical)

`scripts/launcher-linux.sh` is the Linux counterpart of `launcher.cmd` / `configure.cmd` /
`series-s.cmd` / `series-x.cmd`, with dialogs through zenity (or kdialog). It asks for the game folder and
the `Larp` folder once. Before each start (switchable off) it shows the **start options**, the ones the game
reads only when it starts: console profile (recommended from the card's memory: 12 GB or more Series X, else
Series S), output size (ultrawide included), display mode, compile threads and the frame-rate cap
(`uncapped` = `LARP_FRAME_RATE=1000`; the `F10` menu offers only 30/40/60). Everything else is in the
`F10` menu in game. It then starts the game through `scripts/run-linux.sh` with the log in
`Larp/logs/`, opens the logs folder and packs them for a bug report (`zip-logs`). Settings are kept in
`~/.config/larp-amd/launcher.conf`.

**Add to Steam:** *Games → Add a Non-Steam Game → Browse…* → `scripts/launcher-linux.sh`; in the game's
*Properties* set *Launch Options* to `--start` (starts with the saved settings, no menu) and leave
*Compatibility* off — the script runs Proton's wine itself. Disable *Steam Input* there if a PlayStation pad
shows up twice.

## Run

```bash
LARP_GAME_DIR=/path/to/game scripts/run-linux.sh              # Series X
LARP_GAME_DIR=/path/to/game scripts/run-linux.sh --console series-s
```

**The overrides matter.** Without `WINEDLLOVERRIDES="d3d12,d3d12core,dxgi=n,b"` Wine uses its own
D3D12 and the start fails with `host device: no D3D12 device ... Invalid parameter (0x80070057)`,
then `WaterTarget: no host copy` (exit 9). `scripts/run-linux.sh` sets them. The Agility SDK's
`D3D12\` folder is not needed: vkd3d-proton does not read `D3D12SDKVersion`/`D3D12SDKPath`.

## Lighting: Microsoft's `d3dcompiler_47.dll`

The ray tracing passes are compiled at start with `D3DCompile`. Wine's built-in `d3dcompiler_47`
cannot compile them (`host ray tracing: a pass of ours does not compile ... Method 'Load4' is not
defined on type 'RWByteAddressBuffer'`), so host ray tracing stays off and the programs that use
ray queries are dropped: the picture is dark and hazy. Put Microsoft's `d3dcompiler_47.dll`
(`winetricks d3dcompiler_47`, or a copy from a Windows install) in `Larp/bin/` next to `larp.exe`;
`scripts/run-linux.sh` already prefers it (`d3dcompiler_47=n,b`).

## Frame hitches

`scripts/run-linux.sh` sets `LARP_PIPELINE_WAIT_MS=8` (override it in the environment; `0` turns it
off). Without it every new pipeline blocks the frame until vkd3d-proton has compiled it, which shows
as stalls for the first minutes of a session, while ~20,000 pipelines are made in the background.

## Start-up compilation

larp holds the title at its menu while it makes the pipelines of earlier runs. With the default
`LARP_PIPELINE_HOLD=all` that is the whole list. After an update that changes the shader translator,
every shader is translated again and the list is made from scratch: about 50,000 pipelines at 2–4 a
second under Wine on a 16-thread CPU, which is several hours. `scripts/run-linux.sh` therefore sets
`LARP_PIPELINE_HOLD=drawn` with `LARP_PIPELINE_HOLD_MIN=0`: the menu waits only for the pipelines
that earlier runs drew and dispatched (`cache/pipelines/drawn-pipelines.txt`,
`dispatched-pipelines.txt`; every compute pipeline while fewer than 200 are listed), also when that list is
still empty. It also sets `LARP_PIPELINE_HOLD_COMPUTE=all`: every compute pipeline is made before
the menu, because one made in play stalls the game 0.3 to 4 s and loading the world meets them one
after another (a freeze of minutes). The rest is made
beside the game by `LARP_PIPELINE_BACKGROUND_THREADS` workers (default 2). Translated shaders
(`cache/shaders/`) and compiled pipelines (vkd3d-proton's blobs in `cache/pipelines/`) are written as
they are made, so a start after a closed or crashed session goes on where it stopped. Until the
background compile is done, objects whose pipeline is not made yet are drawn a moment late. Keep
`LARP_CACHE_DIR` the same between runs. While held, the compile workers are one per logical
processor by default; leave `LARP_PRELOAD_THREADS` unset to keep that. The overlay (`F9`) also shows VRAM near the card's budget on 16 GB cards; `--stream-budget <MB>`
lowers the streamed-texture budget if texture streaming stutters.

## Caches

Three caches make a start after the first one short; keep all of them between runs.

| Cache | Where | Keyed on | Size here (one game, two larp versions) |
|---|---|---|---|
| larp's translated shaders | `Larp/cache/shaders/` | the shader translator's sources | 3.2 GB |
| vkd3d-proton's pipeline blobs | `Larp/cache/pipelines/blobs-<id>/` | vkd3d-proton's build, its shader interface and the driver's cache UUID | 19 GB |
| the driver's own shader cache | NVIDIA: `~/.cache/nvidia/GLCache`; Mesa: `~/.cache/mesa_shader_cache_db` | the driver | 13 GB (NVIDIA) |

- The larp caches live in `LARP_HOME/cache` on the Linux side, not in the Wine prefix, so a new prefix or
  Proton version keeps them. `scripts/run-linux.sh` passes the folder as `LARP_CACHE_DIR`.
- A larp update that changes the shader translator translates every shader again (the log says
  `shader cache: keyed by the translator's sources`): the first start after it compiles everything once.
  A Proton or driver update starts a new `blobs-<id>` folder; the old one can then be deleted.
- Blobs of pipelines an older translation made stay in the folder; after a translator update it grows by the
  new set. Deleting `blobs-<id>` costs one full compilation and frees the space.
- The NVIDIA driver's default cache limit is far below what this game needs, and it is shared by every
  game. `scripts/run-linux.sh` sets `__GL_SHADER_DISK_CACHE_SIZE=21474836480` (20 GiB) and
  `__GL_SHADER_DISK_CACHE_SKIP_CLEANUP=1` unless they are set already; for Mesa it sets
  `MESA_SHADER_CACHE_MAX_SIZE=20G`. Set them yourself to use other sizes.
- Steam, starting larp as a non-Steam game, points the driver caches at `steamapps/shadercache/<id>`,
  apart from the one a start from a terminal uses, so each way of starting compiled the same programs
  again (measured: a 5 min menu wait from Steam, 15 s from a terminal, the same larp caches).
  `scripts/run-linux.sh` uses the drivers' default folders for both; `LARP_DRIVER_CACHE_DIR=<folder>`
  picks another, `LARP_DRIVER_CACHE_DIR=steam` keeps Steam's.

## Steady frame rate

Without DLSS or FSR the title upscales itself from 2/3 of the output, so a 4K output on a 16 GB card
with host ray tracing on is GPU-bound (overlay `F9`: GPU ~98 %, 20-25 fps against the 33 ms frame of
the 30 fps cap). Lower the load in the `F10` menu, which applies at once: **Render scale (title's)**
`1/2`, or **Resolution** `2560x1440` (next start). Edits to `settings.ini` while the game runs are not
read, and the menu overwrites them.

## DLSS and DLSS frame generation

DLSS works under Proton on NVIDIA cards through the prefix's NVAPI and NGX: `nvapi64.dll`
(dxvk-nvapi) and `nvngx.dll`/`_nvngx.dll` (the driver's `/usr/lib/nvidia/wine`) in the prefix's
`drive_c/windows/system32`, as a Proton prefix with NVAPI enabled has them. larp then needs only the
model DLLs: put `nvngx_dlss.dll` (and `nvngx_dlssg.dll` for frame generation) in `Larp/bin/dlss`,
which `scripts/run-linux.sh` names in `LARP_DLSS_PATH` when it exists (or set `LARP_DLSS_PATH` to
another folder as a Wine path, for example `Z:\home\you\dlss`). Without
them the log says `DLSS is not available (SuperSampling.Available Some(0) ...; model folder none)`.
With them it says `DLSS: NGX core C:\Windows\System32\_nvngx.dll, model folder ...` and
`frame generation by DLSS available`. Set `upscaler = dlss`, `upscaler_mode` and, for frame
generation, `frame_generation = 2x` and `frame_generator = dlss` in `settings.ini` (or `F10`).

Measured on an RTX 5070 Ti, 4K output, DLSS performance (1920x1088 rendered), 2x: about 23
rendered and 49 shown pictures a second. Frame generation smooths what is shown; input still
follows the rendered rate.

## Controllers

Not yet tested with a PlayStation pad on Linux; reports welcome.

- **DualSense / DualShock 4 natively** (`docs/controls-and-input.md`): larp opens the pad's HID device, which
  under Wine is the host's `/dev/hidraw*`. That needs read/write access for your user. Steam installs
  `/usr/lib/udev/rules.d/60-steam-input.rules`, which grants it (`TAG+="uaccess"`) for Sony's pads; without
  Steam, add the same lines, for example in `/etc/udev/rules.d/70-larp-playstation.rules`:

  ```
  KERNEL=="hidraw*", ATTRS{idVendor}=="054c", ATTRS{idProduct}=="0ce6", MODE="0660", TAG+="uaccess"
  KERNEL=="hidraw*", ATTRS{idVendor}=="054c", ATTRS{idProduct}=="0df2", MODE="0660", TAG+="uaccess"
  KERNEL=="hidraw*", ATTRS{idVendor}=="054c", ATTRS{idProduct}=="09cc", MODE="0660", TAG+="uaccess"
  KERNEL=="hidraw*", ATTRS{idVendor}=="054c", ATTRS{idProduct}=="05c4", MODE="0660", TAG+="uaccess"
  ```

  (DualSense, DualSense Edge, DualShock 4 v2 and v1), then `sudo udevadm control --reload && sudo udevadm
  trigger` and reconnect the pad. Over Bluetooth the same rules apply (`KERNELS=="*054C:0CE6*"` matches there
  if `ATTRS` does not).
- **Steam Input**: started as a non-Steam game, Steam may wrap the pad in a virtual Xbox pad as well, and the
  game then sees two pads (double input). In Steam: the game's *Properties → Controller → Disable Steam Input*.
- **Other pads** reach the game through XInput (Wine's own mapping). `SDL3.dll` in `Larp/bin` (or the folder in
  `LARP_SDL_PATH`) adds SDL's gamepad database; the log says `SDL3.dll not loaded` without it.

## Saves

Same layout as Windows: `Larp/data/7952987A/saves` and `.../storage`. Saves are compatible with
Darner, VIctory and FoxHound; keep a backup before the first run.

## Known limits

- A few compute programs that need a 64-lane wave are refused on 32-lane GPUs by vkd3d-proton
  (`Required WaveSize range [64, 64]`, log line `host pipeline: refused`); three at the title screen
  on an RTX 5070 Ti. The affected effects are not drawn.
- DLSS, DLSS frame generation and Reflex work on NVIDIA through Proton's NVAPI/NGX (see above);
  FSR works where its DLLs are present.
- Hardware ray tracing follows what vkd3d-proton exposes.
