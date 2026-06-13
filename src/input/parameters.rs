use crate::*;


// ─── Parameters ────────────────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct Parameters {
    pub move_step: f64,
    pub sprint_multiplier: f64,
    pub tick_rate: u64,
}

impl Parameters {
    pub fn new() -> Self {
        Parameters {
            move_step: 250.0,
            sprint_multiplier: 2.0,
            tick_rate: 16,
        }
    }
}

