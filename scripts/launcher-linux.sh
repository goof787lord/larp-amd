#!/bin/bash
# Graphical launcher for larp on Linux (Wine/Proton + vkd3d-proton): the Linux counterpart of
# configure.cmd, series-s.cmd and series-x.cmd. Dialogs through zenity (or kdialog on KDE without it).
#
#   scripts/launcher-linux.sh            menu
#   scripts/launcher-linux.sh --start    start with the saved settings (for Steam / a desktop entry)
#   scripts/launcher-linux.sh --selftest checks without dialogs
#
# Settings: ${XDG_CONFIG_HOME:-~/.config}/larp-amd/launcher.conf (GAME_DIR, LARP_HOME, CONSOLE).
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
CONF_DIR=${XDG_CONFIG_HOME:-$HOME/.config}/larp-amd
CONF=$CONF_DIR/launcher.conf
GAME_DIR="" LARP_HOME="" CONSOLE=auto
# shellcheck disable=SC1090
[ -f "$CONF" ] && . "$CONF"
LARP_HOME=${LARP_HOME:-$(cd "$HERE/../.." 2>/dev/null && pwd)/Larp}

save() {
  mkdir -p "$CONF_DIR"
  printf 'GAME_DIR=%q\nLARP_HOME=%q\nCONSOLE=%q\n' "$GAME_DIR" "$LARP_HOME" "$CONSOLE" >"$CONF"
}

# The card's memory in MiB: NVIDIA through nvidia-smi, AMD/Intel through the kernel's DRM files.
vram_mb() {
  local mb=0 v f
  if command -v nvidia-smi >/dev/null 2>&1; then
    v=$(nvidia-smi --query-gpu=memory.total --format=csv,noheader,nounits 2>/dev/null | sort -n | tail -1)
    [ -n "$v" ] && mb=${v%%.*}
  fi
  for f in /sys/class/drm/card*/device/mem_info_vram_total; do
    [ -r "$f" ] || continue
    v=$(($(cat "$f") / 1048576))
    [ "$v" -gt "$mb" ] && mb=$v
  done
  echo "$mb"
}

# 12 GB or more: Xbox Series X; less: Series S (as the Windows launcher picks).
console_for() { if [ "${1:-0}" -ge 11500 ]; then echo series-x; else echo series-s; fi; }

ui=""
if command -v zenity >/dev/null 2>&1; then ui=zenity; elif command -v kdialog >/dev/null 2>&1; then ui=kdialog; fi

info() { if [ "$ui" = zenity ]; then zenity --info --title=larp --width=480 --text="$1"; else kdialog --title larp --msgbox "$1"; fi; }
error() { if [ "$ui" = zenity ]; then zenity --error --title=larp --width=480 --text="$1"; else kdialog --title larp --error "$1"; fi; }
pick_dir() {
  if [ "$ui" = zenity ]; then zenity --file-selection --directory --title="$1" ${2:+--filename="$2/"}
  else kdialog --title "$1" --getexistingdirectory "${2:-$HOME}"; fi
}

configured() { [ -f "$GAME_DIR/game_scarlett_master.exe" ] && [ -f "$LARP_HOME/bin/larp.exe" ]; }

start_game() {
  configured || { error "Set the game folder and the Larp folder first (Settings)."; return 1; }
  local console=$CONSOLE
  [ "$console" = auto ] && console=$(console_for "$(vram_mb)")
  mkdir -p "$LARP_HOME/logs"
  local log
  log="$LARP_HOME/logs/run-$(date +%Y%m%d-%H%M%S).log"
  LARP_GAME_DIR=$GAME_DIR LARP_HOME=$LARP_HOME "$HERE/run-linux.sh" --console "$console" "$@" >"$log" 2>&1
}

settings() {
  local d
  d=$(pick_dir "Folder with game_scarlett_master.exe" "$GAME_DIR") && GAME_DIR=$d
  [ -f "$GAME_DIR/game_scarlett_master.exe" ] || error "No game_scarlett_master.exe in $GAME_DIR."
  d=$(pick_dir "Larp folder (with bin/larp.exe)" "$LARP_HOME") && LARP_HOME=$d
  [ -f "$LARP_HOME/bin/larp.exe" ] || error "No bin/larp.exe in $LARP_HOME."
  local mb auto pick
  mb=$(vram_mb); auto=$(console_for "$mb")
  if [ "$ui" = zenity ]; then
    pick=$(zenity --list --radiolist --title=larp --text="Console profile (card: ${mb} MiB)" --width=480 --height=260 \
      --column="" --column=Profile --column=What \
      TRUE auto "Recommended for this card: $auto" FALSE series-x "Full picture (12 GB or more)" \
      FALSE series-s "Lower detail, less memory (8–10 GB)" --print-column=2)
  else
    pick=$(kdialog --title larp --radiolist "Console profile (card: ${mb} MiB)" auto "Recommended: $auto" on \
      series-x "Full picture (12 GB or more)" off series-s "Lower detail (8–10 GB)" off)
  fi
  [ -n "$pick" ] && CONSOLE=$pick
  save
}

steam_help() {
  info "Add larp to Steam:\n\n1. Steam → Games → Add a Non-Steam Game → Browse… → $HERE/launcher-linux.sh\n2. In the game's Properties set Launch Options to:  --start\n3. Properties → Compatibility: leave it off (the script runs Proton's wine itself).\n4. Properties → Controller: Disable Steam Input if a PlayStation pad shows up twice."
}

if [ "${1:-}" = --selftest ]; then
  [ "$(console_for 16303)" = series-x ] && [ "$(console_for 8192)" = series-s ] && [ "$(console_for 12288)" = series-x ] || { echo FAIL console_for; exit 1; }
  echo "vram $(vram_mb) MiB -> $(console_for "$(vram_mb)"); ui=${ui:-none}; conf=$CONF"
  echo ok; exit 0
fi
if [ "${1:-}" = --start ]; then shift; start_game "$@"; exit; fi
[ -n "$ui" ] || { echo "Install zenity (or use KDE's kdialog), or run scripts/run-linux.sh." >&2; exit 1; }

while :; do
  state="not set up yet"; configured && state="$GAME_DIR, profile $CONSOLE"
  if [ "$ui" = zenity ]; then
    action=$(zenity --list --title="larp" --text="$state" --width=520 --height=330 --column=Action --column=What \
      start "Start the game" settings "Game folder, Larp folder, console profile" steam "Add to Steam" \
      logs "Open the logs folder" zip "Pack logs for a bug report (larp zip-logs)" quit "Close" --print-column=1)
  else
    action=$(kdialog --title larp --menu "$state" start "Start the game" settings "Settings" steam "Add to Steam" \
      logs "Open the logs folder" zip "Pack logs for a bug report" quit "Close")
  fi
  case "$action" in
    start) start_game & exit 0 ;;
    settings) settings ;;
    steam) steam_help ;;
    logs) mkdir -p "$LARP_HOME/logs" && xdg-open "$LARP_HOME/logs" >/dev/null 2>&1 & ;;
    zip) if out=$(LARP_HOME=$LARP_HOME "$HERE/run-linux.sh" zip-logs 2>&1); then
           info "$(printf '%s' "$out" | tail -1)"
         else
           error "zip-logs failed:\n$(printf '%s' "$out" | tail -3)"
         fi ;;
    *) exit 0 ;;
  esac
done
