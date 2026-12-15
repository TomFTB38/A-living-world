//! Les chemins des habitants d'Aethéria sont-ils libres ? On les fait marcher une minute (en temps du jeu) dans le monde
//! généré, et à chaque pas les deux blocs à hauteur du corps doivent être de l'air (ou de l'eau, une plante…) : sinon
//! il traverserait un mur (outil de contrôle).
use alw_core::{aeth_pnj as pn, blocks::*, gen::WorldGen};
use std::{cell::RefCell, collections::HashMap};
struct W { g: WorldGen, cache: RefCell<HashMap<(i32, i32), Vec<u16>>> }
impl alw_core::player::Voxels for W { fn get(&self, x: i32, y: i32, z: i32) -> Option<u16> {
    if !(0..CH as i32).contains(&y) { return Some(0); } let mut c = self.cache.borrow_mut(); let v = c.entry((x.div_euclid(32), z.div_euclid(32))).or_insert_with(|| self.g.gen_world(x.div_euclid(32), z.div_euclid(32)));
    Some(v[idx(x.rem_euclid(32) as usize, y as usize, z.rem_euclid(32) as usize)]) } }
fn main() {
    let world = W { g: WorldGen::new(20261104), cache: RefCell::new(HashMap::new()) }; let mut folk = pn::population(); let mut kinds = [0; 12];
    for f in &folk { kinds[f.kind as usize] += 1; } println!("{} habitants ({} flâneurs) ; par archétype {:?}", folk.len(), folk.iter().filter(|f| f.roam.is_some()).count(), kinds);
    let mut bad = vec![0; folk.len()]; let mut ex = Vec::new();
    for _ in 0..600 { pn::tick(&mut folk, 0.1, &world, 12.0);
        for (i, f) in folk.iter().enumerate() { let (x, y, z) = (f.p[0].floor() as i32, f.p[1].round() as i32, f.p[2].floor() as i32);
            for dy in 0..2 { use alw_core::player::Voxels; let b = world.get(x, y + dy, z).unwrap(); if b != 0 && BLOCKS[b as usize].solid && BLOCKS[b as usize].shape == Shape::Cube { bad[i] += 1; if ex.len() < 20 { ex.push((i, BLOCKS[b as usize].name, [x - 24576, y + dy, z - 24576])); } } } } }
    let t = std::time::Instant::now(); for _ in 0..100 { pn::tick(&mut folk, 1.0 / 60.0, &world, 12.0); } println!("un pas pour tous : {:?}", t.elapsed() / 100);
    println!("retirés (posés dans un obstacle) : {} ; en groupes : {}", folk.iter().filter(|f| f.p[1] < -500.0).count(), folk.iter().filter(|f| f.seed >= 60_000).count());
    let mut poses = [0; 10]; for f in &folk { poses[f.pose as usize] += 1; } println!("poses (debout, sur un bloc, par terre, allongé, cherche, …, nappe) : {:?}", poses);
    println!("gênés : {} sur {} ; pas gênés par habitant : {:?}", bad.iter().filter(|&&b| b > 0).count(), folk.len(), bad.iter().enumerate().filter(|e| *e.1 > 0).collect::<Vec<_>>()); for e in ex { println!("  {:?}", e); }
}
