use server::cars::{Controls, Gear};
use server::city::{cell_pos, City, Kind};
use server::save;
use server::sim::{Sim, DELIVERY_PAY, FOOD_PRICE, NPC_COUNT};

#[test]
fn same_seed_same_city_and_every_door_reachable() {
    for seed in 0..200 {
        let (a, b) = (City::generate(seed), City::generate(seed));
        for (x, y) in a.buildings.iter().zip(&b.buildings) {
            assert_eq!((x.kind, x.h, x.color, x.door), (y.kind, y.h, y.color, y.door));
        }
        assert_eq!(a.of_kind(Kind::Shop).len(), 3);
        assert_eq!(a.of_kind(Kind::Home).len(), 10);
        for building in &a.buildings {
            assert!(a.path((20, 20), building.door).is_some(), "seed {seed}");
        }
    }
}

#[test]
fn three_days_of_city_life() {
    let mut sim = Sim::new(1997);
    let mut slept = vec![false; NPC_COUNT];
    let mut worked = vec![false; NPC_COUNT];
    let ticks = 3 * 1440 * 30;
    let started = std::time::Instant::now();
    for t in 0..ticks {
        sim.step();
        if t % 300 == 0 {
            for (i, n) in sim.npcs.iter().enumerate() {
                if n.inside == Some(n.data.home) && format!("{:?}", n.data.activity) == "Sleep" {
                    slept[i] = true;
                }
                if n.inside == Some(n.data.job) {
                    worked[i] = true;
                }
                assert!(n.data.x.abs() <= 41.0 && n.data.z.abs() <= 41.0, "NPC left the map");
            }
        }
    }
    let per_tick = started.elapsed().as_secs_f64() * 1000.0 / ticks as f64;
    let meals: Vec<u32> = sim.npcs.iter().map(|n| n.data.meals).collect();
    let hunger = sim.npcs.iter().map(|n| n.data.hunger).sum::<f32>() / NPC_COUNT as f32;
    let count = |v: &[bool]| v.iter().filter(|&&b| b).count();
    println!("ms/tick {per_tick:.3}; slept {}; worked {}; meals total {} min {} max {}; avg hunger {hunger:.0}; chats {}",
        count(&slept), count(&worked), meals.iter().sum::<u32>(), meals.iter().min().unwrap(), meals.iter().max().unwrap(),
        sim.npcs.iter().filter(|n| !n.data.friends.is_empty()).count());
    // Over three days nobody should need more than a few meals a day.
    assert!(*meals.iter().max().unwrap() <= 12, "NPCs are buying repeatedly: {meals:?}");
    assert!(count(&slept) >= 48);
    assert!(count(&worked) >= 48);
    assert!(*meals.iter().min().unwrap() >= 1, "someone never got to a shop");
    assert!(hunger < 70.0);
}

fn go_to(sim: &mut Sim, person: usize, building: usize) {
    let (x, z) = cell_pos(sim.city.buildings[building].door);
    sim.teleport(person, x, z);
}

fn run(sim: &mut Sim, seconds: f32) {
    for _ in 0..(seconds * 30.0) as usize {
        sim.step();
    }
}

/// Join and possess the first resident of the household that owns car 0.
fn at_the_car(sim: &mut Sim) -> usize {
    sim.join(1, "Tim");
    let person = sim.viewers[&1].person;
    assert_eq!(sim.npcs[person].data.home, sim.cars[0].home);
    let (x, z) = sim.car_door(0);
    sim.teleport(person, x, z);
    person
}

fn get_in(sim: &mut Sim) -> usize {
    let person = at_the_car(sim);
    sim.interact(1);
    run(sim, 1.0);
    assert_eq!(sim.npcs[person].car, Some(0));
    person
}

const GAS: Controls = Controls { throttle: 1.0, brake: 0.0, steer: 0.0, handbrake: false };

#[test]
fn delivery_pays_and_food_costs() {
    let mut sim = Sim::new(5);
    sim.join(1, "Tim");
    let me = sim.viewers[&1].person;
    let start = sim.npcs[me].data.money;
    let depot = sim.city.of_kind(Kind::Depot)[0];
    go_to(&mut sim, me, depot);
    sim.interact(1);
    let target = sim.npcs[me].data.delivery.expect("no parcel");
    go_to(&mut sim, me, target);
    sim.interact(1);
    assert_eq!(sim.npcs[me].data.money, start + DELIVERY_PAY);
    let shop = sim.city.of_kind(Kind::Shop)[0];
    go_to(&mut sim, me, shop);
    sim.npcs[me].data.hunger = 50.0;
    let stock = sim.stock[shop];
    sim.interact(1);
    assert_eq!(sim.npcs[me].data.money, start + DELIVERY_PAY - FOOD_PRICE);
    assert_eq!(sim.stock[shop], stock - 1);
}

#[test]
fn possession_moves_between_people() {
    let mut sim = Sim::new(5);
    sim.join(1, "Tim");
    sim.join(2, "Friend");
    let (a, b) = (sim.viewers[&1].person, sim.viewers[&2].person);
    assert_ne!(a, b);
    sim.possess(1, b);
    assert_eq!(sim.viewers[&1].person, a, "took a body that was in use");
    sim.possess(1, 20);
    assert_eq!(sim.npcs[20].pilot, Some(1));
    assert_eq!(sim.npcs[a].pilot, None);
    sim.leave(1);
    assert_eq!(sim.npcs[20].pilot, None);
    sim.join(3, "Tim");
    assert_eq!(sim.viewers[&3].person, 20, "should return to the same person");
}

#[test]
fn clients_cannot_speed_hack() {
    let mut sim = Sim::new(5);
    sim.join(1, "a");
    let me = sim.viewers[&1].person;
    sim.teleport(me, 0.0, -10.0);
    sim.walk(1, 1000.0, 0.0);
    run(&mut sim, 1.0);
    assert!(sim.npcs[me].data.x.abs() <= 6.2);
}

#[test]
fn only_the_household_has_keys() {
    let mut sim = Sim::new(5);
    sim.join(1, "Tim");
    let stranger = (0..NPC_COUNT).find(|&i| sim.npcs[i].data.home != sim.cars[0].home).unwrap();
    sim.possess(1, stranger);
    let (x, z) = sim.car_door(0);
    sim.teleport(stranger, x, z);
    let reply = sim.interact(1);
    run(&mut sim, 1.0);
    assert!(reply.starts_with("Locked"), "{reply}");
    assert_eq!(sim.npcs[stranger].car, None);
}

#[test]
fn drive_steer_stop_and_get_out() {
    let mut sim = Sim::new(5);
    let me = get_in(&mut sim);
    let (_, z0, heading0, _) = sim.car_motion(0);
    sim.drive(1, GAS);
    run(&mut sim, 1.0);
    assert!((sim.car_motion(0).1 - z0).abs() < 0.1, "moved with the engine off");
    sim.engine(1);
    run(&mut sim, 0.5);
    assert!(sim.car_motion(0).3.abs() < 0.1, "moved in park");
    sim.shift(1);
    assert_eq!(sim.cars[0].gear, Gear::D);
    run(&mut sim, 1.5);
    let (_, z1, _, speed) = sim.car_motion(0);
    assert!(speed > 4.0 && (z1 - z0).abs() > 3.0, "speed {speed}, moved {}", z1 - z0);
    sim.interact(1);
    run(&mut sim, 1.0);
    assert_eq!(sim.npcs[me].car, Some(0), "got out of a moving car");
    sim.drive(1, Controls { steer: 1.0, ..GAS });
    run(&mut sim, 0.4);
    assert!((sim.car_motion(0).2 - heading0).abs() > 0.1, "did not turn");
    sim.drive(1, Controls { brake: 1.0, throttle: 0.0, steer: 0.0, handbrake: false });
    run(&mut sim, 3.0);
    assert!(sim.car_motion(0).3.abs() < 0.1, "did not stop");
    sim.shift(1);
    sim.shift(1);
    assert_eq!(sim.cars[0].gear, Gear::P);
    sim.interact(1);
    run(&mut sim, 1.0);
    assert_eq!(sim.npcs[me].car, None);
    assert!(!sim.cars[0].engine);
}

#[test]
fn leaving_mid_drive_parks_the_car() {
    let mut sim = Sim::new(5);
    let me = get_in(&mut sim);
    sim.engine(1);
    sim.shift(1);
    sim.drive(1, GAS);
    run(&mut sim, 1.0);
    sim.leave(1);
    run(&mut sim, 1.0);
    assert!(sim.cars[0].driver.is_none() && sim.npcs[me].car.is_none());
    assert!(sim.car_motion(0).3.abs() < 0.2);
}

#[test]
fn save_and_load() {
    let path = std::env::temp_dir().join(format!("shard-test-{}.db", std::process::id()));
    let path = path.to_str().unwrap();
    let mut sim = Sim::new(42);
    get_in(&mut sim);
    let me = sim.viewers[&1].person;
    sim.npcs[me].data.money = 123.0;
    save::save(&sim, path).unwrap();
    let loaded = save::load_or_new(path, 0).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(loaded.seed, 42);
    assert_eq!(loaded.minutes, sim.minutes);
    assert_eq!(loaded.stock, sim.stock);
    assert_eq!(loaded.bookmarks["Tim"], me);
    assert_eq!(loaded.npcs[me].data.money, 123.0);
    assert!((loaded.car_motion(0).0 - sim.car_motion(0).0).abs() < 0.01);
    for (a, b) in loaded.npcs.iter().zip(&sim.npcs) {
        assert_eq!(a.data.name, b.data.name);
        assert_eq!(a.data.meals, b.data.meals);
    }
}
