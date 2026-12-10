//! Les profondeurs du Puits d'Éther (Aethéria, acte VI, quête 22 ; le sixième donjon) : des galeries de service qui
//! descendent sous la place du Puits, niveau après niveau, jusqu'au récepteur.
//!
//! Le monde s'arrête à y = 0 sous la cité (le sol est à L0 = 22) : les quatre niveaux, que les plaques de la maintenance
//! appellent -12, -28, -44 et -64, ne sont donc séparés que de quatre blocs chacun ; ils s'étendent en largeur sous des
//! quartiers différents, et l'on descend de l'un à l'autre par un escalier.
//! - Niveau -12, la maintenance (sol à y 12, au nord de la place, sous la grande avenue) : la porte de maintenance s'ouvre
//!   dans le mur de la fosse, au niveau de la promenade. Trois boîtiers de circuits sont coupés : un bloc d'Éther posé sur
//!   la dalle de chacun le répare (la télékinésie aide). Les trois réparés, la grille de l'escalier s'ouvre.
//! - Niveau -28, la distribution (sol à y 8, à l'ouest) : trois relais de distribution, à réactiver comme ceux des avenues
//!   (le levier, puis tenir la recharge) ; les trois rallumés, la grille du niveau suivant s'ouvre.
//! - Niveau -44, le noyau d'AION (sol à y 4, au sud-ouest) : des défenses automatiques (des tourelles de cristal qui tirent
//!   sur qui passe dans leur vue ; la Foudre les grille, le coupe-circuit des archives les éteint toutes), les archives de
//!   sécurité (le registre), et la porte scellée du noyau (la quête 23).
//! - Niveau -64, le récepteur (sol à y 1) : une salle en anneau sous la promenade, autour de la chambre énergétique ; la
//!   sentinelle d'AION la garde.
use super::{B, L0, PLAZA};

#[derive(Clone, Debug, Default)]
pub struct Profondeurs {
    /** la porte de maintenance (les cases qui la ferment) */ pub porte: Vec<[i32; 3]>,
    /** -12 : les dalles des trois boîtiers, les places des blocs d'Éther, la grille de l'escalier */ pub dalles: Vec<[i32; 3]>, pub blocs: Vec<[i32; 3]>, pub grille1: Vec<[i32; 3]>,
    /** -28 : les relais de distribution (le cristal), leurs leviers, la grille */ pub relais: Vec<[i32; 3]>, pub leviers: Vec<[i32; 3]>, pub grille2: Vec<[i32; 3]>,
    /** -44 : les tourelles (le cristal), le coupe-circuit, la table des archives, la porte scellée du noyau */ pub tourelles: Vec<[i32; 3]>, pub coupe: [i32; 3], pub archives: [i32; 3], pub noyau: Vec<[i32; 3]>,
    /** -64 : le centre de l'anneau (au sol), où attend la sentinelle */ pub sentinelle: [i32; 3],
    /** la salle du noyau (coins), le bas de la colonne de cristal du cœur d'AION, les leviers des quatre pupitres, la place de
    Naelia */ pub salle_noyau: ([i32; 3], [i32; 3]), pub coeur: [i32; 3], pub pupitres: Vec<[i32; 3]>, pub naelia: [i32; 3],
    /** -64, la quête 24 : les cases où se posent les quatre stabilisateurs, le levier de reconfiguration du Puits, où paraît
    Azrael, les cases qui ferment le passage pendant le combat */ pub socles: Vec<[i32; 3]>, pub console: [i32; 3], pub azrael: [i32; 3], pub barrage: Vec<[i32; 3]>,
    /** les niveaux (coins) : -12, -28, -44, -64 */ pub niveaux: [([i32; 3], [i32; 3]); 4],
}

/// Les sols des quatre niveaux (le bloc du sol ; on marche un au-dessus).
// (le dernier sol est à y = 1, pas 0 : le maillage ne dessine jamais la couche y = 0, le fond du monde, qu'on ne devait
// pas voir ; un sol posé là serait transparent)
pub const SOLS: [i32; 4] = [12, 8, 4, 1];

/// Une salle : un caisson d'alliage creusé, sol d'alliage, une frise de runes au pied des murs, des lanternes murales.
fn salle(b: &mut B, a: [i32; 2], z: [i32; 2], sol: i32, h: i32) {
    b.put([a[0] - 1, sol, a[1] - 1], [z[0] + 1, sol + h + 1, z[1] + 1], "aether_alloy"); b.air([a[0], sol + 1, a[1]], [z[0], sol + h, z[1]]);
    for u in a[0]..=z[0] { for w in [a[1], z[1]] { if (u + w).rem_euclid(3) == 0 { b.n(u, sol, w, "aether_rune"); } } }
    for w in a[1]..=z[1] { for u in [a[0], z[0]] { if (u + w).rem_euclid(3) == 0 { b.n(u, sol, w, "aether_rune"); } } }
    for u in (a[0] + 2..z[0]).step_by(6) { b.n(u, sol + h - 1, a[1], "wall_lantern"); b.n(u, sol + h - 1, z[1], "wall_lantern"); }
    for w in (a[1] + 2..z[1]).step_by(6) { b.n(a[0], sol + h - 1, w, "wall_lantern"); b.n(z[0], sol + h - 1, w, "wall_lantern"); }
}
/// Un couloir (droit, en u ou en w) de trois de large.
fn couloir(b: &mut B, a: [i32; 2], z: [i32; 2], sol: i32, h: i32) {
    let (u0, u1, w0, w1) = (a[0].min(z[0]) - 1, a[0].max(z[0]) + 1, a[1].min(z[1]) - 1, a[1].max(z[1]) + 1);
    b.put([u0 - 1, sol, w0 - 1], [u1 + 1, sol + h + 1, w1 + 1], "aether_alloy"); b.air([u0, sol + 1, w0], [u1, sol + h, w1]);
    for u in u0..=u1 { for w in w0..=w1 { if (u == u0 || u == u1 || w == w0 || w == w1) && (u + w).rem_euclid(4) == 0 { b.n(u, sol, w, "aether_rune"); } } }
}
/// Un escalier de pleins blocs, de `n` marches, qui descend dans le sens (du, dw) depuis la case `de` (le premier palier).
/// (On s'y tient à la hauteur `de[1]` ; chaque marche un bloc plus bas ; trois de large ; une coque d'alliage autour.)
fn escalier(b: &mut B, de: [i32; 3], d: [i32; 2], n: i32) {
    let p = [d[1].abs(), d[0].abs()]; // en travers
    for k in 0..=n { let (u, w) = (de[0] + d[0] * k, de[2] + d[1] * k); let y = de[1] - k;
        b.put([u - 2 * p[0], y - 1, w - 2 * p[1]], [u + 2 * p[0], y + 4, w + 2 * p[1]], "aether_alloy"); b.air([u - p[0], y, w - p[1]], [u + p[0], y + 3, w + p[1]]); }
}

pub(super) fn build(b: &mut B) -> Profondeurs {
    let mut s = Profondeurs::default(); let (pu, pw) = (PLAZA[0], PLAZA[1]); let _ = L0;
    // ---- l'entrée : la porte de maintenance, dans le mur nord de la fosse, au niveau de la promenade (sol 12) ----
    let s1 = SOLS[0]; couloir(b, [pu, pw - 30], [pu, pw - 18], s1, 3);
    // (la promenade est un bloc plus haut que le niveau -12 : le seuil de la porte en tient compte ; le mur de la fosse a
    // deux blocs d'épaisseur)
    for w in [pw - 17, pw - 16] { b.n(pu, s1 + 1, w, "aether_alloy"); for u in pu - 1..=pu + 1 { b.n(u, s1 + 1, w, "aether_alloy"); for y in s1 + 2..=s1 + 4 { b.n(u, y, w, "aether_alloy_lattice"); s.porte.push([u, y, w]); } } }
    b.n(pu - 2, s1 + 3, pw - 15, "wall_lantern"); b.n(pu + 2, s1 + 3, pw - 15, "wall_lantern");
    // ---- -12 : la maintenance ----
    let (a1, z1) = ([pu - 24, pw - 52], [pu + 24, pw - 31]); salle(b, a1, z1, s1, 4); b.air([pu - 1, s1 + 1, pw - 31], [pu + 1, s1 + 3, pw - 30]);
    for (k, du) in [-16, 0, 16].iter().enumerate() { let u = pu + du; let w = pw - 52;
        // le boîtier, contre le mur du fond : un panneau à circuits, éventré au milieu
        b.put([u - 2, s1 + 1, w], [u + 2, s1 + 3, w], "aether_alloy_circuit"); b.n(u, s1 + 2, w, "aether_alloy"); b.n(u, s1 + 4, w, "wall_lantern");
        let d = [u, s1 + 1, w + 3]; b.n(d[0], d[1], d[2], "pressure_plate"); b.n(u - 1, s1, w + 3, "aether_rune"); b.n(u + 1, s1, w + 3, "aether_rune"); s.dalles.push(d);
        let q = [pu + [-9, 7, 19][k], s1 + 1, pw - [36, 45, 38][k]]; b.n(q[0], q[1], q[2], "push_block"); s.blocs.push(q); }
    // des établis, des caisses, des bobines de câble
    for (u, w) in [(-20, -34), (20, -34), (-8, -42), (12, -48)] { b.n(pu + u, s1 + 1, pw + w, "crate"); b.n(pu + u + 1, s1 + 1, pw + w, "barrel"); }
    for (u, w) in [(-14, -46), (14, -36)] { b.put([pu + u, s1 + 1, pw + w], [pu + u + 2, s1 + 1, pw + w], "table"); }
    // la grille de l'escalier, à l'ouest
    for w in pw - 44..=pw - 42 { for y in s1 + 1..=s1 + 3 { b.n(pu - 25, y, w, "iron_bars"); s.grille1.push([pu - 25, y, w]); } }
    escalier(b, [pu - 26, s1 + 1, pw - 43], [-1, 0], 4);
    // ---- -28 : la distribution ----
    let s2 = SOLS[1]; let (a2, z2) = ([pu - 66, pw - 52], [pu - 32, pw - 30]); salle(b, a2, z2, s2, 4); b.air([pu - 32, s2 + 1, pw - 44], [pu - 30, s2 + 3, pw - 42]);
    for (k, (u, w)) in [(-60, -48), (-49, -34), (-38, -48)].iter().enumerate() { let (u, w) = (pu + u, pw + w); let _ = k;
        b.put([u - 1, s2, w - 1], [u + 1, s2, w + 1], "aether_carved"); b.put([u, s2 + 1, w], [u, s2 + 2, w], "aether_alloy_circuit"); b.n(u, s2 + 3, w, "crystal_violet"); b.n(u, s2 + 4, w, "aether_alloy");
        s.relais.push([u, s2 + 3, w]); b.n(u + 1, s2 + 1, w, "lever"); s.leviers.push([u + 1, s2 + 1, w]); }
    for (u, w) in [(-64, -32), (-34, -32), (-50, -50)] { b.n(pu + u, s2 + 1, pw + w, "crate"); }
    // la grille du sud, puis l'escalier vers -44
    for u in pu - 51..=pu - 49 { for y in s2 + 1..=s2 + 3 { b.n(u, y, pw - 29, "iron_bars"); s.grille2.push([u, y, pw - 29]); } }
    escalier(b, [pu - 50, s2 + 1, pw - 28], [0, 1], 4); let s3 = SOLS[2];
    let ouvre3 = |b: &mut B| b.air([pu - 51, s3 + 1, pw - 24], [pu - 49, s3 + 3, pw - 23]);
    // ---- -44 : le noyau d'AION ----
    let (a3, z3) = ([pu - 68, pw - 23], [pu - 30, pw + 18]); salle(b, a3, z3, s3, 4); ouvre3(b);
    // les défenses : quatre tourelles de cristal sur des socles, aux angles du passage
    for (u, w) in [(-60, -14), (-38, -14), (-60, 8), (-38, 8)] { let (u, w) = (pu + u, pw + w); b.n(u, s3 + 1, w, "aether_alloy"); b.n(u, s3 + 2, w, "crystal_violet"); s.tourelles.push([u, s3 + 2, w]); }
    // des piliers où s'abriter
    for (u, w) in [(-55, -6), (-43, -6), (-55, 2), (-43, 2), (-49, -16), (-49, 12)] { b.put([pu + u, s3 + 1, pw + w], [pu + u, s3 + 4, pw + w], "aether_alloy"); }
    // les archives de sécurité, au fond à l'ouest, et le coupe-circuit des défenses
    let (aa, az) = ([pu - 80, pw - 10], [pu - 70, pw + 4]); salle(b, aa, az, s3, 4); b.air([pu - 69, s3 + 1, pw - 4], [pu - 68, s3 + 3, pw - 2]);
    s.archives = [pu - 76, s3 + 1, pw - 3]; b.put([pu - 77, s3 + 1, pw - 3], [pu - 75, s3 + 1, pw - 3], "table"); for w in [pw - 9, pw + 3] { b.put([pu - 79, s3 + 1, w], [pu - 71, s3 + 3, w], "bookshelf"); }
    s.coupe = [pu - 72, s3 + 1, pw - 8]; b.n(s.coupe[0], s.coupe[1], s.coupe[2], "lever"); b.n(pu - 72, s3 + 2, pw - 9, "aether_alloy_circuit");
    // la porte scellée du noyau d'AION, au fond à l'est (la quête 23)
    for w in pw - 4..=pw - 2 { for y in s3 + 1..=s3 + 3 { b.n(pu - 30, y, w, "aether_glass"); s.noyau.push([pu - 30, y, w]); } }
    // derrière elle, la salle du noyau (la quête 23) : une longue salle des machines ; au milieu, le cœur d'AION, une colonne
    // de cristal sur un socle de circuits ; contre le mur est, quatre pupitres (un levier devant un panneau de circuits) :
    // la distribution de l'Éther, l'éclairage et les portes, la sécurité des automates, le confinement du réacteur
    let (an, zn) = ([pu - 28, pw - 14], [pu - 24, pw + 4]); salle(b, an, zn, s3, 5); b.air([pu - 29, s3 + 1, pw - 4], [pu - 29, s3 + 3, pw - 2]);
    b.n(pu - 26, s3 + 1, pw - 5, "aether_alloy_circuit"); for y in s3 + 2..=s3 + 5 { b.n(pu - 26, y, pw - 5, "crystal_violet"); } s.coeur = [pu - 26, s3 + 2, pw - 5];
    for (du, dw) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { b.n(pu - 26 + du, s3, pw - 5 + dw, "aether_rune"); }
    for w in [pw - 12, pw - 9, pw, pw + 3] { b.put([pu - 23, s3 + 1, w], [pu - 23, s3 + 2, w], "aether_alloy_circuit"); b.n(pu - 24, s3 + 1, w, "lever"); s.pupitres.push([pu - 24, s3 + 1, w]); }
    s.naelia = [pu - 27, s3 + 1, pw + 2]; s.salle_noyau = ([an[0], s3 + 1, an[1]], [zn[0], s3 + 5, zn[1]]);
    // l'escalier vers -64, dans le mur est (loin du bord de l'île, au sud)
    escalier(b, [pu - 29, s3 + 1, pw + 10], [1, 0], 3);
    // ---- -64 : le récepteur, une salle en anneau sous la promenade, autour de la chambre énergétique ----
    let s4 = SOLS[3]; couloir(b, [pu - 24, pw + 10], [pu - 18, pw + 10], s4, 3);
    for u in pu - 22..=pu + 22 { for w in pw - 22..=pw + 22 { let d = (((u - pu) * (u - pu) + (w - pw) * (w - pw)) as f64).sqrt();
        if (10.0..=21.5).contains(&d) { b.n(u, s4, w, if (d * 2.0) as i32 % 6 == 0 { "aether_rune" } else { "aether_alloy" }); b.air([u, s4 + 1, w], [u, s4 + 8, w]); }
        else if (21.5..=23.0).contains(&d) || (9.0..10.0).contains(&d) { b.put([u, s4, w], [u, s4 + 9, w], if (9.0..10.0).contains(&d) { "aether_alloy_circuit" } else { "aether_alloy" }); } } }
    // une ouverture vers la chambre énergétique (la colonne de lumière, au centre) : quatre fenêtres de verre d'Éther
    for (du, dw) in [(0, -1), (0, 1), (-1, 0), (1, 0)] { for t in 6..=9 { let (u, w) = (pu + du * t, pw + dw * t); b.put([u - dw.abs(), s4 + 2, w - du.abs()], [u + dw.abs(), s4 + 4, w + du.abs()], "aether_glass"); } }
    for k in 0..8 { let a = k as f64 / 8.0 * std::f64::consts::TAU; let (u, w) = (pu + (a.cos() * 21.0).round() as i32, pw + (a.sin() * 21.0).round() as i32); b.n(u, s4 + 7, w, "wall_lantern"); }
    // le passage de l'escalier à l'anneau, percé à travers la coque du couloir et le mur de l'anneau (bâtis après)
    b.air([pu - 26, s4 + 2, pw + 9], [pu - 26, s4 + 4, pw + 11]); b.put([pu - 25, s4, pw + 9], [pu - 17, s4, pw + 11], "aether_alloy"); b.air([pu - 25, s4 + 1, pw + 9], [pu - 17, s4 + 3, pw + 11]);
    s.sentinelle = [pu, s4 + 1, pw - 16];
    // la quête 24 : les quatre socles des stabilisateurs, devant les quatre fenêtres (un socle de circuits ; le stabilisateur
    // se pose dessus), le pupitre de reconfiguration du Puits (au nord), la place d'Azrael (au sud), et le verre qui ferme le
    // passage pendant le combat
    for (du, dw) in [(0, -1), (1, 0), (0, 1), (-1, 0)] { let (u, w) = (pu + du * 12, pw + dw * 12); b.n(u, s4 + 1, w, "aether_alloy_circuit"); for (a, c) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { b.n(u + a, s4, w + c, "aether_rune"); } s.socles.push([u, s4 + 2, w]); }
    s.console = [pu + 3, s4 + 1, pw - 12]; b.n(pu + 3, s4 + 1, pw - 13, "aether_alloy_circuit"); b.n(pu + 3, s4 + 2, pw - 13, "aether_alloy_circuit"); b.n(s.console[0], s.console[1], s.console[2], "lever");
    s.azrael = [pu, s4 + 1, pw + 15]; for w in pw + 9..=pw + 11 { for y in s4 + 1..=s4 + 3 { s.barrage.push([pu - 19, y, w]); } }
    s.niveaux = [([a1[0], s1 + 1, a1[1]], [z1[0], s1 + 4, z1[1]]),
        ([a2[0], s2 + 1, a2[1]], [z2[0], s2 + 4, z2[1]]), ([a3[0], s3 + 1, a3[1]], [z3[0], s3 + 4, z3[1]]), ([pu - 22, s4 + 1, pw - 22], [pu + 22, s4 + 8, pw + 22])];
    s
}
