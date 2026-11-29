//! Les personnages de la campagne, sculptés en volumes galbés comme les boss : Eldran, l'érudit ; les Aethériens de la
//! vision (et Vaelkar), figures de lumière ; l'Écho du Néant, qui garde le cœur de la première ruine.
//! Ce qui luit (la lampe d'Éther d'Eldran, les runes et le halo des Aethériens, les fissures et les yeux de l'Écho) est
//! émissif. Chaque pièce est modelée autour de son point d'attache ; on les pose dans `Session::camp_draws` (Eldran, la
//! vision) et dans `hostile` (l'Écho du Néant, qui se bat).
use crate::hostile::Mat;
use crate::mesher::{bx, kind::EMIT, VBuf};
use crate::sculpt::{dk, mix, Pen, C};

/// Une boîte qui luit (couleurs jusqu'à 2 : plus fort que blanc).
fn glow(q: &mut VBuf, a: [f64; 6], c: C) { bx(q, a[0], a[1], a[2], a[3], a[4], a[5], c[0], c[1], c[2], 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0); }

pub fn parts() -> Vec<(&'static str, VBuf)> {
    let mut out: Vec<(&'static str, VBuf)> = Vec::new();
    let mut m = |n: &'static str, mat: Mat, pix: f64, f: &dyn Fn(&mut Pen)| { let mut v = VBuf::new(4000); { let mut p = Pen::new(&mut v, mat, pix); f(&mut p); } out.push((n, v)); };
    const PLAIN: Mat = Mat::Plain;

    // ---- Eldran, l'érudit : un vieil homme en longue robe d'étude bleu nuit, besace de parchemins en bandoulière, ceinture de
    // cuir, bottes ; barbe blanche, sourcils broussailleux, chapeau de feutre à large bord ; un bâton où pend une lampe d'Éther.
    let (coat, coat2, leather, boot, skin, skin2, beard, felt) = ([0.2, 0.25, 0.4], [0.13, 0.16, 0.28], [0.42, 0.27, 0.13], [0.16, 0.11, 0.08], [0.86, 0.66, 0.52], [0.72, 0.52, 0.4], [0.78, 0.77, 0.74], [0.24, 0.2, 0.17]);
    // le corps, pieds au sol : bottes, manteau qui s'évase, ceinture, besace, col ; la tête se pose à 1,48, les bras à 1,38
    m("eldBody", Mat::Cloth, 0.03, &|p| {
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.11 - 0.07, 0.0, -0.08, sx * 0.11 + 0.07, 0.2, 0.12], boot, Mat::Leather); p.bm([sx * 0.11 - 0.065, 0.2, -0.06, sx * 0.11 + 0.065, 0.42, 0.07], [0.3, 0.27, 0.24], PLAIN); }
        p.column_m(&[(0.16, 0.3, 0.24), (0.6, 0.25, 0.19), (0.95, 0.22, 0.16), (1.25, 0.24, 0.16), (1.4, 0.2, 0.14)], 0.0, coat2, coat, 0.75, Mat::Cloth);
        p.bm([-0.012, 0.18, 0.17, 0.012, 1.2, 0.2], coat2, PLAIN); // la fente du manteau
        for y in [0.55, 0.75, 0.95, 1.12] { p.bm([0.03, y, 0.165, 0.06, y + 0.03, 0.18], [0.7, 0.6, 0.35], PLAIN); } // les boutons
        p.bm([-0.235, 0.88, -0.17, 0.235, 0.95, 0.175], leather, Mat::Leather); p.bm([-0.04, 0.87, 0.172, 0.04, 0.96, 0.18], [0.75, 0.65, 0.35], PLAIN); // ceinture, boucle
        for k in 0..9 { let t = k as f64 / 8.0; let (x, y) = (-0.2 + 0.4 * t, 1.36 - 0.42 * t); p.bm([x - 0.03, y - 0.03, 0.16, x + 0.03, y + 0.03, 0.19], leather, Mat::Leather); } // la bandoulière
        p.rbox_m([0.16, 0.78, -0.08, 0.32, 1.0, 0.12], leather, Mat::Leather); p.bm([0.155, 0.92, -0.085, 0.325, 1.01, 0.125], dk(leather, 0.8), Mat::Leather); // la besace et son rabat
        p.column_m(&[(1.36, 0.2, 0.15), (1.48, 0.16, 0.13)], 0.0, coat2, coat, 0.7, Mat::Cloth); // le col relevé
        p.bm([-0.02, 0.5, 0.18, 0.12, 0.62, 0.19], [0.88, 0.84, 0.7], PLAIN); // une carte qui dépasse de la poche
    });
    m("eldHead", Mat::Skin, 0.025, &|p| {
        p.column_m(&[(0.0, 0.07, 0.07), (0.08, 0.11, 0.11), (0.22, 0.12, 0.12), (0.32, 0.1, 0.1)], 0.0, skin2, skin, 0.7, Mat::Skin);
        p.bm([-0.02, 0.13, 0.11, 0.02, 0.19, 0.15], skin2, PLAIN); // le nez
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.045 - 0.016, 0.19, 0.105, sx * 0.045 + 0.016, 0.21, 0.12], [0.12, 0.1, 0.08], PLAIN); p.bm([sx * 0.045 - 0.03, 0.215, 0.1, sx * 0.045 + 0.03, 0.235, 0.125], beard, Mat::Hair); }
        p.blob_m([0.0, 0.06, 0.07], [0.1, 0.11, 0.07], beard, dk(beard, 0.85), Mat::Hair); p.bm([-0.05, 0.11, 0.115, 0.05, 0.13, 0.135], beard, Mat::Hair); // barbe, moustache
        p.blob_m([0.0, 0.24, -0.02], [0.115, 0.08, 0.11], beard, beard, Mat::Hair); // les cheveux sous le chapeau
        p.column_m(&[(0.27, 0.27, 0.27), (0.3, 0.27, 0.27)], 0.0, felt, felt, 0.72, Mat::Cloth); p.column_m(&[(0.3, 0.12, 0.12), (0.44, 0.1, 0.1)], 0.0, felt, dk(felt, 1.2), 0.7, Mat::Cloth); // le bord, la calotte
        p.bm([-0.121, 0.3, -0.121, 0.121, 0.33, 0.121], [0.5, 0.3, 0.16], PLAIN); // le ruban
    });
    m("eldArm", Mat::Cloth, 0.03, &|p| {
        p.tube_m([0.0, 0.0, 0.0], [0.0, -0.56, 0.02], [0.075, 0.075], [0.065, 0.065], coat, coat2, Mat::Cloth); p.bm([-0.07, -0.58, -0.05, 0.07, -0.52, 0.09], coat2, Mat::Cloth);
        p.blob_m([0.0, -0.64, 0.03], [0.045, 0.06, 0.04], skin, skin2, Mat::Skin);
    });
    // le bâton : tenu à la main (origine), il monte d'un mètre et redescend de soixante centimètres ; la lanterne pend en haut
    m("eldStaff", Mat::Grain, 0.03, &|p| {
        p.tube_m([0.0, -0.62, 0.0], [0.0, 1.05, 0.0], [0.028, 0.028], [0.024, 0.024], [0.4, 0.28, 0.16], [0.34, 0.23, 0.13], Mat::Grain);
        p.tube_m([0.0, 1.0, 0.0], [0.0, 1.0, 0.18], [0.018, 0.018], [0.016, 0.016], [0.34, 0.23, 0.13], [0.34, 0.23, 0.13], Mat::Grain);
        p.bm([-0.07, 0.72, 0.11, 0.07, 0.74, 0.25], [0.2, 0.2, 0.22], Mat::Metal); p.bm([-0.07, 0.94, 0.11, 0.07, 0.96, 0.25], [0.2, 0.2, 0.22], Mat::Metal);
        for (x, z) in [(-0.06, 0.12), (0.05, 0.12), (-0.06, 0.23), (0.05, 0.23)] { p.bm([x, 0.74, z, x + 0.012, 0.94, z + 0.012], [0.2, 0.2, 0.22], Mat::Metal); }
        glow(p.q, [-0.045, 0.76, 0.135, 0.045, 0.9, 0.225], [0.7, 1.5, 2.0]); // la lampe d'Éther, bleue
    });

    // ---- Un Aethérien d'autrefois, dans la vision du prisme : une haute figure de lumière, sans pieds, dans une robe à capuche qui finit en volutes ; un
    // masque d'or aux yeux de feu ; des bandes de runes qui luisent ; un halo au-dessus de la tête ; de larges manches.
    let (robe, robe2, gold, rune, eye) = ([0.82, 0.88, 0.86], [0.55, 0.72, 0.78], [0.95, 0.78, 0.38], [0.9, 1.7, 1.8], [2.0, 1.6, 0.7]);
    m("spiBody", PLAIN, 0.03, &|p| {
        p.column_m(&[(-0.2, 0.08, 0.08), (0.1, 0.3, 0.26), (0.6, 0.28, 0.22), (1.1, 0.24, 0.17), (1.5, 0.27, 0.18), (1.62, 0.2, 0.15)], 0.0, robe2, robe, 0.75, Mat::Cloth);
        for (i, y) in [0.25, 0.7, 1.15].iter().enumerate() { let r = [0.29, 0.25, 0.22][i]; glow(p.q, [-r, *y, r * 0.78, r, y + 0.035, r * 0.82], rune); glow(p.q, [-r, *y, -r * 0.82, r, y + 0.035, -r * 0.78], rune); }
        for k in 0..5 { let y = 0.36 + k as f64 * 0.17; glow(p.q, [-0.02, y, 0.2, 0.02, y + 0.09, 0.225], rune); } // une ligne de runes sur le devant
        // les volutes : des lambeaux de lumière qui flottent sous la robe
        for (x, y, z, s) in [(-0.12, -0.32, 0.05, 0.05), (0.1, -0.45, -0.06, 0.04), (0.0, -0.62, 0.08, 0.03), (-0.07, -0.78, -0.04, 0.022), (0.08, -0.9, 0.02, 0.016)] { glow(p.q, [x - s, y - s, z - s, x + s, y + s, z + s], [0.7, 1.4, 1.5]); }
        p.column_m(&[(1.5, 0.22, 0.2), (1.78, 0.2, 0.19), (2.0, 0.12, 0.13), (2.08, 0.02, 0.04)], -0.03, robe2, robe, 0.7, Mat::Cloth); // la capuche
    });
    m("spiHead", PLAIN, 0.025, &|p| {
        p.bm([-0.13, 0.0, -0.08, 0.13, 0.3, 0.1], [0.06, 0.08, 0.1], PLAIN); // l'ombre sous la capuche
        p.rbox_m([-0.11, 0.02, 0.08, 0.11, 0.28, 0.13], gold, Mat::Metal); p.bm([-0.02, 0.06, 0.13, 0.02, 0.2, 0.15], dk(gold, 0.8), Mat::Metal); // le masque, son arête
        for sx in [-1.0f64, 1.0] { glow(p.q, [sx * 0.05 - 0.028, 0.16, 0.128, sx * 0.05 + 0.028, 0.19, 0.142], eye); }
        // le halo : un anneau de lumière au-dessus de la capuche
        for k in 0..16 { let a = k as f64 * std::f64::consts::TAU / 16.0; let (c, s) = (a.cos(), a.sin()); glow(p.q, [c * 0.24 - 0.035, 0.52, s * 0.24 - 0.035, c * 0.24 + 0.035, 0.55, s * 0.24 + 0.035], [2.0, 1.7, 0.9]); }
    });
    m("spiArm", PLAIN, 0.03, &|p| {
        p.tube_m([0.0, 0.0, 0.0], [0.0, -0.5, 0.04], [0.08, 0.08], [0.15, 0.13], robe, robe2, Mat::Cloth); glow(p.q, [-0.15, -0.5, -0.12, 0.15, -0.47, 0.17], rune);
        glow(p.q, [-0.035, -0.6, -0.01, 0.035, -0.52, 0.07], [1.6, 1.5, 1.2]); // la main, de lumière
    });

    // ---- L'Écho du Néant : un colosse de fumée noire, voûté, aux longs bras griffus ; des fissures violettes
    // courent sur son corps ; deux cornes ; des yeux de braise violette ; des éclats d'ombre tournoient autour de lui.
    let (smoke, smoke2, crack, horn) = ([0.06, 0.05, 0.09], [0.13, 0.1, 0.17], [1.4, 0.5, 1.9], [0.2, 0.17, 0.22]);
    m("ombTorso", Mat::Skin, 0.04, &|p| {
        p.blob_m([0.0, 0.25, 0.0], [0.42, 0.42, 0.32], smoke2, smoke, Mat::Skin); p.blob_m([0.0, 0.65, -0.04], [0.52, 0.32, 0.36], smoke2, smoke, Mat::Skin); p.blob_m([0.0, -0.15, 0.0], [0.3, 0.25, 0.25], smoke, smoke2, Mat::Skin);
        for (x, y, z, w, h) in [(-0.12, 0.1, 0.3, 0.03, 0.5), (0.15, 0.3, 0.28, 0.025, 0.4), (0.02, 0.5, 0.33, 0.25, 0.03), (-0.3, 0.6, 0.25, 0.12, 0.025), (0.25, 0.7, 0.25, 0.1, 0.03), (0.0, -0.05, 0.25, 0.02, 0.25)] { glow(p.q, [x - w * 0.5, y - h * 0.5, z, x + w * 0.5, y + h * 0.5, z + 0.04], crack); }
        glow(p.q, [-0.08, 0.38, 0.3, 0.08, 0.54, 0.36], [1.9, 0.8, 2.0]); // le cœur de l'Écho
        for (x, y, z) in [(-0.35, 0.9, -0.2), (0.38, 0.85, -0.15), (0.0, 0.95, -0.3), (-0.2, 0.2, -0.3), (0.3, 0.3, -0.25)] { p.blob_m([x, y, z], [0.14, 0.18, 0.14], smoke2, smoke, Mat::Skin); } // les volutes du dos
    });
    m("ombHead", Mat::Skin, 0.035, &|p| {
        p.blob_m([0.0, 0.16, 0.04], [0.2, 0.2, 0.22], smoke2, smoke, Mat::Skin); p.bm([-0.14, 0.02, 0.18, 0.14, 0.1, 0.26], smoke, PLAIN); // la mâchoire
        for sx in [-1.0f64, 1.0] { glow(p.q, [sx * 0.08 - 0.045, 0.17, 0.22, sx * 0.08 + 0.045, 0.22, 0.27], [2.0, 0.7, 2.0]); // les yeux
            p.tube_m([sx * 0.14, 0.28, 0.0], [sx * 0.34, 0.5, -0.12], [0.06, 0.06], [0.03, 0.03], horn, horn, Mat::Bone); p.tube_m([sx * 0.34, 0.5, -0.12], [sx * 0.36, 0.72, -0.3], [0.03, 0.03], [0.006, 0.006], horn, mix(horn, [0.5, 0.3, 0.6], 0.5), Mat::Bone); }
        for x in [-0.08, -0.03, 0.03, 0.08] { glow(p.q, [x - 0.012, 0.06, 0.255, x + 0.012, 0.1, 0.27], crack); } // des crocs de lumière
    });
    m("ombArm", Mat::Skin, 0.04, &|p| {
        p.tube_m([0.0, 0.0, 0.0], [0.0, -0.75, 0.1], [0.15, 0.15], [0.11, 0.11], smoke2, smoke, Mat::Skin); p.tube_m([0.0, -0.75, 0.1], [0.0, -1.35, 0.25], [0.11, 0.11], [0.09, 0.09], smoke, smoke2, Mat::Skin);
        glow(p.q, [-0.02, -0.7, 0.18, 0.02, -0.3, 0.21], crack);
        for k in 0..4 { let x = -0.09 + k as f64 * 0.06; p.tube_m([x, -1.35, 0.25], [x * 1.3, -1.62, 0.42], [0.025, 0.025], [0.006, 0.006], horn, [0.4, 0.25, 0.5], Mat::Bone); } // les griffes
    });
    m("ombLeg", Mat::Skin, 0.04, &|p| {
        p.tube_m([0.0, 0.0, 0.0], [0.0, -0.5, 0.05], [0.14, 0.14], [0.1, 0.1], smoke2, smoke, Mat::Skin); p.tube_m([0.0, -0.5, 0.05], [0.0, -0.92, -0.02], [0.1, 0.1], [0.05, 0.05], smoke, [0.03, 0.02, 0.05], Mat::Skin);
        for (x, y, z, s) in [(0.05, -0.95, 0.05, 0.05), (-0.06, -0.98, -0.04, 0.04), (0.0, -1.02, 0.08, 0.03)] { p.blob_m([x, y, z], [s * 2.0, s, s * 2.0], smoke, [0.02, 0.01, 0.03], Mat::Skin); } // la fumée au sol
    });
    m("ombWisp", PLAIN, 0.04, &|p| { glow(p.q, [-0.05, -0.08, -0.05, 0.05, 0.08, 0.05], crack); p.bm([-0.08, -0.04, -0.08, 0.08, 0.04, 0.08], smoke, PLAIN); });
    out
}
