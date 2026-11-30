//! Le plan d'Aethéria vu du ciel (un pixel par bloc) : la couleur du bloc le plus haut, assombrie avec la profondeur.
//! Écrit `aetheria.ppm`. Donne aussi le nombre de bâtiments par modèle et le temps de construction du plan.
use alw_core::{aetheria as ae, blocks::*, gen::WorldGen};
fn main() {
    let g = WorldGen::new(20261104); let c = ae::DIMS[0].center; let r = 1150; let n = (2 * r) as usize; let mut img = vec![0u8; n * n * 3];
    let t = std::time::Instant::now(); let _ = g.gen_world(c[0] / 32, c[1] / 32); println!("plan construit en {:.1} s", t.elapsed().as_secs_f64());
    let t = std::time::Instant::now(); let mut chunks = 0;
    for cz in (c[1] - r).div_euclid(32)..(c[1] + r).div_euclid(32) { for cx in (c[0] - r).div_euclid(32)..(c[0] + r).div_euclid(32) {
        let v = g.gen_world(cx, cz); chunks += 1;
        for z in 0..32 { for x in 0..32 { let (wx, wz) = (cx * 32 + x, cz * 32 + z); let (px, pz) = (wx - (c[0] - r), wz - (c[1] - r)); if px < 0 || pz < 0 || px >= 2 * r || pz >= 2 * r { continue; }
            let mut col = [12u8, 14, 26]; for y in (0..CH).rev() { let b = v[idx(x as usize, y, z as usize)]; if b != 0 { let n = BLOCKS[b as usize].name; let base: [f32; 3] = if n.contains("grass") || n.contains("leaves") { [0.35, 0.6, 0.3] } else if n.starts_with("brass") { [0.85, 0.68, 0.3] } else if n.contains("crystal") || n.contains("glass_blue") || n == "light_beam" || n == "water" { [0.3, 0.6, 0.95] } else if n.contains("black") || n.contains("basalt") || n.contains("dark") || n.contains("magma") { [0.25, 0.22, 0.25] } else if n.contains("dead") || n.contains("violet") { [0.45, 0.3, 0.5] } else if n == "dirt" { [0.4, 0.3, 0.2] } else { [0.9, 0.88, 0.82] };
                let k = 0.35 + 0.65 * (y as f32 / 110.0).min(1.0); col = [(base[0] * k * 255.0) as u8, (base[1] * k * 255.0) as u8, (base[2] * k * 255.0) as u8]; break; } }
            let i = (pz as usize * n + px as usize) * 3; img[i..i + 3].copy_from_slice(&col); } } } }
    println!("{chunks} chunks en {:.1} s ({:.2} ms par chunk)", t.elapsed().as_secs_f64(), t.elapsed().as_secs_f64() * 1000.0 / chunks as f64);
    println!("bâtiments : {}", ae::HOUSES.load(std::sync::atomic::Ordering::Relaxed)); let mut out = format!("P6\n{n} {n}\n255\n").into_bytes(); out.extend(img); std::fs::write("aetheria.ppm", out).unwrap();
}
