//! La Citadelle rebelle (Aethéria, territoire III, acte IV) : là où le Conseil relègue ses exilés et ses prisonniers
//! politiques. Au bout du troisième pont, le poste des Gardiens de l'Ordre (rouge et bronze) garde la route : sa caserne,
//! et la prison dont les cachots s'enfoncent sous l'île (la Prison des Sans-Noms). Plus loin, deux hameaux abandonnés,
//! brûlés, vidés de leurs habitants. Au bout de la route, sur l'autre rive de l'île, la forteresse des rebelles : une
//! enceinte à six tours, une cour, et autour de ses murs, les camps des réfugiés (tentes, feux, caisses).
//!
//! Tout est en coordonnées locales de la dimension, comme le reste d'Aethéria ; le territoire est `LANDS[2]`.
use super::{land_top, model, near_in, place_of, put_model_st, rot_to, Ruin, B, LANDS};
use crate::noise::hash_float;

/// Ce que le récit et la population doivent retrouver dans la Citadelle (local).
#[derive(Clone, Debug, Default)]
pub struct Citadelle {
    /** le centre de la forteresse rebelle (au sol de la cour) ; son rayon */ pub fort: [i32; 3], pub fort_r: i32,
    /** la porte de la forteresse (dehors, au sol) */ pub porte: [i32; 3],
    /** le centre du poste des Gardiens, et son emprise (u0, w0, u1, w1) */ pub poste: [i32; 3], pub poste_r: [i32; 4],
    /** l'entrée de la prison (devant sa porte, au sol) */ pub prison: [i32; 3],
    /** les feux des camps de réfugiés (au sol) */ pub feux: Vec<[i32; 3]>,
    /** les hameaux abandonnés (leur place, au sol) */ pub hameaux: Vec<[i32; 3]>,
    /** Kessa, la cheffe des rebelles ; les trois témoins (Oren, Lise, Brann) */ pub kessa: [i32; 3], pub temoins: [[i32; 3]; 3],
    /** les rondes des soldats (deux bouts, au sol) ; les sentinelles immobiles (place, regard) */ pub rondes: Vec<([f64; 2], [f64; 2])>, pub postes: Vec<([f64; 2], f64)>,
    /** la Prison des Sans-Noms, sous la prison du poste */ pub cachots: super::prison::Prison,
    /** les rebelles et les réfugiés : (place, regard, assis) */ pub gens: Vec<([f64; 2], f64, bool, u8)>,
}

const K: usize = 2;
/// Le centre du territoire.
fn lc() -> [i32; 2] { LANDS[K].1 }
/// Le sol en (u, w) local (le dessus du dernier bloc plein).
fn g(u: i32, w: i32) -> Option<i32> { land_top(K, u as f64 + 0.5, w as f64 + 0.5).map(|y| y as i32) }

/// Un mur droit de `a` à `b` (local) : de la roche sous le sol jusqu'à `h` au-dessus, épais de `t`, des créneaux une case
/// sur deux ; le pied en pierre sombre, le haut en `mat` (des moellons et de la pierre moussue par plaques, s'il est vieux).
fn mur(b: &mut B, a: [i32; 2], z: [i32; 2], h: i32, t: i32, mat: &str, vieux: bool, ouvert: &dyn Fn(i32, i32) -> bool) {
    let (dx, dz) = ((z[0] - a[0]) as f64, (z[1] - a[1]) as f64); let n = dx.hypot(dz).ceil() as i32; let (nx, nz) = (-dz / dx.hypot(dz), dx / dx.hypot(dz));
    for i in 0..=n { let t0 = i as f64 / n.max(1) as f64; for o in 0..t { let off = o as f64 - (t - 1) as f64 * 0.5;
        let (u, w) = ((a[0] as f64 + dx * t0 + nx * off).round() as i32, (a[1] as f64 + dz * t0 + nz * off).round() as i32); let Some(y) = g(u, w) else { continue };
        if ouvert(u, w) { continue; }
        b.put([u, y - 3, w], [u, y + 1, w], "stone_bricks_dark");
        for k in y + 2..=y + h { let hh = hash_float(u, w, k, 41); b.n(u, k, w, if vieux && hh < 0.18 { "mossy_stone" } else if vieux && hh < 0.3 { "cobblestone" } else { mat }); }
        if o == 0 || o == t - 1 { if i % 2 == 0 { b.n(u, y + h + 1, w, mat); } } } }
}
/// Une tour ronde pleine (rayon `r`, haute de `h` au-dessus du sol), des créneaux, une bannière au sommet.
fn tour(b: &mut B, c: [i32; 2], r: f64, h: i32, mat: &str, banner: &str) {
    let ri = r.ceil() as i32; let y0 = g(c[0], c[1]).unwrap_or(super::L0);
    for du in -ri..=ri { for dw in -ri..=ri { let d = (du as f64).hypot(dw as f64); if d > r + 0.3 { continue; } let (u, w) = (c[0] + du, c[1] + dw); let y = g(u, w).unwrap_or(y0).min(y0);
        b.put([u, y - 3, w], [u, y0 + h, w], if d > r - 1.0 && hash_float(u, w, 3, 43) < 0.2 { "cobblestone" } else { mat });
        if d > r - 0.9 && (du + dw).rem_euclid(2) == 0 { b.n(u, y0 + h + 1, w, mat); } } }
    b.n(c[0], y0 + h + 1, c[1], "fence"); b.n(c[0], y0 + h + 2, c[1], "fence"); b.n(c[0], y0 + h + 3, c[1], banner);
}
/// Une tente de toile (cinq de long, cinq de large, trois de haut), ouverte au bout qui regarde `f` ; une couche dedans.
fn tente(b: &mut B, c: [i32; 2], along_u: bool, color: &str, seed: i32) {
    let Some(y) = g(c[0], c[1]) else { return };
    for t in -2..=2 { for x in -2i32..=2 { let (u, w) = if along_u { (c[0] + t, c[1] + x) } else { (c[0] + x, c[1] + t) }; let hy = 3 - x.abs();
        b.air([u, y + 1, w], [u, y + 3, w]); b.n(u, y + hy, w, if hash_float(seed, t, x, 47) < 0.15 { "wool_brown" } else { color });
        if x.abs() == 2 { b.n(u, y + 1, w, color); } } }
    b.n(c[0], y + 1, c[1], "bedroll"); let (u, w) = if along_u { (c[0] - 2, c[1]) } else { (c[0], c[1] - 2) }; b.n(u, y + 1, w, "fence");
}
/// Un feu de camp, des rondins autour pour s'asseoir, des caisses et des tonneaux.
fn feu(b: &mut B, c: [i32; 2], seed: i32) {
    let Some(y) = g(c[0], c[1]) else { return }; b.air([c[0] - 3, y + 1, c[1] - 3], [c[0] + 3, y + 3, c[1] + 3]); b.n(c[0], y + 1, c[1], "campfire");
    for (du, dw) in [(2, 0), (-2, 0), (0, 2), (0, -2)] { if hash_float(seed, du, dw, 53) < 0.7 { let yy = super::land_top(2, (c[0] + du) as f64 + 0.5, (c[1] + dw) as f64 + 0.5).map_or(y, |t| t as i32); b.put([c[0] + du, yy + 1, c[1] + dw], [c[0] + du, y + 1, c[1] + dw], "spruce_log"); } }
    for k in 0..3 { let a = hash_float(seed, k, 1, 59) * std::f64::consts::TAU; let (u, w) = (c[0] + (a.cos() * 4.5) as i32, c[1] + (a.sin() * 4.5) as i32); if let Some(yy) = g(u, w) { b.n(u, yy, w, "dirt"); b.n(u, yy + 1, w, ["crate", "barrel", "hay_bale"][k as usize]); } }
}
/// Un chemin de terre battue de `a` à `z`, large de `l`.
fn chemin(b: &mut B, a: [i32; 2], z: [i32; 2], l: i32) {
    let (dx, dz) = ((z[0] - a[0]) as f64, (z[1] - a[1]) as f64); let n = dx.hypot(dz).ceil() as i32;
    for i in 0..=n { let t = i as f64 / n.max(1) as f64; for o in -(l / 2)..=(l / 2) { let (u, w) = ((a[0] as f64 + dx * t - dz / dx.hypot(dz) * o as f64).round() as i32, (a[1] as f64 + dz * t + dx / dx.hypot(dz) * o as f64).round() as i32);
        if let Some(y) = g(u, w) { b.n(u, y, w, if hash_float(u, w, 0, 61) < 0.2 { "gravel" } else { "dirt_path" }); } } }
}

pub(super) fn build(b: &mut B) -> Citadelle {
    let c = lc(); let mut ci = Citadelle::default(); let at = |du: i32, dw: i32| [c[0] + du, c[1] + dw];
    let y_at = |du: i32, dw: i32| g(c[0] + du, c[1] + dw).unwrap_or(super::L0);
    // ---- la route : du pont à la forteresse, par le poste
    let west = (-c[0]..0).rev().find(|du| g(c[0] + du, c[1]).is_none()).map_or(-110, |d| d + 1); // le bord ouest (là où arrive le pont)
    chemin(b, at(west, 0), at(40, 0), 5);
    // ---- le poste des Gardiens de l'Ordre : une enceinte carrée à quatre tours, deux portes sur la route ; la caserne au
    // nord, la prison au sud (l'entrée des cachots)
    let (u0, u1, w0, w1) = (west + 34, west + 96, -42, 42); ci.poste_r = [c[0] + u0, c[1] + w0, c[0] + u1, c[1] + w1]; ci.poste = { let p = at((u0 + u1) / 2, 0); [p[0], y_at((u0 + u1) / 2, 0) + 1, p[1]] };
    let gate = |u: i32, w: i32| (w - c[1]).abs() <= 3 && ((u - c[0] - u0).abs() <= 1 || (u - c[0] - u1).abs() <= 1);
    for (a, z) in [((u0, w0), (u1, w0)), ((u1, w0), (u1, w1)), ((u1, w1), (u0, w1)), ((u0, w1), (u0, w0))] { mur(b, at(a.0, a.1), at(z.0, z.1), 6, 2, "ashlar", false, &gate); }
    for (u, w) in [(u0, w0), (u1, w0), (u1, w1), (u0, w1)] { tour(b, at(u, w), 4.5, 11, "stone_bricks_dark", "banner_red"); }
    for u in [u0, u1] { let y = y_at(u, 0); for w in [-4, 4] { b.put([c[0] + u, y - 2, c[1] + w], [c[0] + u, y + 9, c[1] + w], "stone_bricks_dark"); b.n(c[0] + u, y + 10, c[1] + w, "banner_red"); } b.put([c[0] + u, y + 7, c[1] - 4], [c[0] + u, y + 8, c[1] + 4], "stone_bricks_dark"); }
    chemin(b, at(u0 + 2, 0), at(u1 - 2, 0), 7);
    let mid = (u0 + u1) / 2;
    for (name, dw, face) in [("caserne des Gardiens", -26, 1), ("prison", 26, -1)] { let m = model(name); let rot = rot_to(0.0, face as f64); let (_, o) = place_of(m, c[0] + mid, c[1] + dw, rot); put_model_st(b, m, o, y_at(mid, dw), rot, 300 + dw, 4); }
    if let Some((r, y, _)) = near_in(&b.placed, "prison", [c[0] + mid, c[1] + 26]) { ci.prison = [(r[0] + r[2]) / 2, y + 1, r[1] - 2]; ci.cachots = super::prison::build(b, r, y); }
    // des bannières rouge et bronze le long de la route, des râteliers, des caisses de ravitaillement
    for (k, u) in (u0 + 8..u1 - 6).step_by(10).enumerate() { for w in [-6, 6] { let y = y_at(u, w); b.put([c[0] + u, y + 1, c[1] + w], [c[0] + u, y + 3, c[1] + w], "fence"); b.n(c[0] + u, y + 4, c[1] + w, if k % 2 == 0 { "banner_red" } else { "banner_gold" }); } }
    for k in 0..6 { let (u, w) = (u0 + 6 + k * 3, if k % 2 == 0 { 9 } else { -9 }); let y = y_at(u, w); b.n(c[0] + u, y + 1, c[1] + w, if k % 3 == 0 { "barrel" } else { "crate" }); }
    // les sentinelles aux portes, les rondes de la cour et de la route
    for u in [u0 - 2, u1 + 2] { for w in [-5.0, 5.0] { ci.postes.push(([(c[0] + u) as f64 + 0.5, c[1] as f64 + w + 0.5], if u < mid { -std::f64::consts::FRAC_PI_2 } else { std::f64::consts::FRAC_PI_2 })); } }
    let cr = |u: i32, w: i32| [(c[0] + u) as f64 + 0.5, (c[1] + w) as f64 + 0.5];
    ci.rondes.push((cr(u0 + 6, 8), cr(u1 - 6, 8))); ci.rondes.push((cr(u1 - 6, -8), cr(u0 + 6, -8))); ci.rondes.push((cr(u0 + 8, 2), cr(mid, 2)));
    ci.rondes.push((cr(u1 + 6, 3), cr(u1 + 40, 3))); ci.rondes.push((cr(u1 + 44, -3), cr(u1 + 10, -3)));
    // ---- les deux hameaux abandonnés, au nord et au sud de la route : des maisons brûlées autour d'une placette
    for (hi, (hu, hw)) in [(-4, -66), (6, 62)].iter().enumerate() { let (hu, hw) = (*hu, *hw); ci.hameaux.push({ let p = at(hu, hw); [p[0], y_at(hu, hw) + 1, p[1]] });
        chemin(b, at(hu, 0), at(hu, hw), 3);
        let set = ["maisonnette", "maison de citoyen", "maison étroite", "atelier", "maisonnette"];
        for (i, name) in set.iter().enumerate() { let road = if hw < 0 { std::f64::consts::FRAC_PI_2 } else { -std::f64::consts::FRAC_PI_2 }; // le chemin arrive de la route : on n'y bâtit pas
            let a = road + (i as f64 + 0.5) / set.len() as f64 * std::f64::consts::TAU; let (du, dw) = (hu + (a.cos() * 26.0) as i32, hw + (a.sin() * 24.0) as i32);
            let Some(y) = g(c[0] + du, c[1] + dw) else { continue }; let m = model(name); let rot = rot_to((hu - du) as f64, (hw - dw) as f64); let (r, o) = place_of(m, c[0] + du, c[1] + dw, rot);
            put_model_st(b, m, o, y, rot, 400 + hi as i32 * 10 + i as i32, 1); b.ruins.push(Ruin { r, y, h: m.size.2, seed: 50 + hi as i32 * 10 + i as i32, burnt: true }); }
        let y = y_at(hu, hw); b.put([c[0] + hu - 1, y + 1, c[1] + hw - 1], [c[0] + hu + 1, y + 1, c[1] + hw + 1], "cobblestone"); b.n(c[0] + hu, y + 1, c[1] + hw, "campfire_out"); // la placette, un vieux feu éteint
        for k in 0..9 { let a = hash_float(hi as i32, k, 3, 67) * std::f64::consts::TAU; let d = 34.0 + 8.0 * hash_float(hi as i32, k, 4, 67); let (u, w) = (c[0] + hu + (a.cos() * d) as i32, c[1] + hw + (a.sin() * d) as i32);
            let Some(yy) = g(u, w) else { continue }; if k % 3 == 0 { let t = 4 + (k % 4); b.put([u, yy + 1, w], [u, yy + t, w], "dead_log"); } else { b.n(u, yy + 1, w, "dead_bush"); } } }
    // ---- la forteresse des rebelles : une enceinte à six côtés, six tours, la porte à l'ouest ; dans la cour, le donjon
    // (une tour de garde), des tentes, la table de guerre de Kessa
    let (fu, fr) = (64, 34); let fy = y_at(fu, 0); ci.fort = { let p = at(fu, 0); [p[0], fy + 1, p[1]] }; ci.fort_r = fr;
    let vx: Vec<[i32; 2]> = (0..6).map(|k| { let a = (k as f64 + 0.5) * std::f64::consts::TAU / 6.0; [fu + (a.cos() * fr as f64).round() as i32, (a.sin() * fr as f64).round() as i32] }).collect();
    let pu = fu - (fr as f64 * (std::f64::consts::PI / 6.0).cos()).round() as i32; ci.porte = { let p = at(pu - 3, 0); [p[0], y_at(pu - 3, 0) + 1, p[1]] };
    let porte = |u: i32, w: i32| (w - c[1]).abs() <= 2 && (u - c[0] - pu).abs() <= 2;
    for k in 0..6 { let (a, z) = (vx[k], vx[(k + 1) % 6]); mur(b, at(a[0], a[1]), at(z[0], z[1]), 10, 3, "stone_bricks", true, &porte); }
    for v in &vx { tour(b, at(v[0], v[1]), 5.0, 16, "stone_bricks", "banner_green"); }
    // la porte : un passage voûté sous une loge, les vantaux de bois ouverts contre le mur
    { let y = y_at(pu, 0); for w in [-3, 3] { b.put([c[0] + pu - 2, y - 2, c[1] + w], [c[0] + pu + 2, y + 13, c[1] + w], "stone_bricks"); } b.put([c[0] + pu - 2, y + 8, c[1] - 3], [c[0] + pu + 2, y + 13, c[1] + 3], "stone_bricks");
        b.air([c[0] + pu - 3, y + 1, c[1] - 2], [c[0] + pu + 3, y + 7, c[1] + 2]); for w in [-2, 2] { b.put([c[0] + pu + 3, y + 1, c[1] + w], [c[0] + pu + 3, y + 6, c[1] + w], "planks_dark"); }
        for w in [-4, 4] { b.n(c[0] + pu - 3, y + 9, c[1] + w, "banner_green"); } b.n(c[0] + pu - 3, y + 7, c[1], "lantern"); }
    chemin(b, at(40, 0), at(fu + 6, 0), 5);
    let m = model("tour de garde"); let rot = rot_to(-1.0, 0.0); let (_, o) = place_of(m, c[0] + fu + 14, c[1], rot); put_model_st(b, m, o, y_at(fu + 14, 0), rot, 510, 1);
    for (k, (du, dw)) in [(-8, -16), (-2, -18), (6, -17), (-8, 16), (-2, 18), (6, 17), (14, -14), (14, 14)].iter().enumerate() { tente(b, at(fu + du, *dw), k % 2 == 0, if k % 3 == 0 { "wool_green" } else { "wool_white" }, 600 + k as i32); }
    feu(b, at(fu - 6, -9), 700); feu(b, at(fu - 6, 9), 701);
    // la table de guerre : une table, une carte (des caisses), des bancs, une bannière plantée
    { let (u, w) = (c[0] + fu - 14, c[1]); let y = y_at(fu - 14, 0); b.air([u - 3, y + 1, w - 3], [u + 3, y + 3, w + 3]); b.put([u, y + 1, w - 1], [u, y + 1, w + 1], "table"); b.n(u + 1, y + 1, w + 2, "crate"); b.put([u + 1, y + 1, w + 3], [u + 1, y + 3, w + 3], "fence"); b.n(u + 1, y + 4, w + 3, "banner_green");
        ci.kessa = [u + 1, y + 1, w]; }
    // les rebelles : des sentinelles à la porte, d'autres dans la cour
    for w in [-4.0, 4.0] { ci.gens.push(([(c[0] + pu - 5) as f64 + 0.5, c[1] as f64 + w + 0.5], -std::f64::consts::FRAC_PI_2, false, 8)); }
    for k in 0..6 { let a = k as f64 * 1.1 + 0.4; let (u, w) = (fu as f64 + a.cos() * 12.0, a.sin() * 12.0); ci.gens.push(([c[0] as f64 + u + 0.5, c[1] as f64 + w + 0.5], a + 2.0, k % 3 == 2, 8)); }
    // ---- les camps de réfugiés, contre les murs, au nord et au sud de la forteresse
    for (ki, sw) in [-1i32, 1].iter().enumerate() { let (cu, cw) = (fu - 4, sw * (fr + 18)); let f0 = at(cu, cw); ci.feux.push([f0[0], y_at(cu, cw) + 1, f0[1]]); feu(b, f0, 720 + ki as i32);
        for k in 0..9 { let a = k as f64 / 9.0 * std::f64::consts::TAU + ki as f64; let d = 9.0 + 3.0 * hash_float(k, ki as i32, 5, 71); let (u, w) = (cu + (a.cos() * d * 1.4) as i32, cw + (a.sin() * d) as i32);
            tente(b, at(u, w), a.cos().abs() > a.sin().abs(), ["wool_white", "wool_brown", "wool_white", "wool_green"][k as usize % 4], 800 + ki as i32 * 20 + k); }
        let f2 = at(cu + 18, cw); feu(b, f2, 740 + ki as i32);
        // les réfugiés : assis autour des feux, d'autres debout
        for (fi, f) in [(cu, cw), (cu + 18, cw)].iter().enumerate() { for m in 0..5 { let a = m as f64 / 5.0 * std::f64::consts::TAU + fi as f64; let p = [c[0] as f64 + f.0 as f64 + 0.5 + a.cos() * 2.2, c[1] as f64 + f.1 as f64 + 0.5 + a.sin() * 2.2];
            ci.gens.push((p, (-a.cos()).atan2(-a.sin()), m % 2 == 0, [0, 2, 1, 0, 2][m])); } } }
    chemin(b, at(fu - 4, -fr), at(fu - 4, -(fr + 12)), 3); chemin(b, at(fu - 4, fr), at(fu - 4, fr + 12), 3);
    // ---- les témoins de la quête 13 : Oren près du feu du camp nord, Lise au camp sud, Brann caché dans le hameau du nord
    let t = |u: i32, w: i32| { let p = at(u, w); [p[0], y_at(u, w) + 1, p[1]] };
    ci.temoins = [t(fu - 4 + 3, -(fr + 18)), t(fu - 4 - 3, fr + 18), t(-4 + 2, -66 + 3)];
    // ---- le reste de l'île : des rochers et des buissons secs
    for i in 0..80 { let (du, dw) = (((hash_float(i, 9, 7, 1) - 0.5) * 230.0) as i32, ((hash_float(i, 9, 7, 2) - 0.5) * 230.0) as i32);
        if (du > u0 - 4 && du < u1 + 4 && dw.abs() < 50) || (du - fu).abs().max(dw.abs()) < fr + 34 || dw.abs() < 6 || [(-4, -66), (6, 62)].iter().any(|h| (du - h.0).abs().max((dw - h.1).abs()) < 42) { continue; }
        let Some(y) = g(c[0] + du, c[1] + dw) else { continue }; let (u, w) = (c[0] + du, c[1] + dw);
        if i % 4 == 0 { b.put([u - 1, y, w - 1], [u + 1, y + 1, w + 1], "boulder"); b.n(u, y + 2, w, "boulder"); } else if i % 4 == 1 { let t = 5 + i % 5; b.put([u, y + 1, w], [u, y + t, w], "dead_log"); } else { b.n(u, y + 1, w, "dead_bush"); } }
    ci
}
