//! Les sauvegardes sûres : une sauvegarde coupée en cours d'écriture est refusée (et non relue à moitié, ce qui faisait
//! perdre inventaire et constructions) ; les anciennes sauvegardes se relisent ; un monde garde les règles de lieux avec
//! lesquelles il est né.
use alw_core::{gen::WorldGen, session::*, stream::Preset};
fn small() -> Session { Session::new(20261104, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 80.0, 0.5]) }

#[test]
fn une_sauvegarde_coupee_est_refusee() {
    let mut s = small(); s.add_item("iron_ingot", 7); let t = s.save_text();
    assert!(t.starts_with("A Living World 2\ngen ") && t.lines().any(|l| l == "fin"), "en-tête, version des lieux, ligne de fin");
    let mut l = small(); l.load_text(&t).unwrap(); assert_eq!(l.count("iron_ingot"), 7, "relue entière");
    for cut in [0.999, 0.9, 0.5, 0.1] { let part = &t[..(t.len() as f64 * cut) as usize]; let mut l = small(); assert_eq!(l.load_text(part), Err("sauvegarde incomplète".to_string()), "coupée à {:.1} %", cut * 100.0); }
    // une ancienne sauvegarde (version 1, sans ligne de fin) se relit toujours
    let mut l = small(); l.load_text("A Living World 1\npalette air stone\nseed 20261104\ninv 0 iron_ingot 3 0\n").unwrap(); assert_eq!(l.count("iron_ingot"), 3);
}

#[test]
fn un_ancien_monde_garde_ses_lieux() {
    let new = WorldGen::new(20261104); let mut old = WorldGen::new(20261104); old.places_v = 1;
    let (n, o) = (new.places_near(0.0, 0.0, 1500.0).len(), old.places_near(0.0, 0.0, 1500.0).len()); println!("lieux à 1 500 m : {o} (règles d'avant), {n} (aujourd'hui)");
    assert!(o > n * 2, "les règles d'avant gardent les lieux d'avant : {o} contre {n}");
    // tout lieu d'aujourd'hui… n'est pas forcément d'hier (les poids ont bougé), mais les deux mondes restent les mêmes ailleurs
    assert_eq!(new.column(123.0, -456.0).h, old.column(123.0, -456.0).h, "le relief ne change pas");
}
