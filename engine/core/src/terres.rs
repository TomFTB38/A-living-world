//! Les Terres corrompues (chapitre II, acte II) : le premier territoire, au bout du pont de l'ouest. Les créatures que la
//! corruption a faites des bêtes des anciens jardins (on les contourne ou on les combat), trois cages de cristal violet où
//! l'on a enfermé des survivants (briser un cristal suffit à les libérer), et les échantillons qu'attend Ilyan, le
//! chercheur caché derrière la serre.
//!
//! Les créatures ne sont pas enregistrées : elles reparaissent à l'approche des Terres, et disparaissent quand on regagne
//! la cité (la corruption en refait d'autres). Les cages libérées le sont pour de bon (drapeaux `aeth_survivant1..3`).

use crate::aetheria::{bridge_begin, bridge_end, cage_cells, cages, labo, local, world, LANDS};
use crate::player::Voxels;
use crate::session::Session;

/// Les créatures des Terres : l'espèce et sa place (sur un cercle autour du laboratoire, en fraction de tour et en blocs).
/// (les bêtes près du laboratoire ; plus loin, le reste du bestiaire : le Traqueur, l'Araignée cristalline, l'Aethérien
/// corrompu, le Canalisateur, le Drone sentinelle, l'Anomalie, le Chevalier du Néant)
const BETES: [(&str, f64, f64); 12] = [("anomalie", 0.04, 62.0), ("traqueur", 0.13, 88.0), ("chevalier_neant", 0.22, 54.0), ("golem", 0.31, 76.0), ("araignee_cristalline", 0.42, 96.0), ("aetherien_corrompu", 0.5, 60.0),
    ("canalisateur", 0.58, 92.0), ("bete_corrompue", 0.66, 70.0), ("drone_sentinelle", 0.75, 100.0), ("golem", 0.83, 58.0), ("bete_corrompue", 0.9, 84.0), ("bete_corrompue", 0.97, 106.0)];
/// Ce que disent les survivants libérés.
const MERCI: [&str; 3] = ["Une chercheuse sort de la cage en titubant : « Vous n'êtes pas des leurs... Merci. Ilyan est vivant ? Alors il reste de l'espoir. »",
    "Un jardinier se glisse entre les cristaux brisés : « Trois semaines là-dedans. Ils venaient nous mesurer, chaque matin. »",
    "Un apprenti s'effondre dans vos bras, puis se relève : « Le sujet zéro... Il a brisé sa cuve. Ne descendez pas sous la serre. »"];

impl Session {
    /// Le joueur est-il sur les Terres (ou au bout du pont) ?
    fn sur_terres(&self, marge: i32) -> bool { self.in_aetheria() && local(self.player.p)[0] < -(bridge_end(0) - marge) as f64 }
    /// Chaque image : les créatures à l'approche des Terres ; deux fois par seconde, les cages et les échantillons.
    pub fn terres_tick(&mut self, dt: f64) {
        // les créatures paraissent à l'approche de leur place, s'en vont quand on regagne la cité (ou qu'on quitte Aethéria) ;
        // une créature tuée ne revient qu'à la visite suivante
        let near = self.in_aetheria() && local(self.player.p)[0] < -(bridge_begin(0) + 40) as f64;
        if !near && self.aeth.terres_pop { let (x0, r) = (world([LANDS[0].1[0], 0, LANDS[0].1[1]]), LANDS[0].2 + 60.0);
            self.horde.foes.retain(|f| (f.home[0] - x0[0] as f64).hypot(f.home[2] - x0[2] as f64) > r); self.aeth.terres_pop = false; self.aeth.terres_slots = [0; 12]; }
        if near { self.aeth.terres_pop = true; }
        if self.in_aetheria() { self.origines_tick(dt); }
        self.forge_tick(dt); if self.in_aetheria() { self.primo_tick(dt); self.cachots_tick(dt); self.geolier_tick(dt); self.infini_tick(dt); self.chronos_tick(dt); self.crise_tick(dt); self.puits_tick(dt); self.extinction_tick(dt); self.azrael_tick(dt); self.guerre_tick(dt); self.siege_tick(dt); self.heros_tick(dt); }
        self.aeth.terres_t += dt; if self.aeth.terres_t < 0.5 { return; } self.aeth.terres_t = 0.0;
        if near { self.terres_peupler(); self.origines_wake(); }
        if self.in_aetheria() { self.rebelles_tick(); }
        if !self.sur_terres(40) { return; }
        // les cages : un cristal manquant, et le prisonnier est libre (seulement quand ses blocs sont chargés)
        let crystal = crate::blocks::by_name("crystal_violet");
        for (i, c) in cages().iter().enumerate() { let key = format!("aeth_survivant{}", i + 1); if self.flag(&key) { continue; }
            let cells: Vec<_> = cage_cells(world(*c)).iter().map(|q| self.world.get(q[0], q[1], q[2])).collect();
            if cells.iter().any(|b| b.is_none()) { continue; }
            if cells.iter().any(|b| *b != crystal) { self.camp.flags.insert(key); self.notes.push(MERCI[i].into()); self.earn(40.0, "Survivant libéré"); self.dirty = true; } }
        // ce que suit la quête « Les sujets oubliés », une fois Ilyan retrouvé, dans l'ordre (un objectif atteint valide ceux
        // d'avant : les échantillons ne comptent qu'après les cages, le laboratoire qu'après les échantillons)
        if self.quest_state("a2_06").active() && self.camp.done.contains("a2_06.chercheur") {
            if !self.flag("aeth_survivants") && (1..=3).all(|i| self.flag(&format!("aeth_survivant{i}"))) { self.camp.flags.insert("aeth_survivants".into()); }
            if self.flag("aeth_survivants") && !self.flag("aeth_echantillons") && self.count("glowcap_violet") >= 3 { self.camp.flags.insert("aeth_echantillons".into()); self.notes.push("Trois champignons violets : assez d'échantillons pour Ilyan.".into()); }
            let me = [self.player.p[0].floor() as i32, self.player.p[1].floor() as i32, self.player.p[2].floor() as i32];
            let dedans = crate::aetheria::zone("labo_dedans").is_some_and(|(lo, hi)| (0..3).all(|i| me[i] >= lo[i] && me[i] <= hi[i]));
            if self.flag("aeth_echantillons") && !self.flag("aeth_experiences") && dedans { self.camp.flags.insert("aeth_experiences".into()); }
        }
    }
    /// La place de chaque créature des Terres (là où elle se tient d'abord), si le relief la porte.
    pub fn terres_places() -> Vec<(usize, [f64; 3])> {
        let (c, lab) = (LANDS[0].1, labo()); let mut out = Vec::new();
        for (i, (_, a, d)) in BETES.iter().enumerate() { let ang = a * std::f64::consts::TAU; let (u, w) = (c[0] as f64 + ang.cos() * d, c[1] as f64 + ang.sin() * d);
            if cages().iter().any(|q| (q[0] as f64 - u).hypot(q[2] as f64 - w) < 10.0) { continue; }
            if lab.is_some_and(|(r, _, _)| u > r[0] as f64 - 4.0 && u < r[2] as f64 + 4.0 && w > r[1] as f64 - 4.0 && w < r[3] as f64 + 4.0) { continue; }
            let Some(y) = crate::aetheria::land_height(0, u, w) else { continue }; let p = world([u.floor() as i32, y + 1, w.floor() as i32]); out.push((i, [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5])); }
        out
    }
    /// Les créatures des Terres (gardiennes : le jour ne les chasse pas) : chacune paraît quand on approche de sa place.
    fn terres_peupler(&mut self) {
        let me = self.player.p;
        for (i, p) in Self::terres_places() { let d = (p[0] - me[0]).hypot(p[2] - me[2]); let alive = self.horde.foes.iter().any(|f| f.home == p && f.dead == 0.0);
            match self.aeth.terres_slots[i] {
                1 if !alive => self.aeth.terres_slots[i] = if d < 70.0 { 2 } else { 0 }, // tombée sous vos coups, ou oubliée au loin
                0 if d < 55.0 => { let Some(k) = crate::hostile::species(BETES[i].0) else { continue }; let id = self.horde.put(k, p, i as f64 * 1.7, false); self.horde.foes[id].kept = true; self.aeth.terres_slots[i] = 1; }
                _ => {}
            } }
    }
    /// Les survivants dans leurs cages (ou libérés, qui vous regardent).
    pub(crate) fn terres_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); if !self.sur_terres(80) { return o; } let me = self.player.p;
        for (i, c) in cages().iter().enumerate() { let w = world(*c); let e = [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5]; if (e[0] - me[0]).hypot(e[2] - me[2]) > 90.0 { continue; }
            let free = self.flag(&format!("aeth_survivant{}", i + 1)); let face = if free { (me[0] - e[0]).atan2(me[2] - e[2]) } else { 1.3 * i as f64 + 0.4 * (self.elapsed * 0.3 + i as f64).sin() };
            o.extend(crate::aeth_pnj::draws(&crate::aeth_pnj::posed([3, 0, 2][i], e, face, self.elapsed + i as f64), md, me, 120.0)); }
        o
    }
}
