pub mod game;
pub use game::*;

pub mod parameters;
pub use parameters::*;

pub mod physics;
pub use physics::*;

pub mod utils;
pub use utils::*;

use axum::{ Router, extract::{ ConnectInfo, State, ws::{ Message, WebSocketUpgrade }}, response::IntoResponse, routing::get };
use tower_http::services::ServeDir;
use tokio::{ sync::{ broadcast, Mutex }, time::{ Duration, interval } };
use futures_util::{ SinkExt, StreamExt };

use std::collections::HashMap;
use std::{f64::consts, sync::Arc};
use std::net::SocketAddr;
use std::time::Instant;

use chrono::Local;
use serde::{ Serialize };



#[tokio::main]
async fn main() {
    let state = GameState::new();
    let tick_rate = state.parameters.tick_rate;
    let state: Arc<Mutex<GameState>> = Arc::new(Mutex::new(state));
    let state_clone = state.clone();

    let (broadcast_tx, _) = broadcast::channel::<String>(64);
    let bc_tx = broadcast_tx.clone();

    //  Broadcast & tick loops
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_millis(tick_rate));
        loop {
            interval.tick().await;
            let mut s = state_clone.lock().await;
            s.tick();

            let msg = serde_json::json!({
                "type": "game-state",
                "state": &*s,
            }).to_string();
            let _ = bc_tx.send(msg);
        }
    });

    let app = Router::new()
        .route("/wsg", get(wsg))
        .route("/ws", get(ws_handler))
        .with_state((state, broadcast_tx))
        .fallback_service(ServeDir::new("client"));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:6767")
        .await
        .unwrap();

    println!("Listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();
}


// ─── Endpoints ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────

async fn wsg() -> &'static str {
    "WAsgood yooooo"
}


// ─── WebSocket ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────

async fn ws_handler(
    ws: WebSocketUpgrade,
    State((state, broadcast_tx)): State<(Arc<Mutex<GameState>>, broadcast::Sender<String>)>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> impl IntoResponse {
    ws.on_upgrade(move |mut socket| async move {

        println!("[{}] Connected    - {}", Local::now().format("%m-%d %H:%M:%S"), addr);

        let mut s = state.lock().await;
        let player_id = s.add_player();
        drop(s);

        let msg = serde_json::json!({
            "type": "player-init",
            "player-id": player_id,
        }).to_string();
        socket.send(Message::Text(msg.into())).await.unwrap();

        let mut broadcast_rx = broadcast_tx.subscribe();
        let (mut sender, mut receiver) = socket.split();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();

        // Send loop
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    Ok(msg) = broadcast_rx.recv() => {
                        if sender.send(Message::Text(msg.into())).await.is_err() { break }
                    }
                    Some(msg) = rx.recv() => {
                        if sender.send(msg).await.is_err() { break }
                    }
                }
            }
        });

        // Receive loop
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {

                    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
                    let msg_type = json["type"].as_str().unwrap();

                    match msg_type {
                        "ping" => tx.send(Message::Text(r#"{"type":"pong"}"#.into())).unwrap(),
                        "keyinput" => {
                            let action = json["action"].as_str().unwrap();
                            let key = json["key"].as_str().unwrap();
                            let mut s = state.lock().await;
                            s.move_player(player_id, action, key);
                        }
                        "mousemove" => {
                            let mut s = state.lock().await;
                            let x = json["x"].as_f64().unwrap();
                            let y = json["y"].as_f64().unwrap();
                            s.turn_player(player_id, x, y);
                        }
                        _ => {}
                    }

                }

                Message::Close(_) => {
                    println!("[{}] Disconnected - {}", Local::now().format("%m-%d %H:%M:%S"), addr);

                    let mut s = state.lock().await;
                    s.remove_player(player_id);

                    break;
                },
                _ => {}
            }
        }
    })
}


