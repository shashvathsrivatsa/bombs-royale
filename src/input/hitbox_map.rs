use crate::*;


// ─── Hitbox Map ────────────────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Hash, Eq, PartialEq, Serialize)]
pub enum Entity {
    Player,
    Box,        //  TODO:  GIVE BOX ITSELF A PARAMETER - NEED TO HAVE MULTI SIZED BOXES
}

#[derive(Serialize)]
pub enum Shape {
    Circle(f64),
    Square(f64),
    Rect((f64, f64)),
}

pub struct HitboxMap(pub HashMap<Entity, Shape>);

impl HitboxMap {
    pub fn new() -> Self {
        HitboxMap(HashMap::from([
            (Entity::Player, Shape::Circle(26.0)),
            (Entity::Box, Shape::Square(150.0)),
        ]))
    }

    pub fn get(&self, entity: &Entity) -> &Shape {
        self.0.get(entity).unwrap()
    }
}

