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
use crate::player::Voxels;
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
pub struct Built { pub layout: Layout, pub o: [i32; 3], pub cells: Vec<([i32; 3], Id)>, pub mech: Mech, pub sol: Vec<Vec<Act>>,
    /** la chambre de confinement : les cristaux des trois cuves intactes, le levier qui vide chacune, le levier du champ de
    confinement, le centre de la chambre (les runes du sol, où le champ saisit le sujet zéro) */
    pub cuves: Vec<[i32; 3]>, pub cuve_levers: Vec<[i32; 3]>, pub decharge: [i32; 3], pub centre: [f64; 3] }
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
        let (mut cuves, mut cuve_levers, mut decharge, mut centre) = (Vec::new(), Vec::new(), [0; 3], [0.0; 3]);
        if let Some(g) = l.rooms.iter().find(|r| r.kind == Kind::Gardien) { let wa = |l3: [i32; 3]| { let q = g.at(l3); (o[0] + q[0], o[1] - crate::sanctuaire::DEPTH + q[1], o[2] + q[2]) };
            for (i, (u, w)) in [(-4, -4), (4, -4), (-4, 4), (4, 4)].into_iter().enumerate() {
                for v in 1..=3 { let (x, y, z) = wa([u, v, w]); if p.m.get(&(x, y, z)) != Some(&-1) { continue; }
                    if i == 3 { if v == 1 { p.n(x, y, z, "crystal_violet"); } else if v == 3 { p.n(x, y, z, "aether_glass"); } } else { p.n(x, y, z, if v == 2 { "crystal_violet" } else { "aether_glass" }); if v == 2 { cuves.push([x, y, z]); } } }
                // à côté de chaque cuve intacte, contre le mur, le levier qui la vide
                if i < 3 { let (x, y, z) = wa([u.signum() * 5, 1, w - w.signum()]); if p.m.get(&(x, y, z)) == Some(&-1) { let d = g.at([u.signum(), 0, 0]); p.turn(x, y, z, "lever", d[0], d[2]); cuve_levers.push([x, y, z]); } } }
            // au sol, au centre, les runes du champ de confinement ; son levier, contre le mur qui n'est ni l'entrée ni la sortie
            for u in -1..=1 { for w in -1..=1 { let (x, y, z) = wa([u, 0, w]); p.n(x, y, z, "aether_rune"); } }
            let ex = g.exit.map(|d| spin_xz(d.0, d.1, (4 - g.q) % 4)); let side = [(1, 0), (-1, 0), (0, 1)].into_iter().find(|d| Some(*d) != ex).unwrap();
            let (x, y, z) = wa([side.0 * 5, 1, side.1 * 5]); let d = g.at([side.0, 0, side.1]); p.turn(x, y, z, "lever", d[0], d[2]); decharge = [x, y, z];
            let (cx2, cy2, cz2) = wa([0, 1, 0]); centre = [cx2 as f64 + 0.5, cy2 as f64, cz2 as f64 + 0.5]; }
        // le sceau : la pierre du laboratoire ne se creuse pas (on ne contourne pas les épreuves) ; seule la surface reste libre
        for s in mech.seals.iter_mut() { s.max[1] = s.max[1].min(o[1] - 3); }
        let cells = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| ([x - c[0], y, z - c[1]], if b < 0 { 0 } else { retheme(b as Id, x, y, z) })).collect();
        Built { layout: l, o, cells, mech, sol, cuves, cuve_levers, decharge, centre }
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

/// Le combat de Prototype Zéro, au-delà de celui d'un gardien ordinaire (non enregistré : il recommence avec le combat).
#[derive(Clone, Debug, Default)]
pub struct Pz { /** la phase atteinte (1 à 3) */ pub phase: u8, /** avant la prochaine ruée */ t: f64, /** l'onde de choc qui se prépare (s) ; avant la prochaine */ pub wind: f64, wave_cd: f64,
    /** le champ de confinement se recharge (s) ; le sujet zéro y est encore pris (s) */ pub cd: f64, pub stun: f64, /** les renforts déjà appelés */ adds: u8 }
/// La régénération par cuve intacte (PV/s), le rayon du champ de confinement, l'onde de choc (portée, dégâts).
pub const REGEN: f64 = 3.0; pub const CHAMP: f64 = 3.5; pub const ONDE: (f64, f64) = (5.0, 9.0);

impl crate::session::Session {
    /// Les cuves encore pleines (leur cristal en place).
    pub fn cuves_pleines(&self) -> usize { let c = by_name("crystal_violet"); plan().cuves.iter().filter(|q| self.world.get(q[0], q[1], q[2]) == c).count() }
    /// Chaque image, dans le laboratoire : les leviers des cuves, le champ de confinement, et les trois phases du sujet zéro.
    /// 1. il charge, frappe, et se jette de côté sans prévenir ; 2. il se régénère aux cristaux des cuves (les leviers les
    /// vident) ; 3. il mute : il frappe le sol (une onde de choc qu'on fuit ou qu'on évite d'une roulade) et appelle des bêtes.
    /// Le champ de confinement le saisit s'il est sur les runes du centre : il chancelle, et perd une part de sa vie.
    pub fn origines_tick(&mut self, dt: f64) {
        let b = plan(); let me = self.player.p; if (me[0] - b.centre[0]).hypot(me[2] - b.centre[2]) > 40.0 { return; }
        let crys = by_name("crystal_violet");
        let is_on = |s: &Self, q: [i32; 3]| s.world.get(q[0], q[1], q[2]).is_some_and(|x| BLOCKS[x as usize].name.split('@').next() == Some("lever_on"));
        // un levier abaissé vide sa cuve : le cristal s'éteint (pour de bon)
        for (k, q) in b.cuve_levers.iter().enumerate() { if is_on(self, *q) { let c = b.cuves[k]; if self.world.get(c[0], c[1], c[2]) == crys { self.world.edit(c[0], c[1], c[2], 0); self.notes.push("La cuve se vide dans un sifflement : son cristal s'éteint.".into()); self.dirty = true; } } }
        let sp = crate::hostile::species(BOSS); let boss = self.horde.foes.iter().position(|f| Some(f.sp) == sp && f.dead == 0.0);
        self.aeth.pz.cd = (self.aeth.pz.cd - dt).max(0.0);
        // le champ de confinement : un levier qui se relève de lui-même, et se recharge
        if is_on(self, b.decharge) && self.aeth.pz.cd <= 0.0 {
            let q = b.decharge; let face = self.world.get(q[0], q[1], q[2]).map(|x| BLOCKS[x as usize].name.split('@').nth(1).unwrap_or("").to_string()).unwrap_or_default();
            if let Some(nid) = by_name(&if face.is_empty() { "lever".to_string() } else { format!("lever@{face}") }) { self.world.edit(q[0], q[1], q[2], nid); }
            self.aeth.pz.cd = 10.0;
            match boss { Some(i) if (self.horde.foes[i].p[0] - b.centre[0]).hypot(self.horde.foes[i].p[2] - b.centre[2]) < CHAMP => { let f = &mut self.horde.foes[i]; f.hp = (f.hp - 0.12 * f.max).max(1.0); f.lunge = 0.0; self.aeth.pz.stun = 3.5;
                    self.notes.push("Le champ de confinement saisit Prototype Zéro : il chancelle !".into()); }
                Some(_) => self.notes.push("Le champ claque dans le vide : attirez d'abord le sujet zéro sur les runes du centre.".into()),
                None => self.notes.push("Le champ de confinement crépite, puis s'éteint.".into()) }
        }
        let Some(i) = boss else { if self.aeth.pz.phase != 0 { self.aeth.pz = Pz::default(); } return; };
        let (hp, max) = (self.horde.foes[i].hp, self.horde.foes[i].max); let frac = hp / max.max(1.0); let phase = if frac > 0.66 { 1 } else if frac > 0.33 { 2 } else { 3 };
        if phase > self.aeth.pz.phase {
            self.notes.push(match phase { 1 => "Prototype Zéro charge ! Il se jette de côté sans prévenir : roulez pour l'esquiver.", 2 => "Les cristaux des cuves s'illuminent : il s'y régénère ! Les leviers près des cuves les vident.",
                _ => "Prototype Zéro mute : des pointes de cristal lui percent le dos. Il frappe le sol, et appelle ses semblables !" }.into());
            if phase == 3 { self.horde.foes[i].speed *= 1.25; self.pz_renforts(2); }
            self.aeth.pz.phase = phase; self.aeth.pz.t = 2.0; self.aeth.pz.wave_cd = 3.0;
        }
        if self.aeth.pz.phase == 3 && frac < 0.15 && self.aeth.pz.adds < 3 { self.pz_renforts(1); }
        // pris dans le champ : il chancelle, immobile (on le tient à chaque image : la créature, elle, voudrait reprendre le combat)
        self.aeth.pz.stun = (self.aeth.pz.stun - dt).max(0.0);
        let f = &mut self.horde.foes[i]; if self.aeth.pz.stun > 0.0 { f.broken = f.broken.max(self.aeth.pz.stun); f.state = crate::hostile::Ai::Combat; f.lost = 0.0; f.lunge = 0.0; f.wind = 0.0; f.speed = 0.0; }
        let stunned = f.broken > 0.0 || self.aeth.pz.stun > 0.0;
        // ruées imprévisibles (phases 1 et 3)
        self.aeth.pz.t -= dt; if self.aeth.pz.t <= 0.0 { self.aeth.pz.t = 3.0 + hash_float((self.elapsed * 10.0) as i32, 3, 7, 1) * 2.5; if !stunned && self.aeth.pz.phase != 2 { f.lunge = 0.6; } }
        // la régénération aux cuves pleines (phases 2 et 3), sans jamais revenir à la phase d'avant
        let pleines = self.cuves_pleines(); let f = &mut self.horde.foes[i];
        if self.aeth.pz.phase >= 2 && pleines > 0 && !stunned { let cap = if self.aeth.pz.phase == 2 { 0.66 } else { 0.33 } * max; if f.hp < cap { f.hp = (f.hp + REGEN * pleines as f64 * dt).min(cap); } }
        // l'onde de choc (phase 3) : il se cabre, puis frappe le sol
        if self.aeth.pz.phase == 3 && !stunned {
            if self.aeth.pz.wind > 0.0 { self.aeth.pz.wind -= dt; if self.aeth.pz.wind <= 0.0 { let p = self.horde.foes[i].p; let d = (me[0] - p[0]).hypot(me[2] - p[2]);
                    if d < ONDE.0 && (me[1] - p[1]).abs() < 2.5 { self.harm(ONDE.1, "L'onde de choc de Prototype Zéro", true); let k = 9.0 / d.max(0.5); self.player.v[0] += (me[0] - p[0]) * k * 0.3; self.player.v[2] += (me[2] - p[2]) * k * 0.3; self.player.v[1] = self.player.v[1].max(5.0); } } }
            else { self.aeth.pz.wave_cd -= dt; if self.aeth.pz.wave_cd <= 0.0 { self.aeth.pz.wave_cd = 6.0; self.aeth.pz.wind = 0.9; self.notes.push("Prototype Zéro se cabre : éloignez-vous !".into()); } }
        }
    }
    /// Des bêtes corrompues sortent des cuves brisées.
    fn pz_renforts(&mut self, n: u8) {
        let Some(k) = crate::hostile::species("bete_corrompue") else { return }; let c = plan().centre;
        for j in 0..n { let a = (self.aeth.pz.adds + j) as f64 * 2.1; let p = [c[0] + a.cos() * 3.2, c[1], c[2] + a.sin() * 3.2]; let id = self.horde.put(k, p, a, false); self.horde.foes[id].kept = true; }
        self.aeth.pz.adds += n;
    }
}

