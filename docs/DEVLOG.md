# Dev log

Project: a browser-based living-city simulation (working name Neighborhood Alpha).
Roadmap source: `docs/roadmap-original.md` (written with Qwen). This log records what was actually
built, why, what broke, and what was measured. Newest version first.

Conventions: times are the author's local time; "tested" means an automated test or a browser run
described here, never a guess.

---

## Where we are against the roadmap

| Roadmap item | Status |
|---|---|
| Phase 0: cube, server sync, physics, needs-driven agents | Done (50 agents, not 10 cubes) |
| P1 city generator | Seeded 2x2 block layout. Modular snap-together pieces not done |
| P1 NPC needs, schedule, memory, social | Done at a basic level |
| P1 player controls, vehicles | Possession, walking, cars with keys/gears. No third-person animation |
| P1 economy | Wallet, 3 shops with stock, delivery job |
| P1 day/night, weather | Done (sun, rain, fog) |
| P2 voxel structure, load-bearing | Done for buildings (1 m cells) |
| P2 damage types | Kinetic and explosive done. Fire and beam not done |
| P2 debris | Done, capped at 600 chunks (roadmap asked for 1,000) |
| P2 construction mode | Not started |
| P3 careers, bureaucracy, property, factions | Not started |
| P4 authoritative server, saves | Done early. Replication is "send everything", no interest management |
| P4 WebRTC, shard hosting UI, roles | Not started |
| P5 story engine, P6 content, P7 launch | Not started |

Deliberate differences from the roadmap:

- Rapier runs inside the Rust server, not as WASM in the browser. The server owns all physics, which
  is what anti-cheat needs. Costs: no client-side prediction.
- No Turborepo: two folders and a shared types file do not need it.
- Three.js on WebGL, not WebGPU. Nothing needs WebGPU yet.
- Possession replaced "player avatars": there are no separate players, only people who may or may
  not be possessed.

---

## 0.3.0 - Destruction

Design: `docs/DESTRUCTION.md`.

### Built
- `server/src/destruct.rs`: hollow 10 x 10 x N cell shells, a collider per cell, a support solver,
  sphere damage, saving as one digit per cell.
- Sim: cell collapse queue, rubble chunks with a cap, ram damage from cars, demolition charges,
  ruined buildings (ejects, rehomes, rejobs, closes shops), blasts that stun and push people.
- Client: all cells in two instanced meshes (solid, glass), rubble in a third, charge blinking,
  explosion flash and camera shake. Windows still glow at night (glass mesh).
- Collision groups so rubble ignores people and cars.
- Saves carry cells and rubble. Old saves load.

### Decisions
- **Cells, not meshes.** The roadmap's voxel idea. 1 m cells give about 280 cells for a house and
  about 500 for an office, cheap enough to simulate and to draw in two draw calls.
- **Hollow shells.** Solid blocks would be 10x the cells for no visible gain.
- **Support rule is "reach at most 4 cells sideways from the ground".** Simple, predictable, easy to
  show a player ("why did that fall?"), and cheap: one bucketed pass per hit.
- **Collapse is staggered** (0.1 to 0.9 s) so it reads as a collapse, not a pop.
- **Cars crash by speed lost.** The drive code sets velocity from controls every tick, so physics
  contact events would be hidden. Comparing commanded and real speed catches any hard stop.
- **Rubble ignores people and cars.** Avoids invisible traps and keeps cost down. Revisit if cars
  should be able to jam on rubble.
- **Resync every 2 s** instead of reliable delivery per message. Simple, and robust to dropped
  frames on slow clients.
- **A ruined building rehomes people** rather than leaving them stuck at a door that cannot open.

### Bugs found and fixed
- A charge planted while standing still landed on the planter's own feet. Cause: the "last direction
  walked" was overwritten with zero when keys were released (the direction length was clamped to at
  least 1 before the check). Found because a test expected the planter to be knocked back and they
  moved 0.003 m. Fixed to remember the last real heading.
- First ram test (parked car, brakes on) broke 5 cells. Retuned damage so a driven car at about 12 m/s
  breaks 20+ cells and ploughs through a whole house. A 2.5 m/s bump breaks nothing (tested).
- First blast tuning needed four charges to flatten a house. Retuned: one bites, two wreck, four
  flatten (numbers in `docs/DESTRUCTION.md`).
- Two of my own test expectations were wrong about the support rule (the corner column of the roof
  loses support with its wall). The rule was right; tests were corrected and now document the exact
  behaviour.

### Measured
- 18 tests pass (`cargo test --release`), 9 of them new for destruction: buildings stable at start
  and doorways open; two walls gone drops exactly the predicted roof corner; one wall gone sags only
  two roof cells; driving through a house; slow bump breaks nothing; charges need money and obey the
  fuse; rubble cap and cost; ruin rehomes people and closes shops; destruction survives a save.
- Three simulated days of 50 residents: 0.027 ms per tick (the budget is 33 ms).
- 600 rubble chunks: 0.43 ms per tick average, 2.55 ms worst.
- Browser run (headless Chromium, software rendering): charges, flash, flying rubble, hole in the wall,
  planter knocked back, no console errors. Frame rate on real hardware not measured.
- Saves from 0.1 and 0.2 load with the new server.

### Known limits
- Paths still treat a ruined building's footprint as blocked, so nobody walks through the rubble.
- No interior floors, so nothing is lost when a "floor" falls, and nobody is hurt by a collapse
  (they are ejected, not injured).
- Blasts are not blocked by walls: a charge on one side reaches through to the other.
- Damaged-but-standing cells heal on reload (health is not saved).
- A household whose house is ruined keeps no car (the keys belong to the building).
- Client rubble is bounded at 700 slots; the server caps at 600.

### Notes for the traffic and zodiac AI work (not started)
- The place decisions are made is `Sim::choose` and `Sim::decide` (`server/src/sim.rs`). A
  temperament would feed into those, and saves can gain new fields safely because `NpcData` fields
  can default (the v0.3 delivery field did this).
- Cars are currently only driven by possessed people. NPC drivers need a path follower on roads and
  a way to hand a car back and forth with possession (the door and key logic already exists).

---

## 0.2.0 - Possession, cars, cameras

### Built
- Any resident can be possessed. The gem over their head marks it. The side panel shows that person's
  thought, home, job, friends and memories. Money, hunger and a carried parcel belong to the person.
- Household cars: keys per household, door that opens, engine, P/D/R, driving physics (simple bicycle
  model), brakes, handbrake. No carjacking by design.
- Cameras: third person (drag to orbit, rises over walls instead of clipping), through their eyes, whole
  town.
- glTF slots for a person and a car (`models/manifest.json`, hot-loaded, no rebuild).
- Fast-forward is disabled while anyone is driving.

### Decisions
- The user's idea: play as any character, like reading a novel from different viewpoints. So there is no
  separate player entity at all.
- Cars belong to a household so that stealing is not the default way to get one.
- Saves store which person each name was last possessing.

### Bugs found and fixed
- Third-person camera clipped into walls; added a boom that shortens and rises.
- First-person eye height inside a car was wrong; lowered.
- Tests pinned behaviour of keys, gear changes at speed, leaving mid-drive.

### Measured
- 9 tests passed at this point. Browser drive-through: walk to the door, E, engine, gear, drive, brake,
  park, get out, switch body, no console errors.

### Known limits
- No NPC drivers or traffic. Handling is simple. Models are static.

---

## 0.1.0 - Prototype

### Built
- Rust server (axum, Rapier, SQLite via rusqlite), A* on a 40 x 40 grid, seeded city, 50 residents.
- Three.js client with a half-resolution render for the chunky look, HUD, inspector.
- Needs (hunger, energy), schedule (sleep, work, eat, wander, shelter in rain), 10-item memory, social graph.
- Three shops with stock, delivery job, day/night, rain and fog. Autosave every 5 minutes.

### Bugs found and fixed
- Shops sold out in the first day so late eaters could not buy. Tuned stock. Then found people buying
  a meal every tick while standing in the shop: added "already fed, wait". Added a test: nobody buys
  more than 12 meals in three days (measured 5 to 7).
- Client re-sent movement every frame; fixed to send only on change.

### Measured
- 3 days of 50 residents in 2.3 s of CPU. All 50 slept and worked each day.

---

## Process notes
- The development environment cannot reach GitHub with the connected account, so history was
  reconstructed locally: v0.1.0 and v0.2.0 are commits made from saved copies of those states, v0.3.0
  is the real working tree. The commit dates are the date they were made, not the date of the work.
- `cargo new` creates a nested git repository inside `server/`; it is excluded from this repository.

## v0.4.0 - persona, mood, design pillars
Design correction from Tim: life simulator and escapist resort, not GTA. Wrote docs/DESIGN-PILLARS.md.
Adapted the Word document's deterministic generator (persona.rs) minus crime systems.
Limits: passions only add mood while wandering (no venues yet); no spells/machines; mood has no visual effect;
trait tables are my own numbers, untuned; client frame rate and browser UI not re-tested this round (build passes).
Tests: 20 passed.

## docs: starter content design
Added docs/STARTER-CONTENT.md (tone guide, suitcase, Skill vs Credibility bluff system, mime career branches). Design only; no code changed, no version bump.

## docs: stats, skill tree, controller-first, trunk as item
Added docs/STATS-AND-SKILLS.md (6 stats; Mimicry affinity Psi 0.40 / Dexterity 0.35; tree; growth formula),
docs/CONTROLLER.md (controller-first rules, layout, Gamepad API plan; untested on hardware),
and updated STARTER-CONTENT (trunk as an orderable item delivered by the Depot loop) and DESIGN-PILLARS (magic odd but accepted).
Design only; no code changed. All numbers untuned.

## docs: mime acts
Added docs/MIME-ACTS.md (Play Along, Focus, ceilings, example acts by level, jack-of-all-trades arc). Design only; untuned.

## docs: Copycat
Tim's correction: Mimicry can copy real skills from other professions. Added Copycat (observe, borrowed skill capped by Mimicry, repertoire slots = Psi/2, fade, partial conversion to real skill) to STATS-AND-SKILLS.md; MIME-ACTS ceiling rule updated. Design only; untuned.

## docs: As Seen on TV and Guises
Added the passive TV-watching Copycat (channels teach skill families, 1.5x live rate, fidelity cap 0.7, TV brain risk) and Guises (saved outfit+skill loadouts in the trunk) to STATS-AND-SKILLS.md. Design only; untuned.

## docs: review of Qwen's traffic and controller notes
Added docs/TRAFFIC.md (real code vs Qwen's sample: wrong heading convention, would ram houses, borrow errors, nonexistent fields; road-graph approach proposed) and a review section in CONTROLLER.md (what is adopted, what differs). Design only.

## v0.4.1 - gamepad input
Added client/src/gamepad.ts (radial dead zone 0.18, power curve, edge-triggered buttons, rumble) and wired it into main.ts.
Mapping follows docs/CONTROLLER.md with these choices: A = interact on foot, engine in a car; B = close inspector / exit car;
Y = possess focused person on foot, gear in a car; X = charge on foot, handbrake in a car; bumpers cycle people within 40 m;
L3/R3 camera view; D-pad left/right speed 1x/4x. Server unchanged: analog walk already scaled by magnitude.
Verified: 5 unit tests; headless Chromium with a mocked navigator.getGamepads (full/half/drift stick, RB/LB cycling, Y possess,
held A sends one interact, disconnect safe, no console errors).
Limits: no real controller tested; no on-screen button prompts or icons; radial menu not built; driving by pad (triggers) only unit tested for trigger values, not driven in a browser; rumble depends on browser support; D-pad speed still obeys the server's driving lock.

## docs: switching while driving
Added docs/SWITCHING.md: current behaviour (instant stop on release), GTA VI same-car switching (sourced), pull-over vs block vs AI-carries-on, client-side transition without pausing the shared world. Design only.

## docs: needs, habits, injury and illness
Added docs/NEEDS-AND-HEALTH.md (tiered gentle needs, NEED_PACE, habit formation and Neat trait with Charm bonus, injury, illness, debuffs). Updated SWITCHING.md with distance-tiered transitions. Design only.

## docs: death and reincarnation
Added docs/DEATH-AND-REINCARNATION.md (quick Checked Out card, reception gag, same-sheet-new-rolls table, echoes, lethality setting, griefing guard). NEEDS-AND-HEALTH updated. Design only.

## docs: karma
Added docs/KARMA.md (five sins mapped to stats, caps, 40% carry-over as Karmic Debt, penance, virtues, hard rule: never affects appearance/origin/ethnicity, harm-to-people not property, body-hopping loophole). DEATH-AND-REINCARNATION table updated. Design only.

## docs: karma revision (Scorn)
Tim wants karmic consequences for prejudice. Added Scorn as a sixth sin targeting in-world peoples (reborn as the kind scorned, no stat penalty, biased NPCs visible), and kept real-world ethnicity cosmetic with the reason stated. Design only.

## docs: stance on racism
Added a short stance section to KARMA.md: not endorsed as policy, never rewarded, no lecturing, not provoked, bigots can appear as satire targets, in-world peoples for mechanics.

## docs: Alien premise and bonds
Added docs/ALIEN-AND-BONDS.md: player is an Alien wearing a vessel; possession gated by emotional bonds (Nudge, Guide, Full), Empathy skill, Cover and Suspicion for roleplay, Alien and Sandbox modes, karma follows the soul. KARMA and STATS updated. Design only; biggest pivot to the core loop.
