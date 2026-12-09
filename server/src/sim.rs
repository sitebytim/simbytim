//! The authoritative world: NPC needs and schedules, economy, weather, physics.
//! No networking here, so it can be tested on its own.
use crate::city::{cell_pos, pos_cell, City, Kind, Rng, CELL, GRID};
use rapier3d::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};

pub const TICK_HZ: f32 = 30.0;
/// One real second is one game minute at 1x, so a game day is 24 real minutes.
const MINUTES_PER_TICK: f32 = 1.0 / TICK_HZ;
pub const NPC_COUNT: usize = 50;
const CRATES: usize = 24;
const NPC_SPEED: f32 = 3.2;
const PLAYER_SPEED: f32 = 6.0;
pub const FOOD_PRICE: f32 = 12.0;
pub const DELIVERY_PAY: f32 = 30.0;
/// Per shop, refilled at 6:00.
const SHOP_STOCK: u32 = 40;
const REACH: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Activity {
    Wander,
    Work,
    Eat,
    Sleep,
    Shelter,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weather {
    Sun,
    Rain,
    Fog,
}

/// Everything about an NPC that is saved to disk.
#[derive(Clone, Serialize, Deserialize)]
pub struct NpcData {
    pub name: String,
    pub home: usize,
    pub job: usize,
    /// 0 = full, 100 = starving.
    pub hunger: f32,
    /// 100 = rested.
    pub energy: f32,
    pub money: f32,
    pub activity: Activity,
    /// Last 10 things that happened to them.
    pub memory: VecDeque<String>,
    /// Relationship value with other NPCs, by id.
    pub friends: BTreeMap<usize, f32>,
    /// Opinion of players, by player name.
    pub opinions: BTreeMap<String, f32>,
    pub meals: u32,
    pub x: f32,
    pub z: f32,
}

impl NpcData {
    fn remember(&mut self, what: String) {
        if self.memory.len() == 10 {
            self.memory.pop_front();
        }
        self.memory.push_back(what);
    }
}

pub struct Npc {
    pub data: NpcData,
    body: RigidBodyHandle,
    path: VecDeque<(i32, i32)>,
    target: Option<usize>,
    pub inside: Option<usize>,
    stuck: f32,
    last_dist: f32,
    chat_cooldown: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PlayerData {
    pub wallet: f32,
    pub hunger: f32,
    /// Building index of the current delivery, if any.
    pub delivery: Option<usize>,
    pub x: f32,
    pub z: f32,
}

impl Default for PlayerData {
    fn default() -> Self {
        let (x, z) = cell_pos((20, 20));
        PlayerData { wallet: 50.0, hunger: 20.0, delivery: None, x, z }
    }
}

pub struct Player {
    pub name: String,
    pub data: PlayerData,
    body: RigidBodyHandle,
    input: (f32, f32),
}

pub struct Sim {
    pub seed: u64,
    pub city: City,
    pub rng: Rng,
    physics: PhysicsWorld,
    pub npcs: Vec<Npc>,
    pub players: BTreeMap<u32, Player>,
    /// Players who have left; kept so they get their wallet back.
    pub offline: BTreeMap<String, PlayerData>,
    crates: Vec<RigidBodyHandle>,
    /// Stock per building (only shops use it).
    pub stock: Vec<u32>,
    /// Minutes since the start of day 1.
    pub minutes: f64,
    pub weather: Weather,
    pub weather_left: f32,
    tick: u64,
}

fn walker(physics: &mut PhysicsWorld, x: f32, z: f32) -> RigidBodyHandle {
    let body = RigidBodyBuilder::dynamic().translation(Vector::new(x, 0.9, z)).lock_rotations();
    let collider = ColliderBuilder::capsule_y(0.5, 0.4).friction(0.0);
    physics.insert(body, collider).0
}

fn steer(physics: &mut PhysicsWorld, handle: RigidBodyHandle, vx: f32, vz: f32) {
    let body = &mut physics.bodies[handle];
    let vy = body.linvel().y;
    body.set_linvel(Vector::new(vx, vy, vz), true);
}

impl Sim {
    pub fn new(seed: u64) -> Sim {
        let city = City::generate(seed);
        let mut rng = Rng(seed ^ 0xC17);
        let mut physics = PhysicsWorld::default();
        physics.integration_parameters.dt = 1.0 / TICK_HZ;

        let half = GRID as f32 * CELL / 2.0;
        let mut fixed = |x: f32, y: f32, z: f32, hx: f32, hy: f32, hz: f32| {
            physics.insert(
                RigidBodyBuilder::fixed().translation(Vector::new(x, y, z)),
                ColliderBuilder::cuboid(hx, hy, hz),
            );
        };
        fixed(0.0, -0.5, 0.0, half, 0.5, half);
        for s in [-1.0, 1.0] {
            fixed(s * (half + 0.5), 2.0, 0.0, 0.5, 2.0, half);
            fixed(0.0, 2.0, s * (half + 0.5), half, 2.0, 0.5);
        }
        for b in &city.buildings {
            fixed(b.x, b.h / 2.0, b.z, b.w / 2.0, b.h / 2.0, b.d / 2.0);
        }

        let crates = (0..CRATES)
            .map(|_| {
                let (x, z) = cell_pos(city.random_open_cell(&mut rng));
                physics
                    .insert(
                        RigidBodyBuilder::dynamic().translation(Vector::new(x, 0.5, z)).linear_damping(0.5),
                        ColliderBuilder::cuboid(0.5, 0.5, 0.5).density(0.3),
                    )
                    .0
            })
            .collect();

        const FIRST: [&str; 25] = [
            "Aki", "Ben", "Cleo", "Dai", "Emi", "Finn", "Gina", "Haru", "Ivy", "Jun", "Kai", "Lena", "Mio",
            "Nate", "Oona", "Pax", "Quin", "Rei", "Sol", "Tomo", "Uma", "Vic", "Wren", "Yuki", "Zed",
        ];
        const LAST: [&str; 10] =
            ["Abe", "Brooks", "Cruz", "Doi", "Ellis", "Fujii", "Grant", "Hara", "Ito", "Jones"];

        let homes = city.of_kind(Kind::Home);
        let jobs: Vec<usize> =
            (0..city.buildings.len()).filter(|&i| city.buildings[i].kind != Kind::Home).collect();
        let npcs = (0..NPC_COUNT)
            .map(|i| {
                let (x, z) = cell_pos(city.random_open_cell(&mut rng));
                Npc {
                    data: NpcData {
                        name: format!("{} {}", FIRST[i % 25], LAST[rng.range(10)]),
                        home: homes[i % homes.len()],
                        job: jobs[i % jobs.len()],
                        hunger: rng.float() * 60.0,
                        energy: 60.0 + rng.float() * 40.0,
                        money: 40.0 + rng.float() * 60.0,
                        activity: Activity::Wander,
                        memory: VecDeque::new(),
                        friends: BTreeMap::new(),
                        opinions: BTreeMap::new(),
                        meals: 0,
                        x,
                        z,
                    },
                    body: walker(&mut physics, x, z),
                    path: VecDeque::new(),
                    target: None,
                    inside: None,
                    stuck: 0.0,
                    last_dist: f32::MAX,
                    chat_cooldown: 0.0,
                }
            })
            .collect();

        let stock = city.buildings.iter().map(|b| if b.kind == Kind::Shop { SHOP_STOCK } else { 0 }).collect();
        Sim {
            seed,
            city,
            rng,
            physics,
            npcs,
            players: BTreeMap::new(),
            offline: BTreeMap::new(),
            crates,
            stock,
            minutes: 7.0 * 60.0,
            weather: Weather::Sun,
            weather_left: 180.0,
            tick: 0,
        }
    }

    pub fn hour(&self) -> f32 {
        (self.minutes % 1440.0) as f32 / 60.0
    }
    pub fn day(&self) -> u32 {
        (self.minutes / 1440.0) as u32 + 1
    }

    /// Advance one fixed tick (1/30 s).
    pub fn step(&mut self) {
        self.tick += 1;
        let before = self.hour();
        self.minutes += MINUTES_PER_TICK as f64;
        if before < 6.0 && self.hour() >= 6.0 {
            for (i, b) in self.city.buildings.iter().enumerate() {
                if b.kind == Kind::Shop {
                    self.stock[i] = SHOP_STOCK;
                }
            }
        }
        self.weather_left -= MINUTES_PER_TICK;
        if self.weather_left <= 0.0 {
            self.weather = match self.rng.range(10) {
                0..=5 => Weather::Sun,
                6..=7 => Weather::Rain,
                _ => Weather::Fog,
            };
            self.weather_left = 120.0 + self.rng.float() * 240.0;
        }

        for i in 0..self.npcs.len() {
            self.update_needs(i);
            // Re-think about once a second, staggered across NPCs.
            if (self.tick + i as u64) % 30 == 0 {
                self.decide(i);
            }
            self.act(i);
        }
        if self.tick % 30 == 0 {
            self.chat();
        }
        for p in self.players.values_mut() {
            p.data.hunger = (p.data.hunger + 0.05 * MINUTES_PER_TICK).min(100.0);
            // A starving player walks slower.
            let speed = if p.data.hunger > 85.0 { PLAYER_SPEED * 0.6 } else { PLAYER_SPEED };
            steer(&mut self.physics, p.body, p.input.0 * speed, p.input.1 * speed);
        }

        self.physics.step();

        for n in &mut self.npcs {
            if n.inside.is_none() {
                let t = self.physics.bodies[n.body].translation();
                (n.data.x, n.data.z) = (t.x, t.z);
            }
        }
        for p in self.players.values_mut() {
            let t = self.physics.bodies[p.body].translation();
            (p.data.x, p.data.z) = (t.x, t.z);
        }
    }

    fn update_needs(&mut self, i: usize) {
        let n = &mut self.npcs[i];
        let m = MINUTES_PER_TICK;
        let asleep = n.data.activity == Activity::Sleep && n.inside.is_some();
        n.chat_cooldown = (n.chat_cooldown - m).max(0.0);
        n.data.hunger = (n.data.hunger + if asleep { 0.04 } else { 0.11 } * m).min(100.0);
        n.data.energy = (n.data.energy + if asleep { 0.22 } else { -0.07 } * m).clamp(0.0, 100.0);
        if n.data.activity == Activity::Work && n.inside == Some(n.data.job) {
            n.data.money += 0.12 * m;
        }
    }

    fn choose(&self, i: usize) -> Activity {
        let d = &self.npcs[i].data;
        let h = self.hour();
        let night = !(6.0..22.0).contains(&h);
        // Finish a meal or a night's sleep before switching.
        if d.activity == Activity::Sleep && (d.energy < 70.0 || (night && d.energy < 99.0)) {
            return Activity::Sleep;
        }
        if d.hunger > 65.0 || (d.activity == Activity::Eat && d.hunger > 20.0) {
            return Activity::Eat;
        }
        if d.energy < 25.0 || (night && d.energy < 85.0) {
            return Activity::Sleep;
        }
        if (9.0..17.0).contains(&h) {
            return Activity::Work;
        }
        if self.weather == Weather::Rain || night {
            return Activity::Shelter;
        }
        Activity::Wander
    }

    /// Where an NPC should go to eat: the nearest stocked shop it can afford, else home.
    fn food_source(&self, i: usize) -> usize {
        let d = &self.npcs[i].data;
        let dist = |b: usize| {
            let (x, z) = cell_pos(self.city.buildings[b].door);
            (x - d.x).hypot(z - d.z)
        };
        self.city
            .of_kind(Kind::Shop)
            .into_iter()
            .filter(|&b| self.stock[b] > 0 && d.money >= FOOD_PRICE)
            .min_by(|&a, &b| dist(a).total_cmp(&dist(b)))
            .unwrap_or(d.home)
    }

    fn decide(&mut self, i: usize) {
        let next = self.choose(i);
        let (home, job) = (self.npcs[i].data.home, self.npcs[i].data.job);
        let target = match next {
            Activity::Sleep | Activity::Shelter => Some(home),
            Activity::Work => Some(job),
            // Stick with the chosen shop unless it has sold out.
            Activity::Eat => match self.npcs[i].target {
                Some(t) if self.npcs[i].data.activity == Activity::Eat
                    && (t == home || self.stock[t] > 0) => Some(t),
                _ => Some(self.food_source(i)),
            },
            Activity::Wander => None,
        };
        let changed = next != self.npcs[i].data.activity || target != self.npcs[i].target;
        self.npcs[i].data.activity = next;
        self.npcs[i].target = target;

        if let Some(b) = self.npcs[i].inside {
            if target == Some(b) {
                return;
            }
            self.leave_building(i, b);
        }
        if changed || self.npcs[i].path.is_empty() {
            let goal = match target {
                Some(b) => self.city.buildings[b].door,
                None => self.city.random_open_cell(&mut self.rng),
            };
            self.route(i, goal);
        }
    }

    fn route(&mut self, i: usize, goal: (i32, i32)) {
        let n = &mut self.npcs[i];
        let mut start = pos_cell(n.data.x, n.data.z);
        if !self.city.walkable(start) {
            // Shoved against a wall: start from the nearest open neighbour.
            start = (-1..=1)
                .flat_map(|dz| (-1..=1).map(move |dx| (start.0 + dx, start.1 + dz)))
                .find(|&c| self.city.walkable(c))
                .unwrap_or(start);
        }
        n.path = self.city.path(start, goal).unwrap_or_default().into();
        if n.path.is_empty() {
            n.path.push_back(goal);
        }
        n.stuck = 0.0;
        n.last_dist = f32::MAX;
    }

    fn leave_building(&mut self, i: usize, b: usize) {
        let (x, z) = cell_pos(self.city.buildings[b].door);
        let jitter = (self.rng.float() - 0.5, self.rng.float() - 0.5);
        let n = &mut self.npcs[i];
        n.inside = None;
        (n.data.x, n.data.z) = (x + jitter.0, z + jitter.1);
        let body = &mut self.physics.bodies[n.body];
        body.set_enabled(true);
        body.set_translation(Vector::new(n.data.x, 0.9, n.data.z), true);
        n.path.clear();
    }

    fn act(&mut self, i: usize) {
        if let Some(b) = self.npcs[i].inside {
            if self.npcs[i].data.activity == Activity::Eat {
                self.eat(i, b);
            }
            return;
        }
        // At the door of the target building: go in.
        if let Some(b) = self.npcs[i].target {
            let (x, z) = cell_pos(self.city.buildings[b].door);
            let n = &mut self.npcs[i];
            if (x - n.data.x).hypot(z - n.data.z) < 1.8 {
                n.inside = Some(b);
                n.path.clear();
                self.physics.bodies[n.body].set_enabled(false);
                return;
            }
        }
        let n = &mut self.npcs[i];
        let Some(&next) = n.path.front() else {
            steer(&mut self.physics, n.body, 0.0, 0.0);
            return;
        };
        let (x, z) = cell_pos(next);
        let (dx, dz) = (x - n.data.x, z - n.data.z);
        let dist = dx.hypot(dz);
        if dist < 0.9 {
            n.path.pop_front();
            n.last_dist = f32::MAX;
            n.stuck = 0.0;
            return;
        }
        if dist < n.last_dist - 0.05 {
            n.last_dist = dist;
            n.stuck = 0.0;
        } else {
            n.stuck += 1.0 / TICK_HZ;
        }
        let stuck = n.stuck;
        let (mut vx, mut vz) = (dx / dist * NPC_SPEED, dz / dist * NPC_SPEED);
        if stuck > 1.0 {
            // Sidestep around whatever is in the way.
            (vx, vz) = (vx * 0.3 - vz * 0.8, vz * 0.3 + vx * 0.8);
        }
        steer(&mut self.physics, n.body, vx, vz);
        if stuck > 4.0 {
            n.path.clear();
        }
    }

    fn eat(&mut self, i: usize, b: usize) {
        let shop = self.city.buildings[b].kind == Kind::Shop;
        let place = self.city.buildings[b].name.clone();
        let n = &mut self.npcs[i];
        // Already fed: wait for the next think instead of buying again every tick.
        if n.data.hunger <= 20.0 {
            return;
        }
        if shop {
            if self.stock[b] > 0 && n.data.money >= FOOD_PRICE {
                self.stock[b] -= 1;
                n.data.money -= FOOD_PRICE;
                n.data.hunger = 0.0;
                n.data.meals += 1;
                n.data.remember(format!("Ate at the {place}"));
            } else {
                n.target = None; // pick somewhere else on the next think
            }
        } else {
            // Eating from the cupboard at home is free but slow.
            n.data.hunger = (n.data.hunger - 1.5 * MINUTES_PER_TICK).max(0.0);
        }
    }

    /// NPCs that are close together outdoors chat and warm to each other.
    fn chat(&mut self) {
        for a in 0..self.npcs.len() {
            for b in a + 1..self.npcs.len() {
                let (x, y) = (&self.npcs[a], &self.npcs[b]);
                if x.inside.is_some() || y.inside.is_some() || x.chat_cooldown > 0.0 || y.chat_cooldown > 0.0 {
                    continue;
                }
                if (x.data.x - y.data.x).hypot(x.data.z - y.data.z) > 1.8 {
                    continue;
                }
                let delta = if self.rng.float() < 0.8 { 4.0 } else { -6.0 };
                let verb = if delta > 0.0 { "Had a nice chat with" } else { "Argued with" };
                let names = (self.npcs[a].data.name.clone(), self.npcs[b].data.name.clone());
                for (me, other, name) in [(a, b, names.1), (b, a, names.0)] {
                    let n = &mut self.npcs[me];
                    let v = n.data.friends.entry(other).or_insert(0.0);
                    *v = (*v + delta).clamp(-100.0, 100.0);
                    n.data.remember(format!("{verb} {name}"));
                    n.chat_cooldown = 60.0;
                }
            }
        }
    }

    // ---- players ----

    pub fn join(&mut self, id: u32, wanted: &str) -> String {
        let mut base: String = wanted.chars().filter(|c| c.is_alphanumeric()).take(16).collect();
        if base.is_empty() {
            base = "Player".into();
        }
        let mut name = base.clone();
        let mut k = 2;
        while self.players.values().any(|p| p.name == name) {
            name = format!("{base}{k}");
            k += 1;
        }
        let data = self.offline.remove(&name).unwrap_or_default();
        let body = walker(&mut self.physics, data.x, data.z);
        self.players.insert(id, Player { name: name.clone(), data, body, input: (0.0, 0.0) });
        name
    }

    pub fn leave(&mut self, id: u32) {
        if let Some(p) = self.players.remove(&id) {
            self.physics.remove_body_with_colliders(p.body, true);
            self.offline.insert(p.name, p.data);
        }
    }

    /// Movement intent from a client. The server clamps it, so clients cannot speed up.
    pub fn input(&mut self, id: u32, x: f32, z: f32) {
        if let Some(p) = self.players.get_mut(&id) {
            if x.is_finite() && z.is_finite() {
                let len = x.hypot(z).max(1.0);
                p.input = (x / len, z / len);
            }
        }
    }

    /// The "E" key. Returns the message to show that player.
    pub fn interact(&mut self, id: u32) -> String {
        let Some(p) = self.players.get(&id) else { return String::new() };
        let (px, pz, name) = (p.data.x, p.data.z, p.name.clone());
        let near = |x: f32, z: f32| (x - px).hypot(z - pz);
        let door = (0..self.city.buildings.len()).find(|&b| {
            let (x, z) = cell_pos(self.city.buildings[b].door);
            near(x, z) < REACH
        });

        if let Some(b) = door {
            let place = self.city.buildings[b].name.clone();
            let kind = self.city.buildings[b].kind;
            let homes = self.city.of_kind(Kind::Home);
            let pick = homes[self.rng.range(homes.len())];
            let p = self.players.get_mut(&id).unwrap();
            if p.data.delivery == Some(b) {
                p.data.delivery = None;
                p.data.wallet += DELIVERY_PAY;
                return format!("Parcel delivered to {place}. You earned ${DELIVERY_PAY}.");
            }
            match kind {
                Kind::Shop => {
                    if self.stock[b] == 0 {
                        return format!("{place} is sold out until 6:00.");
                    }
                    if p.data.wallet < FOOD_PRICE {
                        return format!("A meal costs ${FOOD_PRICE}. You cannot afford it.");
                    }
                    self.stock[b] -= 1;
                    p.data.wallet -= FOOD_PRICE;
                    p.data.hunger = 0.0;
                    return format!("You bought a meal at the {place}.");
                }
                Kind::Depot => {
                    if p.data.delivery.is_some() {
                        return "Deliver the parcel you already have first.".into();
                    }
                    p.data.delivery = Some(pick);
                    return format!("Parcel picked up. Take it to {}.", self.city.buildings[pick].name);
                }
                _ => {}
            }
        }

        let nearest = (0..self.npcs.len())
            .filter(|&i| self.npcs[i].inside.is_none())
            .map(|i| (i, near(self.npcs[i].data.x, self.npcs[i].data.z)))
            .filter(|&(_, d)| d < REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = nearest {
            let d = &mut self.npcs[i].data;
            let opinion = d.opinions.entry(name.clone()).or_insert(0.0);
            *opinion = (*opinion + 3.0).min(100.0);
            let line = if d.hunger > 60.0 {
                "I'm starving."
            } else if d.energy < 35.0 {
                "I can barely keep my eyes open."
            } else if self.weather == Weather::Rain {
                "Hate this rain."
            } else if *opinion > 15.0 {
                "Good to see you again!"
            } else {
                "Oh, hello."
            };
            let reply = format!("{}: \"{line}\"", d.name);
            d.remember(format!("Talked with {name}"));
            return reply;
        }
        "Nothing to use here.".into()
    }

    // ---- views sent to clients ----

    pub fn city_view(&self) -> Value {
        json!({ "size": GRID as f32 * CELL, "buildings": self.city.buildings.iter().map(|b| {
            let (dx, dz) = cell_pos(b.door);
            json!({"kind": b.kind, "name": b.name, "x": b.x, "z": b.z, "w": b.w, "d": b.d, "h": b.h,
                   "color": b.color, "doorX": dx, "doorZ": dz})
        }).collect::<Vec<_>>() })
    }

    pub fn snapshot(&self, speed: u32) -> Value {
        let r = |v: f32| (v * 100.0).round() / 100.0;
        json!({
            "type": "snapshot",
            "day": self.day(), "hour": self.hour(), "weather": self.weather, "speed": speed,
            "npcs": self.npcs.iter().map(|n| json!([r(n.data.x), r(n.data.z), n.data.activity, n.inside.is_some()])).collect::<Vec<_>>(),
            "players": self.players.iter().map(|(id, p)| json!({"id": id, "name": p.name, "x": r(p.data.x), "z": r(p.data.z)})).collect::<Vec<_>>(),
            "crates": self.crates.iter().map(|&h| {
                let b = &self.physics.bodies[h];
                let (t, q) = (b.translation(), b.rotation());
                [r(t.x), r(t.y), r(t.z), r(q.x), r(q.y), r(q.z), r(q.w)]
            }).collect::<Vec<_>>(),
            "stock": self.city.of_kind(Kind::Shop).iter().map(|&b| json!([self.city.buildings[b].name, self.stock[b]])).collect::<Vec<_>>(),
        })
    }

    pub fn you(&self, id: u32) -> Option<Value> {
        let p = self.players.get(&id)?;
        Some(json!({"type": "you", "wallet": p.data.wallet, "hunger": p.data.hunger, "delivery": p.data.delivery}))
    }

    pub fn inspect(&self, i: usize) -> Option<Value> {
        let d = &self.npcs.get(i)?.data;
        let mut friends: Vec<_> = d.friends.iter().collect();
        friends.sort_by(|a, b| b.1.total_cmp(a.1));
        Some(json!({
            "type": "npc", "id": i, "name": d.name, "activity": d.activity,
            "hunger": d.hunger, "energy": d.energy, "money": d.money,
            "home": self.city.buildings[d.home].name, "job": self.city.buildings[d.job].name,
            "memory": d.memory,
            "friends": friends.iter().take(3).map(|&(&j, &v)| json!([self.npcs[j].data.name, v])).collect::<Vec<_>>(),
        }))
    }

    // ---- save / load support ----

    pub fn crate_positions(&self) -> Vec<[f32; 3]> {
        self.crates.iter().map(|&h| {
            let t = self.physics.bodies[h].translation();
            [t.x, t.y, t.z]
        }).collect()
    }

    pub fn restore_crate(&mut self, i: usize, p: [f32; 3]) {
        if let Some(&h) = self.crates.get(i) {
            self.physics.bodies[h].set_translation(Vector::new(p[0], p[1], p[2]), true);
        }
    }

    pub fn restore_npc(&mut self, i: usize, data: NpcData) {
        let Some(n) = self.npcs.get_mut(i) else { return };
        self.physics.bodies[n.body].set_translation(Vector::new(data.x, 0.9, data.z), true);
        n.data = data;
    }
}
