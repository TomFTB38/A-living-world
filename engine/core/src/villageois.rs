//! Les villageois, refaits en proportions d'adultes (refonte des personnages, janvier 2027), dans les quatre régions :
//! médiévale, désert, Nord, port. Même méthode que les ennemis humains (`humains`) : volumes galbés, petits pixels peints.
//! Avant : une tête cubique de 38 cm (un cinquième de la taille), un buste carré, des bras de 18 cm d'épaisseur attachés à
//! 35 cm du centre. Ici : tête sculptée (≈ 1/7), carrure d'homme, membres effilés, mains, chaussures.
//! Le maire se reconnaît de loin : une longue robe de couleur vive bordée de fourrure, la chaîne d'office en or et son
//! médaillon sur la poitrine, et un haut chapeau (turban à joyau au désert, toque de fourrure au Nord, tricorne au port).
//!
//! Le gréement (`village::draws`) : hanches à `HANCHE` ; le buste est modelé en coordonnées du monde (le bassin à 0,86,
//! les épaules à 1,44) ; la tête se pose sur le cou à `COU` ; les bras pendent de l'épaule (±`EPAULE_X`, `EPAULE_Y`) ;
//! les jambes partent des hanches (±`JAMBE_X`) jusqu'au sol.
use crate::hostile::Mat;
use crate::humains::tete;
use crate::mesher::VBuf;
use crate::sculpt::{dk, mix, Pen, C};

pub const HANCHE: f64 = 0.78; pub const COU: f64 = 1.405; pub const EPAULE_X: f64 = 0.246; pub const EPAULE_Y: f64 = 1.29; pub const JAMBE_X: f64 = 0.11;
/// Plus trapus (le joueur les trouvait trop fins et trop longs) : les pièces sont modelées à la silhouette élancée puis
/// remodelées — buste et membres 20 % plus larges, buste un peu tassé et abaissé sur des jambes 13 % plus courtes.
/// La tête ne change pas. Les constantes ci-dessus suivent.
fn trapu(nom: &str, v: &mut VBuf) {
    let f: Box<dyn Fn([f64; 3]) -> [f64; 3]> = if nom.starts_with("folkArm") { Box::new(|p| [p[0] * 1.2, p[1], p[2] * 1.18]) }
        else if nom.starts_with("folkLeg") { Box::new(|p| [p[0] * 1.2, p[1] * 0.867, p[2] * 1.15]) }
        else if nom.starts_with("folkHead") || nom.starts_with("folkChapeau") { return }
        else { Box::new(|p| [p[0] * 1.2, (p[1] - 0.86) * 0.95 + 0.74, p[2] * 1.15]) };
    crate::sculpt::deformer(v, f);
}
/// La taille des pixels peints : les corps plus larges, les visages plus fins (le tampon des modèles est compté).
const PXC: f64 = 0.056; const PXT: f64 = 0.032;

const LIN: C = [0.84, 0.8, 0.7]; const BELT: C = [0.22, 0.15, 0.1]; const BUCKLE: C = [0.7, 0.62, 0.38]; const APRON: C = [0.38, 0.26, 0.15]; const SHOE: C = [0.2, 0.14, 0.1];
const GOLD: C = [0.86, 0.68, 0.26]; const GOLD2: C = [0.62, 0.46, 0.16]; const ERMINE: C = [0.9, 0.88, 0.82]; const NOIR: C = [0.08, 0.07, 0.07];
const EYEW: C = [0.86, 0.84, 0.78]; const IRIS: C = [0.16, 0.11, 0.08]; const LIP: C = [0.55, 0.33, 0.3];

/// Une tenue : tunique, son ombre, pantalon.
type Tenue = (C, C, C);
const MEDIEVAL: [Tenue; 9] = [
    ([0.42, 0.33, 0.25], [0.32, 0.25, 0.19], [0.24, 0.21, 0.19]), ([0.26, 0.22, 0.22], [0.19, 0.16, 0.16], [0.18, 0.16, 0.15]), ([0.36, 0.42, 0.5], [0.27, 0.32, 0.39], [0.22, 0.22, 0.24]),
    ([0.33, 0.44, 0.27], [0.25, 0.34, 0.2], [0.36, 0.3, 0.22]), ([0.56, 0.55, 0.52], [0.44, 0.43, 0.41], [0.3, 0.29, 0.28]), ([0.58, 0.44, 0.27], [0.46, 0.34, 0.2], [0.3, 0.24, 0.18]),
    ([0.3, 0.38, 0.54], [0.22, 0.29, 0.42], [0.34, 0.29, 0.22]), ([0.6, 0.3, 0.24], [0.47, 0.22, 0.18], [0.26, 0.24, 0.22]), ([0.72, 0.66, 0.52], [0.58, 0.53, 0.41], [0.36, 0.32, 0.26])];
const DESERT: [C; 9] = [[0.84, 0.78, 0.64], [0.22, 0.26, 0.44], [0.7, 0.5, 0.28], [0.6, 0.3, 0.2], [0.88, 0.86, 0.8], [0.74, 0.64, 0.46], [0.3, 0.43, 0.58], [0.53, 0.28, 0.18], [0.32, 0.4, 0.3]];
const NORD: [C; 9] = [[0.42, 0.45, 0.5], [0.3, 0.37, 0.26], [0.53, 0.24, 0.17], [0.42, 0.3, 0.2], [0.74, 0.7, 0.6], [0.36, 0.3, 0.4], [0.24, 0.32, 0.45], [0.5, 0.42, 0.28], [0.58, 0.54, 0.46]];
const PORT: [C; 9] = [[0.2, 0.25, 0.42], [0.6, 0.2, 0.16], [0.2, 0.25, 0.42], [0.18, 0.3, 0.36], [0.22, 0.24, 0.36], [0.6, 0.2, 0.16], [0.2, 0.25, 0.42], [0.18, 0.3, 0.36], [0.6, 0.2, 0.16]];
const PEAUX: [[C; 3]; 4] = [[[0.82, 0.64, 0.52], [0.72, 0.54, 0.41], [0.62, 0.45, 0.32]], [[0.64, 0.46, 0.31], [0.5, 0.35, 0.23], [0.72, 0.55, 0.4]], [[0.88, 0.73, 0.63], [0.82, 0.65, 0.55], [0.86, 0.69, 0.57]], [[0.8, 0.61, 0.48], [0.69, 0.5, 0.37], [0.76, 0.57, 0.44]]];
const CHEVEUX: [[C; 3]; 4] = [[[0.32, 0.2, 0.11], [0.13, 0.1, 0.08], [0.66, 0.53, 0.3]], [[0.08, 0.07, 0.06], [0.14, 0.1, 0.08], [0.1, 0.08, 0.07]], [[0.78, 0.64, 0.34], [0.58, 0.27, 0.12], [0.46, 0.33, 0.2]], [[0.3, 0.2, 0.12], [0.15, 0.12, 0.1], [0.56, 0.42, 0.24]]];

fn leak(s: String) -> &'static str { Box::leak(s.into_boxed_str()) }
fn suffixe(region: u8) -> String { if region == 0 { String::new() } else { format!("r{region}") } }

pub fn parts() -> Vec<(&'static str, VBuf)> {
    let mut out: Vec<(&'static str, VBuf)> = Vec::new();
    let mut m = |n: &'static str, px: f64, f: &dyn Fn(&mut Pen)| { let mut v = VBuf::new(3000); { let mut p = Pen::new(&mut v, Mat::Cloth, px); f(&mut p); } trapu(n, &mut v); out.push((n, v)); };
    for region in 0..4u8 {
        let rs = suffixe(region);
        for i in 0..9usize {
            let (t, t2, pants) = match region { 0 => MEDIEVAL[i], 1 => (DESERT[i], dk(DESERT[i], 0.78), dk(DESERT[i], 0.9)), 2 => (NORD[i], dk(NORD[i], 0.78), [[0.32, 0.28, 0.24], [0.4, 0.36, 0.3], [0.26, 0.26, 0.28]][i % 3]), _ => (PORT[i], dk(PORT[i], 0.78), if i % 2 == 0 { [0.18, 0.22, 0.36] } else { [0.56, 0.45, 0.3] }) };
            let peau = PEAUX[region as usize][i % 3];
            m(leak(format!("folk{i}{rs}")), PXC, &|p| corps(p, region, i, t, t2));
            m(leak(format!("folkArm{i}{rs}")), PXC, &|p| bras(p, region, t, t2, peau));
            m(leak(format!("folkLeg{i}{rs}")), PXC, &|p| jambe(p, region, i, t, pants, peau));
        }
        for k in 0..6usize { m(leak(format!("folkHead{k}{rs}")), PXT, &|p| visage(p, region, k)); }
        // le maire : sa robe, ses manches, ses jambes, son chapeau
        m(leak(format!("folkMaire{rs}")), PXC, &|p| maire_corps(p, region));
        m(leak(format!("folkArmMaire{rs}")), PXC, &|p| { let (c, c2) = robe_maire(region); bras(p, 0, c, c2, PEAUX[region as usize][0]); p.tube_m([0.0, -0.36, 0.0], [0.0, -0.44, 0.0], [0.066, 0.066], [0.07, 0.07], bord_maire(region), dk(bord_maire(region), 0.9), Mat::Fur); });
        m(leak(format!("folkLegMaire{rs}")), PXC, &|p| { p.tube([0.0, 0.0, 0.0], [0.0, -0.72, 0.0], [0.066, 0.068], [0.05, 0.052], [0.16, 0.13, 0.12], [0.12, 0.1, 0.09]); soulier(p, NOIR); });
        m(leak(format!("folkChapeauMaire{rs}")), PXT, &|p| chapeau_maire(p, region));
    }
    out
}

/// Le buste et les pans du vêtement, en coordonnées du monde (bassin à 0,86, épaules à 1,44, cou jusqu'à 1,58).
fn corps(p: &mut Pen, region: u8, i: usize, t: C, t2: C) {
    let peau = PEAUX[region as usize][i % 3];
    p.column_m(&[(0.86, 0.152, 0.1), (1.0, 0.142, 0.094), (1.18, 0.156, 0.1), (1.34, 0.176, 0.104), (1.45, 0.178, 0.1), (1.52, 0.125, 0.08)], 0.0, t2, t, 0.72, Mat::Cloth);
    p.tube_m([0.0, 1.48, 0.0], [0.0, 1.58, 0.01], [0.045, 0.043], [0.042, 0.04], dk(peau, 0.9), peau, Mat::Human);
    for sx in [-1.0f64, 1.0] { p.blob_m([sx * 0.185, 1.42, 0.0], [0.06, 0.055, 0.075], t, t2, Mat::Cloth); } // les épaules arrondies
    match region {
        1 => { // la djellaba : une longue robe jusqu'à mi-mollet, la capuche dans le dos, une ceinture de laine colorée
            p.column_m(&[(0.3, 0.19, 0.13), (0.6, 0.172, 0.118), (0.88, 0.154, 0.102)], 0.0, t2, t, 0.72, Mat::Cloth);
            p.bm([-0.1, 1.2, -0.13, 0.1, 1.46, -0.09], t2, Mat::Cloth); p.bm([-0.03, 1.0, 0.098, 0.03, 1.46, 0.108], dk(t, 0.65), Mat::Cloth);
            let sash = [[0.66, 0.2, 0.16], [0.82, 0.63, 0.2], [0.2, 0.38, 0.48]][i % 3]; p.column_m(&[(0.84, 0.162, 0.108), (0.95, 0.156, 0.104)], 0.0, sash, sash, 0.72, Mat::Cloth); p.bm([0.08, 0.62, 0.1, 0.12, 0.86, 0.116], sash, Mat::Cloth);
            if i <= 2 { p.bm([-0.13, 0.5, 0.11, 0.13, 1.26, 0.128], APRON, Mat::Leather); }
        }
        2 => { // laine et fourrure : un manteau de fourrure sur les épaules, une broche, une ceinture à grosse boucle
            p.column_m(&[(0.6, 0.168, 0.114), (0.88, 0.154, 0.102)], 0.0, t2, t2, 0.72, Mat::Cloth);
            let fur = [[0.42, 0.32, 0.22], [0.55, 0.52, 0.48], [0.3, 0.22, 0.15]][i % 3];
            p.column_m(&[(1.3, 0.21, 0.13), (1.42, 0.215, 0.13), (1.52, 0.15, 0.1)], -0.006, dk(fur, 0.85), fur, 0.6, Mat::Fur); p.bm([-0.17, 0.9, -0.13, 0.17, 1.34, -0.105], fur, Mat::Fur);
            p.bm([0.07, 1.36, 0.118, 0.11, 1.4, 0.132], GOLD, Mat::Metal);
            p.column_m(&[(0.86, 0.16, 0.106), (0.94, 0.158, 0.104)], 0.0, BELT, BELT, 0.72, Mat::Leather); p.bm([-0.035, 0.85, 0.1, 0.035, 0.95, 0.116], [0.6, 0.57, 0.52], Mat::Metal);
        }
        3 => { // la marinière rayée, le foulard noué, la ceinture de corde
            for k in 0..6 { let y = 0.9 + k as f64 * 0.1; p.column_m(&[(y, 0.168, 0.106), (y + 0.045, 0.172, 0.106)], 0.0, [0.88, 0.86, 0.8], [0.88, 0.86, 0.8], 0.72, Mat::Cloth); }
            p.column_m(&[(0.68, 0.166, 0.11), (0.88, 0.154, 0.102)], 0.0, t2, t2, 0.72, Mat::Cloth);
            p.column_m(&[(1.46, 0.11, 0.085), (1.54, 0.09, 0.075)], 0.006, [0.72, 0.16, 0.14], [0.72, 0.16, 0.14], 0.66, Mat::Cloth); p.bm([-0.025, 1.34, 0.08, 0.025, 1.48, 0.108], [0.72, 0.16, 0.14], Mat::Cloth);
            p.column_m(&[(0.86, 0.158, 0.104), (0.9, 0.156, 0.103)], 0.0, [0.64, 0.55, 0.38], [0.64, 0.55, 0.38], 0.72, Mat::Cloth);
        }
        _ => { // la tunique médiévale : pans jusqu'à mi-cuisse, col de lin, fente, ceinture à boucle, l'attribut du métier
            p.column_m(&[(0.64, 0.17, 0.114), (0.88, 0.154, 0.102)], 0.0, t2, t2, 0.72, Mat::Cloth);
            p.column_m(&[(1.48, 0.1, 0.08), (1.53, 0.085, 0.072)], 0.004, LIN, LIN, 0.66, Mat::Cloth); p.bm([-0.016, 1.24, 0.098, 0.016, 1.48, 0.108], t2, Mat::Cloth);
            p.column_m(&[(0.86, 0.158, 0.104), (0.93, 0.156, 0.103)], 0.0, BELT, BELT, 0.72, Mat::Leather); p.bm([-0.03, 0.855, 0.1, 0.03, 0.935, 0.114], BUCKLE, Mat::Metal);
            match i {
                0..=2 => { p.bm([-0.13, 0.56, 0.108, 0.13, 1.3, 0.126], APRON, Mat::Leather); for sx in [-1.0f64, 1.0] { p.bm([sx * 0.1 - 0.02, 1.3, 0.09, sx * 0.1 + 0.02, 1.46, 0.112], APRON, Mat::Leather); } } // le tablier de cuir
                5 => { for sx in [-1.0f64, 1.0] { let (x0, x1) = if sx < 0.0 { (-0.17, -0.045) } else { (0.045, 0.17) }; p.bm([x0, 0.92, -0.11, x1, 1.42, 0.112], APRON, Mat::Leather); } } // le gilet du tanneur
                3 => { p.rbox_m([0.08, 0.74, 0.09, 0.15, 0.86, 0.14], [0.5, 0.36, 0.2], Mat::Leather); p.bm([-0.15, 0.76, 0.1, -0.1, 0.86, 0.12], [0.6, 0.6, 0.62], Mat::Metal); } // bourse et outils du menuisier
                4 => { p.bm([-0.13, 1.2, 0.102, 0.13, 1.3, 0.108], [0.66, 0.66, 0.64], Mat::Grain); } // la poussière de pierre
                _ => { for y in [1.02, 1.12, 1.22, 1.32] { p.bm([-0.012, y, 0.1, 0.012, y + 0.024, 0.11], t2, Mat::Cloth); } } // des boutons
            }
        }
    }
}

/// Un bras, de l'épaule vers le bas : la manche, le poignet, la main (les outils se tiennent à 0,58 sous l'épaule).
fn bras(p: &mut Pen, region: u8, t: C, t2: C, peau: C) {
    match region {
        1 => { p.tube([0.0, 0.0, 0.0], [0.0, -0.48, 0.0], [0.056, 0.056], [0.068, 0.066], t, t2); } // la manche large de la djellaba
        3 => { for k in 0..5 { let y = -0.02 - k as f64 * 0.09; p.tube_m([0.0, y, 0.0], [0.0, y - 0.045, 0.0], [0.054, 0.054], [0.05, 0.05], [0.88, 0.86, 0.8], [0.88, 0.86, 0.8], Mat::Cloth); p.tube_m([0.0, y - 0.045, 0.0], [0.0, y - 0.09, 0.0], [0.052, 0.052], [0.049, 0.049], t, t, Mat::Cloth); } }
        _ => { p.tube([0.0, 0.0, 0.0], [0.0, -0.46, 0.0], [0.054, 0.054], [0.046, 0.046], t, t2); p.tube_m([0.0, -0.42, 0.0], [0.0, -0.47, 0.0], [0.05, 0.05], [0.05, 0.05], t2, t2, Mat::Cloth);
            if region == 2 { p.tube_m([0.0, -0.3, 0.0], [0.0, -0.47, 0.0], [0.052, 0.052], [0.05, 0.05], APRON, dk(APRON, 0.8), Mat::Leather); } } // les brassards de cuir du Nord
    }
    p.tube_m([0.0, -0.46, 0.0], [0.0, -0.53, 0.01], [0.032, 0.03], [0.03, 0.028], peau, peau, Mat::Human);
    p.rbox_m([-0.03, -0.64, -0.02, 0.03, -0.52, 0.042], peau, Mat::Human); p.bm([0.022, -0.6, 0.02, 0.038, -0.55, 0.046], dk(peau, 0.92), Mat::Human); // la main, le pouce
}

/// Une jambe, de la hanche au sol (0,9 plus bas) : pantalon ou robe, et la chaussure de la région.
fn jambe(p: &mut Pen, region: u8, i: usize, t: C, pants: C, peau: C) {
    match region {
        1 => { p.tube([0.0, 0.0, 0.0], [0.0, -0.76, 0.0], [0.068, 0.07], [0.05, 0.052], t, dk(t, 0.85)); p.tube_m([0.0, -0.74, 0.0], [0.0, -0.82, 0.0], [0.036, 0.036], [0.036, 0.036], peau, peau, Mat::Human);
            p.rbox_m([-0.045, -0.9, -0.05, 0.045, -0.86, 0.13], APRON, Mat::Leather); p.bm([-0.04, -0.87, 0.04, 0.04, -0.84, 0.07], APRON, Mat::Leather); } // robe, chevilles nues, sandales
        2 => { p.tube([0.0, 0.0, 0.0], [0.0, -0.6, 0.0], [0.068, 0.07], [0.052, 0.054], pants, dk(pants, 0.85));
            for y in [-0.3, -0.4, -0.5] { p.tube_m([0.0, y, 0.0], [0.0, y - 0.02, 0.0], [0.058, 0.058], [0.056, 0.056], APRON, APRON, Mat::Leather); }
            let fur = [0.45, 0.35, 0.25]; p.tube_m([0.0, -0.56, 0.0], [0.0, -0.84, 0.0], [0.066, 0.066], [0.06, 0.06], fur, dk(fur, 0.85), Mat::Fur); p.rbox_m([-0.056, -0.9, -0.06, 0.056, -0.8, 0.14], dk(fur, 0.8), Mat::Fur); } // bottes fourrées
        3 => { p.tube([0.0, 0.0, 0.0], [0.0, -0.58, 0.0], [0.068, 0.07], [0.056, 0.058], pants, dk(pants, 0.85)); p.tube_m([0.0, -0.54, 0.0], [0.0, -0.62, 0.0], [0.062, 0.062], [0.062, 0.062], dk(pants, 1.2), dk(pants, 1.2), Mat::Cloth); // la toile retroussée
            if i % 3 == 0 { p.tube_m([0.0, -0.6, 0.0], [0.0, -0.84, 0.0], [0.04, 0.04], [0.034, 0.034], peau, peau, Mat::Human); p.rbox_m([-0.042, -0.9, -0.05, 0.042, -0.84, 0.13], peau, Mat::Human); } // pieds nus
            else { p.tube_m([0.0, -0.6, 0.0], [0.0, -0.82, 0.0], [0.04, 0.04], [0.036, 0.036], pants, pants, Mat::Cloth); soulier(p, [0.16, 0.12, 0.1]); } }
        _ => { p.tube([0.0, 0.0, 0.0], [0.0, -0.78, 0.0], [0.068, 0.07], [0.048, 0.05], pants, dk(pants, 0.85)); p.tube_m([0.0, -0.62, 0.0], [0.0, -0.66, 0.0], [0.054, 0.054], [0.052, 0.052], BELT, BELT, Mat::Leather); soulier(p, SHOE); }
    }
    let _ = mix;
}
fn soulier(p: &mut Pen, c: C) { p.tube_m([0.0, -0.76, 0.0], [0.0, -0.84, 0.0], [0.05, 0.05], [0.052, 0.052], c, c, Mat::Leather); p.rbox_m([-0.05, -0.9, -0.06, 0.05, -0.82, 0.14], c, Mat::Leather); }

/// Une tête (origine : la base du cou) : le visage sculpté, de petits yeux, la chevelure, la barbe, la coiffe de la région.
fn visage(p: &mut Pen, region: u8, k: usize) {
    let (peau, cheveux) = (PEAUX[region as usize][k % 3], CHEVEUX[region as usize][k % 3]);
    tete(p, dk(peau, 0.88), peau);
    for sx in [-1.0f64, 1.0] { let x = 0.04 * sx;
        p.bm([x - 0.022, 0.148, 0.086, x + 0.022, 0.176, 0.096], dk(peau, 0.8), Mat::Human);
        p.bm([x - 0.014, 0.154, 0.093, x + 0.014, 0.168, 0.099], EYEW, Mat::Plain); p.bm([x - 0.006 + 0.002 * sx, 0.154, 0.097, x + 0.007 + 0.002 * sx, 0.168, 0.102], IRIS, Mat::Plain);
        p.bm([x - 0.028, 0.18, 0.092, x + 0.026, 0.19, 0.104], dk(cheveux, 0.85), Mat::Hair); } // sourcils
    p.bm([-0.024, 0.066, 0.086, 0.024, 0.078, 0.097], LIP, Mat::Human);
    // les cheveux : le dessus du crâne, la nuque, les tempes (la ligne du front reste dégagée) ; longs pour les uns
    let longs = k / 3 == 1 || region == 2;
    p.column_m(&[(0.21, 0.086, 0.1), (0.26, 0.084, 0.1), (0.3, 0.068, 0.084), (0.33, 0.034, 0.044)], -0.004, cheveux, cheveux, 0.66, Mat::Hair);
    p.bm([-0.084, if longs { -0.1 } else { 0.08 }, -0.1, 0.084, 0.24, -0.02], cheveux, Mat::Hair);
    for sx in [-1.0f64, 1.0] { p.bm([sx * 0.083 - 0.01, 0.14, -0.08, sx * 0.083 + 0.01, 0.23, 0.05], cheveux, Mat::Hair); }
    let barbu = k == 1 || k == 4 || (region == 2 && k != 3);
    if barbu { let bas = if region == 2 { -0.06 } else { -0.01 };
        p.rbox_m([-0.066, bas, 0.02, 0.066, 0.1, 0.1], cheveux, Mat::Hair); p.bm([-0.036, 0.078, 0.092, 0.036, 0.094, 0.106], cheveux, Mat::Hair); // barbe, moustache
        if region == 2 { p.tube_m([0.0, -0.05, 0.08], [0.0, -0.14, 0.09], [0.026, 0.02], [0.018, 0.014], cheveux, dk(cheveux, 0.85), Mat::Hair); p.bm([-0.02, -0.13, 0.07, 0.02, -0.11, 0.11], [0.62, 0.57, 0.46], Mat::Metal); } } // la barbe tressée, sa bague
    match region {
        1 => { let tc = [[0.9, 0.88, 0.82], [0.2, 0.26, 0.48], [0.62, 0.24, 0.18]][k % 3];
            if k < 3 { p.column_m(&[(0.2, 0.094, 0.11), (0.26, 0.1, 0.116), (0.32, 0.094, 0.11), (0.37, 0.07, 0.084)], -0.004, dk(tc, 0.9), tc, 0.66, Mat::Cloth); p.bm([-0.09, 0.27, 0.1, 0.09, 0.29, 0.118], dk(tc, 0.8), Mat::Cloth); p.bm([0.06, 0.12, -0.12, 0.1, 0.27, -0.08], tc, Mat::Cloth); } // le chèche enroulé
            else { crate::humains::capuche(p, tc, dk(tc, 0.85), false); } } // le foulard sur la tête et la nuque
        2 => { for sx in [-1.0f64, 1.0] { p.tube_m([sx * 0.08, 0.16, -0.01], [sx * 0.085, -0.06, 0.02], [0.022, 0.022], [0.016, 0.016], cheveux, dk(cheveux, 0.85), Mat::Hair); } // les tresses
            if k % 3 == 0 { let fer = [0.5, 0.51, 0.54]; p.column_m(&[(0.2, 0.094, 0.108), (0.27, 0.092, 0.106), (0.32, 0.07, 0.082), (0.36, 0.03, 0.036)], -0.004, dk(fer, 0.8), fer, 0.66, Mat::Metal); p.bm([-0.01, 0.12, 0.1, 0.01, 0.24, 0.114], fer, Mat::Metal); } // le casque à nasal
            else if k % 3 == 1 { let fur = [0.4, 0.3, 0.2]; p.column_m(&[(0.2, 0.1, 0.116), (0.3, 0.1, 0.114), (0.36, 0.07, 0.08)], -0.004, dk(fur, 1.15), fur, 0.62, Mat::Fur); } } // le bonnet de fourrure
        3 => { if k % 2 == 0 { let cap = if k < 3 { [0.66, 0.16, 0.14] } else { [0.2, 0.26, 0.44] }; p.column_m(&[(0.2, 0.094, 0.11), (0.25, 0.094, 0.11)], -0.004, dk(cap, 0.8), dk(cap, 0.8), 0.66, Mat::Cloth); p.column_m(&[(0.25, 0.088, 0.104), (0.32, 0.074, 0.088), (0.36, 0.04, 0.05)], -0.004, cap, cap, 0.66, Mat::Cloth); } // le bonnet de laine à revers
            else { let straw = [0.8, 0.68, 0.42]; p.column_m(&[(0.25, 0.19, 0.19), (0.27, 0.19, 0.19)], 0.0, straw, straw, 0.62, Mat::Grain); p.column_m(&[(0.27, 0.09, 0.1), (0.34, 0.084, 0.094)], 0.0, straw, straw, 0.7, Mat::Grain); p.column_m(&[(0.27, 0.092, 0.102), (0.29, 0.092, 0.102)], 0.0, [0.5, 0.2, 0.16], [0.5, 0.2, 0.16], 0.7, Mat::Cloth); } } // le chapeau de paille
        _ => {}
    }
}

fn robe_maire(region: u8) -> (C, C) { match region { 1 => ([0.9, 0.88, 0.82], [0.74, 0.72, 0.66]), 2 => ([0.24, 0.3, 0.46], [0.17, 0.21, 0.33]), 3 => ([0.12, 0.16, 0.32], [0.08, 0.11, 0.23]), _ => ([0.56, 0.08, 0.1], [0.4, 0.05, 0.07]) } }
fn bord_maire(region: u8) -> C { match region { 1 => GOLD, 2 => [0.38, 0.28, 0.18], 3 => GOLD, _ => ERMINE } }

/// Le maire : une longue robe de couleur vive jusqu'aux chevilles, bordée (hermine, fourrure d'ours, galon d'or), une large
/// ceinture, et sur les épaules la chaîne d'office en or avec son grand médaillon.
fn maire_corps(p: &mut Pen, region: u8) {
    let (c, c2) = robe_maire(region); let bord = bord_maire(region); let peau = PEAUX[region as usize][0];
    p.column_m(&[(0.12, 0.2, 0.15), (0.5, 0.18, 0.13), (0.86, 0.158, 0.106), (1.0, 0.148, 0.098), (1.18, 0.16, 0.104), (1.34, 0.18, 0.108), (1.45, 0.182, 0.104), (1.52, 0.128, 0.082)], 0.0, c2, c, 0.72, Mat::Cloth);
    p.tube_m([0.0, 1.48, 0.0], [0.0, 1.58, 0.01], [0.045, 0.043], [0.042, 0.04], dk(peau, 0.9), peau, Mat::Human);
    for sx in [-1.0f64, 1.0] { p.blob_m([sx * 0.185, 1.42, 0.0], [0.064, 0.058, 0.08], c, c2, Mat::Cloth); }
    p.column_m(&[(0.1, 0.208, 0.156), (0.17, 0.204, 0.154)], 0.0, bord, bord, 0.72, Mat::Fur); // l'ourlet bordé
    p.bm([-0.03, 0.12, 0.118, 0.03, 1.42, 0.132], bord, Mat::Fur); // la bande du devant
    p.column_m(&[(1.36, 0.2, 0.126), (1.46, 0.2, 0.124), (1.54, 0.14, 0.096)], -0.004, bord, dk(bord, 0.92), 0.62, Mat::Fur); // le grand col
    p.column_m(&[(0.84, 0.166, 0.112), (0.94, 0.164, 0.11)], 0.0, if region == 1 { [0.2, 0.26, 0.48] } else { NOIR }, if region == 1 { [0.2, 0.26, 0.48] } else { NOIR }, 0.72, Mat::Leather);
    // la chaîne d'office : des maillons d'or d'une épaule à l'autre, qui descendent en V sur la poitrine, le médaillon au bout
    for k in 0..13 { let t = k as f64 / 12.0; let x = -0.15 + 0.3 * t; let y = 1.44 - 0.2 * (1.0 - (2.0 * t - 1.0).abs()); let z = 0.128 - 0.02 * (2.0 * t - 1.0).abs();
        p.bm([x - 0.018, y - 0.016, z, x + 0.018, y + 0.016, z + 0.016], if k % 2 == 0 { GOLD } else { GOLD2 }, Mat::Metal); }
    p.rbox_m([-0.05, 1.12, 0.12, 0.05, 1.23, 0.15], GOLD, Mat::Metal); p.bm([-0.024, 1.15, 0.148, 0.024, 1.2, 0.156], [0.62, 0.1, 0.12], Mat::Plain); // le médaillon, sa pierre
}

/// Le chapeau du maire (origine : la base du cou, comme la tête) : une haute silhouette qu'on voit de loin.
fn chapeau_maire(p: &mut Pen, region: u8) {
    match region {
        1 => { let (w, bleu) = ([0.94, 0.92, 0.86], [0.2, 0.26, 0.5]); // un grand turban blanc, un joyau et une plume
            p.column_m(&[(0.19, 0.11, 0.124), (0.26, 0.124, 0.136), (0.34, 0.12, 0.13), (0.42, 0.09, 0.1), (0.46, 0.05, 0.06)], -0.006, dk(w, 0.9), w, 0.62, Mat::Cloth);
            p.bm([-0.11, 0.3, 0.12, 0.11, 0.33, 0.134], bleu, Mat::Cloth); p.rbox_m([-0.03, 0.28, 0.122, 0.03, 0.35, 0.146], GOLD, Mat::Metal); p.bm([-0.014, 0.3, 0.144, 0.014, 0.33, 0.152], [0.2, 0.5, 0.7], Mat::Plain);
            p.tube_m([0.0, 0.34, 0.13], [0.03, 0.56, 0.08], [0.012, 0.03], [0.004, 0.02], bleu, [0.3, 0.6, 0.8], Mat::Fur); }
        2 => { let (fur, fur2) = ([0.36, 0.26, 0.17], [0.26, 0.18, 0.12]); // une haute toque de fourrure cerclée d'or
            p.column_m(&[(0.19, 0.11, 0.124), (0.3, 0.114, 0.126), (0.44, 0.1, 0.11), (0.5, 0.06, 0.07)], -0.004, fur2, fur, 0.6, Mat::Fur); p.column_m(&[(0.2, 0.116, 0.13), (0.24, 0.116, 0.13)], -0.004, GOLD, GOLD, 0.62, Mat::Metal); }
        3 => { // un tricorne noir galonné d'or, une plume blanche
            p.column_m(&[(0.24, 0.096, 0.11), (0.34, 0.088, 0.1), (0.37, 0.05, 0.06)], -0.006, NOIR, [0.12, 0.11, 0.12], 0.7, Mat::Cloth);
            for a in [0.0f64, 2.1, -2.1] { let (s, c) = (a.sin(), a.cos()); let (x, z) = (s * 0.16, c * 0.16); p.tube_m([x * 0.2, 0.25, z * 0.2], [x, 0.31, z], [0.1, 0.02], [0.04, 0.02], NOIR, [0.12, 0.11, 0.12], Mat::Cloth); p.tube_m([x * 0.98, 0.31, z * 0.98], [x * 1.02, 0.33, z * 1.02], [0.03, 0.012], [0.03, 0.012], GOLD, GOLD, Mat::Metal); }
            p.tube_m([0.06, 0.3, -0.04], [0.2, 0.42, -0.14], [0.02, 0.03], [0.006, 0.01], ERMINE, [0.8, 0.8, 0.78], Mat::Fur); }
        _ => { // un haut chapeau de feutre noir à large bande rouge et boucle d'or
            p.column_m(&[(0.22, 0.17, 0.17), (0.245, 0.17, 0.17)], -0.004, NOIR, NOIR, 0.62, Mat::Cloth);
            p.column_m(&[(0.245, 0.094, 0.104), (0.34, 0.1, 0.11), (0.48, 0.102, 0.112), (0.5, 0.09, 0.1)], -0.004, [0.1, 0.09, 0.09], [0.14, 0.12, 0.12], 0.7, Mat::Cloth);
            p.column_m(&[(0.26, 0.098, 0.108), (0.31, 0.099, 0.109)], -0.004, [0.56, 0.08, 0.1], [0.56, 0.08, 0.1], 0.7, Mat::Cloth); p.rbox_m([-0.03, 0.262, 0.1, 0.03, 0.31, 0.122], GOLD, Mat::Metal); }
    }
}
