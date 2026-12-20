//! Faune simple : habitat, comportements, réactions au joueur. Mêmes règles et même suite aléatoire que le prototype.
use crate::actors::{Draw, Models};
use crate::blocks::*;
use crate::det::{cos, hypot2, sin};
use crate::mesher::VBuf;
use crate::noise::Rng;
use crate::player::Voxels;
use crate::view::{mul, roll_z, trs, M4};
pub const BIRD: f64 = 1.7; // à l'échelle réelle, un oiseau disparaît dans l'herbe et le feuillage
const MAX_DEER: usize = 5; const MAX_BIRDS: usize = 9;
/// Maillages, dans l'ordre du prototype.
pub fn parts() -> Vec<(&'static str, VBuf)> { crate::betes::deer() }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum DeerState { Graze, Walk, Flee }
#[derive(Clone, Debug)] pub struct Deer { pub p: [f64; 3], pub gy: f64, pub yaw: f64, pub state: DeerState, pub t: f64, pub phase: f64, pub head: f64, pub hoof: f64, pub speed: f64, blocked: u32, pub hp: f64, pub hit: f64 }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum BirdState { Fly, Perch, Gone }
#[derive(Clone, Debug)] pub struct Bird { pub p: [f64; 3], pub yaw: f64, pub state: BirdState, pub t: f64, pub v: [f64; 3], pub flap: f64, pub voice: usize, pub sing: f64, pub hop: f64, tg: [f64; 3], land: bool, scan: f64, surf: Option<f64>, stuck: f64 }
/// Ce que la faune fait entendre.
#[derive(Clone, Copy, Debug)] pub enum Ev { Bird([f64; 3], usize), Wings([f64; 3]), Hoof([f64; 3], bool), Alarm([f64; 3]), Call([f64; 3]) }
pub struct Fauna { rng: Rng, pub deer: Vec<Deer>, pub birds: Vec<Bird>, t: f64, day: f64, pub ev: Vec<Ev> }
pub(crate) fn ground(w: &impl Voxels, x: f64, z: f64, y0: f64) -> Option<f64> {
    let (fx, fz, base) = (x.floor() as i32, z.floor() as i32, y0.floor() as i32); let mut y = base + 2;
    while y > base - 22 && y > 1 {
        let b = w.get(fx, y, fz)?; if is_water(b) { return None; }
        if is_solid(b) && BLOCKS[b as usize].shape != Shape::Leaf { let k = &BLOCKS[b as usize]; return if k.cat == "wood" && k.name.contains("log") { None } else { Some((y + 1) as f64) }; } // un tronc d'arbre n'est pas un sol ; un plancher, si
        y -= 1;
    }
    None
}
/// Le corps tient-il là ? Pattes, flancs, tête et croupe doivent rester hors des blocs solides.
/// Sous terre : le sol et la voûte de la galerie autour de la hauteur `y0`, à la verticale de (x, z). Rien si la colonne
/// est pleine, noyée, sous la lave, ou ouverte sur le ciel (ce n'est plus une grotte).
pub(crate) fn cave_floor(w: &impl Voxels, x: f64, z: f64, y0: f64) -> Option<(f64, f64)> {
    let (fx, fz, base) = (x.floor() as i32, z.floor() as i32, y0.floor() as i32);
    let free = |y: i32| w.get(fx, y, fz).is_some_and(|b| !is_solid(b) && !is_water(b) && b != B::LAVA);
    let start = [1, 4, -2, 8, -6].into_iter().map(|d| base + d).find(|y| *y > 2 && free(*y))?;
    let mut lo = start; while lo > 2 && start - lo < 24 && free(lo - 1) { lo -= 1; }
    let under = w.get(fx, lo - 1, fz)?; if !is_solid(under) || under == B::MAGMA { return None; }
    let mut hi = start; while hi - start < 40 && free(hi + 1) { hi += 1; }
    if !w.get(fx, hi + 1, fz).is_some_and(is_solid) { return None; }
    Some((lo as f64, (hi + 1) as f64))
}
/// Un perchoir : feuillage, tronc, branche, chapeau de champignon géant, haut d'une clôture ou d'un muret. Une bête de
/// terre n'y naît pas et n'y reste pas.
pub(crate) fn perch(b: Id) -> bool { is_leaf(b) || { let n = crate::bois::sans(BLOCKS[b as usize].name).1; n.contains("_log") || n.ends_with("_branch") || n.starts_with("mushroom_cap") || n.starts_with("fence") || n.starts_with("stone_wall") || n == "iron_railing" } }
/// Quand le pas devant est barré : la direction praticable la plus proche du cap (seize essais tout autour, à un pas),
/// de préférence du côté `side` (±1), et l'endroit libre à un pas dans cette direction ; rien si la bête est enfermée.
/// Sans cela, une bête bloquée tournait d'un grand angle à chaque image et faisait la toupie.
pub(crate) fn way_out(w: &impl Voxels, p: [f64; 3], gy: f64, yaw: f64, tall: i32, side: f64) -> Option<(f64, [f64; 3])> {
    for i in 1..=8 { for s in [side, -side] { let a = yaw + s * i as f64 * std::f64::consts::PI / 8.0; let (nx, nz) = (p[0] + sin(a) * 0.8, p[2] + cos(a) * 0.8);
        if let Some(y) = ground(w, nx, nz, gy + 1.0) { if y - gy <= 1.05 && gy - y <= 3.0 && fits(w, nx, y.max(gy - 1.0), nz, a, tall) { return Some((a, [nx, y, nz])); } } } }
    None
}
/// Une bête de terre perchée dans un arbre ou sur une clôture (née là, ou poussée là) : l'endroit au sol, au pied du
/// perchoir ou juste à côté (une clôture n'a pas de place dessous), où la reposer.
pub(crate) fn rescue(w: &impl Voxels, p: [f64; 3], tall: i32) -> Option<[f64; 3]> {
    let under = w.get(p[0].floor() as i32, (p[1] - 0.5).floor() as i32, p[2].floor() as i32)?; if !perch(under) { return None; }
    for (dx, dz) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)] {
        let (x, z) = (p[0] + dx, p[2] + dz); let (fx, fz) = (x.floor() as i32, z.floor() as i32); let mut y = (p[1] - 0.5).floor() as i32 - if dx == 0.0 && dz == 0.0 { 1 } else { 0 };
        while y > p[1] as i32 - 48 && y > 1 { let Some(b) = w.get(fx, y, fz) else { break }; if is_water(b) { break; }
            if is_solid(b) && !perch(b) { let g = (y + 1) as f64; if fits(w, x, g, z, 0.0, tall) && !w.get(fx, y + 1, fz).is_some_and(is_solid) { return Some([x, g, z]); } break; } y -= 1; }
    }
    None
}
pub(crate) fn fits(w: &impl Voxels, x: f64, y: f64, z: f64, yaw: f64, h: i32) -> bool {
    let (s, c, yy) = (sin(yaw), cos(yaw), (y + 0.05).floor() as i32);
    for (f, l) in [(0.75, 0.0), (0.5, 0.25), (0.5, -0.25), (0.0, 0.25), (0.0, -0.25), (-0.6, 0.25), (-0.6, -0.25)] {
        let (bx, bz) = ((x + s * f + c * l).floor() as i32, (z + c * f - s * l).floor() as i32);
        // Une marche d'un bloc sous une patte (l'avant qui monte, l'arrière encore sur le rebord) ne gêne pas : le corps passe au-dessus.
        let base = match w.get(bx, yy, bz) { None => return false, Some(b) if is_water(b) => return false, Some(b) if is_solid(b) => yy + 1, _ => yy };
        for k in 0..h { match w.get(bx, base + k, bz) { None => return false, Some(b) => if is_solid(b) || is_water(b) { return false; } } }
    }
    true
}
fn turn(d: &mut Deer, w: &impl Voxels, yaw: f64) -> bool { if fits(w, d.p[0], d.gy, d.p[2], yaw, 2) { d.yaw = yaw; true } else { false } }
/// Dessus d'une colonne, feuillage compris ; le booléen dit si un oiseau y resterait visible.
fn top_at(w: &impl Voxels, x: f64, z: f64, y0: f64) -> Option<(f64, bool)> {
    let (fx, fz, base) = (x.floor() as i32, z.floor() as i32, y0.floor() as i32); let (mut deco, mut y) = (false, base + 26);
    while y > base - 26 && y > 1 {
        let b = w.get(fx, y, fz)?;
        if is_water(b) { return Some(((y + 1) as f64, false)); }
        if is_solid(b) { return Some(((y + 1) as f64, !deco)); }
        if b > 0 { deco = true; }
        y -= 1;
    }
    None
}
impl Fauna {
    /// Un grand fracas en `from` : les cerfs à moins de `r` détalent (le présage de la campagne).
    pub fn scare(&mut self, from: [f64; 3], r: f64) { for d in &mut self.deer { if (d.p[0] - from[0]).hypot(d.p[2] - from[2]) < r { d.state = DeerState::Flee; d.t = self.rng.range(5.0, 8.0); d.yaw = (d.p[0] - from[0]).atan2(d.p[2] - from[2]); } } }
    pub fn new(seed: i32) -> Self { Fauna { rng: Rng::new((seed ^ 0x51ed) as u32), deer: Vec::new(), birds: Vec::new(), t: 0.0, day: 1.0, ev: Vec::new() } }
    fn spawn_spot(&mut self, w: &impl Voxels, p: [f64; 3], a0: f64, a1: f64) -> Option<[f64; 3]> {
        let (a, d) = (self.rng.range(0.0, 6.283), self.rng.range(a0, a1)); let (x, z) = (p[0] + cos(a) * d, p[2] + sin(a) * d);
        ground(w, x, z, p[1]).map(|y| [x, y, z])
    }
    pub fn update(&mut self, dt: f64, w: &impl Voxels, p: [f64; 3], day: f64) {
        self.t += dt; self.day = day;
        if self.deer.len() < MAX_DEER && self.rng.next() < dt * 2.0 {
            let s = self.spawn_spot(w, p, 16.0, 60.0); let yaw = self.rng.range(0.0, 6.28);
            if let Some(s) = s { if fits(w, s[0], s[1], s[2], yaw, 2) { let t = self.rng.range(2.0, 7.0); let phase = self.rng.range(0.0, 6.0); self.deer.push(Deer { p: s, gy: s[1], yaw, state: DeerState::Graze, t, phase, head: 1.0, hoof: 0.0, speed: 0.0, blocked: 0, hp: crate::survival::DEER_HP, hit: 0.0 }); } }
        }
        // Les oiseaux arrivent en vol, en petits groupes, puis se posent à découvert.
        if day > 0.25 && self.birds.len() < MAX_BIRDS - 2 && self.rng.next() < dt * 1.2 { self.flock(w, p); }
        let mut deer = std::mem::take(&mut self.deer); for d in deer.iter_mut() { self.step_deer(d, dt, w, p); }
        deer.retain(|d| hypot2(d.p[0] - p[0], d.p[2] - p[2]) < 92.0 && w.get(d.p[0].floor() as i32, d.p[1].floor() as i32, d.p[2].floor() as i32).is_some()); self.deer = deer;
        let mut birds = std::mem::take(&mut self.birds); for b in birds.iter_mut() { self.step_bird(b, dt, w, p); }
        birds.retain(|b| b.state != BirdState::Gone && hypot2(b.p[0] - p[0], b.p[2] - p[2]) < 82.0); self.birds = birds;
    }
    fn step_deer(&mut self, d: &mut Deer, dt: f64, w: &impl Voxels, p: [f64; 3]) {
        d.hit = (d.hit - dt).max(0.0); let r = &mut self.rng; let dist = hypot2(d.p[0] - p[0], d.p[2] - p[2]);
        if dist < 4.5 && d.state != DeerState::Flee { // on peut approcher un cerf calme à quelques pas
            d.state = DeerState::Flee; d.t = r.range(3.0, 5.0); self.ev.push(Ev::Alarm(d.p)); let a = (d.p[0] - p[0]).atan2(d.p[2] - p[2]);
            for o in [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6] { if turn(d, w, a + o) { break; } }
        }
        d.t -= dt;
        if d.t <= 0.0 { if d.state == DeerState::Graze { d.state = DeerState::Walk; d.t = r.range(3.0, 8.0); let y = d.yaw + r.range(-1.3, 1.3); turn(d, w, y); } else { d.state = DeerState::Graze; d.t = r.range(3.0, 9.0); } }
        let sp = match d.state { DeerState::Flee => 6.0, DeerState::Walk => 1.3, DeerState::Graze => 0.0 };
        if d.state == DeerState::Graze && r.next() < dt * 0.05 { self.ev.push(Ev::Call(d.p)); }
        if sp != 0.0 { d.hoof -= dt * (2.2 + sp * 1.1); if d.hoof <= 0.0 { d.hoof = 1.0; self.ev.push(Ev::Hoof(d.p, sp > 3.0)); } }
        d.speed = sp; d.head += ((if d.state == DeerState::Graze { 1.0 } else { 0.0 }) - d.head) * (dt * 3.0).min(1.0);
        if sp != 0.0 {
            d.phase += dt * (3.0 + sp * 2.0);
            let (sy, cy) = (sin(d.yaw), cos(d.yaw)); let (nx, nz, base) = (d.p[0] + sy * sp * dt, d.p[2] + cy * sp * dt, d.gy);
            // Le corps se pose sur le sol le plus haut sous ses pattes : il monte et descend un bloc sans entrer dedans.
            let (gc, gf, gr) = (ground(w, nx, nz, base), ground(w, nx + sy * 0.8, nz + cy * 0.8, base), ground(w, nx - sy * 0.65, nz - cy * 0.65, base));
            let y = match (gc, gf, gr) { (Some(a), Some(b), Some(c)) => Some(a.max(b).max(c)), _ => None };
            match y {
                Some(y) if (y - base).abs() <= 1.0 && fits(w, nx, y, nz, d.yaw, 2) => { d.p[0] = nx; d.p[2] = nz; d.gy = y; d.blocked = 0; }
                _ => {
                    // Longer l'obstacle par le cap libre le plus proche avant de tourner au hasard : une biche ne reste pas collée au mur.
                    let mut moved = false;
                    for k in [0.44, -0.44, 0.87, -0.87, 1.31, -1.31, 1.75, -1.75] { let yaw = d.yaw + k; let (nx, nz) = (d.p[0] + sin(yaw) * sp * dt, d.p[2] + cos(yaw) * sp * dt);
                        if let Some(y) = ground(w, nx, nz, base) { if (y - base).abs() <= 1.0 && fits(w, nx, y, nz, yaw, 2) { d.p[0] = nx; d.p[2] = nz; d.gy = y; d.yaw += k * 0.6; d.blocked = 0; moved = true; break; } } }
                    if !moved { d.blocked += 1; if let Some((y, q)) = way_out(w, d.p, d.gy, d.yaw, 2, if r.next() < 0.5 { 1.0 } else { -1.0 }) { if !fits(w, d.p[0], d.gy, d.p[2], y, 2) { d.p = q; d.gy = q[1]; } d.yaw = y; } else { d.blocked = d.blocked.max(40); } } if d.blocked > 40 { d.state = DeerState::Graze; d.t = r.range(1.0, 3.0); d.blocked = 0; } }
            }
            d.p[1] += (d.gy - d.p[1]) * (dt * 9.0).min(1.0);
        }
    }
    /// Pose un cerf calme à un endroit précis (bancs d'essai, captures).
    pub fn put(&mut self, p: [f64; 3], yaw: f64) { self.deer.push(Deer { p, gy: p[1], yaw, state: DeerState::Graze, t: 30.0, phase: 0.0, head: 1.0, hoof: 0.0, speed: 0.0, blocked: 0, hp: crate::survival::DEER_HP, hit: 0.0 }); }
    /// Un coup porté au cerf `i` depuis `from` : il fuit, ou tombe. Vrai s'il est mort (il disparaît alors).
    pub fn strike(&mut self, i: usize, dmg: f64, from: [f64; 3]) -> bool {
        let Some(d) = self.deer.get_mut(i) else { return false }; d.hp -= dmg; d.hit = 0.3;
        if d.hp <= 0.0 { self.deer.remove(i); return true; }
        d.state = DeerState::Flee; d.t = self.rng.range(4.0, 6.0); d.yaw = (d.p[0] - from[0]).atan2(d.p[2] - from[2]); self.ev.push(Ev::Alarm(d.p)); false
    }
    fn flock(&mut self, w: &impl Voxels, p: [f64; 3]) {
        let r = &mut self.rng; let (a, d) = (r.range(0.0, 6.283), r.range(18.0, 36.0)); let (cx, cz) = (p[0] + cos(a) * d, p[2] + sin(a) * d);
        let Some(top) = top_at(w, cx, cz, p[1]) else { return };
        let n = 1 + (r.next() * 3.0).floor() as usize;
        for _ in 0..n {
            let r = &mut self.rng; let pp = [cx + r.range(-2.0, 2.0), top.0 + r.range(7.0, 13.0), cz + r.range(-2.0, 2.0)]; let yaw = r.range(0.0, 6.28); let flap = r.range(0.0, 6.0); let voice = (r.next() * 3.0).floor() as usize; let sing = r.range(1.0, 5.0);
            let mut b = Bird { p: pp, yaw, state: BirdState::Fly, t: 0.0, v: [0.0; 3], flap, voice, sing, hop: 0.0, tg: pp, land: false, scan: 0.0, surf: None, stuck: 0.0 };
            if w.get(pp[0].floor() as i32, (pp[1] + 0.1).floor() as i32, pp[2].floor() as i32) != Some(0) { continue; }
            self.goal(&mut b, w, p); self.birds.push(b);
        }
    }
    /// Cherche un perchoir dégagé, autour du joueur un essai sur deux ; à défaut, l'oiseau poursuit son vol.
    fn goal(&mut self, b: &mut Bird, w: &impl Voxels, p: [f64; 3]) {
        let r = &mut self.rng;
        for i in 0..12 {
            let c = if i % 2 != 0 { b.p } else { p }; let (a, d) = (r.range(0.0, 6.283), r.range(8.0, 24.0)); let (x, z) = ((c[0] + cos(a) * d).floor() + 0.5, (c[2] + sin(a) * d).floor() + 0.5);
            if let Some((y, clear)) = top_at(w, x, z, b.p[1]) { if clear && hypot2(x - p[0], z - p[2]) > 4.0 && (y < p[1] + 9.0 || i > 9) { b.tg = [x, y, z]; b.land = true; return; } }
        }
        let a = r.range(0.0, 6.283); let top = top_at(w, b.p[0], b.p[2], b.p[1]);
        b.tg = [b.p[0] + cos(a) * 24.0, top.map_or(b.p[1], |t| t.0) + 8.0, b.p[2] + sin(a) * 24.0]; b.land = false;
    }
    fn step_bird(&mut self, b: &mut Bird, dt: f64, w: &impl Voxels, p: [f64; 3]) {
        let dist = hypot2(b.p[0] - p[0], b.p[2] - p[2]);
        if b.state == BirdState::Perch {
            let r = &mut self.rng; b.t -= dt; b.sing -= dt; b.hop = (b.hop - dt * 5.0).max(0.0);
            if b.sing <= 0.0 { b.sing = r.range(3.0, 9.0); if self.day > 0.25 { self.ev.push(Ev::Bird(b.p, b.voice)); } b.hop = 0.6; }
            if r.next() < dt * 0.5 { b.yaw += r.range(-1.5, 1.5); b.hop = 1.0; }
            if dist < 3.5 || (b.t <= 0.0 && self.day > 0.25) { b.state = BirdState::Fly; self.ev.push(Ev::Wings(b.p)); self.goal(b, w, p); b.v[1] = 3.5; }
            return;
        }
        b.flap += dt * 30.0; b.scan -= dt;
        if b.scan <= 0.0 { b.scan = 0.25; let top = top_at(w, b.p[0], b.p[2], b.p[1]); b.surf = Some(match top { Some(t) => t.0, None => b.surf.unwrap_or(b.p[1]) }); }
        let (dx, dz) = (b.tg[0] - b.p[0], b.tg[2] - b.p[2]); let h = hypot2(dx, dz); let sp = (1.6 + h * 1.4).min(6.5); let cruise = (b.surf.unwrap() + 3.5).max(b.tg[1] + if h > 7.0 { 3.5 } else { 0.0 });
        let k = (dt * 3.2).min(1.0); let want = if h < 2.5 { b.tg[1] + 0.1 - b.p[1] } else { cruise - b.p[1] }; let hh = if h != 0.0 { h } else { 1.0 };
        b.v[0] += (dx / hh * sp - b.v[0]) * k; b.v[2] += (dz / hh * sp - b.v[2]) * k; b.v[1] += ((want * 1.8).min(4.5).max(-4.0) - b.v[1]) * k;
        let (nx, ny, nz) = (b.p[0] + b.v[0] * dt, b.p[1] + b.v[1] * dt, b.p[2] + b.v[2] * dt); let solid = |c: Option<crate::blocks::Id>| c.is_some_and(|c| c > 0 && is_solid(c));
        // Un obstacle devant : l'oiseau monte au lieu de traverser.
        if solid(w.get(nx.floor() as i32, (ny + 0.1).floor() as i32, nz.floor() as i32)) {
            if solid(w.get(b.p[0].floor() as i32, (b.p[1] + 0.1 + 5.0 * dt).floor() as i32, b.p[2].floor() as i32)) { b.v[0] *= -1.0; b.v[2] *= -1.0; b.surf = Some(b.p[1]); } else { b.v[1] = 5.0; b.p[1] += 5.0 * dt; }
            b.stuck += dt; if b.stuck > 2.5 { b.state = BirdState::Gone; } return;
        }
        b.stuck = 0.0; b.p = [nx, ny, nz]; if h > 0.3 { b.yaw = b.v[0].atan2(b.v[2]); }
        if h < 0.5 && (b.tg[1] - b.p[1]).abs() < 0.6 {
            if b.land && w.get(b.tg[0].floor() as i32, b.tg[1].floor() as i32, b.tg[2].floor() as i32) == Some(0) { b.p = b.tg; b.state = BirdState::Perch; b.t = self.rng.range(5.0, 16.0); b.v = [0.0; 3]; return; }
            self.goal(b, w, p);
        }
    }
    /// Ce que le rendu doit dessiner : une matrice par morceau.
    pub fn draws(&self, md: &Models) -> Vec<Draw> {
        let mut out = Vec::with_capacity(self.deer.len() * 6 + self.birds.len() * 3);
        let hurt = std::cell::Cell::new(0.0f32); let mut put = |n: &str, m: M4| out.push(Draw { m, r: md.part(n), view: false, local: false, hero: false, dynamic: false, hurt: hurt.get() });
        for d in &self.deer {
            hurt.set((d.hit / 0.3).clamp(0.0, 1.0) as f32);
            let fl = crate::wild::flinch(d.hit); let base = trs(d.p[0], d.p[1] + fl * 0.5, d.p[2], d.yaw, -fl * 0.8, 1.0); let s = if d.speed != 0.0 { sin(d.phase) * 0.75 } else { 0.0 }; const HIP: f64 = 0.72;
            put("deerBody", mul(&base, &trs(0.0, HIP, 0.0, 0.0, 0.0, 1.0))); put("deerHead", mul(&base, &trs(0.0, HIP + 0.28, 0.45, 0.0, 0.42 + 1.05 * d.head, 1.0)));
            for (x, z, a) in [(-0.13, 0.44, s), (0.13, 0.44, -s), (-0.13, -0.44, -s), (0.13, -0.44, s)] { put("deerLeg", mul(&base, &trs(x, HIP, z, 0.0, a, 1.0))); }
        }
        for b in &self.birds {
            let base = trs(b.p[0], b.p[1] + 0.1 + b.hop * 0.14, b.p[2], b.yaw, 0.0, 1.0); let f = if b.state == BirdState::Fly { sin(b.flap) } else { -1.25 };
            put("bird", base); put("wing", mul(&base, &mul(&trs(0.055 * BIRD, 0.08 * BIRD, 0.0, 0.0, 0.0, 1.0), &roll_z(f)))); put("wing", mul(&base, &mul(&trs(-0.055 * BIRD, 0.08 * BIRD, 0.0, 0.0, 0.0, 1.0), &roll_z(std::f64::consts::PI - f))));
        }
        out
    }
}
