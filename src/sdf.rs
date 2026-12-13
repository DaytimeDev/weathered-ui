// Signed distance field for a rectangle (2D)
pub fn rectangle_sdf(p: [f32; 2], b: [f32; 2]) -> f32 {
    let d = [(p[0].abs() - b[0]), (p[1].abs() - b[1])];
    let max_d = [d[0].max(0.0), d[1].max(0.0)];
    let length = (max_d[0].powi(2) + max_d[1].powi(2)).sqrt();
    let min_d = d[0].max(d[1]).min(0.0);
    length + min_d
}
