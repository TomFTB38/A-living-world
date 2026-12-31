// Aperçu : l'outil seul, orienté par une matrice donnée (pour trouver l'axe de sa lame). Usage : apercu_outil <objet> <ry> <rx> <roll> <sortie>
use alw_core::actors::Models; use alw_core::view::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let f = |i: usize| a[i].parse::<f64>().unwrap(); let md = Models::build(); let h = md.held(&a[1]).unwrap();
    let view = look_dir([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]); let vp = mul(&perspective(70f64.to_radians(), 16.0 / 9.0, 0.08), &view); let v = mul(&invert(&view), &trs(0.0, 0.0, 0.0, std::f64::consts::PI, 0.0, 1.0));
    let m = mul(&vp, &mul(&v, &mul(&trs(0.0, 0.0, 1.2, f(2), f(3), 0.4), &roll_z(f(4))))); let mut o = String::new(); let v0 = h.r.first as usize / 6 * 4; let n = h.r.count as usize / 6 * 4;
    for q in 0..n / 4 { let mut pts = Vec::new(); let mut col = [0u8; 3];
        for k in 0..4 { let i = (v0 + q * 4 + k) * alw_core::mesher::VSIZE; let b = &md.data[i..]; let p: Vec<f32> = (0..3).map(|j| i16::from_le_bytes([b[j * 2], b[j * 2 + 1]]) as f32 / 128.0).collect(); col = [b[16], b[17], b[18]];
            let x = m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12]; let y = m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13]; let w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15]; pts.push((x / w, y / w, w)); }
        o += &format!("{} {} {} {}\n", pts.iter().map(|p| format!("{:.4} {:.4} {:.4}", p.0, p.1, p.2)).collect::<Vec<_>>().join(" "), col[0], col[1], col[2]); }
    std::fs::write(&a[5], o).unwrap();
}
