//! La Cité engloutie, au large de la côte, chapitre IV : là où dort le troisième sceau, et où Aren, le frère de Lyra, est
//! descendu avec son expédition. Elle se pose quand Lyra en parle (en mer, à deux ou trois cents pas de son port, là où le
//! fond est à cinq ou quatorze blocs sous l'eau), puis se bâtit à l'approche. Avec les mécanismes génériques :
//! - **En mer (S)** : sur le fond, les ruines d'une place pavée, des colonnes brisées, des coraux ; au milieu, le phare
//!   englouti, une tour carrée qui dépasse de l'eau. On y vient en barque (ou à la nage), on grimpe à l'échelle du dehors ;
//!   dedans, la tour est restée sèche : un escalier en colimaçon descend jusque sous le fond de la mer.
//! - **Le hall des marées (A)** : à demi inondé (de l'eau jusqu'aux genoux), une inscription, deux banquettes.
//! - **La salle des vannes (R1)** : pleine d'eau jusqu'au plafond (une couche d'air tout en haut). Sous l'eau, le bloc de
//!   pierre ne bouge pas ; la vanne (un levier) vide la salle ; le bloc poussé sur la dalle lève la grille d'en haut ; mais la
//!   grille est hors d'atteinte quand la salle est vide : il faut la remplir de nouveau, et y nager.
//! - **Le canal des courants (R2)** : long, plein d'eau, sans air ; un courant revient par bouffées et vous ramène en arrière.
//!   Sur le côté, des cloches d'air : on y respire, à l'abri du courant. Au bout, la turbine (un levier) l'arrête.
//! - **Les salles noyées (R3)** : de l'eau aux genoux ; des noyés et des bêtes des profondeurs y montent par vagues.
//! - **Les archives (R4)** : au sec ; le coffre d'Aren (son journal) et les tablettes du conseil aethérien.
//! - **La citerne du Léviathan (R5)** : un fond de sable sous l'eau, des îlots de pierre ; le Léviathan y nage sous le sable
//!   et s'en dresse pour frapper. Les grilles retombent ; vaincu, elles se relèvent.
//! - **Le troisième sceau (R6)**.
//! Les seuils entre une salle pleine d'eau et une salle d'air sont des voiles d'eau que l'Éther retient (l'eau ne coule pas).
//! Le sous-sol est scellé ; les éléments indispensables sont protégés. Vérifié par `tests/campagne.rs`.
use crate::blocks::{by_name, Id};
use crate::mecanismes::{Arena, Flow, Guard, Hint, Home, Mech, Pool, Seal, Wire};
use crate::noise::hash_float;
use crate::session::Session;
use crate::shapes::{facing_of, variant};
use crate::sites::Plan;

/// Les salles sont à `DEPTH` blocs sous le fond de la mer (leur sol est `v = 0` ; le fond, `v = DEPTH`).
pub const DEPTH: i32 = 10;
/// Le préfixe des fils de la cité.
pub const TAG: &str = "eng:";
/// Les fils que les objectifs peuvent attendre : la grille haute des vannes, la turbine.
pub const WIRES: [&str; 2] = ["t1", "turbine"];
/// Une salle (intérieur : u0, u1, w0, w1, bas, haut), relative au pied du phare.
pub type Room = (i32, i32, i32, i32, i32, i32);
pub const A: Room = (-6, 6, 5, 13, 1, 6);
pub const R1: Room = (9, 19, 5, 13, 1, 6);
pub const R2: Room = (13, 15, -21, 3, 1, 5);
pub const R3: Room = (8, 20, -32, -22, 1, 6);
pub const R4: Room = (-2, 5, -30, -24, 3, 6);
pub const R5: Room = (-26, -6, -34, -16, 1, 8);
pub const R6: Room = (-21, -13, -11, -3, 3, 7);
/// Le phare (son centre, au fond de la mer) : la boussole y mène ; la zone de la mer autour (pour l'objectif).
pub const PLAZA: (i32, i32, i32) = (0, 0, 13);
pub const ZONES: [(&str, Room); 8] = [("S", (-14, 14, -14, 14, DEPTH, DEPTH + 30)), ("A", A), ("R1", R1), ("R2", R2), ("R3", R3), ("R4", R4), ("R5", R5), ("R6", R6)];
/// La salle des vannes : la hauteur de l'eau (de 1 à `R1_TOP`), le levier de la vanne, l'échelle, le bloc et sa place, la grille haute.
pub const R1_TOP: i32 = 4;
pub const R1_VALVE: [i32; 3] = [9, 5, 11];
pub const R1_BLOCK: [i32; 3] = [12, 1, 9];
pub const R1_TARGET: [i32; 3] = [17, 1, 9];
const R1_GATE: [[i32; 3]; 6] = [[13, 3, 4], [14, 3, 4], [15, 3, 4], [13, 4, 4], [14, 4, 4], [15, 4, 4]];
/// Le canal : les cloches d'air (w, au milieu), le courant (sa force, son cycle, sa part de bouffée).
pub const BELLS: [i32; 3] = [-3, -9, -15];
pub const CURRENT: (f64, f64, f64) = (3.5, 7.0, 0.5);
/// La turbine (au bout du canal, dans les salles noyées).
pub const TURBINE: [i32; 3] = [12, 3, -22];
/// La porte des archives (ses grilles retombent pendant l'assaut des noyés), le coffre.
const R3_DOOR: [[i32; 3]; 4] = [[7, 3, -28], [7, 4, -28], [7, 3, -27], [7, 4, -27]];
pub const CHEST: [i32; 3] = [4, 3, -29];
/// Le Léviathan, et les grilles qui retombent pendant le combat.
pub const BOSS: &str = "leviathan"; pub const BOSS_AT: [f64; 3] = [-16.0, 1.0, -25.0];
const R5_IN: [[i32; 3]; 4] = [[-4, 3, -28], [-4, 4, -28], [-4, 3, -27], [-4, 4, -27]];
const R5_OUT: [[i32; 3]; 9] = [[-18, 3, -15], [-17, 3, -15], [-16, 3, -15], [-18, 4, -15], [-17, 4, -15], [-16, 4, -15], [-18, 5, -15], [-17, 5, -15], [-16, 5, -15]];
/// Les îlots de la citerne (centre u, w).
pub const ISLANDS: [(i32, i32); 4] = [(-20, -29), (-12, -29), (-20, -21), (-12, -21)];
/// Le centre du sceau (au sol de sa chambre).
pub const SEAL_AT: [i32; 3] = [-17, 2, -7];
/// L'étendue du sous-sol (scellée), l'emprise de la cité (pour savoir si elle est chargée).
pub const UNDER: ([i32; 3], [i32; 3]) = ([-28, -1, -36], [22, DEPTH - 1, 15]);
pub const SPAN: ([i32; 2], [i32; 2]) = ([-28, 22], [-36, 15]);

/// La hauteur de la mer (la dernière case d'eau) au-dessus du sol des salles, pour une cité dont le fond est en `o`.
pub fn sea_v(o: [i32; 3]) -> i32 { crate::gen::SEA as i32 - (o[1] - DEPTH) }
/// Le haut des murs du phare.
pub fn tower_top(o: [i32; 3]) -> i32 { sea_v(o).max(DEPTH + 3) + 3 }

struct S<'a> { p: &'a mut Plan, x: i32, f: i32, z: i32 }
impl S<'_> {
    fn at(&self, u: i32, v: i32, w: i32) -> (i32, i32, i32) { (self.x + u, self.f + v, self.z + w) }
    fn n(&mut self, u: i32, v: i32, w: i32, n: &'static str) { let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, n); }
    fn t(&mut self, u: i32, v: i32, w: i32, n: &'static str, dx: i32, dz: i32) { let (x, y, z) = self.at(u, v, w); self.p.turn(x, y, z, n, dx, dz); }
    fn air(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); self.p.air(x, y, z); }
    fn h(&self, u: i32, w: i32, k: i32) -> f64 { hash_float(self.x + u, self.z + w, 5309, k) }
    fn is_air(&self, u: i32, v: i32, w: i32) -> bool { let (x, y, z) = self.at(u, v, w); self.p.m.get(&(x, y, z)) == Some(&-1) }
    /// La pierre de la cité : des briques de pierre, de la mousse, du marbre verdi ; des coquillages pris dans le mortier.
    fn stone(&self, u: i32, v: i32, w: i32) -> &'static str { let h = self.h(u + 131 * v, w, 9); if h < 0.18 { "mossy_stone" } else if h < 0.3 { "setts" } else if h < 0.38 { "marble" } else { "stone_bricks" } }
    fn wall(&mut self, u: i32, v: i32, w: i32) { if self.is_air(u, v, w) { return; } let s = self.stone(u, v, w); let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, s); }
    fn room(&mut self, r: Room) {
        let (u0, u1, w0, w1, v0, v1) = r;
        for u in u0 - 1..=u1 + 1 { for w in w0 - 1..=w1 + 1 { for v in v0 - 1..=v1 + 1 { if u >= u0 && u <= u1 && w >= w0 && w <= w1 && v >= v0 && v <= v1 { self.air(u, v, w); } else { self.wall(u, v, w); } } } }
    }
    /// De l'eau dans une boîte (sur ce qui est vide).
    fn flood(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v0: i32, v1: i32) { for u in u0..=u1 { for w in w0..=w1 { for v in v0..=v1 { if self.is_air(u, v, w) { self.n(u, v, w, "water"); } } } } }
    fn solid(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v0: i32, v1: i32, n: &'static str) { for u in u0..=u1 { for w in w0..=w1 { for v in v0..=v1 { self.n(u, v, w, n); } } } }
    fn bars(&mut self, l: &[[i32; 3]], along_z: bool) { for q in l { if along_z { self.t(q[0], q[1], q[2], "iron_bars", 1, 0); } else { self.n(q[0], q[1], q[2], "iron_bars"); } } }
    fn column(&mut self, u: i32, w: i32, v0: i32, v1: i32) { for v in v0..=v1 { self.n(u, v, w, if v == v0 { "column_base" } else if v == v1 { "column_capital" } else { "column_shaft" }); } }
}

/// Pose la cité dans le plan : `o` est le fond de la mer (son bloc du dessus) au pied du phare ; les salles sont dessous.
pub(crate) fn carve(p: &mut Plan, o: [i32; 3]) {
    let mut s = S { p, x: o[0], f: o[1] - DEPTH, z: o[2] }; let bed = DEPTH; let sea = sea_v(o); let top = tower_top(o);
    // Sur le fond : une place pavée, envahie de sable et d'algues, des colonnes brisées, des coraux (tout reste sous l'eau).
    let (_, _, pr) = PLAZA;
    for u in -pr..=pr { for w in -pr..=pr { let d = ((u * u + w * w) as f64).sqrt(); if d > pr as f64 + 0.5 || (u.abs() <= 2 && w.abs() <= 2) { continue; }
        for v in bed - 2..bed { s.n(u, v, w, "stone"); } let hh = s.h(u, w, 1);
        s.n(u, bed, w, if hh < 0.45 { "setts" } else if hh < 0.7 { "mossy_stone" } else { "sand" });
        if sea > bed + 2 { let c = s.h(u, w, 2); if c < 0.05 { s.n(u, bed + 1, w, ["coral_block_red", "coral_block_blue", "coral_block_purple", "coral_block_yellow"][(s.h(u, w, 3) * 4.0) as usize % 4]); } else if c < 0.12 { s.n(u, bed + 1, w, "seagrass"); } else if c < 0.15 && sea > bed + 3 { s.n(u, bed + 1, w, "kelp"); } } } }
    for (u, w, hgt) in [(-9, -6, 4), (-9, 6, 2), (9, -6, 3), (9, 6, 5), (-6, -10, 2), (6, 10, 3), (0, -11, 4), (11, 0, 2)] { let hgt = hgt.min(sea - bed - 1).max(1); s.column(u, w, bed + 1, bed + hgt); }
    for u in -3..=3i32 { if u.abs() != 2 { s.n(u, bed + 1, 9, "marble"); } } for v in bed + 1..=bed + 2 { s.n(-3, v, 10, "marble"); s.n(3, v, 10, "marble"); } // une arche tombée
    // Le phare : une tour carrée qui sort de l'eau ; dedans, au sec, un escalier en colimaçon autour d'un pilier ; au sommet, une lanterne.
    for u in -2..=2i32 { for w in -2..=2i32 { let wall = u.abs() == 2 || w.abs() == 2; let center = u == 0 && w == 0;
        for v in 0..=top { if v <= 2 || wall || center { s.n(u, v, w, if wall { s.stone(u, v, w) } else { "stone_bricks" }); } else { s.air(u, v, w); } }
        if wall && (u.abs() == 2 && w.abs() == 2) { s.n(u, top + 1, w, "stone_bricks"); } } }
    s.n(0, top + 1, 0, "lantern");
    let ring = [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)];
    for v in 3..=top { let k = ((top - v + 5) % 8) as usize; let (u, w) = ring[k]; if (u, w) == (0, 1) && v <= 5 { continue; } let (pu, pw) = ring[(k + 7) % 8]; s.t(u, v, w, "stone_bricks_stairs", pu - u, pw - w); }
    for v in (sea - 1).max(bed + 1)..=top { s.t(0, v, 3, "ladder", 0, -1); } // l'échelle du dehors, de l'eau au sommet
    // Le pied du phare : la porte du sud, le couloir vers le hall.
    s.room((-1, 1, 3, 4, 3, 5)); for v in 3..=4 { s.air(0, v, 2); }
    // Les salles et leurs passages (les décors et l'eau viennent après).
    s.room(A); s.room((7, 8, 9, 10, 5, 6)); s.room(R1); s.room(R2);
    for w in BELLS { s.room((16, 17, w - 1, w + 1, 5, 7)); }
    s.room(R3); s.room((6, 7, -28, -27, 3, 4)); s.room(R4); s.room((-5, -3, -28, -27, 3, 4)); s.room(R5); s.room((-18, -16, -15, -12, 3, 5)); s.room(R6);
    // le hall des marées : l'eau aux genoux, le palier du phare, la banquette des vannes, des colonnes, des amphores
    s.solid(-2, 2, 5, 6, 1, 2, "setts"); s.solid(5, 6, 9, 10, 1, 2, "setts"); s.solid(6, 6, 9, 10, 3, 3, "setts"); s.solid(4, 4, 9, 10, 1, 1, "setts");
    for (u, w) in [(-4, 8), (4, 7), (-4, 12), (4, 12)] { s.column(u, w, 1, A.5); } for u in [-2, 0, 2] { s.t(u, 3, 14, "wall_relief", 0, 1); } for (u, w) in [(-6, 13), (-5, 13)] { s.n(u, 3, w, "amphora"); }
    s.flood(A.0, A.1, A.2, A.3, 1, 2);
    // 1 — la salle des vannes : l'échelle, la vanne, le bloc, la dalle de cristal (au sol), la grille d'en haut ; pleine d'eau
    for v in 1..=4 { s.t(9, v, 10, "ladder", -1, 0); } s.t(R1_VALVE[0], R1_VALVE[1], R1_VALVE[2], "lever", -1, 0);
    s.n(R1_TARGET[0], 0, R1_TARGET[2], "crystal_blue"); s.n(R1_BLOCK[0], R1_BLOCK[1], R1_BLOCK[2], "push_block"); s.bars(&R1_GATE, false);
    for (u, w) in [(19, 5), (19, 13), (9, 5)] { s.column(u, w, 1, R1.5); } s.t(14, 5, 14, "wall_relief", 0, 1);
    s.flood(R1.0, R1.1, R1.2, R1.3, 1, R1_TOP);
    // 2 — le canal : plein d'eau ; les cloches d'air sur le côté (de l'eau jusqu'à la taille, de l'air au-dessus)
    s.flood(R2.0, R2.1, R2.2, R2.3, 1, 5); for w in BELLS { s.flood(16, 17, w - 1, w + 1, 5, 5); s.n(17, 7, w, "glow_jar"); }
    s.solid(R2.0, R2.1, R2.2, R2.2, 3, 5, "stone_bricks"); // au bout, le canal ne s'ouvre sur les salles noyées que sous l'eau (l'eau ne déborde pas)
    // 3 — les salles noyées : l'eau aux genoux, la turbine, les marches vers les archives
    s.t(TURBINE[0], TURBINE[1], TURBINE[2], "lever", 0, 1); s.solid(8, 8, -28, -27, 1, 2, "setts"); s.solid(9, 9, -28, -27, 1, 1, "setts");
    for (u, w) in [(10, -30), (18, -30), (10, -24), (18, -24)] { s.column(u, w, 1, R3.5); } s.flood(R3.0, R3.1, R3.2, R3.3, 1, 2);
    // 4 — les archives : des rayonnages, le coffre d'Aren, un lustre
    for u in R4.0..=R4.1 { for v in 3..=5 { if u != CHEST[0] { s.n(u, v, -30, "bookshelf"); } } } for w in [-29, -26, -25] { for v in 3..=4 { s.n(-2, v, w, "bookshelf"); } }
    s.n(CHEST[0], CHEST[1], CHEST[2], "chest"); s.n(1, 6, -27, "chandelier");
    // 5 — la citerne : un fond de sable sous l'eau, quatre îlots, le balcon d'entrée, la marche vers le sceau
    for u in R5.0..=R5.1 { for w in R5.2..=R5.3 { s.n(u, 0, w, "sand"); } }
    for (cu, cw) in ISLANDS { s.solid(cu - 1, cu + 1, cw - 1, cw + 1, 1, 2, "mossy_stone"); s.n(cu, 3, cw, "glow_jar"); }
    s.solid(-7, -6, -29, -26, 1, 2, "setts"); s.solid(-18, -16, -17, -16, 1, 2, "setts");
    for w in [-32, -24, -18] { s.t(-27, 5, w, "wall_relief", -1, 0); } s.flood(R5.0, R5.1, R5.2, R5.3, 1, 2);
    // 6 — le troisième sceau : un cercle de marbre et d'obsidienne, cinq branches de cristal ; deux sont noires
    for du in -3..=3 { for dw in -3..=3 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > 3.6 { continue; } let (u, w) = (SEAL_AT[0] + du, SEAL_AT[2] + dw);
        s.n(u, SEAL_AT[1], w, if d > 2.6 { "obsidian" } else if d < 0.8 { "crystal_white" } else { "marble" }); } }
    for k in 0..5 { let a = k as f64 * std::f64::consts::TAU / 5.0; let (u, w) = (SEAL_AT[0] + (a.sin() * 2.0).round() as i32, SEAL_AT[2] + (a.cos() * 2.0).round() as i32);
        s.n(u, 3, w, if k < 2 { "obsidian" } else { "crystal_blue" }); if k >= 2 { s.n(u, 4, w, "crystal_blue_point_up_1"); } }
    for u in [-19, -15] { s.t(u, 5, -12, "wall_relief", 0, -1); }
}

/// La case absolue d'un point relatif.
pub fn at(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { [o[0] + q[0], o[1] - DEPTH + q[1], o[2] + q[2]] }
/// La boîte (absolue) d'une salle.
pub fn zone(o: [i32; 3], r: Room) -> ([i32; 3], [i32; 3]) { (at(o, [r.0, r.4, r.2]), at(o, [r.1, r.5, r.3])) }
pub fn chest(o: [i32; 3]) -> [i32; 3] { at(o, CHEST) }
/// L'emprise absolue de la cité.
pub fn span(o: [i32; 3]) -> ([i32; 3], [i32; 3]) { (at(o, [SPAN.0[0], -1, SPAN.1[0]]), at(o, [SPAN.0[1], tower_top(o) + 2, SPAN.1[1]])) }
/// Les cases indispensables : la vanne, la turbine, la dalle de cristal, le coffre.
pub fn essentials(o: [i32; 3]) -> Vec<[i32; 3]> { vec![at(o, R1_VALVE), at(o, TURBINE), at(o, [R1_TARGET[0], 0, R1_TARGET[2]]), at(o, CHEST)] }
pub fn carve_plan(o: [i32; 3]) -> std::collections::BTreeMap<(i32, i32, i32), i32> { let mut p = Plan::new(); carve(&mut p, o); p.m }

/// Les mécanismes de la cité bâtie en `o`.
pub fn mechs(o: [i32; 3]) -> Mech {
    let at = |q: [i32; 3]| at(o, q);
    let iron = by_name("iron_bars").unwrap_or(0); let iron_z = variant(iron, facing_of(1.0, 0.0), false, false, false);
    let gate = |l: &[[i32; 3]], b: Id| -> Vec<([i32; 3], Id)> { l.iter().map(|q| (at(*q), b)).collect() };
    let name = |n: &str| format!("{TAG}{n}"); let mut m = Mech::default();
    // 1 — la vanne : tant qu'elle n'est pas ouverte, la salle reste pleine ; le bloc sur la dalle lève la grille d'en haut
    m.wires.push(Wire { name: name("eau1"), inputs: vec![at(R1_VALVE)], not: true, ..Default::default() });
    let mut cols = Vec::new(); for u in R1.0..=R1.1 { for w in R1.2..=R1.3 { let c = at([u, 1, w]); cols.push([c[0], c[2], c[1]]); } }
    m.pools.push(Pool { cols, top: at([0, R1_TOP, 0])[1], by: name("eau1"), level: at([0, R1_TOP, 0])[1], t: 0.0, liquid: 0 });
    m.wires.push(Wire { name: name("t1"), blocks: vec![at(R1_TARGET)], latch: true, doors: gate(&R1_GATE, iron), ..Default::default() });
    let (a, b) = zone(o, R1); m.homes.push(Home { min: a, max: b, homes: vec![at(R1_BLOCK)], keep: name("t1") });
    // 2 — le courant du canal (il ramène vers la salle des vannes) ; la turbine l'arrête
    let (a, b) = zone(o, R2); let (sp, per, on) = CURRENT; m.flows.push(Flow { min: a, max: b, dir: (0, 1), speed: sp, period: per, on, phase: 0.0, off_by: name("turbine"), was: false });
    m.wires.push(Wire { name: name("turbine"), inputs: vec![at(TURBINE)], latch: true, ..Default::default() });
    // 3 — les noyés : trois vagues ; la porte des archives retombe pendant l'assaut
    let p = |u: f64, w: f64| [o[0] as f64 + u + 0.5, (o[1] - DEPTH) as f64 + 1.0, o[2] as f64 + w + 0.5];
    let (a, b) = zone(o, R3);
    m.arenas.push(Arena { name: name("arene"), min: a, max: b, waves: vec![vec![("noye".into(), p(10.0, -30.0)), ("noye".into(), p(18.0, -30.0)), ("noye".into(), p(14.0, -26.0))], vec![("abyssale".into(), p(11.0, -25.0)), ("noye".into(), p(17.0, -25.0))], vec![("abyssale".into(), p(10.0, -31.0)), ("abyssale".into(), p(18.0, -31.0)), ("noye".into(), p(14.0, -29.0))]], doors: gate(&R3_DOOR, iron_z), ..Default::default() });
    // 4 — le Léviathan
    let (a, b) = zone(o, R5); let mut d = gate(&R5_IN, iron_z); d.extend(gate(&R5_OUT, iron));
    m.guards.push(Guard { min: [a[0], a[1], a[2]], max: [b[0], b[1], b[2]], species: BOSS.into(), at: [o[0] as f64 + BOSS_AT[0] + 0.5, (o[1] - DEPTH) as f64 + BOSS_AT[1], o[2] as f64 + BOSS_AT[2] + 0.5], doors: d, state: 0 });
    m.seals.push(Seal { min: at(UNDER.0), max: at(UNDER.1), until: String::new() });
    for (r, t) in [(A, "Le hall des marées. Sous la vase, une inscription : « La mer garde ce que les hommes perdent. » Plus loin, des traces de bottes récentes, et une corde coupée : l'expédition d'Aren est passée par ici."),
        (R1, "La salle des vannes, pleine d'eau jusqu'au plafond. Sous l'eau, le bloc ne bouge pas. Une vanne, près de l'échelle, commande l'eau ; là-haut, une grille, au ras de l'eau."),
        (R2, "Un canal noyé, sans une bulle d'air. Le courant revient par bouffées : respirez dans les cloches d'air, sur le côté, et nagez quand l'eau se calme."),
        (R3, "Des salles noyées, des formes pâles sous l'eau. Elles se lèvent."),
        (R4, "Les archives de la cité. Des rayonnages pourris, des tablettes de cristal, et un sac d'explorateur posé sur un coffre."),
        (R5, "Une citerne immense, un fond de sable sous l'eau. Le sable bouge."),
        (R6, "Le troisième sceau. Deux branches sont noires, maintenant.")] {
        let (a, b) = zone(o, r); m.hints.push(Hint { min: a, max: b, text: t.into(), shown: false, xp: 0.0 }); }
    m
}

impl Session {
    /// Bâtit la cité ici (le monde doit y être chargé) et branche ses mécanismes, une fois.
    pub fn build_sunken(&mut self, o: [i32; 3]) {
        let mut p = Plan::new(); carve(&mut p, o);
        let e: Vec<(i32, i32, i32, Id)> = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| (x, y, z, if b < 0 { 0 } else { b as Id })).collect();
        self.world.edit_many(&e);
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs(o)); } self.dirty = true;
    }
    /// Le monde est-il chargé sur toute l'emprise de la cité ?
    pub fn sunken_loaded(&self, o: [i32; 3]) -> bool {
        let (su, sw) = SPAN; [(su[0], sw[0]), (su[1], sw[0]), (su[0], sw[1]), (su[1], sw[1]), (0, 0)].iter().all(|(u, w)| crate::player::Voxels::get(&self.world, o[0] + u, o[1], o[2] + w).is_some())
    }
}
