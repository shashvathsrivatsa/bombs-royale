use crate::*;


#[derive(Hash, Eq, PartialEq, Serialize)]
pub enum Entity {
    Player,
    Box,
}

#[derive(Serialize)]
pub enum Shape {
    Circle(f64),
    Square(f64),
    Rect((f64, f64)),
}

// ─── Tick ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────

impl Player {
    pub fn collision(
        &self,
        new_self: (f64, f64),
        other: (f64, f64),
        other_type: &Entity,
        hitbox_map: &HashMap<Entity, Shape>
    ) -> (f64, f64) {

        let Shape::Circle(r) = hitbox_map.get(&Entity::Player).unwrap() else { panic!() };

        match other_type {

            //  Player collision
            //  TODO:  handle multi movement collisions - what if both players are moving (spawn a "player" that is moving at a fixed velocity)
            Entity::Player => {
                let dist = ( (new_self.0 - other.0).powi(2) + (new_self.1 - other.1).powi(2) ).sqrt();
                if dist < r * 2.0 {

                    //  Raycast
                    return raycast(*r, self.x, self.y, other.0, other.1, self.vx, self.vy);
                }
            }

            //  Object colllision
            Entity::Box => {
                let Shape::Square(s) = hitbox_map.get(&Entity::Box).unwrap() else { panic!() };

                let (left, right, bottom, top) = (
                    other.0 - s/2.0 - r,
                    other.0 + s/2.0 + r,
                    other.1 - s/2.0 - r,
                    other.1 + s/2.0 + r,
                );

                if left <= new_self.0 && new_self.0 <= right && bottom <= new_self.1 && new_self.1 <= top {
                    println!("COLLISION WITH OBJ");
                    // true
                }
            }
        }

        new_self
    }
}

impl GameState {
    pub fn tick(&mut self) {
        let dt = self.last_update.elapsed().as_secs_f64();

        //  Compute new positions
        let mut new_coords: Vec<(f64, f64)> = self.players.iter()
            .map(|player| {
                (player.x + player.vx * dt, player.y + player.vy * dt)
            })
            .collect();

        //  Resolve collisions
        for i in 0..self.players.len() {
            if self.players[i].vx == 0.0 && self.players[i].vy == 0.0 { continue }

            //  Player collisions
            for j in 0..self.players.len() {
                if i == j { continue }

                let real_coords: (f64, f64) = self.players[i]
                    .collision(
                        new_coords[i],
                        (self.players[j].x, self.players[j].y),
                        &Entity::Player,
                        &self.hitbox_map,
                    );

                if real_coords != new_coords[i] {
                    new_coords[i] = real_coords;
                    new_coords[j] = (self.players[j].x, self.players[j].y);
                }
            }

            //  Object collisions
            for object in &self.objects {
                new_coords[i] = self.players[i].collision(new_coords[i], (object.x, object.y), &object.object_type, &self.hitbox_map);
            }
        }

        //  Apply new positions
        for (player, coords_f) in self.players.iter_mut().zip(new_coords.iter()) {
            player.x = coords_f.0;
            player.y = coords_f.1;
        }

        self.last_update = Instant::now();
    }
}

