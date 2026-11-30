#!/usr/bin/env node
// A screenshot of a page in headless Chrome, for previewing Revival's screens (#97, tools/mod/preview-flash.sh): starts
// Chrome headless (no window: WAYLAND_DISPLAY and DISPLAY are cleared), loads the page, waits, saves a PNG, stops
// Chrome. Driven over the DevTools protocol: Chrome's own --screenshot flag gave blank pictures here.
//
// Usage: node tools/mod/preview-shot.mjs URL OUT.png [SECONDS=6] [WIDTHxHEIGHT=1024x768]
// CHROME: the browser (default google-chrome-stable).
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [url, out, seconds = "6", size = "1024x768"] = process.argv.slice(2);
if (!url || !out || url === "-h" || url === "--help") {
  console.log("usage: preview-shot.mjs URL OUT.png [SECONDS=6] [WIDTHxHEIGHT=1024x768]");
  process.exit(url ? 0 : 1);
}
const [width, height] = size.split("x").map(Number);
const profile = mkdtempSync(join(tmpdir(), "yo3-preview-"));
const env = { ...process.env };
delete env.WAYLAND_DISPLAY;
delete env.DISPLAY;
const chrome = spawn(process.env.CHROME || "google-chrome-stable", [
  "--headless=new", "--no-first-run", "--no-default-browser-check", `--user-data-dir=${profile}`,
  "--remote-debugging-port=0", `--window-size=${width},${height}`, "--hide-scrollbars", "about:blank",
], { env, stdio: ["ignore", "ignore", "pipe"] });

const stop = (code) => { chrome.kill(); setTimeout(() => { rmSync(profile, { recursive: true, force: true }); process.exit(code); }, 300); };
setTimeout(() => { console.error("preview-shot: timed out"); stop(1); }, (Number(seconds) + 30) * 1000);

// Chrome prints its DevTools endpoint on stderr.
const endpoint = await new Promise((resolve) => {
  let text = "";
  chrome.stderr.on("data", (d) => {
    text += d;
    const m = text.match(/DevTools listening on (ws:\/\/\S+)/);
    if (m) resolve(m[1]);
  });
});
const port = new URL(endpoint).port;
const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const page = targets.find((t) => t.type === "page");
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r, { once: true }));
let id = 0;
const pending = new Map();
ws.addEventListener("message", (e) => {
  const msg = JSON.parse(e.data);
  if (msg.id && pending.has(msg.id)) { pending.get(msg.id)(msg); pending.delete(msg.id); }
  // The page's console, with PREVIEW_LOG=1 (Ruffle's own messages say what it loaded and how it renders).
  if (process.env.PREVIEW_LOG && msg.method === "Runtime.consoleAPICalled") {
    console.error("console:", msg.params.args.map((a) => a.value ?? a.description ?? "").join(" ").replace(/%c/g, "").slice(0, 300));
  }
  if (process.env.PREVIEW_LOG && msg.method === "Runtime.exceptionThrown") console.error("exception:", JSON.stringify(msg.params.exceptionDetails).slice(0, 400));
});
const send = (method, params = {}) => new Promise((resolve) => { const n = ++id; pending.set(n, resolve); ws.send(JSON.stringify({ id: n, method, params })); });

await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
await send("Page.enable");
await send("Runtime.enable");
await send("Page.navigate", { url });
await new Promise((r) => setTimeout(r, Number(seconds) * 1000));
const shot = await send("Page.captureScreenshot", { format: "png" });
if (!shot.result) { console.error("preview-shot: no screenshot", JSON.stringify(shot.error)); stop(1); }
else { writeFileSync(out, Buffer.from(shot.result.data, "base64")); console.log(out); stop(0); }
