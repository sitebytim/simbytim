# Mime Acts: shared fiction and the jack of all trades

Status: DESIGN ONLY. Numbers are guesses. (Tim, 2026-12-14.)

## Idea
At high Mimicry, pretending starts to *work*. Psi makes a performance a suggestion
the world half-agrees to: the mime acts, the audience plays along, and for a while
the fiction has real, bounded effects. Because Mimicry imitates any craft, an
advanced mime becomes a **jack of all trades**, a little good at everything and
the master of none, and the player learns this as the tree deepens.

## Core rules
1. **An Act** has a *fiction* (what is pretended), a *cast* (who is in it), and a
   *duration*. It starts when the mime performs it (context button, then pick from
   the radial menu, so controller-friendly).
2. **Play Along check**: each person in range decides whether to join. Chance
   rises with the mime's Psi, Charm and Presence, with the person's mood and
   sociability, and falls with their Nerve and Wit. Joiners experience the fiction.
   Refusers are unaffected, and enough refusers (or a laugh at the wrong moment)
   **break the Act** early, with comic fallout.
3. **Cost**: each Act drains *Focus* (Psi and Nerve based). An empty Focus ends the
   Act and leaves you tired and a bit foolish.
4. **Ceiling**: an Act imitates a skill's *outcome* only up to a cap well below
   real mastery (suggested: effect strength at most 40-60% of a real expert, and
   cooldowns). Copycat (see STATS-AND-SKILLS.md) lets a mime *borrow* real skills
   from people they observe; borrowed skill is capped by Mimicry and fades, and an
   Act's strength can use the borrowed level. Real Skill beats both once it passes
   roughly 60, which keeps cooks, drivers and builders worth being.
5. **Bounded and harmless in tone**: effects are comic, reversible and non-lethal.
   Consistent with the resort pillar.

## Example Acts (by Mimicry level, rough)
| Lvl | Act | Fiction | What really happens |
|---|---|---|---|
| 10 | Invisible Wall | Pantomime wall | Blocks a doorway for joiners for a short time (they walk around it) |
| 20 | Imaginary Breakfast | Cook and serve a huge meal | Hunger falls for the mime and every joiner (partial, not full, and a small mood bump); uses no stock |
| 30 | Invisible Box | Trap someone in a box | A joiner is held in place for a few seconds, pushing at invisible glass |
| 40 | Bang! | "Fire" a prop-less shot | A joiner plays dead: stunned, falls, gets up laughing. Needs the target to join, no real damage |
| 50 | Invisible Elevator | Press a button, rise | Joiners are carried to a high vantage point and brought back down; a camera moment, not a flight system |
| 60 | Citizen's Arrest | Arrest someone without cuffs | A joiner (even an official, once such NPCs exist) stands "arrested" and follows for a while |
Later: Impersonate a Doctor (rest bonus), Mime a Bridge, and so on.

## The jack-of-all-trades arc
- The tree lets you mimic the *manner* of any profession (Credibility) and now its
  *effect* (Acts), so a high mime can plausibly hold gigs in many fields.
- Drawbacks keep it interesting: Focus drain, Play Along failures, cooldowns, no
  access to the best income or tools without real Skill, and a reputation as a
  flake or a fraud when the gap shows (Notoriety).
- Late game story: the "fake" and "real" blur, which fits the world where magic is
  plain and strange. Characters may joke that nobody can tell where the performance
  ends and the spell begins.

## Implementation notes (existing systems)
- Imaginary Breakfast uses the same `hunger` field as a meal; Bang! and Invisible
  Box use the existing `stun`; Wall needs a temporary blocker (new, small).
- Server decides every Play Along roll (seeded by tick), so all clients agree.
- Elevator needs vertical camera and a safe return position; do last.
- No police NPCs exist yet; "arrest" waits for a Constable role.

## First slice
Invisible Wall and Imaginary Breakfast, with Play Along and Focus. Elevator, Box,
Bang and Arrest come after.

## Limits and risks
- Balance is the big risk: if Acts are too strong, real careers feel pointless.
  The ceiling and cooldowns are the control knobs; tune with play.
- "Bang!" and "Arrest" need care to stay comic and consensual; they work only on
  players and NPCs who play along.
