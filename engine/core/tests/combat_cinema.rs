//! La refonte du combat : chaque coup a sa préparation, sa phase active (l'arme balaie un arc réel), son prolongement et
//! sa récupération ; mémoire des commandes, annulation en roulade, combos et finition ; une identité par famille d'armes ;
//! esquive parfaite, riposte, équilibre et coup de grâce ; micro-arrêt à l'impact ; les murs arrêtent l'arme.
use alw_core::combat::{famille, Phase, FAMILLES};
use alw_core::{blocks::*, hostile::{self as h, Ai}, player::*, session::*, stream::*};
const DT: f64 = 1.0 / 60.0;
fn ready(s: &mut Session) { for _ in 0..6000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { return; } std::thread::sleep(std::time::Duration::from_millis(4)); } }
fn clic() -> Actions { Actions { mine: true, ..Default::default() } }
fn rien() -> Actions { Actions::default() }
/// Le monde plat, de jour, l'arme `arme` en main, personne alentour.
fn arene(arme: &'static str) -> Session {
    let seed = alw_core::gen::FLAT | 0x77; let y = alw_core::gen::FLAT_Y as f64 + 1.0;
    let mut s = Session::new(seed, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, y, 0.5]); ready(&mut s); s.third = false; s.hour = 12.0;
    for _ in 0..30 { s.tick(DT, Input::default(), rien()); } s.wild.all.clear(); s.fauna.deer.clear(); s.horde.foes.clear();
    s.inv = [None; INV_SIZE]; if !arme.is_empty() { s.inv[0] = Some(Stack::new(arme, None)); } s.sel = 0; s.stamina = 100.0; s.player.yaw = 0.0; s.player.pitch = 0.0; s
}
/// Une créature `id` posée à (dx, dz) du joueur, en combat (elle sait où il est) ; elle ne bouge pas tant qu'on la retient.
fn poser(s: &mut Session, id: &str, dx: f64, dz: f64) -> usize { let p = s.player.p; let i = s.horde.put(h::species(id).unwrap(), [p[0] + dx, p[1], p[2] + dz], 3.14, false); s.horde.foes[i].state = Ai::Combat; s.horde.foes[i].alert = 1.0; s.horde.foes[i].seen = Some(p); s.horde.foes[i].cd = 99.0; i }
/// Une image, les créatures retenues à leur place (on mesure les coups, pas leurs déplacements) et sans attaquer.
fn pas(s: &mut Session, a: Actions, tenir: &[(usize, [f64; 3])]) { for &(i, p) in tenir { if s.horde.foes[i].dead == 0.0 { s.horde.foes[i].p = p; s.horde.foes[i].cd = 99.0; s.horde.foes[i].wind = 0.0; } } s.tick(DT, Input::default(), a); }
fn vie(s: &Session, i: usize) -> f64 { s.horde.foes[i].hp }

#[test]
fn le_coup_touche_quand_l_arme_passe_pas_au_clic() {
    let mut s = arene("sword"); let i = poser(&mut s, "brigand", 0.0, 2.0); let t = [(i, s.horde.foes[i].p)]; let h0 = vie(&s, i);
    pas(&mut s, clic(), &t); assert_eq!(s.combat.phase, Phase::Prep, "le geste commence par sa préparation"); assert_eq!(vie(&s, i), h0);
    let mut quand = None; for k in 0..40 { pas(&mut s, rien(), &t); if quand.is_none() && vie(&s, i) < h0 { quand = Some((k, s.combat.phase)); } }
    let (k, ph) = quand.expect("touché"); println!("touché à l'image {k} ({ph:?}) ; trace : {:?}", s.combat.trace);
    assert!(k >= 4 && ph == Phase::Actif || ph == Phase::Suite, "pendant la phase active, après la préparation : image {k}, {ph:?}");
    assert_eq!(s.combat.phase, Phase::Repos, "puis prolongement et récupération, et la garde revient");
}

#[test]
fn l_arc_balaye_plusieurs_ennemis_l_estoc_un_seul() {
    // deux brigands côte à côte devant soi : la taille de l'épée les touche tous deux ; l'estoc de la lance seulement celui d'en face
    for (arme, attendu) in [("sword", 2), ("stone_spear", 1)] {
        let mut s = arene(arme); let a = poser(&mut s, "brigand", -1.0, 2.0); let b = poser(&mut s, "brigand", 1.0, 2.2); let c = poser(&mut s, "brigand", 0.0, 2.6);
        let t = [(a, s.horde.foes[a].p), (b, s.horde.foes[b].p), (c, s.horde.foes[c].p)]; let h0 = [vie(&s, a), vie(&s, b), vie(&s, c)];
        if arme == "stone_spear" { s.horde.foes[a].p[0] = -1.6; s.horde.foes[b].p[0] = 1.6; } let t = if arme == "stone_spear" { [(a, s.horde.foes[a].p), (b, s.horde.foes[b].p), (c, t[2].1)] } else { t };
        pas(&mut s, clic(), &t); for _ in 0..40 { pas(&mut s, rien(), &t); }
        let touches = [a, b, c].iter().zip(h0).filter(|(i, h)| vie(&s, **i) < *h).count(); println!("{arme} : {touches} touchés, {:?}", s.combat.trace);
        if arme == "sword" { assert!(touches >= attendu, "la taille balaie : {touches}"); } else { assert_eq!(touches, attendu, "l'estoc pique droit devant"); assert!(vie(&s, c) < h0[2]); }
    }
}

#[test]
fn combos_memoire_des_commandes_et_finition() {
    let mut s = arene("sword"); let i = poser(&mut s, "brigand_chef", 0.0, 2.2); let t = [(i, s.horde.foes[i].p)]; s.horde.foes[i].hp = 1e5; s.horde.foes[i].max = 1e5;
    // trois clics rapprochés, chacun pendant le coup précédent : ils sont gardés en mémoire et s'enchaînent dans l'ordre
    let mut noms = Vec::new(); let mut vu = 0;
    for k in 0..90 { let presse = k == 0 || k == 14 || k == 28; pas(&mut s, if presse { clic() } else { rien() }, &t); if s.combat.coups != vu { vu = s.combat.coups; noms.push(s.combat.coup.nom); } }
    println!("enchaînement : {noms:?}"); assert_eq!(noms, ["taille de droite", "revers", "estoc"], "trois coups enchaînés");
    // clic, clic tenu : le second coup se termine en finition (taille circulaire)
    for _ in 0..60 { pas(&mut s, rien(), &t); } let mut noms = Vec::new();
    for k in 0..120 { let a = if k == 0 || (14..90).contains(&k) { clic() } else { rien() }; if k == 1 { pas(&mut s, rien(), &t); continue; } pas(&mut s, a, &t); if s.combat.coups != vu { vu = s.combat.coups; noms.push((s.combat.coup.nom, s.combat.finition)); } }
    println!("avec finition : {noms:?}"); assert!(noms.iter().any(|n| n.1 && n.0 == "taille circulaire"), "le coup tenu en fin de combo devient la finition");
}

#[test]
fn la_roulade_annule_la_fin_du_coup_et_attend_la_phase_active() {
    let mut s = arene("axe"); let i = poser(&mut s, "brigand", 0.0, 2.0); let t = [(i, s.horde.foes[i].p)];
    pas(&mut s, clic(), &t); while s.combat.phase != Phase::Actif { pas(&mut s, rien(), &t); }
    // demandée en pleine phase active : la roulade attend (le coup est engagé), puis part d'elle-même
    s.tick(DT, Input { roll: true, ..Default::default() }, rien()); assert!(!s.player.rolling(), "pas de roulade au milieu du coup"); assert!(s.combat.roulade >= 0.0, "gardée en mémoire");
    let mut roule = false; for _ in 0..20 { pas(&mut s, rien(), &t); roule |= s.player.rolling(); } assert!(roule, "la roulade part à la fin de la phase active"); assert_eq!(s.combat.phase, Phase::Repos, "et annule la récupération");
}

#[test]
fn chaque_famille_a_son_rythme_et_sa_portee() {
    let total = |id: &str, k: usize| { let f = famille(id); let c = if k == 9 { f.lourd } else { f.legers[k] }; (c.prep + c.actif + c.suite + c.recup) / f.vitesse };
    println!("couteau {:.2}, épée {:.2}, hache {:.2}, marteau {:.2}, marteau lourd {:.2}", total("couteau", 0), total("epee", 0), total("hache", 0), total("marteau", 0), total("marteau", 9));
    assert!(total("couteau", 0) < total("epee", 0) && total("epee", 0) < total("hache", 0) && total("hache", 0) < total("marteau", 0), "du plus vif au plus lourd");
    assert!(famille("lance").legers[0].portee > famille("epee").legers[0].portee + 1.0 && famille("couteau").legers[0].portee < famille("epee").legers[0].portee, "la lance tient à distance, le couteau est court");
    assert!(famille("marteau").lourd.equilibre > famille("epee").lourd.equilibre * 1.5, "le marteau déséquilibre");
    assert!(FAMILLES.iter().all(|f| !f.legers.is_empty() && f.legers.iter().chain([&f.lourd, &f.finition]).all(|c| c.prep > 0.0 && c.actif > 0.0 && c.recup > 0.0 && c.cibles >= 1)), "chaque coup a ses quatre temps");
    // à 4,6 blocs : la lance touche, l'épée non
    for (arme, touche) in [("stone_spear", true), ("sword", false)] { let mut s = arene(arme); let i = poser(&mut s, "brigand", 0.0, 4.6); let t = [(i, s.horde.foes[i].p)]; let h0 = vie(&s, i);
        s.player.pitch = -0.15; s.tick(0.0, Input::default(), rien()); pas(&mut s, clic(), &t); for _ in 0..40 { pas(&mut s, rien(), &t); }
        assert_eq!(vie(&s, i) < h0, touche, "{arme} à 4,6 blocs"); }
}

#[test]
fn le_mur_arrete_l_arme() {
    let mut s = arene("sword"); let p = s.player.p; let (x, y, z) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
    s.world.edit_many(&[(x, y, z + 1, B::STONE), (x, y + 1, z + 1, B::STONE), (x - 1, y, z + 1, B::STONE), (x - 1, y + 1, z + 1, B::STONE), (x + 1, y, z + 1, B::STONE), (x + 1, y + 1, z + 1, B::STONE)]);
    let i = poser(&mut s, "brigand", 0.0, 2.2); let t = [(i, s.horde.foes[i].p)]; let h0 = vie(&s, i);
    pas(&mut s, clic(), &t); for _ in 0..40 { pas(&mut s, rien(), &t); } assert_eq!(vie(&s, i), h0, "derrière le mur, rien ne passe");
}

#[test]
fn esquive_parfaite_ralenti_et_riposte() {
    let mut s = arene("sword"); let i = poser(&mut s, "brigand", 0.0, 1.6); let p = s.horde.foes[i].p; s.player.p[2] += 0.0;
    // il frappe pendant le début de la roulade : esquive parfaite (ralenti, riposte ouverte), aucun dégât
    s.tick(DT, Input { roll: true, z: 0.0, x: 1.0, ..Default::default() }, rien()); assert!(s.player.rolling());
    s.horde.foes[i].cd = 0.0; s.horde.foes[i].wind = 0.0; let v0 = s.vit[0]; s.harm(10.0, "test", true);
    assert_eq!(s.vit[0], v0); assert!(s.combat.ralenti > 0.0 && s.combat.riposte > 0.0, "ralenti et riposte"); assert!(s.notes.iter().any(|n| n.contains("Esquive parfaite")));
    assert!(s.combat.temps(DT) < DT * 0.5, "le monde ralentit");
    // la riposte : le prochain coup porte moitié plus, et le fait vaciller
    while s.player.rolling() || s.combat.ralenti > 0.0 { s.tick(DT, Input::default(), rien()); } s.player.p = [p[0], p[1], p[2] - 2.0]; /* (le ralenti fait durer la roulade) */ s.player.yaw = 0.0; s.combat.riposte = 1.0; let t = [(i, p)]; let h0 = vie(&s, i);
    pas(&mut s, clic(), &t); for _ in 0..30 { pas(&mut s, rien(), &t); } let fort = h0 - vie(&s, i);
    let mut n = arene("sword"); let j = poser(&mut n, "brigand", 0.0, 2.0); let tj = [(j, n.horde.foes[j].p)]; let hj = vie(&n, j); pas(&mut n, clic(), &tj); for _ in 0..30 { pas(&mut n, rien(), &tj); } let normal = hj - vie(&n, j);
    println!("riposte {fort:.1} contre {normal:.1}, notes {:?}", s.notes); assert!(fort > normal * 1.4, "la riposte porte plus"); assert!(s.notes.iter().any(|n| n.contains("Contre-attaque")));
    // trop tard dans la roulade : simplement esquivé, sans ralenti
    let mut l = arene("sword"); l.tick(DT, Input { roll: true, x: 1.0, ..Default::default() }, rien()); for _ in 0..24 { l.tick(DT, Input::default(), rien()); } assert!(l.player.rolling()); l.harm(10.0, "test", true); assert_eq!(l.combat.ralenti, 0.0);
}

#[test]
fn l_equilibre_rompu_ouvre_le_coup_de_grace() {
    let mut s = arene("iron_hammer"); if s.inv[0].is_none() || alw_core::data::def("iron_hammer").is_none() { s.inv[0] = Some(Stack::new("sword", None)); }
    let i = poser(&mut s, "brigand", 0.0, 2.0); let t = [(i, s.horde.foes[i].p)]; s.horde.foes[i].hp = 400.0; s.horde.foes[i].max = 400.0;
    let mut sonne = false; for _ in 0..12 { pas(&mut s, clic(), &t); for _ in 0..50 { pas(&mut s, rien(), &t); sonne |= s.horde.sonnee(i); } if sonne { break; } }
    println!("arme {:?}, notes {:?}", s.inv[0].map(|x| x.item), s.notes); assert!(sonne, "à force de coups, il vacille"); assert!(s.notes.iter().any(|n| n.contains("vacille")));
    // pendant qu'il vacille : le coup de grâce (dégâts triplés, ralenti)
    while !s.horde.sonnee(i) { pas(&mut s, rien(), &t); } let h0 = vie(&s, i); pas(&mut s, clic(), &t); let mut grace = false; for _ in 0..30 { pas(&mut s, rien(), &t); grace |= s.combat.ralenti > 0.0; }
    assert!(s.notes.iter().any(|n| n.contains("Coup de grâce")), "{:?}", s.notes); assert!(grace, "un bref ralenti"); println!("coup de grâce : {:.0}", h0 - vie(&s, i));
}

#[test]
fn micro_arret_a_l_impact_et_interruption() {
    let mut s = arene("sword"); let i = poser(&mut s, "brigand", 0.0, 2.0); let t = [(i, s.horde.foes[i].p)]; let h0 = vie(&s, i);
    pas(&mut s, clic(), &t); let mut arret = false; for _ in 0..30 { pas(&mut s, rien(), &t); if vie(&s, i) < h0 && !arret { arret = s.combat.arret > 0.0; } }
    assert!(arret, "un micro-arrêt à l'impact"); assert!(s.combat.fx.iter().any(|f| matches!(f, alw_core::combat::Fx::Impact { .. })), "l'impact est annoncé au rendu");
    // touché pendant la charge d'un coup lourd : il s'interrompt
    for _ in 0..30 { pas(&mut s, rien(), &t); } for _ in 0..20 { pas(&mut s, clic(), &t); } assert_eq!(s.combat.phase, Phase::Charge); s.harm(5.0, "test", true); assert_eq!(s.combat.phase, Phase::Repos, "la charge est interrompue");
}

#[test]
fn changer_d_arme_en_plein_combat() {
    let mut s = arene("sword"); s.inv[1] = Some(Stack::new("stone_spear", None)); let i = poser(&mut s, "brigand", 0.0, 2.0); let t = [(i, s.horde.foes[i].p)]; s.horde.foes[i].hp = 1e4;
    pas(&mut s, clic(), &t); for _ in 0..6 { pas(&mut s, rien(), &t); } s.sel = 1; for _ in 0..40 { pas(&mut s, rien(), &t); }
    pas(&mut s, clic(), &t); for _ in 0..10 { pas(&mut s, rien(), &t); } assert_eq!(s.combat.fam, "lance", "le coup suivant est celui de la nouvelle arme");
}

#[test]
fn plusieurs_ennemis_et_terrain_irregulier() {
    // une marche d'un bloc sous l'ennemi : il reste touchable ; cinq ennemis autour, une taille circulaire en atteint plusieurs
    let mut s = arene("sword"); let p = s.player.p; s.world.edit(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32 + 2, B::STONE);
    let i = poser(&mut s, "brigand", 0.0, 2.0); s.horde.foes[i].p[1] += 1.0; let t = [(i, s.horde.foes[i].p)]; let h0 = vie(&s, i);
    pas(&mut s, clic(), &t); for _ in 0..40 { pas(&mut s, rien(), &t); } assert!(vie(&s, i) < h0, "un bloc plus haut, toujours touché");
    let mut s = arene("sword"); let ids: Vec<usize> = (0..5).map(|k| { let a = k as f64 * 1.256; poser(&mut s, "brigand", a.sin() * 2.0, a.cos() * 2.0) }).collect();
    let t: Vec<(usize, [f64; 3])> = ids.iter().map(|&i| (i, s.horde.foes[i].p)).collect(); for &i in &ids { s.horde.foes[i].hp = 1e4; }
    pas(&mut s, clic(), &t); for k in 0..80 { pas(&mut s, if (14..60).contains(&k) { clic() } else { rien() }, &t); }
    let touches = ids.iter().filter(|&&i| vie(&s, i) < 1e4).count(); println!("{touches} sur 5 touchés : {:?}", s.combat.trace); assert!(touches >= 3, "le combo et sa finition circulaire en atteignent plusieurs : {touches}");
}

#[test]
fn performances_du_combat() {
    // vingt ennemis à portée, un combo complet : le balayage coûte peu
    let mut s = arene("sword"); let ids: Vec<usize> = (0..20).map(|k| { let a = k as f64 * 0.314; poser(&mut s, "brigand", a.sin() * 2.5, a.cos() * 2.5) }).collect(); for &i in &ids { s.horde.foes[i].hp = 1e5; }
    let t: Vec<(usize, [f64; 3])> = ids.iter().map(|&i| (i, s.horde.foes[i].p)).collect(); let t0 = std::time::Instant::now(); let mut n = 0;
    for k in 0..300 { pas(&mut s, if k % 15 == 0 { clic() } else { rien() }, &t); n += 1; }
    let par = t0.elapsed().as_secs_f64() / n as f64 * 1000.0; println!("{par:.2} ms par image avec vingt ennemis en combat"); assert!(par < 8.0, "trop lent : {par:.2} ms");
}

#[test]
fn le_directeur_ne_laisse_frapper_que_deux_ennemis_a_la_fois() {
    // cinq brigands autour du joueur : jamais plus de deux gestes d'attaque en même temps ; les autres tournent autour de lui
    let mut s = arene("sword"); let ids: Vec<usize> = (0..5).map(|k| { let a = k as f64 * 1.256; poser(&mut s, "brigand", a.sin() * 2.2, a.cos() * 2.2) }).collect();
    for &i in &ids { s.horde.foes[i].cd = 0.0; } let depart: Vec<[f64; 3]> = ids.iter().map(|&i| s.horde.foes[i].p).collect(); let mut pire = 0; let mut coups = 0;
    for _ in 0..600 { s.vit[0] = 100.0; s.tick(DT, Input::default(), rien()); let n = ids.iter().filter(|&&i| s.horde.foes[i].dead == 0.0 && s.horde.foes[i].wind > 0.0).count(); pire = pire.max(n); coups += n; }
    let bouge = ids.iter().zip(&depart).filter(|(i, d)| (s.horde.foes[**i].p[0] - d[0]).hypot(s.horde.foes[**i].p[2] - d[2]) > 1.0).count();
    println!("au plus {pire} gestes d'attaque à la fois ; {bouge} sur 5 ont tourné autour"); assert!(pire <= alw_core::hostile::JETONS, "jamais plus de deux à la fois : {pire}"); assert!(coups > 0, "ils attaquent"); assert!(bouge >= 2, "les autres se déplacent autour du joueur");
    for &i in &ids { let d = (s.horde.foes[i].p[0] - s.player.p[0]).hypot(s.horde.foes[i].p[2] - s.player.p[2]); assert!(d > 0.6, "personne ne se colle dans le joueur : {d}"); }
}

#[test]
fn verrouiller_une_cible() {
    let mut s = arene("sword"); let i = poser(&mut s, "brigand", 3.0, 6.0); s.horde.foes[i].p[1] = s.player.p[1];
    assert_eq!(s.verrouiller(), "Cible verrouillée"); assert!(s.verrou_pos().is_some());
    // la vue la suit en douceur ; les coups se tournent vers elle
    for _ in 0..60 { s.horde.foes[i].cd = 99.0; s.horde.foes[i].p = [s.player.p[0] + 3.0, s.player.p[1], s.player.p[2] + 6.0]; s.tick(DT, Input::default(), rien()); }
    let cap = (3.0f64).atan2(6.0); assert!((s.player.yaw - cap).abs() < 0.08, "la vue est tournée vers la cible : {} contre {cap}", s.player.yaw);
    // elle tombe : le verrou se libère (personne d'autre à proximité)
    s.horde.foes[i].hp = 0.0; s.horde.foes[i].dead = 0.01; s.tick(DT, Input::default(), rien()); assert!(s.combat.verrou.is_none());
    assert_eq!(s.verrouiller(), "Aucune cible");
}
