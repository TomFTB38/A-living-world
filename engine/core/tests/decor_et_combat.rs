//! Refonte des sons, phase 6 : les nappes réelles, les bruits du décor, les dernières voix, la musique de combat adaptative.
use alw_core::audio::{intensite_combat, poids_couche, son, Bank, Mood};
use alw_core::musique::Compositeur;

fn bank() -> Bank { Bank::parse(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../game/assets/bank.bin")).unwrap()).expect("banque lisible") }

#[test]
fn les_nappes_reelles_sont_dans_la_banque() {
    let b = bank();
    for n in ["wind", "rain", "rain_toit", "brook", "fall", "waves", "crickets", "tk"] { assert!(b.has_loop(n), "nappe {n} absente"); }
}

#[test]
fn chaque_bruit_du_decor_a_ses_variantes() {
    let b = bank();
    for (j, n) in [("amb_oiseau", 8), ("amb_hibou", 3), ("amb_grenouille", 3), ("amb_goutte", 4), ("amb_tonnerre", 7), ("amb_rafale", 3), ("creature_crow_idle", 3), ("creature_fox_idle", 3),
                   ("creature_dolphin_idle", 3), ("creature_dolphin_pain", 3), ("creature_dolphin_death", 2)] {
        assert!(son(j).is_some(), "{j} absent"); assert!(b.count(j) >= n, "{j} : {} variantes", b.count(j)); assert!(b.quietest(j) > 0.05, "{j} : une variante muette");
    }
}

#[test]
fn l_intensite_suit_le_combat() {
    let seul = intensite_combat(1, false, 1.0, 99.0); let trois = intensite_combat(3, false, 1.0, 99.0);
    assert!(seul < 0.35, "un ennemi seul, vie pleine : tension ({seul})"); assert!(trois > 0.8, "trois ennemis : au plus fort ({trois})");
    assert!(intensite_combat(1, true, 1.0, 99.0) >= 0.75, "un patron"); assert!(intensite_combat(1, false, 0.15, 99.0) > 0.6, "la vie basse relance");
    assert!(intensite_combat(1, false, 1.0, 1.0) > seul, "un coup reçu à l'instant"); assert_eq!(intensite_combat(0, false, 1.0, 99.0), 0.0);
    assert_eq!(poids_couche(0, 0.0), 1.0); assert_eq!(poids_couche(1, 0.1), 0.0); assert_eq!(poids_couche(1, 0.5), 1.0); assert_eq!(poids_couche(2, 0.5), 0.0); assert_eq!(poids_couche(2, 0.9), 1.0);
}

#[test]
fn la_musique_de_combat_a_trois_couches_et_les_autres_une() {
    let mut c = Compositeur::new(42);
    for k in 0..8 {
        let (ev, _) = c.morceau(Mood::Danger, 0.0);
        for couche in 0..3u8 { assert!(ev.iter().any(|e| e.couche == couche), "danger n°{k} : pas de couche {couche}"); }
        let (calme, _) = c.morceau(Mood::Calme, 0.0); assert!(calme.iter().all(|e| e.couche == 0));
        let (nuit, _) = c.morceau(Mood::Nuit, 0.0); assert!(nuit.iter().all(|e| e.couche == 0));
    }
}
