//! Le Sanctuaire gelé, sous les montagnes, chapitre III : là où dort le deuxième sceau, que le peuple de Thoren a juré de
//! garder. Comme la cité ensevelie, il se pose quand Thoren en parle (dans la montagne, à deux ou trois cents pas de son
//! village), puis se bâtit à l'approche. Tout y est fait des mécanismes génériques (`mecanismes.rs`) :
//! - **En surface (S)** : un cercle de pierres levées sous la neige, une arche de granit sur l'escalier qui s'enfonce.
//! - **Le froid** : tout le sanctuaire est glacé (un `Chill` de 24 degrés) ; près d'un brasero allumé, on se réchauffe.
//!   Sans fourrure, ni feu, le corps se refroidit et, transi, on perd de la vie : il faut avancer de feu en feu.
//! - **Le vestibule du serment (A)** : deux braseros éteints (du bois, une torche ou un silex, et ils brûlent), le coffre des
//!   gardiens (du bois, des torches), l'inscription du serment.
//! - **La salle de glace (R1)** : tout le sol est gelé ; le bloc poussé glisse jusqu'à ce qu'un pilier l'arrête, ou qu'il
//!   passe sur la dalle de cristal (il s'y arrête). Trois poussées au moins. Sorti sans réussir, le bloc revient.
//! - **La forge gelée (R2)** : deux leviers pris dans la glace. La pioche n'y mord pas : il faut allumer le brasero qui fait
//!   face à chacun et attendre que la glace fonde (`Thaw`). Les deux leviers abaissés, la grille du couloir se lève.
//! - **Le puits des terrasses (R3)** : trois niveaux, à trois blocs l'un de l'autre, tous de glace. Un bloc poussé du haut
//!   glisse, tombe, glisse encore ; la dalle est tout en bas. Des échelles remontent. Trois poussées au moins.
//! - **La salle du Gardien (R4)** : le Gardien du givre s'y lève ; les grilles retombent ; vaincu, elles se relèvent.
//! - **Le deuxième sceau (R5)** : intact, mais la glace s'y fend ; une fresque montre que les ancêtres de Thoren savaient.
//! Le sous-sol est scellé ; les éléments indispensables sont protégés un à un. Vérifié par `tests/campagne.rs`.
use crate::blocks::{by_name, Id};
use crate::mecanismes::{Chill, Guard, Hint, Home, Mech, Seal, Thaw, Wire};
use crate::noise::hash_float;
use crate::session::Session;
use crate::shapes::{facing_of, variant};
use crate::sites::Plan;

/// Les salles du haut sont à `DEPTH` blocs sous l'entrée (leur sol est `v = 0`).
pub const DEPTH: i32 = 12;
/// Le préfixe des fils du sanctuaire.
pub const TAG: &str = "giv:";
/// Les fils que les objectifs peuvent attendre : la salle de glace, les deux leviers dégelés, la dalle du puits.
pub const WIRES: [&str; 5] = ["t1", "t2", "t3", "degel1", "degel2"];
/// Les salles (intérieur : u0, u1, w0, w1, bas, haut), relatives à l'entrée.
pub type Room = (i32, i32, i32, i32, i32, i32);
pub const A: Room = (-5, 5, 2, 8, 1, 6);
pub const R1: Room = (8, 18, 0, 10, 0, 5);
pub const R2: Room = (8, 18, -12, -4, 1, 5);
pub const R3: Room = (-14, -3, -12, -2, -5, 6);
pub const R4: Room = (-33, -20, -13, 1, -5, 3);
pub const R5: Room = (-30, -22, -27, -18, -5, 3);
/// L'esplanade de surface : son centre (u, w) et son rayon.
pub const PLAZA: (i32, i32, i32) = (0, -12, 10);
/// Les zones que les objectifs reconnaissent (la surface d'abord).
pub const ZONES: [(&str, Room); 7] = [("S", (-10, 10, -22, -2, DEPTH + 1, DEPTH + 5)), ("A", A), ("R1", R1), ("R2", R2), ("R3", R3), ("R4", R4), ("R5", R5)];
/// Le froid du sanctuaire (degrés retirés à l'air).
pub const COLD: f64 = 24.0;

/// La salle de glace : la dalle de cristal (au sol), le bloc, les piliers (u, w : au niveau du bloc, v = 0).
pub const R1_TARGET: [i32; 3] = [11, -1, 2];
pub const R1_BLOCK: [i32; 3] = [16, 0, 8];
pub const R1_PILLARS: [(i32, i32); 7] = [(12, 8), (13, 1), (9, 5), (15, 3), (17, 5), (10, 9), (14, 6)];
const R1_GATE: [[i32; 3]; 4] = [[13, 1, -1], [14, 1, -1], [13, 2, -1], [14, 2, -1]];
/// La forge gelée : les deux leviers (contre le mur nord), la glace qui les prend, les braseros qui leur font face.
pub const R2_LEVERS: [[i32; 3]; 2] = [[9, 1, -12], [17, 1, -12]];
pub const R2_FIRES: [[i32; 3]; 2] = [[9, 1, -9], [17, 1, -9]];
/// Le temps (s) qu'un brasero doit brûler pour libérer un levier.
pub const THAW_T: f64 = 6.0;
/// La glace d'un levier : un bloc de trois sur deux, de deux d'épais, autour du levier.
pub fn r2_ice(k: usize) -> Vec<[i32; 3]> { let l = R2_LEVERS[k]; let mut v = Vec::new(); for u in l[0] - 1..=l[0] + 1 { for y in 1..=2 { for w in -12..=-11 { if [u, y, w] != l { v.push([u, y, w]); } } } } v }
/// Le couloir qui mène de la forge au puits, sous l'escalier ; sa grille (contre la forge).
const CORRIDOR: Room = (-2, 7, -9, -8, 1, 2);
const R2_GATE: [[i32; 3]; 4] = [[7, 1, -9], [7, 2, -9], [7, 1, -8], [7, 2, -8]];
/// Le puits des terrasses : le haut (u ≥ -6, sol 0), le milieu (u -10 à -7, sol -3), le bas (u ≤ -11, sol -6) ; le bloc
/// (en haut), les piliers du milieu, la dalle (en bas, au sol), les échelles.
pub const R3_BLOCK: [i32; 3] = [-4, 1, -9];
pub const R3_PILLARS: [[i32; 3]; 2] = [[-9, -2, -9], [-8, -2, -4]];
pub const R3_PLATE: [i32; 3] = [-13, -6, -5];
const R3_GATE: [[i32; 3]; 6] = [[-15, -5, -6], [-15, -4, -6], [-15, -5, -5], [-15, -4, -5], [-15, -5, -4], [-15, -4, -4]];
/// Le Gardien, et les grilles qui retombent pendant le combat (l'entrée, la porte du sceau).
pub const BOSS: &str = "gardien_givre"; pub const BOSS_AT: [f64; 3] = [-27.0, -5.0, -6.0];
const R4_IN: [[i32; 3]; 6] = [[-19, -5, -6], [-19, -4, -6], [-19, -5, -5], [-19, -4, -5], [-19, -5, -4], [-19, -4, -4]];
const R4_OUT: [[i32; 3]; 9] = [[-27, -5, -14], [-26, -5, -14], [-25, -5, -14], [-27, -4, -14], [-26, -4, -14], [-25, -4, -14], [-27, -3, -14], [-26, -3, -14], [-25, -3, -14]];
/// Le centre du sceau, au sol de sa chambre ; le coffre des ancêtres ; le coffre des gardiens (vestibule).
pub const SEAL_AT: [i32; 3] = [-26, -6, -22];
pub const CHEST: [i32; 3] = [-29, -5, -26];
pub const SUPPLY: [i32; 3] = [-4, 1, 8];
/// Les braseros du vestibule et de la salle du Gardien.
pub const BRAZIERS: [[i32; 3]; 4] = [[-4, 1, 4], [4, 1, 4], [-21, -5, -1], [-21, -5, -11]];
/// L'étendue du sous-sol (scellée), l'emprise du sanctuaire (pour savoir s'il est chargé).
pub const UNDER: ([i32; 3], [i32; 3]) = ([-34, -7, -28], [19, DEPTH - 1, 11]);
pub const SPAN: ([i32; 2], [i32; 2]) = ([-34, 19], [-28, 11]);

struct S<'a> { p: &'a mut Plan, x: i32, f: i32, z: i32 }
impl S<'_> {
    fn at(&self, u: i32, v: i32, w: i32) -> (i32, i32, i32) { (self.x + u, self.f + v, self.z + w) }
    fn n(&mut self, u: i32, v: i32, w: i32, n: &'static str) { let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, n); }
    fn t(&mut self, u: i32, v: i32, w: i32, n: &'static str, dx: i32, dz: i32) { let (x, y, z) = self.at(u, v, w); self.p.turn(x, y, z, n, dx, dz); }
    fn air(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); self.p.air(x, y, z); }
    fn h(&self, u: i32, w: i32, k: i32) -> f64 { hash_float(self.x + u, self.z + w, 7193, k) }
    fn is_air(&self, u: i32, v: i32, w: i32) -> bool { let (x, y, z) = self.at(u, v, w); self.p.m.get(&(x, y, z)) == Some(&-1) }
    /// La pierre des gardiens : des briques de pierre, de l'ardoise, du granit ; par endroits, la glace a pris le mur.
    fn stone(&self, u: i32, v: i32, w: i32) -> &'static str { let h = self.h(u + 131 * v, w, 9); if h < 0.1 { "ice" } else if h < 0.16 { "ice_blue" } else if h < 0.34 { "slate" } else if h < 0.46 { "granite" } else { "stone_bricks" } }
    fn wall(&mut self, u: i32, v: i32, w: i32) { if self.is_air(u, v, w) { return; } let s = self.stone(u, v, w); let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, s); }
    fn room(&mut self, r: Room) {
        let (u0, u1, w0, w1, v0, v1) = r;
        for u in u0 - 1..=u1 + 1 { for w in w0 - 1..=w1 + 1 { for v in v0 - 1..=v1 + 1 { if u >= u0 && u <= u1 && w >= w0 && w <= w1 && v >= v0 && v <= v1 { self.air(u, v, w); } else { self.wall(u, v, w); } } } }
    }
    fn bars(&mut self, l: &[[i32; 3]], along_z: bool) { for q in l { if along_z { self.t(q[0], q[1], q[2], "iron_bars", 1, 0); } else { self.n(q[0], q[1], q[2], "iron_bars"); } } }
    fn statue(&mut self, u: i32, v: i32, w: i32, dx: i32, dz: i32) { self.t(u, v, w, "statue_base", dx, dz); self.t(u, v + 1, w, "statue_top", dx, dz); }
    /// Un pilier de glace, coiffé d'une pointe.
    fn spire(&mut self, u: i32, w: i32, v0: i32, v1: i32) { for v in v0..=v1 { self.n(u, v, w, "ice_blue"); } self.n(u, v1 + 1, w, "ice_point_up_1"); }
    /// Des glaçons pendus au plafond d'une salle.
    fn icicles(&mut self, r: Room, k: i32) { let (u0, u1, w0, w1, _, v1) = r; for u in u0..=u1 { for w in w0..=w1 { if self.h(u, w, k) < 0.06 && self.is_air(u, v1, w) { let i = (self.h(u, w, k + 1) * 3.0) as usize % 3; self.n(u, v1, w, ["ice_point_down_0", "ice_point_down_1", "ice_point_down_2"][i]); } } } }
}

/// Pose le sanctuaire dans le plan : `o` est le sol de l'entrée (en surface) ; les salles sont dessous.
pub(crate) fn carve(p: &mut Plan, o: [i32; 3]) {
    let mut s = S { p, x: o[0], f: o[1] - DEPTH, z: o[2] }; let top = DEPTH;
    // L'esplanade : la montagne aplanie, un dallage de pierre sous la neige ; le ciel dégagé au-dessus.
    let (pu, pw, pr) = PLAZA;
    for du in -pr - 2..=pr + 2 { for dw in -pr - 2..=pr + 2 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > pr as f64 + 2.5 { continue; } let (u, w) = (pu + du, pw + dw);
        for v in top - 4..top { s.n(u, v, w, if s.h(u, w, v) < 0.5 { "granite" } else { "stone" }); }
        s.n(u, top, w, if d > pr as f64 { "snow" } else if s.h(u, w, 2) < 0.55 { "fieldstone" } else { "snow" });
        for v in top + 1..top + 12 { s.air(u, v, w); }
        if d <= pr as f64 && s.h(u, w, 3) < 0.3 { s.n(u, top + 1, w, "snow_layer"); } } }
    // Le cercle des pierres levées : neuf menhirs de granit, une rune gravée, coiffés de neige.
    for k in 0..9 { let a = k as f64 * std::f64::consts::TAU / 9.0 + 0.35; let (u, w) = (pu + (a.sin() * (pr as f64 - 1.5)).round() as i32, pw + (a.cos() * (pr as f64 - 1.5)).round() as i32);
        let hgt = 3 + (s.h(u, w, 4) * 2.0) as i32; for v in top + 1..=top + hgt { s.n(u, v, w, if v == top + 2 { "basalt" } else { "granite" }); } s.n(u, top + hgt + 1, w, "snow_layer");
        let (dx, dz) = (-(a.sin().round() as i32), -(a.cos().round() as i32)); if dx != 0 || dz != 0 { s.t(u + dx, top + 2, w + dz, "wall_relief", -dx, -dz); } }
    // L'arche du serment sur l'escalier : deux piliers de granit, un linteau d'épicéa, deux braseros.
    for u in [-2, 2] { for v in top + 1..=top + 5 { s.n(u, v, -14, "granite"); } } for u in -3..=3 { s.n(u, top + 6, -14, "spruce_log"); } for u in -1..=1 { s.n(u, top + 6, -15, "slate"); }
    s.t(0, top + 5, -14, "wall_relief", 0, -1); for u in [-4, 4] { s.n(u, top + 1, -15, "brazier_stand"); }
    // Le palier, puis l'escalier qui s'enfonce vers le sud.
    s.room((-1, 1, -1, 1, 1, 3));
    for k in 0..DEPTH { let w = -(DEPTH + 1) + k; let st = DEPTH - 1 - k;
        for u in -1..=1 { for v in st - 3..st { s.wall(u, v, w); } s.t(u, st, w, "stone_bricks_stairs", 0, -1); let open = if k <= 1 { top + 4 } else { st + 3 }; for v in st + 1..=open { s.air(u, v, w); } if k > 1 { s.wall(u, st + 4, w); } }
        for u in [-2, 2] { for v in st - 1..=(st + 4).min(top) { s.wall(u, v, w); } } }
    // Les salles et leurs passages (les décors viennent après : les passages ne doivent pas les prendre pour un mur).
    s.room(A); s.room((6, 7, 4, 6, 1, 3)); s.room(R1); s.room((13, 14, -3, -1, 1, 2)); s.room(R2); s.room(R3); s.room(CORRIDOR);
    s.room((-19, -15, -6, -4, -5, -4)); s.room(R4); s.room((-27, -25, -17, -14, -5, -3)); s.room(R5);
    // Le vestibule : deux gardiens de pierre, l'inscription du serment, deux braseros éteints, le coffre des gardiens.
    for u in [-2, 2] { s.statue(u, 1, 8, 0, 1); } for u in [-3, 0, 3] { s.t(u, 3, 9, "wall_relief", 0, 1); }
    for (u, w) in [(-5, 2), (5, 2), (-5, 8), (5, 8)] { s.spire(u, w, 1, 4); }
    s.n(SUPPLY[0], SUPPLY[1], SUPPLY[2], "chest"); s.n(-5, 1, 6, "log_pile"); s.n(4, 1, 8, "fur_bench");
    // 1 — la salle de glace : le sol gelé, des piliers de glace bleue, la dalle de cristal, le bloc
    for u in R1.0..=R1.1 { for w in R1.2..=R1.3 { s.n(u, -1, w, "ice"); } } s.n(R1_TARGET[0], R1_TARGET[1], R1_TARGET[2], "crystal_blue");
    for (u, w) in R1_PILLARS { s.n(u, 0, w, "ice_blue"); s.n(u, 1, w, "ice_blue"); s.n(u, 2, w, ["ice_point_up_0", "ice_point_up_1", "ice_point_up_2"][(u + w).rem_euclid(3) as usize]); }
    s.n(R1_BLOCK[0], R1_BLOCK[1], R1_BLOCK[2], "push_block"); s.bars(&R1_GATE, false); s.t(13, 3, 11, "wall_relief", 0, 1);
    // 2 — la forge gelée : deux leviers pris dans la glace, deux braseros éteints qui leur font face, des enclumes froides
    for (k, l) in R2_LEVERS.iter().enumerate() { s.t(l[0], l[1], l[2], "lever", 0, -1); for q in r2_ice(k) { s.n(q[0], q[1], q[2], "ice"); } let f = R2_FIRES[k]; s.n(f[0], f[1], f[2], "campfire_out"); }
    for (u, w) in [(13, -12), (12, -4), (16, -4)] { s.n(u, 1, w, "log_pile"); } s.t(13, 3, -13, "wall_relief", 0, -1);
    s.bars(&R2_GATE, true);
    // 3 — le puits des terrasses : trois niveaux de glace, deux piliers au milieu, la dalle en bas, deux échelles
    for u in -6..=-3 { for w in R3.2..=R3.3 { for v in -5..=0 { s.n(u, v, w, if v == 0 { "ice" } else { "slate" }); } } }
    for u in -10..=-7 { for w in R3.2..=R3.3 { for v in -5..=-3 { s.n(u, v, w, if v == -3 { "ice" } else { "slate" }); } } }
    for u in -14..=-11 { for w in R3.2..=R3.3 { s.n(u, -6, w, "ice"); } } s.n(R3_PLATE[0], R3_PLATE[1], R3_PLATE[2], "pressure_plate");
    for q in R3_PILLARS { s.n(q[0], q[1], q[2], "ice_blue"); s.n(q[0], q[1] + 1, q[2], "ice_point_up_2"); }
    for v in -5..=-2 { s.t(-11, v, -12, "ladder", 1, 0); } for v in -2..=1 { s.t(-7, v, -12, "ladder", 1, 0); }
    s.n(R3_BLOCK[0], R3_BLOCK[1], R3_BLOCK[2], "push_block"); s.bars(&R3_GATE, true); s.icicles(R3, 31);
    // 4 — la salle du Gardien : quatre piliers de glace, deux braseros, la fresque des ancêtres
    for (u, w) in [(-30, -10), (-23, -10), (-30, -2), (-23, -2)] { s.spire(u, w, -5, 2); } s.icicles(R4, 41);
    for w in [-10, -6, -2] { s.t(-34, -2, w, "wall_relief", -1, 0); }
    // 5 — le deuxième sceau : un cercle d'ardoise et d'obsidienne, cinq branches de cristal ; la glace s'y fend
    for du in -4..=4 { for dw in -4..=4 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > 4.4 { continue; } let (u, w) = (SEAL_AT[0] + du, SEAL_AT[2] + dw);
        s.n(u, SEAL_AT[1], w, if d > 3.5 { "slate" } else if d > 2.6 { "obsidian" } else if d < 0.8 { "crystal_white" } else { "ice_blue" }); } }
    for k in 0..5 { let a = k as f64 * std::f64::consts::TAU / 5.0; let (u, w) = (SEAL_AT[0] + (a.sin() * 3.0).round() as i32, SEAL_AT[2] + (a.cos() * 3.0).round() as i32);
        s.n(u, -5, w, if k == 0 { "obsidian" } else { "crystal_blue" }); if k > 0 { s.n(u, -4, w, "crystal_blue_point_up_1"); } }
    for (u, w) in [(-26, -19), (-25, -20)] { s.n(u, -6, w, "crystal_violet"); } // la fêlure qui gagne la glace
    for u in [-28, -24] { s.t(u, -1, -28, "wall_relief", 0, -1); } s.n(CHEST[0], CHEST[1], CHEST[2], "chest");
    // les braseros (après les salles : rien ne les écrase)
    for b in BRAZIERS { s.n(b[0], b[1], b[2], "campfire_out"); }
}

/// La case absolue d'un point relatif.
pub fn at(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { [o[0] + q[0], o[1] - DEPTH + q[1], o[2] + q[2]] }
/// La boîte (absolue) d'une salle.
pub fn zone(o: [i32; 3], r: Room) -> ([i32; 3], [i32; 3]) { (at(o, [r.0, r.4, r.2]), at(o, [r.1, r.5, r.3])) }
/// Le coffre des ancêtres, et celui des gardiens.
pub fn chest(o: [i32; 3]) -> [i32; 3] { at(o, CHEST) }
pub fn supply(o: [i32; 3]) -> [i32; 3] { at(o, SUPPLY) }
/// L'emprise absolue du sanctuaire.
pub fn span(o: [i32; 3]) -> ([i32; 3], [i32; 3]) { (at(o, [SPAN.0[0], -7, SPAN.1[0]]), at(o, [SPAN.0[1], DEPTH + 12, SPAN.1[1]])) }
/// Les cases indispensables : les leviers, les braseros, la dalle de cristal, la dalle du puits, les coffres.
pub fn essentials(o: [i32; 3]) -> Vec<[i32; 3]> { let mut v: Vec<[i32; 3]> = R2_LEVERS.iter().chain(R2_FIRES.iter()).chain(BRAZIERS.iter()).map(|q| at(o, *q)).collect(); v.extend([at(o, R1_TARGET), at(o, R3_PLATE), at(o, CHEST), at(o, SUPPLY)]); v }
/// Le plan du sanctuaire, pour les essais : bloc posé (> 0) ou vide (-1), par case.
pub fn carve_plan(o: [i32; 3]) -> std::collections::BTreeMap<(i32, i32, i32), i32> { let mut p = Plan::new(); carve(&mut p, o); p.m }

/// Les mécanismes du sanctuaire bâti en `o`.
pub fn mechs(o: [i32; 3]) -> Mech {
    let at = |q: [i32; 3]| at(o, q);
    let iron = by_name("iron_bars").unwrap_or(0); let iron_z = variant(iron, facing_of(1.0, 0.0), false, false, false);
    let gate = |l: &[[i32; 3]], b: Id| -> Vec<([i32; 3], Id)> { l.iter().map(|q| (at(*q), b)).collect() };
    let name = |n: &str| format!("{TAG}{n}"); let mut m = Mech::default();
    // le froid, partout sous la montagne
    let (lo, hi) = (at(UNDER.0), at(UNDER.1)); m.chills.push(Chill { min: lo, max: hi, drop: COLD, until: String::new() });
    // 1 — la salle de glace : le bloc sur la dalle de cristal lève la grille
    m.wires.push(Wire { name: name("t1"), blocks: vec![at([R1_TARGET[0], 0, R1_TARGET[2]])], latch: true, doors: gate(&R1_GATE, iron), ..Default::default() });
    let (a, b) = zone(o, R1); m.homes.push(Home { min: a, max: b, homes: vec![at(R1_BLOCK)], keep: name("t1") });
    // 2 — la forge gelée : chaque levier dégèle près de son brasero ; les deux abaissés lèvent la grille du couloir
    for k in 0..2 { m.thaws.push(Thaw { name: name(&format!("degel{}", k + 1)), fire: at(R2_FIRES[k]), ice: r2_ice(k).into_iter().map(at).collect(), need: THAW_T, t: 0.0, done: false }); }
    m.wires.push(Wire { name: name("t2"), inputs: R2_LEVERS.iter().map(|q| at(*q)).collect(), all: true, latch: true, doors: gate(&R2_GATE, iron_z), ..Default::default() });
    // 3 — le puits : la dalle du bas, sous le bloc, lève la grille du Gardien ; le bloc revient si l'on s'en va (couloir compris)
    m.wires.push(Wire { name: name("t3"), inputs: vec![at(R3_PLATE)], latch: true, doors: gate(&R3_GATE, iron_z), ..Default::default() });
    let (a, b) = zone(o, R3); m.homes.push(Home { min: [a[0], a[1], a[2]], max: [b[0] + 9, b[1], b[2]], homes: vec![at(R3_BLOCK)], keep: name("t3") });
    // 4 — le Gardien du givre
    let (a, b) = zone(o, R4); let mut d = gate(&R4_IN, iron_z); d.extend(gate(&R4_OUT, iron));
    m.guards.push(Guard { min: a, max: b, species: BOSS.into(), at: [o[0] as f64 + BOSS_AT[0] + 0.5, (o[1] - DEPTH) as f64 + BOSS_AT[1], o[2] as f64 + BOSS_AT[2] + 0.5], doors: d, state: 0 });
    // le sceau : tout le sous-sol
    m.seals.push(Seal { min: lo, max: hi, until: String::new() });
    for (r, t) in [(A, "Le vestibule du serment. Le froid vous mord jusqu'aux os. Gravé dans la pierre : « Nous garderons la porte, et la porte nous gardera. » Deux braseros attendent du bois : allumez-les (torche, silex), et réchauffez-vous avant d'aller plus loin."),
        (R1, "Tout le sol est gelé. Un bloc poussé glisse jusqu'à ce qu'un pilier l'arrête ; sur la dalle de cristal, il s'arrête aussi. Si le bloc se coince, sortez : la glace le ramènera."),
        (R2, "Une forge morte. Deux leviers sont pris dans la glace, que la pioche ne mord pas. Devant chacun, un brasero éteint : le feu viendra à bout de la glace."),
        (R3, "Un puits de glace, sur trois niveaux. Tout en bas, une dalle. Ce qui glisse ici finit toujours par tomber. Des échelles remontent, au nord."),
        (R4, "Une salle immense, pleine de piliers de glace. Au fond, une armure couverte de givre, plus haute que deux hommes. Ses yeux s'allument."),
        (R5, "Le deuxième sceau. Il tient encore : cinq branches de cristal bleu, une seule noire. Mais la glace s'y fend, et sur les murs, les ancêtres de Thoren ont gravé ce qu'ils gardaient : une ombre sans visage, enchaînée sous la montagne.")] {
        let (a, b) = zone(o, r); m.hints.push(Hint { min: a, max: b, text: t.into(), shown: false, xp: 0.0 }); }
    m
}

impl Session {
    /// Bâtit le sanctuaire ici (le monde doit y être chargé) et branche ses mécanismes, une fois.
    pub fn build_frost(&mut self, o: [i32; 3]) {
        let mut p = Plan::new(); carve(&mut p, o);
        let e: Vec<(i32, i32, i32, Id)> = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| (x, y, z, if b < 0 { 0 } else { b as Id })).collect();
        self.world.edit_many(&e);
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs(o)); } self.dirty = true;
    }
    /// Le monde est-il chargé sur toute l'emprise du sanctuaire ?
    pub fn frost_loaded(&self, o: [i32; 3]) -> bool {
        let (su, sw) = SPAN; [(su[0], sw[0]), (su[1], sw[0]), (su[0], sw[1]), (su[1], sw[1]), (0, 0)].iter().all(|(u, w)| crate::player::Voxels::get(&self.world, o[0] + u, o[1], o[2] + w).is_some())
    }
}
