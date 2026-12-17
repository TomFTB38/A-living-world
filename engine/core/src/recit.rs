//! Le récit, lu dans `data/campagne.txt` : quêtes, personnages, dialogues ramifiés, codex et cinématiques. Ce module ne fait que
//! lire et vérifier ; `campagne.rs` le joue. Ajouter un chapitre, une réplique, une scène : on écrit le fichier, pas le moteur.
//! Vérifié par `tests/campagne.rs` (tout ce qui est nommé existe : nœuds, quêtes, objectifs, codex, scènes, objets, espèces).
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const DATA: &str = include_str!("../data/campagne.txt");

/// Les états d'une quête.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum St { #[default] Indisponible, Disponible, Acceptee, EnCours, Terminee, Echouee, Suspendue }
impl St {
    pub fn parse(s: &str) -> Option<St> { Some(match s { "indisponible" => St::Indisponible, "disponible" => St::Disponible, "acceptee" => St::Acceptee, "en_cours" => St::EnCours, "terminee" => St::Terminee, "echouee" => St::Echouee, "suspendue" => St::Suspendue, _ => return None }) }
    pub fn key(self) -> &'static str { match self { St::Indisponible => "indisponible", St::Disponible => "disponible", St::Acceptee => "acceptee", St::EnCours => "en_cours", St::Terminee => "terminee", St::Echouee => "echouee", St::Suspendue => "suspendue" } }
    /// Pour le journal.
    pub fn label(self) -> &'static str { match self { St::Indisponible => "Indisponible", St::Disponible => "Disponible", St::Acceptee => "Acceptée", St::EnCours => "En cours", St::Terminee => "Terminée", St::Echouee => "Échouée", St::Suspendue => "Suspendue" } }
    /// Acceptée ou en cours : ses objectifs avancent.
    pub fn active(self) -> bool { matches!(self, St::Acceptee | St::EnCours) }
}

/// Ce qui remplit un objectif de lui-même.
#[derive(Clone, PartialEq, Debug)]
pub enum When { Dialogue, /** (lieu, salle) */ Zone(String, String), /** (lieu, fil) */ Meca(String, String), /** le lieu */ Arene(String), /** le lieu */ Garde(String), Objet(String), Scene(String), /** la relation avec un personnage, au moins */ Trust(String, i32), /** un boss précis d'un lieu vaincu */ Boss(String, String), /** un drapeau que pose le moteur (une cage brisée, des échantillons réunis) */ Flag(String) }
#[derive(Clone, Debug)]
pub struct Objective { pub id: String, pub when: When, pub text: String, pub fx: Vec<Fx>, /** où mène la boussole : un personnage ou un lieu */ pub target: Option<String> }
#[derive(Clone, Debug, Default)]
pub struct Quest { pub id: String, pub title: String, pub chapter: String, pub summary: String, pub cast: Vec<String>, pub objectives: Vec<Objective>, pub end: Vec<Fx>, /** son contenu n'est pas encore écrit */ pub later: bool }
#[derive(Clone, Debug, Default)]
pub struct Perso { pub id: String, pub name: String, pub role: String, pub entries: Vec<(String, Vec<Cond>)> }
/// L'humeur d'une réplique : elle règle les gestes de qui parle.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Mood { #[default] Neutre, Grave, Sourire, Inquiet }
#[derive(Clone, Debug, PartialEq)]
pub struct Line { pub who: String, pub mood: Mood, pub text: String }
#[derive(Clone, Debug)]
pub struct Choice { pub text: String, pub to: String, pub when: Vec<Cond>, pub fx: Vec<Fx> }
#[derive(Clone, Debug, Default)]
pub struct Node { pub id: String, pub lines: Vec<Line>, pub choices: Vec<Choice>, pub next: Option<String>, pub fx: Vec<Fx>, pub lock: bool }
#[derive(Clone, Debug, Default)]
pub struct Entry { pub id: String, pub title: String, pub text: String }
/// Où regarde la caméra pendant un plan.
#[derive(Clone, PartialEq, Debug)]
pub enum Cam { Joueur, Ciel(f64), Orbite { at: String, r: f64, h: f64, v: f64 }, Vol { at: String, h: f64, d: f64 }, Face(String), Noir }
#[derive(Clone, Debug)]
pub struct Shot { pub dur: f64, pub cam: Cam, pub fx: Vec<String>, pub lines: Vec<Line> }
#[derive(Clone, Debug, Default)]
pub struct Scene { pub id: String, pub title: String, pub music: Option<String>, pub lock: bool, pub start: Vec<Fx>, pub end: Vec<Fx>, pub shots: Vec<Shot> }

#[derive(Clone, PartialEq, Debug)]
pub enum Cond { Flag(String, bool), Quest(String, Option<St>, bool), Obj(String, bool), Item(String, bool), /** au moins tant d'un objet */ Count(String, u32), /** l'estime du village d'un personnage, au moins */ Esteem(i32, String), Rel(String, i32, bool), Codex(String) }
#[derive(Clone, PartialEq, Debug)]
pub enum Fx { Flag(String), Unflag(String), Rel(String, i32), Quest(String, St), Obj(String), Codex(String), Xp(f64), Give(String, u32), Take(String, u32), Scene(String), /** la réputation auprès du village d'un personnage */ Rep(i32, String), Note(String), Rumor(String), /** un lieu de la campagne devient connu */ Site(String), Flee, Spawn(String, u32), /** un assaut de pillards sur le village de Thoren */ Raid(String, u32), /** le récit ouvre un mécanisme (lieu, fil) */ Open(String, String), /** un personnage quitte le monde */ Remove(String), /** un personnage se rend dans une salle (lieu.salle) */ Move(String, String), /** les soutiens du dernier chapitre */ Support, /** la décision finale */ End(String), /** un personnage prend sa place dans le monde */ Place(String) }

/// Tout le récit.
#[derive(Default, Debug)]
pub struct Book { pub quests: Vec<Quest>, pub persos: Vec<Perso>, pub nodes: BTreeMap<String, Node>, pub codex: Vec<Entry>, pub scenes: BTreeMap<String, Scene> }
impl Book {
    pub fn quest(&self, id: &str) -> Option<&Quest> { self.quests.iter().find(|q| q.id == id) }
    pub fn perso(&self, id: &str) -> Option<&Perso> { self.persos.iter().find(|p| p.id == id) }
    pub fn entry(&self, id: &str) -> Option<&Entry> { self.codex.iter().find(|c| c.id == id) }
}

/// Le récit du jeu (lu une fois).
pub fn book() -> &'static Book { static B: OnceLock<Book> = OnceLock::new(); B.get_or_init(|| parse(DATA).unwrap_or_else(|e| panic!("campagne.txt : {e}"))) }

fn words(s: &str) -> Vec<&str> { s.split_whitespace().collect() }
pub fn cond(s: &str) -> Result<Cond, String> {
    let w = words(s); let a = |i: usize| w.get(i).map(|x| x.to_string()).ok_or_else(|| format!("condition incomplète : « {s} »"));
    Ok(match w.first().copied() {
        Some("drapeau") => Cond::Flag(a(1)?, true), Some("pas") => Cond::Flag(a(1)?, false),
        Some("quete") => { let st = a(2)?; Cond::Quest(a(1)?, if st == "active" { None } else { Some(St::parse(&st).ok_or_else(|| format!("état inconnu : {st}"))?) }, true) }
        Some("objectif") => Cond::Obj(a(1)?, true), Some("pas_objectif") => Cond::Obj(a(1)?, false),
        Some("objet") if w.len() >= 3 => Cond::Count(a(1)?, a(2)?.parse().map_err(|_| format!("nombre attendu : « {s} »"))?),
        Some("objet") => Cond::Item(a(1)?, true),
        Some("estime") => Cond::Esteem(a(1)?.parse().map_err(|_| format!("nombre attendu : « {s} »"))?, a(2)?), Some("sans") => Cond::Item(a(1)?, false),
        Some("relation") => { let n: i32 = a(3)?.parse().map_err(|_| format!("nombre attendu : « {s} »"))?; Cond::Rel(a(1)?, n, match a(2)?.as_str() { ">=" => true, "<=" => false, o => return Err(format!("comparaison inconnue : {o}")) }) }
        Some("codex") => Cond::Codex(a(1)?),
        _ => return Err(format!("condition inconnue : « {s} »")),
    })
}
pub fn fx(s: &str) -> Result<Fx, String> {
    let s = s.trim(); let w = words(s); let a = |i: usize| w.get(i).map(|x| x.to_string()).ok_or_else(|| format!("effet incomplet : « {s} »"));
    let rest = |k: &str| s[k.len()..].trim().to_string();
    let num = |i: usize| -> Result<i64, String> { a(i)?.trim_start_matches('+').parse().map_err(|_| format!("nombre attendu : « {s} »")) };
    Ok(match w.first().copied() {
        Some("drapeau") => Fx::Flag(a(1)?), Some("oublie") => Fx::Unflag(a(1)?),
        Some("relation") => Fx::Rel(a(1)?, num(2)? as i32),
        Some("quete") => Fx::Quest(a(1)?, St::parse(&a(2)?).ok_or_else(|| format!("état inconnu : « {s} »"))?),
        Some("objectif") => Fx::Obj(a(1)?), Some("codex") => Fx::Codex(a(1)?), Some("xp") => Fx::Xp(num(1)? as f64),
        Some("donne") => Fx::Give(a(1)?, num(2)? as u32), Some("prend") => Fx::Take(a(1)?, num(2)? as u32),
        Some("scene") => Fx::Scene(a(1)?), Some("reputation") => Fx::Rep(num(1)? as i32, w.get(2).map_or("eldran".to_string(), |x| x.to_string())),
        Some("note") => Fx::Note(rest("note")), Some("rumeur") => Fx::Rumor(rest("rumeur")),
        Some("site") => Fx::Site(a(1)?), Some("fuite") => Fx::Flee, Some("place") => Fx::Place(a(1)?),
        Some("apparition") => Fx::Spawn(a(1)?, num(2)? as u32),
        Some("assaut") => Fx::Raid(a(1)?, num(2)? as u32),
        Some("ouvre") => { let x = a(1)?; let (l, w) = x.split_once('.').ok_or_else(|| format!("« ouvre lieu.fil » attendu : « {s} »"))?; Fx::Open(l.into(), w.into()) }
        Some("retire") => Fx::Remove(a(1)?), Some("deplace") => Fx::Move(a(1)?, a(2)?), Some("soutiens") => Fx::Support,
        Some("fin") => { let x = a(1)?; if !["renaissance", "gardien", "heritier"].contains(&x.as_str()) { return Err(format!("fin inconnue : {x}")); } Fx::End(x) }
        _ => return Err(format!("effet inconnu : « {s} »")),
    })
}
fn fxs(s: &str) -> Result<Vec<Fx>, String> { s.split(';').filter(|x| !x.trim().is_empty()).map(fx).collect() }
fn conds(s: &str) -> Result<Vec<Cond>, String> { s.split(',').filter(|x| !x.trim().is_empty()).map(cond).collect() }
fn line(s: &str) -> Result<Line, String> {
    let p: Vec<&str> = s.splitn(3, '|').map(str::trim).collect(); if p.len() < 3 { return Err(format!("réplique : « qui | humeur | texte » attendu : « {s} »")); }
    let mood = match p[1] { "neutre" => Mood::Neutre, "grave" => Mood::Grave, "sourire" => Mood::Sourire, "inquiet" => Mood::Inquiet, m => return Err(format!("humeur inconnue : {m}")) };
    Ok(Line { who: p[0].into(), mood, text: p[2].into() })
}
fn cam(w: &[&str]) -> Result<(Cam, usize), String> {
    let f = |i: usize| -> Result<f64, String> { w.get(i).and_then(|x| x.parse().ok()).ok_or_else(|| format!("plan : nombre attendu ({})", w.join(" "))) };
    let s = |i: usize| -> Result<String, String> { w.get(i).map(|x| x.to_string()).ok_or_else(|| format!("plan incomplet ({})", w.join(" "))) };
    Ok(match w.first().copied() {
        Some("joueur") => (Cam::Joueur, 1), Some("noir") => (Cam::Noir, 1), Some("ciel") => (Cam::Ciel(f(1)?), 2), Some("face") => (Cam::Face(s(1)?), 2),
        Some("orbite") => (Cam::Orbite { at: s(1)?, r: f(2)?, h: f(3)?, v: f(4)? }, 5), Some("vol") => (Cam::Vol { at: s(1)?, h: f(2)?, d: f(3)? }, 4),
        c => return Err(format!("caméra inconnue : {c:?}")),
    })
}
/// Les effets visuels d'un plan.
pub const SHOT_FX: [&str; 7] = ["eclair", "seisme", "vision", "ouverture", "fermeture", "titre", "fantomes"];

/// Lit tout le récit.
pub fn parse(text: &str) -> Result<Book, String> {
    let mut b = Book::default();
    #[derive(PartialEq)] enum K { None, Quest, Perso, Node, Codex, Scene }
    let mut k = K::None; let mut cur = String::new();
    for (n, raw) in text.lines().enumerate() {
        let l = raw.trim(); if l.is_empty() || l.starts_with('#') { continue; }
        let (key, rest) = l.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((l, ""));
        let err = |e: String| format!("ligne {} : {e}", n + 1);
        match key {
            "quete" => { b.quests.push(Quest { id: rest.into(), ..Default::default() }); k = K::Quest; continue; }
            "perso" => { b.persos.push(Perso { id: rest.into(), ..Default::default() }); k = K::Perso; continue; }
            "noeud" => { if b.nodes.contains_key(rest) { return Err(err(format!("nœud en double : {rest}"))); } b.nodes.insert(rest.into(), Node { id: rest.into(), ..Default::default() }); k = K::Node; cur = rest.into(); continue; }
            "codex" => { b.codex.push(Entry { id: rest.into(), ..Default::default() }); k = K::Codex; continue; }
            "scene" => { if b.scenes.contains_key(rest) { return Err(err(format!("scène en double : {rest}"))); } b.scenes.insert(rest.into(), Scene { id: rest.into(), ..Default::default() }); k = K::Scene; cur = rest.into(); continue; }
            _ => {}
        }
        match k {
            K::Quest => { let q = b.quests.last_mut().unwrap(); match key {
                "titre" => q.title = rest.into(), "chapitre" => q.chapter = rest.into(), "resume" => q.summary = rest.into(), "avec" => q.cast.push(rest.into()), "a_venir" => q.later = true,
                "termine" => q.end.extend(fxs(rest).map_err(err)?),
                "objectif" => { let p: Vec<&str> = rest.splitn(3, '|').map(str::trim).collect(); if p.len() < 3 { return Err(err("objectif : « id | quand | texte » attendu".into())); }
                    let w = words(p[1]); let arg = |i: usize| w.get(i).map(|x| x.to_string()).ok_or_else(|| err(format!("objectif : « {} » incomplet", p[1])));
                    let pair = |i: usize| -> Result<(String, String), String> { let a = arg(i)?; a.split_once('.').map(|(x, y)| (x.to_string(), y.to_string())).ok_or_else(|| err(format!("objectif : « lieu.nom » attendu, pas « {a} »"))) };
                    let when = match w.first().copied() { Some("dialogue") => When::Dialogue, Some("zone") => { let (a, b) = pair(1)?; When::Zone(a, b) } Some("meca") => { let (a, b) = pair(1)?; When::Meca(a, b) } Some("arene") => When::Arene(arg(1)?), Some("garde") if w.len() >= 3 => When::Boss(arg(1)?, arg(2)?), Some("garde") => When::Garde(arg(1)?), Some("objet") => When::Objet(arg(1)?), Some("drapeau") => When::Flag(arg(1)?), Some("scene") => When::Scene(arg(1)?), Some("confiance") => When::Trust(arg(1)?, arg(2)?.parse().map_err(|_| err(format!("objectif : « {} » : nombre attendu", p[1])))?), o => return Err(err(format!("objectif : quand inconnu {o:?}"))) };
                    let (text, f) = p[2].split_once(" ! ").map_or((p[2], ""), |(a, b)| (a, b)); let (text, target) = text.split_once(" @ ").map_or((text, None), |(a, b)| (a, Some(b.trim().to_string())));
                    q.objectives.push(Objective { id: p[0].into(), when, text: text.trim().into(), fx: fxs(f).map_err(err)?, target }); }
                _ => return Err(err(format!("quête : mot inconnu « {key} »"))) } }
            K::Perso => { let p = b.persos.last_mut().unwrap(); match key {
                "nom" => p.name = rest.into(), "role" => p.role = rest.into(),
                "entree" => { let (node, c) = rest.split_once(" ? ").map_or((rest, ""), |(a, b)| (a, b)); p.entries.push((node.trim().into(), conds(c).map_err(err)?)); }
                _ => return Err(err(format!("personnage : mot inconnu « {key} »"))) } }
            K::Node => { let nd = b.nodes.get_mut(&cur).unwrap(); match key {
                "dit" => nd.lines.push(line(rest).map_err(err)?), "effet" => nd.fx.extend(fxs(rest).map_err(err)?), "apres" => nd.next = Some(rest.into()), "bloque" => nd.lock = true,
                "choix" => { let (text, tail) = rest.split_once("->").ok_or_else(|| err("choix : « texte -> nœud » attendu".into()))?;
                    let (tail, f) = tail.split_once(" ! ").map_or((tail, ""), |(a, b)| (a, b)); let (to, c) = tail.split_once(" ? ").map_or((tail, ""), |(a, b)| (a, b));
                    nd.choices.push(Choice { text: text.trim().into(), to: to.trim().into(), when: conds(c).map_err(err)?, fx: fxs(f).map_err(err)? }); }
                _ => return Err(err(format!("nœud : mot inconnu « {key} »"))) } }
            K::Codex => { let c = b.codex.last_mut().unwrap(); match key { "titre" => c.title = rest.into(), "texte" => c.text = rest.into(), _ => return Err(err(format!("codex : mot inconnu « {key} »"))) } }
            K::Scene => { let s = b.scenes.get_mut(&cur).unwrap(); match key {
                "titre" => s.title = rest.into(), "musique" => s.music = Some(rest.into()), "bloque" => s.lock = true,
                "debut" => s.start.extend(fxs(rest).map_err(err)?), "fin" => s.end.extend(fxs(rest).map_err(err)?),
                "plan" => { let w = words(rest); let dur: f64 = w.first().and_then(|x| x.parse().ok()).ok_or_else(|| err("plan : durée attendue".into()))?; let (c, used) = cam(&w[1..]).map_err(err)?;
                    let fx: Vec<String> = w[1 + used..].iter().map(|x| x.to_string()).collect(); if let Some(bad) = fx.iter().find(|f| !SHOT_FX.contains(&f.as_str())) { return Err(err(format!("effet visuel inconnu : {bad}"))); }
                    s.shots.push(Shot { dur, cam: c, fx, lines: Vec::new() }); }
                "dit" => { let l = line(rest).map_err(err)?; s.shots.last_mut().ok_or_else(|| err("réplique avant le premier plan".into()))?.lines.push(l); }
                _ => return Err(err(format!("scène : mot inconnu « {key} »"))) } }
            K::None => return Err(err(format!("« {key} » hors d'un bloc"))),
        }
    }
    Ok(b)
}

impl Book {
    /// Tout ce qui est nommé existe-t-il ? Les fautes trouvées (vide : tout va bien).
    pub fn check(&self) -> Vec<String> {
        let mut e = Vec::new();
        let obj = |q: &str| -> bool { q.split_once('.').is_some_and(|(q, o)| self.quest(q).is_some_and(|q| q.objectives.iter().any(|x| x.id == o))) };
        let item = |k: &str| crate::data::def(k).is_some();
        let fx_ok = |f: &Fx, e: &mut Vec<String>, at: &str| match f {
            Fx::Quest(q, _) if self.quest(q).is_none() => e.push(format!("{at} : quête inconnue {q}")),
            Fx::Obj(o) if !obj(o) => e.push(format!("{at} : objectif inconnu {o}")),
            Fx::Codex(c) if self.entry(c).is_none() => e.push(format!("{at} : codex inconnu {c}")),
            Fx::Scene(s) if !self.scenes.contains_key(s) => e.push(format!("{at} : scène inconnue {s}")),
            Fx::Give(k, _) | Fx::Take(k, _) if !item(k) => e.push(format!("{at} : objet inconnu {k}")),
            Fx::Spawn(s, _) | Fx::Raid(s, _) if crate::hostile::species(s).is_none() => e.push(format!("{at} : espèce inconnue {s}")),
            Fx::Rel(p, _) | Fx::Rep(_, p) | Fx::Place(p) if self.perso(p).is_none() => e.push(format!("{at} : personnage inconnu {p}")),
            Fx::Place(p) if !crate::campagne::PEOPLE.iter().any(|x| x.0 == p) && !crate::aetheria::PNJ_SECONDAIRES.iter().any(|x| x.0 == p) => e.push(format!("{at} : {p} n'a pas de place dans le monde")),
            Fx::Site(l) if !crate::campagne::SITES.contains(&l.as_str()) => e.push(format!("{at} : lieu inconnu {l}")),
            Fx::Open(l, w) if !crate::campagne::site_wires(l).contains(&w.as_str()) && !["porte", "effondrement"].contains(&w.as_str()) => e.push(format!("{at} : mécanisme inconnu {l}.{w}")),
            Fx::Remove(p) | Fx::Move(p, _) if !crate::campagne::PEOPLE.iter().any(|x| x.0 == p) && !crate::aetheria::PNJ_SECONDAIRES.iter().any(|x| x.0 == p) && p != "nexus" => e.push(format!("{at} : {p} n'a pas de place dans le monde")),
            Fx::Move(_, z) if !z.split_once('.').is_some_and(|(l, r)| crate::campagne::site_zones(l).contains(&r)) => e.push(format!("{at} : salle inconnue {z}")),
            _ => {} };
        let cond_ok = |c: &Cond, e: &mut Vec<String>, at: &str| match c {
            Cond::Quest(q, _, _) if self.quest(q).is_none() => e.push(format!("{at} : quête inconnue {q}")),
            Cond::Obj(o, _) if !obj(o) => e.push(format!("{at} : objectif inconnu {o}")),
            Cond::Item(k, _) | Cond::Count(k, _) if !item(k) => e.push(format!("{at} : objet inconnu {k}")),
            Cond::Esteem(_, p) if !crate::campagne::PEOPLE.iter().any(|x| x.0 == p) => e.push(format!("{at} : {p} n'a pas de village")),
            Cond::Codex(c) if self.entry(c).is_none() => e.push(format!("{at} : codex inconnu {c}")),
            Cond::Rel(p, _, _) if self.perso(p).is_none() => e.push(format!("{at} : personnage inconnu {p}")),
            _ => {} };
        for q in &self.quests { if q.title.is_empty() { e.push(format!("quête {} sans titre", q.id)); } for f in &q.end { fx_ok(f, &mut e, &q.id); }
            for o in &q.objectives { for f in &o.fx { fx_ok(f, &mut e, &q.id); } match &o.when { When::Objet(k) if !item(k) => e.push(format!("{} : objet inconnu {k}", q.id)), When::Scene(s) if !self.scenes.contains_key(s) => e.push(format!("{} : scène inconnue {s}", q.id)),
                When::Zone(l, z) if !crate::campagne::site_zones(l).contains(&z.as_str()) => e.push(format!("{} : salle inconnue {l}.{z}", q.id)), When::Meca(l, m) if !crate::campagne::site_wires(l).contains(&m.as_str()) => e.push(format!("{} : mécanisme inconnu {l}.{m}", q.id)),
                When::Boss(_, sp) if crate::hostile::species(sp).is_none() => e.push(format!("{} : espèce inconnue {sp}", q.id)),
                When::Trust(p, _) if self.perso(p).is_none() => e.push(format!("{} : personnage inconnu {p}", q.id)),
                When::Arene(l) | When::Garde(l) if !crate::campagne::SITES.contains(&l.as_str()) => e.push(format!("{} : lieu inconnu {l}", q.id)), _ => {} }
                if let Some(t) = &o.target { if self.perso(t).is_none() && !crate::campagne::SITES.contains(&t.as_str()) { e.push(format!("{}.{} : cible inconnue {t}", q.id, o.id)); } } }
            for p in &q.cast { if self.perso(p).is_none() { e.push(format!("{} : personnage inconnu {p}", q.id)); } } }
        for p in &self.persos { if p.name.is_empty() { e.push(format!("personnage {} sans nom", p.id)); } for (n, c) in &p.entries { if !self.nodes.contains_key(n) { e.push(format!("{} : nœud inconnu {n}", p.id)); } for c in c { cond_ok(c, &mut e, &p.id); } }
            if p.entries.last().is_none_or(|x| !x.1.is_empty()) { e.push(format!("{} : il faut une dernière entrée sans condition", p.id)); } }
        for (id, n) in &self.nodes {
            if n.lines.is_empty() { e.push(format!("{id} : nœud sans réplique")); }
            for f in &n.fx { fx_ok(f, &mut e, id); }
            if let Some(x) = &n.next { if x != "fin" && !self.nodes.contains_key(x) { e.push(format!("{id} : suite inconnue {x}")); } }
            for c in &n.choices { if c.to != "fin" && !self.nodes.contains_key(&c.to) { e.push(format!("{id} : choix vers un nœud inconnu {}", c.to)); } for f in &c.fx { fx_ok(f, &mut e, id); } for k in &c.when { cond_ok(k, &mut e, id); } }
            if n.choices.len() > 4 { e.push(format!("{id} : plus de quatre choix")); }
            if !n.choices.is_empty() && !n.choices.iter().any(|c| c.when.is_empty()) { e.push(format!("{id} : au moins un choix doit être toujours possible")); }
        }
        for (id, s) in &self.scenes { if s.shots.is_empty() { e.push(format!("scène {id} sans plan")); } for f in s.start.iter().chain(&s.end) { fx_ok(f, &mut e, id); }
            if let Some(m) = &s.music { if !["legende", "fin", "suspense"].contains(&m.as_str()) { e.push(format!("scène {id} : musique inconnue {m}")); } }
            for sh in &s.shots { let at = match &sh.cam { Cam::Orbite { at, .. } | Cam::Vol { at, .. } => Some(at.as_str()), _ => None }; if let Some(a) = at { let room = a.split_once('.').is_some_and(|(l, z)| crate::campagne::site_zones(l).contains(&z)); if a != "joueur" && a != "aetheria" && !room && !crate::campagne::SITES.contains(&a) && !crate::campagne::PEOPLE.iter().any(|x| x.0 == a) { e.push(format!("scène {id} : point inconnu {a}")); } }
                if let Cam::Face(p) = &sh.cam { if self.perso(p).is_none() { e.push(format!("scène {id} : personnage inconnu {p}")); } } } }
        e
    }
    /// Tous les textes affichés (pour vérifier qu'ils s'écrivent avec la police du jeu).
    pub fn texts(&self) -> Vec<&str> {
        let mut v: Vec<&str> = Vec::new();
        for q in &self.quests { v.extend([q.title.as_str(), q.chapter.as_str(), q.summary.as_str()]); v.extend(q.objectives.iter().map(|o| o.text.as_str())); }
        for p in &self.persos { v.extend([p.name.as_str(), p.role.as_str()]); }
        for n in self.nodes.values() { v.extend(n.lines.iter().flat_map(|l| [l.who.as_str(), l.text.as_str()])); v.extend(n.choices.iter().map(|c| c.text.as_str())); }
        for c in &self.codex { v.extend([c.title.as_str(), c.text.as_str()]); }
        for s in self.scenes.values() { v.push(&s.title); for sh in &s.shots { v.extend(sh.lines.iter().flat_map(|l| [l.who.as_str(), l.text.as_str()])); } }
        v
    }
}
