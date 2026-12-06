# Linux (Wine / Proton + vkd3d-proton)

larp runs on Linux through Wine with **vkd3d-proton** as the D3D12 implementation. Any Vulkan GPU with
the features the title needs (NVIDIA, AMD, Intel) works; only an NVIDIA RTX 5070 Ti (32-lane waves) has been tested.

## Requirements

- Proton Experimental (Steam) or another recent Wine (`ntsync` helps), and a prefix with vkd3d-proton installed
  (a `umu-run`/Proton prefix has it).
- A current Vulkan driver (Mesa RADV or NVIDIA proprietary).
- The same game folder and `Larp\` layout as on Windows ([setup](setup-and-quickstart.md)).

## Build

```bash
sudo pacman -S directx-shader-compiler        # or any native `dxc`; or set DXC=/path/to/dxc
cargo install cargo-xwin
cargo xwin build --release -p larp --target x86_64-pc-windows-msvc --locked
```

Copy `target/x86_64-pc-windows-msvc/release/larp.exe` to `Larp/bin/` and
`target/shader-replace/` to `Larp/bin/shader-replace/` (build.rs compiles the replacements there).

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
`LARP_PRELOAD_THREADS=medium` (default `high`) also limits the background compile workers so they
take less CPU from the game. Both switches are untested on a long session. The overlay (`F9`) also shows VRAM near the card's budget on 16 GB cards; `--stream-budget <MB>`
lowers the streamed-texture budget if texture streaming stutters.

## Steady frame rate

With no DLSS (Windows-only) and no FSR folder, the title upscales itself from 2/3 of the output, so a
4K output on a 16 GB card with host ray tracing on is GPU-bound (overlay `F9`: GPU ~98 %, 20-25 fps
against the 33 ms frame of the 30 fps cap). Lower the load in the `F10` menu, which applies at once:
**Render scale (title's)** `1/2`, or **Resolution** `2560x1440` (next start). Edits to `settings.ini`
while the game runs are not read, and the menu overwrites them.

## Saves

Same layout as Windows: `Larp/data/7952987A/saves` and `.../storage`. Saves are compatible with
Darner, VIctory and FoxHound; keep a backup before the first run.

## Known limits

- A few compute programs that need a 64-lane wave are refused on 32-lane GPUs by vkd3d-proton
  (`Required WaveSize range [64, 64]`, log line `host pipeline: refused`); three at the title screen
  on an RTX 5070 Ti. The affected effects are not drawn.
- DLSS/NGX and Reflex are Windows-only; FSR works where its DLLs are present.
- Hardware ray tracing follows what vkd3d-proton exposes.
