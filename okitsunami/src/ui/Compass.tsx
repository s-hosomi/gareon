/* コンパス(SVG)。針と風矢印は画面の回転方向に合わせて負値で回す */
import { useHud } from "../state/store";

const DEG = Math.PI / 180;
const DIRS: Array<[string, number]> = [["北", 0], ["東", 90], ["南", 180], ["西", 270]];

export function Compass() {
  const heading = useHud((s) => s.heading);
  const windDir = useHud((s) => s.windDir);
  return (
    <div id="compassWrap">
      <svg id="compass" viewBox="0 0 120 120">
        <circle cx="60" cy="60" r="56" fill="rgba(13,31,40,.6)" stroke="#c9a14e" strokeWidth="2" />
        <circle cx="60" cy="60" r="46" fill="none" stroke="rgba(201,161,78,.35)" strokeWidth="1" />
        <g>
          {DIRS.map(([label, deg]) => {
            const rad = (deg - 90) * DEG;
            return (
              <text
                key={label}
                x={60 + Math.cos(rad) * 38}
                y={60 + Math.sin(rad) * 38 + 4}
                textAnchor="middle"
                fill={deg === 0 ? "#ff8866" : "#eaf6f4"}
                fontSize="11"
                fontWeight="700"
              >
                {label}
              </text>
            );
          })}
          {Array.from({ length: 12 }, (_, i) => i * 30)
            .filter((d) => d % 90 !== 0)
            .map((d) => {
              const rad = (d - 90) * DEG;
              return (
                <line
                  key={d}
                  x1={60 + Math.cos(rad) * 42}
                  y1={60 + Math.sin(rad) * 42}
                  x2={60 + Math.cos(rad) * 48}
                  y2={60 + Math.sin(rad) * 48}
                  stroke="rgba(234,246,244,.5)"
                  strokeWidth="1.2"
                />
              );
            })}
        </g>
        <g transform={`rotate(${-(windDir + Math.PI) / DEG} 60 60)`}>
          <path d="M60 14 L66 30 L60 26 L54 30 Z" fill="#7ad0ff" stroke="#0d1f28" strokeWidth="0.8" />
        </g>
        <g transform={`rotate(${-heading / DEG} 60 60)`}>
          <path d="M60 24 L65 64 L60 58 L55 64 Z" fill="#e8cf94" stroke="#3a2c10" strokeWidth="1" />
        </g>
        <circle cx="60" cy="60" r="4.5" fill="#c9a14e" stroke="#3a2c10" />
      </svg>
    </div>
  );
}
