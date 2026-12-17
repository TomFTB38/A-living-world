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
//! clic droit, la vision ; retour à Eldran, la récompense.
//!
//! Le chapitre II : Eldran propose la suite ; Nayra, la gardienne des mémoires, attend dans le village du désert le plus
//! proche (sa caravane campe dans le désert s'il n'y en a pas) ; elle lit le prisme (la vision des cinq sceaux) et montre la
//! cité ensevelie (`sables.rs`) : l'escalier ensablé, la lumière et les miroirs, la salle pleine de sable, la galerie des
//! pièges, la chambre secrète, le Colosse de grès, le premier sceau brisé ; retour à Nayra, le voile.
//!
//! Le chapitre III : Nayra envoie le joueur chez Thoren, le chef des montagnes (le village de montagne le plus proche ; son
//! camp sur les hauteurs s'il n'y en a pas). Thoren le tient pour une menace : sa confiance (la relation) se gagne par des
//! actes, de plusieurs façons, chacune une fois : rendre service aux villageois (l'estime du village), repousser un assaut de
//! pillards (`assaut`, compté à leur chute près du village), apaiser une querelle (selon la réponse), apporter du bois, ou le
//! convaincre (le sceau brisé, le voile de Nayra ; l'or le fâche). La confiance acquise, le serment : le sanctuaire gelé
//! (`givre.rs`) se montre. Son froid, ses braseros, ses leviers pris dans la glace, son puits à trois niveaux, le Gardien du
//! givre, le deuxième sceau ; retour à Thoren, la cape.
//!
//! Le chapitre IV : Thoren envoie le joueur sur la côte, chez Lyra (le port le plus proche ; son camp sur la côte s'il n'y en a
//! pas), qui cherche son frère Aren, perdu dans la cité engloutie. Elle prête sa barque ; la cité (`engloutie.rs`) est en mer,
//! au large : le phare, la salle des vannes, le canal des courants et ses cloches d'air, les noyés, les archives (le journal
//! d'Aren, la faute de Vaelkar), le Léviathan, le troisième sceau ; retour à Lyra (ce qu'on lui dit compte) ; le chapitre V
//! s'annonce.
//!
//! Le chapitre V : Lyra part chercher Aren, à demi pris par le Néant, à la lisière de la forêt sans vie (`foret.rs`) : le
//! seuil des racines, le pont de ronces, les spores, les racines vivantes, le Sylvain ancestral, le quatrième sceau ; Aren
//! délivré ; les alliés divergent (détruire, sceller, comprendre, les gens d'abord) et le joueur prend parti.
//! Le chapitre VI : Eldran montre la dernière capitale (`capitale.rs`) : la ville, ses automates, sa chronique, la galerie
//! d'énergie, le contrepoids, la Sentinelle aethérienne ; Vaelkar parle, sa version, le dilemme.
//! Le chapitre VII : les soutiens (chacun selon ce qu'on a fait pour lui), le sanctuaire originel, Vaelkar, le sol qui
//! s'effondre, la manifestation du Néant, le choix : la renaissance, le nouveau gardien, l'héritier du Néant. Après, le
//! monde continue, et chacun parle de la fin choisie. La corruption (`corruption.rs`) suit le récit. Les personnages (`PEOPLE`) et les lieux (`SITES`) sont des tables : un chapitre
//! de plus, c'est une ligne dans chacune, son lieu en Rust (ses salles), et son texte dans `campagne.txt`.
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
/// Le premier personnage qu'on rencontre.
pub const ELDRAN: &str = "eldran";
/// À quelle distance on peut parler à quelqu'un.
pub const REACH: f64 = 4.5;
/// Les lieux de la campagne : la première ruine (chapitre I), la cité ensevelie sous le désert (chapitre II), le sanctuaire
/// gelé sous les montagnes (chapitre III).
pub const SITES: [&str; 6] = ["ruine", "temple", "givre", "cite", "foret", "capitale"];
/// Les personnages qui ont une place dans le monde : (id, le préfixe de leurs pièces sculptées, le lieu qu'ils font connaître).
pub const PEOPLE: [(&str, &str, &str); 20] = [("naelia", "aethNaelia", "aetheria"), ("iriane", "aethIriane", "aetheria"), ("kessa", "aethKessa", "aetheria"), ("oren", "aethOren", "aetheria"), ("lise", "aethLise", "aetheria"), ("brann", "aethBrann", "aetheria"), ("ilyan", "aethIlyan", "aetheria"), ("nexus", "aethNexus", "aetheria"), ("maitre", "aethMaitre", "aetheria"), ("eldran", "eld", "ruine"), ("nayra", "nay", "temple"), ("thoren", "tho", "givre"), ("lyra", "lyr", "cite"), ("aren", "arn", "foret"), ("vaelkar", "vae", "capitale"), ("seraphis", "aethSeraphis", "aetheria"), ("elara", "aethElara", "aetheria"), ("kaelos", "aethKaelos", "aetheria"), ("orvann", "aethOrvann", "aetheria"), ("lysandra", "aethLysandra", "aetheria")];
/// Les personnages d'Aethéria : le modèle d'habitant qu'ils portent (Naelia a le sien ; Ilyan est un scientifique).
pub fn aeth_look(who: &str) -> Option<usize> { match who { "naelia" => Some(crate::aeth_pnj::NAELIA), "ilyan" => Some(3), "nexus" => Some(crate::aeth_pnj::NEXUS), "maitre" => Some(crate::aeth_pnj::GEANT), "kessa" => Some(8), "oren" => Some(0), "lise" => Some(2), "brann" => Some(6), "iriane" => Some(3), "seraphis" => Some(10), "elara" => Some(3), "kaelos" => Some(7), "orvann" => Some(2), "lysandra" => Some(9), w => crate::aetheria::PNJ_SECONDAIRES.iter().position(|p| p.0 == w).map(|k| [0, 1, 2, 3, 4, 5, 8, 9][k % 8]) } }
/// Les salles d'un lieu, que les objectifs reconnaissent.
pub fn site_zones(l: &str) -> Vec<&'static str> { match l { "aetheria" => crate::aetheria::ZONES.iter().copied().chain(crate::aetheria::LIEUX.iter().map(|l| l.0)).chain(["secret_0", "secret_1", "secret_2"]).collect(), "ruine" => crate::ruine::ZONES.iter().map(|z| z.0).collect(), "temple" => crate::sables::ZONES.iter().map(|z| z.0).collect(), "givre" => crate::givre::ZONES.iter().map(|z| z.0).collect(), "cite" => crate::engloutie::ZONES.iter().map(|z| z.0).collect(), "foret" => crate::foret::ZONES.iter().map(|z| z.0).collect(), "capitale" => crate::capitale::ZONES.iter().map(|z| z.0).collect(), _ => Vec::new() } }
/// Les fils d'un lieu, que les objectifs attendent.
pub fn site_wires(l: &str) -> Vec<&'static str> { match l { "ruine" => crate::ruine::WIRES.to_vec(), "temple" => crate::sables::WIRES.to_vec(), "givre" => crate::givre::WIRES.to_vec(), "cite" => crate::engloutie::WIRES.to_vec(), "foret" => crate::foret::WIRES.to_vec(), "capitale" => crate::capitale::WIRES.to_vec(), _ => Vec::new() } }
fn site_tag(l: &str) -> &'static str { match l { "temple" => crate::sables::TAG, "givre" => crate::givre::TAG, "cite" => crate::engloutie::TAG, "foret" => crate::foret::TAG, "capitale" => crate::capitale::TAG, _ => crate::ruine::TAG } }
fn site_boss(l: &str) -> &'static str { match l { "temple" => crate::sables::BOSS, "givre" => crate::givre::BOSS, "cite" => crate::engloutie::BOSS, "foret" => crate::foret::BOSS, "capitale" => crate::capitale::BOSS, _ => crate::ruine::BOSS } }
/// Le nom d'un lieu, pour la boussole.
pub fn site_label(l: &str) -> &'static str { match l { "temple" => "Cité ensevelie", "givre" => "Sanctuaire gelé", "cite" => "Cité engloutie", "foret" => "Forêt sans vie", "capitale" => "Dernière capitale", _ => "Ruine aethérienne" } }
/// L'emprise d'un lieu bâti en `o`, et ses cases indispensables.
fn site_span(l: &str, o: [i32; 3]) -> ([i32; 3], [i32; 3]) { match l { "temple" => crate::sables::span(o), "givre" => crate::givre::span(o), "cite" => crate::engloutie::span(o), "foret" => crate::foret::span(o), "capitale" => crate::capitale::span(o), _ => crate::ruine::span(o) } }
fn site_essentials(l: &str, o: [i32; 3]) -> Vec<[i32; 3]> { match l { "temple" => crate::sables::essentials(o), "givre" => crate::givre::essentials(o), "cite" => crate::engloutie::essentials(o), "foret" => crate::foret::essentials(o), "capitale" => crate::capitale::essentials(o), _ => crate::ruine::essentials(o) } }
/// Le cœur visible d'un lieu (son esplanade), où pointe la boussole.
pub fn site_anchor(l: &str, o: [i32; 3]) -> [f64; 3] { if l == "cite" { return [o[0] as f64 + 0.5, crate::gen::SEA + 1.0, o[2] as f64 + 0.5]; } let c = match l { "temple" => crate::sables::PLAZA, "givre" => crate::givre::PLAZA, "foret" => crate::foret::PLAZA, "capitale" => crate::capitale::PLAZA, _ => crate::ruine::PLAZA }; [o[0] as f64 + c.0 as f64 + 0.5, o[1] as f64 + 1.0, o[2] as f64 + c.1 as f64 + 0.5] }
/// La boîte d'une salle d'un lieu bâti en `o`.
pub fn site_zone(l: &str, o: [i32; 3], z: &str) -> Option<([i32; 3], [i32; 3])> {
    match l { "aetheria" => { let _ = o; crate::aetheria::zone(z) } "ruine" => crate::ruine::ZONES.iter().find(|x| x.0 == z).map(|(_, b)| crate::ruine::zone(o, *b)), "temple" => crate::sables::ZONES.iter().find(|x| x.0 == z).map(|(_, b)| crate::sables::zone(o, *b)), "givre" => crate::givre::ZONES.iter().find(|x| x.0 == z).map(|(_, b)| crate::givre::zone(o, *b)), "cite" => crate::engloutie::ZONES.iter().find(|x| x.0 == z).map(|(_, b)| crate::engloutie::zone(o, *b)), "foret" => crate::foret::ZONES.iter().find(|x| x.0 == z).map(|(_, b)| crate::foret::zone(o, *b)), "capitale" => crate::capitale::ZONES.iter().find(|x| x.0 == z).map(|(_, b)| crate::capitale::zone(o, *b)), _ => None }
}

/// Un personnage posé dans le monde : où il se tient (posé pour de bon une fois le monde chargé là), son village.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Npc { pub at: [f64; 3], pub fixed: bool, pub village: Option<(String, (i32, i32))> }
/// Un lieu de la campagne : son entrée (le sol, en surface), bâti ou non.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Site { pub o: [i32; 3], pub built: bool }
/// Ce que trouve une recherche (faite à part) : qui, où il se tient, et le lieu qu'il fera connaître.
#[derive(Clone, Debug, PartialEq)]
pub struct Found { pub who: String, pub npc: Npc, pub site: [i32; 3] }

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
    /// les personnages posés dans le monde ; les lieux trouvés
    pub npcs: BTreeMap<String, Npc>, pub sites: BTreeMap<String, Site>,
    pub play: Option<Play>, queue: Vec<String>,
    /// les conversations interrompues : où elles reprendront
    pub resume: BTreeMap<String, String>,
    /// le journal (touche L) : ouvert, depuis quand, quel onglet (0 quêtes, 1 codex) ; la réponse choisie au clavier
    pub book: bool, pub book_at: f64, pub tab: usize, pub sel: usize,
    /// les pillards de l'assaut encore debout
    pub raid: u32,
    /// la phase de la corruption vue au pas précédent ; le voile du ciel ici (0 à 1, lissé)
    pub phase: u8, pub void: f64,
    seek: Vec<(String, Receiver<Found>)>, check_t: f64, music: Option<Option<crate::audio::Mood>>,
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

/// Où se tiendra Eldran (sur la place du village le plus proche ; sans village, en campement), et où sera la ruine.
pub fn seek(seed: i32, x: f64, z: f64) -> Found {
    let g = crate::gen::WorldGen::new(seed);
    let mut vs = Vec::new(); for r in [1200.0, 2500.0] { vs = g.villages_near(x, z, r); if !vs.is_empty() { break; } }
    let npc = place_in(&g, vs.into_iter().next(), x, z);
    Found { who: "eldran".into(), site: ruin_spot(&g, npc.at[0], npc.at[2]), npc }
}
/// Où se tiendra Nayra : dans le village du désert le plus proche de (x, z) ; sans village du désert à six kilomètres, sa
/// caravane campe dans le désert le plus proche ; sans désert, dans le village le plus proche. La cité ensevelie, près d'elle.
pub fn seek_desert(seed: i32, x: f64, z: f64, avoid: Option<(i32, i32)>) -> Found {
    let g = crate::gen::WorldGen::new(seed);
    let mut v = None; for r in [3000.0, 6000.0] { v = g.villages_near(x, z, r).into_iter().find(|v| v.kind == "desert" && Some(v.id) != avoid); if v.is_some() { break; } }
    let npc = match v { Some(v) => place_in(&g, Some(v), x, z), None => {
        // le désert le plus proche, par anneaux
        let mut at = None; 'r: for k in 1..=40 { let d = k as f64 * 150.0; for j in 0..24 { let a = j as f64 * std::f64::consts::TAU / 24.0; let (px, pz) = (x + a.sin() * d, z + a.cos() * d); let c = g.column(px, pz);
            if c.mix.strong(crate::biome::Biome::Desert) > 0.6 && c.water == 0.0 && c.h > crate::gen::SEA + 2.0 { at = Some(Npc { at: [px.floor() + 0.5, c.h.ceil(), pz.floor() + 0.5], fixed: false, village: None }); break 'r; } } }
        at.unwrap_or_else(|| place_in(&g, g.villages_near(x, z, 6000.0).into_iter().find(|v| Some(v.id) != avoid), x, z)) } };
    Found { who: "nayra".into(), site: temple_spot(&g, npc.at[0], npc.at[2]), npc }
}
/// Où se tiendra Thoren : dans le village de montagne le plus proche de (x, z) (à défaut, de taïga) ; sans l'un ni l'autre à
/// six kilomètres, son camp est dressé sur les hauteurs les plus proches ; sans hauteurs, dans le village le plus proche. Le
/// sanctuaire gelé, près de lui, dans la montagne.
pub fn seek_mountain(seed: i32, x: f64, z: f64, avoid: &[(i32, i32)]) -> Found {
    let g = crate::gen::WorldGen::new(seed);
    let mut v = None; 'k: for kind in ["montagne", "taiga"] { for r in [3000.0, 6000.0] { v = g.villages_near(x, z, r).into_iter().find(|v| v.kind == kind && !avoid.contains(&v.id)); if v.is_some() { break 'k; } } }
    let npc = match v { Some(v) => place_in(&g, Some(v), x, z), None => {
        let mut at = None; 'r: for k in 1..=40 { let d = k as f64 * 150.0; for j in 0..24 { let a = j as f64 * std::f64::consts::TAU / 24.0; let (px, pz) = (x + a.sin() * d, z + a.cos() * d); let c = g.column(px, pz);
            if (c.mix.strong(crate::biome::Biome::Mountains) > 0.5 || c.h > crate::gen::SEA + 40.0) && c.water == 0.0 && c.h < 190.0 { at = Some(Npc { at: [px.floor() + 0.5, c.h.ceil(), pz.floor() + 0.5], fixed: false, village: None }); break 'r; } } }
        at.unwrap_or_else(|| place_in(&g, g.villages_near(x, z, 6000.0).into_iter().find(|v| !avoid.contains(&v.id)), x, z)) } };
    Found { who: "thoren".into(), site: frost_spot(&g, npc.at[0], npc.at[2]), npc }
}
/// Où se tiendra Lyra : dans le port le plus proche de (x, z) ; sans port à six kilomètres, son camp est dressé sur la côte la
/// plus proche ; sans côte, dans le village le plus proche. La cité engloutie, en mer, au large.
pub fn seek_coast(seed: i32, x: f64, z: f64, avoid: &[(i32, i32)]) -> Found {
    let g = crate::gen::WorldGen::new(seed);
    let mut v = None; for r in [3000.0, 6000.0] { v = g.villages_near(x, z, r).into_iter().find(|v| v.kind == "port" && !avoid.contains(&v.id)); if v.is_some() { break; } }
    let npc = match v { Some(v) => place_in(&g, Some(v), x, z), None => {
        let sea = |px: f64, pz: f64| { let c = g.column(px, pz); c.water != 0.0 && (c.water - crate::gen::SEA).abs() < 0.6 };
        let mut at = None; 'r: for k in 1..=40 { let d = k as f64 * 150.0; for j in 0..24 { let a = j as f64 * std::f64::consts::TAU / 24.0; let (px, pz) = (x + a.sin() * d, z + a.cos() * d); let c = g.column(px, pz);
            if c.water == 0.0 && c.h > crate::gen::SEA + 1.0 && [(12.0, 0.0), (-12.0, 0.0), (0.0, 12.0), (0.0, -12.0)].iter().any(|(dx, dz)| sea(px + dx, pz + dz)) { at = Some(Npc { at: [px.floor() + 0.5, c.h.ceil(), pz.floor() + 0.5], fixed: false, village: None }); break 'r; } } }
        at.unwrap_or_else(|| place_in(&g, g.villages_near(x, z, 6000.0).into_iter().find(|v| !avoid.contains(&v.id)), x, z)) } };
    Found { who: "lyra".into(), site: sea_spot(&g, npc.at[0], npc.at[2]), npc }
}
/// L'emplacement de la cité engloutie : en mer, à deux à quatre cents pas, là où le fond est à cinq ou quatorze blocs sous
/// l'eau, et l'eau tout autour (le fond, son bloc du dessus). Faute de mieux, on relâche les conditions.
pub fn sea_spot(g: &crate::gen::WorldGen, x: f64, z: f64) -> [i32; 3] {
    let bed = |c: &crate::gen::Column| c.h.ceil() as i32 - 1; let sea = crate::gen::SEA as i32;
    for (lo, hi, around) in [(5, 14, 3), (4, 16, 2), (3, 20, 1), (2, 40, 0)] { for d in [240.0, 290.0, 200.0, 340.0, 400.0, 480.0] { for k in 0..24 { let a = k as f64 * std::f64::consts::TAU / 24.0 + 0.2; let (rx, rz) = (x + a.sin() * d, z + a.cos() * d);
        let c = g.column(rx, rz); if c.water == 0.0 || (c.water - crate::gen::SEA).abs() > 0.6 { continue; } let depth = sea - bed(&c); if depth < lo || depth > hi { continue; }
        if around > 0 && [(15.0, 0.0), (-15.0, 0.0), (0.0, 15.0), (0.0, -15.0), (11.0, 11.0), (-11.0, -11.0)].iter().any(|(dx, dz)| { let n = g.column(rx + dx, rz + dz); n.water == 0.0 || sea - bed(&n) < around }) { continue; }
        return [rx.floor() as i32, bed(&c), rz.floor() as i32]; } } }
    let c = g.column(x + 240.0, z); [(x + 240.0).floor() as i32, (c.h.ceil() as i32 - 1).min(crate::gen::SEA as i32 - 6), z.floor() as i32]
}
/// Où se tiendra Aren : au bord de la forêt la plus proche de (x, z) (une forêt profonde d'abord), en campement ; le
/// sanctuaire forestier, dans la forêt, à deux ou trois cents pas.
pub fn seek_forest(seed: i32, x: f64, z: f64) -> Found {
    let g = crate::gen::WorldGen::new(seed); use crate::biome::Biome;
    let mut at = None; 'k: for (b, lim) in [(Biome::DeepForest, 0.6), (Biome::Temperate, 0.6), (Biome::Taiga, 0.6)] { for k in 1..=40 { let d = k as f64 * 150.0; for j in 0..24 { let a = j as f64 * std::f64::consts::TAU / 24.0; let (px, pz) = (x + a.sin() * d, z + a.cos() * d); let c = g.column(px, pz);
        if c.mix.strong(b) > lim && c.water == 0.0 && c.h > crate::gen::SEA + 1.0 && c.h < 150.0 { at = Some((px, pz)); break 'k; } } } }
    let (px, pz) = at.unwrap_or((x + 600.0, z)); let npc = place_in(&g, None, px, pz);
    Found { who: "aren".into(), site: spot(&g, npc.at[0], npc.at[2], 0), npc }
}
/// Où sera la dernière capitale : loin (neuf cents à dix-huit cents pas), sur une terre plate de soixante pas, au sec, loin
/// des villages ; Vaelkar l'attend dans la salle du trône.
pub fn seek_capital(seed: i32, x: f64, z: f64) -> Found {
    let g = crate::gen::WorldGen::new(seed); let mut site = None;
    'r: for tol in [3.0, 5.0, 8.0, 40.0] { for d in [1100.0, 1300.0, 900.0, 1500.0, 1800.0] { for k in 0..24 { let a = k as f64 * std::f64::consts::TAU / 24.0 + 0.1; let (rx, rz) = (x + a.sin() * d, z + a.cos() * d);
        let c = g.column(rx, rz); if c.water != 0.0 || c.h < crate::gen::SEA + 4.0 || c.h > 150.0 { continue; }
        if [(-28.0, -28.0), (28.0, -28.0), (-28.0, 28.0), (28.0, 28.0), (0.0, 28.0), (0.0, -28.0), (28.0, 0.0), (-28.0, 0.0)].iter().any(|(dx, dz)| { let n = g.column(rx + dx, rz + dz); n.water != 0.0 || (n.h - c.h).abs() > tol }) { continue; }
        if tol < 40.0 && !g.villages_near(rx, rz, 220.0).is_empty() { continue; }
        site = Some([rx.floor() as i32, c.h.ceil() as i32 - 1, rz.floor() as i32]); break 'r; } } }
    let o = site.unwrap_or_else(|| { let c = g.column(x + 1100.0, z); [(x + 1100.0).floor() as i32, (c.h.ceil() as i32 - 1).max(crate::gen::SEA as i32 + 4), z.floor() as i32] });
    Found { who: "vaelkar".into(), npc: Npc { at: crate::capitale::throne(o), fixed: true, village: None }, site: o }
}
/// Un personnage sur la place d'un village (ou, sans village, en campement à quarante pas de (x, z), sur la terre ferme).
fn place_in(g: &crate::gen::WorldGen, v: Option<crate::village::Village>, x: f64, z: f64) -> Npc {
    match v { Some(v) => Npc { at: [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5], fixed: false, village: Some((v.name, v.id)) },
        None => { let mut e = [x + 40.0, g.column(x + 40.0, z).h.ceil(), z];
            for k in 0..12 { let a = k as f64 * std::f64::consts::TAU / 12.0; let (ex, ez) = (x + a.sin() * 40.0, z + a.cos() * 40.0); let c = g.column(ex, ez); if c.water == 0.0 && c.h > crate::gen::SEA + 1.0 { e = [ex.floor() + 0.5, c.h.ceil(), ez.floor() + 0.5]; break; } }
            Npc { at: e, fixed: false, village: None } } }
}
/// L'emplacement de la ruine, à deux ou trois cents pas de (x, z) : au sec, plutôt à plat, loin des villages et des autres lieux.
/// Faute de mieux, on relâche les conditions (une place doit toujours se trouver).
pub fn ruin_spot(g: &crate::gen::WorldGen, x: f64, z: f64) -> [i32; 3] { spot(g, x, z, 0) }
/// L'emplacement de la cité ensevelie : de même, mais dans le sable du désert autant que possible.
pub fn temple_spot(g: &crate::gen::WorldGen, x: f64, z: f64) -> [i32; 3] { spot(g, x, z, 1) }
/// L'emplacement du sanctuaire gelé : de même, mais en altitude autant que possible.
pub fn frost_spot(g: &crate::gen::WorldGen, x: f64, z: f64) -> [i32; 3] { spot(g, x, z, 2) }
/// `want` : 0 n'importe où, 1 dans le désert, 2 en montagne.
fn spot(g: &crate::gen::WorldGen, x: f64, z: f64, want: u8) -> [i32; 3] {
    let desert = want == 1; let top = if want == 2 { 190.0 } else { 150.0 };
    for strict in [3, 2, 1, 0] { if strict == 3 && want == 0 { continue; } for d in [220.0, 270.0, 180.0, 330.0, 400.0] { for k in 0..16 { let a = k as f64 * std::f64::consts::TAU / 16.0 + 0.3; let (rx, rz) = (x + a.sin() * d, z + a.cos() * d);
        let c = g.column(rx, rz); if c.water != 0.0 || c.h < crate::gen::SEA + 2.0 || c.h > top { continue; }
        if strict == 3 && desert && c.mix.strong(crate::biome::Biome::Desert) < 0.6 { continue; }
        if strict == 3 && want == 2 && c.mix.strong(crate::biome::Biome::Mountains) < 0.4 && c.mix.strong(crate::biome::Biome::Taiga) < 0.4 && c.h < crate::gen::SEA + 30.0 { continue; }
        if strict >= 1 && [(14.0, 0.0), (-14.0, 0.0), (0.0, 14.0), (0.0, -14.0), (0.0, 30.0), (-20.0, -20.0)].iter().any(|(dx, dz)| { let n = g.column(rx + dx, rz + dz); n.water != 0.0 || (n.h - c.h).abs() > if strict >= 2 { 4.0 } else { 9.0 } }) { continue; }
        if strict >= 1 && (!g.villages_near(rx, rz, 160.0).is_empty() || !g.places_near(rx, rz, 80.0).is_empty()) { continue; }
        return [rx.floor() as i32, c.h.ceil() as i32 - 1, rz.floor() as i32]; } } }
    let c = g.column(x + 220.0, z); [(x + 220.0).floor() as i32, (c.h.ceil() as i32 - 1).max(crate::gen::SEA as i32 + 1), z.floor() as i32]
}

impl Session {
    // ------------------------------------------------------------------------------------------------------------ état
    pub fn quest_state(&self, q: &str) -> St { self.camp.quests.get(q).copied().unwrap_or_default() }
    pub fn flag(&self, f: &str) -> bool { self.camp.flags.contains(f) }
    pub fn relation(&self, p: &str) -> i32 { self.camp.rel.get(p).copied().unwrap_or(0) }
    /// Où se tient un personnage (s'il est posé).
    pub fn npc(&self, who: &str) -> Option<[f64; 3]> { self.camp.npcs.get(who).map(|n| n.at) }
    /// Un lieu de la campagne : son entrée (s'il est trouvé) ; bâti ?
    pub fn site(&self, l: &str) -> Option<[i32; 3]> { self.camp.sites.get(l).map(|x| x.o) }
    pub fn site_built(&self, l: &str) -> bool { self.camp.sites.get(l).is_some_and(|x| x.built) }
    /// Une case indispensable à la campagne (levier, dalle, miroir, œil de cristal, coffre, bloc à pousser) : la pioche n'y mord pas.
    pub(crate) fn camp_protected(&self, p: [i32; 3], b: crate::blocks::Id) -> bool {
        if self.creative { return false; }
        self.camp.sites.iter().filter(|(_, x)| x.built).any(|(l, x)| { let (lo, hi) = site_span(l, x.o);
            (0..3).all(|i| p[i] >= lo[i] && p[i] <= hi[i]) && (site_essentials(l, x.o).contains(&p) || crate::blocks::BLOCKS[b as usize].name == "push_block") })
    }
    fn holds(&self, c: &Cond) -> bool {
        match c {
            Cond::Flag(f, on) => self.flag(f) == *on,
            Cond::Quest(q, st, _) => { let s = self.quest_state(q); match st { None => s.active(), Some(x) => s == *x } }
            Cond::Obj(o, on) => self.camp.done.contains(o) == *on,
            Cond::Item(k, on) => (self.count(k) > 0) == *on,
            Cond::Count(k, n) => self.count(k) >= *n,
            Cond::Esteem(n, who) => self.camp.npcs.get(who).and_then(|x| x.village.as_ref()).is_some_and(|(_, id)| self.rep(*id) >= *n),
            Cond::Rel(p, n, ge) => if *ge { self.relation(p) >= *n } else { self.relation(p) <= *n },
            Cond::Codex(c) => self.camp.codex.iter().any(|x| x == c),
        }
    }
    /// Les marques des textes : {village} (celui d'Eldran), {village:<personnage>}, {<lieu>} (où il est, depuis le joueur).
    pub fn camp_text(&self, t: &str) -> String {
        if !t.contains('{') { return t.to_string(); }
        let mut t = t.to_string();
        for (who, _, _) in PEOPLE { let v = match self.camp.npcs.get(who) { Some(Npc { village: Some((n, _)), .. }) => n.clone(), Some(_) => match who { "naelia" => "son refuge, dans les ruelles de la ville basse".to_string(), "ilyan" => "sa cachette, derrière la serre des Terres corrompues".to_string(), "nexus" => "l'atelier d'automates de la Forge des Titans".to_string(), "maitre" => "la forge d'Héphaïstos, au cœur du grand volcan".to_string(), "kessa" => "la cour de la forteresse rebelle, à sa table de guerre".to_string(), "oren" => "le camp des réfugiés, au nord de la forteresse".to_string(), "lise" => "le camp des réfugiés, au sud de la forteresse".to_string(), "brann" => "un hameau abandonné, au nord de la route".to_string(), "iriane" => "la dernière cellule du niveau inférieur de la Prison des Sans-Noms".to_string(), "nayra" => "son campement, dans le désert".to_string(), "thoren" => "son camp, sur les hauteurs".to_string(), "lyra" => "son camp, sur la côte".to_string(), "aren" => "son camp, à la lisière de la forêt".to_string(), "vaelkar" => "la salle du trône de la dernière capitale".to_string(), w if crate::guerre::faction_de(w).is_some() => "le parvis du palais, ou son quartier".to_string(), _ => "son campement".to_string() }, None => match who { "nayra" => "un village du désert".to_string(), "thoren" => "un village des montagnes".to_string(), "lyra" => "un port de la côte".to_string(), "aren" => "la lisière de la forêt sans vie".to_string(), "vaelkar" => "la dernière capitale".to_string(), _ => "un village voisin".to_string() } };
            t = t.replace(&format!("{{village:{who}}}"), &v); if who == ELDRAN { t = t.replace("{village}", &v); } }
        if t.contains("{reputations}") { t = t.replace("{reputations}", &self.texte_reputations()); }
        if t.contains("{vaincu}") { t = t.replace("{vaincu}", &self.texte_vaincu()); } if t.contains("{de_faction}") { t = t.replace("{de_faction}", self.de_faction()); }
        for l in SITES { let key = format!("{{{l}}}"); if !t.contains(&key) { continue; }
            let r = match self.site(l) { Some(o) => { let c = site_anchor(l, o); let (dx, dz) = (c[0] - self.player.p[0], c[2] - self.player.p[2]); let d = dx.hypot(dz); if d < 25.0 { "ici même".to_string() } else { format!("à {:.0} pas, {}", d, dir_word(dx, dz)) } } None => "non loin d'ici".to_string() };
            t = t.replace(&key, &r); }
        t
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
            Fx::Rep(n, who) => { if let Some((_, id)) = self.camp.npcs.get(who).and_then(|x| x.village.clone()) { self.gain_rep(id, *n); } }
            Fx::Note(t) => { let t = self.camp_text(t); self.notes.push(t); }
            Fx::Rumor(t) => { let day = (self.hours / 24.0).floor() as i64; let t = self.camp_text(t); self.politics.news.push((day, t)); }
            Fx::Site(l) => { self.camp.flags.insert(format!("site:{l}")); if self.site(l).is_none() { self.camp_seek_now(l); } }
            Fx::Flee => { let p = self.player.p; self.fauna.scare(p, 70.0); self.wild.scare(p, 70.0); }
            Fx::Spawn(sp, n) => self.camp_spawn(sp, *n),
            Fx::Place(who) if who == "naelia" => { // Naelia attend dans son refuge, une ruelle de la ville basse d'Aethéria
                let r = crate::aetheria::world(crate::aetheria::refuge()); self.camp.npcs.insert(who.clone(), Npc { at: [r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5], fixed: true, village: None }); self.dirty = true; }
            Fx::Place(who) if crate::guerre::faction_de(who).is_some() => self.placer_chef(who), // les dirigeants des cinq factions, sur le parvis du palais
            Fx::Place(who) if who == "maitre" => { // le maître des forges, à son enclume, au cœur du volcan
                let (g, _) = crate::aetheria::forge().geants[0]; let c = crate::aetheria::world([0, 0, 0]); self.camp.npcs.insert(who.clone(), Npc { at: [g[0] + c[0] as f64, g[1], g[2] + c[2] as f64], fixed: true, village: None }); self.dirty = true; }
            Fx::Place(who) if who == "nexus" => { // NEXUS, couché dans l'atelier d'automates de la Forge des Titans
                let r = crate::aetheria::world(crate::aetheria::forge().nexus); self.camp.npcs.insert(who.clone(), Npc { at: [r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5], fixed: true, village: None }); self.dirty = true; }
            Fx::Place(who) if crate::aetheria::cit_spot(who).is_some() => { // les gens de la Citadelle rebelle
                let r = crate::aetheria::world(crate::aetheria::cit_spot(who).unwrap()); self.camp.npcs.insert(who.clone(), Npc { at: [r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5], fixed: true, village: None }); self.dirty = true; }
            Fx::Place(who) if crate::aetheria::pnj_secondaire(who).is_some() => { // les gens des quêtes secondaires d'Aethéria, devant leur bâtiment
                let r = crate::aetheria::world(crate::aetheria::pnj_secondaire(who).unwrap()); self.camp.npcs.insert(who.clone(), Npc { at: [r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5], fixed: true, village: None }); self.dirty = true; }
            Fx::Place(who) if who == "ilyan" => { // Ilyan se cache derrière la serre des Terres corrompues
                let r = crate::aetheria::world(crate::aetheria::ilyan_spot()); self.camp.npcs.insert(who.clone(), Npc { at: [r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5], fixed: true, village: None }); self.dirty = true; }
            Fx::Place(who) => { if !self.camp.npcs.contains_key(who) && !self.camp.seek.iter().any(|x| &x.0 == who) {
                let (seed, from, avoid) = (self.gen.seed, self.npc(ELDRAN).unwrap_or(self.player.p), self.camp.npcs.get(ELDRAN).and_then(|n| n.village.as_ref().map(|v| v.1))); let who2 = who.clone(); let (tx, rx) = channel(); self.camp.seek.push((who.clone(), rx));
                let taken: Vec<(i32, i32)> = self.camp.npcs.values().filter_map(|n| n.village.as_ref().map(|v| v.1)).collect(); let from = match who.as_str() { "thoren" => self.npc("nayra").unwrap_or(from), "lyra" => self.npc("thoren").unwrap_or(from), "aren" => self.npc("lyra").unwrap_or(from), "vaelkar" => self.npc("aren").unwrap_or(from), _ => from };
                std::thread::spawn(move || { let _ = tx.send(match who2.as_str() { "nayra" => seek_desert(seed, from[0], from[2], avoid), "thoren" => seek_mountain(seed, from[0], from[2], &taken), "lyra" => seek_coast(seed, from[0], from[2], &taken), "aren" => seek_forest(seed, from[0], from[2]), "vaelkar" => seek_capital(seed, from[0], from[2]), _ => seek(seed, from[0], from[2]) }); }); } }
            Fx::Raid(sp, n) => self.camp_raid(sp, *n),
            Fx::Open(l, w) => { let tag = site_tag(l); self.mech_open(&format!("{tag}{w}")); }
            Fx::Remove(who) => { self.camp.npcs.remove(who); }
            Fx::Move(who, at) => { if let Some((l, z)) = at.split_once('.') { if let Some((lo, hi)) = self.site(l).and_then(|o| site_zone(l, o, z)) {
                let c = [(lo[0] + hi[0]) as f64 * 0.5 + 0.5, lo[1] as f64, (lo[2] + hi[2]) as f64 * 0.5 + 0.5]; let at = if l == "capitale" && z == "O5" { let h = crate::capitale::at(self.site(l).unwrap(), crate::capitale::HEART); [h[0] as f64 + 0.5, h[1] as f64, h[2] as f64 - 2.5] } else { c };
                self.camp.npcs.insert(who.clone(), Npc { at, fixed: true, village: None }); } } }
            Fx::Support => self.camp_support(),
            Fx::End(x) => self.camp_ending(x),
        }
        self.dirty = true;
    }
    fn camp_fxs(&mut self, l: &[Fx]) { for f in l { self.camp_fx(f); } }
    /// Applique des effets écrits comme dans `campagne.txt` (« quete ch1 terminee ; place nayra ») : pour les essais, les captures.
    pub fn camp_do(&mut self, fx: &str) -> Result<(), String> { for f in fx.split(';').filter(|x| !x.trim().is_empty()) { let f = crate::recit::fx(f)?; self.camp_fx(&f); } Ok(()) }
    /// Ce qu'une recherche a trouvé : le personnage, son village, le lieu qu'il fera connaître.
    pub fn camp_place(&mut self, f: Found) {
        let site = PEOPLE.iter().find(|x| x.0 == f.who).map(|x| x.2); let first = !self.camp.npcs.contains_key(&f.who);
        self.camp.npcs.entry(f.who.clone()).or_insert(f.npc); if let Some(l) = site { self.camp.sites.entry(l.to_string()).or_insert(Site { o: f.site, built: false }); }
        let n = self.camp.npcs[&f.who].clone(); let (dx, dz) = (n.at[0] - self.player.p[0], n.at[2] - self.player.p[2]); let (d, w) = (dx.hypot(dz), dir_word(dx, dz));
        if first { self.notes.push(match (f.who.as_str(), &n.village) {
            ("eldran", Some((v, _))) => format!("La rumeur court : un érudit, Eldran, attend sur la place de {v} ({d:.0} pas, {w})"),
            ("eldran", None) => format!("Un érudit, Eldran, a monté son campement non loin ({d:.0} pas, {w})"),
            ("thoren", Some((v, _))) => format!("Thoren, le chef des montagnes, tient {v} ({d:.0} pas, {w})"),
            ("thoren", None) => format!("Le camp de Thoren est dressé sur les hauteurs ({d:.0} pas, {w})"),
            ("lyra", Some((v, _))) => format!("Lyra, l'exploratrice, attend sur le port de {v} ({d:.0} pas, {w})"),
            ("lyra", None) => format!("Le camp de Lyra est dressé sur la côte ({d:.0} pas, {w})"),
            ("aren", _) => format!("Aren a été vu à la lisière d'une forêt morte ({d:.0} pas, {w})"),
            ("vaelkar", _) => format!("Loin d'ici, la dernière capitale attend ({d:.0} pas, {w})"),
            (_, Some((v, _))) => format!("Nayra, la gardienne des mémoires, vit à {v} ({d:.0} pas, {w})"),
            (_, None) => format!("La caravane de Nayra campe dans le désert ({d:.0} pas, {w})") }); }
        self.dirty = true;
    }
    /// Le lieu d'un personnage, tout de suite (quand on ne peut pas attendre la recherche).
    fn camp_seek_now(&mut self, l: &str) {
        let Some(who) = PEOPLE.iter().find(|x| x.2 == l).map(|x| x.0) else { return };
        match self.npc(who) { Some(e) => { let o = match l { "temple" => temple_spot(&self.gen, e[0], e[2]), "givre" => frost_spot(&self.gen, e[0], e[2]), "cite" => sea_spot(&self.gen, e[0], e[2]), "foret" => spot(&self.gen, e[0], e[2], 0), "capitale" => { let p = self.player.p; seek_capital(self.gen.seed, p[0], p[2]).site } _ => ruin_spot(&self.gen, e[0], e[2]) }; self.camp.sites.insert(l.into(), Site { o, built: false }); }
            None => { let p = self.player.p; let f = match who { "nayra" => { let e = self.npc(ELDRAN).unwrap_or(p); seek_desert(self.gen.seed, e[0], e[2], None) } "thoren" => { let e = self.npc("nayra").unwrap_or(p); seek_mountain(self.gen.seed, e[0], e[2], &[]) } "lyra" => { let e = self.npc("thoren").unwrap_or(p); seek_coast(self.gen.seed, e[0], e[2], &[]) } "aren" => { let e = self.npc("lyra").unwrap_or(p); seek_forest(self.gen.seed, e[0], e[2]) } "vaelkar" => { let e = self.npc("aren").unwrap_or(p); seek_capital(self.gen.seed, e[0], e[2]) } _ => seek(self.gen.seed, p[0], p[2]) }; self.camp.seek.retain(|x| x.0 != who); self.camp_place(f); } }
    }
    /// Des créatures surgissent autour du joueur, à vingt pas environ.
    fn camp_spawn(&mut self, sp: &str, n: u32) {
        let Some(k) = crate::hostile::species(sp) else { return }; let me = self.player.p; let mut put = 0;
        for i in 0..24 { if put >= n { break; } let a = self.player.yaw + 0.6 + i as f64 * 2.39996; let d = 18.0 + (i % 3) as f64 * 3.0; let (x, z) = (me[0] + a.sin() * d, me[2] + a.cos() * d);
            let Some(y) = self.ground_at(x, z, me[1]) else { continue }; self.horde.put(k, [x.floor() + 0.5, y, z.floor() + 0.5], (me[0] - x).atan2(me[2] - z), false); put += 1; }
        if put > 0 { self.camp.flags.insert("creatures".into()); self.notes.push("Des silhouettes surgissent à la lisière, là où il n'y avait rien.".into()); }
    }
    /// Un assaut sur le village de Thoren : `n` pillards (`sp`) surgissent à la lisière, à trente pas de la place, et marchent
    /// sur elle. Le village est défendu quand ils sont tous tombés près de lui (le drapeau `assaut_repousse`).
    fn camp_raid(&mut self, sp: &str, n: u32) {
        let Some(k) = crate::hostile::species(sp) else { return }; let c = self.npc("thoren").unwrap_or(self.player.p); let mut put = 0;
        for i in 0..32 { if put >= n { break; } let a = 0.9 + i as f64 * 0.41; let d = 28.0 + (i % 4) as f64 * 3.0; let (x, z) = (c[0] + a.sin() * d, c[2] + a.cos() * d);
            let Some(y) = self.ground_at(x, z, c[1]) else { continue }; let me = self.player.p; let id = self.horde.put(k, [x.floor() + 0.5, y, z.floor() + 0.5], (c[0] - x).atan2(c[2] - z), true);
            let f = &mut self.horde.foes[id]; f.kept = true; f.assault = true; f.alert = 1.0; f.seen = Some(me); f.state = crate::hostile::Ai::Poursuite; put += 1; }
        self.camp.raid += put; self.camp.flags.remove("assaut_repousse");
        if put > 0 { self.notes.push("Des cors sonnent sur les hauteurs : des pillards descendent vers le village !".into()); }
    }
    /// Les soutiens, au seuil du dernier chapitre : chacun selon ce que le joueur a fait pour lui. Thoren et ses guerriers
    /// tiennent la salle des gardiens ; Nayra a appris au joueur à lire la glace (le seuil originel dégèle) ; Lyra et Aren
    /// trouvent la sève (le pont des origines pousse de lui-même) ; Eldran envoie des provisions.
    fn camp_support(&mut self) {
        let mut came = Vec::new();
        if self.relation("thoren") >= 4 { self.mech_open("cap:gardiens"); came.push("Les guerriers de Thoren descendent avec vous : ils tiendront la salle des gardiens."); }
        if self.relation("nayra") >= 1 { self.mech_open("cap:degel"); came.push("Nayra a lu la glace des origines : le levier du seuil est libre."); }
        if self.relation("lyra") >= 3 && (self.flag("aren_sauve") || self.flag("aren_vivant")) { self.mech_open("cap:seve"); came.push("Lyra et Aren ont trouvé la source de la sève : le pont des origines pousse de lui-même."); }
        if self.relation("eldran") >= 1 { for (k, n) in [("bandage", 6), ("cooked_meat", 6), ("torch", 4)] { let left = self.add_item(k, n); if left > 0 { let p = self.player.p; self.spill(k, left, [p[0], p[1] + 0.5, p[2]]); } } came.push("Eldran vous a fait porter des provisions, et une lettre : « Reviens. »"); }
        if came.is_empty() { self.notes.push("Personne n'est venu. Vous descendrez seul.".into()); } else { for c in came { self.notes.push(c.into()); } }
        self.camp.flags.insert("soutiens".into()); self.dirty = true;
    }
    /// La décision finale : ses conséquences sur le monde (la corruption suit d'elle-même) ; la campagne finie, le monde continue.
    fn camp_ending(&mut self, x: &str) {
        for f in ["fin_renaissance", "fin_gardien", "fin_heritier"] { self.camp.flags.remove(f); } self.camp.flags.insert(format!("fin_{x}"));
        self.notes.push("Au nord de la place de la capitale, l'arche du grand mécanisme s'est mise à luire : un portail aethérien s'est éveillé.".into());
        let rep = |s: &mut Session, who: &str, n: i32| { if let Some((_, id)) = s.camp.npcs.get(who).and_then(|x| x.village.clone()) { s.gain_rep(id, n); } };
        match x {
            "renaissance" => { self.camp.flags.insert("tech_perdue".into()); for who in ["eldran", "nayra", "thoren", "lyra"] { rep(self, who, 10); } self.notes.push("Le cœur du Néant est détruit. Les machines des Aethériens se taisent pour toujours.".into()); }
            "gardien" => { self.camp.flags.insert("gardien_sceaux".into()); for who in ["nayra", "thoren"] { rep(self, who, 10); } self.notes.push("Le Néant est de nouveau enfermé. Il faudra garder les sceaux, et vous en êtes le gardien.".into()); }
            _ => { let left = self.add_item("coeur_neant", 1); if left > 0 { let p = self.player.p; self.spill("coeur_neant", 1, [p[0], p[1] + 0.5, p[2]]); } for who in ["thoren", "nayra"] { rep(self, who, -25); } rep(self, "eldran", 10);
                self.notes.push("Le Néant coule dans vos veines : vous respirez deux fois plus longtemps, le froid ne vous mord plus. Certains peuples vous craignent.".into()); }
        }
        self.dirty = true;
    }
    /// Une créature tombée : si c'était un pillard de l'assaut, près du village, un de moins.
    pub(crate) fn raid_kill(&mut self, p: [f64; 3]) {
        if self.camp.raid == 0 { return; } let _ = p;
        self.camp.raid -= 1; self.dirty = true;
        if self.camp.raid == 0 { self.camp.flags.insert("assaut_repousse".into()); self.notes.push("Le dernier pillard est tombé : le village est sauf. Thoren voudra vous parler.".into()); self.camp_check(); }
        else { self.notes.push(format!("Pillard abattu ({} encore)", self.camp.raid)); }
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
                    When::Zone(l, z) if l == "aetheria" => crate::aetheria::zone(z).is_some_and(|(lo, hi)| (0..3).all(|i| me[i] >= lo[i] && me[i] <= hi[i])), // (Aethéria : ses lieux sont toujours là)
                    When::Zone(l, z) => self.site_built(l) && self.site(l).and_then(|o| site_zone(l, o, z)).is_some_and(|(lo, hi)| (0..3).all(|i| me[i] >= lo[i] - 1 && me[i] <= hi[i] + 1)),
                    When::Meca(l, m) => self.mech.is_on(&format!("{}{m}", site_tag(l))),
                    When::Arene(l) => self.mech.arenas.iter().any(|a| a.name == format!("{}arene", site_tag(l)) && a.state == 255),
                    When::Garde(l) => self.mech.guards.iter().any(|g| g.species == site_boss(l) && g.state == 2),
                    When::Objet(k) => self.seen.contains(k.as_str()) || self.count(k) > 0,
                    When::Scene(s) => self.camp.seen.contains(s),
                    When::Trust(p, n) => self.relation(p) >= *n,
                    When::Boss(_, sp) => self.mech.guards.iter().any(|g| &g.species == sp && g.state == 2),
                    When::Flag(f) => self.flag(f),
                };
                if ok { hit.push(key); } } }
        for k in hit { self.camp_objective(&k); }
    }

    // -------------------------------------------------------------------------------------------------------- le temps
    /// Chaque image (le monde tournant) : le présage, Eldran et la ruine qui se posent, les objectifs, la musique.
    pub(crate) fn camp_tick(&mut self, dt: f64) {
        self.camp_music(); self.corruption_tick(dt);
        // une partie rechargée pendant l'assaut : les pillards (qui ne sont pas sauvegardés) reviennent, autant qu'il en restait
        if self.camp.raid > 0 && !self.horde.foes.iter().any(|f| f.assault && f.dead == 0.0) && self.npc("thoren").is_some() {
            let n = self.camp.raid; self.camp.raid = 0; self.camp_raid("brigand", n); if self.camp.raid == 0 { self.camp.raid = n; } }
        if self.creative || self.gen.flat { return; }
        if !self.camp.started && !self.in_aetheria() { // (le chapitre II se joue dans Aethéria, que la campagne du monde principal ait commencé ou non)
            if self.guide < crate::guide::STEP_COUNT { return; }
            self.camp.wait_t += dt;
            if (self.camp.wait_t >= PRESAGE_AFTER && self.sun_height() < 0.0 && self.dead.is_none()) || self.camp.wait_t >= PRESAGE_FORCE { self.camp_begin(); }
            return;
        }
        let mut got = Vec::new(); self.camp.seek.retain(|(_, rx)| match rx.try_recv() { Ok(f) => { got.push(f); false } Err(std::sync::mpsc::TryRecvError::Empty) => true, Err(_) => false }); for f in got { self.camp_place(f); }
        // Chacun se pose pour de bon quand le monde est chargé là : un coin plat, dégagé, près de la place.
        let me = self.player.p; let unfixed: Vec<String> = self.camp.npcs.iter().filter(|(_, n)| !n.fixed).map(|(k, _)| k.clone()).collect();
        for who in unfixed { let e = self.camp.npcs[&who].at; if (e[0] - me[0]).hypot(e[2] - me[2]) >= 150.0 || crate::player::Voxels::get(&self.world, e[0].floor() as i32, e[1].floor() as i32, e[2].floor() as i32).is_none() { continue; }
            let base = self.ground_at(e[0], e[2], e[1]).unwrap_or(e[1]); let mut best = None; let (sx, sz) = match who.as_str() { ELDRAN => (1.0, 1.0), "thoren" => (1.0, -1.0), "lyra" => (-1.0, 1.0), "aren" => (0.0, 1.0), _ => (-1.0, -1.0) }; // pas tous au même coin de la place
            for (dx, dz) in [(5.0, 3.0), (-5.0, 3.0), (3.0, -5.0), (-4.0, -4.0), (6.0, 0.0), (0.0, 6.0), (-6.0, 0.0), (0.0, -6.0), (2.0, 2.0)] { if let Some(y) = self.ground_at(e[0] + dx * sx, e[2] + dz * sz, base) { if (y - base).abs() <= 1.0 { best = Some([e[0] + dx * sx, y, e[2] + dz * sz]); break; } } }
            if let Some(n) = self.camp.npcs.get_mut(&who) { n.at = best.unwrap_or([e[0], base, e[2]]); n.fixed = true; } self.dirty = true; }
        // Les lieux connus se bâtissent à l'approche.
        let todo: Vec<(String, [i32; 3])> = self.camp.sites.iter().filter(|(l, x)| !x.built && self.flag(&format!("site:{l}"))).map(|(l, x)| (l.clone(), x.o)).collect();
        for (l, o) in todo { if (o[0] as f64 - me[0]).hypot(o[2] as f64 - me[2]) >= 120.0 { continue; }
            let ready = match l.as_str() { "temple" => self.temple_loaded(o), "givre" => self.frost_loaded(o), "cite" => self.sunken_loaded(o), "foret" => self.grove_loaded(o), "capitale" => self.capital_loaded(o), _ => self.ruin_loaded(o) }; if !ready { continue; }
            match l.as_str() { "temple" => { self.build_temple(o); self.notes.push("Dans les dunes, des sommets de colonnes et un obélisque : la cité ensevelie".into()); }
                "foret" => { self.build_grove(o); self.notes.push("Les arbres sont gris, les feuilles sont tombées depuis longtemps : la forêt sans vie".into()); }
                "capitale" => { self.build_capital(o); self.notes.push("Des remparts écroulés, des tours, un obélisque de cristal : la dernière capitale des Aethériens".into()); }
                "cite" => { self.build_sunken(o); self.notes.push("Au large, une tour carrée sort de l'eau : le phare de la cité engloutie".into()); }
                "givre" => { self.build_frost(o); self.notes.push("Sous la neige, un cercle de pierres levées et une arche de granit : le sanctuaire gelé".into()); }
                _ => { self.build_ruin(o); self.notes.push("Entre les arbres, des colonnes brisées : la ruine aethérienne".into()); } }
            if let Some(x) = self.camp.sites.get_mut(&l) { x.built = true; } }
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
            None if self.mech.guards.iter().any(|g| SITES.iter().any(|l| g.species == site_boss(l)) && g.state == 1) => Some(M::Ombre), None => None };
        if self.camp.music != Some(want) { self.camp.music = Some(want); self.sound.force(want); }
    }

    // --------------------------------------------------------------------------------------------------- conversations
    /// Le personnage sous le réticule, à portée de voix.
    pub fn aim_npc(&self) -> Option<&'static str> {
        let block_t = if self.target.is_some() { self.ray_t } else { f64::INFINITY }; let (o, d, head) = (self.eye, self.look, self.player.eye());
        PEOPLE.iter().filter_map(|(who, _, _)| { let e = self.npc(who)?; let t = crate::survival::ray_box(o, d, e, 0.34, 1.8)?; let q = [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t];
            (t < block_t + 0.3 && ((q[0] - head[0]).powi(2) + (q[1] - head[1]).powi(2) + (q[2] - head[2]).powi(2)).sqrt() <= REACH).then_some((*who, t)) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }
    /// Eldran sous le réticule ?
    pub fn aim_eldran(&self) -> bool { self.aim_npc() == Some(ELDRAN) }
    /// Clic droit : parler à Eldran, ou éveiller le prisme tenu en main.
    pub(crate) fn camp_interact(&mut self) -> bool {
        if self.camp.play.is_some() { return true; }
        if let Some(who) = self.aim_npc() { self.talk_camp(who); return true; }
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
            let who = p.who.clone().unwrap_or_default();
            if let Some(e) = self.npc(&who) { let eye = self.player.eye(); let d = norm([e[0] - eye[0], e[1] + 1.5 - eye[1], e[2] - eye[2]]); let k = 1.0 - (-dt * 5.0).exp();
                let look = norm(lerp3(self.look, d, k)); self.eye = eye; self.look = look; self.player.yaw = look[0].atan2(look[2]); self.player.pitch = look[1].asin(); }
            if self.dead.is_some() || self.npc(&who).is_none_or(|e| (e[0] - self.player.p[0]).hypot(e[2] - self.player.p[2]) > 8.0) { self.camp_skip(); }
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
        if a == "aetheria" { let p = crate::aetheria::world([crate::aetheria::PALACE[0], crate::aetheria::L5, crate::aetheria::PALACE[1]]); return [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5]; } // le palais d'Aethéria
        if let Some(o) = self.site(a) { return site_anchor(a, o); }
        // « lieu.salle » : le milieu du sol d'une salle (pour tourner autour, sous terre, sans entrer dans les murs)
        if let Some((l, z)) = a.split_once('.') { if let Some((lo, hi)) = self.site(l).and_then(|o| site_zone(l, o, z)) { return [(lo[0] + hi[0]) as f64 * 0.5 + 0.5, lo[1] as f64, (lo[2] + hi[2]) as f64 * 0.5 + 0.5]; } }
        self.npc(a).unwrap_or(self.player.p)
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
    /// La musique que demande la campagne en ce moment (pour les essais).
    pub fn camp_music_pub(&self) -> Option<crate::audio::Mood> { self.camp.music.flatten() }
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
    pub fn camp_codex(&self) -> Vec<(String, String)> { self.camp.codex.iter().filter_map(|c| book().entry(c)).map(|e| (e.title.clone(), self.camp_text(&e.text))).collect() }
    /// La quête principale, pour le panneau des tâches : (titre, l'objectif en cours).
    pub fn camp_line(&self) -> Option<(String, String)> {
        let j = self.camp_journal(); let q = j.iter().find(|q| matches!(q.state, St::EnCours | St::Acceptee | St::Disponible | St::Suspendue))?;
        let giver = book().quest(&q.id).and_then(|x| x.cast.first()).cloned().unwrap_or_else(|| ELDRAN.into()); let name = book().perso(&giver).map_or(giver.clone(), |p| p.name.clone());
        let now = match q.state { _ if q.later => q.objectives.first().map_or(String::new(), |o| o.0.clone()), St::Disponible | St::Suspendue => self.camp_text(&format!("Parler à {name}, à {{village:{giver}}}")), _ => q.objectives.iter().find(|o| !o.1).map_or(String::new(), |o| o.0.clone()) };
        Some((format!("{} · {}", q.chapter, q.title), now))
    }
    /// Où mène la boussole : la cible de l'objectif en cours de la quête en tête (un personnage, un lieu) ; pour une quête
    /// proposée, celui qui la propose. Rien pour une quête dont la suite n'est pas encore écrite.
    pub fn camp_pin(&self) -> Option<([f64; 2], String)> {
        let b = book(); let j = self.camp_journal(); let q = j.iter().find(|q| matches!(q.state, St::EnCours | St::Acceptee | St::Disponible | St::Suspendue))?; if q.later { return None; }
        let quest = b.quest(&q.id)?;
        let target = match q.state { St::Disponible | St::Suspendue => quest.cast.first().cloned(), _ => quest.objectives.iter().find(|o| !self.camp.done.contains(&format!("{}.{}", q.id, o.id))).and_then(|o| o.target.clone()) }?;
        if let Some(o) = self.site(&target) { if !self.flag(&format!("site:{target}")) { return None; } let c = site_anchor(&target, o); return Some(([c[0], c[2]], site_label(&target).to_string())); }
        let e = self.npc(&target)?; Some(([e[0], e[2]], b.perso(&target).map_or(target.clone(), |p| p.name.clone())))
    }
    /// Le coffre du cœur de la ruine : le prisme, et de quoi payer la descente. Le prisme n'y est qu'une fois.
    pub(crate) fn camp_loot(&self, p: [i32; 3]) -> Option<Vec<Option<crate::session::Stack>>> {
        let list: &[(&str, Option<u32>)] = if self.site("ruine").map(crate::ruine::chest) == Some(p) { &[("prisme_memoire", None), ("worn_coin", Some(24)), ("crystal_blue", Some(3)), ("bandage", Some(2))] }
            else if self.site("temple").map(crate::sables::chest) == Some(p) { &[("scarabee_ether", None), ("worn_coin", Some(45)), ("steel_ingot", Some(3)), ("crystal_pink", Some(4)), ("bandage", Some(3))] }
            else if self.site("givre").map(crate::givre::chest) == Some(p) { &[("rune_serment", None), ("worn_coin", Some(50)), ("steel_ingot", Some(4)), ("crystal_blue", Some(5)), ("bandage", Some(3))] }
            else if self.site("cite").map(crate::engloutie::chest) == Some(p) { &[("journal_aren", None), ("tablette_vaelkar", None), ("worn_coin", Some(60)), ("pearl", Some(4)), ("bandage", Some(3))] }
            else if self.site("givre").map(crate::givre::supply) == Some(p) { &[("spruce_log", Some(10)), ("torch", Some(6)), ("flint", Some(2)), ("fur_hat", None)] } else { return None };
        let mut out = vec![None; crate::session::CHEST_SIZE];
        for (i, (id, n)) in list.iter().enumerate() { if let Some(it) = crate::session::item(id) { out[i * 3] = Some(crate::session::Stack { item: it.id, n: *n, wear: 0 }); } }
        Some(out)
    }

    // ------------------------------------------------------------------------------------------------------- personnages
    /// Eldran dans le monde (debout sur la place, il regarde le joueur qui approche ; il parle avec les mains) ; les
    /// fantômes de la vision ; Vaelkar quand il parle. Pendant une scène, la main du joueur se range.
    pub(crate) fn camp_draws(&self, md: &crate::actors::Models, o: &mut Vec<crate::actors::Draw>) {
        use crate::view::{mul, roll_z, trs};
        let t = self.elapsed; let put = |o: &mut Vec<crate::actors::Draw>, n: &str, m: crate::view::M4| o.push(crate::actors::Draw { m, r: md.part(n), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 });
        if self.camp.play.is_some() { o.retain(|d| !d.view); }
        for (who, pre, _) in PEOPLE { let Some(e) = self.npc(who) else { continue }; let me = self.player.p; if (e[0] - me[0]).hypot(e[2] - me[2]) >= 96.0 { continue; }
            if let Some(k) = aeth_look(who) { // les Aethériens : le modèle en voxels des habitants, tournés vers vous, qui parlent avec les mains
                let face = if who == "maitre" { crate::aetheria::forge().geants[0].1 } else { (me[0] - e[0]).atan2(me[2] - e[2]) }; let mut w = crate::aeth_pnj::posed(k, e, face, t);
                if who == "nexus" && !self.flag("aeth_nexus") { for x in w.iter_mut() { x.pose = 3; } } // NEXUS brisé : couché
                if who == "maitre" { for x in w.iter_mut() { x.pose = 5; } } // le maître des forges ne lâche pas son marteau
                o.extend(crate::aeth_pnj::draws(&w, md, me, 200.0)); continue; }
            let name = book().perso(who).map_or("", |p| p.name.as_str());
            let talking = self.camp.play.as_ref().filter(|p| p.who.as_deref() == Some(who)); let line = talking.and_then(|p| p.line()).filter(|l| l.who == name);
            let gest = match (line, talking) { (Some(l), Some(p)) => { let g = if p.complete() { 0.25 } else { 1.0 }; g * match l.mood { Mood::Inquiet => 1.2, Mood::Grave => 0.6, Mood::Sourire => 0.9, Mood::Neutre => 0.75 } } _ => 0.0 };
            let face = if (e[0] - me[0]).hypot(e[2] - me[2]) < 14.0 { (me[0] - e[0]).atan2(me[2] - e[2]) } else { 0.6 * (t * 0.07).sin() };
            let tilt = match line.map(|l| l.mood) { Some(Mood::Grave) => -0.18, Some(Mood::Inquiet) => -0.05, Some(Mood::Sourire) => 0.06, _ => -0.08 };
            let part = |k: &str| format!("{pre}{k}"); let base = trs(e[0], e[1], e[2], face, 0.0, 1.0); put(o, &part("Body"), base);
            put(o, &part("Head"), mul(&base, &trs(0.0, 1.46, 0.0, 0.12 * (t * 0.5).sin(), tilt + 0.05 * (t * 1.3).sin() * gest, 1.0)));
            put(o, &part("Arm"), mul(&base, &trs(-0.27, 1.38, 0.0, 0.0, -0.3 - 0.55 * gest * (0.5 + 0.5 * (t * 3.0).sin()), 1.0)));
            let la = mul(&base, &trs(0.27, 1.38, 0.0, 0.0, -0.25, 1.0)); put(o, &part("Arm"), la); put(o, &part("Staff"), mul(&la, &trs(0.0, -0.64, 0.05, 0.0, 0.25, 1.0))); }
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
        for (who, n) in &c.npcs { s += &format!("campagne_pnj {who} {:.2} {:.2} {:.2} {}", n.at[0], n.at[1], n.at[2], n.fixed as u8); if let Some((v, id)) = &n.village { s += &format!(" {} {} {v}", id.0, id.1); } s += "\n"; }
        for (l, x) in &c.sites { s += &format!("campagne_site {l} {} {} {} {}\n", x.o[0], x.o[1], x.o[2], x.built as u8); }
        if c.raid > 0 { s += &format!("campagne_assaut {}\n", c.raid); } if c.phase > 0 { s += &format!("campagne_phase {}\n", c.phase); }
        s
    }
    pub(crate) fn camp_load(&mut self, k: &str, a: &[&str]) {
        let f = |i: usize| a.get(i).and_then(|x| x.parse::<f64>().ok()); let c = &mut self.camp; let own: Vec<String> = a.iter().map(|x| x.to_string()).collect();
        match k {
            "campagne" => { c.started = a.get(1) == Some(&"1"); c.wait_t = f(2).unwrap_or(0.0); }
            "campagne_q" => { if let (Some(q), Some(st)) = (a.first(), a.get(1).and_then(|x| St::parse(x))) { if book().quest(q).is_some() { c.quests.insert(q.to_string(), st); } } }
            "campagne_o" => c.done.extend(own), "campagne_s" => c.seen.extend(own),
            "campagne_f" => { for x in own { if x == "ruine" { c.flags.insert("site:ruine".into()); } else { c.flags.insert(x); } } } // « ruine » : le nom d'avant
            "campagne_c" => { for x in a { if book().entry(x).is_some() && !c.codex.iter().any(|y| y == x) { c.codex.push(x.to_string()); } } }
            "campagne_r" => { if let (Some(p), Some(n)) = (a.first(), a.get(1).and_then(|x| x.parse().ok())) { c.rel.insert(p.to_string(), n); } }
            "campagne_reprise" => { if let (Some(p), Some(n)) = (a.first(), a.get(1)) { if book().nodes.contains_key(*n) { c.resume.insert(p.to_string(), n.to_string()); } } }
            "campagne_pnj" => { let g = |i: usize| a.get(i).and_then(|x| x.parse::<f64>().ok()); if let (Some(who), Some(x), Some(y), Some(z)) = (a.first(), g(1), g(2), g(3)) {
                let village = match (a.get(5).and_then(|v| v.parse().ok()), a.get(6).and_then(|v| v.parse().ok())) { (Some(vx), Some(vz)) if a.len() > 7 => Some((a[7..].join(" "), (vx, vz))), _ => None };
                c.npcs.insert(who.to_string(), Npc { at: [x, y, z], fixed: a.get(4) == Some(&"1"), village }); } }
            "campagne_phase" => c.phase = a.first().and_then(|x| x.parse().ok()).unwrap_or(0),
            "campagne_assaut" => c.raid = a.first().and_then(|x| x.parse().ok()).unwrap_or(0),
            "campagne_site" => { let g = |i: usize| a.get(i).and_then(|x| x.parse::<i32>().ok()); if let (Some(l), Some(x), Some(y), Some(z)) = (a.first(), g(1), g(2), g(3)) { c.sites.insert(l.to_string(), Site { o: [x, y, z], built: a.get(4) == Some(&"1") }); } }
            // les sauvegardes d'avant : Eldran, son village, la ruine
            "campagne_e" => { if let (Some(x), Some(y), Some(z)) = (f(0), f(1), f(2)) { let n = c.npcs.entry(ELDRAN.into()).or_default(); n.at = [x, y, z]; n.fixed = a.get(3) == Some(&"1"); } }
            "campagne_v" => { if let (Some(x), Some(z)) = (a.first().and_then(|v| v.parse().ok()), a.get(1).and_then(|v| v.parse().ok())) { c.npcs.entry(ELDRAN.into()).or_default().village = Some((a[2..].join(" "), (x, z))); } }
            "campagne_ruine" => { if let (Some(x), Some(y), Some(z)) = (f(0), f(1), f(2)) { c.sites.insert("ruine".into(), Site { o: [x as i32, y as i32, z as i32], built: a.get(3) == Some(&"1") }); } }
            _ => {}
        }
    }
}
