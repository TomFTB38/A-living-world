//! La campagne « L'Héritage des Oubliés », phases 1 et 2 : le récit se lit et tout ce qu'il nomme existe ; la première ruine,
//! salle par salle, avec les gestes du joueur ; puis la campagne de bout en bout dans un vrai monde : le présage, Eldran sur
//! la place de son village, la conversation ramifiée (refuser, revenir, accepter), le journal, la boussole, la ruine qui se
//! bâtit, ses énigmes, ses gardiens, l'Écho du Néant, le prisme, la vision, le retour, la suite ; et les accidents : la
//! conversation interrompue, la cinématique passée, la mort, le prisme perdu, la sauvegarde rechargée en pleine quête.
//! Les chapitres II et III : la cité ensevelie et le sanctuaire gelé salle par salle (les gestes du joueur : creuser, pousser,
//! allumer un brasero, abaisser un levier), puis chaque chapitre de bout en bout dans le vrai monde.
use alw_core::campagne::{Camp, Site, ELDRAN};
use alw_core::recit::{book, St};
use alw_core::ruine::{self as ru, DEPTH};
use alw_core::sables as sb;
use alw_core::{blocks::*, player::*, sanctuaire::reach, session::*, stream::*};
use std::collections::BTreeSet;
const DT: f64 = 1.0 / 60.0;
const SEED: i32 = 20261104;
type Room = (i32, i32, i32, i32, i32);

fn ready(s: &mut Session) { for _ in 0..8000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { return; } std::thread::sleep(std::time::Duration::from_millis(3)); } panic!("trop long"); }
fn at(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { ru::at(o, q) }
fn name(s: &Session, p: [i32; 3]) -> &'static str { BLOCKS[s.world.get(p[0], p[1], p[2]).unwrap_or(0) as usize].name }
fn put(s: &mut Session, o: [i32; 3], q: [i32; 3]) { let c = at(o, q); s.player.p = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; s.player.v = [0.0; 3]; s.player.fly = false; }
fn run(s: &mut Session, secs: f64) { for _ in 0..(secs / DT).ceil() as usize { s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); } }
fn reach_from(s: &Session, o: [i32; 3], q: [i32; 3]) -> BTreeSet<[i32; 3]> { reach(&s.world, at(o, q), at(o, [-12, -3, -20]), at(o, [18, DEPTH + 6, 34])) }
fn into(set: &BTreeSet<[i32; 3]>, o: [i32; 3], r: Room) -> bool { set.iter().any(|c| { let (u, v, w) = (c[0] - o[0], c[1] - (o[1] - DEPTH), c[2] - o[2]); u >= r.0 && u <= r.1 && w >= r.2 && w <= r.3 && v >= 1 && v <= r.4 }) }
fn bars(s: &Session, o: [i32; 3], q: [i32; 3]) -> bool { name(s, at(o, q)).starts_with("iron_bars") }
fn push(s: &mut Session, o: [i32; 3], from: [i32; 3], b: [i32; 3]) { put(s, o, from); run(s, 0.05); put(s, o, from); assert!(s.push_at(at(o, b)), "pas de bloc en {b:?}"); run(s, 0.15); }
fn lever(s: &mut Session, o: [i32; 3], l: [i32; 3]) { assert!(s.lever_at(at(o, l)), "pas de levier en {l:?}"); run(s, 0.2); }
/// Le bloc des trois flammes : dans l'ordre des bannières.
fn solve_r1(s: &mut Session, o: [i32; 3]) { put(s, o, [13, 1, 5]); for l in ru::R1_LEVERS { lever(s, o, l); } }
/// Le poids : trois fois vers l'est, trois fois vers le sud.
fn solve_r2(s: &mut Session, o: [i32; 3]) { let mut b = ru::R2_BLOCK; while b[0] < ru::R2_PLATE[0] { push(s, o, [b[0] - 1, 1, b[2]], b); b[0] += 1; } while b[2] < ru::R2_PLATE[2] { push(s, o, [b[0], 1, b[2] - 1], b); b[2] += 1; } run(s, 0.3); }
/// Abat toutes les créatures (les gardiens).
fn slay(s: &mut Session) { let me = s.player.p; for i in 0..s.horde.foes.len() { if s.horde.foes[i].dead == 0.0 { s.horde.foes[i].hp = 1.0; s.horde.foes[i].up = 1.0; /* le Léviathan : dressé hors de l'eau */ s.horde.strike(i, 999.0, me, "sword", false); } } }
fn clear_arena(s: &mut Session, o: [i32; 3]) -> bool { put(s, o, [-1, 1, 16]); for _ in 0..240 { run(s, 0.25); if s.mech.arenas.iter().any(|a| a.name == "camp:arene" && a.state == 255) { return true; } if s.mech.arenas[0].out { slay(s); } } false }
fn flat() -> (Session, [i32; 3]) {
    let seed = alw_core::gen::FLAT | 0x321; let y = alw_core::gen::FLAT_Y;
    let mut s = Session::new(seed, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, y as f64 + 1.0, 0.5]); ready(&mut s); s.set_creative(false); s.hour = 12.0;
    run(&mut s, 0.2); s.wild.all.clear(); s.horde.foes.clear(); let o = [0, y, 0]; s.build_ruin(o); s.camp.sites.insert("ruine".into(), Site { o, built: true }); let _ = s.sync(); s.notes.clear(); (s, o)
}

#[test]
fn le_recit_se_lit_et_tout_ce_qu_il_nomme_existe() {
    let b = book(); let e = b.check(); assert!(e.is_empty(), "{}", e.join("\n"));
    println!("{} quêtes, {} personnages, {} nœuds, {} pages de codex, {} cinématiques", b.quests.len(), b.persos.len(), b.nodes.len(), b.codex.len(), b.scenes.len());
    assert!(b.quests.len() >= 3 && b.nodes.len() >= 20 && b.codex.len() >= 8 && b.scenes.len() >= 3);
    // la police du jeu sait tout écrire
    const CHARS: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~àâäçéèêëîïôöùûüœÀÂÇÉÈÊËÎÏÔÖÙÛÜŒ«»’·";
    for t in b.texts() { for c in t.chars() { assert!(CHARS.contains(c), "« {c} » ne s'écrit pas : {t}"); } }
    // la première conversation, comme demandée : quatre réponses à l'accueil (la quatrième si l'on a vu les créatures), quatre à l'offre
    let n = &b.nodes["eldran.accueil"]; assert!(n.lines[0].text.starts_with("Approche, voyageur")); assert_eq!(n.choices.len(), 4);
    let o = &b.nodes["eldran.offre"]; assert!(o.lines[0].text.starts_with("Une ruine a été découverte non loin d'ici")); let c: Vec<&str> = o.choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(c, ["Je vais explorer cette ruine.", "Qu'est-ce que j'y gagne ?", "Pourquoi ne pas y aller vous-même ?", "Je reviendrai plus tard."]);
    // une faute dans le fichier est signalée avec sa ligne
    let bad = alw_core::recit::parse("noeud a\ndit X | furieux | bonjour\n").unwrap_err(); assert!(bad.contains("ligne 2") && bad.contains("humeur"), "{bad}");
    // les blocs de la ruine existent tous
    let p = ru::carve_plan([0, 80, 0]); assert!(p.values().all(|b| *b != 0), "un nom de bloc inconnu dans la ruine"); println!("ruine : {} cases", p.len());
}

#[test]
fn la_ruine_salle_par_salle() {
    let (mut s, o) = flat();
    // l'escalier descend de la surface au seuil, une marche à la fois, avec de quoi passer la tête
    for k in 0..DEPTH - 1 { let (w, st) = (-(DEPTH + 1) + k, DEPTH - 1 - k); assert!(name(&s, at(o, [0, st, w])).starts_with("stone_bricks_stairs"), "marche {k}"); for h in 1..=2 { assert_eq!(name(&s, at(o, [0, st + h, w])), "air", "marche {k}"); } }
    let r = reach_from(&s, o, [0, 1, 0]); assert!(into(&r, o, ru::A) && into(&r, o, ru::R1), "le seuil et les trois flammes"); assert!(!into(&r, o, ru::R2), "la grille des flammes tient");
    // les trois flammes : un faux pas relève tout ; dans l'ordre des bannières, la grille se lève
    put(&mut s, o, [13, 1, 5]); lever(&mut s, o, ru::R1_LEVERS[1]); assert!(s.notes.iter().any(|n| n.contains("déclic")), "{:?}", s.notes); assert!(bars(&s, o, [10, 1, 9]));
    for (k, l) in ru::R1_LEVERS.iter().enumerate() { let n = (3..7).filter(|v| name(&s, at(o, [l[0], *v, l[2]])).starts_with("banner_gold")).count(); assert_eq!(n, k + 1, "les bannières du levier {k}"); }
    solve_r1(&mut s, o); assert!(!bars(&s, o, [10, 1, 9]), "la grille est levée"); let r = reach_from(&s, o, [13, 1, 5]); assert!(into(&r, o, ru::R2)); assert!(!into(&r, o, ru::R3), "la grille du poids tient");
    // le poids : le joueur sur la dalle ne suffit pas à passer ; la pierre poussée dessus, oui ; sorti sans réussir, elle revient
    put(&mut s, o, [ru::R2_PLATE[0], 1, ru::R2_PLATE[2]]); run(&mut s, 0.3); put(&mut s, o, [8, 1, 15]); run(&mut s, 0.3); assert!(bars(&s, o, [6, 1, 15]), "sans le poids, la grille retombe");
    push(&mut s, o, [9, 1, 14], ru::R2_BLOCK); assert_eq!(name(&s, at(o, [11, 1, 14])), "push_block"); put(&mut s, o, [0, 1, 4]); run(&mut s, 1.2); assert_eq!(name(&s, at(o, ru::R2_BLOCK)), "push_block", "revenu à sa place");
    solve_r2(&mut s, o); assert!(!bars(&s, o, [6, 1, 15]), "la grille du poids est levée"); assert!(into(&reach_from(&s, o, [9, 1, 16]), o, ru::R3));
    // les gardiens : on entre, tout se ferme, deux vagues ; vaincues, la sortie s'ouvre
    put(&mut s, o, [-1, 1, 16]); run(&mut s, 0.4); assert!(bars(&s, o, [4, 1, 15]) && bars(&s, o, [-1, 1, 21]), "la salle se ferme"); assert!(!into(&reach_from(&s, o, [-1, 1, 16]), o, ru::R4));
    assert!(clear_arena(&mut s, o), "les deux vagues tombent"); assert!(!bars(&s, o, [-1, 1, 21])); assert!(into(&reach_from(&s, o, [-1, 1, 16]), o, ru::R4));
    // le cœur : l'Écho du Néant s'éveille ; vaincu, il laisse un éclat ; le coffre garde le prisme
    let sp = alw_core::hostile::species(ru::BOSS).expect("l'Écho du Néant existe"); assert!(alw_core::hostile::bestiary().species[sp].boss);
    put(&mut s, o, [-1, 1, 25]); run(&mut s, 0.4); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("il s'éveille"); println!("Écho du Néant : {:.0} PV", s.horde.foes[i].hp);
    slay(&mut s); run(&mut s, 1.0); assert!(s.mech.guards.iter().any(|g| g.species == ru::BOSS && g.state == 2)); assert!(s.loose.iter().any(|l| l.item == "eclat_neant") || s.inv.iter().flatten().any(|st| st.item == "eclat_neant") || s.chests.values().flatten().flatten().any(|st| st.item == "eclat_neant"));
    let c = ru::chest(o); assert!(is_chest(s.world.get(c[0], c[1], c[2]).unwrap())); s.open_chest(c); assert!(s.chests[&c].iter().flatten().any(|st| st.item == "prisme_memoire"), "le prisme"); s.close_chest();
    // le raccourci : le levier du cœur ouvre le passage vers le seuil
    assert!(bars(&s, o, [-6, 1, 25])); put(&mut s, o, [-4, 1, 28]); lever(&mut s, o, ru::R4_LEVER); assert!(!bars(&s, o, [-6, 1, 25])); assert!(into(&reach_from(&s, o, [-4, 1, 28]), o, ru::A), "le raccourci mène au seuil");
    // le sous-sol est scellé (rien d'indispensable ne se casse) ; la surface ne l'est pas
    let id = |n: &str| by_name(n).unwrap(); assert!(s.sealed(at(o, [-6, 1, 15]), id("stone_bricks")) && s.sealed(at(o, [13, 1, 17]), id("push_block")), "le sous-sol est scellé");
    assert!(!s.sealed(at(o, [-2, DEPTH + 2, -12]), id("column_shaft")), "les vestiges de surface se démontent");
}
fn fresh_r4(s: &mut Session, o: [i32; 3]) -> bool { into(&reach_from(s, o, [-4, 1, 28]), o, ru::A) }
#[test]
fn le_raccourci_est_ferme_tant_qu_on_n_a_pas_tire_le_levier() { let (s, o) = flat(); assert!(!fresh_r4(&mut { s }, o)); }

// ------------------------------------------------------------------------------------------------- de bout en bout
fn world() -> Session { let mut s = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 70.0, 0.5]); s.set_creative(false); ground(&mut s); s }
fn ground(s: &mut Session) { ready(s); let p = s.player.p; let h = alw_core::gen::WorldGen::new(s.seed).column(p[0], p[2]).h.ceil(); s.player.p[1] = h + 1.0; s.player.fly = false; for _ in 0..30 { s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); } }
fn go_to(s: &mut Session, x: f64, z: f64) { s.player.p = [x, 150.0, z]; s.player.fly = true; ready(s); let h = alw_core::gen::WorldGen::new(s.seed).column(x, z).h.ceil(); s.player.p[1] = h + 2.0; for _ in 0..90 { s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); let _ = s.sync(); } s.player.fly = false; }
/// Lit les répliques jusqu'aux réponses (ou la fin).
fn read(s: &mut Session) -> Vec<String> { let mut out: Vec<String> = Vec::new(); for _ in 0..120 { let Some(v) = s.camp_view() else { break }; if !v.complete { s.camp_next(); continue; }
    let l = format!("{} : {}", v.who, v.text); if out.last() != Some(&l) { out.push(l); } if !v.choices.is_empty() { break; } s.camp_next(); } out }
fn answer(s: &mut Session, starts: &str) { let v = s.camp_view().expect("une conversation"); let k = v.choices.iter().position(|c| c.starts_with(starts)).unwrap_or_else(|| panic!("pas de réponse « {starts} » dans {:?}", v.choices)); println!("  > {}", v.choices[k]); s.camp_choose(k); }
fn talk(s: &mut Session) { talk_to(s, ELDRAN) }
fn talk_to(s: &mut Session, who: &str) { let e = s.npc(who).unwrap(); s.third = false;
    for (dx, dz) in [(2.2, 0.4), (-2.2, 0.4), (0.4, 2.2), (0.4, -2.2), (1.6, 1.6), (-1.6, -1.6)] {
        let Some(y) = s.ground_at(e[0] + dx, e[2] + dz, e[1]) else { continue }; if (y - e[1]).abs() > 1.0 { continue; }
        s.player.p = [e[0] + dx, y, e[2] + dz]; s.player.v = [0.0; 3]; s.player.fly = false;
        for _ in 0..3 { let eye = s.player.eye(); let d = [e[0] - eye[0], e[1] + 1.2 - eye[1], e[2] - eye[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); s.tick(DT, Input::default(), Actions::default()); }
        if s.aim_npc() != Some(who) { continue; }
        s.tick(DT, Input::default(), Actions { place: true, ..Actions::default() }); if s.camp_talking() { return; }  }
    panic!("on n'arrive pas à parler à Eldran ({:?}, pieds {:?})", e, s.player.p); }
fn presage(s: &mut Session) {
    s.skip_guide(); s.hour = 12.0; run(s, 2.0); assert!(!s.camp.started, "pas tout de suite");
    s.camp.wait_t = 100.0; run(s, 0.5); assert!(!s.camp.started, "pas en plein jour"); s.hour = 23.0; run(s, 0.1);
    assert!(s.camp.started && s.camp.play.is_some(), "la nuit venue, le présage"); let v = s.camp_view().unwrap(); assert_eq!(v.title, "Le premier présage"); assert!(v.streak.is_some(), "l'éclair");
    let (h, look) = (s.hour, s.look); run(s, 1.0); assert_eq!(s.hour, h, "le monde attend"); assert!(s.look[1] > look[1] + 0.2, "la caméra regarde le ciel");
    for _ in 0..40 { if s.camp.play.is_none() { break; } run(s, 0.5); } assert!(s.camp.play.is_none(), "la scène passe d'elle-même");
    assert!(s.camp.seen.contains("presage") && s.camp.done.contains("prologue.presage")); assert!(s.politics.news.iter().any(|n| n.1.contains("Eldran")), "les villages en parlent");
    for _ in 0..600 { run(s, 0.05); if s.npc(ELDRAN).is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(20)); } assert!(s.npc(ELDRAN).is_some(), "Eldran a sa place");
}

#[test]
fn la_campagne_de_bout_en_bout() {
    let mut s = world(); s.camp_intro(); assert_eq!(s.camp_view().unwrap().black, 1.0, "écran noir"); assert!(s.camp_view().unwrap().text.starts_with("Il fut un temps")); s.camp_skip(); assert!(s.camp.seen.contains("intro"));
    presage(&mut s); println!("créatures : {}", s.flag("creatures")); println!("{:?}", s.notes.iter().rev().take(4).collect::<Vec<_>>());
    let (title, now) = s.camp_line().unwrap(); println!("{title} — {now}"); assert!(now.starts_with("Rencontrer Eldran")); assert_eq!(s.camp_pin().unwrap().1, "Eldran");
    let e = s.npc(ELDRAN).unwrap(); println!("Eldran en {e:?}, {:?}", s.camp.npcs[ELDRAN].village); go_to(&mut s, e[0] + 3.0, e[2] + 3.0); run(&mut s, 0.6); assert!(s.camp.npcs[ELDRAN].fixed, "posé sur la place");
    // La première conversation : qui est-il, le peuple oublié, le marchandage, le refus.
    talk(&mut s); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l[0].starts_with("Eldran : Approche, voyageur"));
    assert_eq!(s.camp_view().unwrap().choices.len(), if s.flag("creatures") { 4 } else { 3 }, "la quatrième réponse suppose d'avoir vu les créatures");
    answer(&mut s, "Qui êtes-vous"); println!("{}", read(&mut s).join("\n")); answer(&mut s, "Quel peuple"); println!("{}", read(&mut s).join("\n"));
    assert!(s.camp.codex.iter().any(|c| c == "aetheriens"), "le codex s'écrit"); assert_eq!(s.quest_state("ch1"), St::Disponible); assert!(s.camp.done.contains("prologue.eldran") && s.quest_state("prologue") == St::Terminee);
    answer(&mut s, "Qu'est-ce que j'y gagne"); read(&mut s); answer(&mut s, "Non, sans moi"); read(&mut s); s.camp_next(); assert!(s.camp.play.is_none(), "fin de la conversation");
    assert!(s.flag("refus") && s.flag("marchande")); assert!(s.relation(ELDRAN) <= 0); assert_eq!(s.quest_state("ch1"), St::Disponible, "refusée, elle reste proposée");
    // On revient : il s'en souvient ; on accepte.
    talk(&mut s); let l = read(&mut s); assert!(l[0].contains("Te revoilà"), "{l:?}"); answer(&mut s, "Je vais explorer"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l[0].contains(" pas, "), "la ruine est située : {l:?}"); s.camp_next();
    assert_eq!(s.quest_state("ch1"), St::Acceptee); assert!(!s.flag("refus")); assert_eq!(s.camp_pin().unwrap().1, "Ruine aethérienne");
    let j = s.camp_journal(); for q in &j { println!("[{}] {} · {} — {:?}", q.state.label(), q.chapter, q.title, q.objectives); } assert_eq!(j[0].id, "ch1"); assert_eq!(j[0].objectives.len(), 1, "la suite reste cachée");
    // La ruine : elle se bâtit à l'approche.
    let o = s.site("ruine").unwrap(); let d = (o[0] as f64 - e[0]).hypot(o[2] as f64 - e[2]); println!("ruine en {o:?}, à {d:.0} m d'Eldran"); assert!((150.0..450.0).contains(&d));
    go_to(&mut s, o[0] as f64 + 3.0, o[2] as f64 + 8.0); run(&mut s, 1.0); put(&mut s, o, [0, DEPTH + 1, -9]); run(&mut s, 0.6); assert!(s.site_built("ruine"), "bâtie : drapeaux {:?}, lieux {:?}, chargée {}, joueur {:?}", s.camp.flags, s.camp.sites, s.ruin_loaded(o), s.player.p); assert!(s.camp.done.contains("ch1.ruine"), "trouvée"); assert_eq!(s.quest_state("ch1"), St::EnCours);
    put(&mut s, o, [0, 1, 4]); run(&mut s, 1.0); assert!(s.camp.done.contains("ch1.seuil") && s.camp.codex.iter().any(|c| c == "seuil"));
    solve_r1(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch1.astres")); solve_r2(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch1.poids"));
    // La sauvegarde, en pleine quête, puis la mort : rien ne se perd.
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap();
    assert_eq!(l.camp.quests, s.camp.quests); assert_eq!(l.camp.done, s.camp.done); assert_eq!(l.camp.codex, s.camp.codex); assert_eq!(l.camp.flags, s.camp.flags); assert_eq!(l.camp.sites, s.camp.sites); assert!(l.site_built("ruine")); assert_eq!(l.camp.npcs, s.camp.npcs); assert_eq!(l.relation(ELDRAN), s.relation(ELDRAN));
    assert!(l.mech.wires.iter().any(|w| w.name == "camp:r1" && w.on), "l'énigme résolue le reste");
    assert!(clear_arena(&mut s, o)); run(&mut s, 0.6); assert!(s.camp.done.contains("ch1.gardiens"));
    put(&mut s, o, [-1, 1, 25]); run(&mut s, 0.6); assert!(s.horde.foes.iter().any(|f| f.dead == 0.0 && alw_core::hostile::bestiary().species[f.sp].id == ru::BOSS));
    s.vit[0] = 0.0; s.harm(1000.0, "essai", false); run(&mut s, 0.5); assert!(s.dead.is_some(), "mort"); s.respawn(); run(&mut s, 0.5); assert_eq!(s.quest_state("ch1"), St::EnCours, "la quête survit à la mort");
    put(&mut s, o, [-1, 1, 25]); run(&mut s, 0.6); slay(&mut s); run(&mut s, 1.0); assert!(s.camp.done.contains("ch1.echo") && s.camp.codex.iter().any(|c| c == "neant"));
    // Le prisme : dans le coffre ; perdu avant d'avoir servi, Eldran le rend.
    let c = ru::chest(o); s.open_chest(c); assert!(s.chests[&c].iter().flatten().any(|st| st.item == "prisme_memoire")); s.close_chest(); s.inv_open = false; s.add_item("prisme_memoire", 1); run(&mut s, 0.6); assert!(s.camp.done.contains("ch1.prisme"));
    for st in s.inv.iter_mut() { if st.is_some_and(|x| x.item == "prisme_memoire") { *st = None; } } assert_eq!(s.count("prisme_memoire"), 0); go_to(&mut s, e[0] + 3.0, e[2] + 3.0); talk(&mut s); let l = read(&mut s); assert!(l[0].contains("perdu"), "{l:?}"); s.camp_next(); assert_eq!(s.count("prisme_memoire"), 1, "rendu");
    // La vision : le prisme en main, clic droit ; le monde attend ; Échap la passe, elle compte quand même.
    let k = s.inv.iter().position(|st| st.is_some_and(|st| st.item == "prisme_memoire")).unwrap(); if k >= 9 { s.inv.swap(k, 0); s.sel = 0; } else { s.sel = k; }
    s.player.pitch = -1.2; s.tick(DT, Input::default(), Actions { place: true, ..Actions::default() }); let v = s.camp_view().expect("la vision"); assert_eq!(v.title, "Un souvenir aethérien"); run(&mut s, 2.0); assert!(s.camp_view().unwrap().tint > 0.5, "le voile du souvenir");
    let md = alw_core::actors::Models::build(); let view = alw_core::view::look_dir(s.eye, s.look); let n = s.draws(&md, &view).iter().filter(|d| format!("{:?}", d.r) == format!("{:?}", md.part("spiBody"))).count(); assert!(n >= 5, "les Aethériens d'autrefois ({n})");
    s.camp_skip(); assert!(s.camp.play.is_none() && s.camp.seen.contains("vision") && s.camp.done.contains("ch1.vision") && s.camp.codex.iter().any(|c| c == "vaelkar"), "passée, elle compte");
    assert_eq!(s.camp_pin().unwrap().1, "Eldran");
    // Le retour : il veut savoir ; la récompense ; la suite s'ouvre.
    let (xp, coins) = (s.prog.xp, s.count("worn_coin")); talk(&mut s); read(&mut s); answer(&mut s, "Une cité de lumière"); let l = read(&mut s); println!("{}", l.join("\n")); s.camp_next();
    assert!(s.camp.play.is_none()); assert_eq!(s.quest_state("ch1"), St::Terminee); assert_eq!(s.quest_state("ch2"), St::Disponible); assert!(s.prog.xp >= xp + 400.0 && s.count("worn_coin") >= coins + 40);
    assert!(s.camp.codex.iter().any(|c| c == "sceaux")); let (t2, now) = s.camp_line().unwrap(); println!("{t2} — {now}"); assert!(t2.contains("La mémoire des sables") && now.starts_with("Parler à Eldran")); assert_eq!(s.camp_pin().unwrap().1, "Eldran", "Eldran propose la suite");
    talk(&mut s); let l = read(&mut s); assert!(l[0].contains("Te voilà"), "{l:?}"); answer(&mut s, "Pas maintenant"); read(&mut s); s.camp_next(); assert!(s.camp.play.is_none()); assert_eq!(s.quest_state("ch2"), St::Suspendue);
    // Et le monde continue.
    let h = s.elapsed; run(&mut s, 3.0); assert!(s.camp.play.is_none() && s.elapsed > h + 2.9, "le jeu libre");
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap(); assert_eq!(l.quest_state("ch1"), St::Terminee); assert_eq!(l.camp.seen, s.camp.seen);
}

#[test]
fn la_conversation_interrompue_reprend_et_la_mort_la_ferme() {
    let mut s = world(); presage(&mut s); let e = s.npc(ELDRAN).unwrap(); go_to(&mut s, e[0] + 3.0, e[2] + 3.0);
    talk(&mut s); read(&mut s); answer(&mut s, "Oui. Que signifie"); read(&mut s); assert!(!s.camp_view().unwrap().choices.is_empty(), "l'offre");
    s.camp_skip(); assert!(s.camp.play.is_none()); assert!(s.camp.resume.contains_key(ELDRAN)); assert!(s.notes.iter().any(|n| n.contains("interrompue")));
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap(); assert_eq!(l.camp.resume, s.camp.resume, "même après rechargement");
    talk(&mut s); let v = s.camp_view().unwrap(); assert_eq!(v.text, "Reprenons où nous en étions."); read(&mut s); answer(&mut s, "Je reviendrai plus tard"); read(&mut s); s.camp_next();
    assert_eq!(s.quest_state("ch1"), St::Suspendue); assert!(s.camp.play.is_none());
    // la mort ferme la conversation, sans rien perdre
    talk(&mut s); s.harm(1000.0, "essai", false); s.tick(DT, Input::default(), Actions::default()); assert!(s.camp.play.is_none()); assert_eq!(s.quest_state("ch1"), St::Suspendue);
    s.respawn(); run(&mut s, 0.3); go_to(&mut s, e[0] + 3.0, e[2] + 3.0); talk(&mut s); let l = read(&mut s); assert!(l.iter().any(|x| x.contains("Te revoilà")) || l.iter().any(|x| x.contains("Reprenons")), "{l:?}");
}

#[test]
fn rien_en_creatif_ni_dans_un_monde_plat_et_l_etat_vide_ne_s_ecrit_pas() {
    let mut c = world(); c.set_creative(true); c.skip_guide(); c.camp.wait_t = 1000.0; run(&mut c, 0.5); assert!(!c.camp.started); c.camp_intro(); assert!(c.camp.play.is_none());
    let s = world(); assert!(!s.save_text().contains("campagne")); let d = Camp::default(); assert!(d.quests.is_empty());
    // une vieille sauvegarde de l'ancienne histoire se lit (et s'oublie)
    let mut l = world(); let t = l.save_text() + "histoire 2 10:70:10 1 0 idole_engloutie\n"; l.load_text(&t).unwrap(); assert!(!l.camp.started);
}

// ------------------------------------------------------------------------------------------------- chapitre II
fn flat_temple() -> (Session, [i32; 3]) {
    let seed = alw_core::gen::FLAT | 0x322; let y = alw_core::gen::FLAT_Y;
    let mut s = Session::new(seed, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, y as f64 + 1.0, 0.5]); ready(&mut s); s.set_creative(false); s.hour = 12.0;
    run(&mut s, 0.2); s.wild.all.clear(); s.horde.foes.clear(); let o = [0, y, 0]; s.build_temple(o); s.camp.sites.insert("temple".into(), Site { o, built: true }); let _ = s.sync(); s.notes.clear(); (s, o)
}
fn tat(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { sb::at(o, q) }
fn tput(s: &mut Session, o: [i32; 3], q: [i32; 3]) { let c = tat(o, q); s.player.p = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; s.player.v = [0.0; 3]; s.player.fly = false; }
fn tname(s: &Session, o: [i32; 3], q: [i32; 3]) -> &'static str { name(s, tat(o, q)) }
fn treach(s: &Session, o: [i32; 3], q: [i32; 3]) -> BTreeSet<[i32; 3]> { reach(&s.world, tat(o, q), tat(o, [-32, -3, -32]), tat(o, [24, sb::DEPTH + 6, 14])) }
fn tinto(set: &BTreeSet<[i32; 3]>, o: [i32; 3], r: Room) -> bool { set.iter().any(|c| { let (u, v, w) = (c[0] - o[0], c[1] - (o[1] - sb::DEPTH), c[2] - o[2]); u >= r.0 && u <= r.1 && w >= r.2 && w <= r.3 && v >= 1 && v <= r.4 }) }
fn tbars(s: &Session, o: [i32; 3], q: [i32; 3]) -> bool { tname(s, o, q).starts_with("iron_bars") }
/// Creuse le sable (comme à la pelle : une case à la fois, rien d'autre).
fn dig(s: &mut Session, o: [i32; 3], cells: &[[i32; 3]]) { for q in cells { let c = tat(o, *q); let b = s.world.get(c[0], c[1], c[2]).unwrap(); if BLOCKS[b as usize].name == "sand" { assert!(!s.sealed(c, b), "le sable se creuse en {q:?}"); s.world.edit(c[0], c[1], c[2], 0); } } let _ = s.sync(); }
fn tpush(s: &mut Session, o: [i32; 3], from: [i32; 3], b: [i32; 3]) { tput(s, o, from); run(s, 0.05); tput(s, o, from); assert!(s.push_at(tat(o, b)), "pas de bloc en {b:?}"); run(s, 0.15); }
/// Les miroirs : le premier tourné une fois (2 → 3), le deuxième une fois (0 → 1).
fn solve_t1(s: &mut Session, o: [i32; 3]) { tput(s, o, [13, 1, 6]); for k in [0usize, 1] { assert!(s.turn_statue_at(tat(o, sb::MIRRORS[k].0)), "le miroir {k} tourne"); } run(s, 0.5); }
/// La salle ensevelie : creuser le couloir du bloc, puis le pousser sept fois vers l'est.
fn solve_t2(s: &mut Session, o: [i32; 3]) {
    let mut cells = Vec::new(); for u in 13..=14 { for w in -5..=-4 { for v in 1..=2 { cells.push([u, v, w]); } } } for w in -8..=-5 { for v in 1..=2 { cells.push([13, v, w]); } }
    for u in 8..=18 { for v in 1..=2 { cells.push([u, v, -8]); } } for v in 1..=2 { cells.push([10, v, -7]); cells.push([10, v, -9]); }
    cells.push([11, 2, -8]); dig(s, o, &cells);
    let mut b = sb::R2_BLOCK; while b[0] < sb::R2_PLATE[0] { tpush(s, o, [b[0] - 1, 1, b[2]], b); b[0] += 1; } run(s, 0.4);
}
#[test]
fn le_temple_des_sables_salle_par_salle() {
    let (mut s, o) = flat_temple();
    // l'escalier est comblé de sable : on ne passe pas sans creuser ; creusé, il mène au vestibule
    let stair: Vec<[i32; 3]> = (1..sb::DEPTH).flat_map(|k| { let (w, st) = (-(sb::DEPTH + 1) + k, sb::DEPTH - 1 - k); (-1..=1).flat_map(move |u| (st + 1..=(st + 3).min(sb::DEPTH)).map(move |v| [u, v, w])) }).collect();
    let sandy = stair.iter().filter(|q| tname(&s, o, **q) == "sand").count(); println!("escalier : {sandy} cases de sable sur {}", stair.len()); assert_eq!(sandy, stair.len(), "l'escalier est comblé de sable");
    for k in 0..sb::DEPTH - 1 { let (w, st) = (-(sb::DEPTH + 1) + k, sb::DEPTH - 1 - k); assert!(tname(&s, o, [0, st, w]).starts_with("sandstone_stairs"), "marche {k}"); }
    dig(&mut s, o, &stair); dig(&mut s, o, &(-1..=1).map(|u| [u, 1, -1]).collect::<Vec<_>>());
    for q in &stair { assert_eq!(tname(&s, o, *q), "air", "dégagé en {q:?}"); }
    let r = treach(&s, o, [0, 1, 0]); assert!(tinto(&r, o, sb::A) && tinto(&r, o, sb::R1), "le vestibule et les miroirs"); assert!(!tinto(&r, o, sb::R2), "la grille de lumière tient");
    // la lumière : au départ, le rayon finit dans un mur ; le leurre le perd ; les deux bons miroirs le mènent à l'œil
    run(&mut s, 0.5); let (path, hit) = s.beam_path(tat(o, sb::LAMP), (1, 0)); println!("rayon : {} cases, {:?}", path.len(), hit); assert!(hit.is_none(), "pas d'œil au départ");
    tput(&mut s, o, [13, 1, 6]); assert!(s.turn_statue_at(tat(o, sb::MIRRORS[0].0))); let (_, hit) = s.beam_path(tat(o, sb::LAMP), (1, 0)); assert!(hit.is_none(), "un seul miroir ne suffit pas");
    assert!(s.turn_statue_at(tat(o, sb::MIRRORS[1].0))); run(&mut s, 0.6); let (path, hit) = s.beam_path(tat(o, sb::LAMP), (1, 0)); assert_eq!(hit, Some(tat(o, sb::EYE)), "l'œil de cristal ({} cases)", path.len());
    assert!(s.mech.is_on_pub("sab:t1")); assert!(!tbars(&s, o, [13, 1, -1]), "la grille se lève"); assert!(s.world.get(tat(o, [17, 1, 2])[0], tat(o, [17, 1, 2])[1], tat(o, [17, 1, 2])[2]).is_some_and(|b| BLOCKS[b as usize].name.starts_with("light_beam")), "le rayon se voit");
    // la salle ensevelie : du sable partout ; on creuse jusqu'à la dalle, on pousse le bloc dessus
    assert_eq!(tname(&s, o, [14, 1, -6]), "sand"); assert_eq!(tname(&s, o, [sb::R2_PLATE[0], 1, sb::R2_PLATE[2]]), "sand", "la dalle est ensevelie");
    solve_t2(&mut s, o); assert!(s.mech.is_on_pub("sab:t2"), "le poids de la pierre"); assert!(!tbars(&s, o, [7, 1, -9])); assert!(tinto(&treach(&s, o, [12, 1, -8]), o, sb::R3), "la galerie");
    // la galerie : les herses sortent en cadence ; la pierre fêlée se brise, la chambre secrète a son coffre
    let mut seen = BTreeSet::new(); for _ in 0..30 { run(&mut s, 0.1); seen.insert(tname(&s, o, [-4, 1, -8]) == "spikes"); } println!("herses : {seen:?}"); assert_eq!(seen.len(), 2, "elles sortent et rentrent");
    let c = tat(o, sb::CRACK[0]); let b = s.world.get(c[0], c[1], c[2]).unwrap(); assert_eq!(BLOCKS[b as usize].name, "cracked_wall"); assert!(!s.sealed(c, b), "la pierre fêlée se brise"); assert!(s.sealed(tat(o, [-7, 1, -6]), by_name("sandstone").unwrap()), "le mur, non");
    for q in sb::CRACK { let c = tat(o, q); s.world.edit(c[0], c[1], c[2], 0); } let _ = s.sync(); assert!(tinto(&treach(&s, o, [-6, 1, -8]), o, sb::SECRET), "la chambre secrète");
    let ch = sb::chest(o); s.open_chest(ch); assert!(s.chests[&ch].iter().flatten().any(|st| st.item == "scarabee_ether"), "le trésor des prêtres"); s.close_chest(); s.inv_open = false;
    // le Colosse : on entre, les grilles retombent ; vaincu, elles se relèvent ; la porte du sceau est derrière
    let sp = alw_core::hostile::species(sb::BOSS).expect("le Colosse existe"); assert!(alw_core::hostile::bestiary().species[sp].boss);
    tput(&mut s, o, [-17, 1, -9]); run(&mut s, 0.4); assert!(tbars(&s, o, [-13, 1, -9]) && tbars(&s, o, [-21, 1, -17]), "les grilles retombent"); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("il se lève"); println!("Colosse : {:.0} PV", s.horde.foes[i].hp);
    slay(&mut s); run(&mut s, 1.0); assert!(s.mech.guards.iter().any(|g| g.species == sb::BOSS && g.state == 2)); assert!(!tbars(&s, o, [-21, 1, -17])); assert!(tinto(&treach(&s, o, [-21, 1, -10]), o, sb::R5), "le premier sceau");
    // le raccourci : le levier du Colosse ouvre le passage vers le vestibule
    assert!(tbars(&s, o, [-25, 1, -1])); tput(&mut s, o, [-23, 1, -3]); assert!(s.lever_at(tat(o, sb::R4_LEVER))); run(&mut s, 0.3); assert!(!tbars(&s, o, [-25, 1, -1])); assert!(tinto(&treach(&s, o, [-23, 1, -3]), o, sb::A), "le raccourci");
    // rien d'indispensable ne se casse : miroirs, lampe, œil, dalle, levier, coffre, bloc ; les murs scellés ; la surface libre
    for q in sb::essentials(o) { let b = s.world.get(q[0], q[1], q[2]).unwrap(); assert!(s.sealed(q, b), "{} en {q:?} est protégé", BLOCKS[b as usize].name); }
    let pb = tat(o, [sb::R2_PLATE[0], 1, sb::R2_PLATE[2]]); assert!(s.sealed(pb, by_name("push_block").unwrap()), "le bloc à pousser est protégé");
    assert!(!s.sealed(tat(o, [-7, sb::DEPTH + 3, -15]), by_name("sandstone").unwrap()), "l'obélisque de surface se démonte");
    let p = sb::carve_plan([0, 80, 0]); assert!(p.values().all(|b| *b != 0), "un nom de bloc inconnu dans le temple"); println!("temple : {} cases", p.len());
}

#[test]
fn le_chapitre_deux_de_bout_en_bout() {
    let mut s = world(); presage(&mut s); s.add_item("prisme_memoire", 1);
    // la fin du chapitre I (sans le rejouer) : la suite est proposée, et Nayra se cherche une place dans le désert
    s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour").unwrap(); assert_eq!(s.quest_state("ch1"), St::Terminee); assert_eq!(s.quest_state("ch2"), St::Disponible);
    for _ in 0..400 { run(&mut s, 0.05); if s.npc("nayra").is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(25)); }
    let n = s.npc("nayra").expect("Nayra a sa place"); let e = s.npc(ELDRAN).unwrap(); println!("Nayra en {n:?}, {:?}, à {:.0} m d'Eldran", s.camp.npcs["nayra"].village, (n[0] - e[0]).hypot(n[2] - e[2]));
    go_to(&mut s, e[0] + 3.0, e[2] + 3.0); talk(&mut s); let l = read(&mut s); println!("{}", l.join("\n")); answer(&mut s, "Pourquoi elle"); read(&mut s); answer(&mut s, "Bien, j'y vais"); read(&mut s); s.camp_next();
    assert_eq!(s.quest_state("ch2"), St::Acceptee); assert_eq!(s.camp_pin().unwrap().1, "Nayra");
    // Nayra : elle lit le prisme ; la vision des cinq sceaux ; le temple se montre
    go_to(&mut s, n[0] + 3.0, n[2] + 3.0); run(&mut s, 0.6); assert!(s.camp.npcs["nayra"].fixed);
    talk_to(&mut s, "nayra"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l[0].contains("Le sable efface les traces des hommes"), "{l:?}"); assert!(s.camp.done.contains("ch2.nayra"));
    answer(&mut s, "Voici le prisme"); read(&mut s); s.camp_next(); for _ in 0..5 { run(&mut s, 0.1); } let v = s.camp_view().expect("la vision de Nayra"); assert_eq!(v.title, "La mémoire des sables");
    s.camp_skip(); assert!(s.camp.done.contains("ch2.lecture") && s.camp.codex.iter().any(|c| c == "fonction") && s.flag("site:temple")); assert_eq!(s.camp_pin().unwrap().1, "Cité ensevelie");
    let o = s.site("temple").unwrap(); let d = (o[0] as f64 - n[0]).hypot(o[2] as f64 - n[2]); println!("temple en {o:?}, à {d:.0} m de Nayra : {}", s.camp_line().unwrap().1); assert!((150.0..450.0).contains(&d));
    // le temple : il se bâtit à l'approche ; on le traverse salle par salle
    go_to(&mut s, o[0] as f64 - 4.0, o[2] as f64 - 9.0); run(&mut s, 1.0); assert!(s.site_built("temple"), "bâti"); tput(&mut s, o, [0, sb::DEPTH + 1, -16]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch2.cite"));
    tput(&mut s, o, [0, 1, 4]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch2.seuil") && s.camp.codex.iter().any(|c| c == "temple"));
    solve_t1(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch2.miroirs")); solve_t2(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch2.sable"));
    // en pleine quête : la sauvegarde garde les deux personnages, les deux lieux
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap();
    assert_eq!(l.camp.npcs, s.camp.npcs); assert_eq!(l.camp.sites, s.camp.sites); assert_eq!(l.camp.done, s.camp.done); assert!(l.mech.wires.iter().any(|w| w.name == "sab:t1" && w.on));
    tput(&mut s, o, [-17, 1, -9]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch2.pieges")); assert_eq!(s.camp_music_pub(), Some(alw_core::audio::Mood::Ombre), "la musique du combat");
    slay(&mut s); run(&mut s, 1.0); assert!(s.camp.done.contains("ch2.colosse") && s.camp.codex.iter().any(|c| c == "colosse"));
    tput(&mut s, o, [-21, 1, -21]); run(&mut s, 0.6); let v = s.camp_view().expect("la cinématique du sceau"); assert_eq!(v.title, "Le premier sceau"); s.camp_skip();
    assert!(s.camp.done.contains("ch2.sceau") && s.camp.codex.iter().any(|c| c == "sceau1")); assert_eq!(s.camp_pin().unwrap().1, "Nayra");
    // le retour : la menace est réelle ; le voile ; le chapitre III s'annonce : Nayra le propose
    let xp = s.prog.xp; go_to(&mut s, n[0] + 3.0, n[2] + 3.0); talk_to(&mut s, "nayra"); read(&mut s); answer(&mut s, "Je l'ai entendu"); let l = read(&mut s); println!("{}", l.join("\n")); s.camp_next();
    assert_eq!(s.quest_state("ch2"), St::Terminee); assert!(s.count("voile_nayra") == 1 && s.prog.xp >= xp + 700.0); assert_eq!(s.quest_state("ch3"), St::Disponible); assert!(s.flag("voix_vaelkar"));
    let (t3, now) = s.camp_line().unwrap(); println!("{t3} — {now}"); assert!(t3.contains("Le serment des montagnes") && now.starts_with("Parler à Nayra")); assert_eq!(s.camp_pin().unwrap().1, "Nayra");
    talk_to(&mut s, "nayra"); let l = read(&mut s); assert!(l[0].contains("Le chant des dunes"), "{l:?}"); answer(&mut s, "Pas maintenant"); s.camp_next(); assert_eq!(s.quest_state("ch3"), St::Suspendue);
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap(); assert_eq!(l.quest_state("ch2"), St::Terminee); assert_eq!(l.camp.npcs.len(), 2);
}

// ------------------------------------------------------------------------------------------------ chapitre III
use alw_core::givre as gv;
fn flat_frost() -> (Session, [i32; 3]) {
    let seed = alw_core::gen::FLAT | 0x323; let y = alw_core::gen::FLAT_Y;
    let mut s = Session::new(seed, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, y as f64 + 1.0, 0.5]); ready(&mut s); s.set_creative(false); s.hour = 12.0;
    run(&mut s, 0.2); s.wild.all.clear(); s.horde.foes.clear(); let o = [0, y, 0]; s.build_frost(o); s.camp.sites.insert("givre".into(), Site { o, built: true }); let _ = s.sync(); s.notes.clear(); (s, o)
}
fn gat(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { gv::at(o, q) }
fn gput(s: &mut Session, o: [i32; 3], q: [i32; 3]) { let c = gat(o, q); s.player.p = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; s.player.v = [0.0; 3]; s.player.fly = false; }
fn gname(s: &Session, o: [i32; 3], q: [i32; 3]) -> &'static str { name(s, gat(o, q)) }
fn greach(s: &Session, o: [i32; 3], q: [i32; 3]) -> BTreeSet<[i32; 3]> { reach(&s.world, gat(o, q), gat(o, [-36, -8, -30]), gat(o, [21, gv::DEPTH + 6, 13])) }
fn ginto(set: &BTreeSet<[i32; 3]>, o: [i32; 3], r: gv::Room) -> bool { set.iter().any(|c| { let (u, v, w) = (c[0] - o[0], c[1] - (o[1] - gv::DEPTH), c[2] - o[2]); u >= r.0 && u <= r.1 && w >= r.2 && w <= r.3 && v >= r.4 && v <= r.5 }) }
fn gbars(s: &Session, o: [i32; 3], q: [i32; 3]) -> bool { gname(s, o, q).starts_with("iron_bars") }
fn gpush(s: &mut Session, o: [i32; 3], from: [i32; 3], b: [i32; 3]) { gput(s, o, from); run(s, 0.05); gput(s, o, from); assert!(s.push_at(gat(o, b)), "pas de bloc en {b:?}"); run(s, 0.15); }
fn hold(s: &mut Session, item: &str) { let k = s.inv.iter().position(|st| st.is_some_and(|st| st.item == item)).unwrap_or_else(|| panic!("pas de {item}")); if k >= 9 { s.inv.swap(k, 0); s.sel = 0; } else { s.sel = k; } }
fn look(s: &mut Session, c: [i32; 3]) { s.third = false; let low = s.world.get(c[0], c[1], c[2]).is_some_and(|b| BLOCKS[b as usize].name.starts_with("campfire")); for _ in 0..2 { let e = s.player.eye(); let d = [c[0] as f64 + 0.5 - e[0], c[1] as f64 + if low { 0.15 } else { 0.5 } - e[1], c[2] as f64 + 0.5 - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); s.tick(DT, Input::default(), Actions::default()); } }
/// Le clic droit du joueur sur ce qu'il regarde (comme à la souris).
fn use_on(s: &mut Session, c: [i32; 3]) { look(s, c); s.tick(DT, Input::default(), Actions { place: true, ..Actions::default() }); run(s, 0.6); }
/// Un brasero : du bois, puis la torche (debout à côté) ; il faut qu'il brûle.
fn light(s: &mut Session, o: [i32; 3], stand: [i32; 3], f: [i32; 3]) {
    s.add_item("spruce_log", 2); s.add_item("torch", 1); gput(s, o, stand); run(s, 0.1); gput(s, o, stand);
    hold(s, "spruce_log"); use_on(s, gat(o, f)); hold(s, "torch");
    for _ in 0..12 { if gname(s, o, f) == "campfire" { break; } use_on(s, gat(o, f)); } if gname(s, o, f) != "campfire" { println!("visé : {:?} ; notes : {:?}", s.target.map(|t| BLOCKS[t.id as usize].name), s.notes); } assert_eq!(gname(s, o, f), "campfire", "le brasero en {f:?} brûle");
}
/// La salle de glace : vers l'ouest, vers le nord, vers l'ouest.
fn solve_g1(s: &mut Session, o: [i32; 3]) { gpush(s, o, [17, 0, 8], [16, 0, 8]); gpush(s, o, [13, 0, 9], [13, 0, 8]); gpush(s, o, [14, 0, 2], [13, 0, 2]); run(s, 0.4); }
/// La forge gelée : les deux braseros, la glace fond, les deux leviers (à la main, par ce qu'on regarde).
fn solve_g2(s: &mut Session, o: [i32; 3]) {
    for k in 0..2 { let f = gv::R2_FIRES[k]; light(s, o, [f[0] + if k == 0 { 1 } else { -1 }, 1, f[2]], f); run(s, gv::THAW_T + 1.0); assert!(s.mech.is_on_pub(&format!("giv:degel{}", k + 1)), "le levier {k} dégèle");
        let l = gv::R2_LEVERS[k]; gput(s, o, [l[0], 1, -10]); run(s, 0.1); use_on(s, gat(o, l)); assert!(gname(s, o, l).starts_with("lever_on"), "le levier {k} s'abaisse"); }
    run(s, 0.4);
}
/// Le puits : vers l'ouest (il tombe au milieu, contre le pilier), vers le sud, vers l'ouest (il tombe en bas, sur la dalle).
fn solve_g3(s: &mut Session, o: [i32; 3]) { gpush(s, o, [-3, 1, -9], gv::R3_BLOCK); assert_eq!(gname(s, o, [-8, -2, -9]), "push_block", "il s'arrête au milieu"); gpush(s, o, [-8, -2, -10], [-8, -2, -9]); assert_eq!(gname(s, o, [-8, -2, -5]), "push_block"); gpush(s, o, [-7, -2, -5], [-8, -2, -5]); run(s, 0.4); }

#[test]
fn le_sanctuaire_gele_salle_par_salle() {
    let (mut s, o) = flat_frost();
    // l'escalier descend de l'esplanade au vestibule et à la salle de glace ; la grille du sud tient
    for k in 0..gv::DEPTH - 1 { let (w, st) = (-(gv::DEPTH + 1) + k, gv::DEPTH - 1 - k); assert!(gname(&s, o, [0, st, w]).starts_with("stone_bricks_stairs"), "marche {k}"); }
    let r = greach(&s, o, [0, gv::DEPTH + 1, -17]); assert!(ginto(&r, o, gv::A) && ginto(&r, o, gv::R1), "le vestibule et la salle de glace"); assert!(!ginto(&r, o, gv::R2), "la grille de glace tient");
    // le froid : sous la montagne, l'air perd 24 degrés ; près d'un brasero allumé, il les rend
    gput(&mut s, o, [0, gv::DEPTH + 1, -18]); run(&mut s, 0.6); let up = s.air_here(); gput(&mut s, o, [0, 1, 5]); run(&mut s, 0.6); let down = s.air_here(); println!("air : {up:.1} °C dehors, {down:.1} °C dedans");
    assert!(up - down > 20.0, "le froid du sanctuaire"); assert!(s.chill_here() > 20.0);
    light(&mut s, o, [-3, 1, 4], gv::BRAZIERS[0]); gput(&mut s, o, [-3, 1, 4]); run(&mut s, 0.6); println!("près du feu : {:.1} °C (froid {:.1})", s.air_here(), s.chill_here()); assert!(s.chill_here() < 6.0, "le feu tient le froid à distance");
    // le corps se refroidit loin du feu (sans fourrure) : transi au bout d'une minute
    let mut c = flat_frost().0; gput(&mut c, o, [0, 1, 6]); for _ in 0..90 { c.tick(DT * 60.0, Input::default(), Actions::default()); gput(&mut c, o, [0, 1, 6]); c.vit[1] = 100.0; c.vit[2] = 100.0; } println!("corps : {:.1} °C", c.body); assert!(c.body < 34.0, "le froid gagne le corps");
    // le coffre des gardiens : du bois, des torches
    let sp = gv::supply(o); s.open_chest(sp); assert!(s.chests[&sp].iter().flatten().any(|st| st.item == "spruce_log") && s.chests[&sp].iter().flatten().any(|st| st.item == "torch")); s.close_chest(); s.inv_open = false;
    // 1 — la salle de glace : une poussée qui n'y mène pas (le bloc file jusqu'au mur) ; on sort, le bloc revient ; puis les trois bonnes
    gpush(&mut s, o, [16, 0, 9], gv::R1_BLOCK); assert_eq!(gname(&s, o, [16, 0, 0]), "push_block", "il glisse jusqu'au mur"); assert!(!s.mech.is_on_pub("giv:t1"));
    gput(&mut s, o, [0, 1, 5]); run(&mut s, 1.5); assert_eq!(gname(&s, o, gv::R1_BLOCK), "push_block", "la glace reprend sa forme");
    solve_g1(&mut s, o); assert_eq!(gname(&s, o, [11, 0, 2]), "push_block", "sur la dalle de cristal"); assert!(s.mech.is_on_pub("giv:t1")); assert!(!gbars(&s, o, [13, 1, -1]), "la grille se lève");
    assert!(ginto(&greach(&s, o, [12, 0, 4]), o, gv::R2), "la forge");
    // 2 — la forge gelée : le levier est pris dans la glace (on vise la glace) ; la pioche n'y mord pas ; un seul levier ne suffit pas
    gput(&mut s, o, [9, 1, -10]); run(&mut s, 0.1); look(&mut s, gat(o, gv::R2_LEVERS[0])); let t = s.target.expect("on vise quelque chose"); assert_eq!(BLOCKS[t.id as usize].name, "ice", "la glace devant le levier");
    let ic = gat(o, gv::r2_ice(0)[0]); assert!(s.sealed(ic, by_name("ice").unwrap()), "la glace ne se creuse pas"); assert!(!s.mech.is_on_pub("giv:t2"));
    solve_g2(&mut s, o); assert!(s.mech.is_on_pub("giv:t2"), "les deux leviers"); assert!(!gbars(&s, o, [7, 1, -9])); assert!(ginto(&greach(&s, o, [12, 1, -8]), o, gv::R3), "le puits");
    // 3 — le puits : une mauvaise poussée (le bloc file au sud) ; on sort, il revient ; puis les trois bonnes ; on remonte par les échelles
    gpush(&mut s, o, [-4, 1, -10], gv::R3_BLOCK); assert_eq!(gname(&s, o, [-4, 1, -2]), "push_block"); gput(&mut s, o, [12, 1, -8]); run(&mut s, 1.5); assert_eq!(gname(&s, o, gv::R3_BLOCK), "push_block", "le bloc revient");
    solve_g3(&mut s, o); assert_eq!(gname(&s, o, [-13, -5, -5]), "push_block", "sur la dalle du fond"); assert!(s.mech.is_on_pub("giv:t3")); assert!(!gbars(&s, o, [-15, -5, -5]), "la grille du Gardien se lève");
    let low = greach(&s, o, [-12, -5, -8]); assert!(low.contains(&gat(o, [-4, 1, -5])), "les échelles remontent au haut du puits"); assert!(ginto(&low, o, gv::R4), "la salle du Gardien");
    // 4 — le Gardien : les grilles retombent ; vaincu, elles se relèvent ; le sceau est derrière
    let sp = alw_core::hostile::species(gv::BOSS).expect("le Gardien existe"); assert!(alw_core::hostile::bestiary().species[sp].boss);
    gput(&mut s, o, [-22, -5, -6]); run(&mut s, 0.4); assert!(gbars(&s, o, [-19, -5, -5]) && gbars(&s, o, [-26, -5, -14]), "les grilles retombent"); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("il se lève"); println!("Gardien : {:.0} PV", s.horde.foes[i].hp);
    slay(&mut s); run(&mut s, 1.0); assert!(s.mech.guards.iter().any(|g| g.species == gv::BOSS && g.state == 2)); assert!(!gbars(&s, o, [-26, -5, -14])); assert!(ginto(&greach(&s, o, [-26, -5, -8]), o, gv::R5), "le deuxième sceau");
    let ch = gv::chest(o); s.open_chest(ch); assert!(s.chests[&ch].iter().flatten().any(|st| st.item == "rune_serment"), "la rune du serment"); s.close_chest(); s.inv_open = false;
    // rien d'indispensable ne se casse ; les murs scellés ; la surface libre ; les blocs existent
    for q in gv::essentials(o) { let b = s.world.get(q[0], q[1], q[2]).unwrap(); assert!(s.sealed(q, b), "{} en {q:?} est protégé", BLOCKS[b as usize].name); }
    assert!(s.sealed(gat(o, [-15, 1, -8]), by_name("stone_bricks").unwrap()), "les murs"); assert!(!s.sealed(gat(o, [3, gv::DEPTH + 2, -4]), by_name("granite").unwrap()), "les pierres levées se démontent");
    // la sauvegarde garde le dégel et le froid
    let t = s.save_text(); let mut l = Session::new(alw_core::gen::FLAT | 0x323, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap();
    assert!(l.mech.thaws.len() == 2 && l.mech.thaws.iter().all(|t| t.done) && l.mech.chills.len() == 1, "dégel et froid rechargés");
    let p = gv::carve_plan([0, 80, 0]); assert!(p.values().all(|b| *b != 0)); println!("sanctuaire : {} cases", p.len());
}

#[test]
fn le_chapitre_trois_de_bout_en_bout() {
    let mut s = world(); presage(&mut s); s.add_item("prisme_memoire", 1);
    // la fin des chapitres I et II (sans les rejouer) : Nayra propose la suite, Thoren se cherche une place dans les montagnes
    s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour").unwrap();
    for _ in 0..400 { run(&mut s, 0.05); if s.npc("nayra").is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(25)); }
    s.camp_do("quete ch2 acceptee ; codex sceau1 ; objectif ch2.retour").unwrap(); for _ in 0..8 { if s.camp.play.is_some() { s.camp_skip(); } run(&mut s, 0.1); } assert_eq!(s.quest_state("ch2"), St::Terminee); assert_eq!(s.quest_state("ch3"), St::Disponible); assert!(s.count("voile_nayra") == 1);
    let n = s.npc("nayra").unwrap(); go_to(&mut s, n[0] + 3.0, n[2] + 3.0); run(&mut s, 0.6);
    talk_to(&mut s, "nayra"); let l = read(&mut s); println!("{}", l.join("\n")); answer(&mut s, "J'irai le trouver"); read(&mut s); s.camp_next(); assert_eq!(s.quest_state("ch3"), St::Acceptee);
    for _ in 0..600 { run(&mut s, 0.05); if s.npc("thoren").is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(25)); }
    let t = s.npc("thoren").expect("Thoren a sa place"); let v = s.camp.npcs["thoren"].village.clone(); println!("Thoren en {t:?}, {v:?}, à {:.0} m de Nayra", (t[0] - n[0]).hypot(t[2] - n[2])); assert_eq!(s.camp_pin().unwrap().1, "Thoren");
    let k = alw_core::gen::WorldGen::new(s.seed).villages_near(t[0], t[2], 60.0).first().map(|x| x.kind); println!("village : {k:?}");
    // Thoren se méfie : il te voit comme une menace
    go_to(&mut s, t[0] + 3.0, t[2] + 3.0); run(&mut s, 0.6); assert!(s.camp.npcs["thoren"].fixed); let t = s.npc("thoren").unwrap();
    talk_to(&mut s, "thoren"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l.iter().any(|x| x.contains("Ils n'ont jamais juré de protéger ceux qui viendraient réveiller ce qu'elle renferme")), "{l:?}");
    assert!(s.relation("thoren") < 0, "une menace"); assert!(s.camp.done.contains("ch3.thoren"));
    answer(&mut s, "Je viens de la part de Nayra"); read(&mut s);
    // la querelle : la sagesse paie
    answer(&mut s, "Quels ennuis"); read(&mut s); answer(&mut s, "Parlez-moi de cette querelle"); let l = read(&mut s); println!("{}", l.join("\n")); answer(&mut s, "Que Brannoc paie"); read(&mut s); s.camp_next(); assert_eq!(s.relation("thoren"), 1);
    // l'or : on n'achète pas un serment
    s.add_item("worn_coin", 60); talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Parlons franchement"); read(&mut s); answer(&mut s, "Je peux payer"); read(&mut s); s.camp_next(); assert_eq!(s.relation("thoren"), 0, "l'or fâche");
    // le bois : seize bûches, pas une de moins
    talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Voici ce que j'ai fait"); read(&mut s); answer(&mut s, "J'apporte du bois"); read(&mut s);
    assert!(!s.camp_view().unwrap().choices.iter().any(|c| c.starts_with("Seize bûches d'épicéa")), "pas assez de bois"); answer(&mut s, "Je reviendrai"); s.camp_next();
    s.add_item("spruce_log", 16); talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Voici ce que j'ai fait"); read(&mut s); answer(&mut s, "J'apporte du bois"); read(&mut s); answer(&mut s, "Seize bûches d'épicéa"); read(&mut s); s.camp_next();
    assert_eq!(s.relation("thoren"), 1); assert_eq!(s.count("spruce_log"), 0, "le bois est donné");
    // défendre le village : des pillards marchent sur la place ; tous tombés, le village est sauf
    talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Quels ennuis"); read(&mut s); answer(&mut s, "Je défendrai le village"); read(&mut s); s.camp_next();
    let br = alw_core::hostile::species("brigand").unwrap(); let raiders = s.horde.foes.iter().filter(|f| f.sp == br && f.assault && f.dead == 0.0).count(); println!("pillards : {raiders} (reste {})", s.camp.raid); assert!(raiders >= 3 && s.camp.raid as usize == raiders, "les pillards de l'assaut");
    let save = s.save_text(); assert!(save.contains("campagne_assaut"));
    // les pillards ne sont pas sauvegardés : une partie rechargée (ici, simulée en les faisant disparaître) les voit revenir
    let left = s.camp.raid; for f in s.horde.foes.iter_mut() { if f.assault { f.dead = 1.0; } } run(&mut s, 0.3);
    assert_eq!(s.horde.foes.iter().filter(|f| f.assault && f.dead == 0.0).count(), left as usize, "les pillards reviennent"); assert_eq!(s.camp.raid, left);
    for _ in 0..10 { slay(&mut s); run(&mut s, 0.3); if s.flag("assaut_repousse") { break; } } assert!(s.flag("assaut_repousse") && s.camp.raid == 0, "le village est défendu");
    talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Voici ce que j'ai fait"); read(&mut s); answer(&mut s, "Les pillards ne reviendront pas"); read(&mut s); s.camp_next(); assert_eq!(s.relation("thoren"), 3);
    // aider les habitants : l'estime du village (les tâches des villageois) ouvre une preuve de plus ; les pillards abattus en
    // ont déjà donné un peu, plus ou moins selon combien sont tombés près du village : on part d'une estime connue
    if let Some((_, id)) = &v { s.town.rep.insert(*id, 6); }
    talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Voici ce que j'ai fait"); read(&mut s); let had = s.camp_view().unwrap().choices.iter().any(|c| c.starts_with("Vos gens me connaissent")); if let Some((_, id)) = &v { println!("estime du village : {}", s.rep(*id)); } answer(&mut s, "Rien encore"); read(&mut s); s.camp_next();
    assert!(!had, "pas encore d'estime"); if v.is_some() { s.camp_do("reputation 6 thoren").unwrap(); talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Voici ce que j'ai fait"); read(&mut s); assert!(s.camp_view().unwrap().choices.iter().any(|c| c.starts_with("Vos gens me connaissent")), "l'estime du village"); answer(&mut s, "Rien encore"); read(&mut s); s.camp_next(); }
    // négocier : le voile de Nayra ; la confiance est gagnée, le serment est dit
    talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Parlons franchement"); read(&mut s); answer(&mut s, "Nayra m'a confié"); read(&mut s); s.camp_next(); assert_eq!(s.relation("thoren"), 4); run(&mut s, 0.6); assert!(s.camp.done.contains("ch3.confiance"), "la confiance");
    talk_to(&mut s, "thoren"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l.iter().any(|x| x.contains("Sous la montagne, il y a une porte"))); answer(&mut s, "J'y vais"); s.camp_next();
    assert!(s.camp.done.contains("ch3.serment") && s.flag("site:givre") && s.count("torch") >= 4); assert_eq!(s.camp_pin().unwrap().1, "Sanctuaire gelé");
    let o = s.site("givre").unwrap(); let d = (o[0] as f64 - t[0]).hypot(o[2] as f64 - t[2]); println!("sanctuaire en {o:?}, à {d:.0} m de Thoren : {}", s.camp_line().unwrap().1); assert!((150.0..450.0).contains(&d));
    // le sanctuaire : il se bâtit à l'approche ; le col (une cinématique) ; on le traverse salle par salle
    go_to(&mut s, o[0] as f64 - 4.0, o[2] as f64 - 18.0); run(&mut s, 1.0); assert!(s.site_built("givre"), "bâti"); gput(&mut s, o, [0, gv::DEPTH + 1, -18]); run(&mut s, 0.6);
    let v = s.camp_view().expect("la cinématique du col"); assert_eq!(v.title, "Le col"); s.camp_skip(); assert!(s.camp.done.contains("ch3.sanctuaire"));
    gput(&mut s, o, [0, 1, 5]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch3.vestibule") && s.camp.codex.iter().any(|c| c == "sanctuaire"));
    solve_g1(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch3.glace")); solve_g2(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch3.degel"));
    let t2 = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t2).unwrap(); assert_eq!(l.camp.npcs, s.camp.npcs); assert_eq!(l.camp.sites, s.camp.sites); assert_eq!(l.relation("thoren"), 4);
    solve_g3(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch3.puits"));
    gput(&mut s, o, [-22, -5, -6]); run(&mut s, 0.6); assert_eq!(s.camp_music_pub(), Some(alw_core::audio::Mood::Ombre)); slay(&mut s); run(&mut s, 1.0); assert!(s.camp.done.contains("ch3.gardien") && s.camp.codex.iter().any(|c| c == "gardien"));
    gput(&mut s, o, [-26, -5, -19]); run(&mut s, 0.6); let v = s.camp_view().expect("la cinématique du sceau"); assert_eq!(v.title, "Le deuxième sceau"); s.camp_skip();
    assert!(s.camp.done.contains("ch3.sceau") && s.camp.codex.iter().any(|c| c == "sceau2")); assert_eq!(s.camp_pin().unwrap().1, "Thoren");
    // le retour : ils savaient ; la cape ; le chapitre IV s'annonce (pas encore écrit : il le dit)
    let xp = s.prog.xp; go_to(&mut s, t[0] + 3.0, t[2] + 3.0); talk_to(&mut s, "thoren"); read(&mut s); answer(&mut s, "Vos ancêtres savaient"); let l = read(&mut s); println!("{}", l.join("\n")); s.camp_next();
    assert_eq!(s.quest_state("ch3"), St::Terminee); assert!(s.count("cape_thoren") == 1 && s.prog.xp >= xp + 900.0 && s.flag("neant_connu") && s.camp.codex.iter().any(|c| c == "connaissance"));
    let (t4, now) = s.camp_line().unwrap(); println!("{t4} — {now}"); assert!(t4.contains("La cité engloutie") && now.starts_with("Parler à Thoren")); assert_eq!(s.camp_pin().unwrap().1, "Thoren");
    talk_to(&mut s, "thoren"); let l = read(&mut s); assert!(l[0].contains("Te revoilà, frère d'armes"), "{l:?}"); answer(&mut s, "Pas maintenant"); s.camp_next(); assert_eq!(s.quest_state("ch4"), St::Suspendue);
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap(); assert_eq!(l.quest_state("ch3"), St::Terminee); assert_eq!(l.camp.npcs.len(), 3);
}

// ------------------------------------------------------------------------------------------------- chapitre IV
use alw_core::engloutie as en;
fn flat_sunken() -> (Session, [i32; 3]) {
    let seed = alw_core::gen::FLAT | 0x324; let y = alw_core::gen::FLAT_Y;
    let mut s = Session::new(seed, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, y as f64 + 1.0, 0.5]); ready(&mut s); s.set_creative(false); s.hour = 12.0;
    run(&mut s, 0.2); s.wild.all.clear(); s.horde.foes.clear(); let o = [0, y, 0]; s.build_sunken(o); s.camp.sites.insert("cite".into(), Site { o, built: true }); let _ = s.sync(); s.notes.clear(); (s, o)
}
fn eat(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { en::at(o, q) }
fn eput(s: &mut Session, o: [i32; 3], q: [i32; 3]) { let c = eat(o, q); s.player.p = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; s.player.v = [0.0; 3]; s.player.fly = false; }
fn ename(s: &Session, o: [i32; 3], q: [i32; 3]) -> &'static str { name(s, eat(o, q)) }
fn ereach(s: &Session, o: [i32; 3], q: [i32; 3]) -> BTreeSet<[i32; 3]> { reach(&s.world, eat(o, q), eat(o, [-29, -1, -37]), eat(o, [23, en::tower_top(o) + 3, 16])) }
fn einto(set: &BTreeSet<[i32; 3]>, o: [i32; 3], r: en::Room) -> bool { set.iter().any(|c| { let (u, v, w) = (c[0] - o[0], c[1] - (o[1] - en::DEPTH), c[2] - o[2]); u >= r.0 && u <= r.1 && w >= r.2 && w <= r.3 && v >= r.4 && v <= r.5 }) }
fn ebars(s: &Session, o: [i32; 3], q: [i32; 3]) -> bool { ename(s, o, q).starts_with("iron_bars") }
fn epush(s: &mut Session, o: [i32; 3], from: [i32; 3], b: [i32; 3]) { eput(s, o, from); run(s, 0.05); eput(s, o, from); assert!(s.push_at(eat(o, b)), "pas de bloc en {b:?}"); run(s, 0.15); }
/// La salle des vannes : la vanne vide la salle ; le bloc, cinq fois vers l'est ; la vanne la remplit de nouveau.
fn solve_e1(s: &mut Session, o: [i32; 3]) {
    eput(s, o, [9, 4, 11]); ready(s); eput(s, o, [9, 4, 11]); assert!(s.lever_at(eat(o, en::R1_VALVE)), "la vanne : {}", ename(s, o, en::R1_VALVE)); run(s, 3.0); assert_eq!(ename(s, o, [14, 2, 9]), "air", "la salle se vide");
    let mut b = en::R1_BLOCK; while b[0] < en::R1_TARGET[0] { epush(s, o, [b[0] - 1, 1, b[2]], b); b[0] += 1; } run(s, 0.4);
    eput(s, o, [9, 4, 11]); assert!(s.lever_at(eat(o, en::R1_VALVE))); run(s, 3.0); assert_eq!(ename(s, o, [14, 2, 9]), "water", "la salle se remplit");
}
/// Le canal : on le remonte (la turbine arrête le courant).
fn solve_e2(s: &mut Session, o: [i32; 3]) { eput(s, o, [12, 3, -23]); ready(s); eput(s, o, [12, 3, -23]); run(s, 0.2); assert!(s.lever_at(eat(o, en::TURBINE))); run(s, 0.3); }
/// Les noyés : on entre, on abat chaque vague.
fn solve_e3(s: &mut Session, o: [i32; 3]) -> bool { eput(s, o, [14, 1, -27]); for _ in 0..240 { run(s, 0.25); if s.mech.arenas.iter().any(|a| a.name == "eng:arene" && a.state == 255) { return true; } let me = s.player.p; for i in 0..s.horde.foes.len() { if s.horde.foes[i].dead == 0.0 { s.horde.foes[i].hp = 1.0; s.horde.strike(i, 999.0, me, "sword", false); } } } false }

#[test]
fn la_cite_engloutie_salle_par_salle() {
    let (mut s, o) = flat_sunken(); let top = en::tower_top(o);
    // le phare : l'échelle du dehors jusqu'au sommet ; dedans, l'escalier en colimaçon descend au sec jusqu'au hall
    assert!(ename(&s, o, [0, top, 3]).starts_with("ladder"), "l'échelle du dehors"); let r = ereach(&s, o, [0, top + 1, 1]);
    assert!(einto(&r, o, en::A), "du sommet du phare au hall"); assert!(einto(&r, o, en::R1), "la salle des vannes (sous l'eau)"); assert!(!einto(&r, o, en::R2), "la grille haute tient");
    assert_eq!(ename(&s, o, [0, 5, 0]), "stone_bricks"); assert!(r.contains(&eat(o, [0, 3, 3])), "la porte du pied du phare");
    assert_eq!(ename(&s, o, [0, 1, 9]), "water", "le hall à demi inondé"); assert_eq!(ename(&s, o, [0, 3, 9]), "air");
    // 1 — sous l'eau, le bloc ne bouge pas ; vidée, la salle laisse pousser le bloc ; la grille est alors hors d'atteinte ; remplie, on y nage
    assert_eq!(ename(&s, o, [14, 4, 9]), "water", "pleine d'eau"); assert_eq!(ename(&s, o, [14, 5, 9]), "air", "une couche d'air");
    eput(&mut s, o, [11, 1, 9]); run(&mut s, 0.1); eput(&mut s, o, [11, 1, 9]); s.push_at(eat(o, en::R1_BLOCK)); run(&mut s, 0.2); assert_eq!(ename(&s, o, en::R1_BLOCK), "push_block", "sous l'eau, il ne bouge pas");
    eput(&mut s, o, [9, 4, 11]); assert!(s.lever_at(eat(o, en::R1_VALVE))); run(&mut s, 3.0); assert_eq!(ename(&s, o, [14, 2, 9]), "air");
    let mut b = en::R1_BLOCK; while b[0] < en::R1_TARGET[0] { epush(&mut s, o, [b[0] - 1, 1, b[2]], b); b[0] += 1; } run(&mut s, 0.4);
    assert!(s.mech.is_on_pub("eng:t1")); assert!(!ebars(&s, o, [14, 3, 4]), "la grille haute se lève"); assert!(!einto(&ereach(&s, o, [14, 1, 7]), o, en::R2), "salle vide : la grille est trop haute");
    assert!(ereach(&s, o, [14, 1, 7]).contains(&eat(o, [8, 5, 10])), "l'échelle remonte au couloir");
    eput(&mut s, o, [9, 4, 11]); assert!(s.lever_at(eat(o, en::R1_VALVE))); run(&mut s, 3.0); assert_eq!(ename(&s, o, [14, 4, 9]), "water", "la salle se remplit"); assert!(einto(&ereach(&s, o, [8, 5, 10]), o, en::R2), "on nage jusqu'au canal");
    // 2 — le canal : jamais plus de sept cases d'eau entre deux bouffées d'air ; le courant ramène par bouffées ; dans une cloche, on est à l'abri
    let mut run_len = 0; let mut worst = 0; for w in -21..=3 { let bell = en::BELLS.iter().any(|b| (w - b).abs() <= 1); run_len = if bell { 0 } else { run_len + 1 }; worst = worst.max(run_len); } println!("canal : {worst} cases sans air au plus"); assert!(worst <= 7);
    let mut moved = 0.0f64; for _ in 0..2 { eput(&mut s, o, [14, 2, -12]); let z0 = s.player.p[2]; run(&mut s, en::CURRENT.1); moved = moved.max(s.player.p[2] - z0); } println!("courant : {moved:.1} blocs"); assert!(moved > 4.0, "le courant ramène en arrière");
    eput(&mut s, o, [17, 5, -9]); let z0 = s.player.p[2]; run(&mut s, en::CURRENT.1); assert!((s.player.p[2] - z0).abs() < 1.5, "la cloche d'air est un abri"); assert!(s.air > 50.0, "on y respire ({:.0})", s.air);
    solve_e2(&mut s, o); assert!(s.mech.is_on_pub("eng:turbine")); eput(&mut s, o, [14, 2, -12]); let z0 = s.player.p[2]; run(&mut s, en::CURRENT.1); assert!((s.player.p[2] - z0).abs() < 1.0, "la turbine arrête le courant");
    // 3 — les noyés : trois vagues ; la porte des archives retombe pendant l'assaut
    eput(&mut s, o, [14, 1, -27]); run(&mut s, 0.5); assert!(ebars(&s, o, [7, 3, -28]), "la porte retombe"); assert!(solve_e3(&mut s, o), "l'assaut repoussé"); run(&mut s, 0.5); assert!(!ebars(&s, o, [7, 3, -28]));
    assert!(einto(&ereach(&s, o, [14, 1, -27]), o, en::R4), "les archives");
    let ch = en::chest(o); s.open_chest(ch); assert!(s.chests[&ch].iter().flatten().any(|st| st.item == "journal_aren") && s.chests[&ch].iter().flatten().any(|st| st.item == "tablette_vaelkar")); s.close_chest(); s.inv_open = false;
    // 4 — le Léviathan : les grilles retombent ; vaincu, elles se relèvent ; le sceau est derrière
    let sp = alw_core::hostile::species(en::BOSS).expect("le Léviathan existe"); assert!(alw_core::hostile::bestiary().species[sp].boss);
    eput(&mut s, o, [-7, 3, -27]); run(&mut s, 0.4); assert!(ebars(&s, o, [-4, 3, -28]) && ebars(&s, o, [-17, 3, -15]), "les grilles retombent"); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("il nage"); println!("Léviathan : {:.0} PV", s.horde.foes[i].hp);
    slay(&mut s); run(&mut s, 1.0); assert!(s.mech.guards.iter().any(|g| g.species == en::BOSS && g.state == 2)); assert!(!ebars(&s, o, [-17, 3, -15])); assert!(einto(&ereach(&s, o, [-7, 3, -27]), o, en::R6), "le troisième sceau");
    for q in en::essentials(o) { let b = s.world.get(q[0], q[1], q[2]).unwrap(); assert!(s.sealed(q, b), "{} en {q:?} est protégé", BLOCKS[b as usize].name); }
    let t = s.save_text(); let mut l = Session::new(alw_core::gen::FLAT | 0x324, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap();
    assert!(l.mech.flows.len() == 1 && l.mech.pools.len() == 1, "le courant et la citerne rechargés");
    let p = en::carve_plan([0, 40, 0]); assert!(p.values().all(|b| *b != 0)); println!("cité : {} cases", p.len());
}

#[test]
fn le_chapitre_quatre_de_bout_en_bout() {
    let mut s = world(); presage(&mut s); s.add_item("prisme_memoire", 1);
    let skip = |s: &mut Session| for _ in 0..10 { if s.camp.play.is_some() { s.camp_skip(); } run(s, 0.1); };
    s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour").unwrap();
    for _ in 0..400 { run(&mut s, 0.05); if s.npc("nayra").is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(25)); }
    s.camp_do("quete ch2 acceptee ; codex sceau1 ; objectif ch2.retour ; quete ch3 acceptee ; place thoren").unwrap(); skip(&mut s);
    for _ in 0..600 { run(&mut s, 0.05); if s.npc("thoren").is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(25)); }
    s.camp_do("objectif ch3.retour").unwrap(); skip(&mut s); assert_eq!(s.quest_state("ch3"), St::Terminee); assert_eq!(s.quest_state("ch4"), St::Disponible);
    let t = s.npc("thoren").unwrap(); go_to(&mut s, t[0] + 3.0, t[2] + 3.0); run(&mut s, 0.6);
    talk_to(&mut s, "thoren"); let l = read(&mut s); println!("{}", l.join("\n")); answer(&mut s, "J'irai la trouver"); read(&mut s); s.camp_next(); assert_eq!(s.quest_state("ch4"), St::Acceptee);
    for _ in 0..600 { run(&mut s, 0.05); if s.npc("lyra").is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(25)); }
    let ly = s.npc("lyra").expect("Lyra a sa place"); let v = s.camp.npcs["lyra"].village.clone(); println!("Lyra en {ly:?}, {v:?}, à {:.0} m de Thoren", (ly[0] - t[0]).hypot(ly[2] - t[2])); assert_eq!(s.camp_pin().unwrap().1, "Lyra");
    let k = alw_core::gen::WorldGen::new(s.seed).villages_near(ly[0], ly[2], 60.0).first().map(|x| x.kind); println!("village : {k:?}");
    // Lyra : son frère ; sa barque ; la cité au large
    go_to(&mut s, ly[0] + 3.0, ly[2] + 3.0); run(&mut s, 0.6); assert!(s.camp.npcs["lyra"].fixed);
    talk_to(&mut s, "lyra"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l.iter().any(|x| x.contains("Je ne cherche pas à sauver le monde. Je cherche simplement quelqu'un qui compte pour moi.")), "{l:?}");
    answer(&mut s, "Je t'aiderai"); let l = read(&mut s); println!("{}", l.join("\n")); s.camp_next(); assert_eq!(s.relation("lyra"), 2); assert!(s.count("boat") >= 1, "la barque");
    assert!(s.camp.done.contains("ch4.lyra") && s.flag("site:cite")); assert_eq!(s.camp_pin().unwrap().1, "Cité engloutie");
    let o = s.site("cite").unwrap(); let d = (o[0] as f64 - ly[0]).hypot(o[2] as f64 - ly[2]); let depth = alw_core::gen::SEA as i32 - o[1]; println!("cité en {o:?}, à {d:.0} m de Lyra, {depth} blocs d'eau : {}", s.camp_line().unwrap().1);
    assert!((150.0..520.0).contains(&d)); assert!((2..=20).contains(&depth), "en mer");
    // la cité : elle se bâtit à l'approche ; le phare (une cinématique) ; puis salle par salle
    go_to(&mut s, o[0] as f64 + 6.0, o[2] as f64 + 6.0); run(&mut s, 1.0); assert!(s.site_built("cite"), "bâtie"); let top = en::tower_top(o); assert!(ename(&s, o, [0, top, 0]).starts_with("stone"), "le phare sort de l'eau");
    eput(&mut s, o, [0, top + 1, 2]); run(&mut s, 0.6); let vw = s.camp_view().expect("la cinématique du phare"); assert_eq!(vw.title, "Le phare englouti"); s.camp_skip(); assert!(s.camp.done.contains("ch4.phare"));
    eput(&mut s, o, [0, 3, 6]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch4.hall") && s.camp.codex.iter().any(|c| c == "cite"));
    solve_e1(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch4.vannes"));
    eput(&mut s, o, [14, 1, -27]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch4.canal")); solve_e2(&mut s, o); assert!(solve_e3(&mut s, o)); run(&mut s, 0.6); assert!(s.camp.done.contains("ch4.noyes"));
    let t2 = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t2).unwrap(); assert_eq!(l.camp.npcs, s.camp.npcs); assert_eq!(l.camp.sites, s.camp.sites);
    let ch = en::chest(o); eput(&mut s, o, [3, 3, -28]); s.open_chest(ch); let items: Vec<(usize, String)> = s.chests[&ch].iter().enumerate().filter_map(|(i, st)| st.map(|st| (i, st.item.to_string()))).collect();
    for (i, it) in items { if it == "journal_aren" || it == "tablette_vaelkar" { let st = s.chests.get_mut(&ch).unwrap()[i].take().unwrap(); s.add_item(st.item, st.n.unwrap_or(1)); } } s.close_chest(); s.inv_open = false; run(&mut s, 0.6);
    assert!(s.camp.done.contains("ch4.archives") && s.camp.codex.iter().any(|c| c == "archives"), "la faute de Vaelkar");
    eput(&mut s, o, [-7, 3, -27]); run(&mut s, 0.6); assert_eq!(s.camp_music_pub(), Some(alw_core::audio::Mood::Ombre)); slay(&mut s); run(&mut s, 1.0); assert!(s.camp.done.contains("ch4.leviathan"));
    eput(&mut s, o, [-17, 3, -9]); run(&mut s, 0.6); let vw = s.camp_view().expect("la cinématique du sceau"); assert_eq!(vw.title, "Le troisième sceau"); s.camp_skip();
    assert!(s.camp.done.contains("ch4.sceau") && s.camp.codex.iter().any(|c| c == "sceau3")); assert_eq!(s.camp_pin().unwrap().1, "Lyra");
    // le retour : le journal ; Aren est vivant ; le chapitre V s'annonce
    let xp = s.prog.xp; go_to(&mut s, ly[0] + 3.0, ly[2] + 3.0); talk_to(&mut s, "lyra"); read(&mut s); answer(&mut s, "J'ai trouvé pire"); read(&mut s); answer(&mut s, "Voici son journal"); let l = read(&mut s); println!("{}", l.join("\n")); s.camp_next();
    assert_eq!(s.quest_state("ch4"), St::Terminee); assert!(s.flag("aren_vivant") && s.count("journal_aren") == 0 && s.prog.xp >= xp + 1100.0 && s.relation("lyra") == 4);
    let (t5, now) = s.camp_line().unwrap(); println!("{t5} — {now}"); assert!(t5.contains("La forêt sans vie") && now.starts_with("Parler à Lyra")); assert_eq!(s.camp_pin().unwrap().1, "Lyra");
    let t = s.save_text(); let mut l = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); l.load_text(&t).unwrap(); assert_eq!(l.quest_state("ch4"), St::Terminee); assert_eq!(l.camp.npcs.len(), 4);
}

#[test]
fn l_eau_de_la_cite_ne_deborde_pas() {
    // Au chargement d'un morceau du monde, toute eau qui touche de l'air se met à couler : on le provoque partout, et rien ne doit bouger
    // (les seuils sont au-dessus de l'eau, ou sous l'eau des deux côtés).
    let (mut s, o) = flat_sunken(); let (lo, hi) = en::span(o); let mut n = 0;
    for x in lo[0]..=hi[0] { for z in lo[2]..=hi[2] { for y in lo[1]..=hi[1] { if s.world.get(x, y, z) != Some(B::WATER) { continue; }
        if [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, -1, 0)].iter().any(|d| s.world.get(x + d.0, y + d.1, z + d.2) == Some(0)) { s.flow.touch(x, y, z); n += 1; } } } }
    println!("eau au contact de l'air : {n} cases"); eput(&mut s, o, [0, 3, 3]); run(&mut s, 12.0);
    assert!(ename(&s, o, en::R1_VALVE).starts_with("lever"), "la vanne : {}", ename(&s, o, en::R1_VALVE)); assert!(ename(&s, o, en::TURBINE).starts_with("lever"));
    for (q, what) in [([0, 3, 9], "le hall"), ([14, 5, 9], "la salle des vannes"), ([8, 5, 10], "le couloir des vannes"), ([17, 6, -9], "une cloche d'air"), ([14, 3, -27], "les salles noyées"), ([-16, 3, -20], "la citerne"), ([0, 3, 3], "le pied du phare")] {
        assert_eq!(ename(&s, o, q), "air", "{what} reste au sec en {q:?}"); }
    assert!(ename(&s, o, [9, 2, 10]).starts_with("ladder"), "l'échelle des vannes");
}

// ------------------------------------------------------------------------------------------------- chapitres V à VII
use alw_core::foret as fo;
use alw_core::capitale as ca;
fn flat_site(k: i32, build: &dyn Fn(&mut Session, [i32; 3]), l: &str) -> (Session, [i32; 3]) {
    let seed = alw_core::gen::FLAT | k; let y = alw_core::gen::FLAT_Y;
    let mut s = Session::new(seed, &Preset { radius: 3, lod1: 1.5, lod2: 2.5 }, 4, [0.5, y as f64 + 1.0, 0.5]); ready(&mut s); s.set_creative(false); s.hour = 12.0;
    run(&mut s, 0.2); s.wild.all.clear(); s.horde.foes.clear(); let o = [0, y, 0]; build(&mut s, o); s.camp.sites.insert(l.into(), Site { o, built: true }); let _ = s.sync(); s.notes.clear(); (s, o)
}
fn fat(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { fo::at(o, q) }
fn fput(s: &mut Session, o: [i32; 3], q: [i32; 3]) { let c = fat(o, q); s.player.p = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; s.player.v = [0.0; 3]; s.player.fly = false; }
fn fname(s: &Session, o: [i32; 3], q: [i32; 3]) -> &'static str { name(s, fat(o, q)) }
fn freach(s: &Session, o: [i32; 3], q: [i32; 3]) -> BTreeSet<[i32; 3]> { reach(&s.world, fat(o, q), fat(o, [-32, -8, -32]), fat(o, [24, fo::DEPTH + 6, 14])) }
fn finto(set: &BTreeSet<[i32; 3]>, o: [i32; 3], r: fo::Room) -> bool { set.iter().any(|c| { let (u, v, w) = (c[0] - o[0], c[1] - (o[1] - fo::DEPTH), c[2] - o[2]); u >= r.0 && u <= r.1 && w >= r.2 && w <= r.3 && v >= 1 && v <= r.4 }) }
fn fbars(s: &Session, o: [i32; 3], q: [i32; 3]) -> bool { fname(s, o, q).starts_with("iron_bars") }
fn fpush(s: &mut Session, o: [i32; 3], from: [i32; 3], b: [i32; 3]) { fput(s, o, from); run(s, 0.05); fput(s, o, from); assert!(s.push_at(fat(o, b)), "pas de bloc en {b:?}"); run(s, 0.15); }
/// Une arène : on y entre, on abat chaque vague.
fn clear(s: &mut Session, name: &str, at: [f64; 3]) -> bool { for _ in 0..240 { s.player.p = at; s.player.v = [0.0; 3]; run(s, 0.25); if s.mech.arenas.iter().any(|a| a.name == name && a.state == 255) { return true; } slay(s); } false }
/// Le seuil : les deux vagues ; le gouffre : le bloc sur la dalle de sève (cinq fois vers l'est), le pont pousse.
fn solve_f1(s: &mut Session, o: [i32; 3]) { let c = fat(o, [0, 1, 5]); assert!(clear(s, "for:arene", [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]), "le seuil"); let mut b = fo::R1_BLOCK; while b[0] < fo::R1_PLATE[0] { fpush(s, o, [b[0] - 1, 1, b[2]], b); b[0] += 1; } run(s, 3.0); }
fn solve_f2(s: &mut Session, o: [i32; 3]) { fput(s, o, [19, 1, -8]); run(s, 0.1); assert!(s.lever_at(fat(o, fo::PURGE))); run(s, 0.3); }

#[test]
fn le_sanctuaire_forestier_salle_par_salle() {
    let (mut s, o) = flat_site(0x325, &|s, o| s.build_grove(o), "foret");
    let r = freach(&s, o, [0, fo::DEPTH + 1, -18]); assert!(finto(&r, o, fo::A) && finto(&r, o, fo::R1), "le seuil et le gouffre"); assert!(!finto(&r, o, fo::R2), "la grille tient");
    assert!((0..3).any(|du| fname(&s, o, [du, fo::DEPTH + 5, -15]).starts_with("dead_log")), "l'arbre géant"); assert_eq!(fname(&s, o, [13, 0, 2]), "air", "pas de pont au départ");
    // le seuil : les créatures corrompues ; le gouffre : la sève fait pousser le pont ; lâchée, il se flétrit
    solve_f1(&mut s, o); assert!(s.mech.is_on_pub("for:seve")); for w in 0..=3 { assert_eq!(fname(&s, o, [13, 0, w]), "oak_log", "le pont en w = {w}"); } assert!(!fbars(&s, o, [13, 1, -1]));
    assert!(finto(&freach(&s, o, [12, 1, 6]), o, fo::R2), "par le pont, le bosquet"); fput(&mut s, o, [13, 1, -6]); run(&mut s, 2.0); assert_eq!(fname(&s, o, fo::R1_BLOCK), "push_block", "le bloc revient"); assert_eq!(fname(&s, o, [13, 0, 3]), "air", "le pont se flétrit");
    // le bosquet : les spores brûlent ; la vanne de sève pure les chasse et lève la grille du couloir
    fput(&mut s, o, [14, 1, -8]); s.vit = [100.0; 3]; for _ in 0..120 { s.tick(DT, Input::default(), Actions::default()); } println!("spores : {:.0} PV", s.vit[0]); assert!(s.vit[0] < 98.0, "les spores brûlent");
    solve_f2(&mut s, o); assert!(s.mech.is_on_pub("for:purge") && !fbars(&s, o, [7, 1, -9])); fput(&mut s, o, [14, 1, -8]); s.vit = [100.0; 3]; for _ in 0..120 { s.tick(DT, Input::default(), Actions::default()); } assert!(s.vit[0] > 99.0, "purifié");
    assert!(finto(&freach(&s, o, [12, 1, -8]), o, fo::R3), "les racines vivantes");
    // les racines : la racine balaie la galerie, d'une place à l'autre ; elle frappe qui est dessous
    let mut seen = BTreeSet::new(); for _ in 0..40 { run(&mut s, 0.1); for u in fo::ROOT_U { if fname(&s, o, [u, 1, -8]) == "dead_log" { seen.insert(u); } } } println!("racine : {seen:?}"); assert_eq!(seen.len(), 3, "elle va et vient");
    // le Sylvain : les grilles retombent ; vaincu, elles se relèvent ; le sceau ; le raccourci
    let sp = alw_core::hostile::species(fo::BOSS).expect("le Sylvain ancestral"); assert!(alw_core::hostile::bestiary().species[sp].boss);
    fput(&mut s, o, [-17, 1, -9]); run(&mut s, 0.4); assert!(fbars(&s, o, [-13, 1, -9])); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("il se lève"); println!("Sylvain ancestral : {:.0} PV", s.horde.foes[i].hp);
    slay(&mut s); run(&mut s, 1.0); assert!(!fbars(&s, o, [-21, 1, -17])); assert!(finto(&freach(&s, o, [-21, 1, -10]), o, fo::R5), "le quatrième sceau");
    fput(&mut s, o, [-23, 1, -3]); assert!(s.lever_at(fat(o, fo::R4_LEVER))); run(&mut s, 0.3); assert!(finto(&freach(&s, o, [-23, 1, -3]), o, fo::A), "le raccourci");
    for q in fo::essentials(o) { let b = s.world.get(q[0], q[1], q[2]).unwrap(); assert!(s.sealed(q, b), "{} est protégé", BLOCKS[b as usize].name); }
    let p = fo::carve_plan([0, 80, 0]); assert!(p.values().all(|b| *b != 0)); println!("sanctuaire forestier : {} cases", p.len());
}

fn cat(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { ca::at(o, q) }
fn cput(s: &mut Session, o: [i32; 3], q: [i32; 3]) { let c = cat(o, q); s.player.p = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; s.player.v = [0.0; 3]; s.player.fly = false; }
fn cname(s: &Session, o: [i32; 3], q: [i32; 3]) -> &'static str { name(s, cat(o, q)) }
fn creach(s: &Session, o: [i32; 3], q: [i32; 3]) -> BTreeSet<[i32; 3]> { reach(&s.world, cat(o, q), cat(o, [-31, -32, -31]), cat(o, [31, ca::DEPTH + 6, 31])) }
fn cinto(set: &BTreeSet<[i32; 3]>, o: [i32; 3], r: ca::Room) -> bool { set.iter().any(|c| { let (u, v, w) = (c[0] - o[0], c[1] - (o[1] - ca::DEPTH), c[2] - o[2]); u >= r.0 && u <= r.1 && w >= r.2 && w <= r.3 && v >= r.4 && v <= r.5 }) }
fn cpush(s: &mut Session, o: [i32; 3], from: [i32; 3], b: [i32; 3]) { cput(s, o, from); run(s, 0.05); cput(s, o, from); assert!(s.push_at(cat(o, b)), "pas de bloc en {b:?}"); run(s, 0.15); }
fn cbars(s: &Session, o: [i32; 3], q: [i32; 3]) -> bool { cname(s, o, q).starts_with("iron_bars") }
/// La place : les automates ; la galerie d'énergie : deux miroirs ; le contrepoids : debout sur la dalle, puis sur la plate-forme.
fn solve_c1(s: &mut Session, o: [i32; 3]) { let c = cat(o, [3, ca::DEPTH + 1, -3]); assert!(clear(s, "cap:automates", [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]), "les automates"); }
fn solve_c2(s: &mut Session, o: [i32; 3]) { cput(s, o, [-1, 1, 22]); for k in [0usize, 1] { assert!(s.turn_statue_at(cat(o, ca::MIRRORS[k].0)), "le miroir {k}"); } run(s, 0.8); let (p, hit) = s.beam_path(cat(o, ca::LAMP), (1, 0)); println!("rayon : {:?} -> {:?}", p.iter().map(|c| [c.0[0] - o[0], c.0[1] - o[1] + ca::DEPTH, c.0[2] - o[2]]).collect::<Vec<_>>(), hit); }
fn solve_c3(s: &mut Session, o: [i32; 3]) { let pl = ca::LIFT_PLATE; for _ in 0..80 { cput(s, o, [pl[0], 1, pl[2]]); run(s, 0.1); } assert_eq!(cname(s, o, [13, 0, 21]), "polished_stone", "la plate-forme est montée");
    cput(s, o, [13, 1, 21]); for _ in 0..80 { run(s, 0.1); } }
fn solve_c4(s: &mut Session, o: [i32; 3]) { cput(s, o, [8, -9, 12]); run(s, 0.4); slay(s); run(s, 1.0); }

#[test]
fn la_derniere_capitale_et_le_sanctuaire_originel() {
    let (mut s, o) = flat_site(0x326, &|s, o| s.build_capital(o), "capitale");
    // la ville : l'avenue mène à la place ; le grand mécanisme tourne ; l'escalier descend à la galerie d'énergie
    let r = creach(&s, o, [0, ca::DEPTH + 1, -20]); assert!(cinto(&r, o, ca::LIB) && cinto(&r, o, ca::THRONE), "la bibliothèque, la salle du trône"); assert!(cinto(&r, o, ca::U1), "la galerie d'énergie"); assert!(!cinto(&r, o, ca::U2), "la grille d'énergie tient");
    let st0 = s.mech.dials.iter().find(|d| d.name == "cap:anneau").unwrap().state; run(&mut s, 3.2); assert_ne!(s.mech.dials.iter().find(|d| d.name == "cap:anneau").unwrap().state, st0, "le grand mécanisme tourne");
    solve_c1(&mut s, o);
    // l'énergie : la lumière jusqu'au réceptacle ; la grille de l'est
    solve_c2(&mut s, o); assert!(s.mech.is_on_pub("cap:energie"), "l'énergie"); assert!(!cbars(&s, o, [7, 1, 21])); assert!(cinto(&creach(&s, o, [0, 1, 22]), o, ca::U2));
    // le contrepoids : on monte la plate-forme par son poids, on monte dessus, elle descend en nous portant
    assert_eq!(cname(&s, o, [13, ca::LIFT_LOW, 21]), "polished_stone", "la plate-forme est en bas"); solve_c3(&mut s, o); let y = s.player.p[1] - (o[1] - ca::DEPTH) as f64; println!("descendu à v = {y:.1}"); assert!(y < -6.0, "la plate-forme nous a portés en bas");
    // la Sentinelle ; le portail ; la grande porte fermée
    let sp = alw_core::hostile::species(ca::BOSS).expect("la Sentinelle"); cput(&mut s, o, [8, -9, 12]); run(&mut s, 0.4); let i = s.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0).expect("elle se lève"); println!("Sentinelle : {:.0} PV", s.horde.foes[i].hp);
    slay(&mut s); run(&mut s, 1.0); assert!(s.mech.guards.iter().any(|g| g.species == ca::BOSS && g.state == 2)); assert!(!cinto(&creach(&s, o, [8, -9, 12]), o, ca::O1), "la grande porte est fermée");
    cput(&mut s, o, [ca::PORTAL[0], ca::PORTAL[1] + 1, ca::PORTAL[2]]); run(&mut s, 1.5); let y = s.player.p[1] - o[1] as f64; assert!(y > 0.0, "le portail ramène à la surface ({y:.1})");
    // le sanctuaire originel : la porte s'ouvre (le récit) ; la glace et le feu ; le puits ; le pont ; les gardiens
    s.camp_do("ouvre capitale.porte").unwrap(); run(&mut s, 0.5); assert!(cinto(&creach(&s, o, [8, -9, 12]), o, ca::O1), "la grande porte s'ouvre");
    s.add_item("spruce_log", 2); s.add_item("torch", 1); cput(&mut s, o, [-11, -9, 14]); run(&mut s, 0.1); cput(&mut s, o, [-11, -9, 14]); hold(&mut s, "spruce_log"); use_on(&mut s, cat(o, ca::O1_FIRE)); hold(&mut s, "torch");
    for _ in 0..12 { if cname(&s, o, ca::O1_FIRE) == "campfire" { break; } use_on(&mut s, cat(o, ca::O1_FIRE)); } assert_eq!(cname(&s, o, ca::O1_FIRE), "campfire"); run(&mut s, 7.0); assert!(s.mech.is_on_pub("cap:degel"));
    cput(&mut s, o, [-13, -9, 12]); assert!(s.lever_at(cat(o, ca::O1_LEVER))); run(&mut s, 0.3); assert!(s.mech.is_on_pub("cap:o1")); let r = creach(&s, o, [-10, -9, 15]); if !cinto(&r, o, ca::O2) { for q in [[-14, -9, 19], [-15, -9, 19], [-15, -8, 19], [-16, -9, 19], [-16, -10, 19], [-16, -19, 19], [-17, -19, 19], [-16, -20, 19]] { println!("{q:?} {} {}", cname(&s, o, q), r.contains(&cat(o, q))); } } assert!(cinto(&r, o, ca::O2), "le puits mène au pont des origines");
    let mut b = ca::O2_BLOCK; while b[0] < ca::O2_PLATE[0] { cpush(&mut s, o, [b[0] - 1, -19, b[2]], b); b[0] += 1; } run(&mut s, 3.0); assert!(s.mech.is_on_pub("cap:seve")); assert_eq!(cname(&s, o, [-23, -20, 14]), "oak_log", "le pont pousse");
    assert!(cinto(&creach(&s, o, [-24, -19, 20]), o, ca::O3), "les gardiens"); let c = cat(o, [-9, -19, 7]); assert!(clear(&mut s, "cap:gardiens", [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]), "les gardiens vaincus");
    assert!(cinto(&creach(&s, o, [-9, -19, 7]), o, ca::O4), "la salle de Vaelkar");
    // Vaelkar ; le sol s'effondre ; la chute dans le bassin ; la manifestation du Néant ; le portail du fond
    let vk = alw_core::hostile::species(ca::VAELKAR).expect("Vaelkar"); cput(&mut s, o, [4, -19, 10]); run(&mut s, 0.4); assert!(s.horde.foes.iter().any(|f| f.sp == vk && f.dead == 0.0), "Vaelkar se lève"); slay(&mut s); run(&mut s, 1.0);
    s.camp_do("ouvre capitale.effondrement").unwrap(); run(&mut s, 0.5); assert_eq!(cname(&s, o, [13, -20, 15]), "air", "le sol s'effondre");
    cput(&mut s, o, [13, -18, 15]); s.vit = [100.0; 3]; for _ in 0..180 { s.tick(DT, Input::default(), Actions::default()); } println!("après la chute : {:.0} PV, v = {:.1}", s.vit[0], s.player.p[1] - (o[1] - ca::DEPTH) as f64); assert!(s.vit[0] > 90.0, "l'eau amortit la chute");
    let ne = alw_core::hostile::species(ca::NEANT).expect("le Néant"); assert!(s.horde.foes.iter().any(|f| f.sp == ne && f.dead == 0.0), "le Néant se lève"); slay(&mut s); run(&mut s, 1.0); assert!(s.mech.guards.iter().any(|g| g.species == ca::NEANT && g.state == 2));
    // les soutiens : chacun selon ce qu'on a fait pour lui
    let (mut t, _) = flat_site(0x327, &|s, o| s.build_capital(o), "capitale"); for (p, n) in [("thoren", 4), ("nayra", 2), ("lyra", 3), ("eldran", 1)] { *t.camp.rel.entry(p.into()).or_insert(0) = n; } t.camp.flags.insert("aren_sauve".into());
    t.camp_do("soutiens").unwrap(); run(&mut t, 3.0); println!("soutiens : {:?}", t.notes.iter().rev().take(5).collect::<Vec<_>>());
    assert!(t.mech.arenas.iter().any(|a| a.name == "cap:gardiens" && a.state == 255), "Thoren tient la salle des gardiens"); assert!(t.mech.is_on_pub("cap:degel") && cname(&t, o, [-13, -9, 12]) == "air", "Nayra : la glace fond");
    assert_eq!(cname(&t, o, [-23, -20, 13]), "oak_log", "Lyra et Aren : le pont pousse de lui-même"); assert!(t.count("bandage") >= 6, "Eldran : des provisions");
    for q in ca::essentials(o) { let b = s.world.get(q[0], q[1], q[2]).unwrap(); assert!(s.sealed(q, b), "{} est protégé", BLOCKS[b as usize].name); }
    let p = ca::carve_plan([0, 90, 0]); assert!(p.values().all(|b| *b != 0)); println!("capitale : {} cases", p.len());
}

#[test]
fn la_corruption_suit_le_recit_et_les_fins_changent_le_monde() {
    let mut s = world(); assert_eq!(s.corruption_phase(), 1, "le calme"); s.skip_guide(); s.camp_begin(); s.camp_skip(); run(&mut s, 0.5); assert_eq!(s.corruption_phase(), 2, "le réveil");
    // cent heures à bâtir sa maison ne changent rien : seule l'histoire fait avancer la corruption
    s.hours += 100.0 * 24.0; run(&mut s, 0.5); assert_eq!(s.corruption_phase(), 2);
    s.camp.quests.insert("ch4".into(), St::Terminee); run(&mut s, 0.5); assert_eq!(s.corruption_phase(), 3, "la propagation"); assert!(s.notes.iter().any(|n| n.contains("la propagation")));
    let o = [s.player.p[0] as i32 + 40, s.player.p[1] as i32, s.player.p[2] as i32]; s.camp.sites.insert("temple".into(), Site { o, built: false });
    let d0 = s.danger_here(); println!("danger près d'un sceau brisé : {:?}", d0); assert!(d0.event >= 1, "le danger monte près d'un sceau brisé"); for _ in 0..40 { run(&mut s, 0.5); } println!("voile : {:.2}", s.camp.void); assert!(s.camp.void > 0.3, "le ciel se voile");
    s.camp.quests.insert("ch5".into(), St::Terminee); run(&mut s, 0.5); assert_eq!(s.corruption_phase(), 4, "la résistance"); assert!(s.politics.news.iter().any(|n| n.1.contains("guetteurs")), "les villages réagissent");
    // les fins
    let save = s.save_text();
    s.camp_do("fin renaissance").unwrap(); for _ in 0..40 { run(&mut s, 0.5); } assert_eq!(s.corruption_phase(), 5); assert_eq!(s.danger_here().event, 0); assert!(s.camp.void < 0.05, "la corruption disparaît ({:.2})", s.camp.void);
    let mut g = world(); g.load_text(&save).unwrap(); g.camp_do("fin gardien").unwrap(); run(&mut g, 0.5); assert!(g.flag("gardien_sceaux") && g.corruption_at(g.player.p) < 0.5);
    let mut h = world(); h.load_text(&save).unwrap(); h.camp_do("fin heritier").unwrap(); run(&mut h, 0.5); assert!(h.count("coeur_neant") == 1 && h.flag("fin_heritier"));
    h.mech.chills.push(alw_core::mecanismes::Chill { min: [-9999, -999, -9999], max: [9999, 999, 9999], drop: 30.0, until: String::new() }); assert_eq!(h.chill_here(), 0.0, "le froid ne mord plus l'héritier");
    let t = h.save_text(); let mut l = world(); l.load_text(&t).unwrap(); assert!(l.flag("fin_heritier") && l.corruption_phase() == 5);
}

/// Parler à quelqu'un d'ici même (sous terre, où le sol d'au-dessus trompe `ground_at`).
fn talk_here(s: &mut Session, who: &str) { let e = s.npc(who).unwrap(); s.third = false; s.player.p = [e[0] + 2.0, e[1], e[2]]; s.player.v = [0.0; 3];
    for _ in 0..3 { let eye = s.player.eye(); let d = [e[0] - eye[0], e[1] + 1.2 - eye[1], e[2] - eye[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); s.tick(DT, Input::default(), Actions::default()); }
    assert_eq!(s.aim_npc(), Some(who)); s.tick(DT, Input::default(), Actions { place: true, ..Actions::default() }); assert!(s.camp_talking()); }
fn wait_npc(s: &mut Session, who: &str) { for _ in 0..800 { run(s, 0.05); if s.npc(who).is_some() { return; } std::thread::sleep(std::time::Duration::from_millis(25)); } panic!("{who} n'a pas de place"); }
fn skip_all(s: &mut Session) { for _ in 0..12 { if s.camp.play.is_some() { s.camp_skip(); } run(s, 0.1); } for _ in 0..80 { if s.camp.play.is_none() { break; } if !s.camp_talking() { s.camp_next(); } run(s, 0.5); } }
fn meet(s: &mut Session, who: &str) { let n = s.npc(who).unwrap(); go_to(s, n[0] + 3.0, n[2] + 3.0); run(s, 0.6); talk_to(s, who); }

#[test]
fn les_chapitres_cinq_six_et_sept_de_bout_en_bout() {
    let mut s = world(); presage(&mut s); s.add_item("prisme_memoire", 1);
    s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour").unwrap(); wait_npc(&mut s, "nayra");
    s.camp_do("quete ch2 acceptee ; codex sceau1 ; objectif ch2.retour ; quete ch3 acceptee ; place thoren").unwrap(); skip_all(&mut s); wait_npc(&mut s, "thoren");
    s.camp_do("relation thoren +5 ; objectif ch3.retour ; quete ch4 acceptee ; place lyra").unwrap(); skip_all(&mut s); wait_npc(&mut s, "lyra");
    s.camp_do("objectif ch4.retour ; relation lyra +3 ; relation nayra +2 ; relation eldran +2").unwrap(); skip_all(&mut s); assert_eq!(s.quest_state("ch5"), St::Disponible); assert_eq!(s.corruption_phase(), 3, "la propagation");
    // V — Lyra part chercher Aren ; Aren, à la lisière, à demi pris par le Néant
    meet(&mut s, "lyra"); let l = read(&mut s); println!("{}", l.join("\n")); answer(&mut s, "Je viens avec toi"); read(&mut s); s.camp_next(); assert_eq!(s.quest_state("ch5"), St::Acceptee); wait_npc(&mut s, "aren");
    let a = s.npc("aren").unwrap(); println!("Aren en {a:?}"); meet(&mut s, "aren"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l.iter().any(|x| x.contains("signe de Vaelkar"))); answer(&mut s, "Je vais t'en délivrer"); read(&mut s); s.camp_next();
    assert!(s.flag("site:foret")); let o = s.site("foret").unwrap(); println!("forêt en {o:?}, à {:.0} m d'Aren", (o[0] as f64 - a[0]).hypot(o[2] as f64 - a[2]));
    go_to(&mut s, o[0] as f64 - 4.0, o[2] as f64 - 18.0); run(&mut s, 1.0); assert!(s.site_built("foret")); fput(&mut s, o, [0, fo::DEPTH + 1, -18]); run(&mut s, 0.6); assert_eq!(s.camp_view().expect("la cinématique").title, "La forêt sans vie"); s.camp_skip();
    solve_f1(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch5.seuil") && s.camp.done.contains("ch5.pont"), "{:?}", s.camp.done.iter().filter(|d| d.starts_with("ch5")).collect::<Vec<_>>());
    fput(&mut s, o, [13, 1, -6]); run(&mut s, 0.5); solve_f2(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch5.spores"));
    fput(&mut s, o, [-17, 1, -9]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch5.racines")); slay(&mut s); run(&mut s, 1.0); assert!(s.camp.done.contains("ch5.sylvain"));
    fput(&mut s, o, [-21, 1, -21]); run(&mut s, 0.6); assert_eq!(s.camp_view().expect("le sceau").title, "Le quatrième sceau"); s.camp_skip(); assert_eq!(s.camp_pin().unwrap().1, "Aren");
    meet(&mut s, "aren"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l.iter().any(|x| x.starts_with("Thoren")) && l.iter().any(|x| x.starts_with("Nayra")), "les voix divergent"); answer(&mut s, "Lyra a raison"); read(&mut s); s.camp_next();
    assert_eq!(s.quest_state("ch5"), St::Terminee); assert!(s.flag("voie_gens") && s.flag("aren_sauve")); assert_eq!(s.corruption_phase(), 4, "la résistance"); assert_eq!(s.camp_pin().unwrap().1, "Eldran");
    // VI — Eldran sait où est la capitale ; la ville, ses automates, sa chronique, l'énergie, le contrepoids, la Sentinelle ; Vaelkar parle
    meet(&mut s, "eldran"); let l = read(&mut s); println!("{}", l.join("\n")); answer(&mut s, "Merci de me le dire"); read(&mut s); s.camp_next(); assert_eq!(s.quest_state("ch6"), St::Acceptee);
    let o = s.site("capitale").expect("la capitale est connue"); let e = s.npc(ELDRAN).unwrap(); println!("capitale en {o:?}, à {:.0} m d'Eldran ; Vaelkar en {:?}", (o[0] as f64 - e[0]).hypot(o[2] as f64 - e[2]), s.npc("vaelkar"));
    assert_eq!(s.camp_pin().unwrap().1, "Dernière capitale"); go_to(&mut s, o[0] as f64 + 0.5, o[2] as f64 + 0.5); run(&mut s, 1.0); assert!(s.site_built("capitale"), "bâtie");
    cput(&mut s, o, [0, ca::DEPTH + 1, -20]); run(&mut s, 0.6); assert_eq!(s.camp_view().expect("la cinématique").title, "La dernière capitale"); s.camp_skip();
    solve_c1(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch6.automates")); cput(&mut s, o, [-18, ca::DEPTH + 1, 1]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch6.chroniques"));
    cput(&mut s, o, [0, 1, 20]); ready(&mut s); solve_c2(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch6.energie")); solve_c3(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch6.contrepoids"));
    solve_c4(&mut s, o); run(&mut s, 0.6); assert!(s.camp.done.contains("ch6.sentinelle")); assert_eq!(s.camp_pin().unwrap().1, "Vaelkar");
    let v = s.npc("vaelkar").unwrap(); s.player.p = [v[0], v[1], v[2] - 3.0]; s.player.v = [0.0; 3]; run(&mut s, 0.3); talk_to(&mut s, "vaelkar"); let l = read(&mut s); println!("{}", l.join("\n")); assert!(l.iter().any(|x| x.contains("Il ne doit pas être détruit")), "le dilemme");
    answer(&mut s, "Et si tu avais raison"); read(&mut s); s.camp_next(); assert_eq!(s.quest_state("ch6"), St::Terminee); assert!(s.quest_state("ch7").active()); assert!(s.flag("soutiens") && s.npc("vaelkar").is_none());
    println!("soutiens : {:?}", s.notes.iter().filter(|n| n.contains("Thoren") || n.contains("Nayra") || n.contains("Lyra") || n.contains("Eldran") || n.contains("Personne")).collect::<Vec<_>>());
    assert!(s.mech.arenas.iter().any(|a| a.name == "cap:gardiens" && a.state == 255), "Thoren est venu"); assert!(s.mech.is_on_pub("cap:degel"), "Nayra est venue");
    // VII — le sanctuaire originel ; Vaelkar ; la chute ; le Néant ; le choix
    cput(&mut s, o, [-8, -9, 15]); ready(&mut s); cput(&mut s, o, [-8, -9, 15]); run(&mut s, 0.6); skip_all(&mut s); assert!(s.camp.done.contains("ch7.origine"));
    cput(&mut s, o, [-13, -9, 12]); assert!(s.lever_at(cat(o, ca::O1_LEVER))); run(&mut s, 0.6); assert!(s.camp.done.contains("ch7.seuil"));
    cput(&mut s, o, [-24, -19, 20]); ready(&mut s); run(&mut s, 3.0); assert!(cinto(&creach(&s, o, [-24, -19, 20]), o, ca::O3), "Lyra et Aren : le pont pousse seul"); cput(&mut s, o, [-9, -19, 7]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch7.pont"));
    cput(&mut s, o, [4, -19, 10]); ready(&mut s); cput(&mut s, o, [4, -19, 10]); run(&mut s, 0.6); assert!(s.camp.done.contains("ch7.gardiens")); slay(&mut s); run(&mut s, 1.0); assert!(s.camp.done.contains("ch7.vaelkar")); assert_eq!(cname(&s, o, [13, -20, 15]), "air", "le sol s'effondre");
    cput(&mut s, o, [13, -18, 15]); for _ in 0..120 { s.vit = [100.0; 3]; s.tick(DT, Input::default(), Actions::default()); } slay(&mut s); run(&mut s, 1.0); assert!(s.camp.done.contains("ch7.neant")); skip_all(&mut s);
    let v = s.npc("vaelkar").expect("Vaelkar, devant le cœur"); s.player.p = [v[0] + 2.0, v[1], v[2]]; s.player.v = [0.0; 3]; ready(&mut s); run(&mut s, 0.3); talk_here(&mut s, "vaelkar"); let l = read(&mut s); println!("{}", l.join("\n"));
    let save = s.save_text(); answer(&mut s, "Je l'enferme"); read(&mut s); s.camp_next(); skip_all(&mut s);
    assert_eq!(s.quest_state("ch7"), St::Terminee); assert!(s.flag("fin_gardien")); assert_eq!(s.corruption_phase(), 5); assert!(s.camp_line().is_none() || !s.camp_line().unwrap().0.contains("Chapitre VII"));
    meet(&mut s, "thoren"); let l = read(&mut s); assert!(l[0].contains("le serment continue"), "{l:?}");
    // les deux autres fins, depuis le même instant
    for (k, f) in [("Je détruis", "fin_renaissance"), ("J'en prends", "fin_heritier")] { let mut t = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [v[0], v[1], v[2] - 2.5]); t.set_creative(false); t.load_text(&save).unwrap(); ground(&mut t); t.player.p = [v[0], v[1], v[2] - 2.5]; ready(&mut t); run(&mut t, 0.3);
        talk_here(&mut t, "vaelkar"); read(&mut t); answer(&mut t, k); read(&mut t); t.camp_next(); skip_all(&mut t); assert!(t.flag(f) && t.quest_state("ch7") == St::Terminee, "{f}"); }
}
