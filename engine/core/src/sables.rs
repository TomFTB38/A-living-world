//! Le Temple des sables, la cité ensevelie du chapitre II : là où dort le premier sceau. Il n'est pas dans le monde généré :
//! il se pose quand Nayra en parle (dans le sable du désert, à deux ou trois cents pas de son village), puis se bâtit quand le
//! joueur approche et que le monde y est chargé. Bâti avec les mécanismes génériques (`mecanismes.rs`) :
//! - **En surface (S)** : des dunes, des sommets de colonnes et un obélisque qui dépassent du sable, une tête de statue
//!   enfouie jusqu'au menton, un portail de grès sur un escalier **comblé de sable** : on le dégage à la pelle.
//! - **Le vestibule (A)** : deux gardiens de grès, des fresques, l'inscription des prêtres (le codex).
//! - **La salle des miroirs (R1)** : une lampe d'Éther, enchâssée dans le mur, lance un rayon ; trois miroirs pivotent sur leur
//!   pied (clic droit) ; il faut conduire la lumière jusqu'à l'œil de cristal, qui lève la grille. Un miroir est un leurre.
//! - **La salle ensevelie (R2)** : le sable l'a remplie à hauteur de poitrine ; il faut creuser pour trouver la dalle, puis le
//!   bloc de pierre, et le pousser dessus (la grille ne tient qu'au poids de la pierre). Sorti sans réussir, le bloc revient.
//! - **La galerie des pièges (R3)**, par un couloir bas qui passe sous l'escalier : des herses de pics qui sortent en cadence, des masques qui crachent des fléchettes ;
//!   dans le mur sud, une pierre fêlée cache une chambre secrète (un coffre, un trésor des prêtres).
//! - **La salle du Colosse (R4)** : le Colosse de grès s'y lève ; les grilles retombent derrière ; vaincu, elles se relèvent.
//!   Un levier ouvre le passage qui ramène au vestibule (un raccourci).
//! - **Le premier sceau (R5)** : un cercle de grès et d'obsidienne, cinq branches de cristal, dont une est noire et fendue.
//! Le sous-sol est scellé, sauf le sable (l'escalier et la salle ensevelie se creusent) et la pierre fêlée ; les éléments
//! indispensables (miroirs, lampe, œil, dalle, bloc, levier, coffre) sont protégés un à un. La surface ne l'est pas.
//! Vérifié par `tests/campagne.rs`, salle par salle, avec le solveur de chemins `sanctuaire::reach` et le tracé du rayon.
use crate::blocks::{by_name, Id};
use crate::mecanismes::{Guard, Hint, Home, Mech, Pulse, Seal, Wire};
use crate::noise::hash_float;
use crate::session::Session;
use crate::shapes::{facing_of, variant};
use crate::sites::Plan;

/// Les salles sont à `DEPTH` blocs sous l'entrée (leur sol est `v = 0`).
pub const DEPTH: i32 = 10;
/// Le préfixe des fils du temple.
pub const TAG: &str = "sab:";
/// Les fils que les objectifs peuvent attendre.
pub const WIRES: [&str; 3] = ["t1", "t2", "t4"];
/// Les salles (intérieur : u0, u1, w0, w1, hauteur), relatives à l'entrée.
pub const A: (i32, i32, i32, i32, i32) = (-5, 5, 2, 8, 6);
pub const R1: (i32, i32, i32, i32, i32) = (8, 20, 0, 10, 6);
pub const R2: (i32, i32, i32, i32, i32) = (8, 20, -12, -4, 5);
pub const R3: (i32, i32, i32, i32, i32) = (-12, -3, -10, -7, 4);
/// Le couloir bas qui mène de la salle ensevelie à la galerie, sous l'escalier.
pub const CORRIDOR: (i32, i32, i32, i32, i32) = (-2, 7, -9, -8, 2);
pub const SECRET: (i32, i32, i32, i32, i32) = (-8, -4, -4, -2, 3);
pub const R4: (i32, i32, i32, i32, i32) = (-28, -15, -16, -2, 9);
pub const R5: (i32, i32, i32, i32, i32) = (-24, -18, -28, -20, 8);
/// L'esplanade de surface : son centre (u, w) et son rayon.
pub const PLAZA: (i32, i32, i32) = (0, -10, 11);
/// Les zones que les objectifs reconnaissent.
pub const ZONES: [(&str, (i32, i32, i32, i32, i32)); 8] = [("S", (-11, 11, -21, 1, 5)), ("A", A), ("R1", R1), ("R2", R2), ("R3", R3), ("R4", R4), ("R5", R5), ("secret", SECRET)];
/// La lampe d'Éther (le rayon part vers l'est), les miroirs (et leur face au départ), l'œil de cristal.
pub const LAMP: [i32; 3] = [7, 1, 9];
pub const MIRRORS: [([i32; 3], u8); 3] = [([15, 1, 9], 2), ([15, 1, 2], 0), ([10, 1, 2], 0)];
pub const EYE: [i32; 3] = [21, 1, 2];
const R1_GATE: [[i32; 3]; 4] = [[13, 1, -1], [14, 1, -1], [13, 2, -1], [14, 2, -1]];
/// La dalle et le bloc, sous le sable.
pub const R2_PLATE: [i32; 3] = [18, 0, -8];
pub const R2_BLOCK: [i32; 3] = [11, 1, -8];
const R2_GATE: [[i32; 3]; 4] = [[7, 1, -9], [7, 2, -9], [7, 1, -8], [7, 2, -8]];
/// Les herses de pics (u, de w0 à w1), les masques à fléchettes.
pub const R3_SPIKES: [(i32, i32, i32); 4] = [(3, -9, -8), (-4, -10, -7), (-7, -10, -7), (-10, -10, -7)];
pub const R3_DARTS: [[i32; 3]; 2] = [[-5, 2, -11], [-9, 2, -11]];
/// La pierre fêlée (deux blocs) qui cache la chambre secrète ; son coffre.
pub const CRACK: [[i32; 3]; 2] = [[-6, 1, -6], [-6, 2, -6]];
pub const CHEST: [i32; 3] = [-6, 1, -3];
/// Le Colosse, et les grilles qui retombent pendant le combat (l'entrée, la porte du sceau).
pub const BOSS: &str = "colosse_gres"; pub const BOSS_AT: [f64; 3] = [-21.0, 1.0, -9.0];
const R4_IN: [[i32; 3]; 4] = [[-13, 1, -9], [-13, 2, -9], [-13, 1, -8], [-13, 2, -8]];
const R4_OUT: [[i32; 3]; 9] = [[-22, 1, -17], [-21, 1, -17], [-20, 1, -17], [-22, 2, -17], [-21, 2, -17], [-20, 2, -17], [-22, 3, -17], [-21, 3, -17], [-20, 3, -17]];
/// Le levier du raccourci, et la grille qu'il lève (côté Colosse).
pub const R4_LEVER: [i32; 3] = [-23, 2, -2];
const R4_GATE: [[i32; 3]; 4] = [[-25, 1, -1], [-24, 1, -1], [-25, 2, -1], [-24, 2, -1]];
/// Le centre du sceau, au sol de sa chambre.
pub const SEAL_AT: [i32; 3] = [-21, 0, -24];
/// L'étendue du sous-sol (scellée, sauf le sable et la pierre fêlée), l'emprise du temple (pour savoir s'il est chargé).
pub const UNDER: ([i32; 3], [i32; 3]) = ([-30, -1, -30], [22, DEPTH - 1, 12]);
pub const SPAN: ([i32; 2], [i32; 2]) = ([-30, 22], [-30, 12]);

struct S<'a> { p: &'a mut Plan, x: i32, f: i32, z: i32 }
impl S<'_> {
    fn at(&self, u: i32, v: i32, w: i32) -> (i32, i32, i32) { (self.x + u, self.f + v, self.z + w) }
    fn n(&mut self, u: i32, v: i32, w: i32, n: &'static str) { let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, n); }
    fn t(&mut self, u: i32, v: i32, w: i32, n: &'static str, dx: i32, dz: i32) { let (x, y, z) = self.at(u, v, w); self.p.turn(x, y, z, n, dx, dz); }
    fn air(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); self.p.air(x, y, z); }
    fn h(&self, u: i32, w: i32, k: i32) -> f64 { hash_float(self.x + u, self.z + w, 8111, k) }
    /// Le grès des prêtres : surtout du grès, des blocs de calcaire taillé, quelques pierres rouges.
    fn stone(&self, u: i32, v: i32, w: i32) -> &'static str { let h = self.h(u + 131 * v, w, 9); if h < 0.12 { "red_sandstone" } else if h < 0.3 { "limestone_masonry" } else { "sandstone" } }
    fn wall(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); if self.p.m.get(&(x, y, z)) == Some(&-1) { return; } let s = self.stone(u, v, w); self.p.n(x, y, z, s); }
    fn room(&mut self, r: (i32, i32, i32, i32, i32)) {
        let (u0, u1, w0, w1, h) = r;
        for u in u0 - 1..=u1 + 1 { for w in w0 - 1..=w1 + 1 { for v in 0..=h + 1 { if u >= u0 && u <= u1 && w >= w0 && w <= w1 && v >= 1 && v <= h { self.air(u, v, w); } else { self.wall(u, v, w); } } } }
    }
    fn bars(&mut self, l: &[[i32; 3]], along_z: bool) { for q in l { if along_z { self.t(q[0], q[1], q[2], "iron_bars", 1, 0); } else { self.n(q[0], q[1], q[2], "iron_bars"); } } }
    fn column(&mut self, u: i32, w: i32, v0: i32, v1: i32) { for v in v0..=v1 { self.n(u, v, w, if v == v0 { "column_base" } else if v == v1 { "column_capital" } else { "column_shaft" }); } }
    fn statue(&mut self, u: i32, v: i32, w: i32, dx: i32, dz: i32) { self.t(u, v, w, "statue_base", dx, dz); self.t(u, v + 1, w, "statue_top", dx, dz); }
}

/// Pose le temple dans le plan : `o` est le sol de l'entrée (en surface) ; les salles sont dessous.
pub(crate) fn carve(p: &mut Plan, o: [i32; 3]) {
    let mut s = S { p, x: o[0], f: o[1] - DEPTH, z: o[2] }; let top = DEPTH;
    // Les dunes : un lit de grès sous le sable, des ondulations d'un ou deux blocs ; le ciel dégagé au-dessus.
    let (pu, pw, pr) = PLAZA;
    for du in -pr - 2..=pr + 2 { for dw in -pr - 2..=pr + 2 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > pr as f64 + 2.5 { continue; } let (u, w) = (pu + du, pw + dw);
        for v in top - 3..top { s.n(u, v, w, "sandstone"); } s.n(u, top, w, "sand");
        let dune = ((u as f64 * 0.42).sin() + (w as f64 * 0.31 + 1.3).sin() + 2.0 * s.h(u, w, 1) - 1.0) * (1.0 - (d / (pr as f64 + 2.5)).powi(2)); let hh = dune.clamp(0.0, 2.0) as i32;
        for v in top + 1..=top + hh { s.n(u, v, w, "sand"); } for v in top + hh + 1..top + 10 { s.air(u, v, w); } } }
    // Ce qui dépasse du sable : un obélisque, des chapiteaux, une tête de statue enfouie, un portail sur l'escalier.
    for v in top + 1..top + 8 { s.n(-7, v, -15, if v == top + 7 { "crystal_white" } else { "sandstone" }); } s.t(-7, top + 4, -15, "wall_relief", 0, 1);
    for (u, w, hgt) in [(6, -16, 3), (8, -10, 2), (-9, -6, 2), (5, -3, 1)] { s.column(u, w, top + 1, top + hgt); }
    s.statue(7, top + 1, -6, 0, 1); for (u, w) in [(6, -6), (8, -6), (7, -5)] { s.n(u, top + 1, w, "sand"); }
    for u in [-2, 2] { for v in top + 1..=top + 4 { s.n(u, v, -12, "sandstone"); } } for u in -2..=2 { s.n(u, top + 5, -12, "red_sandstone"); } s.t(0, top + 5, -12, "sun_disc", 0, 1);
    // Le palier, puis l'escalier, vers le sud, comblé de sable sous la première marche (on le dégage à la pelle).
    s.room((-1, 1, -1, 1, 3));
    for k in 0..DEPTH { let w = -(DEPTH + 1) + k; let st = DEPTH - 1 - k;
        for u in -1..=1 { for v in st - 3..st { s.wall(u, v, w); } s.t(u, st, w, "sandstone_stairs", 0, -1); let open = if k <= 1 { top + 4 } else { st + 3 }; for v in st + 1..=open { if k == 0 || v > top { s.air(u, v, w); } else { s.n(u, v, w, "sand"); } } if k > 1 { s.wall(u, st + 4, w); } }
        for u in [-2, 2] { for v in st - 1..=(st + 4).min(top) { s.wall(u, v, w); } } }
    for u in -1..=1 { s.n(u, 1, -1, "sand"); }
    // Le vestibule : deux gardiens de grès, des fresques, l'inscription des prêtres, des braseros.
    s.room(A);
    // le passage dérobé (avant les décors) : du Colosse au vestibule, derrière une grille que lève le levier du Colosse ;
    // et la chambre secrète, derrière la pierre fêlée de la galerie
    s.room((-25, -24, -1, 5, 2)); s.room((-25, -6, 4, 5, 2)); s.room(SECRET); for q in CRACK { s.air(q[0], q[1], q[2] + 1); }
    for (u, w) in [(-4, 3), (4, 3), (-4, 7), (4, 7)] { s.column(u, w, 1, A.4); } for u in [-2, 2] { s.statue(u, 1, 8, 0, 1); }
    for u in [-3, 0, 3] { s.t(u, 3, 9, "wall_relief", 0, 1); } s.t(0, 2, 9, "sun_disc", 0, 1); for (u, w) in [(-5, 2), (5, 2)] { s.n(u, 1, w, "brazier_stand"); }
    // 1 — les miroirs : la lampe d'Éther dans le mur ouest, trois miroirs, l'œil de cristal dans le mur est
    s.room((6, 7, 4, 6, 3)); s.room(R1);
    for (u, w) in [(11, 5), (18, 5), (18, 9)] { s.column(u, w, 1, R1.4); } s.n(LAMP[0], LAMP[1], LAMP[2], "crystal_white"); for v in [2, 3] { s.t(LAMP[0], v, LAMP[2], "wall_relief", -1, 0); }
    for (q, f) in MIRRORS { let n = match f { 1 => "sun_mirror@1", 2 => "sun_mirror@2", 3 => "sun_mirror@3", _ => "sun_mirror" }; s.n(q[0], q[1], q[2], n); }
    s.t(EYE[0], EYE[1], EYE[2], "sun_receptor", 1, 0); s.t(21, 3, 2, "wall_relief", 1, 0); s.t(14, 4, 11, "wall_relief", 0, 1);
    s.room((13, 14, -3, -1, 2)); s.bars(&R1_GATE, false);
    // 2 — la salle ensevelie : du sable à hauteur de poitrine ; dessous, la dalle et le bloc
    s.room(R2); // (le sable vient à la fin : les passages ne doivent pas le prendre pour un mur)
    for (u, w) in [(8, -12), (20, -12), (8, -4), (20, -4)] { s.column(u, w, 3, R2.4); } s.t(14, 4, -13, "wall_relief", 0, -1);
    s.room(CORRIDOR); s.bars(&R2_GATE, true);
    // 3 — la galerie des pièges : quatre herses de pics, deux masques, la pierre fêlée dans le mur sud
    s.room(R3); for (u, w0, w1) in R3_SPIKES { for w in w0..=w1 { s.n(u, 1, w, "spikes_down"); } } for d in R3_DARTS { s.n(d[0], d[1], d[2], "dart_trap"); }
    for q in CRACK { s.n(q[0], q[1], q[2], "cracked_wall"); } for u in [-10, -4] { s.t(u, 3, -6, "wall_relief", 0, 1); }
    // la chambre secrète : le coffre des prêtres, deux idoles, des braseros
    s.n(CHEST[0], CHEST[1], CHEST[2], "chest"); for u in [-8, -4] { s.n(u, 1, -2, "brazier_stand"); } s.n(-7, 1, -4, "gold_idol"); s.n(-5, 1, -4, "gold_idol");
    // 4 — la salle du Colosse : haute, quatre grandes colonnes, des coulées de sable dans les coins
    s.room((-14, -13, -9, -8, 2)); s.room(R4);
    for (u, w) in [(-25, -13), (-18, -13), (-25, -5), (-18, -5)] { s.column(u, w, 1, R4.4); } for (u, w) in [(-28, -16), (-15, -16), (-28, -2), (-15, -2)] { for v in 1..=2 { s.n(u, v, w, "sand"); } }
    for w in [-14, -9, -4] { s.t(-29, 4, w, "wall_relief", -1, 0); } for (u, w, dx) in [(-28, -10, -1), (-15, -12, 1)] { s.t(u, 3, w, "wall_sconce", dx, 0); }
    s.t(R4_LEVER[0], R4_LEVER[1], R4_LEVER[2], "lever", 0, 1); s.bars(&R4_GATE, false);
    // 5 — le premier sceau : un cercle de grès rouge et d'obsidienne, cinq branches de cristal ; l'une est noire, fendue
    s.room((-22, -20, -19, -17, 3)); s.room(R5);
    for du in -4..=4 { for dw in -4..=4 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > 4.4 { continue; } let (u, w) = (SEAL_AT[0] + du, SEAL_AT[2] + dw);
        s.n(u, 0, w, if d > 3.5 { "red_sandstone" } else if d > 2.6 { "obsidian" } else if d < 0.8 { "crystal_white" } else { "limestone_masonry" }); } }
    for k in 0..5 { let a = k as f64 * std::f64::consts::TAU / 5.0; let (u, w) = (SEAL_AT[0] + (a.sin() * 3.0).round() as i32, SEAL_AT[2] + (a.cos() * 3.0).round() as i32);
        s.n(u, 1, w, if k == 0 { "obsidian" } else { "crystal_violet" }); if k > 0 { s.n(u, 2, w, "crystal_violet_point_up_1"); } }
    for (u, w) in [(-21, -27), (-20, -26), (-21, -25)] { s.n(u, 0, w, "crystal_violet"); } // la fêlure, de la branche noire vers le cœur
    for u in [-23, -19] { s.t(u, 4, -29, "wall_relief", 0, -1); }
    // le sable de la salle ensevelie, à hauteur de poitrine ; dessous, la dalle et le bloc
    for u in R2.0..=R2.1 { for w in R2.2..=R2.3 { for v in 1..=2 { let (x, y, z) = s.at(u, v, w); if s.p.m.get(&(x, y, z)) == Some(&-1) { s.n(u, v, w, "sand"); } } } }
    s.n(R2_PLATE[0], R2_PLATE[1], R2_PLATE[2], "pressure_plate"); s.n(R2_BLOCK[0], R2_BLOCK[1], R2_BLOCK[2], "push_block");
}

/// La case absolue d'un point relatif.
pub fn at(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { [o[0] + q[0], o[1] - DEPTH + q[1], o[2] + q[2]] }
/// La boîte (absolue) d'une salle.
pub fn zone(o: [i32; 3], r: (i32, i32, i32, i32, i32)) -> ([i32; 3], [i32; 3]) {
    if r == ZONES[0].1 { return ([o[0] + r.0, o[1], o[2] + r.2], [o[0] + r.1, o[1] + r.4, o[2] + r.3]); } // la surface
    (at(o, [r.0, 1, r.2]), at(o, [r.1, r.4, r.3]))
}
/// Le coffre de la chambre secrète.
pub fn chest(o: [i32; 3]) -> [i32; 3] { at(o, CHEST) }
/// L'emprise absolue du temple.
pub fn span(o: [i32; 3]) -> ([i32; 3], [i32; 3]) { (at(o, [SPAN.0[0], -1, SPAN.1[0]]), at(o, [SPAN.0[1], DEPTH + 12, SPAN.1[1]])) }
/// Les cases indispensables : la lampe, les miroirs, l'œil, la dalle, le levier, le coffre.
pub fn essentials(o: [i32; 3]) -> Vec<[i32; 3]> { let mut v: Vec<[i32; 3]> = MIRRORS.iter().map(|m| at(o, m.0)).collect(); v.extend([at(o, LAMP), at(o, EYE), at(o, R2_PLATE), at(o, R4_LEVER), at(o, CHEST)]); v }
/// Le plan du temple, pour les essais : bloc posé (> 0) ou vide (-1), par case.
pub fn carve_plan(o: [i32; 3]) -> std::collections::BTreeMap<(i32, i32, i32), i32> { let mut p = Plan::new(); carve(&mut p, o); p.m }

/// Une boîte moins des trous : les boîtes qui couvrent le reste.
fn subtract(b: ([i32; 3], [i32; 3]), holes: &[([i32; 3], [i32; 3])]) -> Vec<([i32; 3], [i32; 3])> {
    let mut out = vec![b];
    for h in holes { let mut next = Vec::new();
        for (lo, hi) in out { if (0..3).any(|i| h.1[i] < lo[i] || h.0[i] > hi[i]) { next.push((lo, hi)); continue; }
            let (mut lo, mut hi) = (lo, hi);
            for i in 0..3 { if h.0[i] > lo[i] { let mut a = hi; a[i] = h.0[i] - 1; next.push((lo, a)); lo[i] = h.0[i]; } if h.1[i] < hi[i] { let mut a = lo; a[i] = h.1[i] + 1; next.push((a, hi)); hi[i] = h.1[i]; } } }
        out = next; }
    out
}

/// Les mécanismes du temple bâti en `o`.
pub fn mechs(o: [i32; 3]) -> Mech {
    let at = |q: [i32; 3]| at(o, q); let ats = |l: &[[i32; 3]]| -> Vec<[i32; 3]> { l.iter().map(|q| at(*q)).collect() };
    let iron = by_name("iron_bars").unwrap_or(0); let iron_z = variant(iron, facing_of(1.0, 0.0), false, false, false);
    let gate = |l: &[[i32; 3]], b: Id| -> Vec<([i32; 3], Id)> { l.iter().map(|q| (at(*q), b)).collect() };
    let name = |n: &str| format!("{TAG}{n}"); let mut m = Mech::default();
    // la lumière : un rayon d'Éther, de jour comme de nuit
    m.beams.push(crate::mecanismes::Beam { src: at(LAMP), dir: (1, 0), day: false, cells: Vec::new(), lit: Vec::new(), t: 0.0 });
    m.wires.push(Wire { name: name("t1"), inputs: vec![at(EYE)], latch: true, doors: gate(&R1_GATE, iron), ..Default::default() });
    m.wires.push(Wire { name: name("t2"), inputs: vec![at(R2_PLATE)], doors: gate(&R2_GATE, iron_z), ..Default::default() });
    let (a, b) = zone(o, R2); m.homes.push(Home { min: a, max: b, homes: vec![at(R2_BLOCK)], keep: name("t2") });
    for (k, (u, w0, w1)) in R3_SPIKES.iter().enumerate() { m.pulses.push(Pulse { spikes: (*w0..=*w1).map(|w| at([*u, 1, w])).collect(), period: 2.6, up: 0.45, phase: k as f64 * 0.65, ..Default::default() }); }
    m.pulses.push(Pulse { darts: ats(&R3_DARTS), period: 2.2, up: 0.0, phase: 0.6, ..Default::default() });
    let (a, b) = zone(o, R4); let mut d = gate(&R4_IN, iron_z); d.extend(gate(&R4_OUT, iron));
    m.guards.push(Guard { min: a, max: b, species: BOSS.into(), at: [o[0] as f64 + BOSS_AT[0] + 0.5, (o[1] - DEPTH) as f64 + BOSS_AT[1], o[2] as f64 + BOSS_AT[2] + 0.5], doors: d, state: 0 });
    m.wires.push(Wire { name: name("t4"), inputs: vec![at(R4_LEVER)], latch: true, doors: gate(&R4_GATE, iron), ..Default::default() });
    // le sceau : tout le sous-sol, sauf le sable de l'escalier et de la salle ensevelie, et la pierre fêlée
    let stair = (at([-1, -1, -11]), at([1, DEPTH + 4, 1])); let sand = zone(o, R2); let crack = (at(CRACK[0]), at(CRACK[1]));
    for (lo, hi) in subtract((at(UNDER.0), at(UNDER.1)), &[stair, sand, crack]) { m.seals.push(Seal { min: lo, max: hi, until: String::new() }); }
    for (r, t, xp) in [(A, "Le vestibule des prêtres. Sous le disque solaire, une inscription : « Ce que la lumière ne touche pas, le sable le garde. » (Clic droit : tourner un miroir.)", 0.0),
        (R1, "Une lampe d'Éther brûle dans le mur, des miroirs d'or attendent sur leur pied. Quelque part, un œil de cristal veut la lumière.", 0.0),
        (R2, "Le sable a tout envahi. Sous vos pieds, quelque chose de dur sonne creux : une dalle, peut-être, et un bloc de pierre taillée.", 0.0),
        (R3, "Les herses sortent en cadence, les masques crachent. Observez le rythme avant de courir.", 0.0),
        (SECRET, "Une chambre secrète : le trésor des prêtres, oublié depuis mille ans.", 60.0),
        (R4, "Une salle immense. Entre les colonnes, une statue de grès plus haute qu'une maison. Elle n'est pas tout à fait immobile.", 0.0),
        (R5, "Le premier sceau. Cinq branches de cristal autour d'un cœur de lumière ; l'une est noire, et fendue jusqu'au cœur.", 0.0)] {
        let (a, b) = zone(o, r); m.hints.push(Hint { min: a, max: b, text: t.into(), shown: false, xp }); }
    m
}

impl Session {
    /// Bâtit le temple ici (le monde doit y être chargé) et branche ses mécanismes, une fois.
    pub fn build_temple(&mut self, o: [i32; 3]) {
        let mut p = Plan::new(); carve(&mut p, o);
        let e: Vec<(i32, i32, i32, Id)> = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| (x, y, z, if b < 0 { 0 } else { b as Id })).collect();
        self.world.edit_many(&e);
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs(o)); } self.dirty = true;
    }
    /// Le monde est-il chargé sur toute l'emprise du temple ?
    pub fn temple_loaded(&self, o: [i32; 3]) -> bool {
        let (su, sw) = SPAN; [(su[0], sw[0]), (su[1], sw[0]), (su[0], sw[1]), (su[1], sw[1]), (0, 0)].iter().all(|(u, w)| crate::player::Voxels::get(&self.world, o[0] + u, o[1], o[2] + w).is_some())
    }
}
