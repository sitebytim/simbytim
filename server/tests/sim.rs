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

fn put_at(sim: &mut Sim, id: u32, name: &str, building: usize) {
    let (x, z) = cell_pos(sim.city.buildings[building].door);
    sim.leave(id);
    let mut data = sim.offline.remove(name).unwrap_or_default();
    (data.x, data.z) = (x, z);
    sim.offline.insert(name.into(), data);
    sim.join(id, name);
}

#[test]
fn delivery_pays_and_food_costs() {
    let mut sim = Sim::new(5);
    sim.join(1, "Tim");
    let depot = sim.city.of_kind(Kind::Depot)[0];
    put_at(&mut sim, 1, "Tim", depot);
    sim.interact(1);
    let target = sim.players[&1].data.delivery.expect("no parcel");
    put_at(&mut sim, 1, "Tim", target);
    sim.interact(1);
    assert_eq!(sim.players[&1].data.wallet, 50.0 + DELIVERY_PAY);
    let shop = sim.city.of_kind(Kind::Shop)[0];
    put_at(&mut sim, 1, "Tim", shop);
    let stock = sim.stock[shop];
    sim.interact(1);
    assert_eq!(sim.players[&1].data.wallet, 50.0 + DELIVERY_PAY - FOOD_PRICE);
    assert_eq!(sim.stock[shop], stock - 1);
}

#[test]
fn clients_cannot_speed_hack() {
    let mut sim = Sim::new(5);
    sim.join(1, "a");
    let x0 = sim.players[&1].data.x;
    sim.input(1, 1000.0, 0.0);
    for _ in 0..30 {
        sim.step();
    }
    assert!((sim.players[&1].data.x - x0).abs() <= 6.2);
}

#[test]
fn save_and_load() {
    let path = std::env::temp_dir().join(format!("shard-test-{}.db", std::process::id()));
    let path = path.to_str().unwrap();
    let mut sim = Sim::new(42);
    sim.join(1, "Tim");
    for _ in 0..3000 {
        sim.step();
    }
    sim.players.get_mut(&1).unwrap().data.wallet = 123.0;
    save::save(&sim, path).unwrap();
    let loaded = save::load_or_new(path, 0).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(loaded.seed, 42);
    assert_eq!(loaded.minutes, sim.minutes);
    assert_eq!(loaded.stock, sim.stock);
    assert_eq!(loaded.offline["Tim"].wallet, 123.0);
    for (a, b) in loaded.npcs.iter().zip(&sim.npcs) {
        assert_eq!(a.data.name, b.data.name);
        assert_eq!(a.data.meals, b.data.meals);
    }
}
