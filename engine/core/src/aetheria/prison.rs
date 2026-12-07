//! La Prison des Sans-Noms (Aethéria, territoire III, acte IV, quête 14) : les cachots creusés sous la prison du poste
//! des Gardiens de l'Ordre. Un donjon d'infiltration : on y descend par la « descente », un escalier voûté au flanc de la
//! prison ; en bas, le corps de garde, le couloir sécurisé que balaient trois yeux de cristal, les cellules de part et
//! d'autre, la salle de surveillance (son pupitre coupe les yeux), les archives secrètes (le registre des prisonniers),
//! la salle d'interrogatoire, et un conduit de maintenance, étroit, qui longe le tout loin des regards.
//!
//! Tout est en coordonnées locales de la dimension.
use super::B;
use crate::noise::hash_float;

/// Les lieux de la prison, pour le récit, la population et la surveillance (local).
#[derive(Clone, Debug, Default)]
pub struct Prison {
    /** le sol de chaque colonne creusée (le bloc sur lequel on marche), pour que les gardes y trouvent leur sol */ pub sol: std::collections::HashMap<(i32, i32), i32>,
    /** le haut de la descente (dehors, au sol), et son bas */ pub haut: [i32; 3], pub bas: [i32; 3],
    /** les yeux de cristal : leur place (au mur), le cap qu'ils balaient (radians) et l'amplitude */ pub yeux: Vec<([f64; 3], f64, f64)>,
    /** le pupitre de la salle de surveillance (le levier) */ pub pupitre: [i32; 3],
    /** la table des archives (où est le registre) */ pub archives: [i32; 3],
    /** les emprises : le niveau entier, le quartier des cellules, la salle de surveillance, les archives (lo, hi) */ pub niveau: ([i32; 3], [i32; 3]), pub cellules: ([i32; 3], [i32; 3]), pub salle: ([i32; 3], [i32; 3]), pub arch: ([i32; 3], [i32; 3]),
    /** les rondes des gardes du bas (deux bouts) ; les gardes immobiles (place, regard) ; les prisonniers (place, regard) */ pub rondes: Vec<([f64; 2], [f64; 2])>, pub postes: Vec<([f64; 2], f64)>, pub detenus: Vec<([f64; 2], f64, u8)>,
}

/// Creuse et bâtit la prison sous le bâtiment de la prison dont l'emprise est `r` (u0, w0, u1, w1 ; sa façade au nord,
/// côté route) et le sol `gy`.
pub(super) fn build(b: &mut B, r: [i32; 4], gy: i32) -> Prison {
    let mut p = Prison::default(); let px = (r[0] + r[2]) / 2; let wf = r[1]; let ya = gy - 10; // le sol du niveau (on marche à ya + 1)
    let salle = |b: &mut B, p: &mut Prison, u0: i32, w0: i32, u1: i32, w1: i32, h: i32, sol: &str, mur: &str| {
        b.put([u0 - 1, ya - 1, w0 - 1], [u1 + 1, ya + h + 1, w1 + 1], mur); b.put([u0, ya, w0], [u1, ya, w1], sol); b.air([u0, ya + 1, w0], [u1, ya + h, w1]);
        for u in u0..=u1 { for w in w0..=w1 { p.sol.insert((u, w), ya); } } };
    // la descente : un édicule de pierre sombre au flanc est de la prison, l'escalier qui s'enfonce vers le sud
    let (su, s0) = (r[2] + 5, wf + 4); let _ = px;
    b.put([su - 3, gy - 1, s0 - 1], [su + 3, gy + 6, s0 + 4], "stone_bricks_dark"); b.air([su - 2, gy + 1, s0 - 1], [su + 2, gy + 4, s0 + 3]); b.put([su - 3, gy + 7, s0 - 1], [su + 3, gy + 7, s0 + 4], "slate");
    for k in [-3, 3] { b.n(su + k, gy + 5, s0 - 2, "lantern"); } b.n(su, gy + 6, s0 - 2, "banner_red");
    for i in 0..10 { let (w, y) = (s0 + i, gy - i); b.put([su - 3, y - 2, w], [su + 3, y + 5, w], "stone_bricks_dark"); b.put([su - 2, y, w], [su + 2, y, w], "stone_bricks"); b.air([su - 2, y + 1, w], [su + 2, y + 4, w]);
        if i % 3 == 2 { b.n(su - 3, y + 3, w, "lantern"); } }
    p.haut = [su, gy + 1, s0 - 2]; p.bas = [su, ya + 1, s0 + 11];
    // le corps de garde, au pied de l'escalier : une table, des râteliers, deux gardes
    salle(b, &mut p, su - 4, s0 + 10, su + 4, s0 + 18, 4, "stone_bricks", "stone_bricks_dark");
    b.put([su - 2, ya + 1, s0 + 9], [su + 2, ya + 1, s0 + 9], "stone_bricks"); b.air([su - 2, ya + 2, s0 + 9], [su + 2, ya + 5, s0 + 9]); // la dernière marche, que le mur du corps de garde recouvrait
    b.n(su + 3, ya + 1, s0 + 16, "table"); b.n(su + 3, ya + 1, s0 + 17, "chest"); b.n(su - 4, ya + 1, s0 + 14, "barrel"); b.n(su, ya + 4, s0 + 14, "lantern");
    let cr = |u: i32, w: i32| [u as f64 + 0.5, w as f64 + 0.5];
    p.postes.push((cr(su + 2, s0 + 14), -std::f64::consts::FRAC_PI_2));
    // le couloir sécurisé : vers l'ouest, trois de large, sous la prison ; les cellules de part et d'autre
    let (cw0, cw1, cu0, cu1) = (s0 + 13, s0 + 15, su - 44, su - 5);
    salle(b, &mut p, cu0, cw0, cu1, cw1, 4, "stone_bricks", "stone_bricks_dark"); b.air([cu1 + 1, ya + 1, cw0], [cu1 + 1, ya + 3, cw1]); // l'entrée, depuis le corps de garde
    p.rondes.push((cr(cu0 + 3, cw0 + 1), cr(cu1 - 2, cw0 + 1)));
    let mut k = 0; let mut u = cu0 + 2;
    while u + 3 < cu1 { for (side, w0, w1, bars) in [(0, cw0 - 5, cw0 - 2, cw0 - 1), (1, cw1 + 2, cw1 + 5, cw1 + 1)] {
            salle(b, &mut p, u, w0, u + 3, w1, 3, "cobblestone", "stone_bricks_dark");
            for uu in u..=u + 3 { b.put([uu, ya + 1, bars], [uu, ya + 3, bars], "iron_bars"); p.sol.insert((uu, bars), ya); }
            let back = if side == 0 { w0 } else { w1 }; b.n(u, ya + 1, back, "bedroll"); if hash_float(u, side, 3, 91) < 0.5 { b.n(u + 3, ya + 1, back, "barrel"); }
            if hash_float(u, side, 5, 91) < 0.7 { k += 1; p.detenus.push((cr(u + 1 + (k % 2), (w0 + w1) / 2), if side == 0 { 0.0 } else { std::f64::consts::PI }, [0u8, 2, 1, 8, 0][(k % 5) as usize])); } }
        u += 5; }
    p.cellules = ([cu0, ya, cw0 - 6], [cu1, ya + 4, cw1 + 6]);
    for (i, u) in [cu0 + 6, (cu0 + cu1) / 2, cu1 - 4].iter().enumerate() { let w = if i % 2 == 0 { cw0 - 1 } else { cw1 + 1 }; b.put([*u, ya + 4, w], [*u, ya + 4, w], "stone_bricks_dark");
        p.yeux.push(([*u as f64 + 0.5, (ya + 4) as f64 - 0.2, w as f64 + if i % 2 == 0 { 1.0 } else { 0.0 }], if i % 2 == 0 { 0.0 } else { std::f64::consts::PI }, 1.1)); }
    for u in (cu0 + 3..cu1).step_by(9) { b.n(u, ya + 4, cw1, "lantern"); }
    // la salle de surveillance, au bout du couloir : le pupitre (un levier sur une table), des écrans de cristal
    let (vu0, vu1) = (cu0 - 10, cu0 - 1); salle(b, &mut p, vu0, cw0 - 4, vu1, cw1 + 4, 4, "polished_stone", "stone_bricks_dark");
    for w in cw0 - 3..=cw1 + 3 { b.n(vu0 - 1, ya + 3, w, "crystal_blue"); } b.put([vu0 + 1, ya + 1, cw0 - 1], [vu0 + 1, ya + 1, cw1 + 1], "table");
    p.pupitre = [vu0 + 1, ya + 2, cw0 + 1]; b.n(vu0 + 1, ya + 2, cw0 + 1, "lever"); b.n((vu0 + vu1) / 2, ya + 4, cw0 + 1, "lantern");
    p.salle = ([vu0, ya, cw0 - 4], [vu1, ya + 4, cw1 + 4]); b.air([cu0, ya + 1, cw0], [cu0, ya + 3, cw1]); // la porte sur le couloir (le mur est de la salle, posé sur le bout du couloir) p.postes.push((cr(vu0 + 5, cw1 + 2), 0.0));
    // les archives secrètes, au nord de la salle de surveillance : des rayonnages, la table du registre
    let (aw0, aw1) = (cw0 - 13, cw0 - 6); salle(b, &mut p, vu0, aw0, vu1, aw1, 4, "planks_dark", "stone_bricks_dark"); b.air([vu0 + 4, ya + 1, aw1 + 1], [vu0 + 5, ya + 3, cw0 - 5]);
    for u in [vu0, vu1] { b.put([u, ya + 1, aw0], [u, ya + 3, aw1], "bookshelf"); } b.put([vu0 + 2, ya + 1, aw0], [vu1 - 2, ya + 3, aw0], "bookshelf");
    p.archives = [(vu0 + vu1) / 2, ya + 1, aw0 + 3]; b.n(p.archives[0], ya + 1, p.archives[2], "table"); b.n(p.archives[0] + 1, ya + 3, p.archives[2], "lantern");
    p.arch = ([vu0, ya, aw0], [vu1, ya + 4, aw1]);
    // la salle d'interrogatoire, au sud du corps de garde : une chaise, une table, des chaînes au mur
    salle(b, &mut p, su - 4, s0 + 20, su + 4, s0 + 26, 4, "stone_bricks", "stone_bricks_dark"); b.air([su - 1, ya + 1, s0 + 19], [su + 1, ya + 3, s0 + 19]);
    b.n(su, ya + 1, s0 + 23, "chair"); b.n(su, ya + 1, s0 + 24, "table"); for u in [su - 4, su + 4] { b.put([u, ya + 2, s0 + 22], [u, ya + 3, s0 + 22], "chain"); }
    b.n(su - 2, ya + 4, s0 + 23, "lantern");
    // le conduit de maintenance : du fond de la salle d'interrogatoire jusqu'à la salle de surveillance, le long des cellules
    // du sud, un de large, deux de haut, sans lumière ; une grille à chaque bout
    let dw = cw1 + 7; for u in vu1 - 3..=su - 4 { b.put([u, ya - 1, dw - 1], [u, ya + 3, dw + 1], "stone_bricks_dark"); b.n(u, ya, dw, "stone_bricks"); b.air([u, ya + 1, dw], [u, ya + 2, dw]); p.sol.insert((u, dw), ya); }
    for w in dw..=s0 + 22 { b.air([su - 5, ya + 1, w], [su - 5, ya + 2, w]); b.n(su - 5, ya, w, "stone_bricks"); p.sol.insert((su - 5, w), ya); }
    for w in cw1 + 5..=dw { b.air([vu1 - 3, ya + 1, w], [vu1 - 3, ya + 2, w]); p.sol.insert((vu1 - 3, w), ya); }
    p.niveau = ([vu0 - 1, ya - 1, aw0 - 1], [su + 5, ya + 5, s0 + 27]);
    p
}
