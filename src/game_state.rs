use crate::*;


// ─── Game State ────────────────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct GameState {
    pub players: Vec<Player>,

    #[serde(skip)]
    pub last_update: Instant,
    #[serde(skip)]
    pub parameters: Parameters,
}

#[derive(Serialize)]
pub struct Player {
    player_id: u32,
    x: f32,
    y: f32,
    heading: f32,

    #[serde(skip)]
    vx: f32,
    #[serde(skip)]
    vy: f32,
    #[serde(skip)]
    kx: f32,
    #[serde(skip)]
    ky: f32,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            last_update: Instant::now(),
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
                heading: 90.0,
                vx: 0.0,
                vy: 0.0,
                kx: 0.0,
                ky: 0.0,
            }
        );

        player_id
    }

    pub fn move_player(&mut self, player_id: u32, action: &str, key: &str) {
        let player: &mut Player = self.players.iter_mut().find(|p| p.player_id == player_id).unwrap();
        let move_step = self.parameters.move_step;

        let multiplier: f32;

        match action {
            "keydown" => multiplier =  1.0,
            "keyup"   => multiplier = -1.0,
            _ => return
        };

        match key {
            "w" => player.ky -= 1.0 * multiplier,
            "a" => player.kx -= 1.0 * multiplier,
            "s" => player.ky += 1.0 * multiplier,
            "d" => player.kx += 1.0 * multiplier,
            _ => {}
        };

        let (vmx, vmy) = if (player.kx.powi(2) + player.ky.powi(2)) > 1.0 {
            let s2 = 2.0_f32.sqrt();
            (player.kx / s2, player.ky / s2)
        } else {
            (player.kx, player.ky)
        };

        player.vx = move_step * vmx;
        player.vy = move_step * vmy;
    }

    pub fn turn_player(&mut self, player_id: u32, x: f32, y: f32) {
        let player: &mut Player = self.players.iter_mut().find(|p| p.player_id == player_id).unwrap();
        let angle = ( y.atan2(x) * 180.0 / consts::PI + 360.0 ) % 360.0;
        player.heading = angle;
    }

    pub fn tick(&mut self) {
        let dt = self.last_update.elapsed().as_secs_f32();

        self.players.iter_mut().for_each(|player| {
            player.x += player.vx * dt;
            player.y += player.vy * dt;
        });

        self.last_update = Instant::now();
    }

    pub fn remove_player(&mut self, player_id: u32) {
        self.players.retain(|p| p.player_id != player_id);
    }
}

