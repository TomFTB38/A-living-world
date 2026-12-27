// Sonde : le profil d'un pont près de son arrivée (colonne au milieu du tablier).
use alw_core::{aetheria as ae, blocks::*, gen::WorldGen};
fn main() {
    let k: usize = std::env::args().nth(1).map_or(0, |a| a.parse().unwrap()); let g = WorldGen::new(20261104); let c = ae::DIMS[0].center;
    let (s0, s1) = (ae::bridge_begin(k), ae::bridge_end(k)); println!("pont {k} de {s0} à {s1}");
    for s in (s1 - 12)..=(s1 + 8) { let p = ae::bridge_pt(k, s, 0); let (wx, wz) = (c[0] + p[0], c[1] + p[1]); let v = g.gen_world(wx.div_euclid(32), wz.div_euclid(32));
        let mut l = format!("s {s} tablier {} : ", ae::bridge_y(k, s)); for y in 18..34 { let b = v[idx(wx.rem_euclid(32) as usize, y, wz.rem_euclid(32) as usize)]; l += &format!("{}", if b == 0 { ".".into() } else { BLOCKS[b as usize].name.chars().take(2).collect::<String>() }); l += " "; } println!("{l}"); }
}
