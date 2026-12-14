# Death and reincarnation

Status: DESIGN ONLY (2026-12-14, Tim's direction). Numbers are guesses.

## Direction from Tim
- Death is handled comically, quickly, as in GTA's wasted screen, not as a long
  Sims-style ceremony (tombstone, reaper). The sim is fast paced.
- **Death is permanent. Reincarnation is assured.**
- New game plus: the player is handed another randomized avatar with **most traits
  the same, but not all**: minor differences (eye or hair colour) and some major ones
  (origin, ethnicity), while **general habits stay the same**. It should feel like the
  same character sheet with different rolls, giving a sense the world is bigger than
  the life first known.

## The sequence (target: 10 to 20 seconds, every beat skippable)
1. **Checked Out card (about 2.5 s).** A quick, own-branded wasted-style card (not
   Rockstar's wording) with a deadpan cause line, then a laugh-and-point beat.
   Example quips: "Cause: dehydration. Water was available, and free, in four
   locations." / "Cause: a Slice of Heaven queue. Unconfirmed." Non-graphic.
2. **Reception (about 5 to 8 s).** A one-screen afterlife gag in the world's tone:
   a bored registrar, a take-a-number machine, a form with fine print. Magic is
   plain here, so nobody finds it strange. Hold any button to skip.
3. **Same sheet, new rolls.** The character sheet appears with each line marked
   Kept, Nudged or Rerolled, so the player sees exactly what changed.
4. **New arrival.** The new avatar steps off in the neighbourhood with the Traveler's
   Trunk (a forwarded one, via the post: "contents may have shifted in transit").
Default hand-off is the reincarnated avatar; the player may instead possess anyone
(existing mechanic).

## What carries over (per-trait chances, tunable)
| Part | Rule |
|---|---|
| Habits (Neat and others) | Kept, about 90% each |
| Passion | Kept 70%, else rerolled |
| Sign | Kept 60% (familiar likeness); animal and element follow the new birth year |
| Stat aptitudes | Each stat starts within 1 of the old life's average |
| Skills | Not kept as levels; kept as **Echo**: relearning a past skill is about 1.5x faster, and a small head start (about 15% of the old level, capped) |
| Appearance, minor | Eye and hair colour: about 50% change each |
| Origin, ethnicity, name, birth year | Rerolled about 70% (the major difference) |
| Money, car, house keys | Not kept |
| Karma | Sins weaken the matching stat; see KARMA.md |
Design guards: real-world origin and ethnicity are **cosmetic and backstory only**. They carry
no stat modifiers and no stereotyped traits. In-world peoples (see KARMA.md, Scorn) may be
the result of karma, again without stat penalties. They set appearance, hometown,
greetings or language flavour, and a keepsake item, nothing mechanical.

## Making the world feel bigger
- **Past-life echoes:** a few NPCs are tied to earlier lives (an old best friend now in
  a different face; a rival who feels strangely familiar). Small recognition lines,
  not full memories.
- **Life ledger:** the character sheet keeps the number of lives, short epitaphs and
  causes; a small cemetery marker in town for each past avatar (one-tap, no ceremony).
- Past lives can be quietly referenced by the world's satire (an insurance
  office with a "previous lives" checkbox).

## Causes of death and lethality
Cumulative, avoidable, readable: starvation or dehydration, untreated injury or
illness, severe crashes, collapses. Never a surprise one-hit kill from a bug.
World setting **Lethality: Off / Rare / Realistic**. Default Rare.
Griefing guard for the shared server (up to 16 viewers): demolition charges and
blasts injure and stun but do not directly kill other people unless lethality is
Realistic.

## NPC deaths
NPCs can die too, rarely, for the same reasons. The town stays full: each death is
followed by a **newcomer** who arrives with a trunk and an echo of the dead
person's sheet. In code this reuses the NPC's slot (bodies are fixed), so ids stay
stable.

## Implementation sketch
- `NpcData.lives: Vec<PastLife>` plus `soul: Soul` (habits, passion, aptitudes, echo
  skills, sign), all `#[serde(default)]`.
- `die(i, cause)` -> event to the viewer ("checked_out"), then `reincarnate(i)`
  which rerolls from a seeded RNG (seed + life number), resets needs, home stays or
  re-assigns, queues a Trunk delivery through the Depot loop.
- Client: Checked Out card, Reception scene, Sheet screen (all skippable), pad
  friendly (any button skips).
- Tests: deterministic rerolls, Kept/Nudged/Rerolled proportions, save/load across a
  death, slot reuse leaves no dangling car or keys, lethality off prevents death.

## Updates to other docs
NEEDS-AND-HEALTH.md: "no death" is replaced by this design.

## Open questions
- Is Rare the right default lethality, or Off for the first release?
- Should the old body leave a grave and an inheritance (the house or money), or
  nothing, because reincarnation is a fresh start?
- How strongly should past-life echo NPCs appear: rare surprises, or a visible
  feature?
