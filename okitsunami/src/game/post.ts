/* ポストプロセス:MSAA + ブルーム + ACESトーンマップ出力 */
import * as THREE from "three";
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { UnrealBloomPass } from "three/addons/postprocessing/UnrealBloomPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";
import { G } from "./context";

let composer: EffectComposer | null = null;
let bloom: UnrealBloomPass | null = null;

export type Quality = "low" | "medium" | "high";
export const gfx = { quality: "high" as Quality };

export function buildComposer(width: number, height: number) {
  const rt = new THREE.WebGLRenderTarget(width, height, {
    type: THREE.HalfFloatType,
    samples: 4, // MSAA(WebGL2)
  });
  composer = new EffectComposer(G.renderer, rt);
  composer.addPass(new RenderPass(G.scene, G.camera));
  bloom = new UnrealBloomPass(new THREE.Vector2(width, height), 0.42, 0.6, 0.82);
  composer.addPass(bloom);
  composer.addPass(new OutputPass()); // ACES + sRGB はここで適用
}

export function resizeComposer(width: number, height: number) {
  composer?.setSize(width, height);
}

export function renderFrame() {
  if (gfx.quality !== "low" && composer) {
    composer.render();
  } else {
    G.renderer.render(G.scene, G.camera);
  }
}

export function applyQuality(q: Quality) {
  gfx.quality = q;
  const pr = window.devicePixelRatio || 1;
  G.renderer.setPixelRatio(q === "high" ? Math.min(pr, 2) : q === "medium" ? Math.min(pr, 1.5) : 1);
  G.renderer.shadowMap.enabled = q !== "low";
  if (bloom) bloom.strength = q === "high" ? 0.42 : 0.3;
  // シャドウマップ解像度
  const size = q === "high" ? 2048 : 1024;
  if (G.sunLight) {
    G.sunLight.shadow.mapSize.set(size, size);
    if (G.sunLight.shadow.map) {
      G.sunLight.shadow.map.dispose();
      G.sunLight.shadow.map = null as any;
    }
  }
}
