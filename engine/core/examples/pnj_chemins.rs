//! Les chemins des habitants d'Aethéria sont-ils libres ? Pour chaque passant, le long de son tronçon, les deux blocs à
//! hauteur du corps doivent être de l'air (ou de l'eau, de l'herbe…) : sinon il traverserait un mur (outil de contrôle).
use alw_core::{aeth_pnj as pn, blocks::*, gen::WorldGen};
use std::collections::HashMap;
fn main() {
    let g = WorldGen::new(20261104); let mut cache: HashMap<(i32, i32), Vec<u16>> = HashMap::new(); let folk = pn::population();
    let mut block = |x: i32, y: i32, z: i32| { let v = cache.entry((x.div_euclid(32), z.div_euclid(32))).or_insert_with(|| g.gen_world(x.div_euclid(32), z.div_euclid(32))); if !(0..CH as i32).contains(&y) { return 0; } v[idx(x.rem_euclid(32) as usize, y as usize, z.rem_euclid(32) as usize)] };
    let mut bad = 0; let mut kinds = [0; 12];
    for (i, w) in folk.iter().enumerate() { kinds[w.kind as usize] += 1; let n = ((w.b[0] - w.a[0]).hypot(w.b[1] - w.a[1]) * 2.0) as i32 + 1; let mut hits = 0;
        for s in 0..=n { let t = s as f64 / n as f64; let (x, z) = (w.a[0] + (w.b[0] - w.a[0]) * t, w.a[1] + (w.b[1] - w.a[1]) * t);
            struct W<'a>(std::cell::RefCell<&'a mut dyn FnMut(i32, i32, i32) -> u16>); impl alw_core::player::Voxels for W<'_> { fn get(&self, x: i32, y: i32, z: i32) -> Option<u16> { Some((self.0.borrow_mut())(x, y, z)) } }
            let Some(gy) = ({ let w = W(std::cell::RefCell::new(&mut block)); pn::stand(&w, x, z) }) else { hits += 1; continue }; let y = gy.ceil() as i32;
            for dy in 0..2 { let b = block(x.floor() as i32, y + dy, z.floor() as i32); if b != 0 && BLOCKS[b as usize].solid && BLOCKS[b as usize].shape == Shape::Cube { hits += 1; if i < 6 || i == 12 { println!("   {} en {:?} (sol {gy:.2}, +{dy})", BLOCKS[b as usize].name, [x as i32 - 24576, y + dy, z as i32 - 24576]); } } } }
        if hits > 0 { bad += 1; println!("passant {i} ({}) : {hits} obstacles, de {:?} à {:?}", pn::NAMES[w.kind as usize], [w.a[0] as i32 - 24576, w.a[1] as i32 - 24576], [w.b[0] as i32 - 24576, w.b[1] as i32 - 24576]); } }
    println!("{} habitants, {} gênés ; par archétype {:?}", folk.len(), bad, kinds);
}
