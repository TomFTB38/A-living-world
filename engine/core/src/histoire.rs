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
            self.notes.push("Dans votre sac, un vieux carnet : celui de maître Aldric, le cartographe disparu (J pour le relire)".into());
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
        self.story.target = None; self.story.seek_t = 0.0;
    }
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
