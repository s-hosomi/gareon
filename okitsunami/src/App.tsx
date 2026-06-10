import { useEffect, useRef } from "react";
import { initGame, toggleMute } from "./game/game";
import { useHud } from "./state/store";
import { Compass } from "./ui/Compass";
import { Gauges } from "./ui/Gauges";
import { StatusPanel } from "./ui/StatusPanel";
import { EnemyBox, FireButtons } from "./ui/Combat";
import { Tiller, TrimLever } from "./ui/Controls";
import { Intro } from "./ui/Intro";
import { GameOver } from "./ui/GameOver";
import "./App.css";

let initialized = false;

export default function App() {
  const sceneRef = useRef<HTMLDivElement>(null);
  const phase = useHud((s) => s.phase);
  const muted = useHud((s) => s.muted);

  useEffect(() => {
    // React 18 StrictMode の二重実行ガード
    if (sceneRef.current && !initialized) {
      initialized = true;
      initGame(sceneRef.current);
    }
  }, []);

  return (
    <>
      <div id="scene" ref={sceneRef} />
      {phase === "playing" && (
        <>
          <Compass />
          <Gauges />
          <StatusPanel />
          <EnemyBox />
          <FireButtons />
          <Tiller />
          <TrimLever />
          <button
            id="muteBtn"
            className={muted ? "" : "on"}
            onPointerDown={(e) => {
              e.preventDefault();
              toggleMute();
            }}
          >
            {muted ? "♪ OFF (M)" : "♪ ON (M)"}
          </button>
        </>
      )}
      <Intro />
      <GameOver />
    </>
  );
}
