//! L'île d'Aethéria vue de profil depuis le sud, un peu par en dessous (une projection simple, pas le moteur) : la forme
//! du dessous et ses matières. Écrit `vue_dessous.ppm`.
use alw_core::{aetheria as ae, blocks::*};
fn main() {
    let (u0, u1, y0, y1) = (-660i32, 660i32, -480i32, 90i32); let (nu, ny) = ((u1 - u0) as usize, (y1 - y0) as usize); let mut img = vec![[14u8, 18, 34]; nu * ny]; let mut done = vec![false; nu * ny];
    let c = ae::DIMS[0].center; let tex = |b: u16| -> [f32; 3] { match BLOCKS[b as usize].name { "dirt" => [0.42, 0.3, 0.2], "aether_vein" => [0.45, 0.8, 1.0], "mossy_stone" => [0.36, 0.45, 0.3], "stone" => [0.5, 0.49, 0.46], "slate" => [0.33, 0.35, 0.38], "granite" => [0.62, 0.52, 0.48], "abyss_rock" => [0.22, 0.2, 0.26], _ => [0.85, 0.84, 0.8] } };
    for w in (-560..600).rev() { for u in u0..u1 { let (x, z) = ((c[0] + u) as f64 + 0.5, (c[1] + w) as f64 + 0.5);
        let Some((t, _)) = ae::capital_top(u as f64 + 0.5, w as f64 + 0.5) else { continue }; let b = ae::under_tip(x, z).unwrap();
        // un peu par en dessous : plus on est loin (au nord), plus on monte dans l'image
        let lift = ((560 - w) as f64 * 0.12) as i32; let (top, bot) = (t as i32 + lift, b as i32 + lift);
        for y in bot.max(y0)..=top.min(y1 - 1) { let i = (u - u0) as usize + (y1 - 1 - y) as usize * nu; if done[i] { continue; } done[i] = true;
            let real_y = y - lift; let m = if real_y >= t as i32 { [0.9, 0.9, 0.86] } else { let id = ae::roche_dessous(c[0] + u, real_y, c[1] + w, t as i32 - real_y); tex(id) };
            let k = 0.55 + 0.45 * ((600 - w) as f32 / 1160.0).clamp(0.0, 1.0); img[i] = [(m[0] * k * 255.0) as u8, (m[1] * k * 255.0) as u8, (m[2] * k * 255.0) as u8]; } } }
    let mut out = format!("P6\n{nu} {ny}\n255\n").into_bytes(); for p in img { out.extend(p); } std::fs::write("vue_dessous.ppm", out).unwrap();
}
