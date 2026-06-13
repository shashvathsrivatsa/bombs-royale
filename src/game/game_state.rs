use crate::*;


// ─── Game State ────────────────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct GameState {
    pub players: Vec<Player>,
    pub objects: Vec<Object>,

    #[serde(skip)]
    pub collision_layer: CollisionLayer,

    #[serde(skip)]
    pub last_update: Instant,
    #[serde(skip)]
    pub parameters: Parameters,
}

#[derive(Serialize)]
pub struct Player {
    pub player_id: u64,
    pub x: f64,
    pub y: f64,
    pub heading: f64,

    #[serde(skip)]
    pub vx: f64,
    #[serde(skip)]
    pub vy: f64,
    #[serde(skip)]
    pub kx: f64,
    #[serde(skip)]
    pub ky: f64,
    #[serde(skip)]
    pub ks: bool,
}

#[derive(Serialize)]
pub struct Object {
    pub object_type: Entity,
    pub object_id: u64,
    pub x: f64,
    pub y: f64
}

impl GameState {
    pub fn new() -> Self {
        let mut state = GameState {
            players: Vec::new(),
            objects: Vec::new(),
            collision_layer: CollisionLayer::new(),
            last_update: Instant::now(),
            parameters: Parameters::new(),
        };

        state.objects.push(Object {
            object_type: Entity::Box,
            object_id: 1,
            x: 600.0,
            y: 300.0,
        });

        state.spawn_dummy_bot(300.0, 600.0, 0.0, 0.0, 0.0);

        state
    }

    pub fn add_player(&mut self) -> u64 {
        let player_id = if let Some(player) = self.players.last() { player.player_id + 1 } else { 1 };
        self.players.push(Player { player_id, x: 300.0, y: 300.0, heading: 90.0, vx: 0.0, vy: 0.0, kx: 0.0, ky: 0.0, ks: false });
        player_id
    }

    pub fn remove_player(&mut self, player_id: u64) {
        self.players.retain(|p| p.player_id != player_id);
    }

    pub fn spawn_dummy_bot(&mut self, x: f64, y: f64, heading: f64, vx: f64, vy: f64) {
        self.players.push(Player { player_id: 0, x, y, heading, vx, vy, kx: 0.0, ky: 0.0, ks: false });
    }

}

