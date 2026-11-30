#!/usr/bin/env bash
# Previews Revival's screens outside the game (#97): compiles our scripts (make-flash.py), makes the screens from this
# machine's game files as the launcher does (the yo3-data example screen_preview), and writes a page that plays them
# in Ruffle's web build, for a browser (the Desktop app's browser pane, through the `flash-preview` server of
# .claude/launch.json: http://127.0.0.1:18091/?s=SCREEN). GameDelegate calls do nothing there (no game behind them),
# so a screen shows its preview data. Ruffle's desktop build needs a GPU, which a private display hasn't.
#
# Usage: tools/mod/preview-flash.sh [SCREEN [SECONDS]]
#   (re)makes logs/preview/files/, then plays SCREEN (default yo3_tag_team) in headless Chrome for SECONDS (default 8)
#   and saves logs/preview/SCREEN.png (tools/mod/preview-shot.mjs: no window anywhere). With SCREEN `-`, only makes.
# Needs: Ruffle's web build (RUFFLE_WEB, default logs/tools/ruffle-web: the official "web-selfhosted" release), ffdec
# (only to compile), Node and Chrome for the shot (CHROME, default google-chrome-stable).
case "${1:-}" in -h|--help) awk 'NR>1 && /^#/{sub(/^# ?/,""); print; next} NR>1{exit}' "$0"; exit 0 ;; esac
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
RUFFLE_WEB="${RUFFLE_WEB:-$ROOT/logs/tools/ruffle-web}"
WORK="$ROOT/logs/preview/files"
[ -f "$RUFFLE_WEB/ruffle.js" ] || { echo "no Ruffle web build at $RUFFLE_WEB (set RUFFLE_WEB)" >&2; exit 1; }
"$ROOT/tools/mod/make-flash.py"
cargo run -q --release -p yo3-data --example screen_preview -- "$WORK" >/dev/null
rm -rf "$WORK/ruffle" && cp -r "$RUFFLE_WEB" "$WORK/ruffle"
cat > "$WORK/index.html" <<'HTML'
<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Screen preview</title>
<style>html,body{margin:0;background:#000}#p{width:1024px;height:768px}</style></head>
<body>
<div id="p"></div>
<script src="ruffle/ruffle.js"></script>
<script>
  window.RufflePlayer = window.RufflePlayer || {};
  // The 2D canvas renderer: headless Chrome (tools/mod/preview-shot.mjs) paints no WebGL into its screenshots.
  window.RufflePlayer.config = { autoplay: "on", unmuteOverlay: "hidden", splashScreen: false, letterbox: "off", preferredRenderer: "canvas", logLevel: "info" };
  const screen = new URLSearchParams(location.search).get("s") || "yo3_tag_team";
  const player = window.RufflePlayer.newest().createPlayer();
  player.style.width = "1024px";
  player.style.height = "768px";
  document.getElementById("p").appendChild(player);
  // Relative paths resolve beside the game's movies, as in the game (data/gfx/).
  // The page's other parameters become the movie's flashvars (?open=1: the team screen's picker open).
  const vars = Object.assign({ preview: "1" }, Object.fromEntries(new URLSearchParams(location.search)));
  player.load({ url: "data/gfx/" + screen + ".swf", base: "data/gfx/", parameters: vars });
</script>
</body>
</html>
HTML
SCREEN="${1:-yo3_tag_team}"
[ "$SCREEN" = "-" ] && { echo "made $WORK"; exit 0; }
# A loopback server on a free port for the shot (Ruffle fetches the movie and its libraries over HTTP).
PORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$WORK" >/dev/null 2>&1 &
SERVER=$!
trap 'kill $SERVER 2>/dev/null || true' EXIT
for _ in $(seq 50); do curl -s -o /dev/null "http://127.0.0.1:$PORT/" && break; sleep 0.1; done
# PREVIEW_VARS: flashvars for the movie, as a query (open=1).
OUT="$ROOT/logs/preview/$SCREEN${PREVIEW_VARS:+-${PREVIEW_VARS//[=&]/-}}.png"
node "$ROOT/tools/mod/preview-shot.mjs" "http://127.0.0.1:$PORT/?s=$SCREEN${PREVIEW_VARS:+&$PREVIEW_VARS}" "$OUT" "${2:-8}"
