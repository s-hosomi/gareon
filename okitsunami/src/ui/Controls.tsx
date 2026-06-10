/* 操作:舵(ティラー)・トリム/スロットルレバー・自動トリム */
import { useRef } from "react";
import { useHud } from "../state/store";
import { setAutoTrim, setRudder, setTrim } from "../game/game";
import { clamp } from "../game/util";

export function Tiller() {
  const rudder = useHud((s) => s.rudder);
  const zoneRef = useRef<HTMLDivElement>(null);
  const dragId = useRef<number | null>(null);

  const apply = (clientX: number) => {
    const r = zoneRef.current!.getBoundingClientRect();
    const half = r.width / 2 - 30;
    const v = clamp((clientX - (r.left + r.width / 2)) / half, -1, 1);
    setRudder(v, true);
  };

  return (
    <div
      id="tillerZone"
      ref={zoneRef}
      onPointerDown={(e) => {
        dragId.current = e.pointerId;
        zoneRef.current!.setPointerCapture(e.pointerId);
        apply(e.clientX);
      }}
      onPointerMove={(e) => {
        if (e.pointerId === dragId.current) apply(e.clientX);
      }}
      onPointerUp={(e) => {
        if (e.pointerId === dragId.current) {
          dragId.current = null;
          setRudder(useHud.getState().rudder, false);
        }
      }}
      onPointerCancel={() => {
        dragId.current = null;
        setRudder(useHud.getState().rudder, false);
      }}
    >
      <div id="tillerTrack">
        <span className="tickL">取舵 ←A</span>
        <span className="tickR">D→ 面舵</span>
      </div>
      <div id="tillerLabel">舵 — ドラッグ / A・D</div>
      <div id="tillerKnob" style={{ left: `${50 + rudder * 38}%` }}>
        舵
      </div>
    </div>
  );
}

export function TrimLever() {
  const trim = useHud((s) => s.trim);
  const autoTrim = useHud((s) => s.autoTrim);
  const sail = useHud((s) => s.sail);
  const label = useHud((s) => s.trimLabel);
  const zoneRef = useRef<HTMLDivElement>(null);
  const dragId = useRef<number | null>(null);

  const apply = (clientY: number) => {
    const r = zoneRef.current!.getBoundingClientRect();
    setTrim(clamp(1 - (clientY - r.top) / r.height, 0, 1));
  };

  return (
    <>
      <div
        id="trimZone"
        ref={zoneRef}
        onPointerDown={(e) => {
          dragId.current = e.pointerId;
          zoneRef.current!.setPointerCapture(e.pointerId);
          apply(e.clientY);
        }}
        onPointerMove={(e) => {
          if (e.pointerId === dragId.current) apply(e.clientY);
        }}
        onPointerUp={() => (dragId.current = null)}
        onPointerCancel={() => (dragId.current = null)}
      >
        <div id="trimTrack">
          <div id="trimFill" style={{ height: `${trim * 100}%` }} />
        </div>
        <div id="trimLabel">{label} — W・S</div>
        <div id="trimValue">{Math.round(trim * 100)}%</div>
      </div>
      {sail && (
        <button
          id="autoTrim"
          className={autoTrim ? "on" : ""}
          onPointerDown={(e) => {
            e.preventDefault();
            setAutoTrim(!autoTrim);
          }}
        >
          自動トリム {autoTrim ? "ON" : "OFF"}
        </button>
      )}
    </>
  );
}
