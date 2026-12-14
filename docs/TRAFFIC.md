# NPC traffic: design notes

Status: DESIGN ONLY. Based on a review of Qwen's proposal against the real code
(2026-12-14). Not built.

## What exists
`Car { home, driver: Option<usize> (a person index), engine, gear, door, controls }`,
`drive()` consuming `Controls { throttle, brake, steer, handbrake }`, `pose()` with
heading 0 facing +Z, `speed()`, `step_out()`, possession `take_over` / `release`
(release already steps the person out of a car and calls `decide`).
No road graph, no `car_owned` field, no persona-to-driving link.

## Qwen's idea, kept
- AI writes `Controls` for a car whose driver is a non-possessed person, so the
  physics, doors and crash code are reused. Possession wins (`pilot.is_some()`).
- Park, brake, shift to P and step out on arrival.

## Problems found in the proposal (must fix before it works)
1. **Heading maths is wrong for our convention.** We use heading = atan2(x, z)
   (0 faces +Z); the sample uses atan2(dz, dx), which would steer sideways.
2. **Straight-line driving would plough through houses.** Buildings are
   destructible, so a naive AI becomes a demolition machine. Cars need a road path.
3. **Borrow-checker errors.** It holds `&mut self.cars[c]` and `&mut self.npcs[i]`
   while calling `self.step_out(..)` and reading `self.physics`; needs split borrows
   or index-based steps.
4. **References things that do not exist**: `car_owned`, `find_household_car`,
   `persona.passion.dexterity`, picking Aries as a driver. Use `Car.home` and a
   persona rule we choose (e.g. distance and traits), not a sign list.
5. `take_over` zeroing controls is sensible; the proposed `release` would stop
   `step_out`, but today's code intentionally steps people out. Keep current.

## Proposed approach
1. **Road graph**: the roads are the corridors between the 2x2 blocks. Build a small
   node graph along their centre lines plus kerb spots from `parking_spots()`.
2. **Route**: A* over road nodes from the car's kerb spot to the kerb spot nearest
   the destination door; walkers do the last stretch (existing path code).
3. **Follow**: pure pursuit to the next node with target speed by curvature;
   proportional steering using heading = atan2(x, z).
4. **Safety**: brake when a person, car or rubble is in a short look-ahead cone;
   stop and wait if blocked; give up after a timeout and park.
5. **Who drives**: a person drives to work or shop when the trip is long (say over
   40 m), the household car is free, and traits allow; otherwise they walk.
6. **Crashes** reuse `Impact`, so AI cars can still hurt buildings, but only if
   blocked or pushed, not by routing.
7. **Time rules** stay: fast-forward is locked while anyone drives (applies to AI
   drivers too, so decide: lock only for player drivers, or cap AI speed).

## First slice
Road graph + A* + pursuit + park, for 4 cars, with tests: arrives, never enters a
building footprint, yields to a stopped car, and possession takes control mid-trip.

## Limits
Untested guesses: lane width, speeds, look-ahead sizes. No intersections logic,
no traffic lights, no pedestrians crossing rules yet.
