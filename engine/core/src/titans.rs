//! La Forge des Titans (chapitre II, acte III, quêtes 09 et 10) : le deuxième territoire, au bout du pont du nord.
//!
//! **L'infiltration** : des automates gardent la forge (des créatures qui voient, entendent, et frappent fort : on les
//! contourne, accroupi, plutôt qu'on ne les combat). Devant chacun des trois édifices, une bande de dalles de détection
//! lumineuses : y poser le pied donne l'alarme, et tous les automates de la forge accourent (deux de plus sortent de la
//! centrale). Chaque bande a son relais, une console à côté : son levier coupe la bande (les dalles s'éteignent).
//!
//! **NEXUS** : un automate brisé, couché dans l'atelier. Trois composants le répareront (un noyau d'Éther dans la centrale,
//! un engrenage d'Aether à la forge à ciel ouvert, un circuit de cristal sur un établi de l'atelier) : ils paraissent au sol
//! quand on approche, une fois NEXUS examiné. Réparé, il vous suit ; devant la grille scellée de l'arsenal, il en force la
//! serrure.
//!
//! Les automates ne s'enregistrent pas (ils reparaissent à l'approche) ; les relais coupés, les composants, NEXUS et la
//! grille, si (drapeaux de la campagne, et les blocs du monde).

use crate::aetheria::{bridge_begin, forge, local, world, LANDS};
use crate::player::Voxels;
use crate::session::Session;

/// Les automates de la forge : leur place, par rapport au centre du territoire (en blocs, sur les deux axes).
const GARDES: [(i32, i32); 10] = [(0, 32), (-20, 40), (22, 38), (40, 30), (-42, 30), (50, -4), (-50, -4), (0, -40), (30, -30), (-28, -26)];
/// Les trois composants de NEXUS (l'ordre de `Forge::pieces`).
pub const PIECES: [&str; 3] = ["noyau_ether", "engrenage_aether", "circuit_cristal"];

impl Session {
    fn dans_la_forge(&self) -> bool { let l = local(self.player.p); let (d, c) = (crate::aetheria::BRIDGE_DIR[1], crate::aetheria::LANDS[1].1);
        // passé les quarante premiers blocs du pont II, de son côté (pas sur la citadelle, sa voisine au sud)
        self.in_aetheria() && l[0] * d[0] as f64 + l[2] * d[1] as f64 > (bridge_begin(1) + 40) as f64 && (l[2] - c[1] as f64).abs() < 300.0 && crate::aetheria::land_height(2, l[0], l[2]).is_none() }
    /// Chaque image : les automates à l'approche ; les dalles, l'alarme, les relais ; les composants ; NEXUS qui vous suit.
    pub fn forge_tick(&mut self, dt: f64) {
        let near = self.dans_la_forge();
        if !near && self.aeth.forge_pop { let c = world([LANDS[1].1[0], 0, LANDS[1].1[1]]); let r = LANDS[1].2 + 60.0;
            self.horde.foes.retain(|f| (f.home[0] - c[0] as f64).hypot(f.home[2] - c[2] as f64) > r); self.aeth.forge_pop = false; self.aeth.forge_slots = [0; 12]; }
        self.aeth.alarme = (self.aeth.alarme - dt).max(0.0);
        if self.in_aetheria() && self.flag("aeth_nexus") { self.nexus_suit(dt); }
        if !near { return; } self.aeth.forge_pop = true;
        self.forge_peupler();
        // les dalles : un pied posé sur une bande encore active donne l'alarme
        let f = forge(); let me = self.player.p; let feet = [me[0].floor() as i32, (me[1] - 0.2).floor() as i32, me[2].floor() as i32];
        if !self.creative && self.aeth.alarme <= 0.0 { for i in 0..3 { if self.flag(&format!("aeth_relais{}", i + 1)) { continue; }
            if f.dalles[i].iter().any(|d| { let w = world(*d); w[0] == feet[0] && w[2] == feet[2] && (me[1] - (w[1] + 1) as f64).abs() < 0.6 }) { self.forge_alarme(); break; } } }
        // les relais : un levier abaissé coupe sa bande (les dalles s'éteignent, pour de bon)
        for i in 0..3 { let key = format!("aeth_relais{}", i + 1); if self.flag(&key) { continue; } let l = world(f.relais[i]);
            if self.world.get(l[0], l[1], l[2]).is_some_and(|b| crate::blocks::BLOCKS[b as usize].name.starts_with("lever_on")) {
                self.camp.flags.insert(key); let slate = crate::blocks::by_name("slate").unwrap_or(0); let e: Vec<(i32, i32, i32, u16)> = f.dalles[i].iter().map(|d| { let w = world(*d); (w[0], w[1], w[2], slate) }).collect();
                self.world.edit_many(&e); self.notes.push("Le relais s'éteint dans un claquement : ses dalles de détection aussi.".into()); self.earn(30.0, "Relais coupé"); self.dirty = true;
                if (1..=3).all(|k| self.flag(&format!("aeth_relais{k}"))) { self.camp.flags.insert("aeth_relais".into()); } } }
        // l'atelier atteint, une fois la surveillance coupée
        if self.flag("aeth_relais") && !self.flag("aeth_atelier") && crate::aetheria::zone("atelier_dedans").is_some_and(|(lo, hi)| { let p = [me[0].floor() as i32, me[1].floor() as i32, me[2].floor() as i32]; (0..3).all(|i| p[i] >= lo[i] && p[i] <= hi[i]) }) { self.camp.flags.insert("aeth_atelier".into()); }
        // les composants : ils paraissent au sol à l'approche, NEXUS examiné, tant qu'on ne les a pas
        if self.camp.done.contains("a2_10.nexus") && !self.flag("aeth_nexus") {
            for (k, it) in PIECES.iter().enumerate() { let p = world(f.pieces[k]); let at = [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5];
                if self.count(it) == 0 && (at[0] - me[0]).hypot(at[2] - me[2]) < 16.0 && !self.loose.iter().any(|l| l.item == *it) { self.spill(it, 1, at); } }
            if !self.flag("aeth_composants") && PIECES.iter().all(|it| self.count(it) > 0) { self.camp.flags.insert("aeth_composants".into()); self.notes.push("Les trois composants : de quoi réparer NEXUS.".into()); }
        }
        // les chaînes de l'arsenal : le patron d'arme énergétique y attend, tant qu'on ne l'a pas porté au maître
        if self.quest_state("a2_11").active() && !self.camp.done.contains("a2_11.maitre") && self.count("patron_ether") == 0 && !self.loose.iter().any(|l| l.item == "patron_ether") {
            if let (Some((lo, hi)), Some((r, y, _))) = (crate::aetheria::zone("arsenal_dedans"), crate::aetheria::placed_near("arsenal", LANDS[1].1)) { let p = [me[0].floor() as i32, me[1].floor() as i32, me[2].floor() as i32];
                if (0..3).all(|i| p[i] >= lo[i] - 6 && p[i] <= hi[i] + 6) { let c = world([(r[0] + r[2]) / 2, y + 5, (r[1] + r[3]) / 2]); self.spill("patron_ether", 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]); } } }
        // la grille de l'arsenal : NEXUS en force la serrure
        if self.flag("aeth_nexus") && !self.flag("aeth_arsenal") { let d = world(f.porte); let d = [d[0] as f64 + 0.5, d[1] as f64, d[2] as f64 + 0.5];
            if let Some(n) = self.npc("nexus") { if (n[0] - d[0]).hypot(n[2] - d[2]) < 5.0 && (me[0] - d[0]).hypot(me[2] - d[2]) < 8.0 {
                let e: Vec<(i32, i32, i32, u16)> = f.grille.iter().flat_map(|g| { let w = world(*g); (0..5).map(move |dy| (w[0], w[1] + dy, w[2], 0)) }).collect(); self.world.edit_many(&e);
                self.camp.flags.insert("aeth_arsenal".into()); self.notes.push("NEXUS pose la main sur la serrure. Un déclic, un grondement : la grille de l'arsenal se lève.".into()); self.dirty = true; } } }
    }
    /// L'alarme : tous les automates de la forge accourent ; deux de plus sortent de la centrale.
    fn forge_alarme(&mut self) {
        self.aeth.alarme = 15.0; let me = self.player.p; let c = world([LANDS[1].1[0], 0, LANDS[1].1[1]]); let r = LANDS[1].2 + 40.0;
        let Some(sp) = crate::hostile::species("automate_forge") else { return };
        for f in self.horde.foes.iter_mut().filter(|f| f.sp == sp && (f.home[0] - c[0] as f64).hypot(f.home[2] - c[2] as f64) < r) { f.alert = 1.0; f.seen = Some(me); f.state = crate::hostile::Ai::Poursuite; }
        if self.aeth.renforts < 4 { let p = world(forge().pieces[0]); for j in 0..2 { let at = [p[0] as f64 + 0.5 + j as f64 * 2.0, p[1] as f64, p[2] as f64 + 0.5]; let id = self.horde.put(sp, at, 0.0, false); let f = &mut self.horde.foes[id]; f.kept = true; f.alert = 1.0; f.seen = Some(me); f.state = crate::hostile::Ai::Poursuite; } self.aeth.renforts += 2; }
        self.notes.push("ALARME ! Les dalles ont sonné : les automates de la forge accourent.".into());
    }
    /// La place de chaque automate de la forge, si le relief la porte (monde, les pieds).
    pub fn forge_places() -> Vec<(usize, [f64; 3])> {
        let c = LANDS[1].1; GARDES.iter().enumerate().filter_map(|(i, (dx, dz))| { let (u, w) = (c[0] + dx, c[1] + dz); let y = crate::aetheria::land_height(1, u as f64 + 0.5, w as f64 + 0.5)?; let p = world([u, y + 1, w]); Some((i, [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5])) }).collect()
    }
    fn forge_peupler(&mut self) {
        let me = self.player.p; let Some(k) = crate::hostile::species("automate_forge") else { return };
        // les chaînes d'armement neutralisées (choix de la fin de l'acte III) : la Forge ne produit plus d'automates
        if self.flag("aeth_chaines_neutralisees") { return; }
        for (i, p) in Self::forge_places() { let d = (p[0] - me[0]).hypot(p[2] - me[2]); let alive = self.horde.foes.iter().any(|f| f.home == p && f.dead == 0.0);
            match self.aeth.forge_slots[i] { 1 if !alive => self.aeth.forge_slots[i] = if d < 70.0 { 2 } else { 0 },
                0 if d < 55.0 => { let id = self.horde.put(k, p, i as f64 * 1.3, false); self.horde.foes[id].kept = true; self.aeth.forge_slots[i] = 1; } _ => {} } }
    }
    /// NEXUS réparé vous suit, deux pas derrière ; un obstacle, il le contourne ; bloqué plus de trois secondes, ou trop
    /// distancé, il vous rejoint.
    fn nexus_suit(&mut self, dt: f64) {
        let me = self.player.p; let Some(n) = self.camp.npcs.get("nexus").map(|n| n.at) else { return }; let (dx, dz) = (me[0] - n[0], me[2] - n[2]); let d = dx.hypot(dz);
        let solid = |s: &Self, x: i32, y: i32, z: i32| s.world.get(x, y, z).is_none_or(crate::blocks::is_solid);
        // la hauteur où tenir debout en (x, z), à un bloc près de `y0` (une marche) : deux cases libres sur une pleine
        let stand = |s: &Self, x: f64, z: f64, y0: f64| { let (xi, zi, yi) = (x.floor() as i32, z.floor() as i32, y0.round() as i32); (yi - 2..=yi + 1).rev().find(|&y| solid(s, xi, y - 1, zi) && !solid(s, xi, y, zi) && !solid(s, xi, y + 1, zi)).map(|y| y as f64) };
        let mut p = n; let mut moved = d <= 2.5;
        if d > 24.0 || (me[1] - n[1]).abs() > 8.0 || self.aeth.nexus_stuck > 3.0 { p = [me[0] - dx / d.max(0.1) * 1.5, me[1], me[2] - dz / d.max(0.1) * 1.5]; self.aeth.nexus_stuck = 0.0; moved = true; }
        else if d > 2.5 { let step = (6.0 * dt).min(d - 2.5); let a0 = dz.atan2(dx);
            for da in [0.0, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8] { let a = a0 + da; let (x, z) = (n[0] + a.cos() * step, n[2] + a.sin() * step);
                if let Some(y) = stand(self, x, z, n[1]) { p = [x, y, z]; moved = true; break; } } }
        self.aeth.nexus_stuck = if moved { 0.0 } else { self.aeth.nexus_stuck + dt };
        if let Some(e) = self.camp.npcs.get_mut("nexus") { e.at = p; }
    }

}
