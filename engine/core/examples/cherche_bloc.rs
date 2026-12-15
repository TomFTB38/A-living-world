//! Cherche un bloc (préfixe de nom) dans une boîte locale d'Aethéria : `cherche_bloc préfixe u0 y0 w0 u1 y1 w1`.
use alw_core::{aetheria as ae, blocks::*, gen::WorldGen};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let n: Vec<i32> = a[1..].iter().map(|x| x.parse().unwrap()).collect(); let g = WorldGen::new(20261104);
    let mut c: std::collections::BTreeMap<&str, usize> = Default::default();
    for w in n[2]..=n[5] { for u in n[0]..=n[3] { let p = ae::world([u, 0, w]); let v = g.gen_world(p[0].div_euclid(32), p[2].div_euclid(32));
        for y in n[1]..=n[4] { let b = v[idx(p[0].rem_euclid(32) as usize, y as usize, p[2].rem_euclid(32) as usize)]; let nm = BLOCKS[b as usize].name; if nm.starts_with(a[0].as_str()) { println!("{nm} en {u} {y} {w}"); } *c.entry(nm).or_default() += 1; } } }
    let mut v: Vec<_> = c.into_iter().collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1)); println!("{:?}", &v[..v.len().min(25)]);
}
