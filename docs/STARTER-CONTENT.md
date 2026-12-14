# Starter content: the suitcase, the mime, the tone

Status: DESIGN ONLY. Nothing here is implemented yet (see "First build slice").

## Tone guide
Borrowed from The Sims 1 and GTA San Andreas: a straight-faced world that quietly
parodies itself. Satire aims at systems and habits (gig apps, résumé inflation,
motivational posters), never at groups of people.
- Fake brands everywhere: "Slice of Heaven" pizza, "Noodle Rocket" delivery,
  "Mystic Mart" (wands, batteries), "Fine Print" bank.
- Radio and TV chatter, loading-screen quips, overly earnest tutorial narrator.
- Magic and sci-fi are mundane: the DMV has a teleport queue; a cursed toaster is
  a consumer-rights story. Nobody is amazed. That is the joke.
- Warm, never cruel. Failure is funny and recoverable (resort rule).

## Arrival
New to the neighborhood, one suitcase, no job, a bed at a short-term rental.
Everyone in town is already possessable, so "you" are simply the first person you
pick.

## The Traveler's Trunk (decided by Tim)
The suitcase is a **magical default item**: the Traveler's Trunk. It is every
avatar's initial inventory, and **every avatar has one**, player-possessed or not.
- It is a normal fact of the world, like pockets. Nobody remarks on it.
- It is the inventory: all carried items live in it (so it is also where bought or
  found things go). Capacity can be "bigger on the inside" and is a tuning knob.
- NPCs have trunks too, so what someone owns, trades or lends is real and visible
  on inspection. Possessing a person means opening their trunk.
- Starting contents below are the *default* kit; NPCs get their own kit from their
  passion and job (a baker has a rolling pin, a stargazer a brass telescope).
- Code shape: `NpcData.trunk: Vec<Item>` (`#[serde(default)]`, so old saves load).

### The trunk is an item
For immersion the trunk is a world object, not a menu. It can be set down, left
behind, lent, or lost (comic set-pieces, e.g. it wanders off, or is found in the
wrong town).
- Anyone without a trunk can **send for another by post**. At a mailbox or the
  Depot (the post office) choose "Order a Traveler's Trunk" (about $25). It arrives
  at their home in one to two days, carried by the existing Depot delivery loop, so
  a real person walks it to the door.
- Items inside a lost trunk are lost with it (unless it is found). The replacement
  arrives with a basic kit and a slip of paper with a deadpan note about the last one.
- Possible flavor: the delivery slip reads "Contents may have been rearranged in
  transit. We cannot explain this and are not required to."

## Default trunk kit (for the arriving player; NPCs vary)
| Item | Use |
|---|---|
| Performance clothes | Outfit that boosts Credibility for performance jobs |
| Clown makeup | One-use face; "Look the part" bonus for an hour |
| Knickknacks (rope, scarf, three coins, a rubber chicken) | Props that unlock first tricks |
| A little cash ($60) | Enough for food and a deposit |
| A crumpled flyer for pizza or noodle delivery | The "sensible" path, shown as a bored shrug |

## Two numbers per profession: Skill and Credibility
- **Skill**: what you can really do. Grows only by doing.
- **Credibility**: what people believe you can do. Grows by outfit, confidence,
  props, referrals, and *looking the part*.
- **Bluff**: you may take a job needing more Skill than you have, if Credibility
  covers the requirement. The gap is the risk.
- **Gap events** (comic, not criminal): the pizza oven catches fire, the stage
  curtain falls, the "surgeon" is asked to hold the scalpel. Outcomes: laughed out,
  fired, or, if Skill rises fast enough, "improvised genius".
- Each bluffed shift that goes fine raises Skill faster than normal. This is the
  "fake it till you make it" arc, played as a learning shortcut with real risk.
- Mime rhymes with crime, so the game winks at it: the chaotic option is
  pranks and pratfalls (invisible walls, imaginary rope, trapped-in-a-box on a
  busy road), which are public nuisance at worst, never real harm.

## Mime as the gateway career
Street Mime needs no résumé. It teaches Presence, Timing, Crowd Reading, Props.
Branches unlock by level:
1. Busker (music, juggling, caricature)
2. Clown / children's entertainer
3. Stage magician (illusion), later **real Spellcraft**: in a world where magic is
   plain, the twist is that pretending to do tricks and learning actual spells share
   a skill tree, and some teachers say the fake is the hard part.
4. Actor / voice work (links to film sets, ads for the fake brands)
5. Stunt performer (rewards the destruction systems: staged crashes, safe collapses)
6. Impersonator (mimic any profession's *look* for Credibility; any real skill
   still has to be earned)
Entry-level jobs (Slice of Heaven courier, Noodle Rocket rider) remain: steady
pay, low fun, a good fallback when "times get tough".

## Choices the player feels
- Safe job vs. street act vs. bluff into something big.
- Chaos is a style, not a punishment: prank-and-run is a reputation (Notoriety),
  tracked separately from Credibility and can sour neighbours' mood.
- Reputation is per person in town (they remember, as today in `memory`).

## Systems this touches (existing code)
- `NpcData`: add `skills`, `credibility`, `inventory`, `career`.
- Mood (v0.4): performing for a crowd lifts mood; flops lower it.
- Persona (v0.4): some signs are better showpeople; passions feed tricks.
- Destruction: stunt gigs.
- Memory: witnesses remember your best and worst acts.

## First build slice (proposed v0.5.0)
1. Traveler's Trunk on every person, shown on possession start (item list only).
2. Street Mime action (key): perform in a public spot, passers-by stop, tips arrive
   based on Skill+Credibility, mood effects on both sides.
3. Skill/Credibility numbers, saved, shown in the inspector.
4. Three bluff-gap events with comic memory lines.
5. Tests: determinism, Bluff risk grows with gap, saves load.
Not in the slice: other careers, outfits as visible models, branching tree UI.

## Open questions
- Resolved: every avatar has a Traveler's Trunk; nothing travels between bodies.
- Can a trunk be stolen, lost, or only lent? (Suggest: lendable and giftable;
  losing it is a comic set-piece, not a permanent penalty.)
- How much real-world satire is welcome in the fake brands?
