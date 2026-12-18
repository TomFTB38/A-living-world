//! La mélodie d'un morceau, en noms de notes : musique_partition <graine> (ambiance calme)
use alw_core::{audio::Mood, musique::Compositeur};
fn main() {
    let g: u32 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(7); let mut c = Compositeur::new(g);
    for m in [Mood::Calme, Mood::Nuit, Mood::Danger] { let (ev, fin) = c.morceau(m, 0.0);
        let noms = ["do", "do#", "ré", "mib", "mi", "fa", "fa#", "sol", "lab", "la", "sib", "si"];
        let chant: Vec<_> = ev.iter().filter(|e| (e.pan - 0.15).abs() < 1e-3).collect();
        let mut prev = 0.0f32; let mut sauts = [0usize; 13];
        let txt: Vec<String> = chant.iter().map(|e| { let mi = (69.0 + 12.0 * (e.f[0] / 440.0).log2()).round(); if prev > 0.0 { sauts[((mi - prev).abs() as usize).min(12)] += 1; } prev = mi; format!("{}{}({:.1})", noms[(mi as i32).rem_euclid(12) as usize], (mi as i32) / 12 - 1, e.dur) }).collect();
        if let Some(l) = chant.last() { println!("dernière note à {:.1} s sur {:.1}", l.t, fin); }
        println!("{m:?} : {} notes de chant, {:.0} s ; intervalles (demi-tons → nombre) {:?}\n  {}\n", chant.len(), fin, sauts, txt.join(" "));
    }
}
