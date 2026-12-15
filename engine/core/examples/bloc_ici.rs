//! Le bloc d'Aethéria en un point local (u, y, w) : `bloc_ici u y w [rayon]` (pour chercher qui a posé quoi).
use alw_core::{aetheria as ae, blocks::*, gen::WorldGen};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let g = WorldGen::new(20261104); let p = ae::world([a[0], a[1], a[2]]);
    let r = *a.get(3).unwrap_or(&0);
    for dz in -r..=r { for dx in -r..=r { let (x, z) = (p[0] + dx, p[2] + dz); let v = g.gen_world(x.div_euclid(32), z.div_euclid(32));
        let b = v[idx(x.rem_euclid(32) as usize, p[1] as usize, z.rem_euclid(32) as usize)]; print!("{:>14}", BLOCKS[b as usize].name); } println!(); }
}
