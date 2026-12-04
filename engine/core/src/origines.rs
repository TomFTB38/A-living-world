//! Le Laboratoire des Origines (chapitre II, acte II, quêtes 07 et 08) : le premier donjon d'Aethéria, sous les Terres
//! corrompues, derrière la serre. Il reprend la bibliothèque de salles des ruines englouties (`donjons.rs`), dont chaque
//! salle sait se résoudre et se vérifie au solveur de chemins, habillée en laboratoire : marbre noirci, verre, cristaux
//! violets, champignons lumineux. L'île n'a pas l'épaisseur de deux étages : un seul, de sept salles. L'entrée (un grand
//! escalier qui descend du jour), quatre épreuves tirées de la bibliothèque, la chambre de confinement du sujet zéro (le
//! gardien : Prototype Zéro), les archives (le trésor).
//!
//! Le plan est calculé une fois (`plan`) : ses blocs entrent dans le relief d'Aethéria (`cells`, posés par `aetheria::land`),
//! ses mécanismes se branchent quand on approche des Terres (`Session::origines_wake`).
use crate::blocks::{by_name, Id, BLOCKS};
use crate::donjons::{self as dj, Act, Kind, Layout, Room, GRID, PITCH};
use crate::mecanismes::Mech;
use crate::noise::{hash_float, Rng};
use crate::sites::{spin_xz, Plan};
use std::sync::OnceLock;

/// La graine du laboratoire (toujours le même), le gardien, le préfixe de ses mécanismes.
pub const SEED: u32 = 0xA2_07; pub const BOSS: &str = "prototype_zero"; pub const TAG: &str = "orig:";

/// Le plan du laboratoire : un seul étage de sept salles, sur la grille des donjons.
pub fn layout() -> Layout {
    let mut r = Rng::new(SEED);
    let center = |c: (i32, i32)| (-(GRID - 1) * PITCH / 2 + c.0 * PITCH, -(GRID - 1) * PITCH / 2 + c.1 * PITCH);
    let step = |a: (i32, i32), b: (i32, i32)| (b.0 - a.0, b.1 - a.1); let inside = |c: (i32, i32)| c.0 >= 0 && c.0 < GRID && c.1 >= 0 && c.1 < GRID;
    let q_of = |d: (i32, i32)| (0..4u8).find(|&q| spin_xz(0, 1, q) == d).unwrap();
    loop {
        // une marche de sept mailles qui ne se recoupe pas
        let mut p = vec![(r.int(0, GRID - 1), r.int(0, GRID - 1))];
        while p.len() < 7 { let (x, z) = *p.last().unwrap(); let mut nb: Vec<(i32, i32)> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|d| (x + d.0, z + d.1)).filter(|c| inside(*c) && !p.contains(c)).collect();
            if nb.is_empty() { break; } let k = (r.next() * nb.len() as f64) as usize % nb.len(); p.push(nb.swap_remove(k)); }
        if p.len() < 7 { continue; }
        let mut pool: Vec<Kind> = dj::TRIALS.to_vec(); for i in (1..pool.len()).rev() { let j = (r.next() * (i + 1) as f64) as usize % (i + 1); pool.swap(i, j); }
        let mut rooms = Vec::new(); let mut ok = true;
        for (i, &c) in p.iter().enumerate() {
            let d_in = if i == 0 { step(c, p[1]) } else { step(p[i - 1], c) }; let q = q_of(d_in); let exit = p.get(i + 1).map(|n| step(c, *n));
            let local = exit.map(|d| spin_xz(d.0, d.1, (4 - q) % 4));
            let kind = match i { 0 => Kind::Entree, 5 => Kind::Gardien, 6 => Kind::Tresor, _ => match pool.iter().position(|k| local.is_none_or(|l| k.exits().contains(&l))) { Some(k) => pool.remove(k), None => { ok = false; Kind::Leviers } } };
            rooms.push(Room { kind, c: center(c), q, exit, y: 0 });
        }
        if ok { return Layout { rooms, seed: SEED, boss: BOSS }; }
    }
}

/// Le laboratoire posé : le plan, l'origine (dans le monde : le sol au-dessus du centre de la grille), ses blocs (locaux à
/// Aethéria), ses mécanismes, la solution de chaque salle.
pub struct Built { pub layout: Layout, pub o: [i32; 3], pub cells: Vec<([i32; 3], Id)>, pub mech: Mech, pub sol: Vec<Vec<Act>> }
pub fn plan() -> &'static Built {
    static P: OnceLock<Built> = OnceLock::new();
    P.get_or_init(|| {
        let l = layout(); let (cx, cz) = (crate::aetheria::LANDS[0].1[0], crate::aetheria::LANDS[0].1[1]);
        // l'entrée, derrière la serre (côté opposé au pont) : la grille est décalée pour que la salle d'entrée tombe là
        let back = [-crate::aetheria::BRIDGE_DIR[0][0], -crate::aetheria::BRIDGE_DIR[0][1]]; let side = [-back[1], back[0]];
        let e = [cx + side[0] * 50 + back[0] * -50, cz + side[1] * 50 + back[1] * -50];
        let gr = |u: i32, w: i32| crate::aetheria::land_height(0, u as f64 + 0.5, w as f64 + 0.5).unwrap_or(crate::aetheria::L0);
        let ol = [e[0] - l.rooms[0].c.0, gr(e[0], e[1]), e[1] - l.rooms[0].c.1]; let o = crate::aetheria::world(ol); let c = crate::aetheria::DIMS[0].center;
        let mut p = Plan::new(); let ground = |x: i32, z: i32| gr(x - c[0], z - c[1]);
        let (mut mech, sol) = dj::carve(&mut p, o, &l, TAG, &ground);
        // les cuves de la chambre de confinement : des colonnes de verre aux quatre coins, l'une brisée de l'intérieur (celle
        // du sujet zéro), les autres où dort un cristal
        if let Some(g) = l.rooms.iter().find(|r| r.kind == Kind::Gardien) { for (i, (u, w)) in [(-4, -4), (4, -4), (-4, 4), (4, 4)].into_iter().enumerate() {
            for v in 1..=3 { let q = g.at([u, v, w]); let (x, y, z) = (o[0] + q[0], o[1] - crate::sanctuaire::DEPTH + q[1], o[2] + q[2]); if p.m.get(&(x, y, z)) != Some(&-1) { continue; }
                if i == 3 { if v == 1 { p.n(x, y, z, "crystal_violet"); } else if v == 3 { p.n(x, y, z, "aether_glass"); } } else { p.n(x, y, z, if v == 2 { "crystal_violet" } else { "aether_glass" }); } } } }
        // le sceau : la pierre du laboratoire ne se creuse pas (on ne contourne pas les épreuves) ; seule la surface reste libre
        for s in mech.seals.iter_mut() { s.max[1] = s.max[1].min(o[1] - 3); }
        let cells = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| ([x - c[0], y, z - c[1]], if b < 0 { 0 } else { retheme(b as Id, x, y, z) })).collect();
        Built { layout: l, o, cells, mech, sol }
    })
}

/// L'habillage de laboratoire : la pierre des ruines devient marbre noirci et ardoise, la mousse cristal ou basalte ; çà et
/// là, une veine de cristal violet dans les murs. Les formes (marches, demi-blocs) gardent leur forme.
fn retheme(b: Id, x: i32, y: i32, z: i32) -> Id {
    let n = BLOCKS[b as usize].name; let (base, face) = n.split_once('@').map_or((n, ""), |(a, f)| (a, f));
    match base { "funeral_urn" => return by_name("glow_jar").unwrap_or(b), "tomb_foot" | "tomb_head" => return by_name("bookshelf").unwrap_or(b), _ => {} }
    let to = |m: &str| -> Option<&'static str> { Some(match m { "stone_bricks" => "slate", "mossy_stone" | "mossy_stone_bricks" => "basalt", "cobblestone" => "slate", "stone" => "marble_black", "polished_stone" => "aether_marble", "cracked_stone_bricks" => "cracked_wall", _ => return None }) };
    // une matière, avec son suffixe de forme (« stone_bricks_stairs_2 » → « slate_stairs_2 »)
    for m in ["mossy_stone_bricks", "cracked_stone_bricks", "polished_stone", "stone_bricks", "mossy_stone", "cobblestone", "stone"] {
        if let Some(suf) = base.strip_prefix(m) { if !suf.is_empty() && !suf.starts_with('_') { continue; } let Some(t) = to(m) else { continue };
            if suf.is_empty() && matches!(m, "stone_bricks" | "stone") && hash_float(x, y, z, 0x0A1) < 0.05 { return by_name("crystal_violet").unwrap_or(b); }
            let name = if face.is_empty() { format!("{t}{suf}") } else { format!("{t}{suf}@{face}") }; return by_name(&name).unwrap_or(b); } }
    b
}

/// La salle `k` du laboratoire : son emprise (min, max, dans le monde), du sol au plafond.
pub fn room_box(k: usize) -> Option<([i32; 3], [i32; 3])> {
    let b = plan(); let r = b.layout.rooms.get(k)?; let f = b.o[1] - crate::sanctuaire::DEPTH + r.y; let h = r.kind.h();
    let (a, z) = (r.at([-5, 0, -5]), r.at([5, 0, 5])); Some(([b.o[0] + a[0].min(z[0]), f + 1, b.o[2] + a[2].min(z[2])], [b.o[0] + a[0].max(z[0]), f + h, b.o[2] + a[2].max(z[2])]))
}
/// Où l'on se tient en entrant dans la salle `k` (dans le monde).
pub fn spot(k: usize) -> [i32; 3] { let b = plan(); let s = b.layout.rooms[k].spot(); [b.o[0] + s[0], b.o[1] - crate::sanctuaire::DEPTH + s[1], b.o[2] + s[2]] }
/// Le haut du grand escalier, au jour (dans le monde) : la case où l'on se tient, sur le parvis.
pub fn porch() -> [i32; 3] { let b = plan(); let s = b.layout.rooms[0].porch(); [b.o[0] + s[0], b.o[1] - crate::sanctuaire::DEPTH + s[1] + 1, b.o[2] + s[2]] }

impl crate::session::Session {
    /// À l'approche des Terres : les mécanismes du laboratoire se branchent, une fois (ils s'enregistrent ensuite avec la partie).
    pub fn origines_wake(&mut self) { if self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) || self.mech.guards.iter().any(|g| g.species == BOSS) { return; } self.mech.absorb(plan().mech.clone()); self.dirty = true; }
}
