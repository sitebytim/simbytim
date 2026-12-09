# Neighborhood Alpha (prototype 0.1)

A 2x2-block town with 50 people who sleep, work, eat, chat and remember.
The Rust server runs the whole world; the browser draws it and sends key presses.

## Run it

You need Rust (https://rustup.rs). The browser client is already built.

    cd server
    cargo run --release

Open http://127.0.0.1:3000/?name=Tim (a second tab with another name is a second player).
The first build takes a few minutes. Ctrl+C saves to `shard.db` and quits.

To change the client, you also need Node 22+:

    cd client
    npm install
    npm run dev      # http://localhost:5173, with the server also running
    npm run build    # updates what the server serves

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
- Cars: one per household for the first 10 households, parked at kerbs. No traffic, no NPC drivers,
  no damage, no lights or sound. Handling is simple (no skidding or weight transfer).
- Crashing into walls or people is possible but has not been tuned.
- NPCs do not react to cars and may stand in the road.
- Possessing someone in the middle of a task leaves it unfinished; they pick a new plan afterwards.
- Models: static only (no animation); no Draco, Meshopt or KTX2 compression; only the driver's door swings.
  Collision shapes stay fixed whatever your model looks like.
- The third-person camera avoids walls by rising over them, which can show a lot of roof in tight spots.
- Conversation is a handful of lines built from the person's real state.
- No client-side prediction, so movement will feel laggy over a slow connection.
- Keyboard and mouse only. WebGL only, plain boxes for art.
- Frame rate on real graphics hardware has not been measured.
- Tested on Linux with Chromium only.
- Saves from 0.1 load, but old player wallets are dropped (money now belongs to the person).

## Against the roadmap

Done: Phase 0 (movement, two-tab sync, Rapier physics, needs-driven NPCs).
Partly done from Phase 1: seeded city, needs, daily schedule, 10-item memory,
relationships, three shops with stock, delivery job, day/night, weather.
Also early: server authority (Phase 4) and SQLite saves (autosave every 5 minutes).

Added since: vehicles (basic), possession, camera modes, model slots.

Not done: NPC traffic, modular building pieces, destruction, construction, careers,
property, factions, WebRTC, story engine, asset pipeline.

Changed on purpose: Rapier runs natively in the Rust server instead of in the browser,
and there is no Turborepo (two folders do not need it).
