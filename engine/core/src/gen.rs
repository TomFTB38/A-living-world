//! Génération procédurale : le monde est une fonction pure de (seed, x, y, z).
use crate::biome::{Biome, Climate, Mix};
use crate::blocks::*;
use crate::det::{cos, hypot2, hypot3, round, sin};
use crate::noise::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

const TREE_CELL: i32 = 13; const ROCK_CELL: i32 = 19; const BONE_CELL: i32 = 96; const POND_CELL: i32 = 96; const STAMP_REACH: i32 = 38; const CORAL_CELL: i32 = 17; const WRECK_CELL: i32 = 260; /** une cachette de trésor (cairn sur un coffre enfoui) au plus par case de ce côté */ pub const CACHE_CELL: i32 = 180; /** un point de vue (belvédère sur un sommet) au plus par case de ce côté */ pub const VIEW_CELL: i32 = 420; /** une tache de biome rare au plus par case de ce côté */ pub const RARE_CELL: i32 = 1100;
/// Les biomes rares : des taches au milieu des pays tempérés.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Rare { /** cerisiers en fleur, pétales au sol */ Cerisiers, /** érables rouges et orangés, feuilles mortes au sol */ Automne }
impl Rare { pub fn name(self) -> &'static str { match self { Rare::Cerisiers => "Bois de cerisiers en fleur", Rare::Automne => "Forêt d'automne" } } pub fn bit(self) -> u16 { match self { Rare::Cerisiers => 1 << 12, Rare::Automne => 1 << 13 } } } /** maille des lieux de surface (tour de guet, cimetière, camp de brigands) */ pub(crate) const SITE_CELL: i32 = 168;

#[derive(Clone, Copy, Default, Debug)]
pub struct Column { pub mix: Mix, pub wet: bool, pub h: f64, pub water: f64, pub still: bool, pub forest: f64, pub path: f64, pub bank: f64, pub cliff: f64 }
#[derive(Clone, Copy)] struct Pond { x: f64, z: f64, r: f64, level: f64 }
struct Raw { wx: f64, wz: f64, low: f64, hs: f64, massif: f64 }
/// Empreinte : voxels (x, y, z, id) d'un arbre ou d'un rocher, posés dans chaque chunk touché.
pub struct Stamp { pub(crate) data: Vec<[i32; 4]>, pub(crate) force: bool, pub(crate) ground: bool }

struct Bed { d_r: f64, wid: f64, l: f64, grad: f64 }
/// Niveau de la mer.
pub const SEA: f64 = 47.0;
const LIP: f64 = 0.55; // part du lit qui se déverse au bord d'un palier
fn fdiv(a: i32, b: i32) -> i32 { a.div_euclid(b) }
#[inline] fn ri(x: f64) -> i32 { round(x) as i32 }

/// Les mondes plats, pour construire : une graine marquée (les bits 12 à 30 valent FLAT) ; tout le jeu dérive de la graine,
/// la sauvegarde, la génération et les fils de calcul le savent donc d'eux-mêmes.
pub const FLAT: i32 = 0x2F1A_7000; const FLAT_MASK: i32 = 0x7FFF_F000;
/// Un bâtiment de la galerie du monde plat.
#[derive(Clone, Copy, Debug)]
pub struct Exhibit { pub kind: crate::patrons::Kind, pub var: u8, pub lot: crate::batisse::Lot, pub y0: i32, /** emprise [x0, z0, x1, z1] dans le repère du patron */ pub ext: [i32; 4] }
/// La version des règles qui placent les lieux. 1 : un lieu dans 60 % des mailles (jusqu'au 30 novembre 2026) ; 2 : dans
/// 20 %. Un monde garde les règles avec lesquelles il est né (sa sauvegarde le dit), sinon ses lieux bougeraient. Réglée par
/// le jeu avant d'ouvrir un monde ; chaque générateur la retient à sa naissance.
pub const PLACES_V: u8 = 2;
static PLACES_NOW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(PLACES_V);
pub fn set_places_version(v: u8) { PLACES_NOW.store(v.clamp(1, PLACES_V), std::sync::atomic::Ordering::Relaxed); }
pub fn places_version() -> u8 { PLACES_NOW.load(std::sync::atomic::Ordering::Relaxed) }
pub fn is_flat(seed: i32) -> bool { seed & FLAT_MASK == FLAT }
/// La hauteur du sol d'herbe d'un monde plat.
pub const FLAT_Y: i32 = 54;
pub struct WorldGen {
    pub seed: i32, /** monde plat : une prairie sans fin, sans relief, sans villages */ pub flat: bool, /** les règles des lieux (`PLACES_V`) */ pub places_v: u8, gallery: std::cell::OnceCell<(Vec<(i32, i32, i32, Id)>, Vec<Exhibit>)>,
    n_base: Noise, n_hill: Noise, n_warp: Noise, n_river: Noise, n_path: Noise, n_forest: Noise, n_cliff: Noise, pub(crate) n_cave: Noise, pub n_deco: Noise,
    pub climate: Climate,
    ponds: RefCell<HashMap<(i32, i32), Option<Pond>>>,
    /** le lieu en chantier : son centre et ses quarts de tour (les plans se dessinent droits, le terrain se lit tourné) */ pub(crate) site_rot: std::cell::Cell<(i32, i32, u8)>, pub(crate) places: std::cell::RefCell<std::collections::HashMap<(i32, i32), Option<crate::sites::Place>>>, stamps: RefCell<HashMap<(u8, i32, i32), Option<Rc<Stamp>>>>,
    /// Villages déjà tracés, par case de la grille des villages.
    pub(crate) towns: RefCell<HashMap<(i32, i32), Option<Rc<crate::village::Site>>>>,
    /// Grandes salles karstiques déjà tracées, par case.
    pub(crate) halls: RefCell<HashMap<(i32, i32), Option<crate::karst::Hall>>>,
}

impl WorldGen {
    pub fn new(seed: i32) -> Self {
        let s = seed; let n = |k: i32| Noise::new(s.wrapping_add(k));
        WorldGen { places_v: places_version(), places: Default::default(), site_rot: Default::default(), seed: s, flat: is_flat(s), gallery: std::cell::OnceCell::new(), n_base: n(1), n_hill: n(2), n_warp: n(3), n_river: n(4), n_path: n(5), n_forest: n(6), n_cliff: n(7), n_cave: n(8), n_deco: n(9), climate: Climate::new(s), ponds: RefCell::new(HashMap::new()), stamps: RefCell::new(HashMap::new()), towns: RefCell::new(HashMap::new()), halls: RefCell::new(HashMap::new()) }
    }
    fn raw_height(&self, x: f64, z: f64) -> Raw { let m = self.climate.at(x, z); let r = self.raw_land(x, z, &m); self.seafloor(r, &m) }
    /// Mer et océan : la côte se relève d'abord un peu (pas de terre sous le niveau de la mer qui resterait sèche à côté de l'eau),
    /// puis le sol plonge vers le fond marin : petits fonds sableux près des côtes, grand large profond avec ses monts sous-marins
    /// et ses fosses, et des îles qui percent la surface.
    fn seafloor(&self, r: Raw, m: &crate::biome::Mix) -> Raw {
        let o = m.sea; if m.shore <= 0.0 { return r; }
        let Raw { wx, wz, low, hs, massif } = r;
        let shelf = SEA - 3.5 - 5.0 * self.n_base.fbm(wx / 160.0 + 70.0, wz / 160.0 - 12.0, 3); // plateau côtier
        let abyss = SEA - 20.0 - 12.0 * self.n_base.fbm(wx / 420.0 - 33.0, wz / 420.0 + 87.0, 3) + 9.0 * (1.0 - self.n_cliff.fbm(wx / 210.0 + 5.0, wz / 210.0 + 61.0, 2).abs() * 2.2).max(0.0); // large : fosses et dorsales
        let mut floor = lerp(shelf, abyss, m.deep);
        // Îles : des terres hautes isolées au large, avec leur propre plage.
        let isle = smooth(0.34, 0.5, self.n_hill.fbm(wx / 520.0 + 300.0, wz / 520.0 - 200.0, 3) + 0.15 * self.n_hill.n2(wx / 140.0, wz / 140.0)) * smooth(0.5, 0.9, o);
        floor = lerp(floor, SEA + 3.0 + 14.0 * smooth(0.0, 1.0, self.n_base.fbm(wx / 90.0 + 4.0, wz / 90.0 - 8.0, 2)), isle);
        let lift = m.shore; let dive = smooth(0.14, 0.62, o);
        let lo1 = lerp(low, low.max(SEA + 4.5), lift); let hs1 = lerp(hs, hs.max(SEA + 4.0), lift);
        let low2 = lerp(lo1, floor, dive); let hs2 = lerp(hs1, floor + (hs - low) * 0.35 * (1.0 - m.deep), dive);
        Raw { wx, wz, low: low2, hs: hs2, massif: massif.max(smooth(0.02, 0.14, o) * (1.0 - isle)) }
    }
    fn raw_land(&self, x: f64, z: f64, m: &crate::biome::Mix) -> Raw {
        let wx = x + 34.0 * self.n_warp.n2(x / 170.0, z / 170.0); let wz = z + 34.0 * self.n_warp.n2(x / 170.0 + 40.0, z / 170.0 + 40.0);
        // Grand relief : des massifs rares et lointains, posés sur les collines, jamais au-dessus du plafond du monde.
        let massif = smooth(0.14, 0.5, self.n_base.fbm(wx / 1500.0 + 210.0, wz / 1500.0 - 130.0, 3));
        let ridge = 1.0 - self.n_hill.fbm(wx / 330.0 + 80.0, wz / 330.0 + 25.0, 3).abs() * 1.6;
        let mut low = 52.0 + 15.0 * self.n_base.fbm(wx / 340.0, wz / 340.0, 3) + massif * (14.0 + 34.0 * ridge.max(0.0) * ridge.max(0.0));
        let mut hs = low + 5.5 * self.n_hill.fbm(wx / 96.0, wz / 96.0, 3);
        // Le relief propre aux biomes entre ici, avant les rivières et les lacs : leur eau suit le désert plat comme le plateau des hautes terres.
        let (de, hl) = (m.strong(Biome::Desert), m.strong(Biome::Highlands));
        if de > 0.01 { let plain = 54.0 + 4.0 * self.n_base.fbm(wx / 600.0, wz / 600.0, 2); low = lerp(low, plain, de); hs = lerp(hs, low, de); }
        if hl > 0.01 { let crest = 1.0 - self.n_hill.fbm(x / 120.0 + 40.0, z / 120.0 - 11.0, 3).abs() * 1.8; let lift = hl * (1.0 - massif) * (13.0 + 11.0 * crest.max(0.0)); low += lift; hs = low + (hs - (low - lift)) * 0.8; }
        // Hautes montagnes : des chaînes de crêtes aiguës, des pics jusque sous le plafond du monde, des vallons glaciaires entre elles.
        let mt = smooth(0.18, 0.6, m.of(Biome::Mountains)); // rampe plus large que le biome lui-même : les contreforts montent avant les pics
        if mt > 0.01 {
            let (ax, az) = (wx + 60.0 * self.n_warp.n2(wx / 240.0 - 17.0, wz / 240.0 + 5.0), wz + 60.0 * self.n_warp.n2(wx / 240.0 + 33.0, wz / 240.0 - 21.0));
            let r1 = (1.0 - self.n_cliff.fbm(ax / 300.0 + 130.0, az / 300.0 - 60.0, 3).abs() * 1.55).max(0.0); // grandes chaînes
            let r2 = (1.0 - self.n_cliff.fbm(ax / 95.0 - 20.0, az / 95.0 + 44.0, 2).abs() * 1.7).max(0.0); // arêtes secondaires
            let peak = r1 * r1 * r1 * (0.55 + 0.45 * r2) + 0.16 * r2 * r2 * r1;
            let base = low; let lift = mt * (5.0 + 64.0 * peak * mt);
            low = base + lift; hs = low + (hs - base) * (1.0 + 0.6 * mt);
            // Les sommets s'adoucissent en approchant du plafond : jamais de plateau tranché net à la hauteur maximale.
            let cap = |h: f64| if h > 98.0 { 116.0 - 18.0 * (-(h - 98.0) / 18.0).exp() } else { h };
            low = lerp(low, cap(low), mt); hs = lerp(hs, cap(hs), mt);
            return Raw { wx, wz, low, hs, massif: massif.max(mt) };
        }
        Raw { wx, wz, low, hs, massif }
    }
    fn pond_at(&self, gx: i32, gz: i32) -> Option<Pond> {
        if let Some(p) = self.ponds.borrow().get(&(gx, gz)) { return *p; }
        let s = self.seed;
        let p = if hash_float(gx, gz, s, 71) > 0.62 { None } else {
            let x = (gx as f64 + 0.2 + 0.6 * hash_float(gx, gz, s, 72)) * POND_CELL as f64; let z = (gz as f64 + 0.2 + 0.6 * hash_float(gx, gz, s, 73)) * POND_CELL as f64;
            // Un lac se pose à plat, au niveau du point bas de sa rive ; sur une pente, il n'y a pas de lac.
            let r = 7.0 + 8.0 * hash_float(gx, gz, s, 74); let mid = self.raw_height(x, z); let (mut lo, mut hi) = (mid.hs, mid.hs);
            for k in 0..8 { let a = k as f64 * 0.7854; let q = self.raw_height(x + cos(a) * r * 1.2, z + sin(a) * r * 1.2).hs; lo = lo.min(q); hi = hi.max(q); }
            // En montagne, les lacs d'altitude se nichent dans les cirques : ils acceptent une cuvette plus creusée, la berge fait barrage.
            let alp = self.climate.at(x, z).strong(Biome::Mountains) > 0.6; let first = hash_float(gx, gz, s, 71) <= 0.42;
            if alp { if hi - lo > 9.0 || lo > 100.0 { None } else { Some(Pond { x, z, r: r * 0.85, level: lo.floor() - 1.0 }) } }
            else if !first || hi - lo > 5.0 || mid.massif > 0.02 { None } else { Some(Pond { x, z, r, level: lo.floor() - 1.0 }) }
        };
        self.ponds.borrow_mut().insert((gx, gz), p);
        p
    }
    /// Altitude, eau, chemin et densité forestière d'une colonne.
    /// Lit de rivière en ce point. Un massif tarit la rivière : elle y prend sa source au lieu de gravir la pente.
    fn bed(&self, x: f64, z: f64, wx: f64, wz: f64, rs: f64, low: f64, massif: f64) -> Bed {
        let (gx0, gz0) = (self.n_river.fbm2((wx + 1.0) / 400.0, wz / 400.0, 2, 2.1, 0.32) - rs, self.n_river.fbm2(wx / 400.0, (wz + 1.0) / 400.0, 2, 2.1, 0.32) - rs); let grad = hypot2(gx0, gz0).max(1e-5);
        let dry = 1.0 - smooth(0.04, 0.26, massif); let w0 = (1.7 + 1.2 * (0.5 + 0.5 * self.n_river.n2(x / 60.0, z / 60.0))) * dry;
        Bed { d_r: rs.abs() / grad, wid: if w0 < 0.8 { 0.0 } else { w0 }, l: ((low - 4.0) / 4.0).floor() * 4.0 + 1.0, grad }
    }
    /// Niveau de la rivière ici, s'il y en a une, et la position dans le lit (0 au milieu, 1 au bord).
    fn river_level(&self, x: f64, z: f64) -> Option<(f64, f64)> {
        let Raw { wx, wz, low, massif, .. } = self.raw_height(x, z); let b = self.bed(x, z, wx, wz, self.n_river.fbm2(wx / 400.0, wz / 400.0, 2, 2.1, 0.32), low, massif);
        (b.wid > 0.0 && b.d_r < b.wid).then_some((b.l, b.d_r / b.wid))
    }
    /// Sommet de la chute qui tombe dans cette colonne : le palier voisin plus haut, s'il s'y déverse.
    fn fall_top(&self, x: f64, z: f64, water: f64) -> f64 { let mut t = 0.0f64; for (a, b) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] { if let Some((l, k)) = self.river_level(x + a, z + b) { if l > water && k < LIP { t = t.max(l); } } } t }
    pub fn column(&self, x: f64, z: f64) -> Column {
        if crate::aetheria::dim_at(x, z).is_some() { return Column { mix: self.climate.at(x, z), wet: false, h: crate::aetheria::ground(x, z).unwrap_or(0.0), water: 0.0, still: false, forest: 0.0, path: 0.0, bank: 0.0, cliff: 0.0 }; } // une autre dimension
        if self.flat { return Column { mix: self.climate.at(x, z), wet: false, h: FLAT_Y as f64, water: 0.0, still: false, forest: 0.0, path: 0.0, bank: 0.0, cliff: 0.0 }; }
        let Raw { wx, wz, low, hs, massif } = self.raw_height(x, z); let mix = self.climate.at(x, z); let steppe = mix.strong(Biome::Steppe);
        let step_n = self.n_hill.n2(x / 52.0 + 11.0, z / 52.0 - 7.0); let s = 4.0;
        let q = hs / s; let fl = q.floor(); let fr = q - fl;
        let terr = (fl + smooth(0.32, 0.68, fr)) * s;
        let mut h = lerp(hs, terr, smooth(-0.35, 0.25, step_n) * (1.0 - massif) * (1.0 - steppe)); // la steppe ondule, sans gradins
        h = lerp(h, low + (h - low) * 0.6, steppe * (1.0 - massif)); // les terrasses sont pour les collines : une montagne en escalier ferait une pyramide
        h += (1.6 - 0.8 * steppe) * self.n_hill.n2(x / 19.0, z / 19.0) * (1.0 - mix.strong(Biome::Desert));
        // Désert : une étendue presque plate, sans montagne ni rocher, seulement des dunes douces en longues crêtes orientées par le vent.
        let desert = mix.strong(Biome::Desert);
        if desert > 0.01 {
            let a = 0.6 + 0.9 * self.n_warp.n2(x / 900.0, z / 900.0); let u = (x * cos(a) + z * sin(a)) / 34.0 + 1.6 * self.n_deco.n2(x / 90.0, z / 90.0);
            // (de grands ergs aux dunes hautes, des étendues plus calmes entre eux ; des rides fines sur les pentes)
            let erg = smooth(0.0, 0.55, self.n_warp.n2(x / 620.0 + 11.0, z / 620.0 - 5.0)); let ride = 0.35 * sin(u * 5.3 + 2.0 * self.n_deco.n2(x / 23.0, z / 23.0));
            let crest = sin(u) * 0.5 + 0.5; let dune = (5.0 + 9.0 * erg) * crest * crest * (0.45 + 0.55 * smooth(-0.4, 0.4, self.n_hill.n2(x / 180.0 + 7.0, z / 180.0 - 3.0))) + ride * crest;
            h = lerp(h, low + dune, desert); // le sol plat vient de raw_height ; les dunes s'y posent
            // de loin en loin, une mesa : un plateau de grès aux flancs abrupts, rayé de strates, posé sur le sable
            let m = self.mesa(x, z); if m > 0.0 { h = lerp(h, low + 13.0 + 1.5 * self.n_deco.n2(x / 40.0, z / 40.0), m); }
        }
        // Hautes terres : un plateau soulevé, des croupes arrondies et des crêtes, la roche qui perce partout.
        let high = mix.strong(Biome::Highlands);
        let _ = high; // le plateau est déjà soulevé dans raw_height
        // rivière : niveaux quantifiés = cascades
        let rs = self.n_river.fbm2(wx / 400.0, wz / 400.0, 2, 2.1, 0.32);
        let Bed { d_r, wid, l, grad } = self.bed(x, z, wx, wz, rs, low, massif);
        let (mut water, mut bank, mut still) = (0.0, 0.0, false); let mut wet = false;
        if wid > 0.0 && d_r < wid + 13.0 {
            wet = true; bank = 1.0 - smooth(wid, wid + 13.0, d_r);
            let target = l + 1.0 + 3.0 * smooth(wid, wid + 8.0, d_r);
            if h > target { h = lerp(h, target, smooth(0.0, 1.0, bank * 1.25)); }
            // Au bord d'un palier, seul le milieu du lit se déverse : les côtés forment une margelle de roche.
            let lip = d_r >= wid * LIP && d_r < wid && [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)].iter().any(|(a, b)| self.river_level(x + a, z + b).is_some_and(|n| n.0 < l));
            if d_r < wid && !lip { h = l - 2.0 - (1.0 - d_r / wid) * 1.6; water = l; }
            else {
                // La berge retient le niveau le plus haut qu'elle touche, sinon l'eau d'un palier fuirait sur le côté.
                let mut top = l; if d_r < wid + 5.0 { for a in -3..=3 { for b in -3..=3 { if let Some(n) = self.river_level(x + a as f64, z + b as f64) { top = top.max(n.0); } } } }
                if h < top + 1.0 { h = top + 1.0; }
            }
        }
        // étangs
        let (gx, gz) = ((x / POND_CELL as f64).floor() as i32, (z / POND_CELL as f64).floor() as i32);
        for i in -1..=1 { for j in -1..=1 {
            let Some(p) = self.pond_at(gx + i, gz + j) else { continue };
            let d = hypot2(x - p.x, z - p.z) + 3.0 * self.n_deco.n2(x / 9.0, z / 9.0);
            if d > p.r * 2.0 { continue; }
            wet = true;
            let bowl = lerp(p.level - 3.0, h, smooth(p.r * 0.7, p.r * 1.8, d));
            if bowl < h { h = bowl; }
            if d < p.r * 1.05 && h < p.level && p.level > water { water = p.level; still = true; }
            // La berge retient l'eau : le sol remonte jusqu'au-dessus du niveau du lac, puis rejoint le terrain en pente douce.
            if d >= p.r * 1.05 { let rim = p.level + 1.0 - (d - p.r * 1.05) * 0.8; if h < rim { h = rim; } }
        } }
        // chemins : réseau de traverse, et un sentier le long de chaque ruisseau
        let pn = self.n_path.n2(wx / 210.0 + 9.0, wz / 210.0 + 3.0).abs() * 165.0;
        let mut path = 0.0;
        let bank_d = (rs / grad - (wid + 6.0)).abs(); let wob = self.n_deco.n2(x / 5.0, z / 5.0) * 0.6;
        if water == 0.0 {
            let edge = 1.0 - smooth(0.9, 2.3, bank_d + wob);
            if bank < 0.45 {
                path = 1.0 - smooth(0.9, 2.3, pn + wob);
                let near = 1.0 - smooth(1.5, 8.0, pn);
                if near > 0.0 { h = lerp(h, hs, near * 0.82); }
            }
            if edge > path { path = edge; }
            let walk = 1.0 - smooth(1.5, 5.0, bank_d);
            if walk > 0.0 { h = lerp(h, low - 1.0, walk); }
        }
        // La mer : partout où le sol de la zone marine passe sous son niveau, l'eau calme le recouvre.
        if mix.sea > 0.0 && h < SEA + 0.5 && SEA > water { water = SEA; still = true; wet = true; h = h.min(SEA - 1.0); path = 0.0; }
        if mix.sea > 0.0 && h < SEA + 5.0 { wet = true; } // la grève : ni grotte ni surplomb qui ouvrirait un trou sous le niveau de la mer
        let f = self.n_forest.fbm(x / 170.0, z / 170.0, 3) * 1.5 + 0.78 + 0.12 * self.n_forest.n2(x / 31.0, z / 31.0);
        // La prairie éclaircit la forêt ; le relief et l'eau restent communs, pour que rien ne se voie à la frontière.
        let f = f - 1.1 * mix.strong(Biome::Meadow) + 0.7 * mix.strong(Biome::DeepForest) - 1.6 * steppe - 1.8 * desert - 1.5 * high - 0.7 * mix.strong(Biome::Mountains) - 1.5 * smooth(0.0, 0.12, mix.sea);
        Column { mix, wet, h: h.min(120.0), water, still, forest: clamp(f, 0.0, 1.0), path: path * (1.0 - mix.strong(Biome::Mountains)), /* pas de route tracée à flanc de montagne */ bank, cliff: smooth(0.1, 0.55, self.n_cliff.n2(x / 120.0, z / 120.0)) }
    }
    /// Le tirage qui décide, aux confins de deux biomes, lequel l'emporte sur une colonne : par plaques de quelques blocs (un
    /// bruit doux, un soupçon de hasard sur les bords), et non bloc par bloc, ce qui semait le sol de points blancs et gris.
    fn patch(&self, x: i32, z: i32, salt: i32) -> f64 { let (fx, fz, k) = (x as f64, z as f64, salt as f64 * 17.3); (0.5 + 0.62 * self.n_deco.n2(fx / 6.0 + k, fz / 6.0 - k) + 0.14 * (hash_float(x, z, self.seed, salt) - 0.5)).clamp(0.0, 0.999) } // jamais 1 : au cœur du biome, il gagne partout
    /// Une mesa du désert ici (0 à 1) : rare, au bord net.
    fn mesa(&self, x: f64, z: f64) -> f64 { let d = self.climate.at(x, z).strong(Biome::Desert); if d < 0.6 { return 0.0; } smooth(0.5, 0.55, self.n_hill.n2(x / 240.0 + 31.0, z / 240.0 - 17.0)) * smooth(0.6, 0.85, d) }
    fn stone_at(&self, x: f64, y: f64, z: f64) -> Id {
        // Surtout de la pierre ordinaire ; le granit et le calcaire ne forment que de rares poches.
        let n = self.n_cliff.n3(x / 38.0, y / 14.0, z / 38.0);
        if n > 0.58 { B::GRANITE } else if n < -0.62 { B::LIMESTONE } else { B::STONE }
    }
    /// Pour le relief lointain : le bloc du dessus d'une colonne (herbe, sable, roche, neige…) et celui juste dessous, d'après
    /// les mêmes règles que `gen_world`, sans grottes, arbres ni rochers. Le lointain prend ainsi les couleurs du terrain qui
    /// le remplacera.
    pub fn far_surface(&self, c: &Column, wx: f64, wz: f64) -> (Id, Id) {
        let (wxi, wzi) = (wx.floor() as i32, wz.floor() as i32); let s = self.seed; let (hf, water, fr, path, cliff) = (c.h, c.water, c.forest, c.path, c.cliff);
        let yf = hf.ceil() - 1.0;
        let deep = c.mix.strong(Biome::DeepForest); let cold = self.patch(wxi, wzi, 42) < smooth(0.3, 0.7, c.mix.strong(Biome::Taiga));
        let dry = self.patch(wxi, wzi, 44) < smooth(0.3, 0.7, c.mix.strong(Biome::Steppe)); let moor = self.patch(wxi, wzi, 49) < smooth(0.3, 0.7, c.mix.strong(Biome::Highlands));
        let coast = c.mix.sea > 0.005; let beach = coast && hf <= SEA + 3.0 + 1.5 * self.n_deco.n2(wx / 23.0 + 9.0, wz / 23.0 - 4.0) && cliff < 0.6;
        let sandy = self.patch(wxi, wzi, 48) < smooth(0.3, 0.7, c.mix.strong(Biome::Desert)) || beach;
        let mtn = c.mix.strong(Biome::Mountains); let alp = self.patch(wxi, wzi, 50) < smooth(0.3, 0.7, mtn); let snowl = 101.0 - 8.0 * mtn;
        let slope = if mtn > 0.05 { let (a, b, d) = (self.raw_height(wx, wz).hs, self.raw_height(wx + 1.0, wz).hs, self.raw_height(wx, wz + 1.0).hs); (b - a).abs().max((d - a).abs()) } else { 0.0 };
        let top = if path > 0.45 { B::PATH }
            else if beach || (water != 0.0 && yf < water + 1.0) { B::SAND }
            else if c.bank > 0.72 && yf <= water + 2.0 { B::GRAVEL }
            else if alp && yf > snowl + 7.0 && slope < 1.3 { B::SNOW }
            else if yf > snowl + 4.0 * self.n_deco.n2(wx / 13.0, wz / 13.0) { self.stone_at(wx, yf, wz) }
            else if alp { let n = self.n_deco.n2(wx / 8.0 + 17.0, wz / 8.0 - 29.0);
                if slope > 1.7 { if n > 0.45 { B::LICHEN_STONE } else { self.stone_at(wx, yf, wz) } } else if slope > 0.85 { if n > -0.15 { B::GRAVEL } else { self.stone_at(wx, yf, wz) } }
                else if yf > 85.0 + 4.0 * n { if n < -0.25 { B::MOOR_GRASS } else if n > 0.3 { B::LICHEN_STONE } else if n > 0.05 { B::GRAVEL } else { self.stone_at(wx, yf, wz) } }
                else if n < -0.5 { B::MOOR_GRASS } else { B::GRASS } }
            else if cold { if self.n_deco.n2(wx / 9.0, wz / 9.0) > 0.3 { B::DIRT } else { self.stone_at(wx, yf, wz) } }
            else if yf > 88.0 + 5.0 * self.n_deco.n2(wx / 17.0, wz / 17.0) { self.stone_at(wx, yf, wz) }
            else if sandy && c.bank < 0.75 { B::SAND }
            else if moor && c.bank < 0.6 { let n = self.n_deco.n2(wx / 10.0 + 3.0, wz / 10.0 - 8.0); if cliff > 0.3 && n > 0.15 { self.stone_at(wx, yf, wz) } else if n < -0.55 { B::GRAVEL } else { B::MOOR_GRASS } }
            else if dry && c.bank < 0.35 { let n = self.n_deco.n2(wx / 14.0 + 5.0, wz / 14.0 - 3.0); if n > 0.4 { B::DRY_EARTH } else if n < -0.62 { B::GRAVEL } else { B::STEPPE_GRASS } }
            else if fr > 0.72 && self.n_deco.n2(wx / 13.0, wz / 13.0) > 0.25 - 0.9 * deep { B::FOREST_SOIL }
            else if cliff > 0.45 && !cold && !dry && self.n_deco.n2(wx / 11.0, wz / 11.0) > 0.35 { B::MOSSY_STONE }
            else if hash_float(wxi, wzi, s, 41) < deep { B::GRASS_DEEP } else { B::GRASS };
        let under = if sandy { B::SAND } else if cold || alp || [B::STONE, B::GRANITE, B::LIMESTONE, B::LICHEN_STONE, B::MOSSY_STONE, B::SNOW, B::GRAVEL].contains(&top) { self.stone_at(wx, yf - 2.0, wz) } else { B::DIRT };
        // La pellicule de neige des pays froids et des sommets.
        let peak = yf > snowl + 4.0 * self.n_deco.n2(wx / 13.0, wz / 13.0);
        if (cold || peak) && (water == 0.0 || yf >= water) && top != B::PATH { return (B::SNOW, top); }
        (top, under)
    }
    /// Les arbres d'une zone, résumés pour le lointain : quelques boîtes par arbre (le tronc, puis la couronne en trois
    /// étages, plus étroits vers le haut chez les sapins), chacune avec le bloc qui la remplit. Coins inclus et exclus, en blocs.
    pub fn far_trees(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<([i32; 6], Id)> {
        let mut out = Vec::new();
        for gz in fdiv(z0, TREE_CELL)..=fdiv(z1, TREE_CELL) { for gx in fdiv(x0, TREE_CELL)..=fdiv(x1, TREE_CELL) {
            // Chaque arbre une seule fois : dans la zone où pousse son pied (le même tirage que `tree_stamp`).
            let tc = TREE_CELL as f64; let bx = ((gx as f64 + 0.15 + 0.7 * hash_float(gx, gz, self.seed, 31)) * tc).floor() as i32; let bz = ((gz as f64 + 0.15 + 0.7 * hash_float(gx, gz, self.seed, 32)) * tc).floor() as i32;
            if bx < x0 || bz < z0 || bx >= x1 || bz >= z1 { continue; }
            let Some(st) = self.tree_stamp(gx, gz) else { continue };
            let (mut leaf, mut cols): (Vec<[i32; 4]>, HashMap<(i32, i32), (i32, i32, Id)>) = (Vec::new(), HashMap::new());
            for d in &st.data { if d[3] <= 0 { continue; } let b = d[3] as Id;
                if is_leaf(b) { leaf.push(*d); } else if is_opaque(b) { let e = cols.entry((d[0], d[2])).or_insert((d[1], d[1], b)); e.0 = e.0.min(d[1]); e.1 = e.1.max(d[1]); } }
            // Le tronc : les colonnes de bois les plus hautes (un pied droit, deux pour les gros, le stipe penché des palmiers).
            let mut cv: Vec<_> = cols.into_iter().filter(|(_, v)| v.1 > v.0).collect(); cv.sort_by_key(|(k, v)| (-(v.1 - v.0), k.0, k.1)); cv.truncate(6);
            for ((x, z), (y0, y1, b)) in cv { out.push(([x, y0, z, x + 1, y1 + 1, z + 1], b)); }
            if leaf.is_empty() { continue; }
            let (ly0, ly1) = leaf.iter().fold((i32::MAX, i32::MIN), |a, d| (a.0.min(d[1]), a.1.max(d[1]))); let bands = if ly1 - ly0 >= 4 { 3 } else { 1 };
            for k in 0..bands { let (a, b) = (ly0 + (ly1 - ly0 + 1) * k / bands, ly0 + (ly1 - ly0 + 1) * (k + 1) / bands);
                let mut bb = [i32::MAX, a, i32::MAX, i32::MIN, b, i32::MIN]; let mut count: HashMap<Id, usize> = HashMap::new();
                for d in leaf.iter().filter(|d| d[1] >= a && d[1] < b) { bb[0] = bb[0].min(d[0]); bb[2] = bb[2].min(d[2]); bb[3] = bb[3].max(d[0] + 1); bb[5] = bb[5].max(d[2] + 1); *count.entry(d[3] as Id).or_default() += 1; }
                if bb[0] == i32::MAX { continue; }
                let id = count.into_iter().max_by_key(|(id, n)| (*n, *id)).map_or(B::OAK_LEAVES, |v| v.0); out.push((bb, id));
            }
        } }
        out
    }
    /// Grès du désert : des lits horizontaux beige et rouge, de quelques blocs d'épaisseur, légèrement ondulés.
    fn sandstone_at(&self, x: f64, y: f64, z: f64) -> Id { let b = ((y + 2.0 * self.n_cliff.n2(x / 50.0, z / 50.0)) / 3.0).floor() as i64; if b.rem_euclid(4) == 1 { B::RED_SANDSTONE } else { B::SANDSTONE } }
    fn is_cave(&self, x: f64, y: f64, z: f64) -> bool {
        let a = self.n_cave.n3(x / 30.0, y / 18.0, z / 30.0); let b = self.n_cave.n3(x / 30.0 + 50.0, y / 18.0 - 20.0, z / 30.0 + 90.0);
        a * a + b * b < 0.0065
    }
    /// Terrain, décor et empreintes, sans aucune dépendance à l'ordre de chargement.
    pub fn gen_chunk(&self, cx: i32, cz: i32) -> Vec<Id> {
        if self.flat { let mut v: Vec<Id> = vec![0; CA]; let t = FLAT_Y as usize; for z in 0..CX { for x in 0..CX { for y in 0..=t { v[idx(x, y, z)] = if y == t { B::GRASS } else if y + 3 >= t { B::DIRT } else { B::STONE }; } } }
            let (ox, oz) = (cx * CX as i32, cz * CX as i32);
            for &(x, y, z, b) in self.gallery() { let (lx, lz) = (x - ox, z - oz); if lx >= 0 && lz >= 0 && lx < CX as i32 && lz < CX as i32 && y >= 0 && (y as usize) < CH { v[idx(lx as usize, y as usize, lz as usize)] = b; } }
            return v; }
        let mut v: Vec<Id> = vec![0; CA]; let (ox, oz) = (cx * CX as i32, cz * CX as i32);
        let mut heights = vec![0i32; CX * CX]; let mut waters = vec![0i32; CX * CX]; let mut info = vec![(0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64); CX * CX];
        for z in 0..CX { for x in 0..CX {
            let (wxi, wzi) = (ox + x as i32, oz + z as i32); let (wx, wz) = (wxi as f64, wzi as f64);
            let c = self.column(wx, wz); let (hf, cliff, fr, path, water) = (c.h, c.cliff, c.forest, c.path, c.water);
            let mut top: i32 = 0; let deep = c.mix.strong(Biome::DeepForest); let taiga = c.mix.strong(Biome::Taiga); let cold = self.patch(wxi, wzi, 42) < smooth(0.3, 0.7, taiga); let steppe = c.mix.strong(Biome::Steppe); let dry = self.patch(wxi, wzi, 44) < smooth(0.3, 0.7, steppe); let sandy = self.patch(wxi, wzi, 48) < smooth(0.3, 0.7, c.mix.strong(Biome::Desert)); let moor = self.patch(wxi, wzi, 49) < smooth(0.3, 0.7, c.mix.strong(Biome::Highlands));
            // Bord de mer : plages de sable sous la ligne des vagues et un peu au-dessus, dunes basses derrière ; fonds de sable, de gravier et de vase au large.
            let coast = c.mix.sea > 0.005; let beach = coast && hf <= SEA + 3.0 + 1.5 * self.n_deco.n2(wx / 23.0 + 9.0, wz / 23.0 - 4.0) && cliff < 0.6;
            let sandy = sandy || beach;
            let mtn = c.mix.strong(Biome::Mountains); let alp = self.patch(wxi, wzi, 50) < smooth(0.3, 0.7, mtn); let snowl = 101.0 - 8.0 * mtn;
            // Pente de la montagne, lue sur le relief brut : falaises et éboulis là où le sol plonge.
            let slope = if mtn > 0.05 { let (a, b, d) = (self.raw_height(wx, wz).hs, self.raw_height(wx + 1.0, wz).hs, self.raw_height(wx, wz + 1.0).hs); (b - a).abs().max((d - a).abs()) } else { 0.0 };
            // Par endroits, le toit des galeries s'efface : la grotte s'ouvre en surface, jamais sous l'eau ni sous un chemin.
            let entry = if water == 0.0 && path < 0.1 { smooth(0.3, 0.5, self.n_cave.n2(wx / 70.0, wz / 70.0)) } else { 0.0 };
            let ymax = (CH as f64 - 2.0).min((hf + 7.0).ceil()) as i32;
            for y in 0..=ymax {
                let yf = y as f64; let mut d = hf - yf;
                if (cliff > 0.01 || mtn > 0.05) && !c.wet && yf > hf - 12.0 && c.mix.strong(Biome::Desert) < 0.5 { d += (cliff * 6.0 + 7.0 * mtn * smooth(0.6, 1.6, slope)) * (1.0 - clamp((yf - hf) / 8.0, 0.0, 1.0)) * self.n_cave.n3(wx / 25.0, yf / 15.0, wz / 25.0); }
                if d > 0.0 {
                    if y > 2 && !c.wet && yf < hf - 3.0 + entry * 5.0 && self.is_cave(wx, yf, wz) { continue; } // jamais de vide à côté de l'eau
                    v[idx(x, y as usize, z)] = B::STONE; top = y;
                }
            }
            // habillage : strates, sous-couche, surface
            let mut depth = 0;
            for y in (0..=top).rev() {
                let i = idx(x, y as usize, z);
                if v[i] == 0 { depth = 0; continue; }
                let steep = depth > if path > 0.3 { 4 } else { 2 + ((wxi ^ wzi) & 1) };
                if depth == 0 {
                    let yf = y as f64;
                    v[i] = if path > 0.45 { B::PATH }
                    else if coast && water == SEA && yf < water + 1.0 { let n = self.n_deco.n2(wx / 11.0 - 3.0, wz / 11.0 + 7.0); let fond = SEA - yf;
                        if fond > 14.0 { if n > 0.35 { B::CLAY } else if n < -0.35 { self.stone_at(wx, yf, wz) } else { B::GRAVEL } } // grand large : vase, gravier, roche nue
                        else if n > 0.45 { B::GRAVEL } else { B::SAND } } // petits fonds : sable clair, quelques bancs de gravier
                    else if beach { B::SAND }
                    else if water != 0.0 && yf < water + 1.0 { if self.n_deco.n2(wx / 7.0, wz / 7.0) > 0.0 { B::GRAVEL } else { B::SAND } }
                    else if c.bank > 0.72 && yf <= water + 2.0 { if self.n_deco.n2(wx / 9.0 + 40.0, wz / 9.0) > 0.3 { B::CLAY } else { B::GRAVEL } } // berges : gravier, et des bancs d'argile
                    else if alp && yf > snowl + 3.0 && slope < 0.9 && self.n_deco.n2(wx / 21.0 - 7.0, wz / 21.0 + 13.0) > 0.42 { B::ICE } // glacier : des langues de glace bleue dans les combes des sommets
                    else if alp && yf > snowl + 7.0 && slope < 1.3 { B::SNOW } // névés : la neige tassée en bloc plein au-dessus des glaciers
                    else if yf > snowl + 4.0 * self.n_deco.n2(wx / 13.0, wz / 13.0) { self.stone_at(wx, yf, wz) } // sommets : roche, couverte de neige plus loin
                    else if alp { let n = self.n_deco.n2(wx / 8.0 + 17.0, wz / 8.0 - 29.0);
                        if slope > 1.7 { if n > 0.45 { B::LICHEN_STONE } else { self.stone_at(wx, yf, wz) } } // parois
                        else if slope > 0.85 { if n > -0.15 { B::GRAVEL } else { self.stone_at(wx, yf, wz) } } // éboulis au pied des parois
                        else if yf > 85.0 + 4.0 * n { if n < -0.25 { B::MOOR_GRASS } else if n > 0.3 { B::LICHEN_STONE } else if n > 0.05 { B::GRAVEL } else { self.stone_at(wx, yf, wz) } } // étage alpin : roche, lichens, gazon ras
                        else if n < -0.5 { B::MOOR_GRASS } else { B::GRASS } } // alpage : herbe grasse, quelques plaques de gazon ras
                    else if cold { if self.n_deco.n2(wx / 9.0, wz / 9.0) > 0.3 { B::DIRT } else if hash_float(wxi, wzi, self.seed, 46) < 0.3 { B::LICHEN_STONE } else { self.stone_at(wx, yf, wz) } } // taïga : surtout de la roche sous la neige
                    else if yf > 88.0 + 5.0 * self.n_deco.n2(wx / 17.0, wz / 17.0) { self.stone_at(wx, yf, wz) } // haute montagne : la roche à nu
                    else if sandy && c.bank < 0.75 { B::SAND } // désert : du sable en surface, sur les dunes comme au sommet des mesas ; l'eau garde ses rives
                    else if moor && c.bank < 0.6 { let n = self.n_deco.n2(wx / 10.0 + 3.0, wz / 10.0 - 8.0); if cliff > 0.3 && n > 0.15 { self.stone_at(wx, yf, wz) } else if n < -0.55 { B::GRAVEL } else if c.wet && n > 0.35 { B::FOREST_SOIL } else { B::MOOR_GRASS } } // lande : herbe rase, roche nue, éboulis, tourbe près de l'eau
                    else if dry && c.bank < 0.35 { let n = self.n_deco.n2(wx / 14.0 + 5.0, wz / 14.0 - 3.0) + 0.25 * self.n_deco.n2(wx / 3.0, wz / 3.0); if n > 0.4 { B::DRY_EARTH } else if n < -0.62 { B::GRAVEL } else { B::STEPPE_GRASS } } // steppe : paille, plaques de terre craquelée, cailloux ; l'herbe reste verte au bord de l'eau
                    else if fr > 0.72 && self.n_deco.n2(wx / 13.0, wz / 13.0) > 0.25 - 0.9 * deep { B::FOREST_SOIL }
                    else if cliff > 0.45 && !cold && !dry && self.n_deco.n2(wx / 11.0, wz / 11.0) > 0.35 { B::MOSSY_STONE }
                    else if hash_float(wxi, wzi, self.seed, 41) < deep { B::GRASS_DEEP } else { B::GRASS };
                } else if sandy { v[i] = if depth < if self.mesa(wx, wz) > 0.3 { 1 } else { 3 } && !(depth > 0 && v[idx(x, (y + 1) as usize, z)] != B::SAND) { B::SAND } else { self.sandstone_at(wx, y as f64, wz) }; } // sous le sable, des lits de grès beige et rouge
                else if steep { v[i] = self.stone_at(wx, y as f64, wz); }
                else if cold || (alp && (depth > 1 || slope > 0.85 || y as f64 > 84.0)) { v[i] = self.stone_at(wx, y as f64, wz); } else if water != 0.0 && depth <= 2 && self.n_deco.n2(wx / 9.0 + 40.0, wz / 9.0) > 0.05 { v[i] = B::CLAY; } else { v[i] = B::DIRT; } // sous le lit des rivières, de l'argile
                depth += 1;
            }
            // Filons : des amas de quelques blocs, plus riches en profondeur ; charbon partout, cuivre et étain plus bas, fer tout au fond.
            for y in 2..(top - 3).max(2) { let i = idx(x, y as usize, z); if v[i] != B::STONE && v[i] != B::GRANITE && v[i] != B::LIMESTONE { continue; }
                let (cx3, cy3, cz3) = (wxi >> 2, y >> 2, wzi >> 2); let pick = hash_float(cx3 * 3 + cy3 * 101, cz3, self.seed, 71); let yf = y as f64;
                let ore = if yf < 58.0 && pick < 0.016 { B::IRON_ORE } else if yf < 70.0 && pick < 0.028 { B::TIN_ORE } else if yf < 82.0 && pick < 0.048 { B::COPPER_ORE } else if yf < 96.0 && pick < 0.08 { B::COAL_ORE } else { 0 };
                if ore != 0 && hash_float(wxi * 7 + y, wzi * 13 - y, self.seed, 72) < 0.38 { v[i] = ore; } }
            let wi = water as i32;
            if wi != 0 {
                for y in (top + 1)..=wi { v[idx(x, y as usize, z)] = B::WATER; }
                if ((cold && !coast) || (alp && wi as f64 > snowl - 4.0) || (coast && c.mix.temp < -0.7 && self.n_deco.n2(wx / 13.0 + 31.0, wz / 13.0 - 17.0) > 0.62 - 0.5 * smooth(-0.7, -1.0, c.mix.temp))) && wi > top { v[idx(x, wi as usize, z)] = B::ICE; } // lac et rivière gelés ; banquise en plaques sur les mers froides // lac et rivière gelés en surface
                // La chute rejoint le bassin : une colonne d'eau pleine, plaquée contre le palier du dessus.
                if !c.still { let t = self.fall_top(wx, wz, water) as i32; for y in (wi + 1)..=t.min(CH as i32 - 2) { if v[idx(x, y as usize, z)] == 0 { v[idx(x, y as usize, z)] = if cold { B::ICE } else { B::WATER }; } } } // chute gelée
                // rochers qui affleurent dans le lit
                if !cold && !coast && self.n_deco.n2(wx / 4.3 + 31.0, wz / 4.3 - 12.0) > 0.56 { // (pas en mer)
                    let crown = wi + if hash_float(wxi, wzi, self.seed, 9) > 0.55 { 1 } else { 0 };
                    let mut y = top + 1;
                    while y <= crown && y < CH as i32 - 1 { v[idx(x, y as usize, z)] = if y == crown && !cold { B::MOSSY_STONE } else { B::STONE }; y += 1; }
                    top = crown;
                }
            }
            heights[x + z * CX] = top; waters[x + z * CX] = wi; info[x + z * CX] = (fr, path, c.mix.strong(Biome::Meadow), deep, steppe);
        } }
        self.stamp_all(&mut v, cx, cz, &mut heights);
        self.scatter_deco(&mut v, ox, oz, &heights, &waters, &info);
        self.hang_vines(&mut v, ox, oz); self.snow_cover(&mut v, ox, oz);
        self.karst(&mut v, ox, oz, &heights);
        // les lieux souterrains (sanctuaire, ruines, grotte) reprennent le dessus sur une salle karstique qui les croiserait
        self.restamp_underground(&mut v, cx, cz, &heights);
        v
    }
    fn scatter_deco(&self, v: &mut [Id], ox: i32, oz: i32, heights: &[i32], waters: &[i32], info: &[(f64, f64, f64, f64, f64)]) {
        let s = self.seed; let nd = &self.n_deco;
        for z in 0..CX { for x in 0..CX {
            let y = (heights[x + z * CX] + 1) as usize;
            if y >= CH - 1 { continue; }
            let (wxi, wzi) = (ox + x as i32, oz + z as i32); let (wx, wz) = (wxi as f64, wzi as f64);
            let ground = v[idx(x, y - 1, z)]; let here = v[idx(x, y, z)];
            let wy = waters[x + z * CX];
            if wy == SEA as i32 && here == B::WATER {
                // Fonds marins : prairies de zostère près des côtes, forêts de varech dans les eaux fraîches, récifs de corail dans les mers chaudes.
                let cm = self.climate.at(wx, wz);
                if cm.sea > 0.005 {
                    let depth = wy - y as i32 + 1; let patch = nd.n2(wx / 19.0 + 77.0, wz / 19.0 - 5.0); let patch2 = nd.n2(wx / 9.0 - 13.0, wz / 9.0 + 51.0); let r = hash_float(wxi, wzi, s, 81);
                    let warm = cm.temp > 0.3; let ground_ok = ground == B::SAND || ground == B::GRAVEL || ground == B::CLAY || (B::CORAL_BLOCK_RED..=B::CORAL_BLOCK_BLUE).contains(&ground); // les grands coraux se couvrent eux aussi de petits
                    if !ground_ok && r > 0.02 { continue; }
                    if warm && depth >= 2 && depth <= 10 && patch > -0.05 {
                        if r < 0.34 + 0.3 * smooth(0.1, 0.6, patch) { v[idx(x, y, z)] = if r < 0.1 { B::CORAL_FAN } else { B::CORAL }; } // récif
                        else if r < 0.5 { v[idx(x, y, z)] = B::SEAGRASS; }
                    } else if !warm && depth >= 5 && depth <= 14 && patch > 0.22 && r < 0.3 { // forêts de varech sur les plateaux, le grand large reste dégagé
                        // Varech : une colonne qui monte jusqu'à un ou deux blocs de la surface.
                        let top = (wy - 1 - (hash_float(wxi, wzi, s, 82) * 3.0) as i32).max(y as i32); for yy in y as i32..top { v[idx(x, yy as usize, z)] = B::KELP; } v[idx(x, top as usize, z)] = B::KELP_TOP;
                    } else if depth <= 8 && patch2 > -0.1 && r < 0.45 { v[idx(x, y, z)] = B::SEAGRASS; }
                    else if depth > 8 && r < 0.03 { v[idx(x, y, z)] = B::SEAGRASS; }
                    continue;
                }
            }
            if wy != 0 {
                if here == B::WATER && nd.n2(wx / 8.0, wz / 8.0) > 0.42 && hash_float(wxi, wzi, s, 5) < 0.45 && self.climate.at(wx, wz).strong(Biome::Mountains) < 0.5 /* pas de nénuphars dans l'eau froide des lacs d'altitude */ && v[idx(x, wy as usize, z)] == B::WATER && v[idx(x, wy as usize + 1, z)] == 0 { v[idx(x, wy as usize + 1, z)] = B::LILY_PAD; }
                continue;
            }
            if here != 0 { continue; }
            let r = hash_float(wxi, wzi, s, 3);
            // Plage et dunes : coquillages et bois flotté sur le sable mouillé, touffes d'oyat sur les dunes.
            if ground == B::SAND && (y as f64) <= SEA + 6.0 { let cm = self.climate.at(wx, wz); if cm.sea > 0.005 {
                let k = hash_float(wxi, wzi, s, 83); let dune = y as f64 > SEA + 2.5;
                v[idx(x, y, z)] = if !dune && k < 0.025 { B::SHELL } else if !dune && k < 0.035 { B::TWIGS } else if dune && r < 0.22 * (0.5 + 0.5 * smooth(-0.3, 0.3, nd.n2(wx / 7.0, wz / 7.0))) { B::MARRAM } else if k < 0.04 { B::SHELL } else { 0 };
                continue;
            } }
            // Ce qui traîne au sol et se ramasse : branches tombées (plus sous les arbres), cailloux.
            let k = hash_float(wxi, wzi, s, 61); let litter = |tw: f64, pb: f64| if k < tw { B::TWIGS } else if k < tw + pb { B::PEBBLES } else { 0 };
            // Au froid, sous la future pellicule de neige : quelques herbes givrées et des pommes de pin, rien d'autre.
            if self.patch(wxi, wzi, 42) < smooth(0.3, 0.7, self.climate.at(wx, wz).strong(Biome::Taiga)) { if is_opaque(ground) && ground != B::ICE {
                // Sous-bois : myrtilliers en tapis, fougères rousses, quelques sorbiers à baies rouges, herbes givrées et pommes de pin.
                let patch = smooth(-0.1, 0.5, nd.n2(wx / 12.0 - 31.0, wz / 12.0 + 17.0)); let t = hash_float(wxi, wzi, s, 47);
                v[idx(x, y, z)] = if r < 0.05 { B::FROST_GRASS } else if r < 0.062 { B::PINECONE } else if r < 0.062 + 0.22 * patch { if t < 0.75 { B::BLUEBERRY } else { B::FERN_DRY } } else if r < 0.075 + 0.22 * patch { B::FERN_DRY } else if r < 0.081 + 0.22 * patch { B::ROWAN } else { litter(0.012, 0.005) };
            } continue; } let (fr, path, meadow, deep, _) = info[x + z * CX];
            if ground == B::PATH { if r < 0.055 { v[idx(x, y, z)] = B::FLAGSTONE; } continue; }
            // Hautes montagnes : alpages fleuris (gentianes, lupins), edelweiss dans les rocailles de l'étage alpin, cailloux sur les éboulis.
            if (ground == B::GRASS || ground == B::MOOR_GRASS || ground == B::GRAVEL || ground == B::LICHEN_STONE) && self.climate.at(wx, wz).strong(Biome::Mountains) > 0.5 {
                let patch = smooth(-0.15, 0.5, nd.n2(wx / 11.0 + 41.0, wz / 11.0 - 23.0)); let t = hash_float(wxi, wzi, s, 46);
                v[idx(x, y, z)] = if ground == B::GRAVEL { litter(0.0, 0.03) }
                    else if ground == B::GRASS { if r < 0.16 { B::TALL_GRASS } else if r < 0.16 + 0.16 * patch { if t < 0.45 { B::GENTIAN } else if t < 0.65 { B::LUPINE } else if t < 0.85 { B::YELLOW_FLOWER } else { B::PINK_FLOWER } } else if r < 0.165 + 0.16 * patch { B::EDELWEISS } else { litter(0.0, 0.006) } }
                    else if r < 0.03 + 0.08 * patch { B::EDELWEISS } else if r < 0.05 + 0.1 * patch { B::GENTIAN } else if ground == B::MOOR_GRASS && r < 0.2 { B::FROST_GRASS } else { litter(0.0, 0.025) };
                continue;
            }
            // Hautes terres : bruyère en nappes, linaigrettes près de l'eau, herbe rase et quelques fleurs.
            if ground == B::MOOR_GRASS || (ground == B::FOREST_SOIL && info[x + z * CX].4 < 0.5 && self.climate.at(wx, wz).strong(Biome::Highlands) > 0.5) {
                let patch = smooth(-0.2, 0.45, nd.n2(wx / 13.0 + 21.0, wz / 13.0 - 9.0)); let wet = ground == B::FOREST_SOIL;
                v[idx(x, y, z)] = if wet { if r < 0.35 { B::COTTON_GRASS } else if r < 0.5 { B::TALL_GRASS } else { 0 } } else if r < 0.08 + 0.55 * patch { B::HEATHER } else if r < 0.2 + 0.55 * patch { B::TALL_GRASS } else if r < 0.21 + 0.55 * patch { B::YELLOW_FLOWER } else { litter(0.002, 0.02) };
                continue;
            }
            // Désert : presque nu ; quelques touffes d'herbe dure sur les dunes et des buissons morts.
            if ground == B::SAND { v[idx(x, y, z)] = if r < 0.0015 { B::BONE_PILE } else if r < 0.012 { B::DEAD_BUSH } else if r < 0.028 { B::FEATHER_GRASS } else { litter(0.002, 0.006) }; continue; }
            // Steppe : touffes de stipe en vagues, armoises éparses, quelques buissons morts et de rares fleurs.
            if ground == B::STEPPE_GRASS || ground == B::DRY_EARTH {
                let clump = smooth(-0.35, 0.55, nd.n2(wx / 9.0 + 13.0, wz / 9.0 - 21.0)); let t = hash_float(wxi, wzi, s, 45);
                v[idx(x, y, z)] = if ground == B::DRY_EARTH { if r < 0.04 { B::FEATHER_GRASS } else if r < 0.065 { B::DEAD_BUSH } else { litter(0.002, 0.012) } }
                    else if r < 0.08 + 0.42 * clump { B::FEATHER_GRASS } else if r < 0.12 + 0.42 * clump + 0.05 * (1.0 - clump) { B::SAGEBRUSH }
                    else if r < 0.135 + 0.42 * clump + 0.05 * (1.0 - clump) { B::DEAD_BUSH } else if r < 0.155 + 0.42 * clump + 0.05 * (1.0 - clump) { if t < 0.6 { B::YELLOW_FLOWER } else { B::LUPINE } } else { litter(0.003, 0.008) };
                continue;
            }
            if !is_grass(ground) && ground != B::FOREST_SOIL && ground != B::MOSSY_STONE { continue; }
            // Biome rare : une nappe de pétales roses sous les cerisiers, une litière de feuilles mortes sous les érables.
            if let Some((rare, k)) = self.rare_at(wx, wz) { if k > 0.25 && (is_grass(ground) || ground == B::FOREST_SOIL) && r < 0.85 * k {
                v[idx(x, y, z)] = match rare { Rare::Cerisiers => if r < 0.05 * k { B::PINK_FLOWER } else if r < 0.12 * k { B::TALL_GRASS } else { B::PETALS }, Rare::Automne => if r < 0.08 * k { B::TALL_GRASS } else { B::FALLEN_LEAVES } }; continue; } }
            if path > 0.02 && path < 0.4 && nd.n2(wx / 40.0 - 9.0, wz / 40.0 + 5.0) > 0.2 {
                v[idx(x, y, z)] = B::FENCE;
                if hash_float(wxi, wzi, s, 8) < 0.07 { v[idx(x, y + 1, z)] = B::FENCE; v[idx(x, y + 2, z)] = B::FENCE; v[idx(x, y + 3, z)] = B::LANTERN; }
                continue;
            }
            let patch = nd.n2(wx / 23.0, wz / 23.0); let patch2 = nd.n2(wx / 17.0 + 60.0, wz / 17.0 - 30.0);
            let open = 1.0 - fr; let mut id: Id = 0;
            let flower_p = 0.14 + 0.62 * smooth(0.05 - 0.5 * meadow, 0.6, patch) * (0.65 + open * 0.5) * (1.0 - 0.85 * deep) + 0.1 * meadow; // la prairie fleurit partout, pas seulement en taches
            if r < flower_p {
                let t = hash_float(wxi, wzi, s, 4);
                id = if patch2 > 0.3 { if t < 0.55 { B::LUPINE } else { B::PINK_FLOWER } }
                    else if patch2 > -0.15 { if t < 0.75 { B::DAISY } else { B::YELLOW_FLOWER } }
                    else if t < 0.5 { B::YELLOW_FLOWER } else { B::DAISY };
                if hash_float(wxi, wzi, s, 6) > 0.55 { id = B::TALL_GRASS; }
            } else if r < flower_p + 0.1 + 0.24 * fr * smooth(-0.2, 0.3, patch2) + 0.4 * deep { id = B::FERN; }
            else if r < 0.985 { id = B::TALL_GRASS; }
            if fr > 0.6 && hash_float(wxi, wzi, s, 7) < 0.012 + 0.02 * deep { id = B::MUSHROOM; }
            if deep > 0.3 && hash_float(wxi, wzi, s, 13) < (0.025 + 0.06 * smooth(0.2, 0.6, nd.n2(wx / 11.0 - 40.0, wz / 11.0 + 7.0))) * deep { id = glowcap_of((hash_int(wxi, y as i32, wzi, 93) % 5) as usize); } // en ronds de sorcière plus denses
            // Forêt tempérée : quelques myrtilliers aussi, pour avoir de quoi manger dès le départ.
            let l = litter(0.003 + 0.02 * fr, 0.014); if l != 0 { id = l; } else if fr > 0.4 && k < 0.017 + 0.034 * fr { id = B::BLUEBERRY; } else if fr < 0.35 && k > 0.9965 { id = B::CARROT_3; } else if fr < 0.35 && k > 0.993 { id = B::POTATO_3; } // racines sauvages des prairies
            if ground == B::MOSSY_STONE && r > 0.5 { id = 0; }
            if path > 0.05 { id = if r < 0.5 { B::TALL_GRASS } else { 0 }; }
            v[idx(x, y, z)] = id;
        } }
    }
    /// Pellicule de neige sur tout ce qui est exposé au ciel froid : sol, rochers, troncs coupés, pas l'eau gelée ni le feuillage.
    fn snow_cover(&self, v: &mut [Id], ox: i32, oz: i32) {
        // Le haut du sol de chaque colonne, pour savoir de combien chaque marche domine ses voisines.
        let mut tops = vec![0usize; CX * CX]; for z in 0..CX { for x in 0..CX { let mut y = CH - 2; while y > 1 && v[idx(x, y, z)] == 0 { y -= 1; } tops[x + z * CX] = y; } }
        // Les lieux (ruines, camps, sanctuaires…) et les villages gardent leur sol : on n'habille de neige que le terrain naturel.
        let sites = self.places_near(ox as f64 + 16.0, oz as f64 + 16.0, 90.0); let towns = self.villages_near(ox as f64 + 16.0, oz as f64 + 16.0, 260.0);
        let in_site = |x: i32, z: i32| sites.iter().any(|p| ((p.x - x) as f64).hypot((p.z - z) as f64) < 40.0) || towns.iter().any(|v| ((v.c[0] - x) as f64).hypot((v.c[2] - z) as f64) < v.r as f64 + 12.0);
        let natural = [B::STONE, B::GRANITE, B::LIMESTONE, B::LICHEN_STONE, B::MOSSY_STONE, B::DIRT, B::GRASS, B::GRASS_DEEP, B::GRAVEL, B::FOREST_SOIL, B::MOOR_GRASS, B::STEPPE_GRASS];
        for z in 0..CX { for x in 0..CX {
            let (wxi, wzi) = (ox + x as i32, oz + z as i32); let (wx, wz) = (wxi as f64, wzi as f64);
            let y = tops[x + z * CX]; let b = v[idx(x, y, z)]; if !is_opaque(b) || b == B::ICE { continue; }
            let cm = self.climate.at(wx, wz); let cold = self.patch(wxi, wzi, 42) < smooth(0.3, 0.7, cm.strong(Biome::Taiga)); let peak = y as f64 > 101.0 - 8.0 * cm.strong(Biome::Mountains) + 4.0 * self.n_deco.n2(wx / 13.0, wz / 13.0);
            // Épaisseur variable : congères de quelques dixièmes, plus épaisses au cœur de la taïga et en altitude. L'épaisseur suit
            // un bruit doux, sans tirage bloc par bloc : un manteau qui ondule, et non une neige grêlée de petites marches.
            let drift = smooth(-0.2, 0.7, self.n_deco.n2(wx / 15.0 + 19.0, wz / 15.0 - 4.0)) * 0.85 + 0.15 * (0.5 + 0.5 * self.n_deco.n2(wx / 6.0 - 7.0, wz / 6.0 + 11.0));
            let deep = self.climate.at(wx, wz).strong(Biome::Taiga) + if peak { 0.6 } else { 0.0 };
            if cold || peak { v[idx(x, y + 1, z)] = snow_of((1.0 + drift * (2.0 + 4.0 * deep.min(1.0))).floor().min(6.0) as u8);
                // Les petites marches du sol enneigé sont blanches jusqu'en bas (la neige les habille) ; seules les vraies
                // falaises, plus de trois blocs, montrent leur roche. Sinon chaque marche découvrait un liseré gris.
                let mut drop = 0; for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] { let (nx, nz) = (x as i32 + dx, z as i32 + dz); if nx < 0 || nz < 0 || nx >= CX as i32 || nz >= CX as i32 { continue; } drop = drop.max(y as i32 - tops[nx as usize + nz as usize * CX] as i32); }
                if drop <= 3 && !in_site(wxi, wzi) { for k in 0..drop.max(1) as usize { if y >= k + 1 && natural.contains(&v[idx(x, y - k, z)]) { v[idx(x, y - k, z)] = B::SNOW; } } }
            }
        } }
    }
    fn hang_vines(&self, v: &mut [Id], ox: i32, oz: i32) {
        let s = self.seed;
        for z in 0..CX { for x in 0..CX {
            let (wx, wz) = (ox + x as i32, oz + z as i32);
            let m = self.climate.at(wx as f64, wz as f64); let (deep, taiga) = (m.strong(Biome::DeepForest), m.strong(Biome::Taiga)); if hash_float(wx, wz, s, 11) > 0.075 + 0.2 * deep || m.strong(Biome::Steppe) > 0.2 || m.strong(Biome::Desert) > 0.2 { continue; } // pas de lianes dans la steppe ni au désert
            let mut y = CH - 2;
            while y > 4 {
                let b = v[idx(x, y, z)];
                if is_leaf(b) && v[idx(x, y - 1, z)] == 0 {
                    if taiga > 0.5 { v[idx(x, y - 1, z)] = if hash_float(wx, wz, s, 14) < 0.55 { B::PINECONE } else { B::ICICLE }; break; } // au froid, des glaçons à la place des lianes
                    let n = 2 + (hash_float(wx, wz, s, 12) * (5.0 + 5.0 * deep)).floor() as usize;
                    let mut k = 1;
                    while k <= n && v[idx(x, y - k, z)] == 0 { v[idx(x, y - k, z)] = B::VINE; k += 1; }
                    break;
                }
                y -= 1;
            }
        } }
    }
    fn apply(st: &Stamp, v: &mut [Id], ox: i32, oz: i32, heights: &mut [i32]) {
        for d in &st.data {
            let (x, y, z, id) = (d[0] - ox, d[1], d[2] - oz, d[3] as Id);
            if x < 0 || z < 0 || x >= CX as i32 || z >= CX as i32 || y < 0 || y >= CH as i32 { continue; }
            let k = idx(x as usize, y as usize, z as usize); let cur = v[k];
            if d[3] == -2 { /* « la peau du terrain » : le bloc de surface que cette colonne avait (herbe, sable, neige…), reposé à ce niveau */ let hk = z as usize * CX + x as usize; let hy = (heights[hk].clamp(0, CH as i32 - 1)) as usize; let top = v[idx(x as usize, hy, z as usize)]; v[k] = if top != 0 && crate::blocks::is_solid(top) && !crate::blocks::is_water(top) { top } else { B::GRASS }; heights[hk] = y; continue; }
            if d[3] < 0 { if !crate::blocks::is_water(cur) { v[k] = 0; } continue; } /* un lieu bâti dégage sa place : arbres, rochers, talus */
            // Ce qui gît au sol (troncs couchés, souches) ne se pose que sur du plein : jamais au-dessus d'un creux.
            if st.ground && (y == 0 || !is_solid(v[idx(x as usize, y as usize - 1, z as usize)])) { continue; }
            if cur == 0 { v[k] = id; } else if id != 0 && (st.force || (is_deco(cur) && !is_branch(cur))) { v[k] = id; } // les branches d'un arbre voisin restent en place
            if st.force && is_solid(id) && y > heights[x as usize + z as usize * CX] { heights[x as usize + z as usize * CX] = y; }
        }
    }
    fn restamp_underground(&self, v: &mut [Id], cx: i32, cz: i32, heights: &[i32]) {
        let (ox, oz) = (cx * CX as i32, cz * CX as i32); let (x0, z0, x1, z1) = (ox - STAMP_REACH, oz - STAMP_REACH, ox + CX as i32 + STAMP_REACH, oz + CX as i32 + STAMP_REACH);
        if self.halls_near(ox, oz, ox + CX as i32 - 1, oz + CX as i32 - 1).is_empty() { return; } let mut h = heights.to_vec();
        for gz in fdiv(z0, SITE_CELL)..=fdiv(z1, SITE_CELL) { for gx in fdiv(x0, SITE_CELL)..=fdiv(x1, SITE_CELL) {
            if !self.place(gx, gz).is_some_and(|p| matches!(p.kind, crate::sites::Lieu::Sanctuaire | crate::sites::Lieu::Ruines | crate::sites::Lieu::Grotte | crate::sites::Lieu::Catacombes | crate::sites::Lieu::Forge | crate::sites::Lieu::Mine | crate::sites::Lieu::Arene | crate::sites::Lieu::Tombeau | crate::sites::Lieu::Archimage)) { continue; }
            if let Some(st) = self.cached(5, gx, gz) { Self::apply(&st, v, ox, oz, &mut h); }
        } }
    }
    fn stamp_all(&self, v: &mut [Id], cx: i32, cz: i32, heights: &mut [i32]) {
        let (ox, oz) = (cx * CX as i32, cz * CX as i32);
        let (x0, z0, x1, z1) = (ox - STAMP_REACH, oz - STAMP_REACH, ox + CX as i32 + STAMP_REACH, oz + CX as i32 + STAMP_REACH);
        for gz in fdiv(z0, ROCK_CELL)..=fdiv(z1, ROCK_CELL) { for gx in fdiv(x0, ROCK_CELL)..=fdiv(x1, ROCK_CELL) {
            if let Some(st) = self.cached(0, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
        for gz in fdiv(z0, BONE_CELL)..=fdiv(z1, BONE_CELL) { for gx in fdiv(x0, BONE_CELL)..=fdiv(x1, BONE_CELL) {
            if let Some(st) = self.cached(2, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
        for gz in fdiv(z0, TREE_CELL)..=fdiv(z1, TREE_CELL) { for gx in fdiv(x0, TREE_CELL)..=fdiv(x1, TREE_CELL) {
            if let Some(st) = self.cached(1, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
        for gz in fdiv(z0, CORAL_CELL)..=fdiv(z1, CORAL_CELL) { for gx in fdiv(x0, CORAL_CELL)..=fdiv(x1, CORAL_CELL) {
            if let Some(st) = self.cached(3, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
        for gz in fdiv(z0, WRECK_CELL)..=fdiv(z1, WRECK_CELL) { for gx in fdiv(x0, WRECK_CELL)..=fdiv(x1, WRECK_CELL) {
            if let Some(st) = self.cached(4, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
        for gz in fdiv(z0, SITE_CELL)..=fdiv(z1, SITE_CELL) { for gx in fdiv(x0, SITE_CELL)..=fdiv(x1, SITE_CELL) {
            if let Some(st) = self.cached(5, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
        for gz in fdiv(z0, CACHE_CELL)..=fdiv(z1, CACHE_CELL) { for gx in fdiv(x0, CACHE_CELL)..=fdiv(x1, CACHE_CELL) {
            if let Some(st) = self.cached(6, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
        for gz in fdiv(z0, VIEW_CELL)..=fdiv(z1, VIEW_CELL) { for gx in fdiv(x0, VIEW_CELL)..=fdiv(x1, VIEW_CELL) {
            if let Some(st) = self.cached(7, gx, gz) { Self::apply(&st, v, ox, oz, heights); }
        } }
    }
    pub(crate) fn cached(&self, kind: u8, gx: i32, gz: i32) -> Option<Rc<Stamp>> {
        if let Some(s) = self.stamps.borrow().get(&(kind, gx, gz)) { return s.clone(); }
        let st = match kind { 0 => self.rock_stamp(gx, gz), 1 => self.tree_stamp(gx, gz), 3 => self.coral_stamp(gx, gz), 4 => self.wreck_stamp(gx, gz), 5 => self.site_stamp(gx, gz), 6 => self.cache_stamp(gx, gz), 7 => self.view_stamp(gx, gz), _ => self.bone_stamp(gx, gz) }.map(Rc::new);
        let mut m = self.stamps.borrow_mut();
        if m.len() > 6000 { m.clear(); }
        m.insert((kind, gx, gz), st.clone());
        st
    }
    fn rock_stamp(&self, gx: i32, gz: i32) -> Option<Stamp> {
        let s = self.seed;
        let x = ((gx as f64 + hash_float(gx, gz, s, 22)) * ROCK_CELL as f64).floor(); let z = ((gz as f64 + hash_float(gx, gz, s, 23)) * ROCK_CELL as f64).floor();
        let cm = self.climate.at(x, z); let st = cm.strong(Biome::Steppe); let hl = cm.strong(Biome::Highlands); let mt = cm.strong(Biome::Mountains); if hash_float(gx, gz, s, 21) > 0.62 + 0.12 * st + 0.3 * hl + 0.3 * mt || cm.strong(Biome::Desert) > 0.3 { return None; } // pas de rochers dans le désert // la steppe est semée de rochers
        let c = self.column(x, z);
        if c.water != 0.0 || c.path > 0.1 || (c.mix.sea > 0.02 && c.h < SEA + 4.0) { return None; } // pas de rocher sur la grève : il dépasserait de l'eau toute proche
        let mut r = Rng::new(hash_int(gx, gz, s, 24)); let mut data = Vec::new();
        let n = r.int(1, 3).min(if st > 0.5 { 2 } else { 3 }); let base = c.h.floor(); let cold = c.mix.strong(Biome::Taiga) > 0.6 || st > 0.5 || mt > 0.5; let tall = 1.0 + 0.4 * st * hash_float(gx, gz, s, 25) + 1.3 * hl * hash_float(gx, gz, s, 26) + 0.9 * mt * hash_float(gx, gz, s, 27); /* hautes terres : de vrais chaos rocheux, dressés */ let tg = c.mix.strong(Biome::Taiga).max(mt); let de = c.mix.strong(Biome::Desert) > 0.5;
        for k in 0..n {
            let rx = r.range(1.6, 4.2); let ry = r.range(1.3, 3.0) * tall; let rz = r.range(1.6, 4.2);
            let ax = x + if k != 0 { r.range(-4.0, 4.0) } else { 0.0 }; let az = z + if k != 0 { r.range(-4.0, 4.0) } else { 0.0 };
            let mut dy = -2.0;
            while dy <= ry + 1.0 {
                for dzi in -6..=6 { for dxi in -6..=6 {
                    let (dx, dz) = (dxi as f64, dzi as f64);
                    let nn = self.n_deco.n2((ax + dx) / 3.1, (az + dz + dy * 3.0) / 3.1) * 0.28;
                    let e = dx * dx / (rx * rx) + dy * dy / (ry * ry) + dz * dz / (rz * rz);
                    if e + nn < 1.0 {
                        let e2 = dx * dx / (rx * rx) + (dy + 1.0) * (dy + 1.0) / (ry * ry) + dz * dz / (rz * rz) + nn;
                        let id = if e2 >= 1.0 && r.next() < 0.75 && !cold { B::MOSSY_STONE } else if e2 >= 1.0 && tg > 0.5 && r.next() < 0.65 { B::LICHEN_STONE } else if de { self.sandstone_at(ax, base + dy, az) } else { self.stone_at(ax, base + dy, az) }; // au froid, les lichens remplacent la mousse
                        data.push([ri(ax + dx), (base + dy) as i32, ri(az + dz), id as i32]);
                    }
                } }
                dy += 1.0;
            }
        }
        Some(Stamp { data, force: true, ground: false })
    }
    /// Tronc mort couché et creux : une file de blocs de tronc creux, posée à plat, ouverte aux deux bouts.
    fn hollow_log(&self, x: f64, z: f64, r: &mut Rng, wood: Id) -> Option<Stamp> {
        let len = r.int(3, 7); let a0 = r.int(0, 1); let h0 = self.column(x, z).h.floor();
        let dir = |a: i32| if a == 0 { (1.0, 0.0) } else { (0.0, 1.0) };
        // Le sol peut varier d'un bloc : le tronc repose sur le point bas et s'enfonce dans la bosse, jamais au-dessus du vide.
        let flat = |a: i32| { let (dx, dz) = dir(a); (0..len).take_while(|k| { let h = self.column(x + dx * *k as f64, z + dz * *k as f64).h.floor(); h == h0 || h == h0 + 1.0 }).count() as i32 };
        let a = if flat(a0) >= flat(1 - a0) { a0 } else { 1 - a0 }; let n = flat(a); if n < 3 { return None; }
        let (dx, dz) = dir(a); let id = oriented_block(hollow_of(wood), if a == 0 { 'x' } else { 'z' });
        Some(Stamp { data: (0..n).map(|k| [ri(x + dx * k as f64), h0 as i32 + 1, ri(z + dz * k as f64), id as i32]).collect(), force: true, ground: true })
    }
    /// Souche creuse : un ou deux blocs de tronc creux debout, le cœur vide ouvert vers le ciel.
    fn hollow_stump(&self, x: f64, z: f64, r: &mut Rng, wood: Id) -> Option<Stamp> {
        let h0 = self.column(x, z).h.floor(); let id = hollow_of(wood);
        Some(Stamp { data: (1..=r.int(1, 2)).map(|y| [ri(x), h0 as i32 + y, ri(z), id as i32]).collect(), force: false, ground: true })
    }
    /// Squelette d'un grand animal disparu, à moitié enfoui dans la steppe : échine, côtes, crâne, défenses et os épars.
    /// Grands coraux des mers chaudes : un massif de quelques colonies — bois de cerf ramifiés, dômes de corail-cerveau,
    /// tables posées sur un pied, piliers — qui montent jusqu'à deux blocs de la surface.
    fn coral_stamp(&self, gx: i32, gz: i32) -> Option<Stamp> {
        let s = self.seed; if hash_float(gx, gz, s, 141) > 0.7 { return None; }
        let (x, z) = (((gx as f64 + 0.2 + 0.6 * hash_float(gx, gz, s, 142)) * CORAL_CELL as f64).floor(), ((gz as f64 + 0.2 + 0.6 * hash_float(gx, gz, s, 143)) * CORAL_CELL as f64).floor());
        let c = self.column(x, z); if c.mix.sea < 0.5 || c.mix.temp < 0.32 || c.water != SEA || SEA - c.h < 3.5 || SEA - c.h > 24.0 { return None; }
        let mut r = Rng::new(hash_int(gx, gz, s, 144)); let mut out: Vec<[i32; 4]> = Vec::new(); let top = SEA as i32 - 1;
        const COLS: [Id; 5] = [B::CORAL_BLOCK_RED, B::CORAL_BLOCK_ORANGE, B::CORAL_BLOCK_PURPLE, B::CORAL_BLOCK_YELLOW, B::CORAL_BLOCK_BLUE];
        for _ in 0..r.int(3, 7) {
            let (cx, cz) = (x + r.range(-7.0, 7.0), z + r.range(-7.0, 7.0)); let g = self.column(cx, cz); if g.water != SEA { continue; } let y0 = g.h.floor() as i32; let col = COLS[(r.next() * 5.0) as usize % 5]; let (ix, iz) = (cx.floor() as i32, cz.floor() as i32);
            let mut put = |x: i32, y: i32, z: i32| if y <= top && y >= y0 - 1 { out.push([x, y, z, col as i32]); };
            match (r.next() * 4.0) as i32 {
                0 => { // bois de cerf : un tronc qui se divise en branches obliques
                    let h = r.int(3, 7).min(top - y0); for y in y0..y0 + h { put(ix, y, iz); }
                    for _ in 0..r.int(4, 8) { let (a, y1) = (r.range(0.0, 6.283), y0 + r.int(1, h.max(2) - 1)); let (dx, dz) = (cos(a), sin(a)); for k in 1..=r.int(2, 5) { put(ix + (dx * k as f64).round() as i32, y1 + k, iz + (dz * k as f64).round() as i32); } } }
                1 => { // dôme de corail-cerveau
                    let rad = r.range(2.0, 4.0); let ri2 = rad.ceil() as i32; for dx in -ri2..=ri2 { for dz in -ri2..=ri2 { for dy in 0..=ri2 { if (dx * dx + dz * dz + dy * dy) as f64 <= rad * rad { put(ix + dx, y0 + dy, iz + dz); } } } } }
                2 => { // corail en table : un pied, un large plateau
                    let h = r.int(2, 5).min(top - y0); for y in y0..y0 + h { put(ix, y, iz); } let rad = r.range(2.2, 4.6); let ri2 = rad.ceil() as i32;
                    for dx in -ri2..=ri2 { for dz in -ri2..=ri2 { if ((dx * dx + dz * dz) as f64) <= rad * rad { put(ix + dx, y0 + h, iz + dz); } } } }
                _ => { // piliers serrés
                    for _ in 0..r.int(3, 6) { let (px, pz) = (ix + r.int(-2, 2), iz + r.int(-2, 2)); let h = r.int(2, 6); for y in y0..y0 + h { put(px, y, pz); } } }
            }
        }
        (!out.is_empty()).then(|| Stamp { data: out, force: true, ground: false })
    }
    /// Une épave au fond de la mer : une coque de navire couchée dans le sable, brisée par le milieu, le pont crevé,
    /// le mât abattu et sa voile en lambeaux à côté ; à la poupe, un coffre et des tonneaux.
    fn wreck_stamp(&self, gx: i32, gz: i32) -> Option<Stamp> {
        let s = self.seed; if hash_float(gx, gz, s, 151) > 0.55 { return None; }
        let (x, z) = (((gx as f64 + 0.25 + 0.5 * hash_float(gx, gz, s, 152)) * WRECK_CELL as f64).floor(), ((gz as f64 + 0.25 + 0.5 * hash_float(gx, gz, s, 153)) * WRECK_CELL as f64).floor());
        let c = self.column(x, z); if c.mix.sea < 0.45 || c.water != SEA || SEA - c.h < 9.0 { return None; }
        let mut r = Rng::new(hash_int(gx, gz, s, 154)); let a = r.range(0.0, 6.283); let (fx, fz) = (cos(a), sin(a)); let (sx, sz) = (-fz, fx);
        let (len, beam, hh) = (r.int(15, 21) as f64, r.range(2.6, 3.4), r.int(4, 5)); let y0 = c.h.floor() as i32; let brk = r.range(0.35, 0.6); let heel = r.range(-0.18, 0.18);
        let mut m: std::collections::BTreeMap<(i32, i32, i32), Id> = std::collections::BTreeMap::new();
        let put = |u: f64, w: f64, y: i32, b: Id, m: &mut std::collections::BTreeMap<(i32, i32, i32), Id>| { m.insert((ri(x + fx * u + sx * w), y, ri(z + fz * u + sz * w)), b); };
        let wood = B::WRECK_PLANKS; let mut u = -len * 0.5;
        while u <= len * 0.5 {
            let t = (u + len * 0.5) / len; let hw = beam * if t > 0.7 { (1.0 - ((t - 0.7) / 0.3).powf(1.6)).max(0.15) } else { 1.0 - 0.15 * (0.12 - t).max(0.0) / 0.12 }; // proue effilée, poupe carrée
            let broken = (t - brk).abs() < 0.07;
            let mut w = -hw; while w <= hw { let edge = (hw - w.abs()) < 0.75; let tilt = (w * heel).round() as i32;
                put(u, w, y0 + tilt, wood, &mut m); // fond de cale
                for y in 1..hh { let yy = y0 + y + tilt; if edge && !(broken && y > 1) && !(y == hh - 1 && r.next() < 0.18) { put(u, w, yy, wood, &mut m); } else { put(u, w, yy, B::WATER, &mut m); } }
                if !broken && r.next() < 0.55 { put(u, w, y0 + hh + tilt, wood, &mut m); } // le pont, crevé par endroits
                w += 0.5; }
            if t > 0.86 { for y in 1..=2 { put(u, 0.0, y0 + hh + y, wood, &mut m); } } // l'étrave qui se relève
            u += 0.5;
        }
        // Le mât, abattu en travers du sable, et la voile déchirée qui pend à côté.
        let ma = a + r.range(0.6, 1.2) * if r.next() < 0.5 { 1.0 } else { -1.0 }; let (mx, mz) = (cos(ma), sin(ma));
        for k in 0..r.int(9, 13) { let (px, pz) = (x + mx * k as f64, z + mz * k as f64); let gy = self.column(px, pz).h.floor() as i32; m.insert((ri(px), gy.max(y0) + 1, ri(pz)), B::SPRUCE_LOG); if k > 3 && k < 9 && r.next() < 0.7 { m.insert((ri(px - mz * 1.0), gy.max(y0) + 1, ri(pz + mx * 1.0)), B::WOOL_WHITE); } }
        // À la poupe : le coffre du capitaine, des tonneaux renversés.
        let su = -len * 0.5 + 2.0; put(su, 0.0, y0 + 1, B::CHEST, &mut m); put(su + 1.0, 1.2, y0 + 1, B::BARREL, &mut m); put(su + 2.5, -1.0, y0 + 1, B::BARREL, &mut m);
        Some(Stamp { data: m.into_iter().map(|((a, b, c), id)| [a, b, c, id as i32]).collect(), force: true, ground: false })
    }
    /// Les coffres d'épave à moins de `r` blocs, du plus proche au plus lointain (bancs d'essai, captures, carte).
    pub fn wrecks_near(&self, x: f64, z: f64, r: f64) -> Vec<[i32; 3]> {
        if self.flat { return Vec::new(); }
        let (g0, g1) = (fdiv((x - r) as i32, WRECK_CELL), fdiv((x + r) as i32, WRECK_CELL)); let (h0, h1) = (fdiv((z - r) as i32, WRECK_CELL), fdiv((z + r) as i32, WRECK_CELL));
        let mut o: Vec<[i32; 3]> = Vec::new();
        for gx in g0..=g1 { for gz in h0..=h1 { if let Some(st) = self.cached(4, gx, gz) { for d in st.data.iter().filter(|d| d[3] == B::CHEST as i32) { if ((d[0] as f64 - x).hypot(d[2] as f64 - z)) <= r { o.push([d[0], d[1], d[2]]); } } } } }
        o.sort_by(|a, b| (a[0] as f64 - x).hypot(a[2] as f64 - z).total_cmp(&(b[0] as f64 - x).hypot(b[2] as f64 - z))); o
    }
    /// Le coffre d'une épave est-il à cet endroit ? (son butin est celui d'un navire, pas d'une maison)
    pub fn wreck_chest(&self, p: [i32; 3]) -> bool {
        let (gx, gz) = (fdiv(p[0], WRECK_CELL), fdiv(p[2], WRECK_CELL));
        (-1..=1).any(|i| (-1..=1).any(|j| self.cached(4, gx + i, gz + j).is_some_and(|st| st.data.iter().any(|d| d[0] == p[0] && d[1] == p[1] && d[2] == p[2] && d[3] == B::CHEST as i32))))
    }
    /// Une cachette de trésor : un cairn de pierres sèches sur la terre ferme, loin des villages et des lieux, et deux blocs
    /// plus bas, sous lui, un coffre enfoui. Une carte au trésor en révèle une ; on peut aussi tomber dessus en chemin.
    fn cache_stamp(&self, gx: i32, gz: i32) -> Option<Stamp> {
        let s = self.seed; if self.flat || hash_float(gx, gz, s, 171) > 0.55 { return None; }
        let (x, z) = (((gx as f64 + 0.2 + 0.6 * hash_float(gx, gz, s, 172)) * CACHE_CELL as f64).floor(), ((gz as f64 + 0.2 + 0.6 * hash_float(gx, gz, s, 173)) * CACHE_CELL as f64).floor());
        let c = self.column(x, z); if c.water != 0.0 || c.wet || c.path > 0.0 || c.bank > 0.0 || c.cliff > 0.3 || c.h < SEA + 2.0 || c.h > 150.0 { return None; }
        // sur du plat : le cairn ne pend pas au bord d'une marche
        for (a, b) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] { if (self.column(x + a, z + b).h.floor() - c.h.floor()).abs() > 0.0 { return None; } }
        if !self.places_near(x, z, 48.0).is_empty() || !self.villages_near(x, z, 90.0).is_empty() { return None; }
        let (xi, zi, y0) = (x as i32, z as i32, c.h.floor() as i32); let cairn = crate::blocks::by_name("cairn")? as i32;
        Some(Stamp { data: vec![[xi, y0 + 1, zi, cairn], [xi, y0 - 2, zi, B::CHEST as i32]], force: true, ground: false })
    }
    /// Le sommet d'un point de vue dans cette case : la plus haute de 81 colonnes de la case, si elle domine nettement ses
    /// alentours (18 blocs au-dessus de la moyenne de la case), au sec, loin des villages et des lieux. (x, y du dallage, z).
    pub fn viewpoint(&self, gx: i32, gz: i32) -> Option<[i32; 3]> {
        // deux sommets voisins trop proches (la même montagne de part et d'autre d'un bord de case) : seul le plus haut garde son belvédère
        let me = self.view_raw(gx, gz)?;
        for dx in -1..=1 { for dz in -1..=1 { if (dx, dz) == (0, 0) { continue; } if let Some(o) = self.view_raw(gx + dx, gz + dz) {
            if ((o[0] - me[0]) as f64).hypot((o[2] - me[2]) as f64) < 220.0 && (o[1], -(gx + dx), -(gz + dz)) > (me[1], -gx, -gz) { return None; } } } }
        Some(me)
    }
    fn view_raw(&self, gx: i32, gz: i32) -> Option<[i32; 3]> {
        if self.flat { return None; } let s = self.seed; if hash_float(gx, gz, s, 181) > 0.55 { return None; }
        let (mut best, mut sum) = ((f64::MIN, 0.0, 0.0), 0.0);
        for i in 0..9 { for j in 0..9 { let (x, z) = ((gx as f64 + (i as f64 + 0.5) / 9.0) * VIEW_CELL as f64, (gz as f64 + (j as f64 + 0.5) / 9.0) * VIEW_CELL as f64);
            let c = self.column(x, z); let h = if c.water != 0.0 { SEA } else { c.h }; sum += h; if h > best.0 { best = (h, x, z); } } }
        let (mut h, mut x, mut z) = best; if h - sum / 81.0 < 22.0 || h < SEA + 25.0 { return None; }
        // affiner : le point le plus haut autour, au bloc près
        for _ in 0..3 { let mut b = (h, x, z); for dx in -4..=4 { for dz in -4..=4 { let (qx, qz) = (x + dx as f64 * 3.0, z + dz as f64 * 3.0); let c = self.column(qx, qz); if c.water == 0.0 && c.h > b.0 { b = (c.h, qx, qz); } } } (h, x, z) = b; }
        let c = self.column(x, z); if c.water != 0.0 || c.wet || h > 200.0 { return None; }
        if !self.places_near(x, z, 40.0).is_empty() || !self.villages_near(x, z, 70.0).is_empty() { return None; }
        Some([x.floor() as i32, h.floor() as i32, z.floor() as i32])
    }
    /// Le belvédère : un dallage de pierre de 3 × 3 au sommet, et dans un coin un mât de trois poteaux sous un drapeau.
    fn view_stamp(&self, gx: i32, gz: i32) -> Option<Stamp> {
        let p = self.viewpoint(gx, gz)?; let (slab, post, flag) = (crate::blocks::by_name("stone_bricks")? as i32, crate::blocks::by_name("fence")? as i32, crate::blocks::by_name("flag")? as i32);
        let mut d = Vec::new(); for dx in -1..=1 { for dz in -1..=1 { d.push([p[0] + dx, p[1], p[2] + dz, slab]); for dy in 1..=3 { if (dx, dz) != (1, 1) { d.push([p[0] + dx, p[1] + dy, p[2] + dz, -1]); } /* dégagé : herbes, branches */ } } }
        for dy in 1..=3 { d.push([p[0] + 1, p[1] + dy, p[2] + 1, post]); } d.push([p[0] + 1, p[1] + 4, p[2] + 1, flag]);
        Some(Stamp { data: d, force: true, ground: false })
    }
    /// Les points de vue à moins de `r` blocs : (case, sommet).
    pub fn viewpoints_near(&self, x: f64, z: f64, r: f64) -> Vec<((i32, i32), [i32; 3])> {
        let (g0, g1, h0, h1) = (fdiv((x - r) as i32, VIEW_CELL), fdiv((x + r) as i32, VIEW_CELL), fdiv((z - r) as i32, VIEW_CELL), fdiv((z + r) as i32, VIEW_CELL)); let mut o = Vec::new();
        for gx in g0..=g1 { for gz in h0..=h1 { if let Some(st) = self.cached(7, gx, gz) { let q = st.data[0]; let p = [q[0] + 1, q[1], q[2] + 1]; /* le dallage commence au coin -1, -1 */ if (p[0] as f64 - x).hypot(p[2] as f64 - z) <= r { o.push(((gx, gz), p)); } } } } o
    }
    /// Un biome rare ici ? Des taches de 120 à 200 blocs de rayon, une au plus par case de 1 100 blocs (une sur trois en a
    /// une), aux bords déchiquetés : des cerisiers en fleur ou une forêt d'automne, au cœur des pays tempérés seulement
    /// (ni désert, ni steppe, ni taïga, ni montagne). Rend la sorte et la force (0 au bord, 1 au cœur).
    pub fn rare_at(&self, x: f64, z: f64) -> Option<(Rare, f64)> {
        if self.flat { return None; } let s = self.seed; let (gx0, gz0) = (fdiv(x as i32, RARE_CELL), fdiv(z as i32, RARE_CELL)); let mut best: Option<(Rare, f64)> = None;
        for gx in gx0 - 1..=gx0 + 1 { for gz in gz0 - 1..=gz0 + 1 { if hash_float(gx, gz, s, 191) > 0.36 { continue; }
            let (cx, cz) = ((gx as f64 + 0.25 + 0.5 * hash_float(gx, gz, s, 192)) * RARE_CELL as f64, (gz as f64 + 0.25 + 0.5 * hash_float(gx, gz, s, 193)) * RARE_CELL as f64);
            let r = 120.0 + 80.0 * hash_float(gx, gz, s, 194); let edge = 22.0 * self.n_forest.n2(x / 37.0 + 91.0, z / 37.0 - 57.0);
            let k = smooth(r, r * 0.72, (x - cx).hypot(z - cz) + edge); if k <= 0.0 { continue; }
            let kind = if hash_float(gx, gz, s, 195) < 0.5 { Rare::Cerisiers } else { Rare::Automne };
            if best.is_none_or(|b| k > b.1) { best = Some((kind, k)); } } }
        let (kind, k) = best?; let m = self.climate.at(x, z);
        let tame = 1.0 - [Biome::Desert, Biome::Steppe, Biome::Taiga, Biome::Mountains, Biome::Highlands].iter().map(|b| m.strong(*b)).fold(0.0, f64::max);
        let k = k * smooth(0.3, 0.7, tame); (k > 0.01).then_some((kind, k))
    }
    /// Les coffres de cachette à moins de `r` blocs, du plus proche au plus lointain.
    pub fn caches_near(&self, x: f64, z: f64, r: f64) -> Vec<[i32; 3]> {
        if self.flat { return Vec::new(); }
        let (g0, g1) = (fdiv((x - r) as i32, CACHE_CELL), fdiv((x + r) as i32, CACHE_CELL)); let (h0, h1) = (fdiv((z - r) as i32, CACHE_CELL), fdiv((z + r) as i32, CACHE_CELL));
        let mut o: Vec<[i32; 3]> = Vec::new();
        for gx in g0..=g1 { for gz in h0..=h1 { if let Some(st) = self.cached(6, gx, gz) { for d in st.data.iter().filter(|d| d[3] == B::CHEST as i32) { if ((d[0] as f64 - x).hypot(d[2] as f64 - z)) <= r { o.push([d[0], d[1], d[2]]); } } } } }
        o.sort_by(|a, b| (a[0] as f64 - x).hypot(a[2] as f64 - z).total_cmp(&(b[0] as f64 - x).hypot(b[2] as f64 - z))); o
    }
    /// Le coffre d'une cachette est-il ici ?
    pub fn cache_chest(&self, p: [i32; 3]) -> bool {
        self.cached(6, fdiv(p[0], CACHE_CELL), fdiv(p[2], CACHE_CELL)).is_some_and(|st| st.data.iter().any(|d| d[0] == p[0] && d[1] == p[1] && d[2] == p[2] && d[3] == B::CHEST as i32))
    }
    fn bone_stamp(&self, gx: i32, gz: i32) -> Option<Stamp> {
        let s = self.seed; if hash_float(gx, gz, s, 61) > 0.7 { return None; }
        let (x, z) = (((gx as f64 + 0.25 + 0.5 * hash_float(gx, gz, s, 62)) * BONE_CELL as f64).floor(), ((gz as f64 + 0.25 + 0.5 * hash_float(gx, gz, s, 63)) * BONE_CELL as f64).floor());
        let c = self.column(x, z); if c.mix.strong(Biome::Steppe).max(c.mix.strong(Biome::Desert)) < 0.5 || c.water != 0.0 || c.path > 0.0 || c.wet { return None; }
        let mut r = Rng::new(hash_int(gx, gz, s, 64)); let a = r.range(0.0, 6.283); let (fx, fz) = (cos(a), sin(a)); let (sx, sz) = (-fz, fx);
        let base = c.h.floor(); let len = r.range(11.0, 17.0); let tall = r.range(3.0, 5.0); let mut set = std::collections::BTreeSet::new();
        let mut put = |u: f64, y: f64, w: f64| { set.insert((ri(x + fx * u + sx * w), ri(y), ri(z + fz * u + sz * w))); };
        let spine = |t: f64| base + 0.6 + tall * sin(t.clamp(0.0, 1.0) * std::f64::consts::PI) - 1.2 * t;
        let mut t = 0.0; while t <= 1.0 { put(len * (t - 0.5), spine(t), 0.0); t += 0.5 / len; }
        // côtes : des arcs de chaque côté, plus larges au milieu, qui plongent dans le sol
        let mut u = 0.25; while u < 0.75 { let ys = spine(u); let rad = (ys - base) * 0.9 + 0.8 * sin(u * std::f64::consts::PI); for side in [-1.0, 1.0] { let mut th = 0.0; while th < 2.4 { let y = ys - rad * (1.0 - cos(th)) * 0.75; if y < base - 0.5 { break; } put(len * (u - 0.5) + 0.3 * th, y, side * rad * sin(th)); th += 0.18; } } u += 0.11; }
        // crâne en tête, deux défenses recourbées
        let head = len * 0.5 + 1.5; let hy = spine(1.0) + 0.5; for du in 0..4 { for dw in -1..=1 { for dy in 0..3 { let eye = du == 2 && dy == 2 && dw != 0; if !eye { put(head + du as f64, hy + dy as f64 - 1.0, dw as f64); } } } }
        for side in [-1.0, 1.0] { let mut th = 0.0; while th < 2.6 { put(head + 3.5 + 2.2 * sin(th), hy - 0.8 + 2.0 * (1.0 - cos(th)) * 0.6 - 0.6 * sin(th), side * (1.2 + 0.3 * th)); th += 0.2; } }
        // quelques os longs épars autour
        for _ in 0..r.int(2, 4) { let (u0, w0, b) = (r.range(-len * 0.6, len * 0.6), r.range(-5.0, 5.0), r.range(0.0, 6.283)); for k in 0..r.int(2, 4) { put(u0 + cos(b) * k as f64, base + 1.0, w0 + sin(b) * k as f64); } }
        Some(Stamp { data: set.into_iter().map(|(a, b, c)| [a, b, c, B::BONE as i32]).collect(), force: false, ground: false })
    }
    fn tree_stamp(&self, gx: i32, gz: i32) -> Option<Stamp> {
        let s = self.seed; let tc = TREE_CELL as f64;
        let x = ((gx as f64 + 0.15 + 0.7 * hash_float(gx, gz, s, 31)) * tc).floor(); let z = ((gz as f64 + 0.15 + 0.7 * hash_float(gx, gz, s, 32)) * tc).floor();
        let c = self.column(x, z);
        if c.water != 0.0 || c.path > 0.0 || c.bank > 0.4 || c.h > 86.0 { return None; }
        if self.site_claims(x, z) { return None; } // la clairière d'un lieu de surface
        let pick = hash_float(gx, gz, s, 33);
        let glade = smooth(-0.1, 0.45, self.n_forest.n2(x / 46.0 + 70.0, z / 46.0 - 40.0));
        // Rivage : pas d'arbre sur la plage, sauf des cocotiers penchés sous les climats chauds ; les îles chaudes en sont couvertes.
        if c.mix.sea > 0.005 && c.h <= SEA + 6.0 {
            if c.mix.temp < 0.15 || pick > 0.12 + 0.3 * smooth(0.4, 0.9, c.mix.sea) { return None; }
            let mut r = Rng::new(hash_int(gx, gz, s, 34)); let age = r.next(); return Some(grow_palm(x, c.h.floor(), z, &mut r, age));
        }
        let desert = c.mix.strong(Biome::Desert);
        if desert > 0.5 {
            // Désert : des palmiers autour des points d'eau, des cactus ailleurs, clairsemés.
            if c.wet { if pick > 0.55 { return None; } let mut r = Rng::new(hash_int(gx, gz, s, 34)); let age = r.next(); return Some(grow_palm(x, c.h.floor(), z, &mut r, age)); }
            if pick > 0.11 { return None; } let mut r = Rng::new(hash_int(gx, gz, s, 34)); return Some(grow_cactus(x, c.h.floor(), z, &mut r));
        }
        let mt = c.mix.strong(Biome::Mountains);
        if mt > 0.5 {
            // Montagne : des épicéas en lisière basse, de plus en plus rares et rabougris jusqu'à la limite des arbres.
            let line = 1.0 - smooth(64.0, 84.0, c.h); if pick > 0.03 + 0.3 * line * (1.0 - 0.6 * glade) { return None; }
            let mut r = Rng::new(hash_int(gx, gz, s, 34)); let (y, age, roll) = (c.h.floor(), r.next(), r.next());
            if roll < 0.12 { return Some(grow_dead_fir(x, y, z, &mut r, age)); }
            return Some(grow_spruce(x, y, z, &mut r, age * (0.35 + 0.65 * line), c.h > 72.0));
        }
        if c.mix.strong(Biome::Highlands) > 0.5 { if pick > 0.04 { return None; } let mut r = Rng::new(hash_int(gx, gz, s, 34)); let age = 0.15 * r.next(); return Some(grow_birch(x, c.h.floor(), z, &mut r, age)); } // hautes terres : presque aucun arbre, un bouleau rabougri de loin en loin
        // Biome rare : un bois clair de cerisiers en fleur, ou une forêt d'érables rouges et orangés (des chênes et des hêtres
        // dorés parmi eux) ; plus dense que la campagne alentour, sans clairières.
        if let Some((rare, k)) = self.rare_at(x, z) { if k > 0.45 {
            let dense = if rare == Rare::Cerisiers { 0.32 } else { 0.5 }; if pick > dense * k { return None; }
            let mut r = Rng::new(hash_int(gx, gz, s, 196)); let (y, age, roll) = (c.h.floor(), r.next(), r.next());
            let (mut st, leaf) = match rare {
                Rare::Cerisiers => (grow_oak(x, y, z, &mut r, 0.18 + 0.3 * age), B::CHERRY_LEAVES),
                Rare::Automne => { let leaf = if roll < 0.45 { B::MAPLE_LEAVES_RED } else if roll < 0.8 { B::MAPLE_LEAVES_ORANGE } else { B::BIRCH_LEAVES_GOLD };
                    (if roll < 0.7 { grow_oak(x, y, z, &mut r, 0.3 + 0.5 * age) } else { grow_beech(x, y, z, &mut r, 0.4 + 0.5 * age) }, leaf) } };
            for d in &mut st.data { if [B::OAK_LEAVES, B::BEECH_LEAVES, B::BIRCH_LEAVES].contains(&(d[3] as Id)) { d[3] = leaf as i32; } }
            return Some(st);
        } }
        let steppe = c.mix.strong(Biome::Steppe); if steppe > 0.5 { if pick > 0.075 { return None; } } // steppe : un arbre isolé de loin en loin
        else if pick > (0.08 + 0.56 * smooth(0.25, 0.55, c.forest)) * (1.0 - 0.85 * glade) * (1.0 - 0.8 * c.mix.strong(Biome::Meadow)) * (1.0 + 0.8 * c.mix.strong(Biome::DeepForest)) * (1.0 - 0.86 * c.mix.strong(Biome::Steppe)) { return None; }
        let mut r = Rng::new(hash_int(gx, gz, s, 34));
        let sp = self.n_forest.n2(gx as f64 / 5.1 + 3.0, gz as f64 / 5.1 - 8.0); let roll = r.next();
        let y = c.h.floor(); let age = r.next(); let deep = c.mix.strong(Biome::DeepForest); let taiga = c.mix.strong(Biome::Taiga);
        if c.mix.strong(Biome::Steppe) > 0.5 { return Some(if roll < 0.45 { grow_dead(x, y, z, &mut r, age) } else { grow_acacia(x, y, z, &mut r, age) }); } // steppe : des acacias et des arbres morts, rien d'autre
        if taiga > 0.5 {
            // Taïga : surtout des épicéas, des bouleaux blancs isolés, des sapins morts, des souches et des troncs couchés.
            if roll < 0.07 { let mut st = grow_birch(x, y, z, &mut r, 0.25 * age); for d in &mut st.data { if d[3] == B::BIRCH_LEAVES as i32 { d[3] = B::BIRCH_LEAVES_GOLD as i32; } } return Some(st); } // bouleau blanc, mince, aux dernières feuilles dorées
            if roll < 0.15 { return Some(grow_dead_fir(x, y, z, &mut r, age)); }
            if roll < 0.2 { let id = if r.next() < 0.6 { B::SPRUCE_LOG } else { B::DEAD_LOG }; if r.next() < 0.5 { return self.hollow_stump(x, z, &mut r, id); } return Some(stump(x, y, z, &mut r, id)); }
            if roll < 0.25 { let id = if r.next() < 0.6 { B::DEAD_LOG } else { B::SPRUCE_LOG }; return self.hollow_log(x, z, &mut r, id); }
            if roll < 0.3 {
                // Tronc couché : seulement sur un sol assez plat pour qu'il repose de tout son long.
                let (len, a0) = (r.range(4.0, 9.0), r.int(0, 1)); let h0 = self.column(x, z).h.floor(); let flat = |a: i32| { let (dx, dz) = if a == 0 { (1.0, 0.0) } else { (0.0, 1.0) }; (0..=len as i32).take_while(|k| { let h = self.column(x + dx * *k as f64, z + dz * *k as f64).h.floor(); h == h0 || h == h0 + 1.0 }).count() }; let a = if flat(a0) >= flat(1 - a0) { a0 } else { 1 - a0 }; let (dx, dz) = if a == 0 { (1.0, 0.0) } else { (0.0, 1.0) };
                /* posé à plat de bout en bout : le tronc s'arrête là où le sol change de hauteur, jamais au-dessus du vide */
                let n = (0..=len as i32).take_while(|k| { let h = self.column(x + dx * *k as f64, z + dz * *k as f64).h.floor(); h == h0 || h == h0 + 1.0 }).count() as i32; if n < 3 { return None; }
                let id = oriented_block(if r.next() < 0.5 { B::SPRUCE_LOG } else { B::DEAD_LOG }, if a == 0 { 'x' } else { 'z' });
                return Some(Stamp { data: (0..n).map(|k| [ri(x + dx * k as f64), h0 as i32 + 1, ri(z + dz * k as f64), id as i32]).collect(), force: true, ground: true });
            }
        }
        if taiga > 0.5 && roll > 0.1 * (1.0 - taiga) * 2.0 { return Some(grow_spruce(x, y, z, &mut r, age, taiga > 0.6)); } // taïga : des épicéas, quelques bouleaux
        // En forêt, de vieux troncs morts et creux gisent au sol, et des souches évidées restent debout.
        if c.forest > 0.4 && roll > 0.93 { let id = if r.next() < 0.5 { B::DEAD_LOG } else { B::OAK_LOG }; return if roll > 0.98 { self.hollow_stump(x, z, &mut r, id) } else { self.hollow_log(x, z, &mut r, id) }; }
        // Forêt profonde : presque plus de bouleaux, des géants aux racines énormes, un feuillage sombre.
        if deep > 0.5 { let mut st = if roll < 0.28 { grow_beech(x, y, z, &mut r, (0.6 + 0.6 * age).min(1.2)) } else { grow_oak(x, y, z, &mut r, 0.62 + 0.75 * age) }; for d in &mut st.data { if d[3] == B::OAK_LEAVES as i32 { d[3] = B::OAK_LEAVES_DEEP as i32; } else if d[3] == B::BEECH_LEAVES as i32 { d[3] = B::BEECH_LEAVES_DEEP as i32; } } return Some(st); }
        Some(if roll < 0.34 + sp * 0.3 { grow_birch(x, y, z, &mut r, age) } else if roll < 0.52 { grow_beech(x, y, z, &mut r, age) } else { grow_oak(x, y, z, &mut r, age * age * age) })
    }
}

/* ---- Croissance des arbres : troncs, branches, couronne, racines. ---- */
type Key = (i32, i32, i32);
#[derive(Default)]
struct Grower { wood: BTreeMap<Key, Id>, leaf: BTreeMap<Key, Id>, extra: Vec<[i32; 4]> }
impl Grower {
    fn sphere_wood(&mut self, cx: f64, cy: f64, cz: f64, r: f64, id: Id) {
        let rr = (r + 1.0).ceil() as i32; let (rx, ry, rz) = (round(cx), round(cy), round(cz));
        for dy in -rr..=rr { for dz in -rr..=rr { for dx in -rr..=rr {
            let (xx, zz, y2) = (rx + dx as f64 - cx, rz + dz as f64 - cz, ry + dy as f64 - cy);
            if xx * xx + y2 * y2 / 1.0 + zz * zz <= r * r { let k = (rx as i32 + dx, ry as i32 + dy, rz as i32 + dz); if is_branch(id) { self.wood.entry(k).or_insert(id); } else { self.wood.insert(k, id); } } // une branche fine ne creuse jamais un tronc
        } } }
    }
    #[allow(clippy::too_many_arguments)]
    fn limb(&mut self, p: &[f64], dir: [f64; 3], len: f64, r0: f64, r1: f64, id: Id, rng: &mut Rng, curl: f64, up: f64) -> Vec<[f64; 6]> {
        let n = len.ceil() as i32; let mut pts = Vec::with_capacity(n as usize + 1);
        let (mut x, mut y, mut z) = (p[0], p[1], p[2]); let [mut dx, mut dy, mut dz] = dir; let mut prev: Option<Key> = None;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let axis = if dy.abs() > hypot2(dx, dz) { 'y' } else if dx.abs() >= dz.abs() { 'x' } else { 'z' };
            // Là où la branche devient plus fine qu'un bloc, elle passe en branche fine, reliée à ses voisins.
            let rad = lerp(r0, r1, t); let bid = oriented_block(id, axis); self.sphere_wood(x, y, z, rad, bid);
            // Une branche fine avance d'un bloc à la fois par une face : jamais deux cubes qui ne se touchent que par un coin.
            let cur = (round(x) as i32, round(y) as i32, round(z) as i32);
            if let Some(mut q) = prev { while q != cur { if q.1 != cur.1 { q.1 += (cur.1 - q.1).signum(); } else if q.0 != cur.0 { q.0 += (cur.0 - q.0).signum(); } else { q.2 += (cur.2 - q.2).signum(); } self.wood.entry(q).or_insert(bid); } }
            prev = Some(cur);
            pts.push([x, y, z, dx, dy, dz]);
            dx += rng.range(-curl, curl); dz += rng.range(-curl, curl); dy += rng.range(-curl * 0.5, curl * 0.5) + up;
            let l = hypot3(dx, dy, dz); dx /= l; dy /= l; dz /= l;
            x += dx; y += dy; z += dz;
        }
        pts
    }
    fn blob(&mut self, cx: f64, cy: f64, cz: f64, rx: f64, ry: f64, id: Id, rng: &mut Rng) {
        let xr = (rx + 1.0).ceil() as i32; let yr = (ry + 1.0).ceil() as i32; let seed = rng.next() * 100.0;
        let (qx, qy, qz) = (round(cx) as i32, round(cy) as i32, round(cz) as i32);
        for dyi in -yr..=yr { for dzi in -xr..=xr { for dxi in -xr..=xr {
            let (dx, dy, dz) = (dxi as f64, dyi as f64, dzi as f64);
            let e = (dx * dx + dz * dz) / (rx * rx) + dy * dy / (ry * ry);
            if e > 1.15 { continue; }
            let wob = sin(dx * 1.3 + seed) * sin(dy * 1.7 + seed * 2.0) * cos(dz * 1.1 - seed) * 0.5;
            if e + wob < 0.95 { self.leaf.insert((qx + dxi, qy + dyi, qz + dzi), id); }
        } } }
    }
    fn finish(mut self) -> Stamp {
        // Seul le feuillage relié au bois par ses faces reste : aucune touffe ne flotte en l'air.
        let mut keep = std::collections::BTreeSet::new(); let mut q: Vec<Key> = self.wood.keys().copied().collect();
        while let Some(p) = q.pop() { for d in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] { let n = (p.0 + d.0, p.1 + d.1, p.2 + d.2); if self.leaf.contains_key(&n) && !self.wood.contains_key(&n) && keep.insert(n) { q.push(n); } } }
        self.leaf.retain(|k, _| keep.contains(k));
        let mut data = Vec::with_capacity(self.leaf.len() + self.wood.len() + self.extra.len());
        for (k, id) in &self.leaf { if !self.wood.contains_key(k) { data.push([k.0, k.1, k.2, *id as i32]); } }
        for (k, id) in &self.wood { data.push([k.0, k.1, k.2, *id as i32]); }
        data.extend_from_slice(&self.extra);
        Stamp { data, force: false, ground: false }
    }
}
#[inline] fn at_frac(n: usize, t: f64) -> usize { (n as f64 * t).floor() as usize }

/// Un jeune chêne, tel qu'un plant devient au bout de quelques jours : ses blocs, absolus.
pub(crate) fn young_oak(x: i32, y: i32, z: i32, seed: u32) -> Vec<[i32; 4]> { let mut r = Rng::new(seed); grow_oak(x as f64 + 0.5, y as f64, z as f64 + 0.5, &mut r, 0.15).data }
fn grow_oak(x: f64, y: f64, z: f64, r: &mut Rng, age: f64) -> Stamp {
    let mut g = Grower::default(); let (log, lf) = (B::OAK_LOG, B::OAK_LEAVES);
    let rad = lerp(0.75, 2.3, age); let hh = lerp(5.5, 14.0, age);
    let lean = [r.range(-0.1, 0.1), 1.0, r.range(-0.1, 0.1)];
    let trunk = g.limb(&[x, y - 1.0, z], lean, hh, rad, rad * 0.72, log, r, 0.05, 0.03);
    let roots = 3 + (age * 3.0).floor() as i32;
    for i in 0..roots {
        let a = (i as f64 / roots as f64) * 6.283 + r.range(-0.3, 0.3);
        g.limb(&[x + cos(a) * rad * 0.6, y + rad * 0.9, z + sin(a) * rad * 0.6], [cos(a), -0.45, sin(a)], rad * 2.0 + 2.5, rad * 0.42, 0.42, log, r, 0.14, -0.01);
    }
    let top = trunk[trunk.len() - 1]; let arms = 3 + (age * 3.0).floor() as i32;
    for i in 0..arms {
        let a = (i as f64 / arms as f64) * 6.283 + r.range(-0.4, 0.4); let t = r.range(0.68, 0.98); let at = trunk[at_frac(trunk.len(), t)];
        let ll = lerp(2.5, 8.5, age) * r.range(0.8, 1.15);
        let d = [cos(a), r.range(0.3, 0.7), sin(a)];
        let pts = g.limb(&at, d, ll, rad * 0.55, 0.65, log, r, 0.14, 0.03);
        let tip = pts[pts.len() - 1];
        let rx = lerp(2.3, 3.9, age) * r.range(0.85, 1.15);
        g.blob(tip[0], tip[1] + 1.5, tip[2], rx, lerp(1.9, 3.0, age), lf, r);
        let mut b = 0.0;
        while b < 2.0 + age * 2.0 {
            let t = r.range(0.45, 0.95); let q = pts[at_frac(pts.len(), t)];
            let a2 = a + r.range(-1.2, 1.2);
            let d2 = [cos(a2), r.range(0.0, 0.5), sin(a2)];
            let pts2 = g.limb(&q, d2, ll * 0.5, 0.75, 0.4, log, r, 0.2, 0.04);
            let t2 = pts2[pts2.len() - 1];
            let rx2 = lerp(1.9, 3.1, age) * r.range(0.8, 1.1);
            g.blob(t2[0], t2[1] + 1.0, t2[2], rx2, lerp(1.7, 2.5, age), lf, r);
            b += 1.0;
        }
    }
    g.blob(top[0], top[1] + 3.0, top[2], lerp(2.8, 4.8, age), lerp(2.3, 3.4, age), lf, r);
    // Polypores : du cœur du tronc jusqu'à la première case libre, donc toujours collés à l'écorce.
    let fungi = (age * 5.0).floor() as i32 + if r.next() < 0.5 { 1 } else { 0 };
    const DIR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for _ in 0..fungi {
        let t = r.range(0.08, 0.5); let q = trunk[at_frac(trunk.len(), t)]; let (dx, dz) = DIR[r.int(0, 3) as usize]; let yy = ri(q[1]);
        let (mut cx, mut cz, mut steps) = (ri(q[0]), ri(q[2]), 0);
        if !g.wood.contains_key(&(cx, yy, cz)) { continue; }
        while g.wood.contains_key(&(cx, yy, cz)) && steps < 12 { steps += 1; cx += dx; cz += dz; }
        g.extra.push([cx, yy, cz, B::SHELF_FUNGUS as i32]);
    }
    g.finish()
}
/// Épicéa : un tronc droit et des étages de branches qui s'élargissent vers le bas, enneigés sur le dessus.
fn grow_spruce(x: f64, y: f64, z: f64, r: &mut Rng, age: f64, snowy: bool) -> Stamp {
    let mut g = Grower::default(); let hh = lerp(7.0, 18.0, age); let rad = lerp(0.45, 1.0, age);
    let trunk = g.limb(&[x, y - 1.0, z], [r.range(-0.03, 0.03), 1.0, r.range(-0.03, 0.03)], hh, rad, 0.4, B::SPRUCE_LOG, r, 0.02, 0.0);
    let top = trunk[trunk.len() - 1]; let base = y + hh * 0.22; let ytop = top[1] + 2.0; let wide = lerp(2.4, 5.2, age); let tier = 2.0 + (age * 2.0).floor();
    let mut ly = base.floor();
    while ly <= ytop {
        let t = ((ytop - ly) / (ytop - base)).clamp(0.0, 1.0); let fr = ((ly - base) % tier) / tier; let rr = (0.55 + t * wide) * (1.0 - 0.38 * fr);
        let q = trunk[((ly - y + 1.0).max(0.0) as usize).min(trunk.len() - 1)]; let (cx, cz) = (round(q[0]) as i32, round(q[2]) as i32); let n = rr.ceil() as i32;
        for dz in -n..=n { for dx in -n..=n { let d = hypot2(dx as f64, dz as f64) + 0.5 * r.next(); if d <= rr { g.leaf.insert((cx + dx, ly as i32, cz + dz), B::SPRUCE_LEAVES); } } }
        ly += 1.0;
    }
    let (tx, tz) = (round(top[0]) as i32, round(top[2]) as i32); for k in 0..2 { g.leaf.insert((tx, ytop as i32 + 1 + k, tz), B::SPRUCE_LEAVES); }
    if snowy { let keys: Vec<Key> = g.leaf.keys().copied().collect(); for k in keys { let up = (k.0, k.1 + 1, k.2); if !g.leaf.contains_key(&up) && !g.wood.contains_key(&up) { g.leaf.insert(k, B::SPRUCE_LEAVES_SNOW); } } }
    g.finish()
}
/// Arbre mort de la steppe : un tronc tordu et gris, quelques branches nues qui se tendent vers le ciel.
fn grow_dead(x: f64, y: f64, z: f64, r: &mut Rng, age: f64) -> Stamp {
    let mut g = Grower::default(); let hh = lerp(4.0, 9.0, age); let rad = lerp(0.42, 0.9, age);
    let trunk = g.limb(&[x, y - 1.0, z], [r.range(-0.25, 0.25), 1.0, r.range(-0.25, 0.25)], hh, rad, 0.42, B::DEAD_LOG, r, 0.16, 0.02);
    let arms = 2 + (age * 3.0).floor() as i32 + r.int(0, 1);
    for i in 0..arms {
        let a = (i as f64 / arms as f64) * 6.283 + r.range(-0.6, 0.6); let at = trunk[at_frac(trunk.len(), r.range(0.45, 0.95)).min(trunk.len() - 1)];
        let pts = g.limb(&at, [cos(a), r.range(0.35, 0.9), sin(a)], lerp(2.0, 5.0, age) * r.range(0.7, 1.2), 0.42, 0.42, B::DEAD_LOG, r, 0.3, 0.06);
        if r.next() < 0.6 { let q = pts[at_frac(pts.len(), r.range(0.4, 0.8)).min(pts.len() - 1)]; let a2 = a + r.range(-1.3, 1.3); g.limb(&q, [cos(a2), r.range(0.5, 1.0), sin(a2)], r.range(1.5, 3.0), 0.42, 0.42, B::DEAD_LOG, r, 0.3, 0.05); }
    }
    g.finish()
}
/// Sapin mort : un fût droit et gris, des chicots de branches courtes, la cime cassée.
fn grow_dead_fir(x: f64, y: f64, z: f64, r: &mut Rng, age: f64) -> Stamp {
    let mut g = Grower::default(); let hh = lerp(6.0, 14.0, age) * r.range(0.6, 1.0);
    let trunk = g.limb(&[x, y - 1.0, z], [r.range(-0.04, 0.04), 1.0, r.range(-0.04, 0.04)], hh, lerp(0.45, 0.8, age), 0.42, B::DEAD_LOG, r, 0.02, 0.0);
    let mut k = 3usize; while k + 1 < trunk.len() { let q = trunk[k]; let a = r.range(0.0, 6.283); if r.next() < 0.75 { g.limb(&q, [cos(a), r.range(-0.2, 0.15), sin(a)], r.range(1.0, 2.6) * (1.0 - k as f64 / trunk.len() as f64 * 0.6), 0.42, 0.42, B::DEAD_LOG, r, 0.1, 0.0); } k += r.int(1, 2) as usize; }
    g.finish()
}
/// Souche : un court morceau de tronc coupé net.
fn stump(x: f64, y: f64, z: f64, r: &mut Rng, id: Id) -> Stamp {
    let mut g = Grower::default(); let h = r.range(0.5, 2.0); g.limb(&[x, y - 1.0, z], [0.0, 1.0, 0.0], h, r.range(0.42, 0.95), 0.42, id, r, 0.0, 0.0); g.finish()
}
/// Acacia : un tronc penché qui se divise en bras obliques, chacun portant une ombrelle de feuillage plate et large.
fn grow_acacia(x: f64, y: f64, z: f64, r: &mut Rng, age: f64) -> Stamp {
    let mut g = Grower::default(); let (log, lf) = (B::ACACIA_LOG, B::ACACIA_LEAVES); let lean = r.range(0.0, 6.283); let tilt = r.range(0.1, 0.35);
    let trunk = g.limb(&[x, y - 1.0, z], [cos(lean) * tilt, 1.0, sin(lean) * tilt], lerp(3.0, 5.5, age), lerp(0.5, 0.9, age), 0.45, log, r, 0.06, 0.0);
    let top = trunk[trunk.len() - 1]; let arms = 2 + r.int(0, 2); let mut tips = vec![];
    for i in 0..arms {
        let a = lean + (i as f64 / arms as f64) * 6.283 + r.range(-0.5, 0.5); let pts = g.limb(&top, [cos(a), r.range(0.6, 1.0), sin(a)], lerp(2.5, 5.0, age) * r.range(0.8, 1.2), 0.45, 0.42, log, r, 0.12, 0.0);
        tips.push(pts[pts.len() - 1]);
    }
    let canopy = tips.iter().fold(f64::MIN, |m, t| m.max(t[1])).round();
    for t in &tips {
        let rad = lerp(2.0, 3.4, age) * r.range(0.85, 1.15); let (cx, cz) = (round(t[0]) as i32, round(t[2]) as i32); let n = rad.ceil() as i32; let cy = canopy as i32 + if r.next() < 0.3 { 1 } else { 0 };
        // Une ombrelle : une nappe pleine, une nappe plus étroite au-dessus, des pointes qui pendent au bord.
        for dz in -n..=n { for dx in -n..=n { let d = hypot2(dx as f64, dz as f64) + 0.6 * r.next(); if d <= rad { g.leaf.insert((cx + dx, cy, cz + dz), lf); if d <= rad * 0.6 { g.leaf.insert((cx + dx, cy + 1, cz + dz), lf); } if d > rad - 1.0 && r.next() < 0.18 { g.leaf.insert((cx + dx, cy - 1, cz + dz), lf); } } } }
        let (tx, ty, tz) = (t[0], t[1], t[2]); let mut yy = ty; while yy < cy as f64 { g.wood.entry((round(tx) as i32, round(yy) as i32, round(tz) as i32)).or_insert(B::ACACIA_LOG); yy += 1.0; }
    }
    g.finish()
}
/// Cactus : un fût côtelé, et pour les grands deux ou trois bras qui partent de côté puis se redressent.
fn grow_cactus(x: f64, y: f64, z: f64, r: &mut Rng) -> Stamp {
    let (cx, cz, y0) = (ri(x), ri(z), y as i32 + 1); let mut data = Vec::new(); let big = r.next() < 0.6; let h = if big { r.int(4, 7) } else { r.int(1, 2) };
    for k in 0..h { data.push([cx, y0 + k, cz, B::CACTUS as i32]); }
    if big { let mut used = vec![]; for _ in 0..r.int(1, 3) { let d = [(1, 0), (-1, 0), (0, 1), (0, -1)][r.int(0, 3) as usize]; if used.contains(&d) { continue; } used.push(d); let at = r.int(2, (h - 2).max(2)); let out = if r.next() < 0.75 { 2 } else { 1 }; /* un bras s'écarte en général d'un bloc avant de remonter */
        for k in 1..=out { data.push([cx + d.0 * k, y0 + at, cz + d.1 * k, B::CACTUS as i32]); } for k in 1..=r.int(1, 3).min(h - at) { data.push([cx + d.0 * out, y0 + at + k, cz + d.1 * out, B::CACTUS as i32]); } } }
    Stamp { data, force: false, ground: false }
}
/// Un palmier tout fait (pour les oasis des villages) : ses blocs, en coordonnées du monde, le pied en (x, y, z).
pub(crate) fn palm_blocks(x: f64, y: f64, z: f64, seed: u32, age: f64) -> Vec<[i32; 4]> { let mut r = Rng::new(seed); grow_palm(x, y, z, &mut r, age).data }
/// Palmier : un stipe fin qui s'incline et se courbe, couronné de longues palmes qui retombent en étoile.
fn grow_palm(x: f64, y: f64, z: f64, r: &mut Rng, age: f64) -> Stamp {
    let mut g = Grower::default(); let a = r.range(0.0, 6.283); let lean = r.range(0.15, 0.4);
    let trunk = g.limb(&[x, y - 1.0, z], [cos(a) * lean, 1.0, sin(a) * lean], lerp(5.0, 10.0, age), 0.45, 0.42, B::PALM_LOG, r, 0.03, -0.02);
    let top = trunk[trunk.len() - 1]; let (tx, ty, tz) = (round(top[0]) as i32, round(top[1]) as i32 + 1, round(top[2]) as i32); g.leaf.insert((tx, ty, tz), B::PALM_LEAVES); g.leaf.insert((tx, ty - 1, tz), B::PALM_LEAVES);
    let n = r.int(6, 8); let spin = r.range(0.0, 6.283);
    for i in 0..n {
        let b = spin + i as f64 / n as f64 * 6.283 + r.range(-0.2, 0.2); let len = lerp(3.0, 5.0, age) * r.range(0.85, 1.15); let mut prev = (tx, ty, tz);
        let mut s = 0.5; while s <= len { let (fx, fz) = (tx as f64 + cos(b) * s, tz as f64 + sin(b) * s); let fy = ty as f64 + 0.6 * s - 0.28 * s * s;
            let cur = (round(fx) as i32, round(fy) as i32, round(fz) as i32); let mut q = prev; while q != cur { if q.1 != cur.1 { q.1 += (cur.1 - q.1).signum(); } else if q.0 != cur.0 { q.0 += (cur.0 - q.0).signum(); } else { q.2 += (cur.2 - q.2).signum(); } g.leaf.insert(q, B::PALM_LEAVES); } prev = cur; s += 0.5; }
    }
    g.finish()
}
fn grow_birch(x: f64, y: f64, z: f64, r: &mut Rng, age: f64) -> Stamp {
    let mut g = Grower::default(); let (log, lf) = (B::BIRCH_LOG, B::BIRCH_LEAVES);
    let hh = lerp(6.0, 15.0, age); let rad = lerp(0.45, 1.0, age);
    let d = [r.range(-0.06, 0.06), 1.0, r.range(-0.06, 0.06)];
    let trunk = g.limb(&[x, y - 1.0, z], d, hh, rad, 0.42, log, r, 0.05, 0.02);
    let n = 5 + (age * 5.0).floor() as i32;
    for _ in 0..n {
        let t = r.range(0.48, 0.98); let p = trunk[at_frac(trunk.len(), t)]; let a = r.range(0.0, 6.283);
        let ll = lerp(1.5, 4.5, 1.0 - t * 0.7) * lerp(0.7, 1.1, age);
        let pts = g.limb(&p, [cos(a), 0.55, sin(a)], ll, 0.45, 0.4, log, r, 0.15, 0.02);
        let tip = pts[pts.len() - 1];
        let (rx, ry) = (r.range(1.6, 2.6), r.range(1.5, 2.3));
        g.blob(tip[0], tip[1] + 0.5, tip[2], rx, ry, lf, r);
    }
    let top = trunk[trunk.len() - 1];
    g.blob(top[0], top[1] + 1.0, top[2], 2.2, 2.6, lf, r);
    g.finish()
}
fn grow_beech(x: f64, y: f64, z: f64, r: &mut Rng, age: f64) -> Stamp {
    let mut g = Grower::default(); let (log, lf) = (B::BEECH_LOG, B::BEECH_LEAVES);
    let hh = lerp(6.5, 16.0, age); let rad = lerp(0.6, 1.5, age);
    let d = [r.range(-0.05, 0.05), 1.0, r.range(-0.05, 0.05)];
    let trunk = g.limb(&[x, y - 1.0, z], d, hh, rad, 0.7, log, r, 0.04, 0.02);
    let n = 5 + (age * 4.0).floor() as i32;
    for i in 0..n {
        let t = r.range(0.55, 1.0); let p = trunk[(trunk.len() - 1).min(at_frac(trunk.len(), t))]; let a = (i as f64 / n as f64) * 6.283 + r.range(-0.5, 0.5);
        let ll = lerp(2.2, 6.5, age) * r.range(0.7, 1.1);
        let pts = g.limb(&p, [cos(a), 0.65, sin(a)], ll, rad * 0.45, 0.45, log, r, 0.1, 0.04);
        let tip = pts[pts.len() - 1];
        g.blob(tip[0], tip[1] + 1.0, tip[2], lerp(2.4, 3.8, age), lerp(2.0, 3.0, age), lf, r);
    }
    g.finish()
}

/// La galerie d'un monde plat : tous les bâtiments des villages, alignés devant le point d'arrivée, la façade tournée
/// vers lui, pour les visiter, les modifier et les retravailler. Première rangée : les douze bâtiments médiévaux et un
/// chantier ; deuxième rangée : les variantes de la maison de villageois et un puits. Une allée pavée les longe.
impl WorldGen {
    pub fn gallery(&self) -> &Vec<(i32, i32, i32, Id)> { &self.gallery_all().0 }
    /// Les bâtiments de la galerie : patron, variante, terrain et sol (pour `/exporter`).
    pub fn exhibits(&self) -> &Vec<Exhibit> { &self.gallery_all().1 }
    fn gallery_all(&self) -> &(Vec<(i32, i32, i32, Id)>, Vec<Exhibit>) {
        self.gallery.get_or_init(|| { let mut shown = Vec::new();
            use crate::edifice::{raise, Arch, Cond, Spec}; let mut k = crate::batisse::Work::default(); let y0 = FLAT_Y;
            let first: Vec<(Arch, u8, Option<&'static str>, Cond)> = vec![(Arch::House, 0, None, Cond::Kept), (Arch::Forge, 0, Some("forgeron"), Cond::Kept), (Arch::Inn, 0, None, Cond::Kept), (Arch::Mill, 0, None, Cond::Kept),
                (Arch::Tannery, 0, Some("tanneur"), Cond::Kept), (Arch::Chapel, 0, None, Cond::Kept), (Arch::TownHall, 0, None, Cond::Kept), (Arch::Hall, 0, None, Cond::Kept), (Arch::Woodshop, 0, Some("maitre_menuisier"), Cond::Kept),
                (Arch::Farm, 0, None, Cond::Kept), (Arch::Fold, 0, None, Cond::Kept), (Arch::Stable, 0, None, Cond::Kept), (Arch::House, 0, None, Cond::Building)];
            let second: Vec<(Arch, u8, Option<&'static str>, Cond)> = (0..8).map(|v| (Arch::House, v, None, if v % 4 == 3 { Cond::Old } else { Cond::Kept })).collect();
            for (z0, list) in [(12, first), (44, second)] { let mut cursor = 4;
                for (arch, var, craft, cond) in list { let sp = Spec::new(arch, var, 0.4, if var % 2 == 1 { 0.8 } else { 0.4 }, craft, cond); let e = sp.extent();
                    let lot = crate::batisse::Lot { o: (cursor - e[0], z0 - e[1]), u: (1, 0), w: (0, 1) }; let _ = raise(&mut k, lot, &sp, y0);
                    if let (Some(kind), Cond::Kept | Cond::Old) = (arch.patron(), cond) { shown.push(Exhibit { kind, var, lot, y0, ext: e }); } cursor += e[2] - e[0] + 1 + 5; }
                for x in 0..cursor { for dz in [-3, -2] { k.put([x, y0, z0 + dz], B::COBBLESTONE); } } // l'allée
            }
            crate::batisse::well(&mut k, [-6, y0, 46], crate::blocks::by_name("roof_tiles").unwrap_or(B::COBBLESTONE));
            (k.blocks, shown)
        })
    }
}
