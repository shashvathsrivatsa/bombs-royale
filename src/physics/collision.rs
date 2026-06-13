use crate::*;


// ─── Raycast ────────────────────────────────────────────────────────────────────────────────────────────────────────────────


pub struct CollisionLayer {
    hitbox_map: HitboxMap,
}

impl CollisionLayer {
    pub fn new() -> Self {
        CollisionLayer {
            hitbox_map: HitboxMap::new(),
        }
    }

    pub fn resolve_collisions(
        &self,
        proj_coords_vec: &mut Vec<(f64, f64)>,
        players: &[Player],
        objects: &[Object],
    ) {

        for i in 0..players.len() {
            let p = &players[i];

            if p.vx == 0.0 && p.vy == 0.0 { return }

            //  Player collisions
            for j in 0..players.len() {
                if i == j { continue }

                let clipped_coords: (f64, f64) = self.entity_collision(p, proj_coords_vec[i], (players[j].x, players[j].y), &Entity::Player);

                if clipped_coords != proj_coords_vec[i] {
                    proj_coords_vec[i] = clipped_coords;
                    proj_coords_vec[j] = (players[j].x, players[j].y);        //  WARN:  this is fs going to cause problems when both are moving
                }
            }

            //  Object collisions
            for object in objects {
                proj_coords_vec[i] = self.entity_collision(p, proj_coords_vec[i], (object.x, object.y), &object.object_type);
            }
        }

    }


    pub fn entity_collision(
        &self,
        p: &Player,
        proj_coords: (f64, f64),
        other_coords: (f64, f64),
        other_type: &Entity,
    ) -> (f64, f64) {
        let Shape::Circle(r) = self.hitbox_map.get(&Entity::Player) else { panic!() };

        match other_type {

            //  Player-circle
            Entity::Player => {
                let dist = ( (proj_coords.0 - other_coords.0).powi(2) + (proj_coords.1 - other_coords.1).powi(2) ).sqrt();
                if dist < r * 2.0 { return raycast(*r, p.x, p.y, other_coords.0, other_coords.1, p.vx, p.vy); }
            }

            //  Object colllision
            Entity::Box => {
                let Shape::Square(s) = self.hitbox_map.get(&Entity::Box) else { panic!() };

                let (left, right, bottom, top) = (
                    other_coords.0 - s/2.0 - r,
                    other_coords.0 + s/2.0 + r,
                    other_coords.1 - s/2.0 - r,
                    other_coords.1 + s/2.0 + r,
                );

                if left <= proj_coords.0 && proj_coords.0 <= right && bottom <= proj_coords.1 && proj_coords.1 <= top {
                    println!("COLLISION WITH OBJ");
                    // true
                }
            }
        }

        proj_coords

    }
}


