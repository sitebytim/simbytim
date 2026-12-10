//! Destructible buildings: a hollow shell of 1 m cells, each with health, and a
//! load-bearing rule that decides what falls when something is knocked out.
use crate::city::{cell_pos, Building};
use rapier3d::prelude::*;

/// Cells per side. Buildings are 10 m x 10 m.
pub const SIDE: usize = 10;
const LAYER: usize = SIDE * SIDE;
/// How far (in cells) a cell can reach sideways from something that is properly supported.
pub const SPAN: usize = 5;

// Collision groups. Debris only touches the world and other debris, so rubble never traps people.
pub const STATIC: Group = Group::GROUP_1;
pub const WALKER: Group = Group::GROUP_2;
pub const CAR: Group = Group::GROUP_3;
pub const DEBRIS: Group = Group::GROUP_4;
pub const CRATE: Group = Group::GROUP_5;

pub fn groups(member: Group, filter: Group) -> InteractionGroups {
    InteractionGroups::new(member, filter, InteractionTestMode::And)
}
pub fn static_groups() -> InteractionGroups {
    groups(STATIC, Group::ALL)
}
pub fn walker_groups() -> InteractionGroups {
    groups(WALKER, Group::ALL.difference(DEBRIS))
}
pub fn car_groups() -> InteractionGroups {
    groups(CAR, Group::ALL.difference(DEBRIS))
}
pub fn crate_groups() -> InteractionGroups {
    groups(CRATE, Group::ALL)
}
pub fn debris_groups() -> InteractionGroups {
    groups(DEBRIS, STATIC | DEBRIS | CRATE)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mat {
    Wall = 1,
    Glass = 2,
    Roof = 3,
}

impl Mat {
    pub fn health(self) -> f32 {
        match self {
            Mat::Wall => 60.0,
            Mat::Glass => 12.0,
            Mat::Roof => 45.0,
        }
    }
}

pub struct Cell {
    pub mat: Mat,
    pub health: f32,
    /// Already scheduled to fall.
    pub falling: bool,
    handle: ColliderHandle,
}

/// A cell that was just removed.
pub struct Broken {
    pub building: usize,
    pub index: usize,
    pub pos: (f32, f32, f32),
}

pub struct Structure {
    pub layers: usize,
    pub x0: f32,
    pub z0: f32,
    pub cells: Vec<Option<Cell>>,
    pub total: usize,
    pub alive: usize,
    pub color: u32,
}

pub fn index(ix: usize, iy: usize, iz: usize) -> usize {
    (iy * SIDE + iz) * SIDE + ix
}

pub fn coords(i: usize) -> (usize, usize, usize) {
    (i % SIDE, i / LAYER, (i / SIDE) % SIDE)
}

impl Structure {
    pub fn build(b: &Building, physics: &mut PhysicsWorld) -> Structure {
        let layers = (b.h.round() as usize).max(4);
        let (x0, z0) = (b.x - SIDE as f32 / 2.0, b.z - SIDE as f32 / 2.0);
        // The doorway is on whichever face the door cell is on.
        let door_face = if cell_pos(b.door).1 < b.z { 0 } else { SIDE - 1 };
        let mut s = Structure {
            layers,
            x0,
            z0,
            cells: (0..layers * LAYER).map(|_| None).collect(),
            total: 0,
            alive: 0,
            color: b.color,
        };
        let last = SIDE - 1;
        for iy in 0..layers {
            for iz in 0..SIDE {
                for ix in 0..SIDE {
                    let edge = ix == 0 || ix == last || iz == 0 || iz == last;
                    let mat = if iy == layers - 1 {
                        Mat::Roof
                    } else if edge {
                        let along = if ix == 0 || ix == last { iz } else { ix };
                        let corner = (ix == 0 || ix == last) && (iz == 0 || iz == last);
                        let window = iy >= 2 && (iy - 2) % 3 == 0 && !corner && matches!(along, 2 | 3 | 6 | 7);
                        if window { Mat::Glass } else { Mat::Wall }
                    } else {
                        continue;
                    };
                    if iz == door_face && (ix == 4 || ix == 5) && iy < 2 {
                        continue;
                    }
                    let i = index(ix, iy, iz);
                    let (x, y, z) = s.center(i);
                    let collider = ColliderBuilder::cuboid(0.5, 0.5, 0.5)
                        .translation(Vector::new(x, y, z))
                        .collision_groups(static_groups());
                    let handle = physics.insert_collider(collider, None);
                    s.cells[i] = Some(Cell { mat, health: mat.health(), falling: false, handle });
                    s.total += 1;
                }
            }
        }
        s.alive = s.total;
        s
    }

    pub fn center(&self, i: usize) -> (f32, f32, f32) {
        let (ix, iy, iz) = coords(i);
        (self.x0 + ix as f32 + 0.5, iy as f32 + 0.5, self.z0 + iz as f32 + 0.5)
    }

    /// Is a sphere anywhere near this building?
    pub fn near(&self, c: (f32, f32, f32), r: f32) -> bool {
        c.0 > self.x0 - r
            && c.0 < self.x0 + SIDE as f32 + r
            && c.2 > self.z0 - r
            && c.2 < self.z0 + SIDE as f32 + r
            && c.1 < self.layers as f32 + r
    }

    fn remove(&mut self, building: usize, i: usize, physics: &mut PhysicsWorld) -> Option<Broken> {
        let cell = self.cells[i].take()?;
        physics.remove_collider(cell.handle);
        self.alive -= 1;
        Some(Broken { building, index: i, pos: self.center(i) })
    }

    /// Damage falls off with the square of the distance from the centre.
    pub fn damage_sphere(
        &mut self,
        building: usize,
        c: (f32, f32, f32),
        radius: f32,
        energy: f32,
        physics: &mut PhysicsWorld,
    ) -> Vec<Broken> {
        let mut broken = Vec::new();
        if !self.near(c, radius) {
            return broken;
        }
        for i in 0..self.cells.len() {
            let p = self.center(i);
            let d = ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2) + (p.2 - c.2).powi(2)).sqrt();
            if d >= radius {
                continue;
            }
            let Some(cell) = self.cells[i].as_mut() else { continue };
            cell.health -= energy * (1.0 - d / radius).powi(2);
            if cell.health <= 0.0 {
                broken.extend(self.remove(building, i, physics));
            }
        }
        broken
    }

    /// Remove cells matching `pred(ix, iy, iz)` outright.
    pub fn knock_out(
        &mut self,
        building: usize,
        pred: &dyn Fn(usize, usize, usize) -> bool,
        physics: &mut PhysicsWorld,
    ) -> Vec<Broken> {
        let hits: Vec<usize> = (0..self.cells.len())
            .filter(|&i| self.cells[i].is_some() && {
                let (x, y, z) = coords(i);
                pred(x, y, z)
            })
            .collect();
        hits.into_iter().filter_map(|i| self.remove(building, i, physics)).collect()
    }

    /// Let a scheduled cell go. Returns None if it is already gone.
    pub fn drop_cell(&mut self, building: usize, i: usize, physics: &mut PhysicsWorld) -> Option<Broken> {
        self.remove(building, i, physics)
    }

    /// Work out which cells have lost their support and mark them as falling.
    ///
    /// Ground cells are fully supported. Support passes up for free, but loses one point for every
    /// step sideways or down, so a slab can only reach `SPAN - 1` cells from something solid.
    pub fn settle(&mut self) -> Vec<usize> {
        let n = self.cells.len();
        let mut value = vec![0usize; n];
        let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); SPAN + 1];
        for i in 0..LAYER {
            if self.cells[i].is_some() {
                value[i] = SPAN;
                buckets[SPAN].push(i);
            }
        }
        for level in (1..=SPAN).rev() {
            while let Some(i) = buckets[level].pop() {
                if value[i] != level {
                    continue;
                }
                let (ix, iy, iz) = coords(i);
                let around = [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0), (0, -1, 0)];
                for (dx, dy, dz) in around {
                    let (nx, ny, nz) = (ix as i32 + dx, iy as i32 + dy, iz as i32 + dz);
                    if nx < 0 || nz < 0 || ny < 0 || nx >= SIDE as i32 || nz >= SIDE as i32 || ny >= self.layers as i32 {
                        continue;
                    }
                    let j = index(nx as usize, ny as usize, nz as usize);
                    if self.cells[j].is_none() {
                        continue;
                    }
                    let next = if dy == 1 { level } else { level - 1 };
                    if next > value[j] {
                        value[j] = next;
                        buckets[next].push(j);
                    }
                }
            }
        }
        let mut unsupported = Vec::new();
        for i in 0..n {
            if let Some(cell) = self.cells[i].as_mut() {
                if value[i] == 0 && !cell.falling {
                    cell.falling = true;
                    unsupported.push(i);
                }
            }
        }
        unsupported
    }

    /// More than half gone means nobody can use it any more.
    pub fn ruined(&self) -> bool {
        self.alive * 2 < self.total
    }

    /// One digit per cell: 0 empty, 1 wall, 2 glass, 3 roof.
    pub fn code(&self) -> String {
        self.cells.iter().map(|c| c.as_ref().map_or('0', |c| (b'0' + c.mat as u8) as char)).collect()
    }

    /// Remove everything the saved code says is gone, without making debris.
    pub fn apply_code(&mut self, building: usize, code: &str, physics: &mut PhysicsWorld) {
        for (i, ch) in code.chars().enumerate().take(self.cells.len()) {
            if ch == '0' {
                self.remove(building, i, physics);
            }
        }
    }
}
