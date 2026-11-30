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
/// La dimension de ce point, s'il n'est pas dans le monde principal.
pub fn dim_at(x: f64, z: f64) -> Option<&'static Dim> { DIMS.iter().find(|d| (x - d.center[0] as f64).abs() < d.half as f64 && (z - d.center[1] as f64).abs() < d.half as f64) }
pub fn inside(x: f64, z: f64) -> bool { dim_at(x, z).is_some_and(|d| d.id == "aetheria") }
const C: [i32; 2] = DIMS[0].center;

/// Les niveaux de la capitale : la ville basse (et les ponts), la ville moyenne, la ville haute, le palais.
pub const L0: i32 = 62; pub const L1: i32 = 74; pub const L2: i32 = 86; pub const L3: i32 = 98;
/// Le centre du palais, en coordonnées locales (le centre de la dimension en 0, 0 ; le nord vers les z négatifs).
pub const PALACE: [i32; 2] = [-50, -80];
/// La place d'arrivée (au sud), la plate-forme qui la domine et le portail de retour.
pub const PLAZA: [i32; 2] = [10, 200];
pub const PLATFORM: [i32; 3] = [10, L0 + 14, 236];
pub const RETURN_PAD: [i32; 3] = [10, L0 + 1, 186];
/// Un endroit de la place, à l'écart du portail.
pub const PLAZA_SPOT: [i32; 3] = [PLAZA[0] + 8, L0 + 1, PLAZA[1] + 4];
/// Les quatre territoires : nom, centre local, rayon moyen.
pub const LANDS: [(&str, [i32; 2], f64); 4] = [("les terres corrompues", [-560, -430], 165.0), ("la forge des Titans", [600, -360], 150.0), ("la citadelle rebelle", [690, 150], 160.0), ("le sanctuaire interdit", [-540, 390], 170.0)];
/// Les avenues : leur cap depuis le palais (radians, 0 vers le sud, en tournant vers l'est).
const AVENUES: [f64; 5] = [0.35, 1.45, 2.55, -1.2, -2.3];

fn noise() -> &'static Noise { static N: OnceLock<Noise> = OnceLock::new(); N.get_or_init(|| Noise::new(0x7AE7)) }
fn id(n: &str) -> Id { by_name(n).unwrap_or_else(|| panic!("bloc inconnu : {n}")) }

/// Le rayon de la capitale dans la direction `a` (vue du centre) : une masse irrégulière, plus longue d'est en ouest.
pub fn capital_r(a: f64) -> f64 { 280.0 + 46.0 * (2.0 * a + 0.6).sin() + 28.0 * (3.0 * a + 2.2).sin() + 14.0 * (7.0 * a + 1.0).sin() }
fn land_r(k: usize, a: f64) -> f64 { let r = LANDS[k].2; r * (1.0 + 0.16 * (2.0 * a + k as f64).sin() + 0.1 * (3.0 * a + 1.7 * k as f64).sin() + 0.05 * (6.0 * a + k as f64 * 0.5).sin()) }
/// Distance au palais, déformée : les terrasses dessinent des lobes, pas des anneaux.
fn terrace_d(u: f64, w: f64) -> f64 { let (du, dw) = (u - PALACE[0] as f64, w - PALACE[1] as f64); let a = dw.atan2(du); du.hypot(dw) * (1.0 + 0.17 * (3.0 * a + 0.8).sin() + 0.08 * (5.0 * a + 2.0).sin()) + 6.0 * noise().n2(u / 40.0, w / 40.0) }
/// Le niveau en marches (hors avenues) et en rampe douce (sur les avenues : un demi-bloc par pas).
fn level_of(d: f64) -> i32 { if d < 62.0 { L3 } else if d < 135.0 { L2 } else if d < 215.0 { L1 } else { L0 } }
fn ramp_of(d: f64) -> f64 {
    let step = |d: f64, at: f64, lo: i32, hi: i32| -> Option<f64> { let t = (at + 12.0 - d) / 24.0; (0.0..=1.0).contains(&t).then(|| lo as f64 + (hi - lo) as f64 * t) };
    step(d, 62.0, L2, L3).or_else(|| step(d, 135.0, L1, L2)).or_else(|| step(d, 215.0, L0, L1)).unwrap_or(level_of(d) as f64)
}
/// Sur une avenue ? (à moins de `half` blocs de son axe, au-delà du palais)
fn on_avenue(u: f64, w: f64, half: f64) -> bool {
    let (du, dw) = (u - PALACE[0] as f64, w - PALACE[1] as f64); let r = du.hypot(dw); if r < 40.0 { return false; }
    let to_plaza = { let (pu, pw) = ((PLAZA[0] - PALACE[0]) as f64, (PLAZA[1] - PALACE[1]) as f64); let l = pu.hypot(pw); let t = (du * pu + dw * pw) / l; t > 0.0 && t < l + 10.0 && (du * pw - dw * pu).abs() / l <= half };
    to_plaza || AVENUES.iter().any(|a| { let (s, c) = (a.sin(), a.cos()); du * s + dw * c > 0.0 && (du * c - dw * s).abs() <= half })
}
/// Le dessus de l'île de la capitale en ce point (local), s'il y a de l'île : (hauteur du sol, est-ce une avenue).
pub fn capital_top(u: f64, w: f64) -> Option<(f64, bool)> {
    let r = u.hypot(w); if r > capital_r(w.atan2(u)) { return None; }
    if (u - PLAZA[0] as f64).hypot(w - PLAZA[1] as f64) < 26.0 { return Some((L0 as f64, true)); }
    let d = terrace_d(u, w); if on_avenue(u, w, 3.5) { Some((ramp_of(d), true)) } else { Some((level_of(d) as f64, false)) }
}
fn land_top(k: usize, u: f64, w: f64) -> Option<f64> {
    let (du, dw) = (u - LANDS[k].1[0] as f64, w - LANDS[k].1[1] as f64); let r = du.hypot(dw); if r > land_r(k, dw.atan2(du)) { return None; }
    let hill = (noise().n2(u / 70.0 + k as f64 * 9.0, w / 70.0) * 0.5 + 0.5) * [6.0, 9.0, 12.0, 8.0][k] * (r / 60.0).min(1.0);
    Some((L0 as f64 + hill).floor())
}

/// Une boîte de blocs (bornes incluses), en coordonnées locales.
#[derive(Clone, Copy)] struct Piece { a: [i32; 3], b: [i32; 3], id: Id }
struct Layout { pieces: Vec<Piece>, grid: std::collections::HashMap<(i32, i32), Vec<u32>>, gates: Vec<Gate> }
/// Une porte de pont : la barrière (les cases d'énergie, à ôter à l'ouverture) et la zone protégée autour.
#[derive(Clone)] pub struct Gate { pub barrier: Vec<[i32; 3]>, pub zone: ([i32; 3], [i32; 3]) }

struct B { p: Vec<Piece> }
impl B {
    fn put(&mut self, a: [i32; 3], b: [i32; 3], n: &str) { let id = id(n); self.p.push(Piece { a: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], b: [a[0].max(b[0]), a[1].max(b[1]).min(CH as i32 - 1), a[2].max(b[2])], id }); }
    fn air(&mut self, a: [i32; 3], b: [i32; 3]) { self.p.push(Piece { a: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], b: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])], id: 0 }); }
    fn n(&mut self, x: i32, y: i32, z: i32, n: &str) { self.put([x, y, z], [x, y, z], n); }
    /// Une colonne cannelée (base, fût, chapiteau).
    fn column(&mut self, x: i32, z: i32, y0: i32, y1: i32) { self.n(x, y0, z, "column_base"); if y1 - 1 > y0 { self.put([x, y0 + 1, z], [x, y1 - 1, z], "column_shaft"); } self.n(x, y1, z, "column_capital"); }
    /// Un bâtiment aethérien : murs de marbre, soubassement sombre, corniche dorée, fenêtres de verre bleu, porte au sud,
    /// toit en terrasse ; `dome` : une coupole de laiton ; `glass` : des verrières (les laboratoires).
    fn house(&mut self, x0: i32, z0: i32, x1: i32, z1: i32, y: i32, h: i32, dome: bool, glass: bool) {
        self.put([x0, y, z0], [x1, y + h, z1], "marble"); self.put([x0, y, z0], [x1, y, z1], "marble_black");
        self.air([x0 + 1, y + 1, z0 + 1], [x1 - 1, y + h - 1, z1 - 1]); self.put([x0 + 1, y, z0 + 1], [x1 - 1, y, z1 - 1], "polished_stone");
        self.put([x0 - 1, y + h, z0 - 1], [x1 + 1, y + h, z1 + 1], "brass");
        let win = if glass { "stained_glass" } else { "stained_glass_blue" };
        for x in (x0 + 2..x1 - 1).step_by(3) { for z in [z0, z1] { self.put([x, y + 2, z], [x, y + h - 2, z], win); } }
        for z in (z0 + 2..z1 - 1).step_by(3) { for x in [x0, x1] { self.put([x, y + 2, z], [x, y + h - 2, z], win); } }
        let mx = (x0 + x1) / 2; self.air([mx - 1, y + 1, z1], [mx + 1, y + 3, z1]); self.n(mx, y + 4, z1, "crystal_blue");
        if dome { let (cx, cz, r) = ((x0 + x1) / 2, (z0 + z1) / 2, ((x1 - x0).min(z1 - z0) / 2 - 1).max(2)); for k in 0..=r { let rr = ((r * r - k * k) as f64).sqrt() as i32; self.put([cx - rr, y + h + 1 + k, cz], [cx + rr, y + h + 1 + k, cz], "brass"); self.put([cx, y + h + 1 + k, cz - rr], [cx, y + h + 1 + k, cz + rr], "brass"); for t in 1..rr { let s = ((rr * rr - t * t) as f64).sqrt() as i32; for (a, b) in [(t, s), (-t, s), (t, -s), (-t, -s)] { self.n(cx + a, y + h + 1 + k, cz + b, "brass"); } } } self.n(cx, y + h + 2 + r, cz, if glass { "crystal_blue" } else { "crystal_white" }); }
        if glass { for x in x0 + 1..x1 { self.put([x, y + h, z0 + 1], [x, y + h, z1 - 1], "stained_glass"); } }
    }
}

fn layout() -> &'static Layout {
    static L: OnceLock<Layout> = OnceLock::new();
    L.get_or_init(|| {
        let mut b = B { p: Vec::new() }; let mut gates = Vec::new();
        city(&mut b); for k in 0..4 { land(&mut b, k); gates.push(bridge(&mut b, k)); }
        let mut grid: std::collections::HashMap<(i32, i32), Vec<u32>> = Default::default();
        for (i, p) in b.p.iter().enumerate() { for gx in (p.a[0] + C[0]).div_euclid(CX as i32)..=(p.b[0] + C[0]).div_euclid(CX as i32) { for gz in (p.a[2] + C[1]).div_euclid(CX as i32)..=(p.b[2] + C[1]).div_euclid(CX as i32) { grid.entry((gx, gz)).or_default().push(i as u32); } } }
        Layout { pieces: b.p, grid, gates }
    })
}
pub fn gates() -> &'static [Gate] { &layout().gates }
/// Le monde aux coordonnées du monde : un point local.
pub fn world(l: [i32; 3]) -> [i32; 3] { [l[0] + C[0], l[1], l[2] + C[1]] }
pub fn local(p: [f64; 3]) -> [f64; 3] { [p[0] - C[0] as f64, p[1], p[2] - C[1] as f64] }

/// La capitale : le palais, les quartiers, la place d'arrivée, les cascades, le parapet.
fn city(b: &mut B) {
    // Les rues des quartiers : un bâtiment par lot de 16 blocs, selon le quartier (le niveau et la direction depuis le palais).
    for lu in -20..=20 { for lw in -20..=20 {
        let (x0, z0) = (lu * 16 - 5, lw * 16 - 5); let (x1, z1) = (x0 + 9 + (hash_float(lu, lw, 3, 1) * 3.0) as i32, z0 + 8 + (hash_float(lu, lw, 3, 2) * 3.0) as i32);
        let corners = [(x0 - 2, z0 - 2), (x1 + 2, z0 - 2), (x0 - 2, z1 + 2), (x1 + 2, z1 + 2), ((x0 + x1) / 2, (z0 + z1) / 2)];
        let tops: Vec<Option<(f64, bool)>> = corners.iter().map(|(x, z)| capital_top(*x as f64, *z as f64)).collect();
        if tops.iter().any(|t| t.is_none_or(|t| t.1)) { continue; } let y = tops[0].unwrap().0; if tops.iter().any(|t| t.unwrap().0 != y) { continue; }
        let (cx, cz) = ((x0 + x1) as f64 * 0.5, (z0 + z1) as f64 * 0.5); if (cx.hypot(cz) + 12.0) > capital_r(cz.atan2(cx)) { continue; }
        if on_avenue(cx, cz, 13.0) || terrace_d(cx, cz) < 70.0 { continue; }
        let y = y as i32 + 1; let a = (cz - PALACE[1] as f64).atan2(cx - PALACE[0] as f64); let h = hash_float(lu, lw, 3, 3);
        match (y - 1, a) {
            (L2, a) if a < -0.8 && a > -2.6 => b.house(x0, z0, x1, z1, y, 7, true, true),        // le quartier scientifique (au nord) : laboratoires sous verrière
            (L2, a) if a.abs() > 2.0 => { b.house(x0, z0, x1, z1, y, 11, false, false); b.put([x0 + 1, y + 1, z0 + 1], [x0 + 1, y + 9, z1 - 1], "bookshelf"); } // les grandes archives (à l'ouest)
            (L2, _) => { b.put([x0, y, z0], [x1, y, z1], "marble"); for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1), (x0, (z0 + z1) / 2), (x1, (z0 + z1) / 2)] { b.column(x, z, y + 1, y + 7); } b.put([x0, y + 8, z0], [x1, y + 8, z1], "marble"); b.n((x0 + x1) / 2, y + 1, (z0 + z1) / 2, "brazier"); } // le quartier sacré : temples à colonnade
            (L1, a) if a > -0.8 && a < 0.9 => { b.put([x0, y, z0], [x1, y, z1], "sand"); for x in [x0, x1] { b.put([x, y + 1, z0], [x, y + 3, z1], "marble"); } for z in [z0, z1] { b.put([x0, y + 1, z], [x1, y + 3, z], "marble"); } b.air([x0, y + 1, (z0 + z1) / 2], [x0, y + 2, (z0 + z1) / 2]); b.n((x0 + x1) / 2, y + 4, z0, "banner_blue"); } // l'académie des gardiens : arènes d'entraînement
            (L1, a) if a.abs() > 2.3 || h < 0.35 => { b.put([x0, y - 1, z0], [x1, y - 1, z1], "grass"); b.put([x0 + 2, y - 1, z0 + 2], [x1 - 2, y - 1, z1 - 2], "water"); b.put([x0 + 2, y - 2, z0 + 2], [x1 - 2, y - 2, z1 - 2], "marble"); b.put([x0, y, z0], [x1, y, z0], "marble_slab"); let t = (x0 + 1, z1 - 1); b.put([t.0, y, t.1], [t.0, y + 4, t.1], "oak_log"); b.put([t.0 - 2, y + 4, t.1 - 2], [t.0 + 2, y + 6, t.1 + 2], "cherry_leaves"); } // les jardins suspendus : bassins et arbres
            (L1, _) => b.house(x0, z0, x1, z1, y, 8 + (h * 4.0) as i32, h > 0.6, false), // les belles demeures
            _ if a > 0.6 && a < 2.2 && h < 0.5 => { b.put([x0, y + 3, z0], [x1, y + 3, z1], if h < 0.25 { "banner_red" } else { "banner_gold" }); for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] { b.put([x, y, z], [x, y + 2, z], "brass"); } b.n((x0 + x1) / 2, y, (z0 + z1) / 2, "chest"); } // le marché, sous des auvents
            _ => b.house(x0, z0, x1, z1, y, 5 + (h * 3.0) as i32, false, false), // les maisons de la ville basse
        }
    } }
    // Le palais de l'Éternité : un grand corps de marbre, quatre tours, une haute flèche de cristal, le trône.
    let (px, pz, y) = (PALACE[0], PALACE[1], L3 + 1);
    b.house(px - 22, pz - 16, px + 22, pz + 16, y, 16, false, false); b.house(px - 12, pz - 10, px + 12, pz + 8, y + 16, 9, true, false);
    for (tx, tz) in [(-24, -18), (24, -18), (-24, 18), (24, 18)] { b.put([px + tx - 3, y, pz + tz - 3], [px + tx + 3, y + 26, pz + tz + 3], "marble"); b.put([px + tx - 4, y + 26, pz + tz - 4], [px + tx + 4, y + 26, pz + tz + 4], "brass"); b.put([px + tx - 1, y + 27, pz + tz - 1], [px + tx + 1, y + 27, pz + tz + 1], "crystal_blue"); b.n(px + tx, y + 28, pz + tz, "crystal_white_point_up_2"); }
    b.air([px - 3, y + 1, pz + 16], [px + 3, y + 7, pz + 16]); for x in [px - 4, px + 4] { b.column(x, pz + 17, y, y + 8); }
    b.n(px, y + 1, pz - 12, "throne"); b.put([px - 1, y, pz - 9], [px + 1, y, pz + 15], "banner_red");
    // La place d'arrivée, son portail de retour (un arc de marbre et de cristal), la plate-forme monumentale qui la domine.
    let (qx, qz) = (PLAZA[0], PLAZA[1]);
    for r in [24, 18] { for k in 0..64 { let a = k as f64 / 64.0 * std::f64::consts::TAU; b.n(qx + (a.cos() * r as f64) as i32, L0, qz + (a.sin() * r as f64) as i32, "marble_black"); } }
    let rp = RETURN_PAD; for dx in [-3, 3] { b.put([rp[0] + dx, L0 + 1, rp[2]], [rp[0] + dx, L0 + 7, rp[2]], "marble"); } b.put([rp[0] - 3, L0 + 8, rp[2]], [rp[0] + 3, L0 + 8, rp[2]], "brass"); b.put([rp[0] - 2, L0 + 7, rp[2]], [rp[0] + 2, L0 + 7, rp[2]], "crystal_blue");
    b.n(rp[0], L0, rp[2], "crystal_blue"); b.put([rp[0] - 2, L0 + 1, rp[2]], [rp[0] + 2, L0 + 6, rp[2]], "light_beam");
    let pf = PLATFORM; b.put([pf[0] - 7, L0 + 1, pf[2] - 7], [pf[0] + 7, pf[1] - 1, pf[2] + 7], "marble"); b.put([pf[0] - 8, pf[1] - 1, pf[2] - 8], [pf[0] + 8, pf[1] - 1, pf[2] + 8], "polished_stone");
    for (dx, dz) in [(-8, -8), (8, -8), (-8, 8), (8, 8)] { b.put([pf[0] + dx, pf[1], pf[2] + dz], [pf[0] + dx, pf[1] + 4, pf[2] + dz], "marble"); b.n(pf[0] + dx, pf[1] + 5, pf[2] + dz, "crystal_white"); }
    // l'escalier qui descend de la plate-forme vers la place (un demi-bloc par pas)
    for k in 0..28 { let (z, h2) = (pf[2] - 8 - k, (pf[1] - 1) * 2 - k); for x in pf[0] - 2..=pf[0] + 2 { b.put([x, L0 + 1, z], [x, h2 / 2 - if h2 % 2 == 1 { 0 } else { 1 }, z], "marble"); if h2 % 2 == 1 { b.n(x, h2 / 2, z, "marble_slab"); } } }
    // Les cascades d'Éther : des rideaux de lumière qui tombent du bord dans l'abîme.
    for k in 0..9 { let a = k as f64 * 0.7 + 0.3; let r = capital_r(a) + 1.0; let (x, z) = ((a.cos() * r) as i32, (a.sin() * r) as i32); for dx in -1..=1 { b.put([x + dx, 4, z], [x + dx, L0 - 1, z], "light_beam"); } }
}
/// Un territoire : son relief est dans `land_top` ; ici, ce qui le distingue.
fn land(b: &mut B, k: usize) {
    let (cx, cz) = (LANDS[k].1[0], LANDS[k].1[1]); let at = |u: i32, w: i32| land_top(k, (cx + u) as f64, (cz + w) as f64).map(|y| y as i32 + 1);
    for i in 0..60 { let (u, w) = (((hash_float(i, k as i32, 7, 1) - 0.5) * LANDS[k].2 * 1.5) as i32, ((hash_float(i, k as i32, 7, 2) - 0.5) * LANDS[k].2 * 1.5) as i32); let Some(y) = at(u, w) else { continue }; let (x, z) = (cx + u, cz + w); let h = hash_float(i, k as i32, 7, 3);
        match k {
            0 => { if h < 0.5 { let t = 6 + (h * 14.0) as i32; b.put([x, y, z], [x, y + t, z], "dead_log"); for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { b.put([x + dx, y + t - 2, z + dz], [x + dx * 3, y + t - 1, z + dz * 3], "dead_branch"); } } else { b.put([x, y, z], [x, y + 1 + (h * 3.0) as i32, z], "crystal_violet"); b.n(x + 1, y, z, "glowcap_violet"); } }
            1 => { if h < 0.4 { b.put([x - 2, y, z - 2], [x + 2, y + 14 + (h * 20.0) as i32, z + 2], "stone_bricks_dark"); b.n(x, y + 15 + (h * 20.0) as i32, z, "brazier"); } else { b.put([x - 1, y - 1, z - 1], [x + 1, y - 1, z + 1], "magma"); } }
            2 => { if h < 0.3 { b.put([x - 2, y, z - 2], [x + 2, y + 10, z + 2], "ashlar"); b.n(x, y + 11, z, "banner_red"); } }
            _ => { if h < 0.45 { b.put([x, y, z], [x, y + 3 + (h * 12.0) as i32, z], "marble_black"); if h < 0.2 { b.put([x, y + 9, z], [x + 4, y + 9, z], "marble_black"); } } else { b.put([x, y, z], [x, y + 1 + (h * 2.0) as i32, z], "crystal_blue"); } }
        }
    }
    // le cœur de chaque territoire : un repère qu'on voit de loin (le laboratoire, la grande forge, le donjon de la citadelle, l'arche du sanctuaire)
    let Some(y) = at(0, 0) else { return };
    match k {
        0 => b.house(cx - 12, cz - 10, cx + 12, cz + 10, y, 9, true, true),
        1 => { b.house(cx - 14, cz - 12, cx + 14, cz + 12, y, 12, false, false); for dx in [-10, 0, 10] { b.put([cx + dx - 1, y, cz - 14], [cx + dx + 1, y + 34, cz - 12], "stone_bricks_dark"); b.n(cx + dx, y + 35, cz - 13, "brazier"); } }
        2 => { for (x0, z0, x1, z1) in [(-24, -24, 24, -22), (-24, 22, 24, 24), (-24, -24, -22, 24), (22, -24, 24, 24)] { b.put([cx + x0, y, cz + z0], [cx + x1, y + 9, cz + z1], "ashlar"); } b.air([cx - 2, y, cz + 22], [cx + 2, y + 4, cz + 24]); b.house(cx - 8, cz - 8, cx + 8, cz + 8, y, 18, false, false); }
        _ => { for dx in [-6, 6] { b.put([cx + dx, y, cz], [cx + dx, y + 14, cz], "marble_black"); } b.put([cx - 6, y + 15, cz], [cx + 6, y + 15, cz], "marble_black"); b.put([cx - 5, y, cz], [cx + 5, y + 14, cz], "crystal_violet"); b.air([cx - 4, y + 1, cz], [cx + 4, y + 13, cz]); } // une arche d'où tout portail s'est éteint
    }
}
/// Le pont vers le territoire `k` : du bord de la capitale au bord du territoire, sept blocs de large, balustres, lanternes
/// de cristal, piles sous le tablier ; la porte d'énergie, au départ, entre deux tours.
fn bridge(b: &mut B, k: usize) -> Gate {
    let to = [LANDS[k].1[0] as f64, LANDS[k].1[1] as f64]; let a = to[1].atan2(to[0]); let dir = [a.cos(), a.sin()]; let side = [-dir[1], dir[0]];
    let start = capital_r(a) - 3.0; let end = to[0].hypot(to[1]) - land_r(k, (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI) + 4.0;
    let pt = |s: f64, p: f64| [(dir[0] * s + side[0] * p).round() as i32, (dir[1] * s + side[1] * p).round() as i32];
    let y = L0; let mut s = start;
    while s <= end { for p in -40..=40 { let p = p as f64 * 0.1; let q = pt(s, p); let edge = p.abs() > 3.2; b.n(q[0], y, q[1], if edge { "marble" } else if (s as i32) % 8 == 0 { "marble_black" } else { "polished_stone" }); b.n(q[0], y - 1, q[1], "marble"); if edge && p.abs() > 3.6 { b.n(q[0], y + 1, q[1], "marble_slab"); } } s += 0.5; }
    let mut s = start + 24.0; while s < end - 8.0 { for p in [-3.9, 3.9] { let q = pt(s, p); b.put([q[0], y + 1, q[1]], [q[0], y + 3, q[1]], "marble"); b.n(q[0], y + 4, q[1], "crystal_white"); } let q = pt(s, 0.0); b.put([q[0] - 1, y - 18, q[1] - 1], [q[0] + 1, y - 2, q[1] + 1], "marble"); b.put([q[0], y - 26, q[1]], [q[0], y - 19, q[1]], "marble"); s += 32.0; }
    // la porte : deux tours, un linteau doré, et la barrière d'énergie qui ferme tout le passage, au-dessus du vide aussi
    let g = start + 12.0; let mut barrier = Vec::new();
    for p in [-6.0, 6.0] { let q = pt(g, p); b.put([q[0] - 2, y - 6, q[1] - 2], [q[0] + 2, y + 22, q[1] + 2], "marble"); b.put([q[0] - 3, y + 22, q[1] - 3], [q[0] + 3, y + 22, q[1] + 3], "brass"); b.n(q[0], y + 23, q[1], "crystal_white_point_up_2"); }
    for p in -16..=16 { let p = p as f64 * 0.5; let q = pt(g, p); b.put([q[0], y + 18, q[1]], [q[0], y + 19, q[1]], "brass"); for v in y + 1..=y + 17 { let c = [q[0], v, q[1]]; if !barrier.contains(&c) { barrier.push(c); } } }
    for c in &barrier { b.n(c[0], c[1], c[2], "stained_glass_blue"); }
    let (z0, z1) = (pt(g - 12.0, -12.0), pt(g + 12.0, 12.0)); let (z2, z3) = (pt(g - 12.0, 12.0), pt(g + 12.0, -12.0));
    let lo = [z0[0].min(z1[0]).min(z2[0]).min(z3[0]), y - 8, z0[1].min(z1[1]).min(z2[1]).min(z3[1])]; let hi = [z0[0].max(z1[0]).max(z2[0]).max(z3[0]), CH as i32 - 1, z0[1].max(z1[1]).max(z2[1]).max(z3[1])];
    Gate { barrier: barrier.iter().map(|c| world(*c)).collect(), zone: (world(lo), world(hi)) }
}

/// Un chunk de la dimension (coordonnées de chunk du monde), ou rien s'il n'en fait pas partie.
pub fn chunk(cx: i32, cz: i32) -> Option<Vec<Id>> {
    let (ox, oz) = (cx * CX as i32, cz * CX as i32); if !inside(ox as f64 + 16.0, oz as f64 + 16.0) { return None; }
    let mut v = vec![0 as Id; CA]; let n = CX as i32;
    let (grass, dirt, stone, marble, pav, slab, dark, basalt, ash) = (id("grass"), id("dirt"), id("stone"), id("marble"), id("polished_stone"), id("marble_slab"), id("marble_black"), id("basalt"), id("ashlar"));
    for lz in 0..n { for lx in 0..n {
        let (x, z) = (ox + lx, oz + lz); let (u, w) = ((x - C[0]) as f64 + 0.5, (z - C[1]) as f64 + 0.5);
        let set = |v: &mut Vec<Id>, y: i32, b: Id| if (0..CH as i32).contains(&y) { v[crate::blocks::idx(lx as usize, y as usize, lz as usize)] = b; };
        // le dessus, le dessous (une pointe rocheuse, plus profonde au cœur), la matière
        let (top, under, cover, edge_r) = if let Some((t, avenue)) = capital_top(u, w) { let r = u.hypot(w); let e = (capital_r(w.atan2(u)) - r).max(0.0); (t, if avenue { pav } else { grass }, marble, e) }
            else if let Some((k, t)) = (0..4).find_map(|k| land_top(k, u, w).map(|t| (k, t))) { let (du, dw) = (u - LANDS[k].1[0] as f64, w - LANDS[k].1[1] as f64); let e = (land_r(k, dw.atan2(du)) - du.hypot(dw)).max(0.0); (t, [dirt, basalt, grass, dark][k], [stone, basalt, ash, dark][k], e) }
            else { continue };
        let yt = top.floor() as i32; let half = top - yt as f64 >= 0.5;
        let depth = 6.0 + (edge_r / 2.2).min(70.0) + 10.0 * (noise().n2(u / 9.0, w / 9.0) * 0.5 + 0.5) * (edge_r / 30.0).min(1.0);
        let bottom = (yt as f64 - depth).max(3.0) as i32;
        for y in bottom..=yt { set(&mut v, y, if y == yt { under } else if yt - y <= 12 { cover } else { stone }); }
        if half { set(&mut v, yt + 1, slab); }
        // le parapet au bord de la capitale (sauf au départ des ponts et devant la plate-forme)
        if cover == marble && edge_r < 1.5 && !on_bridge_start(u, w) && (u - PLATFORM[0] as f64).hypot(w - PLATFORM[2] as f64) > 12.0 { set(&mut v, yt + 1, marble); if (x + z).rem_euclid(12) == 0 { set(&mut v, yt + 2, id("crystal_white")); } }
        // les murs de soutènement des terrasses (hors avenues) : du marbre, et un muret de demi-bloc au bord du haut
        if cover == marble && under == grass { let lower = [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)].iter().any(|(a, b)| capital_top(u + a, w + b).is_some_and(|t| t.0 < top - 1.0 && !t.1)); if lower { set(&mut v, yt, marble); set(&mut v, yt + 1, slab); } }
    } }
    // les volumes posés par-dessus, dans l'ordre
    if let Some(list) = layout().grid.get(&(cx, cz)) { for &i in list { let p = layout().pieces[i as usize];
        for y in p.a[1].max(0)..=p.b[1].min(CH as i32 - 1) { for z in (p.a[2] + C[1]).max(oz)..=(p.b[2] + C[1]).min(oz + n - 1) { for x in (p.a[0] + C[0]).max(ox)..=(p.b[0] + C[0]).min(ox + n - 1) {
            v[crate::blocks::idx((x - ox) as usize, y as usize, (z - oz) as usize)] = p.id; } } } } }
    Some(v)
}
fn on_bridge_start(u: f64, w: f64) -> bool { LANDS.iter().any(|l| { let a = (l.1[1] as f64).atan2(l.1[0] as f64); let r = capital_r(a); (u - a.cos() * r).hypot(w - a.sin() * r) < 6.0 }) }
/// La hauteur du sol (pour le relief lointain, la carte) : `None` au-dessus du vide.
pub fn ground(x: f64, z: f64) -> Option<f64> { let (u, w) = (x - C[0] as f64, z - C[1] as f64); capital_top(u, w).map(|t| t.0).or_else(|| (0..4).find_map(|k| land_top(k, u, w))) }

// --------------------------------------------------------------------------------------------- dans la partie
/// Ce que la partie retient d'Aethéria (enregistré) : d'où l'on est venu, le dernier endroit sûr, les portes ouvertes.
#[derive(Default, Clone, Debug)]
pub struct State { pub here: f64, pub back: Option<[f64; 3]>, pub safe: Option<[f64; 3]>, pub opened: [usize; 4], pad_t: f64 }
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
    }
    /// Revenir dans le monde principal : là d'où l'on était parti, sinon au point de départ.
    pub fn aeth_leave(&mut self) { let to = self.aeth.back.unwrap_or(self.spawn); self.aeth_jump(to, 0.0); self.notes.push("Le portail vous rend au monde que vous connaissez.".into()); }
    pub(crate) fn aeth_tick(&mut self, dt: f64) {
        let here = self.in_aetheria(); self.aeth.here += ((here as u8 as f64) - self.aeth.here) * (dt / 2.0).min(1.0);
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
    pub(crate) fn aeth_save(&self) -> String {
        let s = &self.aeth; let mut o = format!("aetheria {} {} {} {}", s.opened[0], s.opened[1], s.opened[2], s.opened[3]);
        for p in [s.back, s.safe] { match p { Some(p) => o += &format!(" {:.2},{:.2},{:.2}", p[0], p[1], p[2]), None => o += " -" } } o + "\n"
    }
    pub(crate) fn aeth_load(&mut self, a: &[&str]) {
        for k in 0..4 { self.aeth.opened[k] = a.get(k).and_then(|x| x.parse().ok()).unwrap_or(0); }
        let pos = |x: Option<&&str>| x.and_then(|x| { let v: Vec<f64> = x.split(',').filter_map(|n| n.parse().ok()).collect(); (v.len() == 3).then(|| [v[0], v[1], v[2]]) });
        self.aeth.back = pos(a.get(4)); self.aeth.safe = pos(a.get(5));
    }
}
