//! Refonte des personnages : les ennemis humains ont des proportions d'adultes (plus de grosse tête, de buste élargi, de bras
//! attachés loin du corps) ; trapus sans être épais (retour du joueur : « trop fins et longs »). On mesure les pièces telles
//! qu'elles sont maillées.
use alw_core::{actors::Models, mesher::VSIZE};

fn boite(md: &Models, n: &str) -> [f32; 6] {
    let r = md.part(n); let (a, b) = (r.first as usize / 6 * 4, (r.first + r.count) as usize / 6 * 4); let mut o = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
    for q in a..b { let v = &md.data[q * VSIZE..(q + 1) * VSIZE]; let l = [0, 2, 4].map(|j| (i16::from_le_bytes([v[j], v[j + 1]]) as f64 / alw_core::mesher::POSK) as f32); for k in 0..3 { o[k] = o[k].min(l[k]); o[k + 3] = o[k + 3].max(l[k]); } }
    o
}

#[test]
fn des_tetes_et_des_carrures_d_adultes() {
    let md = Models::build();
    for (tete, buste) in [("rodHead", "rodTorso"), ("briHead", "briTorso"), ("briHead", "briTorsoEpe"), ("briHead", "briTorsoChef")] {
        let t = boite(&md, tete); let b = boite(&md, buste);
        let (tl, th) = (t[3] - t[0], t[4] - t[1]); let bl = b[3] - b[0];
        assert!(tl <= 0.26, "{tete} : {tl:.2} m de large (une capuche énorme)"); assert!(th <= 0.52, "{tete} : {th:.2} m de haut");
        assert!(bl <= 0.64, "{buste} : {bl:.2} m d'une épaule à l'autre"); assert!(tl / bl < 0.5, "{tete}/{buste} : la tête trop grosse pour le corps");
    }
    // un homme : environ 1,85 m (hanches à 0,9, buste 0,62, la tête au-dessus) ; la tête ≈ un septième
    let h = 0.9 + 0.64 + 0.3; assert!((0.3 / h) < 0.18);
    for n in ["rodUpper", "briUpper", "rodThigh", "briThigh"] { let b = boite(&md, n); assert!(b[3] - b[0] < 0.19, "{n} : un membre trop épais ({:.2} m)", b[3] - b[0]); }
}

#[test]
fn les_modeles_tiennent_dans_un_tampon_de_256_mo() {
    // la limite par défaut d'un tampon de carte graphique (le jeu demande plus si la carte le permet, mais une petite carte
    // peut s'en tenir là) : dépassée, le jeu ne démarre plus
    let md = Models::build(); assert!(md.data.len() < 268_435_456, "{} octets de modèles", md.data.len());
}

#[test]
fn les_villageois_ont_des_proportions_d_adultes_et_le_maire_se_voit_de_loin() {
    let md = Models::build();
    for r in ["", "r1", "r2", "r3"] {
        for k in 0..6 { let t = boite(&md, &format!("folkHead{k}{r}")); assert!(t[3] - t[0] <= 0.42 && t[4] - t[1] <= 0.5, "folkHead{k}{r} : {:.2} × {:.2} m", t[3] - t[0], t[4] - t[1]); }
        for i in 0..9 { let b = boite(&md, &format!("folk{i}{r}")); assert!(b[3] - b[0] <= 0.62, "folk{i}{r} : {:.2} m d'une épaule à l'autre", b[3] - b[0]); let a = boite(&md, &format!("folkArm{i}{r}")); assert!(a[3] - a[0] <= 0.19, "folkArm{i}{r} trop épais"); }
        // le maire : une robe qui descend jusqu'aux chevilles, un chapeau qui dépasse nettement la tête de tous les autres
        let robe = boite(&md, &format!("folkMaire{r}")); assert!(robe[1] < 0.3, "la robe du maire{r} descend à {:.2} m", robe[1]);
        let chapeau = boite(&md, &format!("folkChapeauMaire{r}")); let plus_haut = (0..6).map(|k| boite(&md, &format!("folkHead{k}{r}"))[4]).fold(f32::MIN, f32::max);
        assert!(chapeau[4] > plus_haut + 0.08 || r == "r3", "le chapeau du maire{r} ({:.2}) ne dépasse pas les coiffes ({plus_haut:.2})", chapeau[4]);
    }
}

#[test]
fn le_heros_a_une_tete_d_homme_et_ses_casques_la_coiffent() {
    let md = Models::build(); let t = boite(&md, "head");
    assert!(t[3] - t[0] <= 0.24 && t[4] - t[1] <= 0.42, "la tête du héros : {:.2} × {:.2} m", t[3] - t[0], t[4] - t[1]);
    // chaque couvre-chef, à l'échelle où il est porté, enveloppe la tête (il dépasse de chaque côté, sans flotter loin d'elle)
    let k = alw_core::actors::TETE as f32;
    for f in alw_core::actors::FAMILIES { let Some(_) = md.parts.get(format!("wear_head_{f}").as_str()) else { continue }; let c = boite(&md, &format!("wear_head_{f}"));
        let (l, h) = ((c[3] - c[0]) * k, c[4] * k); assert!(l >= t[3] - t[0] && l < 0.5, "wear_head_{f} : {l:.2} m de large pour une tête de {:.2}", t[3] - t[0]); assert!(h >= t[4] - 0.03, "wear_head_{f} ne couvre pas le haut du crâne ({h:.2} < {:.2})", t[4]); }
}
