#!/bin/bash
# Run larp.exe on Linux under Wine/Proton with vkd3d-proton (D3D12 -> Vulkan).
#
#   LARP_GAME_DIR=/path/to/game scripts/run-linux.sh [larp run options]
#
# Environment (all optional except LARP_GAME_DIR):
#   LARP_GAME_DIR  unpacked game folder (Linux path)
#   LARP_HOME      folder with bin/larp.exe, data/, cache/   (default: repo root's ../Larp)
#   WINE           wine binary          (default: Proton - Experimental's, else `wine`)
#   WINEPREFIX     prefix with vkd3d-proton installed (default: ~/.local/share/larp/pfx)
# See docs/linux.md.
set -eu
: "${LARP_GAME_DIR:?set LARP_GAME_DIR to the unpacked game folder}"
HERE=$(cd "$(dirname "$0")/.." && pwd)
LARP_HOME=${LARP_HOME:-$HERE/../Larp}
PROTON="$HOME/.local/share/Steam/steamapps/common/Proton - Experimental"
if [ -z "${WINE:-}" ]; then
  if [ -x "$PROTON/files/bin/wine" ]; then WINE=$PROTON/files/bin/wine; else WINE=wine; fi
fi
export WINEPREFIX=${WINEPREFIX:-$HOME/.local/share/larp/pfx}
export WINEDEBUG=${WINEDEBUG:--all}
# The drivers' own shader caches: this game's pipelines need far more than their default limits.
# Started as a non-Steam game, Steam points them at steamapps/shadercache/<id>, a cache of their own beside
# the one a start from a terminal uses: the driver then compiles again what it already has (pipelines made
# from their blobs took up to 2.4 s instead of ~25 ms, the menu wait 5 min instead of 15 s). One cache for
# both, the drivers' own default, unless LARP_DRIVER_CACHE_DIR names another (or `steam` keeps Steam's).
if [ "${LARP_DRIVER_CACHE_DIR:-}" != steam ]; then
  export __GL_SHADER_DISK_CACHE=1
  export __GL_SHADER_DISK_CACHE_PATH="${LARP_DRIVER_CACHE_DIR:-$HOME/.cache/nvidia}"
  export MESA_SHADER_CACHE_DIR="${LARP_DRIVER_CACHE_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}}"
  mkdir -p "$__GL_SHADER_DISK_CACHE_PATH" "$MESA_SHADER_CACHE_DIR"
fi
export __GL_SHADER_DISK_CACHE_SIZE=${__GL_SHADER_DISK_CACHE_SIZE:-21474836480}
export __GL_SHADER_DISK_CACHE_SKIP_CLEANUP=${__GL_SHADER_DISK_CACHE_SKIP_CLEANUP:-1}
export MESA_SHADER_CACHE_MAX_SIZE=${MESA_SHADER_CACHE_MAX_SIZE:-20G}
# Proton's release for the log (its wine reports only "wine-<n>"); read by larp where it names the host.
PROTON_VERSION_FILE="$(dirname "$(dirname "$(dirname "$WINE")")")/version"
if [ -z "${LARP_PROTON_VERSION:-}" ] && [ -f "$PROTON_VERSION_FILE" ]; then
  LARP_PROTON_VERSION="$(awk '{print $2}' "$PROTON_VERSION_FILE")"
  export LARP_PROTON_VERSION
fi
# vkd3d-proton must be the native d3d12/dxgi; Wine's own vkd3d lacks what the layer needs.
export WINEDLLOVERRIDES="${WINEDLLOVERRIDES:+$WINEDLLOVERRIDES;}mscoree,mshtml=;d3d12,d3d12core,dxgi=n,b;d3dcompiler_47=n,b"
[ -f "$LARP_GAME_DIR/game_scarlett_master.exe" ] || { echo "no game_scarlett_master.exe in $LARP_GAME_DIR" >&2; exit 1; }
[ -f "$LARP_HOME/bin/larp.exe" ] || { echo "no larp.exe in $LARP_HOME/bin (see docs/linux.md)" >&2; exit 1; }
mkdir -p "$LARP_HOME/data" "$LARP_HOME/cache" "$WINEPREFIX"
# A new prefix has Wine's own d3d12/dxgi, which give "host device: no D3D12 device". With Proton's wine,
# put Proton's vkd3d-proton and DXVK DLLs into the prefix's system32 where they are not there yet.
# LARP_KEEP_PREFIX_DLLS=1 leaves the prefix's DLLs alone (a Proton update then no longer swaps a vkd3d-proton
# build that works for you for a new one, which also drops every compiled pipeline blob keyed to the old build).
SYS32="$WINEPREFIX/drive_c/windows/system32"
LIB="$(dirname "$(dirname "$WINE")")/lib/wine"
if [ -z "${LARP_KEEP_PREFIX_DLLS:-}" ] && [ -d "$LIB/vkd3d-proton/x86_64-windows" ]; then
  [ -f "$SYS32/kernel32.dll" ] || "$WINE" wineboot -u >/dev/null 2>&1 || true
  for pair in vkd3d-proton/d3d12.dll vkd3d-proton/d3d12core.dll dxvk/dxgi.dll; do
    from="$LIB/${pair%%/*}/x86_64-windows/${pair#*/}"
    to="$SYS32/${pair#*/}"
    if [ -f "$from" ] && ! cmp -s "$from" "$to"; then
      cp -f "$from" "$to" && echo "prefix: ${pair#*/} from Proton's ${pair%%/*}"
    fi
  done
fi
# A new pipeline otherwise blocks the frame until it is compiled (the log says "draws and dispatches wait
# for every pipeline being made, however long"): cap that wait so shader compiles do not hitch.
export LARP_PIPELINE_WAIT_MS=${LARP_PIPELINE_WAIT_MS:-8}
# Hold the title at its menu only for the pipelines earlier runs drew and dispatched, not for the whole
# list (tens of thousands after a translator update, hours under Wine); the rest is made beside the game.
# Every made pipeline is kept in the cache folder, so the next start only makes what is new.
export LARP_PIPELINE_HOLD=${LARP_PIPELINE_HOLD:-drawn}
# Also with no list of drawn pipelines yet (a first run, or one after a translator update).
export LARP_PIPELINE_HOLD_MIN=${LARP_PIPELINE_HOLD_MIN:-0}
# Every compute pipeline before the menu: one made in play stalls the title 0.3 to 4 s under Wine.
export LARP_PIPELINE_HOLD_COMPUTE=${LARP_PIPELINE_HOLD_COMPUTE:-all}
win() { printf 'Z:%s' "$(realpath "$1" | tr / '\\')"; }
GAME=$(win "$LARP_GAME_DIR"); DATA=$(win "$LARP_HOME/data"); CACHE=$(win "$LARP_HOME/cache")
export LARP_GAME_DIR=$GAME LARP_DATA_DIR=$DATA LARP_CACHE_DIR=$CACHE
# DLSS's model DLLs (nvngx_dlss.dll, nvngx_dlssg.dll), where the launchers on Windows look for them.
[ -n "${LARP_DLSS_PATH:-}" ] || [ ! -d "$LARP_HOME/bin/dlss" ] || export LARP_DLSS_PATH="$(win "$LARP_HOME/bin/dlss")"
cd "$LARP_HOME/bin"
exec "$WINE" larp.exe run --execute "$GAME\\game_scarlett_master.exe" "$@"
