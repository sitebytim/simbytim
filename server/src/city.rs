//! Seeded city layout and grid pathfinding. Same seed = same city.
use serde::{Deserialize, Serialize};
use std::collections::BinaryHeap;

/// Cells per side of the map.
pub const GRID: i32 = 40;
/// Metres per cell.
pub const CELL: f32 = 2.0;

/// Small deterministic RNG (SplitMix64), so saves and cities are reproducible.
#[derive(Clone, Serialize, Deserialize)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn float(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Home,
    Shop,
    Work,
    Depot,
}

#[derive(Clone, Serialize)]
pub struct Building {
    pub kind: Kind,
    pub name: String,
    /// Centre and size in metres.
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub h: f32,
    pub color: u32,
    /// Walkable cell in front of the door.
    pub door: (i32, i32),
}

pub struct City {
    pub buildings: Vec<Building>,
    blocked: Vec<bool>,
}

/// World position (metres) of a cell centre.
pub fn cell_pos(c: (i32, i32)) -> (f32, f32) {
    let half = GRID as f32 * CELL / 2.0;
    ((c.0 as f32 + 0.5) * CELL - half, (c.1 as f32 + 0.5) * CELL - half)
}

pub fn pos_cell(x: f32, z: f32) -> (i32, i32) {
    let half = GRID as f32 * CELL / 2.0;
    let f = |v: f32| (((v + half) / CELL).floor() as i32).clamp(0, GRID - 1);
    (f(x), f(z))
}

impl City {
    /// A 2x2 block neighbourhood, four lots per block.
    pub fn generate(seed: u64) -> City {
        let mut rng = Rng(seed);
        let mut kinds = vec![Kind::Home; 16];
        for (i, k) in [Kind::Shop, Kind::Shop, Kind::Shop, Kind::Work, Kind::Work, Kind::Depot]
            .into_iter()
            .enumerate()
        {
            kinds[i] = k;
        }
        for i in (1..kinds.len()).rev() {
            kinds.swap(i, rng.range(i + 1));
        }

        let mut city = City { buildings: Vec::new(), blocked: vec![false; (GRID * GRID) as usize] };
        let (mut shops, mut works, mut homes) = (0, 0, 0);
        let mut lot = 0;
        for bz in [3, 22] {
            for bx in [3, 22] {
                for lz in 0..2 {
                    for lx in 0..2 {
                        let kind = kinds[lot];
                        lot += 1;
                        let (ox, oz) = (bx + lx * 8, bz + lz * 8);
                        let (x0, z0) = (ox + 1, oz + 1);
                        for z in z0..z0 + 5 {
                            for x in x0..x0 + 5 {
                                city.blocked[(z * GRID + x) as usize] = true;
                            }
                        }
                        let door = (x0 + 2, if lz == 0 { z0 - 1 } else { z0 + 5 });
                        let (x, z) = cell_pos((x0 + 2, z0 + 2));
                        let (name, h, palette): (String, f32, [u32; 3]) = match kind {
                            Kind::Shop => {
                                shops += 1;
                                let n = ["Grocery", "Diner", "Corner Store"][shops - 1];
                                (n.into(), 4.0, [0xd9903d, 0xc9702f, 0xe0a85a])
                            }
                            Kind::Work => {
                                works += 1;
                                let n = ["Office", "Workshop"][works - 1];
                                (n.into(), (8.0 + rng.float() * 5.0).round(), [0x5d7fa3, 0x6f8c9c, 0x4f6d8f])
                            }
                            Kind::Depot => ("Parcel Depot".into(), 4.0, [0x8a5fa8, 0x7d549c, 0x9a6fb5]),
                            Kind::Home => {
                                homes += 1;
                                (format!("House {homes}"), (4.0 + rng.float() * 3.0).round(), [0xa86a5a, 0x8f9a6a, 0xb3a282])
                            }
                        };
                        let color = palette[rng.range(3)];
                        city.buildings.push(Building { kind, name, x, z, w: 10.0, d: 10.0, h, color, door });
                    }
                }
            }
        }
        city
    }

    pub fn walkable(&self, c: (i32, i32)) -> bool {
        c.0 >= 0 && c.1 >= 0 && c.0 < GRID && c.1 < GRID && !self.blocked[(c.1 * GRID + c.0) as usize]
    }

    pub fn of_kind(&self, kind: Kind) -> Vec<usize> {
        (0..self.buildings.len()).filter(|&i| self.buildings[i].kind == kind).collect()
    }

    pub fn random_open_cell(&self, rng: &mut Rng) -> (i32, i32) {
        loop {
            let c = (rng.range(GRID as usize) as i32, rng.range(GRID as usize) as i32);
            if self.walkable(c) {
                return c;
            }
        }
    }

    /// A* over the grid, 8 directions, no corner cutting. Excludes the start cell.
    pub fn path(&self, start: (i32, i32), goal: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        if !self.walkable(goal) {
            return None;
        }
        let idx = |c: (i32, i32)| (c.1 * GRID + c.0) as usize;
        let h = |c: (i32, i32)| {
            let (dx, dz) = ((c.0 - goal.0).abs(), (c.1 - goal.1).abs());
            10 * dx.max(dz) + 4 * dx.min(dz)
        };
        let n = (GRID * GRID) as usize;
        let mut cost = vec![i32::MAX; n];
        let mut from = vec![start; n];
        let mut open = BinaryHeap::new();
        cost[idx(start)] = 0;
        open.push((-h(start), start));
        while let Some((_, c)) = open.pop() {
            if c == goal {
                let mut out = Vec::new();
                let mut cur = goal;
                while cur != start {
                    out.push(cur);
                    cur = from[idx(cur)];
                }
                out.reverse();
                return Some(out);
            }
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let next = (c.0 + dx, c.1 + dz);
                    if next == c || !self.walkable(next) {
                        continue;
                    }
                    let diagonal = dx != 0 && dz != 0;
                    if diagonal && !(self.walkable((c.0 + dx, c.1)) && self.walkable((c.0, c.1 + dz))) {
                        continue;
                    }
                    let g = cost[idx(c)] + if diagonal { 14 } else { 10 };
                    if g < cost[idx(next)] {
                        cost[idx(next)] = g;
                        from[idx(next)] = c;
                        open.push((-(g + h(next)), next));
                    }
                }
            }
        }
        None
    }
}
