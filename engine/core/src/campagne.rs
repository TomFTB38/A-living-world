//! La campagne principale, « L'Héritage des Oubliés », jouée : l'état du récit (quêtes, objectifs, drapeaux, relations, codex,
//! scènes vues), le moteur de dialogues ramifiés, le moteur de cinématiques (plans de caméra, fondus, éclair, séisme,
//! vision), Eldran dans le monde, la première ruine, le journal (touche L) et la sauvegarde. Tout le texte vient de
//! `data/campagne.txt` (lu par `recit.rs`).
//!
//! Le déroulé : on joue normalement ; une fois les premiers pas faits, à la première nuit (ou au bout d'un quart d'heure),
//! **le présage** : un trait de lumière, la terre tremble, les bêtes fuient, des créatures surgissent, les villages en parlent,
//! et la rumeur nomme Eldran, qui attend sur la place du village le plus proche. On lui parle (clic droit) ; la conversation
//! se ramifie selon les réponses, il propose la quête (accepter, marchander, refuser, remettre à plus tard). Acceptée, la
//! ruine est indiquée à la boussole ; elle se bâtit à l'approche. Ses énigmes, ses gardiens, l'artefact ; le prisme en main,
//! clic droit, la vision ; retour à Eldran, la récompense, et le chapitre II se signale (pas encore écrit : il le dit).
//!
//! Pendant une conversation ou une cinématique, le monde attend (`Session::tick` s'arrête là). Échap quitte une
//! conversation (elle reprendra où elle en était) ou passe une cinématique (ses conséquences s'appliquent quand même).
//! Rien ne se perd : un prisme égaré se retrouve auprès d'Eldran, Eldran ne meurt pas, la ruine (sous terre) est scellée,
//! une quête refusée se reprend. Vérifié par `tests/campagne.rs`.
use crate::recit::{book, Cam, Cond, Fx, Line, Mood, St, When};
use crate::session::Session;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{channel, Receiver};

/// Lettres écrites par seconde ; temps de lecture laissé après une réplique de cinématique avant la suivante.
pub const CPS: f64 = 40.0; pub const HOLD: f64 = 2.4;
/// Le présage vient la nuit, au moins ce temps après les premiers pas ; sinon, au plus tard après celui-ci (s de jeu).
pub const PRESAGE_AFTER: f64 = 90.0; pub const PRESAGE_FORCE: f64 = 900.0;
/// Le personnage qu'on rencontre.
pub const ELDRAN: &str = "eldran";
/// À quelle distance on peut lui parler.
pub const REACH: f64 = 4.5;

/// Ce que trouve la recherche (faite à part) : le village d'Eldran, sa place, la ruine.
#[derive(Clone, Debug, PartialEq)]
pub struct Found { pub village: Option<(String, (i32, i32))>, pub eldran: [f64; 3], pub ruin: [i32; 3] }

/// Ce qui se joue à l'écran : une conversation ou une cinématique.
#[derive(Clone, Debug)]
pub struct Play {
    /// la conversation : avec qui, quel nœud ; sinon la cinématique : laquelle, quel plan
    pub who: Option<String>, pub node: String, pub shot: usize,
    pub title: String, pub lines: Vec<Line>, pub i: usize, /** depuis le début de la réplique */ pub t: f64, /** depuis le début */ pub age: f64, pub shot_t: f64,
    /// les réponses possibles (texte, rang dans le nœud), montrées à la fin de la dernière réplique
    pub choices: Vec<(String, usize)>,
    /// d'où regardait la caméra au début
    pub look0: [f64; 3],
}
impl Play {
    pub fn talk(&self) -> bool { self.who.is_some() }
    pub fn line(&self) -> Option<&Line> { self.lines.get(self.i.min(self.lines.len().saturating_sub(1))) }
    pub fn shown(&self) -> usize { (self.t * CPS) as usize }
    pub fn complete(&self) -> bool { self.line().is_none_or(|l| self.shown() >= l.text.chars().count()) }
    /// Les réponses sont-elles à l'écran ?
    pub fn choosing(&self) -> bool { !self.choices.is_empty() && self.i + 1 >= self.lines.len() && self.complete() }
}

/// L'état de la campagne.
#[derive(Default, Debug)]
pub struct Camp {
    /// le présage a eu lieu : la campagne a commencé ; le temps passé depuis les premiers pas
    pub started: bool, pub wait_t: f64,
    pub quests: BTreeMap<String, St>, pub done: BTreeSet<String>, pub flags: BTreeSet<String>, pub rel: BTreeMap<String, i32>,
    /// le codex débloqué, dans l'ordre ; les scènes vues
    pub codex: Vec<String>, pub seen: BTreeSet<String>,
    /// Eldran : où il se tient (posé pour de bon une fois le monde chargé là) ; son village
    pub eldran: Option<[f64; 3]>, pub fixed: bool, pub village: Option<(String, (i32, i32))>,
    /// la ruine : son entrée (le sol), bâtie ou non
    pub ruin: Option<[i32; 3]>, pub built: bool,
    pub play: Option<Play>, queue: Vec<String>,
    /// les conversations interrompues : où elles reprendront
    pub resume: BTreeMap<String, String>,
    /// le journal (touche L) : ouvert, depuis quand, quel onglet (0 quêtes, 1 codex) ; la réponse choisie au clavier
    pub book: bool, pub book_at: f64, pub tab: usize, pub sel: usize,
    seek: Option<Receiver<Found>>, check_t: f64, music: Option<Option<crate::audio::Mood>>,
}

/// Ce que le HUD dessine d'une conversation ou d'une cinématique.
#[derive(Clone, Debug, Default)]
pub struct View {
    pub talk: bool, pub title: String, pub who: String, pub text: String, pub shown: usize, pub complete: bool, pub n: usize, pub i: usize,
    pub choices: Vec<String>, pub sel: usize, pub mood: Mood,
    /// fondu au noir (0 à 1), voile du souvenir (0 à 1), l'éclair (son âge), le titre (son âge), l'âge de la scène
    pub black: f32, pub tint: f32, pub streak: Option<f32>, pub title_card: Option<f32>, pub age: f32, pub shake: bool,
    /// on peut quitter (conversation) ou passer (cinématique)
    pub skip: bool,
}
/// Une quête, pour le journal.
#[derive(Clone, Debug)]
pub struct JQuest { pub id: String, pub chapter: String, pub title: String, pub state: St, pub summary: String, pub objectives: Vec<(String, bool)>, pub later: bool }

fn ease(x: f64) -> f64 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
fn norm(v: [f64; 3]) -> [f64; 3] { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9); [v[0] / l, v[1] / l, v[2] / l] }
fn lerp3(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] { [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k] }
/// Le nord est vers -z, l'est vers +x.
fn dir_word(dx: f64, dz: f64) -> &'static str { let a = dx.atan2(-dz); let k = ((a / (std::f64::consts::PI / 4.0)).round() as i32).rem_euclid(8) as usize; ["au nord", "au nord-est", "à l'est", "au sud-est", "au sud", "au sud-ouest", "à l'ouest", "au nord-ouest"][k] }

/// Où se tiendra Eldran, et où sera la ruine (cherché à part : les villages coûtent à calculer).
pub fn seek(seed: i32, x: f64, z: f64) -> Found {
    let g = crate::gen::WorldGen::new(seed);
    let mut vs = Vec::new(); for r in [1200.0, 2500.0] { vs = g.villages_near(x, z, r); if !vs.is_empty() { break; } }
    let v = vs.into_iter().min_by(|a, b| (a.c[0] as f64 - x).hypot(a.c[2] as f64 - z).total_cmp(&(b.c[0] as f64 - x).hypot(b.c[2] as f64 - z)));
    // Sans village, Eldran campe à quarante pas, sur la terre ferme.
    let eldran = match &v { Some(v) => [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5], None => {
        let mut e = [x + 40.0, g.column(x + 40.0, z).h.ceil(), z];
        for k in 0..12 { let a = k as f64 * std::f64::consts::TAU / 12.0; let (ex, ez) = (x + a.sin() * 40.0, z + a.cos() * 40.0); let c = g.column(ex, ez); if c.water == 0.0 && c.h > crate::gen::SEA + 1.0 { e = [ex.floor() + 0.5, c.h.ceil(), ez.floor() + 0.5]; break; } } e } };
    Found { village: v.map(|v| (v.name, v.id)), eldran, ruin: ruin_spot(&g, eldran[0], eldran[2]) }
}
/// L'emplacement de la ruine, à deux ou trois cents pas de (x, z) : au sec, plutôt à plat, loin des villages et des autres lieux.
/// Faute de mieux, on relâche les conditions (une place doit toujours se trouver).
pub fn ruin_spot(g: &crate::gen::WorldGen, x: f64, z: f64) -> [i32; 3] {
    for strict in [2, 1, 0] { for d in [220.0, 270.0, 180.0, 330.0, 400.0] { for k in 0..16 { let a = k as f64 * std::f64::consts::TAU / 16.0 + 0.3; let (rx, rz) = (x + a.sin() * d, z + a.cos() * d);
        let c = g.column(rx, rz); if c.water != 0.0 || c.h < crate::gen::SEA + 2.0 || c.h > 150.0 { continue; }
        if strict >= 1 && [(14.0, 0.0), (-14.0, 0.0), (0.0, 14.0), (0.0, -14.0), (0.0, 30.0)].iter().any(|(dx, dz)| { let n = g.column(rx + dx, rz + dz); n.water != 0.0 || (n.h - c.h).abs() > if strict == 2 { 4.0 } else { 9.0 } }) { continue; }
        if strict >= 1 && (!g.villages_near(rx, rz, 160.0).is_empty() || !g.places_near(rx, rz, 80.0).is_empty()) { continue; }
        return [rx.floor() as i32, c.h.ceil() as i32 - 1, rz.floor() as i32]; } } }
    let c = g.column(x + 220.0, z); [(x + 220.0).floor() as i32, (c.h.ceil() as i32 - 1).max(crate::gen::SEA as i32 + 1), z.floor() as i32]
}

impl Session {
    // ------------------------------------------------------------------------------------------------------------ état
    pub fn quest_state(&self, q: &str) -> St { self.camp.quests.get(q).copied().unwrap_or_default() }
    pub fn flag(&self, f: &str) -> bool { self.camp.flags.contains(f) }
    pub fn relation(&self, p: &str) -> i32 { self.camp.rel.get(p).copied().unwrap_or(0) }
    fn holds(&self, c: &Cond) -> bool {
        match c {
            Cond::Flag(f, on) => self.flag(f) == *on,
            Cond::Quest(q, st, _) => { let s = self.quest_state(q); match st { None => s.active(), Some(x) => s == *x } }
            Cond::Obj(o, on) => self.camp.done.contains(o) == *on,
            Cond::Item(k, on) => (self.count(k) > 0) == *on,
            Cond::Rel(p, n, ge) => if *ge { self.relation(p) >= *n } else { self.relation(p) <= *n },
            Cond::Codex(c) => self.camp.codex.iter().any(|x| x == c),
        }
    }
    /// Les marques des textes : {village}, {ruine}.
    pub fn camp_text(&self, t: &str) -> String {
        let v = self.camp.village.as_ref().map_or("son campement".to_string(), |v| v.0.clone());
        let r = match self.camp.ruin { Some(o) => { let (dx, dz) = (o[0] as f64 + 0.5 - self.player.p[0], o[2] as f64 - 9.0 - self.player.p[2]); let d = dx.hypot(dz); if d < 25.0 { "ici même".to_string() } else { format!("à {:.0} pas, {}", d, dir_word(dx, dz)) } } None => "non loin d'ici".to_string() };
        t.replace("{village}", &v).replace("{ruine}", &r)
    }

    // --------------------------------------------------------------------------------------------------------- effets
    fn camp_fx(&mut self, f: &Fx) {
        let b = book();
        match f {
            Fx::Flag(x) => { self.camp.flags.insert(x.clone()); }
            Fx::Unflag(x) => { self.camp.flags.remove(x); }
            Fx::Rel(p, n) => { *self.camp.rel.entry(p.clone()).or_insert(0) += n; }
            Fx::Quest(q, st) => { let was = self.quest_state(q); if was == *st || was == St::Terminee { return; }
                // accepter une quête déjà en cours ne la ramène pas en arrière
                if *st == St::Acceptee && was == St::EnCours { return; }
                self.camp.quests.insert(q.clone(), *st); let t = b.quest(q).map_or(q.as_str(), |x| x.title.as_str());
                match st { St::Disponible if was == St::Indisponible => self.notes.push(format!("Nouvelle quête proposée : « {t} »")), St::Suspendue => self.notes.push(format!("« {t} » : en suspens")),
                    St::Echouee => self.notes.push(format!("Quête échouée : « {t} »")), St::Terminee => self.camp_finish(q), _ => {} }
                if st.active() { self.camp_check(); } }
            Fx::Obj(o) => self.camp_objective(o),
            Fx::Codex(c) => { if !self.camp.codex.contains(c) { self.camp.codex.push(c.clone()); if let Some(e) = b.entry(c) { self.notes.push(format!("Codex : {} (L pour le lire)", e.title)); } } }
            Fx::Xp(n) => self.earn(*n, "campagne"),
            Fx::Give(k, n) => { let left = self.add_item(k, *n); if left > 0 { let p = self.player.p; self.spill(k, left, [p[0], p[1] + 0.5, p[2]]); } let l = crate::data::def(k).map_or(k.as_str(), |d| d.label); self.notes.push(format!("Reçu : {l} ({n})")); }
            Fx::Take(k, n) => self.take(k, *n),
            Fx::Scene(s) => self.camp_scene(s),
            Fx::Rep(n) => { if let Some((_, id)) = self.camp.village.clone() { self.gain_rep(id, *n); } }
            Fx::Note(t) => { let t = self.camp_text(t); self.notes.push(t); }
            Fx::Rumor(t) => { let day = (self.hours / 24.0).floor() as i64; let t = self.camp_text(t); self.politics.news.push((day, t)); }
            Fx::Ruin => { self.camp.flags.insert("ruine".into()); if self.camp.ruin.is_none() { self.camp_seek_now(); } }
            Fx::Flee => { let p = self.player.p; self.fauna.scare(p, 70.0); self.wild.scare(p, 70.0); }
            Fx::Spawn(sp, n) => self.camp_spawn(sp, *n),
            Fx::Eldran => { if self.camp.eldran.is_none() && self.camp.seek.is_none() { let (seed, p) = (self.gen.seed, self.player.p); let (tx, rx) = channel(); self.camp.seek = Some(rx); std::thread::spawn(move || { let _ = tx.send(seek(seed, p[0], p[2])); }); } }
        }
        self.dirty = true;
    }
    fn camp_fxs(&mut self, l: &[Fx]) { for f in l { self.camp_fx(f); } }
    /// Ce que la recherche a trouvé : Eldran, son village, la ruine.
    pub fn camp_place(&mut self, f: Found) {
        if self.camp.eldran.is_none() { self.camp.eldran = Some(f.eldran); self.camp.fixed = false; self.camp.village = f.village.clone(); }
        if self.camp.ruin.is_none() { self.camp.ruin = Some(f.ruin); }
        let e = self.camp.eldran.unwrap(); let (dx, dz) = (e[0] - self.player.p[0], e[2] - self.player.p[2]);
        self.notes.push(match &self.camp.village { Some((n, _)) => format!("La rumeur court : un érudit, Eldran, attend sur la place de {n} ({:.0} pas, {})", dx.hypot(dz), dir_word(dx, dz)), None => format!("Un érudit, Eldran, a monté son campement non loin ({:.0} pas, {})", dx.hypot(dz), dir_word(dx, dz)) });
        self.dirty = true;
    }
    /// La recherche, tout de suite (quand on ne peut pas attendre).
    fn camp_seek_now(&mut self) {
        match self.camp.eldran { Some(e) => { self.camp.ruin = Some(ruin_spot(&self.gen, e[0], e[2])); } None => { let p = self.player.p; let f = seek(self.gen.seed, p[0], p[2]); self.camp.seek = None; self.camp_place(f); } }
    }
    /// Des créatures surgissent autour du joueur, à vingt pas environ.
    fn camp_spawn(&mut self, sp: &str, n: u32) {
        let Some(k) = crate::hostile::species(sp) else { return }; let me = self.player.p; let mut put = 0;
        for i in 0..24 { if put >= n { break; } let a = self.player.yaw + 0.6 + i as f64 * 2.39996; let d = 18.0 + (i % 3) as f64 * 3.0; let (x, z) = (me[0] + a.sin() * d, me[2] + a.cos() * d);
            let Some(y) = self.ground_at(x, z, me[1]) else { continue }; self.horde.put(k, [x.floor() + 0.5, y, z.floor() + 0.5], (me[0] - x).atan2(me[2] - z), false); put += 1; }
        if put > 0 { self.camp.flags.insert("creatures".into()); self.notes.push("Des silhouettes surgissent à la lisière, là où il n'y avait rien.".into()); }
    }
    /// Le dessus du sol près de (x, z), autour de la hauteur `y0` (le monde doit y être chargé).
    pub fn ground_at(&self, x: f64, z: f64, y0: f64) -> Option<f64> {
        use crate::player::Voxels; let (bx, bz) = (x.floor() as i32, z.floor() as i32); let y0 = y0.floor() as i32;
        let solid = |y: i32| self.world.get(bx, y, bz).map(|b| b != 0 && crate::blocks::is_solid(b) && !crate::blocks::is_water(b));
        let clear = |y: i32| self.world.get(bx, y, bz).is_some_and(|b| b == 0 || (!crate::blocks::is_solid(b) && !crate::blocks::is_water(b)));
        (y0 - 14..=y0 + 14).rev().find(|&y| solid(y) == Some(true) && clear(y + 1) && clear(y + 2)).map(|y| (y + 1) as f64)
    }

    // ------------------------------------------------------------------------------------------------------ objectifs
    /// Un objectif rempli (et ceux d'avant, qu'on a forcément passés) ; la quête finie quand tout l'est.
    fn camp_objective(&mut self, o: &str) {
        let Some((qid, oid)) = o.split_once('.') else { return }; let Some(q) = book().quest(qid) else { return };
        let Some(k) = q.objectives.iter().position(|x| x.id == oid) else { return };
        for j in 0..=k { let key = format!("{qid}.{}", q.objectives[j].id); if self.camp.done.insert(key) { let ob = &q.objectives[j]; let t = self.camp_text(&ob.text); self.notes.push(format!("Objectif atteint : {t}")); let fx = ob.fx.clone(); self.camp_fxs(&fx); } }
        if self.quest_state(qid) == St::Acceptee { self.camp.quests.insert(qid.into(), St::EnCours); }
        if q.objectives.iter().all(|x| self.camp.done.contains(&format!("{qid}.{}", x.id))) && self.quest_state(qid) != St::Terminee { self.camp.quests.insert(qid.into(), St::Terminee); self.camp_finish(qid); }
        self.dirty = true;
    }
    fn camp_finish(&mut self, q: &str) {
        let Some(x) = book().quest(q) else { return }; self.notes.push(format!("Quête terminée : « {} »", x.title)); let end = x.end.clone(); self.camp_fxs(&end);
    }
    /// Ce qui remplit un objectif de soi-même : lieux, mécanismes, combats, objets, scènes vues.
    fn camp_check(&mut self) {
        let b = book(); let me = [self.player.p[0].floor() as i32, self.player.p[1].floor() as i32, self.player.p[2].floor() as i32];
        let mut hit = Vec::new();
        for q in &b.quests { if !self.quest_state(&q.id).active() { continue; }
            for o in &q.objectives { let key = format!("{}.{}", q.id, o.id); if self.camp.done.contains(&key) { continue; }
                let ok = match &o.when {
                    When::Dialogue => false,
                    When::Zone(z) => self.camp.built && self.camp.ruin.zip(crate::ruine::ZONES.iter().find(|x| x.0 == z)).is_some_and(|(r, (_, b))| { let (lo, hi) = crate::ruine::zone(r, *b); (0..3).all(|i| me[i] >= lo[i] - 1 && me[i] <= hi[i] + 1) }),
                    When::Meca(m) => self.mech.is_on(&format!("{}{m}", crate::ruine::TAG)),
                    When::Arene => self.mech.arenas.iter().any(|a| a.name == format!("{}arene", crate::ruine::TAG) && a.state == 255),
                    When::Garde => self.mech.guards.iter().any(|g| g.species == crate::ruine::BOSS && g.state == 2),
                    When::Objet(k) => self.seen.contains(k.as_str()) || self.count(k) > 0,
                    When::Scene(s) => self.camp.seen.contains(s),
                };
                if ok { hit.push(key); } } }
        for k in hit { self.camp_objective(&k); }
    }

    // -------------------------------------------------------------------------------------------------------- le temps
    /// Chaque image (le monde tournant) : le présage, Eldran et la ruine qui se posent, les objectifs, la musique.
    pub(crate) fn camp_tick(&mut self, dt: f64) {
        self.camp_music();
        if self.creative || self.gen.flat { return; }
        if !self.camp.started {
            if self.guide < crate::guide::STEP_COUNT { return; }
            self.camp.wait_t += dt;
            if (self.camp.wait_t >= PRESAGE_AFTER && self.sun_height() < 0.0 && self.dead.is_none()) || self.camp.wait_t >= PRESAGE_FORCE { self.camp_begin(); }
            return;
        }
        let got = self.camp.seek.as_ref().and_then(|rx| rx.try_recv().ok()); if let Some(f) = got { self.camp.seek = None; self.camp_place(f); }
        // Eldran se pose pour de bon sur la place quand le monde y est chargé : un coin plat, dégagé.
        if let (Some(e), false) = (self.camp.eldran, self.camp.fixed) { if (e[0] - self.player.p[0]).hypot(e[2] - self.player.p[2]) < 150.0 && crate::player::Voxels::get(&self.world, e[0].floor() as i32, e[1].floor() as i32, e[2].floor() as i32).is_some() {
            let base = self.ground_at(e[0], e[2], e[1]).unwrap_or(e[1]); let mut best = None;
            for (dx, dz) in [(5.0, 3.0), (-5.0, 3.0), (3.0, -5.0), (-4.0, -4.0), (6.0, 0.0), (0.0, 6.0), (-6.0, 0.0), (0.0, -6.0), (2.0, 2.0)] { if let Some(y) = self.ground_at(e[0] + dx, e[2] + dz, base) { if (y - base).abs() <= 1.0 { best = Some([e[0] + dx, y, e[2] + dz]); break; } } }
            self.camp.eldran = Some(best.unwrap_or([e[0], base, e[2]])); self.camp.fixed = true; self.dirty = true; } }
        // La ruine se bâtit à l'approche.
        if let (Some(o), false) = (self.camp.ruin, self.camp.built) { if self.flag("ruine") && (o[0] as f64 - self.player.p[0]).hypot(o[2] as f64 - self.player.p[2]) < 120.0 && self.ruin_loaded(o) {
            self.build_ruin(o); self.camp.built = true; self.notes.push("Entre les arbres, des colonnes brisées : la ruine aethérienne".into()); } }
        self.camp.check_t -= dt; if self.camp.check_t <= 0.0 { self.camp.check_t = 0.5; self.camp_check(); }
        if let Some(s) = (self.camp.play.is_none()).then(|| self.camp.queue.first().cloned()).flatten() { self.camp.queue.remove(0); self.camp_scene(&s); }
    }
    /// Le présage, tout de suite.
    pub fn camp_begin(&mut self) {
        if self.camp.started { return; } self.camp.started = true; self.camp.quests.insert("prologue".into(), St::EnCours); self.dirty = true; self.camp_scene("presage");
    }
    /// La cinématique d'ouverture, pour une partie neuve.
    pub fn camp_intro(&mut self) { if !self.creative && !self.gen.flat && !self.camp.seen.contains("intro") { self.camp_scene("intro"); } }
    /// La musique que veut la campagne : la légende pendant les conversations, celle de chaque scène, le combat du cœur.
    fn camp_music(&mut self) {
        use crate::audio::Mood as M;
        let want = match &self.camp.play { Some(p) if p.talk() => Some(M::Legende), Some(p) => match book().scenes.get(&p.node).and_then(|s| s.music.as_deref()) { Some("fin") => Some(M::Fin), Some("suspense") => Some(M::Suspense), _ => Some(M::Legende) },
            None if self.mech.guards.iter().any(|g| g.species == crate::ruine::BOSS && g.state == 1) => Some(M::Ombre), None => None };
        if self.camp.music != Some(want) { self.camp.music = Some(want); self.sound.force(want); }
    }

    // --------------------------------------------------------------------------------------------------- conversations
    /// Le personnage sous le réticule, à portée de voix.
    pub fn aim_eldran(&self) -> bool {
        let Some(e) = self.camp.eldran else { return false }; let block_t = if self.target.is_some() { self.ray_t } else { f64::INFINITY };
        let (o, d, head) = (self.eye, self.look, self.player.eye());
        crate::survival::ray_box(o, d, e, 0.34, 1.8).is_some_and(|t| { let q = [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t]; t < block_t + 0.3 && ((q[0] - head[0]).powi(2) + (q[1] - head[1]).powi(2) + (q[2] - head[2]).powi(2)).sqrt() <= REACH })
    }
    /// Clic droit : parler à Eldran, ou éveiller le prisme tenu en main.
    pub(crate) fn camp_interact(&mut self) -> bool {
        if self.camp.play.is_some() { return true; }
        if self.aim_eldran() { self.talk_camp(ELDRAN); return true; }
        if self.inv[self.sel].is_some_and(|s| s.item == "prisme_memoire") && self.use_t <= 0.0 { self.use_t = 0.5; self.camp_scene("vision"); return true; }
        false
    }
    /// Ouvre la conversation : là où elle s'était interrompue, sinon la première entrée qui convient.
    pub fn talk_camp(&mut self, who: &str) {
        let b = book(); let Some(p) = b.perso(who) else { return };
        let (node, back) = match self.camp.resume.remove(who) { Some(n) if b.nodes.contains_key(&n) => (n, true), _ => (p.entries.iter().find(|(_, c)| c.iter().all(|c| self.holds(c))).map(|e| e.0.clone()).unwrap_or_default(), false) };
        if node.is_empty() { return; }
        self.camp.play = Some(Play { who: Some(who.into()), node: String::new(), shot: 0, title: format!("{} · {}", p.name, p.role), lines: Vec::new(), i: 0, t: 0.0, age: 0.0, shot_t: 0.0, choices: Vec::new(), look0: self.look });
        self.inv_open = false; self.camp.book = false; self.camp_node(&node);
        if back { if let Some(pl) = &mut self.camp.play { pl.lines.insert(0, Line { who: p.name.clone(), mood: Mood::Neutre, text: "Reprenons où nous en étions.".into() }); } }
        self.camp_meet(who);
    }
    /// La rencontre : le prologue le demande.
    fn camp_meet(&mut self, who: &str) { if who == ELDRAN && !self.camp.started { self.camp.started = true; self.camp.quests.entry("prologue".into()).or_insert(St::EnCours); } }
    fn camp_node(&mut self, id: &str) {
        let Some(n) = book().nodes.get(id) else { self.camp_end_talk(); return };
        let fx = n.fx.clone(); self.camp_fxs(&fx);
        let lines: Vec<Line> = n.lines.iter().map(|l| Line { who: l.who.clone(), mood: l.mood, text: self.camp_text(&l.text) }).collect();
        let choices: Vec<(String, usize)> = n.choices.iter().enumerate().filter(|(_, c)| c.when.iter().all(|k| self.holds(k))).map(|(i, c)| (self.camp_text(&c.text), i)).collect();
        if let Some(p) = &mut self.camp.play { p.node = id.into(); p.lines = lines; p.i = 0; p.t = 0.0; p.choices = choices; } self.camp.sel = 0;
    }
    /// Espace, Entrée, clic : finit d'écrire la réplique, sinon passe à la suivante ; au bout, la suite (ou la réponse choisie).
    pub fn camp_next(&mut self) {
        let Some(p) = &mut self.camp.play else { return };
        if !p.complete() { p.t = 1e6; return; }
        if p.i + 1 < p.lines.len() { p.i += 1; p.t = 0.0; return; }
        let (talk, choices, node, shot) = (p.talk(), !p.choices.is_empty(), p.node.clone(), p.shot);
        if !talk { self.camp_shot(shot + 1); return; }
        if choices { let s = self.camp.sel; self.camp_choose(s); return; }
        match book().nodes.get(&node).and_then(|n| n.next.clone()) { Some(n) if n != "fin" => self.camp_node(&n), _ => self.camp_end_talk() }
    }
    /// La `k`-ième réponse affichée.
    pub fn camp_choose(&mut self, k: usize) {
        let Some(p) = &self.camp.play else { return }; if !p.talk() || !p.choosing() { return; } let Some(&(_, ci)) = p.choices.get(k) else { return };
        let Some(c) = book().nodes.get(&p.node).and_then(|n| n.choices.get(ci)).cloned() else { return };
        self.camp_fxs(&c.fx); if c.to == "fin" { self.camp_end_talk(); } else { self.camp_node(&c.to); }
    }
    /// Flèches : la réponse choisie au clavier.
    pub fn camp_sel(&mut self, d: i32) { if let Some(p) = &self.camp.play { let n = p.choices.len().max(1) as i32; self.camp.sel = (self.camp.sel as i32 + d).rem_euclid(n) as usize; } }
    /// Échap : on quitte la conversation (elle reprendra là, si elle n'était pas finie) ou on passe la cinématique (ses
    /// conséquences s'appliquent quand même).
    pub fn camp_skip(&mut self) {
        let Some(p) = &self.camp.play else { return };
        if let Some(who) = p.who.clone() { let n = book().nodes.get(&p.node); if n.is_some_and(|n| n.lock) { return; }
            if n.is_some_and(|n| !n.choices.is_empty() || n.next.as_deref().is_some_and(|x| x != "fin")) { self.camp.resume.insert(who.clone(), p.node.clone()); let name = book().perso(&who).map_or(who.as_str(), |x| x.name.as_str()); self.notes.push(format!("Conversation interrompue : {name} s'en souviendra")); }
            self.camp_end_talk(); return; }
        if book().scenes.get(&p.node).is_some_and(|s| s.lock) { return; } self.camp_end_scene();
    }
    fn camp_end_talk(&mut self) { self.camp.play = None; self.dirty = true; self.camp_check(); }

    // ---------------------------------------------------------------------------------------------------- cinématiques
    /// Joue une cinématique (après celle en cours, s'il y en a une).
    pub fn camp_scene(&mut self, id: &str) {
        let Some(s) = book().scenes.get(id) else { return }; if self.camp.play.is_some() { if !self.camp.queue.iter().any(|x| x == id) { self.camp.queue.push(id.into()); } return; }
        self.camp.play = Some(Play { who: None, node: id.into(), shot: 0, title: s.title.clone(), lines: Vec::new(), i: 0, t: 0.0, age: 0.0, shot_t: 0.0, choices: Vec::new(), look0: self.look });
        self.inv_open = false; self.camp.book = false; let st = s.start.clone(); self.camp_fxs(&st); self.camp_shot(0);
    }
    fn camp_shot(&mut self, k: usize) {
        let Some(id) = self.camp.play.as_ref().map(|p| p.node.clone()) else { return }; let Some(s) = book().scenes.get(&id) else { self.camp.play = None; return };
        let Some(sh) = s.shots.get(k) else { self.camp_end_scene(); return };
        let lines: Vec<Line> = sh.lines.iter().map(|l| Line { who: l.who.clone(), mood: l.mood, text: self.camp_text(&l.text) }).collect();
        if let Some(p) = &mut self.camp.play { p.shot = k; p.shot_t = 0.0; p.i = 0; p.t = 0.0; p.lines = lines; }
        if sh.fx.iter().any(|f| f == "seisme") { self.sound.tree_land(); }
    }
    fn camp_end_scene(&mut self) {
        let Some(p) = self.camp.play.take() else { return }; let id = p.node.clone();
        if let Some(s) = book().scenes.get(&id) { let end = s.end.clone(); self.camp.seen.insert(id.clone()); self.camp_fxs(&end); }
        let e = self.player.eye(); self.eye = e; self.look = p.look0; self.dirty = true; self.camp_check();
    }
    /// Une conversation ou une cinématique fait avancer son horloge, mène la caméra et arrête le monde : vrai si c'est le cas.
    pub(crate) fn camp_play_tick(&mut self, dt: f64) -> bool {
        self.camp_music();
        let Some(p) = &mut self.camp.play else { return false };
        p.t += dt; p.age += dt; p.shot_t += dt;
        if p.talk() {
            // La caméra se tourne vers qui parle.
            if let Some(e) = self.camp.eldran { let eye = self.player.eye(); let d = norm([e[0] - eye[0], e[1] + 1.5 - eye[1], e[2] - eye[2]]); let k = 1.0 - (-dt * 5.0).exp();
                let look = norm(lerp3(self.look, d, k)); self.eye = eye; self.look = look; self.player.yaw = look[0].atan2(look[2]); self.player.pitch = look[1].asin(); }
            if self.dead.is_some() || self.camp.eldran.is_none_or(|e| (e[0] - self.player.p[0]).hypot(e[2] - self.player.p[2]) > 8.0) { self.camp_skip(); }
            return true;
        }
        // La cinématique : les répliques passent d'elles-mêmes, puis le plan quand son temps est fait.
        let Some(p) = &mut self.camp.play else { return true };
        let Some(s) = book().scenes.get(&p.node) else { self.camp.play = None; return true }; let Some(sh) = s.shots.get(p.shot) else { self.camp_end_scene(); return true };
        let read = p.line().map_or(0.0, |l| l.text.chars().count() as f64 / CPS + HOLD); let mut next = None;
        if !p.lines.is_empty() && p.i + 1 < p.lines.len() && p.t >= read { p.i += 1; p.t = 0.0; }
        else if (p.lines.is_empty() || (p.i + 1 >= p.lines.len() && p.t >= read)) && p.shot_t >= sh.dur { next = Some(p.shot + 1); }
        if let Some(k) = next { self.camp_shot(k); }
        self.camp_camera(); true
    }
    /// Un point de la scène : le joueur, la ruine (son esplanade), Eldran.
    fn camp_anchor(&self, a: &str) -> [f64; 3] {
        match a { "ruine" => self.camp.ruin.map_or(self.player.p, |o| [o[0] as f64 + 0.5, o[1] as f64 + 1.0, o[2] as f64 - 8.5]), "eldran" => self.camp.eldran.unwrap_or(self.player.p), _ => self.player.p }
    }
    fn camp_camera(&mut self) {
        let Some(p) = &self.camp.play else { return }; let Some(sh) = book().scenes.get(&p.node).and_then(|s| s.shots.get(p.shot)) else { return };
        let (t, look0) = (p.shot_t, p.look0); let eye0 = self.player.eye(); let yaw = look0[0].atan2(look0[2]);
        let (mut eye, look) = match &sh.cam {
            Cam::Joueur | Cam::Noir => (eye0, look0),
            Cam::Ciel(el) => { let e = 0.15 + (el - 0.15) * ease(t / 2.0); (eye0, [yaw.sin() * e.cos(), e.sin(), yaw.cos() * e.cos()]) }
            Cam::Orbite { at, r, h, v } => { let c = self.camp_anchor(at); let a = yaw + std::f64::consts::PI + v * t; let e = [c[0] + a.sin() * r, c[1] + h, c[2] + a.cos() * r]; (e, norm([c[0] - e[0], c[1] + 1.2 - e[1], c[2] - e[2]])) }
            Cam::Vol { at, h, d } => { let c = self.camp_anchor(at); let k = ease(t / sh.dur.max(0.1)); let start = [c[0] - yaw.sin() * d, c[1] + h, c[2] - yaw.cos() * d];
                let e = lerp3(start, eye0, k); (e, norm(lerp3(norm([c[0] - start[0], c[1] - start[1], c[2] - start[2]]), look0, k))) }
            Cam::Face(w) => { let c = self.camp_anchor(w); (eye0, norm([c[0] - eye0[0], c[1] + 1.5 - eye0[1], c[2] - eye0[2]])) }
        };
        if sh.fx.iter().any(|f| f == "seisme") { let a = 0.07 * (1.0 - (t / 3.0).min(1.0) * 0.6); eye[0] += a * (t * 37.0).sin(); eye[1] += a * (t * 53.0).sin(); eye[2] += a * (t * 29.0).cos(); }
        self.eye = eye; self.look = look;
    }
    /// Ce que le HUD doit montrer.
    pub fn camp_view(&self) -> Option<View> {
        let p = self.camp.play.as_ref()?; let line = p.line().cloned().unwrap_or(Line { who: String::new(), mood: Mood::Neutre, text: String::new() });
        let mut v = View { talk: p.talk(), title: p.title.clone(), who: line.who.clone(), text: line.text.clone(), shown: p.shown(), complete: p.complete(), n: p.lines.len(), i: p.i, mood: line.mood, age: p.age as f32, sel: self.camp.sel, ..Default::default() };
        if p.talk() { v.choices = if p.choosing() { p.choices.iter().map(|c| c.0.clone()).collect() } else { Vec::new() }; v.skip = book().nodes.get(&p.node).is_none_or(|n| !n.lock); return Some(v); }
        let s = book().scenes.get(&p.node)?; let sh = s.shots.get(p.shot)?; let t = p.shot_t as f32; let dur = sh.dur as f32; let has = |f: &str| sh.fx.iter().any(|x| x == f);
        v.skip = !s.lock; v.shake = has("seisme");
        v.black = if sh.cam == Cam::Noir { 1.0 } else { 0.0 }; if has("ouverture") { v.black = v.black.max(1.0 - (t / 1.6).min(1.0)); } if has("fermeture") { v.black = v.black.max(((t - (dur - 1.6)) / 1.6).clamp(0.0, 1.0)); }
        if p.shot == 0 && sh.cam != Cam::Noir && !has("ouverture") { v.black = v.black.max(1.0 - (t / 0.5).min(1.0)); } // un court fondu d'entrée
        if has("vision") { v.tint = (0.75 * (t / 1.2).min(1.0)).min(0.75); } if has("eclair") { v.streak = Some(t); } if has("titre") { v.title_card = Some(t); }
        Some(v)
    }
    /// Une conversation demande le pointeur (pour cliquer une réponse).
    pub fn camp_talking(&self) -> bool { self.camp.play.as_ref().is_some_and(|p| p.talk()) }

    // ------------------------------------------------------------------------------------------------- journal, boussole
    /// Ouvre ou ferme le journal (touche L).
    pub fn toggle_book(&mut self) { self.camp.book = !self.camp.book; self.camp.book_at = self.elapsed; }
    /// Les quêtes connues, pour le journal : les objectifs remplis, puis celui en cours (la suite reste cachée).
    pub fn camp_journal(&self) -> Vec<JQuest> {
        let b = book(); let mut v: Vec<JQuest> = b.quests.iter().filter(|q| self.quest_state(&q.id) != St::Indisponible).map(|q| {
            let mut obj = Vec::new(); for o in &q.objectives { let done = self.camp.done.contains(&format!("{}.{}", q.id, o.id)); obj.push((self.camp_text(&o.text), done)); if !done { break; } }
            JQuest { id: q.id.clone(), chapter: q.chapter.clone(), title: q.title.clone(), state: self.quest_state(&q.id), summary: self.camp_text(&q.summary), objectives: obj, later: q.later } }).collect();
        // les quêtes actives d'abord, les terminées à la fin
        v.sort_by_key(|q| match q.state { St::EnCours | St::Acceptee => 0, St::Disponible | St::Suspendue => 1, St::Echouee => 2, _ => 3 }); v
    }
    /// Le codex débloqué : (titre, texte).
    pub fn camp_codex(&self) -> Vec<(String, String)> { self.camp.codex.iter().filter_map(|c| book().entry(c)).map(|e| (e.title.clone(), e.text.clone())).collect() }
    /// La quête principale, pour le panneau des tâches : (titre, l'objectif en cours).
    pub fn camp_line(&self) -> Option<(String, String)> {
        let j = self.camp_journal(); let q = j.iter().find(|q| matches!(q.state, St::EnCours | St::Acceptee | St::Disponible | St::Suspendue))?;
        let now = match q.state { _ if q.later => q.objectives.first().map_or(String::new(), |o| o.0.clone()), St::Disponible | St::Suspendue => self.camp_text("Parler à Eldran, à {village}"), _ => q.objectives.iter().find(|o| !o.1).map_or(String::new(), |o| o.0.clone()) };
        Some((format!("{} · {}", q.chapter, q.title), now))
    }
    /// Où mène la boussole : Eldran quand c'est à lui qu'il faut parler, la ruine quand c'est là qu'il faut aller.
    pub fn camp_pin(&self) -> Option<([f64; 2], String)> {
        let at = |p: [f64; 3]| [p[0], p[2]]; let d = |o: &str| self.camp.done.contains(o);
        let eldran = || self.camp.eldran.map(|e| (at(e), "Eldran".to_string()));
        match (self.quest_state("prologue"), self.quest_state("ch1")) {
            (St::EnCours, _) if d("prologue.presage") => eldran(),
            (_, St::Disponible | St::Suspendue) => eldran(),
            (_, St::Acceptee | St::EnCours) if d("ch1.vision") => eldran(),
            (_, St::Acceptee | St::EnCours) if !d("ch1.prisme") => self.camp.ruin.map(|o| ([o[0] as f64 + 0.5, o[2] as f64 - 8.5], "Ruine aethérienne".to_string())),
            _ => None,
        }
    }
    /// Le coffre du cœur de la ruine : le prisme, et de quoi payer la descente. Le prisme n'y est qu'une fois.
    pub(crate) fn camp_loot(&self, p: [i32; 3]) -> Option<Vec<Option<crate::session::Stack>>> {
        if self.camp.ruin.map(crate::ruine::chest) != Some(p) { return None; }
        let mut out = vec![None; crate::session::CHEST_SIZE];
        for (i, (id, n)) in [("prisme_memoire", None), ("worn_coin", Some(24)), ("crystal_blue", Some(3)), ("bandage", Some(2))].into_iter().enumerate() { if let Some(it) = crate::session::item(id) { out[i * 3] = Some(crate::session::Stack { item: it.id, n, wear: 0 }); } }
        Some(out)
    }

    // ------------------------------------------------------------------------------------------------------- personnages
    /// Eldran dans le monde (debout sur la place, il regarde le joueur qui approche ; il parle avec les mains) ; les
    /// fantômes de la vision ; Vaelkar quand il parle. Pendant une scène, la main du joueur se range.
    pub(crate) fn camp_draws(&self, md: &crate::actors::Models, o: &mut Vec<crate::actors::Draw>) {
        use crate::view::{mul, roll_z, trs};
        let t = self.elapsed; let put = |o: &mut Vec<crate::actors::Draw>, n: &str, m: crate::view::M4| o.push(crate::actors::Draw { m, r: md.part(n), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 });
        if self.camp.play.is_some() { o.retain(|d| !d.view); }
        if let Some(e) = self.camp.eldran { let me = self.player.p; if (e[0] - me[0]).hypot(e[2] - me[2]) < 96.0 {
            let talking = self.camp.play.as_ref().filter(|p| p.who.as_deref() == Some(ELDRAN)); let line = talking.and_then(|p| p.line()).filter(|l| l.who == "Eldran");
            let gest = match (line, talking) { (Some(l), Some(p)) => { let g = if p.complete() { 0.25 } else { 1.0 }; g * match l.mood { Mood::Inquiet => 1.2, Mood::Grave => 0.6, Mood::Sourire => 0.9, Mood::Neutre => 0.75 } } _ => 0.0 };
            let face = if (e[0] - me[0]).hypot(e[2] - me[2]) < 14.0 { (me[0] - e[0]).atan2(me[2] - e[2]) } else { 0.6 * (t * 0.07).sin() };
            let tilt = match line.map(|l| l.mood) { Some(Mood::Grave) => -0.18, Some(Mood::Inquiet) => -0.05, Some(Mood::Sourire) => 0.06, _ => -0.08 };
            let base = trs(e[0], e[1], e[2], face, 0.0, 1.0); put(o, "eldBody", base);
            put(o, "eldHead", mul(&base, &trs(0.0, 1.46, 0.0, 0.12 * (t * 0.5).sin(), tilt + 0.05 * (t * 1.3).sin() * gest, 1.0)));
            put(o, "eldArm", mul(&base, &trs(-0.27, 1.38, 0.0, 0.0, -0.3 - 0.55 * gest * (0.5 + 0.5 * (t * 3.0).sin()), 1.0)));
            let la = mul(&base, &trs(0.27, 1.38, 0.0, 0.0, -0.25, 1.0)); put(o, "eldArm", la); put(o, "eldStaff", mul(&la, &trs(0.0, -0.64, 0.05, 0.0, 0.25, 1.0))); } }
        // La vision : les Aethériens d'autrefois, translucides, qui vont et viennent autour du joueur ; Vaelkar devant lui.
        let Some(p) = self.camp.play.as_ref().filter(|p| !p.talk()) else { return }; let Some(sh) = book().scenes.get(&p.node).and_then(|s| s.shots.get(p.shot)) else { return };
        if !sh.fx.iter().any(|f| f == "fantomes") { return; } let c = self.player.p; let up = (p.shot_t / 1.5).min(1.0);
        let spirit = |o: &mut Vec<crate::actors::Draw>, x: f64, z: f64, face: f64, s: f64, gest: f64| { let base = trs(x, c[1] + 0.05 + 0.08 * (t * 1.1 + x).sin() - 1.2 * (1.0 - up), z, face, 0.0, s);
            put(o, "spiBody", base); put(o, "spiHead", mul(&base, &trs(0.0, 1.6, 0.02, 0.1 * (t * 0.4 + z).sin(), -0.05, 1.0)));
            for sx in [-1.0f64, 1.0] { put(o, "spiArm", mul(&base, &mul(&trs(sx * 0.27, 1.45, 0.0, 0.0, -0.4 - 0.9 * gest * (0.5 + 0.5 * (t * 2.0 + sx).sin()), 1.0), &roll_z(sx * 0.35)))); } };
        if p.line().is_some_and(|l| l.who == "Vaelkar") { let f = norm([self.look[0], 0.0, self.look[2]]); let (x, z) = (self.eye[0] + f[0] * 4.2, self.eye[2] + f[2] * 4.2); spirit(o, x, z, (self.eye[0] - x).atan2(self.eye[2] - z), 1.45, 0.8); return; }
        for k in 0..7 { let r = 4.5 + (k % 3) as f64 * 2.0; let a = k as f64 * 0.9 + t * (0.05 + 0.02 * (k % 2) as f64) * if k % 2 == 0 { 1.0 } else { -1.0 }; let (x, z) = (c[0] + a.sin() * r, c[2] + a.cos() * r);
            spirit(o, x, z, a + if k % 2 == 0 { std::f64::consts::FRAC_PI_2 } else { -std::f64::consts::FRAC_PI_2 }, 0.95 + 0.1 * (k % 2) as f64, 0.2); }
    }

    // ------------------------------------------------------------------------------------------------------- sauvegarde
    pub(crate) fn camp_save(&self) -> String {
        let c = &self.camp; if !c.started && c.quests.is_empty() && c.seen.is_empty() { return String::new(); }
        let mut s = format!("campagne 1 {} {:.1}\n", c.started as u8, c.wait_t);
        for (q, st) in &c.quests { s += &format!("campagne_q {q} {}\n", st.key()); }
        let list = |k: &str, v: &mut dyn Iterator<Item = &String>| { let v: Vec<&String> = v.collect(); if v.is_empty() { String::new() } else { format!("{k} {}\n", v.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(" ")) } };
        s += &list("campagne_o", &mut c.done.iter()); s += &list("campagne_f", &mut c.flags.iter()); s += &list("campagne_c", &mut c.codex.iter()); s += &list("campagne_s", &mut c.seen.iter());
        for (p, n) in &c.rel { s += &format!("campagne_r {p} {n}\n"); }
        for (p, n) in &c.resume { s += &format!("campagne_reprise {p} {n}\n"); }
        if let Some(e) = c.eldran { s += &format!("campagne_e {:.2} {:.2} {:.2} {}\n", e[0], e[1], e[2], c.fixed as u8); }
        if let Some((n, id)) = &c.village { s += &format!("campagne_v {} {} {n}\n", id.0, id.1); }
        if let Some(o) = c.ruin { s += &format!("campagne_ruine {} {} {} {}\n", o[0], o[1], o[2], c.built as u8); }
        s
    }
    pub(crate) fn camp_load(&mut self, k: &str, a: &[&str]) {
        let f = |i: usize| a.get(i).and_then(|x| x.parse::<f64>().ok()); let c = &mut self.camp; let own: Vec<String> = a.iter().map(|x| x.to_string()).collect();
        match k {
            "campagne" => { c.started = a.get(1) == Some(&"1"); c.wait_t = f(2).unwrap_or(0.0); }
            "campagne_q" => { if let (Some(q), Some(st)) = (a.first(), a.get(1).and_then(|x| St::parse(x))) { if book().quest(q).is_some() { c.quests.insert(q.to_string(), st); } } }
            "campagne_o" => c.done.extend(own), "campagne_f" => c.flags.extend(own), "campagne_s" => c.seen.extend(own),
            "campagne_c" => { for x in a { if book().entry(x).is_some() && !c.codex.iter().any(|y| y == x) { c.codex.push(x.to_string()); } } }
            "campagne_r" => { if let (Some(p), Some(n)) = (a.first(), a.get(1).and_then(|x| x.parse().ok())) { c.rel.insert(p.to_string(), n); } }
            "campagne_reprise" => { if let (Some(p), Some(n)) = (a.first(), a.get(1)) { if book().nodes.contains_key(*n) { c.resume.insert(p.to_string(), n.to_string()); } } }
            "campagne_e" => { if let (Some(x), Some(y), Some(z)) = (f(0), f(1), f(2)) { c.eldran = Some([x, y, z]); c.fixed = a.get(3) == Some(&"1"); } }
            "campagne_v" => { if let (Some(x), Some(z)) = (a.first().and_then(|v| v.parse().ok()), a.get(1).and_then(|v| v.parse().ok())) { c.village = Some((a[2..].join(" "), (x, z))); } }
            "campagne_ruine" => { if let (Some(x), Some(y), Some(z)) = (f(0), f(1), f(2)) { c.ruin = Some([x as i32, y as i32, z as i32]); c.built = a.get(3) == Some(&"1"); } }
            _ => {}
        }
    }
}
