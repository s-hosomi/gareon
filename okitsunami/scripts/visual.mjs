/* 視覚デバッグ:ガレオンで出航し、昼の太陽・影ON/OFFを比較 */
import { chromium } from "playwright-core";

const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
page.on("pageerror", (err) => console.log("PAGEERROR:", err.message));

await page.goto("http://localhost:1420/", { waitUntil: "load" });
await page.waitForTimeout(2000);
await page.click('.shipCard:has-text("ガレオン船")');
await page.click("#startBtn");
await page.waitForTimeout(2000);

// 正午・快晴に固定して観察
await page.evaluate(() => {
  const D = window.__OKITSU__;
  D.world.time = 12.0;
  D.world.storminess = 0.1;
  D.world.targetStorm = 0.1;
  D.world.stormTimer = 9999;
});
await page.waitForTimeout(1500);
await page.screenshot({ path: "/tmp/okitsu-noon-shadow.png" });

await page.evaluate(() => {
  window.__OKITSU__.G.renderer.shadowMap.enabled = false;
});
await page.waitForTimeout(500);
await page.screenshot({ path: "/tmp/okitsu-noon-noshadow.png" });

// 夕暮れ・ランタン確認
await page.evaluate(() => {
  window.__OKITSU__.G.renderer.shadowMap.enabled = true;
  window.__OKITSU__.world.time = 20.0;
});
await page.waitForTimeout(1500);
await page.screenshot({ path: "/tmp/okitsu-night.png" });

console.log("done");
await browser.close();
