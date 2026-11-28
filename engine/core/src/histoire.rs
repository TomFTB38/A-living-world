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
}
/// Lettres écrites par seconde dans les scènes.
pub const CPS: f64 = 40.0;
/// Une scène de l'histoire : des répliques (qui parle, ce qu'il dit) qui s'écrivent lettre à lettre ; une relique à montrer.
#[derive(Debug, Clone)]
pub struct Scene { pub title: String, pub lines: Vec<(&'static str, String)>, pub i: usize, /** depuis le début de la réplique */ pub t: f64, /** depuis le début de la scène */ pub age: f64, pub relic: Option<&'static str> }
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
    Scene { title: "Le carnet de maître Aldric".into(), i: 0, t: 0.0, age: 0.0, relic: None, lines: vec![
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
    Scene { title: format!("Relique des Anciens · {}/{NEEDED}", n.min(NEEDED)), lines, i: 0, t: 0.0, age: 0.0, relic: Some(key) }
}
impl Story {
    /// Ce que l'Ombre ajoute au danger des nuits : rien avant la deuxième relique, puis un cran, puis deux.
    pub fn shadow(&self) -> i32 { match self.relics.len() { 0 | 1 => 0, 2 | 3 => 1, _ => 2 } }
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
        if n == NEEDED { self.notes.push("Les reliques pointent vers la Faille. (La suite de l'histoire arrive avec la prochaine étape.)".into()); }
        // La scène (sauf si une autre est en cours : celle-ci attendra la relique suivante... on ne perd que l'animation).
        if self.story.scene.is_none() { self.story.scene = Some(relic_scene(n, key, name)); }
        self.story.target = None; self.story.seek_t = 0.0;
    }
    /// Une scène en cours fait avancer son horloge et arrête le monde : rend vrai si c'est le cas.
    pub(crate) fn story_scene_tick(&mut self, dt: f64) -> bool {
        let Some(sc) = &mut self.story.scene else { return false }; sc.t += dt; sc.age += dt; true
    }
    /// Espace, Entrée ou clic : finit d'écrire la réplique, sinon passe à la suivante (et termine la scène après la dernière).
    pub fn story_next(&mut self) {
        let Some(sc) = &mut self.story.scene else { return };
        if !sc.complete() { sc.t = 1e6; return; }
        sc.i += 1; sc.t = 0.0; if sc.i >= sc.lines.len() { self.story.scene = None; }
    }
    /// Échap : passe la scène.
    pub fn story_skip(&mut self) { self.story.scene = None; }
    /// Ouvre ou ferme le carnet (touche L).
    pub fn toggle_book(&mut self) { if !self.story.started { self.notes.push("Pas encore de carnet".into()); return; } self.story.book = !self.story.book; self.story.book_at = self.elapsed; }
    /// La quête principale, pour le panneau des tâches : (titre, où en est-on).
    pub fn story_line(&self) -> Option<(String, String)> {
        if !self.story.started { return None; } let n = self.story.relics.len().min(NEEDED);
        let next = if n >= NEEDED { "Les reliques pointent vers la Faille".to_string() }
            else if let Some((l, c)) = self.story.target { let p = self.player.p; format!("Le plus proche : {} · {:.0} m", l.name(), (c[0] as f64 + 0.5 - p[0]).hypot(c[2] as f64 + 0.5 - p[2])) }
            else { "Cherchez les sanctuaires des Anciens (les donjons)".to_string() };
        Some((format!("Les reliques des Anciens · {n}/{NEEDED}"), next))
    }
    /// Le sanctuaire à indiquer sur la boussole : (position, nom).
    pub fn story_pin(&self) -> Option<([f64; 2], String)> {
        if !self.story.started || self.story.relics.len() >= NEEDED { return None; }
        self.story.target.map(|(l, c)| ([c[0] as f64 + 0.5, c[2] as f64 + 0.5], format!("Relique · {}", l.name())))
    }
    pub(crate) fn story_save(&self) -> String {
        if !self.story.started { return String::new(); } format!("histoire 1 {}\n", self.story.relics.join(" "))
    }
    pub(crate) fn story_load(&mut self, a: &[&str]) {
        self.story.started = a.first() == Some(&"1");
        self.story.relics = a.iter().skip(1).filter_map(|k| RELICS.iter().find(|r| r.0 == *k).map(|r| r.0)).collect();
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
