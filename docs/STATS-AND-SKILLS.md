# Stats and skill tree

Status: DESIGN ONLY. All numbers are first guesses to be tuned by play.

## Stats (1-10, most people start 3-6)
| Stat | Means |
|---|---|
| Vigor | Stamina, carrying, recovering from knocks |
| Dexterity | Hands, balance, timing; how cleanly you *execute* |
| Wit | Learning speed for book-skills, problem solving |
| Charm | How much strangers warm to you |
| Psi | Sensitivity to people and to magic: reading a room, feeling a spell, *perceiving* |
| Nerve | Holding a bluff, stage fright, staying calm in chaos |

Starting stats come from the persona (v0.4): sign and element nudge them
(e.g. Water/Pisces +Psi, Fire/Leo +Charm, Metal/Virgo +Wit, Earth/Taurus +Vigor).
Stats grow slowly through use, with a soft cap that rises with age of the life, so a
well-lived long life reaches higher than a sprint.

## Skills (0-100) and growth affinity
Each skill lists weights over stats. Affinity = sum(weight * stat/10), 0..1.
Skill growth per practice = base * (0.6 + affinity * 0.9), so a natural learns
about 2.5x faster than a poor fit at the extremes (range 0.6x to 1.5x).

### Mimicry (the root skill)
Primary stats: **Psi 0.40, Dexterity 0.35**, Charm 0.15, Nerve 0.10.
Reasoning: Psi is *noticing* what makes a person, a trade or a spell look real;
Dexterity is *reproducing* it with the body. Charm sells it, Nerve holds it.
Mimicry is also the engine for **Credibility** (see STARTER-CONTENT.md): the
higher your Mimicry, the more of a profession's *look and manner* you can borrow.
Correction (Tim, 2026-12-14): Mimicry CAN copycat real skills from other
professions, see "Copycat" below. It is not only a look.

### Tree
```
Mimicry
|- Presence  (Charm, Nerve)         crowds, stage, first impressions
|- Pantomime (Dexterity, Psi)       invisible walls, imaginary rope, props
|- Impersonation (Psi, Charm)       copy a profession's manner, a person's voice
|    '- Cold Read (Psi, Wit)        guess what someone wants/needs
|- Clowncraft (Dexterity, Charm)    pratfalls, balloon work, kids' shows
|- Illusion (Dexterity, Wit)        stage magic: misdirection, sleight
|    '- Spellcraft (Psi, Wit)       the real thing. Gated by Psi >= 5
'- Stunt (Vigor, Dexterity, Nerve)  safe falls, staged crashes
```
- Branches unlock by Mimicry level: Presence/Pantomime 0, Clowncraft/Illusion 15,
  Impersonation 25, Stunt 35, Spellcraft 40 (and needs Illusion 20).
- Outside the mimicry tree sit ordinary skills: Cooking, Driving, Fitness, Logic,
  Gardening, Mechanics. Most hobbies and entry-level jobs train these.
- Cross-training: Illusion raises Spellcraft learning speed (and vice versa);
  Stunt softens collapse and crash knocks once injury exists.

### Why Psi and Dexterity as primaries
They pull in two directions on purpose: a dreamy, perceptive person (high Psi, low
Dex) mimics convincingly but clumsily; a nimble, oblivious person (high Dex, low
Psi) is precise but wooden. Both can succeed, with different gap events.

## Credibility vs Skill, with these numbers
Effective Credibility in a profession = Mimicry * 0.5 + outfit/props bonus +
reputation, capped at 100. You may take a job if Credibility >= requirement.
Gap = requirement - real Skill. Gap events become likelier and bigger as gap grows.

## Copycat (Mimicry copies real skills)
Watching someone practice a skill lets a mime borrow it.
- **Observe**: stay near a practitioner (an NPC or the player's own other body)
  who is actively using the skill. Progress rate follows Mimicry affinity
  (Psi 0.40 / Dexterity 0.35), so Psi-heavy minds pick up *what* to do and
  Dexterity-heavy ones pick up *how*.
- **Borrowed skill** = min(model's skill, Mimicry * 0.8) * fidelity, where fidelity
  starts about 0.5 and rises with repeated observation (to 1.0).
- Borrowed skill is used like a real skill for tasks up to that level (a real
  baker's recipe works; a borrowed one works at the borrowed level).
- **Repertoire**: only a few borrowed skills at once, about Psi/2 (rounded down,
  minimum 1). Taking another one bumps the weakest.
- **Fade**: borrowed levels decay over days unless used. Each real use also
  converts a small share into permanent Skill (the "fake it till you make it" path),
  at a better rate than learning from scratch.
- **Needs a model**: a real person has to be doing the thing, so townspeople become
  teachers, and the lessons live in their `memory` ("Watched Ana bake").
- Balance: a mime tops out below the model (capped by Mimicry), copies slowly at
  first, and loses it when not used, so specialists stay better.

## Acts
High Mimicry turns pretending into shared fiction (Play Along, Focus, caps): see docs/MIME-ACTS.md.
Psi is the stat that makes an Act convincing.

## Magic stays odd
Spellcraft levels come with absurd side effects, not tidy power: a fine spell may
also turn your socks into moths; a failed one is a funny, harmless oddity.
Characters may *comment* on this ("It works, nobody knows why, the warranty
doesn't cover it") but nobody doubts it. Mystery is flavor text and sometimes a
mechanic (random small side effects), never an excuse to explain the system.

## First build slice
Stats and Mimicry, Presence and Pantomime only, growth by Street Mime
performances; inspector shows stats and skills. Save fields `#[serde(default)]`.
