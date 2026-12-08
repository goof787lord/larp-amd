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
# Start options (the ones the game cannot change while it runs, or not that far): output size,
# display mode, compile threads, frame-rate cap beyond the menu's 60, ask before each start.
RESOLUTION=default DISPLAY_MODE=borderless THREADS=auto FRAME_CAP=uncapped ASK_AT_START=yes
# shellcheck disable=SC1090
[ -f "$CONF" ] && . "$CONF"
LARP_HOME=${LARP_HOME:-$(cd "$HERE/../.." 2>/dev/null && pwd)/Larp}

save() {
  mkdir -p "$CONF_DIR"
  printf 'GAME_DIR=%q\nLARP_HOME=%q\nCONSOLE=%q\nRESOLUTION=%q\nDISPLAY_MODE=%q\nTHREADS=%q\nFRAME_CAP=%q\nASK_AT_START=%q\n' \
    "$GAME_DIR" "$LARP_HOME" "$CONSOLE" "$RESOLUTION" "$DISPLAY_MODE" "$THREADS" "$FRAME_CAP" "$ASK_AT_START" >"$CONF"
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

# Values with the current one first (zenity's form combos start at the first value).
first() { local cur=$1; shift; printf '%s' "$cur"; for v in "$@"; do [ "$v" = "$cur" ] || printf '|%s' "$v"; done; }

# The options the game reads only at start. Returns 1 if cancelled.
start_settings() {
  local mb auto out
  mb=$(vram_mb); auto=$(console_for "$mb")
  if [ "$ui" = zenity ]; then
    out=$(zenity --forms --title="larp — start options" --width=520 \
      --text="These take effect when the game starts; everything else is in the F10 menu in game.\nCard memory: ${mb} MiB (recommended profile: $auto)." \
      --add-combo="Console profile" --combo-values="$(first "$CONSOLE" auto series-x series-s)" \
      --add-combo="Output size" --combo-values="$(first "$RESOLUTION" default 3840x2160 2560x1440 3440x1440 1920x1080 2560x1080 1280x720)" \
      --add-combo="Display" --combo-values="$(first "$DISPLAY_MODE" borderless windowed fullscreen)" \
      --add-combo="Compile threads" --combo-values="$(first "$THREADS" auto max high medium low)" \
      --add-combo="Frame-rate cap" --combo-values="$(first "$FRAME_CAP" uncapped 60 40 30 game)" \
      --add-combo="Show this before each start" --combo-values="$(first "$ASK_AT_START" yes no)" \
      --separator='|') || return 1
    IFS='|' read -r CONSOLE RESOLUTION DISPLAY_MODE THREADS FRAME_CAP ASK_AT_START <<<"$out"
  else
    CONSOLE=$(kdialog --title larp --combobox "Console profile (recommended: $auto)" auto series-x series-s --default "$CONSOLE") || return 1
    RESOLUTION=$(kdialog --title larp --combobox "Output size" default 3840x2160 2560x1440 3440x1440 1920x1080 2560x1080 1280x720 --default "$RESOLUTION") || return 1
    DISPLAY_MODE=$(kdialog --title larp --combobox "Display" borderless windowed fullscreen --default "$DISPLAY_MODE") || return 1
    THREADS=$(kdialog --title larp --combobox "Compile threads" auto max high medium low --default "$THREADS") || return 1
    FRAME_CAP=$(kdialog --title larp --combobox "Frame-rate cap" uncapped 60 40 30 game --default "$FRAME_CAP") || return 1
    kdialog --title larp --yesno "Show these options before each start?" && ASK_AT_START=yes || ASK_AT_START=no
  fi
  save
}

start_game() {
  configured || { error "Set the game folder and the Larp folder first (Settings)."; return 1; }
  local console=$CONSOLE
  [ "$console" = auto ] && console=$(console_for "$(vram_mb)")
  mkdir -p "$LARP_HOME/logs"
  local log
  log="$LARP_HOME/logs/run-$(date +%Y%m%d-%H%M%S).log"
  [ "$RESOLUTION" = default ] || export LARP_RESOLUTION=$RESOLUTION
  export LARP_DISPLAY_MODE=$DISPLAY_MODE
  [ "$THREADS" = auto ] || export LARP_PRELOAD_THREADS=$THREADS
  # The F10 menu offers 30/40/60; uncapped is 1000, the highest the variable takes. `game`: the title's own.
  case "$FRAME_CAP" in uncapped) export LARP_FRAME_RATE=1000 ;; game) ;; *) export LARP_FRAME_RATE=$FRAME_CAP ;; esac
  LARP_GAME_DIR=$GAME_DIR LARP_HOME=$LARP_HOME "$HERE/run-linux.sh" --console "$console" "$@" >"$log" 2>&1
}

settings() {
  local d
  d=$(pick_dir "Folder with game_scarlett_master.exe" "$GAME_DIR") && GAME_DIR=$d
  [ -f "$GAME_DIR/game_scarlett_master.exe" ] || error "No game_scarlett_master.exe in $GAME_DIR."
  d=$(pick_dir "Larp folder (with bin/larp.exe)" "$LARP_HOME") && LARP_HOME=$d
  [ -f "$LARP_HOME/bin/larp.exe" ] || error "No bin/larp.exe in $LARP_HOME."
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
if [ "${1:-}" = --start ]; then
  shift
  # From Steam or a desktop entry: the start options first, unless switched off there.
  if [ "$ASK_AT_START" = yes ] && [ -n "$ui" ]; then start_settings || exit 0; fi
  start_game "$@"; exit
fi
[ -n "$ui" ] || { echo "Install zenity (or use KDE's kdialog), or run scripts/run-linux.sh." >&2; exit 1; }

while :; do
  state="not set up yet"; configured && state="$GAME_DIR, profile $CONSOLE"
  if [ "$ui" = zenity ]; then
    action=$(zenity --list --title="larp" --text="$state" --width=520 --height=330 --column=Action --column=What \
      start "Start the game" options "Start options (output size, display, profile)" settings "Game folder, Larp folder" steam "Add to Steam" \
      logs "Open the logs folder" zip "Pack logs for a bug report (larp zip-logs)" quit "Close" --print-column=1)
  else
    action=$(kdialog --title larp --menu "$state" start "Start the game" options "Start options" settings "Settings" steam "Add to Steam" \
      logs "Open the logs folder" zip "Pack logs for a bug report" quit "Close")
  fi
  case "$action" in
    start) if [ "$ASK_AT_START" = no ] || start_settings; then start_game & exit 0; fi ;;
    options) start_settings ;;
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
