//! L'histoire : les Anciens, leurs sanctuaires, et ce qu'ils ont enfermé.
//!
//! Un secret et un mal. Les donjons du monde sont les sanctuaires d'un peuple disparu, les Anciens ; chacun garde une
//! relique. On les découvre par le carnet de maître Aldric, un cartographe parti sur leurs traces et jamais revenu. Chaque
//! relique rapportée dévoile une page de leur secret : les Anciens ont enfermé sous le monde l'Ombre, le Dévoreur de
//! lumière ; leurs gardiens étaient des Anciens liés à leurs reliques ; en les prenant, on affaiblit le sceau, et l'Ombre
//! s'agite (les nuits deviennent plus dangereuses) ; cinq reliques réunies montrent la Faille où tout se joue.
//!
//! La quête principale commence quand les premiers pas sont faits (pas en mode créatif). Elle indique, à la boussole, le
//! sanctuaire le plus proche dont on n'a pas encore la relique (cherché en arrière-plan, sans figer le jeu). Ce qu'on a
//! déjà obtenu compte (une partie commencée avant garde ses reliques). Vérifié par `tests/histoire.rs`.
use crate::session::Session;
use crate::sites::Lieu;
use std::sync::mpsc::{channel, Receiver};

/// Combien de reliques pour voir la Faille.
pub const NEEDED: usize = 5;
/// Les reliques des Anciens : l'objet, et le sanctuaire qui le garde.
pub const RELICS: [(&str, Lieu); 14] = [
    ("idole_engloutie", Lieu::Sanctuaire), ("couronne_noyee", Lieu::Grotte), ("disque_solaire", Lieu::Soleil), ("sceptre_des_rois", Lieu::Catacombes),
    ("marteau_forge", Lieu::Forge), ("coeur_glace", Lieu::Glace), ("coeur_horloge", Lieu::Horloge), ("astrolabe", Lieu::Observatoire),
    ("graine_mere", Lieu::Serre), ("boussole_capitaine", Lieu::Epave), ("pierre_coeur", Lieu::Mine), ("couronne_laurier", Lieu::Arene),
    ("masque_funeraire", Lieu::Tombeau), ("orbe_arcanes", Lieu::Archimage),
];
/// Le carnet de maître Aldric : ce qu'on lit au départ.
pub const PROLOGUE: &str = "Le carnet de maître Aldric, cartographe : « Les Anciens n'ont pas disparu sans raison. Chacun de leurs sanctuaires garde une relique, et un gardien. Réunis-en cinq, et tu sauras ce qu'ils ont enfermé sous nos pieds. Moi, je n'ai pas eu le temps. »";
/// Les pages du secret, une par relique rapportée.
pub const PAGES: [&str; NEEDED] = [
    "Les Anciens bâtissaient pour veiller, non pour vivre : chaque sanctuaire est une serrure, et sa relique en est la clé.",
    "Sous le monde dort l'Ombre, que les Anciens appelaient le Dévoreur de lumière. Elle boit le soleil de tout ce qu'elle touche.",
    "Le secret des Anciens : ils n'ont pas disparu. Pour tenir l'Ombre enfermée, ils ont lié leurs âmes à leurs reliques. Les gardiens que vous avez vaincus étaient des Anciens.",
    "Chaque relique prise affaiblit le sceau. L'Ombre s'agite : la nuit, ses créatures sont plus nombreuses et plus fortes. Seules les reliques réunies pourront forger un sceau nouveau.",
    "Les cinq reliques s'éveillent ensemble et pointent toutes vers le même lieu : la Faille, où les Anciens ont enfermé l'Ombre. C'est là que tout se jouera.",
];

/// Où en est l'histoire.
#[derive(Default, Debug)]
pub struct Story {
    /// la quête principale a commencé (le carnet a été lu)
    pub started: bool,
    /// les reliques rapportées, dans l'ordre
    pub relics: Vec<&'static str>,
    /// le sanctuaire le plus proche dont on n'a pas la relique : son genre et son centre
    pub target: Option<(Lieu, [i32; 3])>,
    seek: Option<Receiver<Option<(Lieu, [i32; 3])>>>, seek_from: [f64; 2], seek_t: f64, check_t: f64,
    /// la scène en cours (le monde s'arrête pendant ce temps)
    pub scene: Option<Scene>,
    /// le carnet est ouvert (touche L), et depuis quand (`Session::elapsed`, pour son animation)
    pub book: bool, pub book_at: f64,
    /// la Faille : son centre (le dessus du sol), si les cinq reliques l'ont montrée ; creusée ou pas encore
    pub faille: Option<[i32; 3]>, pub built: bool,
    /// l'Ombre est vaincue : le sceau est refermé, l'histoire est finie et le monde reste ouvert
    pub ended: bool,
    /// le générique de fin : depuis quand il défile (le monde attend)
    pub credits: Option<f64>,
    /// la musique imposée par l'histoire (scène, combat final, fin), pour ne la demander qu'une fois
    music: Option<Option<crate::audio::Mood>>,
}
/// Lettres écrites par seconde dans les scènes.
pub const CPS: f64 = 40.0;
/// Une scène de l'histoire : des répliques (qui parle, ce qu'il dit) qui s'écrivent lettre à lettre ; une relique à montrer.
#[derive(Debug, Clone)]
pub struct Scene { pub title: String, pub lines: Vec<(&'static str, String)>, pub i: usize, /** depuis le début de la réplique */ pub t: f64, /** depuis le début de la scène */ pub age: f64, pub relic: Option<&'static str>, /** la scène de la fin : le générique suit */ pub last: bool }
impl Scene {
    /// La réplique en cours.
    pub fn line(&self) -> &(&'static str, String) { &self.lines[self.i.min(self.lines.len() - 1)] }
    /// Combien de lettres en sont écrites.
    pub fn shown(&self) -> usize { (self.t * CPS) as usize }
    pub fn complete(&self) -> bool { self.shown() >= self.line().1.chars().count() }
}
/// La scène du carnet, au début.
fn prologue() -> Scene {
    let a = "Maître Aldric";
    Scene { title: "Le carnet de maître Aldric".into(), i: 0, t: 0.0, age: 0.0, relic: None, last: false, lines: vec![
        (a, "Si tu lis ces lignes, c'est que mon carnet a trouvé meilleur marcheur que moi.".into()),
        (a, "Les Anciens n'ont pas disparu sans raison. Leurs sanctuaires sont partout : sous les lacs, dans les sables, au cœur des montagnes.".into()),
        (a, "Chacun garde une relique, et un gardien. Réunis-en cinq, et tu sauras ce qu'ils ont enfermé sous nos pieds.".into()),
        (a, "Moi, je n'ai pas eu le temps. Ma boussole t'indiquera le sanctuaire le plus proche. Et méfie-toi des nuits.".into()),
    ] }
}
/// La scène d'une relique : l'esprit de l'Ancien qui la gardait parle, puis une page du carnet s'éclaire.
fn relic_scene(n: usize, key: &'static str, name: &str) -> Scene {
    let e = "L'esprit de l'Ancien"; let c = "Le carnet";
    let lines: Vec<(&'static str, String)> = match n {
        1 => vec![(e, format!("Tu as vaincu le gardien... et tu tiens {name}. Il y a si longtemps que personne n'était venu.")), (e, "Nous bâtissions pour veiller, non pour vivre. Chaque sanctuaire est une serrure ; sa relique en est la clé.".into())],
        2 => vec![(e, format!("Encore une clé tirée de sa serrure : {name}. Sens-tu ce froid qui monte du sol ?")), (e, "Sous le monde dort l'Ombre, le Dévoreur de lumière. Elle boit le soleil de tout ce qu'elle touche.".into())],
        3 => vec![(e, "Tu te demandes ce que nous sommes devenus ? Regarde le gardien que tu viens d'abattre.".into()), (e, "Nous avons lié nos âmes à nos reliques pour tenir l'Ombre enfermée. Chaque gardien était l'un de nous.".into())],
        4 => vec![(e, format!("{name}... Le sceau faiblit à chaque relique que tu prends. L'Ombre s'agite ; ses créatures envahiront tes nuits.")), (e, "Ne t'arrête pas. Seules les reliques réunies pourront forger un sceau nouveau.".into())],
        5 => vec![(e, "Cinq clés... Elles s'éveillent ensemble, et toutes regardent vers le même lieu.".into()), (e, "La Faille. C'est là que nous avons enfermé l'Ombre. C'est là que tout se jouera.".into())],
        _ => vec![(e, format!("{name} : une relique de plus. L'Ombre gronde, mais la Faille t'attend."))],
    };
    let mut lines = lines; if n <= NEEDED { lines.push((c, PAGES[n - 1].to_string())); }
    Scene { title: format!("Relique des Anciens · {}/{NEEDED}", n.min(NEEDED)), lines, i: 0, t: 0.0, age: 0.0, relic: Some(key), last: false }
}
/// La scène de la fin : l'Ombre vaincue, l'esprit de l'Ancien forge le sceau neuf avec les reliques ; maître Aldric, que
/// l'Ombre tenait prisonnier au fond de la Faille, est libre.
fn ending() -> Scene {
    let (e, a) = ("L'esprit de l'Ancien", "Maître Aldric");
    Scene { title: "La Faille".into(), i: 0, t: 0.0, age: 0.0, relic: Some("coeur_ombre"), last: true, lines: vec![
        (e, "C'est fini. L'Ombre se dissout, et ton cœur bat encore. Aucun de nous n'avait réussi cela.".into()),
        (e, "Pose les reliques sur les socles. Nous allons forger un sceau neuf, qui ne demandera plus nos âmes.".into()),
        (a, "Eh bien... Mon carnet a fait du chemin sans moi. L'Ombre me tenait ici depuis des années, entre deux souffles.".into()),
        (a, "Tu as lu toutes mes pages, et tu en as écrit la dernière. Le monde est à toi, maintenant : va voir ce qu'il y a derrière la prochaine montagne.".into()),
        (e, "Les Anciens peuvent dormir. Merci, Gardien du sceau.".into()),
    ] }
}
/// Le générique : ce qui défile après la fin.
pub const CREDITS: [&str; 16] = ["A Living World", "", "Une histoire de reliques, d'Anciens et d'Ombre", "", "Idée et direction", "Tom", "", "Moteur, monde et histoire", "Tom, avec Claude", "", "Merci d'avoir joué.", "", "Le monde continue :", "explorez, bâtissez, faites vivre les villages.", "", "Fin"];
/// Durée du générique, en secondes.
pub const CREDITS_TIME: f64 = 28.0;
impl Story {
    /// Ce que l'Ombre ajoute au danger des nuits : rien avant la deuxième relique, puis un cran, puis deux.
    pub fn shadow(&self) -> i32 { if self.ended { return 0; } match self.relics.len() { 0 | 1 => 0, 2 | 3 => 1, _ => 2 } }
    /// Les pages du secret déjà lues.
    pub fn pages(&self) -> &[&'static str] { &PAGES[..self.relics.len().min(NEEDED)] }
}
/// La relique que garde un sanctuaire, s'il en garde une.
pub fn relic_of(l: Lieu) -> Option<&'static str> { RELICS.iter().find(|r| r.1 == l).map(|r| r.0) }

impl Session {
    /// Chaque image : commence l'histoire quand il le faut, repère les reliques obtenues, cherche le prochain sanctuaire.
    pub(crate) fn story_tick(&mut self, dt: f64) {
        if self.creative || self.gen.flat { return; }
        if !self.story.started {
            if self.guide < crate::guide::STEP_COUNT { return; }
            self.story.started = true; self.dirty = true;
            self.notes.push("Dans votre sac, un vieux carnet : celui de maître Aldric, le cartographe disparu (L pour l'ouvrir)".into()); self.story.scene = Some(prologue());
            self.notes.push("Quête principale : les reliques des Anciens".into());
        }
        // Les reliques : tout objet déjà obtenu compte, même rangé ou vendu depuis.
        self.story.check_t -= dt;
        if self.story.check_t <= 0.0 {
            self.story.check_t = 1.0;
            for (key, _) in RELICS { if self.seen.contains(key) && !self.story.relics.contains(&key) { self.relic_found(key); } }
        }
        // La Faille : creusée quand on s'en approche (le monde doit y être chargé) ; l'Ombre vaincue, la fin.
        self.story_music();
        if let (Some(o), false) = (self.story.faille, self.story.built) {
            let near = (self.player.p[0] - o[0] as f64).hypot(self.player.p[2] - o[2] as f64) < 110.0;
            let r = crate::faille::PLAZA as i32 + 1; let loaded = [(-r, -r), (r, -r), (-r, r), (r, r), (0, 0)].iter().all(|(dx, dz)| crate::player::Voxels::get(&self.world, o[0] + dx, o[1], o[2] + dz).is_some());
            if near && loaded { self.build_faille(o); self.story.built = true; self.notes.push("La terre s'ouvre devant vous : la Faille".into()); }
        }
        if !self.story.ended && self.faille_guard() == Some(2) {
            self.story.ended = true; self.dirty = true; self.earn(crate::niveaux::XP_PLACE * 6.0, "l'Ombre vaincue"); self.story.book = false;
            self.story.scene = Some(ending()); self.notes.push("L'Ombre est vaincue".into());
        }
        // Le prochain sanctuaire : cherché à part (les lieux coûtent à calculer), revu quand on s'est éloigné ou qu'on a la relique.
        if let Some(rx) = &self.story.seek { if let Ok(t) = rx.try_recv() { self.story.target = t; self.story.seek = None; } }
        if let Some((l, _)) = self.story.target { if relic_of(l).is_some_and(|k| self.story.relics.contains(&k)) { self.story.target = None; } }
        self.story.seek_t -= dt; let p = self.player.p;
        let moved = (p[0] - self.story.seek_from[0]).hypot(p[2] - self.story.seek_from[1]) > 400.0;
        if self.story.seek.is_none() && self.story.relics.len() < NEEDED && (self.story.target.is_none() || moved) && self.story.seek_t <= 0.0 {
            self.story.seek_t = 30.0; self.story.seek_from = [p[0], p[2]];
            let (seed, have) = (self.gen.seed, self.story.relics.clone()); let (tx, rx) = channel(); self.story.seek = Some(rx);
            std::thread::spawn(move || { let _ = tx.send(seek(seed, p[0], p[2], &have)); });
        }
    }
    /// Une relique rapportée : une page du secret, de l'expérience, et l'Ombre qui s'agite.
    fn relic_found(&mut self, key: &'static str) {
        self.story.relics.push(key); self.dirty = true; let n = self.story.relics.len(); let name = crate::data::def(key).map_or(key, |d| d.label);
        self.notes.push(format!("Relique des Anciens : {name} ({}/{NEEDED})", n.min(NEEDED)));
        if n <= NEEDED { self.notes.push(format!("Le carnet s'éclaire d'une page : {}", PAGES[n - 1])); self.earn(crate::niveaux::XP_PLACE * 2.0, "relique des Anciens"); }
        if n == 2 { self.politics.news.push(((self.hours / 24.0).floor() as i64, "Les villageois parlent d'ombres qui rôdent la nuit, plus nombreuses qu'avant".into())); }
        if n == NEEDED && self.story.faille.is_none() { self.story.faille = self.faille_spot(); self.notes.push(match self.story.faille { Some(_) => "Les reliques pointent vers la Faille : elle est indiquée à la boussole".into(), None => "Les reliques tremblent, mais ne trouvent pas la Faille : éloignez-vous de l'eau et des villages".into() }); }
        // La scène (sauf si une autre est en cours : celle-ci attendra la relique suivante... on ne perd que l'animation).
        if self.story.scene.is_none() { self.story.scene = Some(relic_scene(n, key, name)); }
        self.story.target = None; self.story.seek_t = 0.0;
    }
    /// Une scène en cours fait avancer son horloge et arrête le monde : rend vrai si c'est le cas.
    pub(crate) fn story_scene_tick(&mut self, dt: f64) -> bool {
        self.story_music();
        if let Some(c) = &mut self.story.credits { *c += dt; if *c >= CREDITS_TIME { self.story_credits_end(); } return true; }
        let Some(sc) = &mut self.story.scene else { return false }; sc.t += dt; sc.age += dt; true
    }
    /// La musique que veut l'histoire : la légende pendant les scènes, le combat contre l'Ombre, la fin et le générique.
    fn story_music(&mut self) {
        use crate::audio::Mood;
        let want = if self.story.credits.is_some() || self.story.scene.as_ref().is_some_and(|s| s.last) { Some(Mood::Fin) } else if self.story.scene.is_some() { Some(Mood::Legende) } else if self.faille_guard() == Some(1) { Some(Mood::Ombre) } else { None };
        if self.story.music != Some(want) { self.story.music = Some(want); self.sound.force(want); }
    }
    /// Le générique fini (ou passé) : le monde reste ouvert.
    fn story_credits_end(&mut self) {
        self.story.credits = None; self.dirty = true;
        self.notes.push("Vous êtes « Gardien du sceau ». Le monde continue : les nuits redeviennent calmes, les villages vivent, tout reste à explorer".into());
    }
    /// Espace, Entrée ou clic : finit d'écrire la réplique, sinon passe à la suivante (et termine la scène après la dernière).
    pub fn story_next(&mut self) {
        let Some(sc) = &mut self.story.scene else { return };
        if !sc.complete() { sc.t = 1e6; return; }
        sc.i += 1; sc.t = 0.0; if sc.i >= sc.lines.len() { self.story_skip(); }
    }
    /// Échap : passe la scène (après celle de la fin, le générique ; Échap pendant le générique le termine).
    pub fn story_skip(&mut self) {
        if self.story.credits.is_some() { self.story_credits_end(); return; }
        if self.story.scene.take().is_some_and(|s| s.last) { self.story.credits = Some(0.0); }
    }
    /// Ouvre ou ferme le carnet (touche L).
    pub fn toggle_book(&mut self) { if !self.story.started { self.notes.push("Pas encore de carnet".into()); return; } self.story.book = !self.story.book; self.story.book_at = self.elapsed; }
    /// La quête principale, pour le panneau des tâches : (titre, où en est-on).
    pub fn story_line(&self) -> Option<(String, String)> {
        if !self.story.started { return None; } let n = self.story.relics.len().min(NEEDED);
        if self.story.ended { return Some(("Gardien du sceau".into(), "Le monde est à vous".into())); }
        let next = if n >= NEEDED { match self.story.faille { Some(o) => { let p = self.player.p; format!("La Faille · {:.0} m", (o[0] as f64 + 0.5 - p[0]).hypot(o[2] as f64 + 0.5 - p[2])) } None => "Les reliques pointent vers la Faille".to_string() } }
            else if let Some((l, c)) = self.story.target { let p = self.player.p; format!("Le plus proche : {} · {:.0} m", l.name(), (c[0] as f64 + 0.5 - p[0]).hypot(c[2] as f64 + 0.5 - p[2])) }
            else { "Cherchez les sanctuaires des Anciens (les donjons)".to_string() };
        Some((format!("Les reliques des Anciens · {n}/{NEEDED}"), next))
    }
    /// Le sanctuaire à indiquer sur la boussole : (position, nom).
    pub fn story_pin(&self) -> Option<([f64; 2], String)> {
        if !self.story.started || self.story.ended { return None; }
        if self.story.relics.len() >= NEEDED { return self.story.faille.map(|o| ([o[0] as f64 + 0.5, o[2] as f64 + 0.5], "La Faille".to_string())); }
        self.story.target.map(|(l, c)| ([c[0] as f64 + 0.5, c[2] as f64 + 0.5], format!("Relique · {}", l.name())))
    }
    pub(crate) fn story_save(&self) -> String {
        if !self.story.started { return String::new(); }
        let f = self.story.faille.map_or("-".to_string(), |o| format!("{}:{}:{}", o[0], o[1], o[2]));
        format!("histoire 2 {f} {} {} {}\n", self.story.built as u8, self.story.ended as u8, self.story.relics.join(" "))
    }
    pub(crate) fn story_load(&mut self, a: &[&str]) {
        // « 1 reliques… » (avant la Faille), « 2 faille construite finie reliques… »
        let v2 = a.first() == Some(&"2"); self.story.started = v2 || a.first() == Some(&"1"); let mut rest = &a[a.len().min(1)..];
        if v2 && rest.len() >= 3 { let c: Vec<i32> = rest[0].split(':').filter_map(|x| x.parse().ok()).collect(); self.story.faille = (c.len() == 3).then(|| [c[0], c[1], c[2]]); self.story.built = rest[1] == "1"; self.story.ended = rest[2] == "1"; rest = &rest[3..]; }
        self.story.relics = rest.iter().filter_map(|k| RELICS.iter().find(|r| r.0 == *k).map(|r| r.0)).collect();
    }
}

impl Session {
    /// Où s'ouvrira la Faille : à cinq ou sept cents pas, sur la terre ferme, plutôt à plat, loin des villages.
    pub fn faille_spot(&self) -> Option<[i32; 3]> {
        let p = self.player.p; let g = &self.gen;
        for d in [520.0, 620.0, 720.0, 420.0, 900.0] { for k in 0..16 { let a = k as f64 * std::f64::consts::TAU / 16.0 + 0.4; let (x, z) = (p[0] + a.sin() * d, p[2] + a.cos() * d);
            let c = g.column(x, z); if c.water != 0.0 || c.h < crate::gen::SEA + 3.0 || c.h > 120.0 { continue; }
            if [(18.0, 0.0), (-18.0, 0.0), (0.0, 18.0), (0.0, -18.0)].iter().any(|(dx, dz)| { let n = g.column(x + dx, z + dz); n.water != 0.0 || (n.h - c.h).abs() > 7.0 }) { continue; }
            if !g.villages_near(x, z, 220.0).is_empty() || !g.places_near(x, z, 60.0).is_empty() { continue; }
            return Some([x.floor() as i32, c.h.ceil() as i32 - 1, z.floor() as i32]); } }
        None
    }
    /// Les personnages des scènes, devant la caméra : maître Aldric, l'esprit de l'Ancien (selon qui parle) ; pendant une scène,
    /// la main du joueur se range.
    pub(crate) fn story_draws(&self, md: &crate::actors::Models, o: &mut Vec<crate::actors::Draw>) {
        use crate::view::{mul, trs};
        let Some(sc) = &self.story.scene else { return }; o.retain(|d| !d.view);
        let who = sc.lines[..=sc.i.min(sc.lines.len() - 1)].iter().rev().find(|l| l.0 != "Le carnet").map_or("Maître Aldric", |l| l.0);
        let (e, yaw) = (self.eye, self.player.yaw); let (fx, fz) = (yaw.sin(), yaw.cos()); let t = self.elapsed; let talk = if sc.complete() { 0.25 } else { 1.0 };
        let enter = (sc.age / 0.8).min(1.0); let d = 3.4 + 0.6 * (1.0 - enter);
        let put = |o: &mut Vec<crate::actors::Draw>, n: &str, m: crate::view::M4| o.push(crate::actors::Draw { m, r: md.part(n), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 });
        let place = |side: f64, d: f64| { let (x, z) = (e[0] + fx * d + fz * side, e[2] + fz * d - fx * side); let face = (e[0] - x).atan2(e[2] - z); (x, z, face) };
        let feet = self.player.p[1];
        let aldric = |o: &mut Vec<crate::actors::Draw>, side: f64, gest: f64| { let (x, z, face) = place(side, d); let base = trs(x, feet, z, face, 0.0, 1.0);
            put(o, "aldBody", base); put(o, "aldHead", mul(&base, &trs(0.0, 1.46, 0.0, 0.15 * (t * 0.5).sin(), -0.08 + 0.05 * (t * 1.3).sin() * gest, 1.0)));
            let ra = mul(&base, &trs(-0.27, 1.38, 0.0, 0.0, -0.3 - 0.5 * gest * (0.5 + 0.5 * (t * 3.0).sin()), 1.0)); put(o, "aldArm", ra);
            let la = mul(&base, &trs(0.27, 1.38, 0.0, 0.0, -0.25, 1.0)); put(o, "aldArm", la); put(o, "aldStaff", mul(&la, &trs(0.0, -0.64, 0.05, 0.0, 0.25, 1.0))); };
        let spirit = |o: &mut Vec<crate::actors::Draw>, side: f64, gest: f64| { let (x, z, face) = place(side, d + 0.6); let base = trs(x, feet + 0.35 + 0.12 * (t * 1.1).sin() + 1.5 * (1.0 - enter), z, face, 0.0, 1.15);
            put(o, "spiBody", base); put(o, "spiHead", mul(&base, &trs(0.0, 1.6, 0.02, 0.1 * (t * 0.4).sin(), -0.05, 1.0)));
            for sx in [-1.0f64, 1.0] { put(o, "spiArm", mul(&base, &mul(&trs(sx * 0.27, 1.45, 0.0, 0.0, -0.4 - 0.9 * gest * (0.5 + 0.5 * (t * 2.0 + sx).sin()), 1.0), &crate::view::roll_z(sx * 0.35)))); } };
        if sc.last { spirit(o, -1.1, if who == "L'esprit de l'Ancien" { talk } else { 0.0 }); aldric(o, 1.0, if who == "Maître Aldric" { talk } else { 0.0 }); }
        else if who == "Maître Aldric" { aldric(o, 0.0, talk); } else { spirit(o, 0.0, talk); }
    }
}

/// Le sanctuaire le plus proche dont on n'a pas la relique : d'abord à 1 200 pas, puis à 2 500.
pub fn seek(seed: i32, x: f64, z: f64, have: &[&str]) -> Option<(Lieu, [i32; 3])> {
    let g = crate::gen::WorldGen::new(seed);
    for r in [1200.0, 2500.0] {
        if let Some(p) = g.places_near(x, z, r).into_iter().find(|p| relic_of(p.kind).is_some_and(|k| !have.contains(&k))) { return Some((p.kind, [p.x, p.y, p.z])); }
    }
    None
}
