# Controller-first design

Status: DESIGN. Decision (Tim, 2026-12-14): the game must be fully playable on a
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
