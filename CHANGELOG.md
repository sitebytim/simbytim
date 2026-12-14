# Changelog

Newest first. The long version, with reasons and measurements, is in `docs/DEVLOG.md`.

## 0.4.1
- Gamepad support (standard mapping): left stick walk/steer with analog speed, right stick camera orbit, triggers gas/brake, A context (interact / engine), B back, X charge / handbrake, Y possess focused person / gear, bumpers cycle nearby people with a yellow focus ring, stick click camera view, D-pad left/right speed 1x/4x, rumble on blasts and cycling.
- Radial dead zone, response curve, edge-triggered buttons, safe with missing buttons or no pad.
- 5 client tests (`npm test`); simulated-gamepad browser run.

## 0.4.0
- Persona: each person has a sign, animal, element and passion, deterministic from the world seed; old saves get one on load.
- Traits change need decay, pay, chat friendliness, and joy in free time.
- Mood (0-100) shown in the inspector; thoughts reflect it.
- docs/DESIGN-PILLARS.md: life-sim / resort / sci-fi-and-magic direction.
- 2 new tests (20 total).

## 0.3.0 - 2026-12-09 - Destruction
- Every building is a 10 x 10 x N grid of 1 m cells (wall, glass, roof) with health.
- Load-bearing rule: cells that lose support collapse, a moment apart.
- Damage from cars (speed lost in a crash) and from demolition charges (key X, $40, 3 s fuse).
- Rubble: physical chunks, capped at 600, sleeping when settled, kept in saves.
- A building with under half its cells left is ruined: people are ejected, rehomed and rejobbed,
  a ruined shop never restocks.
- Client draws all cells in two instanced meshes and rubble in a third; explosion flash, screen shake.
- Saves record which cells are gone and where the rubble lies. Older saves still load.
- Fixed: facing direction was lost when you stopped, so a charge planted while standing still
  landed on your own feet.
- 18 automated tests (9 new for destruction).

## 0.2.0 - 2026-12-08 - Possession, cars, cameras
- Possess any resident (gem marker). Money, memory and thoughts belong to the person.
- Household cars: keys, door animation, engine, gears, driving.
- Third person, through their eyes and whole-town cameras, with wall avoidance.
- glTF model slots (`models/manifest.json`).

## 0.1.0 - 2026-12-08 - Prototype
- Rust (axum) server, Rapier physics, A* pathfinding, SQLite saves.
- Three.js client. 50 residents with needs, schedules, memory, relationships.
- Seeded city, shops with stock, delivery job, day/night, weather.
