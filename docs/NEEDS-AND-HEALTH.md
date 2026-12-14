# Needs, habits, injury and illness

Status: DESIGN ONLY (2026-12-14). Numbers are first guesses.
Note: the habit / "neat trait" idea is written here for the first time. I found no
earlier design of it in this repo's docs or code.

## Principle: gentle pressure, not chores
Tim disliked how fast Sims needs drained, which made it hard to get anything done.
- Need management should be about 10-15% of play time, never most of it.
- Tiers, not alarms: Fine, Peckish, Hungry, Starving (same for the others). Early
  tiers have mild effects; real penalties start late.
- Fulfilling a need is quick, and its effect lasts (a meal holds for hours).

## Time scale (the real cause)
One real second is one game minute, so a 10 game-hour hunger window is 10 real
minutes. The current rates (hunger +0.11 per game minute, energy -0.07) are not
unrealistic in game time; the clock is just fast.
Proposal: a `NEED_PACE` multiplier, default 0.5 (needs take twice as long in real
time), a world setting, applied to NPCs too so the town behaves the same. Day length
stays 24 real minutes at 1x.

## Needs
| Need | Tiers start at (game hours without) | Notes |
|---|---|---|
| Hunger | Peckish 5, Hungry 9, Starving 16 | meal resets for about 5 h |
| Hydration | Thirsty 3, Parched 7, Dehydrated 12 | faster than hunger, cheap to fix |
| Rest | Yawning 14 awake, Exhausted 20 | sleep debt: short nights carry over |
| Bladder | Needs the toilet 4 | triggers the hand-washing habit |
| Hygiene | Body Grubby 30, Teeth Furry 14 (twice daily), Hands (flag after toilet or dirty work) | three parts, not one bar |
Each person's persona traits (v0.4 `need_decay`) still scale these.

## Habits and the Neat trait
Manual choices become habits, and habits become routine for the AI.
1. **Habit** = trigger + action. Examples: wake up -> brush teeth; toilet -> wash
   hands; before eating -> wash hands; evening -> shower; bed -> brush teeth.
2. **Forming**: each time the player chooses the action at its trigger, a streak
   counts (suggest 5 times within 7 game days). Skipping it for 3 triggers breaks the streak.
3. **When formed**, the habit joins that person's **routine queue**: the AI (and the
   body when released from possession) performs it automatically at that trigger.
4. **Neat trait**: earned after three hygiene habits are formed.
   - Passive social buff: friendlier chats (a few percent), slightly faster
     friendship gain.
   - **Charm stat +1** (cap +1; one more at a long streak, max +2 total).
   - Fresh buff (mood) for a few hours after grooming, and lower illness risk.
5. **NPCs** form habits too, seeded by persona (e.g. Virgo and Capricorn lean neat),
   so the town differs: some neighbours are tidy, some visibly are not.
6. **Opposite**: ignoring hygiene for days gives **Unkempt** (Charm -, social
   buffs off, more illness). It is gentle and reversible, never a trap.
The habit and trait list is open-ended: later habits can be exercise, stretching,
making the bed, morning magic practice.

## Injury
- Types: bruise, sprain, cut, burn, bad fall. Severity 1 to 3.
- Sources: car impacts (the `Impact` event), blasts (stun exists today), falls,
  failed pratfalls. Stunt skill softens them.
- Treatment: rest, first-aid supplies in the Traveler's Trunk (bandage, ice pack),
  a pharmacy or clinic when those buildings exist, or an odd local healer
  (magic works, with absurd side effects).
- Recovery in game time: bruise about 1 day, sprain 3, bad fall about a week
  (tunable, shorter in resort mode).
- Debuffs: slower walking, Dexterity -, no stunts or Acts, pain mood penalty.
- Death is permanent but reincarnation is assured: see DEATH-AND-REINCARNATION.md.

## Illness
- Types: cold, flu, food poisoning, plus world flavor (e.g. a "Hex Flu", "Static
  Cling Fever"): absurd, mild, treated like normal illness.
- Causes: low hygiene, exhaustion plus rain, spoiled or sold-out-shop food, contact
  with the sick nearby.
- Course: exposure, incubation, symptoms, recovery. Contagious in a short radius.
- Treatment: rest, fluids (Hydration helps), medicine from a shop, a doctor.
- Debuffs: needs drain faster, lower sociability, Energy -, mood -.

## Debuffs (visible, capped)
Tired, Dehydrated, Hungry, Unkempt, Injured, Sick. Max 3 shown at once by severity;
each lists its cause and the fix, so limits stay visible to the player.

## AI hooks (existing code)
`choose()` has Sleep, Eat, Work, Shelter, Wander. Add Drink, Toilet, Wash, Treat and
Rest-sick, plus the routine queue consulted at triggers. `NpcData` gains needs,
habits, injuries, illnesses (all `#[serde(default)]`). Mood (v0.4) reads debuffs.
Possession: leaving a person returns them to their own routine queue.

## First slice (proposed)
NEED_PACE, Hydration, Bladder, three-part Hygiene, habit tracker, Neat trait, NPC
routine items, inspector display. Injury and illness are the next version.
Tests: pacing (nobody starves in a normal day), habit formation and breaking,
Neat effects bounded, save/load, NPC routines do not starve work time.

## Open questions for Tim
- Death: decided (permanent, with assured reincarnation); open items are in DEATH-AND-REINCARNATION.md.
- Is `NEED_PACE` 0.5 the right default, or make needs near-optional at low settings?
- Toilets, sinks and showers are interiors/furniture, which do not exist. Until they
  do, routine actions are abstracted at the home door with timers. Acceptable?
