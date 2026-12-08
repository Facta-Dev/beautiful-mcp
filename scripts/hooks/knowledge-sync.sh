#!/usr/bin/env bash
# knowledge-sync — Claude Code PostToolUse hook (Write|Edit|MultiEdit|
# NotebookEdit): after any edit, refresh the repo's code knowledge in the
# background, never blocking the session:
#   codegraph sync -q <root>   when a .codegraph/ index exists (incremental;
#                              safe alongside the MCP daemon's writer lock)
#   graphify update <root>     when graphify-out/graph.json exists (AST-only,
#                              no LLM; 600s cap — the same budget graphify's
#                              own post-commit hook uses)
# Debounce: 2s settle window, then a per-repo mkdir lock (atomic on POSIX;
# no flock dependency) so a burst of edits coalesces into one sync; a sync
# blocked by a still-running previous one is picked up by the next edit
# (eventual consistency per repo). A lock older than 15 minutes is reclaimed.
# ponytail: per-repo lock dir (~/.cache-style cksum of the repo root); a
# shared per-repo daemon/queue is the upgrade if cross-repo bursts become hot.
set -u
input=$(cat)
c=$(printf '%s' "$input" | python3 -c 'import json,sys
try: print(json.load(sys.stdin).get("cwd") or "")
except Exception: pass' 2>/dev/null)
[ -n "$c" ] && [ -d "$c" ] || exit 0
root=$(git -C "$c" rev-parse --show-toplevel 2>/dev/null) || exit 0
[ -z "$root" ] && exit 0
# Portability: macOS ships bash 3.2 and no flock; cksum is POSIX; `timeout`
# is GNU coreutils, so guard it. mkdir is the atomic lock primitive.
lockdir="/tmp/knowledge-sync-$(printf '%s' "$root" | cksum | cut -d' ' -f1).lock"
nohup bash -c '
  root="$1"; lock="$2"
  if [ -d "$lock" ] && [ -n "$(find "$lock" -mmin +15 2>/dev/null)" ]; then
    rmdir "$lock" 2>/dev/null
  fi
  mkdir "$lock" 2>/dev/null || exit 0
  trap "rmdir \"$lock\" 2>/dev/null" EXIT
  sleep 2
  run_bounded() {
    secs="$1"; shift
    if command -v timeout >/dev/null 2>&1; then timeout "$secs" "$@"; else "$@"; fi
  }
  if [ -d "$root/.codegraph" ]; then run_bounded 120 codegraph sync -q "$root" >/dev/null 2>&1; fi
  if [ -f "$root/graphify-out/graph.json" ]; then run_bounded 600 graphify update "$root" >/dev/null 2>&1; fi
' bash "$root" "$lockdir" >/dev/null 2>&1 &
exit 0
