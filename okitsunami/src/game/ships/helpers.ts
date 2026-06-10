/* 船モデル共通ヘルパー */
import * as THREE from "three";
import { makeSailTexture } from "./textures";

/* 2点間を結ぶ細い円柱(マスト・ロープ用) */
export function lineCyl(
  ax: number, ay: number, az: number,
  bx: number, by: number, bz: number,
  r: number, mat: THREE.Material
) {
  const a = new THREE.Vector3(ax, ay, az),
    b = new THREE.Vector3(bx, by, bz);
  const d = new THREE.Vector3().subVectors(b, a),
    len = d.length();
  const m = new THREE.Mesh(new THREE.CylinderGeometry(r, r, len, 5), mat);
  m.position.copy(a).addScaledVector(d, 0.5);
  m.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize());
  return m;
}

/* 風をはらんで膨らんだ横帆 */
export function makeSquareSail(w: number, h: number, bulge: number) {
  const geo = new THREE.PlaneGeometry(w, h, 8, 6);
  const p = geo.attributes.position as THREE.BufferAttribute;
  for (let i = 0; i < p.count; i++) {
    const u = p.getX(i) / w + 0.5,
      v = p.getY(i) / h + 0.5;
    p.setZ(i, -Math.sin(u * Math.PI) * Math.sin(v * Math.PI) * bulge);
  }
  geo.computeVertexNormals();
  const mat = new THREE.MeshStandardMaterial({
    map: makeSailTexture(),
    color: 0xf2e8d0,
    roughness: 0.95,
    side: THREE.DoubleSide,
  });
  return new THREE.Mesh(geo, mat);
}

/* グループ配下のMeshに影のキャスト/レシーブを設定(Points/Lineは除外) */
export function enableShadows(root: THREE.Object3D) {
  root.traverse((o) => {
    if ((o as THREE.Mesh).isMesh) {
      o.castShadow = true;
      o.receiveShadow = true;
    }
  });
}
