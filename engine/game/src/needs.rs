//! Indicateurs de survie : cœur, estomac, goutte, poumons, thermomètre, œil. Pas de jauges rectangulaires :
//! chaque silhouette est remplie exactement à la valeur du besoin, ligne de pixels par ligne de pixels, avec un contour
//! sombre, un liquide qui ondule, un battement ou une respiration. Un gestionnaire commun décide de ce qui se montre.
use crate::hud::Ui;
use alw_core::session::Session;

/// Les six indicateurs, dans l'ordre de l'écran.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Need { Health, Hunger, Thirst, Stamina, Temperature, Fatigue }
pub const ALL: [Need; 6] = [Need::Health, Need::Hunger, Need::Thirst, Need::Stamina, Need::Temperature, Need::Fatigue];
/// Mode d'affichage : seulement en cas d'action ou de danger, plus tôt quand un besoin baisse, ou en permanence.
pub const MODES: [&str; 3] = ["Immersif", "Dynamique", "Permanent"];
pub struct Opts { pub mode: usize, pub reduce: bool, pub alt: bool }
type C = [f32; 4];

/// La forme : vrai si le point (u, v) dans [-1, 1]² (v vers le bas) est dans la silhouette.
fn inside(n: Need, u: f32, v: f32) -> bool {
    let e = |u: f32, v: f32, cx: f32, cy: f32, rx: f32, ry: f32| { let (a, b) = ((u - cx) / rx, (v - cy) / ry); a * a + b * b <= 1.0 };
    match n {
        Need::Health => { let (x, y) = (u * 1.18, -v * 1.18 + 0.18); let a = x * x + y * y - 1.0; a * a * a - x * x * y * y * y <= 0.0 }
        // Estomac : une poche en haricot, l'œsophage qui descend à gauche, le pylore qui part à droite.
        Need::Hunger => { let body = e(u, v, 0.08, 0.2, 0.72, 0.62) && !e(u, v, -0.42, -0.18, 0.34, 0.3); let tube = u > -0.5 && u < -0.24 && v > -0.95 && v < 0.0; let exit = e(u, v, 0.72, 0.62, 0.22, 0.16); body || tube || exit }
        Need::Thirst => { let r = 0.64; if e(u, v, 0.0, 0.3, r, r) { return true; } v > -0.96 && v < 0.3 && u.abs() <= (v + 0.96) / 1.26 * r }
        // Poumons : deux lobes, la trachée et les bronches.
        Need::Stamina => { let lobe = |s: f32| { let (x, y) = (u * s - 0.46, v - 0.18); e(x, y, 0.0, 0.0, 0.4, 0.74) && x > -0.36 }; let trachea = u.abs() < 0.08 && v > -0.98 && v < -0.18; let bronchi = v > -0.24 && v < -0.1 && u.abs() < 0.3; lobe(1.0) || lobe(-1.0) || trachea || bronchi }
        Need::Temperature => { e(u, v, 0.0, 0.64, 0.34, 0.32) || (u.abs() < 0.17 && v > -0.92 && v < 0.5) || e(u, v, 0.0, -0.92, 0.17, 0.08) }
        Need::Fatigue => { u.abs() < 0.98 && v.abs() <= 0.56 * (1.0 - u * u).max(0.0).powf(0.75) }
    }
}
/// Couleurs : contenu plein, contenu vide, contour.
fn colors(n: Need, s: &Session, fill: f32) -> (C, C, C) {
    let rim = [0.05, 0.04, 0.04, 0.95];
    match n {
        Need::Health => ([0.74, 0.08, 0.1, 1.0], [0.2, 0.06, 0.06, 0.55], rim),
        Need::Hunger => ([0.82, 0.55, 0.26, 1.0], [0.2, 0.14, 0.08, 0.55], rim),
        Need::Thirst => ([0.27, 0.58, 0.92, 1.0], [0.07, 0.12, 0.2, 0.55], rim),
        Need::Stamina => if s.winded { ([0.62, 0.58, 0.5, 1.0], [0.16, 0.14, 0.12, 0.55], rim) } else { ([0.88, 0.5, 0.5, 1.0], [0.22, 0.1, 0.1, 0.55], rim) },
        Need::Temperature => { let x = s.exposure as f32; let c = if x < -3.0 { [0.4, 0.66, 0.98, 1.0] } else if x > 3.0 { if x > 8.0 { [0.92, 0.2, 0.12, 1.0] } else { [0.95, 0.56, 0.2, 1.0] } } else { [0.82, 0.78, 0.74, 1.0] }; let _ = fill; (c, [0.12, 0.12, 0.14, 0.55], rim) }
        Need::Fatigue => ([0.92, 0.9, 0.86, 1.0], [0.48, 0.38, 0.34, 1.0], rim),
    }
}
/// Valeur normalisée du besoin, de 0 (vide, danger) à 1 (plein, bien).
pub fn value(n: Need, s: &Session) -> f32 {
    let g = s.gauge;
    match n { Need::Health => g[0], Need::Hunger => g[1], Need::Thirst => g[2], Need::Stamina => g[3], Need::Temperature => g[4], Need::Fatigue => g[5] }.clamp(0.0, 1.0) as f32
}
/// L'état est-il critique (l'indicateur reste alors affiché) ?
pub fn critical(n: Need, s: &Session) -> bool {
    match n { Need::Health => s.vit[0] < 30.0, Need::Hunger => s.vit[1] < 20.0, Need::Thirst => s.vit[2] < 20.0, Need::Stamina => s.winded || s.stamina < 15.0, Need::Temperature => s.exposure.abs() > 8.0 || (s.body - 37.0).abs() > 1.5, Need::Fatigue => s.fatigue > 80.0 }
}
/// En mode dynamique, l'indicateur apparaît plus tôt.
fn low(n: Need, s: &Session) -> bool {
    match n { Need::Health => s.vit[0] < 70.0, Need::Hunger => s.vit[1] < 45.0, Need::Thirst => s.vit[2] < 45.0, Need::Stamina => s.stamina < 60.0, Need::Temperature => s.exposure.abs() > 3.0, Need::Fatigue => s.fatigue > 55.0 }
}
/// Opacité de l'indicateur : il apparaît quand son besoin change, s'efface après quelques secondes, reste en cas de danger.
pub fn visibility(n: Need, s: &Session, o: &Opts) -> f32 {
    if o.mode == 2 || o.alt || critical(n, s) { return 1.0; }
    if o.mode == 1 && low(n, s) { return 1.0; }
    let since = (s.elapsed - s.last_gain[n as usize]) as f32; (1.0 - (since - 4.0) / 1.2).clamp(0.0, 1.0)
}
/// Dessine un indicateur centré en (cx, cy), de demi-taille r. `t` : le temps, pour les animations (indépendantes de la cadence).
pub fn draw(u: &mut Ui, n: Need, s: &Session, cx: f32, cy: f32, r: f32, alpha: f32, o: &Opts) {
    let t = s.elapsed as f32; let val = value(n, s); let (full, empty, rim) = colors(n, s, val); let anim = !o.reduce;
    // Battement du cœur, plus rapide quand la vie baisse ; respiration des poumons après l'effort.
    let k = match n {
        Need::Health if anim => { let rate = 1.1 + 1.6 * (1.0 - val); let ph = (t * rate).fract(); 1.0 + 0.07 * (-(ph * 9.0)).exp() * (ph * 30.0).sin().abs() }
        Need::Stamina if anim && (s.elapsed - s.last_gain[3]) < 3.0 => 1.0 + 0.045 * (t * 4.2).sin(),
        _ => 1.0,
    };
    let alert = if critical(n, s) && anim { 0.75 + 0.25 * (t * 5.0).sin().abs() } else { 1.0 };
    let px = (2.0 * r).round().max(8.0) as i32; let step = 2.0 * r / px as f32; let inv = 1.0 / (r * k);
    let heat = n == Need::Temperature && s.exposure > 8.0 && anim; let frost = n == Need::Temperature && s.exposure < -8.0;
    let fill_v = 1.0 - 2.0 * val; // la ligne de remplissage, de bas en haut
    for row in 0..px {
        let y = cy - r + (row as f32 + 0.5) * step; let v = (y - cy) * inv;
        let mut run: Option<(i32, C)> = None;
        for col in 0..=px {
            let c = if col < px {
                let x = cx - r + (col as f32 + 0.5) * step; let mut uu = (x - cx) * inv; if heat { uu += 0.06 * (v * 9.0 + t * 6.0).sin(); }
                if !inside(n, uu, v) { None } else {
                    let d = 1.6 * step * inv; let edge = !inside(n, uu + d, v) || !inside(n, uu - d, v) || !inside(n, uu, v + d) || !inside(n, uu, v - d);
                    Some(if edge { rim } else { match n {
                        // Œil : la paupière descend avec la fatigue ; l'iris et la pupille restent au centre.
                        Need::Fatigue => { let lid = -0.56 + 1.12 * (1.0 - val); if v < lid { empty } else { let ri = (uu * uu + v * v).sqrt(); if ri < 0.14 { [0.05, 0.04, 0.04, 1.0] } else if ri < 0.33 { [0.32, 0.46, 0.36, 1.0] } else { full } } }
                        // Thermomètre : la colonne monte avec la chaleur ressentie ; le bulbe est toujours plein.
                        Need::Temperature => { let lvl = 0.5 - 1.3 * val; if v > 0.36 || v > lvl { full } else { empty } }
                        _ => { let wave = if anim && (n == Need::Thirst || n == Need::Hunger) { 0.045 * (uu * 6.0 + t * 2.6).sin() } else { 0.0 }; let lv = fill_v + wave; if v >= lv { let shade = if v > lv + 0.5 { 0.86 } else { 1.0 }; [full[0] * shade, full[1] * shade, full[2] * shade, full[3]] } else { empty } }
                    } })
                }
            } else { None };
            let same = match (run, c) { (Some((_, a)), Some(b)) => a == b, _ => false };
            if !same { if let Some((a, col_c)) = run { let x0 = cx - r + a as f32 * step; let x1 = cx - r + col as f32 * step; let cc = [col_c[0] * alert, col_c[1] * alert, col_c[2] * alert, col_c[3] * alpha]; u.rect(x0, y - step * 0.5, x1 - x0, step, cc); } run = c.map(|c| (col, c)); }
        }
    }
    // Givre : quelques cristaux blancs autour du thermomètre quand le froid devient dangereux.
    if frost { for i in 0..6 { let a = i as f32 * 1.047 + t * 0.2 * anim as i32 as f32; let (fx, fy) = (cx + a.cos() * r * 0.95, cy + a.sin() * r * 0.95); let w = r * 0.12; u.rect(fx - w * 0.5, fy - w * 0.5, w, w, [0.9, 0.96, 1.0, 0.8 * alpha]); } }
}
/// Le gestionnaire commun : la rangée compacte en bas à gauche, seulement ce qui doit se voir, dans un ordre fixe. (La
/// santé et l'endurance n'y sont plus : elles ont leurs rangées au-dessus de la barre d'objets, voir `bars`.)
pub fn row(u: &mut Ui, s: &Session, h: f32, k: f32, o: &Opts) {
    let r = 17.0 * k; let gap = 9.0 * k; let mut x = 18.0 * k + r; let y = h - 30.0 * k - r;
    for n in ALL { if matches!(n, Need::Health | Need::Stamina) { continue; }
        let a = visibility(n, s, o); if a <= 0.01 { continue; }
        draw(u, n, s, x, y, r, a, o); x += 2.0 * r + gap;
    }
}

// ---------------------------------------------------------------------------------------------------------------- rangées
// Au-dessus de la barre d'objets : à gauche, dix cœurs (la santé) et dessous dix éclairs (l'endurance) ; à droite, dix
// écussons (l'armure portée) et, dans Aethéria, dix cristaux (l'Éther). Chaque icône est dessinée pixel par pixel, comme
// les indicateurs de survie, avec son contour sombre ; elle se remplit de gauche à droite (un demi-cœur, un tiers
// d'écusson…). Les cœurs tremblent quand la vie est basse et battent quand elle remonte ; les éclairs pâlissent hors
// d'haleine ; les cristaux scintillent.

/// Les formes des icônes de rangée.
#[derive(Clone, Copy, PartialEq)] enum Shape { Heart, Crest, Bolt, Crystal }
fn in_shape(sh: Shape, u: f32, v: f32) -> bool {
    match sh {
        Shape::Heart => inside(Need::Health, u, v),
        // un écusson : le haut droit aux coins coupés, les flancs, puis la pointe en bas
        Shape::Crest => { if v < -0.86 || v > 0.96 { return false; } let w = if v < 0.15 { 0.84 - if v < -0.66 { (-0.66 - v) * 1.2 } else { 0.0 } } else { 0.84 * (1.0 - ((v - 0.15) / 0.81).powi(2)).max(0.0).sqrt() }; u.abs() <= w }
        // un éclair : deux triangles décalés
        Shape::Bolt => { let tri = |p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]| { let s = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| (p[0] - r[0]) * (q[1] - r[1]) - (q[0] - r[0]) * (p[1] - r[1]); let (d1, d2, d3) = (s(p, a, b), s(p, b, c), s(p, c, a)); !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0)) };
            let p = [u, v]; tri(p, [0.25, -1.0], [-0.62, 0.18], [0.14, 0.12]) || tri(p, [-0.22, 1.0], [0.62, -0.18], [-0.14, -0.12]) }
        // un cristal d'Éther : un losange effilé
        Shape::Crystal => u.abs() / 0.56 + v.abs() <= 1.0,
    }
}
/// Une icône de rangée en (cx, cy), demi-taille r, remplie à `fill` (0 à 1) de gauche à droite (de droite à gauche si
/// `mirror`, pour les rangées de droite) ; `hi` : un reflet plus clair
/// sur la moitié gauche (les facettes du cristal, le bombé du cœur).
fn badge(u: &mut Ui, sh: Shape, cx: f32, cy: f32, r: f32, fill: f32, mirror: bool, full: C, empty: C, alpha: f32) {
    let rim = [0.05, 0.04, 0.05, 0.95 * alpha]; let px = (2.0 * r).round().max(8.0) as i32; let step = 2.0 * r / px as f32; let inv = 1.0 / r;
    let cut = -1.0 + 2.0 * fill.clamp(0.0, 1.0);
    for row in 0..px { let y = cy - r + (row as f32 + 0.5) * step; let v = (y - cy) * inv; let mut run: Option<(i32, C)> = None;
        for col in 0..=px {
            let c = if col < px { let x = cx - r + (col as f32 + 0.5) * step; let uu = (x - cx) * inv;
                if !in_shape(sh, uu, v) { None } else { let d = 1.4 * step * inv; let edge = !in_shape(sh, uu + d, v) || !in_shape(sh, uu - d, v) || !in_shape(sh, uu, v + d) || !in_shape(sh, uu, v - d);
                    Some(if edge { rim } else if if mirror { -uu <= cut } else { uu <= cut } { let lit = if sh == Shape::Crystal && uu < 0.0 { 1.18 } else if (uu + 0.35).powi(2) + (v + 0.35).powi(2) < 0.06 { 1.35 } else { 1.0 }; [(full[0] * lit).min(1.0), (full[1] * lit).min(1.0), (full[2] * lit).min(1.0), full[3] * alpha] } else { [empty[0], empty[1], empty[2], empty[3] * alpha] }) } } else { None };
            let same = match (run, c) { (Some((_, a)), Some(b)) => a == b, _ => false };
            if !same { if let Some((a, cc)) = run { let x0 = cx - r + a as f32 * step; let x1 = cx - r + col as f32 * step; u.rect(x0, y - step * 0.5, x1 - x0, step, cc); } run = c.map(|c| (col, c)); }
        } }
}
/// Une rangée de dix icônes pour une valeur de 0 à `max` ; `right` : rangée alignée à droite, qui se remplit de droite à
/// gauche (en miroir de celle de gauche). `jit` : le tremblement de chaque icône.
fn row10(u: &mut Ui, sh: Shape, x: f32, y: f32, r: f32, value: f64, max: f64, right: bool, full: C, empty: C, jit: &dyn Fn(usize) -> (f32, f32)) {
    let per = max / 10.0; let gap = 2.0 * r + 1.6 * r * 0.12;
    for i in 0..10 { let f = ((value - per * i as f64) / per).clamp(0.0, 1.0) as f32; let (dx, dy) = jit(i); let cx = if right { x - r - i as f32 * gap } else { x + r + i as f32 * gap };
        badge(u, sh, cx + dx, y + dy, r, f, right, full, empty, 1.0); }
}
/// Les rangées au-dessus de la barre d'objets, qui commence en (x0, y0) et fait `total` de large.
pub fn bars(u: &mut Ui, s: &Session, x0: f32, y0: f32, total: f32, k: f32, o: &Opts) {
    let t = s.elapsed as f32; let anim = !o.reduce; let r = 8.5 * k; let (y1, y2) = (y0 - 26.0 * k, y0 - 47.0 * k);
    let still = |_: usize| (0.0, 0.0);
    // la santé : des cœurs rouges ; sous un tiers, ils tremblent chacun à leur rythme ; quand elle remonte, une vague les parcourt
    let hp = s.vit[0]; let low = hp < 30.0 && anim; let heal = anim && (s.elapsed - s.last_gain[0]) < 1.5;
    let shake = |i: usize| if low { (((t * 23.0 + i as f32 * 1.7).sin()) * 1.2 * k, ((t * 19.0 + i as f32 * 2.3).cos()) * 1.4 * k) } else if heal { (0.0, -(((t * 9.0 - i as f32 * 0.6).sin()).max(0.0)) * 2.0 * k) } else { (0.0, 0.0) };
    row10(u, Shape::Heart, x0, y1, r, hp, 100.0, false, [0.86, 0.12, 0.14, 1.0], [0.22, 0.07, 0.08, 0.6], &shake);
    // l'endurance : des éclairs d'or, gris et vacillants quand on est hors d'haleine
    let (sc, se) = if s.winded { ([0.62, 0.6, 0.55, 1.0], [0.18, 0.17, 0.16, 0.55]) } else { ([1.0, 0.82, 0.22, 1.0], [0.2, 0.16, 0.06, 0.55]) };
    let flick = |i: usize| if s.winded && anim { (0.0, ((t * 14.0 + i as f32).sin()) * 0.8 * k) } else { (0.0, 0.0) };
    row10(u, Shape::Bolt, x0, y2, r * 0.92, s.stamina, 100.0, false, sc, se, &flick);
    // l'armure : des écussons d'acier (seulement si l'on porte quelque chose qui protège)
    let (_, _, armor, _, _) = s.worn(); if armor > 0.0 { row10(u, Shape::Crest, x0 + total, y1, r, armor, 40.0, true, [0.72, 0.76, 0.84, 1.0], [0.14, 0.15, 0.18, 0.55], &still); }
    // l'Éther, dans Aethéria : des cristaux turquoise qui scintillent ; et la lame d'Éther, sa place à part, au-dessus
    if s.in_aetheria() {
        let tw = |i: usize| if anim { (0.0, ((t * 2.2 + i as f32 * 0.9).sin()) * 0.7 * k) } else { (0.0, 0.0) };
        let ey = if armor > 0.0 { y2 } else { y1 }; row10(u, Shape::Crystal, x0 + total, ey, r, s.aeth.ether, alw_core::infiltration::ETHER_MAX, true, [0.38, 0.95, 1.0, 1.0], [0.06, 0.16, 0.2, 0.6], &tw);
        if s.aeth.blade > 0 { let lab = format!("Lame d'Éther {} · F", ["", "I", "II", "III", "IV", "V"][s.aeth.blade.min(5) as usize]); let z = 13.0 * k; u.text(&lab, x0 + total - Ui::text_width(&lab, z), ey - r - z - 5.0 * k, z, [0.55, 0.95, 0.95, 0.95]); }
    }
}
