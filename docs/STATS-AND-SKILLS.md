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
|- Empathy (Psi, Charm, Nerve)       bonding, Heart facts; see ALIEN-AND-BONDS.md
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

## "As Seen on TV" (passive)
A mime learns fast from any screen. Watching a channel at home (a TV in the house)
acts as a passive Copycat model, so no live practitioner is needed.
- Each channel teaches a skill family: Chef Channel (Cooking), Fix-It Hour
  (Mechanics), Magic Hour (Illusion, with a wink at real Spellcraft), Big Bloopers
  (Stunt), Shop-at-Home (Presence, pitch patter), Courtroom Live (Impersonation),
  Fitness at Dawn (Vigor-linked Fitness). Fake brands and satire welcome.
- Rate: faster than watching a person (about 1.5x live), but capped lower:
  TV fidelity tops out around 0.7, so real practice or a live teacher is still
  needed to finish a skill. Non-mimes can watch too, at a much slower rate.
- Costs: time passes (hunger and energy keep running), mood effects by show,
  and a risk of **TV brain**: too long on one channel gives odd habits or a
  mannerism (comic memory line, small Credibility quirks).
- Works with Repertoire limits and Fade: it is a cheap way to fill slots, not a
  free master key.

## Why Mime suits players who will not settle on one persona
Mime is the easy-entry, versatile career: no résumé, no gate, and it feeds into every
other path. Players who do not want to commit to one trade or one self can stay a
mime and be a different "guise" each day. Design hook: **Guises** (saved outfit
plus borrowed-skill loadouts kept in the Traveler's Trunk) let a player swap among
characters quickly. Not to be confused with the sign/animal "persona" system of
the people themselves.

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
