//! Particules : des éclats quand un bloc cède, des copeaux sous l'outil, la poussière soulevée par la course, les gerbes
//! d'eau, les feuilles qui tombent des arbres, la fumée et les braises des feux. Simulées ici (pesanteur, air, rebond sur le
//! sol), dessinées par le moteur en petits carrés tournés vers la caméra, éclairés comme le reste.
use crate::blocks::{is_solid, is_water, Id, BLOCKS};
use crate::noise::Rng;
use crate::player::Voxels;

/// Ce que fait une particule : comment elle tombe et à quoi elle ressemble (le shader lit ce numéro).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sorte { Eclat = 0, Poussiere = 1, Goutte = 2, Feuille = 3, Fumee = 4, Braise = 5, /** la traînée d'une arme qui fend l'air */ Trainee = 6, /** étincelle d'un choc sur le métal ou la pierre */ Etincelle = 7 }
#[derive(Clone, Copy, Debug)]
pub struct Particule { pub p: [f64; 3], pub v: [f64; 3], pub age: f64, pub vie: f64, pub taille: f32, pub couleur: [f32; 4], pub sorte: Sorte, pub tour: f32 }
/// Au plus autant de particules à la fois : au-delà, les plus vieilles laissent la place.
pub const MAX: usize = 3000;
/// Une particule pour le moteur : position et taille, couleur, sorte, rotation, âge relatif (12 nombres).
pub const FLOATS: usize = 12;
pub struct Particules { pub toutes: Vec<Particule>, rng: Rng, pub t_feuilles: f64, pub t_feux: f64, feux: Vec<([i32; 3], bool)> }
impl Default for Particules { fn default() -> Self { Self::new() } }
impl Particules {
    pub fn new() -> Self { Particules { toutes: Vec::new(), rng: Rng::new(0x5eed_9a27), t_feuilles: 0.0, t_feux: 0.0, feux: Vec::new() } }
    fn r(&mut self, a: f64, b: f64) -> f64 { self.rng.range(a, b) }
    fn pousse(&mut self, p: Particule) { if self.toutes.len() >= MAX { self.toutes.remove(0); } self.toutes.push(p); }
    /// Un bloc cède : une gerbe d'éclats de sa couleur, qui sautent, retombent et rebondissent.
    pub fn eclats(&mut self, c: [i32; 3], b: Id, n: usize) {
        let col = crate::mesher::far_albedo(b, 0); let liquide = is_water(b); if liquide { return; }
        for _ in 0..n {
            let p = [c[0] as f64 + self.r(0.15, 0.85), c[1] as f64 + self.r(0.15, 0.85), c[2] as f64 + self.r(0.15, 0.85)];
            let v = [self.r(-2.2, 2.2), self.r(1.5, 4.5), self.r(-2.2, 2.2)]; let k = self.r(0.8, 1.15) as f32;
            let vie = self.r(0.7, 1.4); let t = self.r(0.07, 0.15) as f32; let tour = self.r(0.0, 6.28) as f32;
            self.pousse(Particule { p, v, age: 0.0, vie, taille: t, couleur: [col[0] as f32 * k, col[1] as f32 * k, col[2] as f32 * k, 1.0], sorte: Sorte::Eclat, tour });
        }
    }
    /// L'outil frappe : quelques copeaux là où il touche.
    pub fn copeaux(&mut self, c: [i32; 3], b: Id, de: [f64; 3]) {
        let col = crate::mesher::far_albedo(b, 0); if is_water(b) { return; }
        let centre = [c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5]; let d = norm([de[0] - centre[0], de[1] - centre[1], de[2] - centre[2]]);
        for _ in 0..3 {
            let p = [centre[0] + d[0] * 0.52 + self.r(-0.25, 0.25), centre[1] + d[1] * 0.52 + self.r(-0.25, 0.25), centre[2] + d[2] * 0.52 + self.r(-0.25, 0.25)];
            let v = [d[0] * 1.6 + self.r(-1.0, 1.0), self.r(1.0, 2.6), d[2] * 1.6 + self.r(-1.0, 1.0)];
            let (vie, t, tour) = (self.r(0.4, 0.8), self.r(0.04, 0.08) as f32, self.r(0.0, 6.28) as f32);
            self.pousse(Particule { p, v, age: 0.0, vie, taille: t, couleur: [col[0] as f32, col[1] as f32, col[2] as f32, 1.0], sorte: Sorte::Eclat, tour });
        }
    }
    /// La poussière d'un pas appuyé (course, réception) sur un sol meuble.
    pub fn poussiere(&mut self, p: [f64; 3], b: Id, n: usize) {
        let col = crate::mesher::far_albedo(b, 0);
        for _ in 0..n { let q = [p[0] + self.r(-0.3, 0.3), p[1] + 0.05, p[2] + self.r(-0.3, 0.3)]; let v = [self.r(-0.6, 0.6), self.r(0.3, 0.9), self.r(-0.6, 0.6)];
            let (vie, t) = (self.r(0.6, 1.1), self.r(0.12, 0.22) as f32); let tour = self.r(0.0, 6.28) as f32;
            self.pousse(Particule { p: q, v, age: 0.0, vie, taille: t, couleur: [col[0] as f32 * 1.1, col[1] as f32 * 1.1, col[2] as f32 * 1.1, 0.45], sorte: Sorte::Poussiere, tour }); }
    }
    /// Une gerbe d'eau : on y tombe, on y plonge.
    pub fn gerbe(&mut self, p: [f64; 3], force: f64) {
        let n = (8.0 + 18.0 * force.min(1.5)) as usize;
        for _ in 0..n { let a = self.r(0.0, 6.28); let s = self.r(0.8, 2.6) * force.max(0.4); let v = [a.cos() * s, self.r(2.0, 4.5) * force.max(0.5), a.sin() * s];
            let (vie, t) = (self.r(0.5, 1.0), self.r(0.05, 0.1) as f32);
            self.pousse(Particule { p: [p[0], p[1] + 0.1, p[2]], v, age: 0.0, vie, taille: t, couleur: [0.75, 0.88, 0.95, 0.8], sorte: Sorte::Goutte, tour: 0.0 }); }
    }
    /// La traînée d'une arme : un point lumineux bref là où passe la lame (une suite de points dessine l'arc).
    pub fn trainee(&mut self, p: [f64; 3], couleur: [f32; 3], lourd: bool) {
        let vie = if lourd { 0.18 } else { 0.12 }; let t = if lourd { 0.06 } else { 0.045 };
        self.pousse(Particule { p, v: [0.0; 3], age: 0.0, vie, taille: t, couleur: [couleur[0], couleur[1], couleur[2], 0.4], sorte: Sorte::Trainee, tour: 0.0 });
    }
    /// Un choc sur le métal, la pierre, une armure : des étincelles qui jaillissent à l'opposé du coup et retombent.
    pub fn etincelles(&mut self, p: [f64; 3], dir: [f64; 3], n: usize) {
        for _ in 0..n { let v = [dir[0] * self.r(1.5, 4.0) + self.r(-2.5, 2.5), self.r(0.8, 4.0), dir[2] * self.r(1.5, 4.0) + self.r(-2.5, 2.5)];
            let (vie, t) = (self.r(0.18, 0.42), self.r(0.025, 0.045) as f32); self.pousse(Particule { p, v, age: 0.0, vie, taille: t, couleur: [1.0, 0.7, 0.3, 1.0], sorte: Sorte::Etincelle, tour: 0.0 }); }
    }
    /// Un coup qui porte sur la chair, le bois, l'os : une petite bouffée de poussière et quelques éclats, sans plus.
    pub fn bouffee(&mut self, p: [f64; 3], dir: [f64; 3], couleur: [f32; 3], n: usize) {
        for _ in 0..n { let v = [dir[0] * self.r(0.4, 1.6) + self.r(-0.6, 0.6), self.r(0.2, 1.2), dir[2] * self.r(0.4, 1.6) + self.r(-0.6, 0.6)]; let (vie, t, tour) = (self.r(0.25, 0.5), self.r(0.08, 0.15) as f32, self.r(0.0, 6.28) as f32);
            let q = [p[0] + self.r(-0.1, 0.1), p[1] + self.r(-0.15, 0.15), p[2] + self.r(-0.1, 0.1)]; self.pousse(Particule { p: q, v, age: 0.0, vie, taille: t, couleur: [couleur[0], couleur[1], couleur[2], 0.5], sorte: Sorte::Poussiere, tour }); }
    }
    /// Un coup abattu au sol : une onde de poussière qui s'étale en anneau, et des éclats du sol.
    pub fn onde(&mut self, p: [f64; 3], sol: Id, force: f64) {
        let col = crate::mesher::far_albedo(sol, 0); let n = (14.0 + 10.0 * force) as usize;
        for k in 0..n { let a = k as f64 / n as f64 * 6.283 + self.r(-0.1, 0.1); let s = self.r(2.5, 4.5) * force.sqrt(); let (vie, t, tour) = (self.r(0.4, 0.8), self.r(0.16, 0.3) as f32, self.r(0.0, 6.28) as f32);
            let vy = self.r(0.2, 0.7); self.pousse(Particule { p: [p[0] + a.sin() * 0.3, p[1] + 0.08, p[2] + a.cos() * 0.3], v: [a.sin() * s, vy, a.cos() * s], age: 0.0, vie, taille: t, couleur: [col[0] as f32 * 1.1, col[1] as f32 * 1.1, col[2] as f32 * 1.1, 0.55], sorte: Sorte::Poussiere, tour }); }
        if sol != 0 && !is_water(sol) { let c = [p[0].floor() as i32, p[1].floor() as i32 - 1, p[2].floor() as i32]; self.eclats(c, sol, 8); for q in self.toutes.iter_mut().rev().take(8) { q.p[1] = p[1] + 0.1; } }
    }
    /// Le monde autour du joueur : des feuilles se détachent des arbres et tombent en tournoyant ; les feux fument, les braises
    /// montent. On tire quelques cases au hasard à chaque image plutôt que de tout parcourir.
    pub fn ambiance(&mut self, w: &impl Voxels, autour: [f64; 3], dt: f64, vent: f64, nuit: f64) {
        self.t_feuilles -= dt;
        while self.t_feuilles <= 0.0 {
            self.t_feuilles += 0.06;
            let q = [autour[0] + self.r(-14.0, 14.0), autour[1] + self.r(-2.0, 12.0), autour[2] + self.r(-14.0, 14.0)]; let c = [q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32];
            let (Some(b), Some(sous)) = (w.get(c[0], c[1], c[2]), w.get(c[0], c[1] - 1, c[2])) else { continue };
            if crate::blocks::is_leaf(b) && sous == 0 && self.rng.next() < 0.35 {
                let col = crate::mesher::far_albedo(b, 0); let automne = self.rng.next() < 0.25; let k = self.r(0.85, 1.15) as f32;
                let couleur = if automne { [0.55 * k, 0.32 * k, 0.08 * k, 1.0] } else { [col[0] as f32 * k, col[1] as f32 * k, col[2] as f32 * k, 1.0] };
                let (vie, t, tour) = (self.r(5.0, 9.0), self.r(0.08, 0.13) as f32, self.r(0.0, 6.28) as f32);
                self.pousse(Particule { p: [q[0], c[1] as f64 - 0.05, q[2]], v: [vent * 0.6, -0.4, vent * 0.25], age: 0.0, vie, taille: t, couleur, sorte: Sorte::Feuille, tour });
            }
        }
        // Les feux à portée : cherchés une fois par seconde (un cube de 33 × 17 × 33 cases), puis chacun fume en continu.
        self.t_feux -= dt;
        if self.t_feux <= 0.0 {
            self.t_feux = 1.0; self.feux.clear(); let c0 = [autour[0].floor() as i32, autour[1].floor() as i32, autour[2].floor() as i32];
            for y in c0[1] - 8..=c0[1] + 8 { for z in c0[2] - 16..=c0[2] + 16 { for x in c0[0] - 16..=c0[0] + 16 {
                let Some(b) = w.get(x, y, z) else { continue }; if b == 0 { continue; } let n = BLOCKS[b as usize].name;
                let feu = n.starts_with("campfire") || n.starts_with("brazier") || n.contains("fireplace") || n == "long_hearth" || n.starts_with("chimney");
                if feu && !n.ends_with("_out") && !n.contains("unlit") && self.feux.len() < 24 { self.feux.push(([x, y, z], n.starts_with("chimney"))); }
            } } }
        }
        for k in 0..self.feux.len() {
            let (c, cheminee) = self.feux[k]; let haut = c[1] as f64 + if cheminee { 1.05 } else { 0.6 };
            if self.rng.next() < dt * 14.0 { let p = [c[0] as f64 + self.r(0.3, 0.7), haut, c[2] as f64 + self.r(0.3, 0.7)];
                let (vie, t, tour) = (self.r(3.5, 6.5), self.r(0.3, 0.5) as f32, self.r(0.0, 6.28) as f32); let g = self.r(0.36, 0.5) as f32;
                let v = [vent * 0.3 + self.r(-0.1, 0.1), self.r(0.6, 1.0), self.r(-0.1, 0.1)]; self.pousse(Particule { p, v, age: 0.0, vie, taille: t, couleur: [g, g, g * 1.03, 0.6], sorte: Sorte::Fumee, tour }); }
            if !cheminee && self.rng.next() < dt * (2.5 + 2.5 * nuit) { let p = [c[0] as f64 + self.r(0.35, 0.65), haut, c[2] as f64 + self.r(0.35, 0.65)];
                let vie = self.r(1.0, 2.2); let v = [self.r(-0.3, 0.3), self.r(1.2, 2.4), self.r(-0.3, 0.3)];
                self.pousse(Particule { p, v, age: 0.0, vie, taille: 0.035, couleur: [1.0, 0.45, 0.1, 1.0], sorte: Sorte::Braise, tour: 0.0 }); }
        }
    }
    /// Un pas de simulation : pesanteur et air selon la sorte ; un éclat rebondit sur le sol puis s'y couche ; une feuille
    /// tournoie et se pose ; la fumée monte, s'élargit et se dissipe.
    pub fn avance(&mut self, w: &impl Voxels, dt: f64, vent: f64) {
        let rng = &mut self.rng;
        for q in self.toutes.iter_mut() {
            q.age += dt;
            match q.sorte {
                Sorte::Trainee => {}
                Sorte::Etincelle => { q.v[1] -= 14.0 * dt; let k = 1.0 - 1.5 * dt; q.v[0] *= k; q.v[2] *= k; }
                Sorte::Eclat | Sorte::Goutte => { q.v[1] -= 18.0 * dt; let k = 1.0 - 0.8 * dt; q.v[0] *= k; q.v[2] *= k; }
                Sorte::Poussiere => { q.v[1] -= 0.6 * dt; let k = 1.0 - 2.5 * dt; for v in q.v.iter_mut() { *v *= k; } q.taille *= 1.0 + 0.8 * dt as f32; }
                Sorte::Feuille => { let t = q.age * 2.3 + q.tour as f64; q.v = [vent * 0.6 + t.sin() * 0.55, -0.55 + (t * 1.7).cos() * 0.15, vent * 0.25 + (t * 0.8).cos() * 0.4]; q.tour += (dt * 2.4) as f32; }
                Sorte::Fumee => { q.v[1] += 0.12 * dt; q.v[0] += (vent * 0.5 - q.v[0]) * dt * 0.6 + rng.range(-0.15, 0.15) * dt; q.taille *= 1.0 + 0.55 * dt as f32; q.tour += (dt * 0.4) as f32; }
                Sorte::Braise => { q.v[1] -= 0.4 * dt; q.v[0] += rng.range(-1.5, 1.5) * dt; q.v[2] += rng.range(-1.5, 1.5) * dt; }
            }
            let n = [q.p[0] + q.v[0] * dt, q.p[1] + q.v[1] * dt, q.p[2] + q.v[2] * dt];
            let plein = w.get(n[0].floor() as i32, (n[1] - q.taille as f64 * 0.5).floor() as i32, n[2].floor() as i32).is_some_and(|b| b != 0 && is_solid(b) || is_water(b) && q.sorte == Sorte::Goutte);
            if plein && q.v[1] < 0.0 && !matches!(q.sorte, Sorte::Fumee | Sorte::Braise | Sorte::Trainee) {
                if q.sorte == Sorte::Etincelle { q.age = q.vie; continue; }
                if q.sorte == Sorte::Goutte { q.age = q.vie; continue; }
                q.v = [q.v[0] * 0.45, -q.v[1] * 0.3, q.v[2] * 0.45]; if q.v[1].abs() < 0.6 { q.v = [0.0; 3]; } // posé
                q.tour += 0.7;
            } else { q.p = n; }
        }
        self.toutes.retain(|q| q.age < q.vie);
    }
    /// Pour le moteur : la plus proche d'abord n'importe pas (les carrés se mélangent) ; l'opacité baisse en fin de vie.
    pub fn donnees(&self, oeil: [f64; 3], portee: f64) -> Vec<f32> {
        let mut o = Vec::with_capacity(self.toutes.len() * FLOATS);
        for q in &self.toutes {
            let d = [q.p[0] - oeil[0], q.p[1] - oeil[1], q.p[2] - oeil[2]]; if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > portee * portee { continue; }
            let f = (q.age / q.vie) as f32; let a = q.couleur[3] * match q.sorte { Sorte::Fumee => (f * 6.0).min(1.0) * (1.0 - f), Sorte::Feuille => 1.0 - ((f - 0.9) * 10.0).max(0.0), Sorte::Trainee => (1.0 - f) * (1.0 - f), _ => 1.0 - (f - 0.75).max(0.0) * 4.0 };
            o.extend_from_slice(&[q.p[0] as f32, q.p[1] as f32, q.p[2] as f32, q.taille, q.couleur[0], q.couleur[1], q.couleur[2], a.max(0.0), q.sorte as u8 as f32, q.tour, f, 0.0]);
        }
        o
    }
}
fn norm(v: [f64; 3]) -> [f64; 3] { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9); [v[0] / l, v[1] / l, v[2] / l] }
