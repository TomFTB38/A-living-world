//! Le Bouclier d'Éther (Aethéria, acte III) : levé au dernier instant, il pare, fait chanceler, rend de l'Éther et ouvre une
//! contre-attaque ; levé trop tôt, il bloque presque tout en buvant l'Éther ; à court d'Éther, il se rompt cinq secondes.
use alw_core::{hostile::{self as h, Ai}, player::*, session::*, stream::*};
const DT: f64 = 1.0 / 60.0;
fn ready(s: &mut Session) { for _ in 0..6000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { return; } std::thread::sleep(std::time::Duration::from_millis(4)); } }
/// Un chef de guerre face à nous, qui frappe de taille dans `left` secondes ; la garde levée `early` secondes avant le coup.
fn duel(ether: f64, left: f64, early: f64) -> Session {
    let seed = alw_core::gen::FLAT | 0x123; let y = alw_core::gen::FLAT_Y as f64 + 1.0;
    let mut s = Session::new(seed, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, y, 0.5]); ready(&mut s); s.third = false; s.hour = 23.5; s.wild.all.clear(); s.horde.foes.clear();
    for _ in 0..30 { s.tick(DT, Input::default(), Actions::default()); } s.horde.foes.clear(); s.vit = [100.0; 3]; s.stamina = 100.0; s.equip[5] = Some(Stack::new("ether_shield", None)); s.player.yaw = 0.0; s.player.pitch = 0.0; s.aeth.ether = ether;
    let p = s.player.p; let i = s.horde.put(h::species("brigand_chef").unwrap(), [p[0], p[1], p[2] + 2.0], std::f64::consts::PI, false);
    { let f = &mut s.horde.foes[i]; f.alert = 1.0; f.seen = Some(p); f.state = Ai::Combat; f.mv = h::MV_TAILLE; f.wind = left; }
    for k in 0..((left + 0.4) / DT) as usize { let t = k as f64 * DT; s.stamina = s.stamina.max(60.0); s.tick(DT, Input::default(), Actions { guard: t >= left - early, ..Default::default() }); }
    s
}

#[test]
fn le_bouclier_d_ether_pare_bloque_et_se_rompt() {
    let s = duel(50.0, 1.0, 0.12); println!("au dernier instant : vie {:.0}, éther {:.1}, notes {:?}", s.vit[0], s.aeth.ether, s.notes);
    assert!(s.notes.iter().any(|n| n.contains("Parade parfaite")) && s.vit[0] >= 99.0 && s.flag("aeth_parade"), "parade parfaite"); assert!(s.aeth.ether > 50.0, "l'Éther revient");
    let s = duel(50.0, 1.0, 0.9); println!("trop tôt : vie {:.0}, éther {:.1}, notes {:?}", s.vit[0], s.aeth.ether, s.notes);
    assert!(!s.notes.iter().any(|n| n.contains("Parade")) && s.vit[0] > 95.0 && s.aeth.ether < 50.0, "bloqué en buvant l'Éther");
    let s = duel(0.5, 1.0, 0.9); println!("à court d'Éther : vie {:.0}, notes {:?}", s.vit[0], s.notes);
    assert!(s.notes.iter().any(|n| n.contains("Surcharge")) && s.vit[0] < 95.0 && s.anim.ether_broken, "il se rompt");
}
