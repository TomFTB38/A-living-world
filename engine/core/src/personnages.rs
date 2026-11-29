//! Les personnages de la campagne, sculptés en volumes galbés comme les boss : Eldran, l'érudit ; Nayra, la gardienne des
//! mémoires ; les Aethériens de la vision (et Vaelkar), figures de lumière ; l'Écho du Néant, qui garde le cœur de la
//! première ruine ; le Colosse de grès, gardien du premier sceau.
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

    // ---- Nayra, la gardienne des mémoires : une prêtresse du désert, grande et droite. Longue robe de lin écru sous un manteau
    // indigo, ceinture tissée d'or et de rouge, sandales ; un voile indigo qui encadre le visage et tombe sur les épaules, un
    // bandeau d'or au front ; des bracelets d'or ; un bâton de prêtresse surmonté d'un croissant d'or où luit un éclat d'Éther.
    let (linen, linen2, indigo, indigo2, ngold, ngold2, nskin, nskin2, red) = ([0.9, 0.84, 0.7], [0.76, 0.69, 0.55], [0.16, 0.2, 0.46], [0.1, 0.12, 0.3], [0.95, 0.76, 0.3], [0.7, 0.5, 0.18], [0.62, 0.43, 0.3], [0.5, 0.33, 0.23], [0.62, 0.16, 0.12]);
    m("nayBody", Mat::Cloth, 0.03, &|p| {
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.1 - 0.06, 0.0, -0.07, sx * 0.1 + 0.06, 0.04, 0.12], [0.45, 0.3, 0.17], Mat::Leather); p.bm([sx * 0.1 - 0.045, 0.04, -0.04, sx * 0.1 + 0.045, 0.12, 0.08], nskin2, Mat::Skin); }
        p.column_m(&[(0.08, 0.27, 0.22), (0.5, 0.22, 0.17), (0.9, 0.18, 0.14), (1.2, 0.2, 0.14), (1.4, 0.17, 0.12)], 0.0, linen2, linen, 0.75, Mat::Cloth);
        // le manteau indigo, ouvert devant, qui tombe des épaules jusqu'aux chevilles
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.06, 0.12, 0.12, sx * 0.24, 1.4, 0.19], indigo, Mat::Cloth); p.bm([sx * 0.2, 0.12, -0.2, sx * 0.26, 1.4, 0.17], indigo2, Mat::Cloth); }
        p.bm([-0.26, 0.12, -0.22, 0.26, 1.4, -0.16], indigo2, Mat::Cloth);
        for k in 0..6 { let y = 0.2 + k as f64 * 0.2; p.bm([-0.25, y, 0.185, -0.07, y + 0.02, 0.2], ngold, PLAIN); p.bm([0.07, y, 0.185, 0.25, y + 0.02, 0.2], ngold, PLAIN); } // les bordures brodées
        p.bm([-0.2, 0.86, -0.16, 0.2, 0.96, 0.17], red, Mat::Cloth); for x in [-0.15, -0.05, 0.05, 0.15] { p.bm([x - 0.02, 0.87, 0.165, x + 0.02, 0.95, 0.175], ngold, PLAIN); } // la ceinture tissée
        p.bm([-0.04, 0.6, 0.17, 0.04, 0.88, 0.18], red, Mat::Cloth); p.bm([-0.03, 0.58, 0.175, 0.03, 0.62, 0.185], ngold, PLAIN); // le pan de ceinture
        p.column_m(&[(1.36, 0.19, 0.14), (1.47, 0.12, 0.1)], 0.0, indigo2, indigo, 0.7, Mat::Cloth); // les épaules du voile
        for k in 0..7 { let a = -1.0 + k as f64 * 0.33; p.blob_m([a.sin() * 0.13, 1.33 - 0.04 * (k as f64 - 3.0).abs(), a.cos() * 0.11 + 0.02], [0.02, 0.02, 0.012], ngold, ngold2, PLAIN); } // le collier
    });
    m("nayHead", Mat::Skin, 0.022, &|p| {
        p.column_m(&[(0.0, 0.06, 0.06), (0.08, 0.1, 0.1), (0.22, 0.105, 0.105), (0.31, 0.09, 0.09)], 0.0, nskin2, nskin, 0.7, Mat::Skin);
        p.bm([-0.015, 0.13, 0.1, 0.015, 0.18, 0.13], nskin2, PLAIN);
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.04 - 0.017, 0.185, 0.097, sx * 0.04 + 0.017, 0.2, 0.108], [0.08, 0.06, 0.05], PLAIN); p.bm([sx * 0.04 - 0.022, 0.2, 0.095, sx * 0.04 + 0.022, 0.207, 0.106], [0.1, 0.07, 0.15], PLAIN); } // les yeux soulignés de khôl
        p.bm([-0.025, 0.1, 0.098, 0.025, 0.112, 0.11], [0.5, 0.22, 0.18], PLAIN); // la bouche
        // le voile indigo : il couvre la tête et tombe en deux pans sur les épaules ; le bandeau d'or et son éclat
        p.blob_m([0.0, 0.22, -0.02], [0.125, 0.14, 0.125], indigo, indigo2, Mat::Cloth);
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.1 - 0.03, -0.12, -0.08, sx * 0.1 + 0.03, 0.26, 0.09], indigo2, Mat::Cloth); }
        p.bm([-0.11, 0.24, 0.07, 0.11, 0.26, 0.115], ngold, PLAIN); glow(p.q, [-0.018, 0.232, 0.112, 0.018, 0.268, 0.124], [0.8, 1.6, 2.0]);
    });
    m("nayArm", Mat::Cloth, 0.028, &|p| {
        p.tube_m([0.0, 0.0, 0.0], [0.0, -0.55, 0.02], [0.07, 0.07], [0.075, 0.075], indigo, indigo2, Mat::Cloth); p.bm([-0.075, -0.56, -0.06, 0.075, -0.5, 0.09], ngold, PLAIN);
        p.bm([-0.04, -0.6, -0.03, 0.04, -0.57, 0.05], ngold, PLAIN); p.blob_m([0.0, -0.64, 0.03], [0.04, 0.055, 0.035], nskin, nskin2, Mat::Skin); // les bracelets, la main
    });
    // le bâton de prêtresse : bois sombre bagué d'or, un croissant d'or au sommet, l'éclat d'Éther au creux du croissant
    m("nayStaff", Mat::Grain, 0.03, &|p| {
        p.tube_m([0.0, -0.62, 0.0], [0.0, 1.1, 0.0], [0.024, 0.024], [0.02, 0.02], [0.3, 0.2, 0.12], [0.24, 0.16, 0.1], Mat::Grain);
        for y in [-0.2, 0.3, 0.8] { p.bm([-0.03, y, -0.03, 0.03, y + 0.04, 0.03], ngold, Mat::Metal); }
        for k in 0..9 { let a = -1.9 + k as f64 * 0.475; p.bm([a.sin() * 0.12 - 0.02, 1.22 + a.cos() * 0.12 - 0.02, -0.015, a.sin() * 0.12 + 0.02, 1.22 + a.cos() * 0.12 + 0.02, 0.015], ngold, Mat::Metal); }
        glow(p.q, [-0.035, 1.17, -0.035, 0.035, 1.27, 0.035], [0.9, 1.7, 2.0]);
    });

    // ---- Le Colosse de grès : un gardien de pierre bâti par les prêtres du désert, plus haut qu'une maison. Des blocs de grès
    // empilés, usés par le vent, aux joints où passe une lueur d'Éther ; un masque de pharaon à la coiffe rayée de lapis ; des
    // bracelets de bronze ; il manie un obélisque comme une massue.
    let (grs, grs2, grs3, lap, brz, eth) = ([0.82, 0.66, 0.42], [0.7, 0.54, 0.33], [0.6, 0.44, 0.26], [0.16, 0.28, 0.62], [0.62, 0.42, 0.2], [0.8, 1.6, 2.0]);
    m("cgrTorso", Mat::Skin, 0.02, &|p| {
        p.column_m(&[(0.0, 0.2, 0.15), (0.2, 0.24, 0.17), (0.45, 0.32, 0.2), (0.62, 0.34, 0.2)], 0.0, grs2, grs, 1.0, Mat::Skin);
        for (y, w) in [(0.12, 0.22), (0.32, 0.27), (0.52, 0.33)] { glow(p.q, [-w, y, 0.0, w, y + 0.012, w * 0.66], eth); } // les joints où passe l'Éther
        p.bm([-0.36, 0.5, -0.14, -0.22, 0.7, 0.14], grs3, PLAIN); p.bm([0.22, 0.5, -0.14, 0.36, 0.7, 0.14], grs3, PLAIN); // les épaules, des blocs
        p.bm([-0.2, -0.08, -0.12, 0.2, 0.02, 0.15], brz, Mat::Metal); for x in [-0.15, -0.05, 0.05, 0.15] { p.bm([x - 0.04, -0.4, 0.1, x + 0.04, -0.06, 0.13], if (x * 20.0) as i32 % 2 == 0 { lap } else { grs }, PLAIN); } // le pagne de pierre
        glow(p.q, [-0.05, 0.34, 0.2, 0.05, 0.44, 0.215], eth); // le cœur d'Éther, sur la poitrine
    });
    m("cgrHead", Mat::Skin, 0.016, &|p| {
        p.bm([-0.1, 0.0, -0.1, 0.1, 0.24, 0.11], grs, Mat::Skin); p.bm([-0.03, 0.08, 0.1, 0.03, 0.15, 0.14], grs2, PLAIN);
        for sx in [-1.0f64, 1.0] { glow(p.q, [sx * 0.045 - 0.025, 0.15, 0.105, sx * 0.045 + 0.025, 0.175, 0.115], eth); }
        p.bm([-0.03, -0.12, 0.04, 0.03, 0.0, 0.1], lap, PLAIN); // la barbe tressée
        // la coiffe rayée : elle déborde la tête et tombe en deux pans
        for k in 0..6 { let c = if k % 2 == 0 { lap } else { [0.9, 0.78, 0.4] }; let y = 0.24 - k as f64 * 0.06; for sx in [-1.0f64, 1.0] { p.bm([sx * 0.1, y - 0.06, -0.1, sx * 0.14, y, 0.06], c, PLAIN); } }
        p.bm([-0.13, 0.22, -0.12, 0.13, 0.3, 0.1], lap, PLAIN); p.bm([-0.03, 0.27, 0.09, 0.03, 0.33, 0.13], [0.95, 0.78, 0.3], PLAIN);
    });
    m("cgrArm", Mat::Skin, 0.018, &|p| {
        p.bm([-0.09, -0.32, -0.09, 0.09, 0.04, 0.09], grs, Mat::Skin); p.bm([-0.08, -0.62, -0.08, 0.08, -0.32, 0.08], grs2, Mat::Skin);
        p.bm([-0.1, -0.5, -0.1, 0.1, -0.42, 0.1], brz, Mat::Metal); p.bm([-0.09, -0.76, -0.07, 0.09, -0.62, 0.1], grs3, Mat::Skin);
        glow(p.q, [-0.085, -0.33, -0.05, 0.085, -0.318, 0.05], eth);
    });
    m("cgrLeg", Mat::Skin, 0.02, &|p| { p.bm([-0.1, -0.44, -0.1, 0.1, 0.0, 0.1], grs2, Mat::Skin); p.bm([-0.09, -0.84, -0.09, 0.09, -0.44, 0.09], grs, Mat::Skin); p.bm([-0.1, -0.9, -0.1, 0.1, -0.84, 0.2], grs3, Mat::Skin); glow(p.q, [-0.095, -0.45, -0.06, 0.095, -0.438, 0.06], eth); });
    // l'obélisque-massue : un fût de grès gravé, une pointe de bronze ; tenu par le bas
    m("cgrClub", Mat::Skin, 0.02, &|p| {
        p.bm([-0.045, -0.2, -0.045, 0.045, 0.15, 0.045], grs3, PLAIN); p.bm([-0.08, 0.15, -0.08, 0.08, 1.25, 0.08], grs, Mat::Skin);
        for y in [0.35, 0.6, 0.85, 1.05] { p.bm([-0.081, y, -0.03, 0.081, y + 0.05, 0.03], lap, PLAIN); }
        p.bm([-0.06, 1.25, -0.06, 0.06, 1.35, 0.06], brz, Mat::Metal); p.bm([-0.03, 1.35, -0.03, 0.03, 1.45, 0.03], brz, Mat::Metal);
    });

    // ---- Thoren, le chef des montagnes : un guerrier massif à la barbe rousse tressée, un casque de fer à nasal, une cape de
    // loup gris jetée sur une broigne de mailles, un ceinturon à boucle de bronze, des bottes fourrées ; il tient une hache
    // d'armes à long manche, la lame gravée de runes.
    let (tskin, tskin2, beard, mail, mail2, fur, fur2, wool, iron, brz2) = ([0.86, 0.66, 0.54], [0.74, 0.54, 0.44], [0.62, 0.3, 0.14], [0.46, 0.48, 0.5], [0.34, 0.36, 0.38], [0.6, 0.58, 0.54], [0.44, 0.42, 0.38], [0.22, 0.32, 0.4], [0.5, 0.52, 0.55], [0.7, 0.5, 0.24]);
    m("thoBody", Mat::Cloth, 0.03, &|p| {
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.11 - 0.075, 0.0, -0.09, sx * 0.11 + 0.075, 0.2, 0.13], fur2, Mat::Leather); p.bm([sx * 0.11 - 0.065, 0.2, -0.065, sx * 0.11 + 0.065, 0.8, 0.075], wool, Mat::Cloth); }
        p.column_m(&[(0.72, 0.27, 0.2), (1.0, 0.29, 0.21), (1.25, 0.31, 0.21), (1.42, 0.24, 0.17)], 0.0, mail2, mail, 0.8, Mat::Metal); // la broigne
        p.bm([-0.29, 0.62, -0.2, 0.29, 0.76, 0.2], mail2, Mat::Metal); // le bas de la broigne
        p.bm([-0.28, 0.86, -0.2, 0.28, 0.94, 0.21], [0.3, 0.2, 0.12], Mat::Leather); p.bm([-0.06, 0.85, 0.2, 0.06, 0.95, 0.23], brz2, Mat::Metal); // le ceinturon
        // la cape de loup : sur les épaules et dans le dos, jusqu'aux genoux ; la tête du loup sur l'épaule gauche
        p.blob_m([0.0, 1.38, -0.02], [0.34, 0.1, 0.24], fur, fur2, Mat::Cloth); p.bm([-0.3, 0.45, -0.25, 0.3, 1.4, -0.18], fur2, Mat::Cloth);
        for k in 0..7 { let x = -0.27 + k as f64 * 0.09; p.bm([x, 0.38, -0.26, x + 0.06, 0.5, -0.2], fur, Mat::Cloth); }
        p.blob_m([0.24, 1.47, 0.05], [0.07, 0.06, 0.09], fur2, fur, Mat::Cloth); p.bm([0.22, 1.46, 0.13, 0.26, 1.49, 0.16], [0.1, 0.08, 0.07], PLAIN);
    });
    m("thoHead", Mat::Skin, 0.022, &|p| {
        p.column_m(&[(0.0, 0.07, 0.07), (0.08, 0.11, 0.11), (0.22, 0.115, 0.115), (0.3, 0.1, 0.1)], 0.0, tskin2, tskin, 0.7, Mat::Skin);
        p.bm([-0.016, 0.13, 0.105, 0.016, 0.19, 0.135], tskin2, PLAIN);
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.045 - 0.018, 0.185, 0.1, sx * 0.045 + 0.018, 0.2, 0.112], [0.25, 0.35, 0.5], PLAIN); p.bm([sx * 0.045 - 0.03, 0.205, 0.1, sx * 0.045 + 0.03, 0.22, 0.114], beard, PLAIN); }
        // la barbe rousse en deux tresses, la moustache
        p.blob_m([0.0, 0.08, 0.07], [0.1, 0.08, 0.06], beard, [0.5, 0.24, 0.1], Mat::Cloth);
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.035 - 0.022, -0.16, 0.08, sx * 0.035 + 0.022, 0.04, 0.12], beard, Mat::Cloth); p.bm([sx * 0.035 - 0.026, -0.12, 0.078, sx * 0.035 + 0.026, -0.1, 0.122], brz2, Mat::Metal); }
        p.bm([-0.06, 0.13, 0.11, 0.06, 0.15, 0.13], beard, PLAIN);
        // le casque de fer : une calotte, un bandeau, le nasal
        p.blob_m([0.0, 0.27, -0.01], [0.125, 0.1, 0.13], iron, mail2, Mat::Metal); p.bm([-0.125, 0.22, -0.12, 0.125, 0.25, 0.125], mail2, Mat::Metal);
        p.bm([-0.014, 0.13, 0.12, 0.014, 0.25, 0.14], iron, Mat::Metal);
    });
    m("thoArm", Mat::Cloth, 0.028, &|p| {
        p.bm([-0.075, -0.3, -0.075, 0.075, 0.04, 0.075], mail, Mat::Metal); p.bm([-0.065, -0.58, -0.065, 0.065, -0.3, 0.065], [0.36, 0.25, 0.15], Mat::Leather);
        p.bm([-0.07, -0.5, -0.07, 0.07, -0.44, 0.07], brz2, Mat::Metal); p.bm([-0.05, -0.68, -0.05, 0.05, -0.58, 0.06], tskin, Mat::Skin);
    });
    // la hache d'armes : un long manche de frêne bagué de fer, une large lame en croissant, gravée de runes
    m("thoStaff", Mat::Grain, 0.03, &|p| {
        p.tube_m([0.0, -0.55, 0.0], [0.0, 1.0, 0.0], [0.026, 0.026], [0.022, 0.022], [0.42, 0.3, 0.18], [0.34, 0.24, 0.14], Mat::Grain);
        for y in [-0.5, 0.2, 0.86] { p.bm([-0.032, y, -0.032, 0.032, y + 0.05, 0.032], iron, Mat::Metal); }
        for k in 0..7 { let t = k as f64 / 6.0; let h = 0.08 + 0.12 * (1.0 - (2.0 * t - 1.0).powi(2)); p.bm([0.03 + t * 0.2, 0.92 - h, -0.012, 0.06 + t * 0.2, 0.92 + h, 0.012], [0.62, 0.64, 0.68], Mat::Metal); }
        glow(p.q, [0.1, 0.88, 0.013, 0.16, 0.96, 0.018], [0.6, 1.2, 1.8]);
    });

    // ---- Lyra, l'exploratrice : jeune, des cheveux sombres coupés court sous des lunettes de plongée relevées sur le front, un
    // foulard rouge, une veste de cuir usée aux manches retroussées, une sacoche en bandoulière, des bottes hautes ; elle tient
    // un grappin au bout d'une perche, une corde enroulée autour.
    let (lskin, lskin2, lhair, jack, jack2, scarf, cloth, rope) = ([0.9, 0.72, 0.6], [0.78, 0.6, 0.5], [0.16, 0.11, 0.09], [0.48, 0.3, 0.17], [0.36, 0.22, 0.12], [0.75, 0.16, 0.12], [0.3, 0.34, 0.3], [0.7, 0.6, 0.42]);
    m("lyrBody", Mat::Cloth, 0.03, &|p| {
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.09 - 0.06, 0.0, -0.08, sx * 0.09 + 0.06, 0.38, 0.11], jack2, Mat::Leather); p.bm([sx * 0.09 - 0.055, 0.38, -0.055, sx * 0.09 + 0.055, 0.82, 0.065], cloth, Mat::Cloth); }
        p.column_m(&[(0.78, 0.2, 0.15), (1.0, 0.19, 0.14), (1.25, 0.23, 0.16), (1.42, 0.18, 0.13)], 0.0, jack2, jack, 0.75, Mat::Leather); // la veste
        p.bm([-0.21, 0.86, -0.15, 0.21, 0.93, 0.16], [0.22, 0.14, 0.08], Mat::Leather); p.bm([-0.04, 0.85, 0.15, 0.04, 0.94, 0.18], [0.7, 0.6, 0.3], Mat::Metal); // la ceinture
        for k in 0..8 { let t = k as f64 / 7.0; p.bm([-0.17 + t * 0.34 - 0.025, 1.4 - t * 0.55, 0.15, -0.17 + t * 0.34 + 0.025, 1.45 - t * 0.55, 0.17], [0.3, 0.2, 0.1], Mat::Leather); } // la bandoulière
        p.bm([0.16, 0.78, -0.08, 0.26, 0.98, 0.1], [0.4, 0.27, 0.14], Mat::Leather); // la sacoche
        p.blob_m([0.0, 1.43, 0.03], [0.13, 0.05, 0.13], scarf, [0.6, 0.1, 0.08], Mat::Cloth); p.bm([0.02, 1.2, 0.13, 0.08, 1.42, 0.16], scarf, Mat::Cloth); // le foulard
    });
    m("lyrHead", Mat::Skin, 0.022, &|p| {
        p.column_m(&[(0.0, 0.06, 0.06), (0.08, 0.095, 0.095), (0.21, 0.1, 0.1), (0.29, 0.085, 0.085)], 0.0, lskin2, lskin, 0.7, Mat::Skin);
        p.bm([-0.014, 0.13, 0.095, 0.014, 0.17, 0.12], lskin2, PLAIN);
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.038 - 0.016, 0.175, 0.092, sx * 0.038 + 0.016, 0.19, 0.103], [0.3, 0.42, 0.25], PLAIN); }
        p.bm([-0.024, 0.1, 0.093, 0.024, 0.11, 0.104], [0.6, 0.3, 0.28], PLAIN); // la bouche, un demi-sourire
        p.blob_m([0.0, 0.25, -0.02], [0.11, 0.09, 0.115], lhair, [0.1, 0.07, 0.06], Mat::Cloth); p.bm([-0.1, 0.06, -0.11, 0.1, 0.24, -0.06], lhair, Mat::Cloth); // les cheveux courts
        // les lunettes de plongée, relevées sur le front
        p.bm([-0.1, 0.25, 0.06, 0.1, 0.27, 0.11], [0.25, 0.18, 0.1], Mat::Leather); for sx in [-1.0f64, 1.0] { p.bm([sx * 0.045 - 0.032, 0.24, 0.09, sx * 0.045 + 0.032, 0.3, 0.12], [0.55, 0.45, 0.25], Mat::Metal); glow(p.q, [sx * 0.045 - 0.022, 0.25, 0.118, sx * 0.045 + 0.022, 0.29, 0.122], [0.5, 0.8, 0.9]); }
    });
    m("lyrArm", Mat::Cloth, 0.028, &|p| {
        p.bm([-0.06, -0.3, -0.06, 0.06, 0.04, 0.06], jack, Mat::Leather); p.bm([-0.05, -0.56, -0.05, 0.05, -0.3, 0.05], lskin2, Mat::Skin); p.bm([-0.062, -0.33, -0.062, 0.062, -0.27, 0.062], jack2, Mat::Leather);
        p.bm([-0.045, -0.64, -0.045, 0.045, -0.56, 0.05], [0.3, 0.2, 0.12], Mat::Leather); // le gant
    });
    // le grappin : une perche, quatre crochets de fer, une corde enroulée
    m("lyrStaff", Mat::Grain, 0.03, &|p| {
        p.tube_m([0.0, -0.6, 0.0], [0.0, 1.0, 0.0], [0.02, 0.02], [0.018, 0.018], [0.45, 0.33, 0.2], [0.36, 0.26, 0.16], Mat::Grain);
        for k in 0..4 { let a = k as f64 * std::f64::consts::FRAC_PI_2; p.tube_m([0.0, 1.0, 0.0], [a.sin() * 0.12, 1.12, a.cos() * 0.12], [0.014, 0.014], [0.01, 0.01], [0.42, 0.44, 0.46], [0.55, 0.57, 0.6], Mat::Metal); }
        for k in 0..6 { let y = 0.2 + k as f64 * 0.05; p.bm([-0.04, y, -0.04, 0.04, y + 0.035, 0.04], rope, Mat::Cloth); }
    });

    // ---- Aren, le frère de Lyra : un jeune savant amaigri, la chemise déchirée, la veste de l'Académie (bleu sombre, un
    // galon d'argent), des lunettes rondes ; sur le cou et les mains, des veines violettes où passe le Néant ; il tient son
    // carnet et un crayon (sa « perche » : un bâton de marche sculpté).
    let (askin, askin2, ahair, acad, acad2, vein) = ([0.84, 0.72, 0.64], [0.72, 0.6, 0.54], [0.24, 0.16, 0.1], [0.16, 0.2, 0.34], [0.1, 0.13, 0.24], [0.6, 0.25, 0.9]);
    m("arnBody", Mat::Cloth, 0.03, &|p| {
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.09 - 0.06, 0.0, -0.08, sx * 0.09 + 0.06, 0.1, 0.12], [0.3, 0.2, 0.12], Mat::Leather); p.bm([sx * 0.09 - 0.055, 0.1, -0.055, sx * 0.09 + 0.055, 0.82, 0.065], [0.36, 0.32, 0.28], Mat::Cloth); }
        p.column_m(&[(0.78, 0.2, 0.15), (1.05, 0.19, 0.14), (1.28, 0.23, 0.15), (1.42, 0.18, 0.13)], 0.0, acad2, acad, 0.75, Mat::Cloth); // la veste de l'Académie
        for k in 0..5 { let y = 0.82 + k as f64 * 0.12; p.bm([-0.012, y, 0.15, 0.012, y + 0.05, 0.165], [0.75, 0.78, 0.82], Mat::Metal); } // les boutons d'argent
        p.bm([0.06, 0.95, 0.14, 0.2, 1.25, 0.16], [0.85, 0.82, 0.74], Mat::Cloth); // la chemise déchirée
        glow(p.q, [0.09, 1.0, 0.161, 0.12, 1.22, 0.166], vein); glow(p.q, [-0.02, 1.36, 0.13, 0.02, 1.44, 0.14], vein); // les veines du Néant
    });
    m("arnHead", Mat::Skin, 0.022, &|p| {
        p.column_m(&[(0.0, 0.06, 0.06), (0.08, 0.095, 0.095), (0.21, 0.1, 0.1), (0.29, 0.086, 0.086)], 0.0, askin2, askin, 0.7, Mat::Skin);
        p.bm([-0.014, 0.13, 0.095, 0.014, 0.17, 0.12], askin2, PLAIN);
        for sx in [-1.0f64, 1.0] { p.bm([sx * 0.04 - 0.026, 0.165, 0.1, sx * 0.04 + 0.026, 0.205, 0.108], [0.75, 0.75, 0.7], Mat::Metal); glow(p.q, [sx * 0.04 - 0.012, 0.178, 0.108, sx * 0.04 + 0.012, 0.192, 0.112], vein); } // les lunettes, les yeux qui luisent
        p.blob_m([0.0, 0.25, -0.01], [0.115, 0.1, 0.12], ahair, [0.16, 0.1, 0.06], Mat::Cloth); for k in 0..4 { let x = -0.08 + k as f64 * 0.05; p.bm([x, 0.26, 0.08, x + 0.03, 0.31, 0.11], ahair, Mat::Cloth); } // les cheveux en désordre
        glow(p.q, [0.08, 0.02, 0.0, 0.1, 0.12, 0.04], vein);
    });
    m("arnArm", Mat::Cloth, 0.028, &|p| { p.bm([-0.06, -0.3, -0.06, 0.06, 0.04, 0.06], acad, Mat::Cloth); p.bm([-0.05, -0.58, -0.05, 0.05, -0.3, 0.05], askin2, Mat::Skin); glow(p.q, [0.045, -0.5, -0.01, 0.052, -0.34, 0.01], vein); });
    m("arnStaff", Mat::Grain, 0.03, &|p| { p.tube_m([0.0, -0.6, 0.0], [0.0, 0.85, 0.0], [0.02, 0.02], [0.017, 0.017], [0.5, 0.38, 0.24], [0.4, 0.3, 0.18], Mat::Grain); p.bm([-0.06, 0.85, -0.02, 0.06, 1.0, 0.02], [0.45, 0.3, 0.16], Mat::Leather); p.bm([-0.05, 0.86, 0.02, 0.05, 0.99, 0.025], [0.9, 0.88, 0.8], PLAIN); });

    // ---- Vaelkar, le gardien de l'Éther : une haute silhouette dans une robe noire à liserés d'or, un masque d'or fendu en
    // deux d'où s'échappe une lumière violette, une couronne de pointes de cristal noir ; un bâton d'Éther éteint. En
    // personnage (vae…) il parle ; en boss (vak…) il combat.
    let (robe_v, robe_v2, vgold, voidc) = ([0.08, 0.06, 0.1], [0.04, 0.03, 0.06], [0.85, 0.66, 0.28], [0.75, 0.3, 1.2]);
    m("vaeBody", Mat::Cloth, 0.03, &|p| {
        p.column_m(&[(0.0, 0.3, 0.24), (0.4, 0.26, 0.2), (0.9, 0.2, 0.16), (1.25, 0.24, 0.17), (1.45, 0.2, 0.14)], 0.0, robe_v2, robe_v, 0.8, Mat::Cloth);
        for k in 0..8 { let y = 0.05 + k as f64 * 0.2; p.bm([-0.02, y, 0.2 - y * 0.03, 0.02, y + 0.14, 0.215 - y * 0.03], vgold, Mat::Metal); } // le liseré d'or
        p.blob_m([0.0, 1.42, 0.0], [0.3, 0.08, 0.2], robe_v, robe_v2, Mat::Cloth); glow(p.q, [-0.05, 1.1, 0.165, 0.05, 1.2, 0.175], voidc); // l'éclat du Néant sur la poitrine
    });
    m("vaeHead", Mat::Skin, 0.022, &|p| {
        p.column_m(&[(0.0, 0.06, 0.06), (0.1, 0.1, 0.1), (0.24, 0.105, 0.105), (0.32, 0.09, 0.09)], 0.0, robe_v2, robe_v, 0.7, Mat::Cloth); // la capuche
        p.bm([-0.085, 0.06, 0.08, -0.005, 0.27, 0.11], vgold, Mat::Metal); p.bm([0.005, 0.06, 0.08, 0.085, 0.27, 0.11], [0.7, 0.52, 0.2], Mat::Metal); // le masque d'or, fendu
        glow(p.q, [-0.004, 0.06, 0.09, 0.004, 0.27, 0.115], voidc); for sx in [-1.0f64, 1.0] { glow(p.q, [sx * 0.04 - 0.018, 0.17, 0.11, sx * 0.04 + 0.018, 0.19, 0.115], voidc); }
        for k in 0..5 { let a = -0.8 + k as f64 * 0.4; p.tube_m([a.sin() * 0.1, 0.3, a.cos() * 0.06], [a.sin() * 0.14, 0.45 + 0.05 * (1.0 - a.abs()), a.cos() * 0.08], [0.02, 0.02], [0.004, 0.004], [0.1, 0.08, 0.14], [0.3, 0.2, 0.4], PLAIN); } // la couronne de cristal noir
    });
    m("vaeArm", Mat::Cloth, 0.028, &|p| { p.bm([-0.07, -0.34, -0.07, 0.07, 0.04, 0.07], robe_v, Mat::Cloth); p.bm([-0.08, -0.6, -0.08, 0.08, -0.34, 0.08], robe_v2, Mat::Cloth); p.bm([-0.04, -0.68, -0.04, 0.04, -0.6, 0.05], [0.6, 0.55, 0.62], Mat::Skin); });
    m("vaeStaff", Mat::Grain, 0.03, &|p| { p.tube_m([0.0, -0.6, 0.0], [0.0, 1.05, 0.0], [0.024, 0.024], [0.02, 0.02], [0.12, 0.1, 0.12], [0.2, 0.16, 0.2], Mat::Metal); for k in 0..6 { let a = k as f64 * 1.047; p.bm([a.sin() * 0.06 - 0.01, 1.05, a.cos() * 0.06 - 0.01, a.sin() * 0.06 + 0.01, 1.2, a.cos() * 0.06 + 0.01], vgold, Mat::Metal); } glow(p.q, [-0.03, 1.1, -0.03, 0.03, 1.17, 0.03], voidc); });
    m("vakTorso", Mat::Cloth, 0.02, &|p| { p.column_m(&[(-0.45, 0.3, 0.24), (0.0, 0.24, 0.18), (0.3, 0.26, 0.17), (0.62, 0.3, 0.18)], 0.0, robe_v2, robe_v, 0.8, Mat::Cloth); for k in 0..6 { let y = -0.4 + k as f64 * 0.18; p.bm([-0.02, y, 0.17, 0.02, y + 0.12, 0.19], vgold, Mat::Metal); } glow(p.q, [-0.05, 0.38, 0.17, 0.05, 0.48, 0.19], voidc); });
    m("vakHead", Mat::Metal, 0.016, &|p| { p.bm([-0.1, 0.0, -0.1, 0.1, 0.25, 0.1], robe_v, Mat::Cloth); p.bm([-0.085, 0.04, 0.09, -0.005, 0.24, 0.115], vgold, Mat::Metal); p.bm([0.005, 0.04, 0.09, 0.085, 0.24, 0.115], [0.7, 0.52, 0.2], Mat::Metal); glow(p.q, [-0.004, 0.04, 0.1, 0.004, 0.24, 0.12], voidc); for sx in [-1.0f64, 1.0] { glow(p.q, [sx * 0.04 - 0.018, 0.15, 0.113, sx * 0.04 + 0.018, 0.17, 0.12], voidc); } });
    m("vakArm", Mat::Cloth, 0.018, &|p| { p.bm([-0.07, -0.32, -0.07, 0.07, 0.04, 0.07], robe_v, Mat::Cloth); p.bm([-0.08, -0.62, -0.08, 0.08, -0.32, 0.08], robe_v2, Mat::Cloth); glow(p.q, [-0.03, -0.7, -0.03, 0.03, -0.62, 0.03], voidc); });
    m("vakLeg", Mat::Cloth, 0.02, &|p| { p.bm([-0.1, -0.88, -0.1, 0.1, 0.0, 0.1], robe_v2, Mat::Cloth); });
    m("vakStaff", Mat::Metal, 0.02, &|p| { p.tube_m([0.0, -0.2, 0.0], [0.0, 1.3, 0.0], [0.03, 0.03], [0.024, 0.024], [0.12, 0.1, 0.12], [0.2, 0.16, 0.2], Mat::Metal); glow(p.q, [-0.06, 1.3, -0.06, 0.06, 1.45, 0.06], voidc); });

    // ---- Le Sylvain ancestral : un géant d'écorce morte, grise et fendue, d'où suinte une sève violette ; une couronne de
    // branches nues, deux yeux de Néant ; il frappe d'un tronc arraché.
    let (bark, bark2, sap) = ([0.34, 0.3, 0.27], [0.22, 0.19, 0.17], [0.55, 0.2, 0.85]);
    m("syaTorso", Mat::Grain, 0.02, &|p| { p.column_m(&[(0.0, 0.24, 0.18), (0.3, 0.3, 0.22), (0.62, 0.36, 0.24)], 0.0, bark2, bark, 1.0, Mat::Grain); for (y, x) in [(0.15, -0.1), (0.35, 0.12), (0.52, -0.05)] { glow(p.q, [x - 0.02, y, 0.2, x + 0.02, y + 0.12, 0.25], sap); } for sx in [-1.0f64, 1.0] { p.blob_m([sx * 0.34, 0.6, 0.0], [0.14, 0.1, 0.16], bark, bark2, Mat::Grain); } });
    m("syaHead", Mat::Grain, 0.016, &|p| { p.bm([-0.12, 0.0, -0.1, 0.12, 0.26, 0.12], bark, Mat::Grain); for sx in [-1.0f64, 1.0] { glow(p.q, [sx * 0.05 - 0.025, 0.14, 0.115, sx * 0.05 + 0.025, 0.17, 0.125], sap); } for k in 0..6 { let a = -1.2 + k as f64 * 0.48; p.tube_m([a.sin() * 0.08, 0.24, 0.0], [a.sin() * 0.3, 0.6 + 0.1 * (k % 2) as f64, a.cos() * 0.05], [0.03, 0.03], [0.008, 0.008], bark2, bark, Mat::Grain); } });
    m("syaArm", Mat::Grain, 0.018, &|p| { p.bm([-0.09, -0.34, -0.09, 0.09, 0.04, 0.09], bark, Mat::Grain); p.bm([-0.08, -0.7, -0.08, 0.08, -0.34, 0.08], bark2, Mat::Grain); for k in 0..3 { let a = k as f64 * 0.6 - 0.6; p.tube_m([0.0, -0.7, 0.0], [a.sin() * 0.12, -0.92, a.cos() * 0.06], [0.025, 0.025], [0.006, 0.006], bark2, bark, Mat::Grain); } });
    m("syaLeg", Mat::Grain, 0.02, &|p| { p.bm([-0.11, -0.9, -0.11, 0.11, 0.0, 0.11], bark2, Mat::Grain); for k in 0..4 { let a = k as f64 * 1.57; p.tube_m([0.0, -0.85, 0.0], [a.sin() * 0.22, -0.92, a.cos() * 0.22], [0.04, 0.04], [0.01, 0.01], bark2, bark, Mat::Grain); } });
    m("syaClub", Mat::Grain, 0.02, &|p| { p.tube_m([0.0, -0.2, 0.0], [0.0, 1.3, 0.0], [0.06, 0.06], [0.1, 0.1], bark2, bark, Mat::Grain); glow(p.q, [-0.02, 0.6, 0.09, 0.02, 0.9, 0.11], sap); });

    // ---- La Sentinelle aethérienne : une armure d'or et d'ivoire, haute de trois hommes, des jointures de lumière blanche,
    // un heaume sans visage d'où rayonne une fente d'Éther ; une lance de lumière.
    let (sg, sg2, ivory, light) = ([0.86, 0.68, 0.3], [0.66, 0.5, 0.2], [0.9, 0.88, 0.8], [1.6, 1.8, 2.2]);
    m("senTorso", Mat::Metal, 0.02, &|p| { p.column_m(&[(0.0, 0.22, 0.16), (0.25, 0.26, 0.18), (0.5, 0.34, 0.21), (0.64, 0.36, 0.21)], 0.0, sg2, sg, 1.0, Mat::Metal); p.bm([-0.2, 0.2, 0.17, 0.2, 0.56, 0.22], ivory, Mat::Metal); glow(p.q, [-0.06, 0.32, 0.22, 0.06, 0.44, 0.235], light); for sx in [-1.0f64, 1.0] { p.blob_m([sx * 0.36, 0.62, 0.0], [0.14, 0.1, 0.15], sg, sg2, Mat::Metal); } });
    m("senHead", Mat::Metal, 0.016, &|p| { p.bm([-0.11, 0.0, -0.11, 0.11, 0.28, 0.12], sg, Mat::Metal); glow(p.q, [-0.08, 0.15, 0.115, 0.08, 0.18, 0.13], light); p.bm([-0.02, 0.28, -0.1, 0.02, 0.42, 0.06], ivory, Mat::Metal); });
    m("senArm", Mat::Metal, 0.018, &|p| { p.bm([-0.09, -0.32, -0.09, 0.09, 0.04, 0.09], sg, Mat::Metal); glow(p.q, [-0.085, -0.36, -0.085, 0.085, -0.32, 0.085], light); p.bm([-0.08, -0.66, -0.08, 0.08, -0.36, 0.08], ivory, Mat::Metal); });
    m("senLeg", Mat::Metal, 0.02, &|p| { p.bm([-0.1, -0.44, -0.1, 0.1, 0.0, 0.1], sg2, Mat::Metal); glow(p.q, [-0.095, -0.48, -0.095, 0.095, -0.44, 0.095], light); p.bm([-0.1, -0.9, -0.1, 0.1, -0.48, 0.12], sg, Mat::Metal); });
    m("senLance", Mat::Metal, 0.02, &|p| { p.tube_m([0.0, -0.3, 0.0], [0.0, 1.2, 0.0], [0.03, 0.03], [0.025, 0.025], sg2, sg, Mat::Metal); glow(p.q, [-0.04, 1.2, -0.02, 0.04, 1.6, 0.02], light); });

    // ---- Le Gardien du givre : une armure de géant, vide, que la glace a remplie ; les plaques de fer noirci couvertes de
    // givre, la glace bleue qui sort aux jointures, un heaume à cornes d'où luisent deux yeux d'Éther pâle ; il manie une
    // épée de glace aussi haute qu'un homme.
    let (gi, gi2, frost, ice, ice2, glare) = ([0.28, 0.3, 0.34], [0.2, 0.22, 0.26], [0.82, 0.9, 0.96], [0.55, 0.78, 0.95], [0.4, 0.62, 0.86], [1.0, 1.7, 2.2]);
    m("ggvTorso", Mat::Metal, 0.02, &|p| {
        p.column_m(&[(0.0, 0.22, 0.16), (0.2, 0.25, 0.18), (0.45, 0.33, 0.21), (0.62, 0.35, 0.21)], 0.0, gi2, gi, 1.0, Mat::Metal);
        for (y, w) in [(0.15, 0.24), (0.38, 0.3)] { p.bm([-w, y, -w * 0.7, w, y + 0.025, w * 0.72], frost, PLAIN); } // le givre sur les plaques
        for sx in [-1.0f64, 1.0] { p.blob_m([sx * 0.33, 0.62, 0.0], [0.13, 0.09, 0.14], gi, gi2, Mat::Metal); p.bm([sx * 0.3 - 0.1, 0.69, -0.12, sx * 0.3 + 0.1, 0.72, 0.12], frost, PLAIN); } // les spalières
        for x in [-0.12, 0.0, 0.12] { p.bm([x - 0.03, 0.3, 0.2, x + 0.03, 0.56, 0.235], ice, PLAIN); } glow(p.q, [-0.05, 0.42, 0.22, 0.05, 0.5, 0.24], glare); // la glace qui sort du plastron
        p.bm([-0.24, -0.4, -0.12, 0.24, 0.0, 0.15], gi2, Mat::Metal); for x in [-0.18, -0.06, 0.06, 0.18] { p.bm([x - 0.05, -0.46, 0.12, x + 0.05, -0.1, 0.16], gi, Mat::Metal); } // la jupe de lames
    });
    m("ggvHead", Mat::Metal, 0.016, &|p| {
        p.bm([-0.11, 0.0, -0.11, 0.11, 0.24, 0.12], gi, Mat::Metal); p.bm([-0.12, 0.2, -0.12, 0.12, 0.27, 0.13], frost, PLAIN);
        p.bm([-0.09, 0.13, 0.115, 0.09, 0.15, 0.13], [0.05, 0.05, 0.07], PLAIN); for sx in [-1.0f64, 1.0] { glow(p.q, [sx * 0.045 - 0.025, 0.13, 0.12, sx * 0.045 + 0.025, 0.15, 0.135], glare); }
        // les cornes, prises dans la glace
        for sx in [-1.0f64, 1.0] { for k in 0..5 { let t = k as f64 / 4.0; let (x, y) = (sx * (0.12 + 0.08 * t), 0.2 + 0.2 * t - 0.06 * t * t); let r = 0.035 - 0.02 * t; p.bm([x - r, y - r, -r, x + r, y + r, r], if k > 2 { ice } else { frost }, PLAIN); } }
    });
    m("ggvArm", Mat::Metal, 0.018, &|p| {
        p.bm([-0.09, -0.32, -0.09, 0.09, 0.04, 0.09], gi, Mat::Metal); p.bm([-0.08, -0.62, -0.08, 0.08, -0.32, 0.08], gi2, Mat::Metal);
        p.bm([-0.095, -0.36, -0.095, 0.095, -0.3, 0.095], ice2, PLAIN); p.bm([-0.09, -0.76, -0.07, 0.09, -0.62, 0.1], gi, Mat::Metal); glow(p.q, [-0.06, -0.34, 0.09, 0.06, -0.32, 0.1], glare);
    });
    m("ggvLeg", Mat::Metal, 0.02, &|p| { p.bm([-0.1, -0.44, -0.1, 0.1, 0.0, 0.1], gi2, Mat::Metal); p.bm([-0.105, -0.5, -0.105, 0.105, -0.42, 0.105], ice2, PLAIN); p.bm([-0.09, -0.84, -0.09, 0.09, -0.48, 0.09], gi, Mat::Metal); p.bm([-0.1, -0.9, -0.1, 0.1, -0.84, 0.2], frost, Mat::Metal); });
    // l'épée de glace : une garde de fer, une lame de glace bleue qui s'élargit, plus claire au fil
    m("ggvBlade", PLAIN, 0.02, &|p| {
        p.bm([-0.04, -0.2, -0.04, 0.04, 0.12, 0.04], gi2, Mat::Metal); p.bm([-0.16, 0.12, -0.04, 0.16, 0.18, 0.04], gi, Mat::Metal);
        for k in 0..8 { let y = 0.18 + k as f64 * 0.16; let w = 0.07 - 0.006 * k as f64; p.bm([-w, y, -0.018, w, y + 0.16, 0.018], if k % 2 == 0 { ice } else { ice2 }, PLAIN); p.bm([w - 0.012, y, -0.02, w + 0.004, y + 0.16, 0.02], frost, PLAIN); }
        glow(p.q, [-0.02, 0.2, -0.021, 0.02, 1.4, 0.021], [0.5, 0.9, 1.3]);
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
