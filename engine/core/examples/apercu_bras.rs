// Aperçu hors carte graphique du bras en vue subjective pendant un coup : les triangles des pièces dessinées (bras, outil),
// projetés à l'écran, écrits dans un fichier que tools/apercu_bras.py peint. Usage : apercu_bras <objet> <geste> <de> <a> <haut> <estoc> <charge> <sortie>
use alw_core::actors::{Anim, Models}; use alw_core::view::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let f = |i: usize| a[i].parse::<f64>().unwrap();
    let md = Models::build(); let held = md.held(&a[1]); let mut an = Anim::default(); an.coup = if f(2) < 0.0 { None } else { Some([f(2), f(3), f(4), f(5), f(6), f(7), 0.0]) };
    let view = look_dir([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]); let vp = mul(&perspective(70f64.to_radians(), 16.0 / 9.0, 0.08), &view);
    let mut o = String::new();
    for d in an.first(&md, &view, held, None, None) { let m = mul(&vp, &d.m); let v0 = d.r.first as usize / 6 * 4; let n = d.r.count as usize / 6 * 4;
        for q in 0..n / 4 { let mut pts = Vec::new(); let mut col = [0u8; 3];
            for k in 0..4 { let i = (v0 + q * 4 + k) * alw_core::mesher::VSIZE; let b = &md.data[i..]; let p: Vec<f32> = (0..3).map(|j| i16::from_le_bytes([b[j * 2], b[j * 2 + 1]]) as f32 / 128.0).collect();
                col = [b[16], b[17], b[18]]; let x = m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12]; let y = m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13]; let w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
                if w <= 0.01 { pts.clear(); break; } pts.push((x / w, y / w, w)); }
            if pts.len() == 4 { o += &format!("{} {} {} {}\n", pts.iter().map(|p| format!("{:.4} {:.4} {:.4}", p.0, p.1, p.2)).collect::<Vec<_>>().join(" "), col[0], col[1], col[2]); } } }
    std::fs::write(&a[8], o).unwrap();
}
