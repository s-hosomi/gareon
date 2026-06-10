/* 検証スクリプト:ヘッドレスChromeで起動→出航→描画とエラーを観測 */
import { chromium } from "playwright-core";

const logs = [];
const errors = [];

const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
page.on("console", (msg) => {
  const text = msg.text();
  logs.push(`[${msg.type()}] ${text}`);
  if (msg.type() === "error" || /THREE\.WebGL|shader|ERROR/i.test(text)) errors.push(text);
});
page.on("pageerror", (err) => errors.push(`pageerror: ${err.message}`));

await page.goto("http://localhost:1420/", { waitUntil: "load" });
await page.waitForTimeout(2500);
await page.screenshot({ path: "/tmp/okitsu-intro.png" });

// イントロの確認
const title = await page.textContent("#intro h1").catch(() => null);
console.log("INTRO_TITLE:", JSON.stringify(title));

// 戦艦カードを選んでから出航(船の組み替えも検証)
await page.click('.shipCard:has-text("戦艦")');
await page.click("#startBtn");
await page.waitForTimeout(4000);
await page.screenshot({ path: "/tmp/okitsu-game-battleship.png" });

// HUDの値を読む
const spd = await page.textContent("#speedBox .gaugeValue").catch(() => null);
const pos = await page.textContent("#pointOfSail").catch(() => null);
console.log("HUD_SPEED:", JSON.stringify(spd), "POS:", JSON.stringify(pos));

// 斉射(Q) と 舵(D 長押し相当)
await page.keyboard.press("q");
await page.keyboard.down("d");
await page.waitForTimeout(1200);
await page.keyboard.up("d");
await page.waitForTimeout(800);
await page.screenshot({ path: "/tmp/okitsu-game-fire.png" });

// キャンバスのピクセルが単色でない(=描画されている)ことを確認
const pix = await page.evaluate(() => {
  const cv = document.querySelector("#scene canvas");
  if (!cv) return null;
  const off = document.createElement("canvas");
  off.width = 64; off.height = 64;
  const ctx = off.getContext("2d");
  ctx.drawImage(cv, 0, 0, 64, 64);
  const d = ctx.getImageData(0, 0, 64, 64).data;
  let min = 255, max = 0;
  for (let i = 0; i < d.length; i += 4) {
    const lum = (d[i] + d[i + 1] + d[i + 2]) / 3;
    min = Math.min(min, lum); max = Math.max(max, lum);
  }
  return { min, max };
});
console.log("CANVAS_LUMA:", JSON.stringify(pix));

console.log("ERRORS:", errors.length);
for (const e of errors.slice(0, 10)) console.log("  -", e.slice(0, 300));
await browser.close();
