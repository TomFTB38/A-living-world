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
const MARGE: [i32; 12] = [3, 2, 2, 1, 1, 1, 2, 2, 2, 2, 1, 2];
/// Le style des anciens modèles posés dans chaque quartier (voir `aeth_patrons::STYLES`).
const STYLE: [u8; 12] = [0, 0, 0, 1, 2, 6, 3, 4, 5, 3, 1, 6];
/// Les noms sous lesquels les quêtes cherchent un édifice de quartier (la guerre des factions) : le nom, le patron, le
/// quartier ; l'exemplaire le plus proche du cœur du quartier le porte.
const ALIAS: [(&str, &str, usize); 7] = [("maison résidentielle", "B14", 3), ("échoppe d'artisan", "B22", 4), ("centre de recherche", "B34", 6), ("réservoir d'Éther", "B50", 11),
    ("caserne des Gardiens", "B38", 7), ("temple de l'Éther", "B41", 8), ("laboratoire", "B34", 6)];

#[derive(Clone, Copy)]
enum Quoi { P(&'static str, Var), M(&'static str) }
impl Quoi {
    /// La largeur de façade et la profondeur.
    fn dims(&self) -> (i32, i32) { match self { Quoi::P(id, _) => { let (l, d, _) = crate::aeth_patrons::capitale::patron(id).unwrap().dims; (l, d) } Quoi::M(n) => { let (wd, d, _) = model(n).size; (wd + 2, d + 2) } } }
    fn haut(&self) -> i32 { match self { Quoi::P(id, _) => crate::aeth_patrons::capitale::patron(id).unwrap().dims.2, Quoi::M(n) => model(n).size.2 } }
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
            let ordinaires: Vec<&'static str> = BATI[qk].iter().map(|x| x.0).filter(|p| !UNIQUES.contains(p) && { let (l, d, _) = crate::aeth_patrons::capitale::patron(p).unwrap().dims; l * d < if noble { 700 } else { 500 } }).collect();
            if ordinaires.is_empty() { continue; }
            for &f in &ordre { if !pl.libre(f.0, f.1) || noble && hash_float(f.0.div_euclid(36), f.1.div_euclid(31), 163, 1) < 0.5 { continue; } let s = (hash_float(f.0, f.1, 159, 1) * ordinaires.len() as f64) as usize;
                for t in 0..ordinaires.len() { if pose(b, &mut pl, Quoi::P(ordinaires[(s + t) % ordinaires.len()], var(hash_float(f.0, f.1, 161, 1))), qk, f, &mut num, &mut seed) { break; } } } }
    }
    // les noms que cherchent les quêtes
    for (nom, pat, qk) in ALIAS { let c0 = QUARTIERS[qk].2;
        if let Some(i) = (0..b.cad.len()).filter(|&i| b.cad[i].pat == pat && b.cad[i].quartier as usize == qk + 1 && b.cad[i].alias.is_none()).min_by_key(|&i| { let r = b.cad[i].r; ((r[0] + r[2]) / 2 - c0[0]).pow(2) + ((r[1] + r[3]) / 2 - c0[1]).pow(2) }) { b.cad[i].alias = Some(nom); } }
    if std::env::var("AETH_COMPTE").is_ok() { let mut c: std::collections::BTreeMap<&str, i32> = Default::default(); for i in &b.cad { *c.entry(i.pat).or_default() += 1; } for (k, n) in c { eprintln!("{n:4} {k}"); } eprintln!("{} bâtiments", b.cad.len()); }

    // ---- les ruelles : là où deux bâtiments ne laissent entre eux qu'un passage de deux à cinq blocs, on le pave
    let (lv, way) = (&pl.lv, &pl.way); let lvl = |u: i32, w: i32| if dedans(u, w) { lv[at(u, w)] } else { -1 };
    let mut alley = vec![false; NU * NW];
    for w in -RW + 6..RW - 6 { for u in -RU + 6..RU - 6 { let i = at(u, w); if lv[i] < 0 || pl.busy[i] || way[i] != 0 { continue; }
        let hit = |du: i32, dw: i32| (1..=5).find(|k| { let j = at(u + du * k, w + dw * k); pl.busy[j] || way[j] != 0 || lv[j] == -2 }).map_or(99, |k| k);
        if hit(1, 0) + hit(-1, 0) <= 7 || hit(0, 1) + hit(0, -1) <= 7 { alley[i] = true; } } }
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
        let h = hash_float(u, w, 53, 1); if h > 0.3 { continue; }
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
    // les îlots : des rochers flottants autour de la cité, couverts d'herbe, certains avec un arbre
    for (i, l) in islets().iter().enumerate() { let h = hash_float(i as i32, 0, 41, 1); if l.r > 9.0 { if h < 0.5 { cypress(b, l.c[0], l.y + 1, l.c[1], h); } else { blossom(b, l.c[0], l.y + 1, l.c[1], h); } } }
}
