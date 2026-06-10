/* 計器:船速・風速・帆走状態・時刻/天候 */
import { useHud } from "../state/store";

export function Gauges() {
  const speedKt = useHud((s) => s.speedKt);
  const windKt = useHud((s) => s.windKt);
  const pos = useHud((s) => s.pointOfSail);
  const luffing = useHud((s) => s.luffing);
  const timeText = useHud((s) => s.timeText);
  const weather = useHud((s) => s.weather);
  return (
    <>
      <div id="speedBox">
        <div className="gaugeLabel">船速</div>
        <div className="gaugeValue">
          {speedKt.toFixed(1)}
          <span className="gaugeUnit">kt</span>
        </div>
      </div>
      <div id="windBox">
        <div className="gaugeLabel">風速</div>
        <div className="gaugeValue">
          {windKt.toFixed(1)}
          <span className="gaugeUnit">kt</span>
        </div>
      </div>
      <div id="pointOfSail" className={luffing ? "luffing" : ""}>
        {pos}
      </div>
      <div id="worldChip">
        {timeText} ・ {weather}
      </div>
    </>
  );
}
