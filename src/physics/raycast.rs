use crate::*;


// ─── Raycast ────────────────────────────────────────────────────────────────────────────────────────────────────────────────


//  Circle-circle
pub fn raycast(
    r: f64,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    vx: f64,
    vy: f64,
) -> (f64, f64) {

    //  Handle vertical movement
    if vx == 0.0 {
        let a = 1.0;
        let b = -2.0 * y2;
        let c = (x1 - x2).powi(2) + y2.powi(2) - (2.0 * r).powi(2);
        let (yi1, yi2) = quadratic_eq(a, b, c);

        let y = if (yi1 - y1).abs() < (yi2 - y1).abs() { yi1 } else { yi2 };
        return (x1, y);
    }

    //  Not moving at all
    //  TODO:  implement thtis

    // if vy == 0.0 {
    //     return (x1, y1);
    // }

    //  Solve quadratic equation
    let m = vy / vx;

    let a = m.powi(2) + 1.0;
    let b = (-2.0 * m.powi(2) * x1) + (2.0 * m * y1) - (2.0 * m * y2) - (2.0 * x2);
    let c = (m * x1 - (y1 - y2)).powi(2) + x2.powi(2) - (r * 2.0).powi(2);
    let (xi1, xi2) = quadratic_eq(a, b, c);

    //  Find closest intersection point
    let yi1 = m * (xi1 - x1) + y1;
    let yi2 = m * (xi2 - x1) + y1;

    let dist1 = ( (xi1 - x1).powi(2) + (yi1 - y1).powi(2) ).sqrt();
    let dist2 = ( (xi2 - x1).powi(2) + (yi2 - y1).powi(2) ).sqrt();
    let (x, y) = if dist1 < dist2 { (xi1, yi1) } else { (xi2, yi2) };

    (x, y)
}

