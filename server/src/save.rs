//! Single-file SQLite save. Back up a world by copying the file while the server is stopped.
use crate::sim::{NpcData, Sim, Weather};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Serialize, Deserialize)]
struct Meta {
    seed: u64,
    rng: u64,
    minutes: f64,
    weather: Weather,
    weather_left: f32,
    stock: Vec<u32>,
    crates: Vec<[f32; 3]>,
    /// Absent in saves from version 0.1.
    #[serde(default)]
    cars: Vec<[f32; 3]>,
    /// Which cells of each building still stand. Absent before version 0.3.
    #[serde(default)]
    cells: Vec<String>,
    #[serde(default)]
    debris: Vec<[f32; 8]>,
}

fn open(path: &str) -> rusqlite::Result<Connection> {
    let db = Connection::open(path)?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS world (id INTEGER PRIMARY KEY CHECK (id = 1), json TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS npcs (id INTEGER PRIMARY KEY, json TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS bookmarks (name TEXT PRIMARY KEY, person INTEGER NOT NULL);",
    )?;
    Ok(db)
}

pub fn save(sim: &Sim, path: &str) -> Result<(), Box<dyn Error>> {
    let mut db = open(path)?;
    let tx = db.transaction()?;
    let meta = Meta {
        seed: sim.seed,
        rng: sim.rng.0,
        minutes: sim.minutes,
        weather: sim.weather,
        weather_left: sim.weather_left,
        stock: sim.stock.clone(),
        crates: sim.crate_positions(),
        cars: sim.car_poses(),
        cells: sim.structures.iter().map(|s| s.code()).collect(),
        debris: sim.debris_saved(),
    };
    tx.execute("INSERT OR REPLACE INTO world VALUES (1, ?1)", [serde_json::to_string(&meta)?])?;
    for (i, n) in sim.npcs.iter().enumerate() {
        tx.execute("INSERT OR REPLACE INTO npcs VALUES (?1, ?2)", params![i as i64, serde_json::to_string(&n.data)?])?;
    }
    let online = sim.viewers.values().map(|v| (&v.name, &v.person));
    for (name, person) in sim.bookmarks.iter().chain(online) {
        tx.execute("INSERT OR REPLACE INTO bookmarks VALUES (?1, ?2)", params![name, *person as i64])?;
    }
    tx.commit()?;
    Ok(())
}

/// Load the world from `path`, or start a new one with `seed` if there is no save yet.
/// A saved world keeps its own seed.
pub fn load_or_new(path: &str, seed: u64) -> Result<Sim, Box<dyn Error>> {
    let db = open(path)?;
    let meta: Option<String> = db.query_row("SELECT json FROM world WHERE id = 1", [], |r| r.get(0)).optional()?;
    let Some(meta) = meta else { return Ok(Sim::new(seed)) };
    let meta: Meta = serde_json::from_str(&meta)?;
    let mut sim = Sim::new(meta.seed);
    sim.rng.0 = meta.rng;
    sim.minutes = meta.minutes;
    sim.weather = meta.weather;
    sim.weather_left = meta.weather_left;
    sim.stock = meta.stock;
    for (i, p) in meta.crates.into_iter().enumerate() {
        sim.restore_crate(i, p);
    }
    let mut q = db.prepare("SELECT id, json FROM npcs")?;
    for row in q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (i, json) = row?;
        sim.restore_npc(i as usize, serde_json::from_str::<NpcData>(&json)?);
    }
    for (i, p) in meta.cars.into_iter().enumerate() {
        sim.restore_car(i, p);
    }
    sim.restore_destruction(&meta.cells, &meta.debris);
    sim.unstick_from_cars();
    let mut q = db.prepare("SELECT name, person FROM bookmarks")?;
    for row in q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (name, person) = row?;
        sim.bookmarks.insert(name, person as usize);
    }
    Ok(sim)
}
