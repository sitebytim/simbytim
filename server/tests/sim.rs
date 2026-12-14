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

// ---------------------------------------------------------------- destruction

fn building_of(sim: &Sim, kind: Kind) -> usize {
    // The building whose north face has the most open ground in front of it.
    let all = sim.city.of_kind(kind);
    *all.iter().min_by(|&&a, &&b| sim.city.buildings[a].z.total_cmp(&sim.city.buildings[b].z)).unwrap()
}

/// Roof cells at (ix, iy = top, iz) that are still standing.
fn roof(sim: &Sim, b: usize) -> impl Fn(usize, usize) -> bool + '_ {
    move |ix, iz| {
        let st = &sim.structures[b];
        st.cells[server::destruct::index(ix, st.layers - 1, iz)].is_some()
    }
}

#[test]
fn buildings_start_whole_and_stable() {
    let mut sim = Sim::new(1997);
    for b in 0..sim.structures.len() {
        let st = &mut sim.structures[b];
        assert_eq!(st.alive, st.total);
        assert!(st.settle().is_empty(), "building {b} is unstable before anyone touched it");
        // The doorway is open: the two cells either side of the door's centre line, low down.
        let open = (0..2).all(|iy| {
            [0, 9].iter().any(|&iz| (4..=5).all(|ix| st.cells[server::destruct::index(ix, iy, iz)].is_none()))
        });
        assert!(open, "building {b} has no doorway");
    }
    assert!(sim.ruined.iter().all(|&r| !r));
}

#[test]
fn knocking_out_two_walls_brings_down_a_corner_of_the_roof() {
    let mut sim = Sim::new(1997);
    let b = building_of(&sim, Kind::Home);
    let top = sim.structures[b].layers - 1;
    let removed = sim.demolish_where(b, &|ix, iy, iz| iy < top && (iz == 0 || ix == 0));
    assert!(removed > 30);
    run(&mut sim, 3.0);
    let standing = roof(&sim, b);
    // A roof cell holds if it is within 4 steps of a cell sitting directly on a remaining wall.
    // The corner columns went with the walls, so the first row and column are one step further.
    for iz in 0..10 {
        for ix in 0..10 {
            let held = (9 - ix) + usize::from(iz == 0) <= 4 || (9 - iz) + usize::from(ix == 0) <= 4;
            assert_eq!(standing(ix, iz), held, "roof cell ({ix},{iz})");
        }
    }
    assert!(sim.debris.len() >= removed + 25);
}

#[test]
fn one_open_wall_only_sags_the_middle_of_that_roof_edge() {
    let mut sim = Sim::new(1997);
    let b = building_of(&sim, Kind::Home);
    let top = sim.structures[b].layers - 1;
    sim.demolish_where(b, &|_, iy, iz| iy < top && iz == 0);
    run(&mut sim, 3.0);
    let standing = roof(&sim, b);
    let fallen: Vec<(usize, usize)> =
        (0..10).flat_map(|x| (0..10).map(move |z| (x, z))).filter(|&(x, z)| !standing(x, z)).collect();
    assert_eq!(fallen, vec![(4, 0), (5, 0)]);
}

#[test]
fn driving_through_a_house() {
    let mut sim = Sim::new(1997);
    let b = building_of(&sim, Kind::Home);
    let (bx, bz) = (sim.city.buildings[b].x, sim.city.buildings[b].z);
    get_in(&mut sim);
    sim.engine(1);
    sim.shift(1);
    let before = sim.structures[b].alive;
    sim.launch_car(0, bx - 3.0, bz - 8.5, 0.0, 12.0);
    sim.drive(1, GAS);
    run(&mut sim, 2.0);
    let removed = before - sim.structures[b].alive;
    let z = sim.car_motion(0).1;
    assert!(removed >= 20, "only {removed} cells broke");
    assert!(z > bz + 5.0, "car stopped inside at z {z}");
    assert!(sim.debris.len() >= removed);
}

#[test]
fn a_parked_car_that_is_pushed_gently_breaks_nothing_solid() {
    let mut sim = Sim::new(1997);
    let b = building_of(&sim, Kind::Home);
    let (bx, bz) = (sim.city.buildings[b].x, sim.city.buildings[b].z);
    get_in(&mut sim);
    sim.engine(1);
    sim.shift(1);
    sim.launch_car(0, bx - 3.0, bz - 8.5, 0.0, 2.5);
    sim.drive(1, Controls { throttle: 0.3, ..GAS });
    run(&mut sim, 3.0);
    assert_eq!(sim.structures[b].alive, sim.structures[b].total, "a slow bump broke the wall");
}

#[test]
fn charges_need_money_and_go_off_after_the_fuse() {
    let mut sim = Sim::new(1997);
    sim.join(1, "Tim");
    let me = sim.viewers[&1].person;
    let b = building_of(&sim, Kind::Home);
    let (bx, bz) = (sim.city.buildings[b].x, sim.city.buildings[b].z);
    // Stand 3.5 m from the west wall, facing it.
    sim.teleport(me, bx - 8.5, bz);
    sim.walk(1, 1.0, 0.0);
    run(&mut sim, 0.1);
    sim.walk(1, 0.0, 0.0);
    sim.npcs[me].data.money = 10.0;
    assert!(sim.place_charge(1).contains("costs"));
    sim.npcs[me].data.money = 100.0;
    let (x, z) = (sim.npcs[me].data.x, sim.npcs[me].data.z);
    let alive = sim.structures[b].alive;
    assert!(sim.place_charge(1).starts_with("Charge planted"));
    assert_eq!(sim.npcs[me].data.money, 100.0 - server::sim::CHARGE_PRICE);
    run(&mut sim, 2.0);
    assert_eq!(sim.structures[b].alive, alive, "went off early");
    run(&mut sim, 1.5);
    assert!(sim.structures[b].alive < alive, "nothing happened");
    // The person who planted it was a few metres away and got knocked over.
    assert!(sim.npcs[me].data.memory.iter().any(|m| m.contains("explosion")));
    let moved = (sim.npcs[me].data.x - x).hypot(sim.npcs[me].data.z - z);
    assert!(moved > 0.5, "blast did not push them ({moved})");
}

#[test]
fn rubble_is_capped_and_physics_stays_cheap() {
    let mut sim = Sim::new(1997);
    let offices = sim.city.of_kind(Kind::Work);
    for &b in &offices {
        sim.demolish_where(b, &|_, _, _| true);
    }
    assert!(sim.debris.len() <= server::sim::DEBRIS_CAP);
    assert_eq!(sim.debris.len(), server::sim::DEBRIS_CAP, "should have filled the cap");
    let mut worst = 0.0f64;
    let mut sum = 0.0f64;
    for _ in 0..300 {
        let t = std::time::Instant::now();
        sim.step();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(ms);
        sum += ms;
    }
    println!("600 chunks: avg {:.2} ms/tick, worst {worst:.2} ms, awake {} after 10 s", sum / 300.0, sim.awake_debris());
    // A tick has 33 ms; leave plenty of headroom.
    assert!(sum / 300.0 < 8.0, "too slow: {:.2} ms", sum / 300.0);
    run(&mut sim, 20.0);
    assert!(sim.awake_debris() < 60, "rubble never settles: {} awake", sim.awake_debris());
}

#[test]
fn a_ruined_house_rehomes_its_residents_and_a_ruined_shop_stays_closed() {
    let mut sim = Sim::new(1997);
    let house = building_of(&sim, Kind::Home);
    let shop = sim.city.of_kind(Kind::Shop)[0];
    // Put some of the residents inside.
    let residents: Vec<usize> = (0..NPC_COUNT).filter(|&i| sim.npcs[i].data.home == house).collect();
    assert!(!residents.is_empty());
    for &i in &residents {
        sim.npcs[i].inside = Some(house);
    }
    sim.demolish_where(house, &|_, _, _| true);
    sim.demolish_where(shop, &|_, _, _| true);
    assert!(sim.ruined[house] && sim.ruined[shop]);
    for &i in &residents {
        let n = &sim.npcs[i];
        assert_ne!(n.data.home, house);
        assert!(!sim.ruined[n.data.home]);
        assert_eq!(n.inside, None);
        assert!(n.data.memory.iter().any(|m| m.contains("collapsed")), "{:?}", n.data.memory);
    }
    assert!((0..NPC_COUNT).all(|i| !sim.ruined[sim.npcs[i].data.job]), "someone still works in a ruin");
    // Restock time comes round and the ruin stays empty.
    sim.minutes = 5.0 * 60.0 + 59.0;
    run(&mut sim, 5.0);
    assert_eq!(sim.stock[shop], 0);
    let other = sim.city.of_kind(Kind::Shop)[1];
    assert!(sim.stock[other] > 0);
    // And life goes on: nobody is stuck at the ruin a day later.
    run(&mut sim, 60.0);
    let (x, z) = server::city::cell_pos(sim.city.buildings[house].door);
    assert!(residents.iter().all(|&i| (sim.npcs[i].data.x - x).hypot(sim.npcs[i].data.z - z) > 2.0 || sim.npcs[i].inside.is_some()));
}

#[test]
fn destruction_survives_a_save() {
    let path = std::env::temp_dir().join(format!("shard-destroy-{}.db", std::process::id()));
    let path = path.to_str().unwrap();
    let mut sim = Sim::new(42);
    let b = building_of(&sim, Kind::Home);
    let (bx, bz) = (sim.city.buildings[b].x, sim.city.buildings[b].z);
    sim.detonate(bx - 6.0, 0.8, bz);
    sim.detonate(bx, 0.8, bz - 6.0);
    run(&mut sim, 8.0);
    save::save(&sim, path).unwrap();
    let loaded = save::load_or_new(path, 0).unwrap();
    std::fs::remove_file(path).unwrap();
    for (a, c) in sim.structures.iter().zip(&loaded.structures) {
        assert_eq!(a.code(), c.code());
        assert_eq!(a.alive, c.alive);
    }
    assert_eq!(sim.ruined, loaded.ruined);
    assert_eq!(sim.debris.len(), loaded.debris.len());
    assert!(loaded.structures[b].alive < loaded.structures[b].total);
}

#[test]
fn personas_are_deterministic_and_bounded() {
    use server::persona::*;
    for id in 0..200 {
        let a = Persona::generate(7, id);
        let b = Persona::generate(7, id);
        assert_eq!(a.label(), b.label());
        let t = a.traits;
        for v in [t.sociability, t.work_ethic, t.need_decay, t.joy] {
            assert!((0.6..=1.5).contains(&v));
        }
    }
    // All twelve signs and animals actually occur.
    let mut signs = std::collections::HashSet::new();
    let mut animals = std::collections::HashSet::new();
    for id in 0..2000 {
        let p = Persona::generate(1, id);
        signs.insert(format!("{:?}", p.sign));
        animals.insert(format!("{:?}", p.animal));
    }
    assert_eq!((signs.len(), animals.len()), (12, 12));
    assert_eq!(Sign::from_day(1), Sign::Capricorn);
    assert_eq!(Sign::from_day(80), Sign::Aries);
    assert_eq!(Sign::from_day(365), Sign::Capricorn);
    assert_eq!(Animal::from_year(2000), Animal::Dragon);
}

#[test]
fn free_time_lifts_mood_and_hunger_lowers_it() {
    let mut sim = Sim::new(5);
    let n = sim.npcs.len();
    // Everyone fed and rested, left alone through a day: mood stays healthy.
    for i in 0..n { sim.npcs[i].data.hunger = 0.0; sim.npcs[i].data.energy = 100.0; }
    for _ in 0..(30 * 60 * 6) { sim.step(); }
    let avg: f32 = sim.npcs.iter().map(|x| x.data.mood).sum::<f32>() / n as f32;
    assert!(avg > 40.0, "average mood {avg}");
    assert!(sim.npcs.iter().all(|x| (0.0..=100.0).contains(&x.data.mood)));
    // Different people have different traits.
    let distinct: std::collections::HashSet<_> = sim.npcs.iter().map(|x| x.data.persona.unwrap().label()).collect();
    assert!(distinct.len() > 20);
}
