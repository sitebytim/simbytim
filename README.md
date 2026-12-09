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

- WASD move, left/right arrows turn, mouse wheel zoom
- E: buy a meal at an orange shop door; pick up a parcel at the purple depot and
  deliver it to the beacon ($30); or talk to someone nearby
- Click a person to see needs, money, friends and memories
- 1x / 4x / 16x speeds up the whole world (1x: one day = 24 real minutes)
- NPC colours: green wandering, blue working, orange eating, purple sleeping, grey sheltering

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

- **No accounts or passwords.** A name is your identity: anyone can type it and get that
  wallet. Do not expose this to the internet.
- Any player can change the game speed for everyone.
- 16 connections maximum. More than two players has not been tried.
- One fixed map shape; the seed shuffles which building is where, and their heights and colours.
- Everyone keeps the same 9:00-17:00 workday. Shops sell without staff.
- Conversation is a handful of fixed lines.
- No client-side prediction, so movement will feel laggy over a slow connection.
- Every client receives the whole world 15 times a second (fine at this size, not later).
- Keyboard and mouse only.
- Rendering is WebGL (not WebGPU yet), with plain boxes for art.
- Frame rate on real graphics hardware has not been measured.
- Tested on Linux with Chromium only. Not tried on Windows or macOS.

## Against the roadmap

Done: Phase 0 (movement, two-tab sync, Rapier physics, needs-driven NPCs).
Partly done from Phase 1: seeded city, needs, daily schedule, 10-item memory,
relationships, three shops with stock, delivery job, day/night, weather.
Also early: server authority (Phase 4) and SQLite saves (autosave every 5 minutes).

Not done: vehicles, modular building pieces, destruction, construction, careers,
property, factions, WebRTC, story engine, asset pipeline.

Changed on purpose: Rapier runs natively in the Rust server instead of in the browser,
and there is no Turborepo (two folders do not need it).
