//! Cars: household keys, a door that opens, engine, gears and simple driving physics.
use crate::destruct::car_groups;
use rapier3d::prelude::*;

pub const CAR_COUNT: usize = 10;
const ACCEL: f32 = 5.0;
const BRAKE: f32 = 12.0;
const MAX_FORWARD: f32 = 14.0;
const MAX_REVERSE: f32 = 4.0;
const WHEELBASE: f32 = 2.6;
const MAX_STEER: f32 = 0.55;
/// Seconds the door takes when getting in or out.
pub const DOOR_TIME: f32 = 0.8;
/// Driver's side in the car's own space. +1 is left-hand drive, -1 is right-hand drive.
const DRIVER_SIDE: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize)]
pub enum Gear {
    P,
    R,
    D,
}

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub throttle: f32,
    pub brake: f32,
    /// -1 left, +1 right.
    pub steer: f32,
    pub handbrake: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Door {
    Closed,
    GettingIn(usize, f32),
    GettingOut(usize, f32),
}

pub struct Car {
    pub body: RigidBodyHandle,
    /// Building index of the household that holds the keys.
    pub home: usize,
    pub driver: Option<usize>,
    pub engine: bool,
    pub gear: Gear,
    pub door: Door,
    pub controls: Controls,
    /// Speed the car was commanded last tick, to notice sudden stops.
    pub last_speed: f32,
}

/// A hard stop against something.
pub struct Impact {
    /// Front of the car.
    pub x: f32,
    pub z: f32,
    /// Speed lost, m/s.
    pub lost: f32,
    /// Signed speed just before.
    pub before: f32,
}

/// Kerbside spots (x, z, heading) with the driver's door facing the middle of the road.
pub fn parking_spots() -> Vec<(f32, f32, f32)> {
    let flip = std::f32::consts::PI;
    let mut out = Vec::new();
    for z in [-26.0, -14.0, 14.0, 26.0] {
        for (x, heading) in [(-38.4, 0.0), (-2.7, 0.0), (2.7, flip), (38.4, flip)] {
            out.push((x, z, heading));
        }
    }
    out
}

impl Car {
    pub fn new(physics: &mut PhysicsWorld, home: usize, x: f32, z: f32, heading: f32) -> Car {
        let body = RigidBodyBuilder::dynamic()
            .translation(Vector::new(x, 0.65, z))
            .rotation(Vector::new(0.0, heading, 0.0))
            .enabled_rotations(false, true, false)
            .ccd_enabled(true);
        let collider = ColliderBuilder::cuboid(0.95, 0.6, 2.1)
            .density(2.0)
            .friction(0.0)
            .friction_combine_rule(CoefficientCombineRule::Min)
            .collision_groups(car_groups());
        let body = physics.insert(body, collider).0;
        Car { body, home, driver: None, engine: false, gear: Gear::P, door: Door::Closed, controls: Controls::default(), last_speed: 0.0 }
    }

    /// (x, z, heading) where heading 0 faces +Z.
    pub fn pose(&self, physics: &PhysicsWorld) -> (f32, f32, f32) {
        let b = &physics.bodies[self.body];
        let f = *b.rotation() * Vector::Z;
        let t = b.translation();
        (t.x, t.z, f.x.atan2(f.z))
    }

    /// Signed speed along the car's nose, in m/s.
    pub fn speed(&self, physics: &PhysicsWorld) -> f32 {
        let b = &physics.bodies[self.body];
        let f = *b.rotation() * Vector::Z;
        let v = b.linvel();
        v.x * f.x + v.z * f.z
    }

    /// Where a person stands to use the driver's door (`side` 1.0) or the other one (-1.0).
    pub fn door_position(&self, physics: &PhysicsWorld, side: f32) -> (f32, f32) {
        let (x, z, heading) = self.pose(physics);
        let across = 1.65 * DRIVER_SIDE * side;
        (x + across * heading.cos(), z - across * heading.sin())
    }

    pub fn place(&self, physics: &mut PhysicsWorld, x: f32, z: f32, heading: f32) {
        let b = &mut physics.bodies[self.body];
        b.set_translation(Vector::new(x, 0.65, z), true);
        b.set_rotation(Rotation::from_rotation_y(heading), true);
        b.set_linvel(Vector::ZERO, true);
    }

    /// Apply the controls for one tick. Starts from the body's real velocity so crashes count.
    pub fn drive(&mut self, physics: &mut PhysicsWorld, dt: f32) -> Option<Impact> {
        let mut speed = self.speed(physics);
        let before = self.last_speed;
        let lost = (before - speed) * before.signum();
        let impact = (before.abs() > 3.0 && lost > 2.5).then(|| {
            let (x, z, heading) = self.pose(physics);
            let s = before.signum() * 2.3;
            Impact { x: x + heading.sin() * s, z: z + heading.cos() * s, lost, before }
        });
        let c = if self.driver.is_some() { self.controls } else { Controls::default() };
        let parked = self.gear == Gear::P || self.driver.is_none();
        if self.engine && !c.handbrake {
            match self.gear {
                Gear::D => speed += c.throttle * ACCEL * dt,
                Gear::R => speed -= c.throttle * ACCEL * 0.6 * dt,
                Gear::P => {}
            }
        }
        // Brakes and rolling resistance always act against the direction of travel.
        let slow = if parked || c.handbrake { BRAKE } else { c.brake * BRAKE + 0.8 + speed.abs() * 0.05 };
        speed -= speed.signum() * (slow * dt).min(speed.abs());
        speed = speed.clamp(-MAX_REVERSE, MAX_FORWARD);

        let body = &mut physics.bodies[self.body];
        let f = *body.rotation() * Vector::Z;
        let v = body.linvel();
        body.set_linvel(Vector::new(f.x * speed, v.y, f.z * speed), true);
        // Bicycle model. Steering eases off at speed.
        let angle = -c.steer * MAX_STEER / (1.0 + speed.abs() * 0.08);
        let yaw_rate = speed * angle.tan() / WHEELBASE;
        body.set_angvel(Vector::new(0.0, yaw_rate, 0.0), true);
        self.last_speed = speed;
        impact
    }

    /// Keep rolling at `speed` (used after smashing through something).
    pub fn set_speed(&mut self, physics: &mut PhysicsWorld, speed: f32) {
        let body = &mut physics.bodies[self.body];
        let f = *body.rotation() * Vector::Z;
        let v = body.linvel();
        body.set_linvel(Vector::new(f.x * speed, v.y, f.z * speed), true);
        self.last_speed = speed;
    }
}
