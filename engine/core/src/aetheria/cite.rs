//! La capitale d'Aethéria selon le plan directeur (V2.1) : une île d'environ 1 200 × 1 000 blocs, douze quartiers, un millier
//! de bâtiments bâtis d'après les cinquante patrons (`aeth_capitale.rs`).
//!
//! Le plan est un plan cadastral fixe : tout ce qui suit est tiré d'un hachage des coordonnées, jamais au hasard d'une
//! partie ; chaque bâtiment posé est une instance (`Inst`) : son patron, sa variante, son quartier, son emprise, son niveau,
//! son orientation, son accès sur la rue (voir `cadastre()` et `docs/aetheria/cadastre.csv`).
//!
//! L'ordre : les monuments et les lieux des quêtes (le palais, le puits, le portail, l'hôtel du Conseil, les relais), puis,
//! quartier par quartier, les grands édifices au plus près du cœur du quartier, puis les autres le long des rues, façade
//! sur la rue ; enfin les ruelles pavées entre les maisons, les jardins, la verdure et le mobilier des rues.
use super::*;
use crate::aeth_patrons::capitale::Var;

/// L'étendue des cartes de la capitale (local) : u de -RU à RU, w de -RW à RW.
pub(super) const RU: i32 = 640; pub(super) const RW: i32 = 540;
const NU: usize = (2 * RU + 1) as usize; const NW: usize = (2 * RW + 1) as usize;
#[inline] pub(super) fn at(u: i32, w: i32) -> usize { (u + RU) as usize + (w + RW) as usize * NU }
#[inline] pub(super) fn dedans(u: i32, w: i32) -> bool { u > -RU && w > -RW && u < RU && w < RW }

/// Un bâtiment du plan cadastral.
#[derive(Clone, Debug)]
pub struct Inst {
    /** son numéro (I0001…) */ pub num: u32, /** son patron (B02…) ou, pour un lieu des quêtes, son modèle */ pub pat: &'static str, pub var: char,
    /** le nom sous lequel les quêtes le cherchent, s'il en a un */ pub alias: Option<&'static str>,
    /** son quartier (1 à 12) */ pub quartier: u8, /** son emprise (u0, w0, u1, w1 locaux) */ pub r: [i32; 4], /** le niveau de son sol */ pub y: i32,
    pub h: i32, /** sa façade regarde : 0 le sud, 1 l'est, 2 le nord, 3 l'ouest */ pub rot: u8, /** la case de la rue devant sa porte */ pub acces: [i32; 2],
}

/// Ce que bâtit chaque quartier (dans l'ordre de `QUARTIERS`) : le patron et sa part pour 300 bâtiments (répartition du
/// plan, § 14). Le millier de bâtiments de l'île est cette répartition multipliée (les monuments uniques restent seuls,
/// les très grands édifices ne font que doubler).
const BATI: [&[(&str, u32)]; 12] = [
    &[("B02", 3), ("B03", 3)],
    &[("B06", 1), ("B07", 5), ("B05", 5)],
    &[("B08", 13), ("B09", 7), ("B10", 4), ("B11", 4)],
    &[("B12", 12), ("B13", 14), ("B14", 14), ("B15", 12), ("B16", 10), ("B17", 6), ("B18", 8), ("B19", 6), ("B20", 4), ("B21", 1)],
    &[("B22", 10), ("B23", 9), ("B24", 7), ("B25", 5), ("B26", 4), ("B27", 3), ("B28", 5)],
    &[("B21", 8), ("B29", 6), ("B30", 7), ("B31", 5), ("B32", 2), ("B33", 2)],
    &[("B36", 1), ("B35", 2), ("B34", 6), ("B37", 3), ("B31", 2), ("B50", 2)],
    &[("B40", 5), ("B38", 4), ("B39", 10)],
    &[("B41", 1), ("B43", 3), ("B42", 6)],
    &[("B44", 1), ("B45", 1), ("B23", 4), ("B08", 3), ("B24", 2), ("B42", 2)],
    &[("B48", 2), ("B47", 12), ("B46", 7), ("B12", 3)],
    &[("B50", 4)],
];
/// Les monuments qui n'existent qu'une fois.
const UNIQUES: [&str; 5] = ["B06", "B36", "B41", "B44", "B45"];
/// Le multiplicateur de la répartition du plan (300 → environ 1 000).
const MULT: f64 = 3.4;
/// Les variantes de chaque quartier (classique A, populaire B, raffinée C), la première la plus fréquente.
const VARS: [&[Var]; 12] = [&[Var::C, Var::A], &[Var::A, Var::C], &[Var::A, Var::C, Var::A, Var::B], &[Var::B, Var::A, Var::B], &[Var::A, Var::B, Var::C], &[Var::B, Var::A],
    &[Var::A, Var::C], &[Var::A, Var::B], &[Var::C, Var::A], &[Var::A, Var::C], &[Var::B, Var::A], &[Var::A, Var::C]];
/// Le passage laissé entre deux bâtiments voisins : large chez les grands, étroit dans les quartiers populaires.
const MARGE: [i32; 12] = [3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2];
/// Le style des anciens modèles posés dans chaque quartier (voir `aeth_patrons::STYLES`).
const STYLE: [u8; 12] = [0, 0, 0, 1, 2, 6, 3, 4, 5, 3, 1, 6];
/// Les noms sous lesquels les quêtes cherchent un édifice de quartier (la guerre des factions) : le nom, le patron, le
/// quartier ; l'exemplaire le plus proche du cœur du quartier le porte.
const ALIAS: [(&str, &str, usize); 7] = [("maison résidentielle", "B14", 3), ("échoppe d'artisan", "B22", 4), ("centre de recherche", "B34", 6), ("réservoir d'Éther", "B50", 11),
    ("caserne des Gardiens", "B38", 7), ("temple de l'Éther", "B41", 8), ("laboratoire", "B34", 6)];

#[derive(Clone, Copy)]
enum Quoi { P(&'static str, Var), M(&'static str), /** un accès aux galeries : un édicule sur un escalier en colimaçon */ A }
impl Quoi {
    /// La largeur de façade et la profondeur.
    fn dims(&self) -> (i32, i32) { match self { Quoi::A => (9, 9), Quoi::P(id, _) => { let (l, d, _) = crate::aeth_patrons::capitale::patron(id).unwrap().dims; (l, d) } Quoi::M(n) => { let (wd, d, _) = model(n).size; (wd + 2, d + 2) } } }
    fn haut(&self) -> i32 { match self { Quoi::A => 7, Quoi::P(id, _) => crate::aeth_patrons::capitale::patron(id).unwrap().dims.2, Quoi::M(n) => model(n).size.2 } }
}

/// Bâtit le patron `id` (variante `v`), son coin d'origine en `o` (local ; le sol est à o.y - 1), tourné de `rot`, puis lui
/// donne la palette officielle (marbre, or, Éther) — sauf les commerces et les ateliers, qui gardent les matériaux de leurs
/// planches (seules leurs fenêtres s'éclairent, leur or devient du bois).
pub(super) fn bati_patron(b: &mut B, id: &str, v: Var, o: [i32; 3], rot: u8, seed: i32) {
    let depuis = b.p.len(); let mut f = F { b, o, rot, seed, st: 0, flip: None }; f.patron(id, v);
    let metier = ("B21"..="B33").contains(&id);
    for q in &mut b.p[depuis..] { let h = crate::noise::hash_int(q.a[0], q.a[1], q.a[2], 7) as u32; q.id = if metier { crate::aeth_patrons::capitale::metier(q.id, h) } else { crate::aeth_patrons::capitale::officiel(q.id, v, h) }; }
}

/// Les cartes de la capitale, relevées une fois : le niveau de chaque case (-1 hors de l'île, -2 une voie : avenue ou place),
/// ses rues (1 une rue, 3 une ruelle), son quartier, ce qui est pris.
struct Plan { lv: Vec<i8>, way: Vec<u8>, q: Vec<u8>, busy: Vec<bool>, haut: Vec<f32> }
impl Plan {
    fn lvl(&self, u: i32, w: i32) -> i8 { if dedans(u, w) { self.lv[at(u, w)] } else { -1 } }
    /// Une case où l'on peut bâtir : sur l'île, hors des voies et des rues, libre, loin du bord et du gouffre du Puits.
    fn libre(&self, u: i32, w: i32) -> bool { dedans(u, w) && { let i = at(u, w); self.lv[i] >= 0 && self.way[i] == 0 && !self.busy[i] } }
    fn marque(&mut self, r: [i32; 4]) { for w in r[1].max(-RW)..=r[3].min(RW) { for u in r[0].max(-RU)..=r[2].min(RU) { self.busy[at(u, w)] = true; } } }
}

/// Les cartes que la partie garde de la capitale : où l'on marche (le niveau, sinon -1) et où il y a un jardin.
pub(super) static WALK: OnceLock<Vec<i8>> = OnceLock::new();
/// Les amas de roche du bord de l'île : le centre de la grosse boule (local) et la direction du bord (vue du centre).
pub(super) static AMAS: OnceLock<Vec<([i32; 3], f64)>> = OnceLock::new();
/// Les coffres des passages secrets du souterrain (locaux) et le sens du boyau (du mur fissuré vers la cache).
pub(super) static SECRETS: OnceLock<Vec<([i32; 3], [i32; 2])>> = OnceLock::new();
/// Le haut de chaque escalier de terrasse (la case où l'on se tient, locale) et le sens où il descend.
pub(super) static ESCALIERS: OnceLock<Vec<([i32; 3], [i32; 2])>> = OnceLock::new();
static JARDIN: OnceLock<Vec<bool>> = OnceLock::new();
/// Un jardin (de l'herbe, pas du pavé) en (u, w) locaux ?
pub(super) fn jardin(u: i32, w: i32) -> bool { dedans(u, w) && JARDIN.get().is_some_and(|v| v[at(u, w)]) }

/// L'emprise d'un bâtiment (largeur de façade `l`, profondeur `d`) dont la façade regarde `rot` et dont le milieu de la façade
/// est en (u, w) : (u0, w0, u1, w1).
fn emprise(u: i32, w: i32, l: i32, d: i32, rot: u8) -> [i32; 4] {
    let a = l / 2; match rot { 0 => [u - a, w - d + 1, u - a + l - 1, w], 2 => [u - a, w, u - a + l - 1, w + d - 1], 1 => [u - d + 1, w - a, u, w - a + l - 1], _ => [u, w - a, u + d - 1, w - a + l - 1] }
}
/// La direction de la façade : (du, dw).
fn sens(rot: u8) -> (i32, i32) { match rot { 0 => (0, 1), 1 => (1, 0), 2 => (0, -1), _ => (-1, 0) } }

pub(super) fn city(b: &mut B) {
    // ---- les monuments et les lieux des quêtes
    // les trois relais d'Éther des avenues (la quête 21 les rallume)
    crate::crise::bati_relais(&mut |a, z, n| b.put(a, z, n));
    // le palais de l'Éternité, façade au sud, et ses chemins du siège (acte VII)
    let pal = model("palais de l'Éternité"); let (_, o) = place_of(pal, PALACE[0], PALACE[1], 0); put_model(b, pal, o, L5, 0, 1);
    crate::siege::bati_palais(&mut |a, z, n| if n == "air" { b.air(a, z) } else { b.put(a, z, n) });
    // deux colosses gardent le parvis
    for (n, u) in [("colosse de Zeus", PALACE[0] - 21), ("colosse d'Athéna", PALACE[0] + 21)] { let m = model(n); let (_, o) = place_of(m, u, PALACE[1] + 48, 0); put_model(b, m, o, L5, 0, 5); }
    // la table du conseil, sur le parvis (la réunion des cinq dirigeants, quête 25)
    for q in crate::guerre::table_reunion() { b.n(q[0], q[1], q[2], "table"); }
    // le Puits d'Éther (l'ancien, choix du créateur) au milieu de la place, au fond du gouffre
    let pe = model("puits d'Éther"); let (_, peo) = place_of(pe, PLAZA[0], PLAZA[1], 0); put_model(b, pe, peo, L0, 0, 6);
    // le Portail des Mondes, la plate-forme d'arrivée et son escalier, deux fontaines
    put_model(b, model("portail dimensionnel"), [PORTAL_O[0], PORTAL_O[2]], L0, 0, 2);
    let pf = PLATFORM; b.put([pf[0] - 7, L0 + 1, pf[2] - 7], [pf[0] + 7, pf[1] - 1, pf[2] + 7], "marble"); b.put([pf[0] - 8, pf[1] - 1, pf[2] - 8], [pf[0] + 8, pf[1] - 1, pf[2] + 8], "aether_marble");
    for (dx, dz) in [(-8, -8), (8, -8), (-8, 8), (8, 8)] { b.put([pf[0] + dx, pf[1], pf[2] + dz], [pf[0] + dx, pf[1] + 4, pf[2] + dz], "marble"); b.n(pf[0] + dx, pf[1] + 5, pf[2] + dz, "crystal_blue"); b.n(pf[0] + dx, pf[1] + 6, pf[2] + dz, "crystal_blue_point_up_2"); }
    for k in 0..26 { let (z, h2) = (pf[2] - 8 - k, (pf[1] - 1) * 2 - k); for x in pf[0] - 2..=pf[0] + 2 { b.put([x, L0 + 1, z], [x, h2 / 2 - if h2 % 2 == 1 { 0 } else { 1 }, z], "marble"); if h2 % 2 == 1 { b.n(x, h2 / 2, z, "marble_slab"); } } }
    for (u, w) in [(ARRIVEE[0] - 22, ARRIVEE[1] + 24), (ARRIVEE[0] + 22, ARRIVEE[1] + 24)] { let m = model("fontaine des dieux"); let (_, o) = place_of(m, u, w, 2); put_model(b, m, o, L0, 2, 3); }

    // ---- les cartes
    let mut pl = Plan { lv: vec![-1; NU * NW], way: vec![0; NU * NW], q: vec![0; NU * NW], busy: vec![false; NU * NW], haut: vec![0.0; NU * NW] };
    for w in -RW..=RW { for u in -RU..=RU { let (fu, fw) = (u as f64 + 0.5, w as f64 + 0.5); let i = at(u, w);
        let Some((t, voie)) = capital_top(fu, fw) else { continue }; pl.haut[i] = t as f32;
        // une marge au bord de l'île (le rempart, la promenade)
        if fu.hypot(fw) > capital_r(fw.atan2(fu)) - 5.0 { pl.lv[i] = -2; continue; }
        pl.lv[i] = if voie { -2 } else { t as i8 }; pl.q[i] = quartier_de(fu, fw) as u8;
        if !voie { pl.way[i] = match street(u, w) { 2 => 1, 1 => 3, _ => 0 }; } } }
    // ce qui est déjà pris : le palais et son parvis, le gouffre du Puits, la place d'arrivée et la plate-forme, les relais
    pl.marque([PALACE[0] - 62, PALACE[1] - 60, PALACE[0] + 62, PALACE[1] + 60]);
    for w in -90..=90 { for u in -90..=90 { if (u as f64 + 0.5).hypot(w as f64 + 0.5) < GOUFFRE_R + 3.0 { pl.busy[at(u, w)] = true; } } }
    pl.marque([ARRIVEE[0] - 60, ARRIVEE[1] - 45, ARRIVEE[0] + 60, ARRIVEE[1] + 60]);
    for r in crate::crise::relais() { pl.marque([r[0] - 3, r[2] - 3, r[0] + 3, r[2] + 3]); }
    // l'hôtel du Conseil (l'ancien, la quête « Les secrets du Conseil » s'y joue), sur un soubassement de marbre
    { let hc = model("hôtel du Conseil"); let (hcr, hco) = place_of(hc, HALL_CONSEIL[0], HALL_CONSEIL[1], 1);
        let hy = (hcr[1]..=hcr[3]).flat_map(|w| (hcr[0]..=hcr[2]).map(move |u| (u, w))).filter_map(|(u, w)| capital_top(u as f64 + 0.5, w as f64 + 0.5).map(|t| t.0 as i32)).max().unwrap_or(L3);
        for w in hcr[1]..=hcr[3] { for u in hcr[0]..=hcr[2] { if let Some((t, _)) = capital_top(u as f64 + 0.5, w as f64 + 0.5) { if (t as i32) < hy { b.put([u, t as i32 + 1, w], [u, hy, w], if (u + w) % 5 == 0 { "aether_carved" } else { "aether_marble" }); } } } }
        put_model(b, hc, hco, hy, 1, 7); HOUSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed); pl.marque([hcr[0] - 2, hcr[1] - 2, hcr[2] + 2, hcr[3] + 2]);
        b.cad.push(Inst { num: 0, pat: "hôtel du Conseil", var: '-', alias: None, quartier: 2, r: hcr, y: hy, h: hc.size.2, rot: 1, acces: [hcr[2] + 1, (hcr[1] + hcr[3]) / 2] }); }

    // ---- les façades possibles : une case libre au bord d'une rue ou d'une voie, la façade tournée vers elle
    let mut fronts: Vec<Vec<(i32, i32, u8)>> = vec![Vec::new(); 12];
    for w in -RW + 1..RW { for u in -RU + 1..RU { if !pl.libre(u, w) { continue; }
        for rot in 0..4u8 { let (du, dw) = sens(rot); let j = at(u + du, w + dw); if pl.lv[j] == -2 && pl.haut[j] > 0.0 && (pl.haut[j] - pl.lv[at(u, w)] as f32).abs() <= 1.5 || pl.way[j] != 0 && pl.lv[j] == pl.lv[at(u, w)] { fronts[pl.q[at(u, w)] as usize].push((u, w, rot)); } } } }

    // ---- les bâtiments
    let mut num = 1u32; let mut seed = 2000;
    // essaie de poser `quoi` sur la façade (u, w, rot) ; rend l'instance posée
    let pose = |b: &mut B, pl: &mut Plan, quoi: Quoi, qk: usize, (u, w, rot): (i32, i32, u8), num: &mut u32, seed: &mut i32| -> bool {
        let (l, d) = quoi.dims(); let r = emprise(u, w, l, d, rot); let g = MARGE[qk];
        // la marge sur les côtés et à l'arrière (pas devant : la façade borde la rue)
        let (du, dw) = sens(rot); let m = [if du == -1 { 0 } else { g }, if dw == -1 { 0 } else { g }, if du == 1 { 0 } else { g }, if dw == 1 { 0 } else { g }];
        let rm = [r[0] - m[0], r[1] - m[1], r[2] + m[2], r[3] + m[3]];
        // un tri rapide sur neuf points avant de tout parcourir
        for (a, c) in [(r[0], r[1]), (r[2], r[1]), (r[0], r[3]), (r[2], r[3]), ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2), (r[0], (r[1] + r[3]) / 2), (r[2], (r[1] + r[3]) / 2), ((r[0] + r[2]) / 2, r[1]), ((r[0] + r[2]) / 2, r[3])] { if !pl.libre(a, c) { return false; } }
        let mut top = -1i8; let mut n_top = 0; let mut n = 0;
        for c in rm[1]..=rm[3] { for a in rm[0]..=rm[2] { if !pl.libre(a, c) { return false; } } }
        for c in r[1]..=r[3] { for a in r[0]..=r[2] { let v = pl.lvl(a, c); if v > top { top = v; n_top = 0; } if v == top { n_top += 1; } n += 1; } }
        // sur un seul niveau, ou à cheval sur un mur de terrasse (les deux tiers au moins en haut, le reste une terrasse plus
        // bas) : un soubassement de marbre monte alors jusqu'au sol du bâtiment
        if n_top * 3 < n * 2 { return false; }
        for c in r[1]..=r[3] { for a in r[0]..=r[2] { let v = pl.lvl(a, c) as i32; if v != top as i32 && v != top as i32 - STEP { return false; } } }
        // la porte donne sur la rue, au même niveau
        let (fu, fw) = (u + du, w + dw);
        if !dedans(fu, fw) { return false; } let j = at(fu, fw); let ok = if pl.lv[j] == -2 { pl.haut[j] > 0.0 && (pl.haut[j] - top as f32).abs() <= 1.5 } else { pl.way[j] != 0 && pl.lv[j] == top || pl.lv[j] == top && !pl.busy[j] };
        if !ok { return false; }
        let y = top as i32;
        for c in r[1]..=r[3] { for a in r[0]..=r[2] { let v = pl.lvl(a, c) as i32; if v < y { b.put([a, v + 1, c], [a, y, c], if (a + c) % 5 == 0 { "aether_carved" } else { "aether_marble" }); } } }
        let o = match rot { 0 => [r[0], y + 1, r[1]], 1 => [r[0], y + 1, r[3]], 2 => [r[2], y + 1, r[3]], _ => [r[2], y + 1, r[1]] };
        let (pat, var) = match quoi { Quoi::P(id, v) => { bati_patron(b, id, v, o, rot, *seed); (id, match v { Var::A => 'A', Var::B => 'B', Var::C => 'C' }) }
            Quoi::A => { edicule(Some(&mut *b), r, y, rot); ("accès aux galeries", '-') }
            Quoi::M(n) => { let mm = model(n); let (cu, cw) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2); let (_, oo) = place_of(mm, cu, cw, rot); put_model_st(b, mm, oo, y, rot, *seed, STYLE[qk]); (n, '-') } };
        HOUSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        b.cad.push(Inst { num: *num, pat, var, alias: None, quartier: qk as u8 + 1, r, y, h: quoi.haut(), rot, acces: [fu, fw] }); *num += 1; *seed += 1;
        pl.marque(r); true
    };
    // les lieux des quêtes : la résidence du héros (une maison au toit-jardin, à l'ouest du palais), l'hospice (près de la
    // place du Puits)
    for (n, qk, pres) in [("maison au toit-jardin", 0usize, [PALACE[0] - 100, PALACE[1] + 40]), ("hospice", 11, [PLAZA[0] + 60, PLAZA[1] + 110])] {
        let mut c: Vec<(i32, i32, u8)> = fronts.iter().flatten().copied().filter(|f| pl.libre(f.0, f.1)).collect();
        c.sort_by_key(|f| (f.0 - pres[0]).pow(2) + (f.1 - pres[1]).pow(2)); c.truncate(4000);
        for f in c { let n0 = (b.p.len(), b.placed.len());
            if !pose(b, &mut pl, Quoi::M(n), qk, f, &mut num, &mut seed) { continue; }
            // la résidence du héros doit avoir une chambre (son ameublement dépend de l'endroit) : sinon, on la pose ailleurs
            if n == "maison au toit-jardin" && !b.p[n0.0..].iter().any(|q| crate::blocks::BLOCKS[q.id as usize].name.starts_with("bed")) {
                let i = b.cad.pop().unwrap(); b.p.truncate(n0.0); b.placed.truncate(n0.1); num -= 1; HOUSES.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                for w in i.r[1]..=i.r[3] { for u in i.r[0]..=i.r[2] { pl.busy[at(u, w)] = false; } } continue; }
            break; } }
    // les accès aux galeries souterraines : un édicule aux quatre coins de l'anneau souterrain et au bout de chaque branche
    let cibles = cibles_galeries();
    for c in &cibles { let mut f: Vec<(i32, i32, u8)> = fronts.iter().flatten().copied().filter(|f| pl.libre(f.0, f.1) && (f.0 - c[0]).abs() < 60 && (f.1 - c[1]).abs() < 60).collect();
        f.sort_by_key(|f| (f.0 - c[0]).pow(2) + (f.1 - c[1]).pow(2));
        for f in f { let qk = pl.q[at(f.0, f.1)] as usize; if pose(b, &mut pl, Quoi::A, qk, f, &mut num, &mut seed) { break; } } }
    // quartier par quartier (le quartier énergétique d'abord : ses stations bordent l'anneau du gouffre)
    for qk in [11, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
        let vars = VARS[qk]; let var = |h: f64| vars[((h * vars.len() as f64) as usize).min(vars.len() - 1)];
        let mut reste: Vec<(&'static str, u32)> = BATI[qk].iter().map(|&(p, n)| { let (l, d, _) = crate::aeth_patrons::capitale::patron(p).unwrap().dims;
            (p, if UNIQUES.contains(&p) { 1 } else if l * d >= 700 { n * 2 } else { (n as f64 * MULT).round() as u32 }) }).collect();
        // les grands édifices d'abord, au plus près du cœur du quartier
        let c0 = QUARTIERS[qk].2; let mut proches = fronts[qk].clone(); proches.sort_by_key(|f| (f.0 - c0[0]).pow(2) + (f.1 - c0[1]).pow(2));
        let mut grands: Vec<usize> = (0..reste.len()).filter(|&k| { let (l, d, _) = crate::aeth_patrons::capitale::patron(reste[k].0).unwrap().dims; l * d >= 500 }).collect();
        grands.sort_by_key(|&k| { let (l, d, _) = crate::aeth_patrons::capitale::patron(reste[k].0).unwrap().dims; -(l * d) });
        for k in grands { let mut fails = 0; while reste[k].1 > 0 && fails < 1 { let mut fait = false;
            for &f in &proches { if !pl.libre(f.0, f.1) { continue; } if pose(b, &mut pl, Quoi::P(reste[k].0, var(hash_float(f.0, f.1, 151, 1))), qk, f, &mut num, &mut seed) { reste[k].1 -= 1; fait = true; break; } }
            if !fait { fails += 1; } } }
        // puis le reste, le long des rues : chaque façade possible, dans un ordre tiré une fois pour toutes, essaie les
        // patrons qui restent à poser, à partir de l'un d'eux tiré lui aussi
        let mut ordre = if qk == 11 { fronts.iter().flatten().copied().filter(|f| (f.0 as f64).hypot(f.1 as f64) < 210.0).collect() } else { fronts[qk].clone() }; ordre.sort_by_key(|f| (hash_float(f.0 / 3, f.1 / 3, 153, 1) * 1e6) as i64);
        for &f in &ordre { if !pl.libre(f.0, f.1) { continue; } let types: Vec<usize> = (0..reste.len()).filter(|&k| reste[k].1 > 0).collect(); if types.is_empty() { break; }
            let s = (hash_float(f.0, f.1, 155, 1) * types.len() as f64) as usize;
            for t in 0..types.len() { let k = types[(s + t) % types.len()]; if pose(b, &mut pl, Quoi::P(reste[k].0, var(hash_float(f.0, f.1, 157, 1))), qk, f, &mut num, &mut seed) { reste[k].1 -= 1; break; } } }
        if std::env::var("AETH_COMPTE").is_ok() { eprintln!("{} reste {:?}", QUARTIERS[qk].1, reste); }
        // les quartiers populaires (résidentiel, commerçant, artisanal, agricole, culturel) se serrent : on y comble les
        // façades encore libres avec leurs bâtiments ordinaires ; les quartiers nobles gardent leurs jardins
        // (les quartiers nobles, à moitié : un îlot sur deux reste un jardin)
        if qk != 11 {
            let noble = ![3, 4, 5, 9, 10].contains(&qk);
            let ordinaires: Vec<&'static str> = BATI[qk].iter().map(|x| x.0).filter(|p| !UNIQUES.contains(p) && { let (l, d, _) = crate::aeth_patrons::capitale::patron(p).unwrap().dims; l * d < if noble { 800 } else { 500 } }).collect();
            if ordinaires.is_empty() { continue; }
            for &f in &ordre { if !pl.libre(f.0, f.1) || noble && hash_float(f.0.div_euclid(36), f.1.div_euclid(31), 163, 1) < if qk == 0 { 0.5 } else { 0.12 } { continue; } let s = (hash_float(f.0, f.1, 159, 1) * ordinaires.len() as f64) as usize;
                for t in 0..ordinaires.len() { if pose(b, &mut pl, Quoi::P(ordinaires[(s + t) % ordinaires.len()], var(hash_float(f.0, f.1, 161, 1))), qk, f, &mut num, &mut seed) { break; } } } }
    }
    // ---- les cœurs d'îlots : derrière les façades sur rue, de petites maisons et des ateliers se
    // serrent autour de cours, chacun relié à la rue par un passage pavé qu'aucun bâtiment ne viendra ensuite boucher
    let mut sentier = vec![false; NU * NW];
    { let mut cands: Vec<(i32, i32, u8)> = Vec::new();
        for w in (-RW + 2..RW - 2).step_by(2) { for u in (-RU + 2..RU - 2).step_by(2) { if !pl.libre(u, w) { continue; } let q = pl.q[at(u, w)] as usize;
            // (les quartiers populaires partout ; les quartiers nobles, sauf un îlot sur trois qui garde son jardin ; ni le royal, ni l'institutionnel, ni l'énergétique)
            if [0usize, 1, 11].contains(&q) || [2usize, 6, 7, 8].contains(&q) && hash_float(u.div_euclid(36), w.div_euclid(31), 177, 1) < 0.33 { continue; }
            for rot in 0..4u8 { let (du, dw) = sens(rot); if pl.libre(u + du, w + dw) && pl.lv[at(u + du, w + dw)] == pl.lv[at(u, w)] { cands.push((u, w, rot)); } } } }
        cands.sort_by_key(|f| (hash_float(f.0, f.1 + 7 * f.2 as i32, 171, 1) * 1e6) as i64);
        let mut seen = vec![0u32; NU * NW]; let mut tour = 0u32;
        for f in cands { if !pl.libre(f.0, f.1) { continue; } let qk = pl.q[at(f.0, f.1)] as usize;
            let ord: Vec<&'static str> = BATI[qk].iter().map(|x| x.0).filter(|p| !UNIQUES.contains(p) && { let (l, d, _) = crate::aeth_patrons::capitale::patron(p).unwrap().dims; l * d < if [2usize, 6, 7, 8].contains(&qk) { 800 } else { 500 } }).collect();
            if ord.is_empty() { continue; } let (du, dw) = sens(f.2); let (fu, fw) = (f.0 + du, f.1 + dw); let y = pl.lv[at(fu, fw)];
            let s0 = (hash_float(f.0, f.1, 173, 1) * ord.len() as f64) as usize;
            for t in 0..ord.len() { let pat = ord[(s0 + t) % ord.len()]; let (l, d, _) = crate::aeth_patrons::capitale::patron(pat).unwrap().dims; let r = emprise(f.0, f.1, l, d, f.2);
                let g = MARGE[qk]; let rm = [r[0] - g, r[1] - g, r[2] + g, r[3] + g];
                // le chemin vers la rue (au même niveau), sans passer sous le bâtiment ni le long de ses murs
                tour += 1; let mut file = std::collections::VecDeque::from([(fu, fw)]); let mut venu: std::collections::HashMap<(i32, i32), (i32, i32)> = Default::default(); seen[at(fu, fw)] = tour; let mut fin = None; let mut n = 0;
                while let Some((a, c)) = file.pop_front() { n += 1; if n > 2500 { break; }
                    if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(da, dc)| { let (x, z) = (a + da, c + dc); dedans(x, z) && { let j = at(x, z); (pl.way[j] != 0 && pl.lv[j] == y && !pl.busy[j]) || (pl.lv[j] == -2 && pl.haut[j] > 0.0 && (pl.haut[j] - y as f32).abs() <= 1.5) } }) { fin = Some((a, c)); break; }
                    for (da, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let (x, z) = (a + da, c + dc);
                        if !pl.libre(x, z) || pl.lv[at(x, z)] != y || seen[at(x, z)] == tour || (x >= rm[0] && x <= rm[2] && z >= rm[1] && z <= rm[3]) { continue; }
                        seen[at(x, z)] = tour; venu.insert((x, z), (a, c)); file.push_back((x, z)); } }
                let Some(mut c) = fin else { break }; // (pas de chemin depuis ce seuil : un autre seuil)
                if !pose(b, &mut pl, Quoi::P(pat, VARS[qk][((hash_float(f.0, f.1, 175, 1) * VARS[qk].len() as f64) as usize).min(VARS[qk].len() - 1)]), qk, f, &mut num, &mut seed) { continue; }
                loop { let i = at(c.0, c.1); pl.busy[i] = true; sentier[i] = true; let yy = pl.lv[i] as i32; b.n(c.0, yy, c.1, "setts"); match venu.get(&c) { Some(&p) => c = p, None => break } }
                break; } } }
    // les noms que cherchent les quêtes
    for (nom, pat, qk) in ALIAS { let c0 = QUARTIERS[qk].2;
        if let Some(i) = (0..b.cad.len()).filter(|&i| b.cad[i].pat == pat && b.cad[i].quartier as usize == qk + 1 && b.cad[i].alias.is_none()).min_by_key(|&i| { let r = b.cad[i].r; ((r[0] + r[2]) / 2 - c0[0]).pow(2) + ((r[1] + r[3]) / 2 - c0[1]).pow(2) }) { b.cad[i].alias = Some(nom); } }
    souterrain(b); logements(b, &mut pl);
    if std::env::var("AETH_COMPTE").is_ok() { let mut c: std::collections::BTreeMap<&str, i32> = Default::default(); for i in &b.cad { *c.entry(i.pat).or_default() += 1; } for (k, n) in c { eprintln!("{n:4} {k}"); } eprintln!("{} bâtiments", b.cad.len()); }

    // ---- les escaliers : là où une rue ou une ruelle bute sur un mur de terrasse et reprend huit blocs plus bas, un escalier
    // de marbre de toute sa largeur descend contre le mur (huit marches, posées sur la rue d'en bas) ; la balustrade du haut
    // s'ouvre
    let mut escaliers = 0; let mut departs: Vec<([i32; 3], [i32; 2])> = Vec::new();
    for w in -RW + 12..RW - 12 { for u in -RU + 12..RU - 12 { let i = at(u, w); if pl.way[i] == 0 || pl.lv[i] < 0 || pl.busy[i] { continue; } let y = pl.lv[i] as i32;
        for (du, dw) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            if !(1..=10).all(|k| { let q = at(u + du * k, w + dw * k); pl.way[q] != 0 && pl.lv[q] as i32 == y - STEP && !pl.busy[q] }) { continue; }
            let f: u8 = match (-du, -dw) { (0, 1) => 0, (1, 0) => 1, (0, -1) => 2, _ => 3 }; let marche = crate::shapes::variant(id("aether_marble_stairs"), f, false, false, false);
            for k in 1..=8 { let (a, c) = (u + du * k, w + dw * k); let top = y - k + 1;
                if top - 1 > y - STEP { b.put([a, y - STEP + 1, c], [a, top - 1, c], "aether_marble"); }
                b.put_id([a, top, c], [a, top, c], marche); b.air([a, top + 1, c], [a, top + 3, c]); pl.busy[at(a, c)] = true; }
            b.air([u, y + 1, w], [u, y + 3, w]); escaliers += 1; departs.push(([u, y + 1, w], [du, dw])); } } }
    let _ = ESCALIERS.set(departs);
    if std::env::var("AETH_COMPTE").is_ok() { eprintln!("{escaliers} marches de départ d'escalier"); }
    // ---- les ruelles : là où deux bâtiments ne laissent entre eux qu'un passage de deux à cinq blocs, on le pave
    let (lv, way) = (&pl.lv, &pl.way); let lvl = |u: i32, w: i32| if dedans(u, w) { lv[at(u, w)] } else { -1 };
    let mut alley = vec![false; NU * NW];
    for w in -RW + 6..RW - 6 { for u in -RU + 6..RU - 6 { let i = at(u, w); if lv[i] < 0 || pl.busy[i] || way[i] != 0 { continue; }
        let hit = |du: i32, dw: i32| (1..=5).find(|k| { let j = at(u + du * k, w + dw * k); pl.busy[j] || way[j] != 0 || lv[j] == -2 }).map_or(99, |k| k);
        if hit(1, 0) + hit(-1, 0) <= 7 || hit(0, 1) + hit(0, -1) <= 7 { alley[i] = true; } } }
    for i in 0..NU * NW { if sentier[i] { alley[i] = true; } }
    let mut busy = pl.busy.clone();
    // la verdure : au bord de chaque terrasse, des cyprès en rang et du lierre qui pend le long du mur ; dans les jardins (ce
    // qui reste libre au cœur des îlots), des cerisiers en fleurs, des cyprès, des massifs de fleurs d'une même couleur
    let free_cell = |busy: &Vec<bool>, u: i32, w: i32, y: i8| lvl(u, w) == y && y >= 0 && !busy[at(u, w)] && way[at(u, w)] == 0 && !alley[at(u, w)];
    for w in -RW + 4..RW - 4 { for u in -RU + 4..RU - 4 { let y = lvl(u, w); if y < 0 || !free_cell(&busy, u, w, y) { continue; }
        let low = (1..=3).find_map(|k| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().find(|(a, c)| { let l = lvl(u + a * k, w + c * k); l >= 0 && l < y - 3 }).map(|d| (k, *d)));
        let Some((k, (da, db))) = low else { continue }; let y = y as i32; let h = hash_float(u, w, 31, 1);
        if k == 2 && (u * 3 + w * 5).rem_euclid(9) == 0 { cypress(b, u, y + 1, w, h); busy[at(u, w)] = true; }
        else if k == 1 && h < 0.5 { let lo = lvl(u + da, w + db) as i32; let n = 2 + (h * 12.0) as i32; b.put([u + da, (y - n).max(lo + 1), w + db], [u + da, y - 1, w + db], "vine"); }
    } }
    let mut w = -RW + 3; while w < RW - 3 { let mut u = -RU + 3 + (w / 6 % 2) * 3; while u < RU - 3 {
        let y = lvl(u, w); let h = hash_float(u, w, 37, 1);
        if y >= 0 && h < 0.55 && (-2..=2).all(|dw| (-2..=2).all(|du| free_cell(&busy, u + du, w + dw, y))) {
            if h < 0.12 { cypress(b, u, y as i32 + 1, w, h); } else { blossom(b, u, y as i32 + 1, w, h); } for dw in -2..=2 { for du in -2..=2 { busy[at(u + du, w + dw)] = true; } } }
        u += 6; } w += 6; }
    for w in -RW + 1..RW { for u in -RU + 1..RU { let y = lvl(u, w); if y < 0 || !free_cell(&busy, u, w, y) { continue; }
        let h = hash_float(u, w, 53, 1); if h > 0.12 { continue; } /* (des fleurs semées, pas des massifs : moins lourd à dessiner, plus lisible) */
        let c = ((noise().n2(u as f64 / 6.0, w as f64 / 6.0) * 0.5 + 0.5) * 5.0) as usize; b.n(u, y as i32 + 1, w, ["pink_flower", "gentian", "lupine", "edelweiss", "pink_flower"][c.min(4)]); } }
    // le mobilier des rues : contre un bâtiment, de loin en loin, un réverbère, un banc entre deux pots de fleurs, une fougère
    let mut deco = vec![false; NU * NW];
    for w in -RW + 5..RW - 5 { for u in -RU + 5..RU - 5 { let i = at(u, w); let y = lv[i]; if y < 0 || busy[i] || way[i] == 0 { continue; }
        let h = hash_float(u, w, 211, 1); if h > 0.12 { continue; }
        let rue = |busy: &Vec<bool>, a: i32, c: i32| { let j = at(a, c); lv[j] == y && !busy[j] && way[j] != 0 };
        let Some(&(du, dw)) = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().find(|(a, c)| busy[at(u + a, w + c)] && rue(&busy, u - a, w - c) && rue(&busy, u - 2 * a, w - 2 * c)) else { continue };
        if (-4..=4).any(|a| (-4..=4).any(|c| deco[at(u + a, w + c)])) { continue; }
        let (y, k) = (y as i32, hash_float(u, w, 213, 1));
        if k < 0.4 { b.n(u, y + 1, w, "aether_carved"); b.put([u, y + 2, w], [u, y + 3, w], "stone_pillar"); b.n(u, y + 4, w, "lantern"); }
        else if k < 0.65 { b.n(u, y + 1, w, "bench"); for s in [1, -1] { let (a, c) = (u + dw * s, w + du * s); if rue(&busy, a, c) && busy[at(a + du, c + dw)] { b.n(a, y + 1, c, if (u + w) % 2 == 0 { "flower_pot" } else { "potted_fern" }); busy[at(a, c)] = true; deco[at(a, c)] = true; } } }
        else { b.n(u, y + 1, w, "potted_fern"); }
        busy[i] = true; deco[i] = true; } }
    // où l'on marche : les rues et les ruelles laissées libres, les passages pavés entre les bâtiments ; les jardins : ce qui
    // reste libre au cœur des îlots
    let _ = WALK.set((0..NU * NW).map(|i| if lv[i] >= 0 && (alley[i] || (way[i] != 0 && !busy[i])) { lv[i] } else { -1 }).collect());
    let _ = JARDIN.set((0..NU * NW).map(|i| lv[i] >= 0 && way[i] == 0 && !alley[i] && !pl.busy[i]).collect());
    // les cascades d'Éther : des rideaux de lumière qui tombent du bord dans l'abîme, loin des ponts
    for k in 0..16 { let a = k as f64 * 0.39 + 0.2; let r = capital_r(a) + 1.0; let (x, z) = ((a.cos() * r) as i32, (a.sin() * r) as i32);
        if (0..4).any(|kk| { let p = bridge_pt(kk, bridge_start(kk), 0); ((p[0] - x) as f64).hypot((p[1] - z) as f64) < 40.0 }) || ((x - ARRIVEE[0]) as f64).hypot((z - ARRIVEE[1]) as f64) < 80.0 { continue; }
        let top = capital_top(a.cos() * (r - 8.0), a.sin() * (r - 8.0)).map_or(L0, |t| t.0 as i32);
        for dx in -2..=2 { b.put([x + dx, 4, z], [x + dx, top - 3, z], "light_beam"); } }
    // de petits amas de roche au bord de l'île, de loin en loin : deux ou trois boules de pierre, d'ardoise, de granit, de
    // mousse, à cheval sur le bord de la falaise (posées sur elle, un peu en surplomb), jamais devant un pont, la place
    // d'arrivée ni une cascade
    let pierres = ["stone", "stone", "slate", "granite", "mossy_stone", "stone", "aether_vein"];
    let n = (capital_r(0.0) * std::f64::consts::TAU / 38.0) as i32; let mut amas: Vec<([i32; 3], f64)> = Vec::new();
    for k in 0..n { if hash_float(k, 0, 401, 1) < 0.45 { continue; }
        let a = (k as f64 + 0.3 + 0.4 * hash_float(k, 1, 401, 1)) / n as f64 * std::f64::consts::TAU; let r = capital_r(a);
        let (x, z) = ((a.cos() * r) as i32, (a.sin() * r) as i32);
        if (0..4).any(|kk| { let p = bridge_pt(kk, bridge_start(kk), 0); ((p[0] - x) as f64).hypot((p[1] - z) as f64) < 30.0 }) || ((x - ARRIVEE[0]) as f64).hypot((z - ARRIVEE[1]) as f64) < 90.0 { continue; }
        if (0..16).any(|c| { let b2 = c as f64 * 0.39 + 0.2; ((b2 - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI).abs() * r < 12.0 }) { continue; }
        let Some((t, _)) = capital_top(a.cos() * (r - 7.0), a.sin() * (r - 7.0)) else { continue }; let t = t as i32;
        // la grosse boule, en bord de falaise, puis une ou deux plus petites de part et d'autre, plus haut ou en dessous
        let (tu, tw) = (-a.sin(), a.cos()); let h = |i: i32| hash_float(k, i, 403, 1);
        let mut boules = vec![(r - 1.0, 0.0, t as f64 - 1.0, 2.6 + 1.6 * h(2))]; amas.push(([(a.cos() * (r - 1.0)) as i32, t, (a.sin() * (r - 1.0)) as i32], a));
        for j in 0..1 + (h(3) * 2.0) as i32 { let s = if j == 0 { 1.0 } else { -1.0 }; boules.push((r - 2.5 + 2.0 * h(4 + j), s * (2.5 + 2.0 * h(6 + j)), t as f64 - 2.0 + 3.5 * h(8 + j), 1.6 + 1.2 * h(10 + j))); }
        for (rr, lat, cy, ray) in boules { let (cu, cw) = (a.cos() * rr + tu * lat, a.sin() * rr + tw * lat); let ri = ray.ceil() as i32 + 1;
            for dw in -ri..=ri { for du in -ri..=ri { let (u, w) = (cu.round() as i32 + du, cw.round() as i32 + dw); let d2 = (u as f64 + 0.5 - cu).powi(2) + (w as f64 + 0.5 - cw).powi(2);
                if d2 > ray * ray { continue; } let hh = (ray * ray - d2).sqrt() * (0.8 + 0.3 * hash_float(u, w, 405, 1)); let (y0, y1) = ((cy - hh * 0.9).round() as i32, (cy + hh * 0.7).round() as i32); if y1 < y0 { continue; }
                // (rien ne pend dans le vide : chaque colonne descend jusqu'au dessus de l'île, ou jusque dans sa falaise)
                let y0 = if capital_top(u as f64 + 0.5, w as f64 + 0.5).is_some() { y0.min(t) } else { y0 };
                b.put([u, y0, w], [u, y1, w], pierres[(hash_float(u, w, 407, 1) * pierres.len() as f64) as usize % pierres.len()]); } } } }
    let _ = AMAS.set(amas);
    // les îlots : des rochers flottants autour de la cité, couverts d'herbe, certains avec un arbre
    for (i, l) in islets().iter().enumerate() { let h = hash_float(i as i32, 0, 41, 1); if l.r > 9.0 { if h < 0.5 { cypress(b, l.c[0], l.y + 1, l.c[1], h); } else { blossom(b, l.c[0], l.y + 1, l.c[1], h); } } }
}

// ------------------------------------------------------------------------------------------------ le réseau souterrain
/// Le sol des galeries (on y marche un bloc plus haut ; le plafond est à `GAL_Y + 5`, sous la terrasse la plus basse).
pub const GAL_Y: i32 = 14;
/// Le demi-côté de l'anneau souterrain (un carré autour du Puits, hors des Profondeurs).
const ANNEAU: i32 = 110;
/// Les bouts des branches : sous les avenues qui rayonnent du Puits, à quarante-cinq blocs du bord ; et sous l'axe
/// monumental, au nord jusqu'aux institutions (pas sous le palais), au sud jusqu'à la place d'arrivée.
fn bouts() -> Vec<[i32; 2]> {
    let mut v: Vec<[i32; 2]> = VOIES.iter().filter(|x| x.2 == 1).map(|(_, b, _)| { let a = b[1].atan2(b[0]); let r = capital_r(a) - 45.0; [(a.cos() * r) as i32, (a.sin() * r) as i32] }).collect();
    v.push([0, PALACE[1] + 72]); v.push([0, ARRIVEE[1] - 50]); v
}
/// Où poser les édicules d'accès : les quatre coins de l'anneau, le bout de chaque branche.
/// (À l'écart des galeries elles-mêmes, pour qu'aucune ne passe sous un escalier : un couloir les relie.)
fn cibles_galeries() -> Vec<[i32; 2]> { let e = ANNEAU + 18; let mut v = vec![[-e, -e], [e, -e], [-e, e], [e, e]];
    v.extend(bouts().into_iter().map(|t| { let l = ((t[0] * t[0] + t[1] * t[1]) as f64).sqrt(); let k = (l - 16.0) / l; [(t[0] as f64 * k) as i32 + if t[0].abs() > t[1].abs() { 0 } else { 14 }, (t[1] as f64 * k) as i32 + if t[0].abs() > t[1].abs() { 14 } else { 0 }] })); v }
/// Le départ d'une branche sur l'anneau, et le coude de son tracé (d'abord le long de u, puis de w).
fn trace(t: [i32; 2]) -> ([i32; 2], [i32; 2]) { let s = [t[0].clamp(-ANNEAU, ANNEAU), t[1].clamp(-ANNEAU, ANNEAU)];
    let s = if s[0].abs() < ANNEAU && s[1].abs() < ANNEAU { if t[0].abs() > t[1].abs() { [ANNEAU * t[0].signum(), s[1]] } else { [s[0], ANNEAU * t[1].signum()] } } else { s };
    if s[0].abs() == ANNEAU { (s, [t[0], s[1]]) } else { (s, [s[0], t[1]]) } }

/// Un édicule d'accès (emprise `r`, sol `y`, porte vers `rot`) : un pavillon de marbre fermé sur trois côtés, et dedans un
/// escalier en colimaçon autour d'un noyau de marbre, de seize marches par tour, jusqu'au sol des galeries. Rend la case
/// du bas de l'escalier et la direction par où l'on en sort. Avec `b` à `None`, ne bâtit rien (le calcul seul).
fn edicule(mut b: Option<&mut B>, r: [i32; 4], y: i32, rot: u8) -> ([i32; 2], (i32, i32)) {
    let (cu, cw) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2); let (du, dw) = sens(rot);
    // l'anneau de 5 × 5 autour du noyau, dans l'ordre, à partir de la case devant la porte
    let mut ring: Vec<(i32, i32)> = Vec::new(); for k in -2..2 { ring.push((k, -2)); } for k in -2..2 { ring.push((2, k)); } for k in -2..2 { ring.push((-k, 2)); } for k in -2..2 { ring.push((-2, -k)); }
    let s0 = ring.iter().position(|&c| c == (2 * du, 2 * dw)).unwrap_or(0); ring.rotate_left(s0);
    let mut marches: Vec<((i32, i32), i32, u8)> = Vec::new(); let mut k = 1usize;
    loop { let top = y - k as i32; if top < GAL_Y { break; } let c = ring[k % 16]; let p = ring[(k - 1) % 16];
        let f: u8 = match (p.0 - c.0, p.1 - c.1) { (0, 1) => 0, (1, 0) => 1, (0, -1) => 2, _ => 3 }; marches.push((c, top, f)); if top == GAL_Y { break; } k += 1; }
    let (fin, _, _) = *marches.last().unwrap_or(&((2 * du, 2 * dw), y, 0)); let sortie = if fin.0.abs() == 2 { (fin.0.signum(), 0) } else { (0, fin.1.signum()) };
    if let Some(b) = b.as_deref_mut() {
        // le pavillon : murs, porte de trois de large, corniche, toit, un cristal au sommet
        b.put([cu - 3, y + 1, cw - 3], [cu + 3, y + 4, cw + 3], "aether_marble"); b.air([cu - 2, y + 1, cw - 2], [cu + 2, y + 4, cw + 2]);
        for j in -1..=1 { let (a, c) = (cu + 3 * du + j * dw.abs(), cw + 3 * dw + j * du.abs()); b.air([a, y + 1, c], [a, y + 3, c]); }
        b.put([cu - 4, y + 5, cw - 4], [cu + 4, y + 5, cw + 4], "aether_carved"); b.put([cu - 3, y + 6, cw - 3], [cu + 3, y + 6, cw + 3], "aether_marble_slab");
        b.n(cu, y + 6, cw, "aether_gold"); b.n(cu, y + 7, cw, "crystal_blue_point_up_2");
        // le puits de l'escalier : chaque case de l'anneau est creusée depuis sa plus basse marche
        for &c in &ring { let bas = marches.iter().filter(|m| m.0 == c).map(|m| m.1).min().unwrap_or(y); b.air([cu + c.0, bas + 1, cw + c.1], [cu + c.0, y + 4, cw + c.1]); }
        b.put([cu - 1, GAL_Y + 6, cw - 1], [cu + 1, y + 3, cw + 1], "aether_marble"); b.n(cu, y + 4, cw, "aether_rune");
        b.n(cu + ring[0].0, y, cw + ring[0].1, "aether_marble"); // le palier, devant la porte
        // sous la plus basse marche de chaque case, un pilier jusqu'au sol (là où une salle ou une galerie a creusé dessous)
        for &c in &ring { if let Some(bas) = marches.iter().filter(|m| m.0 == c).map(|m| m.1).min() { if bas - 1 > GAL_Y { b.put([cu + c.0, GAL_Y + 1, cw + c.1], [cu + c.0, bas - 1, cw + c.1], "aether_marble"); } } }
        let marche = id("aether_marble_stairs"); for (c, top, f) in &marches { b.put_id([cu + c.0, *top, cw + c.1], [cu + c.0, *top, cw + c.1], crate::shapes::variant(marche, *f, false, false, false)); }
    }
    ([cu + fin.0, cw + fin.1], sortie)
}

/// Le réseau souterrain (cahier, § 37) : un anneau de galeries autour du Puits (hors des Profondeurs, qui ont leurs propres
/// accès), des branches sous les avenues jusqu'au bord de l'île, chacune avec une salle de distribution à son départ et une
/// réserve à son coude ; une crypte sous le quartier sacré ; une salle technique sous chaque station de distribution
/// d'Éther (B50), reliée au réseau ; les édicules d'accès reliés au plus près. Les galeries ont trois blocs de large et
/// quatre de haut, des murs de briques de pierre, un conduit d'Éther (une ligne de runes qui luit) au milieu du sol.
fn souterrain(b: &mut B) {
    let prof = |a: [i32; 2], c: [i32; 2]| { let (u0, u1, w0, w1) = (a[0].min(c[0]) - 3, a[0].max(c[0]) + 3, a[1].min(c[1]) - 3, a[1].max(c[1]) + 3); u1 >= PLAZA[0] - 100 && u0 <= PLAZA[0] + 42 && w1 >= PLAZA[1] - 72 && w0 <= PLAZA[1] + 42 };
    let mut segs: Vec<([i32; 2], [i32; 2])> = vec![([-ANNEAU, -ANNEAU], [ANNEAU, -ANNEAU]), ([ANNEAU, -ANNEAU], [ANNEAU, ANNEAU]), ([ANNEAU, ANNEAU], [-ANNEAU, ANNEAU]), ([-ANNEAU, ANNEAU], [-ANNEAU, -ANNEAU])];
    // (genre : 0 distribution, 1 réserve, 2 crypte, 3 salle technique)
    let mut salles: Vec<([i32; 2], i32, i32, u8)> = Vec::new();
    for t in bouts() { let (s0, coude) = trace(t); segs.push((s0, coude)); segs.push((coude, t)); salles.push((s0, 5, 5, 0)); if coude != t && coude != s0 { salles.push((coude, 4, 3, 1)); }
        if t[0] < -300 && t[1] < -250 { salles.push((t, 6, 4, 2)); } }
    // le point du réseau le plus proche de p, et le tracé qui y mène (d'abord le long de u, puis de w ; sinon l'inverse)
    // (sans traverser `evite` : l'escalier d'où l'on part)
    let relie = |segs: &mut Vec<([i32; 2], [i32; 2])>, p: [i32; 2], evite: [i32; 4]| -> bool {
        let coupe = |a: [i32; 2], c: [i32; 2]| { let (u0, u1, w0, w1) = (a[0].min(c[0]) - 2, a[0].max(c[0]) + 2, a[1].min(c[1]) - 2, a[1].max(c[1]) + 2); u1 >= evite[0] && u0 <= evite[2] && w1 >= evite[1] && w0 <= evite[3] };
        let mut q: Vec<[i32; 2]> = segs.iter().map(|(a, c)| [p[0].clamp(a[0].min(c[0]), a[0].max(c[0])), p[1].clamp(a[1].min(c[1]), a[1].max(c[1]))]).collect(); q.sort_by_key(|q| (q[0] - p[0]).abs() + (q[1] - p[1]).abs());
        for q in q.into_iter().take(12) { for m in [[q[0], p[1]], [p[0], q[1]]] { if !prof(p, m) && !prof(m, q) && !coupe(m, q) && !coupe([p[0] + (m[0] - p[0]).signum() * 3, p[1] + (m[1] - p[1]).signum() * 3], m) { segs.push((p, m)); segs.push((m, q)); return true; } } } false };
    // les édicules
    let acces: Vec<([i32; 2], (i32, i32), [i32; 4])> = b.cad.iter().filter(|i| i.pat == "accès aux galeries").map(|i| { let (f, d) = edicule(None, i.r, i.y, i.rot); (f, d, i.r) }).collect();
    let mut liens: Vec<([i32; 2], [i32; 2])> = Vec::new();
    for (fin, (du, dw), r) in acces { let dep = [fin[0] + 3 * du, fin[1] + 3 * dw]; if relie(&mut segs, dep, [r[0] + 1, r[1] + 1, r[2] - 1, r[3] - 1]) { liens.push(([fin[0] + du, fin[1] + dw], [fin[0] + 2 * du, fin[1] + 2 * dw])); } }
    // les stations de distribution d'Éther
    let stations: Vec<[i32; 2]> = b.cad.iter().filter(|i| i.pat == "B50").map(|i| [(i.r[0] + i.r[2]) / 2, (i.r[1] + i.r[3]) / 2]).collect();
    for c in stations { if prof(c, c) { continue; } if relie(&mut segs, c, [i32::MAX, i32::MAX, i32::MIN, i32::MIN]) { salles.push((c, 3, 3, 3)); } }
    // on bâtit par couches : tous les murs, puis tous les vides, puis les sols, le conduit, le mobilier (les galeries se
    // croisent sans se murer)
    let boite = |a: [i32; 2], c: [i32; 2], m: i32| ([a[0].min(c[0]) - m, a[1].min(c[1]) - m], [a[0].max(c[0]) + m, a[1].max(c[1]) + m]);
    // (des murs de pierre claire sur un soubassement de briques : la galerie se lit, même peu éclairée)
    for (a, c) in &segs { let (p, q) = boite(*a, *c, 2); b.put([p[0], GAL_Y, p[1]], [q[0], GAL_Y + 5, q[1]], "limestone_masonry"); b.put([p[0], GAL_Y, p[1]], [q[0], GAL_Y + 1, q[1]], "stone_bricks"); }
    for (c, hu, hw, _) in &salles { b.put([c[0] - hu - 1, GAL_Y, c[1] - hw - 1], [c[0] + hu + 1, GAL_Y + 6, c[1] + hw + 1], "limestone_masonry"); b.put([c[0] - hu - 1, GAL_Y, c[1] - hw - 1], [c[0] + hu + 1, GAL_Y + 1, c[1] + hw + 1], "stone_bricks_dark"); }
    for (a, c) in &segs { let (p, q) = boite(*a, *c, 1); b.air([p[0], GAL_Y + 1, p[1]], [q[0], GAL_Y + 4, q[1]]); b.put([p[0], GAL_Y, p[1]], [q[0], GAL_Y, q[1]], "polished_stone"); }
    for (c, hu, hw, _) in &salles { b.air([c[0] - hu, GAL_Y + 1, c[1] - hw], [c[0] + hu, GAL_Y + 5, c[1] + hw]); b.put([c[0] - hu, GAL_Y, c[1] - hw], [c[0] + hu, GAL_Y, c[1] + hw], "polished_stone"); }
    for (a, c) in &liens { b.air([a[0].min(c[0]), GAL_Y + 1, a[1].min(c[1])], [a[0].max(c[0]), GAL_Y + 3, a[1].max(c[1])]); b.put([a[0].min(c[0]), GAL_Y, a[1].min(c[1])], [a[0].max(c[0]), GAL_Y, a[1].max(c[1])], "polished_stone"); }
    // le conduit d'Éther au milieu du sol, et un panneau de circuits sur les murs tous les douze pas
    for (a, c) in &segs { b.put([a[0].min(c[0]), GAL_Y, a[1].min(c[1])], [a[0].max(c[0]), GAL_Y, a[1].max(c[1])], "aether_rune");
        let n = (c[0] - a[0]).abs().max((c[1] - a[1]).abs()); let (su, sw) = ((c[0] - a[0]).signum(), (c[1] - a[1]).signum());
        for k in (6..n).step_by(12) { if k < 9 || k > n - 9 { continue; } let (u, w) = (a[0] + su * k, a[1] + sw * k); if segs.iter().any(|(p, q)| (p != a || q != c) && u >= p[0].min(q[0]) - 4 && u <= p[0].max(q[0]) + 4 && w >= p[1].min(q[1]) - 4 && w <= p[1].max(q[1]) + 4) { continue; } for s in [-2, 2] { let (x, z) = (u + s * sw.abs(), w + s * su.abs()); b.put([x, GAL_Y + 2, z], [x, GAL_Y + 3, z], "aether_alloy_circuit"); } } }
    // le rythme de la galerie : tous les six pas, deux pilastres sculptés contre les murs, un arc de pierre sous la voûte,
    // et au faîte une rune d'Éther qui éclaire le sol (on voit loin, et l'on sait où l'on en est)
    for (a, c) in &segs { let n = (c[0] - a[0]).abs().max((c[1] - a[1]).abs()); let (su, sw) = ((c[0] - a[0]).signum(), (c[1] - a[1]).signum()); let (pu, pw) = (sw.abs(), su.abs());
        for k in (3..n).step_by(6) { if k < 4 || k > n - 4 { continue; } let (u, w) = (a[0] + su * k, a[1] + sw * k);
            if segs.iter().any(|(p, q)| (p != a || q != c) && u >= p[0].min(q[0]) - 3 && u <= p[0].max(q[0]) + 3 && w >= p[1].min(q[1]) - 3 && w <= p[1].max(q[1]) + 3) { continue; }
            for s in [-1, 1] { let (x, z) = (u + pu * 2 * s, w + pw * 2 * s); b.put([x, GAL_Y + 2, z], [x, GAL_Y + 4, z], "aether_carved"); let (x, z) = (u + pu * s, w + pw * s); b.n(x, GAL_Y + 4, z, "stone_bricks"); }
            b.put([u - pu, GAL_Y + 5, w - pw], [u + pu, GAL_Y + 5, w + pw], "stone_bricks"); b.n(u, GAL_Y + 5, w, "star_lit"); } }
    // les édicules, refaits par-dessus (une galerie qui passe sous un escalier ne le mure pas)
    let ed: Vec<([i32; 4], i32, u8)> = b.cad.iter().filter(|i| i.pat == "accès aux galeries").map(|i| (i.r, i.y, i.rot)).collect(); for (r, y, rot) in ed { edicule(Some(&mut *b), r, y, rot); }
    // les passages secrets : derrière un pan de mur fissuré d'une salle (la crypte, deux réserves), un boyau d'un bloc de
    // large et de deux de haut, puis une cache voûtée et son coffre. Le mur fissuré se casse à la pioche.
    let kiosques: Vec<[i32; 4]> = b.cad.iter().filter(|i| i.pat == "accès aux galeries").map(|i| i.r).collect();
    let libre = |a: [i32; 2], c: [i32; 2]| { let (u0, u1, w0, w1) = (a[0].min(c[0]) - 3, a[0].max(c[0]) + 3, a[1].min(c[1]) - 3, a[1].max(c[1]) + 3);
        !prof(a, c) && !segs.iter().any(|(p, q)| u1 >= p[0].min(q[0]) - 2 && u0 <= p[0].max(q[0]) + 2 && w1 >= p[1].min(q[1]) - 2 && w0 <= p[1].max(q[1]) + 2)
            && !kiosques.iter().any(|r| u1 >= r[0] - 2 && u0 <= r[2] + 2 && w1 >= r[1] - 2 && w0 <= r[3] + 2) };
    let mut secrets: Vec<([i32; 3], [i32; 2])> = Vec::new();
    let choisies: Vec<([i32; 2], i32, i32)> = salles.iter().filter(|x| x.3 == 2).chain(salles.iter().filter(|x| x.3 == 1).take(2)).map(|x| (x.0, x.1, x.2)).collect();
    for (c, hu, hw) in choisies {
        for (du, dw) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (mu, mw) = if du != 0 { (c[0] + du * (hu + 1), c[1]) } else { (c[0], c[1] + dw * (hw + 1)) };
            let fin = [mu + du * 15, mw + dw * 15]; let cache = [fin[0] + du * 3, fin[1] + dw * 3];
            if !libre([mu + du * 2, mw + dw * 2], cache) { continue; }
            b.put([mu, GAL_Y + 1, mw], [mu, GAL_Y + 2, mw], "cracked_wall");
            b.air([(mu + du).min(fin[0]), GAL_Y + 1, (mw + dw).min(fin[1])], [(mu + du).max(fin[0]), GAL_Y + 2, (mw + dw).max(fin[1])]);
            b.air([cache[0] - 2, GAL_Y + 1, cache[1] - 2], [cache[0] + 2, GAL_Y + 3, cache[1] + 2]); b.put([cache[0] - 2, GAL_Y, cache[1] - 2], [cache[0] + 2, GAL_Y, cache[1] + 2], "stone_bricks");
            let coffre = [cache[0] + du * 2, GAL_Y + 1, cache[1] + dw * 2]; b.put_id([coffre[0], coffre[1], coffre[2]], [coffre[0], coffre[1], coffre[2]], crate::shapes::variant(id("chest"), match (-du, -dw) { (0, 1) => 0, (1, 0) => 1, (0, -1) => 2, _ => 3 }, false, false, false));
            for (a, e) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] { b.n(cache[0] + a, GAL_Y + 1, cache[1] + e, "funeral_urn"); } b.n(cache[0] + if du != 0 { 0 } else { 2 }, GAL_Y + 1, cache[1] + if du != 0 { 2 } else { 0 }, "glow_jar");
            secrets.push((coffre, [du, dw])); break; } }
    let _ = SECRETS.set(secrets);
    // le mobilier des salles
    for (c, hu, hw, g) in &salles { let (u, w) = (c[0], c[1]);
        match g {
            0 => { // la distribution : un pylône d'alliage, son cristal, quatre leviers ; des panneaux de circuits aux murs
                b.put([u - 1, GAL_Y + 1, w - 1], [u + 1, GAL_Y + 1, w + 1], "aether_carved"); b.put([u, GAL_Y + 2, w], [u, GAL_Y + 3, w], "aether_alloy_circuit"); b.n(u, GAL_Y + 4, w, "crystal_blue");
                for (a, c2) in [(-hu - 1, -3), (*hu + 1, 3), (-3, -hw - 1), (3, *hw + 1)] { b.put([u + a, GAL_Y + 2, w + c2], [u + a, GAL_Y + 4, w + c2], "aether_alloy_lattice"); } // (dans les murs, à côté des entrées)
                for (a, c2) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] { b.n(u + a, GAL_Y + 1, w + c2, "lever"); } }
            1 => { // une réserve : des caisses et des tonneaux le long des murs
                for k in -hu..=*hu { if k % 2 == 0 { b.n(u + k, GAL_Y + 1, w - hw, "crate"); b.n(u + k, GAL_Y + 1, w + hw, "barrel"); } } b.n(u - hu, GAL_Y + 1, w, "barrel"); b.n(u + hu, GAL_Y + 1, w, "crate"); }
            2 => { // la crypte : des tombeaux en rang, des urnes, les murs d'ossuaire
                b.put([u - hu, GAL_Y + 1, w - hw], [u + hu, GAL_Y + 4, w - hw], "ossuary_wall"); b.put([u - hu, GAL_Y + 1, w + hw], [u + hu, GAL_Y + 4, w + hw], "ossuary_wall");
                for k in [-4, -1, 2, 5] { if k > *hu { continue; } b.n(u + k, GAL_Y + 1, w - 1, "tomb_head"); b.n(u + k, GAL_Y + 1, w, "tomb_foot"); b.n(u + k, GAL_Y + 1, w + 2, "funeral_urn"); } }
            _ => { // la salle technique d'une station : son conduit monte vers la station
                b.put([u, GAL_Y + 1, w], [u, GAL_Y + 5, w], "aether_alloy_circuit"); b.n(u - 2, GAL_Y + 1, w, "lever"); b.n(u + 2, GAL_Y + 1, w - 2, "crystal_blue"); }
        } }
}

// ------------------------------------------------------------------------------------------------ les habitations achetables
/// Les habitations que le joueur peut acheter (cahier, § 44) : la catégorie, le patron, le prix (en pièces).
pub const LOGEMENTS: [(&str, &str, u32); 6] = [("Petite maison", "B12", 120), ("Maison de citoyen", "B13", 200), ("Maison familiale", "B14", 320), ("Maison avec terrasse", "B16", 420), ("Résidence panoramique", "B20", 650), ("Villa aristocratique", "B09", 1200)];
/// Une habitation à vendre : l'instance du plan cadastral, sa catégorie (indice dans `LOGEMENTS`), son panneau (local).
#[derive(Clone, Debug)]
pub struct Logement { pub inst: usize, pub cat: usize, pub panneau: [i32; 3] }
pub(super) static A_VENDRE: OnceLock<Vec<Logement>> = OnceLock::new();
/// Trois habitations de chaque catégorie, les mieux placées (près du cœur de leur quartier), chacune avec un poteau « À
/// vendre » contre sa façade, au bord de la rue.
fn logements(b: &mut B, pl: &mut Plan) {
    let mut v = Vec::new();
    for (k, (_, pat, _)) in LOGEMENTS.iter().enumerate() {
        let mut c: Vec<usize> = (0..b.cad.len()).filter(|&i| b.cad[i].pat == *pat && b.cad[i].alias.is_none()).collect();
        c.sort_by_key(|&i| { let r = b.cad[i].r; let q = QUARTIERS[b.cad[i].quartier as usize - 1].2; ((r[0] + r[2]) / 2 - q[0]).pow(2) + ((r[1] + r[3]) / 2 - q[1]).pow(2) });
        let mut n = 0; for i in c { if n == 3 { break; } let ins = b.cad[i].clone(); let (du, dw) = sens(ins.rot);
            // le panneau : sur la rue, à deux pas de la porte, contre la façade
            let Some((u, w)) = [(ins.acces[0] + 2 * dw.abs(), ins.acces[1] + 2 * du.abs()), (ins.acces[0] - 2 * dw.abs(), ins.acces[1] - 2 * du.abs())].into_iter().find(|&(u, w)| dedans(u, w) && pl.way[at(u, w)] != 0 && !pl.busy[at(u, w)] && pl.lv[at(u, w)] as i32 == ins.y) else { continue };
            let _ = (du, dw); b.n(u, ins.y + 1, w, "signpost"); pl.busy[at(u, w)] = true; v.push(Logement { inst: i, cat: k, panneau: [u, ins.y + 1, w] }); n += 1; } }
    let _ = A_VENDRE.set(v);
}
