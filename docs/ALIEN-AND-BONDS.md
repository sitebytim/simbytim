# The Alien premise, bonds and limited possession

Status: DESIGN ONLY (2026-12-14, Tim's idea). Numbers are guesses. This changes the
core possession mechanic, so it is the biggest design pivot so far.

## Idea (Tim)
You are an **Alien** who has disguised yourself by taking over the life of an NPC,
your **vessel**. You can possess other people only if you have **bonded with them
emotionally**. Total control is limited, so roleplay matters more and micromanaging
matters less: more of the town runs itself, and the simulation is not broken by
puppeteering. The vessel is linked to your reincarnation and to the people you
bonded with. An **empathy system** drives bonding.

## Why this fits the rest of the design
- **Mimicry is the Alien's native talent.** Copycat, Acts and disguise are how an
  Alien lives among humans (see STATS-AND-SKILLS.md, MIME-ACTS.md).
- **The Traveler's Trunk** is the Alien's baggage; arrival "new to the neighborhood"
  is literal.
- **Same sheet, new rolls** (DEATH-AND-REINCARNATION.md): the sheet (habits, passion,
  aptitudes, echoes) belongs to the Alien; the **vessel** supplies appearance, origin,
  name and birth. That explains what carries over and what changes.
- **Karma follows the Alien** through every vessel, which settles the body-hopping
  loophole in KARMA.md (the soul ledger is the Alien's).
- It fits "novel with many perspectives": you see other people's lives through bonds,
  not by switching freely.

## Vessel
- A dormant NPC whose life you wear. Their **habits and routine queue stay**, which is
  your cover. Open: what happened to the original (suggest: asleep and unharmed, kept
  vague and comic; not displaced into harm).
- Vessel death = you reincarnate into a new vessel (Reception assigns one). Bonded
  people feel a faint déjà vu around your next vessel (echo).

## Empathy and bonds
**Empathy** is a new skill under Mimicry (growth: Psi 0.5, Charm 0.3, Nerve 0.2).
It sets how fast bonds grow, how many you can hold, and how much of a person you can
perceive (Heart facts).

**Bond** is a value 0 to 100 per person, per Alien.
Ways to build it:
| Action | Effect |
|---|---|
| Listen | Learn a Heart fact (a want, a fear, a habit) |
| Comfort | Large gain if their mood is low |
| Help | Meet a need (water, a meal, treat an injury) |
| Share | Meal, gift, shared passion |
| Play Along | A Mime Act they join |
| Time together | Slow, steady gain |
Gains are scaled by Empathy and by fit with the person's persona (Heart facts matter:
a comfort-loving sign gains more from Comfort). Bonds decay slowly without contact
(about 1 per game day) and drop sharply on betrayal.
**Bond slots** = 1 + Empathy / 20 (max 6). The vessel is always slot 0.

## Levels of control
| Bond | Mode | What you can do |
|---|---|---|
| 30+ (Friend) | **Nudge** | Suggest an activity or destination from a radial menu; they do it their way, or refuse if it clashes with their habits and mood |
| 55+ (Confidant) | **Guide** | You steer their movement; needs, habits and speech stay theirs |
| 80+ (Kindred) | **Full** | Classic possession for a short, Focus-limited time |
- Control builds **Strain** on the bond. Strain heals with rest. Overuse leaves the
  person with "lost time", raises Suspicion, and lowers the bond; they may refuse you.
- Betrayal (using a bond to harm them or others) is heavy Karma and breaks the bond.
- The gem marker stays on whoever you are controlling.
- Controller friendly: Nudge and Guide fit the radial menu; Full uses the current
  possession input (Y on the focused person).

## Cover and Suspicion (roleplay)
- **Cover** (0 to 100) rises when you live in character: keep the vessel's routine,
  job, friends, habits. Perks: a stable home and job, social buffs, fewer needs
  headaches.
- **Suspicion** rises with out-of-character behaviour and lost-time moments.
  Consequences are comic and escalating: neighbours comment, a job review, a bureau
  of Men in Beige asking about your lawn. Fully **Exposed** means you must flee and
  reincarnate into a new vessel (a soft reset, with Karma untouched).
- This is the point: roleplay is the game, and breaking character costs something.

## Modes
- **Alien** (default): this design.
- **Sandbox**: today's free possession of anyone, for testing, building and play
  without constraints (a "god sim" mode). Death and reincarnation behave the same.

## Multiplayer
Up to 16 viewers, each an Alien. One person can be Full-controlled by only one Alien
at a time. Several Aliens may bond with the same person ("contested hearts"), which
is a story hook. Bonds are per Alien.

## Existing systems affected
- Possession (`possess`, `Viewer.person`) is gated by bond level; free switching and
  the click-to-inspect-then-possess flow become Nudge, Guide or Full prompts.
- SWITCHING.md: the swoop transition now happens when you move to a bonded person.
- Needs, habits and persona (v0.4): the vessel's routine queue is the Cover baseline.

## Implementation sketch
`Soul { id, vessel, empathy, bonds: BTreeMap<person, Bond{value, strain, heart: Vec<Fact>}>, cover, suspicion, karma }`
stored per Alien (the `bookmarks` table grows into `souls`). `Npc.pilot` becomes
`control: Option<(viewer, Mode)>`; the AI runs unless Mode is Full. Server enforces
mode limits.
Tests: cannot possess an unbonded person (Alien mode); Sandbox mode still can;
Nudge respects refusal; Full control times out; strain rises and heals; slots cap;
bond decay; Cover and Suspicion move as expected; karma follows the soul across
vessels; save/load souls.

## Risks
- A big change to the core loop: early play must still be fun with one body. The first
  bonds (household, coworkers) need to come fast, and the vessel's own life has to be
  engaging by itself.
- Nudge and Guide add AI work: NPCs must accept, refuse and explain gracefully.
- Roleplay incentives only work if Cover and Suspicion are readable on screen.

## Open questions for Tim
- Tone of the Alien: cuddly mimic, eerie visitor, or bureaucratic tourist?
- What happened to the original owner of the vessel?
- Sandbox mode name and whether it ships to players or stays for testing.
- Should Full control ever be unlimited at very high bonds?
