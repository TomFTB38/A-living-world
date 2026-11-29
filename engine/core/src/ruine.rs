//! La première ruine aethérienne, « le Seuil » : celle qu'Eldran demande d'explorer (chapitre I). Elle n'existe pas dans le monde
//! généré : elle se pose quand Eldran en parle (un emplacement sec, assez plat, loin des villages), puis se bâtit quand le
//! joueur approche et que le monde y est chargé. Bâtie avec les mécanismes génériques (`mecanismes.rs`) :
//! - **En surface (S)** : une esplanade de pierre ciselée, un cercle de colonnes brisées, une arche sur la descente, des
//!   cristaux d'Éther qui luisent encore. Rien n'y est protégé : on peut démonter les vestiges.
//! - **Le seuil (A)** : l'antichambre ; ses fresques et son inscription (le codex).
//! - **Les trois flammes (R1)** : trois leviers sous une, deux, trois bannières ; dans l'ordre, la grille se lève ; un faux
//!   pas fait cracher les masques.
//! - **Le poids (R2)** : un bloc à pousser sur la dalle ; la grille ne tient levée qu'au poids de la pierre (le joueur, lui,
//!   ne peut pas rester dessus et passer) ; le bloc revient à sa place si l'on sort sans avoir réussi.
//! - **Les gardiens (R3)** : une salle qui se ferme ; deux vagues de créatures.
//! - **Le cœur (R4)** : l'Écho du Néant veille sur l'autel ; le coffre garde le prisme de mémoire. Un levier ouvre le passage
//!   dérobé qui ramène au seuil (un raccourci).
//! Le sous-sol est scellé (on n'y creuse pas : les énigmes ne se contournent pas et rien d'indispensable ne se casse) ; la
//! surface ne l'est pas. Vérifié par `tests/campagne.rs`, salle par salle, avec le solveur de chemins `sanctuaire::reach`.
use crate::blocks::{by_name, Id};
use crate::mecanismes::{Arena, Guard, Hint, Home, Mech, Seal, Wire};
use crate::noise::hash_float;
use crate::session::Session;
use crate::shapes::{facing_of, variant};
use crate::sites::Plan;

/// Les salles sont à `DEPTH` blocs sous l'entrée (leur sol est `v = 0`).
pub const DEPTH: i32 = 9;
/// Le préfixe des fils de la ruine.
pub const TAG: &str = "camp:";
/// Les fils que les objectifs peuvent attendre.
pub const WIRES: [&str; 3] = ["r1", "r2", "r4"];
/// Les salles (intérieur : u0, u1, w0, w1, hauteur), relatives à l'entrée.
pub const A: (i32, i32, i32, i32, i32) = (-4, 4, 2, 8, 4);
pub const R1: (i32, i32, i32, i32, i32) = (7, 15, 2, 8, 5);
pub const R2: (i32, i32, i32, i32, i32) = (7, 15, 12, 18, 5);
pub const R3: (i32, i32, i32, i32, i32) = (-5, 3, 12, 20, 6);
pub const R4: (i32, i32, i32, i32, i32) = (-5, 3, 24, 31, 7);
/// L'esplanade : son centre (u, w) et son rayon.
pub const PLAZA: (i32, i32, i32) = (0, -9, 9);
/// Les zones que les objectifs reconnaissent.
pub const ZONES: [(&str, (i32, i32, i32, i32, i32)); 6] = [("S", (-9, 9, -18, 0, 4)), ("A", A), ("R1", R1), ("R2", R2), ("R3", R3), ("R4", R4)];
/// Les leviers des trois flammes, dans l'ordre (une bannière, deux, trois).
pub const R1_LEVERS: [[i32; 3]; 3] = [[15, 2, 7], [15, 2, 3], [15, 2, 5]];
const R1_DARTS: [[i32; 3]; 2] = [[8, 2, 1], [13, 2, 9]];
const R1_GATE: [[i32; 3]; 4] = [[10, 1, 9], [11, 1, 9], [10, 2, 9], [11, 2, 9]];
/// La dalle du poids et son bloc.
pub const R2_PLATE: [i32; 3] = [13, 0, 17];
pub const R2_BLOCK: [i32; 3] = [10, 1, 14];
const R2_GATE: [[i32; 3]; 4] = [[6, 1, 15], [6, 2, 15], [6, 1, 16], [6, 2, 16]];
/// Les portes de la salle des gardiens (l'entrée et la sortie), fermées pendant le combat.
const R3_IN: [[i32; 3]; 4] = [[4, 1, 15], [4, 2, 15], [4, 1, 16], [4, 2, 16]];
const R3_OUT: [[i32; 3]; 6] = [[-2, 1, 21], [-1, 1, 21], [0, 1, 21], [-2, 2, 21], [-1, 2, 21], [0, 2, 21]];
/// Le gardien du cœur.
pub const BOSS: &str = "echo_neant"; pub const BOSS_AT: [f64; 3] = [-0.5, 1.0, 27.5];
/// Le coffre du prisme, sur l'autel.
pub const CHEST: [i32; 3] = [-1, 2, 30];
/// Le levier du raccourci, et la grille qu'il lève (côté cœur).
pub const R4_LEVER: [i32; 3] = [-5, 2, 28];
const R4_GATE: [[i32; 3]; 4] = [[-6, 1, 25], [-6, 2, 25], [-6, 1, 26], [-6, 2, 26]];
/// L'étendue scellée : tout le sous-sol, pas la surface.
pub const SEAL: ([i32; 3], [i32; 3]) = ([-10, -1, -12], [17, DEPTH - 1, 33]);
/// L'emprise de la ruine (pour savoir si le monde y est chargé).
pub const SPAN: ([i32; 2], [i32; 2]) = ([-12, 18], [-19, 34]);

struct S<'a> { p: &'a mut Plan, x: i32, f: i32, z: i32 }
impl S<'_> {
    fn at(&self, u: i32, v: i32, w: i32) -> (i32, i32, i32) { (self.x + u, self.f + v, self.z + w) }
    fn n(&mut self, u: i32, v: i32, w: i32, n: &'static str) { let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, n); }
    fn t(&mut self, u: i32, v: i32, w: i32, n: &'static str, dx: i32, dz: i32) { let (x, y, z) = self.at(u, v, w); self.p.turn(x, y, z, n, dx, dz); }
    fn air(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); self.p.air(x, y, z); }
    fn h(&self, u: i32, w: i32, k: i32) -> f64 { hash_float(self.x + u, self.z + w, 6203, k) }
    /// La pierre aethérienne : pierre ciselée, des blocs plus sombres, un peu de mousse.
    fn stone(&self, u: i32, v: i32, w: i32) -> &'static str { let h = self.h(u + 131 * v, w, 9); if h < 0.16 { "mossy_stone" } else if h < 0.34 { "stone_bricks_dark" } else if h < 0.55 { "chiseled_stone" } else { "stone_bricks" } }
    fn wall(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); if self.p.m.get(&(x, y, z)) == Some(&-1) { return; } let s = self.stone(u, v, w); self.p.n(x, y, z, s); }
    fn room(&mut self, r: (i32, i32, i32, i32, i32)) {
        let (u0, u1, w0, w1, h) = r;
        for u in u0 - 1..=u1 + 1 { for w in w0 - 1..=w1 + 1 { for v in 0..=h + 1 { if u >= u0 && u <= u1 && w >= w0 && w <= w1 && v >= 1 && v <= h { self.air(u, v, w); } else { self.wall(u, v, w); } } } }
    }
    fn bars(&mut self, l: &[[i32; 3]], along_z: bool) { for q in l { if along_z { self.t(q[0], q[1], q[2], "iron_bars", 1, 0); } else { self.n(q[0], q[1], q[2], "iron_bars"); } } }
    fn column(&mut self, u: i32, w: i32, v0: i32, v1: i32) { for v in v0..=v1 { self.n(u, v, w, if v == v0 { "column_base" } else if v == v1 { "column_capital" } else { "column_shaft" }); } }
}

/// Pose la ruine dans le plan : `o` est le sol de l'entrée (le bloc où l'on marche, en surface) ; les salles sont dessous.
pub(crate) fn carve(p: &mut Plan, o: [i32; 3]) {
    let mut s = S { p, x: o[0], f: o[1] - DEPTH, z: o[2] }; let top = DEPTH;
    // L'esplanade : un disque de pierre ciselée sur un lit de pierre, le ciel dégagé au-dessus ; les dalles se disjoignent au bord.
    let (pu, pw, pr) = PLAZA;
    for du in -pr - 1..=pr + 1 { for dw in -pr - 1..=pr + 1 { let d = ((du * du + dw * dw) as f64).sqrt(); let (u, w) = (pu + du, pw + dw); let edge = d > pr as f64 - 1.5;
        if d > pr as f64 + 0.5 || (edge && s.h(u, w, 1) < 0.45) { continue; }
        for v in top - 3..top { s.n(u, v, w, "stone_bricks"); } let c = s.h(u, w, 2);
        s.n(u, top, w, if c < 0.05 { "crystal_blue" } else if c < 0.3 { "mossy_stone" } else if (du + dw).rem_euclid(4) == 0 { "chiseled_stone" } else { "stone_bricks" });
        for v in top + 1..top + 9 { s.air(u, v, w); } } }
    // Le cercle de colonnes brisées : certaines entières (un cristal d'Éther sur le chapiteau), d'autres en tronçons.
    for k in 0..8 { let a = k as f64 * std::f64::consts::TAU / 8.0 + 0.2; let (u, w) = (pu + (a.sin() * 7.0).round() as i32, pw + (a.cos() * 7.0).round() as i32); if (u.abs() <= 2) && w > pw + 2 { continue; }
        let tall = 1 + (s.h(k, 5, 3) * 6.0) as i32; if tall >= 5 { s.column(u, w, top + 1, top + tall); s.n(u, top + tall + 1, w, "crystal_blue"); } else { s.n(u, top + 1, w, "column_base"); for v in top + 2..=top + tall { s.n(u, v, w, "column_shaft"); } }
        if tall < 4 { let (fu, fw) = (u + if a.sin() > 0.0 { 1 } else { -1 }, w); s.n(fu, top + 1, fw, "column_shaft"); } }
    // L'arche de la descente : deux colonnes, un linteau, une frise ; une statue brisée à côté, deux braseros éteints.
    for u in [-2, 2] { s.column(u, -12, top + 1, top + 4); } for u in -3..=3 { s.t(u, top + 5, -12, "lintel", 0, 1); } for u in -1..=1 { s.t(u, top + 6, -12, "wall_relief", 0, 1); } s.n(0, top + 7, -12, "crystal_blue");
    s.t(-5, top + 1, -14, "statue_base", 0, 1); s.n(5, top + 1, -15, "brazier_stand"); s.n(-5, top + 1, -5, "brazier_stand"); s.n(4, top + 1, -4, "column_shaft"); s.n(5, top + 1, -4, "column_shaft");
    // L'escalier : neuf marches vers le sud, jusqu'au palier du seuil.
    for k in 0..DEPTH { let w = -(DEPTH + 1) + k; let st = DEPTH - 1 - k;
        for u in -1..=1 { for v in st - 3..st { s.wall(u, v, w); } s.t(u, st, w, "stone_bricks_stairs", 0, -1); let open = if k <= 2 { top + 4 } else { st + 3 }; for v in st + 1..=open { s.air(u, v, w); } if k > 2 { s.wall(u, st + 4, w); } }
        for u in [-2, 2] { for v in st - 1..=(st + 4).min(top) { s.wall(u, v, w); } } }
    s.room((-1, 1, -1, 1, 3));
    // Le seuil : des fresques aux murs, l'inscription au fond, des cristaux d'Éther dans les angles, deux gardiens de pierre.
    s.room(A);
    // le passage dérobé, creusé avant les décors : du cœur au seuil, derrière une grille que lève le levier du cœur
    s.room((-8, -6, 25, 26, 2)); s.room((-8, -7, 5, 26, 2)); s.room((-6, -5, 5, 6, 2)); s.n(-8, 2, 15, "cobweb"); s.n(-7, 1, 9, "crystal_blue");
    for (u, w) in [(-3, 3), (3, 3), (-3, 7), (3, 7)] { s.column(u, w, 1, A.4); }
    for u in [-2, 0, 2] { s.t(u, 3, 9, "wall_relief", 0, 1); } for w in [3, 5, 7] { s.t(-5, 3, w, "wall_relief", -1, 0); } s.t(0, 1, 8, "altar", 0, 1); s.n(0, 2, 8, "candle");
    for (u, w) in [(-4, 2), (4, 8), (-4, 8)] { s.n(u, 1, w, "crystal_blue"); } for u in [-2, 2] { s.t(u, 1, 2, "statue_base", 0, -1); s.t(u, 2, 2, "statue_top", 0, -1); }
    for (u, w, dx, dz) in [(-4, 5, -1, 0), (4, 3, 1, 0)] { s.t(u, 3, w, "wall_sconce", dx, dz); } s.n(-4, A.4, 3, "cobweb");
    // 1 — les trois flammes
    s.room((5, 6, 4, 6, 3)); s.room(R1);
    for (k, l) in R1_LEVERS.iter().enumerate() { s.t(l[0], l[1], l[2], "lever", 1, 0); for v in 0..=k as i32 { s.t(l[0], 3 + v, l[2], "banner_gold", 1, 0); } }
    for d in R1_DARTS { s.n(d[0], d[1], d[2], "dart_trap"); }
    for (u, w) in [(8, 3), (8, 7)] { s.column(u, w, 1, R1.4); } s.t(11, 4, 1, "wall_relief", 0, -1); s.n(7, 1, 8, "crystal_violet"); s.t(7, 3, 7, "wall_sconce", -1, 0);
    s.room((10, 11, 9, 11, 2)); s.bars(&R1_GATE, false);
    // 2 — le poids
    s.room(R2); s.n(R2_PLATE[0], R2_PLATE[1], R2_PLATE[2], "pressure_plate"); s.n(R2_BLOCK[0], R2_BLOCK[1], R2_BLOCK[2], "push_block");
    for (u, w) in [(8, 13), (14, 13), (8, 18)] { s.column(u, w, 1, R2.4); } s.t(16, 3, 15, "wall_relief", 1, 0); s.t(11, 3, 19, "wall_sconce", 0, 1); s.n(15, 1, 12, "crystal_blue");
    s.room((4, 6, 15, 16, 2)); s.bars(&R2_GATE, true);
    // 3 — les gardiens : une salle haute, des colonnes, des tombeaux ouverts
    s.room(R3); for (u, w) in [(-3, 14), (1, 14), (-3, 18), (1, 18)] { s.column(u, w, 1, R3.4); }
    for (u, w) in [(-5, 12), (3, 20)] { s.n(u, 1, w, "crystal_violet"); } for w in [13, 16, 19] { s.t(-6, 4, w, "wall_relief", -1, 0); } s.n(-1, R3.4, 16, "chandelier"); s.n(-5, 1, 20, "glow_moss");
    s.room((-2, 0, 21, 23, 2));
    // 4 — le cœur : l'autel, le coffre, des cristaux violets fendus, la marque du Néant au sol
    s.room(R4); s.t(CHEST[0], 1, CHEST[2], "altar", 0, -1); s.n(CHEST[0], CHEST[1], CHEST[2], "chest");
    for (u, w) in [(-4, 25), (2, 25), (-4, 30), (2, 30)] { s.column(u, w, 1, R4.4); } for (u, w) in [(-3, 31), (1, 31), (-5, 24), (3, 24)] { s.n(u, 1, w, "crystal_violet"); }
    for (u, w) in [(-2, 27), (0, 27), (-1, 26), (-1, 28)] { s.n(u, 0, w, "obsidian"); } s.n(-1, 0, 27, "crystal_violet");
    for u in [-3, 1] { s.t(u, 4, 32, "wall_relief", 0, 1); } for (u, w, dx) in [(-5, 30, -1), (3, 28, 1)] { s.t(u, 3, w, "wall_sconce", dx, 0); }
    // le levier du raccourci, et sa grille
    s.t(R4_LEVER[0], R4_LEVER[1], R4_LEVER[2], "lever", -1, 0); s.bars(&R4_GATE, true);
}

/// L'emprise absolue de la ruine (de la surface au fond).
pub fn span(o: [i32; 3]) -> ([i32; 3], [i32; 3]) { (at(o, [SPAN.0[0], -1, SPAN.1[0]]), at(o, [SPAN.0[1], DEPTH + 10, SPAN.1[1]])) }
/// Les cases indispensables : les leviers, la dalle, le coffre (la pioche n'y mord pas, même hors du sceau).
pub fn essentials(o: [i32; 3]) -> Vec<[i32; 3]> { let mut v: Vec<[i32; 3]> = R1_LEVERS.iter().map(|q| at(o, *q)).collect(); v.extend([at(o, R2_PLATE), at(o, R4_LEVER), at(o, CHEST)]); v }
/// La case absolue d'un point relatif.
pub fn at(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { [o[0] + q[0], o[1] - DEPTH + q[1], o[2] + q[2]] }
/// La boîte (absolue) d'une salle.
pub fn zone(o: [i32; 3], r: (i32, i32, i32, i32, i32)) -> ([i32; 3], [i32; 3]) {
    if r == ZONES[0].1 { return ([o[0] + r.0, o[1], o[2] + r.2], [o[0] + r.1, o[1] + r.4, o[2] + r.3]); } // la surface
    (at(o, [r.0, 1, r.2]), at(o, [r.1, r.4, r.3]))
}
/// Le coffre du prisme.
pub fn chest(o: [i32; 3]) -> [i32; 3] { at(o, CHEST) }

/// Les mécanismes de la ruine bâtie en `o`.
pub fn mechs(o: [i32; 3]) -> Mech {
    let at = |q: [i32; 3]| at(o, q); let ats = |l: &[[i32; 3]]| -> Vec<[i32; 3]> { l.iter().map(|q| at(*q)).collect() };
    let iron = by_name("iron_bars").unwrap_or(0); let iron_z = variant(iron, facing_of(1.0, 0.0), false, false, false);
    let gate = |l: &[[i32; 3]], b: Id| -> Vec<([i32; 3], Id)> { l.iter().map(|q| (at(*q), b)).collect() };
    let name = |n: &str| format!("{TAG}{n}"); let mut m = Mech::default();
    m.wires.push(Wire { name: name("r1"), inputs: ats(&R1_LEVERS), seq: true, latch: true, fail_darts: true, darts: ats(&R1_DARTS), doors: gate(&R1_GATE, iron), ..Default::default() });
    m.wires.push(Wire { name: name("r2"), inputs: vec![at(R2_PLATE)], doors: gate(&R2_GATE, iron_z), ..Default::default() });
    let (a, b) = zone(o, R2); m.homes.push(Home { min: a, max: b, homes: vec![at(R2_BLOCK)], keep: name("r2") });
    let f = |q: [i32; 3]| [o[0] as f64 + q[0] as f64 + 0.5, (o[1] - DEPTH + q[1]) as f64, o[2] as f64 + q[2] as f64 + 0.5];
    let waves = vec![vec![("rodeur".to_string(), f([-3, 1, 14])), ("rodeur".to_string(), f([1, 1, 19]))], vec![("rodeur".to_string(), f([-4, 1, 19])), ("archer".to_string(), f([2, 1, 13])), ("rodeur".to_string(), f([-1, 1, 20]))]];
    let mut d = gate(&R3_IN, iron_z); d.extend(gate(&R3_OUT, iron)); let (a, b) = zone(o, R3);
    m.arenas.push(Arena { name: name("arene"), min: a, max: b, waves, doors: d, ..Default::default() });
    let (a, b) = zone(o, R4); m.guards.push(Guard { min: a, max: b, species: BOSS.into(), at: [o[0] as f64 + BOSS_AT[0], (o[1] - DEPTH) as f64 + BOSS_AT[1], o[2] as f64 + BOSS_AT[2]], doors: Vec::new(), state: 0 });
    m.wires.push(Wire { name: name("r4"), inputs: vec![at(R4_LEVER)], latch: true, doors: gate(&R4_GATE, iron_z), ..Default::default() });
    m.seals.push(Seal { min: at(SEAL.0), max: at(SEAL.1), until: String::new() });
    for (r, t) in [(A, "Le seuil. Une inscription court sous les fresques ; la gravure est plus récente que les murs. (Clic droit : abaisser un levier, pousser un bloc.)"),
        (R1, "Trois leviers sous des bannières d'or. Ce peuple comptait la lumière : une flamme, puis deux, puis trois."),
        (R2, "Une dalle dans le sol, un bloc de pierre : la grille ne se lève que sous un poids qui ne s'en va pas."),
        (R3, "Des tombeaux ouverts. Quelque chose a quitté ces niches il y a peu."),
        (R4, "Le cœur de la ruine. L'air y est froid ; la lumière des cristaux semble aspirée vers l'autel.")] {
        let (a, b) = zone(o, r); m.hints.push(Hint { min: a, max: b, text: t.into(), shown: false, xp: 0.0 }); }
    m
}

impl Session {
    /// Bâtit la ruine ici (le monde doit y être chargé) et branche ses mécanismes, une fois.
    pub fn build_ruin(&mut self, o: [i32; 3]) {
        let mut p = Plan::new(); carve(&mut p, o);
        let e: Vec<(i32, i32, i32, Id)> = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| (x, y, z, if b < 0 { 0 } else { b as Id })).collect();
        self.world.edit_many(&e);
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs(o)); } self.dirty = true;
    }
    /// Le monde est-il chargé sur toute l'emprise de la ruine ?
    pub fn ruin_loaded(&self, o: [i32; 3]) -> bool {
        let (su, sw) = SPAN; [(su[0], sw[0]), (su[1], sw[0]), (su[0], sw[1]), (su[1], sw[1]), (0, 0)].iter().all(|(u, w)| crate::player::Voxels::get(&self.world, o[0] + u, o[1], o[2] + w).is_some())
    }
}

/// Le plan de la ruine, pour les essais : bloc posé (> 0) ou vide (-1), par case.
pub fn carve_plan(o: [i32; 3]) -> std::collections::BTreeMap<(i32, i32, i32), i32> { let mut p = Plan::new(); carve(&mut p, o); p.m }
