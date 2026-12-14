//! The authoritative world: NPC needs and schedules, economy, weather, physics.
//! No networking here, so it can be tested on its own.
use crate::persona::{Persona, Traits};
use crate::cars::{parking_spots, Car, Controls, Door, Gear, Impact, CAR_COUNT, DOOR_TIME};
use crate::destruct::{self, Broken, Structure};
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
/// Demolition charge: price, fuse, and how far it reaches.
pub const CHARGE_PRICE: f32 = 40.0;
const FUSE: f32 = 3.0;
const BLAST_RADIUS: f32 = 6.5;
const BLAST_ENERGY: f32 = 900.0;
/// How far a blast throws people and crates.
const BLAST_PUSH: f32 = 11.0;
/// Most rubble chunks kept in the world; the oldest are removed first.
pub const DEBRIS_CAP: usize = 600;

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
    pub meals: u32,
    pub x: f32,
    pub z: f32,
    /// Building index of the parcel they are carrying, if any.
    #[serde(default)]
    pub delivery: Option<usize>,
    /// Sign, animal, element, passion. Old saves get one generated on load.
    #[serde(default)]
    pub persona: Option<Persona>,
    /// 0 = miserable, 100 = glowing. Starts content.
    #[serde(default = "default_mood")]
    pub mood: f32,
}

fn default_mood() -> f32 { 60.0 }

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
    /// Viewer currently possessing this person. `None` means they run their own life.
    pub pilot: Option<u32>,
    /// Car they are sitting in.
    pub car: Option<usize>,
    /// Seconds left knocked down; they cannot move meanwhile.
    stun: f32,
}

/// A connected person watching the world through one of its residents.
pub struct Viewer {
    pub name: String,
    pub person: usize,
    walk: (f32, f32),
    /// Last direction walked, for placing charges.
    face: (f32, f32),
}

/// A loose chunk of rubble.
pub struct Debris {
    pub id: u32,
    pub body: RigidBodyHandle,
    pub color: u32,
}

struct Charge {
    x: f32,
    z: f32,
    left: f32,
}

pub struct Sim {
    pub seed: u64,
    pub city: City,
    pub rng: Rng,
    physics: PhysicsWorld,
    pub npcs: Vec<Npc>,
    pub cars: Vec<Car>,
    pub viewers: BTreeMap<u32, Viewer>,
    /// Who each name was last possessing.
    pub bookmarks: BTreeMap<String, usize>,
    pub structures: Vec<Structure>,
    pub ruined: Vec<bool>,
    pub debris: VecDeque<Debris>,
    next_debris: u32,
    /// Cells scheduled to fall: (building, cell, ticks to go).
    falling: Vec<(usize, usize, u16)>,
    charges: Vec<Charge>,
    /// Cells removed since the last snapshot.
    cell_events: Vec<(usize, usize)>,
    /// Recent blasts: (id, position, tick).
    blasts: Vec<(u32, [f32; 3], u64)>,
    blast_count: u32,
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
    let collider = ColliderBuilder::capsule_y(0.5, 0.4).friction(0.0).collision_groups(destruct::walker_groups());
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
                ColliderBuilder::cuboid(hx, hy, hz).collision_groups(destruct::static_groups()),
            );
        };
        fixed(0.0, -0.5, 0.0, half, 0.5, half);
        for s in [-1.0, 1.0] {
            fixed(s * (half + 0.5), 2.0, 0.0, 0.5, 2.0, half);
            fixed(0.0, 2.0, s * (half + 0.5), half, 2.0, 0.5);
        }
        let structures: Vec<Structure> = city.buildings.iter().map(|b| Structure::build(b, &mut physics)).collect();

        let crates = (0..CRATES)
            .map(|_| {
                let (x, z) = loop {
                    let (x, z) = cell_pos(city.random_open_cell(&mut rng));
                    if parking_spots().iter().all(|s| (s.0 - x).hypot(s.1 - z) > 4.0) {
                        break (x, z);
                    }
                };
                physics
                    .insert(
                        RigidBodyBuilder::dynamic().translation(Vector::new(x, 0.5, z)).linear_damping(0.5),
                        ColliderBuilder::cuboid(0.5, 0.5, 0.5).density(0.3).collision_groups(destruct::crate_groups()),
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
                        meals: 0,
                        x,
                        z,
                        delivery: None,
                        persona: Some(Persona::generate(seed, i)),
                        mood: 60.0,
                    },
                    body: walker(&mut physics, x, z),
                    path: VecDeque::new(),
                    target: None,
                    inside: None,
                    stuck: 0.0,
                    last_dist: f32::MAX,
                    chat_cooldown: 0.0,
                    stun: 0.0,
                    pilot: None,
                    car: None,
                }
            })
            .collect();

        // One car per household, parked at the free spot nearest their door.
        let mut spots = parking_spots();
        let cars = homes
            .iter()
            .take(CAR_COUNT)
            .map(|&home| {
                let (hx, hz) = cell_pos(city.buildings[home].door);
                let near = |s: &(f32, f32, f32)| (s.0 - hx).hypot(s.1 - hz);
                let best = (0..spots.len()).min_by(|&a, &b| near(&spots[a]).total_cmp(&near(&spots[b]))).unwrap();
                let (x, z, heading) = spots.remove(best);
                Car::new(&mut physics, home, x, z, heading)
            })
            .collect();

        let stock = city.buildings.iter().map(|b| if b.kind == Kind::Shop { SHOP_STOCK } else { 0 }).collect();
        Sim {
            seed,
            city,
            rng,
            physics,
            npcs,
            cars,
            viewers: BTreeMap::new(),
            bookmarks: BTreeMap::new(),
            ruined: vec![false; structures.len()],
            structures,
            debris: VecDeque::new(),
            next_debris: 0,
            falling: Vec::new(),
            charges: Vec::new(),
            cell_events: Vec::new(),
            blasts: Vec::new(),
            blast_count: 0,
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
                if b.kind == Kind::Shop && !self.ruined[i] {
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
            if self.npcs[i].pilot.is_some() {
                continue; // a viewer makes their choices
            }
            // Re-think about once a second, staggered across people.
            if (self.tick + i as u64) % 30 == 0 {
                self.decide(i);
            }
            self.act(i);
        }
        if self.tick % 30 == 0 {
            self.chat();
        }
        self.step_viewers();
        self.step_cars();
        self.step_destruction();

        self.physics.step();

        for n in &mut self.npcs {
            if let Some(c) = n.car {
                let (x, z, _) = self.cars[c].pose(&self.physics);
                (n.data.x, n.data.z) = (x, z);
            } else if n.inside.is_none() {
                let t = self.physics.bodies[n.body].translation();
                (n.data.x, n.data.z) = (t.x, t.z);
            }
        }
    }

    fn step_viewers(&mut self) {
        for v in self.viewers.values() {
            let n = &mut self.npcs[v.person];
            n.data.activity = match n.inside {
                Some(b) if b == n.data.home => Activity::Sleep,
                Some(b) if b == n.data.job => Activity::Work,
                _ => Activity::Wander,
            };
            if n.inside.is_some() || n.car.is_some() || n.stun > 0.0 {
                continue;
            }
            let busy = self.cars.iter().any(|c| matches!(c.door, Door::GettingIn(i, _) if i == v.person));
            // Someone starving walks slower.
            let speed = if busy { 0.0 } else if n.data.hunger > 85.0 { PLAYER_SPEED * 0.6 } else { PLAYER_SPEED };
            steer(&mut self.physics, n.body, v.walk.0 * speed, v.walk.1 * speed);
        }
    }

    fn step_cars(&mut self) {
        let dt = 1.0 / TICK_HZ;
        for c in 0..self.cars.len() {
            match self.cars[c].door {
                Door::Closed => {}
                Door::GettingIn(i, t) if t > dt => self.cars[c].door = Door::GettingIn(i, t - dt),
                Door::GettingOut(i, t) if t > dt => self.cars[c].door = Door::GettingOut(i, t - dt),
                Door::GettingIn(i, _) => {
                    self.cars[c].door = Door::Closed;
                    self.cars[c].driver = Some(i);
                    self.npcs[i].car = Some(c);
                    self.physics.bodies[self.npcs[i].body].set_enabled(false);
                }
                Door::GettingOut(i, _) => {
                    self.cars[c].door = Door::Closed;
                    self.step_out(i, c);
                }
            }
            if let Some(impact) = self.cars[c].drive(&mut self.physics, dt) {
                self.ram(c, impact);
            }
        }
    }

    /// Stand a person beside the car, preferring the driver's side.
    fn step_out(&mut self, i: usize, c: usize) {
        let half = GRID as f32 * CELL / 2.0 - 0.5;
        let clear = |(x, z): (f32, f32)| x.abs() < half && z.abs() < half && self.city.walkable(pos_cell(x, z));
        let driver_side = self.cars[c].door_position(&self.physics, 1.0);
        let other = self.cars[c].door_position(&self.physics, -1.0);
        let (x, z) = if clear(driver_side) || !clear(other) { driver_side } else { other };
        self.cars[c].driver = None;
        self.cars[c].engine = false;
        self.cars[c].gear = Gear::P;
        self.cars[c].controls = Controls::default();
        self.npcs[i].car = None;
        self.put_outdoors(i, x.clamp(-half, half), z.clamp(-half, half));
    }

    fn put_outdoors(&mut self, i: usize, x: f32, z: f32) {
        let n = &mut self.npcs[i];
        n.inside = None;
        (n.data.x, n.data.z) = (x, z);
        let body = &mut self.physics.bodies[n.body];
        body.set_enabled(true);
        body.set_translation(Vector::new(x, 0.9, z), true);
        body.set_linvel(Vector::ZERO, true);
        n.path.clear();
    }

    pub fn anyone_driving(&self) -> bool {
        self.cars.iter().any(|c| c.driver.is_some())
    }

    fn update_needs(&mut self, i: usize) {
        let n = &mut self.npcs[i];
        let m = MINUTES_PER_TICK;
        let asleep = n.data.activity == Activity::Sleep && n.inside.is_some();
        n.chat_cooldown = (n.chat_cooldown - m).max(0.0);
        n.stun = (n.stun - m).max(0.0);
        let tr = n.data.persona.map(|p| p.traits).unwrap_or(Traits { sociability: 1.0, work_ethic: 1.0, need_decay: 1.0, joy: 1.0 });
        n.data.hunger = (n.data.hunger + if asleep { 0.04 } else { 0.11 } * m * tr.need_decay).min(100.0);
        n.data.energy = (n.data.energy + if asleep { 0.22 } else { -0.07 * tr.need_decay } * m).clamp(0.0, 100.0);
        if n.data.activity == Activity::Work && n.inside == Some(n.data.job) {
            n.data.money += 0.12 * m * tr.work_ethic;
        }
        // Mood: free time spent on a passion lifts it; unmet needs drag it down.
        let free = n.data.activity == Activity::Wander && n.inside.is_none();
        let mut dm = 0.0;
        if free { dm += 0.25 * tr.joy; }
        if n.data.hunger > 65.0 { dm -= 0.15; }
        if n.data.energy < 25.0 { dm -= 0.15; }
        // Drift back toward contentment so nobody stays euphoric or despairing forever.
        dm += (60.0 - n.data.mood) * 0.002;
        n.data.mood = (n.data.mood + dm * m).clamp(0.0, 100.0);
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
        self.put_outdoors(i, x + jitter.0, z + jitter.1);
    }

    fn act(&mut self, i: usize) {
        if self.npcs[i].stun > 0.0 {
            return;
        }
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
                n.data.mood = (n.data.mood + 2.0).min(100.0);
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
                if x.inside.is_some() || y.inside.is_some() || x.car.is_some() || y.car.is_some() || x.chat_cooldown > 0.0 || y.chat_cooldown > 0.0 {
                    continue;
                }
                if (x.data.x - y.data.x).hypot(x.data.z - y.data.z) > 1.8 {
                    continue;
                }
                let soc = |n: &Npc| n.data.persona.map(|p| p.traits.sociability).unwrap_or(1.0);
                let kind = (0.8 + 0.1 * ((soc(&self.npcs[a]) + soc(&self.npcs[b])) / 2.0 - 1.0)).clamp(0.6, 0.95);
                let delta = if self.rng.float() < kind { 4.0 } else { -6.0 };
                let verb = if delta > 0.0 { "Had a nice chat with" } else { "Argued with" };
                let names = (self.npcs[a].data.name.clone(), self.npcs[b].data.name.clone());
                for (me, other, name) in [(a, b, names.1), (b, a, names.0)] {
                    let n = &mut self.npcs[me];
                    let v = n.data.friends.entry(other).or_insert(0.0);
                    *v = (*v + delta).clamp(-100.0, 100.0);
                    n.data.remember(format!("{verb} {name}"));
                    n.data.mood = (n.data.mood + if delta > 0.0 { 3.0 } else { -4.0 }).clamp(0.0, 100.0);
                    n.chat_cooldown = 60.0;
                }
            }
        }
    }

    // ---- destruction ----

    /// Move scheduled collapses and fuses forward one tick.
    fn step_destruction(&mut self) {
        let dt = 1.0 / TICK_HZ;
        let mut ready: Vec<(usize, usize)> = Vec::new();
        self.falling.retain_mut(|(b, i, t)| {
            if *t > 0 {
                *t -= 1;
                true
            } else {
                ready.push((*b, *i));
                false
            }
        });
        if !ready.is_empty() {
            let mut touched = Vec::new();
            for (b, i) in ready {
                if let Some(broken) = self.structures[b].drop_cell(b, i, &mut self.physics) {
                    self.emit(broken, None);
                    if !touched.contains(&b) {
                        touched.push(b);
                    }
                }
            }
            for b in touched {
                self.after_damage(b);
            }
        }
        let mut blow = Vec::new();
        self.charges.retain_mut(|c| {
            c.left -= dt;
            if c.left <= 0.0 {
                blow.push((c.x, c.z));
            }
            c.left > 0.0
        });
        for (x, z) in blow {
            self.detonate(x, 0.8, z);
        }
        let now = self.tick;
        self.blasts.retain(|b| now - b.2 < 90);
    }

    /// Rubble for a removed cell. `from` (x, y, z, reach) makes it fly outward.
    fn emit(&mut self, broken: Broken, from: Option<(f32, f32, f32, f32)>) {
        self.cell_events.push((broken.building, broken.index));
        let color = self.structures[broken.building].color;
        let (x, y, z) = broken.pos;
        if self.debris.len() >= DEBRIS_CAP {
            if let Some(old) = self.debris.pop_front() {
                self.physics.remove_body_with_colliders(old.body, true);
            }
        }
        let body = RigidBodyBuilder::dynamic()
            .translation(Vector::new(x, y, z))
            .linear_damping(0.2)
            .angular_damping(0.6);
        let collider = ColliderBuilder::cuboid(0.35, 0.35, 0.35)
            .density(1.0)
            .friction(0.8)
            .restitution(0.1)
            .collision_groups(destruct::debris_groups());
        let handle = self.physics.insert(body, collider).0;
        if let Some((fx, fy, fz, reach)) = from {
            let (dx, dy, dz) = (x - fx, y - fy, z - fz);
            let d = (dx * dx + dy * dy + dz * dz).sqrt().max(0.2);
            let speed = 3.0 + 9.0 * (1.0 - d / reach).clamp(0.0, 1.0);
            let spin = (self.rng.float() - 0.5) * 8.0;
            let b = &mut self.physics.bodies[handle];
            b.set_linvel(Vector::new(dx / d * speed, dy / d * speed + 3.0, dz / d * speed), true);
            b.set_angvel(Vector::new(spin, spin * 0.5, -spin), true);
        }
        self.next_debris += 1;
        self.debris.push_back(Debris { id: self.next_debris, body: handle, color });
    }

    /// After cells were removed: find what lost its support, schedule it, check for ruin.
    fn after_damage(&mut self, b: usize) {
        for i in self.structures[b].settle() {
            // Tumbling down over about a second, not all in one frame.
            let delay = 3 + self.rng.range(25) as u16;
            self.falling.push((b, i, delay));
        }
        if !self.ruined[b] && self.structures[b].ruined() {
            self.ruined[b] = true;
            self.on_ruin(b);
        }
    }

    fn on_ruin(&mut self, b: usize) {
        let name = self.city.buildings[b].name.clone();
        self.stock[b] = 0;
        let homes: Vec<usize> = self.city.of_kind(Kind::Home).into_iter().filter(|&h| !self.ruined[h]).collect();
        let jobs: Vec<usize> = (0..self.city.buildings.len())
            .filter(|&j| self.city.buildings[j].kind != Kind::Home && !self.ruined[j])
            .collect();
        for i in 0..self.npcs.len() {
            if self.npcs[i].inside == Some(b) {
                self.leave_building(i, b);
                self.npcs[i].stun = 2.0;
                self.npcs[i].data.remember(format!("Escaped as {name} collapsed"));
            }
            if self.npcs[i].data.home == b && !homes.is_empty() {
                let new = homes[self.rng.range(homes.len())];
                self.npcs[i].data.home = new;
                self.npcs[i].data.remember(format!("Lost their home when {name} fell"));
            }
            if self.npcs[i].data.job == b && !jobs.is_empty() {
                let new = jobs[self.rng.range(jobs.len())];
                self.npcs[i].data.job = new;
                self.npcs[i].data.remember(format!("Lost their job when {name} fell"));
            }
            if self.npcs[i].data.delivery == Some(b) {
                self.npcs[i].data.delivery = None;
            }
            if self.npcs[i].target == Some(b) {
                self.npcs[i].target = None;
                self.npcs[i].path.clear();
            }
        }
    }

    /// A car stopped hard: break whatever it hit.
    fn ram(&mut self, c: usize, impact: Impact) {
        let at = (impact.x, 0.9, impact.z);
        let radius = 1.6 + 0.1 * impact.lost;
        let energy = impact.lost * impact.lost * 6.0;
        let mut any = false;
        for b in 0..self.structures.len() {
            let broken = self.structures[b].damage_sphere(b, at, radius, energy, &mut self.physics);
            if broken.is_empty() {
                continue;
            }
            any = true;
            for piece in broken {
                self.emit(piece, Some((at.0, at.1, at.2, radius + 2.0)));
            }
            self.after_damage(b);
        }
        if any {
            // It keeps some of its momentum when it goes through.
            self.cars[c].set_speed(&mut self.physics, impact.before * 0.55);
        }
    }

    /// Spherical blast at a point.
    pub fn detonate(&mut self, x: f32, y: f32, z: f32) {
        self.blast_count += 1;
        self.blasts.push((self.blast_count, [x, y, z], self.tick));
        for b in 0..self.structures.len() {
            let broken = self.structures[b].damage_sphere(b, (x, y, z), BLAST_RADIUS, BLAST_ENERGY, &mut self.physics);
            if broken.is_empty() {
                continue;
            }
            for piece in broken {
                self.emit(piece, Some((x, y, z, BLAST_RADIUS)));
            }
            self.after_damage(b);
        }
        // Knock people and crates over.
        for i in 0..self.npcs.len() {
            let n = &mut self.npcs[i];
            if n.inside.is_some() || n.car.is_some() {
                continue;
            }
            let (dx, dz) = (n.data.x - x, n.data.z - z);
            let d = dx.hypot(dz).max(0.3);
            if d < BLAST_PUSH {
                let push = 10.0 * (1.0 - d / BLAST_PUSH);
                n.stun = 1.5;
                n.data.remember("Was knocked down by an explosion".into());
                n.path.clear();
                self.physics.bodies[n.body].set_linvel(Vector::new(dx / d * push, 3.0, dz / d * push), true);
            }
        }
        for &h in &self.crates {
            let b = &mut self.physics.bodies[h];
            let t = b.translation();
            let (dx, dy, dz) = (t.x - x, t.y - y, t.z - z);
            let d = (dx * dx + dy * dy + dz * dz).sqrt().max(0.3);
            if d < BLAST_PUSH {
                let push = 14.0 * (1.0 - d / BLAST_PUSH);
                b.set_linvel(Vector::new(dx / d * push, dy / d * push + 4.0, dz / d * push), true);
            }
        }
    }

    /// Plant a charge a few metres in front of whoever the viewer is possessing.
    pub fn place_charge(&mut self, id: u32) -> String {
        let Some(v) = self.viewers.get(&id) else { return String::new() };
        let (i, face) = (v.person, v.face);
        let n = &self.npcs[i];
        if n.car.is_some() || n.inside.is_some() {
            return "Get out and stand outside to plant a charge.".into();
        }
        if n.data.money < CHARGE_PRICE {
            return format!("A demolition charge costs ${CHARGE_PRICE}.");
        }
        if self.charges.len() >= 4 {
            return "Too many charges already planted.".into();
        }
        let (x, z) = (n.data.x + face.0 * 2.5, n.data.z + face.1 * 2.5);
        let half = GRID as f32 * CELL / 2.0 - 1.0;
        let d = &mut self.npcs[i].data;
        d.money -= CHARGE_PRICE;
        d.remember("Planted a demolition charge".into());
        self.charges.push(Charge { x: x.clamp(-half, half), z: z.clamp(-half, half), left: FUSE });
        format!("Charge planted. {FUSE:.0} seconds. Run!")
    }

    /// Test and tool helper: knock out cells of one building and let the rest react.
    pub fn demolish_where(&mut self, b: usize, pred: &dyn Fn(usize, usize, usize) -> bool) -> usize {
        let broken = self.structures[b].knock_out(b, pred, &mut self.physics);
        let n = broken.len();
        for piece in broken {
            self.emit(piece, None);
        }
        self.after_damage(b);
        n
    }

    pub fn awake_debris(&self) -> usize {
        self.debris.iter().filter(|d| !self.physics.bodies[d.body].is_sleeping()).count()
    }

    pub fn launch_car(&mut self, c: usize, x: f32, z: f32, heading: f32, speed: f32) {
        self.cars[c].place(&mut self.physics, x, z, heading);
        self.cars[c].set_speed(&mut self.physics, speed);
    }

    fn debris_row(&self, d: &Debris) -> Value {
        let r = |v: f32| (v * 100.0).round() / 100.0;
        let b = &self.physics.bodies[d.body];
        let (t, q) = (b.translation(), b.rotation());
        json!([d.id, r(t.x), r(t.y), r(t.z), r(q.x), r(q.y), r(q.z), r(q.w), d.color])
    }

    /// Everything about the damaged world, sent now and then so clients can catch up.
    pub fn sync_view(&self) -> Value {
        json!({
            "type": "sync",
            "cells": self.structures.iter().map(|s| s.code()).collect::<Vec<_>>(),
            "ruined": self.ruined,
            "debris": self.debris.iter().map(|d| self.debris_row(d)).collect::<Vec<_>>(),
        })
    }

    // ---- possession ----

    pub fn join(&mut self, id: u32, wanted: &str) -> String {
        let mut base: String = wanted.chars().filter(|c| c.is_alphanumeric()).take(16).collect();
        if base.is_empty() {
            base = "Player".into();
        }
        let mut name = base.clone();
        let mut k = 2;
        while self.viewers.values().any(|v| v.name == name) {
            name = format!("{base}{k}");
            k += 1;
        }
        // Back to the same person if free, otherwise anyone who is.
        let person = self
            .bookmarks
            .get(&name)
            .copied()
            .into_iter()
            .chain(0..self.npcs.len())
            .find(|&i| self.npcs.get(i).is_some_and(|n| n.pilot.is_none()))
            .expect("more viewers than residents");
        self.viewers.insert(id, Viewer { name: name.clone(), person, walk: (0.0, 0.0), face: (0.0, 1.0) });
        self.take_over(id, person);
        name
    }

    pub fn leave(&mut self, id: u32) {
        if let Some(v) = self.viewers.remove(&id) {
            self.release(v.person);
            self.bookmarks.insert(v.name, v.person);
        }
    }

    /// Switch to seeing and acting through someone else.
    pub fn possess(&mut self, id: u32, person: usize) -> String {
        let Some(old) = self.viewers.get(&id).map(|v| v.person) else { return String::new() };
        match self.npcs.get(person) {
            None => return "There is no such person.".into(),
            Some(n) if n.pilot.is_some() => return format!("{} is already possessed.", n.data.name),
            Some(_) => {}
        }
        self.release(old);
        let v = self.viewers.get_mut(&id).unwrap();
        (v.person, v.walk) = (person, (0.0, 0.0));
        self.take_over(id, person);
        format!("You are now {}.", self.npcs[person].data.name)
    }

    fn take_over(&mut self, id: u32, i: usize) {
        self.npcs[i].pilot = Some(id);
        self.npcs[i].path.clear();
        self.npcs[i].target = None;
        steer(&mut self.physics, self.npcs[i].body, 0.0, 0.0);
    }

    /// Hand a person back to their own judgement.
    fn release(&mut self, i: usize) {
        self.npcs[i].pilot = None;
        for c in 0..self.cars.len() {
            if matches!(self.cars[c].door, Door::GettingIn(p, _) | Door::GettingOut(p, _) if p == i) {
                self.cars[c].door = Door::Closed;
            }
        }
        if let Some(c) = self.npcs[i].car {
            let b = &mut self.physics.bodies[self.cars[c].body];
            b.set_linvel(Vector::ZERO, true);
            self.step_out(i, c);
        }
        self.decide(i);
    }

    // ---- what a possessed person can do ----

    /// Walking direction in world space. Clamped here, so clients cannot speed up.
    pub fn walk(&mut self, id: u32, x: f32, z: f32) {
        if let Some(v) = self.viewers.get_mut(&id) {
            if x.is_finite() && z.is_finite() {
                let raw = x.hypot(z);
                let len = raw.max(1.0);
                v.walk = (x / len, z / len);
                // Only remember a direction when actually moving, so stopping keeps the heading.
                if raw > 0.05 {
                    v.face = (x / raw, z / raw);
                }
            }
        }
    }

    fn car_of(&self, id: u32) -> Option<usize> {
        self.npcs[self.viewers.get(&id)?.person].car
    }

    pub fn drive(&mut self, id: u32, c: Controls) {
        let Some(car) = self.car_of(id) else { return };
        let f = |v: f32, lo: f32| if v.is_finite() { v.clamp(lo, 1.0) } else { 0.0 };
        self.cars[car].controls =
            Controls { throttle: f(c.throttle, 0.0), brake: f(c.brake, 0.0), steer: f(c.steer, -1.0), handbrake: c.handbrake };
    }

    pub fn engine(&mut self, id: u32) -> String {
        let Some(car) = self.car_of(id) else { return "You are not in a car.".into() };
        let car = &mut self.cars[car];
        if car.engine && car.gear != Gear::P {
            return "Put it in park before switching off.".into();
        }
        car.engine = !car.engine;
        if car.engine { "The engine starts.".into() } else { "Engine off.".into() }
    }

    pub fn shift(&mut self, id: u32) -> String {
        let Some(c) = self.car_of(id) else { return "You are not in a car.".into() };
        if !self.cars[c].engine {
            return "Start the engine first (F).".into();
        }
        if self.cars[c].speed(&self.physics).abs() > 0.5 {
            return "Stop before changing gear.".into();
        }
        let car = &mut self.cars[c];
        car.gear = match car.gear {
            Gear::P => Gear::D,
            Gear::D => Gear::R,
            Gear::R => Gear::P,
        };
        format!("Gear: {:?}", car.gear)
    }

    /// The "E" key. Returns the message to show that viewer.
    pub fn interact(&mut self, id: u32) -> String {
        let Some(i) = self.viewers.get(&id).map(|v| v.person) else { return String::new() };

        if let Some(c) = self.npcs[i].car {
            if self.cars[c].speed(&self.physics).abs() > 0.5 || self.cars[c].gear != Gear::P {
                return "Stop and put it in park first (G).".into();
            }
            if self.cars[c].door == Door::Closed {
                self.cars[c].door = Door::GettingOut(i, DOOR_TIME);
            }
            return "You open the door.".into();
        }
        if let Some(b) = self.npcs[i].inside {
            self.leave_building(i, b);
            return format!("You step out of {}.", self.city.buildings[b].name);
        }

        let (px, pz) = (self.npcs[i].data.x, self.npcs[i].data.z);
        let near = |x: f32, z: f32| (x - px).hypot(z - pz);

        let car = (0..self.cars.len())
            .map(|c| {
                let (x, z) = self.cars[c].door_position(&self.physics, 1.0);
                (c, near(x, z))
            })
            .filter(|&(_, d)| d < 1.8)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((c, _)) = car {
            let home = self.cars[c].home;
            if home != self.npcs[i].data.home {
                return format!("Locked. This car belongs to {}.", self.city.buildings[home].name);
            }
            if self.cars[c].driver.is_some() || self.cars[c].door != Door::Closed {
                return "Someone is using it.".into();
            }
            self.cars[c].door = Door::GettingIn(i, DOOR_TIME);
            return "You unlock the car and open the door.".into();
        }

        let door = (0..self.city.buildings.len()).find(|&b| {
            let (x, z) = cell_pos(self.city.buildings[b].door);
            near(x, z) < REACH
        });
        if let Some(b) = door {
            let place = self.city.buildings[b].name.clone();
            let kind = self.city.buildings[b].kind;
            if self.ruined[b] {
                return format!("{place} is a ruin.");
            }
            let homes: Vec<usize> = self.city.of_kind(Kind::Home).into_iter().filter(|&h| !self.ruined[h]).collect();
            let pick = homes[self.rng.range(homes.len())];
            let d = &mut self.npcs[i].data;
            if d.delivery == Some(b) {
                d.delivery = None;
                d.money += DELIVERY_PAY;
                d.remember(format!("Delivered a parcel to {place}"));
                return format!("Parcel delivered to {place}. You earned ${DELIVERY_PAY}.");
            }
            if kind == Kind::Shop && (d.hunger > 20.0 || d.job != b) {
                if self.stock[b] == 0 {
                    return format!("{place} is sold out until 6:00.");
                }
                if d.money < FOOD_PRICE {
                    return format!("A meal costs ${FOOD_PRICE}. You cannot afford it.");
                }
                self.stock[b] -= 1;
                d.money -= FOOD_PRICE;
                d.hunger = 0.0;
                d.meals += 1;
                d.remember(format!("Ate at the {place}"));
                return format!("You bought a meal at the {place}.");
            }
            if kind == Kind::Depot && d.delivery.is_none() {
                d.delivery = Some(pick);
                return format!("Parcel picked up. Take it to {}.", self.city.buildings[pick].name);
            }
            if b == d.home || b == d.job {
                self.npcs[i].inside = Some(b);
                self.physics.bodies[self.npcs[i].body].set_enabled(false);
                let why = if b == self.npcs[i].data.home { "to rest" } else { "to work" };
                return format!("You go into {place} {why}. E to come out.");
            }
        }

        let nearest = (0..self.npcs.len())
            .filter(|&j| j != i && self.npcs[j].inside.is_none() && self.npcs[j].car.is_none())
            .map(|j| (j, near(self.npcs[j].data.x, self.npcs[j].data.z)))
            .filter(|&(_, d)| d < REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((j, _)) = nearest {
            let mine = self.npcs[i].data.name.clone();
            let line = self.thought(j);
            let d = &mut self.npcs[j].data;
            let v = d.friends.entry(i).or_insert(0.0);
            *v = (*v + 3.0).min(100.0);
            d.remember(format!("Talked with {mine}"));
            let theirs = d.name.clone();
            let v = self.npcs[i].data.friends.entry(j).or_insert(0.0);
            *v = (*v + 3.0).min(100.0);
            self.npcs[i].data.remember(format!("Talked with {theirs}"));
            return format!("{theirs}: \"{line}\"");
        }
        "Nothing to use here.".into()
    }

    /// One line in this person's own voice, from what is actually true for them.
    pub fn thought(&self, i: usize) -> String {
        let d = &self.npcs[i].data;
        let place = |b: usize| self.city.buildings[b].name.as_str();
        if d.hunger > 65.0 {
            return if d.money < FOOD_PRICE {
                "I'm starving, and I can't afford a meal.".into()
            } else {
                "I need to eat something.".into()
            };
        }
        if d.energy < 30.0 {
            return format!("I can barely stand. I want my bed at {}.", place(d.home));
        }
        if let Some(b) = d.delivery {
            return format!("This parcel has to get to {}.", place(b));
        }
        if d.activity == Activity::Work {
            return format!("Another shift at the {}.", place(d.job));
        }
        if self.weather == Weather::Rain {
            return "This rain. I should have stayed in.".into();
        }
        let best = d.friends.iter().max_by(|a, b| a.1.total_cmp(b.1));
        let worst = d.friends.iter().min_by(|a, b| a.1.total_cmp(b.1));
        if let Some((&j, _)) = worst.filter(|&(_, &v)| v < 0.0) {
            return format!("I'm still annoyed with {}.", self.npcs[j].data.name);
        }
        if let Some((&j, _)) = best.filter(|&(_, &v)| v >= 8.0) {
            return format!("I hope I run into {} today.", self.npcs[j].data.name);
        }
        if let Some(p) = d.persona {
            if d.activity == Activity::Wander && d.mood > 65.0 {
                return format!("A good evening for {}.", p.passion.verb());
            }
        }
        if d.mood < 30.0 {
            return "Everything feels a bit grey today.".into();
        }
        "Nothing much on my mind.".into()
    }

    // ---- views sent to clients ----

    pub fn city_view(&self) -> Value {
        json!({ "size": GRID as f32 * CELL, "buildings": self.city.buildings.iter().enumerate().map(|(i, b)| {
            let (dx, dz) = cell_pos(b.door);
            json!({"kind": b.kind, "name": b.name, "x": b.x, "z": b.z, "w": b.w, "d": b.d, "h": b.h,
                   "layers": self.structures[i].layers, "color": b.color, "doorX": dx, "doorZ": dz})
        }).collect::<Vec<_>>() })
    }

    pub fn snapshot(&mut self, speed: u32) -> Value {
        let gone = std::mem::take(&mut self.cell_events);
        let r = |v: f32| (v * 100.0).round() / 100.0;
        json!({
            "type": "snapshot",
            "day": self.day(), "hour": self.hour(), "weather": self.weather, "speed": speed,
            "npcs": self.npcs.iter().map(|n| json!([r(n.data.x), r(n.data.z), n.data.activity,
                n.inside.is_some() || n.car.is_some()])).collect::<Vec<_>>(),
            "viewers": self.viewers.iter().map(|(id, v)| json!({"id": id, "name": v.name, "person": v.person})).collect::<Vec<_>>(),
            "cars": self.cars.iter().map(|c| {
                let (x, z, heading) = c.pose(&self.physics);
                json!([r(x), r(z), r(heading), c.door != Door::Closed, c.engine])
            }).collect::<Vec<_>>(),
            "cellsGone": gone,
            "debris": self.debris.iter().filter(|d| !self.physics.bodies[d.body].is_sleeping()).map(|d| self.debris_row(d)).collect::<Vec<_>>(),
            "charges": self.charges.iter().map(|c| [r(c.x), r(c.z), r(c.left)]).collect::<Vec<_>>(),
            "blasts": self.blasts.iter().map(|b| json!([b.0, b.1[0], b.1[1], b.1[2]])).collect::<Vec<_>>(),
            "crates": self.crates.iter().map(|&h| {
                let b = &self.physics.bodies[h];
                let (t, q) = (b.translation(), b.rotation());
                [r(t.x), r(t.y), r(t.z), r(q.x), r(q.y), r(q.z), r(q.w)]
            }).collect::<Vec<_>>(),
            "stock": self.city.of_kind(Kind::Shop).iter().map(|&b| json!([self.city.buildings[b].name, self.stock[b]])).collect::<Vec<_>>(),
        })
    }

    /// The point of view of whoever this viewer is possessing.
    pub fn you(&self, id: u32) -> Option<Value> {
        let i = self.viewers.get(&id)?.person;
        let n = &self.npcs[i];
        let car = n.car.map(|c| json!({"index": c, "engine": self.cars[c].engine, "gear": self.cars[c].gear,
            "speed": self.cars[c].speed(&self.physics)}));
        Some(json!({
            "type": "you", "person": self.inspect(i), "delivery": n.data.delivery,
            "inside": n.inside.map(|b| &self.city.buildings[b].name), "car": car,
        }))
    }

    pub fn inspect(&self, i: usize) -> Option<Value> {
        let n = self.npcs.get(i)?;
        let d = &n.data;
        let mut friends: Vec<_> = d.friends.iter().collect();
        friends.sort_by(|a, b| b.1.total_cmp(a.1));
        Some(json!({
            "type": "npc", "id": i, "name": d.name, "activity": d.activity,
            "hunger": d.hunger, "energy": d.energy, "money": d.money,
            "home": self.city.buildings[d.home].name, "job": self.city.buildings[d.job].name,
            "thought": self.thought(i), "possessed": n.pilot.is_some(),
            "memory": d.memory,
            "mood": d.mood,
            "persona": d.persona.map(|p| json!({"label": p.label(), "passion": p.passion.verb(), "sign": p.sign, "animal": p.animal, "element": p.element})),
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

    pub fn car_poses(&self) -> Vec<[f32; 3]> {
        self.cars.iter().map(|c| {
            let (x, z, heading) = c.pose(&self.physics);
            [x, z, heading]
        }).collect()
    }

    pub fn restore_car(&mut self, i: usize, p: [f32; 3]) {
        if let Some(c) = self.cars.get(i) {
            c.place(&mut self.physics, p[0], p[1], p[2]);
        }
    }

    /// Anyone saved while sitting in a car is stood beside its door.
    pub fn unstick_from_cars(&mut self) {
        for i in 0..self.npcs.len() {
            let (x, z) = (self.npcs[i].data.x, self.npcs[i].data.z);
            let hit = self.cars.iter().position(|c| {
                let (cx, cz, _) = c.pose(&self.physics);
                (cx - x).hypot(cz - z) < 0.5
            });
            if let Some(c) = hit {
                let (x, z) = self.cars[c].door_position(&self.physics, 1.0);
                self.put_outdoors(i, x, z);
            }
        }
    }

    /// Used by tests to set up a situation.
    pub fn teleport(&mut self, i: usize, x: f32, z: f32) {
        self.put_outdoors(i, x, z);
    }

    pub fn car_door(&self, c: usize) -> (f32, f32) {
        self.cars[c].door_position(&self.physics, 1.0)
    }

    pub fn car_motion(&self, c: usize) -> (f32, f32, f32, f32) {
        let (x, z, heading) = self.cars[c].pose(&self.physics);
        (x, z, heading, self.cars[c].speed(&self.physics))
    }

    pub fn restore_destruction(&mut self, cells: &[String], debris: &[[f32; 8]]) {
        for (b, code) in cells.iter().enumerate().take(self.structures.len()) {
            self.structures[b].apply_code(b, code, &mut self.physics);
            self.ruined[b] = self.structures[b].ruined();
            if self.ruined[b] {
                self.stock[b] = 0;
            }
        }
        for d in debris {
            let body = RigidBodyBuilder::dynamic()
                .translation(Vector::new(d[0], d[1], d[2]))
                .rotation(Rotation::from_xyzw(d[3], d[4], d[5], d[6]).to_scaled_axis())
                .linear_damping(0.2)
                .angular_damping(0.6);
            let collider = ColliderBuilder::cuboid(0.35, 0.35, 0.35)
                .density(1.0)
                .friction(0.8)
                .restitution(0.1)
                .collision_groups(destruct::debris_groups());
            let handle = self.physics.insert(body, collider).0;
            self.next_debris += 1;
            self.debris.push_back(Debris { id: self.next_debris, body: handle, color: d[7] as u32 });
        }
    }

    pub fn debris_saved(&self) -> Vec<[f32; 8]> {
        self.debris
            .iter()
            .map(|d| {
                let b = &self.physics.bodies[d.body];
                let (t, q) = (b.translation(), b.rotation());
                [t.x, t.y, t.z, q.x, q.y, q.z, q.w, d.color as f32]
            })
            .collect()
    }

    pub fn restore_npc(&mut self, i: usize, data: NpcData) {
        let Some(n) = self.npcs.get_mut(i) else { return };
        self.physics.bodies[n.body].set_translation(Vector::new(data.x, 0.9, data.z), true);
        n.data = data;
        if n.data.persona.is_none() {
            n.data.persona = Some(Persona::generate(self.seed, i));
        }
    }
}
