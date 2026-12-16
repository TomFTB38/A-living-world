//! Le Sanctuaire interdit (Aethéria, territoire IV, acte V, quêtes 17 et 18) : au bout du quatrième pont, des ruines où les
//! lois de la gravité ne tiennent plus. Une avenue de colonnes brisées (leurs tambours gisent dans l'herbe), des
//! rochers suspendus dans le vide, des colonnes d'anomalie (de l'air où montent des éclats de lumière, qui soulève ce qui y
//! entre ; on les voit à leurs quatre fils lumineux) et, sur un
//! rocher flottant à l'est, la stèle des lois oubliées, qui enseigne la télékinésie.
//!
//! Au sud, sur un podium, le Temple de l'Infini. Son parvis porte trois dalles : il faut y poser les trois blocs d'Éther
//! qui traînent alentour (l'un sur un rocher flottant, hors d'atteinte ; un autre au fond d'un puits fermé d'une grille,
//! dont le levier est au sommet d'un pilier). Dedans, des salles d'énigmes :
//! 1. la salle des Équilibres : une tranchée ; un pont d'Éther naît quand la dalle de l'autre rive porte un bloc ;
//! 2. la salle pivotante : au-dessus d'un gouffre, deux bras de pierre en équerre tournent autour d'un pilier ;
//! 3. la salle des plateformes suspendues : des pierres qui paraissent et disparaissent, puis un radeau de pierre qui va et
//!    vient ; au bout, la colonne de gravité (un levier la réveille) monte à l'étage ;
//! 4. la galerie, dont un pan de mur n'existe pas (la Vision d'Éther le montre) ;
//! 5. le cœur du temple : le Cristal de l'Infini ; un escalier scellé monte au toit (le Gardien du Temps, quête 19).
//! Dans chaque gouffre, une colonne d'anomalie ramène qui y tombe, et l'air y est lent (la chute ne blesse pas).
//! Un sablier, dans la salle des Équilibres, remet les blocs à leur place (les objets qui retrouvent leur position).
//!
//! Tout est en coordonnées locales de la dimension ; le territoire est `LANDS[3]`.
use super::{land_top, B};
use crate::noise::hash_float;

/// Une colonne d'anomalie : son pied (u, w : le coin), sa largeur (u, w), du bas au haut (y), et le fil qui la réveille
/// (vide : toujours active).
#[derive(Clone, Debug, Default)]
pub struct Colonne { pub a: [i32; 2], pub n: [i32; 2], pub y0: i32, pub y1: i32, pub fil: &'static str }
impl Colonne {
    pub fn cells(&self) -> Vec<[i32; 3]> { let mut v = Vec::new(); for u in self.a[0]..self.a[0] + self.n[0] { for w in self.a[1]..self.a[1] + self.n[1] { for y in self.y0..=self.y1 { v.push([u, y, w]); } } } v }
    pub fn contains(&self, p: [f64; 3]) -> bool { p[0] >= self.a[0] as f64 - 0.2 && p[0] <= (self.a[0] + self.n[0]) as f64 + 0.2 && p[2] >= self.a[1] as f64 - 0.2 && p[2] <= (self.a[1] + self.n[1]) as f64 + 0.2 && p[1] >= self.y0 as f64 - 0.5 && p[1] <= self.y1 as f64 + 0.5 }
}

/// Ce que le récit et les mécanismes doivent retrouver (local).
#[derive(Clone, Debug, Default)]
pub struct Infini {
    /** le sol du parvis ; le sol du temple (le dessus du podium) */ pub gp: i32, pub f: i32,
    /** la stèle des lois oubliées (là où l'on se tient pour la lire) ; l'emprise du rocher qui la porte */ pub stele: [i32; 3], pub rocher: ([i32; 3], [i32; 3]),
    /** les trois dalles du parvis ; les places des trois blocs d'Éther */ pub dalles: Vec<[i32; 3]>, pub blocs: Vec<[i32; 3]>,
    /** le levier du haut du pilier ; la grille du puits */ pub levier_puits: [i32; 3], pub grille_puits: Vec<[i32; 3]>,
    /** la porte du temple (les cases qui la ferment) */ pub porte: Vec<[i32; 3]>,
    /** les colonnes d'anomalie ; les champs où l'air est lent (coins) */ pub colonnes: Vec<Colonne>, pub champs: Vec<([i32; 3], [i32; 3])>,
    /** salle des Équilibres : le pont d'Éther, sa dalle, le bloc, le sablier */ pub pont: Vec<[i32; 3]>, pub dalle1: [i32; 3], pub bloc1: [i32; 3], pub sablier: [i32; 3],
    /** salle pivotante : le centre du pilier (au niveau des bras) */ pub pivot: [i32; 3],
    /** salle suspendue : les pierres (deux jeux), le radeau (ses cases au premier cran), le levier de la colonne de gravité */ pub pierres: [Vec<[i32; 3]>; 2], pub radeau: Vec<[i32; 3]>, pub levier_grav: [i32; 3],
    /** la galerie : le pan de mur qui n'existe pas */ pub cache: Vec<[i32; 3]>,
    /** le cœur : le Cristal de l'Infini (sur son socle) ; le sceau de l'escalier du toit */ pub cristal: [i32; 3], pub sceau: Vec<[i32; 3]>,
    /** les salles (coins) : parvis, équilibres, pivot, suspendue, galerie, cœur, tout le temple */ pub salles: [([i32; 3], [i32; 3]); 7],
    /** le toit (le dessus des dalles) ; le centre du cadran (où l'on marche) ; le pied des quatre ancres du temps ; le haut de
    l'escalier (qu'un voile ferme pendant le combat) ; l'arène (coins) */ pub toit: i32, pub cadran: [i32; 3], pub ancres: Vec<[i32; 3]>, pub trou: Vec<[i32; 3]>, pub arene: ([i32; 3], [i32; 3]),
    /** le Sanctuaire originel : le haut du puits (son centre, au sol) ; son couvercle ; les cinq projections mémorielles (au
    sol) ; l'autel du quatrième stabilisateur ; la faille (au-dessus de la maquette du Puits) ; ses salles (le puits, les
    archives, la salle du Puits) */ pub orig_puits: [i32; 3], pub couvercle: Vec<[i32; 3]>, pub memoires: Vec<[i32; 3]>, pub autel: [i32; 3], pub faille: [f64; 3], pub orig: [([i32; 3], [i32; 3]); 3],
}
impl Infini {
    /// Déplace (et tourne) tout ce que le récit retrouve, bâti dans l'ancien repère, à l'emplacement du territoire `k`.
    pub(super) fn transforme(&mut self, k: usize) {
        let p = |q: &mut [i32; 3]| { *q = super::depuis_ancien(k, *q); }; let v = |l: &mut Vec<[i32; 3]>| for q in l.iter_mut() { *q = super::depuis_ancien(k, *q); };
        let bx = |b: &mut ([i32; 3], [i32; 3])| { let (a, c) = (super::depuis_ancien(k, b.0), super::depuis_ancien(k, b.1)); *b = ([a[0].min(c[0]), a[1].min(c[1]), a[2].min(c[2])], [a[0].max(c[0]), a[1].max(c[1]), a[2].max(c[2])]); };
        p(&mut self.stele); bx(&mut self.rocher); v(&mut self.dalles); v(&mut self.blocs); p(&mut self.levier_puits); v(&mut self.grille_puits); v(&mut self.porte);
        for c in &mut self.colonnes { let (a, z) = (super::depuis_ancien(k, [c.a[0], 0, c.a[1]]), super::depuis_ancien(k, [c.a[0] + c.n[0] - 1, 0, c.a[1] + c.n[1] - 1])); c.a = [a[0].min(z[0]), a[2].min(z[2])]; if super::TOUR[k] % 2 == 1 { c.n = [c.n[1], c.n[0]]; } }
        for c in &mut self.champs { bx(c); }
        v(&mut self.pont); p(&mut self.dalle1); p(&mut self.bloc1); p(&mut self.sablier); p(&mut self.pivot); for l in &mut self.pierres { v(l); } v(&mut self.radeau); p(&mut self.levier_grav);
        v(&mut self.cache); p(&mut self.cristal); v(&mut self.sceau); for c in &mut self.salles { bx(c); } p(&mut self.cadran); v(&mut self.ancres); v(&mut self.trou); bx(&mut self.arene);
        p(&mut self.orig_puits); v(&mut self.couvercle); v(&mut self.memoires); p(&mut self.autel); let (a, b) = super::depuis_ancien_f(k, self.faille[0], self.faille[2]); self.faille[0] = a; self.faille[2] = b; for c in &mut self.orig { bx(c); }
    }
}
/// La hauteur des fûts des ancres du temps : au repos, puis quand Chronos les élève (phases 2 et 3).
pub const ANCRE_H: [i32; 2] = [2, 10];

const K: usize = 3;
/// Le Sanctuaire est bâti dans son ancien repère (avant le plan directeur), puis déplacé et tourné d'un bloc à son
/// emplacement (voir `B::repere`) : son relief se lit donc à l'emplacement actuel.
fn g(u: i32, w: i32) -> Option<i32> { let (a, b) = super::depuis_ancien_f(K, u as f64 + 0.5, w as f64 + 0.5); land_top(K, a, b).map(|y| y as i32) }

/// Un rocher flottant : un dessus plat (marbre), un ventre qui s'effile en pointe, des cristaux qui pendent.
fn rocher(b: &mut B, c: [i32; 3], r: i32, seed: i32) {
    for du in -r..=r { for dw in -r..=r { let d = ((du * du + dw * dw) as f64).sqrt(); let rr = r as f64 * (1.0 + 0.18 * ((dw as f64).atan2(du as f64) * 3.0 + seed as f64).sin());
        if d > rr { continue; } let k = 1.0 - d / rr; let depth = 1 + (k * r as f64 * 1.3) as i32 + (hash_float(du, dw, seed, 5) * 2.0) as i32;
        b.put([c[0] + du, c[1] - depth, c[2] + dw], [c[0] + du, c[1] - 2, c[2] + dw], "marble_black"); b.n(c[0] + du, c[1] - 1, c[2] + dw, "dirt");
        b.n(c[0] + du, c[1], c[2] + dw, if d > rr - 1.2 { "mossy_stone" } else if hash_float(du, dw, seed, 6) < 0.12 { "marble" } else { "grass" });
        let h = hash_float(du, dw, seed, 8); if d < rr - 1.5 && h < 0.35 { b.n(c[0] + du, c[1] + 1, c[2] + dw, if h < 0.2 { "feather_grass" } else { "daisy" }); }
        let h = hash_float(du, dw, seed, 7); if k > 0.2 && h < 0.09 { if h < 0.04 { b.n(c[0] + du, c[1] - depth - 1, c[2] + dw, "crystal_blue_point_down_2"); } else { b.put([c[0] + du, c[1] - depth - 1 - (h * 60.0) as i32 % 4, c[2] + dw], [c[0] + du, c[1] - depth - 1, c[2] + dw], "glow_vine"); } } } }
    if r >= 6 { bouleau(b, c[0] + 1, c[1] + 1, c[2] - 1, 0.3 + (seed as f64 * 0.17).fract() * 0.4); }
}
/// Une colonne de marbre (fût, chapiteau) ; brisée, elle s'arrête plus bas, et ses tambours gisent dans l'herbe à son pied
/// (rien d'un bâtiment ne flotte : tout touche le sol ou la structure).
fn colonne(b: &mut B, u: i32, w: i32, h: i32, brisee: bool, seed: i32) {
    let Some(y) = g(u, w) else { return }; b.n(u, y, w, "chiseled_stone");
    if !brisee { b.put([u, y + 1, w], [u, y + h, w], "stone_pillar"); b.put([u - 1, y + h + 1, w - 1], [u + 1, y + h + 1, w + 1], "marble"); return; }
    let t = 2 + (hash_float(u, w, seed, 1) * 3.0) as i32; b.put([u, y + 1, w], [u, y + t, w], "stone_pillar");
    // les tambours tombés dans l'herbe, couchés au pied du fût
    let s = if hash_float(u, w, seed, 4) < 0.5 { 1 } else { -1 }; for (du, dw) in [(2 * s, 1), (3 * s, 1), (2 * s, -1)] { let (fu, fw) = (u + du, w + dw); if let Some(fy) = g(fu, fw) { b.n(fu, fy + 1, fw, "stone_pillar"); } }
}

/// Une glycine des Anciens : un tronc noueux, une large couronne violette dont les grappes retombent en rideaux.
fn glycine(b: &mut B, u: i32, y: i32, w: i32, h: f64) {
    let t = 4 + (h * 7.0) as i32 % 2; b.put([u, y, w], [u, y + t, w], "oak_log"); b.n(u + 1, y + t - 1, w, "oak_log_x"); b.n(u - 1, y + t, w, "oak_log_x");
    b.put([u - 3, y + t, w - 2], [u + 3, y + t + 1, w + 2], "wisteria_leaves"); b.put([u - 2, y + t, w - 3], [u + 2, y + t + 1, w + 3], "wisteria_leaves"); b.put([u - 1, y + t + 2, w - 1], [u + 1, y + t + 2, w + 1], "wisteria_leaves");
    for (k, (du, dw)) in [(-3, -1), (3, 1), (-2, 3), (2, -3), (-3, 2), (3, -2), (0, 3), (1, -3)].iter().enumerate() { let l = 1 + (hash_float(u + du, w + dw, k as i32, 51) * 3.0) as i32; b.put([u + du, y + t - l, w + dw], [u + du, y + t - 1, w + dw], "wisteria_leaves"); }
}
/// Un bouleau d'argent : un fût blanc et fin, une couronne étroite et pâle.
fn bouleau(b: &mut B, u: i32, y: i32, w: i32, h: f64) {
    let t = 6 + (h * 9.0) as i32 % 3; b.put([u, y, w], [u, y + t, w], "birch_log");
    b.put([u - 1, y + t - 3, w - 1], [u + 1, y + t, w + 1], "birch_leaves"); b.put([u - 2, y + t - 2, w], [u + 2, y + t - 1, w], "birch_leaves"); b.put([u, y + t - 2, w - 2], [u, y + t - 1, w + 2], "birch_leaves"); b.n(u, y + t + 1, w, "birch_leaves");
}
/// Une motte que l'anomalie a arrachée au sol : terre, herbe, parfois un bouleau, des lianes de lumière qui pendent.
fn motte(b: &mut B, c: [i32; 3], r: i32, seed: i32) {
    for du in -r..=r { for dw in -r..=r { let d = ((du * du + dw * dw) as f64).sqrt(); if d > r as f64 + 0.3 { continue; } let depth = 1 + ((r as f64 - d) * 0.9) as i32;
        b.put([c[0] + du, c[1] - depth, c[2] + dw], [c[0] + du, c[1] - 1, c[2] + dw], "dirt"); b.n(c[0] + du, c[1], c[2] + dw, "grass");
        let h = hash_float(du, dw, seed, 52); if d < r as f64 - 0.5 && h < 0.4 { b.n(c[0] + du, c[1] + 1, c[2] + dw, if h < 0.25 { "feather_grass" } else { "daisy" }); }
        if h > 0.85 { b.put([c[0] + du, c[1] - depth - 1 - (h * 30.0) as i32 % 3, c[2] + dw], [c[0] + du, c[1] - depth - 1, c[2] + dw], "glow_vine"); } } }
    if r >= 3 { bouleau(b, c[0], c[1] + 1, c[2], 0.2 + (seed as f64 * 0.31).fract() * 0.6); }
}
/// Les emprises où la végétation ne pousse pas : les trois bâtiments du cœur, l'avenue, le puits, le parvis et le temple,
/// la colonne de la stèle.
fn libre(u: i32, w: i32) -> bool {
    let dans = |a: [i32; 2], z: [i32; 2]| u >= a[0] && u <= z[0] && w >= a[1] && w <= z[1];
    !(dans([-17, 572], [17, 606]) || dans([26, 572], [62, 608]) || dans([-58, 566], [-22, 602]) || dans([-5, 440], [5, 606]) || dans([-6, 558], [6, 574]) || dans([-34, 600], [34, 690]) || dans([46, 552], [58, 568]) || dans([-55, 627], [-33, 653]) || dans([33, 627], [55, 653]))
}
/// La végétation du Sanctuaire raconte l'île : un lieu des Anciens, scellé depuis des siècles, où l'Éther affleure et où
/// la gravité ne tient plus.
/// - l'avenue sacrée : un pavage dont l'herbe et la mousse reprennent les joints, bordé des glycines qu'avaient plantées
///   les Anciens ;
/// - les prés, laissés à eux-mêmes : des herbes pâles (plumets, linaigrettes), des pâquerettes, des fougères sous des
///   bosquets de bouleaux d'argent ; la plaine a repris les murs des dépendances (des pans moussus) ;
/// - là où l'Éther affleure (les grappes de cristal) : une mousse luminescente ;
/// - autour des anomalies : des mottes de terre arrachées au sol qui flottent avec leurs herbes, parfois un bouleau ;
/// - devant le temple : les jardins des Anciens, encore tracés : deux bassins d'eau sombre aux nénuphars, des haies.
fn vie(b: &mut B) {
    for w in 440..606 { for u in -4..=4 { let Some(y) = g(u, w) else { continue }; let h = hash_float(u, w, 30, 1);
        b.n(u, y, w, if u.abs() == 4 { if h < 0.3 { "mossy_stone" } else { "marble" } } else if h < 0.1 { "grass" } else if h < 0.2 { "mossy_stone" } else if (w + u).rem_euclid(9) == 0 { "chiseled_stone" } else { "polished_stone" });
        if h < 0.06 && u.abs() < 4 { b.n(u, y + 1, w, "tall_grass"); } } }
    for w in (491..600).step_by(18) { for u in [-7, 7] { if let Some(y) = g(u, w) { glycine(b, u, y + 1, w, hash_float(u, w, 31, 1)); } } }
    // les jardins des Anciens : deux bassins de part et d'autre du temple, bordés de haies taillées
    for cu in [-44, 44] { let (cw, y0) = (640, g(cu, 640).unwrap_or(super::L0));
        b.put([cu - 7, y0 - 3, cw - 9], [cu + 7, y0, cw + 9], "marble"); b.air([cu - 7, y0 + 1, cw - 9], [cu + 7, y0 + 4, cw + 9]); b.put([cu - 6, y0 - 2, cw - 8], [cu + 6, y0 - 2, cw + 8], "dirt"); b.put([cu - 6, y0 - 1, cw - 8], [cu + 6, y0, cw + 8], "water");
        for (du, dw) in [(-7, -9), (7, -9), (-7, 9), (7, 9)] { b.put([cu + du, y0 + 1, cw + dw], [cu + du, y0 + 2, cw + dw], "stone_pillar"); b.n(cu + du, y0 + 3, cw + dw, "lantern"); }
        for k in 0..14 { let (du, dw) = ((hash_float(cu, k, 32, 1) * 11.0) as i32 - 5, (hash_float(cu, k, 32, 2) * 15.0) as i32 - 7); b.n(cu + du, y0 + 1, cw + dw, "lily_pad"); }
        for w in cw - 14..=cw + 14 { for u in [cu - 10, cu + 10] { if (w - cw).abs() > 2 { if let Some(y) = g(u, w) { b.put([u, y + 1, w], [u, y + 2, w], "oak_leaves_deep"); } } } } }
    // des bosquets de bouleaux d'argent, des buissons, des pans de murs moussus, des grappes de cristal
    let mut pris: Vec<[i32; 2]> = Vec::new(); let mut cristaux: Vec<[i32; 3]> = Vec::new();
    for i in 0..260 { let (u, w) = (((hash_float(i, 3, 37, 1) - 0.5) * 230.0) as i32, 590 + ((hash_float(i, 3, 37, 2) - 0.5) * 230.0) as i32); if !libre(u, w) || (u.abs() < 58 && (626..656).contains(&w)) { continue; } let Some(y) = g(u, w) else { continue };
        if super::land_r(K, ((w - super::LANDS_AVANT[K][1]) as f64).atan2((u - super::LANDS_AVANT[K][0]) as f64)) - ((u - super::LANDS_AVANT[K][0]) as f64).hypot((w - super::LANDS_AVANT[K][1]) as f64) < 6.0 { continue; }
        if pris.iter().any(|a| (a[0] - u).abs() < 6 && (a[1] - w).abs() < 6) { continue; } let h = hash_float(i, 3, 37, 3); let bosquet = super::noise().n2(u as f64 / 40.0 + 3.0, w as f64 / 40.0) > 0.1;
        if bosquet && h < 0.6 { bouleau(b, u, y + 1, w, h * 1.6); pris.push([u, w]); }
        else if h < 0.3 { let r = 1 + (h * 10.0) as i32 % 2; b.put([u - r, y + 1, w - 1], [u + r, y + 1, w + 1], "beech_leaves_deep"); b.put([u - 1, y + 1, w - r], [u + 1, y + 1, w + r], "beech_leaves_deep"); pris.push([u, w]); }
        else if h < 0.62 { let t = 1 + (h * 20.0) as i32 % 3; b.put([u, y + 1, w], [u, y + t, w], "crystal_blue"); b.n(u + 1, y + 1, w, "crystal_blue"); b.n(u, y + t + 1, w, "crystal_blue_point_up_2"); cristaux.push([u, y, w]); pris.push([u, w]); }
        else { let (len, ht) = (3 + (h * 50.0) as i32 % 4, 1 + (h * 70.0) as i32 % 4); let along = h < 0.8;
            for k in 0..len { let (uu, ww) = if along { (u + k, w) } else { (u, w + k) }; let Some(yy) = g(uu, ww) else { continue }; let top = ht - (k * 7 + i).rem_euclid(3).min(ht - 1);
                for y2 in yy + 1..=yy + top { b.n(uu, y2, ww, if hash_float(uu, y2, ww, 39) < 0.5 { "mossy_stone" } else { "marble" }); } }
            pris.push([u, w]); } }
    // l'Éther affleure autour des cristaux : une mousse qui luit
    for c in &cristaux { for du in -3i32..=3 { for dw in -3i32..=3 { if du * du + dw * dw > 9 || (du.abs() <= 1 && dw.abs() <= 1) { continue; } let (u, w) = (c[0] + du, c[2] + dw); if !libre(u, w) { continue; } let Some(y) = g(u, w) else { continue };
        if hash_float(u, w, 42, 1) < 0.55 { b.n(u, y, w, "glow_moss"); } } } }
    // autour de la stèle et au-dessus de la plaine : des mottes arrachées au sol, qui flottent
    for (i, (u, w, hh, r)) in [(40, 548, 9, 2), (70, 575, 12, 3), (48, 585, 7, 1), (78, 545, 16, 2), (-60, 545, 11, 3), (-30, 520, 14, 2), (90, 600, 9, 2), (-85, 610, 18, 3)].iter().enumerate() {
        let Some(y) = g(*u, *w) else { continue }; motte(b, [*u, y + hh, *w], *r, 60 + i as i32); }
    // les prés : des herbes pâles en touffes, des pâquerettes, des fougères sous les bosquets
    for i in 0..9000 { let (u, w) = (((hash_float(i, 5, 41, 1) - 0.5) * 250.0) as i32, 590 + ((hash_float(i, 5, 41, 2) - 0.5) * 250.0) as i32); if !libre(u, w) || pris.iter().any(|a| (a[0] - u).abs() <= 2 && (a[1] - w).abs() <= 2) { continue; }
        let Some(y) = g(u, w) else { continue }; let n = super::noise().n2(u as f64 / 13.0, w as f64 / 13.0); let bosquet = super::noise().n2(u as f64 / 40.0 + 3.0, w as f64 / 40.0) > 0.1; let h = hash_float(i, 5, 41, 3);
        let p = if bosquet { if h < 0.55 { "fern" } else { "tall_grass" } } else if n > 0.3 { if h < 0.55 { "daisy" } else { "cotton_grass" } } else if n < -0.3 { "feather_grass" } else if h < 0.6 { "tall_grass" } else if h < 0.85 { "feather_grass" } else { "daisy" };
        b.n(u, y + 1, w, p); }
}

pub(super) fn build(b: &mut B) -> Infini {
    let mut s = Infini::default(); vie(b);
    // l'avenue des colonnes, du pont au parvis (l'axe reste libre) ; une sur trois est brisée
    for (i, w) in (486..600).step_by(9).enumerate() { for u in [-12, 12] { colonne(b, u, w, 7, (i as i32 * 7 + u).rem_euclid(3) == 0, i as i32); } }
    // des rochers flottants, au-dessus de la plaine
    for (i, (u, w, h, r)) in [(-70, 520, 18, 6), (-48, 640, 26, 5), (80, 620, 22, 7), (-90, 590, 34, 4), (40, 500, 30, 4), (95, 540, 12, 3)].iter().enumerate() {
        let Some(y) = g(*u, *w) else { continue }; rocher(b, [*u, y + h, *w], *r, i as i32 + 3);
        if i < 3 { s.champs.push(([u - r - 6, y - 2, w - r - 6], [u + r + 6, y + h + 8, w + r + 6])); } }
    // la stèle des lois oubliées : un rocher à l'est, une colonne d'anomalie à son flanc ouest
    let (su, sw) = (62, 560); let sy = g(su, sw).unwrap_or(super::L0) + 15; rocher(b, [su, sy, sw], 9, 1);
    s.rocher = ([su - 9, sy - 1, sw - 9], [su + 9, sy + 6, sw + 9]); s.champs.push(([su - 26, sy - 22, sw - 16], [su + 14, sy + 8, sw + 16]));
    for (du, dw) in [(-1, 0), (1, 0), (0, -1), (0, 1), (0, 0)] { b.n(su + 2 + du, sy + 1, sw + dw, "chiseled_stone"); } b.put([su + 2, sy + 2, sw], [su + 2, sy + 3, sw], "stone_pillar"); b.n(su + 2, sy + 4, sw, "aether_rune"); b.n(su + 2, sy + 5, sw, "crystal_blue_point_up_2");
    for (du, dw) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] { b.put([su + 2 + du, sy + 1, sw + dw], [su + 2 + du, sy + 2, sw + dw], "stone_pillar"); b.n(su + 2 + du, sy + 3, sw + dw, "lantern"); }
    s.stele = [su, sy + 1, sw];
    let cu = su - 12; let cy = g(cu, sw).unwrap_or(super::L0);
    for (du, dw) in [(-1, -1), (2, -1), (-1, 2), (2, 2), (0, -1), (1, -1), (-1, 0), (-1, 1), (2, 0), (2, 1), (0, 2), (1, 2)] { b.n(cu + du, cy, sw + dw, "crystal_blue"); }
    // un chemin de pierres plates, de la colonne au rocher (on y saute au sommet)
    for u in cu + 2..su - 4 { b.n(u, sy, sw, "marble"); b.n(u, sy, sw + 1, "marble"); b.n(u, sy - 1, sw, "marble_black"); b.n(u, sy - 1, sw + 1, "marble_black"); }
    s.colonnes.push(Colonne { a: [cu, sw], n: [2, 2], y0: cy + 1, y1: sy + 3, fil: "" });

    // le parvis : une esplanade de pierre polie, au niveau du sol au droit du temple
    let gp = g(0, 615).unwrap_or(super::L0); s.gp = gp; let f = gp + 3; s.f = f;
    b.put([-30, gp - 4, 606], [30, gp, 625], "polished_stone"); b.air([-30, gp + 1, 606], [30, gp + 16, 625]);
    for u in (-30..=30).step_by(6) { b.n(u, gp, 606, "chiseled_stone"); }
    for k in 0..3 { let u = -8 + k * 8; let p = [u, gp + 1, 618]; b.n(u, gp + 1, 618, "pressure_plate"); for (du, dw) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { b.n(u + du, gp, 618 + dw, "aether_rune"); } s.dalles.push(p); }
    // le premier bloc, sur l'esplanade
    s.blocs.push([-15, gp + 1, 610]);
    // le deuxième, que l'anomalie tient en l'air, à huit blocs au-dessus d'un cercle de runes (hors d'atteinte : il faut la télékinésie)
    let ya = g(20, 600).unwrap_or(gp); for du in -1..=1 { for dw in -1..=1 { b.n(20 + du, ya, 600 + dw, "aether_rune"); } } b.air([20, ya + 1, 600], [20, gp + 7, 600]); b.put([20, ya + 1, 600], [20, gp + 7, 600], "light_beam");
    s.blocs.push([20, gp + 8, 600]); s.champs.push(([12, gp - 2, 592], [28, gp + 16, 608]));
    // le troisième, au fond d'un puits fermé d'une grille ; le levier de la grille, au sommet d'un pilier de dix blocs
    let (pu, pw) = (-24, 614); b.put([pu - 2, gp - 7, pw - 2], [pu + 2, gp, pw + 2], "marble_black"); b.air([pu - 1, gp - 6, pw - 1], [pu + 1, gp - 1, pw + 1]); b.put([pu - 1, gp, pw - 1], [pu + 1, gp, pw + 1], "iron_bars");
    s.blocs.push([pu, gp - 6, pw]); for du in -1..=1 { for dw in -1..=1 { s.grille_puits.push([pu + du, gp, pw + dw]); } } b.n(pu, gp - 7, pw, "aether_rune");
    // qui tombe dans le puits en remonte par une colonne d'anomalie, dans un coin
    s.colonnes.push(Colonne { a: [pu - 1, pw - 1], n: [1, 1], y0: gp - 6, y1: gp + 3, fil: "puits" }); s.champs.push(([pu - 1, gp - 7, pw - 1], [pu + 1, gp + 2, pw + 1]));
    b.put([-20, gp + 1, 608], [-20, gp + 9, 608], "stone_pillar"); b.n(-20, gp + 10, 608, "chiseled_stone"); b.n(-20, gp + 11, 608, "lever"); s.levier_puits = [-20, gp + 11, 608];
    for q in s.blocs.clone() { b.n(q[0], q[1], q[2], "push_block"); }

    // le temple : un podium de trois blocs, des marches au nord
    let (u0, u1, w0, w1) = (-26, 26, 627, 680); // les murs extérieurs
    b.put([u0 - 1, gp - 8, w0 - 1], [u1 + 1, f, w1 + 1], "marble");
    for (i, w) in (622..=625).enumerate() { let top = gp + i as i32; b.put([-7, gp - 2, w], [7, top, w], "aether_marble"); b.air([-7, top + 1, w], [7, top + 6, w]); }
    for u in (u0 - 1..=u1 + 1).step_by(4) { b.n(u, f, w0 - 1, "chiseled_stone"); }
    // les murs : la nef du devant (salle des Équilibres) jusqu'à f + 14, le corps du temple jusqu'à f + 28
    let mid = 646; // le mur entre la salle des Équilibres et les deux salles du fond
    b.put([u0, f + 1, w0], [u1, f + 14, mid], "aether_marble"); b.put([u0, f + 1, mid], [u1, f + 28, w1], "aether_marble");
    b.air([u0 + 1, f + 1, w0 + 1], [u1 - 1, f + 13, mid - 1]); // la salle des Équilibres
    b.air([u0 + 1, f + 1, mid + 1], [-1, f + 13, w1 - 1]); b.air([1, f + 1, mid + 1], [u1 - 1, f + 13, w1 - 1]); // pivot, suspendue
    b.air([u0 + 1, f + 15, mid + 1], [-1, f + 27, w1 - 1]); b.air([1, f + 15, mid + 1], [u1 - 1, f + 27, w1 - 1]); // cœur, galerie
    // le pied des murs en marbre noir, une frise de runes, des pilastres
    for (a, z) in [([u0, w0], [u1, w0]), ([u0, w1], [u1, w1]), ([u0, w0], [u0, w1]), ([u1, w0], [u1, w1])] { b.put([a[0], f + 1, a[1]], [z[0], f + 2, z[1]], "marble_black"); }
    for u in (u0..=u1).step_by(4) { b.put([u, f + 1, w0 - 1], [u, f + 13, w0 - 1], "stone_pillar"); b.n(u, f + 14, w0 - 1, "chiseled_stone"); }
    b.put([u0, f + 14, w0], [u1, f + 14, mid], "marble_black"); b.put([u0, f + 28, mid], [u1, f + 28, w1], "marble_black");
    for u in (u0..=u1).step_by(2) { b.n(u, f + 15, w0, "chiseled_stone"); b.n(u, f + 29, mid, "chiseled_stone"); b.n(u, f + 29, w1, "chiseled_stone"); }
    for w in (mid..=w1).step_by(2) { b.n(u0, f + 29, w, "chiseled_stone"); b.n(u1, f + 29, w, "chiseled_stone"); }
    // des vitraux bleus en haut des murs du fond (ils éclairent le cœur et la galerie)
    for w in (650..w1 - 2).step_by(8) { for u in [u0, u1] { b.put([u, f + 18, w], [u, f + 23, w + 1], "stained_glass_blue"); } }
    for u in (u0 + 4..u1 - 2).step_by(8) { b.put([u, f + 18, w1], [u + 1, f + 23, w1], "stained_glass_blue"); }
    // un fronton de cristal au-dessus de la porte
    b.put([-4, f + 9, w0 - 1], [4, f + 9, w0 - 1], "aether_rune"); b.n(0, f + 10, w0 - 1, "crystal_blue"); b.n(0, f + 11, w0 - 1, "crystal_blue_point_up_2");
    // ---- l'extérieur : un portique de dix colonnes sous un fronton doré, des pilastres sur tous les murs, des corniches d'or,
    // une frise de runes qui luit, de hautes verrières, quatre tours d'angle coiffées d'or ----
    for u in u0 - 1..=u1 + 1 { if u.abs() <= 7 { continue; } b.put([u, gp - 2, 621], [u, f, w0 - 2], "marble"); }
    for u in [-25, -21, -17, -13, -9, 9, 13, 17, 21, 25] { b.n(u, f + 1, 622, "chiseled_stone"); b.put([u, f + 2, 622], [u, f + 12, 622], "stone_pillar"); b.n(u, f + 13, 622, "chiseled_stone"); }
    b.put([u0 - 1, f + 14, 621], [u1 + 1, f + 14, w0 - 1], "aether_marble"); b.put([u0 - 1, f + 15, 621], [u1 + 1, f + 15, 621], "aether_gold"); b.put([u0 - 1, f + 13, 621], [u1 + 1, f + 13, 621], "aether_marble");
    for u in (u0..=u1).step_by(2) { b.n(u, f + 13, 621, "aether_rune"); }
    for i in 0..8 { let half = 22 - i * 3; b.put([-half, f + 15 + i, 621], [half, f + 15 + i, 622], "aether_marble"); b.n(-half, f + 15 + i, 621, "aether_gold"); b.n(half, f + 15 + i, 621, "aether_gold"); b.n(-half - 1, f + 15 + i, 621, "aether_gold"); b.n(half + 1, f + 15 + i, 621, "aether_gold"); }
    b.put([-1, f + 23, 621], [1, f + 23, 621], "aether_gold"); for (du, dy) in [(0, 0), (-1, 1), (1, 1), (0, 2), (-1, -1), (1, -1), (0, -2)] { b.n(du, f + 18 + dy, 620, "aether_rune"); } b.n(0, f + 18, 619, "crystal_blue");
    for w in (w0 + 2..w1).step_by(4) { for u in [u0 - 1, u1 + 1] { b.put([u, f + 1, w], [u, if w <= mid { f + 13 } else { f + 27 }, w], "stone_pillar"); } }
    for u in (u0 + 2..u1).step_by(4) { b.put([u, f + 1, w1 + 1], [u, f + 27, w1 + 1], "stone_pillar"); }
    for (a, z, y) in [([u0 - 1, w0 - 1], [u1 + 1, mid], f + 14), ([u0 - 1, mid], [u1 + 1, w1 + 1], f + 28)] { for u in a[0]..=z[0] { for w in a[1]..=z[1] { if u == a[0] || u == z[0] || w == a[1] || w == z[1] { b.n(u, y, w, "aether_gold"); } } } }
    for (a, z) in [([u0, mid], [u0, w1]), ([u1, mid], [u1, w1]), ([u0, w1], [u1, w1])] { for u in a[0]..=z[0] { for w in a[1]..=z[1] { if (u + w).rem_euclid(2) == 0 { b.n(u, f + 26, w, "aether_rune"); } } } }
    for (a, z) in [([u0, w0], [u0, mid]), ([u1, w0], [u1, mid])] { for w in a[1]..=z[1] { if w % 2 == 0 { b.n(a[0], f + 12, w, "aether_rune"); } } }
    // de hautes verrières (elles éclairent les salles du bas)
    for w in (650..w1 - 2).step_by(8) { for u in [u0, u1] { b.put([u, f + 4, w], [u, f + 10, w + 1], "stained_glass_blue"); } }
    for w in [630, 638] { for u in [u0, u1] { b.put([u, f + 4, w], [u, f + 10, w + 1], "stained_glass_blue"); } }
    for u in [-20, -16, 15, 19] { b.put([u, f + 4, w0], [u + 1, f + 10, w0], "stained_glass_blue"); }
    for u in (u0 + 4..u1 - 2).step_by(8) { b.put([u, f + 4, w1], [u + 1, f + 10, w1], "stained_glass_blue"); }
    // les tours d'angle du corps du temple, coiffées d'une pyramide d'or ; des pinacles aux angles de la nef
    for (u, w) in [(u0 + 1, mid + 1), (u1 - 1, mid + 1), (u0 + 1, w1 - 1), (u1 - 1, w1 - 1)] { b.put([u - 1, f + 29, w - 1], [u + 1, f + 36, w + 1], "aether_marble"); b.put([u - 1, f + 33, w - 1], [u + 1, f + 33, w + 1], "aether_rune");
        b.put([u - 2, f + 37, w - 2], [u + 2, f + 37, w + 2], "aether_gold"); b.put([u - 1, f + 38, w - 1], [u + 1, f + 38, w + 1], "aether_gold"); b.n(u, f + 39, w, "aether_gold"); b.n(u, f + 40, w, "crystal_blue_point_up_2"); }
    for u in [u0, u1] { b.put([u, f + 15, w0], [u, f + 18, w0], "stone_pillar"); b.n(u, f + 19, w0, "aether_gold"); b.n(u, f + 20, w0, "crystal_blue_point_up_2"); }
    // les bannières bleues entre les colonnes du portique
    for u in [-23, -19, -15, 15, 19, 23] { b.put([u, f + 9, w0 - 1], [u, f + 11, w0 - 1], "banner_blue"); }
    // la porte : un voile de verre d'Éther, qui s'efface quand les trois dalles portent leur bloc
    for u in -2..=2 { for y in f + 1..=f + 5 { b.n(u, y, w0, "aether_glass"); s.porte.push([u, y, w0]); } }
    let lumiere = |b: &mut B, u: i32, y: i32, w: i32| b.n(u, y, w, "wall_lantern");
    // ---- 1. la salle des Équilibres (w0 + 1 .. mid - 1) ----
    let (t0, t1) = (634, 637); b.air([u0 + 1, f - 7, t0], [u1 - 1, f, t1]); b.put([u0 + 1, f - 8, t0], [u1 - 1, f - 8, t1], "marble_black");
    for u in (u0 + 2..u1 - 1).step_by(5) { b.n(u, f - 8, (t0 + t1) / 2, "aether_rune"); }
    for u in -1..=1 { for w in t0..=t1 { s.pont.push([u, f, w]); } }
    s.dalle1 = [0, f + 1, 642]; b.n(0, f + 1, 642, "pressure_plate"); for (du, dw) in [(-1, 0), (1, 0), (0, 1)] { b.n(du, f, 642 + dw, "aether_rune"); }
    s.bloc1 = [-12, f + 1, 630]; b.n(-12, f + 1, 630, "push_block");
    s.sablier = [-23, f + 1, 629]; b.n(-23, f + 1, 629, "lever"); b.n(-24, f + 1, 629, "aether_rune"); b.n(-23, f + 1, 628, "aether_rune");
    s.colonnes.push(Colonne { a: [22, t0], n: [2, 1], y0: f - 7, y1: f + 3, fil: "" }); b.n(22, f - 8, t0, "aether_rune"); b.n(23, f - 8, t0, "aether_rune");
    s.champs.push(([u0 + 1, f - 8, t0], [u1 - 1, f + 2, t1]));
    for u in (u0 + 3..u1 - 1).step_by(6) { lumiere(b, u, f + 6, w0 + 1); lumiere(b, u, f + 6, mid - 1); }
    for u in [-18, 18] { for w in [631, 641] { b.put([u, f + 1, w], [u, f + 13, w], "stone_pillar"); } }
    b.air([-15, f + 1, mid], [-13, f + 4, mid]); // vers la salle pivotante
    // ---- 2. la salle pivotante (u0 + 1 .. -1, mid + 1 .. w1 - 1) ----
    // le gouffre prend toute la salle au sud du quai d'entrée, sauf un balcon contre le mur est (la porte de la salle suivante)
    let pc = [-13, f, 663]; s.pivot = pc; b.air([u0 + 1, f - 7, pc[2] - 8], [-1, f, w1 - 1]); b.put([u0 + 1, f - 8, pc[2] - 8], [-1, f - 8, w1 - 1], "marble_black");
    b.put([-4, f - 7, 661], [-1, f, 665], "marble_black"); b.put([-4, f, 661], [-1, f, 665], "aether_marble");
    b.put([pc[0], f - 7, pc[2]], [pc[0], f - 1, pc[2]], "marble_black"); b.n(pc[0], f, pc[2], "aether_rune");
    s.colonnes.push(Colonne { a: [pc[0] + 7, pc[2] - 8], n: [1, 1], y0: f - 7, y1: f + 3, fil: "" }); b.n(pc[0] + 7, f - 8, pc[2] - 8, "aether_rune");
    s.champs.push(([u0 + 1, f - 8, pc[2] - 8], [-1, f + 2, w1 - 1]));
    for (u, w) in [(u0 + 2, mid + 2), (-2, mid + 2)] { b.put([u, f + 1, w], [u, f + 13, w], "stone_pillar"); }
    for (u, w) in [(u0 + 2, w1 - 2), (-2, w1 - 2)] { b.put([u, f - 7, w], [u, f + 13, w], "stone_pillar"); }
    for w in (mid + 3..w1 - 1).step_by(6) { lumiere(b, u0 + 1, f + 6, w); lumiere(b, -1, f + 6, w); }
    b.air([0, f + 1, 662], [0, f + 4, 664]); // vers la salle suspendue
    // ---- 3. la salle des plateformes suspendues (1 .. u1 - 1) ----
    // le gouffre : de la porte (le rebord ouest, jusqu'à w 665) au rebord sud (w 672), sur toute la largeur au sud du rebord ouest
    b.air([5, f - 7, mid + 1], [u1 - 1, f, 671]); b.put([5, f - 8, mid + 1], [u1 - 1, f - 8, 671], "marble_black"); b.air([1, f - 7, 666], [4, f, 671]); b.put([1, f - 8, 666], [4, f - 8, 671], "marble_black");
    let pierres = |u: i32| -> Vec<[i32; 3]> { let mut v = Vec::new(); for uu in u..=u + 1 { for w in 661..=663 { v.push([uu, f, w]); } } v };
    for (k, u) in [6, 9, 12, 15, 18].iter().enumerate() { s.pierres[k % 2].extend(pierres(*u)); }
    for u in 21..=23 { for w in 661..=663 { s.radeau.push([u, f, w]); } }
    s.colonnes.push(Colonne { a: [5, 657], n: [1, 1], y0: f - 7, y1: f + 3, fil: "" }); b.n(5, f - 8, 657, "aether_rune");
    s.champs.push(([1, f - 8, mid + 1], [u1 - 1, f + 2, 671]));
    // la colonne de gravité : du rebord sud jusqu'à la galerie (un levier la réveille) ; le plafond est percé au-dessus
    s.levier_grav = [20, f + 1, 676]; b.n(20, f + 1, 676, "lever"); for (du, dw) in [(-1, 0), (0, 1)] { b.n(20 + du, f + 1, 676 + dw, "aether_rune"); }
    for (du, dw) in [(-1, -1), (2, -1), (-1, 2), (2, 2), (0, -1), (1, -1), (-1, 0), (-1, 1), (2, 0), (2, 1), (0, 2), (1, 2)] { b.n(23 + du, f, 677 + dw, "crystal_blue"); }
    b.air([23, f + 14, 677], [24, f + 14, 678]); s.colonnes.push(Colonne { a: [23, 677], n: [2, 2], y0: f + 1, y1: f + 17, fil: "grav" });
    s.champs.push(([18, f + 1, 672], [u1 - 1, f + 20, w1 - 1]));
    for (u, w) in [(2, mid + 2), (2, w1 - 2)] { b.put([u, f + 1, w], [u, f + 13, w], "stone_pillar"); }
    for w in (mid + 3..w1 - 1).step_by(6) { lumiere(b, 1, f + 6, w); lumiere(b, u1 - 1, f + 6, w); }
    // la lumière : des lustres sous les plafonds, des runes qui luisent au bord des gouffres et au fond
    for (u, w) in [(-12, 632), (0, 632), (12, 632), (-12, 641), (12, 641), (-19, 650), (-7, 650), (-19, 676), (-7, 676), (8, 652), (17, 652), (11, 668), (20, 668), (8, 676), (17, 676)] { b.n(u, f + 13, w, "chandelier"); }
    for (u, w) in [(10, 655), (19, 663), (-13, 650), (-13, 676), (-22, 663), (12, 663)] { b.n(u, f + 27, w, "chandelier"); let _ = (u, w); }
    for w in mid + 1..=665 { b.n(4, f, w, "aether_rune"); } for u in 1..u1 { b.n(u, f, 672, "aether_rune"); } for u in u0 + 1..0 { b.n(u, f, 654, "aether_rune"); }
    for u in (u0 + 2..u1 - 1).step_by(3) { for w in (mid + 2..w1 - 1).step_by(3) { if u != 0 { b.n(u, f - 8, w, "aether_rune"); } } }
    for u in (u0 + 2..u1 - 1).step_by(4) { b.n(u, f, 633, "aether_rune"); b.n(u, f, 638, "aether_rune"); }
    // ---- 4. la galerie (au-dessus de la salle suspendue) ----
    for u in (3..u1 - 1).step_by(5) { b.n(u, f + 14, 655, "aether_rune"); b.n(u, f + 14, 667, "aether_rune"); }
    for w in (mid + 3..w1 - 1).step_by(5) { lumiere(b, u1 - 1, f + 20, w); }
    for u in [6, 12, 18] { for w in [654, 672] { b.put([u, f + 15, w], [u, f + 27, w], "stone_pillar"); } }
    for w in 662..=664 { for y in f + 15..=f + 17 { s.cache.push([0, y, w]); } } // le pan de mur qui n'existe pas (du même marbre que le reste)
    // ---- 5. le cœur (au-dessus de la salle pivotante) ----
    s.cristal = [-13, f + 15, 663];
    b.put([-15, f + 15, 661], [-11, f + 15, 665], "marble_black"); b.put([-14, f + 16, 662], [-12, f + 16, 664], "chiseled_stone"); b.n(-13, f + 17, 663, "aether_rune");
    b.put([-13, f + 19, 663], [-13, f + 20, 663], "crystal_white"); b.n(-13, f + 18, 663, "crystal_blue_point_down_2"); b.n(-13, f + 21, 663, "crystal_blue_point_up_2");
    for (du, dw) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] { b.put([-13 + du, f + 15, 663 + dw], [-13 + du, f + 18, 663 + dw], "stone_pillar"); b.n(-13 + du, f + 19, 663 + dw, "lantern"); }
    for w in (mid + 3..w1 - 1).step_by(6) { lumiere(b, u0 + 1, f + 20, w); }
    // l'escalier du toit, le long du mur ouest, scellé d'un voile d'Éther en bas
    for i in 0..13 { let w = 652 + i; b.put([u0 + 1, f + 15, w], [u0 + 2, f + 15 + i, w], "aether_marble"); }
    b.air([u0 + 1, f + 28, 660], [u0 + 2, f + 28, 665]); b.put([u0 + 3, f + 15, 651], [u0 + 3, f + 27, 665], "aether_marble");
    for u in [u0 + 1, u0 + 2] { for y in f + 15..=f + 17 { b.n(u, y, 651, "aether_glass"); s.sceau.push([u, y, 651]); } }
    // ---- 6. le toit : la salle du Temps, où veille Chronos ----
    let r = f + 28; s.toit = r; let cc = [0, 663]; s.cadran = [cc[0], r + 1, cc[1]];
    for u in u0 + 1..u1 { for w in mid + 1..w1 { let d = (((u - cc[0]) * (u - cc[0]) + (w - cc[1]) * (w - cc[1])) as f64).sqrt();
        if d <= 15.5 { b.n(u, r, w, if (13.4..14.6).contains(&d) { "aether_rune" } else if d < 1.6 { "aether_rune" } else if d < 2.6 { "chiseled_stone" } else { "marble_black" }); } } }
    for k in 0..12 { let a = k as f64 * std::f64::consts::TAU / 12.0; let (u, w) = (cc[0] + (a.sin() * 12.0).round() as i32, cc[1] - (a.cos() * 12.0).round() as i32); b.n(u, r, w, "crystal_white"); }
    for i in 3..10 { b.n(cc[0], r, cc[1] - i, "polished_stone"); } for i in 3..7 { b.n(cc[0] + i, r, cc[1], "polished_stone"); } // les aiguilles (midi, trois heures)
    // le parapet tout autour, des pilastres aux angles
    for (a, z) in [([u0, mid], [u1, mid]), ([u0, w1], [u1, w1]), ([u0, mid], [u0, w1]), ([u1, mid], [u1, w1])] { b.put([a[0], r + 1, a[1]], [z[0], r + 2, z[1]], "aether_marble"); }
    for (u, w) in [(u0, mid), (u1, mid), (u0, w1), (u1, w1)] { b.put([u, r + 1, w], [u, r + 6, w], "stone_pillar"); b.n(u, r + 7, w, "crystal_blue_point_up_2"); }
    // les quatre ancres du temps : un socle, un fût, le cristal (l'ancre), et sur lui un levier (le verrou du temps)
    for (du, dw) in [(0, -11), (11, 0), (0, 11), (-11, 0)] { let (u, w) = (cc[0] + du, cc[1] + dw); b.put([u - 1, r + 1, w - 1], [u + 1, r + 1, w + 1], "chiseled_stone");
        b.put([u, r + 2, w], [u, r + 1 + ANCRE_H[0], w], "stone_pillar"); b.n(u, r + 2 + ANCRE_H[0], w, "crystal_white"); b.n(u, r + 3 + ANCRE_H[0], w, "lever"); s.ancres.push([u, r + 1, w]); }
    for w in 660..=665 { for u in [u0 + 1, u0 + 2] { s.trou.push([u, r, w]); } }
    s.arene = ([u0 + 1, r + 1, mid + 1], [u1 - 1, r + 30, w1 - 1]);
    // ---- 7. le Sanctuaire originel, sous l'avenue : un puits (on y descend dans un air lent, une colonne d'anomalie remonte),
    // un vestibule, les grandes archives et leurs cinq projections mémorielles, la salle du Puits et sa faille ----
    let (pw, yb) = (566, 6); let gy0 = g(0, pw).unwrap_or(super::L0); s.orig_puits = [0, gy0, pw];
    b.put([-4, yb, pw - 4], [4, gy0, pw + 4], "marble_black"); b.air([-2, yb + 1, pw - 2], [2, gy0 + 3, pw + 2]);
    for u in -3..=3 { for w in pw - 3..=pw + 3 { if (u * u + (w - pw) * (w - pw)) >= 9 { b.n(u, gy0, w, "aether_rune"); } } }
    for u in -2..=2 { for w in pw - 2..=pw + 2 { b.n(u, gy0, w, "aether_glass"); s.couvercle.push([u, gy0, w]); } }
    for (u, w) in [(-3, pw - 3), (3, pw - 3), (-3, pw + 3), (3, pw + 3)] { b.put([u, gy0 + 1, w], [u, gy0 + 3, w], "stone_pillar"); b.n(u, gy0 + 4, w, "lantern"); }
    s.colonnes.push(Colonne { a: [-2, pw - 2], n: [1, 5], y0: yb + 1, y1: gy0 + 2, fil: "" }); s.champs.push(([-2, yb, pw - 2], [2, gy0 + 4, pw + 2]));
    b.air([-5, yb + 1, 558], [5, yb + 6, pw + 2]); b.put([-5, yb, 558], [5, yb, pw + 2], "polished_stone"); // le vestibule
    b.air([-2, yb + 1, 548], [2, yb + 5, 557]); b.put([-2, yb, 548], [2, yb, 557], "polished_stone"); // le couloir
    b.put([-19, yb - 1, 519], [19, yb + 11, 548], "marble_black"); b.air([-18, yb + 1, 520], [18, yb + 10, 547]); b.put([-18, yb, 520], [18, yb, 547], "polished_stone"); // les archives
    b.air([-2, yb + 1, 547], [2, yb + 5, 548]);
    for w in (522..=546).step_by(4) { for u in [-18, 18] { b.put([u, yb + 1, w], [u, yb + 4, w + 2], "bookshelf"); } }
    for w in (523..=545).step_by(6) { for u in [-12, 12] { b.put([u, yb + 1, w], [u, yb + 10, w], "stone_pillar"); b.n(u, yb + 8, w + 1, "wall_lantern"); } }
    for (u, w) in [(-6, 543), (6, 538), (-6, 533), (6, 528)] { for du in -1..=1 { for dw in -1..=1 { b.n(u + du, yb, w + dw, "aether_rune"); } } s.memoires.push([u, yb + 1, w]); b.n(u, yb + 1, w, "chiseled_stone"); }
    for u in [-9, 9] { for w in [526, 536, 544] { b.n(u, yb + 1, w, "books_pile"); } }
    b.put([-10, yb - 1, 503], [10, yb + 11, 520], "marble_black"); b.air([-9, yb + 1, 504], [9, yb + 10, 519]); b.put([-9, yb, 504], [9, yb, 519], "polished_stone"); b.air([-2, yb + 1, 519], [2, yb + 6, 520]); // la salle du Puits
    // la maquette du Puits : un anneau de runes, un fût de cristal, la faille au-dessus ; l'autel au fond
    for u in -4..=4 { for w in 507..=515 { let d = ((u * u + (w - 511) * (w - 511)) as f64).sqrt(); if (2.5..4.5).contains(&d) { b.n(u, yb, w, "aether_rune"); } else if d < 2.5 { b.n(u, yb, w, "marble_black"); } } }
    b.put([0, yb + 1, 511], [0, yb + 3, 511], "crystal_blue"); b.n(0, yb + 4, 511, "crystal_blue_point_up_2"); s.faille = [0.5, (yb + 7) as f64, 511.5];
    b.n(0, yb + 1, 505, "altar"); b.n(-1, yb + 1, 505, "lantern"); b.n(1, yb + 1, 505, "lantern"); s.autel = [0, yb + 1, 505]; s.memoires.push([0, yb + 1, 508]);
    s.orig = [([-2, yb, pw - 2], [2, gy0 + 3, pw + 2]), ([-18, yb + 1, 520], [18, yb + 10, 547]), ([-9, yb + 1, 504], [9, yb + 10, 519])];
    // les salles
    s.salles = [([-30, gp, 606], [30, gp + 16, 625]), ([u0 + 1, f - 8, w0 + 1], [u1 - 1, f + 13, mid - 1]), ([u0 + 1, f - 8, mid + 1], [-1, f + 13, w1 - 1]), ([1, f - 8, mid + 1], [u1 - 1, f + 13, w1 - 1]),
        ([1, f + 15, mid + 1], [u1 - 1, f + 27, w1 - 1]), ([u0 + 1, f + 15, mid + 1], [-1, f + 27, w1 - 1]), ([u0, f - 8, w0], [u1, f + 28, w1])];
    s
}
