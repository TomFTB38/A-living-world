//! Aethéria, phase 1 : la dimension (sa région, son générateur, ses règles), le portail aller et retour, l'abîme, les
//! frontières (pas de pont improvisé, des portes qu'on ne creuse pas), l'ouverture d'un pont, la sauvegarde.
use alw_core::aetheria::{self as ae, DIMS};
use alw_core::{blocks::*, gen::WorldGen, player::{Input, Voxels}, session::*, stream::Preset};
const DT: f64 = 1.0 / 30.0;
const SEED: i32 = 20261104;
fn ready(s: &mut Session) { for _ in 0..8000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { return; } std::thread::sleep(std::time::Duration::from_millis(3)); } panic!("trop long"); }
fn run(s: &mut Session, secs: f64) { for _ in 0..(secs / DT).ceil() as usize { s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); } }
fn skip(s: &mut Session) { for _ in 0..400 { if s.camp_view().is_none() { return; } s.camp_next(); for _ in 0..3 { s.tick(DT, Input::default(), Actions::default()); } } }
fn name(s: &Session, p: [i32; 3]) -> &'static str { BLOCKS[s.world.get(p[0], p[1], p[2]).unwrap_or(0) as usize].name }
/// Comme `ready`, mais par `sync` seulement, comme le jeu (l'eau des chunks reçus s'y réveille).
fn prets(s: &mut Session) { for _ in 0..8000 { let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { return; } std::thread::sleep(std::time::Duration::from_millis(3)); } }
fn session() -> Session { let mut s = Session::new(SEED, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 90.0, 0.5]); ready(&mut s); s.set_creative(false); s }

#[test]
fn la_dimension_existe_a_part_du_monde() {
    assert_eq!(DIMS.len(), 2); assert!(DIMS[0].ready && !DIMS[1].ready, "la troisième dimension est réservée, sans contenu");
    let a = ae::arrival(); assert!(ae::inside(a[0], a[2]) && !ae::inside(0.0, 0.0) && ae::dim_at(DIMS[1].center[0] as f64, DIMS[1].center[1] as f64).is_some_and(|d| d.id == "au_dela"));
    let g = WorldGen::new(SEED); let (cx, cz) = (DIMS[0].center[0] as f64, DIMS[0].center[1] as f64);
    assert!(g.villages_near(cx, cz, 1500.0).is_empty() && g.places_near(cx, cz, 1500.0).is_empty(), "ni villages ni lieux du monde principal dans Aethéria");
    // la capitale, l'abîme autour, et la dimension réservée vide
    let solid = |v: &[Id]| v.iter().filter(|b| **b != 0).count();
    let t = std::time::Instant::now(); let mid = g.gen_world((DIMS[0].center[0] - 20) / 32, (DIMS[0].center[1] - 40) / 32); let ms = t.elapsed().as_secs_f64() * 1000.0;
    let void = g.gen_world((DIMS[0].center[0] + 1500) / 32, (DIMS[0].center[1] + 1500) / 32); let far = g.gen_world(DIMS[1].center[0] / 32, DIMS[1].center[1] / 32);
    println!("chunk du palais : {} blocs pleins en {ms:.1} ms", solid(&mid)); assert!(solid(&mid) > 20_000 && solid(&void) == 0 && solid(&far) == 0);
    let c = g.column(cx + ae::PALACE[0] as f64 - 20.0, cz + ae::PALACE[1] as f64 - 50.0); assert_eq!(c.h, ae::L5 as f64, "le sol du palais"); assert_eq!(g.column(cx + 1500.0, cz).h, 0.0, "au-dessus du vide");
    // chaque territoire a son île, chaque pont sa porte
    for (k, l) in ae::LANDS.iter().enumerate() { assert!(ae::ground(cx + l.1[0] as f64, cz + l.1[1] as f64).is_some(), "{}", l.0); assert!(ae::gates()[k].barrier.len() > 100, "la barrière du pont {k} : {}", ae::gates()[k].barrier.len()); }
}

#[test]
fn aller_et_retour_par_les_portails() {
    let mut s = session(); let home = s.player.p; assert!(!s.in_aetheria());
    assert!(s.command("/aetheria").contains("Aethéria")); ready(&mut s); assert!(s.in_aetheria()); assert!(s.camp_view().is_some(), "la cinématique de la première arrivée");
    skip(&mut s); run(&mut s, 1.0); let p = s.player.p; let pf = ae::world(ae::PLATFORM);
    assert!((p[1] - pf[1] as f64).abs() < 0.6 && (p[0] - pf[0] as f64).hypot(p[2] - pf[2] as f64) < 3.0, "debout sur la plate-forme : {p:?}");
    assert_eq!(name(&s, [pf[0], pf[1] - 1, pf[2]]), "aether_marble"); s.add_item("iron_ingot", 3);
    // aucune créature errante, même la nuit
    s.hour = 23.0; run(&mut s, 20.0); assert!(s.horde.foes.is_empty() && s.wild.all.is_empty(), "ni monstres ni bêtes errantes : {} {}", s.horde.foes.len(), s.wild.all.len());
    // le portail de retour, sur la place : s'y tenir un instant ramène là d'où l'on venait, l'inventaire intact
    let pad = ae::world(ae::RETURN_PAD); s.player.p = [pad[0] as f64 + 0.5, pad[1] as f64, pad[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 1.5);
    assert!(!s.in_aetheria() && (s.player.p[0] - home[0]).hypot(s.player.p[2] - home[2]) < 1.0, "de retour : {:?}", s.player.p); assert_eq!(s.count("iron_ingot"), 3);
    // en marchant à travers la nappe de lumière, sur son côté (à huit blocs du milieu), sans s'y arrêter : on rentre aussi
    s.command("/aetheria"); ready(&mut s); run(&mut s, 0.5); assert!(s.in_aetheria());
    s.player.p = [pad[0] as f64 + 8.5, pad[1] as f64, pad[2] as f64 - 2.5]; s.player.yaw = 0.0; ready(&mut s);
    for _ in 0..90 { if !s.in_aetheria() { break; } s.vit = [100.0; 3]; s.tick(DT, Input { z: 1.0, ..Default::default() }, Actions::default()); }
    assert!(!s.in_aetheria(), "en traversant le portail sur son côté : {:?} (portail en {:?})", s.player.p, pad);
    // la seconde fois, pas de cinématique
    s.command("/aetheria"); assert!(s.camp_view().is_none());
}

#[test]
fn les_frontieres_ne_se_contournent_pas() {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5);
    let over = ae::world([560, ae::L0 + 1, -420]); assert!(ae::ground(over[0] as f64, over[2] as f64).is_none(), "au-dessus du vide"); let on = ae::world([ae::ARRIVEE[0] + 12, ae::L0 + 1, ae::ARRIVEE[1] + 3]);
    assert!(s.aeth_refuse(over).is_some(), "pas de pont improvisé au-dessus de l'abîme"); assert!(s.aeth_refuse(on).is_none(), "sur l'île, on bâtit");
    // au-dessus du vide, on ne bâtit pas ; sur l'île, si
    let a = ae::world([0, ae::L0 + 1, 0]); let edge = ae::world([(ae::capital_r(0.0) + 6.0) as i32, ae::L0, 0]);
    let g = ae::gates(); let z = g[0].zone; let c = [(z.0[0] + z.1[0]) / 2, ae::bridge_y(0, ae::bridge_begin(0) + 14) + 3, (z.0[2] + z.1[2]) / 2]; /* au-dessus du tablier, à la porte (le pont part au niveau de la ville) */
    s.player.p = [c[0] as f64 + 0.5, 100.0, c[2] as f64 + 0.5]; s.player.fly = true; ready(&mut s);
    let pg = ae::world([ae::PLATFORM[0], ae::PLATFORM[1], ae::PLATFORM[2]]); let _ = pg;
    assert!(s.aeth_refuse([c[0], c[1], c[2]]).is_none(), "sur le tablier, on peut poser (la porte, elle, le refuse)"); let sidev = [c[0], ae::L0 + 1, c[2]]; let _ = sidev;
    // la porte d'un pont : sa barrière est là, on ne la creuse pas, ni rien autour
    let b = g[0].barrier[0]; assert_eq!(name(&s, b), "aether_glass"); assert!(s.aeth_protected(b) && s.sealed(b, s.world.get(b[0], b[1], b[2]).unwrap()), "la porte se creuse");
    assert!(s.aeth_protected(c) && !s.aeth_protected(a), "la zone de la porte est gardée, pas le reste");
    // la campagne ouvre la porte : elle s'efface peu à peu, puis la zone redevient libre
    s.command("/pont 1"); for _ in 0..200 { run(&mut s, 0.1); if s.aeth_gate_open(0) { break; } }
    assert!(s.aeth_gate_open(0) && g[0].barrier.iter().all(|p| s.world.get(p[0], p[1], p[2]) == Some(0)), "la porte s'est ouverte"); assert!(!s.aeth_protected(b));
    // en créatif, rien de tout cela ne s'applique
    s.set_creative(true); assert!(s.aeth_refuse(edge).is_none() && s.aeth_refuse(over).is_none() && !s.aeth_protected(g[1].barrier[0]));
}

#[test]
fn l_abime_tue_et_le_sac_reste_accessible() {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 1.0); s.add_item("iron_ingot", 5);
    let safe = s.player.p; let a = std::f64::consts::FRAC_PI_4; let rv = ae::capital_r(a) + 30.0; let void = ae::world([(a.cos() * rv) as i32, 40, (a.sin() * rv) as i32]); s.player.p = [void[0] as f64 + 0.5, 40.0, void[2] as f64 + 0.5]; s.player.fly = false; ready(&mut s);
    for _ in 0..600 { s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); if s.dead.is_some() { break; } }
    assert!(s.dead.is_some(), "la chute dans l'abîme est mortelle (en biais : dans l'axe passent les ponts) : {:?}", s.player.p); let st = s.stashes.last().expect("le sac");
    assert!(st.items.iter().any(|i| i.item == "iron_ingot") && (st.p[0] - safe[0]).hypot(st.p[2] - safe[2]) < 2.0 && (st.p[1] - safe[1]).abs() < 1.0, "le sac attend au dernier endroit sûr : {:?}", st.p);
}

#[test]
fn la_sauvegarde_garde_aetheria() {
    let mut s = session(); let home = s.player.p; s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.command("/pont 3");
    let p = ae::world(ae::PLAZA_SPOT); s.player.p = [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.5);
    let t = s.save_text(); assert!(t.lines().any(|l| l.starts_with("aetheria ")));
    let mut l = Session::new(SEED, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 90.0, 0.5]); l.load_text(&t).unwrap(); ready(&mut l);
    assert!(l.in_aetheria() && l.flag("aetheria_vue") && l.flag("aeth_pont3"), "la partie reprend dans Aethéria"); assert_eq!(l.aeth.back.map(|b| (b[0] - home[0]).abs() < 1.0), Some(true), "et sait où revenir");
}

#[test]
fn un_cristal_au_plafond_du_monde_se_maille() {
    // un bloc de cristal tout en haut (la flèche du palais touche le plafond) : le maillage ne lit pas au-delà du volume
    let mut v = vec![0 as Id; CA]; let c = by_name("crystal_blue").unwrap(); v[idx(3, CH - 1, 3)] = c; v[idx(5, 0, 5)] = c; let v = std::sync::Arc::new(v);
    let empty = std::sync::Arc::new(vec![0 as Id; CA]); let mut m = alw_core::mesher::Mesher::new();
    let _ = m.mesh_chunk(&mut |x, z| if x == 0 && z == 0 { v.clone() } else { empty.clone() }, 0, 0, 0);
}

#[test]
fn on_parle_aux_habitants() {
    // à l'arrivée, la cité est peuplée ; un clic droit sur un habitant tout proche le fait parler (sa réplique s'affiche)
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5);
    assert!(s.aeth.folk.len() > 3000, "la foule : {}", s.aeth.folk.len());
    let me = s.player.p; let mut f = s.aeth.folk.iter().filter(|f| f.pose == 0 && f.speed == 0.0 && f.p[1] > 0.0 && f.seed >= 60_000).min_by(|a, b| (a.p[0] - me[0]).hypot(a.p[2] - me[2]).total_cmp(&(b.p[0] - me[0]).hypot(b.p[2] - me[2]))).cloned().expect("un habitant immobile, debout");
    f.p[1] = f.p[1].max(1.0); s.player.fly = true; s.player.p = [f.p[0], f.p[1], f.p[2] + 2.0]; let eye = s.player.eye();
    let d = [f.p[0] - eye[0], f.p[1] + 1.4 - eye[1], f.p[2] - eye[2]]; let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / n).asin(); s.notes.clear();
    s.tick(DT, Input::default(), Actions::default()); ready(&mut s);
    for _ in 0..3 { let e = s.eye; let d = [f.p[0] - e[0], f.p[1] + 1.1 - e[1], f.p[2] - e[2]]; let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / n).asin(); s.tick(DT, Input::default(), Actions::default()); } // viser sa poitrine, depuis la caméra
    s.notes.clear(); s.tick(DT, Input::default(), Actions { place: true, ..Default::default() });
    let name = alw_core::aeth_pnj::NAMES[f.kind as usize]; assert!(s.notes.iter().any(|n| n.starts_with(name) && n.contains('«')), "il parle : {:?} (attendu {name})", s.notes);
}

/// Un garde posé devant le joueur (à `d` blocs dans la direction `yaw` du joueur), tourné de `face` (radians).
fn garde(s: &mut Session, d: f64, face: f64, kind: u8) -> usize {
    let p = s.player.p; let (x, z) = (p[0] + s.player.yaw.sin() * d, p[2] + s.player.yaw.cos() * d);
    let mut w = alw_core::aeth_pnj::lineup(x, z).remove(kind as usize); w.yaw = face; w.p = [x, p[1], z]; w.a = [x, z]; w.b = [x, z]; s.aeth.folk.push(w); s.aeth.folk.len() - 1
}
fn en_place(s: &mut Session) { s.command("/aetheria"); ready(s); skip(s); run(s, 0.5);
    // sur l'avenue de l'Est, en travers de la chaussée (plate dans ce sens) : loin de la plate-forme d'arrivée, qui est surélevée
    let c = alw_core::aetheria::DIMS[0].center; let (x, z) = (c[0] as f64 + 186.5, c[1] as f64 - 3.5); let y = alw_core::aetheria::ground(x, z).unwrap().floor() + 1.0;
    s.player.p = [x, y, z]; ready(s); run(s, 0.3); s.aeth.folk.clear(); s.aeth.gardes.clear(); s.player.yaw = 0.0; s.player.pitch = 0.0; s.player.p = [x, s.player.p[1], z]; }

#[test]
fn la_lame_d_ether_par_derriere_seulement() {
    let mut s = session(); en_place(&mut s); s.aeth.blade = 1; // (dans l'histoire, Naelia la remet : voir l'acte I)
    let y = s.player.yaw; let k = garde(&mut s, 1.6, y, 6); // il regarde dans le même sens que nous : on est dans son dos
    let m = s.blade_strike(); assert!(m.contains("neutralisé"), "{m}"); assert_eq!(s.aeth.folk[k].pose, 3, "il est à terre");
    s.aeth.folk.clear(); let k = garde(&mut s, 1.6, y + std::f64::consts::PI, 6); // il nous fait face
    let m = s.blade_strike(); assert!(m.contains("face"), "{m}"); assert_eq!(s.aeth.folk[k].pose, 0);
    s.aeth.folk.clear(); garde(&mut s, 1.6, y, 7); let m = s.blade_strike(); assert!(m.contains("niveau II"), "le garde d'élite résiste à la lame de niveau I : {m}");
    assert!(s.aeth_save().contains(" 1 "), "la lame est sauvegardée : {}", s.aeth_save());
}

#[test]
fn les_gardes_voient_ce_qui_est_suspect() {
    // un garde à 6 blocs, qui nous regarde : un passant qui ne fait rien de spécial ne l'inquiète pas…
    let mut s = session(); en_place(&mut s); let k = garde(&mut s, 6.0, std::f64::consts::PI, 6);
    run(&mut s, 3.0); assert!(s.aeth.gardes.get(&k).is_none_or(|g| g.sus < 0.05), "rien de suspect : {:?}", s.aeth.gardes.get(&k));
    // …mais recherché, on est repéré en quelques secondes : soupçon, enquête, puis alerte et combat
    s.aeth.wanted = true; let mut vus = Vec::new(); for _ in 0..60 { run(&mut s, 0.1); if let Some(g) = s.aeth.gardes.get(&k) { if vus.last() != Some(&g.etat) { vus.push(g.etat); } } }
    use alw_core::infiltration::Etat; assert!(vus.contains(&Etat::Soupcon) && vus.contains(&Etat::Combat), "les états : {vus:?}");
    assert!(s.notes.iter().any(|n| n.contains("repéré")), "l'alerte s'affiche : {:?}", s.notes);
}

#[test]
fn un_mur_cache_du_regard_des_gardes() {
    let mut s = session(); en_place(&mut s); s.aeth.wanted = true; let k = garde(&mut s, 6.0, std::f64::consts::PI, 6);
    // un mur de pierre entre lui et nous
    let p = s.player.p; let z = (p[2] + 3.0).floor() as i32; let e: Vec<(i32, i32, i32, u16)> = (-3..=3).flat_map(|dx| (0..4).map(move |dy| ((p[0].floor() as i32) + dx, p[1].floor() as i32 + dy, z, alw_core::blocks::by_name("stone").unwrap()))).collect();
    s.world.edit_many(&e); run(&mut s, 3.0); assert!(s.aeth.gardes.get(&k).is_none_or(|g| g.sus < 0.05), "derrière le mur, il ne nous voit pas : {:?}", s.aeth.gardes.get(&k));
}

fn lire(s: &mut Session) -> Vec<String> { let mut out: Vec<String> = Vec::new(); for _ in 0..120 { let Some(v) = s.camp_view() else { break }; if !v.complete { s.camp_next(); continue; }
    let l = format!("{} : {}", v.who, v.text); if out.last() != Some(&l) { out.push(l); } if !v.choices.is_empty() { break; } s.camp_next(); } out }
fn repondre(s: &mut Session, debut: &str) { let v = s.camp_view().expect("une conversation"); let k = v.choices.iter().position(|c| c.starts_with(debut)).unwrap_or_else(|| panic!("pas de réponse « {debut} » dans {:?}", v.choices)); s.camp_choose(k); }
fn aller(s: &mut Session, z: &str) { let (a, b) = alw_core::aetheria::zone(z).expect(z); let (x, zz) = ((a[0] + b[0]) as f64 * 0.5 + 0.5, (a[2] + b[2]) as f64 * 0.5 + 0.5);
    let y = if a[1] == 0 { alw_core::aetheria::ground(x, zz).map_or(40.0, |g| g.floor() + 1.0) } else { (a[1] + 1) as f64 }; // au sol, ou au plancher du lieu
    s.player.fly = true; s.player.p = [x, y, zz]; ready(s); s.player.p = [x, y, zz]; run(s, 0.7); }

#[test]
fn l_acte_i_d_aetheria_se_joue_jusqu_au_bout() {
    use alw_core::recit::St; let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5);
    // Quête 01 : la place (le Puits), un habitant, l'allée centrale ; la perturbation ; l'anomalie est recherchée
    assert!(s.quest_state("a2_01").active(), "le chapitre II commence à l'arrivée");
    // la place d'arrivée est au sud de l'île ; le Puits, au centre, au fond de son gouffre : on y monte par l'axe monumental
    assert!(!s.camp.done.contains("a2_01.puits"), "le Puits est encore loin"); aller(&mut s, "puits"); run(&mut s, 0.3);
    assert!(s.camp.done.contains("a2_01.puits"), "on arrive au bord du Puits");
    s.camp_do("objectif a2_01.habitants").unwrap(); aller(&mut s, "allee"); skip(&mut s); run(&mut s, 0.3);
    assert_eq!(s.quest_state("a2_01"), St::Terminee, "{:?}", s.camp.done); assert!(s.flag("aeth_recherche"), "recherché");
    assert!(s.npc("naelia").is_some(), "Naelia attend dans son refuge"); assert!(s.quest_state("a2_02").active());
    // Quête 02 : le refuge, Naelia ; la lame d'Éther
    aller(&mut s, "refuge"); assert!(s.camp.done.contains("a2_02.refuge"), "{:?}", s.camp.done);
    s.talk_camp("naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Naelia")), "{l:?}"); repondre(&mut s, "Pourquoi"); lire(&mut s); repondre(&mut s, "Montrez-moi"); lire(&mut s); s.camp_next();
    assert_eq!(s.quest_state("a2_02"), St::Terminee); assert!(s.quest_state("a2_03").active()); run(&mut s, 0.2); assert_eq!(s.aeth.blade, 1, "la lame d'Éther au bras");
    // Quête 03 : un garde neutralisé par derrière, puis retour à Naelia
    s.aeth.folk.clear(); s.aeth.gardes.clear(); s.player.yaw = 0.0; let p = s.player.p; let mut w = alw_core::aeth_pnj::lineup(p[0], p[2] + 1.6).remove(6); w.p = [p[0], p[1], p[2] + 1.6]; w.a = [w.p[0], w.p[2]]; w.b = w.a; w.yaw = 0.0; s.aeth.folk.push(w);
    let m = s.blade_strike(); assert!(m.contains("neutralisé"), "{m}"); assert!(s.camp.done.contains("a2_03.eliminer"));
    s.talk_camp("naelia"); lire(&mut s); repondre(&mut s, "J'y vais"); lire(&mut s); s.camp_next(); assert_eq!(s.quest_state("a2_03"), St::Terminee); assert!(s.quest_state("a2_04").active());
    // Quête 04 : les toits, l'intérieur de l'hôtel du Conseil, le retour, Naelia ; on n'est plus recherché, le premier pont s'ouvre
    aller(&mut s, "toit"); aller(&mut s, "conseil"); assert!(s.camp.done.contains("a2_04.dedans"), "{:?}", s.camp.done); aller(&mut s, "refuge");
    s.talk_camp("naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Azrael")), "{l:?}"); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    assert_eq!(s.quest_state("a2_04"), St::Terminee); assert!(!s.flag("aeth_recherche"), "statut de visiteur"); assert!(s.flag("aeth_pont1"), "le premier pont");
}

/// Peut-on entrer à pied dans le laboratoire des Terres ? Un parcours de cases libres (deux de haut, un sol dessous, une
/// marche d'au plus un bloc) depuis le dehors jusqu'à l'intérieur.
fn on_entre_a_pied(s: &Session, from: [i32; 3], into: ([i32; 3], [i32; 3])) -> bool {
    let free = |x: i32, y: i32, z: i32| { let a = s.world.get(x, y, z).unwrap_or(1); let b = s.world.get(x, y + 1, z).unwrap_or(1); let f = s.world.get(x, y - 1, z).unwrap_or(0);
        !alw_core::blocks::is_solid(a) && !alw_core::blocks::is_solid(b) && alw_core::blocks::is_solid(f) };
    let mut seen = std::collections::HashSet::new(); let mut q = std::collections::VecDeque::new(); q.push_back(from); seen.insert(from);
    while let Some(p) = q.pop_front() { if seen.len() > 60000 { return false; }
        if (0..3).all(|i| p[i] >= into.0[i] && p[i] <= into.1[i]) { return true; }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for dy in [0, 1, -1, -2] { let n = [p[0] + dx, p[1] + dy, p[2] + dz]; if (n[0] - from[0]).abs() > 70 || (n[2] - from[2]).abs() > 70 { continue; }
            if free(n[0], n[1], n[2]) && (dy <= 0 || !alw_core::blocks::is_solid(s.world.get(p[0], p[1] + 2, p[2]).unwrap_or(1))) { if seen.insert(n) { q.push_back(n); } break; } } } }
    false
}

#[test]
fn l_acte_ii_d_aetheria_les_terres_corrompues() {
    use alw_core::recit::St; let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5);
    // l'acte I joué d'un trait : le premier pont s'ouvre, l'acte II commence
    for q in ["a2_01", "a2_02", "a2_03"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } s.camp_do("quete a2_04 acceptee").unwrap();
    for o in ["toit", "dedans", "sortir", "naelia"] { s.camp_do(&format!("objectif a2_04.{o}")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert_eq!(s.quest_state("a2_04"), St::Terminee); assert!(s.quest_state("a2_05").active(), "l'acte II commence");
    let c = alw_core::aetheria::DIMS[0].center; let loc = |p: [i32; 3]| [p[0] - c[0], p[1], p[2] - c[1]];
    println!("pont : {} à {} ; labo {:?} ; cages {:?} ; Ilyan {:?}", alw_core::aetheria::bridge_begin(0), alw_core::aetheria::bridge_end(0), alw_core::aetheria::labo(), alw_core::aetheria::cages(), alw_core::aetheria::ilyan_spot());
    // Quête 05 : le pont, les Terres (les créatures y sont), le laboratoire ; Ilyan s'y cache
    aller(&mut s, "pont1"); assert!(s.camp.done.contains("a2_05.pont"), "{:?}", s.camp.done); assert!(s.aeth.terres_pop, "les créatures paraissent");
    let places = Session::terres_places(); println!("places des créatures : {}", places.len()); assert!(places.len() >= 9, "{} places", places.len());
    aller(&mut s, "terres"); assert!(s.camp.done.contains("a2_05.terres"), "{:?}", s.camp.done); run(&mut s, 1.0);
    let betes = s.horde.foes.iter().filter(|f| f.dead == 0.0).count(); println!("créatures autour du laboratoire : {betes}");
    // un tour des Terres : chaque créature paraît à l'approche de sa place
    let mut vu = std::collections::HashSet::new(); let c0 = alw_core::aetheria::LANDS[0].1; for k in 0..10 { let a = k as f64 * 0.628; let w = alw_core::aetheria::world([c0[0] + (a.cos() * 80.0) as i32, 0, c0[1] + (a.sin() * 80.0) as i32]);
        let (x, z) = (w[0] as f64 + 0.5, w[2] as f64 + 0.5); let y = alw_core::aetheria::ground(x, z).map_or(30.0, |g| g.floor() + 1.0); s.player.p = [x, y, z]; ready(&mut s); s.player.p = [x, y, z]; run(&mut s, 0.6); for (i, v) in s.aeth.terres_slots.iter().enumerate() { if *v == 1 { vu.insert(i); } } }
    let vues = vu.len(); let vivantes = s.horde.foes.iter().filter(|f| f.dead == 0.0).count(); println!("créatures parues pendant le tour : {vues}, encore là : {vivantes}"); assert!(vues >= 9, "{vues}");
    aller(&mut s, "labo"); skip(&mut s); run(&mut s, 0.3); assert_eq!(s.quest_state("a2_05"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_06").active());
    let il = s.npc("ilyan").expect("Ilyan est là"); println!("Ilyan {:?}", loc([il[0] as i32, il[1] as i32, il[2] as i32]));
    // on entre dans le laboratoire à pied, depuis le pied de la porte du côté du pont (ou d'ailleurs)
    let (r, y, _) = alw_core::aetheria::labo().unwrap(); let out = alw_core::aetheria::world([r[2] + 8, y + 1, (r[1] + r[3]) / 2]); s.player.p = [out[0] as f64 + 0.5, out[1] as f64 + 2.0, out[2] as f64 + 0.5]; ready(&mut s);
    let g = alw_core::aetheria::ground(out[0] as f64 + 0.5, out[2] as f64 + 0.5).map_or(out[1], |g| g.floor() as i32 + 1);
    let a_pied = on_entre_a_pied(&s, [out[0], g, out[2]], alw_core::aetheria::zone("labo_dedans").unwrap()); println!("on entre à pied dans le laboratoire : {a_pied}");
    // Quête 06 : Ilyan ; les cages brisées (pour de vrai, un cristal ôté) ; trois champignons ; le laboratoire ; Ilyan
    s.player.p = [il[0] + 1.5, il[1], il[2]]; ready(&mut s); s.talk_camp("ilyan"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Ilyan")), "{l:?}");
    repondre(&mut s, "Qui commandait"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Azrael")), "{l:?}"); s.camp_next(); run(&mut s, 0.2);
    assert!(s.camp.done.contains("a2_06.chercheur"), "{:?}", s.camp.done);
    for (i, k) in alw_core::aetheria::cages().iter().enumerate() { let w = alw_core::aetheria::world(*k); s.player.p = [w[0] as f64 + 3.5, w[1] as f64, w[2] as f64 + 0.5]; ready(&mut s);
        assert_eq!(name(&s, [w[0] + 1, w[1], w[2] + 1]), "crystal_violet", "la cage {i} est bâtie"); assert_eq!(name(&s, [w[0], w[1], w[2]]), "air", "le prisonnier a de la place");
        s.world.edit_many(&[(w[0] + 1, w[1], w[2] + 1, 0)]); run(&mut s, 0.6); assert!(s.flag(&format!("aeth_survivant{}", i + 1)), "cage {i} libérée"); }
    run(&mut s, 0.6); assert!(s.camp.done.contains("a2_06.liberer"), "{:?}", s.camp.done);
    s.camp_do("donne glowcap_violet 3").unwrap(); run(&mut s, 1.2); assert!(s.camp.done.contains("a2_06.echantillons"), "{:?}", s.camp.done);
    aller(&mut s, "labo_dedans"); run(&mut s, 0.6); assert!(s.camp.done.contains("a2_06.experiences"), "{:?}", s.camp.done);
    s.player.p = [il[0] + 1.5, il[1], il[2]]; ready(&mut s); s.talk_camp("ilyan"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("sujet zéro")), "{l:?}"); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    assert_eq!(s.quest_state("a2_06"), St::Terminee, "{:?}", s.camp.done); assert_eq!(s.count("glowcap_violet"), 0, "Ilyan a pris les échantillons");
    assert!(s.quest_state("a2_07").active() || s.quest_state("a2_07") != St::Indisponible, "la suite s'annonce : {:?}", s.quest_state("a2_07"));
    // de retour dans la cité, les créatures s'en vont
    aller(&mut s, "puits"); run(&mut s, 0.2); assert!(!s.aeth.terres_pop); println!("créatures après le retour : {}", s.horde.foes.len());
    assert!(a_pied, "on doit pouvoir entrer à pied dans le laboratoire");
}

#[test]
fn le_laboratoire_des_origines_se_parcourt_jusqu_a_prototype_zero() {
    use alw_core::donjons::{Act, Kind}; use alw_core::origines as og; use alw_core::recit::St;
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } s.camp_do("quete a2_07 acceptee").unwrap(); s.camp_do("place ilyan").unwrap();
    let b = og::plan(); println!("salles : {:?}", b.layout.rooms.iter().map(|r| r.kind.name()).collect::<Vec<_>>());
    // du jour, en haut du grand escalier : les mécanismes se branchent, on descend jusqu'à la salle d'entrée
    let top = og::porch(); s.player.p = [top[0] as f64 + 0.5, top[1] as f64, top[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.7); s.horde.foes.clear();
    assert!(s.mech.wires.iter().any(|w| w.name.starts_with(og::TAG)), "les mécanismes du laboratoire sont branchés");
    let o = b.o; let look = |s: &Session, from: [i32; 3]| alw_core::sanctuaire::reach(&s.world, from, [o[0] - 34, o[1] - 20, o[2] - 34], [o[0] + 34, o[1] + 6, o[2] + 34]);
    { let r = look(&s, og::spot(0)); let hi = r.iter().max_by_key(|p| p[1]).copied(); let c = alw_core::aetheria::DIMS[0].center;
      println!("haut {top:?} sol local {:?} ; depuis l'entrée on atteint {} cases, la plus haute {hi:?} ; depuis le haut : {}", alw_core::aetheria::land_height(0, (top[0] - c[0]) as f64 + 0.5, (top[2] - c[1]) as f64 + 0.5), r.len(), look(&s, top).len());
      for y in top[1] - 2..=top[1] + 3 { println!("y {y} : {:?}", (-2..=2).map(|d| s.world.get(top[0], y, top[2] + d).map(|b| alw_core::blocks::BLOCKS[b as usize].name)).collect::<Vec<_>>()); } }
    assert!(look(&s, top).contains(&og::spot(0)), "l'escalier descend jusqu'à l'entrée");
    let put = |s: &mut Session, c: [i32; 3]| { s.player.p = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; s.player.v = [0.0; 3]; };
    put(&mut s, og::spot(0)); run(&mut s, 0.6); assert!(s.camp.done.contains("a2_07.descendre"), "{:?}", s.camp.done);
    for k in 0..b.layout.rooms.len() - 1 {
        let (room, from, to) = (b.layout.rooms[k], og::spot(k), og::spot(k + 1)); put(&mut s, from); run(&mut s, 0.2); s.horde.foes.retain(|f| f.sp == alw_core::hostile::species(og::BOSS).unwrap());
        if room.kind.gated() && room.kind != Kind::Gardien { assert!(!look(&s, from).contains(&to), "{} : la grille tient", room.kind.name()); }
        for a in &b.sol[k] { match *a {
            Act::Lever(p) => { assert!(s.lever_at(p), "levier en {p:?}"); run(&mut s, 0.2); }
            Act::Push { from: f2, block } => { assert!(look(&s, from).contains(&f2), "{} : on se place en {f2:?}", room.kind.name()); put(&mut s, f2); run(&mut s, 0.05); put(&mut s, f2); assert!(s.push_at(block), "bloc en {block:?}"); run(&mut s, 0.2); }
            Act::Reach(p) => { assert!(look(&s, from).contains(&p), "{} : on atteint {p:?}", room.kind.name()); put(&mut s, p); run(&mut s, 0.1); }
            Act::Slay => { let sp = alw_core::hostile::species(og::BOSS).unwrap(); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).unwrap_or_else(|| panic!("Prototype Zéro s'éveille ({:?})", s.notes));
                println!("Prototype Zéro : {} PV", s.horde.foes[i].hp); assert!(s.quest_state("a2_08").active(), "la quête du boss a commencé"); assert!(!look(&s, from).contains(&to), "pendant le combat, la chambre est close");
                s.horde.foes[i].hp = 1.0; let me = s.player.p; s.horde.strike(i, 99.0, me, "sword", false); run(&mut s, 0.8); }
        } }
        assert!(look(&s, from).contains(&to), "après {}, on passe ({:?})", room.kind.name(), s.notes.iter().rev().take(3).collect::<Vec<_>>());
        put(&mut s, to); run(&mut s, 0.6); println!("salle {} atteinte : {:?}", k + 1, s.camp.done.iter().filter(|d| d.starts_with("a2_0")).filter(|d| d.starts_with("a2_07") || d.starts_with("a2_08")).collect::<Vec<_>>());
    }
    assert_eq!(s.quest_state("a2_07"), St::Terminee); assert!(s.camp.done.contains("a2_08.vaincre"), "{:?}", s.camp.done); assert!(s.camp.done.contains("a2_08.archives"), "{:?}", s.camp.done);
    // le choix, avec Ilyan : on garde les recherches ; le deuxième pont s'ouvre
    let il = s.npc("ilyan").unwrap(); s.player.p = [il[0] + 1.5, il[1], il[2]]; ready(&mut s); s.talk_camp("ilyan"); lire(&mut s); repondre(&mut s, "Gardez"); for _ in 0..6 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); } run(&mut s, 0.6);
    assert_eq!(s.quest_state("a2_08"), St::Terminee, "{:?}", s.camp.done); assert!(s.flag("aeth_recherches_gardees")); assert!(s.flag("aeth_pont2"));
}

#[test]
fn prototype_zero_et_ses_trois_phases() {
    use alw_core::origines as og; let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } s.camp_do("quete a2_08 acceptee").unwrap();
    let b = og::plan(); println!("cuves {:?} leviers {:?} champ {:?} centre {:?}", b.cuves, b.cuve_levers, b.decharge, b.centre);
    assert_eq!(b.cuves.len(), 3, "trois cuves intactes"); assert_eq!(b.cuve_levers.len(), 3, "un levier par cuve");
    let p = og::spot(5); s.player.p = [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.8);
    s.horde.foes.retain(|f| f.sp == alw_core::hostile::species(og::BOSS).unwrap());
    let sp = alw_core::hostile::species(og::BOSS).unwrap(); let boss = |s: &Session| s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("le sujet zéro est là");
    assert_eq!(s.cuves_pleines(), 3); let i = boss(&s); let max = s.horde.foes[i].max; println!("PV {max}"); assert_eq!(s.aeth.pz.phase, 1, "{:?}", s.notes);
    // phase 2 : il se régénère aux cuves pleines
    s.horde.foes[i].hp = 0.5 * max; run(&mut s, 0.1); assert_eq!(s.aeth.pz.phase, 2); let h0 = s.horde.foes[boss(&s)].hp;
    let hold = |s: &mut Session| { let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).unwrap(); let c = og::plan().centre; s.horde.foes[i].p = [c[0] + 3.0, c[1], c[2]]; s.horde.foes[i].wind = 0.0; };
    for _ in 0..20 { hold(&mut s); run(&mut s, 0.05); } let h1 = s.horde.foes[boss(&s)].hp; println!("régénération : {h0:.1} -> {h1:.1}"); assert!(h1 > h0 + 5.0, "il se régénère ({h0} -> {h1})");
    // les leviers vident les cuves : plus de régénération
    for q in b.cuve_levers.clone() { s.player.p = [q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5]; assert!(s.lever_at(q)); run(&mut s, 0.1); } assert_eq!(s.cuves_pleines(), 0, "{:?}", s.notes);
    let h2 = s.horde.foes[boss(&s)].hp; for _ in 0..20 { hold(&mut s); run(&mut s, 0.05); } let h3 = s.horde.foes[boss(&s)].hp; assert!(h3 <= h2 + 0.01, "plus de régénération ({h2} -> {h3})");
    // le champ de confinement : il claque dans le vide si le sujet zéro est loin des runes, le saisit s'il est dessus
    s.player.p = [b.decharge[0] as f64 + 0.5, b.decharge[1] as f64, b.decharge[2] as f64 + 0.5]; hold(&mut s); let i = boss(&s); s.horde.foes[i].p[0] += 6.0; assert!(s.lever_at(b.decharge)); run(&mut s, 0.1);
    assert!(s.notes.iter().any(|n| n.contains("dans le vide")), "{:?}", s.notes); run(&mut s, 10.5);
    let i = boss(&s); let c = b.centre; s.horde.foes[i].p = c; let h4 = s.horde.foes[i].hp; assert!(s.lever_at(b.decharge)); run(&mut s, 0.05); let i = boss(&s);
    println!("champ : {h4:.1} -> {:.1}, pris {:.1}", s.horde.foes[i].hp, s.aeth.pz.stun); assert!(s.aeth.pz.stun > 2.0 && s.horde.foes[i].hp < h4 - 0.1 * max); let at = s.horde.foes[i].p; run(&mut s, 1.5); let i = boss(&s); assert!(s.horde.foes[i].broken > 0.0, "il chancelle encore"); assert!((s.horde.foes[i].p[0] - at[0]).hypot(s.horde.foes[i].p[2] - at[2]) < 0.6, "immobile dans le champ");
    assert!(alw_core::blocks::BLOCKS[s.world.get(b.decharge[0], b.decharge[1], b.decharge[2]).unwrap() as usize].name.starts_with("lever@") || alw_core::blocks::BLOCKS[s.world.get(b.decharge[0], b.decharge[1], b.decharge[2]).unwrap() as usize].name == "lever", "le levier du champ se relève");
    // phase 3 : la mutation, des bêtes sortent des cuves, l'onde de choc
    let betes = |s: &Session| s.horde.foes.iter().filter(|f| Some(f.sp) == alw_core::hostile::species("bete_corrompue") && f.dead == 0.0).count();
    run(&mut s, 2.5); let i = boss(&s); s.horde.foes[i].hp = 0.3 * max; run(&mut s, 0.1); assert_eq!(s.aeth.pz.phase, 3); assert_eq!(betes(&s), 2, "deux bêtes : {:?}", s.notes);
    let mut touche = false; for _ in 0..200 { let i = boss(&s); let q = s.horde.foes[i].p; s.player.p = [q[0] + 2.0, q[1], q[2]]; s.horde.foes[i].broken = 0.0; run(&mut s, 0.05); if s.cause.contains("onde de choc") { touche = true; break; } }
    assert!(s.notes.iter().any(|n| n.contains("se cabre")), "il prévient : {:?}", s.notes); assert!(touche, "l'onde de choc frappe qui reste près ({})", s.cause);
    let i = boss(&s); s.horde.foes[i].hp = 0.1 * max; run(&mut s, 0.1); assert_eq!(betes(&s), 3, "une dernière bête sous 15 %");
}

#[test]
fn l_acte_iii_la_forge_et_nexus() {
    use alw_core::recit::St; let ae = |p: [i32; 3]| alw_core::aetheria::world(p); let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } s.camp_do("quete a2_08 acceptee").unwrap();
    for o in ["vaincre", "archives", "choix"] { s.camp_do(&format!("objectif a2_08.{o}")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.flag("aeth_pont2")); assert!(s.quest_state("a2_09").active(), "l'acte III commence");
    let f = alw_core::aetheria::forge().clone(); println!("relais {:?} ; dalles {:?} ; NEXUS {:?} ; pièces {:?} ; porte {:?}", f.relais, f.dalles.iter().map(|d| d.len()).collect::<Vec<_>>(), f.nexus, f.pieces, f.porte);
    aller(&mut s, "pont2"); assert!(s.camp.done.contains("a2_09.pont"), "{:?}", s.camp.done); aller(&mut s, "forge"); run(&mut s, 0.5); assert!(s.camp.done.contains("a2_09.forge"));
    let places = Session::forge_places(); println!("automates : {} places", places.len()); assert!(places.len() >= 8);
    // une dalle foulée : l'alarme, les automates accourent
    let d = ae(f.dalles[0][6]); s.player.p = [d[0] as f64 + 0.5, d[1] as f64 + 1.0, d[2] as f64 + 0.5]; ready(&mut s); s.player.p = [d[0] as f64 + 0.5, d[1] as f64 + 1.0, d[2] as f64 + 0.5]; run(&mut s, 0.6);
    assert!(s.notes.iter().any(|n| n.contains("ALARME")), "{:?}", s.notes); let sp = alw_core::hostile::species("automate_forge").unwrap();
    let chasse = s.horde.foes.iter().filter(|x| x.sp == sp && x.state == alw_core::hostile::Ai::Poursuite).count(); println!("automates à vos trousses : {chasse}"); assert!(chasse >= 2);
    s.horde.foes.clear();
    // les relais : leurs leviers éteignent leurs dalles
    for i in 0..3 { let l = ae(f.relais[i]); s.player.p = [l[0] as f64 + 1.5, l[1] as f64, l[2] as f64 + 0.5]; ready(&mut s); assert!(s.lever_at(l), "le levier du relais {i}"); run(&mut s, 0.6); s.horde.foes.clear();
        assert!(s.flag(&format!("aeth_relais{}", i + 1))); assert_eq!(name(&s, ae(f.dalles[i][0])), "slate", "les dalles s'éteignent"); }
    assert!(s.camp.done.contains("a2_09.relais"), "{:?}", s.camp.done);
    // l'atelier, à pied depuis la bande de dalles
    let (lo, hi) = alw_core::aetheria::zone("atelier_dedans").unwrap(); let out = ae(f.dalles[1][f.dalles[1].len() / 2]); let start = [out[0], out[1] + 1, out[2]];
    s.player.p = [start[0] as f64 + 0.5, start[1] as f64, start[2] as f64 + 0.5]; ready(&mut s); let a_pied = on_entre_a_pied(&s, start, (lo, hi)); println!("on entre à pied dans l'atelier : {a_pied}");
    let (clo, chi) = alw_core::aetheria::zone("centrale_dedans").unwrap(); let c0 = ae(f.dalles[0][f.dalles[0].len() / 2]); let cs = [c0[0], c0[1] + 1, c0[2]]; s.player.p = [cs[0] as f64 + 0.5, cs[1] as f64, cs[2] as f64 + 0.5]; ready(&mut s);
    let centrale = on_entre_a_pied(&s, cs, (clo, chi)); println!("on entre à pied dans la centrale : {centrale}");
    let (alo, ahi) = alw_core::aetheria::zone("arsenal_dedans").unwrap(); let a0 = ae(f.dalles[2][f.dalles[2].len() / 2]); let as_ = [a0[0], a0[1] + 1, a0[2]]; s.player.p = [as_[0] as f64 + 0.5, as_[1] as f64, as_[2] as f64 + 0.5]; ready(&mut s);
    let arsenal_ferme = !on_entre_a_pied(&s, as_, (alo, ahi)); println!("l'arsenal est fermé : {arsenal_ferme}");
    aller(&mut s, "atelier_dedans"); run(&mut s, 0.6); skip(&mut s); run(&mut s, 0.3); assert_eq!(s.quest_state("a2_09"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_10").active());
    // NEXUS : examiné, ses composants paraissent quand on approche, on les ramasse, on le répare
    let n = s.npc("nexus").expect("NEXUS est là"); s.player.p = [n[0] + 1.5, n[1], n[2]]; ready(&mut s); s.talk_camp("nexus"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("NEXUS")), "{l:?}");
    repondre(&mut s, "Comment"); for _ in 0..6 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); } run(&mut s, 0.2); assert!(s.camp.done.contains("a2_10.nexus"), "{:?}", s.camp.done);
    for k in 0..3 { let p = ae(f.pieces[k]); s.player.p = [p[0] as f64 + 3.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.6); s.horde.foes.clear();
        println!("pièce {k} : au sol {:?}", s.loose.iter().map(|l| l.item).collect::<Vec<_>>()); s.collect_loose(); }
    for it in alw_core::titans::PIECES { assert_eq!(s.count(it), 1, "le composant {it} paraît et se ramasse"); }
    run(&mut s, 0.6); assert!(s.camp.done.contains("a2_10.composants"), "{:?}", s.camp.done);
    s.player.p = [n[0] + 1.5, n[1], n[2]]; ready(&mut s); s.talk_camp("nexus"); for _ in 0..6 { lire(&mut s); if s.camp_view().is_none() { break } s.camp_next(); } run(&mut s, 0.2);
    assert!(s.flag("aeth_nexus"), "NEXUS réparé"); assert_eq!(s.count("noyau_ether"), 0, "il a pris ses composants");
    // il vous suit jusqu'à la grille de l'arsenal, qui se lève
    let p = ae(f.porte); for k in 0..40 { let t = k as f64 / 40.0; let n0 = s.npc("nexus").unwrap(); let _ = n0; s.player.p = [n[0] + (p[0] as f64 + 0.5 - n[0]) * t, s.player.p[1], n[2] + (p[2] as f64 + 2.5 - n[2]) * t]; run(&mut s, 0.15); s.horde.foes.clear(); }
    s.player.p = [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 2.5]; for _ in 0..30 { run(&mut s, 0.1); s.horde.foes.clear(); if s.flag("aeth_arsenal") { break; } }
    println!("NEXUS {:?}, la porte {:?}", s.npc("nexus"), p); assert!(s.flag("aeth_arsenal"), "la grille se lève"); assert_eq!(name(&s, ae(f.grille[0])), "air");
    run(&mut s, 0.6); assert_eq!(s.quest_state("a2_10"), St::Terminee, "{:?}", s.camp.done);
    assert!(a_pied && centrale, "on entre à pied dans l'atelier et la centrale"); assert!(arsenal_ferme, "la grille ferme l'arsenal");
}

#[test]
fn la_forge_d_hephaistos_dans_le_volcan() {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s);
    let f = alw_core::aetheria::forge().clone(); let e = alw_core::aetheria::world(f.antre); let m = f.geants[0].0; let c = alw_core::aetheria::world([0, 0, 0]);
    let hall = [m[0] as i32 + c[0], m[1] as i32, m[2] as i32 + c[2]];
    // de l'arche jusqu'à l'enclume du maître des forges, à pied ; la montagne au-dessus de la halle
    // (quarante blocs dans le tunnel, de l'arche vers le cœur du volcan)
    let (v, fc) = (ae::volcan_centre(), ae::LANDS[1].1); let (dx, dz) = ((v[0] - fc[0]) as f64, (v[1] - fc[1]) as f64); let l = dx.hypot(dz);
    let start = [e[0] + (dx / l * 40.0).round() as i32, e[1], e[2] + (dz / l * 40.0).round() as i32]; s.player.p = [start[0] as f64 + 0.5, start[1] as f64, start[2] as f64 + 0.5]; ready(&mut s);
    let ok = on_entre_a_pied(&s, start, ([hall[0] - 3, hall[1] - 1, hall[2] - 3], [hall[0] + 3, hall[1] + 1, hall[2] + 3]));
    let roof = alw_core::aetheria::ground(hall[0] as f64 + 0.5, hall[2] as f64 + 0.5); println!("entrée {e:?} ; halle {hall:?} ; à pied {ok} ; relief au-dessus {roof:?} ; maisons et temples {:?}", f.lieux);
    assert!(ok, "on entre à pied dans la forge d'Héphaïstos"); assert!(roof.is_some_and(|r| r > hall[1] as f64 + 40.0), "sous la montagne");
    assert_eq!(f.lieux.len(), 5, "trois maisons de géants, deux temples");
}

#[test]
fn les_armes_de_l_eternite() {
    use alw_core::recit::St; let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.quest_state("a2_11").active()); assert!(s.npc("maitre").is_some(), "le maître des forges est à son enclume");
    // l'arsenal : ses chaînes, le patron qui paraît
    aller(&mut s, "arsenal_dedans"); run(&mut s, 0.8); s.horde.foes.clear(); assert!(s.camp.done.contains("a2_11.chaines"), "{:?}", s.camp.done);
    s.collect_loose(); assert_eq!(s.count("patron_ether"), 1, "le patron paraît, et se ramasse"); run(&mut s, 0.6); assert!(s.camp.done.contains("a2_11.patron"));
    // le maître des forges : il prend le patron, rend l'épée et le bouclier
    let m = s.npc("maitre").unwrap(); s.player.p = [m[0] + 2.5, m[1], m[2] + 2.5]; ready(&mut s); s.talk_camp("maitre"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("patron") || x.contains("Patron")), "{l:?}");
    for _ in 0..8 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); } run(&mut s, 0.6);
    assert_eq!(s.count("ether_sword"), 1); assert_eq!(s.count("ether_shield"), 1); assert_eq!(s.count("patron_ether"), 0); assert!(s.camp.done.contains("a2_11.bouclier"), "{:?}", s.camp.done);
    let (d, _) = alw_core::survival::weapon(Some("ether_sword")); let (d0, _) = alw_core::survival::weapon(Some("steel_sword")); println!("épée d'Éther {d:.1} ; acier {d0:.1}"); assert!(d > d0);
    s.camp.flags.insert("aeth_parade".into()); run(&mut s, 0.6); assert_eq!(s.quest_state("a2_11"), St::Terminee, "{:?}", s.camp.done);
}
#[test]
fn le_titan_de_bronze_dans_la_forge_primordiale() {
    use alw_core::{primordiale as pr, recit::St}; let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.quest_state("a2_12").active(), "la quête 12 commence");
    let p = ae::forge().primo.clone(); let w = |q: [i32; 3]| ae::world(q);
    // le maître des forges parle de la trempe ; la grille de la tour est ouverte
    let m = s.npc("maitre").unwrap(); s.player.p = [m[0] + 2.5, m[1], m[2] + 2.5]; ready(&mut s); s.talk_camp("maitre"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("trempe")), "{l:?}");
    skip(&mut s); run(&mut s, 0.5); assert!(s.camp.done.contains("a2_12.tour"), "{:?}", s.camp.done);
    // (devant la porte, côté Forge : du grand volcan vers le centre du territoire)
    let (v, fc) = (ae::volcan_centre(), ae::LANDS[1].1); let (dx, dz) = ((fc[0] - v[0]) as f64, (fc[1] - v[1]) as f64); let l = dx.hypot(dz); let (ox, oz) = ((dx / l * 3.0).round() as i32, (dz / l * 3.0).round() as i32);
    let door = w(p.porte[0]); s.player.p = [(door[0] + ox) as f64 + 0.5, door[1] as f64, (door[2] + oz) as f64 + 0.5]; ready(&mut s); run(&mut s, 0.5);
    assert!(p.porte.iter().all(|q| { let c = w(*q); s.world.get(c[0], c[1], c[2]) == Some(0) }), "la grille s'ouvre : {:?}", p.porte.iter().map(|q| name(&s, w(*q))).collect::<Vec<_>>());
    // de la halle jusqu'à la salle, à pied, par le colimaçon
    let start = [door[0] + ox, door[1], door[2] + oz]; let c = w(p.centre); let into = ([c[0] - 4, c[1] - 1, c[2] - 4], [c[0] + 4, c[1] + 1, c[2] + 4]);
    let ok = on_entre_a_pied(&s, start, into); println!("tour {door:?} ; salle {c:?} ; à pied {ok}"); assert!(ok, "on monte à pied jusqu'au moule");
    for k in 0..4 { assert!(name(&s, w(p.vannes[k])).starts_with("lever"), "la vanne {k} : {}", name(&s, w(p.vannes[k]))); }
    // la salle : le Titan s'éveille, la grille du couloir retombe ; l'objectif « descendre » est atteint
    s.player.p = [c[0] as f64 + 9.5, c[1] as f64, c[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.8); assert!(s.camp.done.contains("a2_12.descendre"), "{:?}", s.camp.done);
    let sp = alw_core::hostile::species(pr::BOSS).unwrap(); let boss = |s: &Session| s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("le Titan est là");
    let i = boss(&s); let max = s.horde.foes[i].max; println!("PV {max} ; taille {}", alw_core::hostile::bestiary().species[sp].size); assert_eq!(s.aeth.titan.phase, 1, "{:?}", s.notes);
    assert!(p.grille.iter().any(|q| name(&s, w(*q)) == "iron_bars"), "la grille du couloir retombe");
    // une vanne : dans le vide si le Titan est loin du moule, il chancelle et se fend s'il est dessus ; puis elle se recharge
    let ctr = Session::primo_centre(); let v0 = w(p.vannes[0]); s.player.p = [v0[0] as f64 + 0.5, v0[1] as f64, v0[2] as f64 + 0.5];
    let i = boss(&s); s.horde.foes[i].p = [ctr[0] + 10.0, ctr[1], ctr[2]]; assert!(s.lever_at(v0)); run(&mut s, 0.1); assert!(s.notes.iter().any(|n| n.contains("moule vide")), "{:?}", s.notes);
    let v1 = w(p.vannes[1]); s.player.p = [v1[0] as f64 + 0.5, v1[1] as f64, v1[2] as f64 + 0.5]; let i = boss(&s); s.horde.foes[i].p = ctr; let h0 = s.horde.foes[i].hp; assert!(s.lever_at(v1)); run(&mut s, 0.05);
    let i = boss(&s); println!("trempe : {h0:.1} -> {:.1}, chancelle {:.1}", s.horde.foes[i].hp, s.aeth.titan.stun); assert!(s.aeth.titan.stun > 3.0 && s.horde.foes[i].hp < h0 - 0.1 * max, "{:?}", s.notes);
    assert!(name(&s, v1).starts_with("lever") && !name(&s, v1).starts_with("lever_on"), "la vanne se relève");
    assert!(s.lever_at(v1)); run(&mut s, 0.05); assert!(s.notes.iter().any(|n| n.contains("pas encore pleine")), "elle se recharge : {:?}", s.notes);
    // l'onde de choc : il prévient, puis frappe qui reste près
    run(&mut s, 4.5); let mut touche = false; for _ in 0..300 { let i = boss(&s); let q = s.horde.foes[i].p; s.player.p = [q[0] + 2.0, q[1], q[2]]; s.horde.foes[i].broken = 0.0; s.vit = [100.0; 3]; run(&mut s, 0.05); if s.cause.contains("onde de choc") { touche = true; break; } }
    assert!(s.notes.iter().any(|n| n.contains("lève les deux poings")), "il prévient : {:?}", s.notes); assert!(touche, "l'onde frappe qui reste près ({})", s.cause);
    // phases 2 et 3
    let i = boss(&s); s.horde.foes[i].hp = 0.5 * max; run(&mut s, 0.1); assert_eq!(s.aeth.titan.phase, 2);
    let i = boss(&s); s.horde.foes[i].hp = 0.2 * max; run(&mut s, 0.1); assert_eq!(s.aeth.titan.phase, 3);
    // il tombe : la grille se relève, l'objectif est atteint ; le maître des forges termine la quête
    let i = boss(&s); s.horde.foes[i].hp = 0.0; s.horde.foes[i].dead = 0.01; s.player.p = [ctr[0] + 9.0, ctr[1], ctr[2]]; run(&mut s, 1.0);
    assert!(s.camp.done.contains("a2_12.vaincre"), "{:?} ; {:?}", s.camp.done, s.notes);
    let m = s.npc("maitre").unwrap(); s.player.p = [m[0] + 2.5, m[1], m[2] + 2.5]; ready(&mut s); s.talk_camp("maitre"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("silence") || x.contains("Le silence")), "{l:?}");
    repondre(&mut s, "Coupez"); skip(&mut s); run(&mut s, 0.6); assert_eq!(s.quest_state("a2_12"), St::Terminee, "{:?}", s.camp.done);
    assert!(s.flag("aeth_chaines_neutralisees") && s.flag("aeth_pont3") && s.quest_state("a2_13").active(), "le choix est gardé, le troisième pont s'ouvre");
}
#[test]
fn l_acte_iv_la_citadelle_rebelle_et_les_temoins() {
    use alw_core::recit::St; let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11", "a2_12"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.quest_state("a2_13").active() && s.flag("aeth_pont3"), "l'acte IV commence, le troisième pont est ouvert");
    let ci = ae::citadelle().clone(); let w = |q: [i32; 3]| ae::world(q);
    // le pont, puis la route : de la tête du pont jusque dans la cour de la forteresse, à pied, par les portes du poste
    aller(&mut s, "pont3"); skip(&mut s); run(&mut s, 0.5); assert!(s.camp.done.contains("a2_13.pont"), "{:?}", s.camp.done);
    for who in ["kessa", "oren", "lise", "brann"] { assert!(s.npc(who).is_some(), "{who} est placé"); }
    let e = ae::bridge_pt(2, ae::bridge_end(2) + 2, 0); let gy = ae::ground(e[0] as f64 + 0.5 + ae::DIMS[0].center[0] as f64, e[1] as f64 + 0.5 + ae::DIMS[0].center[1] as f64).unwrap() as i32;
    let start = w([e[0], gy + 1, e[1]]); let p = w(ci.poste); let into = ([p[0] - 3, p[1] - 3, p[2] - 3], [p[0] + 3, p[1] + 3, p[2] + 3]);
    s.player.p = [start[0] as f64 + 0.5, start[1] as f64, start[2] as f64 + 0.5]; ready(&mut s);
    assert!(on_entre_a_pied(&s, start, into), "du pont, on entre à pied dans le poste {start:?} -> {p:?}");
    let pr = w(ci.prison); s.player.p = [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5]; ready(&mut s); assert!(on_entre_a_pied(&s, p, ([pr[0] - 2, pr[1] - 2, pr[2] - 2], [pr[0] + 2, pr[1] + 2, pr[2] + 2])), "la porte de la prison s'atteint à pied {pr:?}");
    let f = w(ci.porte); s.player.p = [f[0] as f64 + 0.5, f[1] as f64, f[2] as f64 + 0.5]; ready(&mut s); let k = w(ci.kessa);
    assert!(on_entre_a_pied(&s, f, ([k[0] - 3, k[1] - 2, k[2] - 3], [k[0] + 3, k[1] + 2, k[2] + 3])), "de la porte de la forteresse jusqu'à Kessa {f:?} -> {k:?}");
    // les soldats du poste sont des gardes (ils voient, soupçonnent) ; rebelles et réfugiés sont là
    let n_sold = s.aeth.folk.iter().filter(|x| matches!(x.kind, 6 | 7) && (x.p[0] - p[0] as f64).hypot(x.p[2] - p[2] as f64) < 120.0).count();
    let n_reb = s.aeth.folk.iter().filter(|x| x.kind == 8 && (x.p[0] - w(ci.fort)[0] as f64).hypot(x.p[2] - w(ci.fort)[2] as f64) < 60.0).count(); println!("soldats {n_sold}, rebelles {n_reb}"); assert!(n_sold >= 8 && n_reb >= 6);
    // la forteresse, Kessa, les trois témoins, la comparaison (deux fausses pistes, puis la bonne), l'entrée de la prison
    aller(&mut s, "fort"); skip(&mut s); run(&mut s, 0.5); assert!(s.camp.done.contains("a2_13.fort"), "{:?}", s.camp.done);
    let talk = |s: &mut Session, who: &str| { let m = s.npc(who).unwrap(); s.player.p = [m[0] + 1.5, m[1], m[2] + 1.5]; ready(s); s.talk_camp(who); };
    talk(&mut s, "kessa"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("menottes")), "{l:?}"); repondre(&mut s, "Je viens"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("disparus")), "{l:?}"); skip(&mut s); run(&mut s, 0.3);
    assert!(s.camp.done.contains("a2_13.rebelles"));
    for (who, mot) in [("oren", "Talen"), ("lise", "Maëla"), ("brann", "Effondrées")] { talk(&mut s, who); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains(mot)), "{who} : {l:?}"); skip(&mut s); run(&mut s, 0.6); }
    assert!(s.flag("aeth_temoins") && s.camp.done.contains("a2_13.temoins"), "{:?}", s.camp.done);
    talk(&mut s, "kessa"); lire(&mut s); repondre(&mut s, "Aux mines"); lire(&mut s); repondre(&mut s, "Reprenons"); lire(&mut s); repondre(&mut s, "On les exécute"); lire(&mut s); repondre(&mut s, "Reprenons"); lire(&mut s);
    assert!(!s.camp.done.contains("a2_13.comparer"), "une fausse piste ne compte pas"); repondre(&mut s, "Nulle part"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Sans-Noms")), "{l:?}"); skip(&mut s); run(&mut s, 0.3);
    assert!(s.camp.done.contains("a2_13.comparer"));
    s.player.p = [pr[0] as f64 + 0.5, pr[1] as f64, pr[2] as f64 - 6.5]; ready(&mut s); run(&mut s, 1.2); skip(&mut s); run(&mut s, 0.5);
    assert_eq!(s.quest_state("a2_13"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_14") != St::Indisponible, "la quête 14 suit");
}
/// Comme `on_entre_a_pied`, mais sans jamais poser le pied dans la boîte `evite`.
fn a_pied_sans(s: &Session, from: [i32; 3], into: ([i32; 3], [i32; 3]), evite: ([i32; 3], [i32; 3])) -> bool {
    let free = |x: i32, y: i32, z: i32| { let a = s.world.get(x, y, z).unwrap_or(1); let b = s.world.get(x, y + 1, z).unwrap_or(1); let f = s.world.get(x, y - 1, z).unwrap_or(0);
        !alw_core::blocks::is_solid(a) && !alw_core::blocks::is_solid(b) && alw_core::blocks::is_solid(f) };
    let dans = |p: [i32; 3], b: ([i32; 3], [i32; 3])| (0..3).all(|i| p[i] >= b.0[i] && p[i] <= b.1[i]);
    let mut seen = std::collections::HashSet::new(); let mut q = std::collections::VecDeque::new(); q.push_back(from); seen.insert(from);
    while let Some(p) = q.pop_front() { if seen.len() > 60000 { return false; } if dans(p, into) { return true; }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for dy in [0, 1, -1, -2] { let n = [p[0] + dx, p[1] + dy, p[2] + dz]; if (n[0] - from[0]).abs() > 80 || (n[2] - from[2]).abs() > 80 || dans(n, evite) { continue; }
            if free(n[0], n[1], n[2]) && (dy <= 0 || !alw_core::blocks::is_solid(s.world.get(p[0], p[1] + 2, p[2]).unwrap_or(1))) { if seen.insert(n) { q.push_back(n); } break; } } } }
    false
}
#[test]
fn la_prison_des_sans_noms() {
    use alw_core::recit::St; let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11", "a2_12", "a2_13"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.quest_state("a2_14").active()); for who in ["kessa", "oren", "lise", "brann"] { if s.npc(who).is_none() { s.camp_do(&format!("place {who}")).unwrap(); } }
    let p = ae::citadelle().cachots.clone(); let w = |q: [i32; 3]| ae::world(q);
    // de la descente jusqu'au corps de garde, à pied ; puis jusqu'à la salle de surveillance sans fouler le couloir (par le conduit)
    let haut = w(p.haut); s.player.p = [haut[0] as f64 + 0.5, haut[1] as f64, haut[2] as f64 + 0.5]; ready(&mut s); let bas = w(p.bas);
    assert!(on_entre_a_pied(&s, haut, ([bas[0] - 2, bas[1] - 1, bas[2] - 2], [bas[0] + 2, bas[1] + 1, bas[2] + 2])), "on descend à pied {haut:?} -> {bas:?}");
    s.player.p = [bas[0] as f64 + 0.5, bas[1] as f64, bas[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.5); skip(&mut s); run(&mut s, 0.3);
    assert!(s.camp.done.contains("a2_14.descendre"), "{:?}", s.camp.done);
    let (sl, sh) = (w(p.salle.0), w(p.salle.1)); let (cl, ch) = (w(p.cellules.0), w(p.cellules.1)); let couloir = ([sh[0] + 1, cl[1], cl[2] + 5], [ch[0], ch[1], ch[2] - 5]);
    let conduit = ([sl[0] - 2, cl[1], ch[2] - 4], [ch[0] + 14, ch[1], ch[2] + 6]); // le conduit, au sud des cellules
    assert!(a_pied_sans(&s, bas, (sl, sh), conduit), "par le couloir (sans le conduit), on atteint la salle de surveillance");
    assert!(a_pied_sans(&s, bas, (sl, sh), couloir), "par le conduit de maintenance aussi, sans passer devant les yeux");
    let gardes = s.aeth.folk.iter().filter(|x| matches!(x.kind, 6 | 7) && x.p[0] >= cl[0] as f64 - 12.0 && x.p[0] <= ch[0] as f64 + 12.0 && (x.p[2] - (cl[2] + ch[2]) as f64 * 0.5).abs() < 16.0 && x.p[1] < (cl[1] + 3) as f64).count();
    let detenus = s.aeth.folk.iter().filter(|x| x.pose == 2 && x.p[1] < (cl[1] + 3) as f64 && (x.p[2] - (cl[2] + ch[2]) as f64 * 0.5).abs() < 10.0).count(); println!("gardes du bas {gardes}, détenus {detenus}"); assert!(gardes >= 2 && detenus >= 5, "les gardes et les prisonniers ont trouvé le sol du bas");
    // un œil : face à lui dans le couloir, l'alarme se donne
    let (e, _, _) = p.yeux[1]; let c = ae::DIMS[0].center; let mut alarme = false;
    for _ in 0..400 { let cap = s.oeil_cap(1); let at = [e[0] + c[0] as f64 + cap.sin() * 4.0, (cl[1] + 1) as f64, e[2] + c[1] as f64 + cap.cos() * 4.0]; s.player.p = at; s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); if s.flag("aeth_prison_alarme") { alarme = true; break; } }
    assert!(alarme, "un œil de cristal donne l'alarme : {:?}", s.notes);
    // le pupitre les éteint
    let q = w(p.pupitre); s.player.p = [q[0] as f64 + 1.5, (q[1] - 1) as f64, q[2] as f64 + 0.5]; assert!(s.lever_at(q)); run(&mut s, 0.2);
    assert!(s.flag("aeth_yeux_coupes")); skip(&mut s); run(&mut s, 0.3); assert!(s.camp.done.contains("a2_14.yeux"), "{:?}", s.camp.done);
    // les archives : le registre sur la table ; on le prend ; Kessa le lit
    let a = w(p.archives); s.player.p = [a[0] as f64 + 0.5, a[1] as f64, a[2] as f64 + 1.5]; ready(&mut s); run(&mut s, 2.0); skip(&mut s); run(&mut s, 0.3);
    assert_eq!(s.count("registre_sans_noms"), 1, "le registre est ramassé"); assert!(s.camp.done.contains("a2_14.registre"), "{:?}", s.camp.done);
    let m = s.npc("kessa").unwrap(); s.player.p = [m[0] + 1.5, m[1], m[2] + 1.5]; ready(&mut s); s.talk_camp("kessa"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("ingénieure du Puits")), "{l:?}");
    skip(&mut s); run(&mut s, 0.5); assert_eq!(s.quest_state("a2_14"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_15") != St::Indisponible);
}
/// Jusqu'à la Fosse : les quêtes 15 et 16 jusqu'au réveil du Geôlier (le dossier, le levier, la Fosse).
fn jusqu_a_la_fosse() -> Session {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11", "a2_12", "a2_13", "a2_14"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.quest_state("a2_15").active()); for who in ["kessa", "oren", "lise", "brann"] { if s.npc(who).is_none() { s.camp_do(&format!("place {who}")).unwrap(); } }
    let p = ae::citadelle().cachots.clone(); let w = |q: [i32; 3]| ae::world(q); let near = |q: [i32; 3], r: i32| ([q[0] - r, q[1] - 1, q[2] - r], [q[0] + r, q[1] + 1, q[2] + r]);
    // à pied : du bas de la descente à la cellule de la mère, de la cellule à la Fosse, de la Fosse à la sortie au jour
    let bas = w(p.bas); s.player.p = [bas[0] as f64 + 0.5, bas[1] as f64, bas[2] as f64 + 0.5]; ready(&mut s);
    let devant = { let m = w(p.mere); [m[0], m[1], m[2] + 5] }; assert!(on_entre_a_pied(&s, bas, near(devant, 1)), "du niveau du haut jusque devant la cellule de la mère");
    let m = w(p.mere); s.player.p = [m[0] as f64 + 0.5, m[1] as f64, m[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.6); skip(&mut s); run(&mut s, 0.3);
    assert!(s.camp.done.contains("a2_15.descendre") && s.npc("iriane").is_some(), "{:?}", s.camp.done);
    let g = w(p.galerie); s.player.p = [g[0] as f64 + 0.5, g[1] as f64, g[2] as f64 + 0.5]; ready(&mut s); assert!(on_entre_a_pied(&s, g, near(w(p.sortie), 2)), "de la galerie à la sortie au jour");
    let so = w(p.sortie); s.player.p = [so[0] as f64 + 0.5, so[1] as f64, so[2] as f64 - 3.5]; ready(&mut s);
    let gy = (0..120).rev().find(|y| s.world.get(so[0], *y, so[2] - 4).is_some_and(alw_core::blocks::is_solid)).unwrap_or(0); println!("sortie {so:?}, sol devant {gy}"); assert!((gy - so[1] + 1).abs() <= 3, "la sortie débouche au niveau du sol");
    // la mère, le dossier, le levier
    s.talk_camp("iriane"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("vous n'avez pas") || x.contains("Qui êtes-vous")), "{l:?}"); repondre(&mut s, "Naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Iriane")), "{l:?}"); skip(&mut s); run(&mut s, 0.3);
    assert!(s.camp.done.contains("a2_15.mere"));
    let b = w(p.bureau); s.player.p = [b[0] as f64 + 0.5, b[1] as f64, b[2] as f64 + 1.5]; ready(&mut s); run(&mut s, 2.0); assert_eq!(s.count("dossier_puits"), 1, "le dossier est ramassé");
    let q = w(p.levier); assert!(s.lever_at(q)); run(&mut s, 0.3); skip(&mut s); run(&mut s, 0.3);
    assert!(s.flag("aeth_cellules_ouvertes") && p.barreaux.iter().all(|b| { let c = w(*b); s.world.get(c[0], c[1], c[2]) == Some(0) }), "les cellules s'ouvrent");
    assert!(s.quest_state("a2_16").active(), "{:?}", s.camp.done);
    assert!(on_entre_a_pied(&s, m, near(w(p.fosse_c), 3)), "de la cellule ouverte jusqu'à la Fosse");
    // la Fosse : le Geôlier s'éveille
    let c = w(p.fosse_c); s.player.p = [c[0] as f64 + 6.5, c[1] as f64, c[2] as f64 + 0.5]; ready(&mut s); run(&mut s, 0.8); skip(&mut s); run(&mut s, 0.3);
    assert!(s.camp.done.contains("a2_16.fosse")); assert_eq!(s.aeth.geolier.phase, 1, "{:?}", s.notes); s
}
fn le_geolier(s: &Session) -> usize { let sp = alw_core::hostile::species(alw_core::geolier::BOSS).unwrap(); s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("le Geôlier est là") }
#[test]
fn le_geolier_eternel_et_l_evacuation() {
    use alw_core::recit::St; let mut s = jusqu_a_la_fosse(); let p = ae::citadelle().cachots.clone(); let w = |q: [i32; 3]| ae::world(q); let c = w(p.fosse_c);
    assert!(p.grilles.iter().any(|q| name(&s, w(*q)) == "iron_bars"), "la grille de la Fosse retombe");
    // la chaîne : il la fait tournoyer, puis vous ramène à lui
    let mut tire = false; for _ in 0..600 { let i = le_geolier(&s); let f = s.horde.foes[i].p; s.player.p = [f[0] + 7.0, f[1], f[2]]; s.player.v = [0.0; 3]; s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); if s.cause.contains("chaîne") { tire = true; break; } }
    assert!(tire && s.notes.iter().any(|n| n.contains("tournoyer")), "la chaîne : {:?}", s.notes); println!("tiré : vitesse {:?}", s.player.v);
    // phase 2 : les bouches de feu rougissent, puis brûlent qui reste dessus
    let i = le_geolier(&s); let max = s.horde.foes[i].max; s.horde.foes[i].hp = 0.5 * max; run(&mut s, 0.1); assert_eq!(s.aeth.geolier.phase, 2);
    let mut vu1 = false; let mut brule = false;
    for _ in 0..900 { let k = (0..4).find(|k| s.bouche_etat(*k) > 0); if let Some(k) = k { if s.bouche_etat(k) == 1 { vu1 = true; } let b = w(p.bouches[k]); s.player.p = [b[0] as f64 + 0.5, b[1] as f64, b[2] as f64 + 0.5]; }
        s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); if s.cause.contains("bouches de feu") { brule = true; break; } }
    assert!(vu1 && brule, "les bouches préviennent puis brûlent ({vu1}, {brule})");
    // phase 3 : il fuit, la grille se relève, la prison s'effondre
    let i = le_geolier(&s); s.horde.foes[i].hp = 0.25 * max; s.player.p = [c[0] as f64 + 6.5, c[1] as f64, c[2] as f64 + 0.5]; run(&mut s, 0.2);
    assert_eq!(s.aeth.geolier.phase, 3); assert!(s.aeth.geolier.fuit.is_some() && s.aeth.geolier.chute.is_some()); assert!(p.grilles.iter().all(|q| name(&s, w(*q)) != "iron_bars"), "la grille se relève");
    skip(&mut s); run(&mut s, 0.3); assert!(s.camp.done.contains("a2_16.geolier"));
    // on retourne faire sortir la mère de Naelia ; il s'échappe ; l'effondrement finit
    let m = s.npc("iriane").unwrap(); s.player.p = [m[0] + 1.0, m[1], m[2] + 0.5]; ready(&mut s); s.talk_camp("iriane"); lire(&mut s); repondre(&mut s, "Suivez-moi"); lire(&mut s); skip(&mut s); run(&mut s, 0.3);
    assert!(s.flag("aeth_mere_sauvee") && s.npc("iriane").is_none());
    for _ in 0..55 { s.vit = [100.0; 3]; run(&mut s, 1.0); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.flag("aeth_effondrement_fini") && !s.flag("aeth_mere_morte") && s.flag("aeth_geolier_enfui"), "{:?}", s.notes.iter().rev().take(6).collect::<Vec<_>>());
    // Kessa : publier les preuves ; le quatrième pont, la lame stabilisée ; la mère attend à la forteresse
    let k = s.npc("kessa").unwrap(); s.player.p = [k[0] + 1.5, k[1], k[2] + 1.5]; ready(&mut s); s.talk_camp("kessa"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Vivante")), "{l:?}");
    repondre(&mut s, "Publions"); lire(&mut s); skip(&mut s); run(&mut s, 0.6);
    assert_eq!(s.quest_state("a2_16"), St::Terminee, "{:?}", s.camp.done); assert!(s.flag("aeth_preuves_publiees") && s.flag("aeth_pont4") && s.flag("aeth_lame2"));
    run(&mut s, 1.0); assert!(s.npc("iriane").is_some(), "Iriane attend à la forteresse");
}
#[test]
fn poursuivre_le_geolier_coute_la_mere_de_naelia() {
    let mut s = jusqu_a_la_fosse(); let max = s.horde.foes[le_geolier(&s)].max;
    let i = le_geolier(&s); s.horde.foes[i].hp = 0.25 * max; run(&mut s, 0.2); assert!(s.aeth.geolier.fuit.is_some());
    // on le poursuit dans la galerie et on l'abat
    run(&mut s, 3.0); let i = le_geolier(&s); s.horde.foes[i].hp = 0.0; s.horde.foes[i].dead = 0.01; run(&mut s, 0.5);
    assert!(s.flag("aeth_geolier_mort") && !s.flag("aeth_geolier_enfui"), "{:?}", s.notes.iter().rev().take(4).collect::<Vec<_>>());
    for _ in 0..55 { s.vit = [100.0; 3]; run(&mut s, 1.0); }
    assert!(s.flag("aeth_mere_morte") && s.npc("iriane").is_none(), "la mère n'est pas sortie à temps");
    skip(&mut s); run(&mut s, 0.3); assert!(s.camp.done.contains("a2_16.effondrement"));
    let k = s.npc("kessa").unwrap(); s.player.p = [k[0] + 1.5, k[1], k[2] + 1.5]; ready(&mut s); s.talk_camp("kessa"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("gravats")), "{l:?}");
}
#[test]
fn les_pouvoirs_d_ether() {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    assert!(s.pouvoir().contains("aucun pouvoir"));
    for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } run(&mut s, 0.3);
    assert_eq!(s.pouvoirs(), vec![0], "la Vision vient avec la fin de l'acte II"); assert_eq!(s.count("stabilisateur"), 1);
    for q in ["a2_09", "a2_10", "a2_11", "a2_12", "a2_13", "a2_14", "a2_15", "a2_16"] { s.camp_do(&format!("quete {q} terminee")).unwrap(); } run(&mut s, 0.3);
    assert_eq!(s.pouvoirs(), vec![0, 1, 2]); assert_eq!(s.count("stabilisateur"), 3, "un stabilisateur par acte");
    s.aeth.ether = 100.0;
    // la Vision
    s.aeth.pouvoirs.sel = 0; let m = s.pouvoir(); assert!(m.contains("Vision") && s.aeth.pouvoirs.vision > 7.0, "{m}"); assert!((s.aeth.ether - 95.0).abs() < 0.5);
    assert!(s.pouvoir().contains("encore"), "la recharge");
    // la Foudre : un automate devant soi, surchargé (double dégâts)
    let me = s.player.p; let k = alw_core::hostile::species("automate_forge").unwrap(); let at = [me[0] + 6.0, me[1], me[2]];
    let i = s.horde.put(k, at, 0.0, false); s.horde.foes[i].kept = true; let h0 = s.horde.foes[i].hp;
    s.player.yaw = std::f64::consts::FRAC_PI_2; s.player.pitch = -0.08; s.aeth.pouvoirs.sel = 1; let m = s.pouvoir(); println!("{m} ; {h0} -> {}", s.horde.foes[i].hp);
    assert!(m.contains("surchargé") && s.horde.foes[i].hp < h0 - 12.0, "{m}"); assert!(s.aeth.pouvoirs.eclair.is_some());
    // l'Onde de choc : ce qui est autour est repoussé et ébranlé ; un mur fissuré tombe
    let c = [me[0].floor() as i32, me[1].floor() as i32, me[2].floor() as i32]; let cw = alw_core::blocks::by_name("cracked_wall").unwrap(); assert!(s.world.edit(c[0] - 3, c[1] + 1, c[2], cw));
    let j = s.horde.put(k, [me[0], me[1], me[2] + 3.0], 0.0, false); s.horde.foes[j].kept = true; let h1 = s.horde.foes[j].hp;
    s.aeth.ether = 100.0; s.aeth.pouvoirs.sel = 2; let m = s.pouvoir(); println!("{m}");
    assert!(s.world.get(c[0] - 3, c[1] + 1, c[2]) == Some(0), "le mur fissuré est tombé : {m}"); assert!(s.horde.foes[j].hp < h1);
    // sans assez d'Éther, rien ne part
    s.aeth.ether = 3.0; s.aeth.pouvoirs.cd = [0.0; 8]; s.aeth.pouvoirs.sel = 1; assert!(s.pouvoir().contains("pas assez"));
    assert!(s.pouvoir_suivant().contains("Onde"));
    // la Barrière énergétique arrête les coups six secondes ; le Voile d'Éther dure huit secondes, pas plus
    for f in ["aeth_pouvoir_barriere", "aeth_pouvoir_voile"] { s.camp.flags.insert(f.into()); }
    s.aeth.ether = 100.0; s.aeth.pouvoirs.cd = [0.0; 8]; s.aeth.pouvoirs.sel = 6; let m = s.pouvoir(); assert!(m.contains("Barrière") && (s.aeth.ether - 70.0).abs() < 0.5, "{m}");
    let v0 = s.vit[0]; s.hurt(6.0); assert_eq!(s.vit[0], v0, "la Barrière arrête le coup"); run(&mut s, 6.5); s.hurt(1.0); assert!(s.vit[0] < v0, "après six secondes, on est de nouveau à découvert");
    s.aeth.pouvoirs.sel = 7; let m = s.pouvoir(); assert!(m.contains("Voile") && s.aeth.pouvoirs.voile > 7.0, "{m}"); assert!(s.pouvoir().contains("encore"), "sa recharge");
    run(&mut s, 8.5); assert_eq!(s.aeth.pouvoirs.voile, 0.0, "le Voile ne dure pas");
}

/// Le même chemin à pied, mais on saute aussi par-dessus un trou d'une case (au même niveau, ou un plus bas).
fn en_sautant(s: &Session, from: [i32; 3], into: ([i32; 3], [i32; 3])) -> bool {
    let free = |x: i32, y: i32, z: i32| { let a = s.world.get(x, y, z).unwrap_or(1); let b = s.world.get(x, y + 1, z).unwrap_or(1); let f = s.world.get(x, y - 1, z).unwrap_or(0);
        !alw_core::blocks::is_solid(a) && !alw_core::blocks::is_solid(b) && alw_core::blocks::is_solid(f) };
    let air = |x: i32, y: i32, z: i32| (0..3).all(|d| !alw_core::blocks::is_solid(s.world.get(x, y + d, z).unwrap_or(1)));
    let mut seen = std::collections::HashSet::new(); let mut q = std::collections::VecDeque::new(); q.push_back(from); seen.insert(from);
    while let Some(p) = q.pop_front() { if seen.len() > 60000 { return false; } if (0..3).all(|i| p[i] >= into.0[i] && p[i] <= into.1[i]) { return true; }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            for dy in [0, 1, -1, -2] { let n = [p[0] + dx, p[1] + dy, p[2] + dz]; if free(n[0], n[1], n[2]) && (dy <= 0 || !alw_core::blocks::is_solid(s.world.get(p[0], p[1] + 2, p[2]).unwrap_or(1))) { if seen.insert(n) { q.push_back(n); } break; } }
            if air(p[0] + dx, p[1], p[2] + dz) && !free(p[0] + dx, p[1], p[2] + dz) { for dy in [0, -1] { let n = [p[0] + 2 * dx, p[1] + dy, p[2] + 2 * dz]; if free(n[0], n[1], n[2]) { if seen.insert(n) { q.push_back(n); } break; } } } } }
    false
}
/// Tourner le regard vers un point (le centre d'une case, par exemple).
fn viser(s: &mut Session, t: [f64; 3]) { let e = [s.player.p[0], s.player.p[1] + 1.5, s.player.p[2]]; let d = [t[0] - e[0], t[1] - e[1], t[2] - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].atan2(d[0].hypot(d[2])); }
fn centre(q: [i32; 3]) -> [f64; 3] { [q[0] as f64 + 0.5, q[1] as f64 + 0.5, q[2] as f64 + 0.5] }
fn au_debut_de(q: &str) -> Session {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5); s.set_creative(false);
    let n: usize = q[3..].parse().unwrap(); for k in 1..n { s.camp_do(&format!("quete a2_{k:02} terminee")).unwrap(); } skip(&mut s); run(&mut s, 0.3);
    assert!(s.quest_state(q).active(), "la quête {q} commence"); s.notes.clear(); s
}
/// Se tenir en `at` (local, les pieds), charger, laisser passer un instant.
/// Un point du Sanctuaire interdit donné dans son ancien repère (avant le plan directeur) : on le déplace et le tourne avec lui.
fn so(q: [i32; 3]) -> [i32; 3] { ae::world(ae::depuis_ancien(3, q)) }
fn sof(a: [f64; 3]) -> [f64; 3] { let (u, w) = ae::depuis_ancien_f(3, a[0], a[2]); [u, a[1], w] } // (local, comme `etre` l'attend)
fn etre(s: &mut Session, at: [f64; 3]) { let w = ae::world([at[0].floor() as i32, 0, at[2].floor() as i32]); s.player.p = [w[0] as f64 + (at[0] - at[0].floor()), at[1], w[2] as f64 + (at[2] - at[2].floor())]; s.player.v = [0.0; 3]; ready(s); skip(s); run(s, 1.0); }

#[test]
fn le_sanctuaire_interdit_et_la_telekinesie() {
    use alw_core::{pouvoirs::TK, recit::St};
    let mut s = au_debut_de("a2_17"); assert!(s.flag("aeth_pont4"), "le quatrième pont s'est ouvert à la fin de l'acte IV");
    let z = ae::infini().clone(); let w = |q: [i32; 3]| ae::world(q);
    // le Sanctuaire : l'avenue, à pied depuis le bout du pont
    let e = ae::bridge_pt(3, ae::bridge_end(3) - 4, 0); let gy = ae::land_height(3, e[0] as f64 + 0.5, e[1] as f64 + 6.5).unwrap_or(ae::L0);
    etre(&mut s, [e[0] as f64 + 0.5, gy as f64 + 1.0, e[1] as f64 + 6.5]); assert!(s.camp.done.contains("a2_17.pont"), "{:?}", s.camp.done);
    // la colonne d'anomalie soulève jusqu'au rocher de la stèle ; on y tombe doucement
    let c = &z.colonnes[0]; let base = [c.a[0] as f64 + 1.0, c.y0 as f64, c.a[1] as f64 + 1.0]; etre(&mut s, base);
    let mut top: f64 = 0.0; for _ in 0..150 { run(&mut s, 1.0 / 30.0); top = top.max(s.player.p[1]); } println!("colonne : du pied {} au sommet {top:.1} (rocher {})", c.y0, z.stele[1]);
    assert!(top > z.stele[1] as f64 - 0.5, "la colonne soulève jusqu'au dessus du rocher");
    // la chute dans un champ d'air lent ne blesse pas : de vingt blocs de haut, on reste indemne
    let fx = (z.stele[0] - 14) as f64 + 0.5; let gy = ae::land_height(3, fx, z.stele[2] as f64 + 0.5 - 6.0).unwrap(); etre(&mut s, [fx, z.stele[1] as f64 + 4.0, z.stele[2] as f64 + 0.5 - 6.0]);
    s.vit = [100.0; 3]; let mut low: f64 = 0.0; for _ in 0..240 { s.tick(DT, Input::default(), Actions::default()); low = low.min(s.player.v[1]); if s.player.ground { break; } }
    println!("chute de {} blocs : vitesse au plus {low:.1}, santé {:.0}", z.stele[1] + 4 - gy, s.vit[0]); assert!(s.player.ground && s.vit[0] > 99.0, "on se pose sans mal ({})", s.cause);
    // la stèle : on la touche, la télékinésie vient
    etre(&mut s, [z.stele[0] as f64 + 0.5, z.stele[1] as f64, z.stele[2] as f64 + 0.5]); assert!(s.camp.done.contains("a2_17.anomalie") && s.camp.done.contains("a2_17.stele"), "{:?}", s.camp.done);
    assert!(s.pouvoirs().contains(&TK) && s.aeth.pouvoirs.sel == TK);
    // le parvis : trois dalles, trois blocs ; la porte est close
    etre(&mut s, sof([0.5, z.gp as f64 + 1.0, 612.5])); assert!(s.camp.done.contains("a2_17.parvis"), "{:?}", s.camp.done);
    assert!(z.porte.iter().all(|q| name(&s, w(*q)) == "aether_glass") && z.blocs.iter().all(|q| name(&s, w(*q)) == "push_block"));
    s.aeth.ether = 100.0;
    // poser un bloc sur une dalle : le saisir (à sa distance), viser la dalle, le lâcher
    let poser = |s: &mut Session, prise: [f64; 3], bloc: [i32; 3], d: usize| {
        etre(s, prise); s.aeth.pouvoirs.cd = [0.0; 8]; viser(s, centre(w(bloc))); let m = s.pouvoir(); assert!(m.contains("flotte"), "{m}"); let (_, dist) = s.aeth.pouvoirs.tenu.unwrap();
        // on marche jusqu'à la dalle, en le tenant (il suit le regard)
        let p = w(z.dalles[d]); let l = z.dalles[d]; let (a0, b0) = (s.player.p, ae::world([l[0], 0, l[2]])); let dest = [b0[0] as f64 + 0.5, a0[1], b0[2] as f64 - 3.5];
        run(s, 0.2); for k in 1..=30 { let t = k as f64 / 30.0; s.player.p = [a0[0] + (dest[0] - a0[0]) * t, a0[1], a0[2] + (dest[2] - a0[2]) * t]; s.player.v = [0.0; 3]; viser(s, [p[0] as f64 + 0.5, p[1] as f64 + 3.0, p[2] as f64 + 0.5]); run(s, 0.05); }
        assert!(s.aeth.pouvoirs.tenu.is_some(), "on le tient encore");
        viser(s, [p[0] as f64 + 0.5, p[1] as f64 + 0.2, p[2] as f64 + 0.5]); run(s, 0.1); let (now, _) = s.aeth.pouvoirs.tenu.unwrap(); println!("saisi à {dist:.1} ; au-dessus de la dalle : {now:?} (dalle {p:?})");
        s.aeth.pouvoirs.cd = [0.0; 8]; let m = s.pouvoir(); println!("{m}"); run(s, 0.3); assert!(name(s, [p[0], p[1] + 1, p[2]]) == "push_block" && name(s, p).starts_with("pressure_plate_on"), "le bloc est sur la dalle {d} : {} / {}", name(s, [p[0], p[1] + 1, p[2]]), name(s, p));
    };
    // 1. celui de l'esplanade
    poser(&mut s, sof([-8.5, z.gp as f64 + 1.0, 612.5]), z.blocs[0], 0);
    // 2. celui que l'anomalie tient en l'air, à huit blocs : hors d'atteinte à la main
    poser(&mut s, sof([14.5, z.gp as f64 + 1.0, 604.5]), z.blocs[1], 2);
    // 3. celui du puits : le levier du haut du pilier, de loin ; la grille s'escamote ; on le tire du fond
    let lv = w(z.levier_puits); etre(&mut s, sof([-20.5, z.gp as f64 + 1.0, 615.5])); s.aeth.pouvoirs.cd = [0.0; 8]; viser(&mut s, [lv[0] as f64 + 0.5, lv[1] as f64 + 0.8, lv[2] as f64 + 0.5]); let m = s.pouvoir(); assert!(m.contains("bascule"), "{m}"); run(&mut s, 0.4);
    assert!(z.grille_puits.iter().all(|q| name(&s, w(*q)) == "air"), "la grille du puits s'est escamotée");
    poser(&mut s, sof([-23.5, z.gp as f64 + 1.0, 616.2]), z.blocs[2], 1); run(&mut s, 0.5);
    assert!(s.flag("aeth_infini_ouvert") && z.porte.iter().all(|q| name(&s, w(*q)) == "air"), "la porte s'ouvre : {:?}", s.notes);
    skip(&mut s); run(&mut s, 0.5); assert_eq!(s.quest_state("a2_17"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_18").active());
}

#[test]
fn le_temple_de_l_infini() {
    use alw_core::recit::St;
    let mut s = au_debut_de("a2_18"); let z = ae::infini().clone(); let w = |q: [i32; 3]| ae::world(q); let f = z.f;
    s.camp.flags.insert("aeth_pouvoir_telekinesie".into()); s.camp.flags.insert("aeth_pouvoir_vision".into()); s.aeth.ether = 100.0;
    // la porte : les trois dalles chargées
    etre(&mut s, sof([0.5, z.gp as f64 + 1.0, 612.5])); for d in &z.dalles { let p = w(*d); assert!(s.world.edit(p[0], p[1] + 1, p[2], by_name("push_block").unwrap())); } run(&mut s, 0.5);
    assert!(s.flag("aeth_infini_ouvert"));
    // depuis le parvis, à pied, on entre dans la salle des Équilibres, mais la tranchée arrête
    let r1 = (w(z.salles[1].0), w(z.salles[1].1)); let piv = (w(z.salles[2].0), w(z.salles[2].1)); let sus = (w(z.salles[3].0), w(z.salles[3].1));
    let parvis = so([0, z.gp + 1, 612]); assert!(on_entre_a_pied(&s, parvis, ([r1.0[0], f + 1, r1.0[2]], [r1.1[0], f + 1, r1.1[2]]) /* (la salle tourne avec le temple : toute sa largeur) */), "on entre dans le temple");
    let nord = so([0, f + 1, 631]); assert!(!on_entre_a_pied(&s, nord, piv), "sans pont, la tranchée arrête");
    // le bloc de la salle, sur la dalle de l'autre rive : le pont d'Éther naît
    etre(&mut s, sof([0.5, f as f64 + 1.0, 631.5])); s.aeth.pouvoirs.sel = alw_core::pouvoirs::TK; viser(&mut s, centre(w(z.bloc1))); s.aeth.pouvoirs.cd = [0.0; 8]; assert!(s.pouvoir().contains("flotte"));
    let p = w(z.dalle1); viser(&mut s, [p[0] as f64 + 0.5, p[1] as f64 + 0.2, p[2] as f64 + 0.5]); run(&mut s, 0.1); s.aeth.pouvoirs.cd = [0.0; 8]; let m = s.pouvoir(); println!("{m} ; {:?}", s.aeth.pouvoirs.tenu); run(&mut s, 0.5);
    assert!(name(&s, p).starts_with("pressure_plate_on"), "la dalle de l'autre rive porte le bloc : {}", name(&s, [p[0], p[1] + 1, p[2]]));
    assert!(z.pont.iter().all(|q| name(&s, w(*q)) == "aether_glass"), "le pont d'Éther"); assert!(on_entre_a_pied(&s, nord, piv), "par le pont, on gagne la salle pivotante");
    // le sablier ramène le bloc à sa place ; le pont s'efface
    assert!(s.lever_at(w(z.sablier))); run(&mut s, 0.5); assert!(name(&s, w(z.bloc1)) == "push_block" && z.pont.iter().all(|q| name(&s, w(*q)) == "air"), "le sablier : {:?}", s.notes);
    // la salle pivotante : les bras en équerre tournent ; nord et est alignés, on passe ; sud et ouest, non
    let k = s.mech.dials.iter().position(|d| d.name == "infini:pivot").unwrap(); let quai = so([-13, f + 1, 650]);
    s.dial_set(k, 0, false); assert!(on_entre_a_pied(&s, quai, sus), "bras au nord et à l'est : on passe");
    s.dial_set(k, 2, false); assert!(!on_entre_a_pied(&s, quai, sus), "bras au sud et à l'ouest : pas de passage");
    // qui se tient sur un bras tourne avec lui
    s.dial_set(k, 0, false); let a = so([-13, f + 1, 659]); s.player.p = [a[0] as f64 + 0.5, a[1] as f64, a[2] as f64 + 0.5]; s.dial_set(k, 1, false); let q = s.player.p;
    println!("sur le bras : {a:?} -> {q:?}"); let (du, dw) = ae::tourne_dir(3, (4, 4)); /* (le temple a tourné avec son territoire) */ assert!((q[0] - (a[0] as f64 + 0.5 + du as f64)).abs() < 0.1 && (q[2] - (a[2] as f64 + 0.5 + dw as f64)).abs() < 0.1, "le bras l'emporte d'un quart de tour");
    // la salle suspendue : pierres et radeau ; il y a un passage quand pierres et radeau sont bien placés
    let kp = s.mech.dials.iter().position(|d| d.name == "infini:pierres").unwrap(); let kr = s.mech.dials.iter().position(|d| d.name == "infini:radeau").unwrap();
    let ouest = so([2, f + 1, 662]); let sud = { let (p, q) = (so([5, f + 1, 672]), so([25, f + 1, 679])); ([p[0].min(q[0]), p[1], p[2].min(q[2])], [p[0].max(q[0]), p[1], p[2].max(q[2])]) };
    let radeau = |k: i32| { let (p, q) = (so([21, f + 1, 661 + 2 * k]), so([23, f + 1, 663 + 2 * k])); ([p[0].min(q[0]), p[1], p[2].min(q[2])], [p[0].max(q[0]), p[1], p[2].max(q[2])]) };
    s.dial_set(kp, 1, false); s.dial_set(kr, 0, false); assert!(!en_sautant(&s, ouest, sud), "on ne gagne pas le rebord sud sans le radeau");
    assert!(!on_entre_a_pied(&s, ouest, radeau(0)), "il faut sauter de pierre en pierre"); assert!(en_sautant(&s, ouest, radeau(0)), "de pierre en pierre jusqu'au radeau");
    s.dial_set(kp, 0, false); assert!(!en_sautant(&s, ouest, radeau(0)), "les pierres B effacées : on ne passe pas");
    s.dial_set(kr, 4, false); let r4 = radeau(4); assert!(en_sautant(&s, [r4.0[0] + 1, f + 1, r4.0[2] + 1], sud), "du radeau au bout de sa course, le rebord sud");
    // une chute dans le gouffre : la colonne ramène au rebord ouest
    let col = z.colonnes.iter().find(|c| { let p = ae::depuis_ancien(3, [5, 0, 657]); let q = ae::depuis_ancien(3, [5 + c.n[1] - 1, 0, 657 + c.n[0] - 1]); c.a == [p[0].min(q[0]), p[2].min(q[2])] }).unwrap(); etre(&mut s, sof([5.5, (f - 7) as f64, 657.5])); let mut top: f64 = 0.0; for _ in 0..120 { run(&mut s, DT); top = top.max(s.player.p[1]); } assert!(top >= (col.y1 - 2) as f64, "la colonne remonte ({top:.1})");
    // la colonne de gravité dort ; son levier la réveille et elle monte à la galerie
    etre(&mut s, sof([23.5, f as f64 + 1.0, 677.5])); run(&mut s, 1.0); assert!(s.player.p[1] < (f + 3) as f64, "elle dort");
    assert!(s.lever_at(w(z.levier_grav))); run(&mut s, 0.2); let mut top: f64 = 0.0; for _ in 0..150 { run(&mut s, DT); top = top.max(s.player.p[1]); }
    println!("colonne de gravité : {top:.1} (galerie {})", f + 15); assert!(top > (f + 15) as f64, "jusqu'à l'étage"); assert!(s.camp.done.contains("a2_18.pivot"), "{:?}", s.camp.done);
    etre(&mut s, sof([10.5, f as f64 + 15.0, 663.5])); assert!(s.camp.done.contains("a2_18.gravite"), "{:?}", s.camp.done);
    // la galerie : le pan de mur n'existe pas ; la Vision le dissout
    let coeur = (w(z.salles[5].0), w(z.salles[5].1)); assert!(!on_entre_a_pied(&s, so([10, f + 15, 663]), coeur), "le mur ferme le cœur");
    assert!(z.cache.iter().all(|q| name(&s, w(*q)) == "aether_marble"), "le mur est du même marbre");
    s.aeth.pouvoirs.sel = 0; s.aeth.pouvoirs.cd = [0.0; 8]; etre(&mut s, sof([4.5, f as f64 + 15.0, 663.5])); assert!(s.pouvoir().contains("Vision")); run(&mut s, 0.3);
    assert!(s.flag("aeth_passage_cache") && z.cache.iter().all(|q| name(&s, w(*q)) == "air"), "{:?}", s.notes); assert!(on_entre_a_pied(&s, so([10, f + 15, 663]), coeur), "le passage mène au cœur");
    // le Cristal de l'Infini ; l'escalier du toit est scellé
    etre(&mut s, sof([-10.5, f as f64 + 15.0, 663.5])); run(&mut s, 0.3); assert!(s.flag("aeth_coeur_infini"), "{:?}", s.notes); skip(&mut s); run(&mut s, 0.5);
    assert_eq!(s.quest_state("a2_18"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_19") != St::Indisponible);
    run(&mut s, 0.5); assert!(s.quest_state("a2_19").active() && z.sceau.iter().all(|q| name(&s, w(*q)) == "air"), "la quête 19 commence : l'escalier du toit s'ouvre");
}

#[test]
fn chronos_le_gardien_du_temps() {
    use alw_core::{chronos as ch, recit::St};
    let mut s = au_debut_de("a2_19"); let z = ae::infini().clone(); let w = |q: [i32; 3]| ae::world(q); let f = z.f;
    for p in ["aeth_pouvoir_telekinesie", "aeth_pouvoir_foudre", "aeth_pouvoir_onde", "aeth_infini_ouvert", "aeth_passage_cache"] { s.camp.flags.insert(p.into()); }
    // le voile de l'escalier du toit s'est dissipé ; on monte à pied du cœur au toit
    etre(&mut s, sof([-12.5, f as f64 + 15.0, 668.5])); assert!(z.sceau.iter().all(|q| name(&s, w(*q)) == "air"), "le sceau de l'escalier : {:?}", s.notes);
    let arene = (w(z.arene.0), w(z.arene.1)); assert!(on_entre_a_pied(&s, so([-12, f + 15, 668]), arene), "par l'escalier, jusqu'au toit");
    // sur le toit : Chronos s'éveille, le voile ferme l'escalier
    let c = Session::chronos_centre(); etre(&mut s, sof([8.5, z.toit as f64 + 1.0, 668.5])); assert!(s.camp.done.contains("a2_19.toit"), "{:?}", s.camp.done);
    let sp = alw_core::hostile::species(ch::BOSS).unwrap(); let boss = |s: &Session| s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("Chronos est là");
    let i = boss(&s); let max = s.horde.foes[i].max; assert_eq!(s.aeth.chronos.phase, 1, "{:?}", s.notes); assert!(z.trou.iter().any(|q| name(&s, w(*q)) == "aether_glass"), "l'escalier se referme");
    let tenir = |s: &mut Session| { let i = boss(s); s.horde.foes[i].p = c; s.horde.foes[i].speed = 0.0; s.horde.foes[i].cd = 5.0; s.vit = [100.0; 3]; };
    // tant qu'une ancre tient, ses blessures se referment
    tenir(&mut s); let i = boss(&s); s.horde.foes[i].hp = 0.8 * max; run(&mut s, 1.0); let i = boss(&s); println!("blessé à 80 % : {:.1} / {max}", s.horde.foes[i].hp); assert!(s.horde.foes[i].hp > 0.8 * max + 8.0, "ses blessures se referment");
    // les quatre ancres : le verrou à la main, le verrou par la télékinésie, la Foudre, l'Onde
    let h = s.aeth.chronos.h; let cr = |k: usize, h: i32| Session::ancre_cristal(k, h);
    let l0 = cr(0, h); assert!(s.lever_at([l0[0], l0[1] + 1, l0[2]])); run(&mut s, 0.1); assert!(s.aeth.chronos.brisees[0] > 0.0, "le verrou à la main");
    let l1 = cr(1, h); let a1 = w(z.ancres[1]); s.player.p = [a1[0] as f64 - 5.5, a1[1] as f64, a1[2] as f64 + 0.5]; s.aeth.pouvoirs.sel = alw_core::pouvoirs::TK; s.aeth.pouvoirs.cd = [0.0; 8]; s.aeth.ether = 100.0;
    viser(&mut s, [l1[0] as f64 + 0.5, l1[1] as f64 + 1.8, l1[2] as f64 + 0.5]); let m = s.pouvoir(); run(&mut s, 0.1); assert!(s.aeth.chronos.brisees[1] > 0.0, "le verrou par la télékinésie : {m}");
    let l2 = cr(2, h); let a2 = w(z.ancres[2]); s.player.p = [a2[0] as f64 + 0.5, a2[1] as f64, a2[2] as f64 - 6.5]; s.aeth.pouvoirs.sel = 1; s.aeth.pouvoirs.cd = [0.0; 8]; tenir(&mut s);
    viser(&mut s, centre(l2)); let m = s.pouvoir(); run(&mut s, 0.05); assert!(s.aeth.chronos.brisees[2] > 0.0, "la Foudre : {m} ; {:?}", s.aeth.pouvoirs.eclair);
    let a3 = w(z.ancres[3]); s.player.p = [a3[0] as f64 + 2.5, a3[1] as f64, a3[2] as f64 + 0.5]; s.aeth.pouvoirs.sel = 2; s.aeth.pouvoirs.cd = [0.0; 8]; tenir(&mut s); let m = s.pouvoir(); run(&mut s, 0.05);
    assert!(s.aeth.chronos.brisees[3] > 0.0, "l'Onde : {m}"); assert!(s.aeth.chronos.fige > 0.0, "les quatre brisées, il se fige : {:?}", s.notes);
    // figé, les coups portent pour de bon ; puis les ancres reviennent
    let i = boss(&s); s.horde.foes[i].hp = 0.5 * max; run(&mut s, 1.0); let i = boss(&s); assert!(s.horde.foes[i].hp <= 0.5 * max + 0.01, "figé, il ne guérit pas");
    run(&mut s, ch::FIGE); assert!(s.aeth.chronos.fige == 0.0 && s.aeth.chronos.brisees.iter().all(|b| *b == 0.0), "les ancres se reforment");
    // phase 2 : les ancres s'élèvent, hors de portée de la main
    assert_eq!(s.aeth.chronos.phase, 2); assert_eq!(s.aeth.chronos.h, ae::ANCRE_H[1]); for k in 0..4 { assert_eq!(name(&s, cr(k, ae::ANCRE_H[1])), "crystal_white", "l'ancre {k} est en haut"); }
    // une ancre brisée se reforme d'elle-même
    let h = s.aeth.chronos.h; let l0 = cr(0, h); assert!(s.lever_at([l0[0], l0[1] + 1, l0[2]])); run(&mut s, 0.1); assert!(s.aeth.chronos.brisees[0] > 0.0);
    for _ in 0..((ch::RESTAURE[1] + 1.0) / 0.5) as usize { tenir(&mut s); run(&mut s, 0.5); } assert!(s.aeth.chronos.brisees[0] == 0.0 && name(&s, l0) == "crystal_white", "Chronos restaure ce qu'on lui brise");
    // la bulle de temps lent et la gravité changée
    let mut englue = false; let mut grav = false; for _ in 0..400 { tenir(&mut s); run(&mut s, 0.05); if s.snare > 0.0 { englue = true; } if s.aeth.chronos.grav > 0.0 { grav = true; } if englue && grav { break; } }
    assert!(englue && grav, "la bulle ({englue}) et la gravité ({grav}) : {:?}", s.notes);
    // phase 3 : il remonte votre temps
    let i = boss(&s); s.horde.foes[i].hp = 0.25 * max; s.aeth.chronos.garde = 0.25 * max; let mut rembobine = false;
    for k in 0..600 { tenir(&mut s); if k % 20 == 0 { s.player.p[0] += 0.5; } run(&mut s, 0.05); if s.notes.iter().any(|n| n.contains("rembobine")) { rembobine = true; break; } }
    assert_eq!(s.aeth.chronos.phase, 3); assert!(rembobine, "le retour en arrière : {:?}", s.notes);
    // il tombe : le voile de l'escalier se relève, la quête est finie, le puits du Sanctuaire originel s'ouvre
    let i = boss(&s); s.horde.foes[i].hp = 0.0; s.horde.foes[i].dead = 0.01; etre(&mut s, sof([8.5, z.toit as f64 + 1.0, 668.5])); run(&mut s, 1.0);
    assert!(s.flag("aeth_chronos_vaincu"), "{:?}", s.notes); skip(&mut s); run(&mut s, 0.5); assert_eq!(s.quest_state("a2_19"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_20").active());
    assert!(z.trou.iter().all(|q| name(&s, w(*q)) == "air"), "l'escalier se rouvre");
}

#[test]
fn le_peche_des_anciens() {
    use alw_core::{pouvoirs::POUVOIRS, recit::St};
    let mut s = au_debut_de("a2_20"); let z = ae::infini().clone(); let w = |q: [i32; 3]| ae::world(q); let pz = z.orig_puits; let pz2 = ae::vers_ancien_f(3, pz[0] as f64 + 0.5, pz[2] as f64 + 0.5).1; /* (dans l'ancien repère) */
    // le couvercle du puits s'est dissous ; on y descend sans se blesser (l'air y est lent)
    etre(&mut s, sof([4.5, pz[1] as f64 + 1.0, pz2])); assert!(z.couvercle.iter().all(|q| name(&s, w(*q)) == "air"), "le couvercle : {:?}", s.notes);
    etre(&mut s, sof([1.5, pz[1] as f64 + 2.0, pz2])); s.vit = [100.0; 3]; for _ in 0..400 { s.tick(DT, Input::default(), Actions::default()); if s.player.ground { break; } }
    println!("au fond du puits : {:?} ; santé {:.0}", s.player.p, s.vit[0]); assert!(s.player.ground && s.player.p[1] < 8.5 && s.vit[0] > 99.0, "on descend sans se blesser");
    // une colonne d'anomalie remonte au jour
    etre(&mut s, sof([-1.5, 7.0, pz2])); let mut top: f64 = 0.0; for _ in 0..300 { run(&mut s, DT); top = top.max(s.player.p[1]); } assert!(top > pz[1] as f64 + 0.5, "la colonne remonte ({top:.1})");
    // du vestibule aux archives, puis à la salle du Puits
    let fond = (w(z.orig[2].0), w(z.orig[2].1)); assert!(on_entre_a_pied(&s, so([0, 7, 560]), fond), "à pied, des archives à la salle du Puits");
    etre(&mut s, sof([0.5, 7.0, 545.5])); assert!(s.camp.done.contains("a2_20.descendre"), "{:?}", s.camp.done);
    // la dernière projection ne parle qu'après les quatre autres
    let m4 = z.memoires[4]; etre(&mut s, [(m4[0] + ae::tourne_dir(3, (2, 0)).0) as f64 + 0.5, 7.0, (m4[2] + ae::tourne_dir(3, (2, 0)).1) as f64 + 0.5]); assert!(!s.flag("aeth_revelation"), "Azrael attend qu'on ait écouté les Anciens");
    for k in 0..4 { let m = z.memoires[k]; etre(&mut s, [(m[0] + ae::tourne_dir(3, (2, 0)).0) as f64 + 0.5, 7.0, (m[2] + ae::tourne_dir(3, (2, 0)).1) as f64 + 0.5]); assert!(s.flag(&format!("aeth_memoire{}", k + 1)), "la projection {k} : {:?}", s.notes); }
    assert!(s.flag("aeth_memoires")); etre(&mut s, [(m4[0] + ae::tourne_dir(3, (2, 0)).0) as f64 + 0.5, 7.0, (m4[2] + ae::tourne_dir(3, (2, 0)).1) as f64 + 0.5]); assert!(s.flag("aeth_revelation") && s.notes.iter().any(|n| n.contains("Azrael")), "{:?}", s.notes);
    // l'autel : le quatrième stabilisateur
    let n0 = s.count("stabilisateur"); let a = z.autel; let (du, dw) = ae::tourne_dir(3, (0, 2)); etre(&mut s, [(a[0] + du) as f64 + 0.5, 7.0, (a[2] + dw) as f64 + 0.5]); assert!(s.flag("aeth_stab4") && s.count("stabilisateur") == n0 + 1, "{:?}", s.notes);
    skip(&mut s); run(&mut s, 0.8); assert_eq!(s.quest_state("a2_20"), St::Terminee, "{:?}", s.camp.done); assert!(s.flag("aeth_reconfigurer"));
    assert!(s.pouvoirs().contains(&4) && s.pouvoirs().contains(&5), "l'Impulsion et la Lévitation : {:?}", s.pouvoirs()); assert_eq!(POUVOIRS.len(), 8);
    // l'Impulsion projette en avant ; la Lévitation retient la chute
    etre(&mut s, sof([0.5, 7.0, 515.5])); s.aeth.ether = 100.0; s.aeth.pouvoirs.sel = 4; s.aeth.pouvoirs.cd = [0.0; 8]; s.player.yaw = 0.0; s.player.pitch = 0.0; let p0 = s.player.p; let m = s.pouvoir(); run(&mut s, 0.5);
    println!("{m} : {:.1} blocs", (s.player.p[2] - p0[2]).abs()); assert!((s.player.p[2] - p0[2]).abs() > 2.5, "l'Impulsion");
    s.player.p[1] += 6.0; s.player.v = [0.0; 3]; s.aeth.pouvoirs.sel = 5; s.aeth.pouvoirs.cd = [0.0; 8]; let m = s.pouvoir(); let y0 = s.player.p[1]; run(&mut s, 1.0); println!("{m} : {:.2} bloc en 1 s", y0 - s.player.p[1]);
    assert!(y0 - s.player.p[1] < 1.0, "la Lévitation retient la chute"); assert!(s.quest_state("a2_21") != St::Indisponible);
}

/// Abattre tous les automates d'un groupe de la crise.
fn abattre(s: &mut Session, g: impl Fn(u32) -> bool) -> usize { let me = s.player.p; let mut n = 0; for i in 0..s.horde.foes.len() { if g(s.horde.foes[i].group) && s.horde.foes[i].dead == 0.0 { s.horde.strike(i, 9999.0, me, "épée", true); n += 1; } } n }
fn ici(s: &mut Session, w: [i32; 3]) { s.player.p = [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5]; s.player.v = [0.0; 3]; ready(s); s.player.p = [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5]; run(s, 0.3); }

#[test]
fn la_nuit_sans_ether() {
    use alw_core::{crise as cr, recit::St};
    let mut s = au_debut_de("a2_21"); let w = |q: [i32; 3]| ae::world(q);
    // le retour : la crise commence dans la cité
    aller(&mut s, "puits"); run(&mut s, 0.5); assert!(s.flag("aeth_crise") && s.crise_active(), "{:?}", s.notes); assert!(s.hour > 20.0 && s.hour < 23.0, "la nuit tombe : {}", s.hour);
    assert!(s.camp.done.contains("a2_21.retour"), "{:?}", s.camp.done);
    let p = w([ae::PLAZA[0], 0, ae::PLAZA[1]]); let violet = (p[0] - 5..=p[0] + 5).flat_map(|x| (p[2] - 5..=p[2] + 5).flat_map(move |z| (ae::L0..ae::L0 + 14).map(move |y| [x, y, z]))).filter(|q| name(&s, *q) == "crystal_violet").count();
    println!("gemme : {violet} cristaux violets"); assert!(violet > 20, "la gemme est violette");
    let cit = ae::world([0, 0, 0]); assert!(s.aeth.folk.iter().filter(|f| ((f.p[0] - cit[0] as f64).hypot(f.p[2] - cit[2] as f64)) < 250.0).all(|f| f.p[1] < -500.0), "les rues sont vides");
    // Naelia : le choix des relais
    s.talk_camp("naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Violette")), "{l:?}"); repondre(&mut s, "Aux barrières"); lire(&mut s); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    run(&mut s, 0.5); assert!(s.flag("aeth_crise_quartiers") && s.camp.done.contains("a2_21.naelia"), "{:?}", s.camp.done);
    // les trois relais : le levier, la recharge, les automates
    for k in 0..3 { let l = w(cr::relais_levier(k)); ici(&mut s, [l[0] + 3, l[1], l[2] + 3]); assert_eq!(name(&s, w(cr::relais_cristal(k))), "crystal_violet", "le relais {k} est éteint"); assert!(s.lever_at(l)); run(&mut s, 0.5);
        let n = s.horde.foes.iter().filter(|f| f.group == 91_000 + k as u32 && f.dead == 0.0).count(); assert_eq!(n, 3, "trois automates attaquent le relais {k}");
        run(&mut s, cr::RECHARGE + 0.5); assert!(!s.flag(&format!("aeth_relais{}", k + 1)), "tant que ses automates sont là, le relais attend");
        abattre(&mut s, |g| g == 91_000 + k as u32); run(&mut s, 2.5); assert!(s.flag(&format!("aeth_relais{}", k + 1)), "le relais {k} : {:?}", s.notes); assert_eq!(name(&s, w(cr::relais_cristal(k))), "crystal_blue"); }
    run(&mut s, 0.6); assert!(s.flag("aeth_relais") && s.camp.done.contains("a2_21.relais"));
    // les habitants pris au piège : cinq sauvés, un trop tard
    for k in 0..5 { let c = w(cr::pieges()[k]); ici(&mut s, [c[0] + 10, c[1], c[2]]); run(&mut s, 0.3); assert!(s.aeth.crise.piege_g[k], "ses automates sont là");
        abattre(&mut s, |g| g == 92_000 + k as u32); run(&mut s, 2.0); ici(&mut s, c); run(&mut s, 0.3); assert!(s.flag(&format!("aeth_cit{}_sauve", k + 1)), "l'habitant {k} : {:?}", s.notes); }
    s.aeth.crise.piege[5] = 0.05; run(&mut s, 0.5); assert!(s.flag("aeth_cit6_perdu")); run(&mut s, 0.6); assert!(s.flag("aeth_secours") && s.camp.done.contains("a2_21.secours"));
    // le quartier du refuge : trois vagues ; un automate qui atteint les habitants en tue un
    let (c, _) = cr::quartier(); ici(&mut s, w(c)); run(&mut s, 4.0); assert_eq!(s.aeth.crise.vague, 1); let g1 = 93_001;
    let n1 = s.horde.foes.iter().filter(|f| f.group == g1 && f.dead == 0.0).count(); assert_eq!(n1, 2, "la première vague (barrières des quartiers : un automate de moins)");
    let i = s.horde.foes.iter().position(|f| f.group == g1 && f.dead == 0.0).unwrap(); let cw = w(c); s.horde.foes[i].p = [cw[0] as f64 + 1.5, cw[1] as f64, cw[2] as f64 + 0.5]; s.player.p[0] += 15.0; run(&mut s, 0.3);
    assert_eq!(s.aeth.crise.reunis, cr::REUNIS - 1, "un habitant tombe : {:?}", s.notes);
    for v in 1..=3 { if v > 1 { run(&mut s, 4.5); } abattre(&mut s, |g| g == 93_000 + v); run(&mut s, 2.0); }
    run(&mut s, 0.6); assert!(s.flag("aeth_quartier"), "{:?} vague {}", s.notes, s.aeth.crise.vague);
    // l'hospice en feu : on sort les malades à temps
    let (r, y) = cr::hospice().expect("l'hospice"); let ctr = w([(r[0] + r[2]) / 2, y, (r[1] + r[3]) / 2]); ici(&mut s, [ctr[0], y + 1, r[1] - 6 + ae::world([0, 0, 0])[2]]); run(&mut s, 0.5);
    println!("malades : {:?} ; temps {}", s.aeth.crise.malades, s.aeth.crise.hosp_t); assert_eq!(s.aeth.crise.malades.len(), cr::MALADES, "quatre malades dans l'hospice"); assert!(s.aeth.crise.hosp_t > 0.0);
    for p in s.aeth.crise.malades.clone() { s.player.p = p; s.player.v = [0.0; 3]; run(&mut s, 0.3); }
    run(&mut s, 0.6); assert!(s.flag("aeth_hospice") && s.camp.done.contains("a2_21.hospice"), "{:?}", s.notes);
    // le bilan : 5 rescapés, 7 habitants du refuge, 4 malades
    assert_eq!(s.camp.rel.get("aeth_survivants").copied(), Some(16), "les survivants");
    s.talk_camp("naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("réacteur")), "{l:?}"); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    run(&mut s, 0.8); assert_eq!(s.quest_state("a2_21"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_22") != St::Indisponible);
}

#[test]
fn les_profondeurs_du_puits() {
    use alw_core::{puits as pt, recit::St};
    let mut s = au_debut_de("a2_22"); let z = ae::profondeurs().clone(); let w = |q: [i32; 3]| ae::world(q); let (pu, pw) = (ae::PLAZA[0], ae::PLAZA[1]);
    s.camp.flags.insert("aeth_pouvoir_foudre".into()); s.camp.flags.insert("aeth_pouvoir_telekinesie".into());
    let niv = |k: usize| (w(z.niveaux[k].0), w(z.niveaux[k].1));
    // la porte de maintenance s'ouvre ; de la promenade, on descend à pied au niveau -12
    ici(&mut s, w([pu + 2, ae::SOLS[0] + 2, pw - 15])); run(&mut s, 0.5); assert!(z.porte.iter().all(|q| name(&s, w(*q)) == "air"), "la porte : {:?}", s.notes);
    assert!(on_entre_a_pied(&s, w([pu + 2, ae::SOLS[0] + 2, pw - 15]), niv(0)), "de la promenade au niveau -12");
    // -12 : quatre automates ; la grille ferme l'escalier tant que les circuits sont coupés
    ici(&mut s, w([pu, ae::SOLS[0] + 1, pw - 34])); run(&mut s, 0.5); assert_eq!(s.horde.foes.iter().filter(|f| f.group == 94_000 && f.dead == 0.0).count(), 4, "les automates de maintenance");
    abattre(&mut s, |g| g == 94_000); assert!(s.camp.done.contains("a2_22.porte"));
    assert!(!on_entre_a_pied(&s, w([pu, ae::SOLS[0] + 1, pw - 34]), niv(1)), "la grille ferme l'escalier");
    for d in &z.dalles { let p = w(*d); assert!(s.world.edit(p[0], p[1] + 1, p[2], by_name("push_block").unwrap())); } run(&mut s, 0.6);
    assert!(s.flag("aeth_circuits"), "{:?}", s.notes); assert!(on_entre_a_pied(&s, w([pu, ae::SOLS[0] + 1, pw - 34]), niv(1)), "par l'escalier, au niveau -28");
    // -28 : les trois relais de distribution
    for k in 0..3 { let l = w(z.leviers[k]); ici(&mut s, [l[0] - 2, l[1], l[2] + 2]); assert!(s.lever_at(l)); run(&mut s, 0.4);
        assert_eq!(s.horde.foes.iter().filter(|f| f.group == 94_100 + k as u32 && f.dead == 0.0).count(), 2, "les automates du relais {k}");
        run(&mut s, pt::RECHARGE + 0.5); abattre(&mut s, |g| g == 94_100 + k as u32); run(&mut s, 1.5); assert!(s.flag(&format!("aeth_relais_prof{}", k + 1)), "le relais {k} : {:?}", s.notes); }
    assert!(s.flag("aeth_relais_prof") && z.grille2.iter().all(|q| name(&s, w(*q)) == "air")); assert!(on_entre_a_pied(&s, w([pu - 50, ae::SOLS[1] + 1, pw - 34]), niv(2)), "au niveau -44");
    // -44 : une tourelle tire sur qui est dans sa vue
    let t0 = z.tourelles[0]; ici(&mut s, w([t0[0] + 5, ae::SOLS[2] + 1, t0[2] + 2])); s.vit = [100.0; 3]; for _ in 0..(4.0 / DT) as usize { s.tick(DT, Input::default(), Actions::default()); }
    println!("après quatre secondes devant une tourelle : santé {:.0}", s.vit[0]); assert!(s.vit[0] < 100.0, "la tourelle tire");
    // la Foudre en grille une
    s.aeth.pouvoirs.sel = 1; s.aeth.pouvoirs.cd = [0.0; 8]; s.aeth.ether = 100.0; viser(&mut s, centre(w(t0))); let m = s.pouvoir(); run(&mut s, 0.05); assert_ne!(name(&s, w(t0)), "crystal_violet", "la Foudre la grille : {m}");
    // le coupe-circuit des archives éteint les autres ; le registre
    assert!(s.lever_at(w(z.coupe))); run(&mut s, 0.3); assert!(s.flag("aeth_tourelles_coupees") && z.tourelles.iter().all(|q| name(&s, w(*q)) != "crystal_violet"));
    let a = z.archives; ici(&mut s, w([a[0], a[1], a[2] + 1])); run(&mut s, 0.6); assert!(s.flag("aeth_archives_securite") && s.camp.done.contains("a2_22.archives"), "{:?}", s.notes);
    assert!(z.noyau.iter().all(|q| name(&s, w(*q)) == "aether_glass"), "la porte du noyau reste scellée");
    assert!(on_entre_a_pied(&s, w([pu - 40, ae::SOLS[2] + 1, pw + 10]), niv(3)), "au niveau -64");
    // -64 : la sentinelle
    let c = z.sentinelle; ici(&mut s, w([c[0] + 3, c[1], c[2] + 2])); run(&mut s, 1.0); let sp = alw_core::hostile::species(pt::BOSS).unwrap();
    let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("la sentinelle s'éveille"); let me = s.player.p; s.horde.strike(i, 9999.0, me, "épée", true); run(&mut s, 2.5);
    assert!(s.flag("aeth_sentinelle"), "{:?}", s.notes); skip(&mut s); run(&mut s, 0.8); assert_eq!(s.quest_state("a2_22"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_23") != St::Indisponible);
}

#[test]
fn le_protocole_d_extinction() {
    use alw_core::{extinction as ex, recit::St};
    let mut s = au_debut_de("a2_23"); let z = ae::profondeurs().clone(); let w = |q: [i32; 3]| ae::world(q); let (pu, pw) = (ae::PLAZA[0], ae::PLAZA[1]);
    s.camp.flags.insert("aeth_tourelles_coupees".into());
    // au niveau -44, la porte de verre a cédé ; Naelia attend dans la salle du noyau
    let devant = w([pu - 34, ae::SOLS[2] + 1, pw - 3]); ici(&mut s, devant); run(&mut s, 0.5);
    assert!(z.noyau.iter().all(|q| name(&s, w(*q)) == "air"), "la porte de verre : {:?}", s.notes);
    let n = s.npc("naelia").expect("Naelia"); let c = w(z.coeur); assert!((n[0] - c[0] as f64).hypot(n[2] - c[2] as f64) < 10.0, "Naelia est descendue au noyau : {n:?}");
    let salle = (w(z.salle_noyau.0), w(z.salle_noyau.1)); assert!(on_entre_a_pied(&s, devant, salle), "du niveau -44 à la salle du noyau, à pied");
    ici(&mut s, w([pu - 27, ae::SOLS[2] + 1, pw + 2])); run(&mut s, 0.5); assert!(s.camp.done.contains("a2_23.porte"), "{:?}", s.camp.done);
    s.talk_camp("naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("pouls")), "{l:?}"); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    // les pupitres ne répondent pas avant qu'on ait lu les protocoles
    let l0 = w(z.pupitres[0]); ici(&mut s, [l0[0] - 1, l0[1], l0[2]]); assert!(s.lever_at(l0)); run(&mut s, 0.5); assert_eq!(s.aeth.extinction.relance[0], 0.0, "rien ne redémarre encore");
    assert!(s.lever_at(l0)); run(&mut s, 0.2);
    // le cœur : les protocoles contradictoires
    ici(&mut s, w([pu - 27, ae::SOLS[2] + 1, pw - 3])); run(&mut s, 0.5); assert!(s.flag("aeth_protocoles") && s.notes.iter().any(|n| n.contains("Extinction des habitants")), "{:?}", s.notes);
    // un automate d'Azrael rôde encore dans la cité : la sécurité rétablie l'arrêtera
    let sp = alw_core::hostile::species(alw_core::crise::ESPECE).unwrap(); let loin = { let p = w([pu + 40, ae::L0 + 1, pw - 40]); [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5] }; let i = s.horde.put(sp, loin, 0.0, false); s.horde.foes[i].kept = true; s.horde.foes[i].group = 1;
    // les trois systèmes essentiels
    for k in 0..3 { let l = w(z.pupitres[k]); ici(&mut s, [l[0] - 1, l[1], l[2]]); assert!(s.lever_at(l)); run(&mut s, 0.4);
        assert_eq!(s.horde.foes.iter().filter(|f| f.group == 95_000 + k as u32 && f.dead == 0.0).count(), 2, "les automates du pupitre {k} : {:?}", s.notes);
        run(&mut s, ex::RELANCE + 0.5); abattre(&mut s, |g| g == 95_000 + k as u32); run(&mut s, 1.5); assert!(s.flag(&ex::drapeau(k)), "le système {k} : {:?}", s.notes); }
    assert!(s.horde.foes.iter().filter(|f| f.group == 1).all(|f| f.dead > 0.0), "les automates d'Azrael s'arrêtent tous");
    assert!(s.flag("aeth_systemes") && s.flag("aeth_crise_finie") && !s.crise_active());
    assert_eq!(name(&s, w(z.coeur)), "crystal_blue", "le cœur d'AION redevient bleu");
    let g = w([pu, ae::L0 + 6, pw]); let n = name(&s, g); println!("la gemme : {n}"); assert!(n == "crystal_white" || n == "crystal_blue", "la gemme redevient bleue : {n}");
    // le confinement du réacteur (facultatif) : plus long, plus d'automates
    let l = w(z.pupitres[3]); ici(&mut s, [l[0] - 1, l[1], l[2]]); assert!(s.lever_at(l)); run(&mut s, 0.4); assert_eq!(s.horde.foes.iter().filter(|f| f.group == 95_003 && f.dead == 0.0).count(), 4);
    run(&mut s, ex::RELANCE + 1.0); abattre(&mut s, |g| g == 95_003); run(&mut s, 1.0); assert!(!s.flag("aeth_confinement"), "pas avant la fin du redémarrage");
    run(&mut s, ex::RELANCE_CONFINEMENT - ex::RELANCE); run(&mut s, 0.5); assert!(s.flag("aeth_confinement"), "{:?}", s.notes);
    // le choix : AION aux habitants
    ici(&mut s, w([pu - 27, ae::SOLS[2] + 1, pw])); s.talk_camp("naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("commander")), "{l:?}"); repondre(&mut s, "« Le contrôle passe"); lire(&mut s);
    for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    run(&mut s, 0.5); assert!(s.flag("aeth_aion_habitants")); skip(&mut s); run(&mut s, 0.8); assert_eq!(s.quest_state("a2_23"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_24") != St::Indisponible);
}

/// Le combat d'Azrael, du début à la fin ; avec ou sans le confinement du réacteur renforcé (quête 23).
fn combat_d_azrael(confinement: bool) -> Session {
    use alw_core::azrael as az;
    let mut s = au_debut_de("a2_24"); let z = ae::profondeurs().clone(); let w = |q: [i32; 3]| ae::world(q); let (pu, pw) = (ae::PLAZA[0], ae::PLAZA[1]);
    for f in ["aeth_systemes", "aeth_crise_finie", "aeth_sentinelle"] { s.camp.flags.insert(f.into()); } if confinement { s.camp.flags.insert("aeth_confinement".into()); }
    s.camp.flags.insert("aeth_pouvoir_foudre".into()); while s.count("stabilisateur") < 4 { s.camp_do("donne stabilisateur 1").unwrap(); }
    // on entre dans l'anneau : Azrael paraît, le verre ferme le passage
    ici(&mut s, w([pu - 17, ae::SOLS[3] + 1, pw + 6])); run(&mut s, 0.5); assert!(s.camp.done.contains("a2_24.descendre"));
    let i = s.azrael_ici().expect("Azrael paraît"); assert!(z.barrage.iter().all(|q| name(&s, w(*q)) == "aether_glass"), "le passage se ferme");
    let max = s.horde.foes[i].max; let sp = |n: &str| alw_core::hostile::species(n).unwrap(); assert_eq!(s.horde.foes[i].sp, sp("azrael"));
    // l'Aethérien : rafales et foudre
    s.vit = [100.0; 3]; for _ in 0..(8.0 / DT) as usize { s.vit[0] = s.vit[0].max(30.0); s.tick(DT, Input::default(), Actions::default()); } println!("l'Aethérien, huit secondes : santé {:.0}", s.vit[0]); assert!(s.vit[0] < 100.0, "il frappe à distance");
    // le bouclier : les coups glissent ; la Foudre le brise
    let i = s.azrael_ici().unwrap(); s.aeth.azrael.bouclier = 0.0; s.aeth.azrael.garde = s.horde.foes[i].hp; let a0 = s.horde.foes[i].hp;
    for _ in 0..(14.0 / DT) as usize { if s.aeth.azrael.bouclier > 0.0 { break; } s.vit[0] = 100.0; s.tick(DT, Input::default(), Actions::default()); } assert!(s.aeth.azrael.bouclier > 0.0, "il lève un bouclier");
    let i = s.azrael_ici().unwrap(); let me = s.player.p; s.horde.strike(i, 30.0, me, "épée", true); run(&mut s, 0.1); let i = s.azrael_ici().unwrap(); assert!(s.horde.foes[i].hp >= a0 - 0.01, "le bouclier : {} / {a0}", s.horde.foes[i].hp);
    let b = s.horde.foes[i].p; s.aeth.pouvoirs.sel = 1; s.aeth.pouvoirs.cd = [0.0; 8]; s.aeth.ether = 100.0; viser(&mut s, [b[0], b[1] + 1.6, b[2]]); let m = s.pouvoir(); run(&mut s, 0.1); assert_eq!(s.aeth.azrael.bouclier, 0.0, "la Foudre brise le bouclier : {m} ; {:?}", s.notes);
    // le Transcendant
    let i = s.azrael_ici().unwrap(); s.horde.foes[i].hp = max * 0.6; run(&mut s, 0.2);
    let i = s.azrael_ici().unwrap(); println!("PV {:.0}/{max:.0}", s.horde.foes[i].hp); assert_eq!(s.aeth.azrael.phase, 2); assert_eq!(s.horde.foes[i].sp, sp("azrael_transcendant"));
    s.notes.clear(); for _ in 0..(9.0 / DT) as usize { s.vit[0] = 100.0; s.tick(DT, Input::default(), Actions::default()); } assert!(s.notes.iter().any(|n| n.contains("projette")), "la télékinésie : {:?}", s.notes);
    // l'Abomination : liée au Néant, elle ne meurt pas tant que les quatre socles ne sont pas garnis
    ici(&mut s, w([pu - 17, ae::SOLS[3] + 1, pw + 6])); let i = s.azrael_ici().unwrap(); let me = s.player.p; s.horde.foes[i].hp = max * 0.25; run(&mut s, 0.2);
    let i = s.azrael_ici().expect("toujours là"); assert_eq!(s.aeth.azrael.phase, 3, "PV {:.0}", s.horde.foes[i].hp); assert_eq!(s.horde.foes[i].sp, sp("azrael_abomination"));
    let h3 = s.horde.foes[i].hp; s.horde.strike(i, 99_999.0, me, "épée", false); run(&mut s, 0.3); let i = s.azrael_ici().expect("le lien au Néant le tient en vie"); assert!(s.horde.foes[i].hp >= h3 - 0.01);
    for _ in 0..(5.0 / DT) as usize { s.vit[0] = 100.0; s.tick(DT, Input::default(), Actions::default()); }
    for k in 0..4 { let c = w(z.socles[k]); ici(&mut s, [c[0] + 1, c[1] - 1, c[2] + 1]); s.vit[0] = 100.0; run(&mut s, 0.3); assert!(s.flag(&format!("aeth_socle{}", k + 1)), "le socle {k} : {:?}", s.notes); assert_eq!(name(&s, c), "crystal_white"); }
    assert_eq!(s.count("stabilisateur"), 0); assert_eq!(s.flag("aeth_reacteur_instable"), !confinement, "le réacteur s'emballe sans confinement");
    let i = s.azrael_ici().expect("Azrael"); let me = s.player.p; s.horde.strike(i, 99_999.0, me, "épée", false); run(&mut s, 0.5);
    assert!(s.flag("aeth_azrael_vaincu"), "{:?}", s.notes); assert!(z.barrage.iter().all(|q| name(&s, w(*q)) == "air"), "le passage se rouvre"); assert!(s.azrael_ici().is_none()); let _ = az::FORMES;
    s
}

#[test]
fn l_architecte_du_neant() {
    use alw_core::recit::St;
    let mut s = combat_d_azrael(true); let z = ae::profondeurs().clone(); let w = |q: [i32; 3]| ae::world(q); let (pu, pw) = (ae::PLAZA[0], ae::PLAZA[1]);
    assert!(s.flag("aeth_naelia_vivante") && s.npc("naelia").is_some(), "le confinement a tenu : Naelia vit");
    // la reconfiguration du Puits, puis la surface
    let l = w(z.console); ici(&mut s, [l[0] + 1, l[1], l[2] + 1]); assert!(s.lever_at(l)); run(&mut s, 0.3); assert!(s.flag("aeth_puits_reconfigure"), "{:?}", s.notes);
    let (y, _) = ae::capital_top((pu + 30) as f64, (pw - 30) as f64).unwrap(); ici(&mut s, w([pu + 30, y as i32 + 1, pw - 30])); run(&mut s, 0.5); assert!(s.flag("aeth_cite_sauvee"), "{:?} ; {:?}", s.player.p, s.notes);
    skip(&mut s); run(&mut s, 0.8); assert_eq!(s.quest_state("a2_24"), St::Terminee, "{:?}", s.camp.done); assert!(s.quest_state("a2_25") != St::Indisponible);
    s.talk_camp("naelia"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("confinement a tenu")), "{l:?}");
}

#[test]
fn sans_le_confinement_naelia_ne_remonte_pas() {
    let s = combat_d_azrael(false); assert!(s.flag("aeth_naelia_morte") && s.npc("naelia").is_none() && !s.flag("aeth_naelia_vivante"));
}

/// Parler à un dirigeant et lire jusqu'au bout (en choisissant la réponse qui commence par `rep`, s'il y en a une).
fn parler(s: &mut Session, qui: &str, rep: &[&str]) -> Vec<String> {
    s.talk_camp(qui); let mut l = lire(s); for r in rep { repondre(s, r); l.extend(lire(s)); }
    for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); l.extend(lire(s)); } run(s, 0.3); l
}

#[test]
fn un_trone_conteste_puis_l_heure_du_choix() {
    use alw_core::{guerre as gu, recit::St};
    let mut s = au_debut_de("a2_25"); let w = |q: [i32; 3]| ae::world(q);
    // la réunion, sur le parvis
    ici(&mut s, w([ae::PALACE[0], ae::L5 + 1, ae::PALACE[1] + 44])); run(&mut s, 0.5); assert!(s.camp.done.contains("a2_25.parvis"), "{:?}", s.camp.done);
    for (k, f) in gu::FACTIONS.iter().enumerate() { let p = s.npc(f.1).unwrap_or_else(|| panic!("{} est à la réunion", f.1)); let q = w(gu::place_reunion(k)); assert!((p[0] - q[0] as f64 - 0.5).abs() < 0.01 && (p[2] - q[2] as f64 - 0.5).abs() < 0.01);
        assert_eq!(name(&s, q), "air", "{} : sa place est libre", f.1); assert_ne!(name(&s, [q[0], q[1] - 1, q[2]]), "air", "{} : il a un sol", f.1); }
    println!("réputations de départ : {}", s.texte_reputations());
    for f in gu::FACTIONS.iter() { let l = parler(&mut s, f.1, &[]); assert!(s.flag(&format!("aeth_ecoute_{}", f.1)), "{} : {l:?}", f.1); }
    run(&mut s, 0.3); assert!(s.flag("aeth_ecoute_toutes"));
    let l = parler(&mut s, "seraphis", &[]); assert!(l.iter().any(|x| x.contains("Assez")), "{l:?}"); run(&mut s, 0.5);
    assert_eq!(s.quest_state("a2_25"), St::Terminee); assert!(s.quest_state("a2_26").active());
    // pas d'engagement avant d'avoir rendu deux services
    s.talk_camp("kaelos"); lire(&mut s); assert!(!s.camp_view().unwrap().choices.iter().any(|c| c.starts_with("Je veux")), "{:?}", s.camp_view().unwrap().choices); repondre(&mut s, "Avez-vous"); lire(&mut s); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    assert!(s.flag("aeth_mission_kaelos"));
    // la patrouille perdue
    let e = gu::etendards()[3].expect("l'étendard du quartier industriel"); ici(&mut s, w([e.pied[0] + 15, e.pied[1], e.pied[2]])); run(&mut s, 0.5); assert_eq!(s.horde.foes.iter().filter(|f| f.group == 97_100 && f.dead == 0.0).count(), 4, "{:?}", s.notes);
    abattre(&mut s, |g| g == 97_100); run(&mut s, 1.0); assert!(s.flag("aeth_mission_kaelos_faite"));
    let k0 = s.relation("kaelos"); let o0 = s.relation("orvann"); parler(&mut s, "kaelos", &[]); assert!(s.flag("aeth_mission_kaelos_rendue")); assert_eq!(s.relation("kaelos"), k0 + 15); assert_eq!(s.relation("orvann"), o0 - 5, "le rival s'en froisse");
    // le pain du peuple
    parler(&mut s, "orvann", &["Avez-vous"]); s.camp_do("donne bread 6").unwrap(); parler(&mut s, "orvann", &[]); assert!(s.flag("aeth_mission_orvann_rendue")); assert_eq!(s.count("bread"), 0);
    run(&mut s, 0.3); assert!(s.flag("aeth_missions_2") && s.camp.done.contains("a2_26.missions"));
    // Lysandra se méfie (le Puits refermé) : elle demande d'abord sa mission
    assert!(s.relation("lysandra") <= -11, "{}", s.relation("lysandra")); let l = parler(&mut s, "lysandra", &["Je veux"]); assert!(l.iter().any(|x| x.contains("Prouvez")), "{l:?}"); assert!(!s.flag("aeth_faction_choisie"));
    // l'engagement, avec ses conséquences, puis c'est définitif
    let l = parler(&mut s, "kaelos", &["Je veux", "Je m'engage"]); assert!(l.iter().any(|x| x.contains("Seraphis") && x.contains("affronterez")), "{l:?}");
    run(&mut s, 0.5); assert!(s.flag("aeth_faction_ordre") && s.faction_choisie() == Some(2)); assert_eq!(s.quest_state("a2_26"), St::Terminee); assert!(s.quest_state("a2_27").active());
    for c in ["seraphis", "elara", "orvann", "lysandra"] { assert!(s.npc(c).is_none(), "{c} quitte le parvis"); } assert!(s.npc("kaelos").is_some());
    s.camp.npcs.insert("seraphis".into(), alw_core::campagne::Npc { at: s.player.p, fixed: true, village: None }); let l = parler(&mut s, "seraphis", &[]); assert!(l.iter().any(|x| x.contains("choisi votre camp")), "pas de retour en arrière : {l:?}");
    assert!(s.texte_reputations().contains("votre faction"));
}

#[test]
fn la_guerre_des_quartiers() {
    use alw_core::{guerre as gu, recit::St};
    let mut s = au_debut_de("a2_27"); let w = |q: [i32; 3]| ae::world(q); for f in ["aeth_faction_ordre", "aeth_faction_choisie"] { s.camp.flags.insert(f.into()); }
    run(&mut s, 0.3); assert_eq!(s.quartiers_tenus(), 2, "les Gardiens tiennent l'industriel et le militaire");
    let defenseurs = |s: &Session, k: usize| s.horde.foes.iter().filter(|f| f.group == 97_000 + k as u32 && f.dead == 0.0).count();
    let approcher = |s: &mut Session, k: usize| { let e = gu::etendards()[k].unwrap(); ici(s, w([e.pied[0] + 14, e.pied[1], e.pied[2]])); run(s, 0.5); e };
    // l'étendard est posé, aux couleurs de qui tient le quartier ; ses défenseurs paraissent (renforts : deux de moins)
    let e = approcher(&mut s, 1); let p = w(e.pied); assert_eq!(name(&s, p), "aether_carved"); assert_eq!(name(&s, [p[0], p[1] + 3, p[2] + 1]), "banner_gold"); assert_eq!(name(&s, w(e.reserve)), "crystal_blue"); assert!(name(&s, w(e.levier)).starts_with("lever"));
    assert_eq!(defenseurs(&s, 1), gu::DEFENSEURS - 2, "{:?}", s.notes);
    // par la force
    abattre(&mut s, |g| g == 97_001); let c0 = s.count("worn_coin"); ici(&mut s, [p[0] + 1, p[1], p[2] + 1]); run(&mut s, gu::TENIR + 0.5);
    assert_eq!(s.tenu_par(1), 2, "{:?}", s.notes); assert!(s.notes.iter().any(|n| n.contains("par la force")), "{:?}", s.notes); assert_eq!(s.count("worn_coin"), c0 + 120, "le commerce : des ressources");
    assert_eq!(name(&s, [p[0], p[1] + 3, p[2] + 1]), "banner_red", "les couleurs des Gardiens");
    // par le sabotage : la réserve d'Éther brisée
    let e = approcher(&mut s, 2); assert_eq!(defenseurs(&s, 2), 3); let r = w(e.reserve); s.world.edit(r[0], r[1], r[2], 0); run(&mut s, 0.3);
    assert!(s.horde.foes.iter().filter(|f| f.group == 97_002 && f.dead == 0.0).all(|f| f.hp < f.max * 0.3), "les défenseurs sonnés");
    abattre(&mut s, |g| g == 97_002); let p = w(e.pied); ici(&mut s, [p[0] + 1, p[1], p[2] + 1]); run(&mut s, gu::TENIR + 0.5); assert_eq!(s.tenu_par(2), 2); assert!(s.notes.iter().any(|n| n.contains("par le sabotage")));
    // par l'infiltration : jusqu'à l'étendard sans être vu
    let e = approcher(&mut s, 0); assert_eq!(defenseurs(&s, 0), 3); let p = w(e.pied);
    for f in s.horde.foes.iter_mut() { if f.group == 97_000 { f.p = [p[0] as f64 + 30.0, f.p[1], p[2] as f64 + 30.0]; } }
    ici(&mut s, [p[0] + 1, p[1], p[2] + 1]); s.player.crouch = true; for f in s.horde.foes.iter_mut() { if f.group == 97_000 { f.alert = 0.0; f.state = alw_core::hostile::Ai::Patrouille; f.seen = None; } }
    run(&mut s, gu::TENIR + 0.5); assert_eq!(s.tenu_par(0), 2, "{:?}", s.notes); assert!(s.notes.iter().any(|n| n.contains("par l'infiltration")), "{:?}", s.notes);
    // les pourparlers : refusés sans estime ni argent, acceptés quand le Conseil vous estime
    let e = approcher(&mut s, 5); let l = w(e.levier); let piece = s.count("worn_coin"); if piece > 0 { s.camp_do(&format!("prend worn_coin {piece}")).unwrap(); }
    s.camp.rel.insert("seraphis".into(), 0); assert!(s.lever_at(l)); run(&mut s, 0.3); assert_ne!(s.tenu_par(5), 2, "pas d'estime, pas d'argent"); assert!(s.notes.iter().any(|n| n.contains("Pas de pourparlers")));
    s.camp.rel.insert("seraphis".into(), 35); assert!(s.lever_at(l)); run(&mut s, 0.3); assert_eq!(s.tenu_par(5), 2, "{:?}", s.notes); assert!(s.flag("aeth_pris_gouvernemental"));
    run(&mut s, 0.5); assert!(s.flag("aeth_quartiers")); skip(&mut s); run(&mut s, 0.5); assert_eq!(s.quest_state("a2_27"), St::Terminee); assert!(s.quest_state("a2_28").active());
    assert!(s.relation("seraphis") < 35, "le Conseil délogé vous en veut");
}

#[test]
fn le_coeur_de_la_cite() {
    use alw_core::{guerre as gu, recit::St};
    let mut s = au_debut_de("a2_28"); let w = |q: [i32; 3]| ae::world(q); for f in ["aeth_faction_libres", "aeth_faction_choisie"] { s.camp.flags.insert(f.into()); }
    // (au bord du gouffre, assez loin du Puits pour que rien ne commence, assez près pour que la place soit chargée)
    let (y, _) = ae::capital_top((ae::PLAZA[0] + 6) as f64, (ae::PLAZA[1] + 40) as f64).unwrap(); ici(&mut s, w([ae::PLAZA[0] + 6, y as i32 + 1, ae::PLAZA[1] + 40])); run(&mut s, 0.3);
    for c in gu::charges_coeur() { assert_eq!(name(&s, w(c)), "air", "la charge {c:?} a sa place"); assert_ne!(name(&s, w([c[0], c[1] - 1, c[2]])), "air", "et un sol"); }
    let (y, _) = ae::capital_top((ae::PLAZA[0] + 16) as f64, (ae::PLAZA[1] - 16) as f64).unwrap(); ici(&mut s, w([ae::PLAZA[0] + 16, y as i32 + 1, ae::PLAZA[1] - 16])); run(&mut s, 0.5);
    assert!(s.aeth.guerre.coeur, "{:?}", s.notes); for c in gu::charges_coeur() { assert_eq!(name(&s, w(c)), "crate"); }
    // deux charges désamorcées, la troisième saute ; les civils secourus
    for c in &gu::charges_coeur()[..2] { let l = w([c[0], c[1] + 1, c[2]]); ici(&mut s, [l[0] + 1, l[1] - 1, l[2] + 1]); assert!(s.lever_at(l)); run(&mut s, 0.3); }
    assert_eq!(s.aeth.guerre.charges, [1, 1, 0]);
    let (civ, _) = alw_core::crise::quartier(); ici(&mut s, w([civ[0] + 8, civ[1], civ[2]])); run(&mut s, 0.3); assert_eq!(s.horde.foes.iter().filter(|f| f.group == 97_300 && f.dead == 0.0).count(), 3, "les agresseurs des civils");
    abattre(&mut s, |g| g == 97_300); run(&mut s, 0.5); assert!(s.flag("aeth_civils_sauves"));
    let c = w(gu::charges_coeur()[2]); s.vit = [100.0; 3]; run(&mut s, gu::MECHE); run(&mut s, 0.5); assert_eq!(s.aeth.guerre.charges[2], 2); assert_eq!(name(&s, c), "air"); assert_eq!(s.relation("aeth_puits_degats"), 1);
    assert!(s.flag("aeth_coeur"), "{:?}", s.notes); skip(&mut s); run(&mut s, 0.5); assert_eq!(s.quest_state("a2_28"), St::Terminee);
}

/// Au début de la quête `q` de l'acte VII, engagé auprès de la faction `f` (son id).
fn engage(q: &str, f: &str) -> Session { let mut s = au_debut_de(q); for x in [format!("aeth_faction_{f}"), "aeth_faction_choisie".into()] { s.camp.flags.insert(x); } run(&mut s, 0.3); s }

#[test]
fn le_siege_de_l_eternite() {
    use alw_core::{recit::St, siege as sg};
    let mut s = engage("a2_29", "libres"); let w = |q: [i32; 3]| ae::world(q); assert_eq!(s.adversaire(), Some(0), "pour les Libres Penseurs, le Conseil tient le palais");
    // devant la grande porte : la herse, sa garde
    let m = sg::marches(); ici(&mut s, w([m[0] + 3, m[1], m[2] + 8])); run(&mut s, 0.5);
    assert!(sg::herse().iter().all(|q| matches!(name(&s, w(*q)), "iron_bars" | "stone_arch")), "la herse est baissée");
    assert_eq!(s.horde.foes.iter().filter(|f| f.group == 98_000 && f.dead == 0.0).count(), sg::GARDE);
    // la galerie technique : refusée sans clé ni codes ; ouverte avec les codes du quartier savant
    let pn = w(sg::panneau()); ici(&mut s, [pn[0] + 1, pn[1], pn[2] + 1]); assert!(s.lever_at(pn)); run(&mut s, 0.3); assert!(s.notes.iter().any(|n| n.contains("Accès refusé")) && !s.flag("aeth_galerie_ouverte"));
    s.camp.flags.insert("aeth_pris_scientifique".into()); assert!(s.lever_at(pn)); run(&mut s, 0.3); assert!(s.flag("aeth_galerie_ouverte") && sg::porte_service().iter().all(|q| name(&s, w(*q)) == "air"));
    // les ambassades : on ne vous reçoit pas
    let am = w(sg::porte_ambassade()[0]); ici(&mut s, [am[0] - 2, am[1], am[2]]); run(&mut s, 0.3); assert!(s.flag("aeth_ambassade_refus") && !s.flag("aeth_ambassade_ouverte"));
    // la garde de la grande porte tombe : la herse se lève
    abattre(&mut s, |g| g == 98_000); run(&mut s, 0.5); assert!(s.flag("aeth_herse_levee") && sg::herse().iter().all(|q| name(&s, w(*q)) != "iron_bars"));
    // par les souterrains : la trappe du parvis, le tunnel, la trappe de la salle
    let a = w(sg::trappe_parvis()); assert_eq!(name(&s, a), "trapdoor_open"); assert_eq!(name(&s, [a[0], a[1] - 1, a[2]]), "ladder");
    let t = w(sg::tunnel()); ici(&mut s, t); run(&mut s, 0.3); assert!((s.player.p[1] - t[1] as f64).abs() < 0.6, "on tient dans le tunnel : {:?}", s.player.p);
    // (le tunnel débouche dans les celliers ; des cellules, l'échelle monte à la trappe de l'armurerie de la garde)
    let b = sg::trappe_salle(); assert_eq!(name(&s, [w(b)[0], w(b)[1] - 1, w(b)[2]]), "ladder"); ici(&mut s, w([b[0], b[1] + 1, b[2] + 1])); run(&mut s, 0.3); assert!(!s.flag("aeth_palais_pris"));
    let g = sg::genoux(); ici(&mut s, w([g[0] + 3, g[1], g[2] + 4])); run(&mut s, 0.3); assert!(s.flag("aeth_palais_pris") && s.flag("aeth_route_souterrains"), "{:?}", s.notes);
    skip(&mut s); run(&mut s, 0.5); assert_eq!(s.quest_state("a2_29"), St::Terminee); assert!(s.quest_state("a2_30").active());
}

#[test]
fn le_dernier_adversaire_seraphis() {
    use alw_core::{guerre as gu, recit::St, siege as sg};
    let mut s = engage("a2_30", "libres"); let w = |q: [i32; 3]| ae::world(q);
    let g = sg::genoux(); ici(&mut s, w([g[0] + 3, g[1], g[2] + 4])); run(&mut s, 0.5); let sp = alw_core::hostile::species("boss_seraphis").unwrap();
    let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("Seraphis se lève"); assert!(s.npc("seraphis").is_none());
    for q in sg::piliers() { assert_eq!(name(&s, [w(q)[0], w(q)[1] + 1, w(q)[2]]), "crystal_white", "les piliers d'or"); }
    // intouchable tant que les piliers tiennent, même d'un coup mortel
    let me = s.player.p; let h = s.horde.foes[i].hp; s.horde.strike(i, 99_999.0, me, "épée", false); run(&mut s, 0.3); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("il se relève"); assert!(s.horde.foes[i].hp >= h - 0.01);
    for q in sg::piliers() { let c = w(q); s.world.edit(c[0], c[1] + 1, c[2], 0); } run(&mut s, 0.3); assert!(s.aeth.siege.piliers.iter().all(|x| *x > 0.0));
    let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).unwrap(); let me = s.player.p; s.horde.strike(i, 99_999.0, me, "épée", false); run(&mut s, 0.5);
    assert!(s.flag("aeth_dernier_vaincu"), "{:?}", s.notes); assert!(s.npc("seraphis").is_some(), "à genoux devant le trône");
    // son sort : ni la prison ni l'exil (on ne tient ni la caserne ni les routes) ; on le tue
    s.talk_camp("seraphis"); let l = lire(&mut s); assert!(l.iter().any(|x| x.contains("Qu'allez-vous faire")), "{l:?}"); let ch = s.camp_view().unwrap().choices.clone(); assert_eq!(ch.len(), 2, "{ch:?}");
    repondre(&mut s, "Il n'y aura pas"); lire(&mut s); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); }
    run(&mut s, 0.5); assert!(s.flag("aeth_sort_tue") && s.flag("aeth_vainqueur_libres")); assert!((0..7).all(|k| s.tenu_par(k) == 3), "les Libres Penseurs tiennent toute la cité"); assert!(s.npc("seraphis").is_none());
    run(&mut s, 3.5); let ban = w(ae::palais(-17, 18, 8)); assert_eq!(name(&s, ban), "banner_green@1", "les bannières du palais aux couleurs des Libres Penseurs, toujours à plat contre leur mur"); skip(&mut s); run(&mut s, 0.5); assert_eq!(s.quest_state("a2_30"), St::Terminee); assert!(s.quest_state("a2_31") != St::Indisponible);
    let _ = gu::FACTIONS;
}

#[test]
fn les_autres_adversaires() {
    use alw_core::siege as sg;
    for (f, chef, boss) in [("conseil", "kaelos", "boss_kaelos"), ("savoir", "lysandra", "boss_lysandra"), ("transc", "elara", "boss_elara")] {
        let mut s = engage("a2_30", f); let w = |q: [i32; 3]| ae::world(q); s.camp.flags.insert("aeth_pris_militaire".into());
        s.camp.rel.insert("secteur_militaire".into(), alw_core::guerre::FACTIONS.iter().position(|x| x.0 == f).unwrap() as i32);
        { let g = sg::genoux(); ici(&mut s, w([g[0] + 3, g[1], g[2] + 4])); } run(&mut s, 0.5); let sp = alw_core::hostile::species(boss).unwrap(); assert!(s.horde.foes.iter().any(|x| x.sp == sp && x.dead == 0.0), "{boss}");
        s.notes.clear(); for _ in 0..(16.0 / DT) as usize { s.vit[0] = 100.0; s.tick(DT, Input::default(), Actions::default()); if !s.dans_la_cite() { break; } }
        match chef { "kaelos" => assert!(s.notes.iter().any(|n| n.contains("la garde")), "{chef} : {:?}", s.notes), "lysandra" => assert!(s.notes.iter().any(|n| n.contains("pesanteur")), "{chef} : {:?}", s.notes), _ => assert!(s.notes.iter().any(|n| n.contains("tourelle")), "{chef} : {:?}", s.notes) }
        // l'abattre (hors du bouclier) : il se rend ; la prison est possible (on tient la caserne)
        { let g = sg::genoux(); ici(&mut s, w([g[0] + 3, g[1], g[2] + 4])); } for _ in 0..200 { s.aeth.siege.bouclier = 0.0; if let Some(i) = s.horde.foes.iter().position(|x| x.sp == sp && x.dead == 0.0) { let me = s.player.p; s.horde.strike(i, 99_999.0, me, "épée", false); } run(&mut s, 0.1); if s.flag("aeth_dernier_vaincu") { break; } }
        assert!(s.flag(&format!("aeth_vaincu_{chef}")), "{chef} se rend : {:?}", s.notes);
        s.talk_camp(chef); lire(&mut s); repondre(&mut s, "Vous finirez"); lire(&mut s); for _ in 0..10 { if s.camp_view().is_none() { break } s.camp_next(); lire(&mut s); } run(&mut s, 0.5);
        assert!(s.flag("aeth_sort_prison") && s.flag(&format!("aeth_vainqueur_{f}")), "{chef}");
    }
}

#[test]
fn le_heros_d_aethéria() {
    use alw_core::{heros as he, recit::St};
    // les Libres Penseurs ont gagné ; Seraphis, vaincu, est en prison
    let mut s = engage("a2_31", "libres"); let w = |q: [i32; 3]| ae::world(q);
    for f in ["aeth_dernier_vaincu", "aeth_vaincu_seraphis", "aeth_sort_prison", "aeth_sort_decide", "aeth_victoire", "aeth_vainqueur_libres"] { s.camp.flags.insert(f.into()); }
    run(&mut s, 0.3); assert_eq!(s.gouvernement()[0], "orvann"); assert!(!s.gouvernement().contains(&"seraphis"), "Seraphis est en prison : il ne siège pas");
    let o = s.npc("orvann").expect("Orvann sur le palier"); let p = w(ae::palais(he::PALIER[0][0], he::PALIER[0][1], he::PALIER[0][2])); assert!((o[0] - p[0] as f64 - 0.5).abs() < 0.1 && (o[2] - p[2] as f64 - 0.5).abs() < 0.1);
    // la cérémonie, sur le parvis
    aller(&mut s, "parvis"); assert!(s.camp_view().is_some() || s.flag("aeth_ceremonie_vue"), "la cérémonie commence"); skip(&mut s); run(&mut s, 0.5);
    assert!(s.flag("aeth_ceremonie_vue") && s.camp.done.contains("a2_31.ceremonie"), "{:?}", s.notes);
    let o = s.npc("orvann").unwrap(); let c = w(ae::palais(he::CONSEIL[0][0], he::CONSEIL[0][1], he::CONSEIL[0][2])); assert!((o[2] - c[2] as f64 - 0.5).abs() < 0.1, "le gouvernement passe dans la salle du Conseil");
    assert!(ae::zone_contains("palais_conseil", o), "{o:?}");
    // le gouvernement : ce qui change, le sort du vaincu, les récompenses
    let l = parler(&mut s, "orvann", &["Qu'est-ce qui change"]); assert!(l.iter().any(|x| x.contains("ni couronne")), "{l:?}"); assert!(l.iter().any(|x| x.contains("Seraphis est aux cellules")), "{l:?}");
    assert!(s.camp.codex.contains(&"a8_libres".to_string()));
    let l = parler(&mut s, "orvann", &["Et pour moi"]); assert!(l.iter().any(|x| x.contains("toit-jardin")), "{l:?}"); assert_eq!(s.count("cle_residence"), 1); assert_eq!(s.count("medaille_eternite"), 1); assert!(s.count("engrenage_aether") >= 2);
    // la résidence (un lit à l'étage) : la quête se clôt
    let (a, b) = ae::zone("residence").unwrap(); let lit = (a[0]..=b[0]).flat_map(|x| (a[1]..=b[1]).flat_map(move |y| (a[2]..=b[2]).map(move |z| [x, y, z])));
    aller(&mut s, "residence"); assert!(lit.into_iter().any(|q| name(&s, q).starts_with("bed")), "la résidence a un lit"); skip(&mut s); run(&mut s, 0.5);
    assert_eq!(s.quest_state("a2_31"), St::Terminee, "{:?}", s.notes); assert!(s.quest_state("a2_32").active());
    // au-delà des frontières : l'autorisation ouvre le passage derrière le trône
    aller(&mut s, "palais_conseil"); let l = parler(&mut s, "orvann", &["J'y descendrai"]); assert!(l.iter().any(|x| x.contains("chambre du Prisme")), "{l:?}"); assert!(s.flag("aeth_prisme_ouvert"));
    let g = alw_core::siege::genoux(); ici(&mut s, w(g)); run(&mut s, 0.3); assert!(s.flag("aeth_passage_ouvert"), "{:?}", s.notes);
    let (t, r, p) = (w(ae::palais(0, 6, 3)), w(ae::palais(0, 6, 2)), w(ae::palais(0, 5, 3)));
    assert_eq!(name(&s, t), "air"); assert_eq!(name(&s, r), "throne@2"); assert!(name(&s, p).starts_with("trapdoor_open"), "{}", name(&s, p)); assert_eq!(name(&s, [p[0], p[1] - 1, p[2]]), "ladder");
    // la chambre, le Prisme
    aller(&mut s, "prisme"); run(&mut s, 0.3); assert!(s.camp.done.contains("a2_32.descendre"));
    aller(&mut s, "prisme_socle"); skip(&mut s); run(&mut s, 0.5); skip(&mut s); run(&mut s, 0.3);
    assert_eq!(s.quest_state("a2_32"), St::Terminee, "{:?}", s.notes); assert!(s.camp.codex.contains(&"prisme_mondes".to_string()));
}

#[test]
fn les_cinq_ages() {
    use alw_core::{aeth_pnj as pn, heros as he};
    // chaque monument : des blocs qui existent, sans lumière, tous portés (reliés au socle posé sur le parvis)
    for f in 0..5 { let m = he::monument(f); let at: std::collections::HashSet<[i32; 3]> = m.iter().map(|x| x.0).collect();
        for (_, n) in &m { let b = alw_core::blocks::by_name(n).unwrap_or_else(|| panic!("{n}")); assert_eq!(BLOCKS[b as usize].light, 0, "{n} : pas de lumière ajoutée"); }
        let mut vu: std::collections::HashSet<[i32; 3]> = at.iter().filter(|p| p[1] == 0).copied().collect(); let mut pile: Vec<[i32; 3]> = vu.iter().copied().collect();
        while let Some(p) = pile.pop() { for d in [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] { let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]]; if at.contains(&q) && vu.insert(q) { pile.push(q); } } }
        assert_eq!(vu.len(), at.len(), "le monument {f} : tout est porté"); }
    // les Gardiens de l'Ordre gagnent : l'Âge de Fer, la garde en rouge, le monument, les lois dans la bouche des gardes
    let mut s = engage("a2_31", "ordre"); for f in ["aeth_victoire", "aeth_vainqueur_ordre"] { s.camp.flags.insert(f.into()); }
    aller(&mut s, "parvis"); skip(&mut s); run(&mut s, 0.5);
    assert_eq!(s.age(), Some(2)); /* (l'uniforme dessiné suit s.age() : une variable globale, que les autres tests touchent en parallèle) */ assert!(s.camp.codex.contains(&"age_ordre".to_string()) && s.notes.iter().any(|n| n.contains("l'Âge de Fer")), "{:?}", s.notes);
    assert!(s.flag("aeth_monument")); let c = ae::world(he::MONUMENT); assert_eq!(name(&s, [c[0], c[1] + 4, c[2]]), "statue_top"); assert_eq!(name(&s, [c[0], c[1], c[2] + 3]), "aether_carved");
    let garde = s.aeth.folk.iter().find(|w| w.kind == 6).expect("un garde").clone(); assert!(pn::LOIS[2].contains(&pn::line_age(&garde, 0, s.age())));
    let passant = s.aeth.folk.iter().find(|w| w.kind == 0).unwrap().clone(); assert!((0..8).any(|n| pn::AGES[2].contains(&pn::line_age(&passant, n, s.age()))));
    // la cité change vraiment (Partie XI) : les récompenses de la faction, les prix, la vigilance des gardes ; les bannières
    // de la ville aux couleurs du vainqueur
    assert!(s.notes.iter().any(|n| n.starts_with("Récompenses")) && s.count("steel_sword") >= 1, "les récompenses des Gardiens de l'Ordre");
    assert_eq!(s.prix_age(1000), 1100); assert!((s.vigilance_age() - 1.25).abs() < 1e-9); assert_eq!(s.cout_pouvoir(20.0, 8.0), (20.0, 8.0));
    run(&mut s, 2.0); let ban = ae::world(ae::palais(-17, 18, 8)); assert!(name(&s, ban).starts_with("banner_red"), "les bannières du palais aux couleurs de l'Ordre : {}", name(&s, ban));
    // avant la victoire, rien de tout cela
    let mut t = engage("a2_29", "ordre"); run(&mut t, 0.3); assert_eq!(t.age(), None); assert!(!t.flag("aeth_monument"));
}

#[test]
fn la_capitale_se_parcourt_dessus_et_dessous() {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5);
    // un escalier de terrasse : du haut d'une rue, à pied, jusqu'à la rue d'en bas (huit blocs plus bas)
    let (h, d) = ae::escaliers()[ae::escaliers().len() / 2]; let haut = ae::world(h); ici(&mut s, haut);
    let bas = ae::world([h[0] + 10 * d[0], h[1] - ae::STEP, h[2] + 10 * d[1]]); println!("escalier : de {haut:?} à {bas:?} ({} escaliers)", ae::escaliers().len());
    assert!(on_entre_a_pied(&s, haut, (bas, bas)), "l'escalier descend d'une terrasse à l'autre");
    // les galeries : par l'édicule le plus proche d'un coin de l'anneau, l'escalier en colimaçon, jusqu'à l'anneau
    let e = ae::cadastre().iter().filter(|i| i.pat == "accès aux galeries").min_by_key(|i| (i.acces[0] + 110).pow(2) + (i.acces[1] + 110).pow(2)).unwrap().clone();
    let porte = ae::world([e.acces[0], e.y + 1, e.acces[1]]); let m = ae::world([(e.acces[0] - 110) / 2, e.y + 1, (e.acces[1] - 110) / 2]); ici(&mut s, m); s.player.p = [porte[0] as f64 + 0.5, porte[1] as f64, porte[2] as f64 + 0.5];
    let anneau = (ae::world([-97, ae::GAL_Y + 1, -111]), ae::world([-95, ae::GAL_Y + 1, -109])); // (l'anneau, passé la salle de distribution du coin)
    assert!(on_entre_a_pied(&s, porte, anneau), "de la porte de l'édicule à l'anneau des galeries, à pied");
    // les galeries restent dans la roche : sous chaque édicule et au bout de chaque branche, le dessous de l'île est plus bas
    for i in ae::cadastre().iter().filter(|i| i.pat == "accès aux galeries") { let c = ae::world([(i.r[0] + i.r[2]) / 2, 0, (i.r[1] + i.r[3]) / 2]);
        let b = ae::under_tip(c[0] as f64 + 0.5, c[2] as f64 + 0.5).unwrap(); assert!(b < (ae::GAL_Y - 1) as f64, "sous l'édicule {:?}, le dessous est à {b}", i.r); }
    // les passages secrets : derrière un mur fissuré, un boyau et une cache avec son coffre
    assert!(ae::secrets().len() >= 2, "{} passages secrets", ae::secrets().len());
    for (c, _) in ae::secrets() { let p = ae::world(*c); ici(&mut s, [p[0], p[1] + 30, p[2]]); assert!(name(&s, p).starts_with("chest"), "un coffre au bout du passage secret, en {c:?} : {}", name(&s, p)); }
    // une habitation à vendre : trop chère sans argent, achetée avec ; on aménage chez soi, pas chez les autres
    let l = ae::a_vendre()[0].clone(); let i = ae::cadastre()[l.inst].clone(); let pn = ae::world(l.panneau); ici(&mut s, pn); assert_eq!(name(&s, pn), "signpost");
    let dedans = ae::world([(i.r[0] + i.r[2]) / 2, i.y + 2, (i.r[1] + i.r[3]) / 2]); assert!(s.aeth_chez_autrui(dedans), "pas encore à nous");
    let piece = s.count("worn_coin"); if piece > 0 { s.camp_do(&format!("prend worn_coin {piece}")).unwrap(); }
    assert!(s.aeth_panneau(pn)); assert!(s.aeth_chez_autrui(dedans), "sans argent, pas d'achat"); assert!(s.notes.iter().any(|n| n.contains("à vendre")), "{:?}", s.notes);
    s.camp_do("donne worn_coin 2000").unwrap(); assert!(s.aeth_panneau(pn)); assert!(!s.aeth_chez_autrui(dedans), "achetée : on peut l'aménager");
    assert!(s.count("worn_coin") < 2000, "on a payé"); let autre = ae::cadastre().iter().find(|j| j.num != i.num && j.pat == "B14").unwrap(); assert!(s.aeth_chez_autrui(ae::world([(autre.r[0] + autre.r[2]) / 2, autre.y + 2, (autre.r[1] + autre.r[3]) / 2])), "la maison d'à côté n'est pas à nous");
    assert_eq!(ae::a_vendre().len(), 18, "dix-huit habitations à vendre");
}

#[test]
fn les_habitants_vivent_au_rythme_des_heures() {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s);
    let compte = |s: &Session| { let f = &s.aeth.folk; (f.iter().filter(|w| w.p[1] > -500.0 && w.seed >= 140_000 && w.seed % 4 == 0 && !matches!(w.kind, 6 | 7)).count(), f.iter().filter(|w| w.p[1] > -500.0 && !matches!(w.kind, 6 | 7 | 10)).count(), f.iter().filter(|w| w.p[1] > -500.0 && matches!(w.kind, 6 | 7)).count()) };
    s.hour = 12.0; run(&mut s, 0.2); let (postes, gens, gardes) = compte(&s); println!("midi : {postes} à leur poste, {gens} passants, {gardes} gardes");
    assert!(postes > 300, "à midi, les boutiques et les ateliers ont leur monde"); assert!(gens > 5000);
    s.hour = 2.0; run(&mut s, 0.2); let (p2, g2, gd2) = compte(&s); println!("2 h : {p2} à leur poste, {g2} passants, {gd2} gardes");
    assert_eq!(p2, 0, "la nuit, personne à son poste (hors les gardes des casernes)");
    // le soir, ceux qui ont une maison y rentrent à pied : à 21 h 30, une partie marche vers sa porte, et elle s'en
    // rapproche ; d'autres sont déjà chez eux ; le matin, ils ressortent par leur porte
    let porte = |w: &alw_core::aeth_pnj::Walker| { let m = w.maison.unwrap(); let p = ae::world([m[0], 0, m[2 - 1]]); ((w.p[0] - p[0] as f64 - 0.5).hypot(w.p[2] - p[2] as f64 - 0.5), w.dedans) };
    s.hour = 12.0; for _ in 0..60 { s.hour = 12.0; run(&mut s, 0.5); } /* (une demi-minute : ils s'éloignent de chez eux) */ let avec: Vec<usize> = (0..s.aeth.folk.len()).filter(|&i| s.aeth.folk[i].maison.is_some()).collect(); assert!(avec.len() > 3000, "{} habitants ont une maison", avec.len());
    s.hour = 22.5; run(&mut s, 0.2); let avant: Vec<(f64, bool)> = avec.iter().map(|&i| porte(&s.aeth.folk[i])).collect();
    for _ in 0..60 { s.hour = 22.5; run(&mut s, 0.5); } let apres: Vec<(f64, bool)> = avec.iter().map(|&i| porte(&s.aeth.folk[i])).collect();
    let rentrent = (0..avec.len()).filter(|&k| !avant[k].1 && alw_core::noise::hash_float(s.aeth.folk[avec[k]].seed as i32, 0, 97, 1) < alw_core::aeth_pnj::part_nuit(22.5)).collect::<Vec<_>>();
    let rapproches = rentrent.iter().filter(|&&k| apres[k].1 || apres[k].0 < avant[k].0 - 3.0).count(); let arrives = rentrent.iter().filter(|&&k| apres[k].1).count();
    println!("le soir : {} rentrent, {rapproches} se sont rapprochés de leur porte ou sont rentrés, {arrives} sont chez eux", rentrent.len());
    assert!(rapproches * 10 > rentrent.len() * 7, "la plupart vont vers leur porte"); assert!(arrives > 0);
    s.hour = 9.0; run(&mut s, 0.3); let k = rentrent.iter().find(|&&k| apres[k].1).unwrap(); let w = &s.aeth.folk[avec[*k]]; assert!(!w.dedans && w.p[1] > -500.0 && porte(w).0 < 3.0, "le matin, il ressort par sa porte"); assert!(g2 * 4 < gens, "la nuit, la plupart sont rentrés"); assert_eq!(gd2, gardes, "les gardes veillent");
}

#[test]
fn les_habitants_vivent_chez_eux() {
    // rentrés pour la nuit, ceux dont la maison est près de nous y entrent par leur porte, vont de pièce en pièce, s'assoient,
    // et se couchent dans un lit quand la nuit est avancée ; jamais dans un mur
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s);
    for _ in 0..40 { s.hour = 22.0; run(&mut s, 0.5); }
    for _ in 0..240 { s.hour = 23.5; run(&mut s, 0.5); }
    let dans = |s: &Session| s.aeth.folk.iter().filter(|w| w.dedans && w.chez.is_some() && w.p[1] > -500.0).count();
    let c: Vec<(usize, usize, usize)> = s.aeth.folk.iter().filter_map(|w| w.chez.as_ref().map(|c| c.compte())).collect(); println!("maisons relevées : {} ; avec lit {}, avec siège {} ; cases en moyenne {}", c.len(), c.iter().filter(|x| x.1 > 0).count(), c.iter().filter(|x| x.2 > 0).count(), c.iter().map(|x| x.0).sum::<usize>() / c.len().max(1));
    let n_soir = dans(&s); let assis = s.aeth.folk.iter().filter(|w| w.chez.is_some() && w.pose == 1).count();
    for _ in 0..240 { s.hour = 3.0; run(&mut s, 0.5); }
    let (n, couches) = (dans(&s), s.aeth.folk.iter().filter(|w| w.chez.is_some() && w.pose == 3).count());
    println!("chez eux, visibles : {n_soir} le soir ({assis} assis), {n} à 3 h dont {couches} couchés");
    assert!(n > 20, "des habitants vivent dans leur maison"); assert!(couches > 5, "la nuit, on dort dans un lit");
    for w in s.aeth.folk.iter().filter(|w| w.chez.is_some() && w.p[1] > -500.0) { let q = [w.p[0].floor() as i32, (w.p[1] + 0.01).floor() as i32, w.p[2].floor() as i32];
        if w.pose == 3 { assert!(name(&s, q).starts_with("bed"), "couché dans un lit : {} en {q:?}", name(&s, q)); continue; }
        if w.pose == 1 { continue; }
        for d in 0..2 { let n = name(&s, [q[0], q[1] + d, q[2]]); let b = BLOCKS.iter().find(|b| b.name == n).unwrap(); assert!(!b.solid || n.starts_with("door"), "personne dans un mur : {n} en {q:?}"); } }
    // le matin, il ressort par sa porte
    for _ in 0..20 { s.hour = 9.0; run(&mut s, 0.5); } assert_eq!(s.aeth.folk.iter().filter(|w| w.chez.is_some()).count(), 0, "le matin, tout le monde est sorti");
}

#[test]
fn le_bestiaire_d_aetheria_est_complet() {
    // les quinze ennemis du cahier (§ 35), chacun avec ses talents, ses forces et sa faiblesse : leur espèce dans le bestiaire
    let b = alw_core::hostile::bestiary();
    for (cahier, id) in [("garde standard", "partisan"), ("tireur d'Éther", "tireur"), ("automate militaire", "automate_forge"), ("drone sentinelle", "drone_sentinelle"), ("canalisateur", "canalisateur"),
        ("Aethérien corrompu", "aetherien_corrompu"), ("spectre du Néant", "echo_neant"), ("traqueur", "traqueur"), ("araignée cristalline", "araignee_cristalline"), ("sentinelle antique", "automate_ancien"),
        ("chevalier du Néant", "chevalier_neant"), ("anomalie dimensionnelle", "anomalie"), ("créature biologique mutante", "bete_corrompue")] {
        let k = alw_core::hostile::species(id).unwrap_or_else(|| panic!("{cahier} : l'espèce {id}")); let sp = &b.species[k]; assert!(sp.hp > 0.0 && sp.dmg > 0.0, "{cahier}"); }
    // les nouveaux hantent les Terres corrompues : chacun paraît quand on approche de sa place
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); let mut vus = std::collections::HashSet::new();
    for (_, p) in Session::terres_places() { let q = [p[0] + 6.0, p[1] + 3.0, p[2]]; s.player.p = q; ready(&mut s); s.player.p = q; run(&mut s, 1.2); for f in &s.horde.foes { vus.insert(b.species[f.sp].id); } }
    println!("dans les Terres : {vus:?}");
    for id in ["traqueur", "araignee_cristalline", "canalisateur", "chevalier_neant", "anomalie", "aetherien_corrompu", "drone_sentinelle"] { assert!(vus.contains(id), "{id} dans les Terres"); }
}

#[test]
fn les_quetes_secondaires_se_jouent() {
    use alw_core::recit::St;
    // à la fin de l'acte I, les gens des quêtes secondaires attendent devant leurs bâtiments, et les vingt quêtes générales
    // sont proposées (les autres viennent avec les actes suivants)
    let mut s = au_debut_de("a2_05");
    for (p, l) in ae::PNJ_SECONDAIRES.iter().filter(|x| x.0 != "veuve_darius") { let n = s.npc(p).unwrap_or_else(|| panic!("{p} attend devant {l}")); let b = ae::lieu(l).unwrap(); let c = ae::world([b.acces[0], 0, b.acces[1]]); assert!((n[0] - c[0] as f64).abs() + (n[2] - c[2] as f64).abs() < 12.0, "{p} près de {l}"); }
    let gen = (1..=20).filter(|k| s.quest_state(&format!("s{k:02}")) == St::Disponible).count(); println!("{gen} quêtes générales proposées"); assert!(gen >= 14, "{gen}");
    // « Le cristal perdu » de bout en bout : Thalia, le théâtre, Ronan (on paie), Thalia
    parler(&mut s, "thalia", &["Je m'en occupe"]); assert!(s.quest_state("s01").active());
    s.add_item("worn_coin", 40); aller(&mut s, "theatre"); run(&mut s, 0.5); assert!(s.camp.done.contains("s01.theatre"), "{:?}", s.camp.done);
    parler(&mut s, "ronan", &["Je paie"]); assert!(s.camp.done.contains("s01.ronan") && s.flag("aeth_s01_paye"));
    parler(&mut s, "thalia", &["Le voici"]); assert_eq!(s.quest_state("s01"), St::Terminee, "{:?}", s.camp.done);
    // « Le soldat disparu » : poursuivre les contrebandiers coûte la vie à Darius (son épouse attend à sa place)
    parler(&mut s, "elise_garde", &["Je m'en occupe"]); aller(&mut s, "bastion"); run(&mut s, 0.5); parler(&mut s, "darius", &["Je les poursuis"]);
    assert!(s.flag("aeth_darius_mort") && s.npc("darius").is_none() && s.npc("veuve_darius").is_some(), "Darius est mort, Ilse l'attend");
    parler(&mut s, "elise_garde", &["Je vous ai dit"]); assert_eq!(s.quest_state("s06"), St::Terminee);
    // « Les dettes du marchand » : un choix, et ses conséquences sur les relations
    parler(&mut s, "cassia", &["Je m'en occupe"]); parler(&mut s, "darvel", &["J'en parlerai"]); let r0 = s.relation("darvel"); parler(&mut s, "cassia", &["Darvel abuse"]);
    assert_eq!(s.quest_state("s03"), St::Terminee); assert!(s.relation("darvel") < r0 && s.flag("aeth_s03_cassia"));
    // les quêtes des factions viennent après l'acte II, l'une après l'autre
    let mut t = au_debut_de("a2_09"); for f in ["fc1", "fk1", "fo1", "fl1", "ft1"] { assert_eq!(t.quest_state(f), St::Disponible, "{f}"); }
    parler(&mut t, "intendant", &["Je m'en occupe"]); aller(&mut t, "marche"); run(&mut t, 0.5); aller(&mut t, "entrepot"); run(&mut t, 0.5); let r = t.relation("seraphis");
    parler(&mut t, "intendant", &["Elles sont praticables"]); assert_eq!(t.quest_state("fc1"), St::Terminee, "{:?}", t.camp.done); assert!(t.relation("seraphis") > r, "la réputation du Conseil monte");
    assert_eq!(t.quest_state("fc2"), St::Disponible, "la suivante");
}

#[test]
fn l_eau_batie_ne_deborde_pas_des_canaux() {
    // Au pied de la grande avenue, où ses canaux descendent les terrasses en petites chutes : rien ne coule ni ne déborde.
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); s.player.fly = true;
    let c = ae::world([0, 0, 0]); s.player.p = [c[0] as f64 + 9.5, 60.0, c[2] as f64 - 74.5]; prets(&mut s); run(&mut s, 25.0);
    let p = s.player.p; let mut coulee = 0; let mut eau = 0;
    for x in -48..48 { for z in -48..48 { for y in 2..80 { let b = s.world.get(p[0] as i32 + x, y, p[2] as i32 + z).unwrap_or(0); if is_water(b) { eau += 1; if b != B::WATER { coulee += 1; } } } } }
    println!("eau {eau}, coulées {coulee}"); assert_eq!(coulee, 0, "de l'eau a débordé ({coulee} cases)");
}
#[test]
fn les_coulees_deja_sauvegardees_s_en_vont() {
    // Une partie où l'eau avait déjà débordé : ses coulées (gardées comme modifications du monde) disparaissent au
    // chargement ; les autres modifications (un bloc posé) restent.
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); s.player.fly = true;
    let c = ae::world([0, 0, 0]); let here = [c[0] as f64 + 9.5, 60.0, c[2] as f64 - 74.5]; s.player.p = here; prets(&mut s);
    let flots: Vec<(i32, i32, i32, Id)> = (0..6).map(|k| (c[0] + 4 + k, 47, c[2] - 70, B::WATER_1 + 2)).collect(); s.world.edit_many(&flots);
    let pose = (c[0] + 4, 48, c[2] - 70); s.world.edit(pose.0, pose.1, pose.2, by_name("stone").unwrap());
    let garde = |e: &std::collections::HashMap<(i32, i32), std::collections::HashMap<u32, Id>>, p: (i32, i32, i32)| { let k = (p.0.div_euclid(32), p.2.div_euclid(32)); let i = idx(p.0.rem_euclid(32) as usize, p.1 as usize, p.2.rem_euclid(32) as usize) as u32; e.get(&k).and_then(|m| m.get(&i)).copied() };
    let e0 = s.world.edits(); assert!(flots.iter().all(|f| garde(&e0, (f.0, f.1, f.2)).is_some_and(is_water)), "les coulées sont dans la partie");
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 90.0, 0.5]); l.load_text(&t).unwrap(); let e = l.world.edits();
    assert!(flots.iter().all(|f| garde(&e, (f.0, f.1, f.2)).is_none_or(|b| !is_water(b))), "les coulées d'Aethéria sont ôtées"); assert_eq!(garde(&e, pose), by_name("stone"), "le bloc posé reste");
}

#[test]
fn chaque_pont_relie_la_ville_et_son_territoire_de_plain_pied() {
    // On marche de la ville jusqu'au territoire par le milieu du pont : jamais plus d'un bloc à franchir d'un pas à l'autre
    // (avant, le pont sortait de la falaise de la ville seize à trente-deux blocs sous la terrasse).
    let g = WorldGen::new(SEED); let c = DIMS[0].center; let mut cache = std::collections::HashMap::new();
    let mut at = |x: i32, y: i32, z: i32| -> Id { let (wx, wz) = (c[0] + x, c[1] + z); let v = cache.entry((wx.div_euclid(32), wz.div_euclid(32))).or_insert_with(|| g.gen_world(wx.div_euclid(32), wz.div_euclid(32))); v[idx(wx.rem_euclid(32) as usize, y as usize, wz.rem_euclid(32) as usize)] };
    for k in 0..4 {
        let (s0, s1) = (ae::bridge_begin(k), ae::bridge_end(k)); let a = ae::bridge_pt(k, s0 - 10, 0); let mut y = ae::capital_top(a[0] as f64 + 0.5, a[1] as f64 + 0.5).unwrap().0.floor() as i32 + 1;
        for s in s0 - 10..=s1 + 10 { let p = ae::bridge_pt(k, s, 0);
            let verre = by_name("aether_glass").unwrap(); /* la barrière de la porte, que la campagne ouvre */ let ok = |yy: i32, at: &mut dyn FnMut(i32, i32, i32) -> Id| { let b = at(p[0], yy - 1, p[1]); let libre = |q: Id| !is_solid(q) || q == verre; b != 0 && is_solid(b) && b != verre && libre(at(p[0], yy, p[1])) && libre(at(p[0], yy + 1, p[1])) };
            let n = [y, y + 1, y - 1].into_iter().find(|yy| ok(*yy, &mut at));
            assert!(n.is_some(), "pont {k} ({}) : pas de passage à {s} (de {s0} à {s1}) depuis la hauteur {y}", ae::LANDS[k].0); y = n.unwrap(); }
    }
}
