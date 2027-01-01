//! Les ennemis humains, refaits en proportions d'adultes (refonte des personnages, janvier 2027) : le rôdeur décharné et
//! les brigands des camps (errant, archer, épéiste, cavalier, chef). Sculptés en volumes galbés comme les boss (la méthode
//! des dauphins), peints en petits pixels de leur matière (étoffe, cuir, chair, fer), des couleurs ternies et usées.
//! Ce qui les rendait enfantins : une tête et une capuche énormes, un buste et des membres élargis d'un tiers, des bras
//! attachés très loin du corps, de gros yeux blancs. Ici : tête ≈ 1/7 de la taille, carrure d'homme (bras à 21–22 cm du
//! centre), membres effilés, visages sculptés (arcade, nez, orbites dans l'ombre), capuches ajustées.
//! Les points d'attache restent ceux du gréement de `hostile::Horde::draws` : le buste part des hanches, la tête se pose
//! sur le cou, les bras pendent de l'épaule vers le bas, la jambe de la hanche au genou puis du genou au pied.
use crate::hostile::Mat;
use crate::mesher::VBuf;
use crate::sculpt::{dk, mix, Pen, C};

/// La taille du pixel peint : fine sur les visages, plus large sur le corps (le tampon des modèles a une limite de 256 Mo).
const PX: f64 = 0.034; const PX_TETE: f64 = 0.027;
// le rôdeur : chair grise et creusée, haillons d'un rouge éteint, cuir noirci, fer rouillé
const FL: C = [0.5, 0.45, 0.42]; const FL2: C = [0.37, 0.32, 0.3]; const FLB: C = [0.62, 0.57, 0.5];
const RAG: C = [0.34, 0.13, 0.12]; const RAG2: C = [0.23, 0.09, 0.08];
const LTH: C = [0.29, 0.2, 0.14]; const LTH2: C = [0.19, 0.13, 0.1]; const SOLE: C = [0.11, 0.08, 0.06];
const IRON: C = [0.4, 0.39, 0.4]; const IRON2: C = [0.29, 0.28, 0.3]; const RUST: C = [0.42, 0.26, 0.16];
const GLINT: C = [0.92, 0.72, 0.25]; const HOLLOW: C = [0.07, 0.05, 0.05];
// les brigands : peau hâlée, cuir de capuche, foulard
const SKIN: C = [0.7, 0.53, 0.42]; const SKIN2: C = [0.58, 0.42, 0.33]; const HAIR: C = [0.16, 0.11, 0.08];
const HOOD: C = [0.33, 0.23, 0.16]; const HOOD2: C = [0.24, 0.16, 0.11]; const MASK: C = [0.14, 0.13, 0.13];
const GOLD: C = [0.72, 0.56, 0.24]; const FURC: C = [0.33, 0.28, 0.23]; const FURC2: C = [0.24, 0.2, 0.16];

/// La tenue d'un brigand : veste, cape, symbole du clan, deux épaulières de fer ou une seule, bandoulière.
struct Tenue { t1: C, t2: C, c1: C, c2: C, sy: C, fer: bool, bande: bool, capuche: bool }
const ERRANT: Tenue = Tenue { t1: [0.27, 0.25, 0.23], t2: [0.19, 0.18, 0.17], c1: [0.4, 0.14, 0.13], c2: [0.28, 0.1, 0.09], sy: [0.76, 0.72, 0.64], fer: false, bande: true, capuche: true };
const ARCHER: Tenue = Tenue { t1: [0.27, 0.29, 0.2], t2: [0.19, 0.21, 0.14], c1: [0.22, 0.29, 0.17], c2: [0.15, 0.2, 0.11], sy: [0.7, 0.67, 0.55], fer: false, bande: true, capuche: true };
const EPEISTE: Tenue = Tenue { t1: [0.42, 0.43, 0.46], t2: [0.31, 0.32, 0.35], c1: [0.44, 0.12, 0.11], c2: [0.31, 0.08, 0.08], sy: [0.76, 0.72, 0.64], fer: true, bande: false, capuche: true };
const CAVALIER: Tenue = Tenue { t1: [0.39, 0.27, 0.17], t2: [0.28, 0.19, 0.12], c1: [0.4, 0.14, 0.13], c2: [0.28, 0.1, 0.09], sy: [0.76, 0.72, 0.64], fer: false, bande: true, capuche: true };
const CHEF: Tenue = Tenue { t1: [0.14, 0.12, 0.12], t2: [0.09, 0.08, 0.08], c1: [0.42, 0.06, 0.08], c2: [0.29, 0.04, 0.06], sy: GOLD, fer: true, bande: true, capuche: false };

/// Plus trapus (retour du joueur : trop fins, trop longs) : bustes et membres élargis, bustes un peu tassés, jambes 10 %
/// plus courtes ; la tête ne change pas. Le gréement (`hostile::Horde::draws`) suit : hanches, genoux, épaules.
pub const TASSE: f64 = 0.95; pub const JAMBE: f64 = 0.9;
fn trapu(nom: &str, v: &mut VBuf) {
    if nom.ends_with("Head") || nom.starts_with("briHelm") { return; }
    let (l, y) = if nom.ends_with("Thigh") || nom.ends_with("Shin") { (1.15, JAMBE) } else if nom.ends_with("Upper") || nom.ends_with("Fore") || nom == "fanArm" { (1.15, 1.0) } else { (1.15, TASSE) };
    crate::sculpt::deformer(v, |p| [p[0] * l, p[1] * y, p[2] * (l - 0.03)]);
}

pub fn parts() -> Vec<(&'static str, VBuf)> {
    let mut out: Vec<(&'static str, VBuf)> = Vec::new();
    let mut m = |n: &'static str, mat: Mat, f: &dyn Fn(&mut Pen)| { let mut v = VBuf::new(6000); { let mut p = Pen::new(&mut v, mat, if n.ends_with("Head") { PX_TETE } else { PX }); f(&mut p); } trapu(n, &mut v); out.push((n, v)); };

    // ================================================================================================ le rôdeur décharné
    // Un homme que la faim et la nuit ont creusé : buste étroit aux côtes saillantes, sangles croisées, une seule épaulière
    // de fer rouillé, des haillons rouges en lanières, une capuche qui tombe sur les yeux.
    m("rodTorso", Mat::Flesh, &|p| {
        p.column_m(&[(0.0, 0.135, 0.088), (0.12, 0.12, 0.078), (0.27, 0.125, 0.082), (0.41, 0.15, 0.09), (0.53, 0.162, 0.092), (0.6, 0.13, 0.08)], 0.0, FL2, FL, 0.7, Mat::Flesh);
        for (i, y) in [0.3, 0.35, 0.4, 0.45].iter().enumerate() { let w = 0.11 - i as f64 * 0.004; for sx in [-1.0f64, 1.0] { let (x0, x1) = if sx < 0.0 { (-w, -0.022) } else { (0.022, w) }; p.bm([x0, *y, 0.078, x1, y + 0.016, 0.094], FLB, Mat::Bone); } }
        p.bm([-0.012, 0.3, 0.085, 0.012, 0.52, 0.097], FL2, Mat::Flesh); // le sternum
        p.tube_m([0.0, 0.56, 0.0], [0.0, 0.66, 0.03], [0.042, 0.04], [0.038, 0.036], FL2, FL, Mat::Flesh); // le cou
        // deux sangles croisées, devant et derrière
        for k in 0..9 { let t = k as f64 / 8.0; let y = 0.56 - 0.5 * t; let z = 0.082 + 0.012 * (1.0 - (2.0 * t - 1.0).powi(2));
            let x = -0.13 + 0.26 * t; p.bm([x - 0.022, y - 0.02, z, x + 0.022, y + 0.02, z + 0.016], LTH, Mat::Leather);
            let x2 = 0.13 - 0.26 * t; p.bm([x2 - 0.02, y - 0.018, -z - 0.016, x2 + 0.02, y + 0.018, -z], LTH2, Mat::Leather); }
        p.bm([-0.016, 0.3, 0.098, 0.016, 0.33, 0.106], RUST, Mat::Metal);
        // la ceinture, sa boucle, une sacoche, une bourse
        p.column_m(&[(-0.02, 0.146, 0.098), (0.06, 0.142, 0.096)], 0.0, LTH2, LTH, 0.72, Mat::Leather);
        p.bm([-0.03, -0.01, 0.094, 0.03, 0.05, 0.106], RUST, Mat::Metal);
        p.rbox_m([-0.2, -0.12, -0.04, -0.13, 0.04, 0.08], LTH2, Mat::Leather); p.bm([-0.205, -0.0, -0.045, -0.125, 0.045, 0.085], LTH, Mat::Leather);
        p.rbox_m([0.12, -0.08, 0.03, 0.17, 0.0, 0.08], LTH2, Mat::Leather);
        // les haillons en lanières, devant et derrière, de longueurs inégales ; ils ne descendent pas sous le genou
        for (i, x) in [-0.12, -0.075, -0.03, 0.015, 0.06, 0.105].iter().enumerate() { let low = [-0.3, -0.38, -0.26, -0.36, -0.31, -0.24][i]; let (c, c2) = if i % 2 == 0 { (RAG, RAG2) } else { (RAG2, RAG) };
            p.bm([x - 0.022, low, 0.088, x + 0.022, 0.0, 0.104], c, Mat::Cloth); p.bm([x - 0.022, low + 0.05, -0.104, x + 0.022, 0.0, -0.088], c2, Mat::Cloth); }
        // un pan de cape déchiré dans le dos, depuis les épaules
        for (i, (x, low)) in [(-0.11, 0.12), (-0.06, 0.2), (-0.01, 0.06), (0.04, 0.16), (0.09, 0.1)].iter().enumerate() { p.bm([x - 0.028, *low, -0.108, x + 0.028, 0.6, -0.092], if i % 2 == 0 { RAG2 } else { RAG }, Mat::Cloth); }
        // une épaulière de fer rouillé à gauche (deux plaques, un rivet) ; à droite l'épaule nue, un chiffon noué
        p.rbox_m([0.11, 0.5, -0.085, 0.24, 0.6, 0.085], IRON, Mat::Metal); p.rbox_m([0.13, 0.44, -0.088, 0.255, 0.52, 0.088], IRON2, Mat::Metal);
        p.bm([0.17, 0.57, 0.082, 0.19, 0.59, 0.092], RUST, Mat::Metal); p.bm([0.14, 0.59, -0.04, 0.2, 0.605, 0.03], RUST, Mat::Metal);
        p.bm([-0.22, 0.47, -0.06, -0.15, 0.53, 0.06], RAG2, Mat::Cloth);
    });
    // La tête : un visage émacié, pommettes et arcade saillantes, des orbites dans l'ombre où luit un reflet jaune, sous une
    // capuche ajustée dont le bord tombe sur le front ; la pointe retombe dans le dos.
    m("rodHead", Mat::Flesh, &|p| {
        tete(p, FL2, FL);
        for sx in [-1.0f64, 1.0] { let x = 0.042 * sx; p.bm([x - 0.024, 0.145, 0.082, x + 0.024, 0.178, 0.1], HOLLOW, Mat::Plain); p.bm([x - 0.008, 0.155, 0.096, x + 0.006, 0.166, 0.102], GLINT, Mat::Plain);
            p.bm([sx * 0.06 - 0.016, 0.07, 0.07, sx * 0.06 + 0.016, 0.11, 0.09], dk(FL2, 0.8), Mat::Flesh); } // les joues creuses
        p.bm([-0.028, 0.052, 0.088, 0.028, 0.062, 0.098], HOLLOW, Mat::Plain); // la bouche, une fente
        capuche(p, RAG, RAG2, true);
    });
    m("rodUpper", Mat::Flesh, &|p| {
        p.blob([0.0, -0.01, 0.0], [0.045, 0.05, 0.045], FL, FL2); p.tube([0.0, -0.02, 0.0], [0.0, -0.32, 0.0], [0.04, 0.04], [0.032, 0.032], FL, FL2);
        p.tube_m([0.0, -0.1, 0.0], [0.0, -0.15, 0.0], [0.045, 0.045], [0.044, 0.044], RAG2, RAG2, Mat::Cloth); p.blob([0.0, -0.33, 0.0], [0.033, 0.03, 0.033], FL2, FL2);
    });
    m("rodFore", Mat::Flesh, &|p| {
        p.tube([0.0, 0.0, 0.0], [0.0, -0.29, 0.0], [0.032, 0.032], [0.026, 0.026], FL2, FL);
        p.tube_m([0.0, -0.06, 0.0], [0.0, -0.25, 0.0], [0.037, 0.037], [0.032, 0.032], LTH, LTH, Mat::Leather);
        for y in [-0.1, -0.17, -0.23] { p.tube_m([0.0, y, 0.0], [0.0, y - 0.018, 0.0], [0.04, 0.04], [0.036, 0.036], LTH2, LTH2, Mat::Leather); }
        main(p, FL, FL2, true);
    });
    m("rodThigh", Mat::Flesh, &|p| {
        p.tube([0.0, 0.0, 0.0], [0.0, -0.42, 0.0], [0.054, 0.056], [0.04, 0.042], FL, FL2);
        p.tube_m([0.0, -0.36, 0.0], [0.0, -0.45, 0.0], [0.048, 0.05], [0.046, 0.048], RAG, RAG2, Mat::Cloth); p.bm([0.01, -0.46, 0.04, 0.03, -0.38, 0.056], RAG2, Mat::Cloth);
    });
    m("rodShin", Mat::Flesh, &|p| { p.tube([0.0, 0.0, 0.0], [0.0, -0.2, 0.0], [0.04, 0.042], [0.036, 0.038], FL2, FL); botte(p, LTH, LTH2, 0.046); });

    // ===================================================================================================== les brigands
    for (n, t) in [("briTorso", &ERRANT), ("briTorsoArc", &ARCHER), ("briTorsoEpe", &EPEISTE), ("briTorsoCav", &CAVALIER), ("briTorsoChef", &CHEF)] {
        m(n, Mat::Cloth, &|p| {
            buste(p, t);
            match n {
                "briTorsoArc" => { p.bm([-0.15, 0.1, 0.106, 0.15, 0.14, 0.116], dk(t.t1, 0.8), Mat::Leather); } // le plastron de cuir de l'archer
                "briTorsoEpe" => { // les mailles sous un tabard rouge ceint d'un baudrier, la croix du clan
                    for y in [0.12, 0.19, 0.26, 0.33, 0.4, 0.47] { for sx in [-1.0f64, 1.0] { let (x0, x1) = if sx < 0.0 { (-0.17, -0.1) } else { (0.1, 0.17) }; p.bm([x0, y, -0.11, x1, y + 0.014, 0.11], dk(t.t1, 0.75), Mat::Metal); } }
                    p.bm([-0.1, -0.26, 0.1, 0.1, 0.56, 0.118], t.c1, Mat::Cloth); p.bm([-0.1, -0.26, 0.112, -0.085, 0.56, 0.12], t.c2, Mat::Cloth); p.bm([0.085, -0.26, 0.112, 0.1, 0.56, 0.12], t.c2, Mat::Cloth);
                    p.bm([-0.016, 0.22, 0.118, 0.016, 0.48, 0.124], t.sy, Mat::Cloth); p.bm([-0.07, 0.38, 0.118, 0.07, 0.41, 0.124], t.sy, Mat::Cloth);
                }
                "briTorsoCav" => { p.column_m(&[(0.52, 0.2, 0.125), (0.6, 0.175, 0.11)], 0.0, dk(t.t1, 1.15), dk(t.t1, 1.2), 0.7, Mat::Leather); } // le col de cuir du chevaucheur
                "briTorsoChef" => { // un col de fourrure, des pointes sur les épaulières, des chaînes et un crâne-trophée à la ceinture
                    p.column_m(&[(0.5, 0.21, 0.13), (0.58, 0.2, 0.125), (0.64, 0.14, 0.1)], 0.0, FURC2, FURC, 0.6, Mat::Fur);
                    for sx in [-1.0f64, 1.0] { for z in [-0.05, 0.04] { p.tube_m([0.2 * sx, 0.6, z], [0.23 * sx, 0.7, z], [0.016, 0.016], [0.004, 0.004], IRON, [0.6, 0.6, 0.62], Mat::Metal); } }
                    for k in 0..6 { let x = -0.13 + k as f64 * 0.05; p.bm([x, 0.03 - (k % 2) as f64 * 0.025, 0.1, x + 0.028, 0.055, 0.112], [0.5, 0.5, 0.52], Mat::Metal); }
                    p.rbox_m([-0.15, -0.14, 0.09, -0.09, -0.06, 0.14], FLB, Mat::Bone); for x in [-0.137, -0.11] { p.bm([x, -0.11, 0.138, x + 0.014, -0.096, 0.143], HOLLOW, Mat::Plain); }
                }
                _ => {}
            }
        });
    }
    // La tête d'un brigand : un homme hâlé, sourcils épais, regard sombre, un foulard noir sur le nez et la bouche, la capuche
    // de cuir ajustée (le chef va tête nue sous son heaume : ses cheveux).
    m("briHead", Mat::Flesh, &|p| {
        tete(p, SKIN2, SKIN);
        for sx in [-1.0f64, 1.0] { let x = 0.04 * sx;
            p.bm([x - 0.022, 0.15, 0.086, x + 0.022, 0.176, 0.098], dk(SKIN2, 0.75), Mat::Flesh); // l'orbite dans l'ombre de l'arcade
            p.bm([x - 0.013, 0.156, 0.095, x + 0.013, 0.168, 0.1], [0.66, 0.62, 0.56], Mat::Plain); p.bm([x - 0.006 + 0.002 * sx, 0.156, 0.098, x + 0.006 + 0.002 * sx, 0.168, 0.103], [0.12, 0.08, 0.06], Mat::Plain); // l'œil, petit
            p.bm([x - 0.028, 0.179, 0.094, x + 0.026, 0.192, 0.106], HAIR, Mat::Fur); } // les sourcils
        // le foulard sur le bas du visage, noué derrière la tête
        p.column_m(&[(0.02, 0.078, 0.092), (0.13, 0.086, 0.104)], 0.0, MASK, dk(MASK, 1.3), 0.66, Mat::Cloth); p.bm([-0.03, 0.04, -0.13, 0.03, 0.11, -0.095], MASK, Mat::Cloth); p.bm([-0.012, -0.02, -0.12, 0.012, 0.05, -0.105], MASK, Mat::Cloth);
        capuche(p, HOOD, HOOD2, false);
    });
    m("briUpper", Mat::Cloth, &|p| {
        p.blob([0.0, -0.01, 0.0], [0.05, 0.055, 0.05], ERRANT.t1, ERRANT.t2); p.tube([0.0, -0.02, 0.0], [0.0, -0.32, 0.0], [0.048, 0.048], [0.041, 0.041], ERRANT.t1, ERRANT.t2);
        p.tube_m([0.0, -0.06, 0.0], [0.0, -0.1, 0.0], [0.052, 0.052], [0.05, 0.05], LTH2, LTH2, Mat::Leather);
    });
    m("briFore", Mat::Cloth, &|p| {
        p.tube([0.0, 0.0, 0.0], [0.0, -0.29, 0.0], [0.041, 0.041], [0.034, 0.034], ERRANT.t2, ERRANT.t1);
        p.tube_m([0.0, -0.08, 0.0], [0.0, -0.28, 0.0], [0.046, 0.046], [0.04, 0.04], LTH, LTH2, Mat::Leather); // le brassard
        for y in [-0.12, -0.2] { p.tube_m([0.0, y, 0.0], [0.0, y - 0.016, 0.0], [0.049, 0.049], [0.046, 0.046], LTH2, LTH2, Mat::Leather); }
        main(p, SKIN, SKIN2, false);
    });
    m("briThigh", Mat::Cloth, &|p| {
        p.tube([0.0, 0.0, 0.0], [0.0, -0.42, 0.0], [0.066, 0.07], [0.05, 0.054], ERRANT.t2, dk(ERRANT.t2, 0.85));
        p.bm([0.02, -0.28, 0.045, 0.06, -0.2, 0.062], ERRANT.t1, Mat::Cloth); // une pièce cousue sur la cuisse
    });
    m("briShin", Mat::Cloth, &|p| { p.tube([0.0, 0.0, 0.0], [0.0, -0.16, 0.0], [0.05, 0.052], [0.046, 0.048], dk(ERRANT.t2, 0.85), ERRANT.t2); botte(p, LTH, LTH2, 0.054); });
    // Le chapel de fer de l'épéiste, sur la capuche : calotte ronde, large bord rabattu, une arête, des rivets.
    m("briHelm", Mat::Metal, &|p| {
        p.column_m(&[(0.2, 0.108, 0.122), (0.27, 0.104, 0.118), (0.33, 0.08, 0.094), (0.37, 0.04, 0.05)], -0.005, IRON2, IRON, 0.62, Mat::Metal);
        p.column_m(&[(0.19, 0.16, 0.172), (0.21, 0.155, 0.168)], -0.005, IRON2, IRON2, 0.62, Mat::Metal);
        p.bm([-0.01, 0.22, -0.125, 0.01, 0.375, 0.12], IRON, Mat::Metal);
        for (x, z) in [(-0.1, 0.0), (0.1, 0.0), (0.0, 0.112), (0.0, -0.122)] { p.bm([x - 0.008, 0.24, z - 0.008, x + 0.008, 0.256, z + 0.008], [0.2, 0.2, 0.22], Mat::Metal); }
    });
    // Le heaume fermé du chef : une fente noire pour les yeux, des trous de souffle, un bandeau d'or, deux cornes, un panache.
    m("briHelmChef", Mat::Metal, &|p| { let (k, k2) = ([0.28, 0.27, 0.29], [0.2, 0.19, 0.21]);
        p.column_m(&[(-0.03, 0.1, 0.112), (0.1, 0.104, 0.118), (0.22, 0.106, 0.12), (0.31, 0.092, 0.104), (0.36, 0.055, 0.066)], 0.005, k2, k, 0.7, Mat::Metal);
        p.bm([-0.08, 0.155, 0.112, 0.08, 0.172, 0.13], HOLLOW, Mat::Plain); p.bm([-0.012, 0.0, 0.115, 0.012, 0.155, 0.13], k, Mat::Metal);
        for (x, y) in [(-0.06, 0.05), (-0.06, 0.085), (0.04, 0.05), (0.04, 0.085)] { p.bm([x, y, 0.114, x + 0.018, y + 0.014, 0.126], HOLLOW, Mat::Plain); }
        p.column_m(&[(-0.04, 0.108, 0.12), (-0.015, 0.108, 0.12)], 0.005, GOLD, GOLD, 0.7, Mat::Metal);
        for sx in [-1.0f64, 1.0] { p.tube_m([sx * 0.1, 0.26, 0.0], [sx * 0.19, 0.33, 0.01], [0.03, 0.03], [0.022, 0.022], [0.78, 0.72, 0.6], [0.72, 0.66, 0.54], Mat::Bone);
            p.tube_m([sx * 0.19, 0.33, 0.01], [sx * 0.2, 0.46, 0.04], [0.022, 0.022], [0.006, 0.006], [0.72, 0.66, 0.54], [0.62, 0.56, 0.44], Mat::Bone); }
        for (z, h) in [(0.06, 0.48), (0.0, 0.52), (-0.06, 0.5), (-0.12, 0.45), (-0.17, 0.38)] { p.bm([-0.018, 0.34, z - 0.03, 0.018, h, z + 0.03], [0.5, 0.07, 0.07], Mat::Fur); }
    });
    // ====================================================================================================== le fantôme
    // Un spectre, plus un drap de dessin animé : un linceul gris-bleu en lambeaux qui s'effiloche sous la taille, une capuche
    // où se devine un visage de mort aux yeux qui luisent, de longues manches d'où sortent des mains décharnées.
    let (sh, sh2, sh3, os, lueur) = ([0.6, 0.66, 0.7], [0.42, 0.49, 0.55], [0.27, 0.32, 0.38], [0.76, 0.79, 0.78], [0.55, 0.95, 1.0]);
    m("fanTorso", Mat::Cloth, &|p| {
        p.column_m(&[(-0.62, 0.07, 0.05), (-0.4, 0.12, 0.085), (-0.18, 0.15, 0.1), (0.05, 0.14, 0.095), (0.3, 0.155, 0.1), (0.5, 0.175, 0.102), (0.6, 0.14, 0.085)], 0.0, sh3, sh, 0.7, Mat::Cloth);
        // les lambeaux qui pendent tout autour et s'effilochent vers le bas
        for k in 0..14 { let a = k as f64 / 14.0 * std::f64::consts::TAU; let (x, z) = (a.sin() * 0.14, a.cos() * 0.095); let low = -0.55 - 0.35 * ((k * 7 % 5) as f64 / 4.0); let top = -0.1 + 0.08 * ((k * 3 % 4) as f64 / 3.0);
            p.bm([x - 0.024, low, z - 0.012, x + 0.024, top, z + 0.012], if k % 3 == 0 { sh2 } else { sh3 }, Mat::Cloth); }
        p.column_m(&[(0.48, 0.2, 0.125), (0.56, 0.18, 0.115), (0.62, 0.12, 0.085)], -0.004, sh2, sh, 0.62, Mat::Cloth); // le capuchon rabattu sur les épaules
        p.bm([-0.1, 0.1, 0.096, 0.1, 0.13, 0.108], sh3, Mat::Cloth); // une corde nouée à la taille
        for y in [0.3, 0.36, 0.42] { p.bm([-0.07, y, 0.098, 0.07, y + 0.014, 0.104], dk(sh2, 0.8), Mat::Cloth); } // des côtes sous le linceul
        for (x, y, z, r) in [(-0.1, -0.98, 0.06, 0.016), (0.07, -1.06, -0.05, 0.013), (0.0, -1.16, 0.04, 0.011), (-0.05, -1.26, -0.03, 0.008)] { p.bm([x - r, y - r, z - r, x + r, y + r, z + r], lueur, Mat::Plain); } // des volutes
    });
    m("fanHead", Mat::Bone, &|p| {
        tete(p, dk(os, 0.8), os);
        for sx in [-1.0f64, 1.0] { let x = 0.04 * sx; p.bm([x - 0.024, 0.142, 0.08, x + 0.024, 0.18, 0.1], HOLLOW, Mat::Plain); p.bm([x - 0.01, 0.153, 0.097, x + 0.01, 0.167, 0.104], lueur, Mat::Plain);
            p.bm([sx * 0.058 - 0.016, 0.06, 0.07, sx * 0.058 + 0.016, 0.11, 0.09], dk(os, 0.6), Mat::Bone); }
        p.bm([-0.03, 0.04, 0.086, 0.03, 0.065, 0.098], HOLLOW, Mat::Plain);
        capuche(p, sh2, sh3, true);
    });
    // Une manche longue qui s'évase, d'où sort un avant-bras décharné et une main aux doigts crochus.
    m("fanArm", Mat::Cloth, &|p| {
        p.tube([0.0, 0.0, 0.0], [0.0, -0.42, 0.0], [0.045, 0.045], [0.075, 0.072], sh, sh2);
        for (x, l) in [(-0.05, 0.1), (0.0, 0.16), (0.05, 0.08)] { p.bm([x - 0.022, -0.42 - l, 0.04, x + 0.022, -0.38, 0.068], sh3, Mat::Cloth); p.bm([x - 0.022, -0.42 - l * 0.7, -0.068, x + 0.022, -0.38, -0.04], sh3, Mat::Cloth); }
        p.tube_m([0.0, -0.34, 0.0], [0.0, -0.58, 0.02], [0.022, 0.022], [0.018, 0.018], os, dk(os, 0.85), Mat::Bone);
        p.rbox_m([-0.026, -0.64, -0.01, 0.026, -0.57, 0.04], os, Mat::Bone);
        for i in 0..4 { let x = -0.024 + i as f64 * 0.016; p.tube_m([x, -0.63, 0.02], [x * 1.3, -0.72 + (i % 2) as f64 * 0.02, 0.05], [0.006, 0.006], [0.004, 0.004], os, dk(os, 0.8), Mat::Bone); }
    });
    out
}

/// Un crâne d'homme (origine : la base du cou) : mâchoire, pommettes, front, arcade sourcilière, nez. Face vers +z.
pub(crate) fn tete(p: &mut Pen, c2: C, c: C) {
    p.column_m(&[(0.0, 0.05, 0.06), (0.04, 0.066, 0.082), (0.1, 0.076, 0.092), (0.16, 0.08, 0.096), (0.22, 0.078, 0.094), (0.27, 0.062, 0.078), (0.3, 0.034, 0.046)], 0.004, c2, c, 0.66, Mat::Flesh);
    p.bm([-0.036, 0.0, 0.05, 0.036, 0.04, 0.086], c2, Mat::Flesh); // le menton
    p.bm([-0.07, 0.176, 0.084, 0.07, 0.196, 0.101], c2, Mat::Flesh); // l'arcade
    p.bm([-0.012, 0.1, 0.09, 0.012, 0.172, 0.112], c, Mat::Flesh); p.bm([-0.016, 0.098, 0.096, 0.016, 0.116, 0.114], c2, Mat::Flesh); // le nez
    for sx in [-1.0f64, 1.0] { p.bm([sx * 0.08 - 0.008, 0.12, -0.012, sx * 0.08 + 0.008, 0.16, 0.024], c2, Mat::Flesh); } // les oreilles
}

/// Une capuche ajustée sur la tête (origine : la base du cou) : calotte, joues, nuque, un bord épais qui tombe sur le front
/// et jette l'ombre sur les yeux ; `pointe` : la pointe qui retombe dans le dos.
pub(crate) fn capuche(p: &mut Pen, c: C, c2: C, pointe: bool) {
    // une enveloppe ronde décalée vers l'arrière : le visage en sort par-devant, la capuche l'encadre sur les côtés et dessus
    p.column_m(&[(-0.03, 0.098, 0.112), (0.06, 0.102, 0.122), (0.16, 0.104, 0.126), (0.24, 0.1, 0.122), (0.29, 0.086, 0.106), (0.325, 0.056, 0.074), (0.34, 0.024, 0.036)], -0.034, c2, c, 0.62, Mat::Cloth);
    p.column_m(&[(0.2, 0.086, 0.11), (0.26, 0.08, 0.104), (0.31, 0.06, 0.08)], 0.0, c, c, 0.62, Mat::Cloth); // le dessus, qui couvre le front
    p.bm([-0.084, 0.2, 0.078, 0.084, 0.222, 0.118], c2, Mat::Cloth); p.bm([-0.066, 0.188, 0.092, 0.066, 0.2, 0.108], HOLLOW, Mat::Plain); // le bord qui tombe sur le front, son ombre
    for sx in [-1.0f64, 1.0] { p.bm([sx * 0.08 - 0.012, 0.0, 0.05, sx * 0.08 + 0.012, 0.2, 0.094], c2, Mat::Cloth); } // les bords le long des joues
    for (x, low) in [(-0.09, -0.12), (-0.03, -0.1), (0.03, -0.13), (0.09, -0.1)] { p.bm([x - 0.03, low, -0.14, x + 0.03, -0.02, -0.08], c, Mat::Cloth); } // le pan sur la nuque
    if pointe { p.tube_m([0.0, 0.31, -0.08], [0.0, 0.25, -0.21], [0.034, 0.028], [0.012, 0.01], c, c2, Mat::Cloth); }
}

/// La main au bout de l'avant-bras, qui tient l'arme : un poing fermé, le pouce par-dessus ; `griffes` : longs doigts osseux.
fn main(p: &mut Pen, c: C, c2: C, griffes: bool) {
    p.rbox_m([-0.03, -0.37, -0.024, 0.03, -0.29, 0.04], c, Mat::Flesh);
    if griffes { for i in 0..3 { let x = -0.026 + i as f64 * 0.019; p.bm([x, -0.43 + i as f64 * 0.008, 0.0, x + 0.013, -0.36, 0.024], FLB, Mat::Bone); } }
    else { p.bm([-0.028, -0.385, 0.016, 0.028, -0.34, 0.048], c2, Mat::Flesh); }
    p.bm([0.024, -0.35, 0.02, 0.04, -0.31, 0.05], c2, Mat::Flesh); // le pouce
}

/// Le bas de la jambe chaussé d'une botte de cuir (depuis le genou) : tige, revers, sangles, pied qui pointe vers +z.
fn botte(p: &mut Pen, c: C, c2: C, r: f64) {
    p.tube_m([0.0, -0.14, 0.0], [0.0, -0.42, 0.0], [r + 0.004, r + 0.006], [r, r + 0.002], c, c2, Mat::Leather);
    p.tube_m([0.0, -0.12, 0.0], [0.0, -0.16, 0.0], [r + 0.012, r + 0.014], [r + 0.012, r + 0.014], c2, c2, Mat::Leather); // le revers
    for y in [-0.25, -0.34] { p.tube_m([0.0, y, 0.0], [0.0, y - 0.018, 0.0], [r + 0.008, r + 0.01], [r + 0.008, r + 0.01], c2, c2, Mat::Leather); }
    p.rbox_m([-r + 0.004, -0.48, -0.055, r - 0.004, -0.4, 0.13], c, Mat::Leather); p.bm([-r + 0.002, -0.49, -0.06, r - 0.002, -0.47, 0.138], SOLE, Mat::Leather);
}

/// Le buste d'un brigand (origine : les hanches) : veste ajustée, cou, foulard, ceinture et sacoches, pans de veste, cape au
/// symbole du clan dans le dos, épaulières, capuche en pèlerine sur les épaules.
fn buste(p: &mut Pen, t: &Tenue) {
    p.column_m(&[(0.0, 0.15, 0.098), (0.14, 0.142, 0.094), (0.29, 0.152, 0.1), (0.43, 0.172, 0.108), (0.54, 0.178, 0.104), (0.61, 0.14, 0.086)], 0.0, t.t2, t.t1, 0.72, Mat::Cloth);
    p.bm([-0.01, 0.06, 0.098, 0.01, 0.55, 0.112], dk(t.t2, 0.7), Mat::Cloth); for y in [0.2, 0.3, 0.4] { p.bm([-0.03, y, 0.104, 0.03, y + 0.014, 0.114], LTH2, Mat::Leather); } // la fente, les lacets
    p.tube_m([0.0, 0.56, 0.0], [0.0, 0.67, 0.02], [0.048, 0.046], [0.044, 0.042], SKIN2, SKIN, Mat::Flesh);
    p.column_m(&[(0.58, 0.1, 0.08), (0.65, 0.085, 0.072)], 0.005, t.c2, t.c1, 0.66, Mat::Cloth); // le foulard au cou
    if t.bande { for k in 0..9 { let tt = k as f64 / 8.0; let (x, y) = (-0.15 + 0.3 * tt, 0.57 - 0.5 * tt); let z = 0.1 + 0.012 * (1.0 - (2.0 * tt - 1.0).powi(2)); p.bm([x - 0.024, y - 0.022, z, x + 0.024, y + 0.022, z + 0.016], LTH, Mat::Leather); p.bm([x - 0.024, y - 0.022, -z - 0.016, x + 0.024, y + 0.022, -z], LTH2, Mat::Leather); } }
    // ceinture large et boucle, sacoche à droite, bourse et fourreau de dague à gauche
    p.column_m(&[(-0.02, 0.162, 0.108), (0.07, 0.158, 0.106)], 0.0, LTH2, LTH, 0.72, Mat::Leather); p.bm([-0.032, -0.012, 0.104, 0.032, 0.062, 0.118], IRON2, Mat::Metal);
    p.rbox_m([0.11, -0.14, 0.02, 0.2, 0.04, 0.11], LTH2, Mat::Leather); p.bm([0.105, 0.0, 0.015, 0.205, 0.05, 0.115], LTH, Mat::Leather);
    p.rbox_m([-0.19, -0.1, 0.03, -0.13, -0.0, 0.09], LTH2, Mat::Leather); p.bm([-0.17, -0.3, -0.07, -0.14, 0.0, -0.03], LTH2, Mat::Leather);
    // pans de veste effrangés (ils s'arrêtent à mi-cuisse)
    for (i, x) in [-0.13, -0.07, -0.01, 0.05, 0.11].iter().enumerate() { let low = [-0.24, -0.19, -0.27, -0.21, -0.25][i]; let c = if i % 3 == 1 { t.c2 } else { t.t2 };
        p.bm([x - 0.028, low, 0.094, x + 0.028, 0.0, 0.108], c, Mat::Cloth); p.bm([x - 0.028, low + 0.03, -0.108, x + 0.028, 0.0, -0.094], t.t2, Mat::Cloth); }
    // la cape dans le dos, le bas en lambeaux, le symbole du clan (une croix claire)
    p.bm([-0.15, 0.0, -0.13, 0.15, 0.6, -0.112], t.c1, Mat::Cloth);
    for (x, low) in [(-0.12, -0.3), (-0.06, -0.2), (0.0, -0.34), (0.06, -0.22), (0.12, -0.28)] { p.bm([x - 0.03, low, -0.132, x + 0.03, 0.02, -0.114], if low < -0.26 { t.c2 } else { t.c1 }, Mat::Cloth); }
    for k in 0..7 { let tt = k as f64 / 6.0; let (x, y) = (-0.08 + 0.16 * tt, 0.5 - 0.24 * tt); for xx in [x, -x] { p.bm([xx - 0.018, y - 0.018, -0.138, xx + 0.018, y + 0.018, -0.128], t.sy, Mat::Cloth); } }
    // les épaulières : fer cabossé à gauche (ou des deux côtés), cuir épais sinon
    for sx in [1.0f64, -1.0] { let (x0, x1) = if sx > 0.0 { (0.12, 0.25) } else { (-0.25, -0.12) };
        if sx > 0.0 || t.fer { p.rbox_m([x0, 0.5, -0.09, x1, 0.6, 0.09], IRON, Mat::Metal); p.rbox_m([x0 + 0.012 * sx, 0.44, -0.092, x1 + 0.012 * sx, 0.515, 0.092], IRON2, Mat::Metal);
            p.bm([(x0 + x1) * 0.5 - 0.01, 0.57, 0.086, (x0 + x1) * 0.5 + 0.01, 0.59, 0.096], [0.2, 0.2, 0.22], Mat::Metal); }
        else { p.rbox_m([x0, 0.49, -0.085, x1, 0.58, 0.085], LTH, Mat::Leather); p.bm([x0 - 0.004, 0.46, -0.088, x1 + 0.004, 0.5, 0.088], LTH2, Mat::Leather); } }
    // la capuche rabattue forme une pèlerine sur le haut des épaules
    if t.capuche { p.column_m(&[(0.52, 0.19, 0.122), (0.58, 0.17, 0.112), (0.63, 0.12, 0.09)], -0.004, HOOD2, HOOD, 0.62, Mat::Cloth);
        for (x, low) in [(-0.15, 0.46), (-0.07, 0.48), (0.0, 0.45), (0.07, 0.49), (0.15, 0.46)] { p.bm([x - 0.03, low, -0.13, x + 0.03, 0.54, 0.124], HOOD2, Mat::Cloth); } }
    let _ = mix;
}
