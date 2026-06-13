


// ─── Utils ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────

pub fn quadratic_eq(a: f64, b: f64, c: f64) -> (f64, f64){
    let discriminant = b.powi(2) - 4.0 * a * c;
    if discriminant < 0.0 { panic!("unreal.") }

    let s1 = (-b + discriminant.sqrt()) / (2.0 * a);
    let s2 = (-b - discriminant.sqrt()) / (2.0 * a);

    (s1, s2)
}

