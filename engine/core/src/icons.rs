//! Dessins des objets qui ne sont pas des blocs : une image 56 × 56 décrite par des formes, extrudée ensuite en petits
//! voxels (actors.rs). Chaque famille d'objets a sa silhouette, chaque matière sa palette : un outil de cuivre a la forme
//! de celui de bronze, avec une autre couleur.
use crate::data::def;
type C = [f64; 3];
const R2: f64 = std::f64::consts::FRAC_1_SQRT_2;
const WOOD: [C; 3] = [[0.3, 0.17, 0.08], [0.48, 0.29, 0.14], [0.66, 0.43, 0.22]];
const BIND: [C; 2] = [[0.7, 0.64, 0.38], [0.52, 0.5, 0.27]];
/// Palette de la tête d'un outil : sombre, moyen, clair, fil.
fn metal(m: &str) -> [C; 4] {
    match m {
        "silex" => [[0.18, 0.2, 0.24], [0.3, 0.32, 0.37], [0.44, 0.46, 0.5], [0.66, 0.68, 0.72]],
        "cuivre" => [[0.46, 0.22, 0.11], [0.7, 0.37, 0.19], [0.87, 0.54, 0.31], [0.98, 0.78, 0.55]],
        "bronze" => [[0.42, 0.3, 0.11], [0.64, 0.48, 0.2], [0.81, 0.65, 0.33], [0.95, 0.86, 0.55]],
        "fer" => [[0.4, 0.39, 0.38], [0.62, 0.61, 0.6], [0.84, 0.83, 0.82], [1.0, 0.99, 0.97]],
        // Acier : bleuté et plus sombre que le fer ; pièce de maître : acier damassé, reflets chauds.
        "acier" => [[0.24, 0.27, 0.32], [0.42, 0.46, 0.53], [0.64, 0.69, 0.76], [0.9, 0.94, 1.0]],
        "maitre" => [[0.2, 0.2, 0.24], [0.4, 0.38, 0.44], [0.66, 0.6, 0.56], [0.98, 0.9, 0.7]],
        // Éther : un cristal où court la lumière, turquoise pâle.
        "ether" => [[0.1, 0.36, 0.46], [0.2, 0.66, 0.8], [0.45, 0.92, 1.0], [0.86, 1.0, 1.0]],
        _ => [[0.33, 0.32, 0.31], [0.46, 0.45, 0.43], [0.6, 0.59, 0.56], [0.72, 0.7, 0.66]],
    }
}
const TH: f64 = 0.03; const THIN: f64 = 0.02; const FAT: f64 = 0.05;
fn wood(p: f64) -> (C, f64) { (if p > 0.012 { WOOD[2] } else if p < -0.012 { WOOD[0] } else { WOOD[1] }, TH) }
fn shaft(s: f64, p: f64, a: f64, e: f64, w: f64) -> Option<(C, f64)> { if s > a && s < e && p.abs() < w { Some(wood(p)) } else { None } }
fn shade(h: &[C; 4], t: f64) -> (C, f64) { (h[(t.clamp(0.0, 0.999) * 3.0) as usize], THIN) }
fn disc(x: f64, y: f64, cx: f64, cy: f64, rx: f64, ry: f64) -> f64 { let (dx, dy) = ((x - cx) / rx, (y - cy) / ry); dx * dx + dy * dy }
/// La silhouette d'un outil selon son type, avec la palette de sa matière.
fn tool(kind: &str, h: &[C; 4], x: f64, y: f64) -> Option<(C, f64)> {
    let (s, p) = ((x + y) * R2, (y - x) * R2);
    match kind {
        "hache" => { let (s2, p2) = (s, (x - y) * R2); if p2 > -0.02 && p2 < 0.33 { let half = 0.07 + 0.17 * (p2 / 0.33).max(0.0).powf(1.4); if (s2 - 0.88).abs() < half { let e = 0.33 - p2; return Some(if e < 0.035 { (h[3], 0.012) } else { shade(h, 0.2 + 0.6 * ((s2 - 0.88) / half * 0.5 + 0.5)) }); } } shaft(s, p, 0.08, 1.02, 0.036) }
        "pioche" => { let (dx, dy) = (x - 0.34, y - 0.34); let r = crate::det::hypot2(dx, dy); let t = (dy.atan2(dx) - std::f64::consts::FRAC_PI_4) / 1.0;
            if t.abs() < 1.0 { let w = 0.02 + 0.065 * (1.0 - t * t); let d = r - 0.62; if d.abs() < w { return Some(if t.abs() > 0.78 { (h[3], 0.012) } else { shade(h, 0.5 + d / w * 0.45) }); } } shaft(s, p, 0.08, 0.9, 0.036) }
        "pelle" => { if s > 0.74 && s < 1.16 { let w = 0.11 * (1.0 - ((s - 0.74) / 0.42).powi(4) * 0.5); if p.abs() < w { return Some(if s > 1.1 { (h[3], 0.012) } else { shade(h, 0.3 + 0.5 * (p / w * 0.5 + 0.5)) }); } } shaft(s, p, 0.06, 0.8, 0.032) }
        "houe" => { if (s - 0.98).abs() < 0.05 && p > -0.04 && p < 0.26 { return Some(if p > 0.21 { (h[3], 0.012) } else { shade(h, 0.4 + (s - 0.98) * 4.0) }); } shaft(s, p, 0.06, 1.03, 0.032) }
        "marteau" => { if (s - 0.92).abs() < 0.1 && p.abs() < 0.17 { return Some(shade(h, 0.25 + 0.6 * (p / 0.17 * 0.5 + 0.5))); } shaft(s, p, 0.06, 0.86, 0.034) }
        "faucille" => { let d = disc(x, y, 0.6, 0.42, 0.3, 0.3).sqrt(); let a = (y - 0.42).atan2(x - 0.6); if (d - 1.0).abs() < 0.13 && a > -2.6 && a < 0.9 { return Some(if d > 1.07 { (h[3], 0.012) } else { shade(h, 0.3 + d * 0.3) }); } shaft(s, p, 0.06, 0.48, 0.035) }
        "couteau" => { if s > 0.52 && s < 1.12 { let w = 0.07 * ((1.12 - s) / 0.6).powf(0.7) + 0.008; if p > -w * 0.5 && p < w { return Some(if p > w * 0.55 { (h[3], 0.012) } else { shade(h, 0.4 + 0.3 * (s - 0.52)) }); } }
            if s > 0.12 && s <= 0.52 && p.abs() < 0.038 { return Some(if ((s * 50.0).floor() as i64) & 1 != 0 { (BIND[0], TH) } else { wood(p) }); } None }
        "epee" => { if s > 0.47 && s < 1.32 { let w = if s > 1.14 { 0.058 * (1.32 - s) / 0.18 } else { 0.058 }; if p.abs() < w { return Some(if p.abs() < 0.01 { (h[0], THIN) } else if p > 0.0 { (h[3], 0.012) } else { (h[1], THIN) }); } }
            if (s - 0.44).abs() < 0.034 && p.abs() < 0.18 { return Some((h[2], TH)); } if s > 0.08 && s < 0.41 && p.abs() < 0.034 { return Some((if (s * 44.0).floor() as i64 & 1 != 0 { [0.2, 0.11, 0.06] } else { [0.36, 0.2, 0.1] }, TH)); }
            if crate::det::hypot2(s - 0.05, p) < 0.05 { return Some((h[2], TH)); } None }
        "lance" => { if s > 1.08 && s < 1.36 { let w = 0.07 * (1.36 - s) / 0.28; if p.abs() < w { return Some(if p > w * 0.4 { (h[3], 0.012) } else { shade(h, 0.4) }); } }
            if s > 1.02 && s <= 1.1 && p.abs() < 0.04 { return Some((BIND[((s * 80.0) as i64 & 1) as usize], TH)); } shaft(s, p, 0.0, 1.06, 0.026) }
        _ => None,
    }
}
/// Un vêtement selon l'emplacement, avec deux couleurs et un motif.
fn garment(slot: &str, a: C, b: C, x: f64, y: f64) -> Option<(C, f64)> {
    let stripe = |v: f64| if ((v * 24.0).floor() as i64) & 1 != 0 { a } else { b };
    let inside = match slot {
        "tete" => disc(x, y, 0.5, 0.56, 0.28, 0.22) < 1.0 && y < 0.6 || ((y - 0.6).abs() < 0.05 && (x - 0.5).abs() < 0.38),
        "torse" => { let body = (x - 0.5).abs() < 0.2 && y > 0.25 && y < 0.85; let arms = y > 0.25 && y < 0.5 && (x - 0.5).abs() < 0.38; let neck = disc(x, y, 0.5, 0.25, 0.09, 0.06) < 1.0; (body || arms) && !neck }
        "jambes" => { y > 0.18 && y < 0.86 && (x - 0.5).abs() < 0.2 && !(y > 0.42 && (x - 0.5).abs() < 0.035) }
        "pieds" => { (x > 0.2 && x < 0.42 && y > 0.25 && y < 0.78) || (x > 0.2 && x < 0.66 && y > 0.66 && y < 0.8) }
        // Bouclier : un écu, large en haut, en pointe en bas, avec un umbo au centre et un cerclage.
        "main" => { let half = if y < 0.55 { 0.32 } else { 0.32 * (1.0 - (y - 0.55) / 0.34).max(0.0) }; (x - 0.5).abs() < half && y > 0.16 && y < 0.89 }
        "dos" => { let bag = (x - 0.5).abs() < 0.22 && y > 0.26 && y < 0.84; let strap = (x - 0.5).abs() < 0.12 && y > 0.14 && y <= 0.26 && (x - 0.5).abs() > 0.06; bag || strap }
        _ => false,
    };
    if !inside { return None; } let edge = (slot == "dos" && (y - 0.46).abs() < 0.03) || (slot == "torse" && (y - 0.8).abs() < 0.03) || (slot == "main" && ((x - 0.5).hypot(y - 0.46) < 0.07 || y < 0.2)); Some((if edge { [a[0] * 0.6, a[1] * 0.6, a[2] * 0.6] } else { stripe(x + y * 0.3) }, FAT))
}
/// L'épée d'Éther, futuriste : un pommeau à cœur de lumière, une poignée de graphite cerclée d'anneaux lumineux, une garde
/// en chevron (argent, arêtes cyan) qui pointe vers la lame, un collier émetteur ; la lame est un cadre d'argent ajouré,
/// coupé de deux encoches, où court un canal d'Éther cyan ; sa pointe est taillée en biseau.
fn ether_sword(x: f64, y: f64) -> Option<(C, f64)> {
    let (s, p) = ((x + y) * R2, (y - x) * R2); let (gr, sv, cy, cy2): (C, C, C, C) = ([0.11, 0.12, 0.15], [0.83, 0.87, 0.93], [0.42, 1.0, 1.0], [0.2, 0.72, 0.9]);
    // la lame : de 0,54 à 1,36 ; le biseau de la pointe (un tranchant droit, l'autre fuyant)
    if s > 0.54 && s < 1.36 { let w = 0.064; let (lo, hi) = if s > 1.2 { (-w + (s - 1.2) / 0.16 * w * 0.35, w * (1.36 - s) / 0.16) } else { (-w, w) };
        if p > lo && p < hi { let notch = ((s - 0.82).abs() < 0.012 || (s - 1.06).abs() < 0.012) && (p - lo < 0.018 || hi - p < 0.018);
            if notch { return None; } let core = p.abs() < 0.024 && s < 1.27; let edge = p - lo < 0.012 || hi - p < 0.012;
            return Some(if core { (if ((s * 30.0).floor() as i64) & 1 == 0 { cy } else { cy2 }, THIN) } else if edge { ([0.95, 0.98, 1.0], 0.012) } else { (sv, TH) }); } }
    // le collier émetteur, la garde en chevron
    if s > 0.47 && s <= 0.54 && p.abs() < 0.03 { return Some(if p.abs() < 0.012 { (cy, TH) } else { (gr, TH) }); }
    let a = s - 0.4 - 0.32 * p.abs(); if p.abs() < 0.17 && a > 0.0 && a < 0.055 { return Some(if p.abs() > 0.145 || (a > 0.022 && a < 0.032) { (cy, TH) } else { (sv, TH) }); }
    // la poignée et ses anneaux ; le pommeau
    if s > 0.1 && s <= 0.42 && p.abs() < 0.036 { return Some(if (s * 25.0).fract() < 0.16 { (cy2, TH) } else { (gr, TH) }); }
    let d = (s - 0.06).abs() + p.abs(); if d < 0.06 { return Some(if d < 0.025 { (cy, TH) } else { (sv, TH) }); }
    None
}
pub fn look(name: &str, x: f64, y: f64) -> Option<(C, f64)> {
    let d = def(name)?;
    if name == "ether_sword" { return ether_sword(x, y); }
    if let Some(t) = d.tool { return tool(t.kind, &metal(t.mat.name), x, y); }
    if let Some(w) = d.wear {
        let slot = match w.slot { crate::data::Slot::Head => "tete", crate::data::Slot::Torso => "torse", crate::data::Slot::Legs => "jambes", crate::data::Slot::Feet => "pieds", crate::data::Slot::Back => "dos", crate::data::Slot::Hand => "main" };
        let (a, b): (C, C) = if name.starts_with("wooden") { ([0.5, 0.34, 0.18], [0.62, 0.44, 0.24]) } else if name.starts_with("fur") { ([0.62, 0.48, 0.32], [0.78, 0.66, 0.5]) } else if name.starts_with("leather") || name == "backpack" { ([0.44, 0.27, 0.13], [0.56, 0.36, 0.19]) } else if name.starts_with("steel") { ([0.32, 0.36, 0.42], [0.52, 0.57, 0.64]) } else if name.starts_with("iron") { ([0.5, 0.5, 0.52], [0.7, 0.7, 0.72]) } else if name == "straw_hat" { ([0.78, 0.66, 0.36], [0.66, 0.54, 0.28]) } else { ([0.58, 0.56, 0.32], [0.46, 0.46, 0.24]) };
        return garment(slot, a, b, x, y);
    }
    let (s, p) = ((x + y) * R2, (y - x) * R2);
    match name {
        "copper_ingot" | "tin_ingot" | "bronze_ingot" | "iron_ingot" | "steel_ingot" => { let h = metal(match name { "copper_ingot" => "cuivre", "bronze_ingot" => "bronze", "iron_ingot" => "fer", "steel_ingot" => "acier", _ => "fer" }); let h = if name == "tin_ingot" { [[0.5, 0.52, 0.55], [0.68, 0.7, 0.73], [0.82, 0.84, 0.86], [0.95, 0.96, 0.97]] } else { h };
            let top = y > 0.38 && y < 0.5 && x > 0.24 && x < 0.76; let side = y >= 0.5 && y < 0.66 && x > 0.18 && x < 0.82; if top { return Some((h[3], FAT)); } if side { return Some((h[1 + ((x * 6.0) as usize & 1)], FAT)); } None }
        // Arc : une branche courbée et sa corde ; flèche : hampe en diagonale, pointe de silex, empennage ; canne : longue tige, fil et bouchon.
        "bow" => { let (dx, dy) = (x - 0.18, y - 0.82); let r = (dx * dx + dy * dy).sqrt(); if (r - 0.62).abs() < 0.035 && dx > 0.0 && dy < 0.0 { return Some((if (r - 0.62) > 0.0 { [0.62, 0.42, 0.22] } else { [0.44, 0.28, 0.14] }, FAT)); } let (s, p) = ((x + y) * R2, (y - x) * R2); if p.abs() < 0.008 && s > 0.3 && s < 1.12 && (x - y).abs() > 0.0 { return Some(([0.9, 0.88, 0.8], THIN)); } return None; }
        "arrow" => { let (s, p) = ((x + y) * R2, (y - x) * R2); if s > 1.02 && s < 1.24 && p.abs() < 0.05 * (1.24 - s) / 0.22 + 0.005 { return Some(([0.32, 0.34, 0.38], TH)); } if s > 0.24 && s <= 1.02 && p.abs() < 0.016 { return Some(([0.6, 0.45, 0.25], TH)); } if s > 0.14 && s < 0.38 && p.abs() < 0.07 && p.abs() > 0.012 { return Some(([0.8, 0.74, 0.46], THIN)); } return None; }
        "fishing_rod" => { let (s, p) = ((x + y) * R2, (y - x) * R2); if s > 0.12 && s < 1.25 && p.abs() < 0.02 - 0.008 * s { return Some((if s < 0.45 { [0.4, 0.26, 0.13] } else { [0.62, 0.46, 0.24] }, TH)); } if (x - 0.86).abs() < 0.004 && y > 0.18 && y < 0.62 { return Some(([0.85, 0.85, 0.85], THIN)); } let (bx, by) = (x - 0.86, y - 0.66); if bx * bx + by * by < 0.0016 { return Some((if by < 0.0 { [0.9, 0.12, 0.08] } else { [0.95, 0.94, 0.9] }, FAT)); } return None; }
        "trout" | "perch" | "char" | "cooked_fish" | "mackerel" | "sea_bream" => {
            // Un poisson de profil : corps fuselé, queue en éventail, œil ; la robe dépend de l'espèce, le poisson grillé est doré.
            let (body, back, belly): (C, C, C) = match name { "trout" => ([0.6, 0.6, 0.5], [0.36, 0.4, 0.3], [0.86, 0.72, 0.68]), "perch" => ([0.6, 0.62, 0.3], [0.26, 0.34, 0.18], [0.86, 0.84, 0.6]), "char" => ([0.5, 0.52, 0.58], [0.28, 0.3, 0.38], [0.92, 0.5, 0.36]), "mackerel" => ([0.5, 0.64, 0.68], [0.1, 0.3, 0.34], [0.9, 0.92, 0.94]), "sea_bream" => ([0.74, 0.72, 0.7], [0.46, 0.46, 0.5], [0.94, 0.9, 0.86]), _ => ([0.78, 0.55, 0.26], [0.56, 0.34, 0.14], [0.9, 0.74, 0.44]) };
            let (dx, dy) = ((x - 0.46) / 0.32, (y - 0.5) / 0.15); if dx * dx + dy * dy < 1.0 { if (x - 0.68).hypot(y - 0.46) < 0.025 { return Some(([0.05, 0.05, 0.05], FAT)); } let stripe = (name == "perch" && ((x * 14.0).floor() as i64) & 1 == 0 && dy < 0.2) || (name == "mackerel" && dy < -0.05 && ((x * 26.0 + dy * 6.0).sin() > 0.35)) || (name == "sea_bream" && (x - 0.66).abs() < 0.02 && dy < -0.2); return Some((if stripe { back } else if dy < -0.35 { back } else if dy > 0.45 { belly } else { body }, FAT)); }
            if x < 0.2 && x > 0.04 && (y - 0.5).abs() < (0.2 - x) * 1.1 + 0.02 && (y - 0.5).abs() > (0.2 - x) * 0.2 { return Some((back, TH)); } return None;
        }
        "carrot" => { let (s, p) = ((x + y) * R2, (y - x) * R2); if s > 0.35 && s < 1.15 && p.abs() < 0.11 * (1.15 - s) / 0.8 + 0.01 { return Some((if ((s * 22.0).floor() as i64) & 1 == 0 { [0.92, 0.48, 0.12] } else { [0.84, 0.4, 0.1] }, FAT)); } if s > 0.12 && s <= 0.36 && p.abs() < 0.09 && ((p * 40.0).floor() as i64) & 1 == 0 { return Some(([0.3, 0.6, 0.2], TH)); } return None; }
        "potato" | "baked_potato" => { let (dx, dy) = ((x - 0.5) / 0.3, (y - 0.52) / 0.22); let d = dx * dx + dy * dy; if d < 1.0 { let base = if name == "potato" { [0.7, 0.56, 0.36] } else { [0.62, 0.4, 0.2] }; let eye = ((x * 9.0).fract() < 0.1 && (y * 7.0).fract() < 0.12) as i32 as f64; return Some(([base[0] * (1.0 - 0.3 * eye), base[1] * (1.0 - 0.3 * eye), base[2] * (1.0 - 0.3 * eye)], FAT)); } return None; }
        // Verre : un carreau bleuté, plus clair sur un bord, avec un reflet en biais.
        "glass" => { let (dx, dy) = ((x - 0.5).abs(), (y - 0.5).abs()); if dx > 0.3 || dy > 0.36 { return None; } let edge = dx > 0.26 || dy > 0.32; let glint = ((x - y) - 0.05).abs() < 0.035 && dx < 0.2; return Some((if edge { [0.5, 0.66, 0.74] } else if glint { [0.95, 0.98, 1.0] } else { [0.66, 0.82, 0.9] }, FAT)); }
        "coal" | "charcoal" | "flint" => { let (a, b, c): (C, C, C) = match name { "coal" => ([0.07, 0.07, 0.08], [0.16, 0.16, 0.18], [0.3, 0.3, 0.33]), "charcoal" => ([0.1, 0.08, 0.07], [0.2, 0.17, 0.15], [0.32, 0.27, 0.22]), _ => ([0.16, 0.18, 0.22], [0.28, 0.3, 0.35], [0.5, 0.52, 0.58]) };
            let r = disc(x, y, 0.5, 0.52, 0.3 + 0.03 * (y * 13.0).sin(), 0.24 + 0.03 * (x * 11.0).cos()); if r < 1.0 { return Some((if x + y < 0.85 && r > 0.4 { c } else if r < 0.5 { b } else { a }, FAT)); } None }
        "rope" => { let r = disc(x, y, 0.5, 0.5, 0.32, 0.32).sqrt(); let k = (r * 4.0).fract(); if r < 1.0 && r > 0.15 && k < 0.6 { return Some((BIND[((r * 4.0) as usize) & 1], FAT)); } None }
        "raw_hide" | "fur" => { let (dx, dy) = ((x - 0.5).abs(), (y - 0.5).abs()); if dx > 0.34 || dy > 0.28 || (dx > 0.26 && dy > 0.2) || (dx > 0.3 && dy < 0.06) || (dy > 0.24 && dx < 0.07) { return None; }
            let (a, b): (C, C) = if name == "fur" { ([0.6, 0.45, 0.3], [0.76, 0.62, 0.45]) } else { ([0.62, 0.42, 0.36], [0.76, 0.56, 0.48]) }; Some((if ((x * 9.0 + y * 3.0).sin()) > 0.3 { b } else { a }, FAT)) }
        "bone_needle" => { if s > 0.12 && s < 1.2 && p.abs() < 0.014 + 0.012 * (1.0 - s) { return Some(([0.92, 0.88, 0.78], THIN)); } if crate::det::hypot2(s - 0.18, p) < 0.035 && crate::det::hypot2(s - 0.18, p) > 0.015 { return Some(([0.86, 0.82, 0.7], THIN)); } None }
        "raw_brick" | "brick" => { let c: C = if name == "brick" { [0.66, 0.3, 0.2] } else { [0.58, 0.58, 0.6] }; if x > 0.2 && x < 0.8 && y > 0.36 && y < 0.64 { return Some((if y < 0.42 { [c[0] * 1.2, c[1] * 1.2, c[2] * 1.2] } else { c }, FAT)); } None }
        "bowl" | "mushroom_stew" | "stew" => { let bowl = y > 0.48 && disc(x, y, 0.5, 0.48, 0.34, 0.3) < 1.0; let food = y > 0.42 && y <= 0.5 && (x - 0.5).abs() < 0.3;
            if bowl { return Some((if y < 0.54 { WOOD[2] } else { WOOD[1] }, FAT)); } if food && name != "bowl" { return Some((if name == "stew" { [0.5, 0.26, 0.14] } else { [0.62, 0.5, 0.36] }, FAT)); } None }
        "waterskin" | "waterskin_raw" | "waterskin_clean" => { if disc(x, y, 0.5, 0.58, 0.26, 0.26) < 1.0 { return Some((if name == "waterskin" { [0.5, 0.33, 0.18] } else { [0.42, 0.26, 0.13] }, FAT)); } if (x - 0.5).abs() < 0.06 && y > 0.18 && y < 0.34 { return Some((WOOD[0], TH)); }
            if name == "waterskin_clean" && disc(x, y, 0.45, 0.52, 0.06, 0.06) < 1.0 { return Some(([0.5, 0.75, 0.95], FAT)); } None }
        "wheat" => { for k in 0..5 { let c = 0.38 + k as f64 * 0.06; if (x - c - (y - 0.5) * 0.1 * (k as f64 - 2.0)).abs() < 0.014 && y > 0.3 && y < 0.88 { return Some(([0.76, 0.66, 0.32], THIN)); } if disc(x, y, c - 0.02 * (k as f64 - 2.0), 0.24, 0.03, 0.09) < 1.0 { return Some(([0.88, 0.74, 0.36], FAT)); } } None }
        "jerky" => { for k in 0..3 { let c = 0.36 + k as f64 * 0.14; if (x - c).abs() < 0.05 && y > 0.22 + 0.04 * k as f64 && y < 0.8 { return Some((if (y * 14.0).sin() > 0.4 { [0.4, 0.15, 0.08] } else { [0.52, 0.22, 0.12] }, FAT)); } } None }
        "dried_berries" => { for (cx, cy) in [(0.4, 0.45), (0.56, 0.42), (0.48, 0.58), (0.62, 0.58), (0.36, 0.62)] { if disc(x, y, cx, cy, 0.07, 0.065) < 1.0 { return Some(([0.3, 0.12, 0.2], FAT)); } } None }
        "pine_nuts" => { for (cx, cy) in [(0.4, 0.44), (0.56, 0.4), (0.48, 0.56), (0.62, 0.56), (0.36, 0.6), (0.52, 0.68)] { if disc(x, y, cx, cy, 0.05, 0.035) < 1.0 { return Some(([0.86, 0.76, 0.56], FAT)); } } None }
        "bread" => { let r = disc(x, y, 0.5, 0.52, 0.32, 0.18); if r < 1.0 { return Some((if r > 0.6 && y < 0.52 { [0.56, 0.32, 0.14] } else if ((x * 10.0).floor() as i64 & 1) != 0 && y < 0.46 { [0.82, 0.62, 0.36] } else { [0.72, 0.48, 0.24] }, FAT)); } None }
        // Archet à feu : un arc de bois tendu d'une corde, la broche verticale et sa planchette.
        "fire_drill" => { let (dx, dy) = (x - 0.5, y - 0.32); let r = (dx * dx / 0.13 + dy * dy / 0.02).sqrt(); if (r - 1.0).abs() < 0.12 && dy < 0.02 { return Some((WOOD[1], FAT)); } if (y - 0.34).abs() < 0.008 && dx.abs() < 0.34 { return Some(([0.86, 0.8, 0.62], THIN)); }
            if (x - 0.5).abs() < 0.025 && y > 0.22 && y < 0.78 { return Some((WOOD[2], FAT)); } if y > 0.76 && y < 0.84 && (x - 0.5).abs() < 0.26 { return Some((WOOD[0], FAT)); } if (x - 0.5).hypot(y - 0.75) < 0.03 { return Some(([0.2, 0.1, 0.06], FAT)); } None }
        "bandage" => { let r = disc(x, y, 0.5, 0.5, 0.24, 0.24); if r < 1.0 { return Some((if r < 0.2 { [0.75, 0.73, 0.66] } else if ((r * 5.0) as i64 & 1) != 0 { [0.95, 0.93, 0.88] } else { [0.85, 0.83, 0.76] }, FAT)); } None }
        // Œuf d'apparition : une coque ovale, la teinte de la créature, des taches de la couleur de son pelage ou de sa peau.
        n if n.starts_with("egg_") => {
            let (base, spot): (C, C) = match &n[4..] { "rodeur" => ([0.42, 0.44, 0.38], [0.2, 0.22, 0.2]), "brigand" => ([0.55, 0.42, 0.3], [0.3, 0.12, 0.1]), "rodeuse" => ([0.32, 0.26, 0.22], [0.75, 0.2, 0.1]), "rampant" => ([0.18, 0.2, 0.24], [0.5, 0.15, 0.55]),
                "deer" => ([0.68, 0.45, 0.26], [0.92, 0.84, 0.7]), "fox" => ([0.8, 0.38, 0.12], [0.94, 0.93, 0.9]), "hare" => ([0.52, 0.37, 0.24], [0.86, 0.8, 0.7]), "crow" => ([0.1, 0.1, 0.12], [0.3, 0.3, 0.36]), "wolf" => ([0.42, 0.41, 0.39], [0.72, 0.7, 0.66]),
                "boar" => ([0.24, 0.17, 0.12], [0.5, 0.36, 0.3]), "bear" => ([0.32, 0.21, 0.13], [0.5, 0.38, 0.26]), "ibex" => ([0.6, 0.52, 0.4], [0.45, 0.4, 0.33]), "lizard" => ([0.5, 0.52, 0.3], [0.22, 0.42, 0.55]),
                "mackerel" => ([0.2, 0.42, 0.42], [0.86, 0.88, 0.9]), "reef" => ([0.98, 0.45, 0.1], [0.94, 0.93, 0.9]), "dolphin" => ([0.42, 0.48, 0.55], [0.8, 0.82, 0.84]), "crab" => ([0.82, 0.32, 0.14], [0.9, 0.78, 0.6]),
                "gull" => ([0.92, 0.92, 0.9], [0.62, 0.65, 0.7]), "cow" => ([0.94, 0.93, 0.9], [0.1, 0.1, 0.1]), "sheep" => ([0.93, 0.91, 0.86], [0.2, 0.17, 0.15]), "pig" => ([0.9, 0.66, 0.62], [0.7, 0.45, 0.42]), "horse" => ([0.4, 0.22, 0.12], [0.1, 0.07, 0.05]), "chicken" => ([0.94, 0.92, 0.86], [0.8, 0.12, 0.1]), "shark" => ([0.4, 0.45, 0.5], [0.85, 0.86, 0.86]),
                "fouisseur" => ([0.5, 0.47, 0.42], [0.86, 0.84, 0.78]), "abyssale" => ([0.1, 0.1, 0.16], [0.3, 0.85, 0.9]), "araignee" => ([0.16, 0.13, 0.12], [0.75, 0.1, 0.08]), "golem" => ([0.45, 0.47, 0.52], [0.7, 0.4, 0.95]), "magma" => ([0.14, 0.1, 0.09], [1.0, 0.45, 0.08]),
                "sylvain" => ([0.3, 0.2, 0.11], [0.3, 0.6, 0.15]), "noye" => ([0.15, 0.4, 0.42], [0.3, 0.9, 0.85]), "colosse" => ([0.1, 0.3, 0.3], [0.85, 0.75, 0.3]), "titan" => ([0.38, 0.26, 0.15], [0.5, 0.95, 1.0]), "automate" => ([0.62, 0.45, 0.2], [0.95, 0.75, 0.3]), "astronome" => ([0.1, 0.12, 0.3], [0.95, 0.78, 0.35]), "mere_racine" => ([0.32, 0.22, 0.13], [0.62, 0.1, 0.32]), "archimage" => ([0.2, 0.17, 0.46], [0.65, 0.5, 1.0]), "gardien_chacal" => ([0.16, 0.15, 0.17], [0.95, 0.76, 0.3]), "champion" => ([0.72, 0.5, 0.36], [0.8, 0.58, 0.28]), "golem_minerai" => ([0.36, 0.35, 0.34], [0.35, 0.75, 1.0]), "capitaine_fantome" => ([0.1, 0.13, 0.25], [0.55, 1.0, 0.9]), "roi_noye" => ([0.08, 0.25, 0.28], [0.95, 0.8, 0.2]), "gardien_soleil" => ([0.85, 0.65, 0.25], [1.0, 0.95, 0.6]), "premier_roi" => ([0.88, 0.85, 0.75], [0.9, 0.72, 0.2]), "maitre_forge" => ([0.2, 0.16, 0.14], [1.0, 0.45, 0.1]), "reine_glaces" => ([0.75, 0.9, 1.0], [0.3, 0.55, 0.95]), "archer" => ([0.88, 0.86, 0.78], [0.2, 0.18, 0.16]), "fantome" => ([0.6, 0.82, 0.97], [0.2, 0.45, 0.85]), "ver" => ([0.72, 0.62, 0.4], [0.4, 0.3, 0.16]),
                "harpie" => ([0.4, 0.34, 0.4], [0.85, 0.7, 0.55]), "bat" => ([0.2, 0.16, 0.16], [0.5, 0.36, 0.36]), "glowbug" => ([0.1, 0.16, 0.14], [0.4, 1.0, 0.75]), _ => ([0.25, 0.3, 0.38], [0.8, 0.8, 0.82]) };
            let (dx, dy) = (x - 0.5, y - 0.52); let ry = if dy > 0.0 { 0.36 } else { 0.3 }; let r = (dx * dx / 0.075 + dy * dy / (ry * ry)).sqrt(); if r > 1.0 { return None; }
            let sp = crate::noise::hash_float((x * 9.0) as i32, (y * 9.0) as i32, 5, 77) < 0.28 && r < 0.9; let shade = 1.0 - 0.35 * r * r + if dx < -0.06 && dy > 0.06 { 0.15 } else { 0.0 };
            let c = if sp { spot } else { base }; return Some(([c[0] * shade, c[1] * shade, c[2] * shade], FAT));
        }
        // Sceptre des Rois : une hampe d'os, des bagues d'or, un crâne couronné au sommet.
        "sceptre_des_rois" => { let t = (x + y - 1.0) / std::f64::consts::SQRT_2; let n = (x - y) / std::f64::consts::SQRT_2; let bone: C = [0.88, 0.84, 0.72]; let gold: C = [0.92, 0.72, 0.22];
            if disc(x, y, 0.3, 0.3, 0.13, 0.12) < 1.0 { let (dx, dy) = (x - 0.3, y - 0.3); if (dx + 0.045).hypot(dy - 0.01) < 0.03 || (dx - 0.045).hypot(dy - 0.01) < 0.03 { return Some(([0.12, 0.1, 0.08], FAT)); } return Some((bone, FAT)); }
            if y < 0.2 && (x - 0.3).abs() < 0.14 && y > 0.11 && ((x * 30.0) as i32) % 2 == 0 { return Some((gold, FAT)); }
            if n.abs() < 0.035 && t > -0.26 && t < 0.5 { return Some((if ((t * 14.0).rem_euclid(3.0)) < 0.5 { gold } else { bone }, FAT)); } None }
        // Boussole du Capitaine : un boîtier de cuivre rond, la rose des vents, l'aiguille rouge et bleue, le verre fêlé.
        // Pierre-Cœur : un gros cristal taillé, bleu, serti dans une gangue de roche grise veinée de fer ; il luit en son cœur.
        // Couronne de laurier d'or : un anneau de feuilles d'or en éventail, deux rubans rouges qui pendent.
        // Scarabée d'or : un corps ovale d'or, la tête, la ligne des élytres, six pattes fines.
        // Orbe des arcanes : une sphère de cristal violet, un tourbillon de lumière en son cœur, posée sur trois griffes d'argent.
        "orbe_arcanes" => { let (dx, dy) = (x - 0.5, y - 0.44); let r = (dx * dx + dy * dy).sqrt();
            if dy > 0.26 && dy < 0.4 && (dx.abs() < 0.03 || (dx.abs() - 0.16 + (dy - 0.26) * 0.5).abs() < 0.03) { return Some(([0.8, 0.82, 0.9], FAT)); }
            if r > 0.3 { return None; } let a = dy.atan2(dx) + r * 14.0; let swirl = (a * 2.0).sin() * 0.5 + 0.5; let g = 1.0 - r / 0.3;
            return Some(([0.35 + 0.5 * g * g + 0.15 * swirl * g, 0.22 + 0.45 * g * g, 0.7 + 0.3 * g], FAT)); }
        "scarabee_or" => { let (dx, dy) = (x - 0.5, y - 0.55); if dy < -0.22 && dy > -0.34 && dx.abs() < 0.1 { return Some(([0.8, 0.6, 0.18], FAT)); }
            if (dx / 0.24).powi(2) + (dy / 0.3).powi(2) <= 1.0 { if dx.abs() < 0.012 && dy > -0.1 { return Some(([0.55, 0.38, 0.08], FAT)); } let g = 1.0 - ((dx + 0.08) / 0.24).powi(2) - ((dy + 0.1) / 0.3).powi(2); return Some(([0.85 + 0.15 * g.max(0.0), 0.62 + 0.3 * g.max(0.0), 0.18 + 0.4 * g.max(0.0)], FAT)); }
            for k in [-0.12, 0.0, 0.12] { let (lx, ly) = (dx.abs() - 0.3, dy - k - (dx.abs() - 0.24) * 0.6); if dx.abs() > 0.22 && dx.abs() < 0.36 && ly.abs() < 0.02 && lx < 0.06 { return Some(([0.6, 0.42, 0.1], FAT)); } } return None; }
        // Masque funéraire : un visage d'or, le némès rayé de bleu, deux yeux soulignés de noir, la barbe postiche.
        "masque_funeraire" => { let (dx, dy) = (x - 0.5, y - 0.5); let (ax, ay) = (dx.abs(), dy);
            if ay > 0.26 && ay < 0.42 && ax < 0.04 { return Some(([0.2, 0.3, 0.7], FAT)); }
            if (ax / 0.18).powi(2) + ((ay + 0.02) / 0.26).powi(2) <= 1.0 { if (ay + 0.06).abs() < 0.03 && (ax - 0.08).abs() < 0.045 { return Some((if (ax - 0.08).abs() < 0.02 { [0.95, 0.95, 0.9] } else { [0.08, 0.08, 0.1] }, FAT)); } return Some(([1.0, 0.8, 0.32], FAT)); }
            if ay > -0.3 && ay < 0.3 && ax < 0.36 && ax > 0.14 - ay * 0.2 { return Some((if ((ay + 0.3) * 18.0) as i32 % 2 == 0 { [0.95, 0.76, 0.3] } else { [0.2, 0.32, 0.72] }, FAT)); } return None; }
        "couronne_laurier" => { let (dx, dy) = (x - 0.5, y - 0.45); let r = (dx * dx + dy * dy * 1.6).sqrt();
            if dy > 0.12 && (dx.abs() - 0.08).abs() < 0.035 && dy < 0.42 { return Some(([0.8, 0.12, 0.1], FAT)); }
            if !(0.2..=0.36).contains(&r) || dy > 0.16 { return None; } let a = dx.atan2(dy); let leaf = ((a * 9.0).sin() * 0.5 + 0.5) * (r - 0.2) / 0.16;
            return Some((if leaf > 0.55 { [1.0, 0.86, 0.4] } else if leaf > 0.2 { [0.88, 0.66, 0.2] } else { [0.6, 0.42, 0.12] }, FAT)); }
        "pierre_coeur" => { let (dx, dy) = (x - 0.5, y - 0.52); let (ax, ay) = (dx.abs(), dy.abs());
            if ax + ay * 0.75 > 0.4 || ax > 0.34 { return None; } if ax + ay * 0.75 > 0.3 { let h = ((x * 37.0).floor() + (y * 41.0).floor()) as i32 % 5; return Some((if h == 0 { [0.66, 0.42, 0.3] } else { [0.4 + 0.04 * h as f64, 0.39 + 0.04 * h as f64, 0.38 + 0.04 * h as f64] }, FAT)); }
            let g = 1.0 - (ax + ay * 0.75) / 0.3; if (dx - dy).abs() < 0.012 || (dx + dy).abs() < 0.012 || ay < 0.008 { return Some(([0.55, 0.85, 1.0], FAT)); } return Some(([0.18 + 0.6 * g * g, 0.45 + 0.5 * g, 0.85 + 0.15 * g], FAT)); }
        "boussole_capitaine" => { let (dx, dy) = (x - 0.5, y - 0.52); let r = dx.hypot(dy); let cu: C = [0.78, 0.48, 0.25];
            if r > 0.36 { return None; } if r > 0.3 { return Some(([cu[0] * (1.15 - r), cu[1] * (1.15 - r), cu[2]], FAT)); }
            if (dx - dy * 0.2 - 0.05).abs() < 0.008 && dy < 0.0 { return Some(([0.85, 0.95, 1.0], FAT)); }
            let along = dx * 0.6 + dy * 0.8; let across = (dx * 0.8 - dy * 0.6).abs(); if across < 0.045 * (1.0 - along.abs() / 0.25).max(0.0) * 1.6 && along.abs() < 0.25 { return Some((if along < 0.0 { [0.85, 0.15, 0.1] } else { [0.2, 0.3, 0.7] }, FAT)); }
            if (dx.abs() < 0.012 || dy.abs() < 0.012) && r < 0.26 { return Some(([0.45, 0.35, 0.25], FAT)); } return Some(([0.93, 0.9, 0.8], FAT)); }
        // Graine-Mère : une graine en goutte, brune et veinée d'or, un germe vert qui pointe, une lueur au cœur.
        "graine_mere" => { let (dx, dy) = (x - 0.5, y - 0.58); let r = (dx * dx / 0.075 + dy * dy / 0.11).sqrt() * (1.0 + 0.6 * (-dy).max(0.0) * 1.5);
            if y < 0.32 && (x - 0.5 - (0.32 - y) * 0.6).abs() < 0.035 && y > 0.12 { return Some(([0.45, 0.75, 0.25], FAT)); } if y < 0.22 && y > 0.1 && (x - 0.62).abs() < 0.08 && (y - 0.16).abs() < 0.04 { return Some(([0.5, 0.8, 0.3], FAT)); }
            if r > 1.0 { return None; } if r < 0.3 { return Some(([0.85, 0.95, 0.5], FAT)); } if ((dx * 9.0).sin() + dy * 6.0).abs() < 0.25 { return Some(([0.8, 0.62, 0.25], FAT)); } return Some(([0.42 * (1.2 - r * 0.4), 0.28 * (1.2 - r * 0.4), 0.14], FAT)); }
        // Astrolabe : un disque d'or, un anneau gravé, une araignée ajourée, l'anneau de suspension en haut.
        "astrolabe" => { let (dx, dy) = (x - 0.5, y - 0.56); let r = dx.hypot(dy); let gold: C = [0.95, 0.76, 0.32];
            if ((x - 0.5).powi(2) + (y - 0.15).powi(2)).sqrt() < 0.07 && ((x - 0.5).powi(2) + (y - 0.15).powi(2)).sqrt() > 0.035 { return Some((gold, FAT)); }
            if r > 0.35 { return None; } if r > 0.29 { return Some(([gold[0] * 0.8, gold[1] * 0.75, gold[2] * 0.6], FAT)); }
            let a = dy.atan2(dx); if r > 0.24 && ((a * 24.0 / std::f64::consts::TAU).rem_euclid(1.0) - 0.5).abs() < 0.12 { return Some(([0.35, 0.25, 0.1], FAT)); }
            if (r - 0.13).abs() < 0.025 || (dx.abs() < 0.02 && r < 0.24) || ((dx - dy * 0.3).abs() < 0.018 && r < 0.2) { return Some(([0.55, 0.4, 0.15], FAT)); }
            if ((x - 0.62).powi(2) + (y - 0.45).powi(2)).sqrt() < 0.035 { return Some(([0.9, 0.95, 1.0], FAT)); } return Some((gold, FAT)); }
        // Cœur d'horloge : un boîtier de laiton rond, un cadran d'émail, deux aiguilles, la couronne de remontoir en haut.
        "coeur_horloge" => { let (dx, dy) = (x - 0.5, y - 0.54); let r = dx.hypot(dy); let gold: C = [0.9, 0.7, 0.3];
            if (x - 0.5).abs() < 0.05 && y > 0.1 && y < 0.2 { return Some((gold, FAT)); } if r > 0.34 { return None; } if r > 0.27 { return Some(([gold[0] * (1.1 - r), gold[1] * (1.1 - r), gold[2]], FAT)); }
            if r < 0.03 { return Some(([0.2, 0.15, 0.1], FAT)); } let a = dy.atan2(dx); let near = |ang: f64, len: f64, w: f64| { let (ux, uy) = (ang.cos(), ang.sin()); let t = dx * ux + dy * uy; t > 0.0 && t < len && (dx * uy - dy * ux).abs() < w };
            if near(-std::f64::consts::FRAC_PI_2, 0.22, 0.02) || near(0.3, 0.15, 0.025) { return Some(([0.15, 0.12, 0.1], FAT)); }
            if r > 0.22 && ((a * 12.0 / std::f64::consts::TAU).rem_euclid(1.0) - 0.5).abs() < 0.08 { return Some(([0.3, 0.25, 0.2], FAT)); } return Some(([0.98, 0.95, 0.86], FAT)); }
        // Noyau d'Éther : une sphère de cristal bleu, une spirale plus claire, un cerclage de bronze.
        "noyau_ether" => { let (dx, dy) = (x - 0.5, y - 0.5); let r = dx.hypot(dy); if r > 0.33 { return None; } if r > 0.28 { return Some(([0.56, 0.42, 0.22], FAT)); }
            let a = dy.atan2(dx); let sp = ((a / std::f64::consts::TAU + r * 3.0).rem_euclid(1.0) - 0.5).abs() < 0.1; let k = 1.0 - r * 1.5; return Some((if sp { [0.75, 1.0, 1.0] } else { [0.25 * k, 0.7 * k, 1.0 * k] }, FAT)); }
        // Engrenage d'Aether : une roue dentée d'alliage pâle, percée au centre.
        "engrenage_aether" => { let (dx, dy) = (x - 0.5, y - 0.5); let r = dx.hypot(dy); let a = dy.atan2(dx); let tooth = ((a * 10.0 / std::f64::consts::TAU).rem_euclid(1.0) - 0.5).abs() < 0.22;
            if r > 0.4 || (r > 0.32 && !tooth) || r < 0.08 { return None; } let k = if r < 0.14 { 0.7 } else { 1.0 }; return Some(([0.78 * k, 0.76 * k, 0.7 * k], FAT)); }
        // Circuit de cristal : une plaque violette, des pistes d'or, une puce sombre au centre.
        // Patron d'arme énergétique : une plaque de cristal turquoise, gravée d'une lame et d'un cercle.
        "patron_ether" => { let (dx, dy) = (x - 0.5, y - 0.5); if dx.abs() > 0.3 || dy.abs() > 0.36 { return None; } let line = (dx.abs() < 0.025 && dy.abs() < 0.26) || ((dx.hypot(dy + 0.12) - 0.13).abs() < 0.02);
            return Some((if line { [0.95, 0.8, 0.35] } else if dx.abs() > 0.27 || dy.abs() > 0.33 { [0.15, 0.45, 0.5] } else { [0.3, 0.8, 0.85] }, FAT)); }
        // Registre des Sans-Noms : un livre relié de cuir rouge, des fermoirs de bronze, une étiquette blanche.
        // Dossier du Puits : une chemise de parchemin, un sceau de cire blanche cerclé d'or.
        // Stabilisateur : un anneau de bronze, un cristal turquoise au centre, deux ergots.
        "stabilisateur" => { let (dx, dy) = (x - 0.5, y - 0.5); let r = dx.hypot(dy); if r < 0.13 { return Some(([0.35, 0.95, 0.92], FAT)); } if r > 0.22 && r < 0.34 { return Some(([0.72, 0.52, 0.25], FAT)); }
            if dx.abs() < 0.04 && r < 0.42 && r >= 0.34 { return Some(([0.55, 0.38, 0.18], FAT)); } return None; }
        "dossier_puits" => { let (dx, dy) = (x - 0.5, y - 0.5); if dx.abs() > 0.32 || dy.abs() > 0.26 { return None; } let r = dx.hypot(dy - 0.06);
            if r < 0.08 { return Some(([0.95, 0.93, 0.86], FAT)); } if r < 0.1 { return Some(([0.85, 0.66, 0.25], FAT)); } return Some(([0.78, 0.68, 0.5], FAT)); }
        "registre_sans_noms" => { let (dx, dy) = (x - 0.5, y - 0.5); if dx.abs() > 0.28 || dy.abs() > 0.36 { return None; } if dx < -0.22 { return Some(([0.35, 0.08, 0.06], FAT)); }
            if dx.abs() < 0.12 && (dy + 0.12).abs() < 0.06 { return Some(([0.9, 0.86, 0.75], FAT)); } if dx > 0.22 && dy.abs() > 0.25 { return Some(([0.8, 0.6, 0.3], FAT)); } return Some(([0.6, 0.12, 0.1], FAT)); }
        "circuit_cristal" => { let (dx, dy) = (x - 0.5, y - 0.5); if dx.abs() > 0.32 || dy.abs() > 0.24 { return None; } if dx.abs() < 0.08 && dy.abs() < 0.07 { return Some(([0.12, 0.1, 0.14], FAT)); }
            let trace = ((dy * 20.0).rem_euclid(3.0) < 0.6 && dx.abs() > 0.1) || ((dx * 20.0).rem_euclid(4.0) < 0.6 && dy.abs() > 0.1); return Some((if trace { [0.95, 0.75, 0.3] } else { [0.55, 0.3, 0.8] }, FAT)); }
        // Cœur de glace : un cristal taillé, bleu pâle, plus clair au cœur, une étincelle blanche.
        "coeur_glace" => { let (dx, dy) = (x - 0.5, y - 0.5); let d = dx.abs() / 0.26 + dy.abs() / 0.38; if d > 1.0 { return None; }
            if (dx + 0.06).hypot(dy + 0.1) < 0.04 { return Some(([1.0, 1.0, 1.0], FAT)); } let k = 1.0 - d * 0.5; return Some(([0.55 * k + 0.2 * (dx > 0.0) as u8 as f64, 0.82 * k, 1.0 * k], FAT)); }
        // Disque du Soleil : un disque d'or, un cœur plus clair, douze rayons.
        "disque_solaire" => { let (dx, dy) = (x - 0.5, y - 0.5); let r = dx.hypot(dy); let a = dy.atan2(dx);
            if r < 0.12 { return Some(([1.0, 0.93, 0.6], FAT)); } if r < 0.27 { return Some(([0.95 - r, 0.72 - r * 0.5, 0.22], FAT)); }
            if r < 0.44 && ((a * 12.0 / std::f64::consts::TAU).rem_euclid(1.0) - 0.5).abs() < 0.18 { return Some(([0.92, 0.7, 0.2], FAT)); } None }
        // Couronne du Roi noyé : un bandeau d'or verdi, cinq fleurons, trois perles.
        "couronne_noyee" => { let gold = |k: f64| -> C { [0.85 * k, 0.68 * k, 0.22 * k] }; let green = [0.35, 0.6, 0.45];
            if y > 0.55 && y < 0.78 && (x - 0.5).abs() < 0.36 { return Some((if ((x * 13.0) as i32 + (y * 9.0) as i32) % 5 == 0 { green } else { gold(1.05 - (y - 0.55)) }, FAT)); }
            for k in 0..5 { let cx = 0.18 + k as f64 * 0.16; if (x - cx).abs() < 0.05 + (0.55 - y).max(0.0) * 0.0 && y > 0.3 && y <= 0.55 && (x - cx).abs() < 0.05 * (1.0 + (y - 0.3) * 4.0) { return Some((gold(1.15), FAT)); } }
            for cx in [0.34, 0.5, 0.66] { if disc(x, y, cx, 0.66, 0.035, 0.035) < 1.0 { return Some(([0.95, 0.93, 0.88], FAT)); } }
            None }
        // Scarabée d'Éther : un corps d'or ovale, deux élytres de cristal bleu, une tête et six pattes d'or.
        "scarabee_ether" => { let (dx, dy) = (x - 0.5, y - 0.52); if (dx / 0.2).powi(2) + (dy / 0.28).powi(2) <= 1.0 { let wing = dx.abs() > 0.02 && dy > -0.12; let k = 0.75 + 0.25 * (1.0 - (dy + 0.28) / 0.56);
                return Some((if wing { [0.35 * k, 0.7 * k, 1.0 * k.min(1.0)] } else { [0.95 * k, 0.75 * k, 0.3 * k] }, FAT)); }
            if disc(x, y, 0.5, 0.2, 0.09, 0.07) < 1.0 { return Some(([0.85, 0.65, 0.25], FAT)); }
            for (py, sx) in [(0.4, 1.0), (0.52, 1.0), (0.64, 1.0), (0.4, -1.0), (0.52, -1.0), (0.64, -1.0)] { let (lx, ly) = (0.5 + sx * 0.27, py + 0.04); if (x - lx).abs() < 0.07 && (y - ly).abs() < 0.018 { return Some(([0.8, 0.6, 0.2], FAT)); } } None }
        // Cœur du Néant : un éclat noir, cerclé de violet, une lueur au centre.
        "coeur_neant" => { let d = disc(x, y, 0.5, 0.5, 0.26, 0.3); if d > 1.0 { return None; } if d < 0.25 { return Some(([0.8, 0.4, 1.0], FAT)); } if d > 0.8 { return Some(([0.4, 0.15, 0.55], FAT)); } Some(([0.06, 0.04, 0.1], FAT)) }
        // Journal d'Aren : un carnet de cuir brun, une sangle, des pages gondolées.
        "journal_aren" => { if (x - 0.5).abs() > 0.28 || y < 0.14 || y > 0.86 { return None; } if (x - 0.5).abs() > 0.24 && x > 0.5 { return Some(([0.9, 0.86, 0.72], FAT)); }
            if (y - 0.5).abs() < 0.03 { return Some(([0.25, 0.15, 0.08], FAT)); } let k = 0.85 + 0.15 * ((y * 30.0).sin() * 0.5 + 0.5); Some(([0.45 * k, 0.28 * k, 0.15 * k], FAT)) }
        // Tablette du conseil : une plaque de cristal pâle, des lignes de runes bleues.
        "tablette_vaelkar" => { if (x - 0.5).abs() > 0.26 || y < 0.12 || y > 0.88 { return None; } if ((y - 0.2) * 10.0).fract() < 0.25 && (x - 0.5).abs() < 0.18 && y > 0.25 && y < 0.8 { return Some(([0.4, 0.75, 1.0], FAT)); }
            Some(([0.75, 0.85, 0.9], FAT)) }
        // Rune du serment : une tablette d'ardoise, une silhouette enchaînée gravée, des runes qui luisent de bleu.
        "rune_serment" => { if (x - 0.5).abs() > 0.3 || y < 0.12 || y > 0.88 { return None; } let edge = (x - 0.5).abs() > 0.26 || y < 0.16 || y > 0.84;
            if edge { return Some(([0.24, 0.26, 0.3], FAT)); }
            if disc(x, y, 0.5, 0.36, 0.06, 0.06) < 1.0 || ((x - 0.5).abs() < 0.05 && y > 0.4 && y < 0.62) { return Some(([0.08, 0.08, 0.1], FAT)); }
            if (y - 0.5).abs() < 0.015 && (x - 0.5).abs() < 0.18 { return Some(([0.5, 0.5, 0.5], FAT)); }
            if (y - 0.74).abs() < 0.025 && ((x * 20.0) as i32) % 2 == 0 { return Some(([0.5, 0.85, 1.0], FAT)); }
            Some(([0.36, 0.38, 0.42], FAT)) }
        // Cape du loup gris : une fourrure grise en trapèze, une broche de bronze au col.
        "cape_thoren" => { let w = 0.2 + (y - 0.15) * 0.3; if y < 0.15 || y > 0.88 || (x - 0.5).abs() > w { return None; }
            if disc(x, y, 0.5, 0.2, 0.06, 0.05) < 1.0 { return Some(([0.85, 0.6, 0.25], FAT)); }
            let k = 0.8 + 0.2 * ((y * 40.0 + x * 7.0).sin() * 0.5 + 0.5); Some(([0.58 * k, 0.56 * k, 0.52 * k], FAT)) }
        // Voile des sables : une étoffe indigo qui tombe en pointe, bordée d'or, un éclat bleu au front.
        "voile_nayra" => { let w = 0.38 - (y - 0.15) * 0.25; if y < 0.15 || y > 0.88 || (x - 0.5).abs() > w { return None; }
            if disc(x, y, 0.5, 0.24, 0.05, 0.04) < 1.0 { return Some(([0.7, 0.95, 1.0], FAT)); }
            if (x - 0.5).abs() > w - 0.05 || y > 0.83 || (y - 0.27).abs() < 0.02 { return Some(([0.95, 0.76, 0.3], FAT)); }
            let k = 0.8 + 0.2 * ((x * 30.0).sin() * 0.5 + 0.5); Some(([0.16 * k, 0.2 * k, 0.48 * k], FAT)) }
        // Prisme de mémoire : un cristal bleu taillé en losange, serti d'or en haut et en bas, une lueur blanche au cœur.
        "prisme_memoire" => { let (dx, dy) = ((x - 0.5).abs(), (y - 0.5).abs()); if dx / 0.24 + dy / 0.38 > 1.0 { return None; }
            if dy > 0.3 { return Some(([0.95, 0.75, 0.25], FAT)); } if disc(x, y, 0.5, 0.5, 0.06, 0.09) < 1.0 { return Some(([0.95, 0.98, 1.0], FAT)); }
            let k = 0.6 + 0.4 * (1.0 - dy / 0.38) + if x < 0.5 { 0.15 } else { -0.1 }; Some(([0.3 * k, 0.65 * k, 1.0 * k.min(1.0)], FAT)) }
        // Éclat du Néant : une pierre noire à facettes, une lueur violette au cœur, deux fissures de lumière.
        "eclat_neant" => { let d = disc(x, y, 0.5, 0.54, 0.27, 0.31); if d >= 1.0 { return None; }
            if disc(x, y, 0.5, 0.54, 0.1, 0.12) < 1.0 { return Some(([0.95, 0.55, 1.0], FAT)); }
            if ((x - 0.5) * 1.6 + (y - 0.4)).abs() < 0.025 && y < 0.6 || ((x - 0.52) - (y - 0.7) * 0.8).abs() < 0.02 && y > 0.6 { return Some(([0.75, 0.35, 0.95], FAT)); }
            let k = 0.18 + 0.22 * (1.0 - d) + if x < 0.45 && y < 0.5 { 0.12 } else { 0.0 }; Some(([k * 0.7, k * 0.55, k], FAT)) }
        // Idole engloutie : une figurine de jade trapue, la tête ronde, deux yeux d'or, les bras croisés sur le ventre, un socle sombre.
        "idole_engloutie" => { let jade = |k: f64| -> C { [0.18 * k, 0.55 * k, 0.4 * k] };
            if y > 0.8 && y < 0.88 && (x - 0.5).abs() < 0.22 { return Some(([0.2, 0.18, 0.16], FAT)); }
            for ex in [0.44, 0.56] { if disc(x, y, ex, 0.3, 0.035, 0.03) < 1.0 { return Some(([1.0, 0.8, 0.25], FAT)); } }
            let head = disc(x, y, 0.5, 0.3, 0.15, 0.14); let body = disc(x, y, 0.5, 0.6, 0.19, 0.22);
            if head < 1.0 { return Some((jade(1.15 - 0.4 * head + if x < 0.46 { 0.15 } else { 0.0 }), FAT)); }
            if body < 1.0 && y < 0.8 { let arms = (y - 0.58).abs() < 0.035 && (x - 0.5).abs() < 0.16; return Some((jade(if arms { 0.7 } else { 1.05 - 0.35 * body + if x < 0.44 { 0.12 } else { 0.0 } }), FAT)); }
            None }
        // Perle : une bille nacrée, des reflets roses et verts, un point de lumière.
        "pearl" => { let r = disc(x, y, 0.5, 0.52, 0.2, 0.2); if r >= 1.0 { return None; } let t = (x - 0.42).hypot(y - 0.44); if t < 0.05 { return Some(([1.0, 1.0, 1.0], FAT)); }
            let k = 1.0 - 0.35 * r; let tint = (x * 7.0 + y * 5.0).sin() * 0.04; Some(([(0.92 + tint) * k, (0.88 - tint) * k, (0.9 + tint * 0.5) * k], FAT)) }
        // Dent de requin : un triangle d'ivoire aux bords dentelés, la racine plus sombre.
        "shark_tooth" => { let (dx, h) = ((x - 0.5).abs(), (y - 0.18) / 0.62); if !(0.0..=1.0).contains(&h) { return None; } let half = 0.24 * h + if ((y * 40.0).floor() as i64) & 1 != 0 { 0.012 } else { 0.0 };
            if dx > half { return None; } Some((if h > 0.82 { [0.62, 0.52, 0.4] } else if dx > half - 0.03 { [0.98, 0.96, 0.9] } else { [0.88, 0.85, 0.76] }, FAT)) }
        // Croc de bête : un croc recourbé, l'émail blanc, la racine brune.
        "beast_fang" => { let (cx, cy) = (0.2, 0.3); let d = (x - cx).hypot(y - cy); let a = (y - cy).atan2(x - cx); if !(-0.2..=1.45).contains(&a) { return None; } let t = (a + 0.2) / 1.65; let w = 0.09 * (1.0 - t) + 0.012;
            if (d - 0.48).abs() > w { return None; } Some((if t < 0.22 { [0.55, 0.4, 0.28] } else if d > 0.48 + w * 0.4 { [0.98, 0.96, 0.9] } else { [0.86, 0.82, 0.72] }, FAT)) }
        // Plaque de chitine : un écusson sombre et luisant, en segments, un reflet violet.
        "chitin_plate" => { let (dx, dy) = ((x - 0.5).abs(), y - 0.5); if dx > 0.32 - (dy.abs() * 0.4) || dy.abs() > 0.3 { return None; } let seg = ((y * 7.0).fract() < 0.12) as i32;
            let gl = (dx < 0.12 && dy < -0.05) as i32 as f64; Some((if seg == 1 { [0.06, 0.05, 0.08] } else { [0.2 + 0.2 * gl, 0.14 + 0.12 * gl, 0.26 + 0.25 * gl] }, FAT)) }
        // Machine volante : deux ailes de toile en arc, leurs nervures sombres, le berceau de bois au milieu.
        "flying_machine" => { let (dx, dy) = (x - 0.5, y - 0.5); let ax = dx.abs();
            if ax < 0.09 && dy > -0.05 && dy < 0.3 { return Some(([0.47, 0.33, 0.18], FAT)); } // le berceau
            let top = -0.12 - 0.16 * (ax / 0.46).powi(2) + 0.08 * (ax / 0.46); let bot = top + 0.3 * (1.0 - (ax / 0.46).powi(2)) + 0.02;
            if ax > 0.46 || dy < top || dy > bot { return None; }
            if (dy - top) < 0.03 || ((ax * 14.0).fract() < 0.12) { return Some(([0.3, 0.2, 0.11], TH)); }
            Some((if (ax * 7.0) as i64 % 2 == 0 { [0.88, 0.82, 0.67] } else { [0.8, 0.73, 0.58] }, TH)) }
        // Barque : une coque de bois vue de côté, son plat-bord sombre, une rame en travers.
        "boat" => { let (dx, dy) = (x - 0.5, y - 0.6); let oar = { let t = (x - 0.2) / 0.62; (0.0..=1.0).contains(&t) && (y - (0.22 + 0.5 * t)).abs() < (if t > 0.78 { 0.06 } else { 0.022 }) };
            let hull = dy > -0.1 && dy < 0.16 && dx.abs() < 0.42 - (dy + 0.1) * 0.9 * (dx.signum() * 0.0 + 1.0) * 0.6;
            if oar && !hull { return Some(([0.7, 0.56, 0.36], TH)); } if !hull { return None; }
            Some((if dy < -0.05 { [0.3, 0.19, 0.1] } else if ((dy + 0.1) * 30.0) as i64 % 2 == 0 { [0.56, 0.38, 0.22] } else { [0.47, 0.31, 0.17] }, FAT)) }
        // Carte au trésor : un parchemin roulé aux deux bouts, une côte, un chemin en pointillés jusqu'à une croix rouge.
        "treasure_map" => { let (dx, dy) = (x - 0.5, y - 0.5); if dx.abs() > 0.36 || dy.abs() > 0.27 { return None; }
            if dx.abs() > 0.31 { return Some((if dy.abs() > 0.24 { [0.5, 0.36, 0.2] } else { [0.72, 0.58, 0.38] }, FAT)); } // les rouleaux
            let cross = { let (u, v) = (x - 0.64, y - 0.38); (u - v).abs() < 0.03 && u.abs() < 0.06 || (u + v).abs() < 0.03 && u.abs() < 0.06 };
            let path = { let t = ((x - 0.24) / 0.38).clamp(0.0, 1.0); let py = 0.66 - 0.28 * t + 0.06 * (t * 9.0).sin(); (y - py).abs() < 0.018 && x > 0.24 && x < 0.6 && ((x * 30.0) as i64 & 1) == 0 };
            let coast = (y - (0.24 + 0.05 * (x * 14.0).sin())).abs() < 0.015;
            Some((if cross { [0.78, 0.12, 0.08] } else if path { [0.35, 0.22, 0.12] } else if coast { [0.3, 0.42, 0.5] } else if (x * 23.0 + y * 17.0).sin() > 0.93 { [0.78, 0.66, 0.46] } else { [0.9, 0.81, 0.6] }, TH)) }
        // Pièce usée : un disque de bronze terni, un cercle gravé, une effigie effacée, un éclat de lumière.
        "worn_coin" => { let r = disc(x, y, 0.5, 0.5, 0.26, 0.26); if r >= 1.0 { return None; } let ring = (r - 0.72).abs() < 0.08; let mark = disc(x, y, 0.5, 0.48, 0.09, 0.12) < 1.0;
            let glint = (x - 0.38).hypot(y - 0.36) < 0.05; Some((if glint { [0.96, 0.84, 0.5] } else if ring || mark { [0.48, 0.36, 0.16] } else { [0.7, 0.55, 0.26] }, FAT)) }
        // Chiffon : un morceau d'étoffe usée, rayé, aux bords effilochés.
        "rag" => { let (dx, dy) = ((x - 0.5).abs(), (y - 0.5).abs()); let fray = 0.03 * ((x * 37.0).sin() + (y * 41.0).cos()); if dx > 0.3 + fray || dy > 0.24 + fray { return None; }
            if ((x * 29.0 + 3.0).sin() * (y * 23.0).sin()) > 0.75 { return None; } Some((if ((y * 10.0).floor() as i64) & 1 != 0 { [0.6, 0.55, 0.46] } else { [0.5, 0.45, 0.38] }, TH)) }
        // Ferraille rouillée : une plaque de fer tordue, rongée de rouille orange, des trous de rivets.
        "rusty_scrap" => { let (dx, dy) = (x - 0.5, y - 0.52); let edge = 0.28 + 0.05 * (dx * 19.0).sin() + 0.04 * (dy * 13.0).cos(); if dx.abs() > edge || dy.abs() > 0.22 + 0.04 * (dx * 11.0).sin() { return None; }
            if (x - 0.34).hypot(y - 0.42) < 0.03 || (x - 0.66).hypot(y - 0.62) < 0.03 { return None; } let rust = ((x * 17.0).sin() * (y * 13.0).cos() + (x * 5.0 + y * 7.0).sin() * 0.6) > 0.1;
            Some((if rust { [0.6, 0.3, 0.12] } else { [0.42, 0.4, 0.38] }, TH)) }
        // Seau de lait : le seau de bois cerclé de fer, le lait blanc à ras bord.
        "milk_bucket" => { let (dx, y0) = ((x - 0.5).abs(), 0.3); if y > y0 && y < 0.82 && dx < 0.2 + (y - y0) * 0.08 { return Some((if y < y0 + 0.06 { [0.96, 0.95, 0.9] } else if ((y * 10.0) as i64) % 3 == 0 { [0.45, 0.45, 0.48] } else { WOOD[1] }, FAT)); }
            if (x - 0.5).hypot(y - 0.3) < 0.3 && (x - 0.5).hypot(y - 0.3) > 0.27 && y < 0.3 { return Some(([0.4, 0.4, 0.42], THIN)); } None }
        // Œuf de poule, cru ou cuit (au plat : le blanc et le jaune).
        "chicken_egg" => { let r = disc(x, y, 0.5, 0.52, 0.17, 0.22); if r < 1.0 { return Some(([0.92 - 0.2 * r, 0.82 - 0.2 * r, 0.66 - 0.2 * r], FAT)); } None }
        "cooked_egg" => { if disc(x, y, 0.5, 0.52, 0.12, 0.1) < 1.0 { return Some(([0.98, 0.72, 0.1], FAT)); } if disc(x, y, 0.5, 0.52, 0.3, 0.24) < 1.0 + 0.15 * (x * 17.0).sin() { return Some(([0.97, 0.95, 0.9], TH)); } None }
        // Plume : un rachis courbé, des barbes de part et d'autre.
        "feather" => { let c = 0.5 + 0.12 * ((y - 0.5) * 3.0).sin(); let w = 0.1 * (1.0 - ((y - 0.45) / 0.4).powi(2)).max(0.0); if y > 0.12 && y < 0.88 && (x - c).abs() < 0.012 { return Some(([0.85, 0.82, 0.74], THIN)); }
            if y > 0.12 && y < 0.8 && (x - c).abs() < w && ((y * 40.0 + (x - c).abs() * 30.0) as i64) % 2 == 0 { return Some(([0.96, 0.95, 0.92], THIN)); } None }
        // Cisailles : deux lames de fer en V, la boucle de l'anneau.
        "shears" => { let (s, p) = ((x + y) * R2, (y - x) * R2); for sg in [-1.0, 1.0] { let q = p - sg * (s - 0.62) * 0.18; if s > 0.62 && s < 1.2 && q.abs() < 0.045 * (1.25 - s) / 0.6 + 0.01 { return Some(([0.72, 0.74, 0.78], THIN)); } }
            let r = crate::det::hypot2(s - 0.42, p); if r < 0.18 && r > 0.11 { return Some(([0.5, 0.5, 0.55], TH)); } if s > 0.55 && s <= 0.64 && p.abs() < 0.05 { return Some(([0.4, 0.4, 0.44], TH)); } None }
        // Selle : le siège de cuir creusé, le pommeau, le quartier et l'étrier.
        "saddle" => { let seat = disc(x, y, 0.5, 0.42, 0.32, 0.16) < 1.0 && !(disc(x, y, 0.5, 0.3, 0.2, 0.1) < 1.0); let flap = (x - 0.5).abs() < 0.12 && y > 0.45 && y < 0.72; let stir = (x - 0.5).abs() < 0.08 && y > 0.74 && y < 0.82;
            if (x - 0.24).hypot(y - 0.3) < 0.05 { return Some(([0.3, 0.17, 0.08], FAT)); } if seat { return Some(([0.5, 0.29, 0.14], FAT)); } if flap { return Some(([0.4, 0.22, 0.1], FAT)); } if stir { return Some(([0.6, 0.6, 0.64], TH)); } None }
        _ => { // de quoi ne jamais rester sans image : un petit paquet
            if (x - 0.5).abs() < 0.22 && (y - 0.5).abs() < 0.22 { return Some(([0.6, 0.55, 0.45], FAT)); } None }
    }
}
