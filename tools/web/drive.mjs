// Serves out/site, opens it in headless Chromium (muted), clicks Enter and runs steps.
// node drive.mjs <site dir> <out dir> [steps.json]
// Steps are a JSON list such as [["wait",3000],["key","Escape"],["click",800,450],["shot","1"]].
// Ops: wait ms, shot name, move x y, click x y, drag [x,y] [x,y], wheel dy, key name,
// type text, hash address, reload, eval js. URL opens a live site instead of <site dir>,
// QUERY is appended to the page's link, NOENTER skips the Enter button.
import { chromium } from "playwright-core";
import http from "node:http";
import fs from "node:fs";
import path from "node:path";

const [site, out, stepsFile] = process.argv.slice(2);
const steps = stepsFile ? JSON.parse(fs.readFileSync(stepsFile, "utf8")) : [["wait", 6000], ["shot", "1"]];
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".ttf": "font/ttf", ".ogg": "audio/ogg", ".wgsl": "text/plain" };
const server = http.createServer((req, res) => {
  const p = path.join(site, decodeURIComponent(req.url.split("?")[0]).replace(/\/$/, "/index.html"));
  fs.readFile(p, (err, data) => {
    if (err) { res.writeHead(404); res.end(); return; }
    res.writeHead(200, { "content-type": types[path.extname(p)] || "application/octet-stream" });
    res.end(data);
  });
}).listen(0, "127.0.0.1");
await new Promise((r) => server.on("listening", r));
const url = (process.env.URL || `http://127.0.0.1:${server.address().port}/`) + (process.env.QUERY || "");
fs.mkdirSync(out, { recursive: true });

const exe = process.env.CHROME || "C:/Users/Russell/AppData/Local/ms-playwright/chromium-1248/chrome-win64/chrome.exe";
const browser = await chromium.launch({
  executablePath: exe,
  headless: true,
  args: ["--headless=new", "--mute-audio", "--enable-unsafe-webgpu", "--enable-gpu", "--ignore-gpu-blocklist", ...(process.env.ARGS ? process.env.ARGS.split(" ") : [])],
});
const context = await browser.newContext({ viewport: { width: 1600, height: 900 } });
const page = await context.newPage();
const log = fs.createWriteStream(path.join(out, "console.txt"));
page.on("console", (m) => log.write(`[${m.type()}] ${m.text()}\n`));
page.on("pageerror", (e) => log.write(`[pageerror] ${e}\n`));
await page.addInitScript(() => {
  Error.stackTraceLimit = 200;
  // The page's clipboard writes are recorded here and never reach the machine's clipboard.
  window.__clip = [];
  if (navigator.clipboard) navigator.clipboard.writeText = async (t) => { window.__clip.push(t); };
  // Measures what reaches Web Audio: buffers written and their energy.
  window.__audio = { buffers: 0, energy: 0, contexts: 0 };
  const copy = AudioBuffer.prototype.copyToChannel;
  AudioBuffer.prototype.copyToChannel = function (data, ...rest) {
    window.__audio.buffers++;
    for (let i = 0; i < data.length; i += 7) window.__audio.energy += Math.abs(data[i]);
    return copy.call(this, data, ...rest);
  };
  const AC = window.AudioContext;
  window.AudioContext = function (...a) { window.__audio.contexts++; const c = new AC(...a); window.__audio.ctx = c; return c; };
  window.AudioContext.prototype = AC.prototype;
});
await page.goto(url);
await page.waitForSelector("#enter:not(.hidden)", { timeout: 120000 });
if (!process.env.NOENTER) await page.click("#enter");
for (const [op, a, b] of steps) {
  if (op === "wait") await page.waitForTimeout(a);
  else if (op === "shot") await page.screenshot({ path: path.join(out, `${a}.png`) });
  else if (op === "move") await page.mouse.move(a, b);
  else if (op === "click") { await page.mouse.move(a, b); await page.waitForTimeout(150); await page.mouse.down(); await page.waitForTimeout(60); await page.mouse.up(); }
  else if (op === "drag") { await page.mouse.move(a[0], a[1]); await page.mouse.down(); await page.mouse.move(b[0], b[1], { steps: 20 }); await page.mouse.up(); }
  else if (op === "wheel") await page.mouse.wheel(0, a);
  else if (op === "key") await page.keyboard.press(a);
  else if (op === "type") await page.keyboard.type(a, { delay: 30 });
  else if (op === "reload") { await page.reload(); await page.waitForSelector("#enter:not(.hidden)", { timeout: 120000 }); await page.click("#enter"); }
  else if (op === "hash") await page.evaluate((h) => { location.hash = h; }, a);
  else if (op === "eval") log.write(`[eval] ${JSON.stringify(await page.evaluate(a))}\n`);
}
log.end();
await browser.close();
server.close();
