/* 空ドーム:時間帯・雲量・星・月・稲妻に対応 */
import * as THREE from "three";
import { G } from "./context";

export function buildSky() {
  const geo = new THREE.SphereGeometry(900, 48, 28);
  G.skyMat = new THREE.ShaderMaterial({
    side: THREE.BackSide,
    depthWrite: false,
    uniforms: {
      uTime: { value: 0 },
      uSunDir: { value: new THREE.Vector3(-0.6, 0.32, -0.35).normalize() },
      uMoonDir: { value: new THREE.Vector3(0.6, 0.4, 0.35).normalize() },
      uHorizon: { value: new THREE.Color(0xeed4b0) },
      uMid: { value: new THREE.Color(0x99c2d4) },
      uZenith: { value: new THREE.Color(0x3e6b96) },
      uSunGlow: { value: new THREE.Color(0xffd9a0) },
      uCloudLit: { value: new THREE.Color(0xfff0dc) },
      uCloudShadow: { value: new THREE.Color(0x8b9098) },
      uCloudCover: { value: 0.3 },
      uStarAmt: { value: 0 },
      uNight: { value: 0 },
      uFlash: { value: 0 },
    },
    vertexShader: /* glsl */ `
      varying vec3 vPos;
      void main(){ vPos = position;
        gl_Position = projectionMatrix*modelViewMatrix*vec4(position,1.0); }`,
    fragmentShader: /* glsl */ `
      uniform float uTime, uCloudCover, uStarAmt, uNight, uFlash;
      uniform vec3 uSunDir, uMoonDir, uHorizon, uMid, uZenith, uSunGlow;
      uniform vec3 uCloudLit, uCloudShadow;
      varying vec3 vPos;
      // 直書き色をリニア空間へ(uniform色はJS側で変換済み)
      vec3 srgb(vec3 c){ return pow(c, vec3(2.2)); }
      float hash(vec2 p){ return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453); }
      float noise(vec2 p){
        vec2 i=floor(p), f=fract(p); f=f*f*(3.0-2.0*f);
        return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),
                   mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);
      }
      float fbm(vec2 p){
        float v=0.0, a=0.5;
        for(int i=0;i<5;i++){ v+=a*noise(p); p=p*2.13+vec2(17.0,9.0); a*=0.5; }
        return v;
      }
      void main(){
        vec3 dir = normalize(vPos);
        float h = dir.y;
        vec3 c = mix(uHorizon, uMid, smoothstep(0.0,0.18,h));
        c = mix(c, uZenith, smoothstep(0.18,0.65,h));

        // 太陽(地平線下に沈むと消える)
        float sunUp = smoothstep(-0.12, 0.02, uSunDir.y);
        float sd = max(dot(dir,uSunDir),0.0);
        c += uSunGlow*smoothstep(0.9992,0.9997,sd)*3.5*sunUp;
        c += uSunGlow*pow(sd,160.0)*1.2*sunUp;
        c += uSunGlow*pow(sd,6.0)*0.25*sunUp;

        // 月(夜のみ)
        float md = max(dot(dir,uMoonDir),0.0);
        c += srgb(vec3(0.93,0.96,1.05))*smoothstep(0.99955,0.99985,md)*2.4*uNight;
        c += srgb(vec3(0.55,0.65,0.88))*pow(md,90.0)*0.5*uNight;

        // 星(夜・天頂付近ほど多い・またたき)
        if(uStarAmt > 0.01 && dir.y > 0.0){
          vec3 sp = dir*230.0;
          vec2 cell = floor(sp.xz) + floor(sp.y)*vec2(13.0,7.0);
          float hs = hash(cell);
          float star = smoothstep(0.9962, 0.9995, hs);
          star *= smoothstep(0.5, 0.05, length(fract(sp.xz)-0.5));
          float tw = 0.6 + 0.4*sin(uTime*2.5 + hs*60.0);
          c += srgb(vec3(0.9,0.93,1.0))*star*tw*uStarAmt*smoothstep(0.03,0.2,dir.y)*1.6;
        }

        // 流れる雲(雲量で被覆が変化、稲妻で内側から光る)
        if(dir.y > 0.02){
          vec2 uv = dir.xz/(dir.y+0.14)*0.5;
          uv += vec2(uTime*0.005, uTime*0.002);
          float cl = fbm(uv*1.5);
          float th = mix(0.80, 0.34, uCloudCover);
          float cover = smoothstep(th, th+0.22, cl);
          float fade = smoothstep(0.02, 0.22, dir.y);
          float lit = fbm(uv*1.5 + uSunDir.xz*0.22);
          vec3 cloudCol = mix(uCloudShadow, uCloudLit, smoothstep(0.35,0.85,lit));
          cloudCol += srgb(vec3(0.85,0.9,1.0))*uFlash*0.9;
          c = mix(c, cloudCol, cover*fade*0.92);
        }

        // 全天のフラッシュと水平線の霞
        c += srgb(vec3(0.8,0.85,0.95))*uFlash*0.18;
        c = mix(c, uHorizon, (1.0-smoothstep(0.0,0.12,abs(h)))*0.28);
        gl_FragColor = vec4(c,1.0);
        #include <tonemapping_fragment>
        #include <colorspace_fragment>
      }`,
  });
  G.scene.add(new THREE.Mesh(geo, G.skyMat));
}
