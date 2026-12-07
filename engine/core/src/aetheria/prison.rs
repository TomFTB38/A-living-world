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
    /** le niveau inférieur (quêtes 15 et 16) : son emprise ; la cellule de la mère de Naelia (où elle se tient) ; le bureau du
        Geôlier (la table du dossier) et son levier qui ouvre les cellules ; les barreaux des cellules du bas */
    pub bas_niveau: ([i32; 3], [i32; 3]), pub mere: [i32; 3], pub bureau: [i32; 3], pub levier: [i32; 3], pub barreaux: Vec<[i32; 3]>,
    /** la Fosse (l'arène du Geôlier) : emprise, centre, ses grilles (fermées pendant le combat), les bouches de feu au sol, les
        yeux qui la surveillent ; la galerie d'évacuation (son entrée dans la Fosse, son bout, la sortie au jour) */
    pub fosse: ([i32; 3], [i32; 3]), pub fosse_c: [i32; 3], pub grilles: Vec<[i32; 3]>, pub bouches: Vec<[i32; 3]>, pub yeux_fosse: Vec<([f64; 3], f64, f64)>,
    pub galerie: [i32; 3], pub fuite: [i32; 3], pub sortie: [i32; 3],
    /** les cases du couloir des cellules du bas où tombent les gravats quand la prison s'effondre */ pub gravats: Vec<[i32; 3]>,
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
    bas(b, &mut p, su, s0, ya, &cr);
    p
}

/// Le niveau inférieur : un escalier au fond de la salle d'interrogatoire, la salle de garde du bas, le couloir de haute
/// sécurité (douze cellules ; celle de la mère de Naelia au bout), le bureau du Geôlier, la Fosse et la galerie
/// d'évacuation qui remonte au jour à l'est du poste.
fn bas(b: &mut B, p: &mut Prison, su: i32, s0: i32, ya: i32, cr: &dyn Fn(i32, i32) -> [f64; 2]) {
    let yb = ya - 8;
    let salle = |b: &mut B, p: &mut Prison, u0: i32, w0: i32, u1: i32, w1: i32, h: i32, sol: &str, mur: &str| {
        b.put([u0 - 1, yb - 1, w0 - 1], [u1 + 1, yb + h + 1, w1 + 1], mur); b.put([u0, yb, w0], [u1, yb, w1], sol); b.air([u0, yb + 1, w0], [u1, yb + h, w1]);
        for u in u0..=u1 { for w in w0..=w1 { p.sol.insert((u, w), yb); } } };
    // l'escalier : du fond de la salle d'interrogatoire (au sud), huit marches vers le bas
    b.air([su - 1, ya + 1, s0 + 27], [su + 1, ya + 3, s0 + 27]);
    for i in 0..8 { let (w, y) = (s0 + 28 + i, ya - i); b.put([su - 2, y - 2, w], [su + 2, y + 5, w], "stone_bricks_dark"); b.put([su - 1, y, w], [su + 1, y, w], "stone_bricks"); b.air([su - 1, y + 1, w], [su + 1, y + 4, w]); }
    // la salle de garde du bas
    salle(b, p, su - 5, s0 + 36, su + 5, s0 + 44, 4, "stone_bricks", "stone_bricks_dark"); b.put([su - 1, yb + 1, s0 + 35], [su + 1, yb + 1, s0 + 35], "stone_bricks"); b.air([su - 1, yb + 2, s0 + 35], [su + 1, yb + 5, s0 + 35]);
    b.n(su + 4, yb + 1, s0 + 43, "barrel"); b.n(su, yb + 4, s0 + 40, "lantern"); p.postes.push((cr(su - 3, s0 + 42), std::f64::consts::FRAC_PI_2));
    // le bureau du Geôlier, à l'est : un bureau, le dossier, le levier des cellules, un coffre, des chaînes au mur
    salle(b, p, su + 7, s0 + 36, su + 17, s0 + 44, 4, "planks_dark", "stone_bricks_dark"); b.air([su + 6, yb + 1, s0 + 39], [su + 6, yb + 3, s0 + 41]);
    b.put([su + 12, yb + 1, s0 + 39], [su + 14, yb + 1, s0 + 39], "table"); b.n(su + 13, yb + 1, s0 + 41, "chair"); b.n(su + 17, yb + 1, s0 + 44, "chest"); b.n(su + 16, yb + 3, s0 + 36, "chain"); b.n(su + 10, yb + 4, s0 + 40, "lantern");
    p.bureau = [su + 13, yb + 1, s0 + 39]; p.levier = [su + 12, yb + 2, s0 + 39]; b.n(su + 12, yb + 2, s0 + 39, "lever");
    // le couloir de haute sécurité, vers l'ouest ; six cellules de part et d'autre
    let (hw0, hw1, hu0, hu1) = (s0 + 39, s0 + 41, su - 36, su - 6); salle(b, p, hu0, hw0, hu1, hw1, 4, "stone_bricks", "stone_bricks_dark"); b.air([hu1 + 1, yb + 1, hw0], [hu1 + 1, yb + 3, hw1]);
    p.rondes.push((cr(hu0 + 3, hw0 + 1), cr(hu1 - 2, hw0 + 1)));
    let mut u = hu0 + 2; let mut k = 0;
    while u + 3 < hu1 { for (side, w0, w1, bars) in [(0, hw0 - 5, hw0 - 2, hw0 - 1), (1, hw1 + 2, hw1 + 5, hw1 + 1)] {
            salle(b, p, u, w0, u + 3, w1, 3, "cobblestone", "stone_bricks_dark");
            for uu in u..=u + 3 { b.put([uu, yb + 1, bars], [uu, yb + 3, bars], "iron_bars"); for y in yb + 1..=yb + 3 { p.barreaux.push([uu, y, bars]); } p.sol.insert((uu, bars), yb); }
            let back = if side == 0 { w0 } else { w1 }; b.n(u, yb + 1, back, "bedroll");
            if u == hu0 + 2 && side == 0 { p.mere = [u + 2, yb + 1, (w0 + w1) / 2]; b.n(u + 3, yb + 1, back, "table"); } // la cellule de la mère de Naelia : une table, des feuillets
            else if hash_float(u, side, 7, 93) < 0.75 { k += 1; p.detenus.push((cr(u + 1 + (k % 2), (w0 + w1) / 2), if side == 0 { 0.0 } else { std::f64::consts::PI }, [0u8, 2, 1, 8, 3][(k % 5) as usize])); } }
        u += 5; }
    for u in (hu0 + 4..hu1).step_by(6) { p.gravats.push([u, yb + 1, hw0 + 1]); p.gravats.push([u + 2, yb + 1, hw0]); } for u in (hu0 + 3..hu1).step_by(10) { b.n(u, yb + 4, hw1, "lantern"); }
    // la Fosse : une salle haute et carrée au-delà du bureau, à l'est (à l'ouest, le dessous de l'île est trop proche), des
    // piliers, quatre bouches de feu au sol, deux yeux ; une grille sur le passage qui vient du bureau
    let (fu0, fu1, fw0, fw1) = (su + 22, su + 46, s0 + 29, s0 + 51); let fh = 8;
    b.put([fu0 - 1, yb - 1, fw0 - 1], [fu1 + 1, yb + fh + 1, fw1 + 1], "stone_bricks_dark"); b.put([fu0, yb, fw0], [fu1, yb, fw1], "cobblestone"); b.air([fu0, yb + 1, fw0], [fu1, yb + fh, fw1]);
    for u in fu0..=fu1 { for w in fw0..=fw1 { p.sol.insert((u, w), yb); } }
    let _ = hu0; for u in su + 18..fu0 { b.put([u, yb - 1, s0 + 38], [u, yb + 4, s0 + 42], "stone_bricks_dark"); b.put([u, yb, s0 + 39], [u, yb, s0 + 41], "stone_bricks"); b.air([u, yb + 1, s0 + 39], [u, yb + 3, s0 + 41]); for w in s0 + 39..=s0 + 41 { p.sol.insert((u, w), yb); } }
    b.air([su + 18, yb + 1, s0 + 39], [su + 18, yb + 3, s0 + 41]); b.air([fu0 - 1, yb + 1, s0 + 39], [fu0 - 1, yb + 3, s0 + 41]);
    for w in s0 + 39..=s0 + 41 { for y in yb + 1..=yb + 3 { p.grilles.push([fu0 - 1, y, w]); } }
    let (fcu, fcw) = ((fu0 + fu1) / 2, (fw0 + fw1) / 2); p.fosse = ([fu0, yb, fw0], [fu1, yb + fh, fw1]); p.fosse_c = [fcu, yb + 1, fcw];
    for (du, dw) in [(-7, -7), (7, -7), (-7, 7), (7, 7)] { b.put([fcu + du - 1, yb + 1, fcw + dw - 1], [fcu + du, yb + fh, fcw + dw], "stone_bricks"); b.n(fcu + du, yb + 5, fcw + dw + 1, "lantern"); }
    for (du, dw) in [(0, -9), (0, 9), (-9, 0), (9, 0)] { b.put([fcu + du - 1, yb, fcw + dw - 1], [fcu + du + 1, yb, fcw + dw + 1], "iron_bars"); p.bouches.push([fcu + du, yb + 1, fcw + dw]); }
    for (k, (u, w, yaw)) in [(fu0, fw1 - 3, std::f64::consts::FRAC_PI_2), (fu1, fcw, -std::f64::consts::FRAC_PI_2)].iter().enumerate() { let _ = k; b.n(*u + if *u == fu0 { -1 } else { 1 }, yb + 6, *w, "stone_bricks_dark");
        p.yeux_fosse.push(([*u as f64 + if *u == fu0 { 0.0 } else { 1.0 }, (yb + 6) as f64 - 0.2, *w as f64 + 0.5], *yaw, 0.9)); }
    for w in (fw0 + 2..fw1).step_by(5) { b.n(fu0, yb + fh, w, "chain"); b.n(fu1, yb + fh, w, "chain"); }
    // la galerie d'évacuation : du sud de la Fosse, vers l'est, sous le poste, puis un escalier qui remonte au jour
    let gw = fw1 + 3; b.air([fcu - 1, yb + 1, fw1 + 1], [fcu + 1, yb + 3, gw]); for w in fw1 + 1..=gw { for u in fcu - 1..=fcu + 1 { p.sol.insert((u, w), yb); } }
    let ge = fu1 + 10; for u in fcu - 1..=ge { b.put([u, yb - 1, gw - 2], [u, yb + 4, gw + 2], "stone_bricks_dark"); b.put([u, yb, gw - 1], [u, yb, gw + 1], "stone_bricks"); b.air([u, yb + 1, gw - 1], [u, yb + 3, gw + 1]); for w in gw - 1..=gw + 1 { p.sol.insert((u, w), yb); } if (u - fcu) % 9 == 4 { b.n(u, yb + 3, gw + 1, "lantern"); } }
    p.galerie = [fcu, yb + 1, gw]; p.fuite = [ge, yb + 1, gw];
    for i in 0..18 { let (w, y) = (gw - 2 - i, yb + 1 + i); b.put([ge - 2, y - 2, w], [ge + 2, y + 5, w], "stone_bricks_dark"); b.put([ge - 1, y, w], [ge + 1, y, w], "stone_bricks"); b.air([ge - 1, y + 1, w], [ge + 1, y + 4, w]); }
    let top = yb + 18; b.put([ge - 2, top + 1, gw - 22], [ge + 2, top + 4, gw - 19], "stone_bricks_dark"); b.air([ge - 1, top + 1, gw - 21], [ge + 1, top + 3, gw - 19]); b.air([ge - 1, top + 1, gw - 25], [ge + 1, top + 8, gw - 22]); // la sortie, au nord, dégagée même si le sol est plus haut b.put([ge - 2, top + 5, gw - 22], [ge + 2, top + 5, gw - 19], "slate");
    p.sortie = [ge, top + 1, gw - 21];
    p.bas_niveau = ([hu0 - 1, yb - 1, s0 + 33], [ge + 3, yb + fh + 1, gw + 2]);
}
