//! WebSocket front door. One task owns the simulation; sockets talk to it over channels.
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use server::{cars::Controls, save, sim::Sim};
use std::{collections::HashMap, env, time::Duration};
use tokio::sync::{mpsc, oneshot};
use tower_http::services::ServeDir;

const MAX_CLIENTS: usize = 16;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ClientMsg {
    Walk { x: f32, z: f32 },
    Drive { throttle: f32, brake: f32, steer: f32, handbrake: bool },
    Interact,
    Engine,
    Shift,
    Possess { id: usize },
    Charge,
    Inspect { id: usize },
    Speed { value: u32 },
}

enum Command {
    Join(u32, String, mpsc::Sender<String>),
    Msg(u32, ClientMsg),
    Leave(u32),
    Shutdown(oneshot::Sender<()>),
}

#[derive(Clone)]
struct App {
    commands: mpsc::Sender<Command>,
    next_id: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

fn write_save(sim: &Sim, path: &str) {
    match save::save(sim, path) {
        Ok(()) => println!("saved day {} to {path}", sim.day()),
        Err(e) => eprintln!("SAVE FAILED: {e}"),
    }
}

async fn run_world(mut sim: Sim, db: String, mut commands: mpsc::Receiver<Command>) {
    let mut clients: HashMap<u32, mpsc::Sender<String>> = HashMap::new();
    let mut speed = 1u32;
    let mut frame = 0u64;
    let mut timer = tokio::time::interval(Duration::from_secs_f64(1.0 / 30.0));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut autosave = tokio::time::interval(Duration::from_secs(300));
    autosave.tick().await; // the first tick fires immediately

    loop {
        tokio::select! {
            _ = timer.tick() => {
                // Fast-forward runs more whole steps, so everything stays consistent.
                // No fast-forward while someone is at the wheel.
                let effective = if sim.anyone_driving() { 1 } else { speed };
                for _ in 0..effective {
                    sim.step();
                }
                frame += 1;
                if frame % 60 == 0 && !clients.is_empty() {
                    let sync = sim.sync_view().to_string();
                    for tx in clients.values() {
                        let _ = tx.try_send(sync.clone());
                    }
                }
                if frame % 2 == 0 && !clients.is_empty() {
                    let snapshot = sim.snapshot(effective).to_string();
                    for (id, tx) in &clients {
                        // A slow client misses frames; it never stalls the world.
                        let _ = tx.try_send(snapshot.clone());
                        if let Some(you) = sim.you(*id) {
                            let _ = tx.try_send(you.to_string());
                        }
                    }
                }
            }
            _ = autosave.tick() => write_save(&sim, &db),
            Some(command) = commands.recv() => match command {
                Command::Join(id, name, tx) => {
                    if clients.len() >= MAX_CLIENTS {
                        continue; // dropping tx closes the socket
                    }
                    let name = sim.join(id, &name);
                    let welcome = json!({"type": "welcome", "id": id, "name": name, "city": sim.city_view()});
                    let _ = tx.try_send(welcome.to_string());
                    let _ = tx.try_send(sim.sync_view().to_string());
                    clients.insert(id, tx);
                    println!("{name} joined");
                }
                Command::Msg(id, msg) => {
                    let Some(tx) = clients.get(&id) else { continue };
                    let say = |text: String| {
                        let _ = tx.try_send(json!({"type": "event", "text": text}).to_string());
                    };
                    match msg {
                        ClientMsg::Walk { x, z } => sim.walk(id, x, z),
                        ClientMsg::Drive { throttle, brake, steer, handbrake } => {
                            sim.drive(id, Controls { throttle, brake, steer, handbrake })
                        }
                        ClientMsg::Interact => say(sim.interact(id)),
                        ClientMsg::Engine => say(sim.engine(id)),
                        ClientMsg::Shift => say(sim.shift(id)),
                        ClientMsg::Possess { id: person } => say(sim.possess(id, person)),
                        ClientMsg::Charge => say(sim.place_charge(id)),
                        ClientMsg::Inspect { id: npc } => {
                            if let Some(view) = sim.inspect(npc) {
                                let _ = tx.try_send(view.to_string());
                            }
                        }
                        ClientMsg::Speed { value } => speed = value.clamp(1, 16),
                    }
                }
                Command::Leave(id) => {
                    clients.remove(&id);
                    sim.leave(id);
                }
                Command::Shutdown(done) => {
                    write_save(&sim, &db);
                    let _ = done.send(());
                    return;
                }
            }
        }
    }
}

/// Reject web pages on other sites trying to connect to a locally running shard.
fn origin_ok(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return true; // not a browser
    };
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    let origin_host = origin.split("://").nth(1).unwrap_or("");
    origin_host == host || origin_host == "localhost:5173" || origin_host == "127.0.0.1:5173"
}

async fn ws(
    upgrade: WebSocketUpgrade,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    State(app): State<App>,
) -> Response {
    if !origin_ok(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let name = query.get("name").cloned().unwrap_or_default();
    upgrade.max_message_size(1024).on_upgrade(move |socket| client(socket, name, app))
}

async fn client(socket: WebSocket, name: String, app: App) {
    let id = app.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (tx, mut rx) = mpsc::channel::<String>(32);
    if app.commands.send(Command::Join(id, name, tx)).await.is_err() {
        return;
    }
    let (mut sink, mut stream) = socket.split();
    let writer = tokio::spawn(async move {
        while let Some(text) = rx.recv().await {
            if sink.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
        let _ = sink.close().await;
    });
    while let Some(Ok(message)) = stream.next().await {
        if let Message::Text(text) = message {
            if let Ok(msg) = serde_json::from_str::<ClientMsg>(&text) {
                let _ = app.commands.send(Command::Msg(id, msg)).await;
            }
        }
    }
    let _ = app.commands.send(Command::Leave(id)).await;
    writer.abort();
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let var = |key: &str, default: &str| env::var(key).unwrap_or_else(|_| default.to_string());
    let bind = var("BIND", "127.0.0.1:3000");
    let db = var("SAVE", "shard.db");
    let seed: u64 = var("SEED", "1997").parse()?;
    let web = var("WEB", concat!(env!("CARGO_MANIFEST_DIR"), "/../client/dist"));

    let models = var("MODELS", concat!(env!("CARGO_MANIFEST_DIR"), "/../models"));
    let sim = save::load_or_new(&db, seed)?;
    println!("world: seed {}, day {}", sim.seed, sim.day());
    let listener = tokio::net::TcpListener::bind(&bind).await?;

    let (commands, rx) = mpsc::channel(256);
    tokio::spawn(run_world(sim, db, rx));
    let app = App { commands: commands.clone(), next_id: Default::default() };
    let router = Router::new().route("/ws", get(ws)).nest_service("/models", ServeDir::new(models)).fallback_service(ServeDir::new(web)).with_state(app);

    println!("open http://{bind}  (Ctrl+C saves and quits)");
    tokio::select! {
        result = async { axum::serve(listener, router).await } => result?,
        _ = tokio::signal::ctrl_c() => {
            let (done, wait) = oneshot::channel();
            let _ = commands.send(Command::Shutdown(done)).await;
            let _ = wait.await;
        }
    }
    Ok(())
}
