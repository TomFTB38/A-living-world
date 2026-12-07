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
    let start = [e[0], e[1], e[2] - 40]; s.player.p = [start[0] as f64 + 0.5, start[1] as f64, start[2] as f64 + 0.5]; ready(&mut s);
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
    let door = w(p.porte[0]); s.player.p = [door[0] as f64 + 0.5, door[1] as f64, door[2] as f64 + 3.5]; ready(&mut s); run(&mut s, 0.5);
    assert!(p.porte.iter().all(|q| { let c = w(*q); s.world.get(c[0], c[1], c[2]) == Some(0) }), "la grille s'ouvre : {:?}", p.porte.iter().map(|q| name(&s, w(*q))).collect::<Vec<_>>());
    // de la halle jusqu'à la salle, à pied, par le colimaçon
    let start = [door[0], door[1], door[2] + 3]; let c = w(p.centre); let into = ([c[0] - 4, c[1] - 1, c[2] - 4], [c[0] + 4, c[1] + 1, c[2] + 4]);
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
    s.aeth.ether = 3.0; s.aeth.pouvoirs.cd = [0.0; 3]; s.aeth.pouvoirs.sel = 1; assert!(s.pouvoir().contains("pas assez"));
    assert!(s.pouvoir_suivant().contains("Onde"));
}
