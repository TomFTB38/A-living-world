//! Des tranches horizontales d'Aethéria (une par hauteur) : `tranche u0 w0 u1 w1 y0 y1` ; . vide, # plein, s marche, autre : initiale.
use alw_core::{aetheria as ae, blocks::*, gen::WorldGen};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let g = WorldGen::new(20261104);
    for y in (a[4]..=a[5]).rev() { println!("y = {y}"); for w in a[1]..=a[3] { let mut l = String::new(); for u in a[0]..=a[2] { let p = ae::world([u, y, w]); let v = g.gen_world(p[0].div_euclid(32), p[2].div_euclid(32));
        let b = v[idx(p[0].rem_euclid(32) as usize, y as usize, p[2].rem_euclid(32) as usize)]; let n = BLOCKS[b as usize].name;
        l.push(if b == 0 { '.' } else if n.contains("stairs") { 's' } else if n.contains("rune") { 'r' } else if is_solid(b) { '#' } else { n.chars().next().unwrap() }); } println!("{l}"); } }
}
