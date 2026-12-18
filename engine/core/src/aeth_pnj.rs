//! Les habitants d'Aethéria, d'après la planche « Personnages aethériens — patrons de construction (voxel 3D) » : douze
//! archétypes, chacun sculpté en voxels sur une grille de 12 de large, 32 de haut et 8 de profondeur (la tête, grosse
//! comme sur la planche, fait 8 × 8 × 8). Les couches suivent la planche : pieds (bottes, sandales, grèves), jambes
//! (pantalon, robe, plaques), torse (tunique, armure, ceinture, accessoires), cou et col (bijoux, protection), tête
//! (cheveux, coiffe, diadème, capuche). Les cristaux d'Éther et les runes luisent.
//! Chaque modèle est découpé en six pièces articulées (corps, tête, deux bras, deux jambes) pour marcher ; les robes
//! longues restent avec le corps, les jambes bougent dessous.
//! La population : des passants qui vont et viennent le long des grandes avenues (les plus riches en haut de la colline,
//! les gardes devant le palais), et quelques-uns qui se tiennent au bord des places.
use crate::actors::Draw;
use crate::mesher::{face, kind, VBuf};
use crate::view::{mul, trs};

type C = [f64; 3];
/// La taille d'un voxel : 32 voxels font 1,8 bloc, la taille d'un adulte.
pub const V: f64 = 1.8 / 32.0;
const X: usize = 14; const Y: usize = 37; const Z: usize = 8; // x de -1 à 12 : un voxel de plus de chaque côté, pour les épaulières et les cristaux qui débordent ; au-dessus de 32, seulement les cimiers, couronnes et pointes
pub const NAMES: [&str; 15] = ["Citoyen", "Marchand", "Artisan", "Scientifique", "Aristocrate", "Prêtre", "Garde", "Garde d'élite", "Rebelle", "Transcendant", "Souverain", "Aethérien corrompu", "Naelia", "NEXUS", "Géant forgeron"];
/// Le modèle de Naelia, l'ingénieure du Puits (un personnage du récit, pas un habitant tiré au hasard).
pub const NAELIA: usize = 12; pub const NEXUS: usize = 13; pub const GEANT: usize = 14;
/// La taille de chaque modèle (les géants forgerons de la Forge des Titans en font plus du double).
pub fn scale_of(k: usize) -> f64 { if k == GEANT { 2.4 } else { 1.0 } }

#[derive(Clone, Copy)] struct Vox { c: C, glow: bool, body: bool }
/// Une grille de voxels : x de 0 (le côté droit du personnage) à 11, y de 0 (les pieds) à 32, z de 0 (le dos) à 7 (la face).
struct G { v: Vec<Option<Vox>> }
impl G {
    fn new() -> G { G { v: vec![None; X * Y * Z] } }
    fn at(x: i32, y: i32, z: i32) -> Option<usize> { let x = x + 1; (x >= 0 && y >= 0 && z >= 0 && (x as usize) < X && (y as usize) < Y && (z as usize) < Z).then(|| (y as usize * Z + z as usize) * X + x as usize) }
    fn set(&mut self, x: i32, y: i32, z: i32, c: C, glow: bool, body: bool) { if let Some(i) = G::at(x, y, z) { self.v[i] = Some(Vox { c, glow, body }); } }
    fn get(&self, x: i32, y: i32, z: i32) -> Option<Vox> { G::at(x, y, z).and_then(|i| self.v[i]) }
    /// une boîte, bornes comprises
    fn b(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32, c: C) { for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 { self.set(x, y, z, c, false, false); } } } }
    /// une boîte qui reste avec le corps (une robe, une cape) même là où sont les jambes ou les bras
    fn bb(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32, c: C) { for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 { self.set(x, y, z, c, false, true); } } } }
    /// une boîte qui luit
    fn gl(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32, c: C) { for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 { self.set(x, y, z, c, true, false); } } } }
    /// la même boîte des deux côtés (x et 11 − x)
    fn m(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32, c: C) { self.b(x0, x1, y0, y1, z0, z1, c); self.b(11 - x1, 11 - x0, y0, y1, z0, z1, c); }
    fn mb(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32, c: C) { self.bb(x0, x1, y0, y1, z0, z1, c); self.bb(11 - x1, 11 - x0, y0, y1, z0, z1, c); }
    fn mg(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32, c: C) { self.gl(x0, x1, y0, y1, z0, z1, c); self.gl(11 - x1, 11 - x0, y0, y1, z0, z1, c); }
    fn clear(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32) { for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 { if let Some(i) = G::at(x, y, z) { self.v[i] = None; } } } } }
}

// La palette de la planche : marbre ivoire, pierre claire, bronze antique, or ancien, tissu bleu nuit, tissu pourpre, bois
// noble, cuir, cristal d'Éther.
const IVORY: C = [0.93, 0.9, 0.82]; const IVORY2: C = [0.8, 0.76, 0.66]; const BLUE: C = [0.14, 0.24, 0.52]; const BLUE2: C = [0.08, 0.14, 0.34];
const GOLD: C = [0.94, 0.74, 0.26]; const GOLD2: C = [0.68, 0.5, 0.16]; const BRONZE: C = [0.56, 0.42, 0.22]; const LEATHER: C = [0.5, 0.31, 0.16]; const LEATHER2: C = [0.34, 0.2, 0.1];
const WOOD: C = [0.4, 0.25, 0.14]; const CYAN: C = [0.45, 1.25, 1.5]; const VIOLET: C = [1.05, 0.45, 1.5]; const PURPLE: C = [0.36, 0.18, 0.52]; const PURPLE2: C = [0.17, 0.1, 0.24];
const GREEN: C = [0.24, 0.36, 0.24]; const SKIN: C = [0.9, 0.7, 0.56]; const SKIN2: C = [0.78, 0.57, 0.44]; const LIP: C = [0.66, 0.38, 0.34]; const EYE_W: C = [0.96, 0.96, 0.94];
const IRIS: C = [0.2, 0.42, 0.82]; const HAIR_BR: C = [0.42, 0.25, 0.12]; const HAIR_BR2: C = [0.3, 0.17, 0.08]; const HAIR_W: C = [0.86, 0.86, 0.9]; const HAIR_W2: C = [0.7, 0.7, 0.76]; const DARK: C = [0.16, 0.13, 0.12];
const STEEL: C = [0.62, 0.64, 0.68]; const FUR: C = [0.95, 0.94, 0.9];

/// Le corps de base : bottes, jambes, bassin, torse, bras, cou et tête (visage, yeux, sourcils, nez, bouche), avec les
/// couleurs du vêtement de dessous ; chaque archétype habille ensuite ce corps.
fn body(g: &mut G, boot: C, legs: C, top: C, sleeve: C, skin: C) {
    g.m(2, 4, 0, 2, 1, 6, boot); g.m(2, 4, 0, 0, 1, 6, dk(boot, 0.7)); // les pieds, la semelle
    g.m(2, 4, 3, 12, 2, 5, legs); g.b(5, 6, 11, 12, 2, 5, legs); // les jambes, l'entrejambe
    g.b(2, 9, 13, 14, 2, 5, top); g.b(2, 9, 15, 23, 2, 5, top); // le bassin, le torse
    g.m(0, 1, 15, 23, 2, 4, sleeve); g.m(0, 1, 13, 14, 2, 4, skin); // les bras, les mains
    g.b(4, 7, 24, 24, 2, 5, skin); // le cou
    g.b(2, 9, 25, 32, 0, 7, skin); // la tête
    face_of(g, skin);
}
fn face_of(g: &mut G, skin: C) {
    let z = 7; g.b(2, 9, 25, 32, z, z, skin);
    for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, z, z, c); } g.b(4, 4, 28, 28, z, z, dk(IRIS, 0.55)); g.b(7, 7, 28, 28, z, z, dk(IRIS, 0.55)); // les yeux, deux voxels de haut
    g.b(5, 6, 27, 27, z, z, dk(skin, 0.86)); g.b(3, 3, 26, 26, z, z, dk(skin, 0.93)); g.b(8, 8, 26, 26, z, z, dk(skin, 0.93)); // le nez, les joues
    g.b(5, 6, 26, 26, z, z, LIP); // la bouche
}
/// les cheveux : le dessus, la nuque, les côtés et la frange ; `long` les fait tomber plus bas
fn hair(g: &mut G, c: C, c2: C, long: i32) {
    g.b(2, 9, 31, 32, 0, 7, c); g.b(2, 9, 25 - long, 30, 0, 1, c); g.m(2, 2, 26 - long, 30, 0, 7, c); g.b(3, 8, 31, 31, 7, 7, c); g.b(5, 5, 30, 30, 7, 7, c); g.b(8, 8, 30, 30, 7, 7, c);
    for x in [3, 5, 7] { g.b(x, x, 32, 32, 2, 6, c2); } g.b(3, 4, 30, 30, 7, 7, dk(c, 0.8)); g.b(7, 7, 30, 30, 7, 7, dk(c, 0.8)); // mèches, sourcils
}
/// des boucles : le dessus moutonne d'un voxel
fn curls(g: &mut G, c: C, c2: C) { for (x, z) in [(4, 1), (6, 5), (8, 2), (3, 4), (5, 3), (7, 0)] { g.set(x, 33, z, c, false, false); } for (x, z) in [(2, 1), (4, 3), (6, 0), (8, 4), (3, 6), (7, 6), (5, 5), (9, 2)] { g.b(x, x, 33 - 1, 32, z, z, c2); g.set(x, 32, z, c2, false, false); } let _ = c; for x in [2, 9] { g.b(x, x, 29, 30, 7, 7, c); } }
fn dk(c: C, k: f64) -> C { [c[0] * k, c[1] * k, c[2] * k] }
/// une capuche : la tête enveloppée, le visage dans l'ombre au fond
fn hood(g: &mut G, c: C, trim: C) {
    g.b(1, 10, 24, 32, 0, 7, c); g.b(2, 9, 25, 31, 7, 7, dk(c, 0.85)); g.clear(3, 8, 25, 30, 7, 7); g.b(2, 9, 33, 33, 1, 6, c); g.b(4, 7, 34, 34, 2, 5, c); g.b(5, 6, 35, 35, 2, 3, c); // la pointe de la capuche ; le visage en retrait d'un voxel
    g.b(2, 9, 24, 24, 6, 7, trim); g.b(2, 2, 25, 31, 7, 7, trim); g.b(9, 9, 25, 31, 7, 7, trim); g.b(2, 9, 31, 31, 7, 7, trim);
}

/// Les uniformes de la garde de la cité, une fois la guerre gagnée (modèles 15 à 19, dans l'ordre des factions de
/// `guerre::FACTIONS`) : le garde, aux couleurs du vainqueur.
pub const UNIFORMES: [&str; 5] = ["Garde du Conseil", "Garde des Héritiers", "Gardien de l'Ordre", "Milicien des Libres Penseurs", "Garde transcendant"];
/// L'uniforme que portent les gardes (6 et 7) de la cité : celui de la faction victorieuse (255 : aucun, la guerre n'est
/// pas gagnée). Posé par la session à chaque image ; lu en dessinant les gardes.
pub static UNIFORME: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(255);
pub fn uniforme() -> Option<usize> { let u = UNIFORME.load(std::sync::atomic::Ordering::Relaxed); (u < 5).then_some(u as usize) }
/// Le garde recoloré aux couleurs d'une faction : l'étoffe (le bleu), son ombre, le métal (l'or), la gemme.
fn uniforme_de(f: usize) -> G {
    let mut g = model(6); let pal: [(C, C, C, C, C); 5] = [
        ([0.95, 0.92, 0.84], [0.8, 0.7, 0.42], GOLD, GOLD2, CYAN),            // le Conseil : blanc et or
        ([0.16, 0.34, 0.74], [0.09, 0.18, 0.44], STEEL, [0.42, 0.44, 0.5], CYAN), // les Héritiers : bleu roi et argent
        ([0.6, 0.1, 0.1], [0.34, 0.06, 0.06], STEEL, [0.42, 0.44, 0.5], [1.5, 0.5, 0.3]), // l'Ordre : rouge et acier
        ([0.22, 0.5, 0.26], [0.12, 0.28, 0.14], BRONZE, LEATHER, [0.5, 1.4, 0.6]),   // les Libres Penseurs : vert et bronze
        ([0.42, 0.2, 0.62], [0.22, 0.1, 0.34], GOLD, GOLD2, VIOLET)];           // les Transcendants : violet et or
    let (a, b, m, m2, gem) = pal[f];
    for v in g.v.iter_mut().flatten() { v.c = if v.c == BLUE { a } else if v.c == BLUE2 { b } else if v.c == GOLD { m } else if v.c == GOLD2 { m2 } else if v.c == CYAN { gem } else { v.c }; }
    g
}
fn model(k: usize) -> G {
    if (15..20).contains(&k) { return uniforme_de(k - 15); }
    let mut g = G::new();
    match k {
        0 => { // Citoyen : tunique ivoire, écharpe bleue en diagonale, ceinture d'or, jupe bleue devant, sandales ; cheveux bouclés bruns
            body(&mut g, LEATHER, SKIN, IVORY, IVORY, SKIN); g.m(2, 4, 0, 1, 1, 6, LEATHER); g.m(2, 4, 2, 2, 2, 5, LEATHER2); // sandales et lacets
            g.b(2, 9, 9, 14, 2, 5, IVORY); g.bb(2, 9, 8, 12, 1, 6, IVORY2); g.bb(4, 7, 7, 13, 6, 6, BLUE); // la tunique jusqu'aux genoux, son pan bleu
            for i in 0..9 { g.b(8 - i * 6 / 8, 9 - i * 6 / 8, 15 + i, 15 + i, 6, 6, BLUE); g.b(8 - i * 6 / 8, 9 - i * 6 / 8, 15 + i, 15 + i, 1, 1, BLUE); } // l'écharpe, de l'épaule gauche à la hanche
            g.b(2, 9, 14, 14, 1, 6, GOLD); g.b(5, 6, 14, 14, 6, 6, GOLD2); // la ceinture et sa boucle
            g.m(0, 1, 21, 23, 2, 4, IVORY2); hair(&mut g, HAIR_BR, HAIR_BR2, 0); curls(&mut g, HAIR_BR, HAIR_BR2);
        }
        1 => { // Marchand : turban crème cerclé d'or, manteau bleu sur chemise crème, sacoche de cuir, pantalon brun, bottes
            body(&mut g, LEATHER2, LEATHER, IVORY, BLUE, SKIN);
            g.b(2, 9, 8, 23, 1, 6, BLUE); g.bb(2, 9, 6, 12, 1, 6, BLUE); g.bb(4, 7, 6, 23, 6, 6, IVORY); g.b(2, 9, 23, 23, 1, 6, IVORY2); // le manteau long, ouvert sur la chemise
            for y in [20, 17] { g.b(5, 6, y, y, 7, 7, GOLD); } g.b(2, 9, 14, 14, 0, 7, GOLD2); g.b(5, 6, 14, 14, 7, 7, GOLD); // boutons, ceinture
            g.m(0, 1, 15, 15, 2, 4, GOLD); // les parements d'or aux manches
            g.bb(9, 10, 8, 13, 5, 7, LEATHER); g.bb(9, 10, 13, 13, 5, 7, LEATHER2); g.set(10, 11, 7, GOLD, false, true); for i in 0..9 { g.b(1 + i, 1 + i, 22 - i, 22 - i, 6, 6, LEATHER2); } // la sacoche, sa bandoulière
            face_of(&mut g, SKIN); hair(&mut g, HAIR_BR2, HAIR_BR, 0);
            g.b(1, 10, 29, 32, 0, 7, IVORY); g.b(2, 9, 32, 32, 1, 6, IVORY2); g.b(1, 10, 29, 29, 0, 7, GOLD); g.b(5, 6, 30, 30, 7, 7, GOLD); g.b(1, 10, 25, 28, 0, 1, IVORY2); // le turban, son cercle d'or, le voile sur la nuque
            for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, 7, 7, c); } g.b(3, 4, 27, 27, 7, 7, SKIN2); g.b(7, 8, 27, 27, 7, 7, SKIN2);
            g.b(4, 7, 25, 25, 7, 7, HAIR_BR2); // la barbe courte
        }
        2 => { // Artisan : barbe, lunettes de cuivre à verres de cristal sur le front, tablier de cuir, gants, outils à la ceinture
            body(&mut g, LEATHER2, DARK, IVORY2, IVORY2, SKIN);
            g.b(2, 9, 15, 23, 1, 6, IVORY2); g.bb(2, 9, 6, 22, 6, 6, LEATHER); g.b(2, 2, 6, 22, 6, 6, LEATHER2); g.b(9, 9, 6, 22, 6, 6, LEATHER2); // le tablier
            g.b(4, 7, 15, 18, 7, 7, LEATHER2); g.b(4, 7, 15, 15, 7, 7, GOLD2); // la poche du tablier
            g.b(2, 9, 14, 14, 0, 7, LEATHER2); g.b(5, 6, 14, 14, 7, 7, GOLD); g.bb(1, 1, 9, 13, 4, 5, STEEL); g.bb(10, 10, 10, 14, 4, 6, WOOD); // ceinture, marteau, clé
            g.m(0, 1, 13, 16, 1, 5, LEATHER2); // les gants
            hair(&mut g, HAIR_BR, HAIR_BR2, 0); g.b(2, 9, 25, 26, 6, 7, HAIR_BR); g.b(3, 8, 25, 25, 7, 7, HAIR_BR2); g.b(5, 6, 26, 26, 7, 7, LIP); // la barbe
            g.b(2, 9, 30, 30, 7, 7, BRONZE); g.gl(3, 4, 30, 30, 7, 7, CYAN); g.gl(7, 8, 30, 30, 7, 7, CYAN); g.b(2, 9, 30, 30, 0, 6, BRONZE); g.b(2, 9, 31, 32, 0, 7, HAIR_BR); // les lunettes sur le front
        }
        3 => { // Scientifique : cheveux blancs en bataille, monocle de cristal, longue blouse blanche à galons d'or et pans bleus, appareil au cristal sur la poitrine
            body(&mut g, DARK, DARK, BLUE, IVORY, SKIN);
            g.b(2, 9, 6, 23, 1, 6, IVORY); g.bb(2, 9, 4, 12, 1, 6, IVORY); g.bb(5, 6, 4, 22, 6, 6, BLUE); g.bb(4, 4, 4, 23, 6, 6, GOLD); g.bb(7, 7, 4, 23, 6, 6, GOLD); // la blouse, la fente bleue, les galons
            g.bb(2, 9, 4, 4, 1, 6, GOLD2); g.m(0, 1, 15, 16, 2, 4, GOLD); g.m(0, 1, 17, 18, 2, 4, BLUE); g.b(2, 9, 23, 23, 0, 7, IVORY2); g.m(3, 4, 21, 23, 6, 7, IVORY2); // l'ourlet, les manches, le col
            g.b(4, 7, 17, 20, 7, 7, GOLD2); g.gl(5, 6, 18, 19, 7, 7, CYAN); g.b(2, 9, 14, 14, 0, 7, BRONZE); // l'appareil d'Éther, la ceinture
            hair(&mut g, HAIR_W, HAIR_W2, 1); for (x, z) in [(2, 0), (4, 2), (6, 1), (8, 3), (9, 6), (3, 5), (7, 6)] { g.set(x, 32, z, HAIR_W2, false, false); g.set(x, 31, z, HAIR_W, false, false); }
            g.b(7, 9, 27, 29, 7, 7, GOLD2); g.gl(7, 8, 28, 28, 7, 7, CYAN); // le monocle
        }
        4 => { // Aristocrate : chignon brun et diadème d'or, longue robe ivoire à panneaux bleus et galons d'or, épaulettes d'or, gemme au col
            body(&mut g, GOLD2, IVORY, IVORY, IVORY, SKIN);
            g.bb(1, 10, 0, 12, 0, 7, IVORY); g.bb(2, 9, 13, 14, 1, 6, IVORY); g.bb(4, 7, 0, 14, 7, 7, BLUE); g.bb(3, 3, 0, 14, 7, 7, GOLD); g.bb(8, 8, 0, 14, 7, 7, GOLD); // la robe jusqu'au sol, le panneau bleu
            g.bb(1, 10, 0, 0, 0, 7, GOLD); g.mb(1, 1, 1, 12, 1, 6, BLUE2); // l'ourlet d'or, les plis bleus des côtés
            g.b(2, 9, 15, 15, 1, 6, GOLD); g.b(3, 8, 16, 21, 2, 5, IVORY); g.b(2, 9, 22, 23, 2, 5, IVORY2); g.b(4, 7, 16, 20, 6, 6, BLUE); // la taille, le corsage
            g.m(0, 1, 21, 23, 1, 5, GOLD); g.m(0, 1, 15, 18, 2, 4, IVORY2); g.gl(5, 6, 22, 23, 6, 6, CYAN); g.b(4, 7, 24, 24, 5, 6, GOLD); // épaulettes, manches, gemme, collier
            hair(&mut g, HAIR_BR, HAIR_BR2, 4); g.m(1, 1, 22, 28, 1, 5, HAIR_BR); g.b(4, 7, 32, 32, 2, 5, HAIR_BR2); g.b(4, 7, 32, 32, 2, 5, HAIR_BR); // longs cheveux sur les épaules
            g.b(2, 9, 31, 31, 6, 7, GOLD); g.b(4, 7, 32, 32, 6, 7, GOLD); g.b(5, 6, 33, 33, 7, 7, GOLD); g.gl(5, 6, 32, 33, 7, 7, CYAN); g.b(3, 8, 33, 34, 1, 4, HAIR_BR); g.b(4, 7, 35, 35, 2, 3, HAIR_BR2); // le diadème, le chignon
            for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, 7, 7, c); }
        }
        5 => { // Prêtre : capuche blanche bordée d'or, longue robe blanche à bandes d'or, cristal au front et sur la poitrine
            body(&mut g, IVORY2, IVORY, IVORY, IVORY, SKIN);
            g.bb(1, 10, 0, 14, 0, 7, IVORY); g.bb(5, 6, 0, 22, 7, 7, GOLD); g.bb(1, 10, 0, 0, 0, 7, GOLD); g.mb(1, 1, 1, 13, 0, 7, IVORY2); // la robe, la bande d'or
            g.b(1, 10, 15, 23, 1, 6, IVORY); g.b(2, 9, 14, 14, 1, 6, GOLD2); g.m(0, 1, 13, 22, 1, 5, IVORY); g.m(0, 1, 13, 14, 1, 5, GOLD); // les larges manches
            g.b(3, 8, 23, 23, 6, 7, GOLD); g.b(3, 3, 17, 23, 7, 7, GOLD); g.b(8, 8, 17, 23, 7, 7, GOLD); g.gl(5, 6, 19, 20, 7, 7, CYAN); // l'étole, le cristal
            hood(&mut g, IVORY, GOLD); face_of(&mut g, SKIN); g.clear(2, 9, 25, 30, 7, 7); g.b(3, 8, 25, 30, 6, 6, SKIN); for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, 6, 6, c); } g.b(5, 6, 26, 26, 6, 6, LIP); g.b(5, 6, 27, 27, 6, 6, SKIN2);
            g.gl(5, 6, 31, 31, 7, 7, CYAN); g.b(4, 7, 32, 32, 7, 7, GOLD); // le cristal au front de la capuche
        }
        6 => { // Garde : casque d'or à cimier bleu, cuirasse blanche et or, tunique bleue, gemme au cœur, épaulières, grèves d'or
            body(&mut g, GOLD2, IVORY2, IVORY, IVORY, SKIN);
            g.m(2, 4, 0, 6, 1, 6, GOLD); g.m(2, 4, 0, 0, 1, 6, GOLD2); g.m(2, 4, 3, 3, 1, 6, GOLD2); g.m(2, 4, 7, 12, 2, 5, BLUE); // les grèves, les jambes
            g.bb(2, 9, 9, 13, 1, 6, BLUE); g.bb(2, 9, 9, 9, 1, 6, GOLD); for x in [3, 5, 7, 9] { g.bb(x, x, 10, 13, 6, 6, GOLD2); } // la jupe à lambrequins
            g.b(2, 9, 14, 23, 1, 6, IVORY); g.b(2, 9, 14, 14, 0, 7, GOLD); g.b(4, 7, 17, 22, 7, 7, GOLD); g.gl(5, 6, 19, 20, 7, 7, CYAN); g.b(2, 9, 23, 23, 0, 7, GOLD2); // la cuirasse
            g.m(0, 1, 19, 23, 1, 5, GOLD); g.m(-1, 1, 21, 24, 1, 5, GOLD); g.m(0, 1, 13, 16, 2, 4, GOLD2); g.m(0, 1, 17, 18, 2, 4, IVORY); // épaulières, brassards
            g.b(2, 9, 25, 32, 0, 7, GOLD); g.b(3, 8, 25, 29, 7, 7, SKIN); face_of(&mut g, SKIN); g.b(2, 2, 25, 32, 7, 7, GOLD); g.b(9, 9, 25, 32, 7, 7, GOLD); g.b(2, 9, 30, 32, 7, 7, GOLD); g.b(5, 6, 25, 29, 7, 7, GOLD2); g.b(5, 6, 26, 26, 7, 7, LIP);
            for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, 7, 7, c); } g.b(2, 9, 30, 30, 0, 7, GOLD2); g.gl(5, 6, 31, 31, 7, 7, CYAN); // le casque, le nasal, la gemme
            g.b(5, 6, 33, 34, 1, 7, BLUE); g.b(5, 6, 35, 35, 0, 5, BLUE); g.b(5, 6, 33, 33, 0, 0, BLUE); g.b(5, 6, 33, 33, 7, 7, GOLD2); // le cimier, une crête bleue qui retombe dans le dos
        }
        7 => { // Garde d'élite : armure bleu nuit et or, plus lourde, cristaux d'Éther, cape bleue, casque à cimier
            body(&mut g, BLUE2, BLUE2, BLUE, BLUE, SKIN);
            g.m(1, 4, 0, 7, 1, 6, BLUE); g.m(1, 4, 0, 0, 1, 6, GOLD2); g.m(1, 4, 7, 7, 1, 6, GOLD); g.mg(2, 2, 5, 5, 6, 6, CYAN); g.m(2, 4, 8, 12, 2, 5, BLUE2); // les grèves, les genouillères
            g.bb(1, 10, 9, 13, 1, 6, BLUE); g.bb(1, 10, 9, 9, 1, 6, GOLD); for x in [2, 4, 7, 9] { g.bb(x, x, 10, 13, 6, 6, GOLD); }
            g.b(1, 10, 14, 23, 1, 6, BLUE); g.b(1, 10, 14, 14, 0, 7, GOLD); g.b(3, 8, 16, 22, 7, 7, GOLD); g.b(4, 7, 17, 21, 7, 7, BLUE); g.gl(5, 6, 18, 20, 7, 7, CYAN); // la cuirasse, son blason
            g.m(-1, 1, 19, 25, 0, 6, GOLD); g.m(-1, 1, 20, 24, 1, 5, BLUE); g.mg(0, 0, 22, 22, 6, 6, CYAN); g.m(0, 1, 13, 18, 1, 5, BLUE); g.m(0, 1, 13, 14, 1, 5, GOLD); // les épaulières, les gantelets
            g.bb(1, 10, 2, 24, 0, 0, BLUE2); g.bb(1, 10, 2, 2, 0, 0, GOLD); // la cape dans le dos
            g.b(2, 9, 25, 32, 0, 7, BLUE); g.b(3, 8, 25, 29, 7, 7, SKIN); face_of(&mut g, SKIN); g.b(2, 2, 25, 32, 7, 7, GOLD); g.b(9, 9, 25, 32, 7, 7, GOLD); g.b(2, 9, 30, 32, 7, 7, GOLD); g.b(5, 6, 26, 29, 7, 7, GOLD); g.b(5, 6, 25, 25, 7, 7, LIP);
            for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, 7, 7, c); } g.gl(5, 6, 31, 31, 7, 7, CYAN); g.b(4, 7, 33, 33, 1, 6, GOLD2); g.b(5, 6, 34, 35, 0, 7, BLUE); g.b(5, 6, 36, 36, 1, 5, BLUE); g.gl(5, 6, 33, 33, 7, 7, CYAN); g.mg(2, 2, 29, 29, 6, 6, CYAN); // le haut cimier
        }
        8 => { // Rebelle : capuche brune, foulard vert sur le bas du visage, manteau de cuir usé, sangles, bottes
            body(&mut g, LEATHER2, [0.36, 0.3, 0.22], [0.42, 0.33, 0.22], LEATHER, SKIN);
            g.b(1, 10, 6, 23, 1, 6, LEATHER); g.bb(1, 10, 5, 12, 1, 6, LEATHER); g.bb(5, 6, 5, 14, 6, 6, [0.36, 0.3, 0.22]); for x in [1, 4, 7, 10] { g.bb(x, x, 5, 5, 1, 6, LEATHER2); } // le manteau aux pans effrangés
            g.b(1, 10, 14, 14, 0, 7, LEATHER2); g.b(5, 6, 14, 14, 7, 7, BRONZE); for i in 0..9 { g.b(9 - i, 9 - i, 15 + i, 15 + i, 6, 7, LEATHER2); } g.b(2, 3, 17, 18, 7, 7, LEATHER2); // ceinture, bandoulière, poche
            g.m(0, 1, 13, 15, 1, 5, LEATHER2);
            hood(&mut g, LEATHER, LEATHER2); face_of(&mut g, SKIN); g.clear(2, 9, 25, 30, 7, 7); g.b(3, 8, 25, 30, 6, 6, SKIN); for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, 6, 6, c); }
            g.b(2, 9, 23, 26, 2, 7, GREEN); g.b(3, 8, 24, 26, 7, 7, dk(GREEN, 0.85)); g.b(1, 10, 21, 23, 1, 6, GREEN); g.bb(8, 9, 16, 22, 7, 7, GREEN); // le foulard, son pan
        }
        9 => { // Transcendant : cheveux blancs, robe pourpre et noire parcourue de runes violettes, cristaux violets aux épaules
            body(&mut g, PURPLE2, PURPLE2, PURPLE2, PURPLE, [0.86, 0.76, 0.82]);
            g.bb(1, 10, 0, 14, 0, 7, PURPLE2); g.bb(4, 7, 0, 14, 7, 7, PURPLE); g.bb(3, 3, 0, 14, 7, 7, GOLD2); g.bb(8, 8, 0, 14, 7, 7, GOLD2); g.bb(1, 10, 0, 0, 0, 7, GOLD2);
            for (x, y) in [(5, 3), (6, 6), (5, 9), (6, 12), (2, 4), (9, 7), (2, 10), (9, 2)] { g.set(x, y, if x == 2 || x == 9 { 0 } else { 7 }, VIOLET, true, true); } // les runes de la robe
            g.b(2, 9, 15, 23, 1, 6, PURPLE2); g.b(4, 7, 15, 22, 7, 7, PURPLE); g.gl(5, 6, 17, 17, 7, 7, VIOLET); g.gl(5, 6, 20, 20, 7, 7, VIOLET); g.b(2, 9, 15, 15, 1, 6, GOLD2); g.b(3, 8, 23, 23, 6, 7, GOLD2);
            g.m(0, 1, 13, 22, 1, 5, PURPLE); g.m(0, 1, 13, 14, 1, 5, PURPLE2); g.mg(0, 0, 16, 16, 5, 5, VIOLET);
            g.mg(-1, 1, 22, 26, 2, 4, VIOLET); g.m(-1, 1, 21, 21, 1, 5, PURPLE2); // les cristaux des épaules
            face_of(&mut g, [0.86, 0.76, 0.82]); hair(&mut g, HAIR_W, HAIR_W2, 3); for (x, z) in [(2, 0), (5, 2), (8, 1), (9, 5), (3, 6)] { g.set(x, 32, z, HAIR_W2, false, false); }
            g.gl(4, 4, 28, 28, 7, 7, VIOLET); g.gl(7, 7, 28, 28, 7, 7, VIOLET); g.gl(5, 6, 30, 30, 7, 7, VIOLET); // les yeux et la marque qui luisent
        }
        10 => { // Souverain : couronne d'or à gemmes, manteau d'hermine blanc, robe bleue galonnée d'or, longue cape bleue
            body(&mut g, GOLD2, BLUE, BLUE, dk(BLUE, 0.78), SKIN);
            g.bb(1, 10, 0, 14, 1, 7, BLUE); g.bb(4, 7, 0, 14, 7, 7, IVORY); g.bb(3, 3, 0, 14, 7, 7, GOLD); g.bb(8, 8, 0, 14, 7, 7, GOLD); g.bb(1, 10, 0, 0, 1, 7, GOLD); // la robe
            g.bb(0, 11, 0, 23, 0, 0, BLUE2); g.bb(0, 11, 0, 0, 0, 0, GOLD); g.mb(0, 0, 1, 22, 0, 4, BLUE2); // la cape, jusqu'au sol
            g.b(2, 9, 15, 23, 1, 6, BLUE); g.b(4, 7, 15, 22, 7, 7, IVORY); g.b(2, 9, 15, 15, 1, 6, GOLD); g.gl(5, 6, 20, 21, 7, 7, CYAN); g.b(4, 7, 19, 22, 7, 7, GOLD); g.gl(5, 6, 20, 21, 7, 7, CYAN);
            g.b(0, 11, 21, 24, 0, 7, FUR); g.b(2, 9, 24, 24, 1, 6, FUR); for (x, y, z) in [(1, 22, 7), (4, 23, 7), (7, 22, 7), (10, 23, 7), (2, 21, 0), (6, 23, 0), (9, 22, 0), (0, 23, 3), (11, 22, 4)] { g.set(x, y, z, DARK, false, false); } g.m(0, 1, 13, 20, 1, 5, dk(BLUE, 0.78)); g.m(0, 1, 13, 13, 1, 5, GOLD); // l'hermine et ses mouchetures
            g.clear(4, 7, 23, 24, 7, 7); g.b(4, 7, 24, 24, 5, 6, SKIN); g.gl(5, 6, 22, 22, 7, 7, CYAN);
            hair(&mut g, HAIR_W, HAIR_W2, 2); g.b(2, 9, 25, 26, 6, 7, HAIR_W); g.b(5, 6, 26, 26, 7, 7, LIP); // cheveux et barbe blancs
            g.b(2, 9, 31, 32, 0, 7, GOLD); g.clear(3, 8, 32, 32, 1, 6); for (x, z) in [(2, 0), (2, 7), (9, 0), (9, 7), (5, 7), (6, 7), (5, 0), (6, 0), (2, 3), (9, 4)] { g.b(x, x, 33, if x == 5 || x == 6 { 35 } else { 34 }, z, z, GOLD); } g.gl(5, 6, 34, 34, 7, 7, CYAN); g.gl(5, 6, 31, 31, 7, 7, CYAN); g.gl(2, 2, 31, 31, 4, 4, CYAN); g.gl(9, 9, 31, 31, 4, 4, CYAN); g.b(2, 9, 31, 31, 7, 7, GOLD2); g.gl(5, 6, 31, 31, 7, 7, CYAN); // la couronne
            for (x, c) in [(3, EYE_W), (4, IRIS), (7, IRIS), (8, EYE_W)] { g.b(x, x, 28, 29, 7, 7, c); }
        }
        12 => { // Naelia : jeune ingénieure du Puits ; cheveux auburn en queue de cheval, lunettes d'Éther relevées sur le front,
                // gilet de travail bleu sur une tunique ivoire, ceinture d'outils de bronze, gants sans doigts, pendentif de cristal
            let hair_a: C = [0.5, 0.2, 0.1]; let hair_a2: C = [0.36, 0.13, 0.06];
            body(&mut g, LEATHER2, [0.22, 0.2, 0.24], IVORY, IVORY, SKIN);
            g.b(2, 9, 15, 23, 1, 6, BLUE); g.b(4, 7, 15, 23, 6, 6, IVORY); g.b(3, 3, 15, 23, 6, 6, GOLD2); g.b(8, 8, 15, 23, 6, 6, GOLD2); // le gilet ouvert
            g.b(2, 9, 13, 14, 1, 6, BRONZE); g.b(5, 6, 14, 14, 7, 7, GOLD); g.bb(1, 1, 10, 13, 3, 5, BRONZE); g.bb(10, 10, 9, 13, 3, 5, STEEL); g.bb(2, 3, 11, 12, 6, 6, LEATHER); // ceinture, outils, poche
            g.m(0, 1, 13, 15, 1, 5, BRONZE); g.m(0, 1, 16, 18, 2, 4, SKIN); // gants sans doigts, avant-bras nus
            g.b(5, 6, 22, 22, 7, 7, GOLD2); g.gl(5, 6, 21, 21, 7, 7, CYAN); // le pendentif
            hair(&mut g, hair_a, hair_a2, 1); g.b(4, 7, 26, 31, 0, 0, hair_a); g.b(5, 6, 17, 25, 0, 1, hair_a); g.b(5, 6, 24, 24, 0, 1, GOLD2); // la queue de cheval, son anneau
            g.b(2, 9, 31, 31, 7, 7, BRONZE); g.gl(3, 4, 31, 31, 7, 7, CYAN); g.gl(7, 8, 31, 31, 7, 7, CYAN); g.b(2, 9, 31, 31, 1, 6, BRONZE); // les lunettes relevées
            g.b(3, 3, 26, 26, 7, 7, [0.86, 0.55, 0.48]); g.b(8, 8, 26, 26, 7, 7, [0.86, 0.55, 0.48]); // les joues
        }
        13 => { // NEXUS : un automate de la Forge des Titans ; corps de bronze riveté, membres d'acier, tête en caisson à visière
                // sombre barrée d'un œil cyan, cœur d'Éther qui luit dans la poitrine, épaulières d'or, une antenne
            let (dark, plate): (C, C) = ([0.16, 0.15, 0.17], [0.42, 0.3, 0.14]);
            body(&mut g, dk(STEEL, 0.6), STEEL, BRONZE, STEEL, STEEL);
            g.b(2, 9, 25, 32, 0, 7, plate); g.b(2, 9, 27, 30, 7, 7, dark); g.gl(3, 8, 28, 28, 7, 7, CYAN); g.b(2, 9, 25, 25, 1, 7, dk(plate, 0.8)); g.b(3, 8, 32, 32, 1, 6, BRONZE); // la tête, sa visière, l'œil
            g.b(5, 6, 33, 34, 3, 4, dk(STEEL, 0.7)); g.gl(5, 6, 35, 35, 3, 4, CYAN); // l'antenne
            g.b(4, 7, 17, 21, 6, 6, plate); g.gl(5, 6, 18, 20, 6, 6, CYAN); g.b(2, 9, 15, 15, 1, 6, dk(plate, 0.75)); // le cœur d'Éther, la ceinture
            g.m(0, 2, 21, 24, 1, 5, GOLD2); g.m(0, 1, 18, 18, 2, 4, dark); g.m(2, 4, 7, 7, 1, 6, dark); // épaulières, coudes, genoux
            for (x, y) in [(3, 22), (8, 22), (3, 16), (8, 16)] { g.b(x, x, y, y, 6, 6, GOLD); } // les rivets
        }
        14 => { // un géant forgeron de la Forge des Titans (un cyclope, à la manière de ceux d'Héphaïstos) : torse nu, peau
                // tannée par le feu, un seul œil ambré sous un front lourd, crâne nu, barbe noire ; tablier de cuir, brassards
                // de fer ; un marteau à la main droite, qui pend jusqu'aux genoux
            let sk: C = [0.6, 0.4, 0.29]; let (cuir, fer, barbe): (C, C, C) = ([0.36, 0.22, 0.12], [0.3, 0.3, 0.33], [0.13, 0.09, 0.08]);
            body(&mut g, [0.2, 0.15, 0.12], [0.3, 0.22, 0.16], sk, sk, sk);
            g.b(3, 8, 28, 29, 7, 7, sk); g.b(4, 7, 28, 30, 7, 7, EYE_W); g.b(5, 6, 28, 29, 7, 7, [0.9, 0.5, 0.1]); g.b(5, 5, 29, 29, 7, 7, [0.25, 0.1, 0.02]); g.b(3, 8, 31, 31, 7, 7, dk(sk, 0.68)); // l'œil unique, le front
            g.b(3, 8, 23, 26, 7, 7, barbe); g.b(4, 7, 22, 22, 7, 7, barbe); g.b(5, 6, 26, 26, 7, 7, [0.45, 0.15, 0.12]); g.m(2, 2, 26, 29, 6, 7, barbe); // la barbe, la bouche
            g.b(3, 8, 6, 21, 6, 6, cuir); g.b(3, 3, 19, 23, 6, 6, dk(cuir, 0.8)); g.b(8, 8, 19, 23, 6, 6, dk(cuir, 0.8)); g.b(2, 9, 14, 14, 1, 6, dk(cuir, 0.7)); g.b(5, 6, 14, 14, 6, 6, fer); // le tablier, ses bretelles, la ceinture
            g.m(0, 1, 15, 17, 2, 4, fer); g.b(2, 9, 18, 18, 2, 5, dk(sk, 0.9)); // les brassards ; l'ombre des pectoraux
            g.b(0, 0, 4, 12, 3, 3, [0.35, 0.24, 0.14]); g.b(-1, 1, 1, 4, 1, 5, fer); g.b(-1, 1, 4, 4, 1, 5, dk(fer, 0.7)); // le marteau : le manche, la masse
        }
        _ => { // Aethérien corrompu : peau grise et violacée fendue de lueurs violettes, cheveux pâles en désordre, robe sombre en lambeaux
            let sk: C = [0.5, 0.44, 0.56];
            body(&mut g, PURPLE2, [0.24, 0.17, 0.26], [0.3, 0.2, 0.3], [0.23, 0.15, 0.24], sk);
            g.bb(1, 10, 2, 14, 1, 6, [0.3, 0.2, 0.3]); for (x, y0) in [(1, 0), (3, 2), (5, 1), (7, 3), (9, 0), (10, 2)] { g.bb(x, x, y0, 4, 6, 6, [0.24, 0.16, 0.24]); g.clear(x + 1, x + 1, 2, 3, 6, 6); } // les lambeaux
            g.b(2, 9, 15, 23, 1, 6, [0.3, 0.2, 0.3]); g.b(2, 9, 14, 14, 1, 6, LEATHER2); g.b(4, 7, 16, 22, 7, 7, [0.24, 0.16, 0.24]);
            for (x, y, z) in [(5, 18, 7), (6, 19, 7), (5, 20, 7), (4, 21, 7), (7, 17, 7), (2, 9, 6), (8, 6, 6), (0, 18, 4), (11, 16, 4), (1, 20, 4), (10, 21, 4)] { g.set(x, y, z, VIOLET, true, y < 15); } // les fissures qui luisent
            face_of(&mut g, sk); g.gl(4, 4, 28, 28, 7, 7, VIOLET); g.gl(7, 7, 28, 28, 7, 7, VIOLET); g.gl(3, 3, 26, 27, 7, 7, VIOLET); g.gl(8, 8, 29, 30, 7, 7, VIOLET);
            hair(&mut g, [0.7, 0.68, 0.66], [0.55, 0.53, 0.55], 2); for (x, z) in [(2, 0), (4, 3), (7, 1), (9, 5), (3, 6), (8, 7)] { g.set(x, 32, z, [0.55, 0.53, 0.55], false, false); }
        }
    }
    thick_arms(&mut g); g
}
/// Des bras plus larges (pas plus profonds) : chaque bras gagne un voxel vers l'extérieur, recopié de la face qu'il
/// prolonge (la manche, le brassard, la main gardent leurs couleurs) ; ce qui y est déjà (une épaulière) reste.
fn thick_arms(g: &mut G) {
    // ce qu'on recopie : le voxel lui-même, sauf une lueur (une fissure, une rune) qu'on ne répète pas : on prend alors son voisin
    let src = |g: &G, x: i32, y: i32, z: i32| -> Option<Vox> { let v = g.get(x, y, z)?; if v.body { return None; } if !v.glow { return Some(v); }
        [(0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)].iter().find_map(|&(dx, dy, dz)| g.get(x + dx, y + dy, z + dz).filter(|n| !n.glow && !n.body)) };
    for y in 13..=24 { for z in 0..Z as i32 { for (from, to) in [(0, -1), (11, 12)] {
        if g.get(to, y, z).is_none() { if let Some(v) = src(g, from, y, z) { g.set(to, y, z, v.c, v.glow, false); } }
    } } }
}

/// La pièce d'un voxel : 0 corps, 1 tête, 2 bras droit, 3 bras gauche, 4 jambe droite, 5 jambe gauche.
fn part_of(k: usize, x: i32, y: i32, v: &Vox) -> usize {
    if k == GEANT && x <= 1 && y < 13 { return 2; } // le marteau du géant, dans sa main droite
    if y >= 25 || (y == 24 && (2..=9).contains(&x)) { return 1; } if v.body { return if y <= 12 { 7 } else { 0 }; } // (la jupe, la robe sous les hanches : sur les genoux quand on s'assied)
    if (13..=24).contains(&y) && x <= 1 { return 2; } if (13..=24).contains(&y) && x >= 10 { return 3; }
    if y <= 12 { return if x <= 5 { 4 } else { 5 }; } 0
}
/// Le pivot de chaque pièce, en voxels : là où elle s'articule (la septième, l'aura, est au sol sous les pieds).
const PIVOT: [[f64; 3]; 8] = [[6.0, 0.0, 4.0], [6.0, 24.0, 4.0], [0.5, 23.0, 3.5], [11.5, 23.0, 3.5], [3.5, 13.0, 3.5], [8.5, 13.0, 3.5], [6.0, 0.0, 4.0], [6.0, 13.0, 3.5]];
/// L'aura des puissants : un cercle de signes d'Éther qui luit au sol sous leurs pas et tourne lentement — cyan pour
/// l'aristocrate, le prêtre, le garde d'élite et le souverain (or pâle pour lui), violet pour le transcendant.
fn aura_of(k: usize) -> Option<(C, f64)> { match k { 4 => Some((CYAN, 0.75)), 5 => Some((CYAN, 0.8)), 7 => Some((CYAN, 0.7)), 9 => Some((VIOLET, 0.85)), 10 => Some(([1.4, 1.15, 0.55], 1.0)), _ => None } }
fn aura(k: usize) -> VBuf {
    let mut o = VBuf::new(64); let Some((c, r)) = aura_of(k) else { return o }; let (kd, h) = (kind::EMIT, 0.02);
    let mut sq = |x: f64, z: f64, s: f64| face(&mut o, [x - s, h, z + s, x + s, h, z + s, x + s, h, z - s, x - s, h, z - s], [0.0, 1.0, 0.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, 255.0, kd);
    for i in 0..28 { let a = i as f64 / 28.0 * std::f64::consts::TAU; sq(a.cos() * r, a.sin() * r, 0.035); } // le cercle
    for i in 0..6 { let a = i as f64 / 6.0 * std::f64::consts::TAU + 0.26; for j in 0..3 { let rr = r * (0.55 + 0.12 * j as f64); sq(a.cos() * rr, a.sin() * rr, 0.03); } } // six rayons de signes
    o
}

/// Les six pièces de l'archétype `k`, faces cachées retirées (un voxel ne montre que ses faces au contact de l'air).
fn mesh(k: usize) -> [VBuf; 8] {
    let g = model(k); let mut out: [VBuf; 8] = std::array::from_fn(|_| VBuf::new(800)); out[6] = aura(k);
    for y in 0..Y as i32 { for z in 0..Z as i32 { for x in -1..X as i32 - 1 { let Some(v) = g.get(x, y, z) else { continue };
        let p = part_of(k, x, y, &v); let pv = PIVOT[p]; let (x0, y0, z0) = ((x as f64 - pv[0]) * V, (y as f64 - pv[1]) * V, (z as f64 - pv[2]) * V); let (x1, y1, z1) = (x0 + V, y0 + V, z0 + V);
        let (kd, l) = if v.glow { (kind::EMIT, 255.0) } else { (kind::FLAT, 0.0) };
        // une face se montre si la voisine est vide, ou appartient à une autre pièce (qui peut s'écarter en bougeant)
        let open = |dx: i32, dy: i32, dz: i32| g.get(x + dx, y + dy, z + dz).is_none_or(|n| part_of(k, x + dx, y + dy, &n) != p);
        let o = &mut out[p]; let c = v.c;
        if open(0, 1, 0) { face(o, [x0, y1, z1, x1, y1, z1, x1, y1, z0, x0, y1, z0], [0.0, 1.0, 0.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, l, kd); }
        if open(0, -1, 0) { face(o, [x0, y0, z0, x1, y0, z0, x1, y0, z1, x0, y0, z1], [0.0, -1.0, 0.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, l, kd); }
        if open(0, 0, 1) { face(o, [x0, y0, z1, x1, y0, z1, x1, y1, z1, x0, y1, z1], [0.0, 0.0, 1.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, l, kd); }
        if open(0, 0, -1) { face(o, [x1, y0, z0, x0, y0, z0, x0, y1, z0, x1, y1, z0], [0.0, 0.0, -1.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, l, kd); }
        if open(1, 0, 0) { face(o, [x1, y0, z1, x1, y0, z0, x1, y1, z0, x1, y1, z1], [1.0, 0.0, 0.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, l, kd); }
        if open(-1, 0, 0) { face(o, [x0, y0, z0, x0, y0, z1, x0, y1, z1, x0, y1, z0], [-1.0, 0.0, 0.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, l, kd); }
    } } }
    out
}
const PART: [&str; 8] = ["Corps", "Tete", "BrasD", "BrasG", "JambeD", "JambeG", "Aura", "Jupe"];
fn part_name(k: usize, p: usize) -> &'static str { static N: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new(); &N.get_or_init(|| (0..20 * 8).map(|i| format!("aeth{}{}", PART[i % 8], i / 8)).collect())[k * 8 + p] }
/// La nappe de pique-nique : un carré de 2,4 blocs à carreaux rouges et blancs, posé à plat, avec son panier d'osier
/// (anse comprise), une miche et une cruche.
fn nappe() -> VBuf {
    let mut o = VBuf::new(400); let (h, n, s) = (0.015, 8, 2.4 / 8.0);
    for j in 0..n { for i in 0..n { let (x, z) = (-1.2 + i as f64 * s, -1.2 + j as f64 * s); let c = if (i + j) % 2 == 0 { [0.78, 0.16, 0.14] } else { [0.95, 0.93, 0.88] };
        face(&mut o, [x, h, z + s, x + s, h, z + s, x + s, h, z, x, h, z], [0.0, 1.0, 0.0], 0.0, 0.0, 255.0, 255.0, c, 255.0, 0.0, kind::FLAT); } }
    let mut bx = |a: [f64; 3], b: [f64; 3], c: C| crate::actors::b(&mut o, [a[0], a[1], a[2], b[0], b[1], b[2]], c);
    bx([0.35, h, 0.3], [0.8, 0.28, 0.62], [0.62, 0.45, 0.24]); bx([0.35, 0.28, 0.3], [0.8, 0.31, 0.62], [0.5, 0.34, 0.16]); // le panier
    bx([0.55, 0.31, 0.3], [0.6, 0.46, 0.34], [0.5, 0.34, 0.16]); bx([0.55, 0.31, 0.58], [0.6, 0.46, 0.62], [0.5, 0.34, 0.16]); bx([0.55, 0.42, 0.3], [0.6, 0.46, 0.62], [0.5, 0.34, 0.16]); // l'anse
    bx([-0.6, h, -0.5], [-0.25, 0.14, -0.3], [0.76, 0.52, 0.26]); bx([-0.15, h, 0.45], [0.0, 0.26, 0.6], [0.36, 0.5, 0.72]); // la miche, la cruche
    o
}
/// Les pièces de tous les archétypes, et la nappe, pour le tampon des modèles.
pub fn parts() -> Vec<(&'static str, VBuf)> { let mut o = Vec::new(); for k in 0..20 { for (p, v) in mesh(k).into_iter().enumerate() { o.push((part_name(k, p), v)); } } o.push(("aethNappe", nappe())); for (n, c, g) in MARQUES { o.push((n, marque(c, g))); } o }
/// Les marques de vigilance au-dessus des gardes : un point d'interrogation jaune (soupçon), orange (enquête), un point
/// d'exclamation rouge (alerte, combat, recherche) ; lumineuses, pour se lire de loin.
pub const MARQUES: [(&str, C, &str); 3] = [("aethSoupcon", [1.6, 1.4, 0.3], ".##.|#..#|..#.|....|..#."), ("aethEnquete", [1.7, 0.8, 0.2], ".##.|#..#|..#.|....|..#."), ("aethAlerte", [1.8, 0.25, 0.2], ".##.|.##.|.##.|....|.##.")];
fn marque(c: C, glyph: &str) -> VBuf {
    let mut o = VBuf::new(80); let s = 0.075;
    for (j, row) in glyph.split('|').enumerate() { for (i, ch) in row.chars().enumerate() { if ch != '#' { continue; } let (x, y) = ((i as f64 - 2.0) * s, (4 - j) as f64 * s);
        crate::mesher::bx(&mut o, x, y, -s * 0.5, x + s, y + s, s * 0.5, c[0], c[1], c[2], 0.0, 255.0, 255.0, kind::EMIT, true, 0.0, 255.0); } }
    o
}

/// La grille d'un archétype, voxel par voxel (outil de contrôle) : (x, y, z, couleur, luit).
pub fn voxels(k: usize) -> Vec<(i32, i32, i32, C, bool)> { let g = model(k); let mut o = Vec::new(); for y in 0..Y as i32 { for z in 0..Z as i32 { for x in -1..X as i32 - 1 { if let Some(v) = g.get(x, y, z) { o.push((x, y, z, v.c, v.glow)); } } } } o }

/// Un habitant qui marche : il va de `a` à `b` et revient, s'arrête un moment au bout ; ou se tient immobile (`a == b`).
#[derive(Clone, Debug)]
pub struct Walker { pub kind: u8, pub a: [f64; 2], pub b: [f64; 2], pub t: f64, pub dir: f64, pub speed: f64, pub pause: f64, pub phase: f64, pub p: [f64; 3], pub yaw: f64, pub moving: bool, pub seed: u32,
    /// pour qui flâne dans les rues : sa case (locale) et sa direction ; il va de case en case, sans tronçon fixe
    pub roam: Option<[i32; 4]>,
    /// la pose : 0 debout (ou en marche), 1 assis sur un bloc (un muret, une marche, un rebord), 2 assis par terre,
    /// 3 allongé sur le dos ; 4 cherche un bloc où s'asseoir (au premier pas), 9 une nappe de pique-nique (pas un habitant)
    pub pose: u8,
    /// sa maison : la case de la rue devant sa porte (locale) ; le soir il y rentre à pied, le matin il en ressort
    pub maison: Option<[i32; 2]>,
    /// chez lui (rentré pour la nuit), et depuis combien de pas il cherche sa porte
    pub dedans: bool, pub cherche: u16,
    /// rentré chez lui : les cases de sa maison où l'on tient debout, son lit, ses sièges, et ce qu'il y fait
    pub chez: Option<Box<Chez>> }

/// La vie dans la maison : les cases (monde) où l'on tient debout, de pièce en pièce et d'étage en étage par les
/// escaliers, leurs voisines, les lits et les sièges ; le chemin en cours et ce qu'on fera au bout.
#[derive(Clone, Debug, Default)]
pub struct Chez { pub cases: Vec<[i32; 3]>, voisins: Vec<Vec<usize>>, lits: Vec<(usize, [f64; 3], f64)>, sieges: Vec<(usize, [f64; 3], f64)>,
    chemin: Vec<usize>, ici: usize, but: u8, pub attente: f64, pas: f64 }
impl Chez { /** (outil de contrôle) : cases où l'on tient debout, lits, sièges */ pub fn compte(&self) -> (usize, usize, usize) { (self.cases.len(), self.lits.len(), self.sieges.len()) } }
/// Le bâtiment dont la porte donne sur la case `m` (locale), s'il y en a un à deux cases près.
fn batiment_de(m: [i32; 2]) -> Option<&'static crate::aetheria::Inst> {
    static IDX: std::sync::OnceLock<std::collections::HashMap<[i32; 2], usize>> = std::sync::OnceLock::new();
    let cad = crate::aetheria::cadastre(); let idx = IDX.get_or_init(|| cad.iter().enumerate().map(|(i, b)| (b.acces, i)).collect());
    if let Some(&i) = idx.get(&m) { return Some(&cad[i]); }
    (-2..=2).flat_map(|a| (-2..=2).map(move |b| [m[0] + a, m[1] + b])).find_map(|k| idx.get(&k)).map(|&i| &cad[i])
}
/// Relève l'intérieur d'une maison (ses morceaux doivent être chargés) : où l'on tient debout, les lits, les sièges.
fn releve(world: &impl crate::player::Voxels, b: &crate::aetheria::Inst) -> Option<Chez> {
    let c = crate::aetheria::DIMS[0].center; let nom = |x: i32, y: i32, z: i32| world.get(x, y, z).map(|k| crate::bois::sans(crate::blocks::BLOCKS[k as usize].name).1);
    let plein = |x: i32, y: i32, z: i32| world.get(x, y, z).map(|k| k != 0 && crate::blocks::is_solid(k) && !crate::bois::sans(crate::blocks::BLOCKS[k as usize].name).1.starts_with("door"));
    let (y0, y1) = (b.y + 1, b.y + b.h + 1); let mut cases = Vec::new(); let mut ou: std::collections::HashMap<[i32; 3], usize> = Default::default();
    for z in b.r[1] + c[1]..=b.r[3] + c[1] { for x in b.r[0] + c[0]..=b.r[2] + c[0] { for y in y0..=y1 {
        if plein(x, y - 1, z)? && !plein(x, y, z)? && !plein(x, y + 1, z)? { ou.insert([x, y, z], cases.len()); cases.push([x, y, z]); } } } }
    if cases.len() < 4 { return None; }
    let voisins: Vec<Vec<usize>> = cases.iter().map(|q| { let mut v = Vec::new(); for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for dy in [0, 1, -1] {
        if let Some(&j) = ou.get(&[q[0] + dx, q[1] + dy, q[2] + dz]) { if dy == 1 && plein(q[0], q[1] + 2, q[2]).unwrap_or(true) { continue; } if dy == -1 && plein(q[0] + dx, q[1] + 1, q[2] + dz).unwrap_or(true) { continue; } v.push(j); break; } } } v }).collect();
    let (mut lits, mut sieges) = (Vec::new(), Vec::new());
    for z in b.r[1] + c[1]..=b.r[3] + c[1] { for x in b.r[0] + c[0]..=b.r[2] + c[0] { for y in y0..=y1 { let Some(n) = nom(x, y, z) else { continue };
        let lit = n.starts_with("bed"); let siege = n.starts_with("chair") || n.starts_with("stool") || n.starts_with("bench") || n.starts_with("armchair");
        if !lit && !siege { continue; } if plein(x, y + 1, z).unwrap_or(true) { continue; }
        // la case d'où l'on s'y installe : une voisine où l'on tient debout, au même niveau
        let Some((k, (dx, dz))) = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().find_map(|&(dx, dz)| ou.get(&[x + dx, y, z + dz]).map(|&k| (k, (dx, dz)))) else { continue };
        let yaw = (dx as f64).atan2(dz as f64); let p = [x as f64 + 0.5, y as f64 + if lit { 0.56 } else { 0.5 }, z as f64 + 0.5];
        if lit { lits.push((k, p, yaw + std::f64::consts::FRAC_PI_2)); } else { sieges.push((k, p, yaw)); } } } }
    Some(Chez { cases, voisins, lits, sieges, ..Default::default() })
}
/// Le chemin le plus court (en cases) de `a` à `b` dans la maison, sans `a`.
fn chemin(ch: &Chez, a: usize, b: usize) -> Vec<usize> {
    let mut venu = vec![usize::MAX; ch.cases.len()]; venu[a] = a; let mut file = std::collections::VecDeque::from([a]);
    while let Some(i) = file.pop_front() { if i == b { break; } for &j in &ch.voisins[i] { if venu[j] == usize::MAX { venu[j] = i; file.push_back(j); } } }
    if venu[b] == usize::MAX { return Vec::new(); } let mut o = vec![b]; let mut i = b; while venu[i] != a { i = venu[i]; o.push(i); } o.reverse(); o
}
/// Un pas de la vie chez soi : il va de pièce en pièce, s'assied un moment, et se couche quand la nuit est bien avancée.
fn chez_soi(w: &mut Walker, dt: f64, nuit: f64) {
    let Some(ch) = w.chez.as_deref_mut() else { return };
    let seed = w.seed as i32; let pos = |i: usize| { let q = ch.cases[i]; [q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5] };
    if let Some(&j) = ch.chemin.first() { // en marche vers la case suivante
        let (a, b) = (pos(ch.ici), pos(j)); ch.pas += dt * 1.6; w.pose = 0; w.moving = true; w.phase += dt * 5.5;
        let t = ch.pas.min(1.0); w.p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; if (b[0] - a[0]).abs() + (b[2] - a[2]).abs() > 0.01 { w.yaw = (b[0] - a[0]).atan2(b[2] - a[2]); }
        if ch.pas >= 1.0 { ch.pas = 0.0; ch.ici = j; ch.chemin.remove(0);
            if ch.chemin.is_empty() { // arrivé : au lit, sur son siège, ou debout un moment
                let lit = ch.lits.iter().find(|l| l.0 == j).copied(); let siege = ch.sieges.iter().find(|l| l.0 == j).copied();
                match (ch.but, lit, siege) { (1, Some(l), _) => { w.p = l.1; w.yaw = l.2; w.pose = 3; ch.attente = 1e9; }
                    (2, _, Some(s)) => { w.p = s.1; w.yaw = s.2; w.pose = 1; ch.attente = 20.0 + 50.0 * crate::noise::hash_float(seed, j as i32, 61, 1); }
                    _ => { ch.attente = 3.0 + 9.0 * crate::noise::hash_float(seed, j as i32, 63, 1); } } } }
        return; }
    w.moving = false; w.phase += dt;
    let couche = crate::noise::hash_float(seed, 0, 99, 1) * 0.5 + 0.35 < nuit && !ch.lits.is_empty();
    if w.pose == 3 && couche { return; } // il dort
    ch.attente -= dt; if ch.attente > 0.0 && !(couche && w.pose != 3) { return; }
    // ce qu'il fait ensuite : se coucher (la nuit avancée), s'asseoir, ou passer dans une autre pièce
    let n = (w.phase * 7.0) as i32; let h = crate::noise::hash_float(seed, n, 65, 1);
    let (but, cible) = if couche { let l = ch.lits[(w.seed as usize / 4) % ch.lits.len()]; (1, l.0) }
        else if h < 0.4 && !ch.sieges.is_empty() { let s = ch.sieges[(crate::noise::hash_float(seed, n, 67, 1) * ch.sieges.len() as f64) as usize % ch.sieges.len()]; (2, s.0) }
        else { (0, (crate::noise::hash_float(seed, n, 69, 1) * ch.cases.len() as f64) as usize % ch.cases.len()) };
    if w.pose != 0 { w.pose = 0; w.p = pos(ch.ici); } // il se lève
    let c = chemin(ch, ch.ici, cible); if c.is_empty() && cible != ch.ici { ch.attente = 2.0; return; }
    ch.but = but; ch.chemin = c; ch.pas = 0.0; if ch.chemin.is_empty() { ch.attente = 4.0; }
}


/// Pose de chaque habitant à l'instant : la marche balance bras et jambes en opposition ; à l'arrêt, il respire et
/// regarde autour de lui. Seuls ceux à moins de `far` blocs de l'œil sont dessinés.
pub fn draws(folk: &[Walker], md: &crate::actors::Models, eye: [f64; 3], far: f64) -> Vec<Draw> {
    let mut out = Vec::new();
    // les plus proches seulement (au plus 260 : la foule au loin se devine, de près chacun est dessiné)
    let mut near: Vec<(f64, &Walker)> = folk.iter().filter(|w| w.p[1] > -500.0).map(|w| ((w.p[0] - eye[0]).hypot(w.p[2] - eye[2]), w)).filter(|e| e.0 <= far).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0)); near.truncate(260);
    for (_, w) in near { if w.pose == 9 { out.push(Draw { m: trs(w.p[0], w.p[1], w.p[2], w.yaw, 0.0, 1.0), r: md.part("aethNappe"), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); continue; }
        let k = w.kind as usize; let t = w.phase;
        // la démarche dit le rang : les nobles et le souverain avancent droits, les bras presque immobiles ; le prêtre et le
        // transcendant glissent sous leur robe ; les gardes marchent au pas, bras tendus ; les autres vont leur train
        let (arm, leg, bb) = match k { 4 | 10 => (0.18, 0.28, 0.012), 5 | 9 => (0.12, 0.26, 0.008), 6 | 7 => (0.5, 0.62, 0.022), _ => (0.48, 0.6, 0.03) };
        let (sw, bob) = if w.moving { (t.sin(), (t * 2.0).sin().abs() * bb) } else { (0.0, 0.006 * (t * 0.8).sin()) };
        // à l'arrêt, celui qui parle accompagne ses mots d'un geste (un bras qui se lève et retombe, chacun à son tour)
        let talk = if !w.moving && w.seed >= 60_000 { let s = (t * 0.35 + w.seed as f64 * 1.7).sin(); if s > 0.55 { (s - 0.55) * 1.6 * (t * 2.6).sin().abs() } else { 0.0 } } else { 0.0 };
        let look = if w.moving { 0.0 } else { let s = (t * 0.1 + w.seed as f64).sin(); if s.abs() > 0.6 { s.signum() * (s.abs() - 0.6) * 1.5 } else { 0.0 } };
        // assis : les hanches à un voxel et demi au-dessus du siège (le bloc, ou le sol) ; allongé : tout le corps basculé
        // sur le dos, relevé de l'épaisseur du dos
        let sc = scale_of(k); let base = match w.pose { 1 | 2 => trs(w.p[0], w.p[1] + 1.5 * V - 13.0 * V + bob * 0.3, w.p[2], w.yaw, 0.0, sc), 3 => trs(w.p[0], w.p[1] + 4.0 * V, w.p[2], w.yaw, -std::f64::consts::FRAC_PI_2, sc), _ => trs(w.p[0], w.p[1] + bob, w.p[2], w.yaw, 0.0, sc) };
        let seated = matches!(w.pose, 1 | 2); let lying = w.pose == 3; let look = if lying { look * 0.3 } else { look };
        let mk = match (k, uniforme()) { (6 | 7, Some(u)) => 15 + u, _ => k }; // (les gardes, aux couleurs du vainqueur)
        let mut put = |p: usize, m| out.push(Draw { m, r: md.part(part_name(mk, p)), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 });
        let at = |p: usize| [(PIVOT[p][0] - 6.0) * V, PIVOT[p][1] * V, (PIVOT[p][2] - 4.0) * V];
        put(0, base); let h = at(1); put(1, mul(&base, &trs(h[0], h[1], h[2], look, 0.0, 1.0)));
        let q = std::f64::consts::FRAC_PI_2;
        let rot: [(usize, f64); 5] = if seated { [(2, -0.45 - talk), (3, -0.45), (4, -q), (5, -q), (7, -q)] } // les jambes droit devant, les mains sur les genoux, la robe sur les genoux
            else if lying { [(2, -2.9), (3, -2.9), (4, 0.06), (5, -0.06), (7, 0.0)] } // les mains derrière la tête
            else if w.pose == 5 { // il forge : le marteau monte lentement par-dessus l'épaule, puis s'abat sur l'enclume ; l'autre main tient la pièce
                let c = (t * 0.55 + w.seed as f64 * 0.37).rem_euclid(1.0); let hit = if c < 0.62 { -0.75 - 1.75 * (c / 0.62) } else { let u = (c - 0.62) / 0.38; -2.5 + 1.75 * (u * u).min(1.0) };
                [(2, hit), (3, -0.8), (4, -0.12), (5, 0.12), (7, 0.0)] }
            else { [(2, sw * arm - talk), (3, -sw * arm), (4, -sw * leg), (5, sw * leg), (7, 0.0)] };
        for (p, s) in rot { let a = at(p); put(p, mul(&base, &trs(a[0], a[1], a[2], 0.0, s, 1.0))); }
        if aura_of(k).is_some() { put(6, trs(w.p[0], w.p[1], w.p[2], t * 0.12 + w.seed as f64, 0.0, 1.0)); }
    }
    out
}

/// Un personnage posé là (pour les personnages du récit, comme Naelia) : immobile, tourné de `yaw`, qui respire et
/// accompagne parfois ses mots d'un geste.
pub fn posed(kind: usize, p: [f64; 3], yaw: f64, t: f64) -> [Walker; 1] {
    [Walker { kind: kind as u8, a: [p[0], p[2]], b: [p[0], p[2]], t: 0.0, dir: 1.0, speed: 0.0, pause: 0.0, phase: t, p, yaw, moving: false, seed: 60_000, roam: None, pose: 0 , maison: None, dedans: false, cherche: 0, chez: None }]
}
/// La population de la capitale : des passants sur les quatre grandes avenues (la chaussée, entre les canaux), en
/// tronçons qui évitent le palais et la place du Puits ; plus on monte vers le palais, plus ils sont riches ; des gardes
/// au pied du grand escalier ; le souverain sur la terrasse du palais. Tout est tiré d'une graine : la même ville
/// chaque fois.
pub fn population() -> Vec<Walker> {
    use crate::aetheria as ae; use crate::noise::hash_float;
    let c = ae::DIMS[0].center; let mut o = Vec::new(); let mut n = 0u32;
    let add = |o: &mut Vec<Walker>, kind: u8, a: [f64; 2], b: [f64; 2], seed: u32| { let h = |i: i32| hash_float(seed as i32, i, 77, 1);
        let p = [c[0] as f64 + a[0], 0.0, c[1] as f64 + a[1]]; o.push(Walker { kind, a: [c[0] as f64 + a[0], c[1] as f64 + a[1]], b: [c[0] as f64 + b[0], c[1] as f64 + b[1]], t: h(1), dir: if h(2) < 0.5 { 1.0 } else { -1.0 }, speed: 1.1 + 0.5 * h(3), pause: 0.0, phase: h(4) * 6.0, p, yaw: 0.0, moving: false, seed, roam: None, pose: 0, maison: None, dedans: false, cherche: 0, chez: None }); };
    // qui passe, selon le quartier (dans l'ordre de `aetheria::QUARTIERS`)
    const GENS: [&[u8]; 12] = [&[4, 4, 7, 6, 4, 5, 4, 3], &[4, 3, 6, 0, 4, 1, 7, 3], &[4, 4, 0, 6, 4, 1, 5], &[0, 0, 2, 1, 0, 0, 6, 8, 0, 2, 11, 0], &[1, 1, 0, 2, 1, 0, 4, 6, 1, 9],
        &[2, 2, 0, 2, 1, 6, 2, 8], &[3, 3, 0, 3, 4, 6, 3, 9], &[6, 7, 6, 6, 0, 7, 2], &[5, 5, 0, 4, 5, 9, 6], &[0, 3, 4, 1, 0, 5, 9, 0], &[0, 2, 0, 0, 1, 2, 11, 6], &[3, 2, 6, 0, 3, 9, 1]];
    let pick_q = |u: f64, w: f64, h: f64| -> u8 { let t = GENS[ae::quartier_de(u, w)]; t[(h * t.len() as f64) as usize % t.len()] };
    // la foule des voies : par tronçons, deux passants de part et d'autre de la chaussée, et trois de plus
    for (ax, (va, vb, genre)) in ae::voies().into_iter().enumerate() {
        let (dx, dz) = (vb[0] - va[0], vb[1] - va[1]); let ln = dx.hypot(dz); let d = [dx / ln, dz / ln]; let side = [-d[1], d[0]]; let large = if genre == 0 { 13.0 } else { 7.0 };
        let mut r = 0.0; while r < ln { n += 1; let h = |i: i32| hash_float(ax as i32, n as i32, i, 31);
            let len = 18.0 + 30.0 * h(1); let (r0, r1) = (r, (r + len).min(ln)); let lat = (h(2) - 0.5) * large; r += len * (0.25 + 0.3 * h(3));
            let p = |r: f64, l: f64| [va[0] + d[0] * r + side[0] * l, va[1] + d[1] * r + side[1] * l];
            let ok = |q: [f64; 2]| q[0].hypot(q[1]) > 40.0 && ae::capital_top(q[0], q[1]).is_some_and(|t| t.1) && (q[0] - ae::ARRIVEE[0] as f64).hypot(q[1] - ae::ARRIVEE[1] as f64) > 34.0;
            if !ok(p(r0, lat)) || !ok(p(r1, lat)) { continue; } let m = p((r0 + r1) / 2.0, 0.0);
            add(&mut o, pick_q(m[0], m[1], h(4)), p(r0, lat), p(r1, lat), n);
            let lat2 = -lat * 0.6 + (h(5) - 0.5) * 3.0; add(&mut o, pick_q(m[0], m[1], h(6)), p(r1, lat2), p(r0, lat2), n + 5000);
            for j in 0..3 { let l3 = (h(7 + j) - 0.5) * large; let a3 = r0 + (r1 - r0) * h(10 + j) * 0.5;
                if j % 2 == 0 { add(&mut o, pick_q(m[0], m[1], h(13 + j)), p(a3, l3), p(r1, l3), n + 10_000 * (j as u32 + 2)); } else { add(&mut o, pick_q(m[0], m[1], h(13 + j)), p(r1, l3), p(a3, l3), n + 10_000 * (j as u32 + 2)); } }
        }
    }
    // Les flâneurs : partout dans les rues et les ruelles libres (relevées par `aetheria::walk_level`), de case en case
    let want = 4500; let mut k = 0; let mut tries = 0;
    while k < want && tries < 6_000_000 { tries += 1; let (u, w) = ((hash_float(tries, 0, 211, 1) * 1240.0) as i32 - 620, (hash_float(tries, 0, 211, 2) * 1040.0) as i32 - 520);
        if ae::walk_level(u, w) < 0 { continue; } k += 1; let seed = 20_000 + k as u32; let h = hash_float(seed as i32, 0, 77, 9);
        let (nc, hd) = roam_step([u, w], [0, 0], seed, 0, &|_| true); let cell = |q: [i32; 2]| [c[0] as f64 + q[0] as f64 + 0.5, c[1] as f64 + q[1] as f64 + 0.5];
        o.push(Walker { kind: pick_q(u as f64, w as f64, h), a: cell([u, w]), b: cell(nc), t: hash_float(seed as i32, 1, 77, 9), dir: 1.0, speed: 1.0 + 0.6 * hash_float(seed as i32, 2, 77, 9), pause: 0.0, phase: h * 6.0, p: [cell([u, w])[0], 0.0, cell([u, w])[1]], yaw: 0.0, moving: true, seed, roam: Some([nc[0], nc[1], hd[0], hd[1]]), pose: 0 , maison: None, dedans: false, cherche: 0, chez: None }); }
    // Les attroupements : des groupes de trois à cinq qui bavardent, tournés les uns vers les autres — autour du Puits
    // d'Éther (sur le pourtour de la place, hors des deux fontaines des dieux) et sur les placettes de la ville (là où les
    // rues s'élargissent : au moins 60 cases libres de plain-pied autour). Ceux qui tomberaient dans un obstacle sont
    // écartés au premier pas (`tick`).
    let mut centers: Vec<[f64; 2]> = Vec::new();
    for i in 0..26 { let a = i as f64 / 26.0 * std::f64::consts::TAU + 0.1; let r = 31.0 + 6.0 * hash_float(i, 0, 61, 1); let p = [ae::PLAZA[0] as f64 + a.cos() * r, ae::PLAZA[1] as f64 + a.sin() * r];
        if [-22.0, 22.0].iter().any(|dx| (p[0] - ae::PLAZA[0] as f64 - dx).hypot(p[1] - ae::PLAZA[1] as f64 - 24.0) < 14.0) || p[0].abs() < 12.0 { continue; } centers.push(p); }
    let mut tries = 0; while centers.len() < 260 && tries < 120_000 { tries += 1; let (u, w) = ((hash_float(tries, 0, 223, 1) * 1240.0) as i32 - 620, (hash_float(tries, 0, 223, 2) * 1040.0) as i32 - 520);
        let l = ae::walk_level(u, w); if l < 0 || centers.iter().any(|c| (c[0] - u as f64).hypot(c[1] - w as f64) < 14.0) { continue; }
        let open = (-4..=4).flat_map(|dw| (-4..=4).map(move |du| (du, dw))).filter(|(du, dw)| ae::walk_level(u + du, w + dw) == l).count(); if open >= 60 { centers.push([u as f64 + 0.5, w as f64 + 0.5]); } }
    for (gi, g) in centers.iter().enumerate() { let n = 3 + (hash_float(gi as i32, 1, 67, 1) * 3.0) as usize; let a0 = hash_float(gi as i32, 2, 67, 1) * 6.3; let r = g[0].hypot(g[1]);
        for m in 0..n { let a = a0 + m as f64 / n as f64 * std::f64::consts::TAU; let d = 0.95 + 0.25 * hash_float(gi as i32, m as i32, 71, 1); let p = [g[0] + a.cos() * d, g[1] + a.sin() * d];
            let seed = 60_000 + (gi * 8 + m) as u32; add(&mut o, pick_q(p[0], p[1], hash_float(seed as i32, 0, 73, 1)), p, p, seed); let _ = r;
            if let Some(w) = o.last_mut() { w.yaw = (g[0] - p[0]).atan2(g[1] - p[1]); w.speed = 0.0; if hash_float(seed as i32, 3, 73, 1) < 0.22 { w.pose = 2; } } } } // (certains se sont assis par terre)
    // Les pique-niques : une nappe, deux à quatre convives assis autour, et parfois un qui s'est allongé — sur l'herbe des
    // jardins de la couronne du Puits d'Éther (entre les cerisiers), et sur une placette sur trois (la ville a très peu
    // de verdure : on pique-nique aussi sur le marbre, au soleil)
    let mut spots: Vec<[f64; 2]> = (0..14).map(|i| { let a = i as f64 / 14.0 * std::f64::consts::TAU + 0.2; [ae::PLAZA[0] as f64 + a.cos() * 21.0, ae::PLAZA[1] as f64 + a.sin() * 21.0] }).filter(|p| (p[0] - ae::PLAZA[0] as f64).abs() > 4.0 && (p[1] - ae::PLAZA[1] as f64).abs() > 4.0).collect();
    spots.extend(centers.iter().skip(26).step_by(3).map(|c| [c[0] + 3.5, c[1] + 3.5]).filter(|p| ae::walk_level(p[0].floor() as i32, p[1].floor() as i32) >= 0));
    for (pi, s) in spots.iter().enumerate() { let cpos = *s; let seed = 80_000 + pi as u32 * 8;
        add(&mut o, 0, cpos, cpos, seed); if let Some(w) = o.last_mut() { w.pose = 9; w.speed = 0.0; w.yaw = hash_float(seed as i32, 0, 79, 1) * 6.3; }
        let n = 2 + (hash_float(seed as i32, 1, 79, 1) * 3.0) as usize; let a0 = hash_float(seed as i32, 2, 79, 1) * 6.3;
        for m in 0..n { let a = a0 + m as f64 / n as f64 * std::f64::consts::TAU; let lie = m == 0 && hash_float(seed as i32, 3, 79, 1) < 0.6;
            let d = if lie { 0.9 } else { 1.55 }; let p = [cpos[0] + a.cos() * d, cpos[1] + a.sin() * d]; add(&mut o, pick_q(p[0], p[1], hash_float(seed as i32 + m as i32, 4, 79, 1)), p, p, seed + 1 + m as u32);
            if let Some(w) = o.last_mut() { w.speed = 0.0; if lie { w.pose = 3; w.yaw = a.cos().atan2(a.sin()); /* tourné vers l'extérieur : il s'étend de tout son long vers la nappe */ } else { w.pose = 2; w.yaw = (cpos[0] - p[0]).atan2(cpos[1] - p[1]); } } } }
    // Ceux qui cherchent où s'asseoir : sur un muret, une marche, le rebord d'un bassin (trouvé au premier pas, dans le
    // monde) ; s'il n'y a rien autour, ils repartent flâner
    let mut k2 = 0; let mut tries = 0; while k2 < 900 && tries < 1_200_000 { tries += 1; let (u, w) = ((hash_float(tries, 0, 227, 1) * 1240.0) as i32 - 620, (hash_float(tries, 0, 227, 2) * 1040.0) as i32 - 520);
        if ae::walk_level(u, w) < 0 { continue; } k2 += 1; let seed = 90_000 + k2 as u32; let p = [u as f64 + 0.5, w as f64 + 0.5];
        add(&mut o, pick_q(p[0], p[1], hash_float(seed as i32, 0, 83, 1)), p, p, seed); if let Some(w) = o.last_mut() { w.pose = 4; w.speed = 0.0; } }
    let (pu, pw) = (ae::PALACE[0] as f64, ae::PALACE[1] as f64);
    for (i, x) in [-20.0, 20.0, -17.0, 17.0].iter().enumerate() { add(&mut o, if i < 2 { 7 } else { 6 }, [pu + *x, pw + 38.5], [pu + *x, pw + 38.5], 900 + i as u32); } // les gardes au pied du grand escalier du palais, devant les jardins
    add(&mut o, 10, [pu, pw + 60.0], [pu, pw + 60.0], 999); // le souverain, sur le parvis
    // Les gens des bâtiments (le plan cadastral) : chaque commerce, atelier, caserne, temple, laboratoire, bibliothèque a
    // quelqu'un à son poste, juste derrière la porte, tourné vers elle (un marchand, un artisan, un garde, un prêtre…) ; une
    // maison sur trois a un habitant qui en sort et flâne dans les rues du quartier
    for (bi, i) in ae::cadastre().iter().enumerate() { if i.pat == "accès aux galeries" { continue; } let seed = 140_000 + bi as u32 * 4; let (du, dw) = match i.rot { 0 => (0, 1), 1 => (1, 0), 2 => (0, -1), _ => (-1, 0) };
        let metier: Option<u8> = match i.pat { "B22" | "B23" | "B24" | "B25" | "B26" | "B27" | "B28" | "B17" => Some(1), "B21" | "B29" | "B30" | "B31" | "B32" | "B33" | "B46" | "B47" | "B48" => Some(2),
            "B34" | "B35" | "B36" | "B37" | "B44" | "B50" => Some(3), "B38" | "B39" | "B40" => Some(6), "B41" | "B42" | "B43" => Some(5), "B02" | "B03" | "B05" | "B06" | "B07" | "B08" | "B09" | "B10" | "B11" | "B45" => Some(4), _ => None };
        let dedans = [i.acces[0] as f64 - 3.0 * du as f64 + 0.5, i.acces[1] as f64 - 3.0 * dw as f64 + 0.5];
        if let Some(k) = metier { add(&mut o, k, dedans, dedans, seed); if let Some(w) = o.last_mut() { w.speed = 0.0; w.yaw = (du as f64).atan2(dw as f64); } }
        if metier.is_none() || hash_float(seed as i32, 1, 89, 1) < 0.2 { if hash_float(seed as i32, 2, 89, 1) > 0.34 { continue; } let (u, w) = (i.acces[0], i.acces[1]); if ae::walk_level(u, w) < 0 { continue; }
            let (nc, hd) = roam_step([u, w], [du, dw], seed, 0, &|_| true); let cell = |q: [i32; 2]| [c[0] as f64 + q[0] as f64 + 0.5, c[1] as f64 + q[1] as f64 + 0.5];
            o.push(Walker { kind: pick_q(u as f64, w as f64, hash_float(seed as i32, 3, 89, 1)), a: cell([u, w]), b: cell(nc), t: 0.0, dir: 1.0, speed: 1.0 + 0.5 * hash_float(seed as i32, 4, 89, 1), pause: 2.0 + 6.0 * hash_float(seed as i32, 5, 89, 1), phase: hash_float(seed as i32, 6, 89, 1) * 6.0, p: [cell([u, w])[0], 0.0, cell([u, w])[1]], yaw: 0.0, moving: false, seed: seed + 1, roam: Some([nc[0], nc[1], hd[0], hd[1]]), pose: 0 , maison: None, dedans: false, cherche: 0, chez: None }); } }
    // les géants forgerons de la Forge des Titans, chacun à son enclume
    // (le premier, le maître des forges, est un personnage du récit : voir la campagne)
    for (i, (p, yaw)) in ae::forge().geants.iter().enumerate().skip(1) { let w = ae::world([0, 0, 0]); let q = [p[0] + w[0] as f64, p[1], p[2] + w[2] as f64];
        o.push(Walker { kind: GEANT as u8, a: [q[0], q[2]], b: [q[0], q[2]], t: 0.0, dir: 1.0, speed: 0.0, pause: 0.0, phase: i as f64 * 1.3, p: q, yaw: *yaw, moving: false, seed: 70_000 + i as u32, roam: None, pose: 5 , maison: None, dedans: false, cherche: 0, chez: None }); }
    // la Citadelle rebelle : les soldats des Gardiens de l'Ordre (des gardes : ils voient, entendent, soupçonnent) en
    // ronde sur la route et dans la cour du poste, des sentinelles à ses portes ; les rebelles de la forteresse ; les
    // réfugiés autour des feux de leurs camps, assis ou debout
    let ci = ae::citadelle();
    for (i, (a, b)) in ci.rondes.iter().enumerate() { let seed = 120_000 + i as u32; add(&mut o, if i % 2 == 0 { 6 } else { 7 }, *a, *b, seed); } // (en local : `add` y ajoute le centre)
    for (i, (p, yaw)) in ci.postes.iter().enumerate() { let seed = 121_000 + i as u32; let q = *p; add(&mut o, 7, q, q, seed); if let Some(w) = o.last_mut() { w.speed = 0.0; w.yaw = *yaw; } }
    // la Prison des Sans-Noms, sous le poste : ses gardes (une ronde dans le couloir, un au corps de garde, un à la salle de
    // surveillance) et les prisonniers assis dans leurs cellules
    let pr = &ci.cachots;
    for (i, (a, b)) in pr.rondes.iter().enumerate() { add(&mut o, 7, *a, *b, 123_000 + i as u32); }
    for (i, (p, yaw)) in pr.postes.iter().enumerate() { add(&mut o, 6, *p, *p, 123_500 + i as u32); if let Some(w) = o.last_mut() { w.speed = 0.0; w.yaw = *yaw; } }
    for (i, (p, yaw, kind)) in pr.detenus.iter().enumerate() { add(&mut o, *kind, *p, *p, 124_000 + i as u32); if let Some(w) = o.last_mut() { w.speed = 0.0; w.yaw = *yaw; w.pose = 2; } }
    for (i, (p, yaw, assis, kind)) in ci.gens.iter().enumerate() { let seed = 122_000 + i as u32; let q = *p; add(&mut o, *kind, q, q, seed); if let Some(w) = o.last_mut() { w.speed = 0.0; w.yaw = *yaw; if *assis { w.pose = 2; } } }
    // chacun de ceux qui flânent a sa maison : la plus proche des maisons du plan (les habitations, les villas, les fermes),
    // ou celle d'où il est sorti ; le soir il y rentre à pied
    let maisons: Vec<[i32; 2]> = ae::cadastre().iter().filter(|i| matches!(i.pat, "B08" | "B09" | "B10" | "B11" | "B12" | "B13" | "B14" | "B15" | "B16" | "B17" | "B18" | "B19" | "B20" | "B46" | "B47" | "B48" | "maison au toit-jardin")).map(|i| i.acces).filter(|a| ae::walk_level(a[0], a[1]) >= 0).collect();
    let mut cases: std::collections::HashMap<(i32, i32), Vec<[i32; 2]>> = Default::default(); for m in &maisons { cases.entry((m[0].div_euclid(64), m[1].div_euclid(64))).or_default().push(*m); }
    for w in o.iter_mut() { let Some(r) = w.roam else { continue }; if matches!(w.kind, 6 | 7 | 10) { continue; }
        if w.seed >= 140_000 && w.seed % 4 == 1 { w.maison = Some([r[0] - r[2], r[1] - r[3]]); continue; } // sorti de chez lui : sa porte est là où il est né
        let (cu, cw) = (r[0].div_euclid(64), r[1].div_euclid(64));
        w.maison = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (cu + a, cw + b))).filter_map(|k| cases.get(&k)).flatten().min_by_key(|m| (m[0] - r[0]).pow(2) + (m[1] - r[1]).pow(2) + (hash_float(m[0], m[1], w.seed as i32, 3) * 400.0) as i32).copied(); }
    o
}

/// La case suivante d'un flâneur, depuis la case `c` en allant dans la direction `h` : une voisine (les diagonales
/// seulement si les deux cases qu'elles coupent sont libres) au même niveau de terrasse ; il préfère continuer tout droit,
/// tourne parfois au hasard d'un carrefour, et fait demi-tour au bout d'une impasse.
fn roam_step(c: [i32; 2], h: [i32; 2], seed: u32, n: i32, free: &dyn Fn([i32; 2]) -> bool) -> ([i32; 2], [i32; 2]) {
    use crate::aetheria::walk_level as wl; let l = wl(c[0], c[1]); let mut best = None;
    for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
        if [du, dw] == [-h[0], -h[1]] || wl(c[0] + du, c[1] + dw) != l || !free([c[0] + du, c[1] + dw]) { continue; } if du != 0 && dw != 0 && (wl(c[0] + du, c[1]) != l || wl(c[0], c[1] + dw) != l) { continue; }
        let along = (du * h[0] + dw * h[1]) as f64 / ((du * du + dw * dw) as f64).sqrt(); let s = along * 1.6 + crate::noise::hash_float(seed as i32, n, du * 3 + dw, 13) * 1.2;
        if best.is_none_or(|(b, _)| s > b) { best = Some((s, [du, dw])); } }
    let d = best.map_or([-h[0], -h[1]], |b| b.1); if d == [0, 0] { return (c, [0, 0]); } ([c[0] + d[0], c[1] + d[1]], d)
}
/// La hauteur où l'on se tient en (x, z) : au-dessus du premier bloc plein, en partant de la hauteur du relief (`ground`)
/// et en montant ou descendant d'une ou deux cases (les marches des grands escaliers) ; un demi-bloc compte pour moitié.
pub fn stand(world: &impl crate::player::Voxels, x: f64, z: f64) -> Option<f64> {
    let g = crate::aetheria::ground(x, z)?; let (bx, bz) = (x.floor() as i32, z.floor() as i32); let mut y = g.floor() as i32 + 1;
    let full = |y: i32| world.get(bx, y, bz).map(|b| b != 0 && crate::blocks::is_solid(b));
    for _ in 0..3 { if full(y)? { y += 1; } else { break; } } for _ in 0..3 { if !full(y - 1)? { y -= 1; } else { break; } }
    let below = world.get(bx, y - 1, bz)?; let half = crate::blocks::BLOCKS[below as usize].name.ends_with("_slab");
    Some(y as f64 - if half { 0.5 } else { 0.0 })
}
/// Les douze archétypes côte à côte, immobiles, tournés vers -x (pour la capture de contrôle) : sur une ligne nord-sud
/// centrée en (x, z), un pas et demi l'un de l'autre.
pub fn lineup(x: f64, z: f64) -> Vec<Walker> {
    (0..12).map(|k| { let p = [x, 0.0, z + (k as f64 - 5.5) * 1.45]; Walker { kind: k as u8, a: [p[0], p[2]], b: [p[0], p[2]], t: 0.0, dir: 1.0, speed: 0.0, pause: 0.0, phase: k as f64, p, yaw: -std::f64::consts::FRAC_PI_2, moving: false, seed: k as u32, roam: None, pose: 0 , maison: None, dedans: false, cherche: 0, chez: None } }).collect()
}
/// La part des habitants qui sont chez eux à l'heure `h` (0 à 24) : on rentre de 21 h à 23 h, on ressort de 5 h à 7 h ;
/// au plus fort de la nuit, plus de huit sur dix dorment.
/// Au plus cent habitants pleinement simulés (le cahier des charges) : les plus proches de `pres`. Les autres vivent
/// « de loin » : ils suivent toujours le plan des rues et les heures (rentrer, sortir), mais sans lire le monde (pas de
/// sol exact, pas d'obstacle, pas de vie dans la maison) ; dès qu'ils sont parmi les cent plus proches, ils reprennent tout.
pub const SIMULES: usize = 100;
struct Loin; impl crate::player::Voxels for Loin { fn get(&self, _: i32, _: i32, _: i32) -> Option<crate::blocks::Id> { None } }
pub fn tick_pres(folk: &mut [Walker], dt: f64, world: &impl crate::player::Voxels, heure: f64, pres: [f64; 3]) {
    let c = crate::aetheria::DIMS[0].center;
    let ou = |w: &Walker| if w.p[1] > -500.0 { [w.p[0], w.p[2]] } else if let Some(m) = w.maison { [(c[0] + m[0]) as f64 + 0.5, (c[1] + m[1]) as f64 + 0.5] } else { [1e9, 1e9] };
    let mut d: Vec<(f64, usize)> = folk.iter().enumerate().map(|(i, w)| { let p = ou(w); ((p[0] - pres[0]).powi(2) + (p[1] - pres[2]).powi(2), i) }).collect();
    let n = SIMULES.min(d.len()); if n < d.len() { d.select_nth_unstable_by(n, |a, b| a.0.total_cmp(&b.0)); }
    let mut pres_de = vec![false; folk.len()]; for &(_, i) in &d[..n] { pres_de[i] = true; }
    for i in 0..folk.len() { if pres_de[i] { tick(&mut folk[i..i + 1], dt, world, heure); } else { if folk[i].chez.is_some() { folk[i].chez = None; folk[i].pose = 0; folk[i].p[1] = -1000.0; } tick(&mut folk[i..i + 1], dt, &Loin, heure); } }
}
pub fn part_nuit(h: f64) -> f64 { let h = h.rem_euclid(24.0); 0.85 * if h >= 21.0 { ((h - 21.0) / 2.0).min(1.0) } else if h < 5.0 { 1.0 } else if h < 7.0 { 1.0 - (h - 5.0) / 2.0 } else { 0.0 } }
/// Un pas de temps : chacun avance sur son tronçon, s'arrête au bout, se retourne ; il suit le sol (les marches comprises).
pub fn tick(folk: &mut [Walker], dt: f64, world: &impl crate::player::Voxels, heure: f64) {
    let c = crate::aetheria::DIMS[0].center; let nuit = part_nuit(heure);
    for w in folk.iter_mut() {
        // les heures : qui a une maison y rentre à pied le soir (de case en case vers sa porte), y reste la nuit, en ressort le
        // matin par sa porte
        if let Some(m) = w.maison { let rentre = crate::noise::hash_float(w.seed as i32, 0, 97, 1) < nuit;
            if w.dedans { if rentre {
                    // chez lui : on relève sa maison (quand ses morceaux sont là), il y entre par sa porte et y vit
                    if w.chez.is_none() { w.pause -= dt; if w.pause <= 0.0 { w.pause = 3.0;
                        if let Some(mut ch) = batiment_de(m).and_then(|b| releve(world, b)) { let d = [c[0] + m[0], c[1] + m[1]]; ch.ici = (0..ch.cases.len()).min_by_key(|&i| (ch.cases[i][0] - d[0]).pow(2) + (ch.cases[i][2] - d[1]).pow(2)).unwrap_or(0);
                            let q = ch.cases[ch.ici]; w.p = [q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5]; w.pose = 0; w.chez = Some(Box::new(ch)); } } }
                    if w.chez.is_some() { chez_soi(w, dt, nuit); } else { w.p[1] = -1000.0; w.moving = false; } continue; }
                w.chez = None; w.pose = 0;
                let p = [c[0] as f64 + m[0] as f64 + 0.5, c[1] as f64 + m[1] as f64 + 0.5]; w.dedans = false; w.cherche = 0; w.a = p; w.b = p; w.t = 1.0; w.p = [p[0], 0.0, p[1]]; w.roam = Some([m[0], m[1], 0, 0]); w.pause = 0.0; }
            else if rentre { if let Some(r) = w.roam { if (r[0] - m[0]).abs() + (r[1] - m[1]).abs() <= 1 || w.cherche > 600 || nuit >= 0.85 { /* au cœur de la nuit, qui n'a pas été vu rentrer est déjà chez lui */ w.dedans = true; w.p[1] = -1000.0; continue; } } } }
        if let Some(r) = w.roam { // le flâneur : au bout de sa case, il choisit la suivante (et s'arrête parfois un moment)
            if w.pause > 0.0 { w.pause -= dt; w.moving = false; }
            else { let len = (w.b[0] - w.a[0]).hypot(w.b[1] - w.a[1]).max(0.3); w.t += w.speed * dt / len; w.moving = true;
                if w.t >= 1.0 { w.t = 0.0; w.dir = 1.0; let n = (w.phase * 3.0) as i32; let free = |q: [i32; 2]| { let (x, z) = (c[0] + q[0], c[1] + q[1]); let y0 = crate::aetheria::walk_level(q[0], q[1]) as f64 + 1.0; // rien de plein à hauteur du corps, le pavé à sa hauteur (à un bloc près)
                        match stand(world, x as f64 + 0.5, z as f64 + 0.5) { None => true, Some(y) => (y - y0).abs() <= 1.1 && (0..2).all(|d| world.get(x, y.floor() as i32 + d, z).is_none_or(|b| b == 0 || !crate::blocks::is_solid(b) || crate::blocks::BLOCKS[b as usize].shape != crate::blocks::Shape::Cube)) } };
                    let (mut nc, mut hd) = roam_step([r[0], r[1]], [r[2], r[3]], w.seed, n, &free);
                    // qui rentre chez lui prend, parmi les cases libres autour, celle qui le rapproche le plus de sa porte
                    if let Some(m) = w.maison.filter(|_| crate::noise::hash_float(w.seed as i32, 0, 97, 1) < nuit) { w.cherche = w.cherche.saturating_add(1); w.pause = 0.0; let l = crate::aetheria::walk_level(r[0], r[1]);
                        let d0 = (r[0] - m[0]).abs().max((r[1] - m[1]).abs()); let mut best: Option<(i32, [i32; 2])> = None;
                        for d in [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]] { let q = [r[0] + d[0], r[1] + d[1]]; if crate::aetheria::walk_level(q[0], q[1]) != l || !free(q) { continue; }
                            if d[0] != 0 && d[1] != 0 && (crate::aetheria::walk_level(r[0] + d[0], r[1]) != l || crate::aetheria::walk_level(r[0], r[1] + d[1]) != l) { continue; }
                            let e = (q[0] - m[0]).pow(2) + (q[1] - m[1]).pow(2); if best.is_none_or(|b| e < b.0) { best = Some((e, d)); } }
                        // (sinon, coincé derrière un mur, il continue de flâner un peu avant de réessayer)
                        if let Some((e, d)) = best { if e < d0 * d0 * 2 + 2 || w.cherche % 40 > 12 { nc = [r[0] + d[0], r[1] + d[1]]; hd = d; } } }
                    if !free([r[0], r[1]]) || hd == [0, 0] || !free(nc) { // né dans un réverbère ou coincé : il passe dans une case libre voisine
                        if let Some(q) = (1..4).flat_map(|k| [[k, 0], [-k, 0], [0, k], [0, -k]]).map(|d| [r[0] + d[0], r[1] + d[1]]).find(|q| crate::aetheria::walk_level(q[0], q[1]) >= 0 && free(*q))
                            .or_else(|| (0..80).map(|j| [r[0] + (crate::noise::hash_float(w.seed as i32, n, j, 19) * 80.0) as i32 - 40, r[1] + (crate::noise::hash_float(w.seed as i32, n, j, 23) * 80.0) as i32 - 40]).find(|q| crate::aetheria::walk_level(q[0], q[1]) >= 0 && free(*q))) { // (enfermé dans un recoin : il réapparaît dans une rue proche)
                            nc = q; hd = [0, 0]; w.b = [c[0] as f64 + q[0] as f64 + 0.5, c[1] as f64 + q[1] as f64 + 0.5]; w.p[1] = 0.0; } }
                    w.a = w.b; w.b = [c[0] as f64 + nc[0] as f64 + 0.5, c[1] as f64 + nc[1] as f64 + 0.5]; w.roam = Some([nc[0], nc[1], hd[0], hd[1]]);
                    if crate::noise::hash_float(w.seed as i32, n, 5, 17) < 0.012 { w.pause = 1.5 + 4.0 * crate::noise::hash_float(w.seed as i32, n, 6, 17); } } }
            let (dx, dz) = (w.b[0] - w.a[0], w.b[1] - w.a[1]); if w.moving && dx.abs() + dz.abs() > 0.01 { /* à l'arrêt, il garde son regard : vers vous, s'il vous parle */ let target = dx.atan2(dz); let mut d = target - w.yaw; d = (d + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI; w.yaw += d * (dt * 8.0).min(1.0); }
            w.phase += dt * if w.moving { 5.5 * w.speed / 1.3 } else { 1.0 };
            let (x, z) = (w.a[0] + dx * w.t, w.a[1] + dz * w.t); let y = stand(world, x, z).unwrap_or(if w.p[1] == 0.0 { crate::aetheria::ground(x, z).map(|g| g.floor() + 1.0).unwrap_or(0.0) } else { w.p[1] });
            w.p = [x, if w.p[1] == 0.0 { y } else { w.p[1] + (y - w.p[1]) * (dt * 10.0).min(1.0) }, z]; continue;
        }
        let (dx, dz) = (w.b[0] - w.a[0], w.b[1] - w.a[1]); let len = dx.hypot(dz);
        if w.pose == 4 { // trouver un bloc où s'asseoir, à trois cases au plus : un bloc plein à hauteur des hanches, de l'air au-dessus
            let Some(y) = stand(world, w.a[0], w.a[1]) else { continue }; let (bx, bz, yf) = (w.a[0].floor() as i32, w.a[1].floor() as i32, y.floor() as i32);
            let solid = |x: i32, y: i32, z: i32| world.get(x, y, z).is_some_and(|b| b != 0 && crate::blocks::is_solid(b) && crate::blocks::BLOCKS[b as usize].shape == crate::blocks::Shape::Cube);
            let mut seat = None;
            'f: for r in 0..=3i32 { for dz in -r..=r { for dx in -r..=r { if dx.abs().max(dz.abs()) != r { continue; } let (cx, cz) = (bx + dx, bz + dz);
                if solid(cx, yf, cz) || solid(cx, yf + 1, cz) || !solid(cx, yf - 1, cz) { continue; }
                for (ex, ez) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if solid(cx + ex, yf, cz + ez) && !solid(cx + ex, yf + 1, cz + ez) && !solid(cx + ex, yf + 2, cz + ez) { seat = Some((cx, cz, ex, ez)); break 'f; } } } } }
            if let Some((cx, cz, ex, ez)) = seat { let (x, z) = (cx as f64 + 0.5 + ex as f64 * 0.75, cz as f64 + 0.5 + ez as f64 * 0.75); w.a = [x, z]; w.b = w.a; w.p = [x, yf as f64 + 1.0, z]; w.yaw = (-ex as f64).atan2(-ez as f64); w.pose = 1; }
            else { w.pose = 0; w.speed = 1.0 + 0.5 * crate::noise::hash_float(w.seed as i32, 1, 7, 7); w.roam = Some([bx - c[0], bz - c[1], 0, 0]); }
            continue; }
        if w.pose == 1 || w.pose == 5 { w.moving = false; w.phase += dt; continue; } // assis sur son bloc, ou à son enclume : il n'en bouge plus
        if len < 0.5 { w.moving = false; // immobile, tourné comme on l'a posé ; s'il est dans un obstacle, on le retire (sous le monde)
            if w.p[1] == 0.0 { let (x, z) = (w.a[0], w.a[1]); if let Some(y) = stand(world, x, z) { let (bx, bz) = (x.floor() as i32, z.floor() as i32);
                let ok = (0..2).all(|d| world.get(bx, y.floor() as i32 + d, bz).is_none_or(|b| b == 0 || !crate::blocks::is_solid(b) || crate::blocks::BLOCKS[b as usize].shape != crate::blocks::Shape::Cube))
                    && crate::aetheria::ground(x, z).is_some_and(|g| (y - g.floor() - 1.0).abs() < 4.0);
                if !ok { w.p = [x, -1000.0, z]; continue; } } } else if w.p[1] < -500.0 { continue; } }
        else if w.pause > 0.0 { w.pause -= dt; w.moving = false; }
        else { w.t += w.dir * w.speed * dt / len; w.moving = true; if w.t >= 1.0 || w.t <= 0.0 { w.t = w.t.clamp(0.0, 1.0); w.dir = -w.dir; w.pause = 2.0 + 4.0 * crate::noise::hash_float(w.seed as i32, (w.phase * 10.0) as i32, 3, 9); }
            w.yaw = (dx * w.dir).atan2(dz * w.dir); }
        w.phase += dt * if w.moving { 5.5 * w.speed / 1.3 } else { 1.0 };
        let (x, z) = (w.a[0] + dx * w.t, w.a[1] + dz * w.t); let y = stand(world, x, z).unwrap_or(if w.p[1] == 0.0 { crate::aetheria::ground(x, z).map(|g| g.floor() + 1.0).unwrap_or(0.0) } else { w.p[1] });
        w.p = [x, if w.p[1] == 0.0 { y } else { w.p[1] + (y - w.p[1]) * (dt * 10.0).min(1.0) }, z];
    }
}

/// Ce que disent les habitants, selon leur archétype : chacun sa voix, ses soucis et son regard sur la cité.
pub const LINES: [&[&str]; 12] = [
    &["Bonjour, voyageur ! On ne voit pas souvent de nouveaux visages sur la colline.", "Le Puits d'Éther chante, ce matin. Quand il chante, la cité est en paix.", "Mon père taillait le marbre des terrasses. Moi, je les balaie. C'est un honneur quand même.", "Ne vous approchez pas trop du bord : l'abîme ne rend jamais ce qu'il prend.", "On dit que le Souverain ne dort jamais. Moi, je dors très bien, merci.", "Vous avez vu la mer de nuages, au coucher du soleil ? Rien ne l'égale."],
    &["Cristaux d'Éther, soieries de la ville haute, encens du temple : tout se trouve chez moi.", "Le prix ? Pour vous, voyageur, presque rien. Presque.", "Les caravanes des ponts n'arrivent plus aussi souvent. Les affaires s'en ressentent.", "Un marchand honnête, à Aethéria ? Vous en avez un devant vous.", "Revenez quand les ponts seront rouverts : j'aurai des merveilles des autres îles."],
    &["Attention, ça chauffe ! L'alliage d'Éther ne pardonne pas les mains distraites.", "Les automates de la forge ne valent pas un bon artisan. Mais ils ne se plaignent jamais.", "Ces lunettes ? Sans elles, la lueur des cristaux vous brûle les yeux en une journée.", "Je répare tout ce qui a des rouages. Les cœurs brisés, non.", "Chaque bloc d'or de cette ville est passé par une main comme la mienne."],
    &["Fascinant… Le Puits pulse à une fréquence que nos instruments ne savent pas encore mesurer.", "L'Éther n'est pas une matière, ni une lumière. C'est autre chose. Nous cherchons encore le mot.", "Si vous trouvez des fragments de cristal lointain, l'académie paiera bien.", "Les îles flottent, oui. La vraie question, c'est pourquoi elles ne tombent pas toutes.", "Mon monocle ? Il voit les courants d'Éther. Vous êtes… intéressant, vous savez."],
    &["Vous êtes de la ville basse ? Cela se voit. Non, ce n'est pas un reproche.", "Ma famille siège au Conseil depuis neuf générations.", "Le bal de l'Équinoxe, au palais : il faut absolument y être vu.", "Ces cristaux à mon cou ? Un cadeau du Souverain lui-même. Enfin, de son intendant.", "Le marbre de la ville haute est plus blanc. Tout le monde le sait."],
    &["Que l'Éther éclaire votre route, voyageur.", "Le temple est ouvert à tous, même aux étrangers. Surtout aux étrangers.", "Le Puits est le cœur de la cité. Tant qu'il bat, Aethéria vit.", "J'ai fait vœu de silence trois jours par semaine. Aujourd'hui, vous avez de la chance.", "Il y a des ombres sous la cité, mon enfant. Priez pour qu'elles y restent."],
    &["Circulez. Rien à voir.", "Restez sur les avenues, voyageur. Les ruelles de la ville basse ne sont pas sûres la nuit.", "Les ponts restent fermés tant que le Conseil n'en décide pas autrement.", "Je garde cette rue depuis l'aube. Elle n'a pas bougé.", "Votre arme reste au fourreau dans la cité. C'est la loi."],
    &["La Garde d'élite répond au Souverain seul.", "Vous êtes observé depuis votre arrivée par le portail. Ne le prenez pas mal.", "Un pas de plus vers le palais sans y être convié, et nous aurons une conversation moins aimable.", "L'armure ? Alliage d'Éther. Plus léger qu'un manteau, plus dur que la pierre.", "Nous avons repoussé les Corrompus aux frontières de l'île. Pour l'instant."],
    &["Chut. On ne s'est jamais parlé, d'accord ?", "Tout cet or, là-haut… et en bas, on rationne l'eau des canaux.", "Le Conseil ment sur le Puits. Demandez-leur pourquoi la lumière faiblit.", "Si vous cherchez la vérité sur cette cité, cherchez-la sous les terrasses.", "Je n'ai rien contre vous, voyageur. Mais ne me suivez pas."],
    &["Je vois les fils d'Éther qui vous traversent. Vous ne venez pas d'ici, n'est-ce pas ?", "Le temps est plus mince, à Aethéria. On l'entend craquer, parfois.", "J'ai été comme vous, autrefois. Puis l'Éther m'a parlé.", "La mort n'est qu'une porte que l'on n'a pas encore appris à ouvrir.", "Les cristaux violets ? Ils poussent en moi. Cela ne fait plus mal."],
    &["Bienvenue dans la Cité de l'Éternité, voyageur.", "Ma cité vous ouvre ses portes. Ne me faites pas regretter cette hospitalité.", "Un souverain qui ne marche pas parmi son peuple n'est qu'une statue de plus.", "Les ponts vers les autres îles s'ouvriront, quand le temps sera venu. Et vous y aurez peut-être un rôle.", "Le Puits d'Éther a été scellé par mes ancêtres. Je compte bien qu'il le reste."],
    &["…froid… si froid… l'Éther… il me ronge…", "Vous… vous entendez la voix, vous aussi ? Sous les pierres…", "Partez. Partez avant qu'elle ne vous remarque.", "J'étais citoyen, avant. J'avais un nom. Je crois.", "La lumière… elle fait mal… éteignez la lumière…"],
];
/// Une réplique de cet habitant : on ne la tire pas au hasard pur, elle change avec l'heure et la personne.
/// Ce que grondent les géants forgerons, sans lâcher leur marteau.
const GEANTS: [&str; 5] = ["Hm. Petit. Recule. Les étincelles brûlent même les dieux.", "Ce fer-là, je le bats depuis avant ta cité. Il n'est pas encore prêt.",
    "Le feu de la montagne ne s'éteint jamais. Nous non plus.", "Les automates gardent. Nous, nous forgeons. Chacun son serment.", "Tu cherches une arme ? Toutes celles d'ici ont déjà un maître."];
/// Ce qu'on dit dans les rues, une fois la guerre gagnée : un âge par faction victorieuse (l'ordre de `guerre::FACTIONS`).
/// La moitié des passants parlent du nouvel âge ; les gardes, de ses lois.
pub const AGES: [&[&str]; 5] = [
    &["L'Âge d'Or, qu'ils disent. Pour les marchands, sûrement : les caravanes repartent vers les Terres chaque semaine.", "Les vieilles familles ont gardé leurs palais. On a juste ajouté des chaises au Conseil.", "Un siège par quartier ! Le nôtre a élu le boulanger. Il parle mieux qu'il ne cuit.", "Les prix montent en ville haute et baissent chez nous. Allez comprendre.", "On a rouvert la grande foire. Je n'avais pas vu autant de monde depuis mon enfance."],
    &["Les archives sont ouvertes : j'ai lu ce que le Conseil disait de mon grand-père. Je l'aurais préféré fermé.", "L'Âge du Savoir… Il y a une file devant l'académie dès l'aube.", "On étudie le Puits en plein jour, avec des instruments partout. Les enfants adorent.", "Les journaux d'AION sont publics. Elle notait tout, absolument tout.", "Mon fils veut devenir savant. Il y a un an, il voulait devenir garde."],
    &["L'Âge de Fer. Les rues sont sûres, ça, personne ne le niera.", "Couvre-feu levé dans notre quartier hier. Le prochain, c'est la ville basse.", "Le tribunal a jugé trois contrebandiers ce matin. Jugés, au moins : avant, ils disparaissaient.", "Il y a des Gardiens à chaque pont. On ne passe plus sans dire où l'on va.", "Ma sœur s'est engagée. Tout le monde s'engage, en ce moment."],
    &["L'Âge des Libertés ! Notre assemblée a duré six heures hier soir. On n'a rien décidé, mais quelle soirée.", "Plus de Conseil. Le quartier décide pour lui-même : les ordures, les fontaines, tout.", "Les cages de cristal des laboratoires ont été brisées sur la place. J'y étais.", "Les artisans ont repris les ateliers du Conseil. Mon voisin forge enfin pour lui.", "Qui commande, maintenant ? Tout le monde. Donc un peu personne."],
    &["L'Âge de l'Ascension. Ma voisine fait flotter ses pots de fleurs. Elle n'arrive pas encore à les faire redescendre.", "On reçoit notre part d'Éther chaque matin. Je ne sais pas encore quoi en faire.", "Les cours de façonnage sont pleins. On y apprend à sentir le Puits, paraît-il.", "Le ciel a une drôle de couleur, la nuit, depuis la victoire. Ça doit être normal.", "Les expériences sont permises, maintenant. Ça fait du bruit, la nuit, dans le quartier des savants."],
];
pub const LOIS: [&[&str]; 5] = [
    &["Circulez, citoyen. La foire est par là, les marchands paient le droit de place au Conseil.", "Garde du Conseil. Les querelles de commerce se règlent devant le juge du quartier, pas dans la rue.", "Le Conseil siège en public, au palais : vous pouvez y assister, si vous savez vous taire."],
    &["Garde des Héritiers. Les archives sont ouvertes à tous, mais on n'en sort aucun livre.", "Les instruments de l'académie ne se touchent pas. Les regarder, oui.", "Rien n'est secret, à présent. Même nos rondes sont affichées sur la place."],
    &["Gardien de l'Ordre. Papiers, s'il vous plaît. Merci : bonne route.", "Couvre-feu à la tombée de la nuit dans les quartiers qui ne l'ont pas encore levé. Rentrez avant.", "Plus personne ne disparaît sans jugement. C'est la loi, et c'est moi qui la tiens."],
    &["Milicien de quartier. Ce soir, je garde la rue ; demain, c'est le tour du tisserand.", "L'assemblée a voté : pas d'armes sur la place du marché. Même pour vous.", "On ne vous demande pas vos papiers. On n'en a plus."],
    &["Garde transcendant. L'Éther circule librement, mais on ne le façonne pas sur la voie publique.", "Si vous sentez le sol vibrer, ne vous inquiétez pas : c'est un cours, au temple.", "Les expériences sont permises sous nos yeux. Sous nos yeux seulement."],
];
pub fn line(w: &Walker, n: u32) -> &'static str { line_age(w, n, None) }
/// Une phrase d'un habitant, selon l'âge de la cité (`age` : la faction victorieuse).
pub fn line_age(w: &Walker, n: u32, age: Option<usize>) -> &'static str {
    if w.kind as usize == GEANT { return GEANTS[((w.seed as usize) + n as usize) % GEANTS.len()]; }
    let pick = |l: &[&'static str]| l[((w.seed as usize).wrapping_mul(7) + n as usize) % l.len()];
    if let Some(a) = age.filter(|a| *a < 5) { if matches!(w.kind, 6 | 7) { return pick(LOIS[a]); } if (w.seed.wrapping_mul(31) + n) % 2 == 0 && w.kind < 12 { return pick(AGES[a]); } }
    pick(LINES[w.kind as usize % 12])
}
