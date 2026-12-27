//! Particules : un bloc qui cède projette des éclats de sa couleur qui retombent et se posent ; un feu de camp fume et
//! crache des braises, un feu éteint non ; une gerbe d'eau retombe et disparaît ; il n'y en a jamais plus que la limite.
use alw_core::blocks::{by_name, Id};
use alw_core::particules::{Particules, Sorte, FLOATS, MAX};
use alw_core::player::Voxels;
use std::collections::HashMap;
/// Un sol plat de pierre à y = 0, et quelques blocs posés au-dessus.
struct Monde(HashMap<[i32; 3], Id>);
impl Voxels for Monde { fn get(&self, x: i32, y: i32, z: i32) -> Option<Id> { Some(if y < 0 { by_name("stone").unwrap() } else { *self.0.get(&[x, y, z]).unwrap_or(&0) }) } }
#[test]
fn un_bloc_qui_cede_projette_des_eclats_qui_retombent_et_se_posent() {
    let w = Monde(HashMap::new()); let mut p = Particules::new(); let pierre = by_name("stone").unwrap();
    p.eclats([0, 0, 0], pierre, 16); assert_eq!(p.toutes.len(), 16);
    let c = alw_core::mesher::far_albedo(pierre, 0); assert!(p.toutes.iter().all(|q| q.sorte == Sorte::Eclat && (q.couleur[0] as f64 - c[0]).abs() < 0.2), "de la couleur de la pierre");
    for _ in 0..12 { p.avance(&w, 1.0 / 60.0, 0.0); } assert!(p.toutes.iter().any(|q| q.p[1] > 1.0), "ils sautent");
    for _ in 0..30 { p.avance(&w, 1.0 / 60.0, 0.0); }
    assert!(!p.toutes.is_empty() && p.toutes.iter().all(|q| q.p[1] > -0.05), "aucun ne traverse le sol : {:?}", p.toutes.iter().map(|q| q.p[1]).fold(9.0, f64::min));
    for _ in 0..120 { p.avance(&w, 1.0 / 60.0, 0.0); } assert!(p.toutes.is_empty(), "ils disparaissent après un moment");
}
#[test]
fn un_feu_de_camp_fume_et_crache_des_braises_un_feu_eteint_non() {
    for (nom, attendu) in [("campfire", true), ("campfire_out", false)] {
        let mut m = HashMap::new(); for x in -2..=2 { for z in -2..=2 { m.insert([x, 0, z], by_name(nom).unwrap()); } } let w = Monde(m);
        let mut p = Particules::new(); for _ in 0..300 { p.ambiance(&w, [0.0, 1.0, 0.0], 1.0 / 60.0, 0.3, 1.0); p.avance(&w, 1.0 / 60.0, 0.3); }
        let fumee = p.toutes.iter().filter(|q| q.sorte == Sorte::Fumee).count(); let braises = p.toutes.iter().filter(|q| q.sorte == Sorte::Braise).count();
        assert_eq!(fumee > 0 && braises > 0, attendu, "{nom} : fumée {fumee}, braises {braises}");
        if attendu { assert!(p.toutes.iter().filter(|q| q.sorte == Sorte::Fumee).any(|q| q.p[1] > 2.5), "la fumée monte"); }
    }
}
#[test]
fn une_gerbe_d_eau_retombe_et_la_limite_tient() {
    let w = Monde(HashMap::new()); let mut p = Particules::new(); p.gerbe([0.5, 0.0, 0.5], 1.0); let n = p.toutes.len(); assert!(n >= 20);
    for _ in 0..90 { p.avance(&w, 1.0 / 60.0, 0.0); } assert!(p.toutes.is_empty(), "les gouttes disparaissent en touchant le sol");
    for _ in 0..400 { p.eclats([0, 3, 0], by_name("dirt").unwrap(), 16); } assert_eq!(p.toutes.len(), MAX);
    let d = p.donnees([0.0, 3.0, 0.0], 64.0); assert_eq!(d.len(), MAX * FLOATS); assert!(d.chunks(FLOATS).all(|q| q[7] > 0.0 && q[3] > 0.0));
}
