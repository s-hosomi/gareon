/* オープニング:船選択・品質設定・戦績表示 */
import { useState } from "react";
import { useHud } from "../state/store";
import { setQuality, startVoyage } from "../game/game";
import type { ShipType } from "../game/ships/defs";

const SHIPS: Array<{ type: ShipType; name: string; spec: string; desc: string }> = [
  { type: "galleon", name: "ガレオン船", spec: "帆走 ・ 舷側砲 4×2門", desc: "風を読む者の船。嵐では縮帆を。" },
  { type: "battleship", name: "戦艦", spec: "機関 ・ 旋回砲塔 ×2(独立射撃)", desc: "砲塔が敵を自動追尾。前砲/後砲で各個射撃。" },
  { type: "fishing", name: "漁船", spec: "機関 ・ 船首砲 1門", desc: "俊敏だが脆い。荒海と敵には注意。" },
];

export function Intro() {
  const phase = useHud((s) => s.phase);
  const savedShip = useHud((s) => s.shipType);
  const quality = useHud((s) => s.quality);
  const totalKills = useHud((s) => s.totalKills);
  const totalSinkings = useHud((s) => s.totalSinkings);
  const [selected, setSelected] = useState<ShipType | null>(null);
  const sel = selected ?? savedShip;
  if (phase !== "intro") return null;
  return (
    <div id="intro">
      <div className="sub">PIRATE SAILING</div>
      <h1>沖つ波</h1>
      <div className="rule" />
      <p>
        昼夜と天候の移ろう海へ。船を選んで出航せよ。<br />
        <b>A/D</b>で舵、<b>W/S</b>で帆・機関、<b>Q/E</b>で斉射。マウスドラッグで見回し、ホイールでズーム。<br />
        赤い旗の敵船には<b style={{ color: "#ffd98a" }}>斉射</b>で応戦、浸水したら「排水」(P)。
      </p>
      <div id="shipSelect">
        {SHIPS.map((s) => (
          <div key={s.type} className={`shipCard ${sel === s.type ? "sel" : ""}`} onClick={() => setSelected(s.type)}>
            <b>{s.name}</b>
            <span className="sc1">{s.spec}</span>
            <span className="sc2">{s.desc}</span>
          </div>
        ))}
      </div>
      <div id="qualityRow">
        <span>画質</span>
        {(["low", "medium", "high"] as const).map((q) => (
          <button key={q} className={`qBtn ${quality === q ? "on" : ""}`} onClick={() => setQuality(q)}>
            {q === "low" ? "低" : q === "medium" ? "中" : "高"}
          </button>
        ))}
      </div>
      {(totalKills > 0 || totalSinkings > 0) && (
        <div id="statsChip">
          通算撃沈 <b>{totalKills}</b> ・ 喪失 <b>{totalSinkings}</b>
        </div>
      )}
      <button id="startBtn" onClick={() => startVoyage(sel)}>
        出 航
      </button>
    </div>
  );
}
