//! Les triangles de 49 chunks du cœur de la capitale d'Aethéria, et les blocs de décor qui en coûtent le plus.
use alw_core::{blocks::*, gen::WorldGen, mesher::{Mesher, VBuf}};
use std::collections::HashMap;
fn main() { let g = WorldGen::new(20261104); let c = alw_core::aetheria::DIMS[0].center; let mut m = Mesher::new();
    let mut cache: HashMap<(i32, i32), std::sync::Arc<Vec<u16>>> = HashMap::new(); let (mut o, mut d) = (0usize, 0usize); let mut per: HashMap<&str, (usize, usize)> = HashMap::new();
    for dz in -3..=3 { for dx in -3..=3 { let (cx, cz) = (c[0] / 32 + dx * 3 - 2, c[1] / 32 + dz * 3 + 6);
        let mut get = |x: i32, z: i32| cache.entry((x, z)).or_insert_with(|| std::sync::Arc::new(g.gen_world(x, z))).clone();
        let mesh = m.mesh_chunk(&mut get, cx, cz, 0); o += mesh.n_o; d += mesh.n_d; let v = get(cx, cz);
        for (i, &b) in v.iter().enumerate() { if b == 0 || !is_deco(b) { continue; } let mut q = VBuf::new(64); m.deco_model(&mut q, b, 5, 5, 5, i as i32, 7, 255.0, 0.0, 0); let e = per.entry(BLOCKS[b as usize].name).or_default(); e.0 += 1; e.1 += q.n; } } }
    println!("49 chunks : opaque {} triangles, déco {} triangles", o / 2, d / 2);
    let mut l: Vec<_> = per.into_iter().collect(); l.sort_by_key(|x| std::cmp::Reverse(x.1 .1)); for (n, (c, vv)) in l.iter().take(15) { println!("{n:28} {c:7} blocs {:9} triangles", vv / 2); } }
