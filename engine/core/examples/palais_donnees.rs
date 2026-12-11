//! Les données du palais de l'Éternité, tirées du monde généré : `palais_donnees` écrit `palais.json` (le repère du
//! modèle, les noms des blocs et s'ils sont solides, le volume bloc par bloc, la liste des salles). C'est le fichier de
//! données voxel du palais ; `engine/tools/palais.py` en tire les plans, la vérification des accès et les exports.
use alw_core::{aetheria as ae, aeth_patrons::palais::SALLES, blocks::*, gen::WorldGen};
fn main() {
    let g = WorldGen::new(20261104); let c = ae::DIMS[0].center; let mut cache = std::collections::HashMap::new();
    let (u0, u1, w0, w1, v0, v1) = (-47, 47, 0, 74, -24, 64);
    let mut names: Vec<&str> = vec!["air"]; let mut vol: Vec<u16> = Vec::new();
    for v in v0..=v1 { for w in w0..=w1 { for u in u0..=u1 { let p = ae::palais(u, v, w); let (wx, wy, wz) = (c[0] + p[0], p[1], c[1] + p[2]); let (cx, cz) = (wx.div_euclid(32), wz.div_euclid(32));
        let ch = cache.entry((cx, cz)).or_insert_with(|| g.gen_world(cx, cz)); let b = if (0..CH as i32).contains(&wy) { ch[idx(wx.rem_euclid(32) as usize, wy as usize, wz.rem_euclid(32) as usize)] } else { 0 };
        let nm = BLOCKS[b as usize].name; let k = names.iter().position(|q| *q == nm).unwrap_or_else(|| { names.push(nm); names.len() - 1 }); vol.push(k as u16); } } }
    let solid: Vec<bool> = names.iter().map(|n| by_name(n).is_some_and(is_solid)).collect(); let opaque: Vec<bool> = names.iter().map(|n| by_name(n).is_some_and(is_opaque)).collect(); let light: Vec<u8> = names.iter().map(|n| by_name(n).map_or(0, |b| BLOCKS[b as usize].light)).collect();
    let salles: Vec<String> = SALLES.iter().map(|s| format!("{{\"nom\":{:?},\"niveau\":{},\"b\":[{},{},{},{},{},{}]}}", s.nom, s.niveau, s.b.0, s.b.1, s.b.2, s.b.3, s.b.4, s.b.5)).collect();
    let o = ae::palais_origine();
    let js = format!("{{\"repere\":\"u (ouest -> est), w (nord -> sud, la facade au sud), v (hauteur ; v = 0 au ras du parvis)\",\"origine_locale\":[{},{},{}],\"origine_monde\":[{},{},{}],\"u\":[{u0},{u1}],\"w\":[{w0},{w1}],\"v\":[{v0},{v1}],\"noms\":{:?},\"solides\":{:?},\"opaques\":{:?},\"lumieres\":{:?},\"volume\":{:?},\"salles\":[{}]}}",
        o[0], o[1], o[2], c[0] + o[0], o[1], c[1] + o[2], names, solid, opaque, light, vol, salles.join(","));
    std::fs::write("palais.json", js).unwrap();
}
