//! La Faille : là où les Anciens ont enfermé l'Ombre. Les cinq reliques réunies la montrent ; elle se creuse quand on
//! s'en approche (la terre s'ouvre), à quelques centaines de pas.
//! - **En surface** : une esplanade de pierre noire fendue, un cercle de piliers brisés, des braseros ; au milieu, le gouffre.
//! - **Le gouffre** : trente blocs de chute ; un escalier taillé dans la paroi descend en spirale, jalonné de cristaux.
//! - **Le fond** : un sol d'obsidienne veiné de lumière violette, cinq socles en cercle autour de l'autel des Anciens ; qui
//!   y pose le pied réveille l'Ombre, le Dévoreur de lumière. Vaincue, elle laisse son cœur, et l'histoire se termine.
//! Vérifié par `tests/histoire.rs`.
use crate::blocks::Id;
use crate::mecanismes::{Guard, Hint, Mech};
use crate::noise::hash_float;
use crate::session::Session;
use crate::sites::Plan;

/// Rayon du gouffre ; profondeur ; rayon de l'esplanade.
pub const PIT: f64 = 8.5; pub const DEPTH: i32 = 30; pub const PLAZA: f64 = 17.0;
/// L'espèce du boss final.
pub const BOSS: &str = "ombre";
/// Les marches de l'escalier : (angle, dessus), du bord jusqu'au fond.
pub fn steps() -> Vec<(f64, i32)> { (0..DEPTH).map(|k| (k as f64 * 0.205, -k)).collect() }

/// Pose la Faille dans le plan : `o` est le dessus du sol au centre.
pub(crate) fn carve(p: &mut Plan, o: [i32; 3]) {
    let (x0, y0, z0) = (o[0], o[1], o[2]); let h = |x: i32, z: i32, k: i32| hash_float(x, z, 7717, k);
    let r = |x: i32, z: i32| ((x as f64).powi(2) + (z as f64).powi(2)).sqrt();
    let rr = PLAZA as i32 + 1;
    for dz in -rr..=rr { for dx in -rr..=rr { let d = r(dx, dz); if d > PLAZA + 0.5 { continue; } let (x, z) = (x0 + dx, z0 + dz);
        // l'esplanade : de la pierre noire fendue, de la lumière dans les fentes ; le ciel dégagé au-dessus
        if d > PIT + 1.5 { for y in y0 - 3..y0 { p.n(x, y, z, "basalt"); } let c = h(x, z, 1); p.n(x, y0, z, if c < 0.08 { "crystal_violet" } else if c < 0.45 { "obsidian" } else if c < 0.75 { "abyss_rock" } else { "chiseled_stone" }); for y in y0 + 1..y0 + 12 { p.air(x, y, z); } }
        // la paroi : une coque de pierre, du bord jusque sous le fond
        else if d > PIT { for y in y0 - DEPTH - 2..=y0 { p.n(x, y, z, if h(x, z + y, 2) < 0.12 { "glow_moss" } else { "basalt" }); } for y in y0 + 1..y0 + 12 { p.air(x, y, z); } }
        // le gouffre ; le fond d'obsidienne veiné de lumière
        else { for y in y0 - DEPTH + 1..y0 + 12 { p.air(x, y, z); } let vein = ((d * 1.6).sin() * (dx as f64).atan2(dz as f64).mul_add(5.0, 0.0).sin()).abs() < 0.12; p.n(x, y0 - DEPTH, z, if vein { "crystal_violet" } else { "obsidian" }); p.n(x, y0 - DEPTH - 1, z, "basalt"); }
    } }
    // l'escalier en spirale, taillé dans la paroi : deux blocs de large, quatre de vide au-dessus
    let cells = |a: f64| [(PIT - 0.5, 0.0), (PIT - 1.5, 0.0), (PIT - 0.5, 0.1), (PIT - 1.5, 0.1)].map(|(rad, da)| (x0 + ((a + da).sin() * rad).round() as i32, z0 + ((a + da).cos() * rad).round() as i32));
    for (a, top) in steps() { for (x, z) in cells(a) { for y in y0 + top + 1..=y0 + top + 4 { p.air(x, y, z); } } } // le vide d'abord, puis les marches : aucune ne s'efface
    for (a, top) in steps() { for (x, z) in cells(a) { p.n(x, y0 + top, z, "chiseled_stone"); } }
    for (k, (a, top)) in steps().iter().enumerate() { if k % 5 == 2 { let (x, z) = (x0 + (a.sin() * (PIT + 0.6)).round() as i32, z0 + (a.cos() * (PIT + 0.6)).round() as i32); p.n(x, y0 + top + 2, z, "crystal_violet"); } }
    // le cercle de piliers brisés, des braseros entre eux
    for k in 0..10 { let a = k as f64 * std::f64::consts::TAU / 10.0 + 0.3; let (x, z) = (x0 + (a.sin() * 14.0).round() as i32, z0 + (a.cos() * 14.0).round() as i32); let tall = 2 + (h(k, 3, 4) * 6.0) as i32;
        p.n(x, y0 + 1, z, "column_base"); for y in y0 + 2..y0 + 1 + tall { p.n(x, y, z, "column_shaft"); } if tall >= 5 { p.n(x, y0 + 1 + tall, z, "column_capital"); }
        let b = a + std::f64::consts::TAU / 20.0; p.n(x0 + (b.sin() * 12.5).round() as i32, y0 + 1, z0 + (b.cos() * 12.5).round() as i32, "brazier"); }
    // le fond : l'autel des Anciens, cinq socles où luisent des cristaux
    let fl = y0 - DEPTH; p.n(x0, fl + 1, z0, "altar");
    for k in 0..5 { let a = k as f64 * std::f64::consts::TAU / 5.0; let (x, z) = (x0 + (a.sin() * 4.0).round() as i32, z0 + (a.cos() * 4.0).round() as i32); p.n(x, fl + 1, z, "statue_base"); p.n(x, fl + 2, z, "crystal_violet"); }
}

/// Le plan de la Faille, pour les essais : bloc posé (> 0) ou vide (-1), par case.
pub fn carve_plan(o: [i32; 3]) -> std::collections::BTreeMap<(i32, i32, i32), i32> { let mut p = Plan::new(); carve(&mut p, o); p.m }
/// Les mécanismes de la Faille bâtie en `o` : le gardien (l'Ombre), deux inscriptions.
pub fn mechs(o: [i32; 3]) -> Mech {
    let fl = o[1] - DEPTH; let r = PIT as i32; let mut m = Mech::default();
    m.guards.push(Guard { min: [o[0] - r, fl + 1, o[2] - r], max: [o[0] + r, fl + 6, o[2] + r], species: BOSS.into(), at: [o[0] as f64 + 0.5, (fl + 1) as f64, o[2] as f64 + 3.5], doors: Vec::new(), state: 0 });
    let hint = |m: &mut Mech, a: [i32; 3], b: [i32; 3], t: &str| m.hints.push(Hint { min: a, max: b, text: t.into(), shown: false, xp: 0.0 });
    hint(&mut m, [o[0] - 16, o[1], o[2] - 16], [o[0] + 16, o[1] + 4, o[2] + 16], "La Faille. Les reliques tremblent dans votre sac : l'Ombre est là, tout au fond.");
    hint(&mut m, [o[0] - r, fl + 1, o[2] - r], [o[0] + r, fl + 6, o[2] + r], "L'autel des Anciens. Quelque chose de noir se lève entre les socles.");
    m
}

impl Session {
    /// Creuse ici la Faille (le monde doit y être chargé) et branche ses mécanismes.
    pub fn build_faille(&mut self, o: [i32; 3]) {
        let mut p = Plan::new(); carve(&mut p, o);
        let e: Vec<(i32, i32, i32, Id)> = p.m.iter().filter(|(_, b)| **b != -2).map(|(&(x, y, z), &b)| (x, y, z, if b < 0 { 0 } else { b as Id })).collect();
        self.world.edit_many(&e);
        if !self.mech.guards.iter().any(|g| g.species == BOSS) { self.mech.absorb(mechs(o)); } self.dirty = true;
    }
    /// Le gardien de la Faille : 0 endormi, 1 au combat, 2 vaincu ; `None` tant qu'elle n'est pas creusée.
    pub fn faille_guard(&self) -> Option<u8> { self.mech.guards.iter().find(|g| g.species == BOSS).map(|g| g.state) }
}
