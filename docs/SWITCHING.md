# Switching people while driving

Status: DESIGN ONLY (2026-12-14, Tim: "rethink possessing another avatar while
driving; maybe a paused transition like GTA V / VI").

## What the code does today
Possessing someone else makes `release()` run on the person you leave. If they are
in a car, it **zeroes the car's velocity and steps them out**. At speed that is an
instant dead stop from, say, 15 m/s with the driver popping out beside the road. It
is the part to rethink.

## What Rockstar does (and what is unverified)
- GTA VI, per Rockstar North's Rob Nelson (Famitsu interview, reported by GamesRadar
  on 2026-08-31): switching between Jason and Lucia is limited by story
  progression, and in the trailer's bank-escape mission you switch mid-drive from
  the shooter in the back to the driver, because both are in the same car.
  The article gives no detail on transition style or inputs.
- GTA V: a camera swoop to the new character, with the old one carried on by the
  game. That is from memory, not checked.
Lesson: the smoothest case is switching to someone **already in the same car**;
the hard case is switching to someone elsewhere.

## Our cases
1. **Same car (driver <-> passenger)**: instant, seamless, no transition beyond a
   quick camera ease. Needs passenger seats (cars have only a driver today).
2. **Switch away while driving**: the car must not stop dead. Options:
   - A. Block until stopped. Simple and safe, but frustrating and un-fun.
   - B. **Auto pull-over**: the car brakes smoothly (about 3-4 s, limited
     deceleration, keeps steering straight), shifts to P, engine off, driver steps
     out. Needs no traffic AI. Recommended now.
   - C. **AI carries on** (GTA V feel): the driver keeps going to their destination.
     Needs the traffic AI in docs/TRAFFIC.md. Recommended later; B stays as fallback.
3. **Switch to someone who is driving (AI)**: you take the wheel with the car's
   current speed intact; no stop. Natural once traffic exists.
4. **Block cases**: mid-crash, airborne, or while a fuse or door animation is
   running; show a short "not now" cue instead of a failed switch.

## The transition (Tim, 2026-12-14: tiered by distance)
- **Far away**: the GTA V style map swoop: camera rises to a town view, travels,
  and drops onto the new person.
- **Close by**: a smoother, shorter move (the world position is easy to find and the
  scene is already being simulated), no map view.
- Cut-off distance is a tuning value (suggest about 40 m, the same range as target
  cycling). Passenger seat mechanics still need designing and building.

- A quick camera move: pull up and back, travel, drop in on the new person
  (about 1 to 1.5 s, skippable with any button). During this the old person is
  already running case 2B or 2C.
- **Do not pause the world.** The server is shared by up to 16 viewers, so a global
  pause would freeze everyone else. The transition is client-side only (camera and
  a fade); the simulation keeps running. (Tim suggested a pause "like GTA"; this is
  the multiplayer-safe version of that feel.)
- Existing rule stays: fast-forward is locked while anyone drives.

## Implementation sketch (not started)
- `Car.autopilot: Option<AutoPilot>` with `{ park: bool }`: each tick set
  `Controls { throttle: 0, brake: ramp, steer: 0 }`, then P and `step_out` when
  `speed < 0.3`. `release()` starts it instead of zeroing velocity.
- Possessing a person who is driving takes over the car's `controls` in place.
- Client: transition camera state machine and a "Switch" prompt; pad Y already
  possesses a focused person.
- Tests: switching at 12 m/s never exceeds a set deceleration, ends parked with the
  person outside; a possess during a crash is refused; load/save mid-autopilot.

## Open questions for Tim
- Default for switching away while driving: pull over (B) or block (A)?
- Should the transition be skippable, and how long?
- Are passenger seats wanted soon (they make the best switching case)?

Sources: [GamesRadar, 2026-08-31](https://www.gamesradar.com/games/grand-theft-auto/gta-6-wont-let-you-switch-between-lucia-and-jason-whenever-you-want-because-it-would-be-unnatural-for-story-progression/)
