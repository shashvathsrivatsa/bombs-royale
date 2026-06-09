use crate::*;


// ─── Parameters ────────────────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct Parameters {
    pub move_step: f32,
    pub tick_rate: u64,
}

impl Parameters {
    pub fn new() -> Self {
        Parameters {
            move_step: 250.0,
            tick_rate: 16,
        }
    }
}

