//! Une sauvegarde coupée en plein milieu (coupure de courant pendant l'écriture) : que relit-on ?
use alw_core::{session::*, stream::Preset};
fn main() {
    let mut s = Session::new(20261104, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 80.0, 0.5]);
    for _ in 0..3000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { break; } std::thread::sleep(std::time::Duration::from_millis(3)); }
    for k in 0..200 { s.world.edit(k % 20, 90 + k / 20, 3, 1); } s.add_item("iron_ingot", 7);
    let t = s.save_text(); println!("sauvegarde : {} octets, {} lignes", t.len(), t.lines().count());
    for cut in [1.0, 0.999, 0.9, 0.5, 0.1] { let part = &t[..(t.len() as f64 * cut) as usize]; let mut l = Session::new(20261104, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 80.0, 0.5]);
        let r = l.load_text(part); println!("coupée à {:.0} % : {:?}, lingots {}", cut * 100.0, r.as_ref().map(|_| "acceptée sans erreur"), l.count("iron_ingot")); }
}
