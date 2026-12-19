//! Refonte des sons (prototype de la phase 1) : chaque bloc a sa matière sonore, les banques existent et ne sont pas muettes,
//! les pas suivent l'allure, les voix se placent dans l'espace, les boucles tournent sans se taire.
use alw_core::audio::*;
use alw_core::blocks::BLOCKS;
use std::sync::mpsc::channel;
fn bank() -> Bank { Bank::parse(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../game/assets/bank.bin")).unwrap()).expect("banque lisible") }
#[test]
fn chaque_bloc_a_sa_matiere_sonore() {
    let sans: Vec<&str> = BLOCKS.iter().filter(|b| b.name != "air" && matiere(b.name).is_empty()).map(|b| b.name).collect();
    assert!(sans.is_empty(), "{} blocs sans matière sonore : {:?}", sans.len(), &sans[..sans.len().min(10)]);
    assert_eq!(matiere("grass"), "herbe"); assert_eq!(matiere("planks"), "plancher");
    assert_eq!(matiere("stone"), "pierre"); assert_eq!(matiere("iron_block"), "fer"); assert_eq!(matiere("aether_marble"), "aether");
}
#[test]
fn les_banques_du_prototype_existent_et_sonnent() {
    let b = bank();
    for m in AVEC_BANQUE { for (e, min) in [(0, 12), (1, 8), (2, 6), (3, 4), (4, 8), (5, 5), (6, 5)] {
        let s = jeu(m, e).unwrap(); assert!(b.count(s) >= min, "{s} : {} fichiers, il en faut {min}", b.count(s)); assert!(b.quietest(s) > 0.02, "{s} : un fichier presque muet");
    } }
    for s in ["creature_wolf_idle", "creature_wolf_alert", "creature_wolf_attack", "creature_wolf_pain", "creature_wolf_death", "creature_wolf_move", "creature_wolf_special",
        "creature_golem_idle", "creature_golem_alert", "creature_golem_attack", "creature_golem_attack_impact", "creature_golem_pain", "creature_golem_death", "creature_golem_move", "creature_golem_special",
        "power_ether_telekinesis_activate", "power_ether_telekinesis_release", "power_ether_telekinesis_impact", "power_ether_telekinesis_end", "power_ether_telekinesis_fail", "mat_plancher_grincement"] {
        assert!(b.count(s) >= 2, "{s} manque"); assert!(b.quietest(s) > 0.02, "{s} : muet");
    }
    assert!(b.has_loop("foret_jour") && b.has_loop("tk"));
    // les anciens sons restent (rien n'est retiré avant validation)
    for s in ["stepgrass", "stepstone", "plank", "metal", "crumble", "creak"] { assert!(b.has(s), "ancien jeu {s} retiré"); }
}
#[test]
fn les_pas_suivent_la_matiere_et_l_allure() {
    let (tx, rx) = channel(); let sc = SoundScape::new(Some(tx));
    let mut sets = |f: &dyn Fn()| { f(); let mut v = Vec::new(); while let Ok(c) = rx.try_recv() { if let Cmd::Play { l, .. } = c { v.push(l.set); } } v };
    assert_eq!(sets(&|| sc.pas("grass", None, Allure::Marche)), vec!["mat_herbe_step_walk"]);
    assert_eq!(sets(&|| sc.pas("grass", None, Allure::Course)), vec!["mat_herbe_step_run"]);
    assert_eq!(sets(&|| sc.pas("stone", None, Allure::Accroupi)), vec!["mat_pierre_step_crouch"]);
    assert_eq!(sets(&|| sc.land("iron_block")), vec!["mat_fer_land"]);
    assert_eq!(sets(&|| sc.place("aether_marble")), vec!["mat_aether_place"]);
    let casse = sets(&|| sc.break_block("planks", Some("axe"))); assert!(casse.contains(&"mat_plancher_break"), "{casse:?}");
    // une matière sans banque garde son ancien son
    let sable = sets(&|| sc.pas("sand", None, Allure::Marche)); assert!(!sable.is_empty() && sable.iter().all(|s| !s.starts_with("mat_")), "{sable:?}");
}
#[test]
fn les_voix_se_placent_dans_l_espace() {
    let (tx, rx) = channel(); let mut sc = SoundScape::new(Some(tx)); sc.ear = [0.0, 0.0, 0.0]; sc.yaw = 0.0;
    sc.voix([5.0, 0.0, 0.0], "creature_wolf_pain", 30.0, 1.0); sc.voix([50.0, 0.0, 0.0], "creature_wolf_pain", 30.0, 1.0);
    let v: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok()).collect(); assert_eq!(v.len(), 1, "rien au-delà du rayon");
    match v[0] { Cmd::Play { pan, k, .. } => { assert!(pan.abs() > 0.2, "sur le côté : {pan}"); assert!(k > 0.5 && k < 1.0, "atténué par la distance : {k}"); } _ => panic!() }
}
#[test]
fn les_boucles_de_la_refonte_tournent() {
    let (mut m, tx) = Mixer::new(48000.0, bank()); let mut out = vec![0f32; 48000 * 2];
    tx.send(Cmd::Bed { i: 4, want: 0.55, tau: 0.1 }).unwrap(); for _ in 0..3 { m.render(&mut out); }
    let rms = (out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt(); assert!(rms > 0.002, "la forêt s'entend : {rms}");
    tx.send(Cmd::Bed { i: 4, want: 0.0, tau: 0.1 }).unwrap(); tx.send(Cmd::Bed { i: 5, want: 0.3, tau: 0.1 }).unwrap(); for _ in 0..3 { m.render(&mut out); }
    let rms2 = (out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt(); assert!(rms2 > 0.002, "la télékinésie tient : {rms2}");
    // la boucle de maintien ne claque pas à son raccord : pas de saut d'un échantillon à l'autre plus grand qu'ailleurs
    let d: Vec<f32> = out.chunks(2).map(|c| c[0]).collect::<Vec<_>>().windows(2).map(|w| (w[1] - w[0]).abs()).collect(); let mx = d.iter().cloned().fold(0f32, f32::max); let mean = d.iter().sum::<f32>() / d.len() as f32;
    assert!(mx < mean * 40.0, "un claquement : {mx} contre {mean} en moyenne");
}
