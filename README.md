# Okitsunami — 沖つ波

**English** | [日本語](README.ja.md)

A sailing game where you take a galleon, a battleship, or a fishing boat out onto the open sea. Work the sails through shifting time and weather, and trade broadsides with enemy ships.

The wave physics and sailing behavior stay as close to the real thing as practical: a Gerstner-wave sea surface, propulsion determined by wind direction and sail angle, hull motion that follows the waves, damage from excessive heel, and flooding with bilge pumping. There are no image or audio asset files — textures are drawn in code at startup, and every sound effect is synthesized in real time.

| Galleon at noon | Night sailing | Enemy privateer |
|---|---|---|
| ![Galleon at noon](docs/screenshot-bevy-noon.png) | ![Night sailing](docs/screenshot-bevy-night.png) | ![Privateer](docs/screenshot-bevy-enemy.png) |

| Battleship | Fishing boat |
|---|---|
| ![Battleship](docs/screenshot-bevy-battleship.png) | ![Fishing boat](docs/screenshot-bevy-fishing.png) |

## How to play

Once you set sail, keep voyaging while sinking the enemy ships flying red flags. Three ships are available.

- **Galleon** (sail) — Cannot sail within 38° of the wind. Watch the wind and adjust your trim (auto-trim is available). In a storm, ease the trim to keep heel under 20°, or the hull will steadily take damage.
- **Battleship** (engine) — Heavy and slow to turn, but tough. Its two main turrets track enemies automatically, and the fore and aft guns fire independently.
- **Fishing boat** (engine) — Nimble but fragile, so watch out for enemy fire and rough weather. Aim the bow gun with the rudder.

### Controls

| Action | Keys |
|---|---|
| Rudder | A / D (or ← / →, or the slider at the bottom of the screen) |
| Sails / throttle | W / S (or ↑ / ↓, or the lever on the right) |
| Broadside | Q (port / fore gun), E (starboard / aft gun) |
| Bilge pump | P (hold) |
| Mute | M |
| Look around / zoom | Left mouse drag / wheel |

### How the world works

One in-game day takes about 30 minutes of real time (night is fast-forwarded). The sky and sea change color with the time of day; at night you rely on nothing but lanterns and moonlight.

The weather shifts from clear skies to storms. In a storm you'll ship water over the bow, so pump it out with the bilge pump. Enemy ships read the wind, run alongside you, and turn their broadsides to fire. Collisions deal ramming damage to both ships. On a clear day, a pod of dolphins may swim along with you.

## Getting started

Requires [Rust](https://rustup.rs/) (stable). Tested on macOS.

```bash
cd okitsunami-bevy
cargo run
```

The first build takes a few minutes. For distribution, use `cargo build --release`. The font is embedded in the executable, so the built binary runs on its own.

Two other implementations remain in this repository from earlier stages of development.

- [`okitsunami/`](okitsunami/) — React + TypeScript + Three.js + Tauri 2 version, the source the Bevy version was ported from. Run `npm install` then `npm run tauri dev` (or just `npm run dev` for browser-only).
- [`ocean-sailing.html`](ocean-sailing.html) — The original single-file HTML version for iPhone. Just open it in Safari to play.

## Implementation notes

The wave equations for buoyancy (CPU) and the sea-surface shader (GPU) are generated from the same constant definitions. If the two drift apart, ships sink into or float above the waves — with this setup, the behavior stays consistent no matter how the waves are tweaked.

All sound effects — wind, waves, rain, hull creaks, thunder, cannon fire, and engine noise (the fishing boat gets a put-put pulse) — are synthesized from combinations of filters and oscillators. The textures are likewise all drawn in code, down to the deck planking, canvas sails, fishing banner, and compass dial.

Architecture details and coordinate-system gotchas are collected in [`CLAUDE.md`](CLAUDE.md).

```bash
# Development commands (Bevy version)
cargo check                # type check
cargo test                 # unit tests
cargo run -- --verify      # verification mode: takes screenshots automatically and exits
```

## Roadmap ideas

Islands with running aground and treasure hunting, capturing enemy ships (boarding combat), fleet battles, individual sail handling (reefing), and trading.

## License

The code is under the [MIT License](LICENSE). The bundled font (Noto Sans JP) is under the [SIL Open Font License 1.1](okitsunami-bevy/assets/fonts/OFL.txt), and the patched swash in [`okitsunami-bevy/vendor/`](okitsunami-bevy/vendor/) is MIT / Apache-2.0; the original licenses are included for each.
