/* 沈没画面 */
import { useHud } from "../state/store";
import { resetGame } from "../game/game";

export function GameOver() {
  const phase = useHud((s) => s.phase);
  const kills = useHud((s) => s.kills);
  if (phase !== "gameover") return null;
  return (
    <div id="gameover">
      <div className="sub">THE SHIP IS LOST</div>
      <h1>沈 没</h1>
      <div className="rule" />
      <p>
        船は波に呑まれた——。今回の撃沈数:{kills}
        <br />
        嵐ではヒールを20°以内に抑え、浸水したら排水を。
      </p>
      <button id="retryBtn" onClick={resetGame}>
        再 出 航
      </button>
    </div>
  );
}
