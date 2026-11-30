//! Un morceau d'Aethéria en volume, pour le regarder hors du jeu : `vue_aetheria x0 z0 taille` (coordonnées locales à
//! la capitale) écrit `vue.txt` (les noms des blocs, puis le volume en indices, couche par couche).
use alw_core::{aetheria as ae, blocks::*, gen::WorldGen};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let (x0, z0, n) = (a[0], a[1], a[2]);
    let g = WorldGen::new(20261104); let c = ae::DIMS[0].center; let (wx0, wz0) = (c[0] + x0, c[1] + z0);
    let mut names: Vec<&str> = vec!["air"]; let mut vol = vec![0u16; (n * n * CH as i32) as usize];
    let mut cache = std::collections::HashMap::new();
    for z in 0..n { for x in 0..n { let (wx, wz) = (wx0 + x, wz0 + z); let (cx, cz) = (wx.div_euclid(32), wz.div_euclid(32));
        let v = cache.entry((cx, cz)).or_insert_with(|| g.gen_world(cx, cz));
        for y in 0..CH { let b = v[idx(wx.rem_euclid(32) as usize, y, wz.rem_euclid(32) as usize)]; if b == 0 { continue; } let nm = BLOCKS[b as usize].name;
            let k = names.iter().position(|q| *q == nm).unwrap_or_else(|| { names.push(nm); names.len() - 1 }); vol[((y as i32 * n + z) * n + x) as usize] = k as u16; } } }
    let mut s = format!("{n} {}\n{}\n", CH, names.join(" ")); for y in 0..CH as i32 { let row: Vec<String> = (0..n * n).map(|i| vol[(y * n * n + i) as usize].to_string()).collect(); s += &row.join(" "); s += "\n"; }
    std::fs::write("vue.txt", s).unwrap();
}
