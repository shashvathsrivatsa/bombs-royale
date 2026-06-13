use crate::*;


// ─── Player Update ─────────────────────────────────────────────────────────────────────────────────────────────────────────────

impl GameState {

    pub fn move_player(&mut self, player_id: u64, action: &str, key: &str) {
        let player: &mut Player = self.players.iter_mut().find(|p| p.player_id == player_id).unwrap();
        let move_step = self.parameters.move_step;

        let multiplier: f64;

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
            _ => return
        };

        let (vmx, vmy) = if (player.kx.powi(2) + player.ky.powi(2)) > 1.0 {
            let s2 = 2.0_f64.sqrt();
            (player.kx / s2, player.ky / s2)
        } else {
            (player.kx, player.ky)
        };

        player.vx = move_step * vmx;
        player.vy = move_step * vmy;
    }

    pub fn turn_player(&mut self, player_id: u64, x: f64, y: f64) {
        let player: &mut Player = self.players.iter_mut().find(|p| p.player_id == player_id).unwrap();
        let angle = ( y.atan2(x) * 180.0 / consts::PI + 360.0 ) % 360.0;
        player.heading = angle;
    }

    pub fn tick(&mut self) {
        let dt = self.last_update.elapsed().as_secs_f64();

        //  Compute new positions
        let mut proj_coords_vec: Vec<(f64, f64)> = self.players.iter()
            .map(|player| (player.x + player.vx * dt, player.y + player.vy * dt))
            .collect();

        //  Resolve collisions
        self.collision_layer.resolve_collisions(&mut proj_coords_vec, &self.players, &self.objects);

        //  Apply new positions
        for (player, coords_f) in self.players.iter_mut().zip(proj_coords_vec.iter()) {
            player.x = coords_f.0;
            player.y = coords_f.1;
        }

        self.last_update = Instant::now();
    }
}

