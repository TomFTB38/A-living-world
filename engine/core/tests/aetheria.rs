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
    let c = g.column(cx - 20.0, cz - 50.0); assert_eq!(c.h, ae::L5 as f64, "le sol du palais"); assert_eq!(g.column(cx + 1500.0, cz).h, 0.0, "au-dessus du vide");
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
    // la seconde fois, pas de cinématique
    s.command("/aetheria"); assert!(s.camp_view().is_none());
}

#[test]
fn les_frontieres_ne_se_contournent_pas() {
    let mut s = session(); s.command("/aetheria"); ready(&mut s); skip(&mut s); run(&mut s, 0.5);
    let over = ae::world([316, ae::L0 + 1, 316]); assert!(ae::ground(over[0] as f64, over[2] as f64).is_none(), "au-dessus du vide"); let on = ae::world(ae::PLAZA_SPOT);
    assert!(s.aeth_refuse(over).is_some(), "pas de pont improvisé au-dessus de l'abîme"); assert!(s.aeth_refuse(on).is_none(), "sur l'île, on bâtit");
    // au-dessus du vide, on ne bâtit pas ; sur l'île, si
    let a = ae::world([0, ae::L0 + 1, 0]); let edge = ae::world([(ae::capital_r(0.0) + 6.0) as i32, ae::L0, 0]);
    let g = ae::gates(); let z = g[0].zone; let c = [(z.0[0] + z.1[0]) / 2, ae::L0 + 3, (z.0[2] + z.1[2]) / 2];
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
