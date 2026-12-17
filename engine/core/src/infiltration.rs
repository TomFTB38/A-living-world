//! L'infiltration dans Aethéria (chapitre II, phase 1 du plan de production) : ce que voient et entendent les gardes, leur
//! soupçon qui monte peu à peu, leurs états (patrouille, soupçon, enquête, alerte, combat, recherche, retour), l'appel aux
//! autres gardes, les corps découverts ; la lame d'Éther (emplacement à part, hors du sac et des mains) et ses
//! éliminations silencieuses par derrière ; la jauge d'Éther.
//!
//! Les gardes ne sont pas omniscients : il leur faut vous voir (dans leur champ de vision, à portée, sans mur entre eux et
//! vous ; l'ombre et l'accroupissement raccourcissent leur vue) ou vous entendre (une course, tout près). Et voir ne
//! suffit pas : un passant qui marche tranquillement ne les intéresse pas. Ce qui les alerte, c'est un comportement :
//! courir, se tapir, avoir une arme à la main, traîner près du palais, rôder près d'un corps — ou être recherché.
//! Seuls les gardes proches du joueur (au plus `MAX_GARDES`, à moins de `PORTEE` blocs) sont pleinement simulés ; les
//! autres suivent leur ronde.
use crate::aeth_pnj::{stand, Walker};
use crate::player::Voxels;
use crate::session::Session;

/// Les états d'un garde, dans l'ordre où ils s'enchaînent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Etat { Patrouille, Soupcon, Enquete, Alerte, Combat, Recherche, Retour }
/// Un garde que l'on simule pleinement : son soupçon (0 à 1), son état, le dernier endroit où il vous a vu (ou entendu),
/// un minuteur, et sa ronde laissée en plan (où il était, tourné vers où), pour y retourner.
#[derive(Clone, Debug)]
pub struct Garde { pub sus: f64, pub etat: Etat, pub vu: [f64; 3], pub t: f64, pub pos: [f64; 3], pub home: [f64; 3], pub home_yaw: f64, pub coup_t: f64, pub cherche: [f64; 2] }
/// Les gardes simulés au plus, et la distance au joueur dans laquelle on les prend.
pub const MAX_GARDES: usize = 40; pub const PORTEE: f64 = 45.0;
/// La jauge d'Éther : sa capacité de départ, et ce qu'elle regagne par seconde.
pub const ETHER_MAX: f64 = 100.0; pub const ETHER_REGEN: f64 = 2.5;

fn is_guard(w: &Walker) -> bool { matches!(w.kind, 6 | 7) && w.pose == 0 }
fn flat(a: [f64; 3], b: [f64; 3]) -> f64 { (a[0] - b[0]).hypot(a[2] - b[2]) }

impl Session {
    /// Le joueur a-t-il l'air de quelqu'un qu'on doit surveiller ? De 0 (un passant) à 1 (aucun doute).
    fn conduite(&self) -> f64 {
        if self.aeth.wanted || self.flag("aeth_recherche") { return 1.0; } // recherché (par le récit : « l'anomalie dimensionnelle »)
        let p = crate::aetheria::local(self.player.p); let palais = p[0].hypot(p[2]) < 70.0 && self.player.p[1] > crate::aetheria::L4 as f64;
        let corps = self.aeth.folk.iter().any(|w| w.pose == 3 && w.seed >= 1_000_000 && flat(w.p, self.player.p) < 6.0);
        // la Prison des Sans-Noms : une zone interdite, quiconque y est vu n'a rien à y faire
        let me = [self.player.p[0].floor() as i32, self.player.p[1].floor() as i32, self.player.p[2].floor() as i32];
        let cachots = crate::aetheria::zone("prison_bas").is_some_and(|(lo, hi)| (0..3).all(|i| me[i] >= lo[i] && me[i] <= hi[i]));
        if palais || corps || cachots { return 1.0; }
        let mut b: f64 = 0.0; if self.armed() { b = b.max(0.6); } if self.player.speed > 5.0 && !self.player.crouch { b = b.max(0.5); } if self.player.crouch { b = b.max(0.45); } b
    }
    /// Ce qu'un garde voit du point `cible` (à hauteur de poitrine) : 0 s'il ne le voit pas, sinon de plus en plus près
    /// de 1 à mesure qu'il est proche. Champ de vision de 120°, portée de 18 blocs (moins dans l'ombre, moins si l'on est
    /// accroupi quand `joueur`), et aucun bloc plein entre ses yeux et la cible.
    fn voit(&self, g: [f64; 3], yaw: f64, cible: [f64; 3], joueur: bool) -> f64 {
        let e = [g[0], g[1] + 1.6, g[2]]; let d = [cible[0] - e[0], cible[1] - e[1], cible[2] - e[2]]; let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); if n < 0.01 { return 1.0; }
        let mut r = 18.0 * if joueur { self.vigilance_age() } else { 1.0 }; if joueur { if self.player.crouch { r *= 0.55; } let l = self.light_at(cible[0].floor() as i32, cible[1].floor() as i32, cible[2].floor() as i32); if l <= 5 { r *= 0.55; } if self.aeth.pouvoirs.voile > 0.0 { r *= 0.12; /* le Voile d'Éther : à bout portant seulement */ } }
        if n > r { return 0.0; }
        let f = [yaw.sin(), yaw.cos()]; let h = (d[0] * d[0] + d[2] * d[2]).sqrt().max(1e-6); if n > 2.5 && (f[0] * d[0] + f[1] * d[2]) / h < 0.5 { return 0.0; } // hors du champ de vision (sauf tout près : on sent une présence)
        let steps = (n / 0.25) as i32; for k in 1..steps { let t = k as f64 / steps as f64; let q = [e[0] + d[0] * t, e[1] + d[1] * t, e[2] + d[2] * t];
            if self.world.get(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32).is_some_and(crate::blocks::is_opaque) { return 0.0; } }
        (1.0 - n / r).max(0.0) * 0.8 + 0.2
    }
    /// Avancer un garde vers (x, z) : en ligne droite, en suivant le sol, et en s'arrêtant devant un mur ou un vide.
    fn pas_vers(&self, g: &mut Garde, w: &mut Walker, to: [f64; 2], v: f64, dt: f64) -> bool {
        let (dx, dz) = (to[0] - g.pos[0], to[1] - g.pos[2]); let d = dx.hypot(dz); if d < 0.6 { w.moving = false; return true; }
        w.yaw = dx.atan2(dz); let k = (v * dt).min(d) / d; let (x, z) = (g.pos[0] + dx * k, g.pos[2] + dz * k);
        let Some(y) = stand(&self.world, x, z) else { w.moving = false; return false };
        let libre = (0..2).all(|i| self.world.get(x.floor() as i32, y.floor() as i32 + i, z.floor() as i32).is_none_or(|b| b == 0 || !crate::blocks::is_solid(b)));
        if (y - g.pos[1]).abs() > 1.1 || !libre { w.moving = false; return false; }
        g.pos = [x, y, z]; w.moving = true; w.phase += dt * 5.5 * v / 1.4; false
    }
    /// Un pas de l'infiltration : la jauge d'Éther, puis chaque garde proche (ce qu'il perçoit, son état, ce qu'il fait).
    pub(crate) fn infiltration_tick(&mut self, dt: f64) {
        self.aeth.ether = (self.aeth.ether + ETHER_REGEN * dt).min(ETHER_MAX);
        if self.aeth.folk.is_empty() || self.dead.is_some() { self.aeth.gardes.clear(); return; }
        let n = self.aeth.folk.len(); self.aeth.gardes.retain(|i, _| *i < n); // (la population a pu être remplacée)
        let me = self.player.p; let chest = [me[0], me[1] + if self.player.crouch { 0.8 } else { 1.3 }, me[2]];
        // qui simuler : les gardes les plus proches, déjà suivis ou non
        let mut near: Vec<(f64, usize)> = self.aeth.folk.iter().enumerate().filter(|(_, w)| is_guard(w) && flat(w.p, me) < PORTEE).map(|(i, w)| (flat(w.p, me), i)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0)); near.truncate(MAX_GARDES);
        for &(_, i) in &near { if !self.aeth.gardes.contains_key(&i) { let w = &self.aeth.folk[i]; self.aeth.gardes.insert(i, Garde { sus: 0.0, etat: Etat::Patrouille, vu: me, t: 0.0, pos: w.p, home: w.p, home_yaw: w.yaw, coup_t: 0.0, cherche: [w.p[0], w.p[2]] }); } }
        let conduite = self.conduite(); let courir = self.player.speed > 5.0 && !self.player.crouch && !self.player.fly;
        let corps: Vec<[f64; 3]> = self.aeth.folk.iter().filter(|w| w.pose == 3 && w.seed >= 1_000_000).map(|w| w.p).collect();
        let mut alertes: Vec<[f64; 3]> = Vec::new(); let mut coups = 0.0; let mut notes: Vec<String> = Vec::new();
        let ids: Vec<usize> = self.aeth.gardes.keys().copied().collect();
        for i in ids {
            let Some(mut g) = self.aeth.gardes.remove(&i) else { continue }; let Some(mut w) = self.aeth.folk.get(i).cloned() else { continue };
            if !is_guard(&w) { continue; } // tombé entre-temps
            let loin = flat(w.p, me) > PORTEE + 15.0; if loin && g.etat == Etat::Patrouille { continue; } // il reprend sa ronde, sans qu'on le suive
            if g.etat == Etat::Patrouille { g.pos = w.p; }
            let vis = self.voit(g.pos, w.yaw, chest, true);
            // un corps dans son champ : l'alerte, tout de suite
            if !matches!(g.etat, Etat::Combat | Etat::Alerte) { if let Some(c) = corps.iter().find(|c| flat(**c, g.pos) < 14.0 && self.voit(g.pos, w.yaw, [c[0], c[1] + 0.3, c[2]], false) > 0.0) {
                if g.etat != Etat::Recherche { notes.push("Un garde a découvert un corps ! La garde fouille les environs.".into()); alertes.push(*c); } g.etat = Etat::Recherche; g.vu = *c; g.t = 0.0; g.sus = 1.0; } }
            // ce qu'il perçoit de vous
            let entend = courir && flat(g.pos, me) < 8.0;
            let gain = if matches!(g.etat, Etat::Recherche | Etat::Combat) { vis * 1.5 } else { vis * conduite * 0.65 };
            if gain > 0.0 { g.sus = (g.sus + gain * dt).min(1.0); g.vu = me; } else if entend && g.etat == Etat::Patrouille { g.sus = (g.sus + 0.3 * dt).min(0.65); g.vu = me; }
            else if matches!(g.etat, Etat::Patrouille | Etat::Soupcon | Etat::Retour) { g.sus = (g.sus - 0.12 * dt).max(0.0); }
            // son état
            g.t += dt; let avant = g.etat;
            g.etat = match g.etat {
                Etat::Patrouille | Etat::Retour if g.sus > 0.25 => Etat::Soupcon,
                Etat::Soupcon if g.sus >= 0.6 => Etat::Enquete,
                Etat::Soupcon if g.sus < 0.1 => Etat::Retour,
                Etat::Enquete if g.sus >= 1.0 => Etat::Alerte,
                Etat::Enquete if g.t > 9.0 && vis == 0.0 => Etat::Retour,
                Etat::Alerte => Etat::Combat,
                Etat::Recherche if vis > 0.25 && g.sus >= 1.0 => Etat::Combat,
                Etat::Recherche if g.t > 18.0 => Etat::Retour,
                Etat::Combat if vis == 0.0 && g.t > 6.0 => Etat::Recherche,
                e => e,
            };
            if g.etat != avant { g.t = 0.0; if g.etat == Etat::Alerte { notes.push(format!("{} vous a repéré ! L'alerte est donnée.", crate::aeth_pnj::NAMES[w.kind as usize])); alertes.push(me); } if g.etat == Etat::Recherche { g.cherche = [g.vu[0], g.vu[2]]; } }
            if vis > 0.0 && g.etat == Etat::Combat { g.t = 0.0; }
            // ce qu'il fait
            g.coup_t -= dt; let fini;
            match g.etat {
                Etat::Patrouille => { self.aeth.folk[i] = w; self.aeth.gardes.insert(i, g); continue; } // rien de suspect : il suit sa ronde (on garde son soupçon en mémoire)
                Etat::Soupcon => { w.moving = false; w.yaw = (g.vu[0] - g.pos[0]).atan2(g.vu[2] - g.pos[2]); fini = false; } // il s'arrête et vous fixe
                Etat::Enquete => { fini = { let to = [g.vu[0], g.vu[2]]; self.pas_vers(&mut g, &mut w, to, 1.5, dt) }; if fini { w.yaw += dt * 1.2; } }
                Etat::Alerte | Etat::Combat => { { let to = [g.vu[0], g.vu[2]]; self.pas_vers(&mut g, &mut w, to, 4.4, dt) }; fini = false;
                    if flat(g.pos, me) < 1.8 && (me[1] - g.pos[1]).abs() < 2.0 && g.coup_t <= 0.0 { coups += if w.kind == 7 { 6.0 } else { 4.0 }; g.coup_t = 1.2; } }
                Etat::Recherche => { let arrive = { let to = g.cherche; self.pas_vers(&mut g, &mut w, to, 2.2, dt) }; // il fouille autour du dernier endroit connu
                    if arrive { let k = (g.t * 10.0) as i32; g.cherche = [g.vu[0] + (crate::noise::hash_float(w.seed as i32, k, 3, 5) - 0.5) * 12.0, g.vu[2] + (crate::noise::hash_float(w.seed as i32, k, 4, 5) - 0.5) * 12.0]; } fini = false; }
                Etat::Retour => { fini = { let to = [g.home[0], g.home[2]]; self.pas_vers(&mut g, &mut w, to, 1.4, dt) }; if fini || g.t > 25.0 { g.pos = g.home; w.yaw = g.home_yaw; } }
            }
            w.p = g.pos; w.pause = 1e9; // la ronde reste en suspens tant qu'il s'occupe de vous
            if g.etat == Etat::Retour && (fini || g.t > 25.0) && g.sus < 0.05 { w.pause = 0.0; w.moving = false; self.aeth.folk[i] = w; continue; } // de retour à sa ronde
            self.aeth.folk[i] = w; self.aeth.gardes.insert(i, g);
        }
        // l'alerte gagne les gardes à portée de voix : ils viennent fouiller
        for a in alertes { for (_, g) in self.aeth.gardes.iter_mut() { if flat(g.pos, a) < 24.0 && !matches!(g.etat, Etat::Combat | Etat::Alerte) { g.etat = Etat::Recherche; g.vu = a; g.cherche = [a[0], a[2]]; g.t = 0.0; g.sus = 1.0; } } }
        if coups > 0.0 { self.harm(coups, "Un garde d'Aethéria", true); }
        self.notes.extend(notes);
    }
    /// Le soupçon le plus haut parmi les gardes proches, et l'état le plus grave (pour l'écran).
    pub fn vigilance(&self) -> Option<(f64, Etat)> {
        let mut best: Option<(f64, Etat)> = None;
        for g in self.aeth.gardes.values() { if g.sus > 0.05 || matches!(g.etat, Etat::Soupcon | Etat::Enquete | Etat::Alerte | Etat::Combat | Etat::Recherche) { let r = (g.etat as u8, (g.sus * 100.0) as i32); if best.is_none_or(|b| r > (b.1 as u8, (b.0 * 100.0) as i32)) { best = Some((g.sus, g.etat)); } } }
        best
    }
    /// La touche de la lame d'Éther : élimination silencieuse de l'ennemi juste devant soi, s'il vous tourne le dos et
    /// ne vous a pas repéré. Rend ce qu'il faut afficher.
    pub fn blade_strike(&mut self) -> String {
        if self.aeth.blade == 0 { return "Vous n'avez pas de lame d'Éther.".into(); }
        if self.aeth.folk.is_empty() { return "La lame d'Éther se déploie… et se replie : personne à portée.".into(); }
        let me = self.player.p; let f = [self.player.yaw.sin(), self.player.yaw.cos()];
        let cible = self.aeth.folk.iter().enumerate().filter(|(_, w)| matches!(w.kind, 6 | 7 | 11) && w.pose == 0 && w.p[1] > -500.0 && flat(w.p, me) < 2.4 && (w.p[1] - me[1]).abs() < 1.5)
            .filter(|(_, w)| { let (dx, dz) = (w.p[0] - me[0], w.p[2] - me[2]); let n = dx.hypot(dz).max(1e-6); (f[0] * dx + f[1] * dz) / n > 0.55 }) // devant vous
            .min_by(|a, b| flat(a.1.p, me).total_cmp(&flat(b.1.p, me))).map(|(i, _)| i);
        let Some(i) = cible else { return "La lame d'Éther se déploie… personne à portée de lame.".into() };
        let w = &self.aeth.folk[i]; let gy = self.aeth.gardes.get(&i).map(|g| g.etat);
        let (dx, dz) = (me[0] - w.p[0], me[2] - w.p[2]); let n = dx.hypot(dz).max(1e-6); let dos = (w.yaw.sin() * dx + w.yaw.cos() * dz) / n < -0.2; // vous êtes dans son dos
        let name = crate::aeth_pnj::NAMES[w.kind as usize];
        if matches!(gy, Some(Etat::Combat | Etat::Alerte)) { return format!("{name} est sur ses gardes : la lame ne passe pas sa défense."); }
        if !dos { return format!("{name} vous fait face : il faut le prendre par derrière."); }
        if w.kind == 7 && self.aeth.blade < 2 { return "Son armure d'Éther dévie la lame : il faudra une lame stabilisée (niveau II).".into(); }
        // le coup : il s'effondre sans un bruit ; ceux qui sont tout près l'entendent tomber
        let at = w.p; let w = &mut self.aeth.folk[i]; w.pose = 3; w.roam = None; w.a = [at[0], at[2]]; w.b = w.a; w.speed = 0.0; w.pause = 0.0; w.moving = false; w.seed = w.seed.saturating_add(1_000_000); // (un corps : `seed` décalé)
        self.aeth.gardes.remove(&i);
        for g in self.aeth.gardes.values_mut() { if flat(g.pos, at) < 4.0 && matches!(g.etat, Etat::Patrouille | Etat::Soupcon) { g.etat = Etat::Enquete; g.vu = at; g.sus = g.sus.max(0.6); g.t = 0.0; } }
        if self.quest_state("a2_03").active() { self.camp_do("objectif a2_03.eliminer").ok(); }
        format!("Lame d'Éther : {name} neutralisé, sans un bruit.")
    }
    /// Les marques de vigilance au-dessus des gardes qui vous soupçonnent, tournées vers l'œil, d'autant plus grandes que
    /// le soupçon monte.
    pub fn marques(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let e = self.eye; let mut o = Vec::new();
        for (i, g) in &self.aeth.gardes { let Some(w) = self.aeth.folk.get(*i) else { continue };
            let name = match g.etat { Etat::Patrouille | Etat::Retour if g.sus < 0.05 => continue, Etat::Patrouille | Etat::Retour | Etat::Soupcon => "aethSoupcon", Etat::Enquete => "aethEnquete", _ => "aethAlerte" };
            let k = 0.8 + 0.5 * g.sus; let m = crate::view::trs(w.p[0], w.p[1] + 2.15 + 0.1 * (self.hours * 40.0).sin().abs(), w.p[2], (e[0] - w.p[0]).atan2(e[2] - w.p[2]), 0.0, k);
            o.push(crate::actors::Draw { m, r: md.part(name), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); }
        o
    }
}
