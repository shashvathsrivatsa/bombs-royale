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
    ) -> bool {

        let Shape::Circle(player_radius) = hitbox_map.get(&Entity::Player).unwrap() else { panic!() };

        match other_type {
            //  TODO:  use push out - if player spawns inside of box, move it outward (use that idea to frame how push out works)

            //  Player collision
            Entity::Player => {
                let dist = ( (new_self.0 - other.0).powi(2) + (new_self.1 - other.1).powi(2) ).sqrt();
                if dist < player_radius * 2.0 { true } else { false }
            }

            //  Object colllision
            Entity::Box => {
                let Shape::Square(s) = hitbox_map.get(&Entity::Box).unwrap() else { panic!() };

                let (left, right, bottom, top) = (
                    other.0 - s/2.0 - player_radius,
                    other.0 + s/2.0 + player_radius,
                    other.1 - s/2.0 - player_radius,
                    other.1 + s/2.0 + player_radius,
                );

                if left <= new_self.0 && new_self.0 <= right && bottom <= new_self.1 && new_self.1 <= top {
                    println!("COLLISION WITH OBJ");
                    true
                } else { false}
            }
        }
    }
}

//  TODO:  create engine crate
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

            //  Player collisions
            for j in (i+1)..self.players.len() {
                if self.players[i].collision(new_coords[i], new_coords[j], &Entity::Player, &self.hitbox_map) {
                    [i, j].iter().for_each(|x| new_coords[*x] = (self.players[*x].x, self.players[*x].y));
                };
            }

            //  Object collisions
            for object in &self.objects {
                if self.players[i].collision(new_coords[i], (object.x, object.y), &object.object_type, &self.hitbox_map) {
                    new_coords[i] = (self.players[i].x, self.players[i].y);
                };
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

