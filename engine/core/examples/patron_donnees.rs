//! Les données d'un patron de la capitale tel qu'il est bâti dans la galerie (aetheria::GALERIE) : `patron_donnees <k>`
//! écrit `patron_<id><variante>.json` (même format que palais.json : le repère du patron, u, v, w ; v = 0 au ras du sol).
use alw_core::{aetheria as ae, aeth_patrons::capitale::patron, blocks::*, gen::WorldGen};
fn main() {
    let k: usize = std::env::args().nth(1).unwrap().parse().unwrap(); let (id, var) = ae::GALERIE[k]; let (l, d, h) = patron(id).unwrap().dims;
    let g = WorldGen::new(20261104); let c = ae::DIMS[0].center; let s = ae::galerie_spot(k); let mut cache = std::collections::HashMap::new();
    let (u0, u1, w0, w1, v0, v1) = (-4, l + 3, -4, d + 4, -2, h + 4);
    let mut names: Vec<&str> = vec!["air"]; let mut vol: Vec<u16> = Vec::new();
    for v in v0..=v1 { for w in w0..=w1 { for u in u0..=u1 { let (wx, wy, wz) = (c[0] + s[0] + u, s[1] + 1 + v, c[1] + s[2] + w); let (cx, cz) = (wx.div_euclid(32), wz.div_euclid(32));
        let ch = cache.entry((cx, cz)).or_insert_with(|| g.gen_world(cx, cz)); let b = if (0..CH as i32).contains(&wy) { ch[idx(wx.rem_euclid(32) as usize, wy as usize, wz.rem_euclid(32) as usize)] } else { 0 };
        let nm = BLOCKS[b as usize].name; let i = names.iter().position(|q| *q == nm).unwrap_or_else(|| { names.push(nm); names.len() - 1 }); vol.push(i as u16); } } }
    let solid: Vec<bool> = names.iter().map(|n| by_name(n).is_some_and(is_solid)).collect(); let opaque: Vec<bool> = names.iter().map(|n| by_name(n).is_some_and(is_opaque)).collect();
    let js = format!("{{\"id\":\"{id}\",\"variante\":\"{}\",\"dims\":[{l},{d},{h}],\"monde\":[{},{},{}],\"u\":[{u0},{u1}],\"w\":[{w0},{w1}],\"v\":[{v0},{v1}],\"noms\":{:?},\"solides\":{:?},\"opaques\":{:?},\"volume\":{:?}}}",
        var.nom(), c[0] + s[0], s[1] + 1, c[1] + s[2], names, solid, opaque, vol);
    std::fs::write(format!("patron_{id}{}.json", var.nom()), js).unwrap();
}
