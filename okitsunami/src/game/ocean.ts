/* 海面:ゲルストナー波・2スケールさざ波法線・泡残留・航跡・ケルビン波
   波の式は waves.ts の WAVE_GLSL(CPUと単一ソース)を使用 */
import * as THREE from "three";
import { G } from "./context";
import { waveState, WAVE_GLSL } from "./waves";

export const SEA_SIZE = 720;
export const SEA_SEG = 240; // PC向け高解像度グリッド

export function buildOcean() {
  const geo = new THREE.PlaneGeometry(SEA_SIZE, SEA_SIZE, SEA_SEG, SEA_SEG);
  geo.rotateX(-Math.PI / 2);

  const NW = waveState.length;
  G.oceanMat = new THREE.ShaderMaterial({
    uniforms: {
      uTime: { value: 0 },
      uDirX: { value: new Float32Array(NW) },
      uDirZ: { value: new Float32Array(NW) },
      uK: { value: new Float32Array(waveState.map((w) => w.k)) },
      uOmega: { value: new Float32Array(waveState.map((w) => w.omega)) },
      uAmp: { value: new Float32Array(NW) },
      uCenter: { value: new THREE.Vector2(0, 0) },
      uSunDir: { value: new THREE.Vector3(-0.6, 0.32, -0.35).normalize() },
      uFogColor: { value: new THREE.Color(0x9fc4cf) },
      uFogNear: { value: 90 },
      uFogFar: { value: 460 },
      uBoatPos: { value: new THREE.Vector2(0, 0) },
      uBoatDir: { value: new THREE.Vector2(0, 1) },
      uWindDir: { value: new THREE.Vector2(0, 1) },
      uSpeed: { value: 0 },
      uSunCol: { value: new THREE.Color(0xfff0d8) },
      uHorizonCol: { value: new THREE.Color(0xeed4b0) },
      uMidCol: { value: new THREE.Color(0x99c2d4) },
      uNight: { value: 0 },
      uFlash: { value: 0 },
      // 航跡:過去の航路20点(曲がりに追従する泡の帯)
      uTrail: { value: Array.from({ length: 20 }, () => new THREE.Vector2(0, 0)) },
      uTrailStr: { value: new Float32Array(20) },
    },
    vertexShader: /* glsl */ `
      ${WAVE_GLSL}
      uniform float uTime;
      uniform vec2 uCenter;
      uniform vec2 uBoatPos; uniform vec2 uBoatDir; uniform float uSpeed;
      varying vec3 vWorld; varying vec3 vNormal;
      varying float vCrest; varying float vCrestPast;

      void main(){
        vec3 pos = position;
        pos.x += uCenter.x; pos.z += uCenter.y;   // 海面は船を追従
        vec2 p = pos.xz;
        float h = waveH(p, uTime);
        // 有限差分で法線
        float e = 0.9;
        float hx = waveH(p+vec2(e,0.0), uTime) - waveH(p-vec2(e,0.0), uTime);
        float hz = waveH(p+vec2(0.0,e), uTime) - waveH(p-vec2(0.0,e), uTime);
        // 少し前の波高:砕けた泡が波頭の通過後も残る表現に使う
        vCrestPast = waveH(p, uTime - 0.9);
        // ゲルストナー水平変位:波頭を尖らせ谷を広げる(チョップ)
        vec2 disp = waveChop(p, uTime);
        pos.x += disp.x; pos.z += disp.y;

        // --- 航跡の実体波:船速で波長が決まるケルビン波 ---
        if(uSpeed > 1.0){
          vec2 fwd = normalize(uBoatDir);
          float along = dot(p - uBoatPos, -fwd);          // 船尾方向の距離
          float side  = dot(p - uBoatPos, vec2(-fwd.y, fwd.x));
          if(along > 0.0 && along < 70.0){
            float kw = 9.81 / max(uSpeed*uSpeed, 5.0);    // 波数 = g/v^2
            float vEnv = smoothstep(along*0.37 + 2.0, (along*0.37+2.0)*0.45, abs(side));
            float fadeIn  = smoothstep(5.0, 10.0, along); // 船体の後ろから始まる
            float fadeOut = smoothstep(65.0, 8.0, along);
            float ampW = clamp(uSpeed*0.045, 0.0, 0.26);
            // 横波(船の後ろに等間隔で続くうねり)
            h += ampW * sin(kw*along) * vEnv * fadeIn * fadeOut;
            // 発散波(V字の腕に沿ったさざ波)
            float armD = abs(abs(side) - (1.8 + along*0.32));
            h += ampW*0.8 * sin(kw*1.6*(along + abs(side)*0.55))
               * smoothstep(1.8, 0.3, armD) * fadeIn * fadeOut;
          }
        }
        pos.y = h;
        vNormal = normalize(vec3(-hx/(2.0*e), 1.0, -hz/(2.0*e)));
        vCrest = h;
        vWorld = pos;
        gl_Position = projectionMatrix*viewMatrix*vec4(pos,1.0);
      }`,
    fragmentShader: /* glsl */ `
      uniform vec3 uSunDir; uniform vec3 uFogColor;
      uniform float uFogNear; uniform float uFogFar;
      uniform vec2 uBoatPos; uniform vec2 uBoatDir; uniform float uSpeed;
      uniform vec2 uWindDir;
      uniform float uTime;
      uniform vec2 uTrail[20]; uniform float uTrailStr[20];
      uniform vec3 uSunCol, uHorizonCol, uMidCol;
      uniform float uNight, uFlash;
      varying vec3 vWorld; varying vec3 vNormal;
      varying float vCrest; varying float vCrestPast;

      // 直書き色をリニア空間へ(uniform色はJS側で変換済み)
      vec3 srgb(vec3 c){ return pow(c, vec3(2.2)); }
      float hash(vec2 p){ return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453); }
      float noise(vec2 p){
        vec2 i=floor(p), f=fract(p); f=f*f*(3.0-2.0*f);
        return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),
                   mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);
      }
      void main(){
        vec3 N = normalize(vNormal);
        vec3 V = normalize(cameraPosition - vWorld);
        float camDist = distance(cameraPosition, vWorld);

        // さざ波:2スケールのノイズ勾配で法線を乱す(遠方ほど弱める)
        vec2 p1 = vWorld.xz*0.45 + uWindDir*uTime*0.65;
        vec2 p2 = vWorld.xz*1.7  - uWindDir*uTime*0.95;
        float e = 0.25;
        vec2 g1 = vec2(noise(p1+vec2(e,0.0))-noise(p1-vec2(e,0.0)),
                       noise(p1+vec2(0.0,e))-noise(p1-vec2(0.0,e)));
        vec2 g2 = vec2(noise(p2+vec2(e,0.0))-noise(p2-vec2(e,0.0)),
                       noise(p2+vec2(0.0,e))-noise(p2-vec2(0.0,e)));
        float detail = mix(0.38, 0.06, smoothstep(30.0, 260.0, camDist));
        N = normalize(N + vec3(g1.x + g2.x*0.6, 0.0, g1.y + g2.y*0.6)*detail);

        // 深い海色 → 浅い波頂色(夜は暗く沈む)
        float seaDim = mix(1.0, 0.18, uNight);
        vec3 deep = srgb(vec3(0.030,0.145,0.195)) * seaDim;
        vec3 shallow = srgb(vec3(0.085,0.36,0.40)) * seaDim;
        float upness = clamp(vCrest*0.5+0.5, 0.0, 1.0);
        vec3 col = mix(deep, shallow, upness*0.7);

        // 波頂を透過する太陽光(サブサーフェス・夜は弱い)
        float sss = pow(max(dot(V, uSunDir), 0.0), 3.0) * clamp(vCrest, 0.0, 1.6);
        col += srgb(vec3(0.05,0.40,0.36)) * sss * 0.45 * (1.0 - uNight*0.75);

        // フレネル:反射ベクトルの仰角から現在の空の色を拾う
        vec3 R = reflect(-V, N);
        float ry = clamp(R.y, 0.0, 1.0);
        vec3 skyRef = mix(uHorizonCol, uMidCol, smoothstep(0.0,0.5,ry));
        float fres = pow(1.0 - max(dot(N,V),0.0), 3.0);
        col = mix(col, skyRef, clamp(fres*0.85 + 0.04, 0.0, 1.0));

        // 光源(太陽/月)のきらめき
        vec3 H = normalize(uSunDir + V);
        float spec = pow(max(dot(N,H),0.0), 260.0)*3.0;
        float sparkle = pow(max(dot(N,H),0.0), 60.0)*0.45;
        col += uSunCol*(spec+sparkle);

        // 砕け波の白:風向きに筋状+砕けた泡は波頭の通過後もしばらく残る
        vec2 wd = normalize(uWindDir + vec2(1e-4));
        vec2 wp = vec2(dot(vWorld.xz, wd), dot(vWorld.xz, vec2(-wd.y, wd.x)));
        float steep = 1.0 - N.y;
        float foamNoise = noise(wp*vec2(0.45,1.7) + vec2(uTime*0.5, 0.0))
                        * noise(vWorld.xz*2.3 - uTime*0.2);
        float crestH = max(vCrest, vCrestPast*0.78);       // 泡の残留
        float crest = smoothstep(0.55, 1.0, crestH*0.85 + steep*4.0 + foamNoise*0.7 - 0.45);
        vec3 foamCol = mix(srgb(vec3(0.92,0.97,0.96)), srgb(vec3(0.42,0.48,0.56)), uNight*0.65);
        col = mix(col, foamCol, crest*0.85);

        // 乱流ノイズ(航跡・船首波で共用)
        float churn = noise(vWorld.xz*1.6 + uTime*0.5)*0.6
                    + noise(vWorld.xz*4.5 - uTime*0.9)*0.4;

        // --- 航跡の泡:過去の航路に沿って曲がりながら広がり、薄れていく ---
        float dBoat = distance(vWorld.xz, uBoatPos);
        float foamTrail = 0.0;
        if(dBoat < 110.0){
          for(int i=0; i<19; i++){
            vec2 a = uTrail[i], b = uTrail[i+1];
            vec2 ab = b - a;
            float len2 = dot(ab,ab) + 1e-4;
            float tseg = clamp(dot(vWorld.xz - a, ab)/len2, 0.0, 1.0);
            float d = distance(vWorld.xz, a + ab*tseg);
            float age = (float(i)+tseg)/19.0;              // 0=船尾 1=最古
            float width = 2.3 + age*6.5;                   // 帯は広がる
            float str = min(uTrailStr[i], uTrailStr[i+1]);
            foamTrail = max(foamTrail,
              smoothstep(width, width*0.22, d) * (1.0 - age*age) * str);
          }
          foamTrail *= 0.35 + 0.85*churn;                  // 渦で砕く
          col = mix(col, foamCol*1.02, clamp(foamTrail, 0.0, 0.95));

          // 船首の砕け水("歯に咬んだ骨")
          vec2 fwd = normalize(uBoatDir);
          vec2 bowP = uBoatPos + fwd*7.6;
          float bone = smoothstep(3.2, 1.0, distance(vWorld.xz, bowP))
                     * clamp(uSpeed*0.22, 0.0, 0.9);
          col = mix(col, foamCol, bone*(0.35+0.6*churn));
        }

        // 稲妻のフラッシュが海面を照らす
        col += srgb(vec3(0.55,0.60,0.70))*uFlash*0.35;

        // フォグ
        float fog = smoothstep(uFogNear, uFogFar, camDist);
        col = mix(col, uFogColor, fog);
        gl_FragColor = vec4(col, 1.0);
        #include <tonemapping_fragment>
        #include <colorspace_fragment>
      }`,
  });
  G.ocean = new THREE.Mesh(geo, G.oceanMat);
  G.ocean.frustumCulled = false;
  G.scene.add(G.ocean);
}
