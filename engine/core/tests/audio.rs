use alw_core::audio::*;
fn bank() -> Bank { Bank::parse(include_bytes!("../../game/assets/bank.bin")).expect("banque") }
fn stat(b: &[f32]) -> (f32, f32, f32) { let (mut s, mut p, mut j) = (0f32, 0f32, 0f32); for k in 0..b.len() { s += b[k] * b[k]; p = p.max(b[k].abs()); if k >= 2 { j = j.max((b[k] - b[k - 2]).abs()); } } ((s / b.len() as f32).sqrt(), p, j) }
#[test]
fn banque_complete() {
    let b = bank(); println!("{} familles de sons", b.set_count());
    for (n, m) in SOUNDS.iter() { for l in m.step.iter().chain(m.hit).chain(m.brk).chain(m.put) { assert!(b.has(l.set), "{n} : {}", l.set); } }
    for t in TOOLS.iter() { if let Some(l) = t.2 { assert!(b.has(l.set), "{}", l.set); } }
    for s in ["blade", "whoosh", "puff", "snort", "hurt", "splash", "soft"] { assert!(b.has(s), "{s}"); }
    let _ = sound_of("oak_log_x"); assert_eq!(sound_of("oak_log_x").m, "wood");
}
#[test]
fn humeurs() {
    let base = Situation { food: 100.0, water: 100.0, ..Default::default() };
    assert_eq!(pick_mood(base), Mood::Calme); assert_eq!(pick_mood(Situation { night: true, ..base }), Mood::Nuit); assert_eq!(pick_mood(Situation { building: true, night: true, ..base }), Mood::Construction);
    assert_eq!(pick_mood(Situation { underground: true, building: true, ..base }), Mood::Suspense); assert_eq!(pick_mood(Situation { hurt: true, underground: true, ..base }), Mood::Danger); assert_eq!(pick_mood(Situation { food: 10.0, ..base }), Mood::Calme, "la faim ne change pas la musique");
    assert_eq!(pick_mood(Situation { aetheria: true, night: true, ..base }), Mood::Celeste); assert_eq!(pick_mood(Situation { aetheria: true, hurt: true, ..base }), Mood::Danger);
}
#[test]
fn signal_de_chaque_famille() {
    let sr = 48000.0; let render = |f: &dyn Fn(&SoundScape), secs: f32, mood: Option<Mood>| { let (mut m, tx) = Mixer::new(sr, bank()); let mut s = SoundScape::new(Some(tx)); s.ear = [0.0; 3]; s.volumes(0.7, 0.7, if mood.is_some() { 0.5 } else { 0.0 }); s.force(mood); s.mood(Mood::Calme); s.yaw = 0.0; f(&s); let mut o = vec![0f32; (secs * sr) as usize * 2]; m.render(&mut o); (o, m.voices()) };
    let (o, _) = render(&|s| s.break_block("stone", Some("pickaxe")), 0.6, None); let a = stat(&o); println!("pierre {a:?}"); assert!(a.1 > 0.02 && a.1 < 0.9);
    let (o, _) = render(&|s| s.env(0.42, 0.0, false, false, None, None, 0.0), 1.0, None); assert!(stat(&o).1 < 1e-4, "ciel clair : aucun vent");
    let (o, _) = render(&|s| s.env(1.0, 1.0, false, false, None, None, 0.0), 4.0, None); let r = stat(&o[96000..]); println!("pluie {r:?}"); assert!(r.0 > 0.01 && r.1 < 0.8);
    let (o, _) = render(&|s| s.env(0.42, 0.0, false, false, None, Some([6.0, 0.0, 0.0]), 0.0), 4.0, None); let c = stat(&o[96000..]); let (o2, _) = render(&|s| s.env(0.42, 0.0, false, false, Some([6.0, 0.0, 0.0]), None, 0.0), 4.0, None); let f = stat(&o2[96000..]); println!("chute {c:?}, ruisseau {f:?}"); assert!(c.0 > f.0 && f.0 > 0.0005);
    for m in [Mood::Calme, Mood::Nuit, Mood::Construction, Mood::Suspense, Mood::Danger, Mood::Legende, Mood::Ombre, Mood::Fin, Mood::Celeste] { let (o, v) = render(&|_| {}, 14.0, Some(m)); let a = stat(&o); println!("{m:?} {a:?}, {v} voix"); assert!(a.0 > 0.001, "{m:?} sonne"); assert!(a.1 < 0.95, "{m:?} sans saturer"); }
}

/// La musique d'ambiance ne joue pas tout le temps : rien avant une vingtaine de secondes, un morceau, puis deux minutes
/// au moins de silence ; changer d'ambiance n'interrompt pas un morceau ; le danger commence tout de suite et, passé,
/// laisse un silence. Chaque ambiance a plusieurs styles, et la mélodie avance surtout par degrés.
#[test]
fn la_musique_respire() {
    use alw_core::musique::{nombre_de_styles, Compositeur, Inst};
    for m in [Mood::Calme, Mood::Nuit, Mood::Construction, Mood::Suspense, Mood::Danger, Mood::Celeste] { assert!(nombre_de_styles(m) >= 3, "{m:?}"); }
    // la mélodie : des pas plus que des sauts, une fin sur la tonique (sa dernière note, au bout du morceau)
    let mut c = Compositeur::new(12345); let (mut pas, mut sauts) = (0, 0);
    for _ in 0..30 { let (ev, fin) = c.morceau(Mood::Calme, 0.0); assert!(fin > 30.0 && fin < 150.0, "{fin}");
        let chant: Vec<f32> = ev.iter().filter(|e| (e.pan - 0.15).abs() < 1e-3 && e.inst != Inst::Timbale).map(|e| 12.0 * (e.f[0] / 440.0).log2()).collect(); assert!(chant.len() > 5);
        for w in chant.windows(2) { if (w[1] - w[0]).abs() <= 2.5 { pas += 1; } else if (w[1] - w[0]).abs() > 5.5 { sauts += 1; } } }
    println!("{pas} pas, {sauts} grands sauts"); assert!(pas > sauts * 4, "{pas} pas, {sauts} sauts");
    // le temps : rendu bloc par bloc ; « joue » si la musique fait du bruit dans la seconde
    let (mut mx, tx) = Mixer::new(48000.0, bank()); let s = SoundScape::new(Some(tx)); s.volumes(0.7, 0.0, 0.5); s.mood(Mood::Calme);
    let sec = |mx: &mut Mixer| { let mut o = vec![0f32; 96000]; mx.render(&mut o); o.iter().map(|x| x * x).sum::<f32>() / 96000.0 > 1e-8 };
    for i in 0..18 { assert!(!sec(&mut mx), "rien à {i} s"); }
    let mut debut = None; for i in 18..70 { if sec(&mut mx) { debut = Some(i); break; } } let d = debut.expect("un premier morceau dans la minute"); println!("premier morceau à {d} s");
    s.mood(Mood::Nuit); // la nuit tombe : le morceau continue
    let mut fin = d; for i in d..d + 200 { if sec(&mut mx) { fin = i; } else if i > fin + 8 { break; } } assert!(mx.mood().is_none() || fin - d > 20, "le morceau a joué jusqu'au bout ({} s)", fin - d);
    println!("morceau de {} s, puis silence ; le prochain dans {:.0} s", fin - d, mx.prochain()); assert!(mx.prochain() > 100.0);
    for _ in 0..60 { assert!(!sec(&mut mx), "le silence"); }
    // un coup reçu : le danger tout de suite ; puis le calme revenu, il s'efface et laisse un silence
    s.mood(Mood::Danger); let mut ok = false; for _ in 0..3 { if sec(&mut mx) { ok = true; } } assert!(ok && mx.mood() == Some(Mood::Danger), "le danger joue tout de suite");
    s.mood(Mood::Calme); for _ in 0..10 { sec(&mut mx); } assert!(mx.mood().is_none() && mx.prochain() > 25.0, "après le danger, un silence ({:?}, {:.0})", mx.mood(), mx.prochain());
}
