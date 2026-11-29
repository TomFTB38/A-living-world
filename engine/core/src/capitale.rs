//! La dernière capitale des Aethériens (chapitre VI) et, dessous, le sanctuaire originel (chapitre VII). Elle se pose quand
//! Eldran en parle (loin, sur une terre plate), puis se bâtit à l'approche. Tout est fait des mécanismes génériques.
//!
//! **En surface (S)** : une ville carrée de soixante pas, ceinte d'un rempart à demi écroulé. Une grande avenue pavée mène
//! du nord à la place, où tourne lentement le grand mécanisme : huit bras de cuivre autour d'un obélisque de cristal (un
//! rouage qui tourne seul). Des quartiers d'habitation en ruine (des maisons sans toit, leurs meubles), un temple à
//! colonnade, la bibliothèque (ses rayonnages, la chronique des derniers jours), les ateliers (enclumes, chaînes, rouages),
//! le palais au sud, ses quatre tours, la salle du trône, où se tient Vaelkar. Des automates antiques gardent la place.
//! **Le réseau souterrain**, sous la place :
//! - **la galerie d'énergie (U1)** : une lampe d'Éther, trois miroirs (dont un leurre), un réceptacle : la grille de l'est ;
//! - **la salle du contrepoids (U2)** : une plate-forme au fond d'un puits de dix pas ; debout sur la dalle, on la fait
//!   monter ; on monte dessus, la dalle se libère, elle redescend en vous portant (la gravité, le poids du joueur) ;
//! - **la salle de la Sentinelle (U3)** : la Sentinelle aethérienne ; un portail ramène à la surface.
//! **Le sanctuaire originel** (chapitre VII), derrière la grande porte de l'ouest de la salle de la Sentinelle :
//! - **le seuil originel (O1)** : un levier pris dans la glace, un brasero (le feu et la glace) ; il ouvre le puits ;
//! - **le pont des origines (O2)** : un gouffre, une dalle de sève, un bloc ; un pont de ronces (la croissance) ;
//! - **la salle des gardiens (O3)** : des automates et des échos du Néant, par vagues ;
//! - **la salle de Vaelkar (O4)** : le combat contre Vaelkar ; vaincu, le sol s'effondre ;
//! - **le cœur du monde (O5)** : on tombe dans un bassin ; la manifestation du Néant ; le cœur ; le choix. Un portail ramène.
//! Le sous-sol est scellé ; les éléments indispensables sont protégés. Vérifié par `tests/campagne.rs`.
use crate::blocks::{by_name, Id};
use crate::mecanismes::{Arena, Beam, Dial, Guard, Hint, Home, Lift, Mech, Portal, Seal, Thaw, Wire};
use crate::noise::hash_float;
use crate::session::Session;
use crate::shapes::{facing_of, variant};
use crate::sites::Plan;

pub const DEPTH: i32 = 10;
pub const TAG: &str = "cap:";
/// Les fils que les objectifs attendent.
pub const WIRES: [&str; 8] = ["automates", "energie", "origine", "o1", "seve", "gardiens", "chute", "degel"];
/// Une salle (intérieur : u0, u1, w0, w1, bas, haut), relative au centre de la place.
pub type Room = (i32, i32, i32, i32, i32, i32);
/// La ville : son demi-côté ; la place (rayon) ; la bibliothèque ; la salle du trône.
pub const HALF: i32 = 28;
pub const PLAZA: (i32, i32, i32) = (0, 0, 8);
pub const LIB: Room = (-24, -12, -6, 8, DEPTH + 1, DEPTH + 6);
pub const THRONE: Room = (-6, 6, 15, 25, DEPTH + 1, DEPTH + 8);
pub const U1: Room = (-6, 6, 16, 26, 1, 6);
pub const U2: Room = (8, 16, 18, 26, 1, 5);
pub const U3: Room = (0, 26, 4, 30, -9, -2);
pub const O1: Room = (-14, -3, 10, 20, -9, -4);
pub const O2: Room = (-28, -18, 4, 24, -19, -14);
pub const O3: Room = (-16, -3, 2, 12, -19, -14);
pub const O4: Room = (0, 26, 2, 28, -19, -12);
pub const O5: Room = (0, 26, 2, 28, -29, -22);
pub const ZONES: [(&str, Room); 11] = [("S", (-HALF, HALF, -HALF, HALF, DEPTH, DEPTH + 12)), ("B", LIB), ("T", THRONE), ("U1", U1), ("U2", U2), ("U3", U3), ("O1", O1), ("O2", O2), ("O3", O3), ("O4", O4), ("O5", O5)];
/// La galerie d'énergie : la lampe (le rayon part vers l'est), les miroirs (et leur face), le réceptacle, la grille.
pub const LAMP: [i32; 3] = [-7, 1, 25];
pub const MIRRORS: [([i32; 3], u8); 3] = [([1, 1, 25], 2), ([1, 1, 18], 0), ([-4, 1, 18], 0)];
pub const EYE: [i32; 3] = [7, 1, 18];
const U1_GATE: [[i32; 3]; 4] = [[7, 1, 21], [7, 2, 21], [7, 1, 22], [7, 2, 22]];
/// Le contrepoids : le puits (colonnes u, w), la dalle, les niveaux (bas, haut).
pub const SHAFT: (i32, i32, i32, i32) = (12, 14, 20, 22);
pub const LIFT_PLATE: [i32; 3] = [11, 0, 21];
pub const LIFT_LOW: i32 = -10; pub const LIFT_HIGH: i32 = 0;
/// La Sentinelle ; le portail de la salle ; la grande porte de l'ouest (vers le sanctuaire originel).
pub const BOSS: &str = "sentinelle"; pub const BOSS_AT: [f64; 3] = [6.0, -9.0, 12.0];
pub const PORTAL: [i32; 3] = [20, -10, 8];
const GREAT_DOOR: [[i32; 3]; 9] = [[-1, -9, 14], [-1, -8, 14], [-1, -7, 14], [-1, -9, 15], [-1, -8, 15], [-1, -7, 15], [-1, -9, 16], [-1, -8, 16], [-1, -7, 16]];
/// Le seuil originel : le levier pris dans la glace, le brasero ; la grille du puits ; le puits à échelles (u, w).
pub const O1_LEVER: [i32; 3] = [-14, -8, 12];
pub const O1_FIRE: [i32; 3] = [-12, -9, 14];
pub fn o1_ice() -> Vec<[i32; 3]> { let l = O1_LEVER; let mut v = Vec::new(); for w in l[2] - 1..=l[2] + 1 { for y in -9..=-7 { for u in [-14, -13] { if [u, y, w] != l { v.push([u, y, w]); } } } } v }
const O1_GATE: [[i32; 3]; 2] = [[-15, -9, 19], [-15, -8, 19]];
pub const WELL: (i32, i32) = (-16, 19);
/// Le pont des origines : le gouffre (w), le pont (u), la dalle et le bloc.
pub const O2_PIT: (i32, i32) = (13, 16);
pub const O2_BRIDGE: [i32; 2] = [-23, -22];
pub const O2_PLATE: [i32; 3] = [-20, -20, 22];
pub const O2_BLOCK: [i32; 3] = [-26, -19, 22];
/// Vaelkar ; la manifestation du Néant ; le sol qui s'effondre (de u, w à u, w) ; le bassin ; le cœur ; le portail du fond.
pub const VAELKAR: &str = "vaelkar"; pub const VAELKAR_AT: [f64; 3] = [13.0, -19.0, 18.0];
pub const NEANT: &str = "neant"; pub const NEANT_AT: [f64; 3] = [13.0, -29.0, 6.0];
pub const FLOOR: (i32, i32, i32, i32) = (6, 20, 8, 22);
pub const HEART: [i32; 3] = [13, -29, 26];
pub const PORTAL2: [i32; 3] = [3, -30, 4];
/// La salle du trône : où se tient Vaelkar.
pub const THRONE_AT: [i32; 3] = [0, DEPTH + 1, 22];
pub const UNDER: ([i32; 3], [i32; 3]) = ([-30, -31, -30], [30, DEPTH - 1, 30]);
pub const SPAN: ([i32; 2], [i32; 2]) = ([-30, 30], [-30, 30]);

struct S<'a> { p: &'a mut Plan, x: i32, f: i32, z: i32 }
impl S<'_> {
    fn at(&self, u: i32, v: i32, w: i32) -> (i32, i32, i32) { (self.x + u, self.f + v, self.z + w) }
    fn n(&mut self, u: i32, v: i32, w: i32, n: &'static str) { let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, n); }
    fn t(&mut self, u: i32, v: i32, w: i32, n: &'static str, dx: i32, dz: i32) { let (x, y, z) = self.at(u, v, w); self.p.turn(x, y, z, n, dx, dz); }
    fn air(&mut self, u: i32, v: i32, w: i32) { let (x, y, z) = self.at(u, v, w); self.p.air(x, y, z); }
    fn h(&self, u: i32, w: i32, k: i32) -> f64 { hash_float(self.x + u, self.z + w, 2671, k) }
    fn is_air(&self, u: i32, v: i32, w: i32) -> bool { let (x, y, z) = self.at(u, v, w); self.p.m.get(&(x, y, z)) == Some(&-1) }
    /// La pierre des Aethériens : marbre, pierre taillée, quelques blocs dorés de cuivre verdi.
    fn stone(&self, u: i32, v: i32, w: i32) -> &'static str { let h = self.h(u + 131 * v, w, 9); if h < 0.25 { "marble" } else if h < 0.33 { "polished_stone" } else { "ashlar" } }
    fn wall(&mut self, u: i32, v: i32, w: i32) { if self.is_air(u, v, w) { return; } let s = self.stone(u, v, w); let (x, y, z) = self.at(u, v, w); self.p.n(x, y, z, s); }
    fn room(&mut self, r: Room) {
        let (u0, u1, w0, w1, v0, v1) = r;
        for u in u0 - 1..=u1 + 1 { for w in w0 - 1..=w1 + 1 { for v in v0 - 1..=v1 + 1 { if u >= u0 && u <= u1 && w >= w0 && w <= w1 && v >= v0 && v <= v1 { self.air(u, v, w); } else { self.wall(u, v, w); } } } }
    }
    fn solid(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v0: i32, v1: i32, n: &'static str) { for u in u0..=u1 { for w in w0..=w1 { for v in v0..=v1 { self.n(u, v, w, n); } } } }
    fn bars(&mut self, l: &[[i32; 3]], along_z: bool) { for q in l { if along_z { self.t(q[0], q[1], q[2], "iron_bars", 1, 0); } else { self.n(q[0], q[1], q[2], "iron_bars"); } } }
    fn column(&mut self, u: i32, w: i32, v0: i32, v1: i32) { for v in v0..=v1 { self.n(u, v, w, if v == v0 { "column_base" } else if v == v1 { "column_capital" } else { "column_shaft" }); } }
    /// Un bâtiment en ruine : des murs de `hgt`, des brèches, une porte au milieu d'un côté (`door` : 0 nord, 1 sud, 2 ouest, 3 est).
    fn ruin(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v0: i32, hgt: i32, door: u8, k: i32) {
        for u in u0..=u1 { for w in w0..=w1 { let edge = u == u0 || u == u1 || w == w0 || w == w1; if !edge { continue; }
            let mid_u = (u0 + u1) / 2; let mid_w = (w0 + w1) / 2; let is_door = match door { 0 => w == w0 && (u - mid_u).abs() <= 1, 1 => w == w1 && (u - mid_u).abs() <= 1, 2 => u == u0 && (w - mid_w).abs() <= 1, _ => u == u1 && (w - mid_w).abs() <= 1 };
            let broken = (self.h(u, w, k) * (hgt as f64 + 2.0)) as i32; let top = (hgt - broken.min(hgt - 1)).max(1);
            for v in v0..v0 + top { if is_door && v < v0 + 3 { continue; } let s = self.stone(u, v, w); self.n(u, v, w, s); } } }
    }
}

/// Pose la capitale (et le sanctuaire originel) dans le plan : `o` est le sol au centre de la place.
pub(crate) fn carve(p: &mut Plan, o: [i32; 3]) {
    let mut s = S { p, x: o[0], f: o[1] - DEPTH, z: o[2] }; let top = DEPTH;
    // La terre aplanie, le dallage ; le ciel dégagé.
    for u in -HALF - 2..=HALF + 2 { for w in -HALF - 2..=HALF + 2 { for v in top - 3..top { s.n(u, v, w, "stone"); }
        let avenue = u.abs() <= 3 && w < 0; let plaza = (u * u + w * w) <= PLAZA.2 * PLAZA.2; let g = s.h(u, w, 1);
        s.n(u, top, w, if plaza { if (u + w).rem_euclid(2) == 0 { "marble" } else { "polished_stone" } } else if avenue { "setts" } else if u.abs() > HALF || w.abs() > HALF { "grass" } else if g < 0.25 { "grass" } else if g < 0.4 { "gravel" } else { "setts" });
        for v in top + 1..top + 22 { s.air(u, v, w); } } }
    // Le rempart, à demi écroulé ; une porte sur chaque côté
    for k in -HALF..=HALF { for (u, w) in [(k, -HALF), (k, HALF), (-HALF, k), (HALF, k)] { if k.abs() <= 3 { continue; } let hgt = 2 + (s.h(u, w, 3) * 5.0) as i32; for v in top + 1..=top + hgt { s.n(u, v, w, "ashlar"); } } }
    for (u, w) in [(-4, -HALF), (4, -HALF)] { for v in top + 1..=top + 9 { s.n(u, v, w, "marble"); } s.n(u, top + 10, w, "crystal_white"); }
    // L'avenue : des colonnes de part et d'autre, des statues
    for w in (-HALF + 4..-9).step_by(5) { for u in [-5, 5] { let hgt = 3 + (s.h(u, w, 4) * 4.0) as i32; s.column(u, w, top + 1, top + hgt); } }
    for w in [-20, -12] { s.t(-4, top + 1, w, "statue_base", 1, 0); s.t(-4, top + 2, w, "statue_top", 1, 0); s.t(4, top + 1, w, "statue_base", -1, 0); s.t(4, top + 2, w, "statue_top", -1, 0); }
    // La place : l'obélisque de cristal (le grand mécanisme tourne autour, posé par son rouage)
    for v in top + 1..=top + 12 { s.n(0, v, 0, if v > top + 9 { "crystal_white" } else { "marble" }); } s.n(0, top + 13, 0, "crystal_white_point_up_2");
    for (u, w) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { s.n(u, top + 1, w, "marble"); }
    // Les quartiers : huit maisons en ruine, au nord-ouest et au nord-est
    for (i, (u0, w0)) in [(-25, -25), (-17, -25), (-25, -17), (-17, -17), (10, -25), (18, -25), (10, -17), (18, -17)].iter().enumerate() {
        let (u0, w0) = (*u0, *w0); s.ruin(u0, u0 + 6, w0, w0 + 5, top + 1, 4, if u0 < 0 { 3 } else { 2 }, 10 + i as i32);
        s.n(u0 + 2, top + 1, w0 + 2, if i % 2 == 0 { "bed" } else { "table" }); s.n(u0 + 4, top + 1, w0 + 3, "chest"); }
    // Le temple : une colonnade autour d'une cella, un autel, des degrés
    let (tu0, tu1, tw0, tw1) = (11, 24, -6, 8); for u in (tu0..=tu1).step_by(3) { for w in [tw0, tw1] { s.column(u, w, top + 1, top + 7); } } for w in (tw0..=tw1).step_by(3) { for u in [tu0, tu1] { s.column(u, w, top + 1, top + 7); } }
    s.ruin(14, 21, -3, 5, top + 1, 6, 2, 31); s.n(19, top + 1, 1, "altar"); s.n(19, top + 2, 1, "crystal_white"); for u in tu0..=tu1 { for w in tw0..=tw1 { if s.h(u, w, 33) < 0.5 { s.n(u, top + 8, w, "marble"); } } }
    // La bibliothèque : des murs, des rayonnages, un lutrin ; la chronique est gravée au mur
    s.ruin(LIB.0 - 1, LIB.1 + 1, LIB.2 - 1, LIB.3 + 1, top + 1, 6, 3, 41); for w in (LIB.2..=LIB.3).step_by(3) { for u in LIB.0 + 1..=LIB.1 - 3 { for v in top + 1..=top + 3 { s.n(u, v, w, "bookshelf"); } } }
    for v in top + 2..=top + 4 { s.t(LIB.0 - 1, v, 1, "wall_relief", -1, 0); }
    // Les ateliers : des enclumes, des fourneaux, de grandes chaînes, des engrenages
    s.ruin(-25, -10, 12, 24, top + 1, 5, 3, 51); for (u, w) in [(-22, 15), (-18, 15), (-14, 15)] { s.n(u, top + 1, w, "anvil"); } for (u, w) in [(-22, 21), (-18, 21)] { s.n(u, top + 1, w, "furnace"); } for v in top + 1..=top + 4 { s.n(-13, v, 21, "great_chain"); }
    // Le palais : de hauts murs, quatre tours, la salle du trône et le trône
    let (pu0, pu1, pw0, pw1) = (THRONE.0 - 1, THRONE.1 + 1, THRONE.2 - 1, THRONE.3 + 1);
    for u in pu0..=pu1 { for w in pw0..=pw1 { let edge = u == pu0 || u == pu1 || w == pw0 || w == pw1; let door = w == pw0 && u.abs() <= 1;
        if edge { for v in top + 1..=top + 10 { if door && v <= top + 4 { continue; } let st = s.stone(u, v, w); s.n(u, v, w, st); } } else { s.n(u, top, w, "marble"); } } }
    for (u, w) in [(pu0, pw0), (pu1, pw0), (pu0, pw1), (pu1, pw1)] { for du in -1..=1 { for dw in -1..=1 { for v in top + 1..=top + 15 { s.n(u + du, v, w + dw, "marble"); } } } s.n(u, top + 16, w, "crystal_white_point_up_2"); }
    for u in -1..=1 { for v in top + 1..=top + 3 { s.n(u, v, THRONE.3, "brass"); } } s.t(0, top + 1, THRONE.3 - 1, "throne", 0, 1);
    for w in [17, 21] { for u in [-4, 4] { s.column(u, w, top + 1, top + 8); } } s.n(0, top + 9, 20, "chandelier");
    // L'escalier de la place, vers le sud, jusqu'au palier sous la place
    for k in 0..DEPTH { let w = 3 + k; let st = DEPTH - 1 - k;
        for u in -1..=1 { for v in st - 3..st { s.wall(u, v, w); } s.t(u, st, w, "marble_stairs", 0, -1); let open = if k <= 1 { top + 4 } else { st + 3 }; for v in st + 1..=open { s.air(u, v, w); } if k > 1 { s.wall(u, st + 4, w); } }
        for u in [-2, 2] { for v in st - 1..=(st + 4).min(top) { s.wall(u, v, w); } } }
    s.room((-1, 1, 13, 15, 1, 3));
    // U1 — la galerie d'énergie (la salle du contrepoids est creusée avant : ses murs ne doivent pas couvrir le réceptacle)
    s.room(U2); s.room(U1); for (u, w) in [(-3, 21), (4, 21), (4, 25)] { s.column(u, w, 1, U1.5); }
    s.n(LAMP[0], LAMP[1], LAMP[2], "crystal_white"); for (q, f) in MIRRORS { let n = match f { 1 => "sun_mirror@1", 2 => "sun_mirror@2", 3 => "sun_mirror@3", _ => "sun_mirror" }; s.n(q[0], q[1], q[2], n); }
    s.t(EYE[0], EYE[1], EYE[2], "sun_receptor", 1, 0); s.bars(&U1_GATE, true);
    // U2 — le contrepoids : la salle, le puits jusqu'à la salle de la Sentinelle, la plate-forme en bas, la dalle
    let (su0, su1, sw0, sw1) = SHAFT; for u in su0..=su1 { for w in sw0..=sw1 { for v in LIFT_LOW..=0 { s.air(u, v, w); } s.n(u, LIFT_LOW, w, "polished_stone"); } }
    for u in su0 - 1..=su1 + 1 { for w in sw0 - 1..=sw1 + 1 { if u >= su0 && u <= su1 && w >= sw0 && w <= sw1 { continue; } for v in -1..=0 { s.n(u, v, w, "ashlar"); } } }
    s.n(LIFT_PLATE[0], LIFT_PLATE[1], LIFT_PLATE[2], "pressure_plate"); s.n(12, 3, 26, "glow_jar");
    // U3 — la salle de la Sentinelle (le puits y débouche par le plafond) ; le portail ; la grande porte de l'ouest
    s.room(U3); for u in su0..=su1 { for w in sw0..=sw1 { for v in U3.5 + 1..=-1 { s.air(u, v, w); } s.n(u, LIFT_LOW, w, "polished_stone"); } }
    for (u, w) in [(4, 8), (22, 8), (4, 26), (22, 26)] { s.column(u, w, U3.4, U3.5); } s.n(PORTAL[0], PORTAL[1], PORTAL[2], "crystal_blue");
    s.room((-2, -1, 14, 16, -9, -7)); s.solid(-1, -1, 14, 16, -9, -7, "brass");
    // O1 — le seuil originel : le levier pris dans la glace, le brasero, la grille du puits
    s.room(O1); s.t(O1_LEVER[0], O1_LEVER[1], O1_LEVER[2], "lever", -1, 0); for q in o1_ice() { s.n(q[0], q[1], q[2], "ice"); } s.n(O1_FIRE[0], O1_FIRE[1], O1_FIRE[2], "campfire_out");
    s.room((-15, -15, 19, 19, -9, -8)); s.bars(&O1_GATE, true);
    // le puits à échelles, du seuil au pont des origines
    // O2 — le pont des origines : le gouffre, le bloc et la dalle au sud
    s.room(O2); s.room((-17, -17, 19, 19, -19, -18));
    let (wu, ww) = WELL; s.solid(wu - 1, wu + 1, ww + 1, ww + 1, -20, -7, "ashlar"); s.n(wu, -20, ww, "ashlar"); for v in -19..=-8 { s.t(wu, v, ww, "ladder", 0, 1); }
    for u in O2.0..=O2.1 { for w in O2_PIT.0..=O2_PIT.1 { for v in -28..=-20 { s.air(u, v, w); } s.n(u, -29, w, "obsidian"); } }
    s.n(O2_PLATE[0], O2_PLATE[1], O2_PLATE[2], "pressure_plate"); s.n(O2_BLOCK[0], O2_BLOCK[1], O2_BLOCK[2], "push_block");
    // O3 — la salle des gardiens
    s.room((-17, -17, 7, 8, -19, -18)); s.room(O3); s.room((-2, -1, 6, 7, -19, -18));
    // O4 — la salle de Vaelkar : un sol de marbre noir et blanc, qui s'effondrera
    s.room(O5); s.room(O4); let (fu0, fu1, fw0, fw1) = FLOOR; for u in O4.0..=O4.1 { for w in O4.2..=O4.3 { let fl = u >= fu0 && u <= fu1 && w >= fw0 && w <= fw1; s.n(u, -20, w, if fl || (u + w).rem_euclid(2) == 0 { "marble" } else { "obsidian" }); if fl { s.n(u, -21, w, "marble"); } } } for (u, w) in [(3, 5), (23, 5), (3, 25), (23, 25)] { s.column(u, w, O4.4, O4.5); }
    // O5 — le cœur du monde : un bassin sous le sol effondré, le cœur au fond, le portail du retour
    for u in fu0..=fu1 { for w in fw0..=fw1 { s.n(u, -32, w, "obsidian"); s.n(u, -31, w, "water"); s.n(u, -30, w, "water"); } }
    for u in fu0 - 1..=fu1 + 1 { for w in fw0 - 1..=fw1 + 1 { if u < fu0 || u > fu1 || w < fw0 || w > fw1 { for v in -32..=-31 { s.n(u, v, w, "obsidian"); } } } }
    for du in -2..=2 { for dw in -1..=1 { s.n(HEART[0] + du, -30, HEART[2] + dw, "obsidian"); } } s.n(HEART[0], -29, HEART[2], "crystal_violet"); s.n(HEART[0], -28, HEART[2], "crystal_violet_point_up_2");
    s.n(PORTAL2[0], PORTAL2[1], PORTAL2[2], "crystal_blue");
}

pub fn at(o: [i32; 3], q: [i32; 3]) -> [i32; 3] { [o[0] + q[0], o[1] - DEPTH + q[1], o[2] + q[2]] }
pub fn zone(o: [i32; 3], r: Room) -> ([i32; 3], [i32; 3]) { (at(o, [r.0, r.4, r.2]), at(o, [r.1, r.5, r.3])) }
pub fn span(o: [i32; 3]) -> ([i32; 3], [i32; 3]) { (at(o, [SPAN.0[0], UNDER.0[1], SPAN.1[0]]), at(o, [SPAN.0[1], DEPTH + 22, SPAN.1[1]])) }
pub fn essentials(o: [i32; 3]) -> Vec<[i32; 3]> { let mut v: Vec<[i32; 3]> = MIRRORS.iter().map(|m| at(o, m.0)).collect(); v.extend([at(o, LAMP), at(o, EYE), at(o, LIFT_PLATE), at(o, O1_LEVER), at(o, O1_FIRE), at(o, O2_PLATE), at(o, PORTAL), at(o, PORTAL2)]); v }
/// Où se tient Vaelkar dans la salle du trône (au-dessus du sol).
pub fn throne(o: [i32; 3]) -> [f64; 3] { let c = at(o, THRONE_AT); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] }
pub fn carve_plan(o: [i32; 3]) -> std::collections::BTreeMap<(i32, i32, i32), i32> { let mut p = Plan::new(); carve(&mut p, o); p.m }

pub fn mechs(o: [i32; 3]) -> Mech {
    let at = |q: [i32; 3]| at(o, q);
    let iron = by_name("iron_bars").unwrap_or(0); let iron_z = variant(iron, facing_of(1.0, 0.0), false, false, false);
    let gate = |l: &[[i32; 3]], b: Id| -> Vec<([i32; 3], Id)> { l.iter().map(|q| (at(*q), b)).collect() };
    let name = |n: &str| format!("{TAG}{n}"); let mut m = Mech::default();
    let pf = |u: f64, v: f64, w: f64| [o[0] as f64 + u + 0.5, (o[1] - DEPTH) as f64 + v, o[2] as f64 + w + 0.5];
    // Le grand mécanisme : huit bras de cuivre qui tournent autour de l'obélisque (un cran toutes les 1,5 s)
    let copper = by_name("brass_dark").or_else(|| by_name("brass")).unwrap_or(1);
    let draw: Vec<Vec<([i32; 3], Id)>> = (0..8).map(|k| { let a = k as f64 * std::f64::consts::TAU / 16.0; (0..2).flat_map(|j| { let b = a + j as f64 * std::f64::consts::PI; (2..=6).map(move |r| (at([(b.sin() * r as f64).round() as i32, DEPTH + 7, (b.cos() * r as f64).round() as i32]), copper)) }).collect() }).collect();
    m.dials.push(Dial { name: name("anneau"), n: 8, draw, auto: 1.5, ..Default::default() });
    // Les automates de la place
    let (a, b) = (at([-PLAZA.2, DEPTH + 1, -PLAZA.2]), at([PLAZA.2, DEPTH + 5, PLAZA.2]));
    m.arenas.push(Arena { name: name("automates"), min: a, max: b, waves: vec![vec![("automate_ancien".into(), pf(-5.0, DEPTH as f64 + 1.0, -5.0)), ("automate_ancien".into(), pf(5.0, DEPTH as f64 + 1.0, -5.0))], vec![("automate_ancien".into(), pf(-5.0, DEPTH as f64 + 1.0, 5.0)), ("automate_ancien".into(), pf(5.0, DEPTH as f64 + 1.0, 5.0)), ("golem".into(), pf(0.0, DEPTH as f64 + 1.0, -6.0))]], ..Default::default() });
    // U1 — l'énergie
    m.beams.push(Beam { src: at(LAMP), dir: (1, 0), day: false, cells: Vec::new(), lit: Vec::new(), t: 0.0 });
    m.wires.push(Wire { name: name("energie"), inputs: vec![at(EYE)], latch: true, doors: gate(&U1_GATE, iron_z), ..Default::default() });
    // U2 — le contrepoids : la plate-forme monte tant qu'on presse la dalle, et redescend sinon
    let stone = by_name("polished_stone").unwrap_or(1); let (su0, su1, sw0, sw1) = SHAFT; let cols: Vec<[i32; 2]> = (su0..=su1).flat_map(|u| (sw0..=sw1).map(move |w| [u, w])).map(|c| { let a = at([c[0], 0, c[1]]); [a[0], a[2]] }).collect();
    let low = at([0, LIFT_LOW, 0])[1]; m.lifts.push(Lift { cols, base: low, per: LIFT_HIGH - LIFT_LOW, max: 1, plates: vec![at(LIFT_PLATE)], lock: String::new(), block: stone, fill: 0, level: low, t: 0.0 });
    // U3 — la Sentinelle ; le portail vers la place ; la grande porte de l'ouest (ouverte au chapitre VII)
    let (a, b) = zone(o, U3); m.guards.push(Guard { min: a, max: b, species: BOSS.into(), at: pf(BOSS_AT[0], BOSS_AT[1], BOSS_AT[2]), doors: Vec::new(), state: 0 });
    m.portals.push(Portal { name: name("portail"), pad: at(PORTAL), to: vec![pf(0.0, DEPTH as f64 + 1.0, -4.0)], dial: String::new(), locked: vec![String::new()], t: 0.0 });
    let gold = by_name("brass").unwrap_or(1); m.wires.push(Wire { name: name("origine"), needs: vec![name("porte")], latch: true, doors: gate(&GREAT_DOOR, gold), ..Default::default() });
    // O1 — la glace et le feu
    m.thaws.push(Thaw { name: name("degel"), fire: at(O1_FIRE), ice: o1_ice().into_iter().map(at).collect(), need: 6.0, t: 0.0, done: false });
    m.wires.push(Wire { name: name("o1"), inputs: vec![at(O1_LEVER)], latch: true, doors: gate(&O1_GATE, iron_z), ..Default::default() });
    // O2 — la croissance : un pont de ronces au-dessus du gouffre, tant que la dalle de sève est pressée
    m.wires.push(Wire { name: name("seve"), inputs: vec![at(O2_PLATE)], ..Default::default() });
    let thorn = by_name("oak_log").unwrap_or(1); let cells: Vec<i32> = (O2_PIT.0..=O2_PIT.1).rev().collect();
    let draw: Vec<Vec<([i32; 3], Id)>> = (0..=cells.len()).map(|k| cells[..k].iter().flat_map(|w| O2_BRIDGE.iter().map(move |u| (at([*u, -20, *w]), thorn))).collect()).collect();
    m.dials.push(Dial { name: name("pont"), n: draw.len() as u8, draw, auto: 0.4, grow: name("seve"), ..Default::default() });
    let (a, b) = zone(o, O2); m.homes.push(Home { min: a, max: b, homes: vec![at(O2_BLOCK)], keep: String::new() });
    // O3 — les gardiens
    let (a, b) = zone(o, O3);
    m.arenas.push(Arena { name: name("gardiens"), min: a, max: b, waves: vec![vec![("automate_ancien".into(), pf(-12.0, -19.0, 4.0)), ("automate_ancien".into(), pf(-6.0, -19.0, 10.0))], vec![("echo_neant".into(), pf(-9.0, -19.0, 7.0)), ("automate_ancien".into(), pf(-14.0, -19.0, 10.0))]], ..Default::default() });
    // O4 — Vaelkar ; vaincu, le sol s'effondre (la chute) ; O5 — la manifestation du Néant ; le portail du retour
    let (a, b) = zone(o, O4); m.guards.push(Guard { min: a, max: b, species: VAELKAR.into(), at: pf(VAELKAR_AT[0], VAELKAR_AT[1], VAELKAR_AT[2]), doors: Vec::new(), state: 0 });
    let marble = by_name("marble").unwrap_or(1); let (fu0, fu1, fw0, fw1) = FLOOR; let floor: Vec<([i32; 3], Id)> = (fu0..=fu1).flat_map(|u| (fw0..=fw1).flat_map(move |w| [[u, -20, w], [u, -21, w]])).map(|q| (at(q), marble)).collect();
    m.wires.push(Wire { name: name("chute"), needs: vec![name("effondrement")], latch: true, doors: floor, ..Default::default() });
    let (a, b) = zone(o, O5); m.guards.push(Guard { min: [a[0], a[1] - 3, a[2]], max: b, species: NEANT.into(), at: pf(NEANT_AT[0], NEANT_AT[1], NEANT_AT[2]), doors: Vec::new(), state: 0 });
    m.portals.push(Portal { name: name("retour"), pad: at(PORTAL2), to: vec![pf(0.0, DEPTH as f64 + 1.0, -4.0)], dial: String::new(), locked: vec![String::new()], t: 0.0 });
    m.seals.push(Seal { min: at(UNDER.0), max: at(UNDER.1), until: String::new() });
    for (r, t) in [(LIB, "La bibliothèque de la capitale. Gravée au mur, la chronique des derniers jours : « Le gardien de l'Éther a ouvert la porte. Ce qui est entré n'avait pas de forme. Nous descendrons avec lui. Que nos enfants nous oublient. »"),
        (THRONE, "La salle du trône. Il n'y a pas de roi. Il y a quelqu'un qui attend."),
        (U1, "La galerie d'énergie. Une lampe d'Éther dans le mur, des miroirs sur leur pied, un réceptacle de cristal : la grille de l'est ne s'ouvre qu'à la lumière."),
        (U2, "Un puits, une plate-forme tout au fond, une dalle au bord. Les Aethériens descendaient par leur propre poids."),
        (U3, "Une salle immense. Au fond, une armure d'or et de lumière se redresse : la Sentinelle."),
        (O1, "Le seuil originel. Un levier pris dans la glace, un brasero éteint : le feu, encore."),
        (O2, "Un gouffre, une dalle gravée d'une feuille, un bloc de pierre : la sève, encore."),
        (O3, "Les gardiens des origines se lèvent."),
        (O4, "Vaelkar vous attend au milieu de la salle. Il ne se cache plus."),
        (O5, "Le cœur du monde. Le Néant se lève de l'eau noire.")] {
        let (a, b) = zone(o, r); m.hints.push(Hint { min: a, max: b, text: t.into(), shown: false, xp: 0.0 }); }
    m
}

impl Session {
    pub fn build_capital(&mut self, o: [i32; 3]) {
        let mut p = Plan::new(); carve(&mut p, o);
        let e: Vec<(i32, i32, i32, Id)> = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| (x, y, z, if b < 0 { 0 } else { b as Id })).collect();
        self.world.edit_many(&e);
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs(o)); } self.dirty = true;
    }
    pub fn capital_loaded(&self, o: [i32; 3]) -> bool {
        let (su, sw) = SPAN; [(su[0], sw[0]), (su[1], sw[0]), (su[0], sw[1]), (su[1], sw[1]), (0, 0)].iter().all(|(u, w)| crate::player::Voxels::get(&self.world, o[0] + u, o[1], o[2] + w).is_some())
    }
}
