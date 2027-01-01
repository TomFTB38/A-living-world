//! Personnage, outils et objets tenus : modèles construits par code, animation procédurale.
use crate::blocks::*;
use crate::det::{cos, round, sin};
use crate::mesher::{bx, kind, Mesher, VBuf, VSIZE};
use crate::session::{item, order};
use crate::view::{invert, mul, roll_z, trs, M4};
use std::collections::HashMap;

type C = [f64; 3];
const SKIN: C = [0.86, 0.66, 0.53]; const SKIN2: C = [0.76, 0.55, 0.43]; const LIP: C = [0.6, 0.34, 0.3]; const WHITE: C = [1.0, 0.98, 0.94]; const IRIS: C = [0.3, 0.24, 0.14]; const PUPIL: C = [0.06, 0.05, 0.05];
const HAIR: C = [0.2, 0.12, 0.07]; const HAIR2: C = [0.3, 0.18, 0.1]; const TUNIC: C = [0.36, 0.44, 0.3]; const TUNIC2: C = [0.28, 0.35, 0.25]; const LINEN: C = [0.8, 0.76, 0.64]; const LEATHER2: C = [0.42, 0.26, 0.14]; const BELT: C = [0.26, 0.16, 0.09]; const BUCKLE: C = [0.74, 0.6, 0.3];
const PANTS: C = [0.33, 0.29, 0.24]; const PANTS2: C = [0.27, 0.23, 0.19]; const BOOT: C = [0.24, 0.15, 0.09]; const SOLE: C = [0.12, 0.09, 0.07];
const BAG: C = [0.42, 0.27, 0.15]; const BAG2: C = [0.52, 0.35, 0.2]; const ROLL: C = [0.68, 0.6, 0.44]; const STRAP: C = [0.26, 0.16, 0.09];
const SHIRT: C = TUNIC; const SHIRT2: C = TUNIC2;
pub(crate) fn b(o: &mut VBuf, a: [f64; 6], c: C) { bx(o, a[0], a[1], a[2], a[3], a[4], a[5], c[0], c[1], c[2], 0.0, 255.0, 0.0, kind::FLAT, true, 0.0, 255.0); }
#[derive(Clone, Copy, Default, Debug)] pub struct Range { pub first: u32, pub count: u32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Hold { Tool, Block, Deco }
#[derive(Clone, Copy, Debug)] pub struct Held { pub r: Range, pub hold: Hold, pub local: bool }
/// Tous les modèles dans un seul tampon de sommets.
pub struct Models { pub data: Vec<u8>, pub n: usize, pub char_verts: usize, pub parts: HashMap<&'static str, Range>, items: HashMap<&'static str, Held> }
fn take(all: &mut VBuf, o: VBuf) -> Range { let st = all.n; all.data.extend_from_slice(&o.data); all.n += o.n; Range { first: (st / 4 * 6) as u32, count: (o.n / 4 * 6) as u32 } }
fn torso() -> VBuf {
    let mut o = VBuf::new(900); let o2 = &mut o;
    b(o2, [-0.19, -0.04, -0.115, 0.19, 0.26, 0.115], TUNIC2); b(o2, [-0.225, 0.24, -0.13, 0.225, 0.6, 0.13], TUNIC); // taille, puis épaules plus larges
    b(o2, [-0.2, -0.16, -0.125, 0.2, 0.0, 0.125], TUNIC2); b(o2, [-0.09, 0.42, 0.13, 0.09, 0.59, 0.137], LINEN); b(o2, [-0.014, 0.28, 0.13, 0.014, 0.43, 0.137], TUNIC2); // pans de la tunique, col ouvert
    b(o2, [-0.205, 0.0, -0.125, 0.205, 0.06, 0.125], BELT); b(o2, [-0.045, -0.005, 0.125, 0.045, 0.065, 0.134], BUCKLE); b(o2, [0.1, -0.11, 0.1, 0.19, 0.03, 0.15], LEATHER2); // ceinture, boucle, bourse
    b(o2, [-0.085, 0.58, -0.085, 0.085, 0.68, 0.085], SKIN2); // cou
    b(o2, [-0.17, 0.08, -0.32, 0.17, 0.52, -0.13], BAG); b(o2, [-0.13, 0.12, -0.355, 0.13, 0.29, -0.32], BAG2); b(o2, [-0.035, 0.33, -0.36, 0.035, 0.4, -0.31], BUCKLE); // sac
    b(o2, [-0.17, 0.1, -0.135, -0.11, 0.6, 0.135], STRAP); b(o2, [0.11, 0.1, -0.135, 0.17, 0.6, 0.135], STRAP); // bretelles
    for i in 0..6 { let a = (i as f64 / 6.0) * 6.283; let (y, z) = (0.6 + cos(a) * 0.085, -0.22 + sin(a) * 0.085); b(o2, [-0.25, y - 0.05, z - 0.05, 0.25, y + 0.05, z + 0.05], if i % 2 != 0 { ROLL } else { [0.6, 0.53, 0.38] }); }
    o
}
/// La tête du héros (refonte des personnages, janvier 2027) : un visage sculpté comme ceux des villageois, à sa taille
/// d'homme (il avait une tête cubique de 35 cm de large sur 44 de haut, d'un quart de sa taille) : petits yeux, sourcils,
/// nez, oreilles, des cheveux en bataille qui dégagent le front. `TETE` : l'échelle à laquelle les couvre-chefs, dessinés
/// pour l'ancienne tête, s'y ajustent.
pub const TETE: f64 = 0.7;
fn head() -> VBuf {
    use crate::hostile::Mat; use crate::sculpt::{dk, Pen};
    let mut o = VBuf::new(3000);
    { let mut p = Pen::new(&mut o, Mat::Human, 0.026); let p = &mut p;
      crate::humains::tete(p, SKIN2, SKIN);
      for sx in [-1.0f64, 1.0] { let x = 0.04 * sx;
          p.bm([x - 0.022, 0.148, 0.086, x + 0.022, 0.176, 0.096], dk(SKIN, 0.82), Mat::Human);
          p.bm([x - 0.015, 0.153, 0.093, x + 0.015, 0.169, 0.099], WHITE, Mat::Plain); p.bm([x - 0.007 + 0.002 * sx, 0.153, 0.097, x + 0.007 + 0.002 * sx, 0.169, 0.102], IRIS, Mat::Plain); p.bm([x - 0.003 + 0.002 * sx, 0.157, 0.1, x + 0.003 + 0.002 * sx, 0.165, 0.104], PUPIL, Mat::Plain);
          p.bm([x - 0.028, 0.18, 0.092, x + 0.026, 0.19, 0.104], HAIR, Mat::Hair); }
      p.bm([-0.026, 0.066, 0.086, 0.026, 0.078, 0.097], LIP, Mat::Human);
      // les cheveux : la calotte, la nuque, les tempes, quelques mèches qui tombent sur le front
      p.column_m(&[(0.21, 0.087, 0.101), (0.26, 0.086, 0.101), (0.3, 0.07, 0.086), (0.34, 0.036, 0.046)], -0.004, HAIR, HAIR2, 0.66, Mat::Hair);
      p.bm([-0.086, 0.06, -0.102, 0.086, 0.25, -0.02], HAIR, Mat::Hair);
      for sx in [-1.0f64, 1.0] { p.bm([sx * 0.084 - 0.01, 0.13, -0.08, sx * 0.084 + 0.01, 0.24, 0.05], HAIR, Mat::Hair); }
      for (x, l) in [(-0.06, 0.03), (-0.025, 0.05), (0.015, 0.035), (0.05, 0.045)] { p.bm([x - 0.018, 0.225 - l, 0.08, x + 0.018, 0.24, 0.1], if x < 0.0 { HAIR2 } else { HAIR }, Mat::Hair); }
      for (x, h) in [(-0.05, 0.0), (0.0, 0.006), (0.045, 0.0)] { p.bm([x - 0.02, 0.31, -0.03, x + 0.02, 0.33 + h, 0.02], HAIR2, Mat::Hair); } } // des épis bas : les couvre-chefs doivent couvrir le crâne
    crate::sculpt::deformer(&mut o, |v| [v[0] * 1.12, v[1] * 1.04, v[2] * 1.1]); // le héros, un peu plus solide que les villageois
    o
}
const THIGH: f64 = 0.38; const UPPER: f64 = 0.29;
/// Le personnage un peu plus étoffé : 15 % plus large et plus épais, même taille.
const BULK: M4 = [1.15, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.15, 0.0, 0.0, 0.0, 0.0, 1.0];
/// Habits portés, par matière : fourrure, cuir, fer, acier, paille, bois, étoffe. Des coques un peu plus larges que le corps.
pub const FAMILIES: [&str; 11] = ["fur", "leather", "iron", "steel", "straw", "wooden", "cloth", "copper", "bronze", "chitin", "ether"];
pub fn family(id: &str) -> &'static str { FAMILIES.iter().find(|f| id.contains(*f)).copied().unwrap_or(if id == "backpack" { "leather" } else { "cloth" }) }
/// Le bouclier dans son repère : `u` en largeur, `v` en hauteur, `w` en épaisseur (la face peinte vers -w, la poignée vers +w).
/// Des planches de teintes un peu différentes, joints sombres, cerclage riveté, umbo bombé, sangle et poignée ; un écu à la pointe arrondie.
/// `map` place chaque boîte dans le repère du modèle (de dos en première personne, au bras en troisième).
fn shield_mesh(q: &mut VBuf, a: C, d: C, metal: bool, map: &dyn Fn([f64; 6]) -> [f64; 6]) {
    let k = 1.22; let mut bx_ = |bb: [f64; 6], c: C| { let t = map([bb[0] * k, bb[1] * k, bb[2], bb[3] * k, bb[4] * k, bb[5]]); b(q, t, c); };
    let rows: [(f64, f64, f64); 3] = [(-0.16, 0.26, 0.2), (-0.3, -0.16, 0.14), (-0.38, -0.3, 0.06)];
    bx_([-0.196, -0.156, -0.008, 0.196, 0.256, 0.008], d); bx_([-0.136, -0.296, -0.008, 0.136, -0.16, 0.008], d); bx_([-0.056, -0.376, -0.008, 0.056, -0.3, 0.008], d);
    for i in 0..5 { let (x0, x1) = (-0.2 + i as f64 * 0.08 + 0.0035, -0.2 + (i + 1) as f64 * 0.08 - 0.0035); let t = [1.0, 0.88, 1.07, 0.93, 1.03][i]; let c = if metal { [a[0] * (0.96 + 0.04 * t), a[1] * (0.96 + 0.04 * t), a[2] * (0.96 + 0.04 * t)] } else { [a[0] * t, a[1] * t, a[2] * t] };
        for (y0, y1, w) in rows { let (l, r) = (x0.max(-w), x1.min(w)); if r > l { bx_([l, y0, -0.015, r, y1, 0.015], c); } } }
    let rim = [d[0] * 0.8, d[1] * 0.8, d[2] * 0.8]; let rv = [d[0] * 1.5, d[1] * 1.5, d[2] * 1.5];
    bx_([-0.21, 0.245, -0.022, 0.21, 0.275, 0.022], rim); bx_([-0.21, -0.16, -0.022, -0.18, 0.26, 0.022], rim); bx_([0.18, -0.16, -0.022, 0.21, 0.26, 0.022], rim);
    bx_([-0.15, -0.3, -0.022, -0.12, -0.16, 0.022], rim); bx_([0.12, -0.3, -0.022, 0.15, -0.16, 0.022], rim); bx_([-0.07, -0.39, -0.022, 0.07, -0.36, 0.022], rim);
    for (x, y) in [(-0.195, 0.2), (-0.195, 0.05), (-0.195, -0.1), (0.195, 0.2), (0.195, 0.05), (0.195, -0.1), (-0.1, 0.26), (0.0, 0.26), (0.1, 0.26), (-0.135, -0.24), (0.135, -0.24)] { bx_([x - 0.009, y - 0.009, -0.027, x + 0.009, y + 0.009, 0.027], rv); }
    // Face avant : l'umbo de métal bombé ; au dos, la sangle et la poignée.
    bx_([-0.07, -0.02, -0.05, 0.07, 0.12, -0.015], rv); bx_([-0.045, 0.005, -0.065, 0.045, 0.095, -0.05], [rv[0] * 1.1, rv[1] * 1.1, rv[2] * 1.1]);
    bx_([-0.18, 0.13, 0.015, 0.18, 0.16, 0.03], [0.32, 0.2, 0.11]);
    bx_([-0.022, -0.05, 0.015, 0.022, 0.15, 0.045], [0.3, 0.19, 0.11]); bx_([-0.026, -0.03, 0.015, 0.026, -0.01, 0.05], [0.2, 0.13, 0.08]); bx_([-0.026, 0.11, 0.015, 0.026, 0.13, 0.05], [0.2, 0.13, 0.08]);
}
/// Le Bouclier d'Éther au repos : un petit artefact fixé à l'avant-bras ; une plaque de bronze antique, une incrustation
/// d'ivoire, des motifs géométriques, un cristal turquoise au centre ; au dos, les sangles.
fn ether_bracer(q: &mut VBuf, map: &dyn Fn([f64; 6]) -> [f64; 6]) {
    let (br, iv, tq, dk): (C, C, C, C) = ([0.62, 0.45, 0.2], [0.9, 0.86, 0.74], [0.3, 0.95, 0.9], [0.4, 0.28, 0.12]); let mut bx_ = |bb: [f64; 6], c: C| b(q, map(bb), c);
    bx_([-0.09, -0.13, -0.012, 0.09, 0.13, 0.012], br); bx_([-0.065, -0.1, -0.02, 0.065, 0.1, -0.012], iv);
    bx_([-0.065, -0.004, -0.024, 0.065, 0.004, -0.02], dk); bx_([-0.004, -0.1, -0.024, 0.004, 0.1, -0.02], dk);
    for (x, y) in [(-0.04, 0.05), (0.04, 0.05), (-0.04, -0.05), (0.04, -0.05)] { bx_([x - 0.012, y - 0.012, -0.026, x + 0.012, y + 0.012, -0.02], br); }
    bx_([-0.026, -0.026, -0.045, 0.026, 0.026, -0.02], tq); bx_([-0.012, -0.012, -0.052, 0.012, 0.012, -0.045], [0.7, 1.0, 1.0]);
    for y in [-0.09, 0.07] { bx_([-0.1, y, 0.012, 0.1, y + 0.025, 0.03], [0.32, 0.2, 0.11]); }
}
/// Le halo du Bouclier d'Éther, déployé en garde : un disque de lumière de 90 cm, fait de ses seuls contours (un anneau,
/// un hexagone, des rayons) : on voit à travers. Centré sur le cristal du brassard, un peu devant.
fn ether_halo() -> VBuf {
    let mut q = VBuf::new(600); let (c1, c2): (C, C) = ([0.45, 1.0, 1.0], [0.3, 0.75, 1.0]); let z = -0.07;
    let dot = |q: &mut VBuf, x: f64, y: f64, r: f64, c: C| b(q, [x - r, y - r, z - 0.006, x + r, y + r, z + 0.006], c);
    for i in 0..96 { let a = i as f64 / 96.0 * std::f64::consts::TAU; dot(&mut q, a.cos() * 0.45, a.sin() * 0.45, 0.016, c1); dot(&mut q, a.cos() * 0.42, a.sin() * 0.42, 0.007, c2); }
    for k in 0..6 { let (a0, a1) = (k as f64 / 6.0 * std::f64::consts::TAU + 0.52, (k + 1) as f64 / 6.0 * std::f64::consts::TAU + 0.52);
        for i in 0..14 { let t = i as f64 / 14.0; let (x, y) = ((a0.cos() * (1.0 - t) + a1.cos() * t) * 0.28, (a0.sin() * (1.0 - t) + a1.sin() * t) * 0.28); dot(&mut q, x, y, 0.009, c2); }
        for i in 3..18 { let t = i as f64 / 18.0; dot(&mut q, a0.cos() * 0.45 * t, a0.sin() * 0.45 * t, 0.005, c2); } }
    q
}
fn outfit_parts() -> Vec<(&'static str, VBuf)> {
    const SLOT: [&str; 10] = ["head", "torso", "arm", "fore", "fparm", "thigh", "shin", "back", "shield", "fpshield"];
    let mut o = Vec::new();
    for f in FAMILIES {
        let (a, d): (C, C) = match f { "fur" => ([0.6, 0.47, 0.32], [0.78, 0.68, 0.52]), "leather" => ([0.44, 0.27, 0.14], [0.3, 0.18, 0.09]), "iron" => ([0.6, 0.6, 0.62], [0.4, 0.4, 0.42]), "steel" => ([0.5, 0.55, 0.62], [0.32, 0.35, 0.4]), "straw" => ([0.82, 0.7, 0.4], [0.68, 0.56, 0.3]), "wooden" => ([0.55, 0.37, 0.19], [0.32, 0.22, 0.12]), "copper" => ([0.78, 0.45, 0.25], [0.5, 0.26, 0.13]), "bronze" => ([0.74, 0.56, 0.27], [0.46, 0.33, 0.14]), "chitin" => ([0.2, 0.26, 0.17], [0.11, 0.14, 0.09]), "ether" => ([0.62, 0.45, 0.2], [0.9, 0.86, 0.74]), _ => ([0.5, 0.52, 0.38], [0.36, 0.38, 0.27]) };
        let metal = matches!(f, "iron" | "steel" | "copper" | "bronze"); let hi = [(a[0] * 1.18).min(1.0), (a[1] * 1.18).min(1.0), (a[2] * 1.18).min(1.0)]; let dark = [d[0] * 0.7, d[1] * 0.7, d[2] * 0.7];
        for slot in SLOT {
            // Les six armures complètes ont leur propre dessin (voir `armures`).
            if let Some(m) = crate::armures::piece(f, slot) { o.push((Box::leak(format!("wear_{slot}_{f}").into_boxed_str()) as &'static str, m)); continue; }
            let mut m = VBuf::new(300); let q = &mut m;
            match slot {
                // Habits : un poignet d'étoffe ou de fourrure, et la manche vue en première personne.
                "fore" => { b(q, [-0.08, -0.08, -0.082, 0.08, 0.03, 0.082], a); b(q, [-0.084, -0.1, -0.086, 0.084, -0.07, 0.086], d); }
                "fparm" => { b(q, [-0.078, -0.32, -0.078, 0.078, 0.0, 0.078], a); b(q, [-0.082, -0.34, -0.082, 0.082, -0.3, 0.082], d); }
                // Tous les couvre-chefs enveloppent la chevelure (qui monte à 0,5 et déborde de 0,215 devant et derrière).
                "head" => if f == "straw" { b(q, [-0.2, 0.3, -0.21, 0.2, 0.52, 0.22], a); b(q, [-0.34, 0.3, -0.35, 0.34, 0.335, 0.36], d); b(q, [-0.205, 0.335, -0.215, 0.205, 0.375, 0.225], [0.36, 0.18, 0.12]); }
                    else if metal { b(q, [-0.21, 0.2, -0.225, 0.21, 0.47, 0.232], a); b(q, [-0.17, 0.47, -0.185, 0.17, 0.53, 0.195], hi); b(q, [-0.215, 0.18, -0.23, 0.215, 0.24, 0.237], d);
                        b(q, [-0.022, 0.05, 0.232, 0.022, 0.24, 0.25], d); for sx in [-1.0, 1.0] { let (x0, x1) = if sx < 0.0 { (-0.222, -0.195) } else { (0.195, 0.222) }; b(q, [x0, 0.03, -0.06, x1, 0.2, 0.17], a); } b(q, [-0.205, 0.06, -0.245, 0.205, 0.22, -0.215], d);
                        b(q, [-0.012, 0.47, -0.19, 0.012, 0.545, 0.2], d); }
                    else if f == "fur" { b(q, [-0.22, 0.27, -0.235, 0.22, 0.53, 0.245], a); b(q, [-0.228, 0.23, -0.243, 0.228, 0.33, 0.253], d); b(q, [-0.24, 0.02, -0.12, -0.2, 0.28, 0.12], d); b(q, [0.2, 0.02, -0.12, 0.24, 0.28, 0.12], d); }
                    else { b(q, [-0.205, 0.25, -0.222, 0.205, 0.47, 0.23], a); b(q, [-0.165, 0.47, -0.18, 0.165, 0.515, 0.19], a); b(q, [-0.21, 0.23, -0.226, 0.21, 0.285, 0.234], d); for x in [-0.08, 0.0, 0.08] { b(q, [x - 0.008, 0.29, 0.23, x + 0.008, 0.46, 0.236], d); } },
                "torso" => {
                    b(q, [-0.238, -0.02, -0.148, 0.238, 0.6, 0.148], a); b(q, [-0.225, -0.2, -0.142, 0.225, -0.0, 0.142], d); b(q, [-0.242, -0.02, -0.152, 0.242, 0.04, 0.152], dark);
                    if metal { b(q, [-0.19, 0.18, 0.148, 0.19, 0.56, 0.168], hi); b(q, [-0.012, 0.18, 0.168, 0.012, 0.56, 0.174], d); for sx in [-1.0, 1.0] { let (x0, x1) = if sx < 0.0 { (-0.36, -0.19) } else { (0.19, 0.36) }; b(q, [x0, 0.48, -0.165, x1, 0.62, 0.165], a); b(q, [x0, 0.44, -0.168, x1, 0.49, 0.168], d); }
                        for y in [-0.16, -0.1, -0.04] { b(q, [-0.228, y, -0.146, 0.228, y + 0.035, 0.146], a); } for (x, y) in [(-0.15, 0.53), (0.15, 0.53), (-0.15, 0.22), (0.15, 0.22)] { b(q, [x - 0.012, y - 0.012, 0.168, x + 0.012, y + 0.012, 0.176], dark); } }
                    else if f == "fur" { b(q, [-0.26, 0.5, -0.17, 0.26, 0.66, 0.17], d); b(q, [-0.24, -0.22, -0.155, 0.24, -0.14, 0.155], d); b(q, [-0.06, 0.04, 0.148, 0.06, 0.5, 0.156], d); }
                    else if f == "leather" { b(q, [-0.018, 0.08, 0.148, 0.018, 0.56, 0.155], dark); for y in [0.14, 0.24, 0.34, 0.44] { b(q, [-0.045, y, 0.148, 0.045, y + 0.015, 0.156], [0.62, 0.52, 0.36]); } b(q, [-0.2, 0.52, -0.155, 0.2, 0.61, 0.155], d); }
                    else { b(q, [-0.1, 0.42, 0.148, 0.1, 0.6, 0.154], d); }
                }
                // Manches ou spalières sur le haut du bras, au-dessus de la bretelle.
                "arm" => { b(q, [-0.096, -UPPER - 0.02, -0.1, 0.096, 0.062, 0.1], a); if metal { b(q, [-0.104, -UPPER - 0.04, -0.106, 0.104, -UPPER + 0.03, 0.106], d); b(q, [-0.1, -0.08, -0.104, 0.1, -0.05, 0.104], d); } else if f == "fur" { b(q, [-0.1, -UPPER - 0.035, -0.104, 0.1, -UPPER + 0.02, 0.104], d); } else { b(q, [-0.099, -UPPER - 0.03, -0.103, 0.099, -UPPER + 0.0, 0.103], d); } }
                "thigh" => { b(q, [-0.112, -THIGH - 0.03, -0.117, 0.112, 0.035, 0.117], a); if metal { b(q, [-0.106, -0.32, 0.117, 0.106, -0.04, 0.132], hi); b(q, [-0.118, -THIGH - 0.06, -0.06, 0.118, -THIGH + 0.04, 0.135], d); } else { b(q, [-0.116, -0.02, -0.12, 0.116, 0.035, 0.12], d); } }
                "shin" => { b(q, [-0.112, -0.43, -0.12, 0.112, -0.12, 0.124], a); b(q, [-0.106, -0.43, 0.1, 0.106, -0.31, 0.218], a); b(q, [-0.11, -0.445, -0.125, 0.11, -0.415, 0.223], dark); b(q, [-0.117, -0.17, -0.126, 0.117, -0.11, 0.13], d);
                    if metal { b(q, [-0.09, -0.38, 0.124, 0.09, -0.16, 0.138], hi); } }
                "back" => { b(q, [-0.19, 0.06, -0.38, 0.19, 0.56, -0.13], a); b(q, [-0.15, 0.1, -0.41, 0.15, 0.32, -0.37], d); }
                // le Bouclier d'Éther : au repos, un brassard (son halo ne se déploie qu'en garde : voir `ether_halo`)
                "fpshield" if f == "ether" => ether_bracer(q, &|bb| bb),
                "shield" if f == "ether" => ether_bracer(q, &|bb| [0.13 - bb[5], bb[1] - 0.06, bb[0], 0.13 - bb[2], bb[4] - 0.06, bb[3]]),
                "fpshield" => shield_mesh(q, a, d, metal, &|bb| bb),
                // Au bras, la face peinte vers l'extérieur (+x), la poignée contre l'avant-bras.
                _ => shield_mesh(q, a, d, metal, &|bb| [0.13 - bb[5], bb[1] - 0.06, bb[0], 0.13 - bb[2], bb[4] - 0.06, bb[3]]),
            }
            o.push((Box::leak(format!("wear_{slot}_{f}").into_boxed_str()) as &'static str, m));
        }
    }
    o
}
fn thigh() -> VBuf { let mut o = VBuf::new(60); b(&mut o, [-0.1, -THIGH - 0.03, -0.105, 0.1, 0.02, 0.105], PANTS); b(&mut o, [-0.103, -0.26, -0.03, 0.103, -0.13, 0.108], PANTS2); o }
fn shin() -> VBuf { let mut o = VBuf::new(100); b(&mut o, [-0.09, -0.18, -0.09, 0.09, 0.02, 0.095], PANTS); b(&mut o, [-0.105, -0.22, -0.105, 0.105, -0.13, 0.11], BOOT); b(&mut o, [-0.098, -0.37, -0.1, 0.098, -0.2, 0.105], BOOT); b(&mut o, [-0.098, -0.4, -0.11, 0.098, -0.32, 0.2], BOOT); b(&mut o, [-0.102, -0.42, -0.115, 0.102, -0.395, 0.205], SOLE); o }
fn upper() -> VBuf { let mut o = VBuf::new(60); b(&mut o, [-0.082, -UPPER - 0.03, -0.085, 0.082, 0.03, 0.085], TUNIC); b(&mut o, [-0.09, -0.03, -0.095, 0.09, 0.05, 0.095], STRAP); o }
fn fore() -> VBuf { let mut o = VBuf::new(60); b(&mut o, [-0.075, -0.09, -0.078, 0.075, 0.03, 0.078], TUNIC2); b(&mut o, [-0.062, -0.21, -0.065, 0.062, -0.09, 0.065], SKIN); b(&mut o, [-0.072, -0.235, -0.074, 0.072, -0.185, 0.074], LEATHER2); b(&mut o, [-0.066, -0.295, -0.07, 0.066, -0.23, 0.07], SKIN);
    // La main : un seul bloc, sans doigts (choix de style du jeu).
    b(&mut o, [-0.064, -0.36, -0.07, 0.064, -0.29, 0.07], SKIN); o }
fn fist() -> VBuf {
    // Le bras vu en première personne : manche à revers, brassard de cuir sanglé, poignet, main pleine, sans doigts.
    let mut o = VBuf::new(400); let q = &mut o;
    b(q, [-0.072, -0.3, -0.072, 0.072, 0.0, 0.072], SHIRT); b(q, [-0.074, -0.12, -0.074, 0.074, -0.1, 0.074], SHIRT2); b(q, [-0.078, -0.33, -0.078, 0.078, -0.29, 0.078], SHIRT2);
    b(q, [-0.064, -0.46, -0.066, 0.064, -0.33, 0.066], LEATHER2); for y in [-0.36, -0.43] { b(q, [-0.067, y - 0.012, -0.069, 0.067, y + 0.012, 0.069], BELT); } b(q, [0.062, -0.442, -0.016, 0.071, -0.418, 0.016], BUCKLE);
    b(q, [-0.05, -0.5, -0.053, 0.05, -0.46, 0.053], SKIN2);
    b(q, [-0.058, -0.6, -0.056, 0.058, -0.5, 0.056], SKIN);
    b(q, [-0.058, -0.65, -0.056, 0.058, -0.6, 0.056], SKIN); // poing d'un seul bloc, sans doigts ni pouce
    o
}

// Outils : image 84 × 84 décrite par des formes, puis extrudée en petits voxels. Couleurs : indices de PAL.
const PAL: [C; 31] = [[0.3, 0.17, 0.08], [0.48, 0.29, 0.14], [0.66, 0.43, 0.22], [0.2, 0.11, 0.06], [0.36, 0.2, 0.1], [0.4, 0.39, 0.38], [0.62, 0.61, 0.6], [0.84, 0.83, 0.82], [1.0, 0.99, 0.97], [0.62, 0.42, 0.1], [0.92, 0.7, 0.2], [0.0; 3],
    [0.14, 0.17, 0.4], [0.32, 0.4, 0.7], [0.24, 0.44, 0.18], [0.74, 0.14, 0.08], [0.96, 0.4, 0.18], [0.66, 0.16, 0.16], [0.9, 0.62, 0.56], [0.9, 0.86, 0.76], [0.36, 0.17, 0.08], [0.56, 0.3, 0.13], [0.6, 0.4, 0.22], [0.42, 0.26, 0.13],
    [0.33, 0.32, 0.31], [0.46, 0.45, 0.43], [0.6, 0.59, 0.56], [0.72, 0.7, 0.66], [0.7, 0.64, 0.38], [0.52, 0.5, 0.27], [0.76, 0.64, 0.42]];
// Survie : baies, gibier, cuir. Des volumes plus épais que les lames.
const BERRY: [u8; 2] = [12, 13]; const LEAF: u8 = 14; const ROWAN: [u8; 2] = [15, 16]; const MEAT: [u8; 2] = [17, 18]; const BONE: u8 = 19; const COOKED: [u8; 2] = [20, 21]; const HIDE: [u8; 2] = [22, 23]; const FLINT: [u8; 4] = [24, 25, 26, 27]; const FIBER: [u8; 2] = [28, 29]; const SEED: u8 = 30;
const WOOD: [u8; 3] = [0, 1, 2]; const LEATHER: [u8; 2] = [3, 4]; const STEEL: [u8; 4] = [5, 6, 7, 8]; const GOLD: [u8; 2] = [9, 10];
const R2: f64 = std::f64::consts::FRAC_1_SQRT_2;
fn handle(s: f64, p: f64, a: f64, e: f64) -> Option<u8> {
    if s < a || s > e || p.abs() > 0.042 { return None; }
    if s < a + 0.26 { return Some(if (s * 40.0).floor() as i64 & 1 != 0 { LEATHER[0] } else { LEATHER[1] }); }
    Some(if p.abs() > 0.024 { WOOD[0] } else if p > 0.0 { WOOD[2] } else { WOOD[1] })
}
fn shape(name: &str, x: f64, y: f64) -> Option<u8> {
    match name {
        "pickaxe" => {
            let (dx, dy) = (x - 0.34, y - 0.34); let r = crate::det::hypot2(dx, dy); let t = (dy.atan2(dx) - std::f64::consts::FRAC_PI_4) / 1.02;
            if t.abs() < 1.0 { let w = 0.018 + 0.066 * (1.0 - t * t); let d = r - 0.62; if d.abs() < w { return Some(if d > w * 0.45 { if t.abs() > 0.6 { STEEL[3] } else { STEEL[2] } } else if d < -w * 0.45 { STEEL[0] } else { STEEL[1] }); } }
            let (s, p) = ((x + y) * R2, (y - x) * R2);
            if s > 0.86 && s < 1.08 && p.abs() < 0.062 { return Some(STEEL[0]); }
            handle(s, p, 0.08, 0.9)
        }
        "axe" => {
            let (s, p) = ((x + y) * R2, (x - y) * R2);
            if p > 0.0 && p < 0.36 { let half = 0.075 + 0.2 * (p / 0.36).powf(1.5); let c = 0.88; if (s - c).abs() < half { let e = 0.36 - p; return Some(if e < 0.035 { STEEL[3] } else if e < 0.075 { STEEL[2] } else if s - c > 0.02 { STEEL[1] } else { STEEL[0] }); } }
            if p <= 0.0 && p > -0.11 && (s - 0.88).abs() < 0.065 { return Some(if p < -0.08 { STEEL[2] } else { STEEL[1] }); }
            handle(s, p, 0.08, 1.03)
        }
        "stick" => { let (s, p) = ((x + y) * R2, (y - x) * R2); if s > 0.14 && s < 1.26 && p.abs() < 0.036 { return Some(if p > 0.012 { WOOD[2] } else if p < -0.012 { WOOD[0] } else { WOOD[1] }); } None }
        "berries" | "rowan_berries" => {
            let c = if name == "berries" { BERRY } else { ROWAN };
            for (cx, cy) in [(0.52, 0.36), (0.4, 0.5), (0.6, 0.5), (0.5, 0.63), (0.36, 0.67), (0.65, 0.67)] { let (dx, dy) = (x - cx, y - cy); if dx * dx + dy * dy < 0.0081 { return Some(if dx + dy < -0.05 { c[1] } else { c[0] }); } }
            let (dx, dy) = (x - 0.66, y - 0.22); if (dx + dy) * (dx + dy) / 0.03 + (dx - dy) * (dx - dy) / 0.006 < 1.0 { return Some(LEAF); }
            if (x - 0.52).abs() < 0.015 && y > 0.18 && y < 0.3 { return Some(WOOD[0]); } None
        }
        "raw_meat" | "cooked_meat" => {
            let c = if name == "raw_meat" { MEAT } else { COOKED }; let (s, p) = ((x + y) * R2, (y - x) * R2);
            for (cs, cp) in [(0.28, -0.07), (0.28, 0.07)] { if crate::det::hypot2(s - cs, p - cp) < 0.075 { return Some(BONE); } }
            if s > 0.28 && s < 0.6 && p.abs() < 0.04 { return Some(BONE); }
            let (ds, dp) = (s - 0.86, p); if ds * ds / 0.08 + dp * dp / 0.042 < 1.0 { return Some(if ds * ds / 0.08 + dp * dp / 0.042 > 0.72 && dp < 0.0 { c[1] } else { c[0] }); } None
        }
        // Outils de pierre : un manche de bois, une pierre taillée aux arêtes irrégulières, ligaturée de fibre.
        "stone_axe" => {
            let (s, p) = ((x + y) * R2, (x - y) * R2); let jag = 0.018 * ((s * 31.0).sin() + (p * 23.0).cos());
            if p > -0.03 && p < 0.3 { let half = 0.07 + 0.11 * (p / 0.3).max(0.0) + jag; if (s - 0.88).abs() < half { let e = 0.3 - p; return Some(if e < 0.04 { FLINT[3] } else if (s - 0.88) > half * 0.4 { FLINT[2] } else if (s - 0.88) < -half * 0.5 { FLINT[0] } else { FLINT[1] }); } }
            if p <= -0.03 && p > -0.08 && (s - 0.88).abs() < 0.1 { return Some(if ((s * 60.0).floor() as i64) & 1 != 0 { FIBER[0] } else { FIBER[1] }); }
            if s > 0.08 && s < 1.0 && p.abs() < 0.036 { return Some(if p > 0.012 { WOOD[2] } else if p < -0.012 { WOOD[0] } else { WOOD[1] }); } None
        }
        "stone_pickaxe" => {
            let (dx, dy) = (x - 0.34, y - 0.34); let r = crate::det::hypot2(dx, dy); let t = (dy.atan2(dx) - std::f64::consts::FRAC_PI_4) / 0.95; let jag = 0.014 * ((t * 17.0).sin() + (r * 40.0).cos());
            if t.abs() < 1.0 { let w = 0.02 + 0.07 * (1.0 - t * t) + jag; let d = r - 0.62; if d.abs() < w { return Some(if t.abs() > 0.75 { FLINT[3] } else if d > w * 0.35 { FLINT[2] } else if d < -w * 0.4 { FLINT[0] } else { FLINT[1] }); } }
            let (s, p) = ((x + y) * R2, (y - x) * R2);
            if s > 0.82 && s < 0.96 && p.abs() < 0.06 { return Some(if ((p * 70.0).floor() as i64) & 1 != 0 { FIBER[0] } else { FIBER[1] }); }
            if s > 0.08 && s < 0.9 && p.abs() < 0.036 { return Some(if p > 0.012 { WOOD[2] } else if p < -0.012 { WOOD[0] } else { WOOD[1] }); } None
        }
        "stone_knife" => {
            let (s, p) = ((x + y) * R2, (y - x) * R2);
            if s > 0.52 && s < 1.12 { let w = 0.07 * ((1.12 - s) / 0.6).powf(0.7) + 0.008; if p > -w * 0.5 && p < w { return Some(if p > w * 0.55 { FLINT[3] } else if ((s * 26.0).floor() as i64) & 1 != 0 { FLINT[1] } else { FLINT[2] }); } }
            if s > 0.12 && s <= 0.52 && p.abs() < 0.038 { return Some(if s > 0.4 || ((s * 50.0).floor() as i64) & 1 != 0 { FIBER[0] } else { WOOD[1] }); } None
        }
        "pebble" => { let (dx, dy) = ((x - 0.5) / 0.3, (y - 0.52) / 0.22); let d = dx * dx + dy * dy; if d < 1.0 { return Some(if dx + dy < -0.6 { FLINT[3] } else if dx + dy > 0.7 { FLINT[0] } else if d < 0.5 { FLINT[2] } else { FLINT[1] }); } None }
        "fiber" => {
            // Une botte de longues fibres ondulées, liée au milieu.
            if (y - 0.5).abs() < 0.035 && (x - 0.5).abs() < 0.13 { return Some(WOOD[0]); }
            for k in 0..6 { let c = 0.36 + k as f64 * 0.055 + 0.05 * ((y * 9.0 + k as f64).sin()) * ((y - 0.5).abs() * 2.0); if (x - c).abs() < 0.016 && y > 0.12 + 0.03 * (k % 2) as f64 && y < 0.88 - 0.04 * (k % 3) as f64 { return Some(FIBER[k % 2]); } }
            None
        }
        "seeds" => { for (cx, cy) in [(0.38, 0.42), (0.55, 0.36), (0.62, 0.55), (0.44, 0.6), (0.52, 0.5), (0.34, 0.58)] { let (dx, dy) = ((x - cx) / 0.06, (y - cy) / 0.04); if dx * dx + dy * dy < 1.0 { return Some(if dx < -0.3 { FIBER[0] } else { SEED }); } } None }
        "leather" => {
            let (dx, dy) = ((x - 0.5).abs(), (y - 0.5).abs()); if dx > 0.34 || dy > 0.28 { return None; }
            if dx > 0.26 && dy > 0.2 { return None; } if (dx > 0.3 && dy < 0.06) || (dy > 0.24 && dx < 0.07) { return None; } // coins et pattes de la peau
            Some(if ((x + y * 0.3) * 9.0).floor() as i64 & 1 != 0 { HIDE[0] } else { HIDE[1] })
        }
        _ => {
            let (s, p) = ((x + y) * R2, (y - x) * R2);
            if s > 0.47 && s < 1.32 { let w = if s > 1.14 { 0.058 * (1.32 - s) / 0.18 } else { 0.058 }; if p.abs() < w { return Some(if p.abs() < 0.01 { STEEL[0] } else if p > 0.0 { STEEL[3] } else { STEEL[1] }); } }
            if (s - 0.44).abs() < 0.034 && p.abs() < 0.18 { return Some(if p.abs() > 0.14 { GOLD[1] } else { GOLD[0] }); }
            if s > 0.08 && s < 0.41 && p.abs() < 0.034 { return Some(if (s * 44.0).floor() as i64 & 1 != 0 { LEATHER[0] } else { LEATHER[1] }); }
            if crate::det::hypot2(s - 0.05, p) < 0.05 { return Some(GOLD[1]); }
            None
        }
    }
}
/// Couleur et épaisseur d'un point de l'image d'un objet : les anciens dessins par indice de palette, les nouveaux par familles.
fn look(name: &str, x: f64, y: f64) -> Option<(C, f64)> {
    if matches!(name, "pickaxe" | "axe" | "sword" | "stick" | "berries" | "rowan_berries" | "raw_meat" | "cooked_meat" | "leather" | "stone_axe" | "stone_pickaxe" | "stone_knife" | "pebble" | "fiber" | "seeds") {
        return shape(name, x, y).map(|k| (PAL[k as usize], if k == STEEL[3] { 0.012 } else if STEEL.contains(&k) { 0.022 } else if k >= BERRY[0] { 0.05 } else { 0.03 }));
    }
    // Les outils, l'arc, la flèche et la canne sont dessinés en diagonale depuis le bas ; tout le reste l'est comme une image, du haut vers le bas.
    let upright = matches!(name, "bow" | "arrow" | "fishing_rod") || crate::data::def(name).is_some_and(|d| d.tool.is_some());
    crate::icons::look(name, x, if upright { y } else { 1.0 - y })
}
fn tool_mesh(name: &str) -> VBuf {
    // L'image est relue sur une grille tournée de 45° : les outils sont dessinés en diagonale, leurs lames et manches
    // tombent ainsi le long des rangées et gardent des bords droits, sans marches d'escalier. Puis le tout est retourné.
    let mut o = VBuf::new(8000); o.scale = 2048.0; const N: usize = 84; const E: f64 = 0.0032; /* un léger recouvrement : les arrondis ne laissent pas de fentes */ let s = 0.86; let px = s / N as f64; let grip = 0.2 * R2 * s;
    let (ns, np) = ((N as f64 * 1.4143).ceil() as usize, (N as f64 * 1.4143).ceil() as usize);
    let at = |i: usize, j: usize| { let (u, v) = ((i as f64 + 0.5) / N as f64, (j as f64 + 0.5) / N as f64 - 0.7072); look(name, (u - v) * R2, (u + v) * R2) };
    for j in 0..np {
        let mut run: Option<(usize, (C, f64))> = None;
        for i in 0..=ns {
            let c = if i < ns { at(i, j) } else { None };
            if let Some((a, (col, th))) = run { if c != Some((col, th)) {
                bx(&mut o, a as f64 * px - E, j as f64 * px - 0.7072 * s - E, -th, i as f64 * px + E, (j + 1) as f64 * px - 0.7072 * s + E, th, col[0], col[1], col[2], 0.0, 255.0, 0.0, kind::FLAT, true, 0.0, 255.0);
                run = None;
            } }
            if let (Some(k), None) = (c, run) { run = Some((i, k)); }
        }
    }
    for v in o.data.chunks_exact_mut(VSIZE) {
        let g = |k: usize| i16::from_le_bytes([v[k], v[k + 1]]) as f64 / 2048.0; let (u, w, z) = (g(0), g(2), g(4));
        let (x, y) = ((u - w) * R2 - grip, (u + w) * R2 - grip);
        for (k, val) in [(0, x), (2, y), (4, z)] { v[k..k + 2].copy_from_slice(&((val * 128.0).round() as i16).to_le_bytes()); }
        let (nx, ny) = (v[8] as i8 as f64, v[9] as i8 as f64); v[8] = ((nx - ny) * R2).round() as i8 as u8; v[9] = ((nx + ny) * R2).round() as i8 as u8;
    }
    o.scale = 128.0; o
}
fn cube_mesh(id: crate::blocks::Id) -> VBuf { let mut o = VBuf::new(32); cube_at(&mut o, id, [0.0; 3]); o }
/// Un bloc complet, posé à `at` : le mode « tenu » lit la texture dans ces coordonnées, sans dépendre du monde.
pub fn cube_at(o: &mut VBuf, id: crate::blocks::Id, at: [f64; 3]) {
    let bk = BLOCKS[id as usize];
    if id == B::WATER { bx(o, 0.0, 0.0, 0.0, 1.0, 0.9, 1.0, 0.3, 0.55, 0.75, 0.0, 255.0, 0.0, kind::FLAT, true, 0.0, 255.0); return; }
    let kd = if bk.shape == Shape::Leaf { kind::LEAF } else { kind::TEX }; let t = bk.tint;
    let mut q = |di: usize, pts: [[f64; 3]; 4], n: [f64; 3]| { o.rot = bk.grain[di]; for p in pts { o.v(p[0] + at[0], p[1] + at[1], p[2] + at[2], bk.dir_faces[di] as f64, n[0], n[1], n[2], 0.0, 255.0, 255.0, 0.0, kd, t[0], t[1], t[2]); } o.rot = 0; };
    q(1, [[0., 1., 1.], [1., 1., 1.], [1., 1., 0.], [0., 1., 0.]], [0., 1., 0.]); q(2, [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]], [0., -1., 0.]);
    q(3, [[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]], [0., 0., 1.]); q(3, [[1., 0., 0.], [0., 0., 0.], [0., 1., 0.], [1., 1., 0.]], [0., 0., -1.]);
    q(0, [[1., 0., 1.], [1., 0., 0.], [1., 1., 0.], [1., 1., 1.]], [1., 0., 0.]); q(0, [[0., 0., 0.], [0., 0., 1.], [0., 1., 1.], [0., 1., 0.]], [-1., 0., 0.]);
}
/// Une icône d'équipement tirée de ce que l'on porte vraiment : le casque, la cuirasse et ses manches, deux jambières, deux bottes,
/// le sac, le bouclier de face. Ramenée dans le cube unité, posée au sol, comme un objet décoratif.
fn wear_icon(parts: &[(&'static str, VBuf)], slot: crate::data::Slot, f: &str) -> Option<VBuf> {
    use crate::data::Slot;
    let get = |n: &str| parts.iter().find(|(k, _)| *k == format!("wear_{n}_{f}")).map(|(_, v)| v);
    let pieces: Vec<(&VBuf, [f64; 3])> = match slot {
        Slot::Head => vec![(get("head")?, [0.0; 3])],
        Slot::Torso => vec![(get("torso")?, [0.0; 3]), (get("arm")?, [0.31, 0.56, 0.0]), (get("arm")?, [-0.31, 0.56, 0.0]), (get("fore")?, [0.31, 0.56 - UPPER, 0.0]), (get("fore")?, [-0.31, 0.56 - UPPER, 0.0])],
        Slot::Legs => vec![(get("thigh")?, [0.14, 0.0, 0.0]), (get("thigh")?, [-0.14, 0.0, 0.0])],
        Slot::Feet => vec![(get("shin")?, [0.15, 0.0, 0.0]), (get("shin")?, [-0.15, 0.0, 0.0])],
        Slot::Back => vec![(get("back")?, [0.0; 3])],
        Slot::Hand => vec![(get("fpshield")?, [0.0; 3])],
    };
    let rd = |v: &[u8], k: usize| i16::from_le_bytes([v[k], v[k + 1]]) as f64 / 128.0;
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for (m, d) in &pieces { for v in m.data.chunks_exact(VSIZE) { for k in 0..3 { let x = rd(v, k * 2) + d[k]; lo[k] = lo[k].min(x); hi[k] = hi[k].max(x); } } }
    let sc = 0.86 / (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]).max(0.01); let c = [(lo[0] + hi[0]) * 0.5, lo[1], (lo[2] + hi[2]) * 0.5];
    let mut o = VBuf::new(0);
    for (m, d) in &pieces { let mut data = m.data.clone();
        // Le bouclier tourne d'un demi-tour : on voit sa face peinte et son umbo.
        let turn = slot == Slot::Hand;
        for v in data.chunks_exact_mut(VSIZE) { for k in 0..3 { let mut x = (rd(v, k * 2) + d[k] - c[k]) * sc; if turn && k != 1 { x = -x; } x += if k == 1 { 0.02 } else { 0.5 }; let q = ((x * 128.0).round() as i16).to_le_bytes(); v[k * 2] = q[0]; v[k * 2 + 1] = q[1]; }
            if turn { for k in [8usize, 10] { v[k] = (v[k] as i8).wrapping_neg() as u8; } } }
        o.data.extend_from_slice(&data); o.n += m.n; }
    Some(o)
}
impl Models {
    pub fn build() -> Self {
        let mut all = VBuf::new(5000); let mut parts = HashMap::new();
        for (n, m) in [("torso", torso()), ("head", head()), ("thigh", thigh()), ("shin", shin()), ("upper", upper()), ("fore", fore()), ("fist", fist())] { let r = take(&mut all, m); parts.insert(n, r); }
        let outfits = outfit_parts(); let mut icons: HashMap<&'static str, VBuf> = HashMap::new();
        for name in order() { if let Some(w) = crate::data::def(name).and_then(|d| d.wear) { if let Some(o) = wear_icon(&outfits, w.slot, family(name)) { icons.insert(name, o); } } }
        for (n, m) in outfits { let r = take(&mut all, m); parts.insert(n, r); }
        let char_verts = all.n; let mut items = HashMap::new(); let mv = Mesher::new();
        for name in order() {
            let it = item(name).unwrap(); let (o, hold) = match it.block {
                None if icons.contains_key(name) => (icons.remove(name).unwrap(), Hold::Deco),
                None => (tool_mesh(name), Hold::Tool),
                // Dans le monde, le polypore se dessine contre son arbre : tenu ou en icône, il n'a pas de support.
                Some(id) if id == B::SHELF_FUNGUS => { let mut o = VBuf::new(60); for (y, w, t) in [(0.12, 0.42, 1.0), (0.38, 0.33, 1.08), (0.62, 0.24, 0.94)] { b(&mut o, [0.5 - w, y, 0.5 - w, 0.5 + w, y + 0.09, 0.5 + w], [0.82 * t, 0.68 * t, 0.5 * t]); } (o, Hold::Deco) }
                Some(id) if BLOCKS[id as usize].shape == Shape::Deco => { let mut o = VBuf::new(800); mv.deco_model(&mut o, id, 0, 0, 0, 7, 11, 255.0, if emit(id) != 0 { 255.0 } else { 0.0 }, 0); (o, Hold::Deco) }
                Some(id) => (cube_mesh(id), Hold::Block),
            };
            // La texture d'un objet tenu suit l'objet, pas le monde : sinon, sur un escalier, une dalle, un muret ou un meuble
            // en main, elle glisserait à chaque pas du joueur.
            let local = it.block != Some(B::WATER);
            items.insert(it.id, Held { r: take(&mut all, o), hold, local });
        }
        for (name, o) in crate::fauna::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::wild::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::hostile::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::survival::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::bateaux::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::machine::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::feuilles::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::village::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::aeth_pnj::parts() { parts.insert(name, take(&mut all, o)); }
        parts.insert("ether_halo", take(&mut all, ether_halo()));
        for (name, o) in crate::lave::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::rebelles::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::geolier::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::pouvoirs::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::infini::parts() { parts.insert(name, take(&mut all, o)); }
        for (name, o) in crate::battants::parts() { parts.insert(name, take(&mut all, o)); }
        let n = all.n; Models { data: all.data, n, char_verts, parts, items }
    }
    pub fn held(&self, id: &str) -> Option<Held> { self.items.get(id).copied() }
    pub fn bytes(&self) -> usize { self.n * VSIZE }
    pub fn part(&self, n: &str) -> Range { self.parts[n] }
    /// Cadrage d'une icône : vue de trois quarts pour les blocs, de face pour les outils, l'objet remplit sa case.
    pub fn icon_matrix(&self, id: &str) -> M4 {
        let h = self.items[id]; let (yaw, tilt): (f64, f64) = match h.hold { Hold::Tool => (0.38, 0.22), Hold::Block => (std::f64::consts::FRAC_PI_4, 0.6155), Hold::Deco => (0.6, 0.3) };
        let (sy, cy, st, ct) = (yaw.sin(), yaw.cos(), tilt.sin(), tilt.cos()); let r = [[cy, 0.0, -sy], [-sy * st, ct, -cy * st], [sy * ct, st, cy * ct]];
        let (a, b) = (h.r.first as usize / 6 * 4, (h.r.first + h.r.count) as usize / 6 * 4); let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for v in self.data[a * VSIZE..b * VSIZE].chunks_exact(VSIZE) {
            let p = [0, 2, 4].map(|k| i16::from_le_bytes([v[k], v[k + 1]]) as f64 / 128.0);
            for i in 0..3 { let q = r[i][0] * p[0] + r[i][1] * p[1] + r[i][2] * p[2]; lo[i] = lo[i].min(q); hi[i] = hi[i].max(q); }
        }
        let s = 1.84 / (hi[0] - lo[0]).max(hi[1] - lo[1]).max(0.01); let (cx, cy2) = ((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5); let dz = 1.0 / (hi[2] - lo[2]).max(0.01);
        // Colonnes : x et y suivent la vue, la profondeur va de 0 (devant) à 1.
        [(s * r[0][0]) as f32, (s * r[1][0]) as f32, (-dz * r[2][0]) as f32, 0.0, (s * r[0][1]) as f32, (s * r[1][1]) as f32, (-dz * r[2][1]) as f32, 0.0, (s * r[0][2]) as f32, (s * r[1][2]) as f32, (-dz * r[2][2]) as f32, 0.0, (-s * cx) as f32, (-s * cy2) as f32, (dz * hi[2]) as f32, 1.0]
    }
}
/// Un morceau à dessiner : matrice, plage d'indices, et la façon de le traiter.
#[derive(Clone, Copy, Debug)] pub struct Draw { pub m: M4, pub r: Range, pub view: bool, pub local: bool, pub hero: bool, pub dynamic: bool, /** coup reçu, de 0 à 1 : la bête rougit */ pub hurt: f32 }
pub(crate) fn hold_m(h: Hold) -> M4 { match h { Hold::Tool => mul(&trs(0.0, -0.58, 0.02, -std::f64::consts::FRAC_PI_2, 0.0, 1.0), &roll_z(-std::f64::consts::FRAC_PI_4)), Hold::Block => trs(-0.14, -0.76, -0.14, 0.0, 0.0, 0.28), Hold::Deco => trs(-0.28, -0.72, -0.1, 0.0, 0.0, 0.55) } }
#[derive(Default, Clone, Copy)] pub struct AnimIn { pub speed: f64, pub ground: bool, pub vy: f64, pub crouch: bool, /** en selle : assis, jambes de part et d'autre */ pub seated: bool, pub fly: bool, pub mining: bool, pub guard: bool }
#[derive(Default)] pub struct Anim { /** le coup en cours (voir `combat`) : avancée du geste (0 à 1), début et fin de l'arc (deg), de haut en bas (0/1), estoc (0/1), charge (0 à 1), lourd (0/1) */ pub coup: Option<[f64; 7]>, /** à la rame : coup de rame (gauche, droite) et engagement (gauche, droite), voir `bateaux::oar_pose` */ pub row: Option<[f64; 4]>, /** ouvrage à l'atelier : (atelier, temps du geste de 0 à 1) */ pub work: Option<(u8, f64)>, /** arc bandé, de 0 à 1 */ pub bow: f64, phase: f64, walk: f64, run: f64, low: f64, sit: f64, air: f64, rise: f64, pub swing: f64, punch: f64, landed: f64, /** garde levée, de 0 à 1 */ pub guard: f64, /** le Bouclier d'Éther est rompu (surcharge) : pas de halo */ pub ether_broken: bool }
/// La lame pendant un coup (vue subjective), dans le repère de la vue (x vers la gauche, y vers le haut, z devant) : où est
/// la poignée, où pointe la lame, de quel côté regarde son plat. Préparation : l'arme se lève et recule du côté d'où part
/// le coup (on voit venir le geste) ; phase active : elle balaie vite son arc devant soi ; prolongement : elle dépasse un
/// peu sur sa lancée ; récupération : elle revient en garde en douceur. Un coup abattu monte haut puis s'abat ; un estoc
/// recule puis pique droit devant. `c` : voir `Anim::coup` ; `repos` : la garde (poignée, lame, plat).
pub fn pose_lame(c: [f64; 7], repos: ([f64; 3], [f64; 3], [f64; 3])) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let (g, de, a, haut, estoc, charge) = (c[0], c[1], c[2], c[3] > 0.5, c[4] > 0.5, c[5]); let lisse = |k: f64| { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) };
    let nrm = |v: [f64; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9); [v[0] / l, v[1] / l, v[2] / l] };
    let mix = |a: [f64; 3], b: [f64; 3], k: f64| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
    let tr = (charge * 55.0).sin() * 0.006 * charge; // la charge pleine fait trembler l'arme
    // une pose à l'angle `th` de l'arc (deg, positif à droite), levée `l` (0 : à hauteur de taille, 1 : armée)
    let sens = if de >= a { 1.0 } else { -1.0 }; // +1 : de droite à gauche
    let taille = |th: f64, l: f64| { let r = th.to_radians(); let p = [-0.24 * r.sin() + tr, -0.21 + 0.2 * l, 0.36 + 0.06 * r.cos() - 0.08 * l];
        // la pointe mène le geste, la lame bien de profil (en travers de la vue) ; armée, elle se dresse vers l'arrière
        let b = nrm([(sens * 0.9 - r.sin() * 0.3) * (1.0 - 0.5 * l) - sens * 0.45 * l, 0.22 + 0.78 * l, 0.32 * (1.0 - l) - 0.15 * l]); (p, b, nrm([0.0, 1.0, -0.5])) };
    let abattu = |k: f64| { let p = mix([-0.16 + tr, 0.0, 0.38], [-0.08, -0.06, 0.42], k); let b = nrm(mix([-0.2, 0.8, -0.45], [0.62, -0.42, 0.66], k)); (p, b, nrm([0.95, 0.0, -0.3])) };
    let pique = |k: f64| { let p = mix([-0.26 + tr, -0.32, 0.18], [-0.15, -0.25, 0.42], k); (p, nrm([0.7, 0.25, 0.75]), nrm([0.0, 1.0, -0.4])) };
    let pose = |g: f64| -> ([f64; 3], [f64; 3], [f64; 3]) {
        if estoc { return if g < 0.25 { pique(0.0) } else if g < 0.6 { pique(1.0 - (1.0 - (g - 0.25) / 0.35).powi(3)) } else { pique(1.0 - 0.15 * (g - 0.6) / 0.15) }; }
        if haut && (de - a).abs() < 70.0 { return if g < 0.25 { abattu(0.0) } else if g < 0.6 { abattu(lisse((g - 0.25) / 0.35)) } else { abattu(1.05) }; }
        if g < 0.25 { taille(de * 1.1, 1.0) } else if g < 0.6 { let k = (g - 0.25) / 0.35; let e = 1.0 - (1.0 - k).powi(3); taille(de + (a - de) * e, (1.0 - e * 1.6).max(0.0)) } else { taille(a + (a - de) * 0.1, 0.0) }
    };
    // l'entrée dans le geste (depuis la garde) et le retour en garde : un fondu entre les deux poses
    let (k_in, k_out) = (lisse(g / 0.2), if g > 0.75 { lisse((g - 0.75) / 0.25) } else { 0.0 });
    let (p, b, n) = pose(g.min(0.75)); let w = if charge > 0.0 { 1.0 } else { k_in } * (1.0 - k_out);
    (mix(repos.0, p, w), nrm(mix(repos.1, b, w)), nrm(mix(repos.2, n, w)))
}
/// `n` tourné de `phi` autour de l'axe unitaire `b`.
fn tourne(n: [f64; 3], b: [f64; 3], phi: f64) -> [f64; 3] { let (c, s) = (phi.cos(), phi.sin()); let d = b[0] * n[0] + b[1] * n[1] + b[2] * n[2]; let x = [b[1] * n[2] - b[2] * n[1], b[2] * n[0] - b[0] * n[2], b[0] * n[1] - b[1] * n[0]];
    [n[0] * c + x[0] * s + b[0] * d * (1.0 - c), n[1] * c + x[1] * s + b[1] * d * (1.0 - c), n[2] * c + x[2] * s + b[2] * d * (1.0 - c)] }
/// Le repère d'un outil tenu : poignée en `p`, lame vers `b`, plat tourné vers `n`, à l'échelle `s` (les objets tenus sont des
/// silhouettes plates : leur lame suit la diagonale (1, 1, 0) de leur plan, la poignée à l'origine).
pub fn cadre(p: [f64; 3], b: [f64; 3], n: [f64; 3], s: f64) -> M4 {
    let dot = |a: [f64; 3], c: [f64; 3]| a[0] * c[0] + a[1] * c[1] + a[2] * c[2]; let k = dot(n, b); let n = { let v = [n[0] - b[0] * k, n[1] - b[1] * k, n[2] - b[2] * k]; let l = dot(v, v).sqrt().max(1e-9); [v[0] / l, v[1] / l, v[2] / l] };
    let c = [b[1] * n[2] - b[2] * n[1], b[2] * n[0] - b[0] * n[2], b[0] * n[1] - b[1] * n[0]]; let r2 = std::f64::consts::FRAC_1_SQRT_2;
    // colonnes : image des axes locaux x = (b0 + c0)/√2·…, avec b0 = (1,1,0)/√2, n0 = (0,0,1), c0 = (1,−1,0)/√2
    let ex = [(b[0] + c[0]) * r2, (b[1] + c[1]) * r2, (b[2] + c[2]) * r2]; let ey = [(b[0] - c[0]) * r2, (b[1] - c[1]) * r2, (b[2] - c[2]) * r2];
    let f = |v: f64| (v * s) as f32; [f(ex[0]), f(ex[1]), f(ex[2]), 0.0, f(ey[0]), f(ey[1]), f(ey[2]), 0.0, f(n[0]), f(n[1]), f(n[2]), 0.0, p[0] as f32, p[1] as f32, p[2] as f32, 1.0]
}
/// Ce qu'un repère d'outil donne : poignée, lame, plat, échelle (l'inverse de `cadre`).
pub fn decadre(m: &M4) -> ([f64; 3], [f64; 3], [f64; 3], f64) {
    let ex = [m[0] as f64, m[1] as f64, m[2] as f64]; let ey = [m[4] as f64, m[5] as f64, m[6] as f64]; let ez = [m[8] as f64, m[9] as f64, m[10] as f64];
    let s = (ez[0] * ez[0] + ez[1] * ez[1] + ez[2] * ez[2]).sqrt().max(1e-9); let r2 = std::f64::consts::FRAC_1_SQRT_2;
    let b = [(ex[0] + ey[0]) * r2 / s, (ex[1] + ey[1]) * r2 / s, (ex[2] + ey[2]) * r2 / s]; ([m[12] as f64, m[13] as f64, m[14] as f64], b, [ez[0] / s, ez[1] / s, ez[2] / s], s)
}
impl Anim {
    pub fn update(&mut self, dt: f64, s: AnimIn) {
        let ease = |c: f64, t: f64, k: f64| c + (t - c) * (dt * k).min(1.0); let was = self.air;
        self.walk = ease(self.walk, (s.speed / 4.5).min(1.0), 10.0); self.run = ease(self.run, if s.speed > 5.2 { 1.0 } else { 0.0 }, 8.0); self.low = ease(self.low, if s.crouch { 1.0 } else { 0.0 }, 13.0); self.sit = ease(self.sit, if s.seated { 1.0 } else { 0.0 }, 10.0);
        self.air = ease(self.air, if s.ground || s.fly { 0.0 } else { 1.0 }, 12.0); self.rise = ease(self.rise, if s.vy > 0.0 { 1.0 } else { 0.0 }, 12.0);
        if was > 0.5 && self.air <= 0.5 { self.landed = 1.0; } self.guard = ease(self.guard, if s.guard { 1.0 } else { 0.0 }, 16.0);
        self.landed = (self.landed - dt * 5.0).max(0.0);
        if s.speed > 0.2 { self.phase += dt * (3.4 + s.speed * 1.35); }
        if s.mining { self.swing = (self.swing + dt * 3.3) % 1.0; } else if self.swing > 0.0 { self.swing += dt * 3.3; if self.swing >= 1.0 { self.swing = 0.0; } }
        self.punch = (self.punch - dt * 4.6).max(0.0);
    }
    pub fn trigger(&mut self) { self.punch = 1.0; }
    /// Troisième personne. Hanches et épaules : négatif vers l'avant. Genoux : positif plie vers l'arrière ; coudes : négatif plie vers l'avant.
    /// `outfit` : la matière de ce qui est porté à la tête, au torse, aux jambes, aux pieds, au dos et au bras (voir `family`).
    pub fn third(&self, md: &Models, p: [f64; 3], yaw: f64, pitch: f64, held: Option<Held>, roll: Option<(f64, [f64; 2])>, outfit: [Option<&'static str>; 6]) -> Vec<Draw> {
        let (w, s, c, ground, a, pi) = (self.walk, sin(self.phase), cos(self.phase), 1.0 - self.air, self.air, std::f64::consts::PI);
        let (run, low, rise, land) = (self.run, self.low, self.rise, self.landed);
        let amp = (0.6 + 0.48 * run) * w * ground * (1.0 - 0.4 * low); let bend = 0.5 + 1.2 * run;
        // Le genou plie surtout quand la jambe revient vers l'avant, et se déplie pour poser le pied.
        let leg = |sg: f64| (-sg * s * amp, w * ground * (bend * (sg * c).max(0.0).powf(1.4) + 0.12 + 0.12 * (sg * s).max(0.0)));
        let (mut hip_l, mut knee_l) = leg(1.0); let (mut hip_r, mut knee_r) = leg(-1.0);
        for (h, k) in [(&mut hip_l, &mut knee_l), (&mut hip_r, &mut knee_r)] { *h += -0.95 * low - 0.34 * land; *k += 1.7 * low + 0.68 * land; }
        hip_l += a * (-1.1 * rise - 0.4 * (1.0 - rise)); knee_l += a * (1.4 * rise + 0.7 * (1.0 - rise)); hip_r += a * (0.32 * rise - 0.28 * (1.0 - rise)); knee_r += a * (0.4 * rise + 0.95 * (1.0 - rise)); // saut : genou de tête relevé, jambes rassemblées en retombant
        let armv = s * (0.5 + 0.55 * run) * w * ground; let elbow_rest = 0.18 + 0.3 * w + 1.05 * run;
        let mut arm_l = armv + 0.08 - 1.0 * a * (0.5 + 0.5 * rise) - 0.3 * low; let mut elbow_l = -(elbow_rest * ground + 0.8 * a + 0.5 * low);
        let swing_a = if let Some(c) = self.coup { /* troisième personne : le bras se lève (préparation), s'abat ou balaie (phase active), revient */ let g = c[0];
            if g < 0.25 { -1.0 - 1.6 * (g / 0.25).max(c[5]) } else if g < 0.6 { let k = (g - 0.25) / 0.35; -2.6 + 2.2 * (1.0 - (1.0 - k).powi(3)) } else { -0.4 - 0.6 * ((g - 0.6) / 0.4) } }
            else if self.swing > 0.0 { -1.5 + cos(self.swing * 6.283) * 0.95 } else { 0.0 }; let punch_a = -sin(self.punch * pi) * 1.05;
        let mut arm_r = (if self.swing > 0.0 || self.coup.is_some() { swing_a } else { -0.2 - armv * 0.35 - 0.55 * a }) + punch_a; let mut elbow_r = if self.swing > 0.0 { -0.3 - 0.45 * sin(self.swing * pi) } else { -0.62 - 0.45 * run };
        let archer = held.is_some_and(|h| md.held("bow").is_some_and(|bw| bw.r.first == h.r.first)); let bb = if archer { self.bow * self.bow * (3.0 - 2.0 * self.bow) } else { 0.0 };
        // L'archer : le bras gauche se tend vers la cible, l'arc debout dans le poing ; le coude droit monte et la main droite
        // ramène la corde jusque sous le menton.
        if bb > 0.0 { arm_l += (-1.55 - arm_l) * bb; elbow_l += (-0.08 - elbow_l) * bb; arm_r += (-1.62 - arm_r) * bb; elbow_r += (-2.25 - elbow_r) * bb; }
        // En selle : cuisses écartées qui serrent les flancs, genoux pliés, pieds ramenés sous le ventre de la monture.
        let sit = self.sit; for (h, k) in [(&mut hip_l, &mut knee_l), (&mut hip_r, &mut knee_r)] { *h += (-0.75 - *h) * sit; *k += (1.05 - *k) * sit; }
        // À la rame (face à l'avant, on pousse) : à l'attaque, pale devant, la poignée est contre la poitrine, coudes pliés ;
        // en poussant, les bras se tendent vers l'avant, le buste suit un peu.
        let mut row_lean = 0.0;
        if let Some(r) = self.row { for (arm, elbow, ph, k) in [(&mut arm_l, &mut elbow_l, r[0], r[2]), (&mut arm_r, &mut elbow_r, r[1], r[3])] {
            let u = 0.5 - 0.5 * cos(ph); let k = k.clamp(0.0, 1.0); *arm += (-0.55 - 0.75 * u - *arm) * k; *elbow += (-1.45 + 1.15 * u - *elbow) * k; row_lean += 0.06 * (u - 0.5) * k; } }
        let g = self.guard; arm_l += (-1.25 - arm_l) * g; elbow_l += (-1.35 - elbow_l) * g; // garde : l'avant-bras gauche et le bouclier devant la poitrine
        let mut hip_y = 0.8 + c.abs() * 0.05 * w * ground - 0.27 * low - 0.15 * land + 0.03 * a; let mut lean = 0.05 * w + 0.26 * run + 0.46 * low + 0.16 * land - 0.08 * a * rise + row_lean; let mut base = mul(&trs(p[0], p[1], p[2], yaw, 0.0, 1.0), &BULK);
        if let Some((t, d)) = roll {
            // Roulade : le corps se ramasse, puis tourne d'un tour complet autour de son centre, dans le sens de la fuite.
            let tuck = (t * 6.0).min(1.0).min((1.0 - t) * 6.0); let e = t * t * (3.0 - 2.0 * t); let mix = |x: f64, y: f64| x + (y - x) * tuck;
            hip_l = mix(hip_l, -1.85); hip_r = mix(hip_r, -1.7); knee_l = mix(knee_l, 2.25); knee_r = mix(knee_r, 2.1); arm_l = mix(arm_l, -1.5); arm_r = mix(arm_r, -1.35); elbow_l = mix(elbow_l, -1.7); elbow_r = mix(elbow_r, -1.5);
            hip_y = mix(hip_y, 0.52); lean = mix(lean, 0.95 * d[1].abs().max(0.3)); let k = 0.5;
            base = mul(&base, &mul(&trs(0.0, k, 0.0, 0.0, 0.0, 1.0), &mul(&crate::view::rot_axis([0.0; 3], [d[1], 0.0, -d[0]], e * 6.2832, 1.0), &trs(0.0, -k, 0.0, 0.0, 0.0, 1.0))));
        }
        let t = mul(&base, &trs(0.0, hip_y, 0.0, 0.0, lean, 1.0)); let mut out = Vec::with_capacity(12); let up_y = 0.56;
        let part = |n: &str| md.parts[n]; let mut put = |n: &str, m: M4| out.push(Draw { m, r: part(n), view: false, local: false, hero: true, dynamic: false, hurt: 0.0 });
        let wear = |slot: usize, n: &str| outfit[slot].map(|f| format!("wear_{n}_{f}"));
        // des carrures d'homme (refonte des personnages) : buste, bras et jambes un peu affinés au dessin, armures comprises ;
        // les articulations, elles, ne bougent pas (outils, bouclier, arc restent en main)
        let ech = |x: f32, z: f32| { let mut e = trs(0.0, 0.0, 0.0, 0.0, 0.0, 1.0); e[0] = x; e[10] = z; e }; let (eb, ea, ej) = (ech(0.87, 0.92), ech(0.84, 0.86), ech(0.9, 0.92));
        let ts = mul(&t, &eb); let hd = mul(&t, &trs(0.0, 0.66, 0.0, 0.0, -lean * 0.75 - pitch * 0.5, 1.0)); put("torso", ts); put("head", hd);
        if let Some(n) = wear(0, "head") { put(&n, mul(&hd, &trs(0.0, 0.0, 0.0, 0.0, 0.0, TETE))); } /* le couvre-chef, ajusté à la nouvelle tête */ if let Some(n) = wear(1, "torso") { put(&n, ts); } if let Some(n) = wear(4, "back") { put(&n, ts); }
        for (x, h, k) in [(0.105f64, hip_l, knee_l), (-0.105, hip_r, knee_r)] { let splay = crate::view::rot_axis([0.0; 3], [0.0, 0.0, 1.0], x.signum() * 0.62 * sit, 1.0);
            let m = mul(&mul(&base, &mul(&trs(x * (1.0 + 0.6 * sit), hip_y, 0.0, 0.0, 0.0, 1.0), &splay)), &trs(0.0, 0.0, 0.0, 0.0, h, 1.0)); put("thigh", mul(&m, &ej)); let sh = mul(&m, &trs(0.0, -THIGH, 0.0, 0.0, k, 1.0)); put("shin", mul(&sh, &ej));
            if let Some(n) = wear(2, "thigh") { put(&n, mul(&m, &ej)); } if let Some(n) = wear(3, "shin") { put(&n, mul(&sh, &ej)); } }
        let ul = mul(&t, &trs(0.265, up_y, 0.0, 0.0, arm_l, 1.0)); put("upper", mul(&ul, &ea)); if let Some(n) = wear(1, "arm") { put(&n, mul(&ul, &ea)); } let fl = mul(&ul, &trs(0.0, -UPPER, 0.0, 0.0, elbow_l, 1.0)); put("fore", mul(&fl, &ea)); if let Some(n) = wear(1, "fore") { put(&n, mul(&fl, &ea)); } if let Some(n) = wear(5, "shield") { put(&n, fl); }
        let ur = mul(&t, &trs(-0.265, up_y, 0.02, 0.0, arm_r, 1.0)); put("upper", mul(&ur, &ea)); if let Some(n) = wear(1, "arm") { put(&n, mul(&ur, &ea)); } let fr = mul(&ur, &trs(0.0, -UPPER, 0.0, 0.0, elbow_r, 1.0)); put("fore", mul(&fr, &ea)); if let Some(n) = wear(1, "fore") { put(&n, mul(&fr, &ea)); }
        if archer {
            // l'arc dans le poing gauche : le long de l'avant-bras au repos, debout et perpendiculaire au bras tendu quand on bande
            let stage = ((self.bow * 4.0).round() as usize).min(4); let m = mul(&mul(&mul(&fl, &trs(0.06 * (1.0 - bb), -UPPER + 0.06, 0.04, 0.0, -std::f64::consts::FRAC_PI_2 * bb + 0.12 * (1.0 - bb), 1.0)), &roll_z(REST_ROLL * (1.0 - bb))), &trs(0.0, 0.0, 0.0, std::f64::consts::PI, 0.0, 0.95));
            out.push(Draw { m, r: md.parts[["bow_0", "bow_1", "bow_2", "bow_3", "bow_4"][stage]], view: false, local: false, hero: true, dynamic: false, hurt: 0.0 });
            if self.bow > 0.0 { let nk = crate::survival::bow_nock(stage as f64 / 4.0); out.push(Draw { m: mul(&m, &trs(0.034, nk[1] + 0.012, nk[2] + 0.35, 0.0, 0.0, 1.0)), r: md.parts["arrow"], view: false, local: false, hero: true, dynamic: false, hurt: 0.0 }); }
        } else if let Some(h) = held { out.push(Draw { m: mul(&mul(&fr, &trs(0.0, UPPER, 0.0, 0.0, 0.0, 1.0)), &hold_m(h.hold)), r: h.r, view: false, local: h.local, hero: true, dynamic: false, hurt: 0.0 }); }
        out
    }
    /// Première personne : poing si la main est vide, bloc seul s'il y en a un, bras et outil sinon.
    /// `shield` : la matière du bouclier porté au bras gauche (voir `family`), visible en bas à gauche et levé en garde.
    pub fn first(&self, md: &Models, view: &M4, held: Option<Held>, shield: Option<&'static str>, sleeve: Option<&'static str>) -> Vec<Draw> {
        let s = sin(self.phase); let c = cos(self.phase * 0.5); let w = self.walk * (1.0 - self.air); let pi = std::f64::consts::PI; let v = mul(&invert(view), &trs(0.0, 0.0, 0.0, pi, 0.0, 1.0));
        let (mut strike, mut push) = (if self.swing > 0.0 { sin(self.swing * pi) } else { 0.0 }, sin(self.punch * pi)); let r = md.parts["fist"]; let mut out = Vec::new();
        // À l'atelier, le geste du métier : le marteau qui monte et s'abat, la scie qui va et vient, le ciseau à petits coups,
        // le soufflet qu'on pompe, la cuiller qui tourne.
        if let Some((k, c)) = self.work { let up = if c < 0.7 { let e = c / 0.7; e * e * (3.0 - 2.0 * e) } else { 1.0 - (c - 0.7) / 0.3 };
            (strike, push) = match k { 4 => (up, 0.0), 1 => (0.25, 0.5 + 0.5 * sin(c * 6.283)), 5 => (0.35 * sin(c * pi), 0.15), 3 => (0.0, 0.5 - 0.5 * cos(c * 6.283)), _ => (0.3 + 0.2 * sin(c * 6.283), 0.3 + 0.2 * cos(c * 6.283)) }; }
        let bx_ = c * 0.022 * w - 0.05 * self.run; let by = -s.abs() * 0.022 * w - 0.05 * self.low + 0.07 * self.air * (self.rise - 0.5);
        let hand = |m: M4| Draw { m, r, view: true, local: false, hero: true, dynamic: false, hurt: 0.0 };
        match held {
            None if self.coup.is_some() => { let cp = self.coup.unwrap(); let mut court = trs(0.0, 0.0, 0.0, 0.0, 0.0, 1.0); court[5] = 0.85; // le poing suit le coup : il part en avant, puis revient
                let g = cp[0]; let ext = if g < 0.25 { -0.4 * (g / 0.25) } else if g < 0.6 { -0.4 + 1.4 * ((g - 0.25) / 0.35).min(1.0).sqrt() } else { 1.0 - (g - 0.6) / 0.4 }; let lat = (cp[1].to_radians().sin() * (1.0 - ext.max(0.0)) * 0.12) as f64;
                out.push(hand(mul(&mul(&v, &trs(-0.27 + bx_ * 0.3 - lat + 0.12 * ext.max(0.0), -0.33 + by * 0.3 + 0.06 * ext, 0.2 + 0.28 * ext, 0.34 - 0.2 * ext.max(0.0), -2.06 - 0.35 * ext, 0.40)), &court))); }
            None => { let hit = strike.max(push); let mut court = trs(0.0, 0.0, 0.0, 0.0, 0.0, 1.0); court[5] = 0.85; out.push(hand(mul(&mul(&v, &trs(-0.27 + bx_ + 0.08 * hit, -0.33 + by + 0.05 * hit, 0.2 + 0.2 * hit, 0.34 - 0.16 * hit, -2.06 - 0.3 * hit, 0.40)), &court))); } // le bras plus court, comme quand il tient un outil
            // L'arc, tenu comme un archer : dans la main gauche, presque vertical et le haut un peu penché vers la droite, la
            // flèche encochée sur le côté gauche de la poignée ; bandé, il remonte au milieu de la vue, la corde recule en V
            // jusqu'à la main droite qui l'ancre sous la joue. Au repos, il pend en bas à gauche, le haut penché en avant.
            Some(h) if md.held("bow").is_some_and(|bw| bw.r.first == h.r.first) => {
                let b = self.bow; let e = b * b * (3.0 - 2.0 * b); let shake = if b >= 1.0 { 0.003 * sin(self.phase * 23.0 + 1.0) } else { 0.0 }; let l = |a: f64, z: f64| a + (z - a) * e;
                // le repère de la poignée : l'arc debout (y), la cible devant (z) ; on le voit un peu de biais pour lire sa courbe
                let yaw = l(BW[3], BW[8]); let place = trs(l(BW[0], BW[5]) + bx_ * 0.4 + shake, l(BW[1], BW[6]) + by * 0.4, l(BW[2], BW[7]), yaw, l(BW[4], BW[9]), 0.46);
                let f = mul(&v, &mul(&place, &roll_z(l(BW[10], BW[11]))));
                // la main gauche serre la poignée ; l'avant-bras, tendu, monte d'en bas à gauche vers la poignée
                let grip = trs(0.0, -0.58, 0.02, 0.0, std::f64::consts::FRAC_PI_2, 1.0);
                out.push(hand(mul(&f, &mul(&trs(0.0, 0.0, 0.0, -yaw + ARM[0], ARM[1], 1.0), &invert(&grip)))));
                let stage = ((b * 4.0).round() as usize).min(4); let bw = mul(&f, &trs(0.0, 0.0, 0.0, 0.0, 0.0, 0.82));
                out.push(Draw { m: bw, r: md.parts[["bow_0", "bow_1", "bow_2", "bow_3", "bow_4"][stage]], view: true, local: false, hero: true, dynamic: false, hurt: 0.0 });
                if b > 0.0 {
                    // la flèche, posée sur le repose-flèche, vise droit devant ; son encoche recule avec la corde
                    let iv = invert(&v); let rest = mul(&mul(&iv, &bw), &trs(0.034, 0.055, 0.0, 0.0, 0.0, 1.0)); let (rx, ry, rz) = (rest[12] as f64, rest[13] as f64, rest[14] as f64);
                    // elle vise un point loin devant, dans l'axe du viseur : l'œil est au-dessus de la flèche
                    let k = 0.46 * 0.82; let (ax, ay, az) = (-rx, -ry, 40.0 - rz); let d = (ax * ax + ay * ay + az * az).sqrt(); let (ux, uy, uz) = (ax / d, ay / d, az / d);
                    let (fyaw, fpitch) = (ux.atan2(uz), -uy.asin()); let reach = 0.75 * k * (0.35 + 0.65 * e); // l'encoche recule avec la corde
                                        let tip = [rx + ux * 0.04, ry + uy * 0.04, rz + uz * 0.04]; let ctr = [tip[0] - ux * 0.4 * k, tip[1] - uy * 0.4 * k, tip[2] - uz * 0.4 * k];
                    let ctr = [ctr[0] - ux * (0.75 * k - reach), ctr[1] - uy * (0.75 * k - reach), ctr[2] - uz * (0.75 * k - reach)];
                    out.push(Draw { m: mul(&v, &trs(ctr[0], ctr[1], ctr[2], fyaw, fpitch, k)), r: md.parts["arrow"], view: true, local: false, hero: true, dynamic: false, hurt: 0.0 });
                    // la main droite pince l'encoche, sous la joue ; l'avant-bras part vers l'arrière, à droite
                    let nock = [ctr[0] - ux * 0.35 * k, ctr[1] - uy * 0.35 * k, ctr[2] - uz * 0.35 * k]; let rh = trs(nock[0] - 0.012 - 0.15 * e, nock[1] - 0.03 - 0.2 * e, nock[2] - 0.015 - 0.06 * e, RH[0] + 0.3 * e, RH[1], 0.46); // à fond, la main est à la joue : presque hors de la vue
                    out.push(hand(mul(&v, &mul(&rh, &mul(&roll_z(RH[2]), &invert(&grip)))))); }
            }
            // L'arc bandé : il se redresse au milieu de la vue, la flèche encochée recule avec la corde, la main tremble à fond.
            Some(h) if h.hold == Hold::Tool && self.bow > 0.0 => {
                let b = self.bow; let shake = if b >= 1.0 { 0.004 * sin(self.phase * 23.0 + 1.0) } else { 0.0 };
                let arm = mul(&v, &trs(-0.25 + 0.13 * b + bx_ * 0.3 + shake, -0.27 + 0.06 * b + by * 0.3, 0.1 + 0.08 * b, 0.22 - 0.2 * b, -1.72 + 0.22 * b, 0.46));
                out.push(hand(arm)); out.push(Draw { m: mul(&arm, &mul(&hold_m(Hold::Tool), &mul(&roll_z(std::f64::consts::FRAC_PI_4 * b), &trs(0.0, 0.0, 0.0, 0.0, 0.0, 0.8)))), r: h.r, view: true, local: h.local, hero: true, dynamic: false, hurt: 0.0 });
                out.push(Draw { m: mul(&v, &trs(-0.07 + shake, -0.16 + 0.02 * b, 0.62 - 0.22 * b, 0.0, 0.0, 1.0)), r: md.parts["arrow"], view: true, local: false, hero: true, dynamic: false, hurt: 0.0 });
            }
            Some(h) if h.hold == Hold::Tool => {
                // Le bras plus court (un peu moins épais, et raccourci d'un quart dans sa longueur) ; l'outil garde presque sa taille
                // d'avant (0,64 × 0,46 du bras d'alors : ici 0,28 au lieu de 0,29), tenu au poing, qui finit plus haut sur le bras.
                const BRAS: f64 = 0.40; const COURT: f32 = 0.85; const OUTIL: f64 = 0.6 * 0.46 / BRAS;
                let tenue = mul(&trs(0.0, 0.58 * (1.0 - COURT as f64), 0.0, 0.0, 0.0, 1.0), &mul(&hold_m(Hold::Tool), &trs(0.0, 0.0, 0.0, 0.0, 0.0, OUTIL))); // de l'avant-bras à l'outil
                let garde = trs(-0.25 + bx_, -0.27 + by - 0.06 * strike, 0.1 + 0.2 * push + 0.12 * strike, 0.22 + 0.3 * strike, -1.72 + 0.22 * self.run + 0.85 * strike - 0.3 * push, BRAS);
                // en plein coup, c'est l'arme qui mène (voir `pose_lame`) : le bras suit la poignée
                let arm = match self.coup { Some(cp) => { let (p0, b0, n0, sc) = decadre(&mul(&garde, &tenue)); let (p, b, n) = pose_lame(cp, (p0, b0, n0)); let it = invert(&tenue);
                    // le plat tourne autour de la lame pour que l'avant-bras remonte vers l'épaule droite (en bas à droite de la vue)
                    let epaule = [-0.32, -0.5, -0.12]; let w = if cp[0] < 0.2 { cp[0] / 0.2 } else if cp[0] > 0.75 { 1.0 - (cp[0] - 0.75) / 0.25 } else { 1.0 };
                    let mut best = (f64::MAX, n); for k in 0..24 { let phi = k as f64 * std::f64::consts::TAU / 24.0; let nk = tourne(n, b, phi); let a = mul(&cadre(p, b, nk, sc), &it); let d = (a[12] as f64 - epaule[0]).powi(2) + (a[13] as f64 - epaule[1]).powi(2) + (a[14] as f64 - epaule[2]).powi(2) + 0.02 * phi.sin().abs(); if d < best.0 { best = (d, nk); } }
                    let n = if w >= 0.999 { best.1 } else { let m = [n[0] + (best.1[0] - n[0]) * w, n[1] + (best.1[1] - n[1]) * w, n[2] + (best.1[2] - n[2]) * w]; m };
                    mul(&v, &mul(&cadre(p, b, n, sc), &it)) }
                    None => mul(&v, &garde) };
                let mut court = trs(0.0, 0.0, 0.0, 0.0, 0.0, 1.0); court[5] = COURT; // le long du bras seulement
                out.push(hand(mul(&arm, &court))); out.push(Draw { m: mul(&arm, &mul(&trs(0.0, 0.58 * (1.0 - COURT as f64), 0.0, 0.0, 0.0, 1.0), &mul(&hold_m(Hold::Tool), &trs(0.0, 0.0, 0.0, 0.0, 0.0, OUTIL)))), r: h.r, view: true, local: h.local, hero: true, dynamic: false, hurt: 0.0 });
            }
            Some(h) => {
                let sc = if h.hold == Hold::Block { 0.11 } else { 0.2 }; // petit, bas à droite : il ne cache pas ce qu'on bâtit
                let base = mul(&v, &trs(-0.29 + bx_ + 0.05 * strike, -0.2 + by - 0.1 * strike + 0.03 * push, 0.52 + 0.12 * push + 0.08 * strike, 0.62 + 0.25 * strike, 0.26 + 0.6 * strike - 0.3 * push, sc));
                out.push(Draw { m: mul(&base, &trs(-0.5, if h.hold == Hold::Block { -0.5 } else { -0.4 }, -0.5, 0.0, 0.0, 1.0)), r: h.r, view: true, local: h.local, hero: true, dynamic: false, hurt: 0.0 });
            }
        }
        if let Some(f) = shield {
            // Au repos, le bord du bouclier en bas à gauche ; en garde, il remonte au milieu et couvre une part de la vue.
            let g = self.guard; let lerp = |a: f64, b: f64| a + (b - a) * g;
            // Au repos, sur la gauche, à moitié dans le champ ; en garde, il passe devant soi, un peu à gauche, et couvre le buste.
            let m = mul(&v, &trs(lerp(0.46, 0.15) + bx_ * 0.6, lerp(-0.47, -0.2) + by, lerp(0.5, 0.6), lerp(-0.62, -0.1), lerp(0.38, 0.04), lerp(0.95, 1.0)));
            out.push(Draw { m, r: md.parts[format!("wear_fpshield_{f}").as_str()], view: true, local: false, hero: true, dynamic: false, hurt: 0.0 });
            // le Bouclier d'Éther se déploie en garde : son halo grandit autour du cristal (en un dixième de seconde et demi)
            if f == "ether" && g > 0.05 && !self.ether_broken { out.push(Draw { m: mul(&m, &trs(0.0, 0.0, 0.0, 0.0, 0.0, g.min(1.0))), r: md.parts["ether_halo"], view: true, local: false, hero: true, dynamic: false, hurt: 0.0 }); }
        }
        // La manche, le brassard et le gant de ce que l'on porte au torse, sur chaque bras vu.
        if let Some(rs) = sleeve.and_then(|f| md.parts.get(format!("wear_fparm_{f}").as_str()).copied()) {
            let fist = md.parts["fist"]; let extra: Vec<Draw> = out.iter().filter(|d| d.r.first == fist.first && d.r.count == fist.count).map(|d| Draw { r: rs, ..*d }).collect(); out.extend(extra);
        }
        out
    }
}
/// Pose de l'arc à la première personne : position x, y, z, lacet, tangage au repos puis bandé, inclinaison au repos et bandé.
const BW: [f64; 12] = [0.3, -0.3, 0.5, 0.8, 0.5, 0.012, -0.11, 0.6, 0.22, 0.0, -0.35, 0.12];
/// L'avant-bras gauche autour de la poignée (lacet, tangage) ; la main droite qui tire la corde (lacet, tangage, roulis).
const REST_ROLL: f64 = 0.3;
const ARM: [f64; 2] = [-0.45, -0.35]; const RH: [f64; 3] = [0.9, 0.1, 0.0];
#[allow(dead_code)] fn _r(x: f64) -> f64 { round(x) }
