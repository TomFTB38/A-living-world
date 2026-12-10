//! Les profondeurs du Puits d'Éther (Aethéria, acte VI, quête 22), ce qui y bouge : la porte de maintenance (elle s'ouvre
//! quand la quête commence), les boîtiers de circuits du niveau -12 (des fils de mécanisme : un bloc d'Éther sur chaque
//! dalle ; les trois réparés, la grille de l'escalier tombe), les relais de distribution du niveau -28 (le levier, la
//! recharge, les automates qu'elle attire), les tourelles de cristal du niveau -44 (elles tirent sur qui passe dans leur vue ;
//! la Foudre en grille une, le coupe-circuit des archives les éteint toutes), le registre des archives de sécurité, et la
//! sentinelle d'AION qui garde le récepteur (le niveau -64).
//! Le plan est dans `aetheria/profondeurs.rs`.
use crate::aetheria::{profondeurs, world};
use crate::blocks::{by_name, Id, BLOCKS};
use crate::hostile::Ai;
use crate::mecanismes::{Guard, Hint, Home, Mech, Wire};
use crate::player::Voxels;
use crate::session::Session;

pub const TAG: &str = "prof:";
pub const BOSS: &str = "sentinelle_aion";
/// La recharge d'un relais de distribution (s) ; les tourelles : leur portée (blocs), l'intervalle entre deux tirs (s),
/// les dégâts d'un tir, le temps que le tir s'annonce (s).
pub const RECHARGE: f64 = 12.0; pub const TOURELLE: (f64, f64, f64, f64) = (14.0, 2.4, 7.0, 0.6);
const G_N1: u32 = 94_000; const G_RELAIS: u32 = 94_100;

#[derive(Clone, Debug, Default)]
pub struct Puits { /** les automates de la maintenance sont lâchés */ pub n1: bool, /** les relais en recharge (comme ceux des avenues) */ pub charge: [f64; 3],
    /** chaque tourelle : avant son prochain tir (s), son tir annoncé (s), son dernier tir (temps, d'où, où) */ pub tir: Vec<f64>, pub vise: Vec<f64>, pub trait_: Option<(f64, [f64; 3], [f64; 3])> }

fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }
fn nom(b: Option<Id>) -> &'static str { b.map_or("", |b| BLOCKS[b as usize].name) }
fn centre(q: [i32; 3]) -> [f64; 3] { let w = world(q); [w[0] as f64 + 0.5, w[1] as f64 + 0.5, w[2] as f64 + 0.5] }

/// Les mécanismes du niveau -12 et la garde du récepteur (dans le monde).
pub fn mechs() -> Mech {
    let s = profondeurs(); let mut m = Mech::default(); let w = world;
    m.wires.push(Wire { name: format!("{TAG}circuits"), inputs: s.dalles.iter().map(|q| w(*q)).collect(), all: true, latch: true, doors: s.grille1.iter().map(|q| (w(*q), id("iron_bars"))).collect(), ..Default::default() });
    let n = s.niveaux[0]; m.homes.push(Home { min: w(n.0), max: w(n.1), homes: s.blocs.iter().map(|q| w(*q)).collect(), keep: format!("{TAG}circuits") });
    m.hints.push(Hint { min: w(n.0), max: w(n.1), text: "Une plaque rivée au mur : « Niveau -12 · Maintenance ». Trois boîtiers de circuits ont sauté ; devant chacun, une dalle de contact attend un bloc d'Éther.".into(), shown: false, xp: 0.0 });
    let n = s.niveaux[1]; m.hints.push(Hint { min: w(n.0), max: w(n.1), text: "« Niveau -28 · Distribution ». Trois relais de distribution, éteints, violets comme la gemme.".into(), shown: false, xp: 0.0 });
    let n = s.niveaux[2]; m.hints.push(Hint { min: w(n.0), max: w(n.1), text: "« Niveau -44 · Noyau d'AION · Accès réservé ». Des tourelles de cristal pivotent vers vous. Les archives de sécurité sont à l'ouest ; la porte du noyau, à l'est, est scellée.".into(), shown: false, xp: 0.0 });
    let n = s.niveaux[3]; m.guards.push(Guard { min: w(n.0), max: w(n.1), species: BOSS.into(), at: centre(s.sentinelle), doors: Vec::new(), state: 0 });
    m.hints.push(Hint { min: w(n.0), max: w(n.1), text: "« Niveau -64 · Récepteur principal ». Derrière le verre, la colonne de lumière ne monte plus : elle palpite, violette.".into(), shown: false, xp: 0.0 });
    m
}

impl Session {
    /// Près des profondeurs (sous la place du Puits) ?
    fn pres_des_profondeurs(&self) -> bool { let c = world([crate::aetheria::PLAZA[0] - 30, 0, crate::aetheria::PLAZA[1] - 15]); self.in_aetheria() && (self.player.p[0] - c[0] as f64).hypot(self.player.p[2] - c[2] as f64) < 110.0 }
    pub(crate) fn lacher_ici(&mut self, autour: [f64; 3], n: usize, r: f64, g: u32) {
        let Some(sp) = crate::hostile::species(crate::crise::ESPECE) else { return };
        for j in 0..n { let a = j as f64 / n as f64 * std::f64::consts::TAU + self.horde.roll() * 0.6; let (mut x, mut z) = (autour[0] + a.cos() * r, autour[2] + a.sin() * r);
            // une case libre (on est sous terre : on ne se fie qu'aux blocs)
            for k in 0..8 { let (xx, zz) = (x.floor() as i32, z.floor() as i32); let y = autour[1].floor() as i32; if self.world.get(xx, y, zz) == Some(0) && self.world.get(xx, y + 1, zz) == Some(0) { break; } let t = 1.0 - k as f64 / 8.0; x = autour[0] + a.cos() * r * t; z = autour[2] + a.sin() * r * t; }
            let i = self.horde.put(sp, [x, autour[1], z], a + std::f64::consts::PI, false); let f = &mut self.horde.foes[i]; f.group = g; f.kept = true; f.state = Ai::Poursuite; f.seen = Some(self.player.p); f.alert = 1.0; }
    }
    pub(crate) fn vivants_g(&self, g: u32) -> usize { self.horde.foes.iter().filter(|f| f.group == g && f.dead == 0.0).count() }
    /// Chaque image, dans Aethéria.
    pub fn puits_tick(&mut self, dt: f64) {
        let q = self.quest_state("a2_22"); let ouvert = q.active() || q == crate::recit::St::Terminee; if !ouvert || !self.pres_des_profondeurs() { return; }
        let s = profondeurs(); let me = self.player.p;
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs()); self.dirty = true; }
        // la porte de maintenance
        let p0 = world(s.porte[0]); if nom(self.world.get(p0[0], p0[1], p0[2])) == "aether_alloy_lattice" {
            let e: Vec<(i32, i32, i32, Id)> = s.porte.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&e); self.dirty = true;
            self.notes.push("La porte de maintenance, dans le mur nord de la fosse du Puits, s'est déverrouillée : Naelia l'a ouverte de loin.".into()); }
        let dans = |k: usize| { let n = s.niveaux[k]; let (a, b) = (world(n.0), world(n.1)); (0..3).all(|i| me[i] >= a[i] as f64 - 1.0 && me[i] <= b[i] as f64 + 2.0) };
        // -12 : les automates de maintenance ; les circuits
        if dans(0) && !self.aeth.puits.n1 { self.aeth.puits.n1 = true; let c = centre([(s.niveaux[0].0[0] + s.niveaux[0].1[0]) / 2, s.niveaux[0].0[1], (s.niveaux[0].0[2] + s.niveaux[0].1[2]) / 2]); self.lacher_ici([c[0], c[1] - 0.5, c[2]], 4, 9.0, G_N1); }
        if !self.flag("aeth_circuits") && self.mech.is_on_pub(&format!("{TAG}circuits")) { self.camp.flags.insert("aeth_circuits".into()); self.dirty = true; self.sound.pickup();
            self.notes.push("Les trois boîtiers grésillent, puis se rallument. À l'ouest, la grille de l'escalier s'escamote : le niveau -28 vous attend.".into()); }
        // -28 : les relais de distribution
        if self.flag("aeth_circuits") && !self.flag("aeth_relais_prof") {
            for k in 0..3 { if self.flag(&format!("aeth_relais_prof{}", k + 1)) { continue; } let l = world(s.leviers[k]); let cf = centre(s.relais[k]);
                let on = nom(self.world.get(l[0], l[1], l[2])).starts_with("lever_on");
                if on && self.aeth.puits.charge[k] == 0.0 { self.aeth.puits.charge[k] = RECHARGE; self.lacher_ici([cf[0], cf[1] - 2.5, cf[2]], 2, 6.0, G_RELAIS + k as u32); self.notes.push("Le relais de distribution se recharge (douze secondes)... et des automates accourent.".into()); }
                if self.aeth.puits.charge[k] > 0.0 { self.aeth.puits.charge[k] -= dt; if self.aeth.puits.charge[k] <= 0.0 { self.aeth.puits.charge[k] = -1.0; } }
                if self.aeth.puits.charge[k] < 0.0 && self.vivants_g(G_RELAIS + k as u32) == 0 { self.aeth.puits.charge[k] = 0.0; self.camp.flags.insert(format!("aeth_relais_prof{}", k + 1));
                    let c = world(s.relais[k]); self.world.edit(c[0], c[1], c[2], id("crystal_blue")); self.dirty = true; self.sound.pickup(); let n = (1..=3).filter(|j| self.flag(&format!("aeth_relais_prof{j}"))).count();
                    self.notes.push(format!("Le relais de distribution se rallume ({n}/3).")); if n == 3 { self.camp.flags.insert("aeth_relais_prof".into());
                        let e: Vec<(i32, i32, i32, Id)> = s.grille2.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&e);
                        self.notes.push("L'Éther circule de nouveau dans les conduits ; au sud, la grille du niveau -44 s'est levée.".into()); } } } }
        // -44 : les tourelles ; le coupe-circuit ; le registre des archives
        if self.aeth.puits.tir.len() != s.tourelles.len() { self.aeth.puits.tir = vec![1.0; s.tourelles.len()]; self.aeth.puits.vise = vec![0.0; s.tourelles.len()]; }
        let coupe = world(s.coupe); let coupe_on = nom(self.world.get(coupe[0], coupe[1], coupe[2])).starts_with("lever_on");
        if coupe_on && !self.flag("aeth_tourelles_coupees") { self.camp.flags.insert("aeth_tourelles_coupees".into()); self.dirty = true;
            let e: Vec<(i32, i32, i32, Id)> = s.tourelles.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], id("crystal_blue_point_up_2")) }).collect(); self.world.edit_many(&e);
            self.notes.push("Clac. Le coupe-circuit retombe : dans la salle, les tourelles de cristal s'éteignent l'une après l'autre.".into()); }
        if let Some((t, _, _)) = self.aeth.puits.trait_ { if self.elapsed - t > 0.25 { self.aeth.puits.trait_ = None; } }
        if dans(2) && !self.flag("aeth_tourelles_coupees") && self.dead.is_none() { let eye = [me[0], me[1] + 1.4, me[2]];
            for k in 0..s.tourelles.len() { let c = world(s.tourelles[k]); if nom(self.world.get(c[0], c[1], c[2])) != "crystal_violet" { continue; } let o = centre(s.tourelles[k]);
                // la Foudre la grille
                if let Some((_, e, t)) = self.aeth.pouvoirs.eclair { if t > 0.25 && ((e[0] - o[0]).powi(2) + (e[1] - o[1]).powi(2) + (e[2] - o[2]).powi(2)).sqrt() < 1.4 {
                    self.world.edit(c[0], c[1], c[2], id("crystal_blue_point_up_2")); self.dirty = true; self.notes.push("La Foudre frappe la tourelle : son cristal éclate.".into()); continue; } }
                let d = ((eye[0] - o[0]).powi(2) + (eye[1] - o[1]).powi(2) + (eye[2] - o[2]).powi(2)).sqrt(); let vue = d < TOURELLE.0 && self.vue_libre(o, eye);
                if self.aeth.puits.vise[k] > 0.0 { self.aeth.puits.vise[k] -= dt; if self.aeth.puits.vise[k] <= 0.0 { self.aeth.puits.trait_ = Some((self.elapsed, o, eye));
                    if vue && !self.creative && !self.player.rolling() { self.harm(TOURELLE.2, "Une tourelle de cristal", true); } } continue; }
                self.aeth.puits.tir[k] -= dt; if vue && self.aeth.puits.tir[k] <= 0.0 { self.aeth.puits.tir[k] = TOURELLE.1; self.aeth.puits.vise[k] = TOURELLE.3; } } }
        let a = centre(s.archives); if !self.flag("aeth_archives_securite") && (me[0] - a[0]).hypot(me[2] - a[2]) < 3.0 && (me[1] - a[1]).abs() < 2.5 {
            self.camp.flags.insert("aeth_archives_securite".into()); self.dirty = true; self.sound.pickup();
            self.notes.push("Le registre de sécurité d'AION, ouvert à la dernière page. Deux ordres s'y contredisent, signés à une heure d'écart : « Protéger les habitants » ; puis, d'une autre clé, « Priorité absolue : le récepteur ». La seconde clé porte le sceau d'Azrael.".into()); }
        // -64 : la sentinelle
        if !self.flag("aeth_sentinelle") && self.mech.guards.iter().any(|g| g.species == BOSS && g.state == 2) { self.camp.flags.insert("aeth_sentinelle".into()); self.dirty = true;
            self.notes.push("La sentinelle d'AION s'effondre. Derrière le verre, la colonne du récepteur palpite toujours, violette : il faudra atteindre le noyau d'AION.".into()); }
    }
    /// Rien entre deux points ? (les blocs pleins arrêtent la vue)
    pub(crate) fn vue_libre(&self, a: [f64; 3], b: [f64; 3]) -> bool {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); let n = (l / 0.25) as usize;
        // (la cellule de départ, le cristal de la tourelle lui-même, ne compte pas)
        let c0 = [a[0].floor() as i32, a[1].floor() as i32, a[2].floor() as i32];
        (1..n).all(|i| { let t = i as f64 / n as f64; let q = [(a[0] + d[0] * t).floor() as i32, (a[1] + d[1] * t).floor() as i32, (a[2] + d[2] * t).floor() as i32]; q == c0 || self.world.get(q[0], q[1], q[2]).is_none_or(|b| !crate::blocks::is_opaque(b)) })
    }
    /// Ce que montrent les profondeurs : le trait des tourelles quand elles tirent, et la lueur de celles qui visent.
    pub(crate) fn puits_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); let dr = |m, r| crate::actors::Draw { m, r, view: false, local: false, hero: false, dynamic: false, hurt: 0.0 };
        if let Some((_, a, b)) = self.aeth.puits.trait_ { let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); let (yaw, pitch) = (d[0].atan2(d[2]), -(d[1] / l.max(0.01)).asin());
            let mut m = crate::view::trs(a[0], a[1], a[2], yaw, pitch, 1.0); for r in 8..11 { m[r] *= l as f32; } o.push(dr(m, md.part("foudre_trait"))); }
        let s = profondeurs(); for (k, v) in self.aeth.puits.vise.iter().enumerate() { if *v > 0.0 { let c = centre(s.tourelles[k]); for j in 0..6 { let a = self.elapsed * 6.0 + j as f64; o.push(dr(crate::view::trs(c[0] + a.cos() * 0.5, c[1] + 0.2, c[2] + a.sin() * 0.5, a, 0.0, 1.0), md.part("vision_ennemi"))); } } }
        o
    }
}
