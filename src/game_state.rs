use crate::*;


// ─── Game State ────────────────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct GameState {
    pub players: Vec<Player>,
    pub parameters: Parameters,
}

#[derive(Serialize)]
pub struct Player {
    player_id: u32,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            players: Vec::new(),
            parameters: Parameters::new(),
        }
    }

    pub fn add_player(&mut self) -> u32 {

        let player_id = if let Some(player) = self.players.last() { player.player_id + 1 } else { 1 };

        self.players.push(
            Player {
                player_id,
                x: 300.0,
                y: 300.0,
                vx: 0.0,
                vy: 0.0,
            }
        );

        player_id
    }

    pub fn move_player(&mut self, player_id: u32, action: &str, key: &str) {
        let player: &mut Player = self.players.iter_mut().find(|p| p.player_id == player_id).unwrap();

        const MOVE_STEP: f32 = 10.0;

        let multiplier: f32;

        match action {
            "keydown" => multiplier =  1.0,
            "keyup"   => multiplier = -1.0,
            _ => panic!("tf?")
        }

        match key {
            "w" => player.vy = (player.vy + (MOVE_STEP * multiplier)).clamp(-MOVE_STEP, MOVE_STEP),
            "a" => player.vx = (player.vx - (MOVE_STEP * multiplier)).clamp(-MOVE_STEP, MOVE_STEP),
            "s" => player.vy = (player.vy - (MOVE_STEP * multiplier)).clamp(-MOVE_STEP, MOVE_STEP),
            "d" => player.vx = (player.vx + (MOVE_STEP * multiplier)).clamp(-MOVE_STEP, MOVE_STEP),
            _ => {}
        }

    }
}

