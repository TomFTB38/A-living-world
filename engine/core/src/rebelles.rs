//! La Citadelle rebelle (Aethéria, acte IV) : ce que suit le récit. Les trois témoins de la quête 13 entendus, l'entrée
//! de la prison repérée (de près, dans le poste des Gardiens).
use crate::aetheria::{citadelle, world};
use crate::player::Voxels;
use crate::session::Session;

impl Session {
    /// Deux fois par seconde suffit ; appelé depuis `terres_tick`.
    pub fn rebelles_tick(&mut self) {
        // la mère de Naelia, sortie de la prison, attend à la forteresse auprès de Kessa
        if self.flag("aeth_mere_sauvee") && self.quest_state("a2_16") == crate::recit::St::Terminee && !self.camp.npcs.contains_key("iriane") {
            let r = world(crate::aetheria::cit_spot("iriane_libre").unwrap()); self.camp.npcs.insert("iriane".into(), crate::campagne::Npc { at: [r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5], fixed: true, village: None }); self.dirty = true; }
        if !self.quest_state("a2_13").active() { return; }
        if !self.flag("aeth_temoins") && ["oren", "lise", "brann"].iter().all(|w| self.flag(&format!("aeth_temoin_{w}"))) { self.camp.flags.insert("aeth_temoins".into()); self.notes.push("Trois témoins, trois morceaux d'une même histoire : retournez voir Kessa.".into()); self.dirty = true; }
        if self.camp.done.contains("a2_13.comparer") && !self.flag("aeth_prison_vue") { let p = world(citadelle().prison); let me = self.player.p;
            if (me[0] - p[0] as f64 - 0.5).hypot(me[2] - p[2] as f64 - 0.5) < 16.0 && (me[1] - p[1] as f64).abs() < 6.0 { self.camp.flags.insert("aeth_prison_vue".into()); self.dirty = true; } }
    }
}

/// Les yeux de cristal de la Prison des Sans-Noms : leur portée, la demi-ouverture de leur regard (radians), le temps
/// qu'il leur faut pour vous reconnaître (s), et l'attente avant qu'une alarme puisse se redonner (s).
pub const OEIL: (f64, f64, f64, f64) = (11.0, 0.33, 0.6, 20.0);

#[derive(Clone, Debug, Default)]
pub struct Cachots { /** ce que les yeux ont vu de vous (0 à 1) */ pub vu: f64, /** l'alarme qui retombe (s) */ pub alarme: f64 }

impl Session {
    /// Le cap d'un œil de cristal à l'instant présent : il balaie le couloir d'un côté à l'autre.
    pub fn oeil_cap(&self, i: usize) -> f64 { let (_, base, amp) = citadelle().cachots.yeux[i]; base + amp * (self.elapsed * 0.55 + i as f64 * 1.7).sin() }
    /// Les cachots, à chaque image : les yeux de cristal (tant qu'ils ne sont pas coupés), le pupitre qui les coupe, le
    /// registre des prisonniers aux archives.
    pub fn cachots_tick(&mut self, dt: f64) {
        let p = &citadelle().cachots; if p.yeux.is_empty() { return; } let me = self.player.p; let (lo, hi) = (world(p.niveau.0), world(p.niveau.1));
        let dedans = (me[0] as i32) >= lo[0] && (me[0] as i32) <= hi[0] && (me[2] as i32) >= lo[2] && (me[2] as i32) <= hi[2] && me[1] > lo[1] as f64 - 1.0 && me[1] < hi[1] as f64 + 1.0;
        self.aeth.cachots.alarme = (self.aeth.cachots.alarme - dt).max(0.0);
        // le pupitre de la salle de surveillance : son levier abaissé, les yeux s'éteignent
        if !self.flag("aeth_yeux_coupes") { let q = world(p.pupitre); if self.world.get(q[0], q[1], q[2]).is_some_and(|b| crate::blocks::BLOCKS[b as usize].name.starts_with("lever_on")) {
            self.camp.flags.insert("aeth_yeux_coupes".into()); self.notes.push("Les yeux de cristal s'éteignent un à un : la surveillance du couloir est coupée.".into()); self.dirty = true; } }
        // le registre, sur la table des archives (pendant la quête 14, une seule fois)
        if dedans && self.quest_state("a2_14").active() && !self.flag("aeth_registre_pose") && { let a = world(p.archives); (me[0] - a[0] as f64 - 0.5).hypot(me[2] - a[2] as f64 - 0.5) < 6.0 } { let a = world(p.archives); // (posé quand on entre aux archives : le voir compte pour l'objectif)
            self.spill("registre_sans_noms", 1, [a[0] as f64 + 0.5, a[1] as f64 + 1.0, a[2] as f64 + 0.5]); self.camp.flags.insert("aeth_registre_pose".into()); self.dirty = true; }
        if !dedans || self.flag("aeth_yeux_coupes") || self.creative { self.aeth.cachots.vu = (self.aeth.cachots.vu - dt).max(0.0); return; }
        // un œil vous voit : dans son regard, à portée, sans mur entre vous ; il lui faut un instant pour vous reconnaître
        let chest = [me[0], me[1] + 1.0, me[2]]; let mut voit = false;
        for (i, (e, _, _)) in p.yeux.iter().enumerate() { let e = [e[0] + crate::aetheria::DIMS[0].center[0] as f64, e[1], e[2] + crate::aetheria::DIMS[0].center[1] as f64];
            let d = [chest[0] - e[0], chest[1] - e[1], chest[2] - e[2]]; let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); if n > OEIL.0 || n < 0.3 { continue; }
            let a = d[0].atan2(d[2]); let da = (a - self.oeil_cap(i) + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI; if da.abs() > OEIL.1 { continue; }
            let steps = (n / 0.25) as i32; if (1..steps).any(|k| { let t = k as f64 / steps as f64; let q = [e[0] + d[0] * t, e[1] + d[1] * t, e[2] + d[2] * t]; self.world.get(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32).is_some_and(crate::blocks::is_opaque) }) { continue; }
            voit = true; }
        self.aeth.cachots.vu = if voit { self.aeth.cachots.vu + dt / OEIL.2 } else { (self.aeth.cachots.vu - dt * 0.5).max(0.0) };
        if self.aeth.cachots.vu >= 1.0 && self.aeth.cachots.alarme <= 0.0 { self.aeth.cachots.vu = 0.0; self.aeth.cachots.alarme = OEIL.3; self.camp.flags.insert("aeth_prison_alarme".into());
            self.notes.push("Un œil de cristal s'allume en rouge : l'alarme hurle dans les couloirs ! Les gardes accourent.".into()); self.sound.thump(me);
            for (_, g) in self.aeth.gardes.iter_mut() { if (g.pos[0] - me[0]).hypot(g.pos[2] - me[2]) < 45.0 { g.etat = crate::infiltration::Etat::Alerte; g.vu = me; g.sus = 1.0; g.t = 0.0; } } }
    }
    /// Les yeux de cristal à dessiner : une gemme qui luit (cyan qui veille, rouge en alarme, éteinte une fois coupés), et
    /// un rai de lumière dans la direction où elle regarde.
    pub(crate) fn cachots_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let p = &citadelle().cachots; let me = self.player.p; let c = crate::aetheria::DIMS[0].center; let mut o = Vec::new(); let off = self.flag("aeth_yeux_coupes");
        for (i, (e, _, _)) in p.yeux.iter().enumerate() { let e = [e[0] + c[0] as f64, e[1], e[2] + c[1] as f64]; if (e[0] - me[0]).hypot(e[2] - me[2]) > 60.0 { continue; }
            let cap = if off { p.yeux[i].1 } else { self.oeil_cap(i) }; let part = if off { "oeil_off" } else if self.aeth.cachots.alarme > 0.0 { "oeil_rouge" } else { "oeil" };
            o.push(crate::actors::Draw { m: crate::view::trs(e[0], e[1], e[2], cap, 0.35, 1.0), r: md.part(part), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 });
            if !off { o.push(crate::actors::Draw { m: crate::view::trs(e[0], e[1], e[2], cap, 0.35, 1.0), r: md.part(if self.aeth.cachots.alarme > 0.0 { "oeil_rai_rouge" } else { "oeil_rai" }), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); } }
        o
    }
}
/// Les pièces des yeux de cristal : la gemme (veille, alarme, éteinte) dans sa monture de bronze, et le rai de son regard.
pub fn parts() -> Vec<(&'static str, crate::mesher::VBuf)> {
    use crate::mesher::{bx, kind::{EMIT, FLAT}, VBuf};
    let gem = |c: [f64; 3], lit: bool| { let mut o = VBuf::new(400); bx(&mut o, -0.2, -0.2, -0.22, 0.2, 0.2, 0.0, 0.42, 0.3, 0.16, 0.0, 255.0, 255.0, FLAT, true, 0.0, 255.0);
        bx(&mut o, -0.12, -0.12, 0.0, 0.12, 0.12, 0.14, c[0], c[1], c[2], 0.0, 255.0, 255.0, if lit { EMIT } else { FLAT }, true, 0.0, 255.0); o };
    let rai = |c: [f64; 3]| { let mut o = VBuf::new(80); bx(&mut o, -0.015, -0.015, 0.14, 0.015, 0.015, 3.2, c[0], c[1], c[2], 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0); o };
    vec![("oeil", gem([0.45, 0.95, 1.0], true)), ("oeil_rouge", gem([1.0, 0.25, 0.2], true)), ("oeil_off", gem([0.15, 0.2, 0.22], false)), ("oeil_rai", rai([0.35, 0.85, 1.0])), ("oeil_rai_rouge", rai([1.0, 0.3, 0.2]))]
}
