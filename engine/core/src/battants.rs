//! Les battants qui bougent : la porte qui pivote sur ses gonds, le couvercle du coffre qui se lève et retombe.
//!
//! Le monde ne connaît que deux états (fermé, ouvert). Quand on en change, le bloc prend tout de suite son état d'arrivée
//! et sa case est retirée du maillage (`cache`) ; pendant le mouvement, la pièce mobile est dessinée à part, tournée
//! autour de ses gonds ; à la fin, la case revient au maillage et la pièce reste encore un instant à sa place d'arrivée,
//! le temps que le morceau soit remaillé (sans trou ni saut).
use crate::view::M4;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Le temps que met une porte à pivoter, un couvercle à se lever ou à retomber (secondes).
pub const DOOR_T: f64 = 0.34; pub const LID_T: f64 = 0.32;
/// Le temps pendant lequel la pièce reste dessinée à l'arrivée, le temps du remaillage.
const TIENT: f64 = 0.3;

static N: AtomicUsize = AtomicUsize::new(0);
static CACHES: Mutex<Vec<[i32; 3]>> = Mutex::new(Vec::new());
/// Cette case est-elle en mouvement (le mailleur la saute) ?
pub fn cache(x: i32, y: i32, z: i32) -> bool { N.load(Ordering::Relaxed) > 0 && CACHES.lock().unwrap().contains(&[x, y, z]) }
pub fn cacher(p: [i32; 3]) { let mut v = CACHES.lock().unwrap(); v.push(p); N.store(v.len(), Ordering::Relaxed); }
pub fn montrer(p: [i32; 3]) { let mut v = CACHES.lock().unwrap(); if let Some(i) = v.iter().position(|q| *q == p) { v.swap_remove(i); } N.store(v.len(), Ordering::Relaxed); }

/// Un battant en mouvement. `porte` : une porte (sa case basse en `p`, `haut` si elle a sa moitié haute), sinon un
/// coffre. `de` et `a` : l'ouverture au départ et à l'arrivée (0 fermé, 1 ouvert). `t` : le temps écoulé.
#[derive(Clone, Copy, Debug)]
pub struct Battant { pub p: [i32; 3], pub porte: bool, pub haut: bool, pub facing: u8, pub de: f64, pub a: f64, pub t: f64, pub rendu: bool,
    /** l'essence (`bois::BOIS`) */ pub bois: u8, /** le coffre légendaire */ pub leg: bool, /** le coffre d'Éther */ pub eth: bool, /** la moitié d'un grand coffre (`mobilier::chest_side`) */ pub cote: i8 }
impl Battant {
    pub fn duree(&self) -> f64 { if self.porte { DOOR_T } else { LID_T } }
    pub fn cases(&self) -> Vec<[i32; 3]> { let mut v = vec![self.p]; if self.haut { v.push([self.p[0], self.p[1] + 1, self.p[2]]); } v }
    /// L'ouverture à l'instant présent : un départ souple, une arrivée qui se pose (la porte se plaque, le couvercle retombe).
    pub fn ouverture(&self) -> f64 { let u = (self.t / self.duree()).clamp(0.0, 1.0); let e = if self.a < self.de { u * u * (1.6 - 0.6 * u) } else { 1.0 - (1.0 - u).powi(3) }; self.de + (self.a - self.de) * e }
    /// Fini de bouger et remaillé : on peut l'oublier.
    pub fn fini(&self) -> bool { self.t >= self.duree() + TIENT }
    /// Les pièces à dessiner : (nom de la pièce, matrice).
    pub fn pieces(&self) -> Vec<(&'static str, M4)> {
        let f = self.facing; let o = self.ouverture();
        let w = self.bois as usize % PORTES.len(); let k = if self.eth { 8 } else if self.leg { 7 } else { w };
        if self.porte { vec![(PORTES[w], porte(self.p, f, o))] } else { let (c, l) = pieces_coffre(k, self.cote); vec![(c, caisse(self.p, f)), (l, couvercle(self.p, f, o))] }
    }
}

/// Une transformation affine : l'image des trois axes (colonnes), puis le déplacement.
#[derive(Clone, Copy)] struct Af { l: [[f64; 3]; 3], t: [f64; 3] }
impl Af {
    fn id() -> Af { Af { l: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t: [0.0; 3] } }
    fn tr(v: [f64; 3]) -> Af { Af { t: v, ..Af::id() } }
    /// Rotation autour de y : x' = cos·x + sin·z, z' = -sin·x + cos·z (comme `view::trs`).
    fn ry(a: f64) -> Af { let (c, s) = (a.cos(), a.sin()); Af { l: [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]], t: [0.0; 3] } }
    /// Rotation autour de x : y' = cos·y - sin·z, z' = sin·y + cos·z.
    fn rx(a: f64) -> Af { let (c, s) = (a.cos(), a.sin()); Af { l: [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]], t: [0.0; 3] } }
    fn ap(&self, v: [f64; 3]) -> [f64; 3] { [0, 1, 2].map(|r| self.l[0][r] * v[0] + self.l[1][r] * v[1] + self.l[2][r] * v[2]) }
    /// self ∘ b : b d'abord.
    fn puis(&self, b: Af) -> Af { let t = self.ap(b.t); Af { l: [self.ap(b.l[0]), self.ap(b.l[1]), self.ap(b.l[2])], t: [t[0] + self.t[0], t[1] + self.t[1], t[2] + self.t[2]] } }
    fn m4(&self) -> M4 { let f = |v: f64| v as f32; let l = &self.l; [f(l[0][0]), f(l[0][1]), f(l[0][2]), 0.0, f(l[1][0]), f(l[1][1]), f(l[1][2]), 0.0, f(l[2][0]), f(l[2][1]), f(l[2][2]), 0.0, f(self.t[0]), f(self.t[1]), f(self.t[2]), 1.0] }
}
/// Le quart de tour des blocs orientés, `f` fois : (x, z) devient (z, 1 - x) (`shapes::turn`, `meubles::draw`).
fn sens(f: u8) -> Af { let q = Af::tr([0.0, 0.0, 1.0]).puis(Af::ry(std::f64::consts::FRAC_PI_2)); let mut a = Af::id(); for _ in 0..f % 4 { a = q.puis(a); } a }
fn case(p: [i32; 3], f: u8) -> Af { Af::tr([p[0] as f64, p[1] as f64, p[2] as f64]).puis(sens(f)) }
/// La porte à l'ouverture `o` : le battant fermé (sens 0) pivote d'un quart de tour autour de l'axe de ses gonds.
pub fn porte(p: [i32; 3], f: u8, o: f64) -> M4 { let h = crate::shapes::PANEL * 0.5; case(p, f).puis(Af::tr([h, 0.0, h])).puis(Af::ry(-o * std::f64::consts::FRAC_PI_2)).puis(Af::tr([-h, 0.0, -h])).m4() }
pub fn caisse(p: [i32; 3], f: u8) -> M4 { case(p, f).m4() }
/// Le couvercle à l'ouverture `o` : il tourne autour de ses charnières, au dos de la caisse.
pub fn couvercle(p: [i32; 3], f: u8, o: f64) -> M4 { let (hy, hz) = crate::meubles::CHARNIERE; case(p, f).puis(Af::tr([0.0, hy, hz])).puis(Af::rx(o * crate::meubles::OUVERT)).puis(Af::tr([0.0, -hy, -hz])).m4() }

/// Les pièces mobiles, maillées comme dans le monde : le battant entier (ses deux moitiés), la caisse et le couvercle.
/// Les noms des pièces : une porte et un coffre par essence (`bois::BOIS`), puis le coffre légendaire.
pub const PORTES: [&str; 7] = ["porte_battant", "porte_battant_birch", "porte_battant_spruce", "porte_battant_beech", "porte_battant_acacia", "porte_battant_palm", "porte_battant_dead"];
pub const CAISSES: [&str; 9] = ["coffre_caisse", "coffre_caisse_birch", "coffre_caisse_spruce", "coffre_caisse_beech", "coffre_caisse_acacia", "coffre_caisse_palm", "coffre_caisse_dead", "coffre_caisse_legendaire", "coffre_caisse_ether"];
pub const COUVERCLES: [&str; 9] = ["coffre_couvercle", "coffre_couvercle_birch", "coffre_couvercle_spruce", "coffre_couvercle_beech", "coffre_couvercle_acacia", "coffre_couvercle_palm", "coffre_couvercle_dead", "coffre_couvercle_legendaire", "coffre_couvercle_ether"];
/// Les noms des pièces d'un coffre (sorte `k` : une essence, ou le légendaire en dernier) selon sa moitié.
fn pieces_coffre(k: usize, cote: i8) -> (&'static str, &'static str) {
    static N: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();
    let v = N.get_or_init(|| (0..CAISSES.len()).flat_map(|k| [-1i8, 0, 1].map(move |c| if c == 0 { (CAISSES[k], COUVERCLES[k]) } else {
        let sfx = if c < 0 { "_g" } else { "_d" }; (&*Box::leak(format!("{}{sfx}", CAISSES[k]).into_boxed_str()), &*Box::leak(format!("{}{sfx}", COUVERCLES[k]).into_boxed_str())) })).collect());
    v[k * 3 + (cote.clamp(-1, 1) + 1) as usize]
}
pub fn parts() -> Vec<(&'static str, crate::mesher::VBuf)> {
    use crate::blocks::by_name; let mut v = Vec::new();
    for w in 0..CAISSES.len() {
        let st = if w == 8 { 2 } else if w == 7 { 1 } else { 0 }; let leg = st != 0;
        if !leg { let mut porte = crate::mesher::VBuf::new(800);
            for (n, y) in [("door", 0.0), ("door_001", 1.0)] { if let Some(i) = by_name(n).and_then(crate::shapes::info) { crate::mesher::door_leaf(&mut porte, 0.0, y, 0.0, i, 255.0, 0.0); } }
            let n = porte.n; crate::bois::repeindre(&mut porte, 0, n, w); v.push((PORTES[w], porte)); }
        for cote in [-1i8, 0, 1] { let (mut c, mut k) = crate::meubles::coffre_pieces(st, cote); if !leg { for b in [&mut c, &mut k] { let n = b.n; crate::bois::repeindre(b, 0, n, w); } }
            let (nc, nk) = pieces_coffre(w, cote); v.push((nc, c)); v.push((nk, k)); }
    }
    v
}

/// Pour l'aperçu (`examples/porte_coffre_vue`) : la porte de la pièce d'essai et deux coffres, à l'instant `t` (0 à 1)
/// de leur ouverture.
pub fn apercu(t: f64) -> Vec<(&'static str, M4)> {
    let b = |p: [i32; 3], porte: bool, facing: u8| Battant { p, porte, haut: porte, facing, de: 0.0, a: 1.0, t: t * if porte { DOOR_T } else { LID_T }, rendu: false, bois: 0, leg: false, eth: false, cote: 0 };
    [b([5, 21, 10], true, 2), b([2, 21, 5], false, 0), b([4, 21, 5], false, 1)].iter().flat_map(|x| x.pieces()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pt(m: &M4, v: [f64; 3]) -> [f64; 3] { [0, 1, 2].map(|k| m[k] as f64 * v[0] + m[4 + k] as f64 * v[1] + m[8 + k] as f64 * v[2] + m[12 + k] as f64) }
    fn proche(a: [f64; 3], b: [f64; 3]) -> bool { (0..3).all(|k| (a[k] - b[k]).abs() < 1e-4) }
    #[test]
    fn les_pivots_rejoignent_les_etats_du_monde() {
        let p = crate::shapes::PANEL;
        for f in 0..4u8 {
            // fermé : identique au bloc ; ouvert : le battant fermé tourné tombe sur la boîte du battant ouvert du monde
            let t = |bb: [f64; 6]| crate::shapes::turn(bb, f);
            let (fe, ou) = (t([0.0, 0.0, 0.0, 1.0, 1.0, p]), t([0.0, 0.0, 0.0, p, 1.0, 1.0]));
            let m0 = porte([0, 0, 0], f, 0.0); let m1 = porte([0, 0, 0], f, 1.0);
            let coins = |bb: [f64; 6]| { let mut v = Vec::new(); for x in [bb[0], bb[3]] { for z in [bb[2], bb[5]] { v.push([x, 0.0, z]); } } v };
            let dans = |q: [f64; 3], bb: [f64; 6]| q[0] > bb[0] - 1e-4 && q[0] < bb[3] + 1e-4 && q[2] > bb[2] - 1e-4 && q[2] < bb[5] + 1e-4;
            for c in coins([0.0, 0.0, 0.0, 1.0, 1.0, p]) { assert!(dans(pt(&m0, c), fe), "sens {f} fermé"); assert!(dans(pt(&m1, c), ou), "sens {f} ouvert : {:?} hors de {:?}", pt(&m1, c), ou); }
            // le couvercle fermé ne bouge pas ; ouvert, son bord avant monte au-dessus des charnières
            let k0 = couvercle([0, 0, 0], f, 0.0); assert!(proche(pt(&k0, [0.5, 0.6, 0.2]), pt(&caisse([0, 0, 0], f), [0.5, 0.6, 0.2])));
            assert!(pt(&couvercle([0, 0, 0], f, 1.0), [0.5, 0.6, 0.16])[1] > 1.1, "le couvercle se lève");
        }
    }
}
