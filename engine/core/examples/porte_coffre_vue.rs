//! Une pièce d'essai pour la porte et le coffre, maillée comme en jeu et rendue sur le processeur avec les vraies textures
//! (mêmes UV que le shader) : un mur percé d'une porte, des coffres dans les quatre sens, un coffre dont la serrure
//! donne contre le mur, un grand coffre ; et, si on le demande, les pièces mobiles à un instant de leur mouvement.
//! porte_coffre_vue <sortie.ppm> [ouvert 0|1] [lacet] [inclinaison] [distance] [cible x y z] [anim 0..1]
use alw_core::{blocks::{by_name, idx, CH, CX}, mesher::{Mesher, VSIZE}, textures::build_textures};
use std::collections::HashMap;

fn main() {
    let a: Vec<String> = std::env::args().collect(); let out = &a[1];
    let arg = |i: usize, d: f64| a.get(i).and_then(|s| s.parse::<f64>().ok()).unwrap_or(d);
    let ouvert = arg(2, 0.0) > 0.5; let (yaw, pitch, dist) = (arg(3, -1.2), arg(4, 0.42), arg(5, 9.0)); let cible = [arg(6, 5.0), arg(7, 21.2), arg(8, 7.5)]; let anim = arg(9, -1.0);
    let y0 = 20; let mut world: HashMap<(i32, i32), Vec<u16>> = HashMap::new();
    let (floor, wall) = (by_name("flagstone").unwrap(), by_name("stone_bricks").unwrap());
    for cx in -1..=1 { for cz in -1..=1 { let mut v = vec![0u16; CX * CH * CX]; for x in 0..CX { for z in 0..CX { for y in 0..=y0 as usize { v[idx(x, y, z)] = floor; } } } world.insert((cx, cz), v); } }
    let mut put = |x: i32, y: i32, z: i32, n: &str| { let b = by_name(n).unwrap_or_else(|| panic!("{n} ?")); let c = world.get_mut(&(x.div_euclid(CX as i32), z.div_euclid(CX as i32))).unwrap(); c[idx(x.rem_euclid(CX as i32) as usize, y as usize, z.rem_euclid(CX as i32) as usize)] = b; };
    // le mur du fond (z = 10), la porte en x = 5 ; un mur de côté (x = 0)
    let ess = std::env::var("ESSENCES").is_ok();
    for x in 0..11 { for y in 21..24 { if ess { if y == 23 || x == 0 || x > 7 { put(x, y, 10, "stone_bricks"); } } else if !(x == 5 && y < 23) { put(x, y, 10, "stone_bricks"); } } }
    for z in 2..10 { for y in 21..24 { put(0, y, z, "stone_bricks"); } } let _ = wall;
    let essences = std::env::var("ESSENCES").is_ok();
    if essences {
        // une rangée par famille, une colonne par essence (chêne d'abord), le coffre légendaire au bout
        for (w, _) in alw_core::bois::BOIS.iter().enumerate() { let x = 1 + w as i32 * 1; let n = |b: &str| alw_core::bois::nom_en(b, w);
            if !ouvert { put(x, 21, 10, &n("door_200")); put(x, 22, 10, &n("door_201")); } else { put(x, 21, 10, &n("door_210")); put(x, 22, 10, &n("door_211")); }
            put(x, 21, 8, &n(if ouvert { "chest_open" } else { "chest" })); put(x, 21, 6, &n("chair")); put(x, 21, 4, &n("fence")); put(x, 21, 2, &n("planks_stairs_2")); put(x, 21, 3, &n("table")); }
        put(8, 21, 8, if ouvert { "legendary_chest_open" } else { "legendary_chest" }); put(9, 21, 8, if ouvert { "ether_chest_open" } else { "ether_chest" }); put(8, 21, 6, "birch_chest"); put(9, 21, 6, "birch_chest");
    }
    let o = if ouvert { "1" } else { "0" };
    if !essences {
    put(5, 21, 10, &format!("door_{}{o}0", 2).replace("door_200", "door_200")); put(5, 22, 10, &format!("door_2{o}1"));
    let ch = |f: u8| { let s = if ouvert { "chest_open" } else { "chest" }; if f == 0 { s.to_string() } else { format!("{s}@{f}") } };
    put(2, 21, 5, &ch(0)); put(4, 21, 5, &ch(1)); put(6, 21, 5, &ch(2)); put(8, 21, 5, &ch(3));
    put(1, 21, 8, &ch(3)); // la serrure vers +x… mais posé en sens 3 contre le mur ouest : il doit se tourner tout seul ? (non : +x est libre)
    put(1, 21, 6, &ch(1)); // sens 1 : la serrure vers -x, contre le mur : il se retourne
    put(7, 21, 9, &ch(2)); put(8, 21, 9, &ch(2)); // un grand coffre dont la serrure donne contre le mur du fond : il se retourne
    }
    if anim >= 0.0 { for c in [[5, 21, 10], [5, 22, 10], [2, 21, 5], [4, 21, 5]] { alw_core::battants::cacher(c); } }
    let t = build_textures(16); let tn = 16usize;
    let mut m = Mesher::new(); let (w, h) = (960usize, 640usize); let mut img = vec![[0.62, 0.72, 0.86]; w * h]; let mut zb = vec![f64::MAX; w * h];
    let c = cible; let eye = [c[0] + dist * yaw.cos() * pitch.cos(), c[1] + dist * pitch.sin(), c[2] + dist * yaw.sin() * pitch.cos()];
    let fwd = { let d = [c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); d.map(|x| x / l) };
    let right = { let r = [-fwd[2], 0.0, fwd[0]]; let l = (r[0] * r[0] + r[2] * r[2]).sqrt(); r.map(|x| x / l) }; let up = [right[1] * fwd[2] - right[2] * fwd[1], right[2] * fwd[0] - right[0] * fwd[2], right[0] * fwd[1] - right[1] * fwd[0]];
    let sun = { let s = [0.45f64, 0.8, -0.4]; let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt(); s.map(|x| x / l) }; let foc = 1.0 / (0.5f64).tan();
    // Un quadrilatère : ses quatre sommets (monde), leurs octets ; rendu avec la texture échantillonnée comme le shader.
    let mut quads: Vec<([[f64; 3]; 4], Vec<u8>, bool)> = Vec::new();
    for cz in -1..=1 { for cx in -1..=1 {
        let mut get = |x: i32, z: i32| std::sync::Arc::new(world.get(&(x, z)).cloned().unwrap_or_else(|| vec![0u16; CX * CH * CX]));
        let mesh = m.mesh_chunk(&mut get, cx, cz, 0); let org = [(cx * CX as i32) as f64, 0.0, (cz * CX as i32) as f64];
        for (data, cnt) in [(&mesh.opaque, mesh.n_o), (&mesh.deco, mesh.n_d)] { for q in (0..cnt).step_by(4) { let mut p4 = [[0f64; 3]; 4];
            for j in 0..4 { let vv = &data[(q + j) * VSIZE..(q + j + 1) * VSIZE]; let p = [0, 2, 4].map(|i| i16::from_le_bytes([vv[i], vv[i + 1]]) as f64 / 128.0); p4[j] = [p[0] + org[0], p[1], p[2] + org[2]]; }
            quads.push((p4, data[q * VSIZE..(q + 1) * VSIZE].to_vec(), false)); } }
    } }
    // Les pièces mobiles, si on en demande un instant : elles s'ajoutent au maillage (le bloc caché n'est pas retiré ici).
    if anim >= 0.0 { for (r, mm) in alw_core::battants::apercu(anim) { let md = alw_core::battants::parts(); let (_, buf) = md.iter().find(|(n, _)| *n == r).unwrap();
        for q in (0..buf.n).step_by(4) { let mut p4 = [[0f64; 3]; 4];
            for j in 0..4 { let vv = &buf.data[(q + j) * VSIZE..(q + j + 1) * VSIZE]; let p = [0, 2, 4].map(|i| i16::from_le_bytes([vv[i], vv[i + 1]]) as f64 / buf.scale);
                p4[j] = [0, 1, 2].map(|k| mm[k] as f64 * p[0] + mm[4 + k] as f64 * p[1] + mm[8 + k] as f64 * p[2] + mm[12 + k] as f64); }
            let mut v = buf.data[q * VSIZE..(q + 1) * VSIZE].to_vec(); let n = [v[8] as i8 as f64, v[9] as i8 as f64, v[10] as i8 as f64]; let nn = [0, 1, 2].map(|k| mm[k] as f64 * n[0] + mm[4 + k] as f64 * n[1] + mm[8 + k] as f64 * n[2]);
            for k in 0..3 { v[8 + k] = (nn[k].round().clamp(-127.0, 127.0) as i8) as u8; } quads.push((p4, v, true)); } } }
    for (p4, vv, local) in &quads {
        let mut pts = [[0f64; 3]; 4];
        for j in 0..4 { let d = [p4[j][0] - eye[0], p4[j][1] - eye[1], p4[j][2] - eye[2]]; let (xc, yc, zc) = (d[0] * right[0] + d[1] * right[1] + d[2] * right[2], d[0] * up[0] + d[1] * up[1] + d[2] * up[2], d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2]);
            pts[j] = [w as f64 * 0.5 + xc / zc.max(0.05) * foc * h as f64 * 0.5, h as f64 * 0.5 - yc / zc.max(0.05) * foc * h as f64 * 0.5, zc]; }
        if pts.iter().any(|p| p[2] < 0.3) { continue; }
        let n = [vv[8] as i8 as f64 / 127.0, vv[9] as i8 as f64 / 127.0, vv[10] as i8 as f64 / 127.0]; let layer = i16::from_le_bytes([vv[6], vv[7]]) as usize; let kind = vv[15];
        let tint = [vv[16], vv[17], vv[18]].map(|x| x as f64 / 127.5); let rot = vv[19]; let ao = vv[12] as f64 / 255.0; let sky = (vv[13].max(vv[14])) as f64 / 255.0;
        let ndl = n[0] * sun[0] + n[1] * sun[1] + n[2] * sun[2]; let lit = (0.32 + 0.3 * sky) * ao.max(0.6) + 0.85 * ndl.max(0.0) * sky.max(0.4);
        let ax = n.map(f64::abs); let _ = local;
        for tri in [[0, 1, 2], [0, 2, 3]] { let (p0, p1, p2) = (pts[tri[0]], pts[tri[1]], pts[tri[2]]); let area = (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p1[1] - p0[1]) * (p2[0] - p0[0]); if area.abs() < 1e-9 { continue; }
            let (q0, q1, q2) = (p4[tri[0]], p4[tri[1]], p4[tri[2]]);
            let x0 = p0[0].min(p1[0]).min(p2[0]).max(0.0) as usize; let x1 = (p0[0].max(p1[0]).max(p2[0]).min(w as f64 - 1.0)).max(0.0) as usize; let yy0 = p0[1].min(p1[1]).min(p2[1]).max(0.0) as usize; let yy1 = (p0[1].max(p1[1]).max(p2[1]).min(h as f64 - 1.0)).max(0.0) as usize;
            if x1.saturating_sub(x0) > w || yy1.saturating_sub(yy0) > h { continue; }
            for yy in yy0..=yy1 { for xx in x0..=x1 { let (px, py) = (xx as f64 + 0.5, yy as f64 + 0.5);
                let w0 = ((p1[0] - px) * (p2[1] - py) - (p1[1] - py) * (p2[0] - px)) / area; let w1 = ((p2[0] - px) * (p0[1] - py) - (p2[1] - py) * (p0[0] - px)) / area; let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 { continue; } let iz = w0 / p0[2] + w1 / p1[2] + w2 / p2[2]; let z = 1.0 / iz; let i = yy * w + xx; if z >= zb[i] { continue; }
                let wp = [0, 1, 2].map(|k| (w0 * q0[k] / p0[2] + w1 * q1[k] / p1[2] + w2 * q2[k] / p2[2]) * z);
                let col = if kind <= 1 {
                    let uv = if ax[1] > 0.5 { [wp[0], wp[2]] } else if ax[0] > 0.5 { [wp[2], -wp[1]] } else { [wp[0], -wp[1]] };
                    let mut f = [uv[0] - uv[0].floor(), uv[1] - uv[1].floor()]; if rot & 3 == 1 { f = [f[1], f[0]]; }
                    let (tx, ty) = (((f[0] * tn as f64) as usize).min(tn - 1), ((f[1] * tn as f64) as usize).min(tn - 1)); let o = (layer * tn * tn + ty * tn + tx) * 4;
                    let a = [0, 1, 2].map(|k| (t.albedo[o + k] as f64 / 255.0).powi(2)); [a[0] * tint[0], a[1] * tint[1], a[2] * tint[2]]
                } else { tint.map(|x| x * x) };
                zb[i] = z; img[i] = col.map(|c| c * lit); } } } }
    let mut o = format!("P6 {w} {h} 255\n").into_bytes(); for p in &img { for k in 0..3 { o.push((p[k].max(0.0).powf(1.0 / 2.2) * 255.0).min(255.0) as u8); } } std::fs::write(out, o).unwrap();
}
