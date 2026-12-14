# Design pillars

Written after the design correction: this is a **life simulator and a resort for
escapists**, not a crime simulator. Destruction and chaos stay, as one way to play.

## 1. A second life
You live somewhere, not just play somewhere. Home, work, friends, a passion, a
routine you can keep or break. Success is a good life, not a high score.

## 2. Resort tone
Warm light, soft weather, music, good food, slow evenings. The default state of the
world is pleasant. Hardship (hunger, tiredness, quarrels) exists so comfort means
something, not to punish.

## 3. Sci-fi and magic are plain facts
Nobody in this world argues about whether magic is real. Spellcraft, stargazing and
machine tinkering are hobbies on the same shelf as baking and swimming. Wonders
get no explanation scene and no "is this real?" doubt. Magic is still mysterious and absurd: it works, nobody can say why, and people may
comment on that. Mystery is flavor, not doubt.
(v0.4: spellcraft and
tinkering exist as passions only; no spells or machines yet.)

## 4. Choices over missions
No mandatory quest. The player picks whose life to inhabit (possession), what to
do with a day, who to befriend. Consequences are remembered by people.

## 5. Chaos is bounded and has cost
Destruction is allowed and fun, but buildings ruined means homes lost, shops shut,
neighbours' moods drop. Planned: restoration (rebuild, repair crews) so chaos is a
chapter, not the end of the world.

## 6. Many perspectives
Possession lets you read the world through anyone. Each person has a temperament
(sign, animal, element) and a passion that colour their thoughts.

## Reconciling the attached Word document
Kept: deterministic seed generator, Western sign by day of year, Chinese animal
and element by birth year, per-trait multipliers combined and clamped.
Changed: traits are now sociability, work ethic, need decay, joy (range 0.6 to 1.5),
not aggression or panic.
Dropped for now: vices, criminal careers, witness records, district heat. They
make crime the centre of the world. If wanted later they can return as a small,
optional layer (e.g. a rare "troublemaker" temperament) rather than a core system.
Not adopted: its SQL migration, because our save has no `residents` table;
NPCs are JSON rows, and persona is a `#[serde(default)]` field instead.

## Still missing (proposed next)
Leisure venues (park, pool, observatory, workshop), a time-of-day mood and
aesthetic pass (lighting, music), a wonder layer (first visible magic/sci-fi
objects), restoration, per-world tone presets, and a narrative layer (daily
"story of the day" digest).
