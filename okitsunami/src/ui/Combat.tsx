/* 斉射ボタンと敵船情報 */
import { useHud } from "../state/store";
import { firePort, fireStarboard } from "../game/game";

export function FireButtons() {
  const labels = useHud((s) => s.gunLabels);
  const mode = useHud((s) => s.gunMode);
  const reloadL = useHud((s) => s.reloadL);
  const reloadR = useHud((s) => s.reloadR);
  const rl = Math.ceil(reloadL),
    rr = Math.ceil(reloadR);
  return (
    <div id="fireRow">
      <button
        className={`fireBtn ${rl > 0 ? "cool" : ""}`}
        onPointerDown={(e) => {
          e.preventDefault();
          firePort();
        }}
      >
        {rl > 0 ? rl : labels[0]}
        <kbd>Q</kbd>
      </button>
      {mode !== "bow" && (
        <button
          className={`fireBtn ${rr > 0 ? "cool" : ""}`}
          onPointerDown={(e) => {
            e.preventDefault();
            fireStarboard();
          }}
        >
          {rr > 0 ? rr : labels[1] || ""}
          <kbd>E</kbd>
        </button>
      )}
    </div>
  );
}

export function EnemyBox() {
  const visible = useHud((s) => s.enemyVisible);
  const hp = useHud((s) => s.enemyHp);
  const dist = useHud((s) => s.enemyDistText);
  const kills = useHud((s) => s.kills);
  if (!visible) return null;
  return (
    <div id="enemyBox">
      <span className="eLabel">敵船</span>
      <div className="eBar">
        <i style={{ width: `${Math.max(0, hp * 100)}%` }} />
      </div>
      <span id="enemyDist">{dist}</span>
      <span className="eKills">
        撃沈 <b>{kills}</b>
      </span>
    </div>
  );
}
