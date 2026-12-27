//! Le plan d'eau pour les vrais reflets (palier Ultra) : la scène est dessinée une seconde fois, retournée sous la surface
//! de l'eau, et l'eau reflète cette image. Il faut une hauteur de surface : celle de l'eau la plus présente devant le
//! regard et autour de l'œil (un lac, la mer, une rivière). Sans eau en vue, ou l'œil sous l'eau, pas de miroir.
use crate::blocks::{is_water, water_level};
use crate::player::Voxels;
/// La hauteur de la surface (y du dessus de l'eau) que le miroir doit suivre.
pub fn plan_d_eau(w: &impl Voxels, oeil: [f64; 3], regard: [f64; 3]) -> Option<f64> {
    let mut vus: Vec<(i32, u32)> = Vec::new(); // (hauteur en 1/8 de bloc, nombre de fois)
    let h = (regard[0] * regard[0] + regard[2] * regard[2]).sqrt().max(1e-6); let (dx, dz) = (regard[0] / h, regard[2] / h);
    let mut points = Vec::new();
    for k in 0..24 { let d = 1.5 * k as f64 + 0.5 * (k * k) as f64 * 0.1; for s in [-1.0, 0.0, 1.0] { let e = s * d * 0.45; points.push((oeil[0] + dx * d - dz * e, oeil[2] + dz * d + dx * e)); } }
    for (x, z) in points {
        let (x, z) = (x.floor() as i32, z.floor() as i32); let y0 = oeil[1].floor() as i32 + 1;
        for y in (y0 - 48..=y0).rev() {
            let Some(b) = w.get(x, y, z) else { break }; if b == 0 { continue; }
            if is_water(b) && w.get(x, y + 1, z) == Some(0) { let t = (y as f64 + 0.875 * water_level(b) as f64 / 8.0) * 8.0; let t = t.round() as i32;
                match vus.iter_mut().find(|v| v.0 == t) { Some(v) => v.1 += 1, None => vus.push((t, 1)) } }
            break;
        }
    }
    let (t, n) = vus.into_iter().max_by_key(|v| (v.1, v.0))?; let y = t as f64 / 8.0;
    if n < 2 || oeil[1] < y + 0.05 { return None; } Some(y)
}
