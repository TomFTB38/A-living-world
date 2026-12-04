//! Le plan du laboratoire des Terres corrompues, tranche par tranche (outil de contrôle) : # plein, . vide, ~ hors chargé.
use alw_core::player::Voxels;
fn main() {
    let mut s = alw_core::session::Session::new(7, &alw_core::stream::Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 90.0, 0.5]);
    s.command("/aetheria"); let (r, y, h) = alw_core::aetheria::labo().unwrap(); let c = alw_core::aetheria::world([(r[0] + r[2]) / 2, y, (r[1] + r[3]) / 2]);
    s.player.p = [c[0] as f64 + 0.5, y as f64 + 30.0, c[2] as f64 + 0.5];
    for _ in 0..8000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { break; } std::thread::sleep(std::time::Duration::from_millis(2)); }
    println!("labo {r:?} sol {y} haut {h}");
    for yy in (y + 4..y + 12).step_by(1) { println!("y = {yy} (x de {} à {}, z de haut en bas)", r[0] - 4, r[2] + 6);
        for w in (r[1] - 3..=r[3] + 3).rev() { let mut l = String::new(); for u in r[0] - 4..=r[2] + 6 { let p = alw_core::aetheria::world([u, yy, w]);
            l.push(match s.world.get(p[0], p[1], p[2]) { None => '~', Some(0) => '.', Some(b) if alw_core::blocks::is_solid(b) => '#', Some(_) => ',' }); } println!("{l}"); } }
}
