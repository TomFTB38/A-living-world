use alw_core::session::*; use alw_core::stream::Preset; use alw_core::player::Input;
fn main() { let mut s = Session::new(20261104, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 90.0, 0.5]);
    for _ in 0..3000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { break; } std::thread::sleep(std::time::Duration::from_millis(3)); }
    s.command("/aetheria"); let _ = s.camp_do("place naelia"); let r = alw_core::aetheria::world(alw_core::aetheria::refuge()); s.player.p = [r[0] as f64 + 3.5, r[1] as f64, r[2] as f64 + 3.5];
    for _ in 0..30 { s.tick(1.0 / 30.0, Input::default(), Actions::default()); }
    println!("naelia {:?} ; joueur {:?}", s.npc("naelia"), s.player.p);
    let md = alw_core::actors::Models::build(); let d = s.draws(&md, &[0.0; 16]); let me = s.player.p;
    println!("{} dessins ; près de Naelia : {}", d.len(), d.iter().filter(|x| s.npc("naelia").is_some_and(|e| ((x.m[12] as f64 - e[0]).powi(2) + (x.m[14] as f64 - e[2]).powi(2)).sqrt() < 1.0)).count()); let _ = me; }
