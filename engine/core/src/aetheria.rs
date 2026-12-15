//! Aethéria, la cité de l'Éternité : la deuxième dimension (chapitre II, phase 1 : les fondations).
//!
//! **Le système de dimensions.** Une dimension est une région du monde qu'aucun chemin ne relie au reste : loin du monde
//! principal (à 24 km et plus, que personne ne parcourt à pied), entourée d'un abîme, avec son propre générateur, son ciel,
//! ses règles (ni pluie ni neige, ni bêtes ni monstres errants, ni villages). Le joueur y garde tout : inventaire,
//! équipement, compétences, quêtes, relations ; les modifications de chaque dimension sont des modifications du monde
//! comme les autres, enregistrées avec la partie, sans risque de doublon (chaque bloc n'existe qu'à un endroit). On n'y
//! entre et on n'en sort que par ses portails. `DIMS` en tient le registre ; la troisième est réservée, sans contenu : on
//! n'y envoie jamais personne.
//!
//! **La dimension d'Aethéria** : une masse rocheuse irrégulière suspendue au-dessus du vide, la capitale en quatre niveaux
//! (le palais en haut, au nord-ouest, puis les archives, les temples et les laboratoires, l'académie et les jardins, et en
//! bas les marchés et les maisons), des avenues en rampes, des cascades d'Éther qui tombent dans l'abîme ; une plate-forme
//! d'arrivée au sud et son portail de retour ; quatre ponts monumentaux vers quatre territoires (les terres corrompues, la
//! forge des Titans, la citadelle rebelle, le sanctuaire interdit), chacun fermé par une porte d'énergie qui ne s'ouvre
//! qu'avec la campagne. On ne contourne pas une porte : on ne bâtit rien au-dessus du vide, ni près d'une porte fermée, et
//! la porte ne se creuse pas. Qui tombe dans l'abîme meurt ; son sac l'attend au dernier endroit sûr où il se tenait.
//!
//! Construit en petits volumes (des boîtes posées dans l'ordre, les dernières l'emportant), une fois pour toute la
//! dimension, puis découpé chunk par chunk. Vérifié par `tests/aetheria.rs`.
use crate::blocks::{by_name, Id, CA, CH, CX};
use crate::noise::{hash_float, Noise};
use crate::player::Voxels;
use crate::session::Session;
use std::sync::OnceLock;

/// Une dimension : son identifiant, son nom, le centre de sa région et son demi-côté ; `ready` : faux tant que son
/// contenu n'existe pas (aucun portail n'y mène alors).
pub struct Dim { pub id: &'static str, pub name: &'static str, pub center: [i32; 2], pub half: i32, pub ready: bool }
pub const DIMS: [Dim; 2] = [
    Dim { id: "aetheria", name: "Aethéria", center: [24576, 24576], half: 2048, ready: true },
    Dim { id: "au_dela", name: "Au-delà (chapitre III, à venir)", center: [-24576, 24576], half: 2048, ready: false },
];
/// La profondeur du dessous d'une terre d'Aethéria sous son dessus, à `edge_r` blocs de son bord : une pointe renversée,
/// qui plonge de plus en plus vers le cœur et s'y effile en aiguille (la capitale descend à plus de 600 blocs sous son
/// palais), hérissée d'aiguilles plus petites ; `radius` est le rayon de la terre.
pub fn under_depth(u: f64, w: f64, edge_r: f64, radius: f64) -> f64 {
    let spikes = (noise().n2(u / 11.0, w / 11.0) * 0.5 + 0.5).powi(2) * 30.0 * (edge_r / 12.0).min(1.0);
    let needle = 0.8 * radius * (edge_r / radius).min(1.0).powi(4); // l'aiguille du cœur : la pointe s'effile au milieu
    8.0 + edge_r * 0.9 + edge_r * edge_r * 0.0009 + needle + spikes + 6.0 * (noise().n2(u / 5.0, w / 5.0) * 0.5 + 0.5)
}
/// Le fond de la pointe sous ce point du monde (y, sans limite basse), s'il est sous une terre d'Aethéria. Le monde s'arrête
/// à y = 0 : ce qui est plus bas, le moteur le dessine en relief lointain (`mesher::far_mesh`).
pub fn under_tip(x: f64, z: f64) -> Option<f64> {
    let (u, w) = (x - C[0] as f64, z - C[1] as f64);
    let (t, e, r) = if let Some((t, _)) = capital_top(u, w) { let r = capital_r(w.atan2(u)); (t, (r - u.hypot(w)).max(0.0), r) }
        else if let Some((k, t)) = (0..4).find_map(|k| land_top(k, u, w).map(|t| (k, t))) { let (du, dw) = (u - LANDS[k].1[0] as f64, w - LANDS[k].1[1] as f64); let r = land_r(k, dw.atan2(du)); (t, (r - du.hypot(dw)).max(0.0), r) }
        else { let (t, e) = islet_top(u, w)?; (t, e, 30.0) };
    Some(t.floor() - under_depth(u, w, e, r))
}
/// La dimension de ce point, s'il n'est pas dans le monde principal.
pub fn dim_at(x: f64, z: f64) -> Option<&'static Dim> { DIMS.iter().find(|d| (x - d.center[0] as f64).abs() < d.half as f64 && (z - d.center[1] as f64).abs() < d.half as f64) }
pub fn inside(x: f64, z: f64) -> bool { dim_at(x, z).is_some_and(|d| d.id == "aetheria") }
const C: [i32; 2] = DIMS[0].center;

/// Les niveaux de la capitale : la ville basse (et les ponts), la ville moyenne, la ville haute, le palais.
/// La cité est une colline : six terrasses de neuf blocs, serrées, chacune tenue par un haut mur blanc et or, qui montent
/// jusqu'au palais adossé à la falaise nord ; plus on monte, plus le quartier est riche. L0 la ville
/// basse (le peuple, les marchés, le port des ponts), L1 les artisans et les citoyens, L2 les notables et les jardins,
/// L3 le savoir et les temples, L4 le pouvoir et les grandes demeures, L5 le palais.
pub const L0: i32 = 22; pub const L1: i32 = 30; pub const L2: i32 = 38; pub const L3: i32 = 46; pub const L4: i32 = 54; pub const L5: i32 = 62;
/// La hauteur d'une terrasse (huit blocs : l'île est assez basse pour que le palais monte jusqu'au plafond du monde).
pub const STEP: i32 = 8;
/// Les limites des terrasses : la distance au palais (déformée en lobes), de la plus haute à la plus basse.
const TIERS: [(f64, i32); 5] = [(76.0, L5), (110.0, L4), (142.0, L3), (171.0, L2), (200.0, L1)];
/// Le centre du palais, en coordonnées locales (le centre de la dimension en 0, 0 ; le nord vers les z négatifs).
pub const PALACE: [i32; 2] = [0, 0];
/// La place d'arrivée (au sud, sur la grande avenue qui mène au pont du sud), la plate-forme qui la domine (à l'ouest de
/// l'avenue), le portail dimensionnel (à l'est ; son origine : le milieu de son bord nord, au sol ; il regarde vers le sud)
/// et la case où l'on se tient sous son arche.
pub const PLAZA: [i32; 2] = [0, 248];
/// L'hôtel du Conseil : au nord-ouest du palais, entre les avenues de l'ouest et du nord.
pub const HALL_CONSEIL: [i32; 2] = [-88, -52];
pub const PLATFORM: [i32; 3] = [-34, L0 + 14, 253];
pub const PORTAL_O: [i32; 3] = [48, L0 + 1, 217];
pub const RETURN_PAD: [i32; 3] = [PORTAL_O[0], PORTAL_O[1] + 4, PORTAL_O[2] + 19];
/// Un endroit de la place, à l'écart du portail.
pub const PLAZA_SPOT: [i32; 3] = [PLAZA[0] + 12, L0 + 1, PLAZA[1] + 3];
/// Les quatre territoires : nom, centre local, rayon moyen.
/// Chacun au bout d'un pont droit, à l'ouest, au nord, à l'est et au sud de la capitale (les ponts suivent les axes :
/// leurs balustrades, leurs portes restent droites).
pub const LANDS: [(&str, [i32; 2], f64); 4] = [("les terres corrompues", [-570, 0], 125.0), ("la forge des Titans", [0, -580], 150.0), ("la citadelle rebelle", [590, 0], 120.0), ("le sanctuaire interdit", [0, 590], 125.0)];
/// Le décalage de chaque pont par rapport au centre, en travers de son cap : aucun, les quatre ponts sont dans l'axe des
/// quatre grandes avenues (nord, sud, est, ouest) qui partent du palais.
pub const BRIDGE_OFF: [i32; 4] = [0, 0, 0, 0];
/// Le cap de chaque pont depuis le centre (0 : ouest, 1 : nord, 2 : est, 3 : sud).
pub const BRIDGE_DIR: [[i32; 2]; 4] = [[-1, 0], [0, -1], [1, 0], [0, 1]];
/// Les avenues : leur cap depuis le palais (radians, 0 vers le sud, en tournant vers l'est) — les quatre points cardinaux.
const AVENUES: [f64; 4] = [0.0, std::f64::consts::FRAC_PI_2, std::f64::consts::PI, -std::f64::consts::FRAC_PI_2];
/// Le profil d'une grande avenue, depuis son axe : la chaussée et ses promenades (jusqu'à 8,5 blocs, aussi large que le
/// tablier des ponts), le canal (de 9 à 11), sa margelle (jusqu'à 12).
pub const AV_ROAD: f64 = 8.5; pub const AV_CANAL: f64 = 11.0; pub const AV_HALF: f64 = 12.0;

fn noise() -> &'static Noise { static N: OnceLock<Noise> = OnceLock::new(); N.get_or_init(|| Noise::new(0x7AE7)) }
pub(crate) fn id(n: &str) -> Id { by_name(n).unwrap_or_else(|| panic!("bloc inconnu : {n}")) }

/// Le rayon de la capitale dans la direction `a` (vue du centre) : une masse irrégulière, plus longue d'est en ouest.
pub fn capital_r(a: f64) -> f64 { 300.0 + 22.0 * (2.0 * a + 0.6).sin() + 14.0 * (3.0 * a + 2.2).sin() + 7.0 * (7.0 * a + 1.0).sin() }
fn land_r(k: usize, a: f64) -> f64 { let r = LANDS[k].2; let base = r * (1.0 + 0.16 * (2.0 * a + k as f64).sin() + 0.1 * (3.0 * a + 1.7 * k as f64).sin() + 0.05 * (6.0 * a + k as f64 * 0.5).sin());
    if k != 1 { return base; }
    // la Forge des Titans : l'île s'étend jusqu'au pied de son grand volcan (le cercle de sa base, vu depuis le centre)
    let (vx, vz) = (VOLCAN.0[0] as f64, VOLCAN.0[1] as f64); let (d, av) = (vx.hypot(vz), vz.atan2(vx)); let s = d * (a - av).sin(); let r2 = VOLCAN.1 * 0.97;
    if s.abs() >= r2 { return base; } base.max(d * (a - av).cos() + (r2 * r2 - s * s).sqrt()) }
/// Le grand volcan de la Forge des Titans (la forge d'Héphaïstos) : son centre (par rapport à celui du territoire), le rayon
/// de sa base, sa hauteur, le rayon et la profondeur de son cratère (où dort un lac de lave).
pub const VOLCAN: ([i32; 2], f64, f64, f64, f64) = ([0, -150], 112.0, 178.0, 19.0, 26.0);
/// Les petits volcans de la Forge (centre relatif, rayon, hauteur) : un cratère de lave au sommet ; et ses lacs de lave
/// (centre relatif, rayon) : une cuvette où la lave affleure.
const CONES: [([i32; 2], f64, f64); 4] = [([-104, -30], 24.0, 38.0), ([108, -40], 26.0, 46.0), ([-98, 62], 19.0, 28.0), ([102, 66], 21.0, 33.0)];
const LACS: [([i32; 2], f64); 3] = [([78, -14], 9.0), ([-80, -12], 10.0), ([44, 82], 8.0)];
/// Le relief que la Forge ajoute à son île en (u, w) local : le grand volcan et son cratère, les petits volcans, les lacs ;
/// et le niveau où affleure la lave, s'il y en a là.
fn forge_relief(u: f64, w: f64) -> (f64, Option<f64>) {
    let c = LANDS[1].1; let (x, z) = (u - c[0] as f64, w - c[1] as f64); let (mut h, mut lava) = (0.0, None::<f64>);
    let (vc, vr, vh, cr, cd) = VOLCAN; let dv = (x - vc[0] as f64).hypot(z - vc[1] as f64);
    if dv < vr { let t = 1.0 - dv / vr; let rough = 3.0 * noise().n2(u / 9.0 + 40.0, w / 9.0) * t + 5.0 * noise().n2((z - vc[1] as f64).atan2(x - vc[0] as f64) * 3.0, dv / 14.0) * t;
        let rim = vh * (1.0 - cr / vr).powf(1.5);
        if dv < cr { let floor = rim - cd; h = floor + (rim - floor) * (dv / cr).powi(4); lava = Some(floor + cd * 0.45); } else { h = vh * t.powf(1.5) + rough; } }
    for (p, r, ht) in CONES { let d = (x - p[0] as f64).hypot(z - p[1] as f64); if d < r { let t = 1.0 - d / r; let cr = r * 0.22;
        let top = ht * (1.0 - cr / r).powf(1.3); let hh = if d < cr { top - 3.0 } else { ht * t.powf(1.3) }; if hh > h { h = hh; } if d < cr { lava = Some(top - 1.0); } } }
    for (p, r) in LACS { let d = (x - p[0] as f64).hypot(z - p[1] as f64); if d < r + 2.0 { h -= 4.0 * (1.0 - (d / (r + 2.0)).powi(2)); if d < r { lava = Some(lava.unwrap_or(-0.5).max(-0.5)); } } }
    (h, lava)
}
/// Le niveau (absolu) où affleure la lave en (u, w) local, dans la Forge : le cratère, les petits volcans, les lacs.
pub fn forge_lava(u: f64, w: f64) -> Option<i32> { let base = land_base(1, u, w)?; forge_relief(u, w).1.map(|l| (base + l).floor() as i32) }
/// Distance au palais, déformée : les terrasses dessinent des lobes, pas des anneaux.
fn terrace_d(u: f64, w: f64) -> f64 { let (du, dw) = (u - PALACE[0] as f64, w - PALACE[1] as f64); let a = dw.atan2(du); du.hypot(dw) * (1.0 + 0.07 * (3.0 * a + 0.8).sin() + 0.03 * (5.0 * a + 2.0).sin()) + 3.0 * noise().n2(u / 40.0, w / 40.0) }
/// Le niveau en marches (hors avenues) et en rampe douce (sur les avenues : un demi-bloc par pas).
fn level_of(d: f64) -> i32 { TIERS.iter().find(|t| d < t.0).map_or(L0, |t| t.1) }
fn ramp_of(d: f64) -> f64 {
    // une rampe de dix-huit pas (un demi-bloc par pas) de part et d'autre de chaque mur de terrasse
    for (k, (at, hi)) in TIERS.iter().enumerate() { let lo = TIERS.get(k + 1).map_or(L0, |t| t.1); let t = (at + 9.0 - d) / 18.0; if (0.0..=1.0).contains(&t) { return lo as f64 + (hi - lo) as f64 * t; } }
    level_of(d) as f64
}
/// Sur une avenue ? (à moins de `half` blocs de son axe, au-delà du palais)
fn on_avenue(u: f64, w: f64, half: f64) -> bool {
    av_dist(u, w).is_some_and(|p| p <= half)
}
/// La distance à l'axe de la grande avenue la plus proche (au-delà du palais), s'il y en a une à moins de quinze blocs.
pub(crate) fn av_dist(u: f64, w: f64) -> Option<f64> {
    let (du, dw) = (u - PALACE[0] as f64, w - PALACE[1] as f64); if du.hypot(dw) < 50.0 { return None; }
    AVENUES.iter().filter_map(|a| { let (s, c) = (a.sin(), a.cos()); (du * s + dw * c > 0.0).then(|| (du * c - dw * s).abs()) }).filter(|p| *p < 15.0).reduce(f64::min)
}


/// Le dessus de l'île de la capitale en ce point (local), s'il y a de l'île : (hauteur du sol, est-ce une avenue).
pub fn capital_top(u: f64, w: f64) -> Option<(f64, bool)> {
    let r = u.hypot(w); if r > capital_r(w.atan2(u)) { return None; }
    if (u - PLAZA[0] as f64).hypot(w - PLAZA[1] as f64) < 30.0 || (u - PORTAL_O[0] as f64).abs() <= 21.0 && w >= PORTAL_O[2] as f64 - 1.0 && w <= PLAZA[1] as f64 + 12.0
        || (u - PLATFORM[0] as f64).abs() <= 10.0 && w >= PLATFORM[2] as f64 - 36.0 && w <= PLATFORM[2] as f64 + 10.0 { return Some((L0 as f64, true)); }
    let d = terrace_d(u, w); if on_avenue(u, w, AV_HALF) { Some((ramp_of(d), true)) } else { Some(((level_of(d) + relief(u, w, d)) as f64, false)) }
}
/// Le relief d'une terrasse : çà et là une butte d'un étage plus haute, ou une place en contrebas d'un étage — sauf au
/// sommet (le palais et la ville haute restent les plus hauts), sur les avenues, à la place d'arrivée et au bord de l'île.
fn relief(u: f64, w: f64, d: f64) -> i32 {
    let base = level_of(d); if base >= L4 || d < 84.0 || u.hypot(w) > capital_r(w.atan2(u)) - 14.0 { return 0; }
    let n = noise().n2(u / 46.0 + 31.0, w / 46.0 - 17.0); if n > 0.4 { STEP } else if n < -0.45 && base > L0 { -STEP } else { 0 }
}
pub fn land_top(k: usize, u: f64, w: f64) -> Option<f64> {
    let (du, dw) = (u - LANDS[k].1[0] as f64, w - LANDS[k].1[1] as f64); let r = du.hypot(dw); if r > land_r(k, dw.atan2(du)) { return None; }
    let base = land_base(k, u, w)?; Some(if k == 1 { (base + forge_relief(u, w).0).min(CH as f64 - 8.0).floor() } else { base.floor() })
}
/// Le relief doux d'un territoire, avant ce qu'y ajoute la Forge.
fn land_base(k: usize, u: f64, w: f64) -> Option<f64> {
    let (du, dw) = (u - LANDS[k].1[0] as f64, w - LANDS[k].1[1] as f64); let r = du.hypot(dw); if r > land_r(k, dw.atan2(du)) { return None; }
    let hill = (noise().n2(u / 70.0 + k as f64 * 9.0, w / 70.0) * 0.5 + 0.5) * [6.0, 9.0, 12.0, 8.0][k] * (r / 60.0).min(1.0); Some(L0 as f64 + hill)
}

/// Une boîte de blocs (bornes incluses), en coordonnées locales.
#[derive(Clone, Copy)] pub(crate) struct Piece { a: [i32; 3], b: [i32; 3], id: Id }
struct Layout { pieces: Vec<Piece>, grid: std::collections::HashMap<(i32, i32), Vec<u32>>, gates: Vec<Gate>, placed: Vec<(&'static str, [i32; 2], i32, u8)>, ruins: Vec<Ruin>, forge: Forge, cit: Citadelle, inf: Infini, prof: Profondeurs }
/// Un édifice que la corruption ronge (les Terres corrompues) : son emprise locale, le niveau de son sol, sa hauteur.
#[derive(Clone, Copy)] struct Ruin { r: [i32; 4], y: i32, h: i32, seed: i32, /** brûlé et abandonné (la Citadelle), pas rongé par la corruption : pas de cristal */ burnt: bool }
/// Une porte de pont : la barrière (les cases d'énergie, à ôter à l'ouverture) et la zone protégée autour.
#[derive(Clone)] pub struct Gate { pub barrier: Vec<[i32; 3]>, pub zone: ([i32; 3], [i32; 3]) }

pub(crate) struct B { pub(crate) p: Vec<Piece>, /** les édifices posés : nom, origine, niveau, orientation */ pub(crate) placed: Vec<(&'static str, [i32; 2], i32, u8)>, ruins: Vec<Ruin>, forge: Forge, cit: Citadelle, inf: Infini, prof: Profondeurs }
impl B {
    pub(crate) fn put_id(&mut self, a: [i32; 3], b: [i32; 3], id: Id) { self.p.push(Piece { a: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], b: [a[0].max(b[0]), a[1].max(b[1]).min(CH as i32 - 1), a[2].max(b[2])], id }); }
    pub(crate) fn put(&mut self, a: [i32; 3], b: [i32; 3], n: &str) { let id = id(n); self.p.push(Piece { a: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], b: [a[0].max(b[0]), a[1].max(b[1]).min(CH as i32 - 1), a[2].max(b[2])], id }); }
    pub(crate) fn air(&mut self, a: [i32; 3], b: [i32; 3]) { self.p.push(Piece { a: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], b: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])], id: 0 }); }
    pub(crate) fn n(&mut self, x: i32, y: i32, z: i32, n: &str) { self.put([x, y, z], [x, y, z], n); }
    /// Ce qui est posé en c pour l'instant, parmi les pièces posées depuis `depuis` (la dernière qui le couvre ; 0, l'air,
    /// sinon).
    pub(crate) fn quoi(&self, c: [i32; 3], depuis: usize) -> Id { for q in self.p[depuis.min(self.p.len())..].iter().rev() { if (0..3).all(|i| q.a[i] <= c[i] && c[i] <= q.b[i]) { return q.id; } } 0 }
}

fn layout() -> &'static Layout {
    static L: OnceLock<Layout> = OnceLock::new();
    L.get_or_init(|| {
        let mut b = B { p: Vec::new(), placed: Vec::new(), ruins: Vec::new(), forge: Forge::default(), cit: Citadelle::default(), inf: Infini::default(), prof: Profondeurs::default() }; let mut gates = Vec::new();
        city(&mut b); { let p = profondeurs::build(&mut b); b.prof = p; } if catalogue_on() { catalogue(&mut b); } galerie(&mut b); for k in 0..4 { land(&mut b, k); gates.push(bridge(&mut b, k)); }
        let mut grid: std::collections::HashMap<(i32, i32), Vec<u32>> = Default::default();
        for (i, p) in b.p.iter().enumerate() { for gx in (p.a[0] + C[0]).div_euclid(CX as i32)..=(p.b[0] + C[0]).div_euclid(CX as i32) { for gz in (p.a[2] + C[1]).div_euclid(CX as i32)..=(p.b[2] + C[1]).div_euclid(CX as i32) { grid.entry((gx, gz)).or_default().push(i as u32); } } }
        Layout { pieces: b.p, grid, gates, placed: b.placed, ruins: b.ruins, forge: b.forge, cit: b.cit, inf: b.inf, prof: b.prof }
    })
}
pub fn gates() -> &'static [Gate] { &layout().gates }
/// Où est posé l'édifice `name` (le premier de ce nom, le plus près du palais) : son emprise (u0, w0, u1, w1 locaux), le
/// niveau de son sol et sa hauteur. Pour les quêtes (« infiltrer l'hôtel du Conseil »).
pub fn placed(name: &str) -> Option<([i32; 4], i32, i32)> {
    let m = crate::aeth_patrons::MODELS.iter().find(|m| m.name == name)?;
    layout().placed.iter().filter(|p| p.0 == name).map(|&(_, o, y, rot)| { let (_, d, h) = m.size; let half = (d - 1) / 2; let (bu, bw) = match rot % 4 { 0 => (0, half), 1 => (half, 0), 2 => (0, -half), _ => (-half, 0) };
        (place_of(m, o[0] + bu, o[1] + bw, rot).0, y, h) }).min_by_key(|(r, _, _)| (r[0] + r[2]).pow(2) + (r[1] + r[3]).pow(2))
}
/// L'origine du modèle du palais de l'Éternité (local) : le point (u, v, w) = (0, 0, 0) du repère de `aeth_palais.rs`.
pub fn palais_origine() -> [i32; 3] { let m = crate::aeth_patrons::MODELS.iter().find(|m| m.name == "palais de l'Éternité").unwrap(); let (_, o) = place_of(m, PALACE[0], PALACE[1], 0); [o[0], L5 + 1, o[1]] }
/// Les intérieurs dont on relève la clarté (coins en coordonnées du monde, niveau de jour minimal) : le palais de
/// l'Éternité, du premier sous-sol aux toits (pas le sanctuaire du Prisme, qui reste dans la pénombre). Le jour n'entre
/// dans le jeu que par le haut ; sous un plafond, une grande salle restait sombre. Le maillage (`mesher`) y donne au jour
/// au moins ce niveau, comme une lumière diffuse : la clarté suit l'heure (la nuit, il y fait sombre), sans lanterne.
pub fn interieurs() -> &'static [([i32; 3], [i32; 3], u8)] {
    static I: std::sync::OnceLock<Vec<([i32; 3], [i32; 3], u8)>> = std::sync::OnceLock::new();
    I.get_or_init(|| { let (a, b) = (world(palais(-44, -5, 1)), world(palais(44, 45, 66))); vec![([a[0].min(b[0]), a[1], a[2].min(b[2])], [a[0].max(b[0]), b[1], a[2].max(b[2])], 12)] })
}
/// Un point du repère du palais (u, v, w) en coordonnées locales de la capitale.
pub fn palais(u: i32, v: i32, w: i32) -> [i32; 3] { let o = palais_origine(); [o[0] + u, o[1] + v, o[2] + w] }
/// Le même, mais l'exemplaire le plus proche du point local `at` (le laboratoire des Terres corrompues, pas celui de la ville).
pub fn placed_near(name: &str, at: [i32; 2]) -> Option<([i32; 4], i32, i32)> { near_in(&layout().placed, name, at) }
fn near_in(list: &[(&'static str, [i32; 2], i32, u8)], name: &str, at: [i32; 2]) -> Option<([i32; 4], i32, i32)> {
    let m = crate::aeth_patrons::MODELS.iter().find(|m| m.name == name)?;
    list.iter().filter(|p| p.0 == name).map(|&(_, o, y, rot)| { let (_, d, h) = m.size; let half = (d - 1) / 2; let (bu, bw) = match rot % 4 { 0 => (0, half), 1 => (half, 0), 2 => (0, -half), _ => (-half, 0) };
        (place_of(m, o[0] + bu, o[1] + bw, rot).0, y, h) }).min_by_key(|(r, _, _)| (r[0] + r[2] - 2 * at[0]).pow(2) + (r[1] + r[3] - 2 * at[1]).pow(2))
}
/// Le relief d'un territoire en un point local (le niveau du sol), s'il y a de la terre là.
pub fn land_height(k: usize, u: f64, w: f64) -> Option<i32> { land_top(k, u, w).map(|y| y as i32) }
/// La façade d'un édifice tournée vers `f` : l'axe qui la traverse (0 : x, 2 : z), sa ligne, le sens vers le dehors, son étendue.
fn front_of(r: [i32; 4], f: [i32; 2]) -> (usize, i32, i32, i32, i32) {
    if f[0] != 0 { (0, if f[0] > 0 { r[2] } else { r[0] }, f[0], r[1], r[3]) } else { (2, if f[1] > 0 { r[3] } else { r[1] }, f[1], r[0], r[2]) }
}
/// La Forge des Titans (deuxième territoire, acte III) : devant chacun de ses trois édifices (la centrale, l'atelier,
/// l'arsenal), une bande de dalles de détection qui donne l'alarme, et à côté, la console de son relais (un levier la coupe) ;
/// la grille scellée de l'arsenal ; l'automate brisé de l'atelier ; les trois composants qui le répareront. Local.
#[derive(Clone, Debug, Default)]
pub struct Forge { pub relais: [[i32; 3]; 3], pub dalles: [Vec<[i32; 3]>; 3], pub grille: Vec<[i32; 3]>, pub nexus: [i32; 3], pub pieces: [[i32; 3]; 3], pub porte: [i32; 3],
    /** les géants forgerons : où ils se tiennent (local, les pieds), tournés vers leur enclume */ pub geants: Vec<([f64; 3], f64)>,
    /** l'entrée de la forge d'Héphaïstos, dans le flanc du grand volcan (local, le sol) */ pub antre: [i32; 3],
    /** les maisons de géants puis les temples (local, leur centre) */ pub lieux: Vec<(i32, i32)>,
    /** la Forge primordiale, sous le grand volcan (acte III, quête 12) */ pub primo: Primo }
/// La Forge primordiale : une salle ronde creusée sous le grand volcan, où l'on fondit le premier Titan. On y descend par un
/// escalier en colimaçon qui s'ouvre dans la halle d'Héphaïstos (une grille le ferme tant que le maître des forges n'a pas
/// parlé) ; une douve de lave en fait le tour, quatre ponts la franchissent ; au centre, le moule du Titan ; entre la douve et
/// la paroi, quatre vannes de trempe. Local.
#[derive(Clone, Debug, Default)]
pub struct Primo { /** le centre du moule (le sol, où l'on marche) */ pub centre: [i32; 3], /** la grille du haut de l'escalier */ pub porte: Vec<[i32; 3]>,
    /** la grille du bas, qui retombe pendant le combat */ pub grille: Vec<[i32; 3]>, /** les quatre vannes de trempe (leviers) */ pub vannes: Vec<[i32; 3]>,
    /** l'emprise de la salle (coins, local) */ pub lo: [i32; 3], pub hi: [i32; 3] }
pub fn forge() -> &'static Forge { &layout().forge }
mod citadelle;
mod prison;
mod infini;
pub use infini::{Colonne, Infini, ANCRE_H};
mod profondeurs;
pub use profondeurs::{Profondeurs, SOLS};
/// Les profondeurs du Puits (acte VI).
pub fn profondeurs() -> &'static Profondeurs { &layout().prof }
/// Sous la place du Puits, là où les profondeurs descendent jusqu'au fond du monde (coordonnées locales) : la roche des
/// chunks y va jusqu'à y = 0, et la pointe dessinée en relief lointain s'arrête dessous (ailleurs, elle remonte jusqu'à
/// y = 10 dans la roche pour qu'aucun jour ne s'ouvre ; ici, elle traverserait les salles).
pub fn sous_les_profondeurs(u: f64, w: f64) -> bool { (PLAZA[0] as f64 - 90.0..PLAZA[0] as f64 + 32.0).contains(&u) && (PLAZA[1] as f64 - 62.0..PLAZA[1] as f64 + 32.0).contains(&w) }
/// Le Sanctuaire interdit et le Temple de l'Infini (acte V).
pub fn infini() -> &'static Infini { &layout().inf }
pub use prison::Prison;
pub use citadelle::Citadelle;
/// La Citadelle rebelle (territoire III) : ses lieux, pour le récit et la population.
pub fn citadelle() -> &'static Citadelle { &layout().cit }
/// La place des gens de la Citadelle rebelle (local, au sol) : Kessa, la cheffe des rebelles, et les trois témoins.
pub fn cit_spot(who: &str) -> Option<[i32; 3]> { let c = citadelle(); match who { "kessa" => Some(c.kessa), "oren" => Some(c.temoins[0]), "lise" => Some(c.temoins[1]), "brann" => Some(c.temoins[2]), "iriane" => Some(c.cachots.mere), "iriane_libre" => Some([c.kessa[0] + 2, c.kessa[1], c.kessa[2] + 3]), _ => None } }
const FORGE_HALLS: [&str; 3] = ["centrale d'Éther", "atelier d'automates", "arsenal"];
fn forge_build(b: &mut B) {
    let k = 1; let back = [-BRIDGE_DIR[k][0], -BRIDGE_DIR[k][1]]; let mut fo = Forge::default(); let g = |u: i32, w: i32| land_top(k, u as f64 + 0.5, w as f64 + 0.5).map_or(L0, |y| y as i32);
    let halls: Vec<Option<([i32; 4], i32)>> = FORGE_HALLS.iter().map(|n| near_in(&b.placed, n, LANDS[k].1).map(|(r, y, _)| (r, y))).collect();
    // d'abord les bandes de dalles, au pied des perrons : quatre rangs, de part et d'autre
    for (i, h) in halls.iter().enumerate() { let Some((r, _)) = *h else { continue }; let (along, edge, sgn, q0, q1) = front_of(r, back); let at = |e: i32, q: i32| if along == 0 { (e, q) } else { (q, e) };
        for d in 5..=8 { for q in q0 - 2..=q1 + 2 { let (u, w) = at(edge + d * sgn, q); let gy = g(u, w); b.air([u, gy + 1, w], [u, gy + 3, w]); b.n(u, gy, w, "aether_rune"); fo.dalles[i].push([u, gy, w]); } } }
    let on_band = |fo: &Forge, u: i32, w: i32| fo.dalles.iter().flatten().any(|d| (d[0] - u).abs() <= 2 && (d[2] - w).abs() <= 2);
    for (i, h) in halls.iter().enumerate() { let Some((r, y)) = *h else { continue }; let (along, edge, sgn, q0, q1) = front_of(r, back); let at = |e: i32, q: i32| if along == 0 { (e, q) } else { (q, e) };
        // la console du relais, à côté de la bande (du côté où ne passe aucune autre bande) : un pilier d'alliage, une lueur, le levier devant
        let (eo, q) = [(7, q1 + 7), (7, q0 - 7), (7, q1 + 10), (7, q0 - 10), (12, (q0 + q1) / 2 + 4), (12, (q0 + q1) / 2 - 4), (14, q1)].into_iter().find(|&(eo, q)| { let (u, w) = at(edge + eo * sgn, q); let (lu, lw) = at(edge + (eo + 1) * sgn, q); !on_band(&fo, u, w) && !on_band(&fo, lu, lw) }).unwrap_or((7, q1 + 7));
        let (u, w) = at(edge + eo * sgn, q); let gy = g(u, w); b.air([u - 1, gy + 1, w - 1], [u + 1, gy + 4, w + 1]); b.put([u, gy - 2, w], [u, gy + 2, w], "aether_alloy"); b.n(u, gy + 3, w, "crystal_blue");
        let (lu, lw) = at(edge + (eo + 1) * sgn, q); let lever = crate::shapes::variant(id("lever"), crate::shapes::facing_of(-(lu - u) as f64, -(lw - w) as f64), false, false, false);
        b.air([lu, g(lu, lw) + 1, lw], [lu, g(lu, lw) + 3, lw]); b.p.push(Piece { a: [lu, g(lu, lw) + 1, lw], b: [lu, g(lu, lw) + 1, lw], id: lever }); fo.relais[i] = [lu, g(lu, lw) + 1, lw];
        let mid = (q0 + q1) / 2; let (cu, cw) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        match i {
            0 => fo.pieces[0] = [cu, y + 5, cw], // le noyau d'Éther, au cœur de la centrale
            1 => { fo.nexus = [cu, y + 4, cw]; let (pu, pw) = at(edge - 6 * sgn, q0 + 3); fo.pieces[2] = [pu, y + 5, pw]; } // l'automate brisé ; le circuit, sur un établi
            _ => { // l'arsenal : sa façade fermée d'une grille, sur la dernière marche du perron
                for q in q0..=q1 { let (u, w) = at(edge + sgn, q); b.put([u, y + 4, w], [u, y + 8, w], "iron_bars"); fo.grille.push([u, y + 4, w]); }
                let (u, w) = at(edge + sgn, mid); fo.porte = [u, y + 4, w]; }
        }
    }
    // l'engrenage d'Aether : au pied d'une forge à ciel ouvert, à l'écart (un foyer, une enclume, des caisses)
    let c = LANDS[k].1; let side = [-back[1], back[0]]; let (u, w) = (c[0] + side[0] * -34 + back[0] * -30, c[1] + side[1] * -34 + back[1] * -30); let gy = g(u, w);
    b.air([u - 3, gy + 1, w - 3], [u + 3, gy + 5, w + 3]); b.put([u - 3, gy, w - 3], [u + 3, gy, w + 3], "slate"); b.put([u + 2, gy + 1, w - 2], [u + 2, gy + 2, w - 2], "magma"); b.n(u - 2, gy + 1, w + 2, "anvil"); b.n(u + 2, gy + 1, w + 2, "crate"); b.n(u - 2, gy + 1, w - 2, "crate");
    fo.pieces[1] = [u, gy + 2, w];
    // les forges des géants : une aire d'obsidienne, une enclume à leur taille (le métal y rougeoie), un foyer de pierre noire
    // et sa cheminée, la gueule pleine de magma ; le géant face à son enclume, le foyer à sa gauche
    // la forge d'Héphaïstos, au cœur du grand volcan, face à la Forge : une tranchée puis un tunnel de onze blocs sur douze,
    // sous une arche de pierre noire entre deux braseros, qui mène à la grande halle creusée dans la montagne (41 sur 37,
    // 28 de haut). Au fond, le foyer du maître des forges, sa gueule de magma, son enclume ; de part et d'autre, deux autres
    // géants à leurs enclumes ; au milieu, un fleuve de lave qu'enjambent deux ponts de basalte ; quatre colonnes ; des
    // veines de magma dans les parois.
    { let v = [c[0] + VOLCAN.0[0], c[1] + VOLCAN.0[1]]; let dir = { let (dx, dz) = ((c[0] - v[0]) as f64, (c[1] - v[1]) as f64); let l = dx.hypot(dz); (dx / l, dz / l) };
        let at = |d: f64, q: f64| ((v[0] as f64 + dir.0 * d - dir.1 * q).round() as i32, (v[1] as f64 + dir.1 * d + dir.0 * q).round() as i32);
        let cell = |b: &mut B, d: i32, q: i32, y0: i32, y1: i32, name: &str| { let (x, z) = at(d as f64, q as f64); if name == "air" { b.air([x, y0, z], [x, y1, z]); } else { b.put([x, y0, z], [x, y1, z], name); } };
        let vr = VOLCAN.1 as i32; let (eu, ew) = at(VOLCAN.1 - 4.0, 0.0); let fy = land_top(k, eu as f64 + 0.5, ew as f64 + 0.5).map_or(L0, |y| y as i32);
        for d in 48..=vr + 3 { for q in -5..=5 { cell(b, d, q, fy + 1, fy + 12, "air"); cell(b, d, q, fy, fy, "basalt"); } }
        for q in -7i32..=7 { for h in 0..=14 { if q.abs() >= 6 || h >= 13 { cell(b, vr - 10, q, fy + h, fy + h, "stone_bricks_dark"); } } } // l'arche
        for q in [-8, 8] { cell(b, vr - 9, q, fy + 1, fy + 1, "brazier_stand"); }
        for d in 14..=50 { for q in -20..=20 { cell(b, d, q, fy + 1, fy + 28, "air"); cell(b, d, q, fy, fy, "obsidian"); } }
        for d in 31..=33 { for q in -20i32..=20 { if (8..=12).contains(&q.abs()) { continue; } cell(b, d, q, fy - 3, fy - 3, "obsidian"); cell(b, d, q, fy - 2, fy, "lava"); } } // le fleuve de lave et ses ponts
        for (d0, q0) in [(39, -13), (39, 10)] { for d in d0..d0 + 4 { for q in q0..q0 + 4 { cell(b, d, q, fy + 1, fy + 28, "basalt"); } } }
        for q in (-20..=20).step_by(5) { cell(b, 50, q, fy + 2, fy + 22, "magma"); } for d in (16..=48).step_by(6) { for q in [-21, 21] { cell(b, d, q, fy + 2, fy + 20, "magma"); } }
        for q in -7..=7 { for d in 14..=16 { cell(b, d, q, fy + 1, fy + 18, "stone_bricks_dark"); } } for q in -4..=4 { cell(b, 16, q, fy + 1, fy + 5, "magma"); } // le foyer du maître
        let anvil = |b: &mut B, d0: i32, q0: i32| { for d in d0..=d0 + 1 { for q in q0 - 1..=q0 + 1 { cell(b, d, q, fy + 1, fy + 1, "iron_block"); } } cell(b, d0, q0, fy + 1, fy + 1, "magma"); };
        anvil(b, 20, 0); anvil(b, 22, -15); anvil(b, 22, 15);
        // le fleuve de lave du milieu, dans la longueur de la halle : il vient de l'entrée et se jette dans un bassin au pied du
        // foyer du maître (qu'il nourrit) ; deux ponts de basalte l'enjambent
        for d in 26..=49 { for q in -2..=2 { if d == 37 || d == 44 { cell(b, d, q, fy, fy, "basalt"); cell(b, d, q, fy - 1, fy - 1, "obsidian"); continue; } cell(b, d, q, fy - 3, fy - 3, "obsidian"); cell(b, d, q, fy - 2, fy, "lava"); } }
        for d in 26..=28 { for q in -4..=4 { cell(b, d, q, fy - 3, fy - 3, "obsidian"); cell(b, d, q, fy - 2, fy, "lava"); } }
        // les coulées : la lave sourd d'une fente de la paroi (des sources), tombe en colonne (une coulée qui chute, comme
        // l'eau) et finit dans sa vasque ; deux autres tombent du plafond dans le fleuve. Ce sont de vrais écoulements : rien ne
        // bouge tant que rien ne change autour, et si quelque chose change, l'automate les recalcule sans qu'elles débordent.
        for (d, q) in [(20, -21), (29, 21), (41, -21), (46, 21), (24, 21), (35, -21)] { let side = if q < 0 { 1 } else { -1 };
            cell(b, d, q, fy + 23, fy + 26, "lava"); cell(b, d - 1, q, fy + 24, fy + 25, "lava"); cell(b, d + 1, q, fy + 25, fy + 25, "lava"); // la fente
            cell(b, d, q + side, fy + 24, fy + 24, "lava_6"); cell(b, d, q + side, fy + 1, fy + 23, "lava_7"); // la chute
            for dd in -2..=2 { for qq in 1..=5 { cell(b, d + dd, q + side * qq, fy - 2, fy - 2, "obsidian"); cell(b, d + dd, q + side * qq, fy - 1, fy, "lava"); } } } // la vasque
        for d in [32, 40] { cell(b, d, 0, fy + 29, fy + 29, "lava"); cell(b, d, 0, fy + 1, fy + 28, "lava_7"); }
        // des braseros le long des allées, pour y voir clair
        for d in (18..=48).step_by(6) { for q in [-8, 8, -17, 17] { if (31..=33).contains(&d) { continue; } cell(b, d, q, fy + 1, fy + 1, "brazier_stand"); } }
        let yaw = (-dir.0).atan2(-dir.1); for (d, q) in [(24.5, 0.0), (26.5, -15.0), (26.5, 15.0)] { let (gu, gw) = at(d, q); fo.geants.push(([gu as f64 + 0.5, fy as f64 + 1.0, gw as f64 + 0.5], yaw)); }
        // La Forge primordiale, au cœur du volcan : une tour d'escalier se dresse dans la halle (à gauche du foyer du maître), son
        // colimaçon monte de 32 marches et perce la voûte ; un couloir mène à la salle ronde, sous le cratère. Le dessous de l'île
        // est trop proche pour creuser plus bas : la salle est au-dessus de la halle, dans la roche pleine du cône.
        { let (sd, sq) = (17.0f64, -13.0f64); let (pd, pq) = (-6.0f64, 0.0f64); let pf = fy + 32; let steps = 14.0; let tau = std::f64::consts::TAU;
            let mut pr = Primo { centre: { let (x, z) = at(pd, pq); [x, pf + 1, z] }, ..Default::default() };
            // la salle : une coupole (22 de haut au centre, 14 au bord), une paroi de basalte veinée de magma
            for d in -29..=17 { for q in -23..=23 { let r = (d as f64 - pd).hypot(q as f64 - pq); if r > 22.5 { continue; } let roof = pf + 1 + (22.0 - 8.0 * (r / 20.0).powi(2)) as i32;
                if r > 20.5 { let a = (q as f64 - pq).atan2(d as f64 - pd); let vein = (a * 12.0 / tau).fract().abs() < 0.08; cell(b, d, q, pf - 3, roof + 2, if vein { "magma" } else { "basalt" }); continue; }
                cell(b, d, q, pf - 3, pf - 1, "basalt"); cell(b, d, q, pf, pf, "obsidian"); cell(b, d, q, pf + 1, roof, "air"); cell(b, d, q, roof + 1, roof + 3, "basalt");
                let bridge = (d as f64 - pd).abs() <= 1.0 || (q as f64 - pq).abs() <= 1.0;
                if (13.0..=16.0).contains(&r) && !bridge { cell(b, d, q, pf - 2, pf - 2, "obsidian"); cell(b, d, q, pf - 1, pf, "lava"); } // la douve
                else if r < 6.5 { cell(b, d, q, pf, pf, if r < 1.6 { "magma" } else if r > 5.5 { "iron_block" } else { "brass" }); } } } // le moule du Titan
            // les coulées du plafond dans la douve, quatre braseros au bord du moule, et entre la douve et la paroi, les vannes
            for k in 0..4 { let a = (k as f64 + 0.5) * tau / 4.0; let (d, q) = ((pd + a.cos() * 14.5).round() as i32, (pq + a.sin() * 14.5).round() as i32);
                let roof = pf + 1 + (22.0 - 8.0 * (14.5f64 / 20.0).powi(2)) as i32; cell(b, d, q, roof + 1, roof + 1, "lava"); cell(b, d, q, pf + 1, roof, "lava_7");
                let (d2, q2) = ((pd + a.cos() * 8.0).round() as i32, (pq + a.sin() * 8.0).round() as i32); cell(b, d2, q2, pf + 1, pf + 1, "brazier_stand");
                let (vd, vq) = ((pd + a.cos() * 18.5).round() as i32, (pq + a.sin() * 18.5).round() as i32); let (vx, vz) = at(vd as f64, vq as f64); let (cx, cz) = at(pd, pq);
                let lever = crate::shapes::variant(id("lever"), crate::shapes::facing_of((cx - vx) as f64, (cz - vz) as f64), false, false, false);
                b.p.push(Piece { a: [vx, pf + 1, vz], b: [vx, pf + 1, vz], id: lever }); pr.vannes.push([vx, pf + 1, vz]);
                let (wd, wq) = ((pd + a.cos() * 20.0).round() as i32, (pq + a.sin() * 20.0).round() as i32); cell(b, wd, wq, pf + 1, pf + 3, "iron_block"); cell(b, wd, wq, pf + 4, pf + 4, "crystal_blue"); }
            // la tour : un pilier, des marches en colimaçon (14 par tour, de 1 à 32), un palier en haut ; une porte grillée en bas
            for d in -5..=5 { for q in -5..=5 { let (dd, dq) = (d as f64, q as f64); let r = dd.hypot(dq); let (cd, cq) = ((sd + dd) as i32, (sq + dq) as i32); if r > 4.8 { continue; }
                let a = dq.atan2(dd); let sct = (a.rem_euclid(tau) / (tau / steps)) as i32;
                if r > 3.6 { cell(b, cd, cq, fy - 1, fy, "basalt"); let door = a.abs() < 0.45; cell(b, cd, cq, if door { fy + 4 } else { fy + 1 }, pf + 6, "stone_bricks_dark");
                    if !door && sct % 3 == 0 { for y in (fy + 4..pf).step_by(7) { cell(b, cd, cq, y, y, "magma"); } } continue; } // des veines de magma pour y voir
                cell(b, cd, cq, fy - 1, fy, "obsidian"); cell(b, cd, cq, pf + 6, pf + 6, "basalt"); if r < 1.2 { cell(b, cd, cq, fy + 1, pf + 5, "basalt"); continue; }
                for y in fy + 1..=pf + 5 { let i = y - fy; let step = i <= 32 && i >= 1 && (i - sct) % steps as i32 == 0 && i >= sct; let landing = y == pf && !(1..=3).contains(&sct);
                    cell(b, cd, cq, y, y, if step || landing { "basalt" } else { "air" }); } } }
            for (d, q) in [(sd + 4.0, sq - 1.0), (sd + 4.0, sq), (sd + 4.0, sq + 1.0)] { let (x, z) = at(d, q); b.put([x, fy + 1, z], [x, fy + 3, z], "iron_bars"); for y in fy + 1..=fy + 3 { pr.porte.push([x, y, z]); } }
            // le couloir du palier jusqu'à la salle ; sa grille (ouverte), qui retombe pendant le combat
            let (ux, uz) = { let (x, z) = (pd - sd, pq - sq); let l = x.hypot(z); (x / l, z / l) };
            for t in 3..=8 { for o in -2i32..=2 { let (d, q) = ((sd + ux * t as f64 - uz * o as f64).round() as i32, (sq + uz * t as f64 + ux * o as f64).round() as i32);
                if o.abs() == 2 { cell(b, d, q, pf - 1, pf + 5, "basalt"); } else { cell(b, d, q, pf - 1, pf, "obsidian"); cell(b, d, q, pf + 1, pf + 4, "air"); cell(b, d, q, pf + 5, pf + 5, "basalt"); if t == 6 { let (x, z) = at(d as f64, q as f64); for y in pf + 1..=pf + 4 { pr.grille.push([x, y, z]); } } } } }
            let (a0, a1) = (at(-29.0, -23.0), at(17.0, 23.0)); pr.lo = [a0.0.min(a1.0), pf + 1, a0.1.min(a1.1)]; pr.hi = [a0.0.max(a1.0), pf + 22, a0.1.max(a1.1)]; fo.primo = pr; }
        fo.antre = [eu, fy + 1, ew]; }
    let halls_r: Vec<[i32; 4]> = halls.iter().flatten().map(|(r, _)| *r).collect(); let mut tries = 0;
    for a in (0..24).map(|i| i as f64 / 24.0 * std::f64::consts::TAU + 0.13) { if fo.geants.len() >= 7 || tries > 40 { break; } tries += 1;
        let d = 66.0 + 14.0 * hash_float(tries, 5, 3, 1); let (gu, gw) = (c[0] + (a.cos() * d) as i32, c[1] + (a.sin() * d) as i32);
        if halls_r.iter().any(|r| gu > r[0] - 14 && gu < r[2] + 14 && gw > r[1] - 14 && gw < r[3] + 14) { continue; }
        if fo.dalles.iter().flatten().chain(fo.relais.iter()).any(|q| (q[0] - gu).abs() < 14 && (q[2] - gw).abs() < 14) { continue; }
        if fo.geants.iter().any(|(q, _)| (q[0] - gu as f64).hypot(q[2] - gw as f64) < 40.0) { continue; }
        let Some(gy) = land_top(k, gu as f64 + 0.5, gw as f64 + 0.5).map(|y| y as i32) else { continue };
        if (-6..=6).any(|du| (-6..=6).any(|dw| land_top(k, (gu + du) as f64 + 0.5, (gw + dw) as f64 + 0.5).is_none_or(|y| (y as i32 - gy).abs() > 3))) { continue; }
        let f = { let (dx, dz) = ((c[0] - gu) as f64, (c[1] - gw) as f64); if dx.abs() > dz.abs() { [dx.signum() as i32, 0] } else { [0, dz.signum() as i32] } }; let l = [-f[1], f[0]];
        let at = |a: i32, b: i32| (gu + f[0] * a + l[0] * b, gw + f[1] * a + l[1] * b);
        b.air([gu - 7, gy + 1, gw - 7], [gu + 7, gy + 9, gw + 7]); b.put([gu - 6, gy - 1, gw - 6], [gu + 6, gy, gw + 6], "obsidian");
        for a2 in 2..=3 { for b2 in -1..=1 { let (x, z) = at(a2, b2); b.n(x, gy + 1, z, "iron_block"); } } let (x, z) = at(2, 0); b.n(x, gy + 1, z, "magma");
        for a2 in -1..=1 { for b2 in 4..=6 { let (x, z) = at(a2, b2); b.put([x, gy + 1, z], [x, gy + 10, z], "stone_bricks_dark"); } }
        for a2 in -1..=1 { let (x, z) = at(a2, 4); b.put([x, gy + 1, z], [x, gy + 2, z], "magma"); } let (x, z) = at(0, 5); b.n(x, gy + 11, z, "magma");
        let (x, z) = at(-2, 2); b.n(x, gy + 1, z, "anvil"); let (x, z) = at(-3, -3); b.n(x, gy + 1, z, "crate");
        fo.geants.push(([gu as f64 + 0.5, gy as f64 + 1.0, gw as f64 + 0.5], (f[0] as f64).atan2(f[1] as f64))); }
    // des maisons de géants et des temples d'Héphaïstos, là où le sol est plat : loin des édifices, des dalles, des forges,
    // du volcan, de l'axe du pont
    let mut lieux: Vec<(i32, i32)> = Vec::new(); let (vc, vr) = ([c[0] + VOLCAN.0[0], c[1] + VOLCAN.0[1]], VOLCAN.1);
    for i in 0..400 { if lieux.len() >= 5 { break; } let a = hash_float(i, 77, 1, 1) * std::f64::consts::TAU; let d = 60.0 + 90.0 * hash_float(i, 77, 1, 2);
        let (u, w) = (c[0] + (a.cos() * d) as i32, c[1] + (a.sin() * d) as i32); let temple = lieux.len() >= 3; let rr = if temple { 15 } else { 12 };
        if ((u - vc[0]) as f64).hypot((w - vc[1]) as f64) < vr + 14.0 || ((u - c[0]).abs() < 20 && w > c[1]) { continue; }
        if halls_r.iter().any(|r| u > r[0] - rr - 10 && u < r[2] + rr + 10 && w > r[1] - rr - 10 && w < r[3] + rr + 10) { continue; }
        if fo.dalles.iter().flatten().chain(fo.relais.iter()).any(|q| (q[0] - u).abs() < rr + 8 && (q[2] - w).abs() < rr + 8) { continue; }
        if fo.geants.iter().any(|(q, _)| (q[0] - u as f64).hypot(q[2] - w as f64) < rr as f64 + 14.0) || lieux.iter().any(|q| ((q.0 - u) as f64).hypot((q.1 - w) as f64) < 2.0 * rr as f64 + 10.0) { continue; }
        let Some(gy) = land_top(k, u as f64 + 0.5, w as f64 + 0.5).map(|y| y as i32) else { continue };
        if (-rr..=rr).step_by(3).any(|du| (-rr..=rr).step_by(3).any(|dw| land_top(k, (u + du) as f64 + 0.5, (w + dw) as f64 + 0.5).is_none_or(|y| (y as i32 - gy).abs() > if temple { 5 } else { 3 }) || forge_lava((u + du) as f64 + 0.5, (w + dw) as f64 + 0.5).is_some())) { continue; }
        let f = { let (dx, dz) = ((c[0] - u) as f64, (c[1] - w) as f64); if dx.abs() > dz.abs() { [dx.signum() as i32, 0] } else { [0, dz.signum() as i32] } };
        if temple { temple_hephaistos(b, u, w, gy, f); } else { maison_geant(b, u, w, gy, f, i); } lieux.push((u, w)); }
    fo.lieux = lieux;
    b.forge = fo;
}
/// Une maison de géant : dix-sept blocs sur treize, des murs de briques noires de treize de haut, une porte de cinq sur huit
/// tournée vers `f`, des fenêtres ambrées, un toit d'ardoise en gradins et son faîte de laiton ; dedans, un lit, une table,
/// un foyer et sa cheminée, tout à leur taille.
fn maison_geant(b: &mut B, u: i32, w: i32, gy: i32, f: [i32; 2], seed: i32) {
    let l = [-f[1], f[0]]; let at = |a: i32, q: i32| (u + f[0] * a + l[0] * q, w + f[1] * a + l[1] * q);
    let cell = |b: &mut B, a: i32, q: i32, y0: i32, y1: i32, name: &str| { let (x, z) = at(a, q); if name == "air" { b.air([x, y0, z], [x, y1, z]); } else { b.put([x, y0, z], [x, y1, z], name); } };
    for a in -8..=8 { for q in -10..=10 { cell(b, a, q, gy + 1, gy + 26, "air"); cell(b, a, q, gy - 2, gy, "basalt"); } }
    for a in -6i32..=6 { for q in -8i32..=8 { if a.abs() == 6 || q.abs() == 8 { cell(b, a, q, gy + 1, gy + 13, "stone_bricks_dark"); } } }
    for q in -2..=2 { cell(b, 6, q, gy + 1, gy + 8, "air"); } for q in [-3, 3] { cell(b, 6, q, gy + 1, gy + 9, "basalt"); } for q in -3..=3 { cell(b, 6, q, gy + 9, gy + 9, "basalt"); }
    for a in [-3, 0, 3] { for q in [-8, 8] { cell(b, a, q, gy + 7, gy + 9, "stained_glass_amber"); } } for q in [-4, 4] { cell(b, -6, q, gy + 7, gy + 9, "stained_glass_amber"); }
    for i in 0..9 { for a in -7..=7 { for q in -(9 - i)..=(9 - i) { cell(b, a, q, gy + 14 + i, gy + 14 + i, if i == 8 { "brass" } else { "slate" }); } } }
    for a in -5..=-2 { for q in 3..=7 { cell(b, a, q, gy + 1, gy + 2, "spruce_planks"); cell(b, a, q, gy + 3, gy + 3, if (a + q + seed) % 2 == 0 { "wool_red" } else { "wool_white" }); } } // le lit
    for (a, q) in [(-1, -6), (-1, -2), (3, -6), (3, -2)] { cell(b, a, q, gy + 1, gy + 4, "iron_block"); } for a in -1..=3 { for q in -6..=-2 { cell(b, a, q, gy + 5, gy + 5, "spruce_planks"); } } // la table
    for a in -5..=-4 { for q in -7..=-6 { cell(b, a, q, gy + 1, gy + 1, "magma"); cell(b, a, q, gy + 2, gy + 26, if a == -5 { "stone_bricks_dark" } else { "air" }); } } for q in -7..=-6 { cell(b, -4, q, gy + 2, gy + 4, "air"); cell(b, -4, q, gy + 5, gy + 26, "stone_bricks_dark"); } // le foyer, la cheminée
}
/// Un temple d'Héphaïstos : un podium de marbre noir et ses marches, une colonnade de basalte aux chapiteaux de laiton,
/// l'entablement, un fronton d'ardoise ; dans la cella, l'autel où brûle le magma, entre deux braseros.
fn temple_hephaistos(b: &mut B, u: i32, w: i32, gy: i32, f: [i32; 2]) {
    let l = [-f[1], f[0]]; let at = |a: i32, q: i32| (u + f[0] * a + l[0] * q, w + f[1] * a + l[1] * q);
    let cell = |b: &mut B, a: i32, q: i32, y0: i32, y1: i32, name: &str| { let (x, z) = at(a, q); if name == "air" { b.air([x, y0, z], [x, y1, z]); } else { b.put([x, y0, z], [x, y1, z], name); } };
    for a in -11..=13 { for q in -8..=8 { cell(b, a, q, gy + 1, gy + 26, "air"); } }
    for a in -9..=9 { for q in -6..=6 { cell(b, a, q, gy - 6, gy + 2, "obsidian"); } } for (i, a) in (10..=12).enumerate() { for q in -6..=6 { cell(b, a, q, gy - 6, gy + 1 - i as i32, "obsidian"); } }
    for a in [-9, -6, -3, 0, 3, 6, 9] { for q in [-6, 6] { cell(b, a, q, gy + 3, gy + 14, "basalt"); cell(b, a, q, gy + 15, gy + 15, "brass"); } } for q in [-3, 0, 3] { for a in [-9, 9] { cell(b, a, q, gy + 3, gy + 14, "basalt"); cell(b, a, q, gy + 15, gy + 15, "brass"); } }
    for a in -9i32..=9 { for q in -6i32..=6 { if a.abs() == 9 || q.abs() == 6 { cell(b, a, q, gy + 16, gy + 16, "stone_bricks_dark"); } } }
    for i in 0..7 { for a in -10..=10 { for q in -(7 - i)..=(7 - i) { cell(b, a, q, gy + 17 + i, gy + 17 + i, if i == 6 { "brass" } else { "slate" }); } } }
    for a in -5i32..=5 { for q in -3i32..=3 { if a.abs() == 5 || q.abs() == 3 { cell(b, a, q, gy + 3, gy + 13, "stone_bricks_dark"); } } } for q in -1..=1 { cell(b, 5, q, gy + 3, gy + 8, "air"); }
    cell(b, -3, 0, gy + 3, gy + 3, "basalt"); cell(b, -3, 0, gy + 4, gy + 4, "magma"); for q in [-2, 2] { cell(b, -3, q, gy + 3, gy + 3, "brazier_stand"); }
}
/// Le laboratoire des Terres corrompues (premier territoire).
pub fn labo() -> Option<([i32; 4], i32, i32)> { placed_near("laboratoire", LANDS[0].1) }
/// Les trois cages de cristal des Terres corrompues : la case où se tient chaque prisonnier (local), autour du laboratoire.
pub fn cages() -> [[i32; 3]; 3] {
    static R: OnceLock<[[i32; 3]; 3]> = OnceLock::new();
    *R.get_or_init(|| { let (cx, cz) = (LANDS[0].1[0], LANDS[0].1[1]); let back = [-BRIDGE_DIR[0][0], -BRIDGE_DIR[0][1]]; let side = [-back[1], back[0]];
        [(-24, 24), (26, 18), (-6, -34)].map(|(s, f)| { let (u, w) = (cx + side[0] * s + back[0] * f, cz + side[1] * s + back[1] * f); [u, land_top(0, u as f64, w as f64).map_or(L0, |y| y as i32) + 1, w] }) })
}
/// Les cases de cristal d'une cage (le prisonnier en `c`) : quatre piliers, deux barreaux par face, un toit.
pub fn cage_cells(c: [i32; 3]) -> Vec<[i32; 3]> {
    let mut v = Vec::new(); for dy in 0..4 { for dx in -1..=1 { for dz in -1..=1 { if dx == 0 && dz == 0 && dy < 3 { continue; }
        let corner = dx != 0 && dz != 0; if dy == 3 || corner || dy != 1 { v.push([c[0] + dx, c[1] + dy, c[2] + dz]); } } } } v
}
/// Ilyan, le chercheur caché : derrière la serre, à l'abri des créatures (local, le sol + 1).
pub fn ilyan_spot() -> [i32; 3] {
    static R: OnceLock<[i32; 3]> = OnceLock::new();
    *R.get_or_init(|| { let (cx, cz) = (LANDS[0].1[0], LANDS[0].1[1]); let back = [-BRIDGE_DIR[0][0], -BRIDGE_DIR[0][1]]; let side = [-back[1], back[0]];
        let (u, w) = (cx + side[0] * 42 + back[0] * -32, cz + side[1] * 42 + back[1] * -32); [u, land_top(0, u as f64, w as f64).map_or(L0, |y| y as i32) + 1, w] })
}
/// Les lieux d'Aethéria que reconnaissent les objectifs de quête (« zone aetheria.<nom> »), en coordonnées du monde.
pub const ZONES: [&str; 52] = ["allee", "puits", "refuge", "conseil", "toit", "pont1", "terres", "labo", "labo_dedans", "orig_0", "orig_1", "orig_2", "orig_3", "orig_4", "orig_5", "orig_6", "pont2", "forge", "atelier_dedans", "centrale_dedans", "arsenal_dedans", "primordiale", "pont3", "citadelle", "fort", "poste", "prison_bas", "cellules", "archives", "prison_inf", "fosse", "sanctuaire", "anomalie", "infini_parvis", "infini_equilibres", "infini_pivot", "infini_suspendu", "infini_galerie", "infini_coeur", "infini_toit", "originel", "originel_puits", "prof_12", "prof_28", "prof_44", "prof_64", "noyau", "parvis", "palais_conseil", "residence", "prisme", "prisme_socle"];
/// Le point (du monde) est-il dans cette zone ?
pub fn zone_contains(name: &str, p: [f64; 3]) -> bool { zone(name).is_some_and(|(a, b)| (0..3).all(|i| p[i] >= a[i] as f64 - 0.5 && p[i] <= b[i] as f64 + 1.5)) }
pub fn zone(name: &str) -> Option<([i32; 3], [i32; 3])> {
    let w = |a: [i32; 3], b: [i32; 3]| Some((world(a), world(b)));
    match name {
        "allee" => w([-10, 0, 120], [10, CH as i32 - 1, PLAZA[1] - 30]), // l'allée centrale, entre la place d'arrivée et le palais
        "puits" => w([PLAZA[0] - 44, 0, PLAZA[1] - 40], [PLAZA[0] + 44, CH as i32 - 1, PLAZA[1] + 40]), // la place, plate-forme d'arrivée comprise
        "refuge" => { let r = refuge(); w([r[0] - 3, r[1] - 1, r[2] - 3], [r[0] + 3, r[1] + 3, r[2] + 3]) }
        "conseil" => { let (r, y, h) = placed("hôtel du Conseil")?; w([r[0] + 2, y + 1, r[1] + 2], [r[2] - 2, y + h - 2, r[3] - 2]) } // dedans
        "toit" => { let (r, y, h) = placed("hôtel du Conseil")?; w([r[0], y + h - 4, r[1]], [r[2], CH as i32 - 1, r[3]]) } // sur les toits
        // le premier pont, passé sa porte ; les Terres corrompues ; les abords et l'intérieur du laboratoire
        "pont1" => { let (a, e) = (bridge_begin(0) + 20, bridge_end(0) - 8); w([-e, 0, -9], [-a, CH as i32 - 1, 9]) }
        "terres" => { let (c, r) = (LANDS[0].1, LANDS[0].2 as i32); w([c[0] - r - 30, 0, c[1] - r - 30], [-(bridge_end(0) - 8), CH as i32 - 1, c[1] + r + 30]) }
        "labo" => { let (r, y, h) = labo()?; w([r[0] - 14, y - 4, r[1] - 14], [r[2] + 14, y + h + 6, r[3] + 14]) }
        // les salles du Laboratoire des Origines (déjà dans le monde)
        n if n.starts_with("orig_") => crate::origines::room_box(n[5..].parse().ok()?),
        // le deuxième pont, la Forge des Titans, l'intérieur de ses édifices
        "pont2" => { let (a, e) = (bridge_begin(1) + 20, bridge_end(1) - 8); let (p, q) = (bridge_pt(1, a, -9), bridge_pt(1, e, 9)); w([p[0].min(q[0]), 0, p[1].min(q[1])], [p[0].max(q[0]), CH as i32 - 1, p[1].max(q[1])]) }
        "pont3" => { let (a, e) = (bridge_begin(2) + 20, bridge_end(2) - 8); let (p, q) = (bridge_pt(2, a, -9), bridge_pt(2, e, 9)); w([p[0].min(q[0]), 0, p[1].min(q[1])], [p[0].max(q[0]), CH as i32 - 1, p[1].max(q[1])]) }
        "citadelle" => { let (c, r) = (LANDS[2].1, LANDS[2].2 as i32); let e = bridge_pt(2, bridge_end(2) - 8, 0); w([e[0].max(c[0] - r - 30), 0, c[1] - r - 30], [c[0] + r + 30, CH as i32 - 1, c[1] + r + 30]) }
        "fort" => { let ci = citadelle(); let r = ci.fort_r - 4; w([ci.fort[0] - r, ci.fort[1] - 3, ci.fort[2] - r], [ci.fort[0] + r, ci.fort[1] + 12, ci.fort[2] + r]) }
        "prison_bas" => { let p = &citadelle().cachots; w(p.niveau.0, p.niveau.1) }
        "cellules" => { let p = &citadelle().cachots; w(p.cellules.0, p.cellules.1) }
        "archives" => { let p = &citadelle().cachots; w(p.arch.0, p.arch.1) }
        "prison_inf" => { let p = &citadelle().cachots; w(p.bas_niveau.0, p.bas_niveau.1) }
        "fosse" => { let p = &citadelle().cachots; w(p.fosse.0, p.fosse.1) }
        "poste" => { let ci = citadelle(); let r = ci.poste_r; w([r[0] - 4, ci.poste[1] - 6, r[1] - 4], [r[2] + 4, ci.poste[1] + 16, r[3] + 4]) }
        "forge" => { let (c, r) = (LANDS[1].1, LANDS[1].2 as i32); let e = bridge_pt(1, bridge_end(1) - 8, 0); w([c[0] - r - 30, 0, c[1] - r - 30], [c[0] + r + 30, CH as i32 - 1, e[1].min(c[1] + r + 30)]) }
        n @ ("atelier_dedans" | "centrale_dedans" | "arsenal_dedans") => { let name = match n { "atelier_dedans" => FORGE_HALLS[1], "centrale_dedans" => FORGE_HALLS[0], _ => FORGE_HALLS[2] };
            let (r, y, h) = placed_near(name, LANDS[1].1)?; w([r[0] + 2, y + 1, r[1] + 2], [r[2] - 2, y + h - 2, r[3] - 2]) }
        "primordiale" => { let p = &forge().primo; if p.vannes.is_empty() { return None; } let r = 20; let c = p.centre; w([c[0] - r, c[1] - 1, c[2] - r], [c[0] + r, c[1] + 20, c[2] + r]) }
        "sanctuaire" => { let (c, r) = (LANDS[3].1, LANDS[3].2 as i32); let e = bridge_pt(3, bridge_end(3) - 8, 0); w([c[0] - r - 30, 0, e[1].max(c[1] - r - 30)], [c[0] + r + 30, CH as i32 - 1, c[1] + r + 30]) }
        "anomalie" => { let r = infini().rocher; w(r.0, r.1) }
        n @ ("prof_12" | "prof_28" | "prof_44" | "prof_64") => { let k = ["prof_12", "prof_28", "prof_44", "prof_64"].iter().position(|x| *x == n)?; let b = profondeurs().niveaux[k]; w(b.0, b.1) }
        "noyau" => { let b = profondeurs().salle_noyau; w(b.0, b.1) }
        // le palais de l'Éternité : la salle du Conseil, le sanctuaire du Prisme, le socle du Prisme (repère du palais)
        "palais_conseil" => { let (a, b) = (palais(-12, 14, 23), palais(12, 27, 45)); w(a, b) }
        "prisme" => { let (a, b) = (palais(-12, -21, 2), palais(12, -6, 26)); w(a, b) }
        "prisme_socle" => { let (a, b) = (palais(-3, -21, 11), palais(3, -15, 17)); w(a, b) }
        // la résidence du héros : la maison au toit-jardin la plus proche du palais, à l'ouest (dedans)
        "residence" => { let (r, y, h) = placed_near("maison au toit-jardin", PALACE)?; w([r[0] + 1, y + 1, r[1] + 1], [r[2] - 1, y + h - 2, r[3] - 1]) }
        "parvis" => w([PALACE[0] - 16, L5 - 2, PALACE[1] + 30], [PALACE[0] + 16, L5 + 12, PALACE[1] + 46]), // le parvis du palais, où se réunissent les dirigeants
        "infini_toit" => { let a = infini().arene; w(a.0, a.1) }
        "originel" => { let a = infini().orig[1]; w(a.0, a.1) }
        "originel_puits" => { let a = infini().orig[2]; w(a.0, a.1) }
        n @ ("infini_parvis" | "infini_equilibres" | "infini_pivot" | "infini_suspendu" | "infini_galerie" | "infini_coeur") => { let k = ["infini_parvis", "infini_equilibres", "infini_pivot", "infini_suspendu", "infini_galerie", "infini_coeur"].iter().position(|x| *x == n)?; let b = infini().salles[k]; w(b.0, b.1) }
        "labo_dedans" => { let (r, y, h) = labo()?; w([r[0] + 2, y + 1, r[1] + 2], [r[2] - 2, y + h - 2, r[3] - 2]) }
        _ => None,
    }
}
/// Le refuge de Naelia : une ruelle de la ville basse, à l'ouest de la place d'arrivée (local : u, sol + 1, w).
pub fn refuge() -> [i32; 3] {
    static R: OnceLock<[i32; 3]> = OnceLock::new();
    *R.get_or_init(|| { for r in 0..60 { for k in 0..(8 * r.max(1)) { let a = k as f64 / (8 * r.max(1)) as f64 * std::f64::consts::TAU; let (u, w) = (-150 + (a.cos() * r as f64) as i32, 230 + (a.sin() * r as f64) as i32);
        let l = walk_level(u, w); if l >= 0 && (-1..=1).all(|d| walk_level(u + d, w) == l && walk_level(u, w + d) == l) { return [u, l as i32 + 1, w]; } } } [PLAZA[0], L0 + 1, PLAZA[1]] })
}
/// Le monde aux coordonnées du monde : un point local.
pub fn world(l: [i32; 3]) -> [i32; 3] { [l[0] + C[0], l[1], l[2] + C[1]] }
pub fn local(p: [f64; 3]) -> [f64; 3] { [p[0] - C[0] as f64, p[1], p[2] - C[1] as f64] }

use crate::aeth_patrons::{model, Model, F};
/// Le quart de tour qui fait regarder une façade dans la direction (du, dw).
fn rot_to(du: f64, dw: f64) -> u8 { crate::shapes::facing_of(du, dw) }
/// L'emprise au sol d'un modèle posé : (x0, z0, x1, z1), et l'origine à donner pour que son centre soit en (cu, cw).
fn place_of(m: &Model, cu: i32, cw: i32, rot: u8) -> ([i32; 4], [i32; 2]) {
    let (wd, d, _) = m.size; let half = (d - 1) / 2; let (bu, bw) = match rot % 4 { 0 => (0, half), 1 => (half, 0), 2 => (0, -half), _ => (-half, 0) };
    let o = [cu - bu, cw - bw]; let (hw, hd) = if rot % 2 == 0 { (wd / 2 + 1, d / 2 + 1) } else { (d / 2 + 1, wd / 2 + 1) }; ([cu - hw, cw - hd, cu + hw, cw + hd], o)
}
/// Le catalogue des patrons, pour les captures seulement (si la variable d'environnement ALW_CATALOGUE est posée ; jamais
/// en jeu) : chaque modèle seul sur un socle de marbre, en rangées de douze, loin au sud de la capitale.
/// La galerie des patrons de la capitale (aeth_capitale.rs) : chaque patron bâti, dans chacune de ses variantes, sur un
/// socle de marbre, en grille, loin au sud de la cité (hors d'atteinte : c'est un outil de comparaison avec les planches).
pub const GALERIE: [(&str, crate::aeth_patrons::capitale::Var); 144] = { use crate::aeth_patrons::capitale::Var::*; [("B02", A), ("B02", B), ("B02", C), ("B03", A), ("B03", B), ("B03", C), ("B04", A), ("B04", B), ("B04", C), ("B05", A), ("B05", B), ("B05", C), ("B06", A), ("B06", B), ("B06", C), ("B07", A), ("B07", B), ("B07", C), ("B08", A), ("B08", B), ("B08", C), ("B09", A), ("B09", B), ("B09", C), ("B10", A), ("B10", B), ("B10", C), ("B11", A), ("B11", B), ("B11", C), ("B12", A), ("B12", B), ("B12", C), ("B13", A), ("B13", B), ("B13", C), ("B14", A), ("B14", B), ("B14", C), ("B15", A), ("B15", B), ("B15", C), ("B16", A), ("B16", B), ("B16", C), ("B17", A), ("B17", B), ("B17", C), ("B18", A), ("B18", B), ("B18", C), ("B19", A), ("B19", B), ("B19", C), ("B20", A), ("B20", B), ("B20", C), ("B21", A), ("B21", B), ("B21", C), ("B22", A), ("B22", B), ("B22", C), ("B23", A), ("B23", B), ("B23", C), ("B24", A), ("B24", B), ("B24", C), ("B25", A), ("B25", B), ("B25", C), ("B26", A), ("B26", B), ("B26", C), ("B27", A), ("B27", B), ("B27", C), ("B28", A), ("B28", B), ("B28", C), ("B29", A), ("B29", B), ("B29", C), ("B30", A), ("B30", B), ("B30", C), ("B31", A), ("B31", B), ("B31", C), ("B32", A), ("B32", B), ("B32", C), ("B33", A), ("B33", B), ("B33", C), ("B34", A), ("B34", B), ("B34", C), ("B35", A), ("B35", B), ("B35", C), ("B36", A), ("B36", B), ("B36", C), ("B37", A), ("B37", B), ("B37", C), ("B38", A), ("B38", B), ("B38", C), ("B39", A), ("B39", B), ("B39", C), ("B40", A), ("B40", B), ("B40", C), ("B41", A), ("B41", B), ("B41", C), ("B42", A), ("B42", B), ("B42", C), ("B43", A), ("B43", B), ("B43", C), ("B44", A), ("B44", B), ("B44", C), ("B45", A), ("B45", B), ("B45", C), ("B46", A), ("B46", B), ("B46", C), ("B47", A), ("B47", B), ("B47", C), ("B48", A), ("B48", B), ("B48", C), ("B50", A), ("B50", B), ("B50", C)] };
/// Le coin nord-ouest (au sol : le dessus du socle est en L0) de l'emplacement `k` de la galerie, en coordonnées locales.
/// Les variantes d’un même patron côte à côte (A, B, C d’ouest en est), seize emplacements par rangée (56 blocs d’écart : l’observatoire en fait 49, plus ses marges) ; les rangées au-delà de la septième repartent vers le nord (du nord au sud) : au-delà
/// de sept rangées, on retombe sur les terres de l'île.
pub fn galerie_spot(k: usize) -> [i32; 3] { { let r = (k / 16) as i32; [-200 + (k % 16) as i32 * 56, L0, if r < 7 { 1700 + r * 48 } else { 1700 - (r - 6) * 48 }] } }
fn galerie(b: &mut B) {
    for (k, (id, v)) in GALERIE.iter().enumerate() { let c = galerie_spot(k); let (l, d, _) = crate::aeth_patrons::capitale::patron(id).unwrap().dims;
        b.put([c[0] - 8, L0 - 3, c[2] - 8], [c[0] + l + 7, L0, c[2] + d + 9], "aether_marble"); b.put([c[0] - 8, L0, c[2] + d + 9], [c[0] + l + 7, L0, c[2] + d + 9], "aether_carved");
        b.put([c[0] - 2, L0, c[2] - 2], [c[0] + l + 1, L0, c[2] + d + 2], "setts");
        let depuis = b.p.len(); let mut f = crate::aeth_patrons::F { b, o: [c[0], L0 + 1, c[2]], rot: 0, seed: k as i32, st: 0, flip: None }; f.patron(id, *v);
        // la palette officielle (marbre, or, Éther) sur tout ce que le patron vient de poser ; les commerces et les ateliers
        // (B21 à B33) gardent les matériaux de leurs planches (bois, pierre, tuiles rouges) : leurs fenêtres s'éclairent, leur or devient du bois
        let metier = ("B21"..="B33").contains(id);
        for q in &mut b.p[depuis..] { let h = crate::noise::hash_int(q.a[0], q.a[1], q.a[2], 7) as u32; q.id = if metier { crate::aeth_patrons::capitale::metier(q.id, h) } else { crate::aeth_patrons::capitale::officiel(q.id, *v, h) }; } }
}
pub fn catalogue_on() -> bool { std::env::var("ALW_CATALOGUE").is_ok() }
/// Le centre du socle du modèle `i` (coordonnées locales, au niveau du sol).
pub fn catalogue_spot(i: usize) -> [i32; 3] { [(i % 12) as i32 * 120 - 660, L0, 1000 + (i / 12) as i32 * 120] }
/// Le style de quartier où l'on trouve d'abord ce modèle (voir `STYLES`).
pub fn catalogue_style(n: &str) -> u8 {
    for (k, l) in FILL.iter().enumerate() { if l.contains(&n) { return k as u8; } } for (k, l) in ROW.iter().enumerate() { if l.contains(&n) { return k as u8; } }
    match model(n).cat { "spirituel" => 5, "recherche" | "culture" => 3, "defense" => 4, "industrie" => 6, "commerce" => 2, _ => 0 }
}
fn catalogue(b: &mut B) {
    for (i, m) in crate::aeth_patrons::MODELS.iter().enumerate() { let c = catalogue_spot(i); let (wd, d, _) = m.size; let (hw, hd) = (wd / 2 + 5, d / 2 + 5);
        b.put([c[0] - hw, L0 - 3, c[2] - hd], [c[0] + hw, L0, c[2] + hd], "aether_marble"); b.put([c[0] - hw, L0, c[2] - hd], [c[0] + hw, L0, c[2] - hd], "aether_carved"); b.put([c[0] - hw, L0, c[2] + hd], [c[0] + hw, L0, c[2] + hd], "aether_carved");
        let (_, o) = place_of(m, c[0], c[2], 0); put_model_st(b, m, o, L0, 0, 7 + i as i32, catalogue_style(m.name)); }
}
/// Pose un modèle (origine en coordonnées locales, au niveau `y` du sol).
fn put_model(b: &mut B, m: &Model, o: [i32; 2], y: i32, rot: u8, seed: i32) { put_model_st(b, m, o, y, rot, seed, 0) }
/// Pareil, dans le style d'un quartier (voir `STYLES`).
fn put_model_st(b: &mut B, m: &Model, o: [i32; 2], y: i32, rot: u8, seed: i32, st: u8) { b.placed.push((m.name, o, y, rot)); let mut f = F { b, o: [o[0], y + 1, o[1]], rot, seed, st, flip: None }; f.build(m); }

/// Pour finir, dans les petits espaces restés libres : des kiosques, des fontaines, des étals, des loges.
const TINY: [&[&str]; 7] = [&["kiosque", "petite fontaine", "loge", "fontaine à vasques"], &["loge", "étal", "petite fontaine", "maisonnette"], &["étal", "kiosque", "loge", "petite fontaine"], &["kiosque", "loge", "petite fontaine"], &["loge", "étal", "kiosque"], &["kiosque", "petite fontaine", "loge"], &["étal", "loge", "kiosque"]];
/// Les maisons qui comblent chaque quartier, selon son style (noble, populaire, commerçant, savant, militaire, sacré,
/// industriel).
const FILL: [&[&str]; 7] = [
    &["résidence de notable", "maison noble", "maison à terrasse", "maison double", "maison au toit-jardin", "hôtel particulier", "maison de change", "librairie", "horlogerie", "cristallerie"],
    &["maison double", "maison de citoyen", "maison résidentielle", "maison étroite", "maisonnette", "maison au toit-jardin", "atelier", "immeuble résidentiel",
      "boulangerie", "auberge", "menuiserie", "teinturerie", "atelier de tisserand", "grainetier", "herboristerie", "brasserie"],
    &["boutique", "échoppe d'artisan", "atelier", "maison étroite", "maison de citoyen", "immeuble résidentiel", "maison double",
      "grand magasin", "auberge", "boulangerie", "apothicairerie", "librairie", "maison de change", "atelier de tisserand", "poterie", "horlogerie"],
    &["maison à terrasse", "maison noble", "atelier", "maison au toit-jardin", "maison double", "librairie", "alchimiste", "apothicairerie", "horlogerie", "cristallerie"],
    &["maison double", "maison de citoyen", "atelier", "maison résidentielle", "maison étroite", "armurerie", "forge d'artisan", "auberge", "brasserie"],
    &["maison à terrasse", "maison au toit-jardin", "maisonnette", "maison noble", "apothicairerie", "librairie", "herboristerie", "fleuriste"],
    &["atelier", "échoppe d'artisan", "maison étroite", "maison de citoyen", "immeuble résidentiel", "forge d'artisan", "poterie", "menuiserie", "brasserie", "teinturerie", "grainetier"],
];
/// Pour serrer les rangs le long des ruelles : des maisons de rang étroites et de petites échoppes.
const ROW: [&[&str]; 7] = [
    &["maison-tour", "maison de rang large", "fleuriste", "cristallerie"],
    &["maison de rang", "maison de rang large", "maison-tour", "boulangerie", "herboristerie", "fleuriste", "grainetier"],
    &["maison de rang", "maison de rang large", "fleuriste", "herboristerie", "boulangerie", "horlogerie"],
    &["maison-tour", "maison de rang large", "alchimiste", "cristallerie", "horlogerie"],
    &["maison de rang", "maison de rang large", "armurerie", "forge d'artisan"],
    &["maison-tour", "maison de rang large", "fleuriste", "herboristerie"],
    &["maison de rang", "maison de rang large", "forge d'artisan", "poterie", "menuiserie"],
];
/// Pose un modèle tourné d'un huitième de tour, centré en `c` : on le construit à part, puis on le rééchantillonne case
/// par case (chaque case prend le bloc de l'endroit du modèle qui tombe dessus, ou à défaut d'un de ses voisins proches,
/// pour que les murs en biais restent étanches). Rend le demi-côté de l'emprise.
fn put_model_45(b: &mut B, m: &Model, c: [i32; 2], y: i32, rot: u8, seed: i32, st: u8) -> i32 {
    let mut t = B { p: Vec::new(), placed: Vec::new(), ruins: Vec::new(), forge: Forge::default(), cit: Citadelle::default(), inf: Infini::default(), prof: Profondeurs::default() }; { let mut f = F { b: &mut t, o: [0, 0, 0], rot, seed: seed + c[0] * 7919 + c[1] * 104729, st, flip: None }; f.build(m); }
    let mut cells: std::collections::HashMap<(i32, i32, i32), Id> = Default::default();
    for p in &t.p { for yy in p.a[1]..=p.b[1] { for z in p.a[2]..=p.b[2] { for x in p.a[0]..=p.b[0] { if p.id == 0 { cells.remove(&(x, yy, z)); } else { cells.insert((x, yy, z), p.id); } } } } }
    let (mut x0, mut x1, mut z0, mut z1, mut y0m, mut y1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN, 0, 0); for &(x, yy, z) in cells.keys() { x0 = x0.min(x); x1 = x1.max(x); z0 = z0.min(z); z1 = z1.max(z); y0m = y0m.min(yy); y1 = y1.max(yy); }
    let (mx, mz) = ((x0 + x1) as f64 / 2.0, (z0 + z1) as f64 / 2.0); let k = std::f64::consts::FRAC_1_SQRT_2;
    let half = (((x1 - x0).pow(2) + (z1 - z0).pow(2)) as f64).sqrt() as i32 / 2 + 2;
    for dz in -half..=half { for dx in -half..=half {
        let src = |ox: f64, oz: f64| { let (fx, fz) = (dx as f64 + ox, dz as f64 + oz); ((mx + (fx + fz) * k).round() as i32, (mz + (fz - fx) * k).round() as i32) };
        let mut run: Option<(i32, Id)> = None;
        for yy in y0m..=y1 + 1 {
            let mut id: Id = 0; for (ox, oz) in [(0.0, 0.0), (0.3, 0.0), (-0.3, 0.0), (0.0, 0.3), (0.0, -0.3)] { let (sx, sz) = src(ox, oz); if let Some(&v) = cells.get(&(sx, yy, sz)) { id = v; break; } }
            match run { Some((y0, r)) if r == id => { let _ = y0; } Some((y0, r)) => { if r != 0 { b.put_id([c[0] + dx, y + 1 + y0, c[1] + dz], [c[0] + dx, y + yy, c[1] + dz], r); } run = Some((yy, id)); } None => run = Some((yy, id)) }
        }
    } }
    half
}

/// La capitale : le palais au sommet, puis les quartiers, chacun avec ses modèles, posés au plus serré sur leur terrasse
/// (sans chevaucher une avenue, une autre maison ou le vide), façade tournée vers le palais ; la place d'arrivée, son
/// portail, la plate-forme ; les cascades d'Éther.
/// Le nombre de bâtiments posés par le plan de la ville (pour les mesures).
pub static HOUSES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn city(b: &mut B) {
    // les trois relais d'Éther des avenues (la quête 21 les rallume)
    crate::crise::bati_relais(&mut |a, z, n| b.put(a, z, n));
    // le palais de l'Éternité, façade au sud
    let pal = model("palais de l'Éternité"); let (_, o) = place_of(pal, PALACE[0], PALACE[1], 0); put_model(b, pal, o, L5, 0, 1);
    // ses chemins du siège (acte VII) : le souterrain, l'échelle et la trappe du toit, la porte de service, celle des ambassades
    crate::siege::bati_palais(&mut |a, z, n| if n == "air" { b.air(a, z) } else { b.put(a, z, n) });
    // la grande halle du marché, à l'ouest de la place d'arrivée, son portique tourné vers la grande avenue du sud ; posée sur un
    // soubassement de marbre à la hauteur du plus haut point de son emprise
    let gh = model("grande halle"); let (ghr, gho) = place_of(gh, -70, 222, 1);
    let gy = (ghr[1]..=ghr[3]).flat_map(|w| (ghr[0]..=ghr[2]).map(move |u| (u, w))).filter_map(|(u, w)| capital_top(u as f64 + 0.5, w as f64 + 0.5).map(|t| t.0 as i32)).max().unwrap_or(L0);
    for w in ghr[1]..=ghr[3] { for u in ghr[0]..=ghr[2] { if let Some((t, _)) = capital_top(u as f64 + 0.5, w as f64 + 0.5) { if (t as i32) < gy { b.put([u, t as i32 + 1, w], [u, gy, w], if (u + w) % 5 == 0 { "aether_carved" } else { "aether_marble" }); } } } }
    put_model(b, gh, gho, gy, 1, 4); HOUSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // l'hôtel du Conseil de l'Éternité, siège du gouvernement, au nord-ouest du palais sur la terrasse des notables, sur un
    // soubassement de marbre (il entre dans l'histoire : le joueur doit s'y introduire, quête « Les secrets du Conseil »)
    let hc = model("hôtel du Conseil"); let (hcr, hco) = place_of(hc, HALL_CONSEIL[0], HALL_CONSEIL[1], 1);
    let hy = (hcr[1]..=hcr[3]).flat_map(|w| (hcr[0]..=hcr[2]).map(move |u| (u, w))).filter_map(|(u, w)| capital_top(u as f64 + 0.5, w as f64 + 0.5).map(|t| t.0 as i32)).max().unwrap_or(L4);
    for w in hcr[1]..=hcr[3] { for u in hcr[0]..=hcr[2] { if let Some((t, _)) = capital_top(u as f64 + 0.5, w as f64 + 0.5) { if (t as i32) < hy { b.put([u, t as i32 + 1, w], [u, hy, w], if (u + w) % 5 == 0 { "aether_carved" } else { "aether_marble" }); } } } }
    put_model(b, hc, hco, hy, 1, 7); HOUSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // le Puits d'Éther, cœur énergétique de la cité, au milieu de la place d'arrivée, sur la grande avenue du sud
    let pe = model("puits d'Éther"); let (_, peo) = place_of(pe, PLAZA[0], PLAZA[1], 0); put_model(b, pe, peo, L0, 0, 6);
    // la table du conseil, sur le parvis (la réunion des cinq dirigeants, quête 25)
    for q in crate::guerre::table_reunion() { b.n(q[0], q[1], q[2], "table"); }
    // deux colosses gardent le parvis du palais, de part et d'autre de la grande avenue du sud
    for (n, u) in [("colosse de Zeus", PALACE[0] - 21), ("colosse d'Athéna", PALACE[0] + 21)] { let m = model(n); let (_, o) = place_of(m, u, PALACE[1] + 48, 0); put_model(b, m, o, L5, 0, 5); }
    // le portail dimensionnel, la plate-forme d'arrivée et son escalier
    put_model(b, model("portail dimensionnel"), [PORTAL_O[0], PORTAL_O[2]], L0, 0, 2);
    let pf = PLATFORM; b.put([pf[0] - 7, L0 + 1, pf[2] - 7], [pf[0] + 7, pf[1] - 1, pf[2] + 7], "marble"); b.put([pf[0] - 8, pf[1] - 1, pf[2] - 8], [pf[0] + 8, pf[1] - 1, pf[2] + 8], "aether_marble");
    for (dx, dz) in [(-8, -8), (8, -8), (-8, 8), (8, 8)] { b.put([pf[0] + dx, pf[1], pf[2] + dz], [pf[0] + dx, pf[1] + 4, pf[2] + dz], "marble"); b.n(pf[0] + dx, pf[1] + 5, pf[2] + dz, "crystal_blue"); b.n(pf[0] + dx, pf[1] + 6, pf[2] + dz, "crystal_blue_point_up_2"); }
    for k in 0..26 { let (z, h2) = (pf[2] - 8 - k, (pf[1] - 1) * 2 - k); for x in pf[0] - 2..=pf[0] + 2 { b.put([x, L0 + 1, z], [x, h2 / 2 - if h2 % 2 == 1 { 0 } else { 1 }, z], "marble"); if h2 % 2 == 1 { b.n(x, h2 / 2, z, "marble_slab"); } } }
    for (u, w) in [(PLAZA[0] - 22, PLAZA[1] + 24), (PLAZA[0] + 22, PLAZA[1] + 24)] { let m = model("fontaine des dieux"); let (_, o) = place_of(m, u, w, 2); put_model(b, m, o, L0, 2, 3); }
    // la carte des terrasses, une fois pour toutes (pas de 1 bloc), et l'occupation
    const R: i32 = 350; let n = (2 * R + 1) as usize; let mut lv = vec![-1i8; n * n]; let at = |u: i32, w: i32| ((u + R) as usize) + ((w + R) as usize) * n;
    for w in -R..=R { for u in -R..=R { if let Some((t, av)) = capital_top(u as f64 + 0.5, w as f64 + 0.5) { lv[at(u, w)] = if av { -2 } else { t as i8 }; } } }
    let mut busy = vec![false; n * n];
    let mark = |busy: &mut Vec<bool>, r: [i32; 4]| { for w in r[1].max(-R)..=r[3].min(R) { for u in r[0].max(-R)..=r[2].min(R) { busy[at(u, w)] = true; } } };
    mark(&mut busy, [PALACE[0] - 52, PALACE[1] - 42, PALACE[0] + 52, PALACE[1] + 42]); mark(&mut busy, [PALACE[0] - 31, PALACE[1] + 39, PALACE[0] + 31, PALACE[1] + 58]); mark(&mut busy, place_of(model("grande halle"), -70, 222, 1).0); mark(&mut busy, place_of(model("hôtel du Conseil"), HALL_CONSEIL[0], HALL_CONSEIL[1], 1).0); mark(&mut busy, [PLATFORM[0] - 12, PORTAL_O[2] - 4, PORTAL_O[0] + 22, PLAZA[1] + 34]); mark(&mut busy, [PLATFORM[0] - 12, PLATFORM[2] - 38, PLATFORM[0] + 12, PLAZA[1]]);
    // les quartiers : (niveau, secteur vu du palais en radians — 0 au sud, π/2 à l'ouest… —, les modèles, du plus grand au plus petit)
    // plus haut, plus riche : chaque terrasse a ses bâtiments (secteur vu du palais en radians — 0 au sud, croissant vers l'est —)
    // les quartiers : (niveau, de l'angle, à l'angle — vu du palais —, les édifices propres au quartier, son style)
    // styles : 0 noble, 1 populaire, 2 commerçant, 3 savant, 4 militaire, 5 sacré, 6 industriel (voir `STYLES`)
    let quarters: [(i32, f64, f64, &[&str], u8); 13] = [
        (L5, -3.2, 3.2, &["jardin suspendu monumental", "fontaine des dieux", "pavillon de jardin", "statue d'Apollon"], 0),
        (L4, -3.2, 0.0, &["jardin suspendu", "fontaine des dieux", "statue de Zeus", "hôtel du Conseil", "tribunal", "archives centrales", "ambassade", "résidence de notable", "pavillon de jardin", "autel céleste"], 0),
        (L4, 0.0, 3.2, &["jardin suspendu", "statue d'Athéna", "villa suspendue", "centrale d'Éther", "réservoir d'Éther", "résidence de notable", "maison noble", "fontaine monumentale"], 0),
        (L3, -1.6, 0.6, &["petit jardin suspendu", "statue de Zeus", "fontaine à vasques", "temple de l'Éther", "sanctuaire", "cloître", "autel céleste", "pavillon de jardin", "mausolée"], 5),
        (L3, 0.6, 3.2, &["statue d'Athéna", "fontaine à vasques", "académie", "bibliothèque", "musée des reliques", "théâtre", "observatoire", "maison noble", "autel céleste"], 3),
        (L3, -3.2, -1.6, &["centre de recherche", "laboratoire", "observatoire", "atelier d'automates", "centre médical"], 3),
        (L2, -3.2, 3.2, &["jardin suspendu", "petit jardin suspendu", "fontaine des dieux", "statue d'Apollon", "fontaine à vasques", "place monumentale", "jardin botanique", "résidence de notable", "maison noble", "bains publics", "serre aethérienne", "pavillon de jardin", "fontaine monumentale"], 0),
        (L1, -1.0, 1.3, &["statue d'Athéna", "caserne des Gardiens", "arsenal", "bastion d'angle", "tour de garde", "prison"], 4),
        (L1, 1.3, 3.2, &["maison double", "maison à terrasse", "relais de transport", "taverne", "maison des guildes", "hospice", "petit jardin suspendu", "fontaine à vasques", "statue de Poséidon", "maison résidentielle"], 1),
        (L1, -3.2, -1.0, &["forge technologique", "entrepôt", "atelier d'automates", "réservoir d'Éther", "fontaine à vasques", "bains publics"], 6),
        (L0, -0.4, 1.4, &["fontaine des dieux", "statue de Poséidon", "maison des guildes", "taverne", "relais de transport", "boutique", "échoppe d'artisan"], 2),
        (L0, 1.4, 3.2, &["immeuble résidentiel", "ferme suspendue", "école", "hospice", "petit jardin suspendu", "maison de citoyen", "échoppe d'artisan", "maison résidentielle"], 1),
        (L0, -3.2, -0.4, &["fontaine à vasques", "statue de Poséidon", "immeuble résidentiel", "serre aethérienne", "entrepôt", "maison de citoyen", "boutique", "échoppe d'artisan"], 1),
    ];
    // Les maisons, serrées : chaque îlot (une cellule entre les rues) a son alignement, droit ou en biais (45°) ; on y
    // essaie, en des points pris le long des rues d'abord (à une demi-maison du bord), les modèles du quartier (du plus grand au plus petit), puis des petites
    // maisons pour combler. Une maison tient sur un seul niveau (avec deux pas de marge, loin du bord d'une terrasse), hors
    // des rues, des canaux et des autres maisons, à un pas de ses voisines ; sa façade regarde la rue la plus proche.
    // Un îlot sur huit est un jardin ; un seul grand édifice par îlot.
    let lvl = |u: i32, w: i32| if u < -R || w < -R || u > R || w > R { -1 } else { lv[at(u, w)] };
    // les rues et les canaux, relevés une fois pour toutes (0 rien, 1 rue ou ruelle, 2 canal)
    let mut way = vec![0u8; ((2 * R + 1) * (2 * R + 1)) as usize]; for w in -R..=R { for u in -R..=R { if lv[at(u, w)] >= 0 { way[at(u, w)] = match street(u, w) { 2 => 1, 1 => 3, _ => if canal(u, w) { 2 } else { 0 } }; } } }
    // 1 une rue, 3 une ruelle : les grands édifices peuvent fermer une rue ou une ruelle (elle bute sur eux, comme sur un
    // monument), jamais une avenue ni un canal
    let open = |u: i32, w: i32| u > -R && w > -R && u < R && w < R && way[at(u, w)] == 0;
    let open0 = |u: i32, w: i32| u > -R && w > -R && u < R && w < R && way[at(u, w)] != 2;
    // la distance de chaque case à la rue, la ruelle, le canal ou l'avenue la plus proche, et cette case-là (pour tourner les
    // façades vers elle)
    let mut dist = vec![u16::MAX; n * n]; let mut src = vec![0usize; n * n]; let mut q = std::collections::VecDeque::new();
    for i in 0..n * n { if lv[i] == -2 || (lv[i] >= 0 && way[i] != 0) { dist[i] = 0; src[i] = i; q.push_back(i); } }
    while let Some(i) = q.pop_front() { let (iu, iw) = (i % n, i / n); for (du, dw) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] { let (a, c) = (iu as i32 + du, iw as i32 + dw); if a < 0 || c < 0 || a >= n as i32 || c >= n as i32 { continue; }
        let j = a as usize + c as usize * n; if lv[j] >= 0 && dist[j] == u16::MAX { dist[j] = dist[i] + 1; src[j] = src[i]; q.push_back(j); } } }
    let mut pts: Vec<(f64, i32, i32)> = Vec::new(); let mut w = -R + 6; while w < R - 6 { let mut u = -R + 6; while u < R - 6 { if lv[at(u, w)] >= 0 && !busy[at(u, w)] { let (a, b) = near2(u as f64 + 0.5, w as f64 + 0.5); pts.push(((b.0 - a.0 - 15.0).abs() + 4.0 * hash_float(u, w, 73, 1), u, w)); } u += 1; } w += 1; }
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    // pour les maisons : d'abord les points à une demi-maison d'une rue ou d'une ruelle, pour qu'elles s'alignent sur elle
    let mut pts2: Vec<(f64, i32, i32)> = pts.iter().map(|&(_, u, w)| { let d = dist[at(u, w)] as f64; ((d - 6.0).abs() + 3.0 * hash_float(u, w, 71, 1), u, w) }).collect();
    pts2.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut count: std::collections::HashMap<&str, i32> = Default::default(); let mut landmark: std::collections::HashSet<i32> = Default::default(); let mut seed = 10;
    // d'abord les grands édifices, au cœur des îlots (sinon les petits monuments prendraient la place), puis le reste
    let mut pts0: Vec<(f64, i32, i32)> = pts.iter().map(|&(_, u, w)| { let (_, c) = block_of(u, w); ((u as f64 - c[0]).hypot(w as f64 - c[1]) + 2.0 * hash_float(u, w, 75, 1), u, w) }).collect();
    pts0.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for stage in 0..6 { let (pass, big_only) = if stage == 0 { (0, true) } else { (stage - 1, false) }; for &(_, u, w) in if stage == 0 { &pts0 } else if pass == 0 { &pts } else { &pts2 } {
        let y = lv[at(u, w)]; if y < 0 || busy[at(u, w)] || way[at(u, w)] != 0 { continue; } let (bid, bs) = block_of(u, w); if garden_block(bid) { continue; }
        let (du, dw) = ((u - PALACE[0]) as f64, (w - PALACE[1]) as f64); let ang = du.atan2(dw);
        let base = level_of(terrace_d(u as f64 + 0.5, w as f64 + 0.5)) as i8; let q = quarters.iter().find(|q| q.0 as i8 == base && ang >= q.1 && ang < q.2); let style = q.map_or(if (y as i32) < L2 { 1 } else { 0 }, |q| q.4);
        let basin = pass == 1 && (u as f64 - bs[0]).abs() < 4.0 && (w as f64 - bs[1]).abs() < 4.0 && hash_float(bid, 0, 113, 1) < 0.35;
        let list: &[&str] = if basin { &["grand bassin", "bassin grec"] } else if pass == 0 && (y as i32 >= L2 || hash_float(bid, 0, 109, 1) < 0.6) { q.map_or(&[], |q| q.3) } else if pass == 0 { &[] } else if pass == 1 { FILL[style as usize] } else if pass == 2 { ROW[style as usize] } else if pass == 3 { TINY[style as usize] } else { &["obélisque", "colonne votive"] };
        let diag = hash_float(bid, 0, 79, 1) < 0.45; let (ox, oz) = (u as f64 - bs[0], w as f64 - bs[1]); let (ox, oz) = if ox.hypot(oz) < 2.0 { (du, dw) } else { (ox, oz) };
        // les maisons regardent la rue ou la ruelle la plus proche
        let (ox, oz) = { let i = at(u, w); let d = dist[i]; if pass > 0 && d > 0 && d < 40 { ((src[i] % n) as f64 - (u + R) as f64, (src[i] / n) as f64 - (w + R) as f64) } else { (ox, oz) } };
        let rot = if diag { rot_to(ox + oz, oz - ox) } else { rot_to(ox, oz) };
        let mut order: Vec<&str> = list.iter().copied().filter(|n| !big_only || { let m = model(n); m.size.0 * m.size.1 >= 500 }).collect(); if pass == 0 { order.sort_by_key(|n| { let m = model(n); -(m.size.0 * m.size.1) }); } else { order.sort_by_key(|n| (hash_float(u, w, n.len() as i32, 107) * 1000.0) as i32); } // pour combler, des maisons de toutes tailles, au hasard
        // pour combler les derniers vides, une maison essaie aussi les autres sens (sa façade sur le côté)
        let rots: Vec<u8> = if pass >= 2 && pass < 4 { (0..4).map(|k| (rot + k) % 4).collect() } else { vec![rot] }; let rot0 = rot;
        'fit: for rot in rots { let _ = rot0;
        for (mi, n) in order.iter().enumerate() { let m = model(n); let cap = if *n == "grande halle" { 1 } else if n.contains("jardin suspendu") || n.starts_with("statue") || n.starts_with("fontaine") { 4 } else { 99 }; if *count.get(n).unwrap_or(&0) >= cap { continue; } if pass == 0 && ((mi == 0 && list.len() > 2 && *count.get(n).unwrap_or(&0) >= 2) || (landmark.contains(&bid) && m.cat != "monument")) { continue; }
            // l'emprise (et sa marge) : une liste de cases
            let area = |pad: i32| -> Vec<(i32, i32)> { let mut v = Vec::new();
                if diag { let (a_, b_) = if rot % 2 == 0 { (m.size.0, m.size.1) } else { (m.size.1, m.size.0) }; let k = std::f64::consts::FRAC_1_SQRT_2;
                    let (hs, ht) = ((a_ as f64 * k).ceil() as i32 + 1 + pad, (b_ as f64 * k).ceil() as i32 + 1 + pad); let (s0, t0) = (u + w, u - w);
                    for s in s0 - hs..=s0 + hs { for t in t0 - ht..=t0 + ht { if (s + t).rem_euclid(2) == 0 { v.push(((s + t) / 2, (s - t) / 2)); } else { v.push(((s + t - 1) / 2, (s - t + 1) / 2)); } } } }
                else { let (r, _) = place_of(m, u, w, rot); for ww in r[1] - pad..=r[3] + pad { for uu in r[0] - pad..=r[2] + pad { v.push((uu, ww)); } } }
                v };
            // un tri rapide sur neuf points de l'emprise avant de la parcourir en entier
            let (ea, eb) = { let (a_, b_) = if rot % 2 == 0 { (m.size.0, m.size.1) } else { (m.size.1, m.size.0) }; (a_ / 2 + 1, b_ / 2 + 1) };
            let probe = |i: i32, j: i32| -> (i32, i32) { if diag { let (ds, dt) = (((i * ea) as f64 * std::f64::consts::SQRT_2) as i32, ((j * eb) as f64 * std::f64::consts::SQRT_2) as i32); let (s_, t_) = (u + w + ds, u - w + dt); ((s_ + t_).div_euclid(2), (s_ - t_).div_euclid(2)) } else { (u + i * ea, w + j * eb) } };
            if !(-1..=1).all(|i| (-1..=1).all(|j| { let (a_, c_) = probe(i, j); lvl(a_, c_) >= 0 && (if pass == 0 { open0(a_, c_) } else { open(a_, c_) }) && !busy[at(a_, c_)] })) { continue; }
            // dans les quartiers populaires et commerçants, les maisons se touchent (mitoyennes) ; ailleurs, un passage étroit
            let inner = area(if pass == 4 { 2 } else if style == 1 || style == 2 || pass >= 2 { -2 } else { -1 }); if !inner.iter().all(|&(a_, c_)| lvl(a_, c_) >= 0 && !busy[at(a_, c_)]) { continue; }
            // sur un seul niveau, ou à cheval sur le mur d'une terrasse (la moitié au moins en haut) : alors la maison se pose
            // en haut, sur un soubassement de marbre qui descend jusqu'à la terrasse d'en dessous
            let top = inner.iter().map(|&(a_, c_)| lvl(a_, c_)).max().unwrap_or(-1); let high = inner.iter().filter(|&&(a_, c_)| lvl(a_, c_) == top).count();
            // les grands édifices peuvent descendre de deux étages (un soubassement plus haut), les maisons d'un seul
            let drop = if pass == 0 { 3 } else { 1 }; if !inner.iter().all(|&(a_, c_)| { let l = lvl(a_, c_) as i32; l >= 0 && (top as i32 - l) % STEP == 0 && top as i32 - l <= drop * STEP }) || high * 10 < inner.len() * if pass == 0 { 2 } else { 5 } { continue; } let y = top;
            if !inner.iter().all(|&(a_, c_)| if pass == 0 { open0(a_, c_) } else { open(a_, c_) }) { continue; }
            if !inner.iter().all(|&(a_, c_)| { let r = (a_ as f64).hypot(c_ as f64); r < capital_r((c_ as f64).atan2(a_ as f64)) - 3.0 }) { continue; }
            for &(a_, c_) in &inner { let l = lvl(a_, c_) as i32; if l < y as i32 { b.put([a_, l + 1, c_], [a_, y as i32, c_], if (a_ + c_) % 5 == 0 { "aether_carved" } else { "aether_marble" }); } }
            if diag { put_model_45(b, m, [u, w], y as i32, rot, seed, style); } else { let (_, o) = place_of(m, u, w, rot); put_model_st(b, m, o, y as i32, rot, seed, style); }
            if m.cat != "nature" && m.cat != "monument" { HOUSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } seed += 1; *count.entry(n).or_default() += 1; if pass == 0 && m.cat != "monument" { landmark.insert(bid); } for &(a_, c_) in &inner { busy[at(a_, c_)] = true; } break 'fit;
        } }
    } }
    if std::env::var("AETH_COMPTE").is_ok() { let mut v: Vec<_> = count.iter().collect(); v.sort(); for (k, n) in v { eprintln!("{n:4} {k}"); } }
    // Les ruelles : là où deux maisons ne laissent entre elles qu'un passage de deux à cinq blocs, on le pave (de pierre
    // claire en ville basse, de marbre plus haut) ; plus d'herbe ni de fleurs dans ces passages.
    let mut alley = vec![false; n * n];
    for w in -R + 6..R - 6 { for u in -R + 6..R - 6 { let i = at(u, w); if lv[i] < 0 || busy[i] || way[i] != 0 { continue; }
        let hit = |du: i32, dw: i32| (1..=5).find(|k| { let j = at(u + du * k, w + dw * k); busy[j] || way[j] == 1 || way[j] == 3 }).map_or(99, |k| k);
        if hit(1, 0) + hit(-1, 0) <= 7 || hit(0, 1) + hit(0, -1) <= 7 { alley[i] = true; } } }
    for w in -R + 6..R - 6 { let mut u = -R + 6; while u < R - 6 { let i = at(u, w); if !alley[i] { u += 1; continue; } let y = lv[i]; let mut e = u; while e + 1 < R - 6 && alley[at(e + 1, w)] && lv[at(e + 1, w)] == y { e += 1; }
        b.put([u, y as i32, w], [e, y as i32, w], if (y as i32) < L2 { "limestone" } else { "aether_marble" }); for k in u..=e { busy[at(k, w)] = true; } u = e + 1; } }
    // La verdure : au bord de chaque terrasse, des cyprès en rang et du lierre qui pend le long du mur ; dans les
    // jardins, des massifs de fleurs (roses, bleues, violettes, blanches), des cerisiers en fleurs et une fontaine ou un
    // pavillon ; ailleurs, des fleurs çà et là et de petits cerisiers dans les espaces libres.
    let free_cell = |busy: &Vec<bool>, u: i32, w: i32, y: i8| lvl(u, w) == y && !busy[at(u, w)] && open(u, w);
    for w in -R + 1..R { for u in -R + 1..R { let y = lvl(u, w); if y < 0 || !free_cell(&busy, u, w, y) { continue; }
        let low = (1..=3).find_map(|k| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().find(|(a, b)| { let l = lvl(u + a * k, w + b * k); l >= 0 && l < y - 3 }).map(|d| (k, *d)));
        let Some((k, (da, db))) = low else { continue }; let y = y as i32; let h = hash_float(u, w, 31, 1);
        if k == 2 && (u * 3 + w * 5).rem_euclid(9) == 0 { cypress(b, u, y + 1, w, h); busy[at(u, w)] = true; }
        else if k == 1 { if h < 0.5 { let lo = lvl(u + da, w + db) as i32; let n = 2 + (h * 12.0) as i32; b.put([u + da, (y - n).max(lo + 1), w + db], [u + da, y - 1, w + db], "vine"); } }
    } }
    // une fontaine ou un pavillon au cœur de chaque jardin, s'il y tient
    for &(_, u, w) in &pts { let (bid, bs) = block_of(u, w); if !garden_block(bid) || ((u as f64 - bs[0]).abs() > 2.0 || (w as f64 - bs[1]).abs() > 2.0) { continue; }
        let y = lvl(u, w); if y < 0 { continue; } let m = model(if hash_float(bid, 0, 83, 1) < 0.5 { "fontaine des dieux" } else { "pavillon de jardin" }); let (r, o) = place_of(m, u, w, 0);
        if (r[1] - 2..=r[3] + 2).all(|ww| (r[0] - 2..=r[2] + 2).all(|uu| free_cell(&busy, uu, ww, y))) { put_model(b, m, o, y as i32, 0, seed); seed += 1; mark(&mut busy, r); } }
    // les cerisiers
    let mut w = -R + 3; while w < R - 3 { let mut u = -R + 3 + (w / 6 % 2) * 3; while u < R - 3 {
        let y = lvl(u, w); let h = hash_float(u, w, 37, 1); let g = garden_block(block_of(u, w).0);
        if y >= 0 && h < if g { 0.75 } else { 0.1 } && (-2..=2).all(|dw| (-2..=2).all(|du| free_cell(&busy, u + du, w + dw, y))) {
            if h < 0.06 { cypress(b, u, y as i32 + 1, w, h); } else { blossom(b, u, y as i32 + 1, w, h); } mark(&mut busy, [u - 2, w - 2, u + 2, w + 2]); }
        u += 6; } w += 6; }
    // les fleurs, en massifs d'une même couleur
    for w in -R + 1..R { for u in -R + 1..R { let y = lvl(u, w); if y < 0 || !free_cell(&busy, u, w, y) { continue; }
        let h = hash_float(u, w, 53, 1); let g = garden_block(block_of(u, w).0); if !g || h > 0.55 { continue; }
        let c = ((noise().n2(u as f64 / 6.0, w as f64 / 6.0) * 0.5 + 0.5) * 5.0) as usize; b.n(u, y as i32 + 1, w, ["pink_flower", "gentian", "lupine", "edelweiss", "pink_flower"][c.min(4)]);
    } }
    // Le mobilier des rues : au bord d'une rue ou d'une ruelle assez large (deux cases libres de l'autre côté), contre
    // une maison, de loin en loin : un réverbère (un socle sculpté, un fût, une lanterne), un banc entre deux pots de
    // fleurs, une fougère en pot, un cyprès ; jamais deux à moins de quatre pas.
    let mut deco = vec![false; n * n];
    for w in -R + 3..R - 3 { for u in -R + 3..R - 3 { let i = at(u, w); let y = lv[i]; if y < 0 || busy[i] || !(way[i] == 1 || way[i] == 3) { continue; }
        let h = hash_float(u, w, 211, 1); if h > 0.16 { continue; }
        let rue = |busy: &Vec<bool>, a: i32, c: i32| { let j = at(a, c); lv[j] == y && !busy[j] && (way[j] == 1 || way[j] == 3) };
        let Some(&(du, dw)) = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().find(|(a, c)| busy[at(u + a, w + c)] && rue(&busy, u - a, w - c) && rue(&busy, u - 2 * a, w - 2 * c)) else { continue };
        if (-4..=4).any(|a| (-4..=4).any(|c| deco[at(u + a, w + c)])) { continue; }
        let (y, k) = (y as i32, hash_float(u, w, 213, 1));
        if k < 0.4 { b.n(u, y + 1, w, "aether_carved"); b.put([u, y + 2, w], [u, y + 3, w], "stone_pillar"); b.n(u, y + 4, w, "lantern"); }
        else if k < 0.65 { b.n(u, y + 1, w, "bench"); for s in [1, -1] { let (a, c) = (u + dw * s, w + du * s); if rue(&busy, a, c) && busy[at(a + du, c + dw)] { b.n(a, y + 1, c, if (u + w) % 2 == 0 { "flower_pot" } else { "potted_fern" }); busy[at(a, c)] = true; deco[at(a, c)] = true; } } }
        else if k < 0.85 { b.n(u, y + 1, w, "potted_fern"); }
        else { cypress(b, u, y + 1, w, k); }
        busy[i] = true; deco[i] = true; } }
    // Où l'on marche : les rues et les ruelles que les maisons, les arbres et les monuments ont laissées libres, et les
    // passages pavés entre les maisons ; chaque case garde la hauteur de sa terrasse (pour les habitants, `walk_level`).
    let _ = WALK.set((0..n * n).map(|i| if lv[i] >= 0 && (alley[i] || ((way[i] == 1 || way[i] == 3) && !busy[i])) { lv[i] } else { -1 }).collect());
    // Les cascades d'Éther : des rideaux de lumière qui tombent du bord dans l'abîme.
    for k in 0..12 { let a = k as f64 * 0.52 + 0.3; if BRIDGE_DIR.iter().any(|d| ((d[1] as f64).atan2(d[0] as f64) - a).rem_euclid(std::f64::consts::TAU).min((a - (d[1] as f64).atan2(d[0] as f64)).rem_euclid(std::f64::consts::TAU)) < 0.12) { continue; }
        let r = capital_r(a) + 1.0; let (x, z) = ((a.cos() * r) as i32, (a.sin() * r) as i32); let top = capital_top(a.cos() * (r - 4.0), a.sin() * (r - 4.0)).map_or(L0, |t| t.0 as i32);
        for dx in -2..=2 { b.put([x + dx, 4, z], [x + dx, top - 3, z], "light_beam"); } }
    // Les îlots : des rochers flottants autour de la cité, couverts d'herbe, certains avec un arbre.
    for (i, l) in islets().iter().enumerate() { let h = hash_float(i as i32, 0, 41, 1); if l.r > 9.0 { if h < 0.5 { cypress(b, l.c[0], l.y + 1, l.c[1], h); } else { blossom(b, l.c[0], l.y + 1, l.c[1], h); } } }
}
static WALK: OnceLock<Vec<i8>> = OnceLock::new(); const WALK_R: i32 = 350;
/// La hauteur de la terrasse si l'on peut marcher en (u, w) locaux (une rue, une ruelle ou un passage libres), sinon -1.
pub fn walk_level(u: i32, w: i32) -> i8 { layout(); if u.abs() >= WALK_R || w.abs() >= WALK_R { return -1; } WALK.get().map_or(-1, |v| v[((u + WALK_R) + (w + WALK_R) * (2 * WALK_R + 1)) as usize]) }
/// Un point au milieu d'une grande rue de la ville basse, près de la place, et un point plus loin dans la même rue
/// (pour les captures et les essais) ; coordonnées du monde.
pub fn street_view() -> ([i32; 3], [i32; 3]) { street_view_of(2, 3) }
/// Pareil pour une ruelle (`kind` 1) ou une rue (2), à `eye` blocs au-dessus du pavé.
pub fn street_view_of(kind: u8, eye: i32) -> ([i32; 3], [i32; 3]) {
    let mut best = None; 'o: for r in 20..160 { for k in 0..64 { let a = k as f64 / 64.0 * std::f64::consts::TAU; let (u, w) = (PLAZA[0] + (a.cos() * r as f64) as i32, PLAZA[1] - 30 + (a.sin() * r as f64) as i32);
        let ok = |u: i32, w: i32| street(u, w) == kind && capital_top(u as f64 + 0.5, w as f64 + 0.5).is_some_and(|t| !t.1 && t.0 as i32 == L0);
        let s = if kind == 2 { 2 } else { 0 }; if !(-s..=s).all(|d| ok(u + d, w) && ok(u, w + d)) || !ok(u, w) { continue; }
        // la direction de la rue : celle où elle se prolonge le plus loin
        let dir = (0..16).map(|j| { let b = j as f64 / 16.0 * std::f64::consts::TAU; let n = (1..40).take_while(|t| ok(u + (b.cos() * *t as f64) as i32, w + (b.sin() * *t as f64) as i32)).count(); (n, b) }).max_by_key(|x| x.0).unwrap();
        if dir.0 >= if kind == 2 { 18 } else { 14 } { best = Some(((u, w), dir.1, dir.0)); break 'o; } } }
    let ((u, w), b, n) = best.unwrap_or(((PLAZA[0], PLAZA[1]), 0.0, 10)); let far = (u + (b.cos() * n as f64) as i32, w + (b.sin() * n as f64) as i32);
    (world([u, L0 + eye, w]), world([far.0, L0 + eye + 1, far.1]))
}
/// Les îlots : des cellules irrégulières (un point jeté au hasard dans chaque carreau de soixante-deux pas, chaque case
/// appartenant au plus proche) ; leur identifiant et leur centre.
const G: f64 = 70.0;
fn seed_of(i: i32, j: i32) -> [f64; 2] { [(i as f64 + 0.15 + 0.7 * hash_float(i, j, 89, 1)) * G, (j as f64 + 0.15 + 0.7 * hash_float(i, j, 89, 2)) * G] }
fn near2(u: f64, w: f64) -> ((f64, i32, [f64; 2]), (f64, i32)) {
    let (ci, cj) = ((u / G).floor() as i32, (w / G).floor() as i32); let mut a = (f64::MAX, 0, [0.0, 0.0]); let mut b = (f64::MAX, 0);
    for j in cj - 1..=cj + 1 { for i in ci - 1..=ci + 1 { let p = seed_of(i, j); let d = (u - p[0]).hypot(w - p[1]); let id = i * 1000 + j;
        if d < a.0 { b = (a.0, a.1); a = (d, id, p); } else if d < b.0 { b = (d, id); } } }
    (a, b)
}
pub(crate) fn block_of(u: i32, w: i32) -> (i32, [f64; 2]) { let (a, _) = near2(u as f64 + 0.5, w as f64 + 0.5); (a.1, a.2) }
/// Les rues entre les îlots, qui suivent leurs bords : 2 une rue (cinq blocs), 1 une ruelle (deux à trois), 0 dedans.
pub(crate) fn street(u: i32, w: i32) -> u8 {
    let (a, b) = near2(u as f64 + 0.5, w as f64 + 0.5); let (x, y) = (a.1.min(b.1), a.1.max(b.1)); let wide = hash_float(x, y, 97, 1) < 0.22;
    let gap = b.0 - a.0; if wide && gap < 5.0 { 2 } else if gap < 1.9 { 1 } else { 0 }
}
/// Un îlot sur trente est un jardin (la ville est de pierre).
fn garden_block(id: i32) -> bool { hash_float(id, 0, 101, 1) < 0.03 }
/// Les canaux : deux anneaux d'eau au pied des murs des terrasses de la ville basse et de la ville moyenne, loin des bords et
/// des avenues (l'eau y est retenue de partout).
pub(crate) fn canal(u: i32, w: i32) -> bool {
    let (fu, fw) = (u as f64 + 0.5, w as f64 + 0.5); let d = terrace_d(fu, fw); if !(203.5..207.0).contains(&d) { return false; }
    let Some((t, av)) = capital_top(fu, fw) else { return false }; if av || !(t as i32 == L0 || t as i32 == L1) { return false; }
    if fu.hypot(fw) > capital_r(fw.atan2(fu)) - 8.0 { return false; }
    [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)].iter().all(|(a, b)| capital_top(fu + a, fw + b).is_some_and(|n| !n.1 && n.0 == t))
}
/// Un cyprès : un fût étroit et sombre, plus large au milieu.
fn cypress(b: &mut B, u: i32, y: i32, w: i32, h: f64) {
    let t = 7 + (h * 40.0) as i32 % 5; b.put([u, y, w], [u, y + 1, w], "oak_log");
    b.put([u, y + 1, w], [u, y + t, w], "spruce_leaves"); b.put([u - 1, y + 2, w], [u + 1, y + t - 2, w], "spruce_leaves"); b.put([u, y + 2, w - 1], [u, y + t - 2, w + 1], "spruce_leaves");
}
/// Un arbre en fleurs, en boule.
fn blossom(b: &mut B, u: i32, y: i32, w: i32, h: f64) {
    let t = 3 + (h * 30.0) as i32 % 3; let leaf = if h > 0.8 { "oak_leaves" } else { "cherry_leaves" }; b.put([u, y, w], [u, y + t, w], "oak_log");
    b.put([u - 2, y + t, w - 1], [u + 2, y + t + 1, w + 1], leaf); b.put([u - 1, y + t, w - 2], [u + 1, y + t + 1, w + 2], leaf); b.put([u - 1, y + t + 2, w - 1], [u + 1, y + t + 2, w + 1], leaf);
}
/// Un îlot flottant : son centre (local), son rayon, la hauteur de son dessus.
pub struct Islet { pub c: [i32; 2], pub r: f64, pub y: i32 }
/// Les îlots, tirés une fois : autour de la capitale, loin des ponts et des territoires.
pub fn islets() -> &'static [Islet] {
    static I: OnceLock<Vec<Islet>> = OnceLock::new();
    I.get_or_init(|| { let mut v: Vec<Islet> = Vec::new();
        for i in 0..400 { if v.len() >= 26 { break; }
            let (a, d) = (hash_float(i, 1, 43, 1) * std::f64::consts::TAU, 300.0 + hash_float(i, 1, 43, 2) * 420.0); let r = 5.0 + hash_float(i, 1, 43, 3).powi(2) * 20.0;
            let c = [(a.cos() * d) as i32, (a.sin() * d) as i32]; let y = 12 + (hash_float(i, 1, 43, 4) * 60.0) as i32;
            if d < capital_r(a) + r + 25.0 || LANDS.iter().any(|l| ((c[0] - l.1[0]) as f64).hypot((c[1] - l.1[1]) as f64) < l.2 * 1.35 + r + 20.0) { continue; }
            if (0..4).any(|k| (0..80).any(|s| { let p = bridge_pt(k, s * 10, 0); ((c[0] - p[0]) as f64).hypot((c[1] - p[1]) as f64) < r + 28.0 })) { continue; }
            if v.iter().any(|o| ((c[0] - o.c[0]) as f64).hypot((c[1] - o.c[1]) as f64) < r + o.r + 14.0) { continue; }
            v.push(Islet { c, r, y }); }
        v })
}
fn islet_top(u: f64, w: f64) -> Option<(f64, f64)> {
    islets().iter().find_map(|l| { let (du, dw) = (u - l.c[0] as f64, w - l.c[1] as f64); let rr = l.r * (1.0 + 0.2 * (3.0 * dw.atan2(du) + l.y as f64).sin()); let d = du.hypot(dw);
        (d < rr).then(|| (l.y as f64 + ((1.0 - d / rr) * 3.0).floor(), rr - d)) })
}
/// Un territoire : son relief est dans `land_top` ; ici, ce qui le distingue, et quelques bâtiments tournés vers son pont.
fn land(b: &mut B, k: usize) {
    let (cx, cz) = (LANDS[k].1[0], LANDS[k].1[1]); let at = |u: i32, w: i32| land_top(k, (cx + u) as f64, (cz + w) as f64).map(|y| y as i32);
    for i in 0..70 { let (u, w) = (((hash_float(i, k as i32, 7, 1) - 0.5) * LANDS[k].2 * 1.5) as i32, ((hash_float(i, k as i32, 7, 2) - 0.5) * LANDS[k].2 * 1.5) as i32); let Some(y) = at(u, w) else { continue }; let (x, z, y) = (cx + u, cz + w, y + 1); let h = hash_float(i, k as i32, 7, 3);
        if (u.abs() < 40 && w.abs() < 40) || (x.abs() < 14 || z.abs() < 14) { continue; } // le cœur et l'axe du pont restent dégagés
        match k {
            0 => { if h < 0.5 { let t = 6 + (h * 14.0) as i32; b.put([x, y, z], [x, y + t, z], "dead_log"); for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { b.put([x + dx, y + t - 2, z + dz], [x + dx * 3, y + t - 1, z + dz * 3], "dead_branch"); } } else { b.put([x, y, z], [x, y + 1 + (h * 3.0) as i32, z], "crystal_violet"); b.n(x + 1, y, z, "glowcap_violet"); } }
            1 => { if h < 0.4 { b.put([x - 2, y - 1, z - 2], [x + 2, y - 1, z + 2], "obsidian"); b.put([x - 1, y, z - 1], [x + 1, y, z + 1], "basalt"); b.n(x, y, z, "magma"); } else { b.put([x - 1, y - 1, z - 1], [x + 1, y - 1, z + 1], "magma"); } } // des fumerolles, des plaques de magma
            _ => {} // la Citadelle (citadelle.rs) et le Sanctuaire interdit (infini.rs) ont leur propre végétation et leurs rochers
        }
    }
    // le cœur : des bâtiments de la planche, tournés vers le pont (vers la capitale)
    let back = [-BRIDGE_DIR[k][0], -BRIDGE_DIR[k][1]]; let rot = rot_to(back[0] as f64, back[1] as f64); let side = [-back[1], back[0]];
    let set: &[(&str, i32, i32)] = match k { 0 => &[("laboratoire", 0, 0), ("serre aethérienne", 42, -20), ("autel céleste", -40, -10)], 1 => &[("centrale d'Éther", 0, 0), ("atelier d'automates", 46, 10), ("arsenal", -46, 10)], 2 => &[], _ => &[("sanctuaire", 0, 0), ("cloître", 44, 0), ("autel céleste", -40, 6)] };
    for (i, (name, s, f)) in set.iter().enumerate() { let (u, w) = (cx + side[0] * s + back[0] * f, cz + side[1] * s + back[1] * f); let Some(y) = at(u - cx, w - cz) else { continue }; let m = model(name); let (_, o) = place_of(m, u, w, rot); put_model(b, m, o, y, rot, 100 + k as i32 * 10 + i as i32); }
    // les Terres corrompues rongent leurs édifices (trous, toits crevés, marbre noirci : voir `ruin_pass`) ; des aiguilles de
    // cristal violet les percent, appuyées contre leurs murs
    if k == 0 { for (i, name) in ["laboratoire", "serre aethérienne", "autel céleste"].iter().enumerate() { let Some((r, y, h)) = near_in(&b.placed, name, LANDS[0].1) else { continue };
        b.ruins.push(Ruin { r, y, h, seed: i as i32, burnt: false });
        for j in 0..14 { let (a, t) = (hash_float(j, i as i32, 31, 1), hash_float(j, i as i32, 31, 2)); let per = 2 * ((r[2] - r[0]) + (r[3] - r[1])); let d = (a * per as f64) as i32;
            let (u, w) = if d < r[2] - r[0] { (r[0] + d, r[1] - 1) } else if d < (r[2] - r[0]) + (r[3] - r[1]) { (r[2] + 1, r[1] + d - (r[2] - r[0])) } else if d < 2 * (r[2] - r[0]) + (r[3] - r[1]) { (r[2] - (d - (r[2] - r[0]) - (r[3] - r[1])), r[3] + 1) } else { (r[0] - 1, r[3] - (d - 2 * (r[2] - r[0]) - (r[3] - r[1]))) };
            let g = land_top(0, u as f64 + 0.5, w as f64 + 0.5).map_or(y, |g| g as i32); let ht = 4 + (t * 10.0) as i32;
            b.put([u, g - 2, w], [u, g + ht, w], "crystal_violet"); b.put([u - 1, g - 1, w], [u + 1, g + ht / 2, w], "crystal_violet"); b.put([u, g - 1, w - 1], [u, g + ht / 3, w + 1], "crystal_violet");
            if t < 0.5 { b.n(u + 2, g + 1, w, "glowcap_violet"); } } } }
    // le Laboratoire des Origines, sous les Terres : ses salles creusées dans l'île, son grand escalier qui descend du jour
    if k == 0 { for (q, id) in &crate::origines::plan().cells { b.p.push(Piece { a: *q, b: *q, id: *id }); } }
    // les Terres corrompues : trois cages de cristal violet où l'on a enfermé des survivants (le sol dégagé, une dalle sombre)
    // un perron devant les édifices des territoires (leur socle a trois blocs de haut) : on y monte à pied depuis le pont
    let perrons: &[&str] = match k { 0 => &["laboratoire"], 1 => &["centrale d'Éther", "atelier d'automates", "arsenal"], _ => &[] };
    for name in perrons { if let Some((r, y, _)) = near_in(&b.placed, name, LANDS[k].1) { let (along, edge, sgn, q0, q1) = front_of(r, back);
        for i in 1..=4 { let top = y + 4 - i; let e = edge + i * sgn;
            for q in q0..=q1 { let (u, w) = if along == 0 { (e, q) } else { (q, e) }; b.put([u, y - 8, w], [u, top, w], if k == 1 { "slate" } else { "aether_marble" }); b.air([u, top + 1, w], [u, top + 4, w]); } } } }
    if k == 1 { forge_build(b); }
    if k == 2 { let ci = citadelle::build(b); b.cit = ci; }
    if k == 3 { let s = infini::build(b); b.inf = s; }
    // la forge : les quatre poteaux d'angle de la corniche du grand atelier restaient en l'air au-dessus des braseros du toit
    // (le toit a été repris pour la Forge primordiale) : on les retire, rien d'un bâtiment ne doit flotter
    if k == 1 { for u in [-21, 21] { for w in [-597, -567] { b.air([u, 57, w], [u, 59, w]); } } }
    if k == 0 { for c in cages() { b.air([c[0] - 2, c[1], c[2] - 2], [c[0] + 2, c[1] + 4, c[2] + 2]); b.put([c[0] - 1, c[1] - 1, c[2] - 1], [c[0] + 1, c[1] - 1, c[2] + 1], "obsidian"); for q in cage_cells(c) { b.n(q[0], q[1], q[2], "crystal_violet"); } } }
}
/// Le pont vers le territoire `k`, droit le long de son axe : un tablier de dix-sept blocs entre deux balustrades, des
/// lanternes de cristal, des arches sous le tablier entre des piles qui plongent dans l'abîme, des pavillons à bannières ;
/// au départ, la porte monumentale, et sa barrière d'énergie dans l'arche.
fn bridge(b: &mut B, k: usize) -> Gate {
    let d = BRIDGE_DIR[k]; let start = bridge_start(k);
    let end = bridge_end(k);
    let p = |s: i32, q: i32| -> [i32; 2] { bridge_pt(k, s, q) }; // s le long du pont, q en travers
    let face = rot_to(d[0] as f64, d[1] as f64); let y = L0;
    for s in start..=end { let arc = (s - start).rem_euclid(36); let depth = 2 + (8.0 * (1.0 - (std::f64::consts::PI * arc as f64 / 36.0).sin())) as i32;
        for q in -8..=8 { let c = p(s, q); b.put([c[0], y - depth, c[1]], [c[0], y - 1, c[1]], "marble"); b.n(c[0], y, c[1], if q.abs() == 8 { "chiseled_stone" } else if q.abs() == 4 && s % 4 == 0 { "marble_black" } else { "polished_stone" }); }
        for q in [-8, 8] { let c = p(s, q); b.put_id([c[0], y + 1, c[1]], [c[0], y + 1, c[1]], crate::shapes::variant(id("balustrade_stone"), (face + 1) % 4, false, false, false)); if s % 12 == 0 { b.put([c[0], y + 1, c[1]], [c[0], y + 3, c[1]], "stone_pillar"); b.n(c[0], y + 4, c[1], "brass"); b.n(c[0], y + 5, c[1], "crystal_blue"); } }
        if arc == 0 { for q in [-5, 5] { let c = p(s, q); b.put([c[0] - 1, y - 34, c[1] - 1], [c[0] + 1, y - 3, c[1] + 1], "marble"); b.put([c[0], y - 40, c[1]], [c[0], y - 35, c[1]], "marble"); b.n(c[0], y - 41, c[1], "crystal_blue_point_down_2"); } }
        if (s - start) % 72 == 60 && s < end - 20 { for q in [-10, 10] { let c = p(s, q); b.put([c[0] - 1, y - 6, c[1] - 1], [c[0] + 1, y + 8, c[1] + 1], "marble"); b.put([c[0] - 2, y + 9, c[1] - 2], [c[0] + 2, y + 9, c[1] + 2], "brass"); b.n(c[0], y + 10, c[1], "crystal_blue"); b.n(c[0], y + 11, c[1], "crystal_blue_point_up_2"); for v in [y + 5, y + 6] { b.put_id([c[0] - d[0] * 2, v, c[1] - d[1] * 2], [c[0] - d[0] * 2, v, c[1] - d[1] * 2], crate::shapes::variant(id("banner_blue"), (face + 2) % 4, false, false, false)); } } }
    }
    // la porte monumentale, tournée vers le territoire, à quatorze blocs du bord de la capitale
    let m = model("porte monumentale"); let gs = start + 14; let c = p(gs, 0); let (_, o) = place_of(m, c[0], c[1], face); put_model(b, m, o, y, face, 50 + k as i32);
    let f = F { b, o: [o[0], y + 1, o[1]], rot: face, seed: 0, st: 0, flip: None }; let (wd, dd, ht) = m.size; let (u0, u1) = (-wd / 2, -wd / 2 + wd - 1); let r = 5; let mid = (dd - 1) / 2;
    let mut barrier = Vec::new(); for u in u0 + 2 * r + 1..u1 - 2 * r { let x = u as f64 / (u1 - 2 * r) as f64; let top = 12 + ((1.0 - x * x) * 5.0) as i32; for v in 0..top { barrier.push(f.at(u, v, mid)); } }
    let _ = ht; let b = f.b; for c in &barrier { b.n(c[0], c[1], c[2], "aether_glass"); }
    let (z0, z1) = (p(gs - 18, -24), p(gs + 18, 24)); let lo = [z0[0].min(z1[0]), y - 8, z0[1].min(z1[1])]; let hi = [z0[0].max(z1[0]), CH as i32 - 1, z0[1].max(z1[1])];
    Gate { barrier: barrier.iter().map(|c| world(*c)).collect(), zone: (world(lo), world(hi)) }
}
/// Un chunk de la dimension (coordonnées de chunk du monde), ou rien s'il n'en fait pas partie.
pub fn chunk(cx: i32, cz: i32) -> Option<Vec<Id>> {
    let mut v = chunk_brut(cx, cz)?; let (ox, oz) = (cx * CX as i32, cz * CX as i32);
    ruin_pass(&mut v, ox, oz); forge_pass(&mut v, ox, oz); accroche(&mut v); Some(v)
}
/// Rien d'un bâtiment ne flotte : une lanterne posée dans le vide pend à une chaîne jusqu'au plafond (s'il y en a un à
/// huit blocs au plus), sinon elle s'en va ; une bannière, une chaîne ou une lanterne murale qui ne touche rien s'en va aussi.
/// (Au bord du morceau de monde, on ne juge pas : ce qui y touche peut tenir au-delà.)
fn accroche(v: &mut [Id]) {
    static K: OnceLock<(Vec<Id>, Vec<Id>, Id)> = OnceLock::new();
    let (lant, autres, chain) = K.get_or_init(|| { let all = |p: &str| crate::blocks::BLOCKS.iter().filter(|b| b.name == p || b.name.starts_with(&format!("{p}@"))).map(|b| b.id).collect::<Vec<Id>>();
        (all("lantern"), crate::blocks::BLOCKS.iter().filter(|b| b.name.starts_with("banner_") || b.name.starts_with("wall_lantern") || b.name == "chain").map(|b| b.id).collect(), id("chain")) });
    let n = CX as usize; let at = |x: usize, y: usize, z: usize| crate::blocks::idx(x, y, z);
    let plein = |v: &[Id], i: usize| v[i] != 0 && !crate::blocks::is_water(v[i]);
    for x in 0..n { for z in 0..n { for y in 1..CH - 9 { let b = v[at(x, y, z)]; if b == 0 { continue; } let l = lant.contains(&b); if !l && !autres.contains(&b) { continue; }
        // une lanterne tient par le haut ou par le bas ; le reste, par n'importe quel côté (au bord du morceau, on ne juge pas)
        if plein(v, at(x, y + 1, z)) || plein(v, at(x, y - 1, z)) { continue; }
        let bord = x == 0 || z == 0 || x == n - 1 || z == n - 1;
        if !l && (bord || [(x + 1, y, z), (x - 1, y, z), (x, y, z + 1), (x, y, z - 1)].iter().any(|&(a, c, d)| plein(v, at(a, c, d)))) { continue; }
        if l { if let Some(k) = (1..=8).find(|k| v[at(x, y + k, z)] != 0) { for j in 1..k { v[at(x, y + j, z)] = *chain; } continue; } }
        v[at(x, y, z)] = 0; } } }
}
/// Un morceau d'Aethéria avant les passes qui rongent les ruines et changent la matière de la Forge.
fn chunk_brut(cx: i32, cz: i32) -> Option<Vec<Id>> {
    let (ox, oz) = (cx * CX as i32, cz * CX as i32); if !inside(ox as f64 + 16.0, oz as f64 + 16.0) { return None; }
    let mut v = vec![0 as Id; CA]; let n = CX as i32;
    let (ae_marble, ae_carved, balus, arched, pillar, brass_slab) = (id("aether_marble"), id("aether_carved"), id("balustrade_stone"), id("window_arched"), id("stone_pillar"), id("brass_slab"));
    let (grass, _dirt, stone, _marble, pav, slab, _dark, basalt, ash) = (id("grass"), id("dirt"), id("stone"), id("marble"), id("polished_stone"), id("marble_slab"), id("marble_black"), id("basalt"), id("ashlar"));
    let (mossy, granite, ae_slab, water, lime) = (id("mossy_stone"), id("granite"), id("aether_marble_slab"), id("water"), id("limestone"));
    for lz in 0..n { for lx in 0..n {
        let (x, z) = (ox + lx, oz + lz); let (u, w) = ((x - C[0]) as f64 + 0.5, (z - C[1]) as f64 + 0.5);
        let set = |v: &mut Vec<Id>, y: i32, b: Id| if (0..CH as i32).contains(&y) { v[crate::blocks::idx(lx as usize, y as usize, lz as usize)] = b; };
        // le dessus, le dessous (une pointe rocheuse, plus profonde au cœur), la matière
        let (top, under, cover, edge_r) = if let Some((t, avenue)) = capital_top(u, w) { let r = u.hypot(w); let e = (capital_r(w.atan2(u)) - r).max(0.0);
                // une ville de pierre : tout est pavé (de pierre claire en ville basse, de marbre plus haut), sauf les jardins
                let _ = pav; (t, if avenue || street(x - C[0], z - C[1]) > 0 { ae_marble } else if garden_block(block_of(x - C[0], z - C[1]).0) { grass } else if t < L2 as f64 { lime } else { ae_marble }, ae_marble, e) }
            else if let Some((k, t)) = (0..4).find_map(|k| land_top(k, u, w).map(|t| (k, t))) { let (du, dw) = (u - LANDS[k].1[0] as f64, w - LANDS[k].1[1] as f64); let e = (land_r(k, dw.atan2(du)) - du.hypot(dw)).max(0.0); (t, [id("abyss_rock"), basalt, grass, grass][k], [id("abyss_rock"), basalt, ash, _dirt][k], e) }
            else if let Some((t, e)) = islet_top(u, w) { (t, grass, stone, e) }
            else { continue };
        let yt = top.floor() as i32; let half = top - yt as f64 >= 0.5;
        // le dessous : une falaise qui plonge en pointes (des aiguilles de roche), moussue
        let bottom = under_tip(x as f64 + 0.5, z as f64 + 0.5).unwrap_or(yt as f64 - 8.0).max(if sous_les_profondeurs(u, w) { 0.0 } else { 2.0 }) as i32; let band = if cover == ae_marble { 10 } else { 3 }; // plus bas que le fond du monde, la pointe continue en relief lointain (`under_tip`)
        let moss = |y: i32| noise().n2(u / 7.0 + y as f64 / 9.0, w / 7.0) > 0.15;
        for y in bottom..=yt { set(&mut v, y, if y == yt { under } else if yt - y <= band { cover } else if moss(y) { mossy } else if (y + x + z).rem_euclid(7) == 0 { granite } else { stone }); }
        if half { set(&mut v, yt + 1, if cover == ae_marble { ae_slab } else { slab }); }
        // un canal : deux blocs d'eau dans un lit de marbre, des nénuphars ; une rue le franchit sur une passerelle
        if cover == ae_marble && canal(x - C[0], z - C[1]) { set(&mut v, yt - 2, ae_marble); set(&mut v, yt - 1, water); set(&mut v, yt, water);
            if street(x - C[0], z - C[1]) > 0 { set(&mut v, yt + 1, ae_slab); } else if hash_float(x, z, 103, 1) < 0.06 { set(&mut v, yt + 1, id("lily_pad")); } }
        // les canaux des grandes avenues : deux blocs d'eau dans un lit de marbre, qui descendent les terrasses en petites
        // chutes (l'eau suit la rampe de l'avenue) et, au bord de l'île, tombent dans le vide le long de la falaise ; une
        // margelle sculptée, des lanternes de cristal ; une passerelle là où une rue les franchit
        if cover == ae_marble && edge_r > 0.0 && capital_top(u, w).is_some_and(|t| t.1) { if let Some(p) = av_dist(u, w) {
            if p > AV_ROAD && p <= AV_CANAL { set(&mut v, yt + 1, 0); set(&mut v, yt - 2, ae_marble); set(&mut v, yt - 1, water); set(&mut v, yt, water);
                if street(x - C[0], z - C[1]) > 0 { set(&mut v, yt + 1, ae_slab); }
                if edge_r < 1.6 { for y in (yt - 70).max(2)..=yt { set(&mut v, y, water); } } }
            else if p > AV_CANAL && p <= AV_HALF { set(&mut v, yt, ae_carved); if (x + z).rem_euclid(12) == 0 && edge_r > 3.0 { set(&mut v, yt + 1, pillar); set(&mut v, yt + 2, pillar); set(&mut v, yt + 3, brass_slab); set(&mut v, yt + 4, id("crystal_blue_point_up_1")); } } } }
        // le parapet au bord de la capitale (sauf au départ des ponts et devant la plate-forme)
        // le rempart au bord de la capitale : trois blocs de mur, un chemin de ronde, des créneaux
        if cover == ae_marble && edge_r < 2.5 && !on_bridge_start(u, w) && (u - PLATFORM[0] as f64).hypot(w - PLATFORM[2] as f64) > 12.0 {
            if edge_r < 1.2 { for y in yt + 1..=yt + 3 { set(&mut v, y, ae_marble); } set(&mut v, yt + 3, ae_carved); if (x + z).rem_euclid(2) == 0 { set(&mut v, yt + 4, ae_marble); } if (x + z).rem_euclid(24) == 0 { set(&mut v, yt + 5, id("crystal_white")); } }
            else { set(&mut v, yt + 1, ae_marble); set(&mut v, yt + 2, ae_slab); } }
        // Les murs de terrasse, sculptés : en haut, une bordure de pierre sculptée et une balustrade ; dans le mur, des
        // fenêtres cintrées tous les six pas (les maisons creusées dans la terrasse) ; au pied, des pilastres d'or et de marbre.
        if cover == ae_marble && edge_r >= 1.5 && capital_top(u, w).is_some_and(|t| !t.1) {
            let nb = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].map(|(a, b): (f64, f64)| (a, b, capital_top(u + a, w + b).filter(|t| !t.1).map(|t| t.0)));
            if let Some((a, b, Some(low))) = nb.iter().copied().find(|n| n.2.is_some_and(|l| l < top - 3.0)) {
                let f = crate::shapes::facing_of(a, b); let along = if f % 2 == 0 { x } else { z }; let lo = low as i32;
                set(&mut v, yt, ae_carved); set(&mut v, yt + 1, crate::shapes::variant(balus, if f % 2 == 0 { 0 } else { 1 }, false, false, false));
                for y in lo + 1..yt { set(&mut v, y, if y == yt - 1 { ae_carved } else { ae_marble }); }
                if along.rem_euclid(6) == 3 { for y in lo + 2..(lo + 6).min(yt - 1) { set(&mut v, y, crate::shapes::variant(arched, f, false, false, false)); } }
            } else if let Some((_, _, Some(high))) = nb.iter().copied().find(|n| n.2.is_some_and(|h| h > top + 3.0)) {
                if (x + z).rem_euclid(6) == 0 { let hi = high as i32; for y in yt + 1..hi { set(&mut v, y, pillar); } set(&mut v, hi, brass_slab); }
            }
        }
    } }
    // les volumes posés par-dessus, dans l'ordre
    if let Some(list) = layout().grid.get(&(cx, cz)) { for &i in list { let p = layout().pieces[i as usize];
        for y in p.a[1].max(0)..=p.b[1].min(CH as i32 - 1) { for z in (p.a[2] + C[1]).max(oz)..=(p.b[2] + C[1]).min(oz + n - 1) { for x in (p.a[0] + C[0]).max(ox)..=(p.b[0] + C[0]).min(ox + n - 1) {
            v[crate::blocks::idx((x - ox) as usize, y as usize, (z - oz) as usize)] = p.id; } } } } }
    Some(v)
}
/// La Forge des Titans, volcanique : à quel point le point (monde) y est (1 sur le territoire, 0 à 70 blocs de son bord).
pub fn forge_weight(p: [f64; 3]) -> f64 { let (u, w) = (p[0] - C[0] as f64, p[2] - C[1] as f64); let (du, dw) = (u - LANDS[1].1[0] as f64, w - LANDS[1].1[1] as f64);
    let r = land_r(1, dw.atan2(du)); (1.0 - (du.hypot(dw) - r) / 70.0).clamp(0.0, 1.0) }
/// Ce que devient chaque bloc dans la Forge des Titans : le marbre blanc et l'or de la cité y sont de briques noires, d'ardoise,
/// de cuivre ; le verre, ambré comme une braise ; les cristaux bleus, du magma ; les arbres en fleurs n'y poussent pas ;
/// la pierre (moussue ou non), du basalte et du marbre noir. Les formes (marches, pentes, demi-blocs) gardent leur forme.
fn forge_map() -> &'static std::collections::HashMap<Id, Id> {
    static M: OnceLock<std::collections::HashMap<Id, Id>> = OnceLock::new();
    M.get_or_init(|| crate::blocks::BLOCKS.iter().filter_map(|b| { let (base, face) = b.name.split_once('@').map_or((b.name, ""), |(a, f)| (a, f));
        let to: String = match base { "aether_marble" | "polished_stone" => "stone_bricks_dark".into(), "aether_carved" => "marble_black".into(), "aether_glass" => "stained_glass_amber".into(),
            "crystal_blue" => "magma".into(), "stone" => "basalt".into(), "mossy_stone" => "marble_black".into(), "banner_violet" | "banner_blue" | "banner_white" => "banner_red".into(), "awning_blue" => "awning_red".into(),
            "cherry_leaves" | "flower_box" | "light_beam" | "oak_log" | "oak_leaves" => "air".into(),
            n if n.starts_with("crystal_blue_point") => "air".into(),
            n if n.starts_with("aether_marble_") => format!("slate{}", &n["aether_marble".len()..]),
            n if n.starts_with("aether_gold") => format!("brass{}", &n["aether_gold".len()..]),
            _ => return None };
        let id = if to == "air" { Some(0) } else if face.is_empty() { by_name(&to) } else { by_name(&format!("{to}@{face}")).or_else(|| by_name(&to)) }; id.map(|i| (b.id, i)) }).collect())
}
/// La Forge volcanique : la matière changée (voir `forge_map`), et au sol, un réseau de fissures où luit le magma.
fn forge_pass(v: &mut [Id], ox: i32, oz: i32) {
    let n = CX as i32; let (c, r) = (LANDS[1].1, LANDS[1].2 + VOLCAN.0[1].abs() as f64 + VOLCAN.1); let (lx, lz) = (ox - C[0], oz - C[1]);
    if lx + n < c[0] - r as i32 || lx > c[0] + r as i32 || lz + n < c[1] - r as i32 || lz > c[1] + r as i32 { return; }
    let m = forge_map(); let magma = id("magma"); let obs = id("obsidian");
    let rune = id("aether_rune");
    for z in 0..n { for x in 0..n { let (u, w) = (lx + x, lz + z); let Some(lt) = land_top(1, u as f64 + 0.5, w as f64 + 0.5) else { continue }; let lt = lt as i32;
        let mut top = true;
        for y in (0..CH as i32).rev() { let i = crate::blocks::idx(x as usize, y as usize, z as usize); let b = v[i]; if b == 0 { continue; }
            if let Some(&t) = m.get(&b) { v[i] = t; }
            if top { top = false; if !crate::blocks::is_solid(v[i]) || y > lt + 1 || v[i] == rune { continue; } // le sol seulement (pas les toits, ni les dalles)
                // les fissures : là où le bruit change de signe, une veine de magma ; autour, l'obsidienne
                let k = noise().n2(u as f64 / 23.0 + 300.0, w as f64 / 23.0) + 0.35 * noise().n2(u as f64 / 7.0, w as f64 / 7.0 + 90.0);
                if k.abs() < 0.035 { v[i] = magma; } else if k.abs() < 0.07 { v[i] = obs; } } }
        // la lave des cratères et des lacs, jusqu'à son niveau ; sous elle, de l'obsidienne
        if let Some(l) = forge_lava(u as f64 + 0.5, w as f64 + 0.5) { let lava = id("lava"); for y in (lt - 3).max(1)..=l.min(CH as i32 - 1) { let i = crate::blocks::idx(x as usize, y as usize, z as usize);
            if y <= lt { if v[i] != 0 && crate::blocks::is_solid(v[i]) && y == lt { v[i] = obs; } } else if v[i] == 0 { v[i] = lava; } } } } }
}
/// Les formes de marbre (marches, demi-blocs, colonnes) et leurs pendants rongés : d'ardoise (noircies), de moellons (usées).
fn shaped() -> &'static std::collections::HashMap<Id, (Id, Id)> {
    static M: OnceLock<std::collections::HashMap<Id, (Id, Id)>> = OnceLock::new();
    M.get_or_init(|| crate::blocks::BLOCKS.iter().filter_map(|b| { let suf = b.name.strip_prefix("aether_marble").or_else(|| b.name.strip_prefix("marble"))?; if !suf.starts_with('_') { return None; }
        Some((b.id, (by_name(&format!("slate{suf}"))?, by_name(&format!("cobblestone{suf}"))?))) }).collect())
}
/// La corruption ronge les édifices des Terres : le marbre noircit et se fissure (plus près du sol, par plaques), des
/// veines de cristal violet le traversent, les vitres sont brisées, l'or arraché, les murs troués par endroits, le toit
/// crevé. Le sol de l'édifice et ses quatre premiers blocs restent entiers : on y entre, on y marche.
/// Ce que la corruption (ou le feu) fait d'un bloc d'une ruine (0 : il est tombé) ; la même réponse pour une case, d'où
/// qu'on la demande (le morceau de monde qui la contient ou son voisin).
fn degrade(ru: &Ruin, x: i32, y: i32, z: i32, b: Id) -> Id {
    let (crys0, dark, cracked, basalt, mossy) = (id("crystal_violet"), id("marble_black"), id("cracked_wall"), id("basalt"), id("mossy_stone"));
    if b == 0 || b == crys0 { return b; } let crys = if ru.burnt { mossy } else { crys0 };
    let br = [(ru.r[0] + (ru.r[2] - ru.r[0]) / 4, ru.r[1] + (ru.r[3] - ru.r[1]) / 3), (ru.r[2] - (ru.r[2] - ru.r[0]) / 3, ru.r[3] - (ru.r[3] - ru.r[1]) / 4)].map(|(u, w)| [(u + C[0]) as f64, (ru.y + ru.h) as f64 - 1.0, (w + C[1]) as f64]);
    let rad = (ru.h as f64 * 0.3).clamp(4.0, 8.0);
    let name = crate::blocks::BLOCKS[b as usize].name; let hy = (y - ru.y) as f64 / ru.h.max(1) as f64; let low = y < ru.y + 4;
    let (fx, fy, fz) = (x as f64, y as f64, z as f64); let blob = noise().n3(fx / 5.0, fy / 5.0 + ru.seed as f64 * 7.0, fz / 5.0); let h = hash_float(x, z, y, 211 + ru.seed);
    // deux brèches dans le toit, à des coins opposés ; des trous dans les murs
    if !low && br.iter().any(|c| { let (dx, dy, dz) = (fx - c[0], (fy - c[1]) * 1.4, fz - c[2]); (dx * dx + dy * dy + dz * dz).sqrt() < rad }) { return 0; }
    if !low && (blob > 0.62 || h < 0.035) { return 0; }
    if name.contains("glass") || name.contains("window") || name.contains("pane") { return if h < 0.55 { 0 } else if h < 0.7 { crys } else { b }; }
    if !low && (name.contains("gold") || name.contains("brass")) && h < 0.4 { return 0; }
    if name.contains("banner") || name.contains("flower") || name.contains("leaves") || name.contains("blossom") { return if h < 0.7 { 0 } else { b }; }
    // les colonnes, marches et demi-blocs de marbre : la même forme, d'ardoise ou de moellons
    if let Some(&(dk, worn)) = shaped().get(&b) { let rot = blob + 0.7 * (1.0 - hy) + 0.02; return if rot > 0.45 { dk } else if rot > 0.2 || h < 0.1 { worn } else { b }; }
    // le marbre et la pierre (les blocs pleins seulement : les marches, les dalles gardent leur forme)
    let bk = &crate::blocks::BLOCKS[b as usize]; if !bk.solid || !matches!(bk.shape, crate::blocks::Shape::Cube) || bk.model.is_some() || ["stairs", "slab", "balustrade", "_top", "fence", "arch"].iter().any(|k| name.contains(k)) { return b; }
    let rot = blob + 0.7 * (1.0 - hy) + 0.02; // la corruption monte du sol
    if h < 0.04 + 0.05 * (1.0 - hy) { crys } else if rot > 0.45 { if h < 0.5 { dark } else { basalt } } else if rot > 0.2 { if h < 0.5 { cracked } else { mossy } } else if h < 0.12 { cracked } else { b }
}
/// Les ruines (les Terres corrompues, les hameaux brûlés de la Citadelle) : chaque bloc rongé (`degrade`), puis tout ce que
/// les trous ont laissé en l'air tombe : rien d'un bâtiment ne flotte. Pour en juger, on regarde aussi les morceaux voisins
/// (jusqu'à seize blocs autour : un débris est plus petit), rongés de la même façon.
fn ruin_pass(v: &mut [Id], ox: i32, oz: i32) {
    let n = CX as i32; const M: i32 = 16;
    for ru in &layout().ruins { let (x0, x1, z0, z1) = ((ru.r[0] + C[0] - 2).max(ox), (ru.r[2] + C[0] + 2).min(ox + n - 1), (ru.r[1] + C[1] - 2).max(oz), (ru.r[3] + C[1] + 2).min(oz + n - 1)); if x0 > x1 || z0 > z1 { continue; }
        let (y0, y1) = ((ru.y - 1).max(0), (ru.y + ru.h + 24).min(CH as i32 - 1));
        // la région étendue (dans l'emprise de la ruine), lue dans les morceaux bruts voisins, puis rongée
        let (ex0, ex1, ez0, ez1) = ((ru.r[0] + C[0] - 2).max(ox - M), (ru.r[2] + C[0] + 2).min(ox + n - 1 + M), (ru.r[1] + C[1] - 2).max(oz - M), (ru.r[3] + C[1] + 2).min(oz + n - 1 + M));
        let (nx, ny, nz) = (ex1 - ex0 + 1, y1 - y0 + 1, ez1 - ez0 + 1); let k = |x: i32, y: i32, z: i32| (((y - y0) * nz + (z - ez0)) * nx + (x - ex0)) as usize;
        let mut g = vec![0 as Id; (nx * ny * nz) as usize]; let mut brut: std::collections::HashMap<(i32, i32), Option<Vec<Id>>> = std::collections::HashMap::new();
        for z in ez0..=ez1 { for x in ex0..=ex1 { let (cx, cz) = (x.div_euclid(n), z.div_euclid(n)); let mine = cx * n == ox && cz * n == oz;
            let col: Option<&Vec<Id>> = if mine { None } else { brut.entry((cx, cz)).or_insert_with(|| chunk_brut(cx, cz)).as_ref() };
            for y in y0..=y1 { let i = crate::blocks::idx(x.rem_euclid(n) as usize, y as usize, z.rem_euclid(n) as usize);
                let b = if mine { v[i] } else { col.map_or(0, |c| c[i]) }; g[k(x, y, z)] = degrade(ru, x, y, z, b); } } }
        // ce qui tient au sol : on part du sol de la ruine et du bord de la région étendue (au-delà, ça peut tenir)
        let mut seen = vec![false; g.len()]; let mut q = Vec::new();
        for z in ez0..=ez1 { for x in ex0..=ex1 { for y in y0..=y1 { let edge = y == y0 || (x == ex0 && ex0 == ox - M) || (x == ex1 && ex1 == ox + n - 1 + M) || (z == ez0 && ez0 == oz - M) || (z == ez1 && ez1 == oz + n - 1 + M);
            if edge && g[k(x, y, z)] != 0 { seen[k(x, y, z)] = true; q.push([x, y, z]); } } } }
        while let Some(p) = q.pop() { for d in [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] { let (x, y, z) = (p[0] + d[0], p[1] + d[1], p[2] + d[2]);
            if x < ex0 || x > ex1 || y < y0 || y > y1 || z < ez0 || z > ez1 || seen[k(x, y, z)] || g[k(x, y, z)] == 0 { continue; } seen[k(x, y, z)] = true; q.push([x, y, z]); } }
        for z in z0..=z1 { for x in x0..=x1 { for y in y0..=y1 { let i = crate::blocks::idx((x - ox) as usize, y as usize, (z - oz) as usize); let b = g[k(x, y, z)];
            v[i] = if b != 0 && !seen[k(x, y, z)] && !crate::blocks::is_water(b) { 0 } else { b }; } } }
        // au-dessus de la région (y1) : rien ne change
    }
}
fn on_bridge_start(u: f64, w: f64) -> bool { (0..4).any(|k| { let (d, s) = (BRIDGE_DIR[k], bridge_start(k) + 6); let c = bridge_pt(k, s, 0); let _ = d; (u - c[0] as f64).hypot(w - c[1] as f64) < 14.0 }) }
/// Un point du pont `k` : `s` le long de son cap, `q` en travers (le pont est décalé de `BRIDGE_OFF`).
pub fn bridge_pt(k: usize, s: i32, q: i32) -> [i32; 2] { let d = BRIDGE_DIR[k]; let q = q + BRIDGE_OFF[k]; [d[0] * s - d[1] * q, d[1] * s + d[0] * q] }
/// Là où le pont quitte la capitale : le dernier pas sur l'île, moins six (le tablier s'ancre dans le rocher).
fn bridge_start(k: usize) -> i32 { static S: OnceLock<[i32; 4]> = OnceLock::new(); S.get_or_init(|| [0, 1, 2, 3].map(bridge_start_of))[k] }
/// Où le pont `k` touche son territoire (six pas dans la terre).
pub fn bridge_end(k: usize) -> i32 { let d = BRIDGE_DIR[k]; let land_c = LANDS[k].1; let along = land_c[0] * d[0] + land_c[1] * d[1]; along - (0..400).find(|t| { let c = bridge_pt(k, along - t, 0); land_top(k, c[0] as f64, c[1] as f64).is_none() }).unwrap_or(0) + 6 }
pub fn bridge_begin(k: usize) -> i32 { bridge_start(k) }
fn bridge_start_of(k: usize) -> i32 { let mut s = 0; while s < 600 { let c = bridge_pt(k, s, 0); if capital_top(c[0] as f64 + 0.5, c[1] as f64 + 0.5).is_none() { break; } s += 1; } s - 6 }
/// (Aussi pour le relief lointain et la carte : `None` au-dessus du vide.)
/// Le sol où l'on se tient en (x, z) : le relief de la ville et des territoires ; dans les cachots de la Prison des
/// Sans-Noms, leur sol (les gardes et les prisonniers du bas le trouvent ainsi).
pub fn ground(x: f64, z: f64) -> Option<f64> { let (u, w) = (x - C[0] as f64, z - C[1] as f64);
    if let Some(y) = citadelle().cachots.sol.get(&(u.floor() as i32, w.floor() as i32)) { return Some(*y as f64); } capital_top(u, w).map(|t| t.0).or_else(|| (0..4).find_map(|k| land_top(k, u, w))).or_else(|| islet_top(u, w).map(|t| t.0)) }

// --------------------------------------------------------------------------------------------- dans la partie
/// Ce que la partie retient d'Aethéria (enregistré) : d'où l'on est venu, le dernier endroit sûr, les portes ouvertes.
#[derive(Default, Clone, Debug)]
pub struct State { pub here: f64, pub back: Option<[f64; 3]>, pub safe: Option<[f64; 3]>, pub opened: [usize; 4], pad_t: f64, /** les habitants de la capitale (non enregistrés : on les recrée en arrivant) */ pub folk: Vec<crate::aeth_pnj::Walker>,
    /** les gardes pleinement simulés (indice dans `folk`) */ pub gardes: std::collections::HashMap<usize, crate::infiltration::Garde>,
    /** la jauge d'Éther ; le niveau de la lame d'Éther (0 : pas encore) ; recherché par la garde */ pub ether: f64, pub blade: u8, pub wanted: bool,
    /** les Terres corrompues : leurs créatures sont-elles là ; minuterie */ pub terres_pop: bool, pub terres_t: f64, pub terres_slots: [u8; 12],
    /** le combat de Prototype Zéro */ pub pz: crate::origines::Pz,
    /** le combat du Titan de Bronze */ pub titan: crate::primordiale::Titan,
    /** les yeux de cristal de la Prison des Sans-Noms */ pub cachots: crate::rebelles::Cachots,
    /** le combat du Geôlier éternel */ pub geolier: crate::geolier::Geolier,
    /** les pouvoirs d'Éther (le choisi, les recharges, les effets) */ pub pouvoirs: crate::pouvoirs::Pouvoirs,
    /** le combat de Chronos */ pub chronos: crate::chronos::Chronos,
    /** la nuit sans Éther (acte VI) */ pub crise: crate::crise::Crise,
    /** les profondeurs du Puits (acte VI) */ pub puits: crate::puits::Puits,
    /** le noyau d'AION (acte VI, quête 23) */ pub extinction: crate::extinction::Extinction,
    /** le combat d'Azrael (acte VI, quête 24) */ pub azrael: crate::azrael::Azrael,
    /** la guerre des cinq factions (acte VII) */ pub guerre: crate::guerre::Guerre,
    /** le siège du palais et le dernier adversaire (acte VII) */ pub siege: crate::siege::Siege,
    /** la Forge des Titans : ses automates sont-ils là, leurs places ; l'alarme (s), les renforts déjà sortis */ pub forge_pop: bool, pub forge_slots: [u8; 12], pub alarme: f64, pub renforts: u8,
    /** NEXUS bloqué depuis (s) */ pub nexus_stuck: f64,
    /** le Bouclier d'Éther rompu jusqu'à (instant de la partie) ; la contre-attaque ouverte jusqu'à */ pub ether_rompu: f64, pub riposte: f64 }
/// Où l'on arrive : au milieu de la plate-forme, face à la cité (vers le nord).
pub fn arrival() -> [f64; 3] { let p = world([PLATFORM[0], PLATFORM[1], PLATFORM[2]]); [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5] }
/// Le portail aethérien du monde principal : l'arche au nord de la place de la dernière capitale (sa case de pied).
pub fn portal_pad(o: [i32; 3]) -> [i32; 3] { crate::capitale::at(o, [0, crate::capitale::DEPTH + 1, -6]) }

impl Session {
    pub fn in_aetheria(&self) -> bool { inside(self.player.p[0], self.player.p[2]) }
    /// Le portail d'Aethéria est-il éveillé ? (une des fins du chapitre I, ou l'ouverture forcée par /aetheria)
    pub fn aeth_awake(&self) -> bool { ["fin_renaissance", "fin_gardien", "fin_heritier", "aeth_portail"].iter().any(|f| self.flag(f)) }
    /// La porte du pont `k` (0 à 3) est-elle ouverte (entièrement) ?
    pub fn aeth_gate_open(&self, k: usize) -> bool { self.aeth.opened[k] >= gates()[k].barrier.len() }
    /// Une case qu'on ne creuse pas et où l'on ne bâtit pas : la zone d'une porte encore fermée.
    pub fn aeth_protected(&self, p: [i32; 3]) -> bool {
        if self.creative || !inside(p[0] as f64, p[2] as f64) { return false; }
        gates().iter().enumerate().any(|(k, g)| !self.aeth_gate_open(k) && (0..3).all(|i| p[i] >= g.zone.0[i] && p[i] <= g.zone.1[i]))
    }
    /// Poser un bloc ici ? Non au-dessus du vide (rien de plein dessous jusqu'au fond) : pas de pont improvisé.
    pub fn aeth_refuse(&self, p: [i32; 3]) -> Option<&'static str> {
        if self.creative || !inside(p[0] as f64, p[2] as f64) { return None; }
        let held = (1..=p[1]).any(|d| self.world.get(p[0], p[1] - d, p[2]).is_some_and(|b| b != 0 && crate::blocks::is_solid(b)));
        (!held).then_some("L'abîme d'Aethéria ne porte rien : on n'y bâtit pas")
    }
    /// Passer d'un monde à l'autre : la position, l'élan à zéro ; le reste suit (inventaire, quêtes, compétences).
    fn aeth_jump(&mut self, to: [f64; 3], yaw: f64) { self.player.p = to; self.player.v = [0.0; 3]; self.player.yaw = yaw; self.dirty = true; self.sound.place("crystal_white"); }
    /// Entrer dans Aethéria (par le portail, ou par la commande) : on retient d'où l'on vient ; la première fois, la cinématique.
    pub fn aeth_enter(&mut self, back: [f64; 3]) {
        self.aeth.back = Some(back); let a = arrival(); self.aeth_jump(a, std::f64::consts::PI); self.aeth.safe = Some(a);
        if !self.flag("aetheria_vue") { self.camp.flags.insert("aetheria_vue".into()); self.camp_scene("aetheria"); self.earn(60.0, "Aethéria découverte"); self.notes.push("Aethéria, la cité de l'Éternité. Le portail de retour est sur la place, au pied de la plate-forme.".into()); }
        else { self.notes.push("Vous voici de retour à Aethéria.".into()); }
        // le chapitre II commence (une fois) : « Un monde impossible »
        if self.quest_state("a2_01") == crate::recit::St::Indisponible { let _ = self.camp_do("quete a2_01 acceptee"); self.aeth.ether = crate::infiltration::ETHER_MAX; }
    }
    /// Revenir dans le monde principal : là d'où l'on était parti, sinon au point de départ.
    pub fn aeth_leave(&mut self) { let to = self.aeth.back.unwrap_or(self.spawn); self.aeth_jump(to, 0.0); self.notes.push("Le portail vous rend au monde que vous connaissez.".into()); }
    /// Clic droit sur un habitant d'Aethéria : il s'arrête, se tourne vers vous et vous parle (sa réplique s'affiche).
    /// On parle à celui qui est sous le réticule, à moins de quatre blocs, devant le bloc visé.
    pub(crate) fn aeth_greet(&mut self) -> bool {
        if !self.in_aetheria() || self.aeth.folk.is_empty() { return false; }
        let (o, d) = (self.eye, self.look); let block_t = if self.target.is_some() { self.ray_t } else { f64::INFINITY }; let head = self.player.eye(); let mut best: Option<(f64, usize)> = None;
        for (k, f) in self.aeth.folk.iter().enumerate() { if f.pose == 9 || f.p[1] < -500.0 || (f.p[0] - head[0]).abs() > 6.0 || (f.p[2] - head[2]).abs() > 6.0 { continue; }
            let (h, b) = match f.pose { 1 | 2 => (1.15, [f.p[0], f.p[1] - 0.2, f.p[2]]), 3 => (0.5, f.p), _ => (1.8, f.p) };
            if let Some(t) = crate::survival::ray_box(o, d, b, 0.45, h) { let q = [o[0] + d[0] * t - head[0], o[1] + d[1] * t - head[1], o[2] + d[2] * t - head[2]]; // à portée de voix : à quatre blocs et demi de la tête (la caméra peut être en retrait)
                if t < block_t + 0.3 && (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() <= 4.5 && best.is_none_or(|x| t < x.0) { best = Some((t, k)); } } }
        let Some((_, k)) = best else { return false }; let n = (self.hours * 3.0) as u32;
        let age = self.age(); let f = &mut self.aeth.folk[k]; let qui = match (f.kind, age) { (6 | 7, Some(a)) => crate::aeth_pnj::UNIFORMES[a], _ => crate::aeth_pnj::NAMES[f.kind as usize % 12] }; let said = format!("{qui} : « {} »", crate::aeth_pnj::line_age(f, n, age));
        if f.pose == 0 { f.yaw = (head[0] - f.p[0]).atan2(head[2] - f.p[2]); f.pause = f.pause.max(6.0); f.moving = false; } // il s'arrête pour vous parler
        self.notes.push(said); if self.quest_state("a2_01").active() { let _ = self.camp_do("objectif a2_01.habitants"); } true
    }
    pub(crate) fn aeth_tick(&mut self, dt: f64) {
        let here = self.in_aetheria(); self.aeth.here += ((here as u8 as f64) - self.aeth.here) * (dt / 2.0).min(1.0);
        // la lame d'Éther, remise par Naelia (le récit pose le drapeau « aeth_lame »)
        if self.flag("aeth_lame") && self.aeth.blade == 0 { self.aeth.blade = 1; self.aeth.ether = crate::infiltration::ETHER_MAX; self.notes.push("Lame d'Éther : le brassard se referme sur votre avant-bras droit. Touche F : une élimination silencieuse, par derrière, sur qui ne vous a pas repéré.".into()); }
        // la lame stabilisée (niveau II), récompense de l'acte IV
        if self.flag("aeth_lame2") && self.aeth.blade < 2 && self.aeth.blade > 0 { self.aeth.blade = 2; self.notes.push("Lame d'Éther stabilisée (niveau II) : elle perce désormais l'armure d'Éther des gardes d'élite.".into()); self.dirty = true; }
        if here { if self.aeth.folk.is_empty() { self.aeth.folk = crate::aeth_pnj::population(); } crate::aeth_pnj::tick(&mut self.aeth.folk, dt, &self.world);
            // la nuit sans Éther : les rues de la capitale se sont vidées (chacun s'est barricadé chez soi)
            if self.crise_active() { let c = world([PALACE[0], 0, PALACE[1]]); for f in self.aeth.folk.iter_mut() { let (du, dw) = (f.p[0] - c[0] as f64, f.p[2] - c[2] as f64); if du.hypot(dw) < capital_r(dw.atan2(du)) + 10.0 { f.p[1] = -1000.0; } } } self.infiltration_tick(dt); } else if !self.aeth.folk.is_empty() { self.aeth.folk.clear(); }
        self.terres_tick(dt);
        if self.dead.is_some() { self.aeth.pad_t = 0.0; return; }
        let feet = [self.player.p[0].floor() as i32, (self.player.p[1] + 0.05).floor() as i32, self.player.p[2].floor() as i32];
        if here {
            if self.player.ground { self.aeth.safe = Some(self.player.p); }
            // l'abîme : qui y tombe meurt ; son sac l'attend au dernier endroit sûr
            if self.player.p[1] < -16.0 && !self.creative { if let Some(s) = self.aeth.safe { self.player.p = s; } self.die("Tombé dans l'abîme d'Aethéria"); return; }
            let pad = world(RETURN_PAD); let on = self.ride.is_none() && (feet[0] - pad[0]).abs() <= 2 && feet[2] == pad[2] && (feet[1] - pad[1]).abs() <= 1;
            if on { self.aeth.pad_t += dt; if self.aeth.pad_t > 0.8 { self.aeth.pad_t = 0.0; self.aeth_leave(); } } else { self.aeth.pad_t = 0.0; }
            // les portes des ponts que la campagne a ouvertes s'effacent peu à peu, du centre vers les bords
            for k in 0..4 { if self.flag(&format!("aeth_pont{}", k + 1)) && !self.aeth_gate_open(k) {
                let g = &gates()[k]; let n = (self.aeth.opened[k] + 18).min(g.barrier.len()); let cells: Vec<[i32; 3]> = g.barrier[self.aeth.opened[k]..n].to_vec();
                if cells.iter().all(|c| self.world.get(c[0], c[1], c[2]).is_some()) { let e: Vec<(i32, i32, i32, Id)> = cells.iter().map(|c| (c[0], c[1], c[2], 0)).collect(); self.world.edit_many(&e); if self.aeth.opened[k] == 0 { self.notes.push(format!("La porte d'énergie du pont vers {} s'efface.", LANDS[k].0)); } self.aeth.opened[k] = n; self.dirty = true; } } }
        } else if self.aeth_awake() {
            // le portail aethérien de la dernière capitale : éveillé, il luit ; s'y tenir un instant emporte à Aethéria
            let Some(o) = self.site("capitale") else { return }; let pad = portal_pad(o);
            if (self.player.p[0] - pad[0] as f64).hypot(self.player.p[2] - pad[2] as f64) < 40.0 {
                let glow = id("light_beam"); let cells: Vec<(i32, i32, i32, Id)> = (-1..=1).flat_map(|dx| (0..4).map(move |dy| (pad[0] + dx, pad[1] + dy, pad[2], glow))).filter(|c| self.world.get(c.0, c.1, c.2) == Some(0)).collect();
                if !cells.is_empty() { self.world.edit_many(&cells); }
            }
            let on = self.ride.is_none() && (feet[0] - pad[0]).abs() <= 1 && feet[2] == pad[2] && (feet[1] - pad[1]).abs() <= 1;
            if on { self.aeth.pad_t += dt; if self.aeth.pad_t > 0.8 { self.aeth.pad_t = 0.0; let back = [pad[0] as f64 + 0.5, pad[1] as f64, pad[2] as f64 + 3.5]; self.aeth_enter(back); } } else { self.aeth.pad_t = 0.0; }
        }
    }
    pub fn aeth_save(&self) -> String {
        let s = &self.aeth; let mut o = format!("aetheria {} {} {} {}", s.opened[0], s.opened[1], s.opened[2], s.opened[3]);
        for p in [s.back, s.safe] { match p { Some(p) => o += &format!(" {:.2},{:.2},{:.2}", p[0], p[1], p[2]), None => o += " -" } }
        o + &format!(" {} {:.1} {}\n", s.blade, s.ether, s.wanted as u8) // la lame, la jauge d'Éther, recherché
    }
    pub(crate) fn aeth_load(&mut self, a: &[&str]) {
        for k in 0..4 { self.aeth.opened[k] = a.get(k).and_then(|x| x.parse().ok()).unwrap_or(0); }
        let pos = |x: Option<&&str>| x.and_then(|x| { let v: Vec<f64> = x.split(',').filter_map(|n| n.parse().ok()).collect(); (v.len() == 3).then(|| [v[0], v[1], v[2]]) });
        self.aeth.back = pos(a.get(4)); self.aeth.safe = pos(a.get(5));
        self.aeth.blade = a.get(6).and_then(|x| x.parse().ok()).unwrap_or(0); self.aeth.ether = a.get(7).and_then(|x| x.parse().ok()).unwrap_or(0.0); self.aeth.wanted = a.get(8) == Some(&"1");
    }
}
