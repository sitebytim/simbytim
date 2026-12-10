# Destruction design (v0.3.0)

Code: `server/src/destruct.rs` (cells, support, damage) and the destruction section of
`server/src/sim.rs` (debris, blasts, ramming, ruin). Client: `client/src/main.ts`.

## The cell model

A building is a hollow shell on a 10 x 10 footprint, `layers` cells tall (whole metres, at least 4).

| Part | Material | Health |
|---|---|---|
| Walls (the 4 faces) | wall | 60 |
| Windows (rows 2, 5, 8... on some columns, buildings 5+ tall) | glass | 12 |
| Top layer, full slab | roof | 45 |
| Doorway: 2 cells wide, 2 high, on the face the door is on | none | |

Every cell has its own fixed Rapier collider, so a car or a person physically meets what is left.
Buildings have no interior floors or rooms yet; people "go inside" as an abstraction.

## What holds things up

`Structure::settle()` gives every cell a support value:

- Ground-level cells start at `SPAN` (5).
- A cell above a supported cell gets the same value (support climbs for free).
- A cell beside or below a supported cell gets one less.
- Value 0 = unsupported = the cell falls.

So any cell can reach at most 4 cells sideways from something that stands on the ground.
Consequences, all covered by tests:

- A whole roof of an intact building stands (its centre is exactly 4 steps from the walls).
- Open one wall: only the middle two cells of that roof edge sag.
- Open two adjacent walls: the corner quarter of the roof comes down, the rest stays.
- Blow out a doorway-sized hole: nothing falls, the wall bridges it.

Unsupported cells do not drop all at once. Each gets a random delay of 3 to 27 ticks (0.1 to 0.9 s),
and the check runs again after each batch.

## Damage

| Source | How it works |
|---|---|
| Car | When a car's real speed falls 2.5+ m/s below what was commanded the tick before (and it was above 3 m/s), it counts as a crash. Sphere at the front bumper, radius `1.6 + 0.1 * lost`, energy `6 * lost^2`. If anything broke the car keeps 55% of its speed so it can plough through. |
| Charge | Key X, $40, 3 s fuse, planted 2.5 m ahead of whoever you are. Sphere radius 6.5, energy 900. Max 4 planted at once. Also knocks nearby people over for 1.5 s and throws crates. |

In both cases a cell takes `energy * (1 - d / radius)^2` where `d` is its distance from the centre.
Measured on one house (276 cells), charges planted about 1 m outside the wall:

| Charges | Cells gone |
|---|---|
| 1 | 44 |
| 2 | 110 |
| 4 (one per side) | 276, ruined |

Not implemented: fire (thermal), the UFO beam, damage to cars and people, blast shadowing by walls.

## Rubble

Each removed cell becomes a 0.7 m dynamic chunk with the building's colour. Chunks collide with the
world, crates and each other, but not with people or cars (so rubble never traps anyone). At most 600
exist; past that the oldest are deleted. Rapier puts settled chunks to sleep.

Measured on the server: 600 chunks cost 0.43 ms per tick on average (worst 2.55 ms) against a 33 ms
budget. Client frame rate has not been measured on real graphics hardware.

## Ruin

Under half the cells left means ruined. At that moment: anyone inside is ejected and stunned for 2 s,
residents get a new home and workers a new job (both remembered), the shop stock is cleared and the
shop never restocks, and parcels addressed there are cancelled.

## Network

- `snapshot` (15 per second): cells removed since the last snapshot, chunks that are moving, planted
  charges, recent blasts.
- `sync` (every 2 s and on join): the full state, one digit per cell, the ruined flags, all chunks.
  A client that missed a snapshot heals within 2 s.

## Saves

`world.json` gains `cells` (one digit string per building) and `debris` (position and rotation of each
chunk). Cell health is not saved, so damaged but standing cells heal on reload. Planted charges are
not saved. Saves from 0.1 and 0.2 load and start with intact buildings.

## Tuning knobs (`server/src/sim.rs`, `destruct.rs`)

`SPAN`, `BLAST_RADIUS`, `BLAST_ENERGY`, `BLAST_PUSH`, `CHARGE_PRICE`, `FUSE`, `DEBRIS_CAP`,
`Mat::health`, the ram radius and energy in `Sim::ram`.
