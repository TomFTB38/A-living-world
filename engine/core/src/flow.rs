//! Eau qui coule : un petit automate cellulaire. Une source garde le niveau 8 ; chaque case voisine perd un niveau,
//! l'eau descend d'abord et ne s'étale que sur un support. Seules les cases proches d'un changement sont calculées.
//!
//! La lave suit les mêmes règles, à son rythme : elle avance cinq fois moins vite et perd deux niveaux par case (elle ne
//! s'étale qu'à trois cases de sa source) ; au contact de l'eau, sa source se fige en obsidienne, sa coulée en pierre.
use crate::blocks::*;
use crate::player::Voxels;
use std::collections::HashSet;
pub const STEP: f64 = 0.16; // secondes entre deux avancées
const PER_STEP: usize = 700; const MAX_CELLS: usize = 400000;
type P = (i32, i32, i32);
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
#[derive(Default)] pub struct Flow { dirty: HashSet<P>, t: f64, cells: usize, pub last: Option<[f64; 3]>, pub quiet: f64, /** la lave : ses cases à recalculer, son pas */ lava: HashSet<P>, lt: f64 }
/// Le pas de la lave (s).
pub const LAVA_STEP: f64 = 0.8;
fn lava_free(b: Id) -> bool { b == 0 || (is_deco(b) && !is_solid(b) && !is_water(b) && !is_lava(b) && !is_aquatic(b)) }
fn replaceable(b: Id) -> bool { b == 0 || (is_deco(b) && !is_solid(b) && emit(b) == 0 && !is_aquatic(b)) || (is_water(b) && b != B::WATER) }
impl Flow {
    /// Un bloc a changé : lui et ses voisins doivent être recalculés.
    pub fn touch(&mut self, x: i32, y: i32, z: i32) { for p in [(x, y, z), (x + 1, y, z), (x - 1, y, z), (x, y, z + 1), (x, y, z - 1), (x, y + 1, z), (x, y - 1, z)] { self.dirty.insert(p); self.lava.insert(p); } }
    pub fn busy(&self) -> bool { !self.dirty.is_empty() || !self.lava.is_empty() }
    /// Niveau que cette case devrait avoir.
    fn want(w: &impl Voxels, p: P) -> u8 {
        let (x, y, z) = p;
        if w.get(x, y + 1, z).is_some_and(is_water) { return 7; } // l'eau qui tombe reste haute : elle s'étalera en bas
        let mut best = 0;
        for (dx, dz) in SIDES {
            let Some(n) = w.get(x + dx, y, z + dz) else { continue }; let l = water_level(n); if l <= 1 { continue; }
            // L'eau sans support tombe au lieu de s'étaler ; une source alimente toujours ses voisins.
            let under = w.get(x + dx, y - 1, z + dz).unwrap_or(1); if l < 8 && replaceable(under) { continue; }
            best = best.max(l - 1);
        }
        best
    }
    /// Le niveau de lave que cette case devrait avoir : 7 sous de la lave (elle tombe), sinon celui d'une voisine moins deux
    /// (une coulée sans appui, ou qui tombe dans une autre coulée, ne s'étale pas : elle tombe).
    fn lava_want(w: &impl Voxels, p: P) -> u8 {
        let (x, y, z) = p; if w.get(x, y + 1, z).is_some_and(is_lava) { return 7; }
        let mut best = 0;
        for (dx, dz) in SIDES { let Some(n) = w.get(x + dx, y, z + dz) else { continue }; let l = lava_level(n); if l <= 2 { continue; }
            let under = w.get(x + dx, y - 1, z + dz).unwrap_or(1); if l < 8 && (lava_free(under) || (is_lava(under) && under != B::LAVA)) { continue; } best = best.max(l - 2); }
        best
    }
    /// Une avancée de la lave (toutes les `LAVA_STEP` secondes).
    fn lava_step(&mut self, w: &impl Voxels, out: &mut Vec<(i32, i32, i32, Id)>) {
        let list: Vec<P> = self.lava.iter().copied().take(PER_STEP).collect(); for p in &list { self.lava.remove(p); }
        for p in list {
            let Some(b) = w.get(p.0, p.1, p.2) else { continue };
            // la lave touche l'eau : elle se fige
            if is_lava(b) && [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0), (0, -1, 0)].iter().any(|d| w.get(p.0 + d.0, p.1 + d.1, p.2 + d.2).is_some_and(is_water)) {
                out.push((p.0, p.1, p.2, if b == B::LAVA { B::OBSIDIAN } else { B::COBBLESTONE })); continue; }
            if b == B::LAVA || !(is_lava(b) || lava_free(b)) { continue; }
            let (now, want) = (lava_level(b), Self::lava_want(w, p)); if now == want { continue; }
            if want > now { if self.cells >= MAX_CELLS { continue; } self.cells += 1; } else { self.cells = self.cells.saturating_sub(1); }
            out.push((p.0, p.1, p.2, if want == 0 { 0 } else { lava_block(want) }));
        }
    }
    /// Une avancée : rend les blocs à poser. L'appelant les applique d'un seul coup.
    pub fn step(&mut self, dt: f64, w: &impl Voxels) -> Vec<(i32, i32, i32, Id)> {
        self.lt += dt; let mut lava = Vec::new(); if self.lt >= LAVA_STEP && !self.lava.is_empty() { self.lt = 0.0; self.lava_step(w, &mut lava); }
        if !lava.is_empty() { for q in &lava { self.touch(q.0, q.1, q.2); } }
        self.t += dt; self.quiet += dt; let mut out = lava; if self.t < STEP || self.dirty.is_empty() { return out; } self.t = 0.0;
        let list: Vec<P> = self.dirty.iter().copied().take(PER_STEP).collect(); for p in &list { self.dirty.remove(p); }
        for p in list {
            let Some(b) = w.get(p.0, p.1, p.2) else { continue }; if b == B::WATER || !replaceable(b) { continue; }
            let (now, want) = (water_level(b), Self::want(w, p)); if now == want { continue; }
            if want > now { if self.cells >= MAX_CELLS { continue; } self.cells += 1; } else { self.cells = self.cells.saturating_sub(1); }
            out.push((p.0, p.1, p.2, if want == 0 { 0 } else { flow_block(want) })); self.last = Some([p.0 as f64, p.1 as f64, p.2 as f64]); self.quiet = 0.0;
        }
        for q in &out { self.touch(q.0, q.1, q.2); }
        out
    }
}
