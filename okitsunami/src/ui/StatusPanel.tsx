/* 損傷・浸水ステータスと排水ポンプ */
import { useHud } from "../state/store";
import { setPumping } from "../game/game";

export function StatusPanel() {
  const water = useHud((s) => s.water);
  const damage = useHud((s) => s.damage);
  const show = water > 0.01 || damage > 0.01;
  if (!show) return null;
  return (
    <>
      <div id="statusBox">
        <div className="sRow">
          <span>浸水</span>
          <div className="sBar">
            <i style={{ width: `${water * 100}%` }} />
          </div>
        </div>
        <div className="sRow">
          <span>損傷</span>
          <div className="sBar">
            <i className="dmg" style={{ width: `${damage * 100}%` }} />
          </div>
        </div>
      </div>
      {water > 0.02 && (
        <button
          id="pumpBtn"
          onPointerDown={(e) => {
            e.preventDefault();
            (e.target as HTMLElement).setPointerCapture(e.pointerId);
            setPumping(true);
          }}
          onPointerUp={() => setPumping(false)}
          onPointerCancel={() => setPumping(false)}
        >
          排水(長押し / P)
        </button>
      )}
    </>
  );
}
