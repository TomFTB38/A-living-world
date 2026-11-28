//! L'histoire : le carnet de maître Aldric ouvre la quête principale une fois les premiers pas faits ; chaque relique des
//! Anciens rapportée dévoile une page du secret ; l'Ombre rend les nuits plus dangereuses ; la boussole indique le
//! sanctuaire le plus proche dont on n'a pas la relique ; tout se garde avec la partie.
use alw_core::histoire::{relic_of, seek, NEEDED, PAGES, RELICS};
use alw_core::{gen::WorldGen, player::Input, session::*, stream::Preset};
const SEED: i32 = 20261104;
fn idle(s: &mut Session, n: usize) { for _ in 0..n { s.tick(0.05, Input::default(), Actions::default()); } }
/// Lit la scène en cours jusqu'au bout, réplique par réplique ; rend les répliques.
fn read(s: &mut Session) -> Vec<String> { let mut out = Vec::new(); while let Some(sc) = &s.story.scene { let l = sc.line().clone(); s.story_next(); if s.story.scene.as_ref().is_some_and(|x| x.complete() && x.i < x.lines.len()) || s.story.scene.is_none() { } let _ = l.clone(); if out.last() != Some(&format!("{} : {}", l.0, l.1)) { out.push(format!("{} : {}", l.0, l.1)); } } out }
fn session() -> Session { let mut s = Session::new(SEED, &Preset { radius: 1, lod1: 1.5, lod2: 2.5 }, 2, [0.5, 70.0, 0.5]); s.player.fly = true; s.set_creative(false); s }
/// Attend que le prochain sanctuaire soit trouvé (cherché en arrière-plan).
fn wait_target(s: &mut Session) { for _ in 0..1200 { idle(s, 1); if s.story.target.is_some() { return; } std::thread::sleep(std::time::Duration::from_millis(50)); } }

#[test]
fn le_carnet_ouvre_la_quete_apres_les_premiers_pas() {
    let mut s = session(); idle(&mut s, 30);
    assert!(!s.story.started, "pas pendant les premiers pas"); assert!(s.story_line().is_none());
    s.skip_guide(); idle(&mut s, 2);
    assert!(s.story.started); assert!(s.notes.iter().any(|n| n.contains("maître Aldric")), "le carnet est annoncé");
    // La scène du carnet : le monde attend ; les répliques s'écrivent lettre à lettre ; Espace finit la réplique, puis passe.
    s.add_item(RELICS[0].0, 1); idle(&mut s, 25); assert!(s.story.relics.is_empty(), "le monde attend pendant la scène (même le carnet)");
    let sc = s.story.scene.clone().expect("une scène"); assert_eq!(sc.line().0, "Maître Aldric"); assert!(sc.shown() > 0 && !sc.complete(), "à moitié écrite après une seconde");
    s.story_next(); assert!(s.story.scene.as_ref().unwrap().complete() && s.story.scene.as_ref().unwrap().i == 0, "Espace finit d'écrire");
    s.story_next(); assert_eq!(s.story.scene.as_ref().unwrap().i, 1, "puis passe à la suivante");
    let lines = read(&mut s); for l in &lines { println!("  {l}"); } assert!(s.story.scene.is_none()); idle(&mut s, 25); assert_eq!(s.story.relics.len(), 1, "le monde repart"); s.story_skip();
    // Le carnet s'ouvre et se ferme.
    s.toggle_book(); assert!(s.story.book); s.toggle_book(); assert!(!s.story.book);
    let (t, p) = s.story_line().unwrap(); println!("{t} — {p}"); assert_eq!(t, format!("Les reliques des Anciens · 1/{NEEDED}"));
    assert_eq!(s.quest_lines()[0].0, t, "la quête principale en tête des tâches");
    // En mode créatif, pas d'histoire.
    let mut c = session(); c.set_creative(true); c.skip_guide(); idle(&mut c, 3); assert!(!c.story.started);
}

#[test]
fn chaque_relique_devoile_une_page_et_l_ombre_s_agite() {
    let mut s = session(); s.skip_guide(); idle(&mut s, 2); s.story_skip(); let xp0 = s.prog.xp;
    assert_eq!(s.story.shadow(), 0);
    for (i, (key, lieu)) in RELICS.iter().take(NEEDED).enumerate() {
        s.add_item(key, 1); idle(&mut s, 25); // le carnet est relu chaque seconde
        let sc = s.story.scene.clone().expect("la scène de la relique"); assert_eq!(sc.relic, Some(*key)); assert_eq!(sc.lines.last().unwrap().1, PAGES[i], "elle finit sur la page du carnet");
        let lines = read(&mut s); println!("{}", lines.join("\n"));
        assert_eq!(s.story.relics.len(), i + 1, "{key} ({lieu:?}) compte"); assert_eq!(relic_of(*lieu), Some(*key));
        assert!(s.notes.iter().any(|n| n.contains(PAGES[i])), "la page {} est lue", i + 1);
        println!("{} : ombre {} · {}", key, s.story.shadow(), s.story_line().unwrap().1);
    }
    assert!(s.prog.xp > xp0, "de l'expérience"); assert_eq!(s.story.shadow(), 2, "les nuits sont plus dangereuses");
    assert_eq!(s.story.pages().len(), NEEDED); assert!(s.story_line().unwrap().1.contains("Faille")); assert!(s.story_pin().is_none());
    assert!(s.politics.news.iter().any(|n| n.1.contains("ombres")), "les villageois en parlent");
    // Une relique déjà obtenue avant (rangée, vendue) compte aussi ; une même relique ne compte qu'une fois.
    s.add_item(RELICS[0].0, 1); idle(&mut s, 25); assert_eq!(s.story.relics.len(), NEEDED); assert!(s.story.scene.is_none(), "pas de scène pour une relique déjà comptée");
    // Tout se garde.
    let t = s.save_text(); let mut l = session(); l.load_text(&t).unwrap(); assert!(l.story.started); assert_eq!(l.story.relics, s.story.relics);
}

#[test]
fn la_boussole_indique_le_prochain_sanctuaire() {
    let g = WorldGen::new(SEED); let near = seek(SEED, 0.5, 0.5, &[]).expect("un sanctuaire à moins de 2,5 km");
    let d = (near.1[0] as f64).hypot(near.1[2] as f64); println!("le plus proche : {:?} à {d:.0} m", near.0); assert!(relic_of(near.0).is_some());
    // Aucun autre sanctuaire à relique plus près.
    for p in g.places_near(0.5, 0.5, d - 1.0) { assert!(relic_of(p.kind).is_none(), "{:?} est plus près", p.kind); }
    // Sa relique en poche, la boussole passe au suivant.
    let key = relic_of(near.0).unwrap(); let next = seek(SEED, 0.5, 0.5, &[key]).unwrap(); assert_ne!(next.0, near.0); println!("puis : {:?}", next.0);
    let mut s = session(); s.skip_guide(); idle(&mut s, 2); s.story_skip(); wait_target(&mut s); assert_eq!(s.story.target.map(|t| t.0), Some(near.0), "la quête l'indique");
    let (at, name) = s.story_pin().unwrap(); println!("{name} en {at:?} · {}", s.story_line().unwrap().1); assert!(name.contains(near.0.name()));
    s.add_item(key, 1); idle(&mut s, 25); s.story_skip(); wait_target(&mut s); assert_eq!(s.story.target.map(|t| t.0), Some(next.0), "puis le suivant");
}
