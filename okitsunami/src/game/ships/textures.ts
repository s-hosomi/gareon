/* Canvas生成テクスチャ群(アセットファイルゼロの方針を維持) */
import * as THREE from "three";

function canvasTex(cv: HTMLCanvasElement, repeat = false) {
  const tex = new THREE.CanvasTexture(cv);
  tex.colorSpace = THREE.SRGBColorSpace;
  if (repeat) tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
  tex.anisotropy = 8; // PC向け:浅い角度でも滲まない
  return tex;
}

/* --- 鋼板テクスチャ(戦艦用:継ぎ目・リベット・舷窓・錆だれ) --- */
export function makeSteelTexture(portholes: boolean) {
  const cv = document.createElement("canvas");
  cv.width = 1024; cv.height = 512; // 高解像度化
  const g = cv.getContext("2d")!;
  g.scale(2, 2);
  const grad = g.createLinearGradient(0, 0, 0, 256);
  grad.addColorStop(0, "#878d93");
  grad.addColorStop(0.6, "#7c8288");
  grad.addColorStop(1, "#6e747a");
  g.fillStyle = grad;
  g.fillRect(0, 0, 512, 256);
  for (let y = 0; y < 256; y += 30) {
    g.fillStyle = "rgba(38,42,47,0.32)";
    g.fillRect(0, y, 512, 2);
    g.fillStyle = "rgba(46,50,55,0.55)";
    for (let x = 6; x < 512; x += 16) g.fillRect(x, y + 5, 2, 2);
  }
  for (let x = 0; x < 512; x += 86) {
    // 縦の継ぎ目
    g.fillStyle = "rgba(40,44,49,0.22)";
    g.fillRect(x, 0, 2, 256);
  }
  if (portholes) {
    // 舷窓列
    for (let x = 18; x < 512; x += 34) {
      g.fillStyle = "#23282d";
      g.beginPath(); g.arc(x, 70, 5.5, 0, Math.PI * 2); g.fill();
      g.strokeStyle = "rgba(180,186,192,0.7)";
      g.lineWidth = 1.6;
      g.beginPath(); g.arc(x, 70, 6.5, 0, Math.PI * 2); g.stroke();
    }
  }
  for (let i = 0; i < 26; i++) {
    // 錆だれ
    const x = Math.random() * 512, y = Math.random() * 180, h = 14 + Math.random() * 46;
    const rg = g.createLinearGradient(0, y, 0, y + h);
    rg.addColorStop(0, "rgba(112,76,48,0.25)");
    rg.addColorStop(1, "rgba(112,76,48,0)");
    g.fillStyle = rg;
    g.fillRect(x, y, 2.5 + Math.random() * 3, h);
  }
  return canvasTex(cv, true);
}

/* --- FRP船体テクスチャ(漁船用:白地に汚れと水垢) --- */
export function makeFrpTexture() {
  const cv = document.createElement("canvas");
  cv.width = 512; cv.height = 256;
  const g = cv.getContext("2d")!;
  g.scale(2, 2);
  g.fillStyle = "#eceae2";
  g.fillRect(0, 0, 256, 128);
  for (let i = 0; i < 30; i++) {
    const x = Math.random() * 256, y = 40 + Math.random() * 80, h = 8 + Math.random() * 36;
    const rg = g.createLinearGradient(0, y, 0, y + h);
    rg.addColorStop(0, "rgba(120,116,100,0.16)");
    rg.addColorStop(1, "rgba(120,116,100,0)");
    g.fillStyle = rg;
    g.fillRect(x, y, 1.5 + Math.random() * 2.5, h);
  }
  g.fillStyle = "rgba(90,110,100,0.10)";
  g.fillRect(0, 100, 256, 28);
  return canvasTex(cv, true);
}

/* --- 窓列テクスチャ(夜に灯る) --- */
export function makeWindowStrip(n: number, dark?: string) {
  const cv = document.createElement("canvas");
  cv.width = 128; cv.height = 32;
  const g = cv.getContext("2d")!;
  g.fillStyle = dark || "#3a4046";
  g.fillRect(0, 0, 128, 32);
  const w = 128 / n;
  for (let i = 0; i < n; i++) {
    g.fillStyle = Math.random() < 0.85 ? "#ffd98a" : "#5a4a2a";
    g.fillRect(i * w + 3, 7, w - 6, 18);
    g.strokeStyle = "#22262a";
    g.lineWidth = 2;
    g.strokeRect(i * w + 3, 7, w - 6, 18);
  }
  return canvasTex(cv);
}

/* --- 船名プレート(漁船用) --- */
export function makeBoatName(txt: string, sub?: string) {
  const cv = document.createElement("canvas");
  cv.width = 256; cv.height = 64;
  const g = cv.getContext("2d")!;
  g.clearRect(0, 0, 256, 64);
  g.fillStyle = "#1a3a6e";
  g.font = "900 36px serif";
  g.textBaseline = "middle";
  g.fillText(txt, 8, 26);
  if (sub) {
    g.font = "700 18px sans-serif";
    g.fillText(sub, 10, 52);
  }
  return canvasTex(cv);
}

/* --- 大漁旗テクスチャ(漁船用) --- */
export function makeTairyoBata() {
  const cv = document.createElement("canvas");
  cv.width = 256; cv.height = 160;
  const g = cv.getContext("2d")!;
  g.fillStyle = "#e8443a";
  g.fillRect(0, 0, 256, 160);
  g.fillStyle = "#ffd23e";
  for (let i = 0; i < 9; i++) {
    g.beginPath();
    g.moveTo(0, 160);
    const a1 = -Math.PI / 2 + i * 0.34, a2 = a1 + 0.17;
    g.arc(0, 160, 300, a1, a2);
    g.closePath();
    g.fill();
  }
  g.fillStyle = "#1a5fa8";
  g.beginPath();
  g.moveTo(0, 160);
  for (let x = 0; x <= 256; x += 16) g.lineTo(x, 130 + Math.sin(x * 0.1) * 10);
  g.lineTo(256, 160);
  g.closePath();
  g.fill();
  g.strokeStyle = "#fff";
  g.lineWidth = 3;
  g.beginPath();
  for (let x = 0; x <= 256; x += 8) {
    const y = 132 + Math.sin(x * 0.1) * 10;
    x === 0 ? g.moveTo(x, y) : g.lineTo(x, y);
  }
  g.stroke();
  g.fillStyle = "#fff";
  g.beginPath(); g.ellipse(190, 70, 38, 22, -0.2, 0, Math.PI * 2); g.fill();
  g.beginPath(); g.moveTo(222, 60); g.lineTo(244, 46); g.lineTo(244, 88); g.lineTo(220, 80); g.closePath(); g.fill();
  g.fillStyle = "#e8443a";
  g.beginPath(); g.ellipse(190, 70, 32, 17, -0.2, 0, Math.PI * 2); g.fill();
  g.fillStyle = "#1a1a1a";
  g.beginPath(); g.arc(165, 64, 3.5, 0, Math.PI * 2); g.fill();
  g.fillStyle = "#1a1a1a";
  g.font = "900 64px sans-serif";
  g.strokeStyle = "#fff";
  g.lineWidth = 8;
  g.strokeText("大漁", 18, 86);
  g.fillText("大漁", 18, 86);
  return canvasTex(cv);
}

/* --- 網テクスチャ(漁船用) --- */
export function makeNetTexture() {
  const cv = document.createElement("canvas");
  cv.width = 64; cv.height = 64;
  const g = cv.getContext("2d")!;
  g.fillStyle = "#3f5a3a";
  g.fillRect(0, 0, 64, 64);
  g.strokeStyle = "rgba(20,30,18,0.8)";
  g.lineWidth = 1.5;
  for (let i = -64; i < 64; i += 8) {
    g.beginPath(); g.moveTo(i, 0); g.lineTo(i + 64, 64); g.stroke();
    g.beginPath(); g.moveTo(i + 64, 0); g.lineTo(i, 64); g.stroke();
  }
  return canvasTex(cv, true);
}

/* --- 板張りテクスチャ(船体・甲板) --- */
export function makePlankTexture(isDeck?: boolean) {
  const cv = document.createElement("canvas");
  cv.width = 512; cv.height = 512; // 高解像度化
  const g = cv.getContext("2d")!;
  g.scale(2, 2);
  g.fillStyle = isDeck ? "#a88a64" : "#7d5f3e";
  g.fillRect(0, 0, 256, 256);
  const plankH = 22;
  for (let y = 0; y < 256; y += plankH) {
    // 板ごとの色むら
    const tone = (Math.random() - 0.5) * 26;
    g.fillStyle = `rgba(${tone > 0 ? 255 : 0},${tone > 0 ? 230 : 0},${tone > 0 ? 180 : 0},${Math.abs(tone) / 255})`;
    g.fillRect(0, y, 256, plankH);
    // 板の継ぎ目
    g.fillStyle = "rgba(30,18,8,.55)";
    g.fillRect(0, y, 256, 2);
    // 木目
    g.strokeStyle = "rgba(60,40,20,.25)";
    g.lineWidth = 1;
    for (let k = 0; k < 3; k++) {
      const gy = y + 4 + Math.random() * (plankH - 6);
      g.beginPath();
      g.moveTo(0, gy);
      g.bezierCurveTo(64, gy + (Math.random() - 0.5) * 5, 192, gy + (Math.random() - 0.5) * 5, 256, gy);
      g.stroke();
    }
    // 板の端と釘
    const seam = Math.random() * 256;
    g.fillStyle = "rgba(30,18,8,.5)";
    g.fillRect(seam, y, 2, plankH);
    g.fillStyle = "rgba(20,20,24,.7)";
    g.fillRect(seam + 6, y + plankH / 2 - 1, 2, 2);
    g.fillRect(seam - 8, y + plankH / 2 - 1, 2, 2);
  }
  return canvasTex(cv, true);
}

/* --- ハッチの格子テクスチャ --- */
export function makeGratingTexture() {
  const cv = document.createElement("canvas");
  cv.width = cv.height = 128;
  const g = cv.getContext("2d")!;
  g.fillStyle = "#0c0805";
  g.fillRect(0, 0, 128, 128);
  g.fillStyle = "#6b5132";
  for (let x = 2; x < 128; x += 16) g.fillRect(x, 0, 7, 128);
  for (let y = 2; y < 128; y += 16) g.fillRect(0, y, 128, 7);
  return canvasTex(cv);
}

/* --- 船名板テクスチャ --- */
export function makeNamePlate() {
  const cv = document.createElement("canvas");
  cv.width = 256; cv.height = 52;
  const g = cv.getContext("2d")!;
  g.fillStyle = "#1a0f06";
  g.fillRect(0, 0, 256, 52);
  g.strokeStyle = "#c9a14e";
  g.lineWidth = 3;
  g.strokeRect(3, 3, 250, 46);
  g.fillStyle = "#c9a14e";
  g.font = "bold 30px serif";
  g.textAlign = "center";
  g.textBaseline = "middle";
  g.fillText("沖 つ 波", 128, 28);
  return canvasTex(cv);
}

/* --- 帆布テクスチャ(縫い目・リーフバンド・継ぎ当て) --- */
export function makeSailTexture() {
  const cv = document.createElement("canvas");
  cv.width = 512; cv.height = 512; // 高解像度化
  const g = cv.getContext("2d")!;
  g.scale(2, 2);
  g.fillStyle = "#d9cbaa";
  g.fillRect(0, 0, 256, 256);
  g.strokeStyle = "rgba(110,92,62,.4)";
  g.lineWidth = 2;
  for (let x = 18; x < 256; x += 34) {
    g.beginPath(); g.moveTo(x, 0); g.lineTo(x, 256); g.stroke();
  }
  // リーフバンド(縮帆用の横帯)
  g.fillStyle = "rgba(120,100,68,.35)";
  g.fillRect(0, 62, 256, 7);
  g.fillRect(0, 128, 256, 7);
  // 継ぎ当て
  g.fillStyle = "rgba(150,128,92,.5)";
  g.fillRect(170, 168, 38, 30);
  g.fillRect(48, 84, 30, 26);
  g.strokeStyle = "rgba(90,72,48,.5)";
  g.lineWidth = 1;
  g.strokeRect(170, 168, 38, 30);
  g.strokeRect(48, 84, 30, 26);
  // 日焼け汚れ
  for (let i = 0; i < 650; i++) {
    g.fillStyle = `rgba(90,70,45,${Math.random() * 0.08})`;
    g.fillRect(Math.random() * 256, Math.random() * 256, Math.random() * 7 + 1, Math.random() * 7 + 1);
  }
  g.fillStyle = "rgba(120,100,68,.3)";
  g.fillRect(0, 0, 256, 10);
  g.fillRect(0, 246, 256, 10);
  return canvasTex(cv);
}

/* --- 海賊旗テクスチャ(骸骨と交差した骨) --- */
export function makeFlagTexture() {
  const cv = document.createElement("canvas");
  cv.width = 256; cv.height = 160;
  const g = cv.getContext("2d")!;
  g.fillStyle = "#15151a";
  g.fillRect(0, 0, 256, 160);
  g.strokeStyle = "rgba(255,255,255,.12)";
  g.lineWidth = 3;
  g.strokeRect(4, 4, 248, 152);
  g.fillStyle = "#efeee8";
  g.beginPath(); g.ellipse(128, 60, 30, 26, 0, 0, Math.PI * 2); g.fill();
  g.fillRect(112, 76, 32, 16);
  g.fillStyle = "#15151a";
  g.beginPath(); g.ellipse(117, 58, 7, 9, 0, 0, Math.PI * 2); g.fill();
  g.beginPath(); g.ellipse(139, 58, 7, 9, 0, 0, Math.PI * 2); g.fill();
  g.beginPath(); g.moveTo(128, 66); g.lineTo(123, 76); g.lineTo(133, 76); g.closePath(); g.fill();
  g.strokeStyle = "#15151a";
  g.lineWidth = 2;
  for (let x = 116; x <= 140; x += 6) {
    g.beginPath(); g.moveTo(x, 78); g.lineTo(x, 92); g.stroke();
  }
  g.strokeStyle = "#efeee8";
  g.lineWidth = 11;
  g.lineCap = "round";
  g.beginPath(); g.moveTo(78, 106); g.lineTo(178, 140); g.stroke();
  g.beginPath(); g.moveTo(178, 106); g.lineTo(78, 140); g.stroke();
  return canvasTex(cv);
}
