//! Refonte des sons, créatures : les vraies prises (VoxeLibre, 0 A.D.) rangées dans la banque, et les événements qui les jouent.
use alw_core::audio::son;
use alw_core::hostile::{bestiary, voix_espece};
use alw_core::wild::{evenement, nom_voix, Ev, Kind, Voix, Wild};

const ANIMAUX: [Kind; 12] = [Kind::Wolf, Kind::Bear, Kind::Boar, Kind::Pig, Kind::Cow, Kind::Sheep, Kind::Horse, Kind::Chicken, Kind::Camel, Kind::Ibex, Kind::Hare, Kind::Bat];

#[test]
fn chaque_animal_a_ses_voix_dans_la_banque() {
    for k in ANIMAUX {
        let n = nom_voix(k); assert!(!n.is_empty(), "{k:?}");
        // la mort, toujours ; le cri d'ambiance pour qui en pousse (le lièvre est muet, il ne crie que touché)
        assert!(son(&format!("creature_{n}_death")).is_some(), "{n} : pas de cri de mort");
        if k != Kind::Hare { assert!(son(&format!("creature_{n}_idle")).is_some() || son(&format!("creature_{n}_special")).is_some(), "{n} : pas de cri d'ambiance"); }
        if k != Kind::Camel { assert!(son(&format!("creature_{n}_pain")).is_some(), "{n} : pas de cri de douleur"); }
    }
    for k in [Kind::Bear, Kind::Boar] { for e in ["alert", "attack"] { assert!(son(&format!("creature_{}_{e}", nom_voix(k))).is_some(), "{k:?} {e}"); } }
}

#[test]
fn chaque_ennemi_qui_a_une_voix_la_trouve() {
    let mut avec = 0;
    for s in &bestiary().species {
        let v = voix_espece(s); if v.is_empty() { continue; } avec += 1;
        assert!(son(&format!("creature_{v}_death")).is_some() || son(&format!("creature_{v}_pain")).is_some(), "{} ({v}) : ni douleur ni mort", s.id);
    }
    assert!(avec >= 15, "trop peu d'ennemis ont une voix : {avec}");
    let sp = |id: &str| &bestiary().species[alw_core::hostile::species(id).unwrap()];
    assert_eq!(voix_espece(sp("rodeur")), "rodeur"); assert_eq!(voix_espece(sp("brigand")), "brigand"); assert_eq!(voix_espece(sp("brigand_cavalier")), "brigand");
    assert_eq!(voix_espece(sp("araignee")), "araignee"); assert_eq!(voix_espece(sp("golem")), "golem"); assert_eq!(voix_espece(sp("automate")), "", "les automates gardent leurs bruits de métal");
}

#[test]
fn frappe_un_animal_il_crie_puis_meurt_en_criant() {
    let mut w = Wild::new(7);
    for k in [Kind::Cow, Kind::Sheep, Kind::Bear, Kind::Hare] {
        w.all.clear(); w.ev.clear(); w.put(k, [0.0, 10.0, 0.0], 0.0, false); w.all[0].hp = 10.0;
        let _ = w.strike(0, 1.0, [2.0, 10.0, 0.0]);
        assert!(w.ev.iter().any(|e| matches!(e, Ev::Voix(_, kk, Voix::Douleur) if *kk == k)), "{k:?} touché : pas de cri");
        let _ = w.strike(0, 99.0, [2.0, 10.0, 0.0]);
        assert!(w.ev.iter().any(|e| matches!(e, Ev::Voix(_, kk, Voix::Mort) if *kk == k)), "{k:?} tué : pas de cri de mort");
    }
    assert_eq!(evenement(Voix::Appel), "idle"); assert_eq!(evenement(Voix::Alerte), "alert");
}

#[test]
fn la_banque_range_les_jeux_de_creatures() {
    let n = alw_core::banque_sets::SONS.iter().filter(|j| j.starts_with("creature_")).count();
    assert!(n >= 60, "{n} jeux de créatures seulement");
}

#[test]
fn le_combat_a_tous_ses_jeux() {
    // phase 5 : les vraies prises ont remplacé la synthèse sous les mêmes noms ; aucun jeu ne doit manquer
    for c in ["leger", "moyen", "lourd", "lance"] { for f in ["", "_fort"] { assert!(son(&format!("cbt_swing_{c}{f}")).is_some(), "cbt_swing_{c}{f}"); } }
    for cible in ["chair", "armure", "bois", "pierre", "os", "metal", "ether"] { for a in ["tranchant", "contondant"] { assert!(son(&format!("cbt_hit_{cible}_{a}")).is_some(), "{cible} {a}"); } }
    for j in ["cbt_swing_main", "cbt_riposte", "cbt_bloc_bois", "cbt_bloc_fer", "cbt_bloc_acier", "cbt_bloque", "cbt_garde_brisee", "cbt_parade_parfaite", "cbt_arc_tendre", "cbt_arc_decoche",
              "cbt_fleche_bois", "cbt_fleche_pierre", "cbt_fleche_terre", "cbt_fleche_chair", "cbt_arme_casse", "joueur_touche_coup", "joueur_touche_lame"] { assert!(son(j).is_some(), "{j}"); }
}
