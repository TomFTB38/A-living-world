//! Les créatures ne font plus la toupie : une bête dont le pas est barré tourne une fois vers le passage libre (et non d'un
//! grand angle à chaque image), se dégage d'un recoin, s'arrête si elle est enfermée ; aucune ne naît ni ne reste perchée
//! dans un arbre. Le relevé sur un vrai monde (huit lieux, jour et nuit) est `cargo run --release --example toupie`.
use alw_core::{blocks::B, hostile::{self as h, Ai, Ctx, Horde}, player::Voxels, wild::{Kind, Wild}};
const DT: f64 = 1.0 / 30.0;
/// Sol de pierre à y = 10 (les pieds à 11). Un arbre en (8, 8) : tronc de 11 à 15, couronne de feuilles de 13 à 16.
/// Un puits : des murs de 3 de haut tout autour des cases x de 0, z de 0 à 1 (une bête n'en sort pas).
struct Land;
impl Voxels for Land { fn get(&self, x: i32, y: i32, z: i32) -> Option<u16> {
    if y <= 10 { return Some(B::STONE); }
    if x == 8 && z == 8 && y <= 15 { return Some(B::OAK_LOG); }
    if (x - 8).abs() <= 2 && (z - 8).abs() <= 2 && (13..=16).contains(&y) { return Some(B::OAK_LEAVES); }
    if x == -6 && (-3..=3).contains(&z) && y == 11 { return Some(alw_core::blocks::by_name("fence").unwrap()); } // une clôture
    let wall = (x == -1 || x == 1) && (-1..=2).contains(&z) || (z == 2 || z == -1) && (-1..=1).contains(&x); if wall && y <= 13 { return Some(B::STONE); }
    Some(0)
} }
fn ctx<'a>(feet: [f64; 3], light: &'a dyn Fn(i32, i32, i32) -> u8, protect: &'a dyn Fn(f64, f64) -> bool) -> Ctx<'a> {
    Ctx { eye: [feet[0], feet[1] + 1.6, feet[2]], feet, look: [0.0, 0.0, 1.0], noise: 0.0, lit: false, crouch: false, alive: true, night: 1.0, danger: 2, can_spawn: false, light, protect, main_biome: 0, cave: 0.0, under: None }
}
fn wrap(mut a: f64) -> f64 { while a > std::f64::consts::PI { a -= std::f64::consts::TAU; } while a < -std::f64::consts::PI { a += std::f64::consts::TAU; } a }
const FAR: [f64; 3] = [0.5, 11.0, -60.5];

#[test]
fn une_creature_enfermee_ne_tourne_pas_sur_elle_meme() {
    let (light, protect) = (|_: i32, _: i32, _: i32| 0u8, |_: f64, _: f64| false);
    for id in ["rodeur", "brigand", "archer"] {
        let mut hd = Horde::new(7); let i = hd.put(h::species(id).unwrap(), [0.5, 11.0, 1.2], 0.0, false); hd.foes[i].state = Ai::Patrouille; // face au mur du fond
        let (mut rot, mut snaps, mut last) = (0.0, 0, hd.foes[i].yaw);
        for _ in 0..(15.0 / DT) as usize { hd.update(DT, &Land, &ctx(FAR, &light, &protect)); let f = &hd.foes[0]; let d = wrap(f.yaw - last); rot += d.abs(); if d.abs() > 0.5 { snaps += 1; } last = f.yaw; }
        let f = &hd.foes[0]; println!("{id} : {:.1} rad en 15 s, {snaps} virages brusques, en {:?}", rot, f.p);
        assert!(rot / 15.0 < 1.0 && snaps <= 8, "{id} tourne sur lui-même : {rot:.1} rad en 15 s, {snaps} virages brusques");
    }
}

#[test]
fn une_creature_perchee_dans_un_arbre_en_redescend() {
    let (light, protect) = (|_: i32, _: i32, _: i32| 0u8, |_: f64, _: f64| false);
    let mut hd = Horde::new(8); hd.put(h::species("brigand").unwrap(), [7.5, 17.0, 7.5], 0.0, false); hd.update(DT, &Land, &ctx(FAR, &light, &protect));
    assert!((hd.foes[0].p[1] - 11.0).abs() < 0.01, "le brigand est resté sur la cime : {:?}", hd.foes[0].p);
    let mut wd = Wild::new(3); wd.put(Kind::Cow, [9.5, 17.0, 6.5], 0.0, false); wd.put(Kind::Fox, [7.5, 17.0, 9.5], 0.0, false);
    wd.update(DT, &Land, FAR, 1.0, 0.0, 0.0, 0.0, false, [0.0; 6], 0.0);
    for c in &wd.all { assert!((c.p[1] - 11.0).abs() < 0.01, "{:?} est resté sur la cime : {:?}", c.kind, c.p); }
    // une bête posée sur une clôture est reposée à côté
    let mut wd = Wild::new(4); wd.put(Kind::Sheep, [-5.5, 12.0, 0.5], 0.0, false); wd.update(DT, &Land, FAR, 1.0, 0.0, 0.0, 0.0, false, [0.0; 6], 0.0);
    let c = &wd.all[0]; assert!((c.p[1] - 11.0).abs() < 0.01 && c.p[0].floor() as i32 != -6, "le mouton est resté sur la clôture : {:?}", c.p);
}

#[test]
fn une_bete_effrayee_mais_enfermee_ne_fait_pas_la_toupie() {
    for k in [Kind::Cow, Kind::Sheep, Kind::Fox, Kind::Hare, Kind::Boar] {
        let mut wd = Wild::new(5); wd.put(k, [0.5, 11.0, 1.2], 0.0, false); wd.scare([0.5, 11.0, -6.0], 20.0); // effrayée par le sud : elle voudrait fuir, mais le puits la retient
        let (mut rot, mut snaps, mut last) = (0.0, 0, wd.all[0].yaw);
        for _ in 0..(6.0 / DT) as usize { wd.update(DT, &Land, FAR, 1.0, 0.0, 0.0, 0.0, false, [0.0; 6], 0.0); let c = &wd.all[0]; let d = wrap(c.yaw - last); rot += d.abs(); if d.abs() > 0.5 { snaps += 1; } last = c.yaw; }
        let out = (wd.all[0].p[0] - 0.5).hypot(wd.all[0].p[2] - 1.2); println!("{k:?} : {rot:.1} rad en 6 s, {snaps} virages brusques, sortie à {out:.1} m");
        assert!(rot / 6.0 < 1.5 && snaps <= 6, "{k:?} fait la toupie : {rot:.1} rad en 6 s, {snaps} virages brusques, à {out:.1} m");
    }
}
