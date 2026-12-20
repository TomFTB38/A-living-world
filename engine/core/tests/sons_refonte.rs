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
    // chaque jeu de matière annoncé au moteur est dans la banque, avec des variantes, et aucune n'est muette
    for s in alw_core::banque_sets::JEUX { assert!(b.count(s) >= 2, "{s} : {} fichiers", b.count(s)); assert!(b.quietest(s) > 0.01, "{s} : un fichier presque muet"); }
    for m in ["herbe", "pierre", "plancher", "fer", "aether"] { for e in 0..7 { assert!(jeu(m, e).is_some(), "{m} : geste {e} manquant"); } }
    for s in ["creature_wolf_idle", "creature_wolf_alert", "creature_wolf_attack", "creature_wolf_pain", "creature_wolf_death", "creature_wolf_move", "creature_wolf_special",
        "creature_golem_idle", "creature_golem_alert", "creature_golem_attack", "creature_golem_attack_impact", "creature_golem_pain", "creature_golem_death", "creature_golem_move", "creature_golem_special",
        "power_ether_telekinesis_activate", "power_ether_telekinesis_release", "power_ether_telekinesis_impact", "power_ether_telekinesis_end", "power_ether_telekinesis_fail", "mat_plancher_grincement"] {
        assert!(b.count(s) >= 2, "{s} manque"); assert!(b.quietest(s) > 0.02, "{s} : muet");
    }
    assert!(b.has_loop("tk")); assert!(!b.has_loop("foret_jour"), "l'ambiance de forêt est annulée");
    // les anciens sons restent (rien n'est retiré avant validation)
    for s in ["stepgrass", "stepstone", "plank", "metal", "crumble", "creak"] { assert!(b.has(s), "ancien jeu {s} retiré"); }
}
#[test]
fn les_pas_suivent_la_matiere_et_l_allure() {
    let (tx, rx) = channel(); let sc = SoundScape::new(Some(tx));
    let sets = |f: &dyn Fn()| { f(); let mut v = Vec::new(); while let Ok(c) = rx.try_recv() { if let Cmd::Play { l, .. } = c { v.push(l.set); } } v };
    assert_eq!(sets(&|| sc.pas("grass", None, Allure::Marche)), vec!["mat_herbe_step_walk"]);
    assert_eq!(sets(&|| sc.pas("grass", None, Allure::Course)), vec!["mat_herbe_step_run"]);
    assert_eq!(sets(&|| sc.pas("stone", None, Allure::Accroupi)), vec!["mat_pierre_step_crouch"]);
    assert_eq!(sets(&|| sc.land("iron_block")), vec!["mat_fer_land"]);
    assert_eq!(sets(&|| sc.place("aether_marble")), vec!["mat_aether_place"]);
    let casse = sets(&|| sc.break_block("planks", Some("axe"))); assert!(casse.contains(&"mat_plancher_break"), "{casse:?}");
    assert_eq!(sets(&|| sc.pas("sand", None, Allure::Marche)), vec!["mat_sable_step_walk"]);
    // la traversée d'un feuillage a son propre son
    let tr = sets(&|| sc.pas("grass", Some("tall_grass"), Allure::Marche)); assert!(tr.contains(&"mat_herbes_hautes_through"), "{tr:?}");
    // une matière sans banque (l'eau : ses sons viendront avec les liquides) garde son ancien son
    assert_eq!(matiere("water"), "eau"); let eau = sets(&|| sc.place("water")); assert!(eau.iter().all(|s| !s.starts_with("mat_")), "{eau:?}");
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
    tx.send(Cmd::Bed { i: 4, want: 0.3, tau: 0.1 }).unwrap(); for _ in 0..3 { m.render(&mut out); }
    let rms2 = (out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt(); assert!(rms2 > 0.002, "la télékinésie tient : {rms2}");
    // la boucle de maintien ne claque pas à son raccord : pas de saut d'un échantillon à l'autre plus grand qu'ailleurs
    let d: Vec<f32> = out.chunks(2).map(|c| c[0]).collect::<Vec<_>>().windows(2).map(|w| (w[1] - w[0]).abs()).collect(); let mx = d.iter().cloned().fold(0f32, f32::max); let mean = d.iter().sum::<f32>() / d.len() as f32;
    assert!(mx < mean * 40.0, "un claquement : {mx} contre {mean} en moyenne");
}
#[test]
fn l_adpcm_rend_le_son_fidelement() {
    // un son connu, codé par l'outil de la banque, décodé par le jeu : l'erreur reste loin sous le signal
    let n = 9000; let x: Vec<i16> = (0..n).map(|i| { let t = i as f32 / 32000.0; ((t * 440.0 * 6.283).sin() * (-t * 3.0).exp() * 20000.0 + (t * 3100.0 * 6.283).sin() * 2000.0) as i16 }).collect();
    let exe = "/tmp/alw_adpcm"; if !std::path::Path::new(exe).exists() { return; }
    let mut c = std::process::Command::new(exe).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    use std::io::Write; c.stdin.take().unwrap().write_all(&x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    let b = c.wait_with_output().unwrap().stdout; let (y, used) = adpcm(&b, n).unwrap(); assert_eq!(used, b.len()); assert_eq!(y.len(), n);
    let (mut s, mut e) = (0f64, 0f64); for (a, b) in x.iter().zip(&y) { let a = *a as f64 / 32768.0; s += a * a; e += (a - *b as f64).powi(2); }
    let snr = 10.0 * (s / e).log10(); assert!(snr > 25.0, "rapport signal / bruit {snr:.1} dB");
}
#[test]
fn le_combat_sonne_selon_l_arme_et_la_cible() {
    use alw_core::hostile::{bestiary, cible_sonore};
    let sp = |id: &str| bestiary().species.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("{id}"));
    assert_eq!(cible_sonore(sp("golem")), "pierre"); assert_eq!(cible_sonore(sp("brigand")), "chair"); assert_eq!(cible_sonore(sp("brigand_chef")), "armure");
    assert_eq!(cible_sonore(sp("rodeur")), "os"); assert_eq!(cible_sonore(sp("brigand_archer")), "chair", "l'archer brigand est un homme, pas un squelette");
    for s in &bestiary().species { assert!(son(&format!("cbt_hit_{}_tranchant", cible_sonore(s))).is_some(), "{} : pas de son d'impact", s.id); }
    let b = bank();
    for s in alw_core::banque_sets::SONS.iter().filter(|s| s.starts_with("cbt_")) { assert!(b.count(s) >= 3, "{s}"); assert!(b.quietest(s) > 0.01, "{s} muet"); }
    let (tx, rx) = channel(); let mut sc = SoundScape::new(Some(tx)); sc.ear = [0.0; 3];
    let mut sets = |f: &dyn Fn(&SoundScape)| { f(&sc); let mut v = Vec::new(); while let Ok(c) = rx.try_recv() { if let Cmd::Play { l, .. } = c { v.push(l.set); } } v };
    assert_eq!(sets(&|s| s.souffle_arme("epee", false, false)), vec!["cbt_swing_moyen"]);
    assert_eq!(sets(&|s| s.souffle_arme("hache", true, false)), vec!["cbt_swing_lourd_fort"]);
    assert_eq!(sets(&|s| s.souffle_arme("couteau", false, true)), vec!["cbt_swing_leger", "cbt_swing_ether"]);
    assert_eq!(sets(&|s| s.impact([2.0, 0.0, 0.0], "armure", true)), vec!["cbt_hit_armure_tranchant"]);
    assert_eq!(sets(&|s| s.impact([2.0, 0.0, 0.0], "chair", false)), vec!["cbt_hit_chair_contondant"]);
    assert_eq!(sets(&|s| s.cbt("cbt_parade_parfaite")), vec!["cbt_parade_parfaite"]);
    sc.ear = [0.0; 3];
}
#[test]
fn actions_armures_outils_interface() {
    assert_eq!(armure_classe("iron_chestplate"), "plaques"); assert_eq!(armure_classe("steel_helmet"), "mailles"); assert_eq!(armure_classe("leather_jacket"), "cuir");
    assert_eq!(armure_classe("lined_fur_coat"), "fourrure"); assert_eq!(armure_classe("chitin_vest"), "chitine"); assert_eq!(armure_classe("fiber_tunic"), "tissu");
    assert_eq!(couche_outil("pioche", "silex"), Some("outil_pioche_pierre")); assert_eq!(couche_outil("hache", "acier"), Some("outil_hache_fer")); assert_eq!(couche_outil("epee", "fer"), None);
    let b = bank();
    for p in ["arm_", "outil_", "surv_", "joueur_touche_", "elv_", "peche_", "ui_"] { let n = alw_core::banque_sets::SONS.iter().filter(|s| s.starts_with(p)).inspect(|s| { assert!(b.count(s) >= 2, "{s}"); assert!(b.quietest(s) > 0.005, "{s} muet"); }).count(); assert!(n > 0, "aucun jeu {p}"); }
    let (tx, rx) = channel(); let mut sc = SoundScape::new(Some(tx)); sc.outil = ("pioche", "fer");
    let mut sets = |f: &dyn Fn(&SoundScape)| { f(&sc); let mut v = Vec::new(); while let Ok(c) = rx.try_recv() { if let Cmd::Play { l, .. } = c { v.push(l.set); } } v };
    assert_eq!(sets(&|s| s.dig("stone", Some("pickaxe"))), vec!["outil_pioche_fer", "mat_pierre_hit"]);
    assert_eq!(sets(&|s| s.touche("La morsure d'un loup")), vec!["joueur_touche_morsure"]);
    assert_eq!(sets(&|s| s.touche("Une chute")), vec!["joueur_touche_chute"]);
    assert_eq!(sets(&|s| s.touche("Un coup")), vec!["joueur_touche_coup"]);
    assert_eq!(sets(&|s| s.pickup()), vec!["ui_notification"], "plus de bip");
}
