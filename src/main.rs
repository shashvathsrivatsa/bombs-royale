pub mod game_state;
pub use game_state::*;

pub mod parameters;
pub use parameters::*;

use axum::{ Router, extract::{ ConnectInfo, State, ws::{ Message, WebSocketUpgrade }}, response::IntoResponse, routing::get };
use tower_http::services::ServeDir;
use tokio::{ sync::Mutex, time::{ Duration, interval } };
use futures_util::{ SinkExt, StreamExt };

use std::sync::Arc;
use std::net::SocketAddr;
use std::time::Instant;

use chrono::Local;
use serde::{ Serialize };



#[tokio::main]
async fn main() {
    let state = GameState::new();
    let tick_rate = state.parameters.tick_rate;
    let state: Arc<Mutex<GameState>> = Arc::new(Mutex::new(state));
    let state_tick = state.clone();

    // Tick loop
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_millis(tick_rate));
        loop {
            interval.tick().await;
            let mut s = state_tick.lock().await;
            s.tick();
        }
    });

    let app = Router::new()
        .route("/wsg", get(wsg))
        .route("/ws", get(ws_handler))
        .with_state(state)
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
    State(state): State<Arc<Mutex<GameState>>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> impl IntoResponse {
    ws.on_upgrade(move |mut socket| async move {

        let mut s = state.lock().await;
        let player_id = s.add_player();
        let tick_rate = s.parameters.tick_rate;
        drop(s);

        let msg = serde_json::json!({
            "type": "player-init",
            "player-id": player_id,
        });
        socket.send(Message::Text(msg.to_string().into())).await.unwrap();

        println!("[{}] Connected    - {}", Local::now().format("%Y-%m-%d %H:%M:%S"), addr);
        let (mut sender, mut receiver) = socket.split();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
        let state_send = state.clone();


        // Send loop
        // TODO:  broadcast to every client instead of to every ws
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_millis(tick_rate));
            loop {
                tokio::select! {
                    _ = interval.tick() => {
                        let s = state_send.lock().await;
                        let msg = serde_json::json!({
                            "type": "game-state",
                            "state": &*s,
                        });
                        if sender.send(Message::Text(msg.to_string().into())).await.is_err() { break }
                        drop(s);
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
                        "playerinput" => {
                            let action = json["action"].as_str().unwrap();
                            let key = json["key"].as_str().unwrap();
                            let mut s = state.lock().await;
                            s.move_player(player_id, action, key);
                        }
                        _ => {}
                    }

                }

                Message::Close(_) => {
                    println!("[{}] Disconnected - {}", Local::now().format("%Y-%m-%d %H:%M:%S"), addr);

                    let mut s = state.lock().await;
                    s.remove_player(player_id);

                    break;
                },
                _ => {}
            }
        }
    })
}


