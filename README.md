# Neighborhood Alpha (v0.3.0)

A small 3D town where 50 people sleep, work, eat, chat and remember. You possess one of them
at a time. You can drive, deliver parcels, and knock buildings down.
The Rust server runs the whole world; the browser draws it and sends key presses.

Docs: `docs/DEVLOG.md` (what was built and why), `docs/DESTRUCTION.md` (design and numbers),
`CHANGELOG.md`, `docs/roadmap-original.md`.

## Run it

You need Rust (https://rustup.rs) and Node 22+.

    cd client && npm ci && npm run build      # once, and after client changes
    cd ../server && cargo run --release

Open http://127.0.0.1:3000/?name=Tim (a second tab with another name is a second viewer).
The first Rust build takes a few minutes. Ctrl+C saves to `shard.db` and quits.

For client work: `cd client && npm run dev` (http://localhost:5173, server also running).

Tests: `cd server && cargo test --release`. CI runs the same plus the client build.

## Play

You are not a separate avatar. You possess one of the 50 residents, marked by a gem over their head.
Their needs, money, memories and thoughts are what you see. Everyone else is a person someone could possess.

- WASD move or drive; drag the mouse to look around; wheel zooms; arrows turn
- V cycles the camera: third person, through their eyes, whole town
- Click a person to read their thoughts and memories, then P (or the button) to possess them
- E: use or talk; go into your own home or workplace (E again to come out); buy a meal at a
  shop; pick up and deliver parcels ($30)
- Cars belong to a household. Walk to the driver's door and press E: the door opens and you get in.
  Other households' cars are locked; there is no carjacking.
- In the car: F engine, G gear (P, D, R; the car must be stopped), W gas, S brake, Space handbrake,
  E to get out (only when stopped in park)
- X: plant a $40 demolition charge 2.5 m ahead of you (3 second fuse, then run). Two or three bring a house down.
- Drive into a building at speed to go through the wall.
- 1x / 4x / 16x speeds up the world, but only while nobody is driving
- Person colours: green wandering, blue working, orange eating, purple sleeping, grey sheltering

## Your own models

Drop `.glb` files in `models/` and name them in `models/manifest.json`; see `models/README.md`.
No rebuild needed. Only use models you made or have the right to use; models ripped from
commercial games are not safe to ship.

## Settings (environment variables)

| Name | Default | Meaning |
|---|---|---|
| SEED | 1997 | City layout for a NEW world; a save keeps its own |
| SAVE | shard.db | Save file. Delete it to start over |
| BIND | 127.0.0.1:3000 | Use 0.0.0.0:3000 to let your local network join |

## Layout

    server/src/city.rs   seeded city + pathfinding
    server/src/sim.rs    NPCs, economy, weather, physics, player actions
    server/src/save.rs   SQLite save/load
    server/src/main.rs   WebSocket server
    client/src/main.ts   rendering, HUD, input
    shared/protocol.ts   message types (kept in step with the server by hand)

Tests: `cd server && cargo test --release`

## Limits

- **No accounts or passwords.** A name just returns you to the same person. Do not expose this to the internet.
- Any viewer can change the game speed for everyone. 16 connections maximum; more than two viewers untried.
- Destruction: buildings only (no fire, no beam), no interior floors, blasts go through walls,
  damaged-but-standing cells heal on reload. See `docs/DESTRUCTION.md`.
- Rubble is capped at 600 chunks; the oldest vanish first.
- Cars: one per household for the first 10 households. No traffic, no NPC drivers, no damage, no sound.
- NPCs do not react to cars or explosions beyond being knocked over, and may stand in the road.
- Models: static only (no animation); no Draco, Meshopt or KTX2; only the driver's door swings.
- Frame rate on real graphics hardware has not been measured. Tested on Linux with Chromium only.
- Gamepad support is new (v0.4.1) and tested only with a simulated pad, never real hardware. No radial menu, no Traveler's Trunk button (D-pad up only prints a note), no seamless interior transitions (no interiors exist), and driving by pad is untested in a browser. WebGL only, plain boxes for art.
- No license has been chosen yet.

See the status table at the top of `docs/DEVLOG.md`.
