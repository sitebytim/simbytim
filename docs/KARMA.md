# Karma

Status: DESIGN ONLY (2026-12-14, Tim: "a Karma system could help death matter more;
bad karma yields unfavorable stats upon reincarnation associated with the nature of
the sin in the previous lifetime"). Numbers are guesses.

## Idea
Each life keeps a karma ledger. At death it is read out at Reception and shapes the
next life's rolls: sins weaken the stat that matches their nature. This is what
makes permanent death matter without making it long or grim.

## What counts (and what does not)
Karma measures **harm to people and neglect of duty**, not property damage.
Destruction and chaos stay a legitimate way to play: blowing up an empty building,
ramming a wall, comic Mime pranks that people play along with are all karma-neutral.
What counts is what happens *to people*.

| Sin | Examples (from existing or planned systems) | Rebirth effect |
|---|---|---|
| Wrath | Injuring people with blasts or cars, starting quarrels, ruining an occupied home | Nerve -, "Short Fuse" quirk |
| Greed | Taking from trunks or shops without paying, scams, hoarding while neighbours starve | Charm - |
| Sloth | Neglecting needs, habits and work for long stretches | Vigor - |
| Deceit | A bluff that harms others, fraud when the Skill/Credibility gap hurts someone | Psi - (the faker loses perception) |
| Excess | Gluttony and overdoing it, repeated | Needs run faster ("Hollow Leg") |
Starter set of five; more can be added. Virtues mirror them (see below).

## Scorn: prejudice and walking in their shoes (revised 2026-12-14)
Tim's position: repeated prejudiced wrongdoing should have karmic consequences, it is
a teachable lesson, and players may indulge in bad behaviour as a pressure valve
because consequences are natural, like fire burning.
Agreed in principle: any bad act is allowed, and karma is the consequence.
Design choice: the prejudice system targets **in-world peoples** (fictional kinds in a
world where sci-fi and magic are plain: e.g. Gearfolk, Cinderkin, Lumen-born; names
are placeholders), not real-world ethnicities.
- **Scorn** is a sixth sin: repeated hostile or unfair treatment of someone because
  of their kind. Scores are tracked per kind.
- **Rebirth**: at a high score the player is reborn as the kind they scorned most.
  There is **no stat penalty for being that kind**. The lesson is experiential: prejudiced
  townspeople treat you coldly, some doors are harder to open, and friendly allies
  exist. The unfairness belongs to the biased NPCs, not to the kind.
- **NPC bias**: a minority of NPCs (about 10 to 15%) hold a visible bias in the
  inspector. They chat less kindly with that kind, and they earn Scorn too.
  Possessing one and acting on it is allowed; it is never rewarded.
- **Reception** reads it deadpan: "Scorn, 72, toward Gearfolk. Placement adjusted.
  Fine print: they are lovely, actually."
- **Why not real ethnicities?** A mechanic where being a real ethnicity is the
  punishment, or where players practise abuse against real groups, encodes that those
  groups are inferior or fair targets. Fire and water are physical laws; an ethnicity is a
  person's identity, so the analogy breaks. Fictional peoples teach the same lesson
  without that cost, and this is the version I will build. Real-world cultures appear only
  as cosmetic and cultural flavour (names, greetings, keepsakes).

### Stance on racism (Tim, 2026-12-14)
- Prejudice is a stupid sin, and it turns deadly. The game does not endorse it as a
  policy and never rewards it. No lectures and no shaming of players for having
  opinions: the world just answers with consequences, with a joke where it fits.
- The game does not go looking for the topic (no provocation for its own sake), but it
  does not run from it either, in the spirit of Rockstar's satire.
- Bigoted characters may exist and be shown plainly; the narration is never on their
  side, and they tend to be the butt of the joke or pay for it.
- Writing and mechanics keep to in-world peoples (above); no slur text is written for
  real-world groups.

## Scoring and caps
- Each sin has a 0 to 100 score for the current life. It rises with harm done, scaled
  by severity, and slowly decays with good behaviour.
- At death: score 25 gives -1 to the matching stat, 60 gives -2. Cap -2 per stat and
  -4 total.
- **Carry-over**: 40% of each sin score rolls into the next life as visible
  **Karmic Debt**, so repeating a sin hits harder, but a clean life drains it. Never
  permanent doom.
- **Penance** lowers scores in life: restitution (paying for a rebuild or medical
  costs), caring for the sick, gifts, volunteering. A good ending can zero a sin.
- **Virtues** (Kindness, Industry, Honesty, Moderation) give small boons at rebirth:
  a stat +1 (cap +2 total) or a better chance of keeping favoured traits.

## Hard rules
- **Real-world ethnicity stays cosmetic.** Karma never gives a real-world ethnicity or
  appearance a stat penalty or a social penalty, and the game has no prejudice
  mechanic aimed at real-world groups (see Scorn below for the in-world version).
- Karma otherwise changes stats, quirks and circumstances that match the sin.
- The ledger is always visible: on the character sheet, and read out at Reception.
  In play only a light hint (e.g. a faint glyph near the gem), so the player can see
  the limits without a constant meter.

## At Reception (ties to the death sequence)
The registrar reads the ledger in a deadpan way: "Wrath, 61. That's a minus two to
Nerve. Please initial here." Higher scores escalate the paperwork gag, not the
cruelty. The Same-sheet-new-rolls screen marks Karma-caused changes in their own colour.

## NPCs
NPCs earn karma from their own actions (quarrels, neglect) at lower scale, so some
newcomers arrive a bit grumpy or unlucky, and the town's mood has texture.

## The possession loophole (resolved by ALIEN-AND-BONDS.md: karma follows the Alien)
Players can hop bodies. If karma stayed on bodies, a player could sin as one person,
switch, and let that person take the penalty.
Recommendation: sins done while you possess someone are written to **that person's
ledger and 50% to the player's own soul ledger**, which follows the player through
reincarnations. Open for Tim's decision.

## Implementation sketch
`NpcData.karma: Karma { wrath, greed, sloth, deceit, excess, debt: [f32; 5], virtues }`
(`#[serde(default)]`); an event hook where harm is emitted (blast victims, `Impact`
injuries, ruined occupied homes, unpaid taking); `reincarnate()` reads it. Viewer-level
soul ledger kept in the `bookmarks` table or a new `souls` table.
Tests: harmless destruction adds nothing; injuring a person does; caps hold; debt
carries at 40%; penance reduces; hopping bodies does not launder karma; appearance
never changes from karma.

## Open questions
- Names and designs of the in-world peoples (Tim to decide).
- Karma on the body, on the player, or the 50/50 split above?
- Visible score throughout play, or hint only?
- Should virtues give boons, or is the system punishment-only?
- Is "ruining an occupied home" Wrath, or just a consequence the world already handles
  by rehoming the residents?
