# Controller-first design

Status: v0.4.1 implements movement, camera, driving inputs, target cycling with a focus ring, possession, interact and rumble (client/src/gamepad.ts). NOT built: radial menu, Trunk, indoor transitions. Decision (Tim, 2026-12-14): the game must be fully playable on a
gamepad. Interactions stay as simple as GTA or The Sims 2 on PS2. Keyboard and
mouse stay supported but are no longer the design baseline.

## Rules
1. Every action is reachable with at most two inputs (a button, or a button plus
   a menu pick).
2. One **context button** does the nearest sensible thing (open door, talk,
   perform, sit). When several options exist, it opens a **radial pie menu**
   (Sims style) navigated with the stick and confirmed with the same button.
3. No text entry in play. Names and notes are chosen from lists.
4. No mouse-only UI: every menu has focus navigation (D-pad / stick).
5. Show on-screen prompts with the button icon of the connected pad.
6. Timing actions have generous windows and no twitch requirements.

## Default layout (shown with Xbox / PlayStation names)
| Input | On foot | In a car |
|---|---|---|
| Left stick | Move | Steer |
| Right stick | Camera (3rd person orbit) | Look |
| A / Cross | Context action | Context action (engine, door) |
| B / Circle | Cancel, back out | Exit car |
| X / Square | Secondary (perform, plant charge) | Handbrake |
| Y / Triangle | Switch person (possession menu) | Gear (P/D/R) |
| RT / R2 | (unused on foot) | Accelerate |
| LT / L2 | (unused on foot) | Brake / reverse |
| LB / L1, RB / R1 | Cycle nearby targets | Camera view |
| D-pad up | Open Traveler's Trunk | same |
| D-pad left/right | Slow / speed time | same |
| Start | Pause / menu | same |
| Select / Back | Toggle info panel | same |
| Stick click | Sprint / reset camera | Horn |

Time speed remains locked while driving (existing rule).

## Technical plan
- Browser Gamepad API, polled each frame; radial dead zone 0.15, response curve
  for fine movement; hot-plug detection and an auto-switch of on-screen icons.
- Camera: right stick, with the existing boom that shortens near walls.
- Vibration for crashes, blasts and shop purchases where the browser supports it.
- Server protocol unchanged: the client already sends move, drive and interact.
  Needs a new "analog move" scale (walk vs run by stick tilt).
- All keyboard-only panels get focus handling; the inspector becomes target-based
  (cycle with bumpers, details in a side card).

## Not yet known
Real pads untested (this session has none; headless browsers cannot supply one),
so dead zones and button icons will need testing on hardware.

## Review of Qwen's controller proposal (2026-12-14)
Adopted:
- **Radial dead zone** (apply to the stick vector, not per axis, so diagonals do not
  feel square). Make dead zone adjustable because handheld sticks drift.
- **Edge-triggered buttons**: Qwen's sample reads `.pressed` every frame, which
  would fire Interact repeatedly while held; track press and release instead.
- **Guard missing buttons**: some pads report fewer than 8 buttons.
- **Target focus ring**: bumpers cycle the nearest valid person, car or door, with the
  camera easing toward it and a highlight. Do it in the client from snapshot
  positions and send only the existing `inspect` / `possess` messages; no new
  server `cycle_target` is needed.
- **Y / Triangle possesses the focused person**, **hold the context button for the
  radial menu** (Talk, Inspect, Give, Possess).
- **Haptics** through `gamepad.vibrationActuator` (not `navigator.vibrate`, which
  desktop browsers mostly lack): short for pickup and door, medium for engine and
  stun, long for blast and collapse. Trigger on events, not every frame.
Differences to decide (Tim):
- Qwen puts accelerate and brake on A/B in cars with triggers as a backup, and
  camera zoom on the triggers on foot. This doc keeps triggers for gas and brake
  (the usual driving feel) and A as the context action everywhere.
- D-pad up toggles camera mode (Qwen) versus opens the Traveler's Trunk (this doc).
  The trunk is core to the design, so I suggest D-pad up = trunk and camera mode on
  stick click or Select.
Deferred: seamless interior "lot" transitions. There are no interiors yet (known
limit), so this is a large feature, not a mapping change.
Unverified: the claim that Chinese handhelds and controller laptops are an
underserved market is a market assumption I cannot check from here.
