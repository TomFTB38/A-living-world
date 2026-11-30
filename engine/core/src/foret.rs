//! Le Sanctuaire forestier, sous la forêt sans vie, chapitre V : là où dort le quatrième sceau, et où le Néant a pris
//! racine. Il se pose quand Aren en parle (au cœur de la forêt la plus proche), puis se bâtit à l'approche :
//! - **En surface (S)** : une clairière morte, des troncs gris sans feuilles, des buissons secs, du mycélium violet ; au
//!   milieu, un arbre géant creux, mort, dont le tronc ouvre sur un escalier de racines.
//! - **Le seuil des racines (A)** : des bêtes corrompues et des sylvains monstrueux s'y lèvent par vagues (une arène).
//! - **Le gouffre des ronces (R1)** : la moitié de la salle s'est effondrée. Une dalle de sève, au nord : tant qu'un poids la
//!   presse, un pont de ronces pousse au-dessus du vide, case après case ; qu'on la libère, il se flétrit. Le bloc de pierre
//!   tient la dalle ; sorti sans réussir, le bloc revient.
//! - **Le bosquet des spores (R2)** : la corruption y flotte, des spores brûlent la gorge ; au fond, la vanne de sève pure
//!   chasse les spores et lève la grille du couloir.
//! - **Les racines vivantes (R3)** : une racine énorme balaie la galerie d'un côté à l'autre ; on passe entre deux coups.
//! - **La salle du Sylvain ancestral (R4)** : il se lève ; les grilles retombent ; vaincu, elles se relèvent. Un levier
//!   ouvre le passage qui ramène au seuil (un raccourci).
//! - **Le quatrième sceau (R5)** : trois branches noires.
//! Le plan des salles reprend celui de la cité ensevelie (`sables.rs`) : ses passages sont éprouvés. Le sous-sol est scellé ;
//! les éléments indispensables sont protégés. Vérifié par `tests/campagne.rs`.
use crate::blocks::{by_name, Id};
use crate::mecanismes::{Arena, Dial, Guard, Hint, Home, Mech, Miasma, Seal, Wire};
use crate::noise::hash_float;
use crate::session::Session;
use crate::shapes::{facing_of, variant};
use crate::sites::Plan;

pub const DEPTH: i32 = 10;
pub const TAG: &str = "for:";
/// Les fils que les objectifs attendent : la sève (le pont), la purge (les spores), le raccourci.
pub const WIRES: [&str; 3] = ["seve", "purge", "t4"];
pub type Room = (i32, i32, i32, i32, i32);
pub const A: Room = (-5, 5, 2, 8, 6);
pub const R1: Room = (8, 20, 0, 10, 6);
pub const R2: Room = (8, 20, -12, -4, 5);
pub const R3: Room = (-12, -3, -10, -7, 4);
pub const CORRIDOR: Room = (-2, 7, -9, -8, 2);
pub const R4: Room = (-28, -15, -16, -2, 9);
pub const R5: Room = (-24, -18, -28, -20, 8);
pub const PLAZA: (i32, i32, i32) = (0, -10, 13);
pub const ZONES: [(&str, Room); 7] = [("S", (-12, 12, -23, 2, 5)), ("A", A), ("R1", R1), ("R2", R2), ("R3", R3), ("R4", R4), ("R5", R5)];
/// Le gouffre : la partie effondrée (w de 0 à 3), le pont (u, de w = 3 à w = 0), la dalle de sève et le bloc.
pub const PIT: (i32, i32) = (0, 3);
pub const BRIDGE_U: [i32; 2] = [13, 14];
pub const R1_PLATE: [i32; 3] = [17, 0, 8];
pub const R1_BLOCK: [i32; 3] = [12, 1, 8];
const R1_GATE: [[i32; 3]; 4] = [[13, 1, -1], [14, 1, -1], [13, 2, -1], [14, 2, -1]];
/// Les spores : leur brûlure (par seconde) ; la vanne de sève pure (au fond, contre le mur est).
pub const SPORES: f64 = 2.0;
pub const PURGE: [i32; 3] = [20, 2, -8];
const R2_GATE: [[i32; 3]; 4] = [[7, 1, -9], [7, 2, -9], [7, 1, -8], [7, 2, -8]];
/// La racine qui balaie la galerie : ses trois places (u), son rythme (s), sa frappe.
pub const ROOT_U: [i32; 3] = [-5, -8, -11];
pub const ROOT_T: f64 = 1.1; pub const ROOT_HIT: f64 = 8.0;
/// Le Sylvain ancestral, les grilles du combat, le levier du raccourci, la porte du raccourci.
pub const BOSS: &str = "sylvain_ancestral"; pub const BOSS_AT: [f64; 3] = [-21.0, 1.0, -9.0];
const R4_IN: [[i32; 3]; 4] = [[-13, 1, -9], [-13, 2, -9], [-13, 1, -8], [-13, 2, -8]];
const R4_OUT: [[i32; 3]; 9] = [[-22, 1, -17], [-21, 1, -17], [-20, 1, -17], [-22, 2, -17], [-21, 2, -17], [-20, 2, -17], [-22, 3, -17], [-21, 3, -17], [-20, 3, -17]];
pub const R4_LEVER: [i32; 3] = [-23, 2, -2];
const R4_GATE: [[i32; 3]; 4] = [[-25, 1, -1], [-24, 1, -1], [-25, 2, -1], [-24, 2, -1]];
pub const SEAL_AT: [i32; 3] = [-21, 0, -24];
pub const UNDER: ([i32; 3], [i32; 3]) = ([-30, -1, -30], [22, DEPTH - 1, 12]);
pub const SPAN: ([i32; 2], [i32; 2]) = ([-30, 22], [-30, 12]);

struct S<'a> { p: &'a mut Plan, x: i32, f: i32, z: i32 }
impl S<'_> {
    fn at(&self, u: i32, v: i32, w: i32) -> (i32, i32, i32) { (self.x + u, self.f + v, self.z + w) }
    fn n(&mut self, u: i32, v: i32, w: i32, n: &'static str) { let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, n); }
    fn t(&mut self, u: i32, v: i32, w: i32, n: &'static str, dx: i32, dz: i32) { let (x, y, z) = self.at(u, v, w); self.p.turn(x, y, z, n, dx, dz); }
    fn air(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); self.p.air(x, y, z); }
    fn h(&self, u: i32, w: i32, k: i32) -> f64 { hash_float(self.x + u, self.z + w, 4127, k) }
    /// La pierre du sanctuaire, prise par les racines : de la pierre moussue, des racines (du bois mort), du mycélium.
    fn stone(&self, u: i32, v: i32, w: i32) -> &'static str { let h = self.h(u + 131 * v, w, 9); if h < 0.16 { "dead_log" } else if h < 0.34 { "mossy_stone" } else if h < 0.42 { "mycelium" } else { "stone_bricks" } }
    fn wall(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); if self.p.m.get(&(x, y, z)) == Some(&-1) { return; } let s = self.stone(u, v, w); self.p.n(x, y, z, s); }
    fn room(&mut self, r: Room) {
        let (u0, u1, w0, w1, h) = r;
        for u in u0 - 1..=u1 + 1 { for w in w0 - 1..=w1 + 1 { for v in 0..=h + 1 { if u >= u0 && u <= u1 && w >= w0 && w <= w1 && v >= 1 && v <= h { self.air(u, v, w); } else { self.wall(u, v, w); } } } }
    }
    fn bars(&mut self, l: &[[i32; 3]], along_z: bool) { for q in l { if along_z { self.t(q[0], q[1], q[2], "iron_bars", 1, 0); } else { self.n(q[0], q[1], q[2], "iron_bars"); } } }
    /// Une branche, d'un point à l'autre : des bûches couchées dans le sens de la branche (debout si elle monte raide).
    fn limb(&mut self, a: [f64; 3], b: [f64; 3]) {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); let n = (len * 2.0).ceil().max(1.0) as i32;
        let log = if d[1].abs() > d[0].abs().max(d[2].abs()) * 0.9 { "dead_log" } else if d[0].abs() > d[2].abs() { "dead_log_x" } else { "dead_log_z" };
        for i in 0..=n { let t = i as f64 / n as f64; let (u, v, w) = ((a[0] + d[0] * t).round() as i32, (a[1] + d[1] * t).round() as i32, (a[2] + d[2] * t).round() as i32); self.n(u, v, w, log); }
    }
    /// Un arbre mort : un tronc gris un peu penché, deux ou trois branches nues qui montent en biais, des rameaux au bout.
    fn dead_tree(&mut self, u: i32, w: i32, v0: i32, hgt: i32) {
        let (lu, lw) = ((self.h(u, w, 5) - 0.5) * 1.6, (self.h(u, w, 6) - 0.5) * 1.6); let top = [u as f64 + lu, (v0 + hgt) as f64, w as f64 + lw];
        self.limb([u as f64, v0 as f64, w as f64], top); self.n(u, v0, w, "dead_log");
        let k = 2 + (self.h(u, w, 7) * 2.0) as i32;
        for j in 0..k { let a = self.h(u, w, 10 + j) * std::f64::consts::TAU; let h0 = v0 as f64 + hgt as f64 * (0.45 + 0.4 * self.h(u, w, 20 + j)); let l = 2.0 + self.h(u, w, 30 + j) * 2.5;
            let s0 = [u as f64 + lu * (h0 - v0 as f64) / hgt as f64, h0, w as f64 + lw * (h0 - v0 as f64) / hgt as f64]; let e = [s0[0] + a.sin() * l, h0 + l * 0.7, s0[2] + a.cos() * l]; self.limb(s0, e);
            if self.h(u, w, 40 + j) < 0.6 { let b = a + 0.9; self.limb(e, [e[0] + b.sin() * 1.3, e[1] + 1.0, e[2] + b.cos() * 1.3]); } }
    }
    /// L'arbre géant, creux, mort depuis mille ans : un tronc rond qui s'évase en racines et s'amincit vers le haut, une
    /// gueule ouverte au nord sur l'escalier, une cime brisée, de grosses branches tordues, des racines qui courent au sol.
    fn giant(&mut self, cu: f64, cw: f64, g: i32) {
        let hh = 16; let (cu_i, cw_i) = (cu.round() as i32, cw.round() as i32);
        for h in 1..=hh { let t = h as f64 / hh as f64; let flare = if h <= 2 { 1.1 - 0.45 * h as f64 } else { 0.0 }; let ro = 3.6 - 1.7 * t + flare; let ri = if h <= 4 { 2.4 } else { (ro - 1.15).max(0.6) };
            for u in cu_i - 5..=cu_i + 5 { for w in cw_i - 5..=cw_i + 5 { let (du, dw) = (u as f64 - cu, w as f64 - cw); let d = (du * du + dw * dw).sqrt() + (self.h(u, w, 50 + h) - 0.5) * 0.5;
                if d > ro || d < ri { continue; }
                if dw < -1.0 && du.abs() <= 1.2 && h <= 3 { continue; } // la gueule du nord
                if h > hh - 4 && self.h(u, w, 70 + h) < (h - (hh - 4)) as f64 * 0.24 { continue; } // la cime brisée
                self.n(u, g + h, w, "dead_log"); } } }
        self.n(cu_i, g + 4, cw_i - 3, "dead_log"); // le haut de l'arche
        for k in 0..7 { let a = k as f64 * std::f64::consts::TAU / 7.0 + 0.3; if (a.cos() < -0.85) && a.sin().abs() < 0.5 { continue; } let l = 4.5 + self.h(cu_i, k, 80) * 3.0;
            let s0 = [cu + a.sin() * 2.8, (g + 2) as f64, cw + a.cos() * 2.8]; let e = [cu + a.sin() * (2.8 + l), g as f64 + 0.6, cw + a.cos() * (2.8 + l)]; self.limb(s0, e); let (eu, ew) = (e[0].round() as i32, e[2].round() as i32); self.n(eu, g + 1, ew, "roots"); }
        for (k, (a, h0, l, rise)) in [(0.6f64, 10.0f64, 7.0f64, 0.55f64), (2.4, 12.0, 6.5, 0.7), (3.9, 9.0, 6.0, 0.45), (5.2, 13.0, 5.5, 0.8), (1.5, 14.5, 4.5, 0.9f64)].into_iter().enumerate() {
            let r0 = 3.6 - 1.7 * h0 / hh as f64; let s0 = [cu + a.sin() * r0, g as f64 + h0, cw + a.cos() * r0]; let e = [s0[0] + a.sin() * l, s0[1] + l * rise, s0[2] + a.cos() * l]; self.limb(s0, e);
            for j in [-0.8, 0.7] { let b = a + j; let m = [s0[0] + a.sin() * l * 0.6, s0[1] + l * rise * 0.6, s0[2] + a.cos() * l * 0.6]; if self.h(k as i32, (j * 10.0) as i32, 90) < 0.75 { self.limb(m, [m[0] + b.sin() * 2.5, m[1] + 1.8, m[2] + b.cos() * 2.5]); } }
            if self.h(k as i32, 0, 95) < 0.6 { let (eu, ev, ew) = (e[0].round() as i32, e[1].round() as i32, e[2].round() as i32); self.n(eu, ev - 1, ew, "cobweb"); } }
        for (du, dw) in [(-3, -1), (3, 1), (-2, 3), (2, -3)] { self.n(cu_i + du, g + 1, cw_i + dw, "glowcap_violet"); }
    }
}

/// Pose le sanctuaire dans le plan : `o` est le sol de l'entrée (en surface) ; les salles sont dessous.
pub(crate) fn carve(p: &mut Plan, o: [i32; 3]) {
    let mut s = S { p, x: o[0], f: o[1] - DEPTH, z: o[2] }; let top = DEPTH;
    // La clairière morte : un sol gris de terre et de mycélium, des buissons secs, des troncs nus ; le ciel au-dessus.
    let (pu, pw, pr) = PLAZA;
    for du in -pr - 2..=pr + 2 { for dw in -pr - 2..=pr + 2 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > pr as f64 + 2.5 { continue; } let (u, w) = (pu + du, pw + dw);
        for v in top - 3..top { s.n(u, v, w, "dirt"); } let g = s.h(u, w, 1); s.n(u, top, w, if g < 0.35 { "mycelium" } else if g < 0.5 { "gravel" } else { "dirt" });
        for v in top + 1..top + 26 { s.air(u, v, w); } let k = s.h(u, w, 2); if d < pr as f64 - 1.0 && k < 0.06 { s.n(u, top + 1, w, "dead_bush"); } else if d < pr as f64 - 1.0 && k < 0.08 { s.n(u, top + 1, w, "glowcap_violet"); } } }
    for (u, w, hgt) in [(-9, -16, 6), (8, -18, 7), (-10, -4, 5), (9, -3, 6), (-4, -21, 5), (5, -8, 4), (-8, -10, 5)] { s.dead_tree(u, w, top + 1, hgt); }
    // l'arbre géant, creux, autour de la tête de l'escalier
    s.giant(0.0, -12.0, top);
    // l'escalier (sous l'arbre), vers le sud, jusqu'au seuil
    s.room((-1, 1, -1, 1, 3));
    for k in 0..DEPTH { let w = -(DEPTH + 1) + k; let st = DEPTH - 1 - k;
        for u in -1..=1 { for v in st - 3..st { s.wall(u, v, w); } s.t(u, st, w, "stone_bricks_stairs", 0, -1); let open = if k <= 1 { top + 4 } else { st + 3 }; for v in st + 1..=open { s.air(u, v, w); } if k > 1 { s.wall(u, st + 4, w); } }
        for u in [-2, 2] { for v in st - 1..=(st + 4).min(top) { s.wall(u, v, w); } } }
    // Les salles et leurs passages (avant les décors)
    s.room(A); s.room((-25, -24, -1, 5, 2)); s.room((-25, -6, 4, 5, 2));
    s.room((6, 7, 4, 6, 3)); s.room(R1); s.room((13, 14, -3, -1, 2)); s.bars(&R1_GATE, false);
    s.room(R2); s.room(CORRIDOR); s.bars(&R2_GATE, true);
    s.room(R3); s.room((-14, -13, -9, -8, 2)); s.room(R4); s.t(R4_LEVER[0], R4_LEVER[1], R4_LEVER[2], "lever", 0, 1); s.bars(&R4_GATE, false);
    s.room((-22, -20, -19, -17, 3)); s.room(R5);
    // le seuil : des racines aux murs, des champignons, de la mousse lumineuse
    for (u, w) in [(-5, 2), (5, 2), (-5, 8), (5, 8)] { for v in 1..=A.4 { s.n(u, v, w, "dead_log"); } } for (u, w) in [(-3, 7), (3, 3), (-2, 4)] { s.n(u, 1, w, "glowcap_violet"); } for u in [-3, 0, 3] { s.t(u, 3, 9, "wall_relief", 0, 1); }
    // 1 — le gouffre : le sol s'est effondré au sud ; la dalle de sève et le bloc au nord ; du vide jusqu'en bas
    for u in R1.0 - 1..=R1.1 + 1 { for w in PIT.0 - 1..=PIT.1 { for v in -7..=0 { let inner = u >= R1.0 && u <= R1.1 && w >= PIT.0 && v >= -6; if inner { s.air(u, v, w); } else if v == -7 && w >= PIT.0 { s.n(u, v, w, "mycelium"); } else { s.n(u, v, w, "mossy_stone"); } } } }
    s.n(R1_PLATE[0], R1_PLATE[1], R1_PLATE[2], "pressure_plate"); s.n(R1_BLOCK[0], R1_BLOCK[1], R1_BLOCK[2], "push_block");
    for (u, w) in [(9, 9), (19, 9)] { for v in 1..=R1.4 { s.n(u, v, w, "dead_log"); } } s.t(14, 4, 11, "wall_relief", 0, 1);
    // 2 — le bosquet des spores : un sol de mycélium, des chapeaux violets, de la mousse lumineuse ; la vanne de sève au fond
    for u in R2.0..=R2.1 { for w in R2.2..=R2.3 { s.n(u, 0, w, "mycelium"); let k = s.h(u, w, 7); if k < 0.12 && !(13..=14).contains(&u) && w != -8 && w != -9 { s.n(u, 1, w, if k < 0.06 { "glowcap_violet" } else { "glow_moss" }); } } }
    s.t(PURGE[0], PURGE[1], PURGE[2], "lever", 1, 0);
    // 3 — les racines vivantes : la racine est posée par le rouage ; de la mousse aux murs
    for u in [-4, -10] { s.t(u, 3, -6, "wall_relief", 0, 1); }
    // 4 — la salle du Sylvain : quatre arbres morts dans la salle, des racines au plafond
    for (u, w) in [(-25, -13), (-18, -13), (-25, -5), (-18, -5)] { for v in 1..=R4.4 { s.n(u, v, w, "dead_log"); } } for w in [-14, -9, -4] { s.t(-29, 4, w, "wall_relief", -1, 0); }
    // 5 — le quatrième sceau : un cercle de mousse et d'obsidienne, cinq branches de cristal ; trois sont noires
    for du in -4..=4 { for dw in -4..=4 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > 4.4 { continue; } let (u, w) = (SEAL_AT[0] + du, SEAL_AT[2] + dw);
        s.n(u, 0, w, if d > 3.5 { "mossy_stone" } else if d > 2.6 { "obsidian" } else if d < 0.8 { "crystal_white" } else { "mycelium" }); } }
    for k in 0..5 { let a = k as f64 * std::f64::consts::TAU / 5.0; let (u, w) = (SEAL_AT[0] + (a.sin() * 3.0).round() as i32, SEAL_AT[2] + (a.cos() * 3.0).round() as i32);
        s.n(u, 1, w, if k < 3 { "obsidian" } else { "crystal_violet" }); if k >= 3 { s.n(u, 2, w, "crystal_violet_point_up_1"); } }
}

pub fn at(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { [o[0] + q[0], o[1] - DEPTH + q[1], o[2] + q[2]] }
pub fn zone(o: [i32; 3], r: Room) -> ([i32; 3], [i32; 3]) {
    if r == ZONES[0].1 { return ([o[0] + r.0, o[1], o[2] + r.2], [o[0] + r.1, o[1] + r.4, o[2] + r.3]); }
    (at(o, [r.0, 1, r.2]), at(o, [r.1, r.4, r.3]))
}
pub fn span(o: [i32; 3]) -> ([i32; 3], [i32; 3]) { (at(o, [SPAN.0[0], -8, SPAN.1[0]]), at(o, [SPAN.0[1], DEPTH + 16, SPAN.1[1]])) }
pub fn essentials(o: [i32; 3]) -> Vec<[i32; 3]> { vec![at(o, R1_PLATE), at(o, PURGE), at(o, R4_LEVER)] }
pub fn carve_plan(o: [i32; 3]) -> std::collections::BTreeMap<(i32, i32, i32), i32> { let mut p = Plan::new(); carve(&mut p, o); p.m }

pub fn mechs(o: [i32; 3]) -> Mech {
    let at = |q: [i32; 3]| at(o, q);
    let iron = by_name("iron_bars").unwrap_or(0); let iron_z = variant(iron, facing_of(1.0, 0.0), false, false, false);
    let gate = |l: &[[i32; 3]], b: Id| -> Vec<([i32; 3], Id)> { l.iter().map(|q| (at(*q), b)).collect() };
    let name = |n: &str| format!("{TAG}{n}"); let mut m = Mech::default(); let log = by_name("dead_log").unwrap_or(0); let thorn = by_name("oak_log").unwrap_or(log);
    let pf = |u: f64, w: f64| [o[0] as f64 + u + 0.5, (o[1] - DEPTH) as f64 + 1.0, o[2] as f64 + w + 0.5];
    // le seuil : deux vagues de créatures corrompues
    let (a, b) = zone(o, A); m.arenas.push(Arena { name: name("arene"), min: a, max: b, waves: vec![vec![("bete_corrompue".into(), pf(-3.0, 7.0)), ("bete_corrompue".into(), pf(3.0, 7.0))], vec![("sylvain".into(), pf(0.0, 7.0)), ("bete_corrompue".into(), pf(-4.0, 4.0))]], ..Default::default() });
    // 1 — la sève : tant que la dalle est pressée, le pont de ronces pousse (une case toutes les 0,4 s), et lève la grille
    m.wires.push(Wire { name: name("seve"), inputs: vec![at(R1_PLATE)], doors: gate(&R1_GATE, iron), ..Default::default() });
    let cells: Vec<[i32; 3]> = (PIT.0..=PIT.1).rev().map(|w| [0, 0, w]).collect();
    let draw: Vec<Vec<([i32; 3], Id)>> = (0..=cells.len()).map(|k| cells[..k].iter().flat_map(|c| BRIDGE_U.iter().map(move |u| (at([*u, c[1], c[2]]), thorn))).collect()).collect();
    m.dials.push(Dial { name: name("pont"), n: draw.len() as u8, draw, auto: 0.4, grow: name("seve"), ..Default::default() });
    let (a, b) = zone(o, R1); m.homes.push(Home { min: a, max: b, homes: vec![at(R1_BLOCK)], keep: String::new() });
    // 2 — les spores, jusqu'à la vanne de sève pure (qui lève aussi la grille du couloir)
    let (a, b) = zone(o, R2); m.miasmas.push(Miasma { min: a, max: b, dps: SPORES, until: name("purge"), t: 0.0, was: false });
    m.wires.push(Wire { name: name("purge"), inputs: vec![at(PURGE)], latch: true, doors: gate(&R2_GATE, iron_z), ..Default::default() });
    // 3 — la racine qui balaie la galerie, en aller-retour
    let draw: Vec<Vec<([i32; 3], Id)>> = ROOT_U.iter().map(|u| (R3.2..=R3.3).flat_map(|w| (1..=2).map(move |v| (at([*u, v, w]), log))).collect()).collect();
    m.dials.push(Dial { name: name("racine"), n: draw.len() as u8, draw, auto: ROOT_T, swing: true, hit: ROOT_HIT, ..Default::default() });
    // 4 — le Sylvain ancestral ; le raccourci
    let (a, b) = zone(o, R4); let mut d = gate(&R4_IN, iron_z); d.extend(gate(&R4_OUT, iron));
    m.guards.push(Guard { min: a, max: b, species: BOSS.into(), at: [o[0] as f64 + BOSS_AT[0] + 0.5, (o[1] - DEPTH) as f64 + BOSS_AT[1], o[2] as f64 + BOSS_AT[2] + 0.5], doors: d, state: 0 });
    m.wires.push(Wire { name: name("t4"), inputs: vec![at(R4_LEVER)], latch: true, doors: gate(&R4_GATE, iron), ..Default::default() });
    m.seals.push(Seal { min: at(UNDER.0), max: at(UNDER.1), until: String::new() });
    for (r, t) in [(A, "Le seuil des racines. Les murs respirent. Dans l'ombre, quelque chose qui fut une bête se relève."),
        (R1, "Un gouffre a avalé la moitié de la salle. Au nord, une dalle gravée d'une feuille : la sève y attend un poids. Au-dessus du vide, des ronces mortes."),
        (R2, "Un bosquet souterrain, pourri jusqu'à la racine. Des spores violettes flottent, et brûlent la gorge. Tout au fond, une vanne : la sève pure."),
        (R3, "Une racine énorme barre la galerie, et bouge. Elle frappe, recule, frappe encore. Comptez."),
        (R4, "Une salle immense, des arbres morts sous la voûte. L'un d'eux ouvre les yeux."),
        (R5, "Le quatrième sceau. Trois branches sont noires. La quatrième grisaille déjà.")] {
        let (a, b) = zone(o, r); m.hints.push(Hint { min: a, max: b, text: t.into(), shown: false, xp: 0.0 }); }
    m
}

impl Session {
    pub fn build_grove(&mut self, o: [i32; 3]) {
        let mut p = Plan::new(); carve(&mut p, o);
        let e: Vec<(i32, i32, i32, Id)> = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| (x, y, z, if b < 0 { 0 } else { b as Id })).collect();
        self.world.edit_many(&e);
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs(o)); } self.dirty = true;
    }
    pub fn grove_loaded(&self, o: [i32; 3]) -> bool {
        let (su, sw) = SPAN; [(su[0], sw[0]), (su[1], sw[0]), (su[0], sw[1]), (su[1], sw[1]), (0, 0)].iter().all(|(u, w)| crate::player::Voxels::get(&self.world, o[0] + u, o[1], o[2] + w).is_some())
    }
}
