import { chromium } from "playwright-core";
const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
await page.goto("http://localhost:1420/", { waitUntil: "load" });
await page.waitForTimeout(2000);
await page.click('.shipCard:has-text("漁船")');
await page.click("#startBtn");
await page.waitForTimeout(2500);
await page.evaluate(() => {
  const D = window.__OKITSU__;
  D.world.time = 12.0; D.world.storminess = 0.1; D.world.targetStorm = 0.1; D.world.stormTimer = 9999;
  D.ship.trim = 0.7;
});
await page.waitForTimeout(2000);
await page.screenshot({ path: "/tmp/ts-fishing.png" });
await browser.close();
console.log("done");
