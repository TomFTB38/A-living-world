//! Son : mélangeur logiciel, banque de prises, bruitages et musique générative. Aucune dépendance ;
//! la sortie vers la carte son vit dans le programme, ce module se teste en rendant des échantillons.
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
pub use crate::sounds_data::{SOUNDS, TOOLS};

#[derive(Clone, Copy, Debug)] pub struct L { pub set: &'static str, pub rate: f32, pub vol: f32, pub lp: f32, pub at: f32 }
const fn l(set: &'static str, rate: f32, vol: f32) -> L { L { set, rate, vol, lp: 0.0, at: 0.0 } }
#[derive(Clone, Copy, Debug)] pub struct Mat { pub m: &'static str, pub step: &'static [L], pub hit: &'static [L], pub brk: &'static [L], pub put: &'static [L] }
pub fn sound_of(name: &str) -> &'static Mat {
    let name = name.strip_suffix("_c").unwrap_or(name); let owned; let name = if let Some(sp) = name.strip_suffix("_branch").or(name.strip_suffix("_hollow")).or(name.strip_suffix("_hollow_x")).or(name.strip_suffix("_hollow_z")) { owned = format!("{sp}_log"); owned.as_str() } else { name }; let n = name.strip_suffix("_x").or(name.strip_suffix("_y")).or(name.strip_suffix("_z")).unwrap_or(name);
    let n = if n.starts_with("water") { "water" } else { n.strip_suffix("_deep").unwrap_or(n) };
    if n == "snow" || n.starts_with("snow_layer") { return &SNOW; }
    let n = match n { "frost_grass" | "feather_grass" | "sagebrush" | "dead_bush" | "blueberry" | "rowan" | "fern_dry" | "blueberry_picked" | "rowan_picked" | "twigs" => "tall_grass", "pebbles" => "gravel", "dead_log" | "acacia_log" | "campfire" => "oak_log", "workbench" | "leather" => "planks", "acacia_leaves" => "oak_leaves", "birch_leaves_gold" => "birch_leaves", "lichen_stone" | "bone" | "sandstone" | "red_sandstone" => "stone", "cactus" | "palm_leaves" => "oak_leaves", "palm_log" => "oak_log", "steppe_grass" | "moor_grass" => "grass", "heather" | "cotton_grass" => "tall_grass", "ice" | "icicle" => "stone", "spruce_log" => "oak_log", "spruce_leaves" | "spruce_leaves_snow" => "oak_leaves", _ => n };
    let get = |k: &str| SOUNDS.iter().find(|s| s.0 == k).map(|s| &s.1);
    get(n).or_else(|| get(family(n))).unwrap_or_else(|| get("dirt").unwrap())
}
/// La famille sonore d'un bloc sans son propre jeu de sons : selon sa matière (une dalle, un escalier sonnent comme leur bloc),
/// son nom, puis sa catégorie. Le bâti et le mobilier ne retombent plus sur le bruit de la terre.
fn family(n: &str) -> &'static str {
    if n == "flint" { return "granite"; }
    let Some(id) = crate::blocks::by_name(n) else { return "dirt" };
    if crate::shapes::info(id).is_some_and(|i| i.kind != crate::shapes::Kind::Turn) { let m = crate::shapes::material(id); if m != id { let mn = crate::blocks::BLOCKS[m as usize].name; if SOUNDS.iter().any(|s| s.0 == mn) { return SOUNDS.iter().find(|s| s.0 == mn).map(|s| s.0).unwrap_or("dirt"); } let f = family(mn); if f != "dirt" { return f; } } }
    let has = |k: &[&str]| k.iter().any(|w| n.contains(w));
    if has(&["glass", "window", "bottles"]) { return "glass"; }
    if has(&["iron", "anvil", "lantern", "cauldron", "bars", "copper", "chandelier", "candelabra", "bucket", "brazier", "sconce", "steel"]) { return "metal"; }
    if has(&["wool", "carpet", "curtain", "banner", "bed", "sack", "painting", "loom"]) { return "cloth"; }
    if has(&["thatch", "hay", "straw", "wattle", "beehive"]) { return "straw"; }
    if has(&["brick", "terracotta", "roof_tiles", "clay", "amphora", "flower_pot", "potted"]) { return "brick"; }
    if has(&["marble", "polished", "ashlar", "setts", "chiseled", "checker"]) { return "flagstone"; }
    if has(&["slate"]) { return "limestone"; }
    if has(&["_log", "log_pile"]) { return "oak_log"; }
    if has(&["leaves"]) { return "oak_leaves"; }
    if has(&["chair", "bench", "table", "stool", "cupboard", "shelf", "rack", "crate", "barrel", "chest", "door", "trapdoor", "shutter", "throne", "signpost", "mason", "workbench", "spinning", "books", "bookshelf"]) { return "furniture"; }
    match crate::blocks::BLOCKS[id as usize].cat { "wood" => "planks", "rock" => "stone", "foliage" => "oak_leaves", "light" => "metal", _ => "dirt" }
}
/// Neige : un crissement feutré, grave, avec le grain fin des cristaux qui s'écrasent.
static SNOW: Mat = Mat { m: "earth",
    step: &[L { set: "crumble", rate: 1.5, vol: 0.3, lp: 4500.0, at: 0.0 }, L { set: "sand", rate: 0.62, vol: 0.34, lp: 2200.0, at: 0.0 }, L { set: "gravel", rate: 1.45, vol: 0.07, lp: 3200.0, at: 0.02 }],
    hit: &[L { set: "sand", rate: 0.7, vol: 0.45, lp: 2600.0, at: 0.0 }, L { set: "crumble", rate: 1.3, vol: 0.2, lp: 4000.0, at: 0.0 }],
    brk: &[L { set: "sand", rate: 0.66, vol: 0.6, lp: 2400.0, at: 0.0 }, L { set: "crumble", rate: 1.2, vol: 0.3, lp: 4000.0, at: 0.0 }],
    put: &[L { set: "sand", rate: 0.7, vol: 0.5, lp: 2400.0, at: 0.0 }] };
fn round_lp(set: &str) -> f32 { match set { "leaf" => 4200.0, "crumble" => 6000.0, "gravel" => 5200.0, "sand" => 7000.0, _ => 0.0 } }

/// L'allure d'un pas.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Allure { Marche = 0, Course = 1, Accroupi = 2 }
/// La matière sonore d'un bloc (une des 83 de l'inventaire des sons), « » si le bloc est inconnu.
pub fn matiere(name: &str) -> &'static str { let t = &crate::matieres_data::BLOCS; t.binary_search_by(|p| p.0.cmp(name)).map_or("", |i| crate::matieres_data::MATIERES[t[i].1 as usize]) }
/// Les gestes qu'une matière peut avoir : 0 marche, 1 course, 2 accroupi, 3 réception, 4 coup, 5 casse, 6 pose, 7 traversée (feuillage, herbes).
pub const GESTES: [&str; 8] = ["step_walk", "step_run", "step_crouch", "land", "hit", "break", "place", "through"];
/// Le jeu de sons de la refonte pour une matière et un geste, s'il est dans la banque (la liste est écrite avec la banque) ;
/// None sinon : l'ancien son reste.
/// Un jeu de sons de la banque par son nom (créatures, combat…), None s'il n'y est pas.
pub fn son(nom: &str) -> Option<&'static str> { let t = &crate::banque_sets::SONS; t.binary_search(&nom).ok().map(|i| t[i]) }
/// La classe d'une arme pour son souffle : légère (couteau, faucille), moyenne (épée), lourde (hache, marteau, pioche, pelle, houe), lance ; à mains nues sinon.
pub fn classe_arme(kind: &str) -> &'static str { match kind { "couteau" | "faucille" => "leger", "epee" => "moyen", "lance" => "lance", "hache" | "marteau" | "pioche" | "pelle" | "houe" => "lourd", _ => "main" } }
/// Une arme qui tranche ou perce (sinon elle assomme).
/// Ce qu'un habit ou une armure fait comme bruit : plaques, mailles, chitine, cuir, fourrure, tissu, éther.
pub fn armure_classe(item: &str) -> &'static str {
    let metal = ["iron_", "steel_", "copper_", "bronze_"].iter().any(|p| item.starts_with(p));
    if metal { if item.ends_with("chestplate") || item.ends_with("leggings") { "plaques" } else { "mailles" } }
    else if item.starts_with("chitin") { "chitine" } else if item.starts_with("leather") || item == "backpack" { "cuir" }
    else if item.contains("fur") { "fourrure" } else if item.starts_with("ether") { "ether" } else { "tissu" }
}
/// La couche d'outil : la tête de l'outil au contact (pioche, hache, pelle, marteau ; pierre, bronze, fer, éther), sans la matière frappée.
pub fn couche_outil(kind: &str, mat: &str) -> Option<&'static str> {
    let k = match kind { "pioche" | "hache" | "pelle" | "marteau" => kind, "houe" => "pelle", _ => return None };
    let m = match mat { "pierre" | "silex" => "pierre", "cuivre" | "bronze" => "bronze", "fer" | "acier" | "maitre" => "fer", "ether" => "ether", _ => return None };
    son(&format!("outil_{k}_{m}"))
}
pub fn tranchant(kind: &str) -> bool { matches!(kind, "couteau" | "faucille" | "epee" | "hache" | "lance") }
pub fn jeu(m: &str, e: usize) -> Option<&'static str> {
    let key = format!("mat_{m}_{}", GESTES.get(e)?); let t = &crate::banque_sets::JEUX;
    t.binary_search(&key.as_str()).ok().map(|i| t[i])
}
pub struct Clip { pub pcm: Vec<f32>, pub ch: usize }
/// IMA ADPCM (4 bits par échantillon, mono) : les sons de la refonte sont rangés ainsi, quatre fois plus petits que le PCM 16 bits.
/// Blocs de 2048 échantillons : prédicteur i16, index, un octet nul, puis deux échantillons par octet (bits bas d'abord).
/// Rend les échantillons et le nombre d'octets lus.
pub fn adpcm(b: &[u8], len: usize) -> Option<(Vec<f32>, usize)> {
    const STEP: [i32; 89] = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];
    const IDX: [i32; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];
    let (mut out, mut p) = (Vec::with_capacity(len), 0usize);
    while out.len() < len {
        let m = (len - out.len()).min(2048);
        let h = b.get(p..p + 4)?; let mut pred = i16::from_le_bytes([h[0], h[1]]) as i32; let mut index = (h[2] as i32).min(88); p += 4;
        let data = b.get(p..p + m.div_ceil(2))?; p += m.div_ceil(2);
        for i in 0..m {
            let code = if i & 1 == 0 { data[i / 2] & 15 } else { data[i / 2] >> 4 } as i32;
            let step = STEP[index as usize]; let mut d = step >> 3;
            if code & 4 != 0 { d += step; } if code & 2 != 0 { d += step >> 1; } if code & 1 != 0 { d += step >> 2; }
            pred = (if code & 8 != 0 { pred - d } else { pred + d }).clamp(-32768, 32767);
            index = (index + IDX[code as usize]).clamp(0, 88);
            out.push(pred as f32 / 32768.0);
        }
    }
    Some((out, p))
}
#[derive(Default)] pub struct Bank { sets: HashMap<String, Vec<Arc<Clip>>>, loops: HashMap<String, Arc<Clip>> }
pub const BANK_RATE: f32 = 32000.0;
impl Bank {
    pub fn parse(b: &[u8]) -> Option<Bank> {
        if b.get(..4)? != b"ALWB" { return None; }
        let (mut p, mut o) = (4, Bank::default());
        while p < b.len() {
            let n = b[p] as usize; let name = std::str::from_utf8(b.get(p + 1..p + 1 + n)?).ok()?.to_string(); p += 1 + n;
            let (ch, fl) = (b[p] as usize, b[p + 1]); let lp = fl & 1 != 0; let len = u32::from_le_bytes(b.get(p + 2..p + 6)?.try_into().ok()?) as usize; p += 6;
            let pcm: Vec<f32> = if fl & 2 != 0 { let (v, used) = adpcm(b.get(p..)?, len)?; p += used; v }
                else { let v = b.get(p..p + len * 2)?.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect(); p += len * 2; v };
            let clip = Arc::new(Clip { pcm, ch });
            if lp { o.loops.insert(name[5..].to_string(), clip); } else { let (s, _) = name.rsplit_once('_')?; o.sets.entry(s.to_string()).or_default().push(clip); }
        }
        Some(o)
    }
    pub fn set_count(&self) -> usize { self.sets.len() }
    pub fn has(&self, s: &str) -> bool { self.sets.contains_key(s) }
    pub fn has_loop(&self, s: &str) -> bool { self.loops.contains_key(s) }
    /// La crête la plus faible des fichiers d'un jeu (0 : un fichier muet, ou pas de jeu) : pour les tests.
    pub fn quietest(&self, s: &str) -> f32 { self.sets.get(s).map_or(0.0, |v| v.iter().map(|c| c.pcm.iter().fold(0f32, |m, x| m.max(x.abs()))).fold(f32::MAX, f32::min)) }
    pub fn count(&self, s: &str) -> usize { self.sets.get(s).map_or(0, |v| v.len()) }
}
#[derive(Clone, Copy, Default)] pub struct Rnd(pub u32);
impl Rnd { fn next(&mut self) -> f32 { let mut x = self.0.max(1); x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; (x >> 8) as f32 / 16777216.0 } fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.next() } fn pick(&mut self, n: usize) -> usize { (self.next() * n as f32) as usize % n } }

/// Filtre passe-bas à un pôle : aucun grésillement ajouté, coût négligeable.
#[derive(Clone, Copy, Default)] struct Lp { a: f32, z: f32 }
impl Lp { fn new(f: f32, sr: f32) -> Self { Lp { a: if f <= 0.0 { 1.0 } else { 1.0 - (-TAU * f / sr).exp() }, z: 0.0 } } #[inline] fn run(&mut self, x: f32) -> f32 { self.z += self.a * (x - self.z); self.z } }
enum Voice {
    Clip { c: Arc<Clip>, pos: f32, inc: f32, g: [f32; 2], lp: Lp, wait: u32 },
    Tone { ph: f32, f0: f32, k: f32, t: f32, dur: f32, a: f32, vol: f32, g: [f32; 2], wait: u32, saw: bool, lp: Lp, music: bool, group: u32 },
    /** un instrument de la musique (`musique::Synth`) */ Synth(Box<crate::musique::Synth>),
}
/// Bandes en boucle : vent, pluie, ruisseau, chute.
/// Une boucle mono « large » est lue en deux points éloignés (gauche, droite) : un champ stéréo sans fichier stéréo.
struct Bed { c: Option<Arc<Clip>>, pos: f32, gain: f32, want: f32, pan: f32, tau: f32, lp: Lp, large: bool }
struct Comb { b: Vec<f32>, i: usize, fb: f32, z: f32, d: f32 }
impl Comb { fn new(n: usize, fb: f32, d: f32) -> Self { Comb { b: vec![0.0; n], i: 0, fb, z: 0.0, d } } #[inline] fn run(&mut self, x: f32) -> f32 { let o = self.b[self.i]; self.z = o * (1.0 - self.d) + self.z * self.d; self.b[self.i] = x + self.z * self.fb; self.i = (self.i + 1) % self.b.len(); o } }
struct All { b: Vec<f32>, i: usize } impl All { fn new(n: usize) -> Self { All { b: vec![0.0; n], i: 0 } } #[inline] fn run(&mut self, x: f32) -> f32 { let o = self.b[self.i]; let y = o - 0.5 * x; self.b[self.i] = x + 0.5 * o; self.i = (self.i + 1) % self.b.len(); y } }
/// Réverbération de Schroeder : donne de l'espace sans fichier de salle.
struct Reverb { c: Vec<Comb>, a: Vec<All> }
impl Reverb {
    fn new(sr: f32, k: f32, fb: f32, st: usize) -> Self { let s = |m: f32| ((m * k * sr / 1000.0) as usize + st).max(8); Reverb { c: [29.7, 37.1, 41.1, 43.7].iter().map(|m| Comb::new(s(*m), fb, 0.3)).collect(), a: [5.0, 1.7].iter().map(|m| All::new(s(*m))).collect() } }
    #[inline] fn run(&mut self, x: f32) -> f32 { let mut o = 0.0; for c in &mut self.c { o += c.run(x); } o *= 0.25; for a in &mut self.a { o = a.run(o); } o }
}
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Mood { Calme, Nuit, Construction, Suspense, Danger, /** l'histoire : scènes, carnet */ Legende, /** le combat du cœur de la ruine (l'Écho du Néant) */ Ombre, /** la fin et le générique */ Fin, /** Aethéria, la cité au-dessus des nuages */ Celeste }
/// La situation du joueur décide de l'humeur. Le danger est réservé aux vraies menaces (des coups reçus) ; la faim et la
/// soif ne changent pas la musique.
#[derive(Clone, Copy, Default)] pub struct Situation { pub hurt: bool, pub enemy: bool, pub food: f64, pub water: f64, pub underground: bool, pub submerged: bool, pub building: bool, pub night: bool, pub rain: bool, pub aetheria: bool }
/// L'intensité du combat, de 0 à 1 : un ennemi seul et la vie pleine, c'est la tension ; à trois, ou devant un patron, ou la
/// vie basse, la musique donne tout. Un coup reçu à l'instant la relance.
pub fn intensite_combat(assaillants: usize, patron: bool, vie: f64, depuis_coup: f64) -> f32 {
    let n = (assaillants as f32 * 0.28).min(0.85); let p = if patron { 0.75 } else { 0.0 }; let v = (((0.5 - vie) / 0.35).clamp(0.0, 1.0) * 0.45) as f32; let c = if depuis_coup < 4.0 { 0.25 } else { 0.0 };
    (n.max(p) + v + c).min(1.0)
}
pub fn pick_mood(s: Situation) -> Mood {
    if s.hurt || s.enemy { Mood::Danger } else if s.underground || s.submerged { Mood::Suspense } else if s.building { Mood::Construction } else if s.aetheria { Mood::Celeste } else if s.night || s.rain { Mood::Nuit } else { Mood::Calme }
}
/// Les ambiances qui jouent sans attendre et tant qu'il le faut ; les autres jouent un morceau de temps en temps.
fn urgente(m: Mood) -> bool { matches!(m, Mood::Danger | Mood::Legende | Mood::Ombre | Mood::Fin) }
/// Le silence après un morceau d'ambiance (secondes) : la musique ne joue pas tout le temps.
fn repos(m: Mood) -> (f32, f32) { match m { Mood::Suspense => (150.0, 330.0), Mood::Construction => (100.0, 240.0), _ => (120.0, 300.0) } }
fn fade_of(m: Mood) -> f32 { match m { Mood::Danger | Mood::Ombre => 2.5, Mood::Construction | Mood::Suspense | Mood::Legende => 3.0, _ => 4.0 } }
/// Le poids d'une couche de la musique de combat à cette intensité : 0 toujours ; 1 (l'accompagnement qui presse) entre en
/// fondu de 0,25 à 0,45 ; 2 (timbales, violons à l'octave) de 0,6 à 0,8.
pub fn poids_couche(couche: u8, i: f32) -> f32 { let s = |a: f32, b: f32| { let x = ((i - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; match couche { 0 => 1.0, 1 => s(0.25, 0.45), _ => s(0.6, 0.8) } }
pub enum Cmd {
    Play { l: L, k: f32, pan: f32, delay: f32 }, Tone { f: f32, to: f32, dur: f32, vol: f32, pan: f32, delay: f32, saw: bool, lp: f32 },
    Env { wind: f32, rain: f32, brook: (f32, f32), fall: (f32, f32), under: bool }, Volumes { master: f32, sfx: f32, music: f32 }, Mood(Mood), Force(Option<Mood>),
    /** une boucle de la refonte : son volume voulu, la vitesse pour y aller */ Bed { i: usize, want: f32, tau: f32 },
    /** l'intensité du combat, de 0 à 1 : quelles couches de la musique de combat jouent */ Intensite(f32),
}
pub struct Mixer {
    sr: f32, bank: Bank, rx: Receiver<Cmd>, v: Vec<Voice>, beds: [Bed; 8], rnd: Rnd, last: HashMap<&'static str, usize>,
    master: f32, sfx: f32, music: f32, want: Mood, forced: Option<Mood>, mood: Option<Mood>, seen: f32, now: f64, group: u32, groups: Vec<(u32, f32, f32)>,
    /** le compositeur, les notes du morceau en cours, l'heure où il finit, l'heure du prochain */ compo: crate::musique::Compositeur, file: std::collections::VecDeque<crate::musique::Ev>, fin: f64, prochain: f64, notes: u32,
    rev_m: [Reverb; 2], rev_s: [Reverb; 2], mute: [Lp; 2], mute_f: f32, block: Vec<f32>,
    /** l'intensité du combat, lissée (monte vite, redescend lentement), et celle qu'on vise */ intensite: f32, intensite_voulue: f32,
}
impl Mixer {
    pub fn new(sr: f32, mut bank: Bank) -> (Self, Sender<Cmd>) {
        let (tx, rx) = channel();
        let bed = |n: &str, lp: f32, large: bool, b: &mut Bank| Bed { c: b.loops.remove(n), pos: 0.0, gain: 0.0, want: 0.0, pan: 0.0, tau: 0.6, lp: Lp::new(lp, sr), large };
        // 0 vent, 1 pluie, 2 ruisseau, 3 chute d'eau, 4 télékinésie, 5 vagues, 6 grillons, 7 pluie entendue d'un abri
        let beds = [bed("wind", 0.0, true, &mut bank), bed("rain", 0.0, true, &mut bank), bed("brook", 5200.0, false, &mut bank), bed("fall", 0.0, false, &mut bank), bed("tk", 0.0, false, &mut bank),
            bed("waves", 0.0, true, &mut bank), bed("crickets", 0.0, true, &mut bank), bed("rain_toit", 0.0, true, &mut bank)];
        (Mixer { sr, bank, rx, v: Vec::with_capacity(128), beds, rnd: Rnd(0x9e3779b1), last: HashMap::new(), master: 0.7, sfx: 0.7, music: 0.5, want: Mood::Calme, forced: None, mood: None, seen: 0.0, now: 0.0, group: 1, groups: vec![(1, 1.0, 0.0)], compo: crate::musique::Compositeur::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0x2545f491, |d| d.subsec_nanos() ^ d.as_secs() as u32)), /* chaque partie, d'autres morceaux */ file: Default::default(), fin: 0.0, prochain: 30.0, notes: 0,
            rev_m: [Reverb::new(sr, 1.6, 0.86, 0), Reverb::new(sr, 1.6, 0.86, 23)], rev_s: [Reverb::new(sr, 0.5, 0.62, 0), Reverb::new(sr, 0.5, 0.62, 17)], mute: [Lp::new(0.0, sr); 2], mute_f: 20000.0, block: vec![0.0; 512], intensite: 0.0, intensite_voulue: 0.0 }, tx)
    }
    fn secs(&self, s: f32) -> u32 { (s * self.sr) as u32 }
    fn pans(p: f32) -> [f32; 2] { let a = (p.clamp(-1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI; [a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2] }
    fn play(&mut self, l: L, k: f32, pan: f32, delay: f32) {
        let Some(set) = self.bank.sets.get(l.set) else { return }; if self.v.len() > 96 { return; }
        let n = set.len(); let mut i = self.rnd.pick(n); if n > 1 && self.last.get(l.set) == Some(&i) { i = (i + 1) % n; } self.last.insert(l.set, i);
        let c = set[i].clone(); let inc = l.rate * self.rnd.range(0.96, 1.04) * BANK_RATE / self.sr; let g = l.vol * k * self.rnd.range(0.9, 1.0); let lp = if l.lp > 0.0 { l.lp } else { round_lp(l.set) };
        let p = Self::pans(pan); self.v.push(Voice::Clip { c, pos: 0.0, inc, g: [g * p[0], g * p[1]], lp: Lp::new(lp, self.sr), wait: self.secs(delay + l.at) });
    }
    /// Le morceau en cours s'éteint (en `f` secondes) sans couper les notes.
    fn eteindre(&mut self, f: f32) {
        let g = self.group; if let Some(e) = self.groups.iter_mut().find(|e| e.0 == g) { e.2 = 1.0 / f; }
        self.group += 1; self.groups.push((self.group, 1.0, 0.0)); self.file.clear();
    }
    /// Un nouveau morceau de cette ambiance, qui commence dans `d` secondes.
    fn commencer(&mut self, m: Mood, d: f64) {
        self.eteindre(1.5); let (ev, fin) = self.compo.morceau(m, self.now + d); self.file = ev.into(); self.fin = fin; self.mood = Some(m); self.seen = 0.0;
    }
    /// Quand jouer, quoi : les ambiances urgentes (le danger, les scènes, l'Ombre, la fin, ou celle qu'on impose)
    /// commencent tout de suite et s'enchaînent ; les autres jouent un morceau, puis se taisent deux à cinq minutes.
    fn musique(&mut self) {
        let want = self.forced.unwrap_or(self.want); let presse = |m: Mood, f: bool| f || urgente(m); let force = self.forced.is_some();
        match self.mood {
            Some(cur) => {
                if want != cur && (presse(want, force) || urgente(cur)) && (want == Mood::Danger || self.seen > 2.5) {
                    // une ambiance urgente commence, ou s'arrête : on s'efface ; après un combat, un temps de silence
                    self.eteindre(fade_of(cur)); self.mood = None;
                    if presse(want, force) { self.commencer(want, 0.3); } else { self.prochain = self.now + self.compo_entre(40.0, 100.0); }
                } else if self.now >= self.fin {
                    self.mood = None;
                    if presse(cur, force) && cur == want { let d = self.compo_entre(1.0, 4.0); self.commencer(cur, d); } else { let (a, b) = repos(cur); self.prochain = self.now + self.compo_entre(a, b); }
                }
            }
            None => { if presse(want, force) { self.commencer(want, 0.3); } else if self.now >= self.prochain { self.commencer(want, 0.5); } }
        }
        // les notes qui approchent deviennent des voix
        while self.file.front().is_some_and(|e| e.t < self.now + 0.25) {
            let mut e = self.file.pop_front().unwrap(); if self.v.len() > 120 { continue; }
            let w = poids_couche(e.couche, self.intensite); if w < 0.05 { continue; } e.vol *= w; self.notes = self.notes.wrapping_add(1);   // la musique de combat suit l'intensité
            let wait = self.secs((e.t - self.now).max(0.0) as f32); let g = self.group; let graine = self.notes.wrapping_mul(2246822519) ^ 0x9e37;
            self.v.push(Voice::Synth(Box::new(crate::musique::Synth::new(e, self.sr, wait, g, graine))));
        }
    }
    fn compo_entre(&mut self, a: f32, b: f32) -> f64 { (a + (b - a) * self.rnd.next()) as f64 }
    fn control(&mut self, dt: f32) {
        { let (v, i) = (self.intensite_voulue, self.intensite); self.intensite += (v - i) * (1.0 - (-dt / if v > i { 1.5 } else { 8.0 }).exp()); } // monte en 1,5 s, retombe en 8 s
        while let Ok(c) = self.rx.try_recv() { match c {
            Cmd::Play { l, k, pan, delay } => self.play(l, k, pan, delay),
            Cmd::Tone { f, to, dur, vol, pan, delay, saw, lp } => { let p = Self::pans(pan); let wait = self.secs(delay); let a = 0.012f32.min(dur * 0.3); let cut = Lp::new(lp, self.sr); if self.v.len() < 110 { self.v.push(Voice::Tone { ph: 0.0, f0: f, k: if to > 0.0 { (to / f).ln() / dur } else { 0.0 }, t: 0.0, dur, a, vol, g: p, wait, saw, lp: cut, music: false, group: 0 }); } }
            Cmd::Env { wind, rain, brook, fall, under } => { self.beds[0].want = wind; self.beds[0].tau = 1.2; self.beds[1].want = rain; self.beds[1].tau = 1.0; self.beds[2].want = brook.0; self.beds[2].pan = brook.1; self.beds[3].want = fall.0; self.beds[3].pan = fall.1; self.mute_f = if under { 620.0 } else { 20000.0 }; }
            Cmd::Volumes { master, sfx, music } => { self.master = master; self.sfx = sfx; self.music = music; }
            Cmd::Mood(m) => self.want = m, Cmd::Force(m) => self.forced = m,
            Cmd::Intensite(v) => { self.intensite_voulue = v.clamp(0.0, 1.0); }
            Cmd::Bed { i, want, tau } => { if let Some(b) = self.beds.get_mut(i) { b.want = want; b.tau = tau.max(0.05); } }
        } }
        let want = self.forced.unwrap_or(self.want);
        self.seen = if Some(want) == self.mood || self.mood.is_none() { 0.0 } else { self.seen + dt };
        self.musique();
        for g in &mut self.groups { g.1 = (g.1 - g.2 * dt).max(0.0); }
        let keep: Vec<u32> = self.groups.iter().filter(|g| g.1 > 0.0 || g.2 == 0.0).map(|g| g.0).collect(); self.v.retain(|v| match v { Voice::Synth(s) => keep.contains(&s.group), Voice::Tone { group, music: true, .. } => keep.contains(group), _ => true }); self.groups.retain(|g| keep.contains(&g.0));
        let k = 1.0 - (-TAU * self.mute_f / self.sr).exp(); self.mute[0].a = k; self.mute[1].a = k;
    }
    /// Remplit un tampon stéréo entrelacé.
    pub fn render(&mut self, out: &mut [f32]) {
        for chunk in out.chunks_mut(512) {
            let frames = chunk.len() / 2; let dt = frames as f32 / self.sr; self.control(dt);
            let mut sfx = [0f32; 512]; let mut mus = [0f32; 512];
            let sr = self.sr; let gr = &self.groups; let glev = |g: u32| gr.iter().find(|x| x.0 == g).map_or(0.0, |x| x.1);
            self.v.retain_mut(|v| match v {
                Voice::Clip { c, pos, inc, g, lp, wait } => {
                    for f in 0..frames {
                        if *wait > 0 { *wait -= 1; continue; }
                        let i = *pos as usize; if i + 1 >= c.pcm.len() { return false; }
                        let (a, b) = (c.pcm[i], c.pcm[i + 1]); let s = lp.run(a + (b - a) * pos.fract()); sfx[f * 2] += s * g[0]; sfx[f * 2 + 1] += s * g[1]; *pos += *inc;
                    } true
                }
                Voice::Tone { ph, f0, k, t, dur, a, vol, g, wait, saw, lp, music, group } => {
                    let gl = if *music { glev(*group) } else { 1.0 };
                    for f in 0..frames {
                        if *wait > 0 { *wait -= 1; continue; }
                        if *t >= *dur { return false; }
                        let fq = *f0 * (*k * *t).exp(); *ph = (*ph + fq / sr).fract();
                        let raw = if *saw { let x = *ph * 2.0 - 1.0; let d = fq / sr; x - blep(*ph, d) } else { (*ph * TAU).sin() };
                        let e = if *t < *a { 0.0001 * (*vol / 0.0001).powf(*t / *a) } else { *vol * (0.0001 / *vol).powf((*t - *a) / (*dur - *a)) };
                        let s = lp.run(raw) * e * gl; if *music { mus[f * 2] += s; mus[f * 2 + 1] += s; } else { sfx[f * 2] += s * g[0]; sfx[f * 2 + 1] += s * g[1]; } *t += 1.0 / sr;
                    } true
                }
                Voice::Synth(s) => {
                    let gl = glev(s.group);
                    for f in 0..frames { if s.wait > 0 { s.wait -= 1; continue; } match s.sample(sr) { Some([a, b]) => { mus[f * 2] += a * gl; mus[f * 2 + 1] += b * gl; } None => return false } }
                    true
                }
            });
            let block = &mut self.block; for b in block.iter_mut() { *b = 0.0; }
            for bd in &mut self.beds {
                let Some(c) = &bd.c else { continue }; let k = 1.0 - (-dt / bd.tau).exp(); let start = bd.gain; bd.gain += (bd.want - bd.gain) * k; let end = bd.gain; if start < 0.0002 && end < 0.0002 { continue; }
                let p = Self::pans(bd.pan); let n = c.pcm.len() / c.ch; let inc = BANK_RATE / sr;
                for f in 0..frames {
                    let g = start + (end - start) * f as f32 / frames as f32; let i = bd.pos as usize % n; let j = (i + 1) % n; let fr = bd.pos.fract();
                    let (a, b) = if c.ch == 2 { (c.pcm[i * 2] + (c.pcm[j * 2] - c.pcm[i * 2]) * fr, c.pcm[i * 2 + 1] + (c.pcm[j * 2 + 1] - c.pcm[i * 2 + 1]) * fr) } else if bd.large { let (k, l) = ((i + n / 2) % n, (j + n / 2) % n); (c.pcm[i] + (c.pcm[j] - c.pcm[i]) * fr, c.pcm[k] + (c.pcm[l] - c.pcm[k]) * fr) } else { let x = c.pcm[i] + (c.pcm[j] - c.pcm[i]) * fr; let y = bd.lp.run(x); (y, y) };
                    block[f * 2] += a * g * p[0]; block[f * 2 + 1] += b * g * p[1]; bd.pos += inc; if bd.pos >= n as f32 { bd.pos -= n as f32; }
                }
            }
            for f in 0..frames { for c in 0..2 {
                let s = sfx[f * 2 + c] * self.sfx; let m = mus[f * 2 + c] * self.music;
                let wet_s = self.rev_s[c].run(s) * 0.42; let wet_m = self.rev_m[c].run(m) * 0.5;
                let x = (s + wet_s + m + wet_m + block[f * 2 + c]) * self.master; let x = self.mute[c].run(x);
                chunk[f * 2 + c] = if x.abs() < 0.5 { x } else { x.signum() * (0.5 + 0.5 * ((x.abs() - 0.5) / 0.5).tanh()) };
            } }
            self.now += dt as f64;
        }
    }
    pub fn voices(&self) -> usize { self.v.len() }
    pub fn mood(&self) -> Option<Mood> { self.mood }
    /// Dans combien de secondes le prochain morceau d'ambiance (pour les essais).
    pub fn prochain(&self) -> f64 { self.prochain - self.now }
}
/// Un nombre de 0 à 1 tiré d'une position : deux portes voisines ne grincent pas tout à fait pareil.
fn h01(p: [f64; 3]) -> f32 { let h = (p[0].floor() as i64).wrapping_mul(73_856_093) ^ (p[1].floor() as i64).wrapping_mul(19_349_663) ^ (p[2].floor() as i64).wrapping_mul(83_492_791); (h.rem_euclid(1000) as f32) / 1000.0 }
#[inline] fn blep(t: f32, d: f32) -> f32 { if t < d { let x = t / d; x + x - x * x - 1.0 } else if t > 1.0 - d { let x = (t - 1.0) / d; x * x + x + x + 1.0 } else { 0.0 } }

/// Ce que le jeu demande : mêmes règles que le prototype, réglées à l'oreille.
pub struct SoundScape { tx: Option<Sender<Cmd>>, pub ear: [f64; 3], pub yaw: f64, rnd: Rnd, pub breeze: f32, /** l'outil tenu (forme, matière) : sa couche au contact */ pub outil: (&'static str, &'static str) }
impl SoundScape {
    pub fn new(tx: Option<Sender<Cmd>>) -> Self { SoundScape { tx, ear: [0.0; 3], yaw: 0.0, rnd: Rnd(0x51ed270b), breeze: 0.0, outil: ("", "") } }
    fn send(&self, c: Cmd) { if let Some(t) = &self.tx { let _ = t.send(c); } }
    fn at(&self, pos: [f64; 3], r: f64) -> Option<(f32, f32)> {
        let (dx, dy, dz) = (pos[0] - self.ear[0], pos[1] - self.ear[1], pos[2] - self.ear[2]); let d = (dx * dx + dy * dy + dz * dz).sqrt(); if d >= r { return None; }
        let a = 1.0 - d / r; let side = (dz * self.yaw.sin() - dx * self.yaw.cos()) / d.max(1.0); /* regarder +z place +x à gauche : la droite vaut -x */ Some(((a * a) as f32, (0.7 * side.clamp(-1.0, 1.0)) as f32))
    }
    fn lay(&self, ls: &[L], k: f32) { for l in ls { self.send(Cmd::Play { l: *l, k, pan: 0.0, delay: 0.0 }); } }
    pub fn step(&self, name: &str, through: Option<&str>) { self.pas(name, through, Allure::Marche); }
    /// Un pas : la matière du bloc touché par le pied, et l'allure (la course appuie, l'accroupi effleure).
    pub fn pas(&self, name: &str, through: Option<&str>, a: Allure) {
        let m = matiere(name); match jeu(m, a as usize).or_else(|| jeu(m, 0)) { Some(s) => self.un(s, if a == Allure::Accroupi && jeu(m, 2).is_none() { 0.3 } else { 0.6 }), None => self.lay(sound_of(name).step, match a { Allure::Course => 0.7, Allure::Accroupi => 0.35, Allure::Marche => 0.6 }) }
        if let Some(t) = through { match jeu(matiere(t), 7) { Some(s) => self.un(s, 0.5), None => self.lay(sound_of(t).step, 0.3) } }
    }
    pub fn land(&self, name: &str) { match jeu(matiere(name), 3) { Some(s) => self.un(s, 0.8), None => self.lay(sound_of(name).step, 0.8) } }
    /// Un son de la refonte, joué sur le joueur.
    fn un(&self, set: &'static str, k: f32) { self.send(Cmd::Play { l: l(set, 1.0, 1.0), k, pan: 0.0, delay: 0.0 }); }
    /// Un son de la refonte, placé dans le monde : rien au-delà du rayon.
    /// Le cri `creature_<espece>_<ev>` s'il existe dans la banque (de vraies prises) ; faux sinon, pour garder l'ancien bruit.
    pub fn cri(&self, pos: [f64; 3], espece: &str, ev: &str, r: f64, k: f32) -> bool { if espece.is_empty() { return false; } match son(&format!("creature_{espece}_{ev}")) { Some(set) => { self.voix(pos, set, r, k); true } None => false } }
    pub fn voix(&self, pos: [f64; 3], set: &'static str, r: f64, k: f32) { if let Some((v, pan)) = self.at(pos, r) { self.send(Cmd::Play { l: l(set, 1.0, 1.0), k: k * v, pan, delay: 0.0 }); } }
    /// La boucle de la télékinésie qui tient un bloc.
    pub fn tk_tenu(&self, on: bool) { self.send(Cmd::Bed { i: 4, want: if on { 0.3 } else { 0.0 }, tau: if on { 0.4 } else { 0.25 } }); }
    pub fn tk(&self, phase: &'static str) { self.un(match phase { "activate" => "power_ether_telekinesis_activate", "charge" => "power_ether_telekinesis_charge", "release" => "power_ether_telekinesis_release", "impact" => "power_ether_telekinesis_impact", "end" => "power_ether_telekinesis_end", _ => "power_ether_telekinesis_fail" }, 0.8); }
    fn strike(&self, name: &str, tool: Option<&str>) -> &'static Mat {
        let b = sound_of(name); let t = tool.unwrap_or("hand");
        if let Some(l) = TOOLS.iter().find(|x| x.0 == t && x.1 == b.m).and_then(|x| x.2) { self.send(Cmd::Play { l, k: 1.0, pan: 0.0, delay: 0.0 }); }
        if tool == Some("sword") { self.swing(tool, 0.45); } b
    }
    pub fn dig(&self, name: &str, tool: Option<&str>) { match jeu(matiere(name), 4) { Some(s) => { self.couche(tool); self.un(s, 0.85) } None => { let b = self.strike(name, tool); self.lay(b.hit, 0.85) } } }
    /// La tête de l'outil tenu au contact (la matière frappée est un autre son) ; l'épée garde son souffle.
    fn couche(&self, tool: Option<&str>) { match couche_outil(self.outil.0, self.outil.1) { Some(s) => self.un(s, 0.8), None => { if tool == Some("sword") { self.swing(tool, 0.45); } } } }
    pub fn break_block(&self, name: &str, tool: Option<&str>) { match jeu(matiere(name), 5) { Some(s) => { self.couche(tool); self.un(s, 1.0) } None => { let b = self.strike(name, tool); self.lay(b.brk, 1.0) } } }
    pub fn place(&self, name: &str) { match jeu(matiere(name), 6) { Some(s) => self.un(s, 0.9), None => self.lay(sound_of(name).put, 0.9) } }
    /// Le coup du joueur : le souffle selon la classe de l'arme (plus long et plus grave pour un coup appuyé ; l'arme d'Éther chante).
    pub fn souffle_arme(&self, kind: &str, fort: bool, ether: bool) {
        let c = classe_arme(kind); let s = if fort && c != "main" { son(&format!("cbt_swing_{c}_fort")) } else { son(&format!("cbt_swing_{c}")) };
        match s { Some(s) => self.un(s, 1.0), None => self.swing(Some(if c == "lourd" { "axe" } else { "sword" }), 1.0) }
        if ether { if let Some(s) = son("cbt_swing_ether") { self.un(s, 0.6); } }
    }
    /// Le coup qui porte : selon ce qu'il touche (chair, os, armure, bois, pierre, métal, éther) et selon que l'arme tranche ou assomme.
    pub fn impact(&self, pos: [f64; 3], cible: &str, tranche: bool) {
        match son(&format!("cbt_hit_{cible}_{}", if tranche { "tranchant" } else { "contondant" })) { Some(s) => self.voix(pos, s, 26.0, 1.0), None => self.thump(pos) }
    }
    /// Un son de combat bref, sur le joueur (parade, bouclier, arc) ou dans le monde.
    pub fn cbt(&self, nom: &str) { if let Some(s) = son(nom) { self.un(s, 1.0); } }
    pub fn cbt_at(&self, pos: [f64; 3], nom: &str, r: f64) { if let Some(s) = son(nom) { self.voix(pos, s, r, 1.0); } }
    pub fn swing(&self, tool: Option<&str>, k: f32) {
        let l = match tool { Some("sword") => l("blade", 1.0, 0.5), Some("pickaxe") => l("whoosh", 1.05, 0.36), Some("axe") => l("whoosh", 0.9, 0.36), _ => l("puff", 1.0, 0.3) };
        self.send(Cmd::Play { l, k, pan: 0.0, delay: 0.0 });
    }
    /// L'arbre cède : craquements espacés, plus graves à mesure qu'il part.
    pub fn tree_crack(&self) { for (i, r) in [1.0, 0.86, 0.74].iter().enumerate() { self.send(Cmd::Play { l: l("crack", *r, 0.6), k: 1.0, pan: 0.0, delay: i as f32 * 0.18 }); } self.send(Cmd::Play { l: l("chopdry", 0.8, 0.5), k: 1.0, pan: 0.0, delay: 0.0 }); }
    /// Il touche le sol : choc sourd, puis branches.
    pub fn tree_land(&self) { self.send(Cmd::Play { l: L { lp: 900.0, ..l("knock", 0.55, 0.8) }, k: 1.0, pan: 0.0, delay: 0.0 }); self.send(Cmd::Play { l: l("crack", 0.7, 0.35), k: 1.0, pan: 0.0, delay: 0.08 }); self.send(Cmd::Play { l: l("leaf", 0.8, 0.4), k: 1.0, pan: 0.0, delay: 0.05 }); }
    /// Roulade : frottement du corps et du sac au sol.
    pub fn roll(&self) { self.send(Cmd::Play { l: l("puff", 0.75, 0.35), k: 1.0, pan: 0.0, delay: 0.0 }); self.send(Cmd::Play { l: l("leaf", 0.8, 0.28), k: 1.0, pan: 0.0, delay: 0.14 }); self.send(Cmd::Play { l: l("sand", 0.9, 0.3), k: 1.0, pan: 0.0, delay: 0.3 }); }
    pub fn splash(&self, k: f32) { self.send(Cmd::Play { l: l("splash", 0.85, 0.5), k, pan: 0.0, delay: 0.0 }); }
    /// La corde de l'arc qu'on tend : bois qui grince.
    pub fn creak(&self) { self.send(Cmd::Play { l: L { lp: 1400.0, ..l("plankdry", 0.55, 0.22) }, k: 1.0, pan: 0.0, delay: 0.0 }); }
    /// Une porte qui s'ouvre ou se ferme (le battant met `DOOR_T` s à pivoter) : la clenche se lève, le gond grince
    /// pendant le mouvement ; à la fermeture, le battant se plaque dans son cadre et la clenche retombe. Une porte
    /// ouverte par un habitant s'entend de là où elle est.
    pub fn door(&self, pos: [f64; 3], open: bool) {
        let Some((v, pan)) = self.at(pos, 28.0) else { return }; let r = 0.92 + 0.16 * h01(pos); let d = crate::battants::DOOR_T as f32;
        let p = |l: L, k: f32, delay: f32| self.send(Cmd::Play { l, k: k * v, pan, delay });
        if open { p(l("latch", r, 0.42), 1.0, 0.0); p(L { lp: 3600.0, ..l("creak", r, 0.34) }, 1.0, 0.04); }
        else { p(L { lp: 3200.0, ..l("creak", 1.12 * r, 0.22) }, 1.0, 0.0); p(l("clunk", r, 0.62), 1.0, d * 0.92); p(l("knock", 0.7 * r, 0.22), 1.0, d * 0.92); p(l("latch", 0.95 * r, 0.36), 1.0, d + 0.03); }
    }
    /// Un coffre : la serrure claque et le couvercle grince en se levant ; refermé, il retombe sur la caisse (`LID_T` s).
    pub fn chest(&self, pos: [f64; 3], open: bool) {
        let Some((v, pan)) = self.at(pos, 24.0) else { return }; let r = 0.95 + 0.12 * h01(pos); let d = crate::battants::LID_T as f32;
        let p = |l: L, k: f32, delay: f32| self.send(Cmd::Play { l, k: k * v, pan, delay });
        if open { p(l("latch", 1.18 * r, 0.4), 1.0, 0.0); p(L { lp: 3000.0, ..l("creak", 1.3 * r, 0.26) }, 1.0, 0.05); }
        else { p(L { lp: 2800.0, ..l("creak", 1.45 * r, 0.14) }, 1.0, 0.0); p(l("clunk", 1.25 * r, 0.6), 1.0, d * 0.95); p(l("plankdry", 0.9 * r, 0.3), 1.0, d * 0.95); }
    }
    /// Le coffre légendaire : un arpège de cloches claires qui monte, un frisson de verre ; à son apparition, en plus, le
    /// choc sourd du coffre qui se pose.
    pub fn legendaire(&self, pos: [f64; 3], apparition: bool) {
        let Some((v, pan)) = self.at(pos, 40.0) else { return };
        for (i, f) in [523.25f32, 659.25, 783.99, 1046.5, 1318.5].iter().enumerate() { let d = i as f32 * 0.085; self.send(Cmd::Tone { f: *f, to: *f, dur: 0.9 - d, vol: 0.05 * v, pan, delay: d, saw: false, lp: 0.0 }); self.send(Cmd::Tone { f: *f * 2.0, to: *f * 2.0, dur: 0.5, vol: 0.015 * v, pan, delay: d, saw: false, lp: 0.0 }); }
        self.send(Cmd::Play { l: L { lp: 6000.0, ..l("glass", 1.6, 0.12) }, k: v, pan, delay: 0.3 });
        if apparition { self.send(Cmd::Play { l: l("clunk", 0.75, 0.8), k: v, pan, delay: 0.0 }); self.send(Cmd::Play { l: l("knock", 0.6, 0.4), k: v, pan, delay: 0.0 }); }
    }
    /// Un objet ramassé : petit claquement clair.
    /// Une petite réussite (une étape franchie, un objet donné) : deux notes de cristal discrètes, plus de bip.
    pub fn pickup(&self) { if let Some(s) = son("ui_notification") { self.un(s, 1.0); return; } self.send(Cmd::Tone { f: 820.0, to: 1240.0, dur: 0.06, vol: 0.1, pan: 0.0, delay: 0.0, saw: false, lp: 0.0 }); self.send(Cmd::Play { l: l("leaf", 1.7, 0.18), k: 1.0, pan: 0.0, delay: 0.0 }); }
    /// Un temps de l'ouvrage, selon l'atelier (dans l'ordre de `Station`) : scie et marteau à l'établi, feu qui crépite,
    /// soufflet et ronflement du four, marteau sur l'enclume qui sonne, ciseau sur la pierre.
    pub fn work(&self, at: u8, beat: u32) {
        let p = |s: &Self, l: L, k: f32, d: f32| s.send(Cmd::Play { l, k, pan: 0.0, delay: d });
        match at {
            1 => if beat % 2 == 0 { p(self, L { lp: 2600.0, ..l("plankdry", 1.35, 0.45) }, 1.0, 0.0); p(self, L { lp: 2600.0, ..l("plankdry", 1.5, 0.35) }, 1.0, 0.12); } else { p(self, l("knock", 1.25, 0.55), 1.0, 0.0); },
            2 => { p(self, l("crack", 1.3, 0.25), 1.0, 0.0); p(self, l("soft", 0.8, 0.3), 1.0, 0.1); }
            3 => { p(self, L { lp: 700.0, ..l("puff", 0.55, 0.7) }, 1.0, 0.0); p(self, l("crack", 1.5, 0.18), 1.0, 0.2); }
            4 => { p(self, l("metal", 1.3, 0.75), 1.0, 0.0); self.send(Cmd::Tone { f: 1760.0, to: 1720.0, dur: 0.5, vol: 0.05, pan: 0.0, delay: 0.0, saw: false, lp: 0.0 }); self.send(Cmd::Tone { f: 2640.0, to: 2600.0, dur: 0.3, vol: 0.025, pan: 0.0, delay: 0.0, saw: false, lp: 0.0 }); }
            5 => { p(self, l("metal", 1.8, 0.3), 1.0, 0.0); p(self, l("crumble", 1.7, 0.35), 1.0, 0.02); }
            _ => p(self, l("puff", 1.0, 0.3), 1.0, 0.0),
        }
    }
    /// Un son de l'interface ou d'une action du joueur (manger, boire, pêcher…), sur le joueur ; rien s'il manque.
    pub fn action(&self, nom: &str) { if let Some(s) = son(nom) { self.un(s, 1.0); } }
    /// Le joueur est touché : le choc selon la cause (coup, lame, morsure, chute, brûlure, noyade), et son souffle coupé.
    pub fn touche(&self, cause: &str) {
        let c = cause.to_lowercase();
        let k = if c.contains("morsure") || c.contains("croc") || c.contains("griff") || c.contains("dard") || c.contains("piq") { "morsure" }
            else if c.contains("chute") || c.contains("tomb") || c.contains("éboul") { "chute" }
            else if c.contains("feu") || c.contains("brûl") || c.contains("brul") || c.contains("lave") || c.contains("braise") || c.contains("magma") || c.contains("foudre") { "brulure" }
            else if c.contains("noy") || c.contains("eau") && c.contains("souffle") || c.contains("asphyx") { "noyade" }
            else if c.contains("lame") || c.contains("épée") || c.contains("flèche") || c.contains("fleche") || c.contains("hache") || c.contains("lance") || c.contains("fléchette") || c.contains("pic") { "lame" }
            else { "coup" };
        match son(&format!("joueur_touche_{k}")) { Some(s) => self.un(s, 1.0), None => self.hurt() }
    }
    pub fn hurt(&self) { self.send(Cmd::Play { l: l("hurt", 1.0, 0.6), k: 1.0, pan: 0.0, delay: 0.0 }); }
    pub fn bird(&mut self, pos: [f64; 3], voice: usize) {
        let Some((v, pan)) = self.at(pos, 22.0) else { return }; let r = &mut self.rnd;
        let base = [3100.0, 2300.0, 3900.0][voice] * r.range(0.94, 1.08); let n = [6, 3, 4][voice] + r.pick(3); let gap = [0.07, 0.2, 0.12][voice]; let mut o = Vec::new();
        for i in 0..n { let f = if voice == 1 { base * (1.0 + 0.19 * (i % 3) as f32) } else { base * (1.0 + 0.1 * (i % 2) as f32) }; let to = if voice == 2 { f * 0.74 } else { f * 1.2 }; o.push(Cmd::Tone { f, to, dur: gap * 0.85, vol: 0.125 * v, pan, delay: i as f32 * gap, saw: false, lp: 0.0 }); }
        for c in o { self.send(c); }
    }
    pub fn wings(&self, pos: [f64; 3]) { if let Some((v, pan)) = self.at(pos, 16.0) { for i in 0..4 { self.send(Cmd::Play { l: l("puff", 1.7, 0.22 * v), k: 1.0, pan, delay: i as f32 * 0.07 }); } } }
    pub fn hoof(&self, pos: [f64; 3], fast: bool) { if let Some((v, pan)) = self.at(pos, if fast { 30.0 } else { 20.0 }) { self.send(Cmd::Play { l: L { lp: 1500.0, ..l("soft", 0.8, 0.3 * v) }, k: 1.0, pan, delay: 0.0 }); } }
    pub fn deer_alarm(&self, pos: [f64; 3]) { if let Some((v, pan)) = self.at(pos, 40.0) { self.send(Cmd::Play { l: l("snort", 1.0, 0.6 * v), k: 1.0, pan, delay: 0.0 }); self.send(Cmd::Play { l: l("snort", 0.92, 0.45 * v), k: 1.0, pan, delay: 0.42 }); } }
    pub fn deer_call(&self, pos: [f64; 3]) { if let Some((v, pan)) = self.at(pos, 26.0) { self.send(Cmd::Play { l: L { lp: 900.0, ..l("snort", 0.7, 0.24 * v) }, k: 1.0, pan, delay: 0.0 }); } }
    /// Ambiance : le vent n'existe que par mauvais temps, l'eau dépend de ce qui coule autour du joueur.
    pub fn env(&self, cloud: f64, rain: f64, covered: bool, submerged: bool, brook: Option<[f64; 3]>, fall: Option<[f64; 3]>, surf: f64) {
        let storm = rain.max((cloud - 0.72).max(0.0) / 0.28 * 0.4) as f32; let q = if covered { 0.3 } else { 1.0 }; let soft = |v: f32| v.sqrt() * v.sqrt().sqrt();
        let fl = brook.and_then(|b| self.at(b, 22.0)); let dr = fall.and_then(|b| self.at(b, 38.0));
        self.send(Cmd::Env { wind: (if storm > 0.02 { 0.3 * storm * q } else { 0.0 }).max(self.breeze * q), rain: 0.24 * rain as f32 * if covered { 0.15 } else { 1.0 }, brook: (if submerged { 0.16 } else { fl.map_or(0.0, |a| 0.22 * soft(a.0)) }, fl.map_or(0.0, |a| a.1)), fall: (dr.map_or(0.0, |a| 0.36 * soft(a.0)), dr.map_or(0.0, |a| a.1)), under: submerged });
        // sous un toit, la pluie tambourine sur l'abri ; le ressac de la mer a sa propre nappe (vraies vagues)
        self.send(Cmd::Bed { i: 7, want: if covered && !submerged { 0.26 * rain as f32 } else { 0.0 }, tau: 0.8 }); self.send(Cmd::Bed { i: 5, want: 0.3 * surf as f32 * q, tau: 1.2 });
    }
    /// Les grillons de la nuit dans l'herbe (0 : aucun) ; ils se taisent sous la pluie, sous terre, sous l'eau.
    pub fn grillons(&self, v: f32) { self.send(Cmd::Bed { i: 6, want: 0.22 * v.clamp(0.0, 1.0), tau: 2.5 }); }
    /// Un bruit du décor à sa place (`amb_oiseau`, `amb_hibou`, `amb_goutte`…), s'il est dans la banque.
    pub fn decor(&self, pos: [f64; 3], set: &str, r: f64, k: f32) { if let Some(s) = son(set) { self.voix(pos, s, r, k); } }
    /// Le tonnerre : plus il est loin, plus il arrive tard, grave et sourd.
    pub fn tonnerre(&self, loin: f32) { if let Some(s) = son("amb_tonnerre") { self.send(Cmd::Play { l: L { lp: 4000.0 - 3200.0 * loin.clamp(0.0, 1.0), ..l(s, 1.0 - 0.12 * loin, 0.75 * (1.0 - 0.6 * loin)) }, k: 1.0, pan: 0.0, delay: 0.3 + 2.5 * loin }); } }
    /// Goéland : des cris aigus qui retombent, « kia-kia-kia », en série irrégulière.
    pub fn gull(&mut self, pos: [f64; 3]) {
        let Some((v, pan)) = self.at(pos, 70.0) else { return }; let r = &mut self.rnd; let n = 2 + r.pick(4); let f = r.range(1150.0, 1450.0); let mut o = Vec::new();
        for i in 0..n { let d = i as f32 * r.range(0.22, 0.32) as f32; o.push(Cmd::Tone { f: f * 1.15, to: f * 0.72, dur: 0.17, vol: 0.09 * v, pan, delay: d, saw: true, lp: 3200.0 }); o.push(Cmd::Tone { f: f * 2.3, to: f * 1.5, dur: 0.12, vol: 0.025 * v, pan, delay: d, saw: false, lp: 5000.0 }); }
        for c in o { self.send(c); }
    }
    /// La baleine souffle : un long jet d'air et d'eau qui siffle et retombe.
    pub fn blow(&mut self, pos: [f64; 3]) { let Some((v, pan)) = self.at(pos, 90.0) else { return }; self.send(Cmd::Play { l: l("splash", 0.6, 0.4), k: 1.0 * v, pan, delay: 0.0 }); self.send(Cmd::Tone { f: 180.0, to: 90.0, dur: 1.1, vol: 0.12 * v, pan, delay: 0.05, saw: true, lp: 600.0 }); }
    /// Chant de baleine : de longues plaintes graves qui glissent, montent et retombent, très loin.
    pub fn whale_song(&mut self, pos: [f64; 3]) {
        let Some((v, pan)) = self.at(pos, 140.0) else { return }; let r = &mut self.rnd; let n = 2 + r.pick(3); let mut o = Vec::new(); let mut d = 0.0f32;
        for _ in 0..n { let f = r.range(110.0, 260.0); let to = f * r.range(0.6, 1.7); let dur = r.range(1.2, 2.6) as f32; o.push(Cmd::Tone { f, to, dur, vol: 0.09 * v, pan, delay: d, saw: false, lp: 900.0 }); o.push(Cmd::Tone { f: f * 2.0, to: to * 2.0, dur, vol: 0.025 * v, pan, delay: d, saw: false, lp: 1400.0 }); d += dur + r.range(0.3, 0.9) as f32; }
        for c in o { self.send(c); }
    }
    /// Une gerbe d'eau à distance (le dauphin qui replonge).
    pub fn splash_at(&mut self, pos: [f64; 3]) { let Some((v, pan)) = self.at(pos, 50.0) else { return }; self.send(Cmd::Play { l: l("splash", 0.85, 0.5), k: 0.7 * v, pan, delay: 0.0 }); }
    /// Corbeau : deux ou trois croassements rauques.
    pub fn caw(&mut self, pos: [f64; 3]) {
        let Some((v, pan)) = self.at(pos, 60.0) else { return }; let r = &mut self.rnd; let n = 2 + r.pick(2); let f = r.range(520.0, 640.0); let mut o = Vec::new();
        for i in 0..n { o.push(Cmd::Tone { f, to: f * 0.7, dur: 0.24, vol: 0.16 * v, pan, delay: i as f32 * 0.36, saw: true, lp: 1700.0 }); o.push(Cmd::Tone { f: f * 1.5, to: f * 1.02, dur: 0.2, vol: 0.05 * v, pan, delay: i as f32 * 0.36, saw: true, lp: 2400.0 }); }
        for c in o { self.send(c); }
    }
    /// Renard : des jappements rauques et brefs, en série — une voix éraillée (dents de scie et harmonique) mêlée d'un souffle.
    pub fn fox_bark(&mut self, pos: [f64; 3]) {
        let Some((v, pan)) = self.at(pos, 60.0) else { return }; let r = &mut self.rnd; let n = 3 + r.pick(3); let f0 = r.range(560.0, 700.0); let gap = r.range(0.5, 0.8); let mut o = Vec::new();
        for i in 0..n { let d = i as f32 * gap + r.range(-0.05, 0.05); let f = f0 * r.range(0.95, 1.05);
            o.push(Cmd::Tone { f: f * 0.8, to: f * 1.1, dur: 0.05, vol: 0.12 * v, pan, delay: d, saw: true, lp: 2800.0 });
            o.push(Cmd::Tone { f: f * 1.1, to: f * 0.7, dur: 0.14, vol: 0.17 * v, pan, delay: d + 0.05, saw: true, lp: 2400.0 });
            o.push(Cmd::Tone { f: f * 2.3, to: f * 1.5, dur: 0.13, vol: 0.05 * v, pan, delay: d + 0.05, saw: true, lp: 3800.0 });
            o.push(Cmd::Play { l: L { lp: 3000.0, ..l("snort", 2.1, 0.16 * v) }, k: 1.0, pan, delay: d + 0.02 }); }
        for c in o { self.send(c); }
    }
    /// Cri de renard : une plainte aiguë et rauque qui monte puis retombe.
    pub fn fox_scream(&mut self, pos: [f64; 3]) {
        let Some((v, pan)) = self.at(pos, 90.0) else { return }; let f = self.rnd.range(1050.0, 1300.0);
        for (a, b, dur, d, k) in [(f, f * 1.25, 0.22, 0.0, 1.0), (f * 1.25, f * 0.6, 0.55, 0.22, 1.0), (f * 2.1, f * 1.3, 0.6, 0.15, 0.3)] { self.send(Cmd::Tone { f: a, to: b, dur, vol: 0.13 * v * k, pan, delay: d, saw: true, lp: 3200.0 }); }
        self.send(Cmd::Play { l: L { lp: 3500.0, ..l("puff", 2.4, 0.18 * v) }, k: 1.0, pan, delay: 0.05 });
    }
    /// Lièvre qui détale : un coup sourd de patte arrière sur le sol.
    /// La lave qui crépite : une bulle qui crève (un « blop » sourd) et des éclats secs.
    pub fn lava_pop(&self, pos: [f64; 3], big: bool) { if let Some((v, pan)) = self.at(pos, 18.0) { if big { self.send(Cmd::Play { l: L { lp: 600.0, ..l("puff", 0.45, 0.4 * v) }, k: 1.0, pan, delay: 0.0 }); }
        self.send(Cmd::Play { l: L { lp: 3200.0, ..l("crack", 1.9, 0.16 * v) }, k: 1.0, pan, delay: 0.03 }); self.send(Cmd::Play { l: L { lp: 3200.0, ..l("crack", 2.3, 0.1 * v) }, k: 1.0, pan, delay: 0.11 }); } }
    pub fn thump(&self, pos: [f64; 3]) { if let Some((v, pan)) = self.at(pos, 22.0) { self.send(Cmd::Play { l: L { lp: 500.0, ..l("knock", 0.5, 0.5 * v) }, k: 1.0, pan, delay: 0.0 }); self.send(Cmd::Play { l: L { lp: 500.0, ..l("knock", 0.45, 0.4 * v) }, k: 1.0, pan, delay: 0.16 }); } }
    /// Virevoltant qui retombe : un froissement de brindilles sèches.
    pub fn rustle(&self, pos: [f64; 3]) { if let Some((v, pan)) = self.at(pos, 24.0) { self.send(Cmd::Play { l: l("leaf", 1.3, 0.3 * v), k: 1.0, pan, delay: 0.0 }); self.send(Cmd::Play { l: l("crumble", 1.6, 0.12 * v), k: 1.0, pan, delay: 0.03 }); } }
    /// Branche qui casse au loin, puis la neige qui tombe des aiguilles.
    pub fn branch(&self, pos: [f64; 3]) { if let Some((v, pan)) = self.at(pos, 40.0) { self.send(Cmd::Play { l: l("crack", 1.25, 0.32 * v), k: 1.0, pan, delay: 0.0 }); self.send(Cmd::Play { l: L { lp: 2500.0, ..l("sand", 0.7, 0.22 * v) }, k: 1.0, pan, delay: 0.25 }); } }
    pub fn mood(&self, m: Mood) { self.send(Cmd::Mood(m)); }
    /// L'intensité du combat (0 : aucun, 1 : au plus fort) : les couches de la musique de combat qui jouent.
    pub fn intensite(&self, v: f32) { self.send(Cmd::Intensite(v)); }
    pub fn force(&self, m: Option<Mood>) { self.send(Cmd::Force(m)); }
    pub fn volumes(&self, master: f32, sfx: f32, music: f32) { self.send(Cmd::Volumes { master, sfx, music }); }
}
