//! La capitale d'Aethéria reconstruite d'après le catalogue officiel des 50 patrons (B01 à B50) et ses planches
//! (docs/aetheria/references/). Ce module tient le registre des patrons et les patrons déjà bâtis.
//!
//! Repère d'un patron : u de 0 à L − 1 (d'ouest en est), w de 0 à P − 1 (du fond, au nord, à la façade principale, au
//! sud), v la hauteur : v = 0 est la première couche au-dessus du sol (le soubassement), v = H la plus haute. Les
//! dimensions du catalogue (L × P × H) sont celles de l'emprise : tout le bâtiment tient dans 0..L, 0..P, 0..=H.
//! Le patron est posé par `F` (aeth_patrons.rs) : une rotation de 0, 90, 180 ou 270 degrés, et la variante.
//!
//! Chaque patron est construit bloc par bloc avec les blocs ordinaires du jeu (on peut les casser, les reposer) ; les
//! détails fins (volets, auvents, lanternes, meubles) sont les modèles décoratifs de `meubles.rs` (une grille de 16 par
//! bloc).
use super::*;
use crate::blocks::by_name;

/// Les blocs d'un patron en cours de construction, relevés une fois (dans une boîte autour de ce qui est posé) : pour lire
/// vite ce qui est déjà là (`F::nom`). Refait dès qu'une pièce s'ajoute.
struct Grille { cle: (usize, usize), a: [i32; 3], n: [i32; 3], v: Vec<Id> }
impl Grille {
    fn de(p: &[crate::aetheria::Piece], cle: (usize, usize)) -> Grille {
        if p.is_empty() { return Grille { cle, a: [0; 3], n: [0; 3], v: Vec::new() }; }
        let (mut a, mut b) = ([i32::MAX; 3], [i32::MIN; 3]); for q in p { for i in 0..3 { a[i] = a[i].min(q.a[i]); b[i] = b[i].max(q.b[i]); } }
        let n = [b[0] - a[0] + 1, b[1] - a[1] + 1, b[2] - a[2] + 1]; let mut v = vec![0 as Id; (n[0] * n[1] * n[2]) as usize];
        for q in p { for y in q.a[1]..=q.b[1] { for z in q.a[2]..=q.b[2] { for x in q.a[0]..=q.b[0] { v[((x - a[0]) + n[0] * ((z - a[2]) + n[2] * (y - a[1]))) as usize] = q.id; } } } }
        Grille { cle, a, n, v }
    }
    fn get(&self, p: [i32; 3]) -> Id { let r = [p[0] - self.a[0], p[1] - self.a[1], p[2] - self.a[2]]; if (0..3).any(|i| r[i] < 0 || r[i] >= self.n[i]) { return 0; } self.v[(r[0] + self.n[0] * (r[2] + self.n[2] * r[1])) as usize] }
}
thread_local! { static GRILLE: std::cell::RefCell<Grille> = std::cell::RefCell::new(Grille { cle: (usize::MAX, 0), a: [0; 3], n: [0; 3], v: Vec::new() }); }
/// Le niveau de richesse d'une variante visuelle (Partie VI du cahier : classique, populaire, raffinée).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Var { A, B, C }
impl Var { pub fn nom(self) -> &'static str { match self { Var::A => "A", Var::B => "B", Var::C => "C" } } }

/// Le statut d'un patron dans la production (Partie XVI, §72).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Statut { AFaire, EnCours, ACorriger, Bloque, Valide }

/// Une entrée du registre : l'identifiant, le nom, le quartier, les dimensions officielles (L × P × H), les planches de
/// référence (les fichiers de docs/aetheria/references/), le statut, les décisions et les écarts.
pub struct Patron { pub id: &'static str, pub nom: &'static str, pub quartier: &'static str, pub dims: (i32, i32, i32), pub planches: &'static [&'static str], pub statut: Statut, pub notes: &'static str }
const fn p(id: &'static str, nom: &'static str, quartier: &'static str, dims: (i32, i32, i32), planches: &'static [&'static str], statut: Statut, notes: &'static str) -> Patron { Patron { id, nom, quartier, dims, planches, statut, notes } }
use Statut::*;

/// Le registre officiel des 50 patrons (le catalogue du cahier des charges, §17 ; les dimensions y font foi).
pub const REGISTRE: [Patron; 50] = [
    p("B01", "Palais de l'Éternité", "royal", (95, 75, 65), &["d6a5498e", "067c7394"], Valide, "Déjà construit (aeth_palais.rs) ; conservé tel quel."),
    p("B02", "Pavillon royal", "royal", (23, 19, 15), &["ecd50368"], EnCours, ""),
    p("B03", "Résidence des hauts dignitaires", "royal", (29, 23, 22), &["a43743bc"], EnCours, ""),
    p("B04", "Hôtel du Conseil", "institutionnel", (39, 29, 26), &["47401c17", "71e29938"], EnCours, "Deux planches : 4 niveaux (RDC + 2 étages + dôme) ou RDC + 3 étages ; on suit la première."),
    p("B05", "Administration centrale", "institutionnel", (25, 21, 18), &["702de0a3", "71e29938"], EnCours, "Volume annoncé 9 450 ou 13 450 : sans effet (les dimensions font foi)."),
    p("B06", "Tribunal d'Aethéria", "institutionnel", (31, 25, 24), &["8fade464", "02d8ec35"], EnCours, ""),
    p("B07", "Siège de faction", "institutionnel", (35, 29, 30), &["8fade464", "02d8ec35"], EnCours, "Les cinq variantes de faction des planches (impériale, maritime…) seront celles des cinq factions du jeu."),
    p("B08", "Maison de notable", "aristocratique", (19, 15, 16), &["6490b0b3", "07421016"], EnCours, "07421016 : planche sans légende, 19 × 15 × 16, rattachée ici."),
    p("B09", "Villa aristocratique", "aristocratique", (25, 21, 20), &["eccd0581", "7d262d32"], EnCours, "7d262d32 : villa à tour et dôme sans légende, rattachée ici."),
    p("B10", "Villa à cour intérieure", "aristocratique", (29, 25, 18), &["6050db86", "c7dd83f9"], EnCours, "c7dd83f9 : planche sans légende, 29 × 25 × 18."),
    p("B11", "Villa suspendue", "aristocratique", (27, 21, 24), &["0fdbcc03", "71e29938"], EnCours, ""),
    p("B12", "Petite maison", "résidentiel", (7, 9, 6), &["277a13bd"], EnCours, "Pilote. H = 6 : couches 0 (soubassement) à 6 (parapet), comme la coupe A-A de la planche. Le rang w = 8 est le perron (marche, jardinières)."),
    p("B13", "Maison de citoyen", "résidentiel", (9, 11, 9), &["579ce98c"], EnCours, "RDC couches 1 à 3, plancher 4, étage 5 à 7 en retrait de deux rangs à l'ouest (la terrasse et sa pergola), toit-terrasse 8, parapet 9 ; l'escalier extérieur monte de la terrasse au toit. La pergola du toit de la planche ne tient pas sous H = 9 : elle passe sur la terrasse ouest."),
    p("B14", "Maison familiale", "résidentiel", (13, 11, 12), &["0d34cb64"], EnCours, "Pilote. Étage 1 : couches 1 à 4 ; plancher 5 ; étage 2 : 6 à 9 ; toit-terrasse 10 ; parapet 11 ; angles et pergola basse 12 (la planche place le toit à 11-12 : on garde la hauteur totale). Le rang w = 10 est le perron."),
    p("B15", "Maison mitoyenne", "résidentiel", (7, 13, 12), &["18426af1", "987b0b90", "7ca956b0", "c4666177"], EnCours, "Hauteurs d'étages différentes selon les planches : on suit le catalogue. Niveaux 1-3, 5-7, 9-11 ; au 2e étage, la terrasse est sur rue (w 8 à 10) sous la pergola (poutres en 12) et la chambre au fond : le toit-terrasse de la planche (h = 12) ne laisse pas de place à un parapet."),
    p("B16", "Maison avec terrasse", "résidentiel", (11, 11, 12), &["95c1409d", "026e1dd0", "c4666177"], EnCours, "RDC couches 1 à 4, plancher 5, étage 6 à 9, toit-terrasse 10, parapet 11, pergola 12 (coupe A-A). Le logis occupe u 0 à 9 ; le rang u = 10 porte l'escalier extérieur, plein, du perron au toit."),
    p("B17", "Maison commerçante", "résidentiel", (11, 13, 13), &["9c8fcb0c", "39b7bcff", "c4666177"], EnCours, "RDC couches 1 à 4 (boutique, réserve), étages 6 à 8 et 10 à 12 ; au 2e étage la terrasse sur rue sous la pergola (poutres en 13), la chambre au fond. On suit les trois niveaux de la planche 9c8fcb0c."),
    p("B18", "Maison à cour intérieure", "résidentiel", (15, 15, 12), &["3a3aa378", "a3cf2096"], EnCours, "RDC 1 à 4, étage 6 à 9, toit-terrasse 10, parapets 11 en créneaux, pergolas 12 : le RDC de la planche (h 0 à 6) est ramené à 4 pour tenir H = 12. Cour 5 × 5 au centre, colonnade à arcs ; échelle vers le toit."),
    p("B19", "Immeuble collectif", "résidentiel", (17, 15, 23), &["a4a81ba0"], EnCours, "RDC 1 à 4, quatre étages de 3 (la planche en dessine cinq : à 3 de haut, ils ne tiennent pas sous H = 23 avec le comble), corniche 21, comble à la Mansart 22-23 ; les mitrons des cheminées dépassent en 24."),
    p("B20", "Maison de falaise", "résidentiel", (11, 9, 14), &["fc86e31a"], EnCours, "La roche monte à 14 dans l'angle nord-ouest ; la maison est au niveau du perron (la planche la surélève sur un grand escalier, qui sortirait de l'emprise)."),
    p("B21", "Maison d'artisan", "résidentiel", (13, 11, 12), &["a86213cb"], EnCours, "Variantes de la planche : A traditionnelle, B urbaine (enduit clair), C rurale (pierre brute, tuiles moussues)."),
    p("B22", "Petite boutique", "commercial", (9, 9, 7), &["84740556", "d6667c90"], EnCours, "Pilote. La planche « B22 — Moulin à grain » (27fcd006) contredit le catalogue : mise de côté, proposée comme variante de B47. Le rang w = 8 est le perron sous l'auvent ; la souche de cheminée dépasse d'une couche (v = 7)."),
    p("B23", "Boutique spécialisée", "commercial", (13, 11, 10), &["84740556", "d6667c90"], EnCours, "Un niveau sous haut plafond (murs 1 à 6, toit 7 à 10), pignon central sur rue. Variantes de la planche : artisanat (A), alchimie (B), bijouterie (C)."),
    p("B24", "Grande boutique", "commercial", (17, 13, 12), &["84740556", "d6667c90"], EnCours, "Mezzanine en U (plancher 5) autour d'un atrium, toit 9 à 12 et trois pignons sur rue. Variantes : grand bazar (A), maison des métiers (B), galerie marchande (C)."),
    p("B25", "Taverne", "commercial", (17, 15, 12), &["2d113487"], EnCours, "RDC 1 à 4, étage 6-7 sous les pentes (toit 8 à 12) : le RDC de la planche (niveaux 1 à 6) est ramené à 4 pour loger l'étage sous H = 12. Les cloisons de l'étage montent jusqu'au toit."),
    p("B26", "Auberge", "commercial", (21, 17, 17), &["a1a69c8e"], EnCours, "RDC 1 à 6, plancher 7, étage 8 à 12, toit 13 à 17, trois pignons sur rue (coupes de la planche)."),
    p("B27", "Halle marchande", "commercial", (29, 23, 15), &["ee7f5a38"], EnCours, "Voûte en berceau aplatie (12 à 15) avec verrière nervurée ; tours d'angle de 3 × 3. Le dessus des toiles d'étal et des entraits compte comme « case non atteinte » pour l'outil de contrôle : ce ne sont pas des sols."),
    p("B28", "Entrepôt commercial", "commercial", (19, 15, 12), &["4cbf9fa6"], EnCours, "Le pignon (faîte selon w) donne sur la rue, comme sur la planche : le magasin occupe u 3 à 15, la cour et la grue à l'ouest, le quai couvert à l'est."),
    p("B29", "Forge", "artisanal", (15, 13, 11), &["bed2cd26"], EnCours, "Boutique close à l'ouest (u 0 à 7), halle ouverte à l'est sous la charpente ; le toit (5 à 11) déborde sur le perron. Variantes : commune (A), d'armes (B), de campagne (C)."),
    p("B30", "Atelier artisanal", "artisanal", (11, 13, 9), &["6237b15f"], EnCours, "Un niveau ; le pignon donne sur la rue (faîte selon w) comme sur la coupe longitudinale de la planche. Variantes de la planche : tailleur, menuisier, alchimiste."),
    p("B31", "Atelier de précision", "artisanal", (13, 11, 10), &["a7014e93", "d90e5825"], EnCours, "a7014e93 annonce 13 × 11 × 11 : on suit le catalogue (10). On suit le catalogue (H = 10) : RDC 1 à 4, étage sous combles (plancher 5, murs bas 6), toit 7 à 10 et deux pignons sur rue. Variantes : horlogerie, optique, alchimique."),
    p("B32", "Manufacture", "artisanal", (23, 19, 15), &["925501b8", "d90e5825"], EnCours, "925501b8 annonce 25 × 17 × 16 : on suit le catalogue. On suit le catalogue (23 × 19 × 15). Le bâtiment occupe u 2 à 22 ; la roue à aubes et son canal tiennent les rangs u 0 et 1. Le dessus des rayons de la roue compte comme « case non atteinte » pour l'outil de contrôle."),
    p("B33", "Atelier d'automates", "artisanal", (19, 17, 14), &["443fef0b", "d90e5825"], EnCours, "443fef0b annonce 17 × 15 × 14 : on suit le catalogue. On suit le catalogue (19 × 17 × 14). La grue de la planche, qui sortirait de l'emprise, devient un palan fixé à la façade."),
    p("B34", "Laboratoire d'Éther", "scientifique", (21, 17, 18), &["8fade464", "02d8ec35"], EnCours, ""),
    p("B35", "Académie scientifique", "scientifique", (35, 27, 24), &["f0bf690a"], EnCours, ""),
    p("B36", "Observatoire des Mondes oubliés", "scientifique", (49, 39, 35), &["b939b51b"], EnCours, "Les six portails gardent les noms du cahier (Astérion, Aetherion, Léviathan, Gaïaron, Nyx, Basilic) et l'aspect de la planche."),
    p("B37", "Centre médical", "scientifique", (23, 19, 16), &["aa2ffdb0"], EnCours, ""),
    p("B38", "Caserne", "militaire", (29, 23, 20), &["a7734a43"], EnCours, "« B41 — Centre stratégique » (fea54da2) et « Arsenal militaire » (2fb60078, c03e7784) : hors catalogue, proposés comme variantes de B38 et B40."),
    p("B39", "Poste de garde", "militaire", (11, 11, 12), &["6a145b12"], EnCours, ""),
    p("B40", "Bastion militaire", "militaire", (25, 25, 30), &["941ad828"], EnCours, ""),
    p("B41", "Grand temple de l'Éther", "sacré", (39, 31, 34), &["ffd902d2"], EnCours, ""),
    p("B42", "Petit sanctuaire", "sacré", (13, 13, 12), &["3afb9f4b"], EnCours, ""),
    p("B43", "Mausolée ancestral", "sacré", (21, 17, 17), &["95680d8b"], EnCours, ""),
    p("B44", "Grande bibliothèque", "culturel", (29, 23, 25), &["bd22f58f", "4d522985", "3c1da049", "0f0034ef"], EnCours, "« Bibliothèque sacrée » 31 × 23 × 22 (3c1da049) : on suit le catalogue."),
    p("B45", "Théâtre d'Aethéria", "culturel", (35, 29, 22), &["e2bb81c7", "d411fb6e"], EnCours, "« Oratoire des Jardins » (f302c6bd) : hors catalogue, mis de côté."),
    p("B46", "Serre d'Éther", "agricole", (17, 13, 11), &["046836e0", "858ff5bc", "c364be9b"], EnCours, "« Cloître de méditation » (31476cc1) : hors catalogue, mis de côté."),
    p("B47", "Ferme urbaine", "agricole", (19, 17, 10), &["0b026793"], EnCours, ""),
    p("B48", "Jardin botanique couvert", "agricole", (25, 21, 17), &["ca9c4f00"], EnCours, ""),
    p("B49", "Puits d'Éther", "énergétique", (80, 80, 98), &["6396d279"], AFaire, "On garde l'ancien puits de la place (choix du propriétaire) : ce patron ne se bâtit pas. La planche le montre en tour-fontaine : on suit la conception officielle du cahier (§34), un gouffre ouvert de 64 blocs."),
    p("B50", "Station de distribution d'Éther", "énergétique", (15, 13, 12), &["abf9d611"], EnCours, ""),
];
pub fn patron(id: &str) -> Option<&'static Patron> { REGISTRE.iter().find(|p| p.id == id) }

/// Les matériaux d'une variante : murs, pierre de taille (angles, encadrements), corniche, volets, auvent, bannière.
struct Pal { mur: &'static str, taille: &'static str, /** la matière des pièces fines : cordons, appuis, chaînes d'angle */ fin: &'static str, corniche_esc: &'static str, volet: &'static str, auvent: &'static str, banniere: Option<&'static str>, fleurs: &'static str, sol: &'static str }
fn pal(v: Var) -> Pal {
    match v {
        Var::A => Pal { mur: "limestone_masonry", taille: "limestone", fin: "aether_gold", corniche_esc: "limestone_stairs", volet: "shutter_blue", auvent: "awning_blue", banniere: Some("banner_blue"), fleurs: "flower_box", sol: "planks" },
        Var::B => Pal { mur: "sandstone", taille: "limestone_masonry", fin: "bronze", corniche_esc: "sandstone_stairs", volet: "shutter_green", auvent: "awning_red", banniere: None, fleurs: "flower_box", sol: "terracotta_floor" },
        Var::C => Pal { mur: "marble", taille: "aether_carved", fin: "aether_gold", corniche_esc: "marble_stairs", volet: "shutter_blue", auvent: "awning_blue", banniere: Some("banner_blue"), fleurs: "flower_box", sol: "planks_dark" },
    }
}

/// Les commerces et les ateliers gardent les matériaux de leurs planches : six fenêtres sur dix s'allument, et l'or ou le
/// bronze des pièces fines (chaînes d'angle, cordons, colonnettes) devient du bois sombre, forme pour forme, comme les
/// colombages.
pub fn metier(id: Id, h: u32) -> Id {
    let n = crate::blocks::BLOCKS[id as usize].name;
    if (n == "window" || n == "window_x") && h % 10 < 6 { return by_name(if n == "window" { "window_lit" } else { "window_lit_x" }).unwrap(); }
    for metal in ["aether_gold", "bronze"] { if let Some(reste) = n.strip_prefix(metal) { if let Some(b) = by_name(&format!("planks_dark{reste}")) { return b; } } }
    id
}
/// La palette officielle de la capitale (prompt maître, § 27 ; « marbre, or, Éther ») appliquée à un patron bâti : chaque
/// matière de la maquette d'atelier est remplacée par la sienne, forme pour forme (une marche de pierre devient une marche
/// de marbre veiné, une pente de tuiles rouges une pente de tuiles bleues) ; six fenêtres sur dix s'éclairent d'une lueur
/// chaude. Classique (A) : marbre blanc, marbre poli, or, tuiles bleues. Populaire (B) : pierre beige et calcaire, bronze,
/// terre cuite. Raffinée (C) : marbre ivoire et veiné, frises de grecques, or, tuiles violettes.
pub fn officiel(id: Id, v: Var, h: u32) -> Id {
    let n = crate::blocks::BLOCKS[id as usize].name;
    if n == "window" || n == "window_x" { return if h % 10 < 6 { by_name(if n == "window" { "window_lit" } else { "window_lit_x" }).unwrap() } else { id }; }
    let table: &[(&str, &str)] = match v {
        Var::A => &[("aether_gold", "gold_patina"), ("limestone_masonry", "marble"), ("limestone", "marble_polished"), ("ashlar", "marble_polished"), ("polished_stone", "marble_polished"), ("stone_bricks", "marble_veined"), ("plaster", "marble_ivory"), ("sandstone", "marble_ivory"), ("rubble_wall", "marble_veined"), ("fieldstone", "marble_veined"), ("clay_bricks", "marble_polished"), ("aether_carved", "marble_frieze"), ("mossy_roof_tiles", "roof_tiles_blue"), ("roof_tiles", "roof_tiles_blue")],
        Var::B => &[("aether_gold", "gold_patina"), ("stone_bricks", "limestone_masonry"), ("ashlar", "limestone_masonry"), ("polished_stone", "limestone"), ("plaster", "limestone"), ("rubble_wall", "limestone_masonry"), ("fieldstone", "limestone_masonry"), ("clay_bricks", "sandstone"), ("mossy_roof_tiles", "roof_tiles")],
        Var::C => &[("aether_gold", "gold_patina"), ("limestone_masonry", "marble_ivory"), ("marble", "marble_ivory"), ("limestone", "marble_veined"), ("ashlar", "marble_veined"), ("polished_stone", "marble_polished"), ("stone_bricks", "marble_veined"), ("plaster", "marble_ivory"), ("sandstone", "marble_ivory"), ("rubble_wall", "marble_veined"), ("fieldstone", "marble_veined"), ("clay_bricks", "marble_veined"), ("aether_carved", "marble_frieze"), ("mossy_roof_tiles", "roof_tiles_violet"), ("roof_tiles", "roof_tiles_violet")],
    };
    // la matière la plus longue qui commence le nom (« limestone_masonry » avant « limestone »), puis la même forme dans la nouvelle
    let mut best: Option<(&str, &str)> = None;
    for &(a, b) in table { if (n == a || n.starts_with(&format!("{a}_"))) && best.is_none_or(|(x, _)| a.len() > x.len()) { best = Some((a, b)); } }
    if let Some((a, b)) = best { let suffixe = &n[a.len()..]; if crate::shapes::info(id).is_some() || suffixe.is_empty() { if let Some(k) = by_name(&format!("{b}{suffixe}")) { return k; } } }
    id
}

thread_local! {
    /// La matière des rives (les bordures des toits à pignon) du patron en cours : des pentes, jamais des blocs ; blanches, sauf
    /// l'ocre des maisons et ateliers B21 à B33 (hors la halle B27), comme sur leurs planches.
    static RIVE: std::cell::Cell<&'static str> = const { std::cell::Cell::new("marble") };
    /// La hauteur de toit déjà posée sur chaque colonne (u, w) du patron en cours : un pan plus bas posé ensuite s'efface,
    /// les toits qui se croisent (croupes, frontons, ailes) se raccordent sans gradins.
    static TOITS: std::cell::RefCell<std::collections::HashMap<(i32, i32), i32>> = std::cell::RefCell::new(std::collections::HashMap::new());
}
/// Un plan fait de rectangles (u0, w0, u1, w1) : corps de logis, avant-corps, pavillons, ailes.
type Plan<'a> = &'a [(i32, i32, i32, i32)];
fn dans(plan: Plan, u: i32, w: i32) -> bool { plan.iter().any(|&(a, b, c, d)| (a..=c).contains(&u) && (b..=d).contains(&w)) }
fn cases(plan: Plan) -> Vec<(i32, i32)> { let mut v: Vec<(i32, i32)> = plan.iter().flat_map(|&(a, b, c, d)| (a..=c).flat_map(move |u| (b..=d).map(move |w| (u, w)))).collect(); v.sort(); v.dedup(); v }
/// Le bord du plan : les cases dont une voisine est dehors ; `angle` quand deux voisines perpendiculaires sont dehors
/// (angle saillant) ; la normale sortante (sens de fenêtre : 0 vers +w, 1 vers +u, 2 vers −w, 3 vers −u).
fn bord(plan: Plan) -> Vec<(i32, i32, bool, u8)> {
    cases(plan).into_iter().filter_map(|(u, w)| { let o = [!dans(plan, u, w + 1), !dans(plan, u + 1, w), !dans(plan, u, w - 1), !dans(plan, u - 1, w)];
        if !o.iter().any(|&x| x) { return None; } let angle = (o[0] || o[2]) && (o[1] || o[3]); let f = (0..4).find(|&k| o[k]).unwrap() as u8; Some((u, w, angle, f)) }).collect()
}
fn rive() -> &'static str { RIVE.with(|r| r.get()) }

impl F<'_> {
    /// Un bloc tel quel, tourné (sans le style du quartier : la bannière bleue reste bleue).
    fn r(&mut self, u: i32, v: i32, w: i32, n: &str, f: u8) { let b = by_name(n).unwrap_or_else(|| panic!("bloc inconnu : {n}")); let id: Id = variant(b, (f + self.rot) % 4, false, false, false); let p = self.at(u, v, w); self.b.put_id(p, p, id); }
    /// Une porte d'entrée (deux blocs) dans un mur, ouvrant sur le côté `f`.
    fn porte(&mut self, u: i32, v: i32, w: i32, f: u8) { let d = by_name("door").unwrap(); for (k, up) in [(0, false), (1, true)] { let id = variant(d, (f + self.rot) % 4, false, false, up); let p = self.at(u, v + k, w); self.b.put_id(p, p, id); } }
    /// Une fenêtre (une colonne de `h` blocs) dans un mur dont la face regarde le côté `f`.
    fn fenetre(&mut self, u: i32, v: i32, w: i32, h: i32, f: u8) { for k in 0..h { self.r(u, v + k, w, "window", f); } }
    /// Une fenêtre éclairée (vitre chaude, légèrement lumineuse), comme sur les planches.
    fn vitre(&mut self, u: i32, v: i32, w: i32, h: i32, f: u8) { for k in 0..h { self.r(u, v + k, w, "window_lit", f); } }
    /// Une pergola de bois à la manière des planches : des poteaux (couches v0..=v1) aux angles de u0..=u1 × w0..=w1, deux
    /// longues poutres selon w qui débordent d'un bloc aux deux bouts, des traverses selon u tous les deux rangs, qui
    /// débordent aussi ; une liane au premier poteau.
    fn pergola(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v0: i32, v1: i32) {
        // des poteaux, deux longues poutres (moulures de bois sombre, un demi sur un demi) qui débordent d'un bloc, et des
        // lattes fines (baguettes) en travers, une par rang : une treille ajourée, pas un couvercle
        for (u, w) in [(u0, w0), (u1, w0), (u0, w1), (u1, w1)] { self.bx(u, v0, w, u, v1, w, "oak_post"); }
        let v = v1 + 1; for u in [u0, u1] { for w in w0 - 1..=w1 + 1 { self.r(u, v, w, "planks_dark_moulding", 1); } } for w in w0..=w1 { for u in u0 - 1..=u1 + 1 { if u != u0 && u != u1 { self.r(u, v, w, "planks_dark_fillet", 0); } } }
        for k in v0..=v1 { self.r(u0, k, w0 + 1, "vine", 2); }
    }
    /// Une liane qui grimpe sur le rang du perron de la couche v0 à v1, et une touffe de glycine en haut (sauf variante B).
    fn lianes(&mut self, u: i32, v0: i32, v1: i32, w: i32, glycine: bool) { for v in v0..=v1 { self.r(u, v, w, "vine", 0); } if glycine { self.r(u, v1 + 1, w, "wisteria_leaves", 0); } }
    /// Un escalier droit de `n` marches qui monte de `v` vers (du, dw), large de `l` (sur le côté +u ou +w).
    fn marches(&mut self, u: i32, w: i32, v: i32, du: i32, dw: i32, n: i32, l: i32, mat: &str) {
        let f: u8 = match (du, dw) { (0, 1) => 0, (0, -1) => 2, (1, 0) => 1, _ => 3 };
        for k in 0..n { for j in 0..l { let (x, z) = (u + du * k + if dw != 0 { j } else { 0 }, w + dw * k + if du != 0 { j } else { 0 }); self.r(x, v + k, z, mat, f); } }
    }

    /// Pose un patron du catalogue (son coin nord-ouest à l'origine de `F`).
    pub fn patron(&mut self, id: &str, v: Var) {
        RIVE.with(|r| r.set(if ("B21"..="B33").contains(&id) && id != "B27" { "ochre_sandstone" /* (les planches des maisons et ateliers : des rives ocre et mates, en pentes) */ } else if v == Var::B { "limestone" } else { "marble" })); TOITS.with(|t| t.borrow_mut().clear());
        let depuis = self.b.p.len();
        match id { "B02" => self.b02(v), "B03" => self.b03(v), "B04" => self.b04(v), "B05" => self.b05(v), "B06" => self.b06(v), "B07" => self.b07(v), "B08" => self.b08(v), "B09" => self.b09(v), "B10" => self.b10(v), "B11" => self.b11(v), "B12" => self.b12(v), "B13" => self.b13(v), "B14" => self.b14(v), "B15" => self.b15(v), "B16" => self.b16(v), "B17" => self.b17(v), "B18" => self.b18(v), "B19" => self.b19(v), "B20" => self.b20(v), "B21" => self.b21(v), "B22" => self.b22(v), "B23" => self.b23(v), "B24" => self.b24(v), "B25" => self.b25(v), "B26" => self.b26(v), "B27" => self.b27(v), "B28" => self.b28(v), "B29" => self.b29(v), "B30" => self.b30(v), "B31" => self.b31(v), "B32" => self.b32(v), "B33" => self.b33(v), "B34" => self.b34(v), "B35" => self.b35(v), "B36" => self.b36(v), "B37" => self.b37(v), "B38" => self.b38(v), "B39" => self.b39(v), "B40" => self.b40(v), "B41" => self.b41(v), "B42" => self.b42(v), "B43" => self.b43(v), "B44" => self.b44(v), "B45" => self.b45(v), "B46" => self.b46(v), "B47" => self.b47(v), "B48" => self.b48(v), "B50" => self.b50(v), _ => panic!("le patron {id} n'est pas encore bâti") }
        if ("B12"..="B33").contains(&id) { self.parer(id, depuis); }
        self.flancs(id, depuis); self.eteindre(id, depuis);
    }
    /// Pas de lampe semée dans les pièces : les lanternes, appliques, lustres, chandeliers, bougies, torches et braseros
    /// posés à l'intérieur (des murs tout autour, un toit au-dessus) s'en vont, avec la chaîne qui pendait un lustre ; ceux
    /// des façades, des porches et des rues restent. (Les âtres et les fours restent : ils font partie des pièces.)
    fn eteindre(&mut self, id: &str, depuis: usize) {
        let (l, d, h) = patron(id).unwrap().dims;
        let lampe = |n: &str| ["lantern", "wall_lantern", "wall_sconce", "chandelier", "candelabra", "candle", "torch", "storm_lantern", "moroccan_lantern", "glow_jar", "brazier"].iter().any(|k| n == *k || n.strip_prefix(k).is_some_and(|r| r.starts_with('_') || r.starts_with('@')));
        let plein = |n: &str| n != "air" && !lampe(n) && !n.starts_with("chain");
        let mut off = Vec::new();
        for v in 0..=h + 1 { for w in 0..d { for u in 0..l { if !lampe(self.nom(u, v, w, depuis)) { continue; }
            let ferme = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(du, dw)| (1..=l.max(d) + 1).map(|k| (u + du * k, w + dw * k)).take_while(|&(a, c)| a >= -1 && a <= l && c >= -1 && c <= d).any(|(a, c)| plein(self.nom(a, v, c, depuis))));
            let toit = (v + 1..=h + 2).any(|y| plein(self.nom(u, y, w, depuis)));
            if ferme && toit { off.push((u, v, w)); let mut y = v + 1; while self.nom(u, y, w, depuis).starts_with("chain") { off.push((u, y, w)); y += 1; } } } } }
        for (u, v, w) in off { self.air(u, v, w, u, v, w); }
    }

    /// Le nom du bloc posé en (u, v, w) du patron, pour l'instant.
    fn nom(&self, u: i32, v: i32, w: i32, depuis: usize) -> &'static str {
        let p = self.at(u, v, w); let n = self.b.p.len();
        GRILLE.with(|g| { let mut g = g.borrow_mut();
            if g.cle != (depuis, n) { *g = Grille::de(&self.b.p[depuis.min(n)..], (depuis, n)); }
            crate::blocks::BLOCKS[g.get(p) as usize].name })
    }
    /// Les flancs et l'arrière des patrons : là où un mur extérieur reste nu, des fenêtres aux hauteurs de celles de la
    /// façade, une toutes les trois cases, seulement là où une pièce est derrière (pas d'un escalier ni d'un mur plein), loin
    /// des angles.
    fn flancs(&mut self, id: &str, depuis: usize) {
        let (l, d, h) = patron(id).unwrap().dims;
        let fenetre = |n: &str| n.starts_with("window") || n.starts_with("stained_glass") || n.starts_with("verriere");
        // les rangs des fenêtres de la façade (les huit premiers rangs depuis l'avant)
        let mut rangs: Vec<i32> = Vec::new(); let mut modele = "window";
        for v in 1..h { 'r: for w in (d - 8).max(0)..d { for u in 0..l { let n = self.nom(u, v, w, depuis); if fenetre(n) { rangs.push(v); if !n.contains('@') && n.starts_with("window") { modele = n; } break 'r; } } } }
        if rangs.is_empty() { return; }
        let mur = |n: &str| { let b = &crate::blocks::BLOCKS[by_name(n).unwrap_or(0) as usize]; b.solid && b.opaque && matches!(b.shape, crate::blocks::Shape::Cube) && !n.contains("roof") && !n.contains("tile") && !n.contains("log") };
        let mut poses: Vec<(i32, i32, i32, &str)> = Vec::new(); let mut fenetres_posees: Vec<(usize, i32)> = Vec::new();
        // trois faces : l'ouest (u croissant vers l'intérieur), l'est, le nord (l'arrière)
        for face in 0..3 { let (n_t, n_d) = if face < 2 { (d, l) } else { (l, d) };
            for v in rangs.iter().copied() { for t in 2..n_t - 2 { if (t - 1) % 3 != 0 { continue; }
                let cell = |k: i32| -> (i32, i32) { match face { 0 => (k, t), 1 => (l - 1 - k, t), _ => (t, k) } };
                let Some(k) = (0..n_d / 2).find(|&k| { let (u, w) = cell(k); self.nom(u, v, w, depuis) != "air" }) else { continue };
                let (u, w) = cell(k); let (iu, iw) = cell(k + 1); let n = self.nom(u, v, w, depuis);
                if !mur(n) || self.nom(iu, v, iw, depuis) != "air" { continue; }
                // le mur continue autour (dessus, dessous, de part et d'autre), et rien ne dépasse devant
                let voisin = |dv: i32, dt: i32| { let (a, c) = match face { 0 => (k, t + dt), 1 => (l - 1 - k, t + dt), _ => (t + dt, k) }; mur(self.nom(a, v + dv, c, depuis)) };
                if !(voisin(1, 0) && voisin(-1, 0) && voisin(0, 1) && voisin(0, -1)) { continue; }
                let (ou, ow) = if k == 0 { (u - [1, -1, 0][face], w - [0, 0, 1][face]) } else { cell(k - 1) }; if k > 0 && self.nom(ou, v, ow, depuis) != "air" { continue; }
                poses.push((u, v, w, modele)); fenetres_posees.push((face, t));
            } } }
        // les murs aveugles (sans pièce derrière, donc sans fenêtre) : de loin en loin, du lierre qui grimpe depuis le sol, et,
        // sur le marbre et la pierre claire, un panneau sculpté à hauteur d'étage
        let metier = ("B21"..="B33").contains(&id); let clair = |n: &str| n.starts_with("marble") || n.starts_with("limestone") || n.starts_with("aether_marble") || n.starts_with("plaster") || n == "sandstone";
        for face in 0..3usize { let (n_t, n_d) = if face < 2 { (d, l) } else { (l, d) };
            for t in 2..n_t - 2 { if fenetres_posees.iter().any(|&(f, tt)| f == face && (tt - t).abs() <= 1) { continue; }
                let cell = |k: i32| -> (i32, i32) { match face { 0 => (k, t), 1 => (l - 1 - k, t), _ => (t, k) } };
                let Some(k) = (0..n_d / 2).find(|&k| { let (u, w) = cell(k); self.nom(u, 2, w, depuis) != "air" }) else { continue };
                let (u, w) = cell(k); let n2 = self.nom(u, 2, w, depuis); if !mur(n2) { continue; }
                let (ou, ow) = if k == 0 { (u - [1, -1, 0][face], w - [0, 0, 1][face]) } else { cell(k - 1) }; if self.nom(ou, 1, ow, depuis) != "air" { continue; }
                let hh = crate::noise::hash_float(t + 31 * face as i32, l * 7 + d, 501, 1);
                if hh < 0.16 && k >= 1 { let haut = (2 + (hh * 40.0) as i32).min(h - 2); for v in 1..=haut { if self.nom(ou, v, ow, depuis) == "air" && mur(self.nom(u, v, w, depuis)) { poses.push((ou, v, ow, "vine")); } else { break; } } }
                // le mur lui-même : un soubassement d'une autre pierre au pied, et, une case sur quatre, une chaîne verticale
                // (marbre veiné sur le marbre et la pierre claire, poteau de bois sombre sur les commerces et les ateliers)
                let (socle, chaine) = if metier { ("stone_bricks", "planks_dark") } else if clair(n2) { ("aether_carved", "marble_veined") } else { ("stone_bricks", "aether_carved") };
                let pilier = (t - 2) % 4 == 0;
                for v in 1..h { let (cu, cw) = cell(k); let n = self.nom(cu, v, cw, depuis); if !mur(n) { if v > 2 { break; } continue; }
                    let (xu, xw) = if k == 0 { (cu - [1, -1, 0][face], cw - [0, 0, 1][face]) } else { cell(k - 1) }; if self.nom(xu, v, xw, depuis) != "air" { continue; }
                    if v == 1 { poses.push((cu, v, cw, socle)); } else if pilier { poses.push((cu, v, cw, chaine)); } }
            } }
        for (u, v, w, n) in poses { self.n(u, v, w, n); }
    }
    /// Les petits détails de façade des planches, posés après coup sur les maisons, boutiques et ateliers (B12 à B33) là
    /// où la façade de la porte est encore nue : une jardinière sous chaque fenêtre des étages, un auvent au-dessus des
    /// fenêtres du rez-de-chaussée (bleu pour les maisons, rouge pour les commerces et les ateliers), deux lanternes de part et d'autre de la porte, l'enseigne
    /// pendue des commerces et des ateliers. Rien ne descend à hauteur de tête sur le rang où l'on marche.
    fn parer(&mut self, id: &str, depuis: usize) {
        let (l, d, h) = patron(id).unwrap().dims; let mut porte = None;
        for w in (d - 8).max(0)..d { for v in 1..=7 { for u in l / 2 - 2..=l / 2 + 2 { if self.nom(u, v, w, depuis).starts_with("door") { porte = Some((u, v, w)); } } } }
        let Some((du, dv, fw)) = porte else { return; }; let e = fw + 1; if e >= d { return; }
        let commerce = id == "B17" || id >= "B21"; let auvent = if commerce { "awning_red" } else { "awning_blue" };
        let plein = |n: &str| { let b = &crate::blocks::BLOCKS[by_name(n).unwrap_or(0) as usize]; b.solid && b.opaque };
        let mut poses: Vec<(i32, i32, &str)> = vec![];
        for u in 0..l { for v in dv..=h { if !self.nom(u, v, fw, depuis).starts_with("window") || self.nom(u, v, e, depuis) != "air" { continue; }
            if !self.nom(u, v + 1, fw, depuis).starts_with("window") && v + 1 >= dv + 2 && v + 1 <= dv + 3 && self.nom(u, v + 1, e, depuis) == "air" && plein(self.nom(u, v + 1, fw, depuis)) { poses.push((u, v + 1, auvent)); }
            if !self.nom(u, v - 1, fw, depuis).starts_with("window") && v - 1 >= dv + 2 && self.nom(u, v - 1, e, depuis) == "air" && plein(self.nom(u, v - 1, fw, depuis)) { poses.push((u, v - 1, "flower_box")); } } }
        for u in [du - 2, du + 2] { let v = dv + 2; if u >= 0 && u < l && self.nom(u, v, e, depuis) == "air" && plein(self.nom(u, v, fw, depuis)) { poses.push((u, v, "wall_lantern")); } }
        if commerce { for u in [du + 3, du - 3] { let v = dv + 3; if u >= 0 && u < l && self.nom(u, v, e, depuis) == "air" && self.nom(u, v - 1, e, depuis) == "air" && plein(self.nom(u, v, fw, depuis)) { poses.push((u, v, "hanging_sign")); break; } } }
        // les colombages des commerces et des ateliers (planches) : sur l'enduit des étages, vu du dehors sur les quatre faces,
        // un poteau de bois sombre toutes les trois cases et une sablière à chaque étage
        if id >= "B21" && id != "B27" /* (la halle marchande est une halle de pierre sur sa planche : arcades et piles, sans pans de bois) */ { let enduit = |n: &str| n.starts_with("plaster") || n == "limestone" || n == "limestone_masonry" || n == "sandstone" || n == "clay_bricks";
            // (la poutre d'étage ne traverse que les murs pleins, pas les pignons : sous les pentes, l'enduit clair entre les
            // poteaux, comme sur les planches)
            // (pas de poteau collé à un poteau que le patron a déjà posé : les pans restent lisibles, sans se changer en mur de bois)
            let mur_plein = |n: &str| n != "air" && !n.contains("slope") && !n.contains("ridge") && !n.contains("slab") && !n.starts_with("roof");
            let bois_pres = |n: &str| n.starts_with("planks") || n.starts_with("oak") || n.starts_with("spruce");
            let mut bois: Vec<(i32, i32, i32)> = vec![];
            for v in dv + 4..=h { let poutre = (v - dv - 4) % 4 == 0;
                for u in 0..l { for sens in [1, -1] { let mut w = if sens == 1 { 0 } else { d - 1 }; while w >= 0 && w < d && self.nom(u, v, w, depuis) == "air" { w += sens; }
                    if w >= 0 && w < d && enduit(self.nom(u, v, w, depuis)) && ((poutre && mur_plein(self.nom(1, v, w, depuis)) && mur_plein(self.nom(l - 2, v, w, depuis))) || (u % 3 == 0 && !bois_pres(self.nom(u - 1, v, w, depuis)) && !bois_pres(self.nom(u + 1, v, w, depuis)))) { bois.push((u, v, w)); } } }
                for w in 0..d { for sens in [1, -1] { let mut u = if sens == 1 { 0 } else { l - 1 }; while u >= 0 && u < l && self.nom(u, v, w, depuis) == "air" { u += sens; }
                    if u >= 0 && u < l && enduit(self.nom(u, v, w, depuis)) && ((poutre && mur_plein(self.nom(u, v, 1, depuis)) && mur_plein(self.nom(u, v, d - 2, depuis))) || (w % 3 == 0 && !bois_pres(self.nom(u, v, w - 1, depuis)) && !bois_pres(self.nom(u, v, w + 1, depuis)))) { bois.push((u, v, w)); } } } }
            for (u, v, w) in bois { self.n(u, v, w, "planks"); } /* (le chêne blond des planches, pas le bois sombre) */ }
        for (u, v, n) in poses { self.r(u, v, e, n, 0); }
    }

    /// B02 — Pavillon royal (23 × 19 × 15). Pavillon de réception de la cour : soubassement (0 à 1), rez-de-chaussée (2 à 6 :
    /// grand salon au tapis royal), étage (8 à 11 : suites d'honneur autour d'une galerie), toit en croupe de tuiles (12 à
    /// 15) à fleurons d'or, le fronton de l'avant-corps et son perron. Variantes : pavillon (A), de pierre (B), d'hiver (C,
    /// vitré, sans fleurons).
    fn b02(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (23, 19); let toit = "roof_tiles";
        let plan: Plan = &[(1, 0, 21, 14), (0, 3, 22, 12), (8, 14, 14, 16)];
        self.bx(1, 0, 0, l - 2, 1, d - 3, "ashlar"); self.bx(0, 0, 3, l - 1, 1, d - 3, "ashlar"); self.perron(4, 18, d - 1, 2, "limestone");
        for (u, w) in [(1, 16), (21, 16)] { self.cypres(u, 2, w, 3); } for u in [2, 20] { self.r(u, 2, 16, p.fleurs, 0); } for u in [2, 20] { self.vasque(u, 0, d - 2); }
        for u in [1, 21] { self.bx(u, 2, 14, u, 3, 14, "oak_log"); self.bx(u - 1, 4, 13, u + 1, 5, 15, "cherry_leaves"); }
        self.plancher(plan, 1, p.sol, p.taille); self.corps(plan, 2, 11, p.mur, p.taille); self.plancher(plan, 7, p.sol, p.taille);
        // les toits : la croupe, le fronton de l'avant-corps (oculus), les fleurons d'or sur les angles, le cristal au faîte
        self.croupe(0, 22, 0, 15, 12, toit, 15); self.voute_w(7, 15, 12, 17, 12, 3, toit, p.fin, 99, &[16], p.mur);
        for u in 3..=19 { for w in 3..=12 { if u == 3 || u == 19 || w == 3 || w == 12 { self.n(u, 15, w, p.fin); } } } for (du, dw) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { self.r(11 + du, 15, 7 + dw, &format!("{}_column", p.fin), 0); }
        if var != Var::C { for (u, w) in [(0, 3), (22, 3), (0, 12), (22, 12), (8, 16), (14, 16)] { self.r(u, 12, w, &format!("{}_column", p.fin), 0); self.r(u, 13, w, &format!("{}_nub", p.fin), 0); } }
        self.n(11, 15, 7, "crystal_blue");
        // la façade : la porte haute sous son arc, les baies cintrées, les bannières entre les baies, les cordons dorés
        self.porte(11, 2, 16, 0); for v in 4..=5 { self.r(11, v, 16, "window_lit", 0); } self.r(11, 6, 16, "stone_arch", 0); for v in 8..=10 { for u in 10..=12 { self.r(u, v, 16, "window_lit", 0); } } for u in 10..=12 { self.r(u, 11, 16, "stone_arch", 0); }
        self.baies(plan, 3, 3, 2, &[(11, 16)], true); self.baies(plan, 8, 3, 2, &[(11, 16)], var == Var::C);
        for (u, w) in [(9, 17), (13, 17)] { for v in 3..=6 { self.r(u, v, w, p.banniere.unwrap_or("banner_violet"), 0); } }
        self.cordon(0, l - 1, 7, d - 3, p.fin); self.cordon(8, 14, 7, d - 2, p.fin); for u in [8, 14] { self.colonnette(u, 17, 2, 6, p.fin, p.taille); }
        // dedans : le grand salon (tapis, fontaine d'Éther au centre, canapés), l'escalier à l'ouest, les suites à l'étage
        for w in 2..=15 { for u in 10..=12 { self.r(u, 2, w, "carpet_violet", 0); } } self.vasque(11, 2, 7);
        for (u, w) in [(6, 5), (6, 10), (16, 5), (16, 10)] { self.r(u, 2, w, "armchair", if u < 11 { 1 } else { 3 }); self.r(u + if u < 11 { 1 } else { -1 }, 2, w, "table", 0); }
        self.marches(2, 2, 2, 1, 0, 5, 1, "planks_stairs"); for k in 1..5 { self.bx(2 + k, 2, 2, 2 + k, 1 + k, 2, "planks"); } self.air(3, 7, 2, 6, 7, 2);
        for (u, s) in [(3, 1), (19, -1)] { self.n(u, 8, 9, "bed"); self.n(u, 8, 10, "bed_foot"); self.r(u + s, 8, 9, "chest", 0); self.r(u, 8, 13, "wardrobe", 2); self.r(u + 2 * s, 8, 6, "dresser", 0); }
        for u in [7, 15] { self.bx(u, 8, 4, u, 11, 13, p.mur); self.air(u, 8, 8, u, 9, 8); } for (u, w) in [(11, 7), (4, 8), (18, 8)] { self.r(u, 6, w, "chandelier", 0); } self.r(11, 11, 8, "chandelier", 0);
    }

    /// B05 — Administration centrale (25 × 21 × 18). Le hall d'accueil et les guichets (rez-de-chaussée, 2 à 5), les
    /// bureaux et les archives (7 à 9), la direction (11 à 13) ; le portique à quatre colonnes et son fronton, le grand
    /// perron, les fontaines du parvis, la croupe et la coupole centrale. Variantes : (A) marbre, (B) pierre, (C) archives
    /// (sans fontaines, lierre).
    fn b05(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (25, 21); let toit = "roof_tiles";
        let plan: Plan = &[(2, 1, 22, 15), (1, 4, 4, 12), (20, 4, 23, 12)];
        self.bx(0, 0, 0, l - 1, 1, d - 3, "ashlar"); self.perron(8, 16, d - 1, 2, "limestone");
        if var != Var::C { for u in [4, 20] { self.vasque(u, 2, 17); } } for (u, w) in [(1, 17), (23, 17), (7, 17), (17, 17), (0, 0), (24, 0)] { self.cypres(u, 2, w, 3); }
        self.plancher(plan, 1, p.sol, p.taille); self.corps(plan, 2, 13, p.mur, p.taille); self.plancher(plan, 6, p.sol, p.taille); self.plancher(plan, 10, p.sol, p.taille);
        // le portique : quatre colonnes, l'entablement, le fronton et son tympan ; la porte
        for u in [9, 11, 13, 15] { self.colonnette(u, 17, 2, 9, p.fin, p.taille); } self.bx(8, 10, 16, 16, 10, 18, p.taille);
        self.fronton(8, 16, 13, 18, 11, toit, p.mur, 18); for k in 0..4 { self.bx(9 + k, 11 + k, 16, 15 - k, 11 + k, 17, p.taille); } self.porte(12, 2, 15, 0); for v in 4..=5 { self.r(12, v, 15, "window_lit", 0); }
        // les toits : la croupe, la coupole au milieu ; les souches
        self.croupe(1, 23, 0, 15, 14, toit, 15); self.coupole(12, 7, 15, 2, toit, p.fin, None);
        for u in [4, 20] { self.bx(u, 15, 3, u, 16, 3, "clay_bricks"); self.n(u, 17, 3, "chimney_pot"); }
        // les baies (cintrées en bas), les bannières entre les colonnes, les cordons, le lierre (C)
        self.baies(plan, 3, 2, 2, &[(12, 15)], true); self.baies(plan, 7, 2, 2, &[(12, 15)], false); self.baies(plan, 11, 2, 2, &[(12, 15)], false);
        for u in [10, 14] { for v in 4..=8 { self.r(u, v, 16, p.banniere.unwrap_or("banner_violet"), 0); } } self.cordon(2, 22, 6, 16, p.fin); self.cordon(2, 22, 10, 16, p.fin);
        if var == Var::C { for (u, w) in [(1, 13), (23, 13)] { self.lianes(u, 2, 9, w, false); } }
        // dedans : le hall au tapis, les guichets (tables à l'est et à l'ouest), l'escalier ; bureaux, archives ; direction
        for w in 2..=14 { self.r(12, 2, w, "carpet_violet", 0); } for u in [5, 6, 7, 17, 18, 19] { self.r(u, 2, 9, "table", 0); self.r(u, 2, 10, "chair", 0); } self.n(12, 2, 4, "statue_base"); self.n(12, 3, 4, "statue_top");
        self.marches(5, 2, 2, 1, 0, 4, 1, "planks_stairs"); for k in 1..4 { self.bx(5 + k, 2, 2, 5 + k, 1 + k, 2, "planks"); } self.air(5, 6, 2, 8, 6, 2);
        self.marches(19, 2, 7, -1, 0, 3, 1, "planks_stairs"); for k in 1..3 { self.bx(19 - k, 7, 2, 19 - k, 6 + k, 2, "planks"); } self.air(17, 10, 2, 19, 10, 2);
        for u in [3, 4, 20, 21] { for v in 7..=8 { self.n(u, v, 13, "bookshelf"); } } for u in [9, 15] { self.r(u, 7, 8, "writing_desk", 2); self.r(u, 7, 9, "chair", 0); }
        for u in 10..=14 { self.r(u, 11, 7, "table", 0); } for u in [10, 14] { self.r(u, 11, 6, "chair", 0); self.r(u, 11, 8, "chair", 2); } self.r(12, 11, 12, "writing_desk", 0); for u in [4, 20] { for v in 11..=12 { self.n(u, v, 6, "bookshelf"); } }
        for (u, v, w) in [(12, 5, 8), (12, 9, 8), (12, 13, 9)] { self.r(u, v, w, "chandelier", 0); }
    }

    /// B03 — Résidence des hauts dignitaires (29 × 23 × 22). Un château : rez-de-chaussée de réception (2 à 6), étage des
    /// suites (8 à 11), combles aménagés (13 à 16) dans un toit à la Mansart (le brisis en bordure, les lucarnes, le terrasson
    /// en croupe jusqu'à 21, les épis d'or) ; l'avant-corps à fronton et son balcon sur le perron, deux pavillons d'angle
    /// à toits pointus, la glycine. Variantes : (A) marbre, (B) pierre, (C) sans glycine, toits violets (palette).
    fn b03(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (29, 23); let toit = "roof_tiles"; let or = p.fin;
        let plan: Plan = &[(1, 1, 27, 17), (10, 17, 18, 20), (0, 13, 6, 19), (22, 13, 28, 19)];
        self.bx(0, 0, 0, l - 1, 1, d - 3, "ashlar"); self.perron(2, 26, d - 1, 2, "limestone");
        for (u, w) in [(8, 20), (20, 20)] { self.cypres(u, 2, w, 4); } for u in [9, 19] { self.r(u, 2, 20, "lantern", 0); }
        self.plancher(plan, 1, p.sol, p.taille); self.corps(plan, 2, 11, p.mur, p.taille); self.plancher(plan, 7, p.sol, p.taille);
        // le brisis (tuiles en bordure à la couche 12), les combles en retrait, leurs lucarnes, le terrasson en croupe
        self.croupe(1, 27, 1, 17, 12, toit, 13); let comble: Plan = &[(2, 2, 26, 16)];
        self.plancher(comble, 12, p.sol, p.taille); self.air(3, 13, 3, 25, 16, 15); self.corps(comble, 13, 16, p.mur, p.taille);
        for u in [4, 8, 20, 24] { for v in 14..=15 { self.r(u, v, 16, "window_lit", 0); self.r(u, v, 2, "window_lit", 2); } } for w in [6, 12] { for v in 14..=15 { self.r(2, v, w, "window_lit", 3); self.r(26, v, w, "window_lit", 1); } }
        self.croupe(2, 26, 2, 16, 17, toit, 21); for u in [8, 20] { self.r(u, 22, 9, &format!("{or}_column"), 0); }
        for u in [5, 23] { self.bx(u, 18, 4, u, 21, 4, "clay_bricks"); self.n(u, 22, 4, "chimney_pot"); }
        // les pavillons d'angle (toits pointus, épis), l'avant-corps (fronton plein, oculus), le balcon et sa porte
        for u0 in [0, 22] { self.croupe(u0, u0 + 6, 13, 20, 12, toit, 19); self.r(u0 + 3, 16, 16, &format!("{or}_column"), 0); }
        self.fronton(10, 18, 15, 21, 12, toit, p.mur, 20); for k in 0..4 { self.bx(11 + k, 12 + k, 16, 17 - k, 12 + k, 19, p.taille); }
        self.bx(12, 7, 21, 16, 7, 21, p.taille); for u in [12, 16] { self.r(u, 6, 21, "corbel", 0); } for u in 12..=16 { self.r(u, 8, 21, "balustrade_stone", 0); } self.porte(14, 8, 20, 0);
        self.porte(14, 2, 20, 0); for v in 4..=5 { self.r(14, v, 20, "window_lit", 0); } self.r(14, 6, 20, "stone_arch", 0);
        // les baies, les cordons dorés, les bannières de l'avant-corps, la glycine
        self.baies(plan, 3, 3, 2, &[(14, 20)], true); self.baies(plan, 8, 3, 2, &[(14, 20)], false);
        self.cordon(1, 27, 7, 18, or); for u in [11, 17] { for v in 3..=6 { self.r(u, v, 21, p.banniere.unwrap_or("banner_violet"), 0); } }
        if var != Var::C { for u in [9, 19] { self.lianes(u, 3, 10, 18, true); } for u in [3, 25] { self.r(u, 7, 20, "wisteria_leaves", 0); } }
        for u in [3, 25] { self.r(u, 2, 20, "flower_pot", 0); }
        // dedans : le hall et son tapis, les salons, la salle à manger, le bureau ; les suites ; le salon des combles
        for w in 2..=19 { self.r(14, 2, w, "carpet_violet", 0); } for u in [9, 19] { self.bx(u, 2, 2, u, 6, 12, p.mur); self.air(u, 2, 8, u, 3, 8); }
        for u in 3..=7 { self.r(u, 2, 9, "table", 0); self.r(u, 2, 8, "chair", 0); self.r(u, 2, 10, "chair", 2); } for (u, w) in [(21, 6), (21, 10), (25, 8)] { self.r(u, 2, w, "armchair", 1); } self.r(26, 2, 4, "fireplace", 3); self.r(23, 2, 12, "writing_desk", 2);
        self.marches(3, 2, 2, 1, 0, 5, 1, "planks_stairs"); for k in 1..5 { self.bx(3 + k, 2, 2, 3 + k, 1 + k, 2, "planks"); } self.air(3, 7, 2, 7, 7, 2);
        self.marches(25, 3, 8, -1, 0, 4, 1, "planks_stairs"); for k in 1..4 { self.bx(25 - k, 8, 3, 25 - k, 7 + k, 3, "planks"); } self.air(22, 12, 3, 25, 12, 3);
        for (u, s) in [(4, 1), (24, -1)] { self.n(u, 8, 12, "bed"); self.n(u, 8, 13, "bed_foot"); self.r(u + s, 8, 12, "chest", 0); self.r(u + 2 * s, 8, 15, "wardrobe", 2); }
        for u in [11, 17] { self.r(u, 8, 8, "bookshelf", 0); self.n(u, 9, 8, "bookshelf"); } for u in 12..=16 { self.r(u, 13, 9, "table", 0); } for u in [12, 16] { self.r(u, 13, 8, "chair", 0); self.r(u, 13, 10, "chair", 2); }
        for (u, v, w) in [(14, 6, 10), (5, 6, 9), (23, 6, 8), (14, 11, 10), (14, 16, 9)] { self.r(u, v, w, "chandelier", 0); }
    }

    /// Un édifice public à l'antique, commun au Conseil, au tribunal et aux sièges de faction, bâti comme sur les planches :
    /// quatre ailes autour d'un atrium couvert (la salle d'honneur, éclairée par le tambour de la coupole), chaque aile sous
    /// son propre toit à deux pentes (on voit des faîtes, plus une grande terrasse plate), deux ou quatre pavillons d'angle
    /// plus hauts sous de petites coupoles à côtes d'or (ou des tourelles) ; soubassement de `pl` couches et grand perron, portique de `cols`
    /// colonnes sur deux niveaux et son fronton plein, coupole de rayon `r` sur un tambour vitré au-dessus de l'atrium.
    /// Rend les planchers (couche de chaque sol, la dernière est le plafond), le milieu de l'atrium et son étendue.
    fn edifice(&mut self, var: Var, id: &str, pl: i32, n: i32, cols: i32, r: i32, pav4: bool, verre: bool, tour: bool) -> (Vec<i32>, i32, (i32, i32, i32, i32)) {
        let p = pal(var); let (l, d, hh) = patron(id).unwrap().dims; let toit = "roof_tiles"; let fw = d - 6; let cu = l / 2; let or = p.fin;
        let mut pavs = vec![(1, fw - 6, 7, fw), (l - 8, fw - 6, l - 2, fw)]; if pav4 { pavs.push((1, 1, 7, 7)); pavs.push((l - 8, 1, l - 2, 7)); }
        let mut pz = vec![(2, 1, l - 3, 7), (2, fw - 6, l - 3, fw), (2, 1, 8, fw), (l - 9, 1, l - 3, fw)]; pz.extend(pavs.iter().copied()); let plan: Plan = &pz;
        let at = (9, 8, l - 10, fw - 7); let cwa = (at.1 + at.3) / 2;
        let rb = hh - r - 5; let t = rb - pl - (n - 1); let mut sols = vec![pl - 1]; for i in 0..n { let hi = t / n + if i < t % n { 1 } else { 0 }; let f = sols[i as usize] + hi + 1; sols.push(f); }
        let (c0, c1) = (cu - (cols - 1), cu + (cols - 1)); let fe = sols[2.min(n as usize)];
        // le soubassement, le perron, les statues, les fontaines du parvis, les cyprès
        self.bx(0, 0, 0, l - 1, pl - 1, d - 1 - pl, "ashlar"); self.perron(c0 - 1, c1 + 1, d - 1, pl, "limestone");
        if pl <= 3 { for u in [c0 - 3, c1 + 3] { self.n(u, pl, d - 1 - pl, "statue_base"); self.n(u, pl + 1, d - 1 - pl, "statue_top"); } }
        if var != Var::C { for u in [3, l - 4] { if d - 1 - pl < d - 3 { self.vasque(u, 0, d - 2); } } }
        if pl <= 3 { for (u, w) in [(0, d - 1 - pl), (l - 1, d - 1 - pl)] { self.cypres(u, pl, w, 3); } }
        // les ailes, les planchers (l'atrium reste ouvert sur toute la hauteur), les murs
        for &f in &sols[..n as usize] { self.plancher(plan, f, p.sol, p.taille); } self.corps(plan, pl, rb - 1, p.mur, p.taille);
        self.bx(at.0, rb, at.1, at.2, rb, at.3, p.taille);
        // le portique : colonnes sur deux niveaux, l'entablement, le fronton plein et son tympan ; la porte, les bannières
        for k in 0..cols { self.colonnette(c0 + 2 * k, fw + 2, pl, fe - 1, or, p.taille); } self.bx(c0 - 1, fe, fw + 1, c1 + 1, fe, fw + 3, p.taille);
        self.fronton(c0 - 1, c1 + 1, fw - 2, fw + 3, fe + 1, toit, p.mur, fw + 3); for k in 0..cols { self.bx(c0 + k, fe + 1 + k, fw - 2, c1 - k, fe + 1 + k, fw + 2, p.taille); }
        self.porte(cu, pl, fw, 0); for v in pl + 2..fe - 1 { self.r(cu, v, fw, "window_lit", 0); }
        for u in [cu - 2, cu + 2] { for v in pl + 2..fe - 1 { self.r(u, v, fw + 1, p.banniere.unwrap_or("banner_violet"), 0); } }
        // les toits : une croupe à deux pentes par aile (faîtes), les pavillons plus hauts en pointe, le tambour et la coupole
        for &(u0, w0, u1, w1) in &pavs { self.bx(u0 - 1, rb, w0 - 1, u1 + 1, rb + 1, w1 + 1, p.taille); self.bx(u0, rb, w0, u1, rb + 1, w1, p.mur); self.cordon(u0, u1, rb, if w1 == fw { fw + 1 } else { w0 - 1 }, or);
            if tour { self.croupe(u0 - 1, u1 + 1, w0 - 1, w1 + 1, rb + 2, toit, rb + 3); self.tourelle((u0 + u1) / 2, (w0 + w1) / 2, rb + 4, 2, p.mur, toit, or); }
            else { self.croupe(u0 - 1, u1 + 1, w0 - 1, w1 + 1, rb + 2, toit, rb + 2); self.coupole((u0 + u1) / 2, (w0 + w1) / 2, rb + 3, 2, toit, or, Some("gold_patina")); } }
        self.croupe(1, l - 2, 0, 8, rb, toit, 99); self.croupe(1, l - 2, fw - 7, fw + 1, rb, toit, 99); self.croupe(1, 9, 0, fw + 1, rb, toit, 99); self.croupe(l - 10, l - 2, 0, fw + 1, rb, toit, 99);
        let rt = r as f64 + 1.5; for du in -r - 1..=r + 1 { for dw in -r - 1..=r + 1 { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd > rt { continue; }
            for v in rb + 1..=rb + 3 { let bord = dd > rt - 1.0; let m = if bord && (du == 0 || dw == 0 || du.abs() == dw.abs()) && v >= rb + 2 { "window_lit" } else if bord { p.mur } else { p.taille }; self.r(cu + du, v, cwa + dw, m, if dw > 0 { 0 } else if dw < 0 { 2 } else if du > 0 { 3 } else { 1 }); } } }
        if verre { self.coupole_verre(cu, cwa, rb + 4, r, or); } else { self.coupole(cu, cwa, rb + 4, r, toit, or, Some("gold_patina")); }
        for u in [12, l - 13] { self.bx(u, rb + 1, 3, u, rb + 3, 3, "clay_bricks"); self.n(u, rb + 4, 3, "chimney_pot"); }
        // les baies de chaque niveau (dehors et sur l'atrium) ; les cordons entre les niveaux ; le lierre (C)
        for i in 0..n as usize { let (a, b) = (sols[i], sols[i + 1]); let h = (b - a - 2).clamp(1, 3); self.baies(plan, a + 2, h, 2, &[(cu, fw)], i == 0); if i > 0 { self.cordon(2, l - 3, a, fw + 1, or); } }
        if var == Var::C { for u in [0, l - 1] { self.lianes(u, pl, fe, fw - 3, true); } }
        // dedans : le hall et son tapis jusqu'au milieu de l'atrium, la grande baie du hall sur l'atrium ; les escaliers
        for w in cwa..fw { self.r(cu, pl, w, "carpet_violet", 0); } self.air(cu - 1, pl, fw - 6, cu + 1, pl + 2, fw - 6); for u in cu - 1..=cu + 1 { self.r(u, pl + 3, fw - 6, "stone_arch", 0); }
        self.air(cu - 1, pl, 7, cu + 1, pl + 2, 7);
        for i in 0..n as usize - 1 { let (a, b) = (sols[i], sols[i + 1]); let k = b - a - 1; let (u0, du) = if i % 2 == 0 { (3, 1) } else { (l - 4, -1) };
            self.air(u0.min(u0 + du * (k - 1)), b, 2, u0.max(u0 + du * (k - 1)), b, 2); self.marches(u0, 2, a + 1, du, 0, k, 1, "planks_stairs"); for j in 1..k { self.bx(u0 + du * j, a + 1, 2, u0 + du * j, a + j, 2, "planks"); } }
        // à chaque niveau : des bureaux dans l'aile de façade, des bibliothèques dans l'aile du fond, les lustres
        for i in 0..n as usize { let v = sols[i] + 1; for s in [-1, 1] { let u0 = cu + s * 4; for k in 0..4 { self.r(u0 + s * k, v, fw - 3, "table", 0); } for k in [0, 3] { self.r(u0 + s * k, v, fw - 4, "chair", 0); self.r(u0 + s * k, v, fw - 2, "chair", 2); }
            if i > 0 { for u in [cu - 5, cu - 4, cu + 4, cu + 5] { self.n(u, v, 2, "bookshelf"); self.n(u, v + 1, 2, "bookshelf"); } } self.r(cu + s * 5, sols[i + 1] - 1, fw - 3, "chandelier", 0); } }
        self.r(cu, rb - 1, cwa, "chandelier", 0);
        (sols, cwa, at)
    }

    /// B04 — Hôtel du Conseil (39 × 29 × 26) : l'accueil et les registres (rez-de-chaussée), les bureaux des conseillers et les
    /// archives (étages) autour de la salle du Conseil sous la grande coupole (l'atrium : la table ronde des conseillers) ;
    /// quatre tours rondes aux angles (tambours et coupoles à côtes d'or), portique à six colonnes. Variantes : (A) marbre, (B) pierre, (C) lierre, sans fontaines.
    fn b04(&mut self, var: Var) { let (s, cw, _) = self.edifice(var, "B04", 3, 3, 6, 4, true, false, false); let (v, cu) = (s[0] + 1, 19);
        for (du, dw) in [(-2, -1), (-2, 0), (-2, 1), (2, -1), (2, 0), (2, 1), (-1, -2), (0, -2), (1, -2), (-1, 2), (0, 2), (1, 2)] { self.r(cu + du, v, cw + dw, "table", 0); }
        for (du, dw, f) in [(-3, 0, 1), (3, 0, 3), (0, -3, 0), (0, 3, 2), (-3, -2, 1), (3, 2, 3)] { self.r(cu + du, v, cw + dw, "armchair", f); } self.r(cu, v, cw, "carpet_violet", 0);
        // d'après la planche : les quatre pavillons d'angle deviennent des tours rondes ; leurs coins coupés sur toute la hauteur,
        // et au-dessus des toits un tambour rond aux baies éclairées, cerclé d'or, sous sa coupole à côtes d'or
        let (l, d, _) = patron("B04").unwrap().dims; let (fw, rb) = (d - 6, s[3]); let p = pal(var); let (m, t, or) = (p.mur, p.taille, p.fin);
        for (u0, w0, u1, w1) in [(1, fw - 6, 7, fw), (l - 8, fw - 6, l - 2, fw), (1, 1, 7, 7), (l - 8, 1, l - 2, 7)] { let (cx, cz) = ((u0 + u1) / 2, (w0 + w1) / 2);
            for (cu_, cw_, iu, iw) in [(u0, w0, u0 + 1, w0 + 1), (u1, w0, u1 - 1, w0 + 1), (u0, w1, u0 + 1, w1 - 1), (u1, w1, u1 - 1, w1 - 1)] { if cu_ == 1 || cu_ == l - 2 { if !(w0 == 1 && cw_ == w1) && !(w1 == fw && cw_ == w0) { self.air(cu_, 3, cw_, cu_, rb + 1, cw_); self.bx(iu, 3, iw, iu, rb + 1, iw, m); } } }
            self.air(cx - 3, rb + 2, cz - 3, cx + 3, rb + 9, cz + 3);
            for du in -3..=3 { for dw in -3..=3 { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd > 3.3 { continue; } for vv in rb + 2..=rb + 4 { let bord = dd > 2.3; let m2 = if bord && vv == rb + 3 && (du == 0 || dw == 0) { "window_lit" } else if bord { m } else { t }; self.r(cx + du, vv, cz + dw, m2, if dw > 0 { 0 } else if dw < 0 { 2 } else if du > 0 { 3 } else { 1 }); } if dd > 2.3 { self.n(cx + du, rb + 4, cz + dw, or); } } }
            self.coupole(cx, cz, rb + 5, 3, "roof_tiles", or, Some("gold_patina")); }
    }


    /// B06 — Tribunal d'Aethéria (31 × 25 × 24) : la salle d'audience dans l'atrium sous la coupole (l'estrade des juges au
    /// fond, les bancs du public), l'accueil et le greffe en façade, la bibliothèque juridique et le bureau du juge aux étages ;
    /// deux pavillons, la colonnade continue de la façade sous son entablement bordé d'or et l'attique qui monte au toit.
    fn b06(&mut self, var: Var) { let (s, _, at) = self.edifice(var, "B06", 3, 3, 6, 3, false, false, false); let (v, cu) = (s[0] + 1, 15);
        self.bx(cu - 3, v, at.1, cu + 3, v, at.1, "polished_stone"); self.r(cu, v + 1, at.1, "writing_desk", 2); for u in [cu - 2, cu, cu + 2] { self.r(u, v + 1, at.1, "armchair", 2); }
        for w in [at.3 - 2, at.3] { for u in (cu - 4..=cu - 2).chain(cu + 2..=cu + 4) { self.r(u, v, w, "bench", 2); } }
        // d'après la planche : une façade de temple, la colonnade continue sur toute la largeur, sous un entablement continu
        // bordé d'or (le fronton reste au milieu)
        let (l, d, _) = patron("B06").unwrap().dims; let (fw, fe) = (d - 6, s[2]); let p = pal(var); let (t, or) = (p.taille, p.fin);
        for u in (3..=l - 4).step_by(2) { if (9..=21).contains(&u) { continue; } self.colonnette(u, fw + 2, 3, fe - 1, or, t); } self.bx(2, fe, fw + 1, l - 3, fe, fw + 3, t); self.cordon(2, l - 3, fe, fw + 4, or); self.bx(2, fe + 1, fw + 1, l - 3, s[3] - 1, fw + 1, pal(var).mur);
    }


    /// B07 — Siège de faction (35 × 29 × 30) : hall et recrutement, salle des membres, salle stratégique (la table des cartes
    /// dans l'atrium, sous la haute tour carrée), bureau du chef et ses appartements (quatre niveaux) ; quatre pavillons,
    /// colonnade de huit colonnes ; les bannières de la faction tout autour de l'atrium.
    fn b07(&mut self, var: Var) { let (s, cw, at) = self.edifice(var, "B07", 3, 4, 8, 4, true, false, false); let (v, cu) = (s[0] + 1, 17); let b = pal(var).banniere.unwrap_or("banner_violet");
        for u in cu - 2..=cu + 2 { for w in cw - 1..=cw + 1 { self.r(u, v, w, "table", 0); } } for u in [cu - 3, cu + 3] { self.r(u, v, cw, "chair", if u < cu { 1 } else { 3 }); }
        for u in (at.0 + 1..at.2).step_by(3) { for k in 0..3 { self.r(u, v + 2 + k, at.1, b, 0); } }
        // d'après la planche : la coupole cède la place à une haute tour carrée au-dessus de l'atrium (pilastres d'angle, baies
        // éclairées, beffroi en arcs, cordon d'or, flèche de tuiles à l'épi d'or) ; les toits des ailes
        // que le tambour avait mangés sont refaits
        let (l, d, hh) = patron("B07").unwrap().dims; let (fw, rb) = (d - 6, s[4]); let p = pal(var); let (m, t, or, toit) = (p.mur, p.taille, p.fin, "roof_tiles");
        for du in -6..=6 { for dw in -6..=6 { if ((du * du + dw * dw) as f64) <= 5.6f64 * 5.6 { self.air(cu + du, rb + 1, cw + dw, cu + du, hh, cw + dw); } } }
        self.croupe(1, l - 2, 0, 8, rb, toit, 99); self.croupe(1, l - 2, fw - 7, fw + 1, rb, toit, 99); self.croupe(1, 9, 0, fw + 1, rb, toit, 99); self.croupe(l - 10, l - 2, 0, fw + 1, rb, toit, 99); self.croupe(at.0 - 1, at.2 + 1, at.1 - 1, at.3 + 1, rb, toit, rb + 1);
        self.bx(cu - 3, rb + 1, cw - 3, cu + 3, hh - 4, cw + 3, m); for (du, dw) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] { self.bx(cu + du, rb + 1, cw + dw, cu + du, hh - 4, cw + dw, t); }
        for (du, dw, f) in [(0, 3, 0), (0, -3, 2), (3, 0, 3), (-3, 0, 1)] { for k in [-1, 1] { let (u, w) = if du == 0 { (cu + k, cw + dw) } else { (cu + du, cw + k) }; self.r(u, rb + 2, w, "window_lit", f); self.r(u, hh - 6, w, "window_lit", f); self.r(u, hh - 5, w, "stone_arch", f); } }
        for du in -3i32..=3 { for dw in -3i32..=3 { if du.abs() == 3 || dw.abs() == 3 { self.n(cu + du, hh - 4, cw + dw, or); } } }
        self.croupe(cu - 3, cu + 3, cw - 3, cw + 3, hh - 3, toit, 99); self.r(cu, hh, cw, "gold_patina_peak", 0);
    }


    /// Un petit édifice savant (laboratoire, centre médical) bâti comme sur les planches : un corps central sous une croupe
    /// portant la coupole sur son tambour vitré, deux ailes plus basses en retrait sous leurs propres croupes, le portique
    /// à quatre colonnes d'un niveau et son fronton plein, le perron, les fontaines et les braseros du parvis, les pinacles
    /// d'or aux angles du corps central. Deux niveaux ; rend (planchers, milieu du hall, rang de façade).
    fn savant(&mut self, var: Var, id: &str, pl: i32, r: i32, verre: bool) -> (Vec<i32>, i32, i32) {
        let p = pal(var); let (l, d, hh) = patron(id).unwrap().dims; let toit = "roof_tiles"; let fw = d - 4; let cu = l / 2; let or = p.fin;
        let plan: Plan = &[(cu - 5, 1, cu + 5, fw), (1, 3, cu - 6, fw - 1), (cu + 6, 3, l - 2, fw - 1)];
        let rb = hh - r - 4; let t = rb - pl - 1; let h0 = (t + 1) / 2; let sols = vec![pl - 1, pl + h0, rb]; let fe = sols[1]; let (c0, c1) = (cu - 3, cu + 3); let cw = fw / 2;
        // le soubassement, le perron, les fontaines, les braseros, les cyprès
        self.bx(0, 0, 0, l - 1, pl - 1, d - 1 - pl, "ashlar"); self.perron(c0 - 1, c1 + 1, d - 1, pl, "limestone");
        if var != Var::C { for u in [2, l - 3] { self.vasque(u, 0, d - 2); } } for u in [c0 - 2, c1 + 2] { self.r(u, 0, fw + 2, "brazier", 0); }
        for u in [0, l - 1] { self.cypres(u, pl, fw + 1, 3); self.cypres(u, pl, 1, 3); }
        // le corps, les planchers, les cloisons entre le hall et les ailes (une porte à chaque niveau)
        self.plancher(plan, sols[0], p.sol, p.taille); self.plancher(plan, sols[1], p.sol, p.taille); self.corps(plan, pl, rb - 1, p.mur, p.taille); self.plancher(plan, rb, p.taille, p.taille);
        for u in [cu - 5, cu + 5] { self.bx(u, pl, 3, u, rb - 1, fw - 1, p.mur); for &f in &sols[..2] { self.air(u, f + 1, fw - 3, u, f + 2, fw - 3); } }
        // le portique, l'entablement, le fronton plein (son médaillon d'or), la porte, les bannières
        for k in 0..4 { self.colonnette(c0 + 2 * k, fw + 1, pl, fe - 1, or, p.taille); } self.bx(c0 - 1, fe, fw + 1, c1 + 1, fe, fw + 1, p.taille);
        self.fronton(c0 - 1, c1 + 1, fw - 3, fw + 1, fe + 1, toit, p.mur, fw + 1); for k in 0..4 { self.bx(c0 + k, fe + 1 + k, fw - 3, c1 - k, fe + 1 + k, fw, p.taille); } self.r(cu, fe + 2, fw + 2, &format!("{or}_nub"), 0);
        self.porte(cu, pl, fw, 0); for v in pl + 2..fe { self.r(cu, v, fw, "window_lit", 0); } for u in [cu - 2, cu + 2] { for v in pl + 1..fe - 1 { self.r(u, v, fw + 1, p.banniere.unwrap_or("banner_red"), 0); } }
        // les toits : les ailes, le corps central, le tambour vitré, la coupole ; les pinacles d'or
        for (u0, u1) in [(0, cu - 5), (cu + 5, l - 1)] { self.croupe(u0, u1, 2, fw, rb, toit, rb + 3); }
        // le petit fronton de chaque aile, sa croix d'or au faîte ; les jardinières fleuries devant les ailes
        for (u0, u1) in [(0, cu - 5), (cu + 5, l - 1)] { let k = (u1 - u0) / 2; self.fronton(u0, u1, fw - 3, fw, rb, toit, p.mur, fw - 1); for j in 0..k { self.bx(u0 + 1 + j, rb + j, fw - 3, u1 - 1 - j, rb + j, fw - 2, p.taille); }
            let cx = (u0 + u1) / 2; self.r(cx, rb + k + 1, fw - 1, &format!("{or}_column"), 0); self.r(cx, rb + k + 2, fw - 1, &format!("{or}_nub"), 0); self.r(cx, rb + 2, fw, &format!("{or}_nub"), 0); }
        for u in [2, l - 3] { self.r(u, pl, fw, "flower_box", 0); }
        self.croupe(cu - 6, cu + 6, 0, fw + 1, rb, toit, rb + 2); let rt = r as f64 + 1.5;
        for du in -r - 1..=r + 1 { for dw in -r - 1..=r + 1 { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd > rt { continue; } let bord = dd > rt - 1.0;
            for v in rb + 1..=rb + 2 { let m = if bord && v == rb + 2 && (du == 0 || dw == 0) { "window_lit" } else if bord { p.mur } else { p.taille }; self.r(cu + du, v, cw + dw, m, if dw > 0 { 0 } else if dw < 0 { 2 } else if du > 0 { 3 } else { 1 }); } } }
        if verre { self.coupole_verre(cu, cw, rb + 3, r, or); } else { self.coupole(cu, cw, rb + 3, r, toit, or, Some("gold_patina")); } for (u, w) in [(cu - 5, fw), (cu + 5, fw), (cu - 5, 1), (cu + 5, 1)] { self.r(u, rb + 1, w, &format!("{or}_column"), 0); self.r(u, rb + 2, w, &format!("{or}_nub"), 0); }
        // les baies (cintrées en bas), le cordon, le lierre (C)
        self.baies(plan, pl + 1, (h0 - 1).clamp(1, 3), 2, &[(cu, fw)], true); self.baies(plan, fe + 2, (rb - fe - 2).clamp(1, 2), 2, &[(cu, fw)], false); self.cordon(1, l - 2, fe, fw, or);
        if var == Var::C { for u in [3, l - 4] { self.lianes(u, pl, fe, fw, true); } }
        // dedans : le tapis du hall, l'escalier au fond du hall, les lustres
        for w in 3..fw { self.r(cu, pl, w, "carpet_red", 0); } let k = sols[1] - sols[0] - 1; self.air(cu - 4, sols[1], 2, cu - 5 + k, sols[1], 2);
        self.marches(cu - 4, 2, pl, 1, 0, k, 1, "planks_stairs"); for j in 1..k { self.bx(cu - 4 + j, pl, 2, cu - 4 + j, pl + j - 1, 2, "planks"); }
        for &f in &sols[1..] { self.r(cu, f - 1, cw + 2, "chandelier", 0); }
        (sols, cw, fw)
    }

    /// B34 — Laboratoire d'Éther (21 × 17 × 18) : la salle d'expérience au cœur d'Éther (rez-de-chaussée), le laboratoire
    /// d'alchimie et la salle de contrôle (étage) ; ailes des paillasses. Variantes : énergétique (A), biologique (B : les
    /// serres en bacs), alchimique (C : chaudrons, lierre).
    fn b34(&mut self, var: Var) { let (s, cw, _) = self.savant(var, "B34", 2, 3, true); let (v, cu) = (s[0] + 1, 10);
        self.n(cu, v, cw, "altar"); self.n(cu, v + 1, cw, "crystal_blue"); for (du, dw) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] { self.r(cu + du, v, cw + dw, "table", 0); }
        for u in [2, 3, 17, 18] { self.r(u, v, 5, "table", 0); self.r(u, v, 9, if var == Var::C { "cauldron" } else { "table" }, 0); if var == Var::B { self.n(u, v, 11, "grass"); self.n(u, v + 1, 11, "fern"); } }
        let e = s[1] + 1; for u in cu - 3..=cu + 3 { self.r(u, e, 7, "table", 0); } for u in [cu - 3, cu, cu + 3] { self.r(u, e, 6, "chair", 0); } for u in [2, 18] { self.n(u, e, 6, "bookshelf"); self.n(u, e + 1, 6, "bookshelf"); }
        // le globe de verre et l'anneau d'or de son armille (planche) ; les arcs par-dessus, essayés, masquaient le verre
        let (rb, fw) = (s[2], patron("B34").unwrap().dims.1 - 4); let or = pal(var).fin;
        for du in -5i32..=5 { for dw in -5i32..=5 { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd > 3.5 && dd <= 4.5 { self.n(cu + du, rb + 3, cw + dw, or); } } }
        let _ = fw;
    }


    /// B37 — Centre médical (23 × 19 × 16) : accueil et soins au rez-de-chaussée (le comptoir en croix au milieu, les lits
    /// dans les ailes), hospitalisation et laboratoire à l'étage ; coupole rouge, emblème d'or au fronton.
    fn b37(&mut self, var: Var) { let (s, cw, _) = self.savant(var, "B37", 2, 3, false); let (v, cu) = (s[0] + 1, 11);
        for (du, dw) in [(-1, 0), (1, 0), (0, -1), (0, 1), (0, 0)] { self.r(cu + du, v, cw + dw, "table", 0); }
        for &f in &s[..2] { let v = f + 1; for u in [2, 4, 18, 20] { if u == 4 || u == 18 { continue; } for w in [5, 9] { self.n(u, v, w, "bed"); self.n(u, v, w + 1, "bed_foot"); } self.r(u + if u < cu { 2 } else { -2 }, v, 7, "chest", 0); } }
        let e = s[1] + 1; for u in cu - 3..=cu + 3 { self.r(u, e, 7, "table", 0); } self.r(cu, e + 1, 7, "crystal_white", 0); }

    /// B35 — Académie scientifique (35 × 27 × 24) : le grand hall des expositions (l'atrium sous la coupole de verre, la
    /// sphère armillaire d'or au milieu), la bibliothèque, les laboratoires, l'amphithéâtre ; quatre pavillons à tourelles.
    fn b35(&mut self, var: Var) { let (s, cw, at) = self.edifice(var, "B35", 3, 3, 6, 4, true, true, true); let (v, cu) = (s[0] + 1, 17); let or = pal(var).fin;
        self.n(cu, v, cw, "statue_base"); self.r(cu, v + 1, cw, &format!("{or}_column"), 0); self.n(cu, v + 2, cw, "crystal_blue");
        for u in (at.0..=at.2).step_by(2) { for w in [at.1, at.3] { self.n(u, v, w, "bookshelf"); } } }
    /// B36 — Observatoire des Mondes oubliés (49 × 39 × 35) : la salle des six portails légendaires (dans le haut
    /// soubassement, de part et d'autre du grand escalier, chacun son verre de couleur sous son arc), la recherche, les
    /// laboratoires, la bibliothèque, l'observatoire sous la grande coupole de verre ; quatre pavillons à tourelles.
    fn b36(&mut self, var: Var) { let (s, cw, _) = self.edifice(var, "B36", 4, 4, 8, 5, true, true, true); let (v, cu, (_l, d, _)) = (s[0] + 1, 24, patron("B36").unwrap().dims); let or = pal(var).fin;
        let fr = d - 5; let teintes = ["crystal_blue", "stained_glass_green", "stained_glass_red", "stained_glass_amber", "crystal_violet", "crystal_white"];
        for (i, u) in [3, 7, 11, 35, 39, 43].into_iter().enumerate() { self.air(u, 0, fr, u + 1, 2, fr); self.bx(u, 0, fr - 1, u + 1, 2, fr - 1, teintes[i]); self.r(u, 3, fr, "stone_arch", 0); self.r(u + 1, 3, fr, "stone_arch", 0);
            self.n(u - 1, 0, fr, pal(var).taille); self.n(u + 2, 0, fr, pal(var).taille); self.r(u - 1, 1, fr + 1, "brazier", 0); }
        self.n(cu, v, cw, "statue_base"); self.r(cu, v + 1, cw, &format!("{or}_column"), 0); self.n(cu, v + 2, cw, "crystal_violet"); }

    /// B38 — Caserne (29 × 23 × 20) : la salle d'entraînement et l'accueil au rez-de-chaussée (mannequins, râteliers
    /// d'armes, le cercle d'or au sol), les dortoirs, le réfectoire et l'armurerie à l'étage ; le corps central sous la
    /// coupole de verre d'Éther, les ailes en tuiles rouges, deux tourelles d'angle pointues, les bannières rouges, les
    /// gardes de pierre et les braseros du parvis. Variantes : classique (A), garde d'Éther (B), élite (C, plus de statues).
    fn b38(&mut self, var: Var) { let (s, cw, fw) = self.savant(var, "B38", 2, 3, true); let p = pal(var); let (cu, l, v) = (14, 29, s[0] + 1); let rb = s[2];
        for u in [2, l - 3] { self.tourelle(u, fw - 2, 2, rb, "stone_bricks", "roof_tiles", p.fin); }
        for u in [4, 8, 20, 24] { for k in 0..4 { self.r(u, v + 1 + k, fw, "banner_red", 0); } } for u in [cu - 4, cu + 4] { self.n(u, 2, fw + 2, "statue_base"); self.n(u, 3, fw + 2, "statue_top"); }
        if var == Var::C { for u in [cu - 7, cu + 7] { self.n(u, 0, fw + 3, "statue_base"); self.n(u, 1, fw + 3, "statue_top"); } }
        for (du, dw) in [(-2, -1), (2, -1), (-2, 2), (2, 2)] { self.r(cu + du, v, cw + dw, "crate", 0); } for u in [3, 4, 24, 25] { for w in [5, 9] { self.r(u, v, w, "weapon_rack", 0); } }
        let e = s[1] + 1; for (u0, s1) in [(3, 1), (25, -1)] { for k in 0..2 { let u = u0 + s1 * 2 * k; self.n(u, e, 5, "bed"); self.n(u, e, 6, "bed_foot"); self.n(u, e, 9, "bed"); self.n(u, e, 10, "bed_foot"); self.r(u, e, 4, "chest", 0); } }
        for u in cu - 3..=cu + 3 { self.r(u, e, 7, "table", 0); } for u in [cu - 3, cu - 1, cu + 1, cu + 3] { self.r(u, e, 6, "chair", 0); self.r(u, e, 8, "chair", 2); } }

    /// B39 — Poste de garde (11 × 11 × 12) : l'accueil et le contrôle (comptoir, râtelier, caisses) au rez-de-chaussée, le
    /// dortoir de la garde au premier, la salle de commandement (la table des cartes) au second ; des échelles de l'un à
    /// l'autre ; le toit de tuiles rouges derrière le rempart crénelé, l'émetteur d'Éther au faîte, les bannières rouges sur
    /// trois faces, les braseros de la porte (l'émetteur, plus bas que l'armille entière, tient dans les 12 couches). Variantes : poste de rue (A), de pont (B), de quartier (C : grille de fer).
    fn b39(&mut self, var: Var) {
        let p = pal(var); let plan: Plan = &[(1, 1, 9, 9)]; let (m, t) = ("stone_bricks", p.taille);
        self.bx(0, 0, 0, 10, 0, 9, "ashlar"); self.perron(4, 6, 10, 1, "limestone"); for u in [2, 8] { self.r(u, 0, 10, "brazier", 0); }
        self.plancher(plan, 0, p.sol, t); self.corps(plan, 1, 10, m, t); self.plancher(plan, 4, p.sol, t); self.plancher(plan, 8, p.sol, t);
        for (u0, w0) in [(0, 0), (9, 0), (0, 9), (9, 9)] { self.bx(u0, 1, w0, u0 + 1, 10, w0 + if w0 == 9 { 0 } else { 1 }, t); }
        self.cordon(1, 9, 4, 10, p.fin); self.cordon(1, 9, 8, 10, p.fin);
        // la porte sous son arc, les meurtrières éclairées, les bannières, la grille (C)
        self.porte(5, 1, 9, 0); self.r(5, 3, 9, "stone_arch", 0); for v in [6, 9] { for (u, w, f) in [(3, 9, 0), (7, 9, 0), (5, 1, 2), (1, 5, 3), (9, 5, 1)] { self.r(u, v, w, "window_lit", f); } }
        for (u, w, f) in [(3, 10, 0), (7, 10, 0), (5, 10, 0)] { for k in 0..3 { if u == 5 && k < 2 { continue; } self.r(u, 5 + k, w, "banner_red", f); } }
        for k in 0..3 { self.r(0, 5 + k, 5, "banner_red", 1); self.r(10, 5 + k, 5, "banner_red", 3); }
        if var == Var::C { for w in [10] { for u in [3, 7] { self.r(u, 1, w, "iron_bars", 0); } } }
        // le toit : le rempart crénelé, les tuiles rouges dedans, l'émetteur d'Éther au milieu
        self.rempart(0, 0, 10, 9, 11, t); self.croupe(1, 9, 1, 8, 11, "roof_tiles", 11); self.n(5, 11, 5, p.fin); self.n(5, 12, 5, "crystal_blue"); for (du, dw) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { self.r(5 + du, 12, 5 + dw, &format!("{}_column", p.fin), 0); }
        // dedans : les échelles, l'accueil, les lits, la table des cartes
        for v in 1..=8 { self.air(8, v, 2, 8, v, 2); self.r(8, v, 2, "ladder", 2); }
        for u in 3..=6 { self.r(u, 1, 6, "table", 0); } self.r(2, 1, 2, "weapon_rack", 0); for (u, w) in [(2, 8), (3, 8)] { self.r(u, 1, w, "crate", 0); } self.r(5, 1, 4, "chair", 2);
        for u in [2, 4] { self.n(u, 5, 3, "bed"); self.n(u, 5, 4, "bed_foot"); self.n(u, 5, 6, "bed"); self.n(u, 5, 7, "bed_foot"); } self.r(7, 5, 8, "chest", 0); self.r(6, 5, 8, "chest", 0);
        for u in 4..=6 { self.r(u, 9, 5, "table", 0); } self.r(5, 9, 4, "chair", 0); self.r(2, 9, 8, "bookshelf", 0); self.r(5, 7, 5, "chandelier", 0);
    }

    /// B40 — Bastion militaire (25 × 25 × 30) : un donjon carré flanqué de quatre tours d'angle crénelées, l'avant-corps de
    /// la porte (arc, perron au tapis rouge, statues, piliers à cristaux d'Éther), quatre niveaux (accueil et garnison,
    /// armurerie, cellules, salle stratégique), le toit-terrasse crénelé, le comble de tuiles rouges et l'armille d'or au
    /// cristal d'Éther au faîte ; les tours à pans coupés et leur couronne crénelée, le socle sombre. Variantes : (A) marbre, (B) pierre, (C) sans statues.
    fn b40(&mut self, var: Var) {
        let p = pal(var); let (m, t, toit, or) = ("stone_bricks", p.taille, "roof_tiles", p.fin); let plan: Plan = &[(2, 2, 22, 20)]; let sols = [1, 7, 12, 17, 22];
        self.bx(0, 0, 0, 24, 1, 22, "ashlar"); self.perron(10, 14, 24, 2, "limestone"); self.perron(5, 7, 24, 2, "limestone"); self.perron(17, 19, 24, 2, "limestone"); for w in 23..=24 { self.r(12, if w == 23 { 1 } else { 0 }, w, "carpet_red", 0); }
        // le donjon : planchers, murs, le rempart ; les quatre tours d'angle, plus hautes, crénelées
        for &f in &sols[..4] { self.plancher(plan, f, p.sol, t); } self.corps(plan, 2, 21, m, t); self.plancher(plan, 22, t, t); self.rempart(2, 2, 22, 20, 23, t); for (u, w, _, _) in bord(plan) { for v in 2..=3 { self.n(u, v, w, "basalt"); } }
        for (u0, w0) in [(0, 0), (20, 0), (0, 18), (20, 18)] { self.bx(u0, 2, w0, u0 + 4, 24, w0 + 4, m); self.bx(u0, 2, w0, u0 + 4, 3, w0 + 4, "basalt"); for (cu_, cw_) in [(u0, w0), (u0 + 4, w0), (u0, w0 + 4), (u0 + 4, w0 + 4)] { self.air(cu_, 4, cw_, cu_, 24, cw_); self.bx(cu_, 2, cw_, cu_, 3, cw_, "basalt"); }
            for du in 0..=4 { for dw in 0..=4 { let coin = (du == 0 || du == 4) && (dw == 0 || dw == 4); if coin { continue; } let bordc = du <= 0 || du >= 4 || dw <= 0 || dw >= 4; if bordc { self.n(u0 + du, 25, w0 + dw, t); if (du + dw) % 2 == 0 { self.n(u0 + du, 26, w0 + dw, t); } } else { self.n(u0 + du, 25, w0 + dw, t); } } }
            self.r(u0 + 2, 26, w0 + 2, &format!("{or}_nub"), 0);
            for v in [8, 13, 18, 23] { for (du, dw, f) in [(2, 4, 0), (2, 0, 2), (0, 2, 3), (4, 2, 1)] { self.r(u0 + du, v, w0 + dw, "window_lit", f); } } }
        // l'avant-corps de la porte : l'arc, la porte, les bannières, le rempart ; les cordons
        self.bx(8, 2, 21, 16, 12, 22, m); self.rempart(8, 21, 16, 22, 13, t); self.air(11, 2, 22, 13, 5, 22); self.air(11, 2, 21, 13, 4, 21); for u in 11..=13 { self.r(u, 6, 22, "stone_arch", 0); }
        self.porte(12, 2, 20, 0); for u in [11, 13] { self.r(u, 2, 20, "window_lit", 0); } for v in 7..=10 { self.r(12, v, 22, "window_lit", 0); } self.r(12, 11, 23, &format!("{or}_nub"), 0);
        for u in [9, 15] { for v in 5..=10 { self.r(u, v, 23, "banner_red", 0); } } for u in [5, 6, 18, 19] { for v in 8..=15 { self.r(u, v, 21, "banner_red", 0); } } for u in [2, 22] { for v in 4..=10 { self.r(u, v, 23, "banner_red", 0); } }
        self.cordon(8, 16, 7, 23, or);
        // la toiture : le comble de tuiles rouges sur la terrasse, le tambour et le dôme d'Éther, l'armille d'or
        self.croupe(6, 18, 6, 16, 23, toit, 99); self.bx(12, 25, 11, 12, 27, 11, or); self.n(12, 28, 11, "crystal_blue");
        for a in 0..16 { let th = a as f64 * std::f64::consts::PI / 8.0; let (c, sn) = ((2.0 * th.cos()).round() as i32, (2.0 * th.sin()).round() as i32); if sn >= -1 { self.n(12 + c, 28 + sn, 11, or); self.n(12, 28 + sn, 11 + c, or); } self.n(12 + c, 28, 11 + sn, or); }
        self.n(12, 28, 11, "crystal_blue"); self.r(12, 30, 11, &format!("{or}_nub"), 0);
        // le parvis : piliers à cristaux, statues, braseros, cyprès ; le lierre (C)
        for u in [5, 19] { self.bx(u, 0, 23, u, 2, 23, t); self.n(u, 3, 23, "crystal_blue"); self.r(u, 4, 23, &format!("{or}_nub"), 0); }
        if var != Var::C { for u in [8, 16] { self.n(u, 0, 23, "statue_base"); self.n(u, 1, 23, "statue_top"); } }
        for u in [7, 17] { self.r(u, 0, 24, "brazier", 0); }
        // les baies (meurtrières éclairées) à chaque niveau
        for i in 0..4 { self.baies(plan, sols[i] + 2, 2, 3, &[(12, 20)], i == 0); }
        // dedans : les escaliers en lacet, au rang 5 (les tours d'angle prennent les coins du donjon jusqu'au rang 4) ; l'accueil, l'armurerie, les cellules, la salle stratégique
        for (i, (u0, du)) in [(5, 1), (19, -1), (5, 1), (19, -1)].into_iter().enumerate() { let (a, b) = (sols[i], sols[i + 1]); let k = b - a - 1;
            self.air(u0.min(u0 + du * (k - 1)), b, 5, u0.max(u0 + du * (k - 1)), b, 5); self.marches(u0, 5, a + 1, du, 0, k, 1, "planks_stairs"); for j in 1..k { self.bx(u0 + du * j, a + 1, 5, u0 + du * j, a + j, 5, "planks"); } }
        for u in 9..=15 { self.r(u, 2, 14, "table", 0); } for u in [10, 14] { self.r(u, 2, 15, "chair", 2); } for u in [6, 7, 17, 18] { self.r(u, 2, 18, "crate", 0); self.r(u, 2, 17, "barrel", 0); } for w in 6..=19 { self.r(12, 2, w, "carpet_red", 0); }
        for u in (4..=20).step_by(2) { self.r(u, 8, 19, "weapon_rack", 0); } for u in [10, 14] { self.r(u, 8, 10, "anvil", 0); } self.r(12, 8, 10, "grindstone", 0);
        for u in [5, 9, 15, 19] { self.bx(u, 13, 13, u, 16, 19, m); self.air(u, 13, 13, u, 14, 13); } for u in (4..=20).step_by(2) { if ![5, 9, 15, 19].contains(&u) { self.r(u, 13, 13, "iron_bars", 0); self.r(u, 14, 13, "iron_bars", 0); } }
        for u in 10..=14 { for w in 9..=12 { self.r(u, 18, w, "table", 0); } } for (u, w, f) in [(9, 10, 1), (15, 10, 3), (12, 8, 0), (12, 13, 2)] { self.r(u, 18, w, "chair", f); }
        for (v, w) in [(6, 10), (11, 10), (16, 9), (21, 10)] { self.r(12, v, w, "chandelier", 0); }
    }

    /// B41 — Grand temple de l'Éther (39 × 31 × 34), d'après sa planche : un haut soubassement (la crypte dedans, sous la
    /// nef) et le grand perron de huit marches entre les braseros ; le corps aux bouts arrondis, plus bas, aux toits plats
    /// bordés de balustrades et de pinacles d'or ; au milieu, le grand corps de la nef qui monte plus haut, sa façade au
    /// grand vitrail en arc (l'étoile d'or au milieu) au-dessus de la porte, les deux saints de pierre ; la coupole de
    /// tuiles à côtes d'or sur son tambour, le cristal d'Éther au sommet. Dedans : la nef haute de deux niveaux (le grand
    /// autel au fond, les bancs, le tapis bleu), les tribunes et les salles des ailes, la crypte et ses sarcophages.
    fn b41(&mut self, var: Var) {
        let p = pal(var); let (m, t, or) = (p.mur, p.taille, p.fin); let cu: i32 = 19;
        let plan: Plan = &[(5, 2, 33, 21), (3, 4, 35, 19), (2, 7, 36, 16), (13, 2, 25, 22)]; let nef: Plan = &[(13, 2, 25, 22)];
        self.bx(0, 0, 0, 38, 7, 22, "ashlar"); self.perron(12, 26, 30, 8, "limestone"); for u in [11, 27] { self.r(u, 0, 30, "brazier", 0); self.r(u, 0, 26, "brazier", 0); }
        for u in [1, 37] { self.cypres(u, 8, 22, 4); }
        // le corps, l'étage des ailes (la nef reste haute), les toits plats et leurs balustrades ; le grand corps de la nef
        self.plancher(plan, 7, p.sol, t); self.corps(plan, 8, 21, m, t); self.plancher(plan, 15, p.sol, t); self.air(14, 15, 3, 24, 15, 21); self.plancher(plan, 22, t, t);
        for (u, w, _, _) in bord(plan) { if !(13..=25).contains(&u) { self.r(u, 23, w, "balustrade_stone", 0); } }
        self.corps(nef, 22, 27, m, t); self.air(14, 22, 3, 24, 22, 21); self.plancher(nef, 28, t, t); for u in [14, 24] { for w in 3..=21 { self.r(u, 16, w, "balustrade_stone", 0); } }
        for (u, w) in [(2, 7), (2, 16), (36, 7), (36, 16), (5, 2), (33, 2), (5, 21), (33, 21)] { self.bx(u, 23, w, u, 25, w, t); self.r(u, 26, w, &format!("{or}_nub"), 0); }
        for (u, w) in [(13, 2), (25, 2), (13, 22), (25, 22)] { self.bx(u, 28, w, u, 30, w, t); self.r(u, 31, w, &format!("{or}_column"), 0); self.r(u, 32, w, &format!("{or}_nub"), 0); }
        // la coupole sur son tambour, le cristal
        for du in -5..=5 { for dw in -5..=5 { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd <= 4.5 { self.n(cu + du, 29, 12 + dw, if dd > 3.5 && (du == 0 || dw == 0) { "window_lit" } else { t }); } } }
        self.coupole(cu, 12, 30, 3, "roof_tiles", or, Some("gold_patina")); self.n(cu, 34, 12, "crystal_blue");
        // la façade de la nef : la porte, le grand vitrail en arc et son étoile d'or, les saints, les cordons
        self.porte(cu, 8, 22, 0); for v in 10..=11 { self.n(cu, v, 22, t); }
        for v in 12..=24 { let half = if v <= 22 { 3 } else if v == 23 { 2 } else { 1 }; for u in cu - half..=cu + half { let (du, dv): (i32, i32) = (u - cu, v - 17); let etoile = (du.abs() <= 3 && dv.abs() <= 3) && (du == 0 || dv == 0 || du.abs() == dv.abs()); self.n(u, v, 22, if etoile { or } else { "verriere" }); } }
        for u in cu - 1..=cu + 1 { self.r(u, 25, 22, "stone_arch", 0); } self.cordon(13, 25, 28, 23, or); self.cordon(2, 36, 22, 22, or);
        for u in [15, 23] { self.bx(u, 8, 23, u, 9, 23, t); self.n(u, 10, 23, "statue_base"); self.n(u, 11, 23, "statue_top"); }
        // les ailes : baies vitrées cintrées, bannières bleues
        for u in [7, 10, 28, 31] { for (a, b) in [(9, 12), (17, 20)] { for v in a..=b { self.n(u, v, 21, "verriere"); } self.r(u, b + 1, 21, "stone_arch", 0); } }
        for u in [6, 11, 27, 32] { for v in 10..=14 { self.r(u, v, 22, "banner_blue", 0); } }
        for (u, w, f) in [(2, 10, 3), (2, 13, 3), (36, 10, 1), (36, 13, 1)] { for v in 9..=12 { self.r(u, v, w, "verriere", f); } }
        if var == Var::C { for u in [3, 35] { self.lianes(u, 8, 18, 20, true); } }
        // dedans : la nef (le grand autel, les bancs, le tapis), les escaliers des ailes, les tribunes, les lustres
        self.n(cu, 8, 4, "altar"); for u in [cu - 2, cu + 2] { self.r(u, 8, 4, &format!("{or}_column"), 0); self.r(u, 9, 4, &format!("{or}_column"), 0); } for w in 5..=21 { self.r(cu, 8, w, "carpet_blue", 0); }
        for w in (7..=15).step_by(2) { for u in (15..=17).chain(21..=23) { self.r(u, 8, w, "bench", 2); } }
        for (u0, du) in [(4, 1), (34, -1)] { self.air(u0.min(u0 + du * 6), 15, 10, u0.max(u0 + du * 6), 15, 10); self.marches(u0, 10, 8, du, 0, 7, 1, "planks_stairs"); for j in 1..7 { self.bx(u0 + du * j, 8, 10, u0 + du * j, 7 + j, 10, "planks"); } }
        for u in [4, 5, 6, 32, 33, 34] { for v in 16..=17 { self.n(u, v, 5, "bookshelf"); } } for u in [7, 31] { self.r(u, 16, 13, "table", 0); }
        for (u, v, w) in [(cu, 27, 8), (cu, 27, 16), (7, 14, 12), (31, 14, 12)] { self.r(u, v, w, "chandelier", 0); }
        // la crypte sous la nef : l'escalier qui y descend, les sarcophages, la bannière
        self.air(14, 1, 4, 24, 6, 18); self.air(14, 1, 19, 20, 6, 19); self.air(15, 7, 19, 20, 7, 19);
        for k in 0..6 { let u = 20 - k; let v = 6 - k; if v > 1 { self.bx(u, 1, 19, u, v - 1, 19, "ashlar"); } self.r(u, v, 19, "limestone_stairs", 1); }
        for (u, w) in [(16, 6), (19, 6), (22, 6), (16, 11), (22, 11)] { self.bx(u, 1, w, u, 1, w + 1, "polished_stone"); for ww in w..=w + 1 { self.r(u, 2, ww, &format!("{or}_sill"), 0); } } for v in 3..=5 { self.r(cu, v, 4, "banner_violet", 0); }
    }

    /// B42 — Petit sanctuaire (13 × 13 × 12) : la salle de culte (l'autel, les bancs, le tapis bleu sous le vitrail),
    /// la tombe dans la crypte du soubassement (on y descend par quelques marches), la coupole de tuiles à côtes d'or posée
    /// sur la corniche, le cristal d'Éther au sommet, les bannières bleues et les braseros du perron.
    fn b42(&mut self, var: Var) {
        let p = pal(var); let (m, t, or) = (p.mur, p.taille, p.fin);
        self.bx(0, 0, 0, 12, 2, 9, "ashlar"); self.perron(4, 8, 12, 3, "limestone"); self.bx(1, 2, 1, 11, 2, 8, p.sol);
        self.corps(&[(0, 0, 12, 9)], 3, 7, m, t); self.bx(0, 8, 0, 12, 8, 9, t); for u in 1..=11 { for w in 1..=8 { if u == 1 || u == 11 || w == 1 || w == 8 { self.n(u, 9, w, t); } } }
        for (u0, w0) in [(0, 0), (11, 0), (0, 8), (11, 8)] { self.bx(u0, 3, w0, u0 + 1, 6, w0 + 1, t); self.bx(u0, 7, w0, u0 + 1, 7, w0 + 1, or); }
        self.coupole(6, 5, 8, 3, "roof_tiles", or, Some("gold_patina")); self.n(6, 12, 5, "crystal_blue");
        for (u, w) in [(0, 9), (12, 9), (0, 0), (12, 0)] { self.r(u, 8, w, &format!("{or}_nub"), 0); } self.cordon(0, 12, 8, 10, or);
        // la porte, le vitrail, les fenêtres de verre bleu, les bannières, les braseros
        self.porte(6, 3, 9, 0); self.n(6, 5, 9, "verriere"); self.n(6, 6, 9, "crystal_blue"); for u in [5, 7] { self.n(u, 6, 9, or); } self.n(6, 7, 9, or);
        for (u, w) in [(0, 3), (0, 6), (12, 3), (12, 6), (3, 0), (9, 0)] { for v in 4..=5 { self.n(u, v, w, "verriere"); } }
        for u in [3, 9] { for v in 4..=6 { self.r(u, v, 10, "banner_gold", 0); } } for u in [2, 10] { self.bx(u, 0, 11, u, 1, 11, t); self.r(u, 2, 11, "brazier", 0); }
        if var != Var::B { for u in [1, 11] { self.r(u, 0, 10, "flower_pot", 0); } }
        // la salle : l'autel, le tapis, les bancs, le lustre ; la crypte et sa tombe, les marches
        self.n(6, 3, 1, "altar"); for w in 3..=8 { self.r(6, 3, w, "carpet_blue", 0); } for w in [4, 6] { for u in [3, 4, 8, 9] { self.r(u, 3, w, "bench", 2); } } self.r(6, 7, 5, "chandelier", 0);
        self.air(3, 0, 2, 9, 1, 7); self.bx(6, 0, 4, 6, 0, 5, "polished_stone"); for w in 4..=5 { self.r(6, 1, w, &format!("{or}_sill"), 0); }
        self.air(7, 0, 8, 9, 2, 8); self.n(9, 0, 8, "ashlar"); self.r(9, 1, 8, "limestone_stairs", 1); self.r(8, 0, 8, "limestone_stairs", 1);
    }

    /// B43 — Mausolée ancestral (21 × 17 × 17) : la salle des hommages (les sarcophages, les statues des ancêtres, l'autel
    /// sous la bannière) sur la crypte des sépultures anciennes (on y descend par l'escalier du milieu) ; quatre colonnes et
    /// leur fronton à rose de cristal, le toit de pierre en gradins, les bannières violettes, les urnes fleuries.
    fn b43(&mut self, var: Var) {
        let p = pal(var); let (m, t, or) = (p.mur, p.taille, p.fin); let toit = "stone_bricks";
        self.bx(0, 0, 0, 20, 3, 13, "ashlar"); self.perron(7, 13, 16, 4, "limestone"); self.bx(1, 3, 1, 19, 3, 11, p.sol);
        self.corps(&[(0, 0, 20, 12)], 4, 10, m, t); self.croupe(0, 20, 0, 12, 11, toit, 16); self.r(10, 17, 6, &format!("{or}_column"), 0);
        // le portique : quatre colonnes, l'entablement, le fronton plein et sa rose de cristal ; la porte en arc
        for u in [5, 8, 12, 15] { self.colonnette(u, 13, 4, 10, or, t); } self.bx(5, 11, 13, 15, 11, 13, t);
        self.fronton(5, 15, 8, 13, 12, toit, m, 13); for k in 0..5 { self.bx(6 + k, 12 + k, 8, 14 - k, 12 + k, 12, t); } self.n(10, 13, 13, "crystal_blue"); self.r(10, 14, 13, &format!("{or}_nub"), 0);
        self.porte(10, 4, 12, 0); for v in 6..=7 { self.n(10, v, 12, "verriere"); } self.r(10, 8, 12, "stone_arch", 0);
        for u in [6, 14] { for v in 6..=9 { self.r(u, v, 13, "banner_violet", 0); } } for u in [5, 15] { self.r(u, 0, 15, "brazier", 0); }
        for u in [2, 18] { self.r(u, 4, 13, "flower_pot", 0); } if var != Var::C { for u in [0, 20] { self.cypres(u, 4, 13, 3); } }
        for (u, w) in [(0, 4), (0, 8), (20, 4), (20, 8), (5, 0), (15, 0)] { for v in 6..=7 { self.n(u, v, w, "verriere"); } }
        // la salle : sarcophages, statues, autel, bannière ; le lustre
        for (u, w) in [(4, 3), (16, 3), (4, 8), (16, 8)] { self.bx(u, 4, w, u, 4, w + 1, "polished_stone"); for ww in w..=w + 1 { self.r(u, 5, ww, &format!("{or}_sill"), 0); } }
        for u in [2, 18] { self.n(u, 4, 1, "statue_base"); self.n(u, 5, 1, "statue_top"); } self.n(10, 4, 2, "altar"); for v in 6..=9 { self.r(10, v, 1, "banner_violet", 0); } self.r(10, 10, 5, "chandelier", 0);
        // la crypte dans le soubassement, l'escalier du milieu, les sarcophages anciens
        self.air(2, 0, 2, 18, 2, 10); self.air(9, 3, 6, 11, 3, 9); self.bx(9, 0, 8, 11, 1, 9, "ashlar");
        for u in 9..=11 { self.r(u, 2, 9, "limestone_stairs", 0); self.r(u, 1, 8, "limestone_stairs", 0); self.r(u, 0, 7, "limestone_stairs", 0); }
        for (u, w) in [(3, 3), (3, 7), (17, 3), (17, 7), (6, 3), (14, 3)] { self.bx(u, 0, w, u, 0, w + 1, "polished_stone"); for ww in w..=w + 1 { self.r(u, 1, ww, &format!("{or}_sill"), 0); } }
    }

    /// Remplit le dessous d'un toit à deux pans (faîte selon u) de pierre : sans comble creux, pas de poche qu'on ne puisse
    /// atteindre ; les pentes déjà posées restent (on ne remplit que l'air).
    fn comble_u(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, hmax: i32, m: &str) {
        for k in 0.. { let (a, b, y) = (w0 + k + 1, w1 - k - 1, v + k); if a > b || y > hmax { break; } self.bx(u0 + 1, y, a, u1 - 1, y, b, m); }
    }
    /// Le même sous un pignon à faîte selon w (de w0 à w1).
    fn comble_w(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, hmax: i32, m: &str) {
        for k in 0.. { let (a, b, y) = (u0 + k + 1, u1 - k - 1, v + k); if a > b || y > hmax { break; } self.bx(a, y, w0, b, y, w1 - 1, m); }
    }

    /// B44 — Grande bibliothèque (29 × 23 × 25) : trois niveaux de rayonnages (accueil et collections, salles de lecture,
    /// lecture haute), le grand toit d'ardoise à deux pans et ses lucarnes à pignon, l'avant-corps à pignon et son grand
    /// vitrail en arc, les croix d'or aux faîtes, les bannières bleues au livre, la glycine et les bancs du parvis.
    fn b44(&mut self, var: Var) {
        let p = pal(var); let (m, t, or, toit) = (p.mur, p.taille, p.fin, "roof_tiles"); let plan: Plan = &[(2, 1, 26, 16), (9, 16, 19, 20)]; let sols = [1, 6, 11, 16];
        self.bx(0, 0, 0, 28, 1, 20, "ashlar"); self.perron(11, 17, 22, 2, "limestone");
        for &f in &sols[..3] { self.plancher(plan, f, p.sol, t); } self.corps(plan, 2, 15, m, t); self.plancher(plan, 16, t, t);
        // le toit d'ardoise, ses lucarnes, le pignon de l'avant-corps (plein dessous), les croix d'or
        self.toit_u(1, 27, 0, 17, 16, toit, Some(m), 24); self.comble_u(1, 27, 0, 17, 16, 24, t);
        for u0 in [2, 20] { self.pignon_toit(u0, u0 + 6, 12, 17, 16, toit, Some((m, &[17])), 24, Some((16, 17, 24))); self.comble_w(u0, u0 + 6, 12, 17, 16, 24, t); for v in 16..=17 { self.r(u0 + 3, v, 17, "window_lit", 0); } self.r(u0 + 3, 18, 17, "stone_arch", 0); }
        for u in [2, 8, 20, 26] { self.bx(u, 2, 17, u, 13, 17, t); self.r(u, 14, 17, &format!("{}_slope", "limestone"), 2); }
        self.pignon_toit(8, 20, 10, 21, 16, toit, Some((m, &[21])), 24, Some((16, 17, 24))); self.comble_w(8, 20, 10, 21, 16, 24, t);
        self.r(14, 23, 21, &format!("{or}_column"), 0); for (u, v, w) in [(14, 24, 21), (5, 20, 17), (23, 20, 17)] { self.r(u, v, w, &format!("{or}_column"), 0); self.r(u, v + 1, w, &format!("{or}_nub"), 0); }
        // la façade : la porte, le grand vitrail en arc au-dessus, le livre d'or, les bannières, la glycine
        self.porte(14, 2, 20, 0); for v in 7..=14 { for u in 12..=16 { self.n(u, v, 20, if (u + v) % 5 == 0 { "stained_glass_amber" } else { "verriere" }); } } for u in 12..=16 { self.r(u, 15, 20, "stone_arch", 0); }
        self.r(14, 18, 21, &format!("{or}_nub"), 0); for (u, v) in [(13, 17), (15, 17)] { self.r(u, v, 21, &format!("{or}_cladding"), 0); }
        for u in [10, 18] { for v in 4..=8 { self.r(u, v, 21, "banner_blue", 0); } } for u in [9, 19] { self.lianes(u, 2, 12, 21, true); }
        for u in [3, 25] { self.r(u, 0, 21, "bench", 0); } self.bx(4, 2, 19, 4, 3, 19, "oak_log"); self.bx(3, 4, 18, 5, 5, 20, "cherry_leaves"); for u in [10, 18] { for v in 2..=3 { self.r(u, v, 20, &format!("{or}_column"), 0); } self.r(u, 4, 20, "lantern", 0); } for u in [1, 27] { self.cypres(u, 2, 20, 3); } for u in [5, 7, 21, 23] { self.r(u, 2, 17, p.fleurs, 0); }
        // les baies cintrées de chaque niveau
        for (i, &f) in sols[..3].iter().enumerate() { self.baies(plan, f + 2, 2, 2, &[(14, 20)], i != 1); }
        // dedans : les escaliers ; les rayonnages en épis, les tables de lecture, les lustres
        for (i, (u0, du)) in [(3, 1), (25, -1)].into_iter().enumerate() { let (a, b) = (sols[i], sols[i + 1]); let k = b - a - 1;
            self.air(u0.min(u0 + du * (k - 1)), b, 2, u0.max(u0 + du * (k - 1)), b, 2); self.marches(u0, 2, a + 1, du, 0, k, 1, "planks_stairs"); for j in 1..k { self.bx(u0 + du * j, a + 1, 2, u0 + du * j, a + j, 2, "planks"); } }
        self.air(10, 6, 4, 18, 6, 12); for u in 9..=19 { for w in 3..=13 { if u == 9 || u == 19 || w == 3 || w == 13 { self.r(u, 7, w, "balustrade_stone", 0); } } }
        for &f in &sols[..3] { let v = f + 1; for w in [5, 8, 11] { for u in (4..=8).chain(20..=24) { self.n(u, v, w, "bookshelf"); self.n(u, v + 1, w, "bookshelf"); } }
            if f != 6 { for u in 12..=16 { self.r(u, v, 8, "table", 0); self.r(u, v, 11, "table", 0); } for u in [12, 14, 16] { self.r(u, v, 7, "chair", 0); self.r(u, v, 12, "chair", 2); } } if f != 1 { self.r(14, f + 4, 9, "chandelier", 0); } }
        for w in 3..=19 { self.r(14, 2, w, "carpet_blue", 0); }
    }

    /// B45 — Théâtre d'Aethéria (35 × 29 × 22), d'après sa planche : la grande salle sous la voûte en berceau de tuiles
    /// pourpres à côtes d'or (la scène surélevée au fond derrière son cadre aux rideaux rouges, les rangées de sièges, les
    /// balcons sur les deux côtés et leurs escaliers), la loge d'entrée ouverte sous sa petite voûte (colonnes d'or, rideaux,
    /// les masques d'or au tympan), quatre tourelles d'angle, le perron au tapis rouge, les réverbères, les cerisiers.
    fn b45(&mut self, var: Var) {
        let p = pal(var); let (m, t, or) = (p.mur, p.taille, p.fin); let toit = "roof_tiles_violet"; let hall: Plan = &[(2, 1, 32, 23)]; let cu = 17;
        self.bx(0, 0, 0, 34, 1, 26, "ashlar"); self.perron(14, 20, 28, 2, "limestone"); for w in 27..=28 { self.r(cu, if w == 27 { 1 } else { 0 }, w, "carpet_red", 0); }
        self.plancher(hall, 1, p.sol, t); self.plancher(&[(10, 23, 24, 26)], 1, p.sol, t); self.corps(hall, 2, 11, m, t);
        // la grande voûte, ses pignons pleins ; la loge d'entrée sous sa petite voûte, son arc d'or, ses colonnes, ses masques
        self.voute_w(2, 32, 1, 23, 12, 9, toit, or, 4, &[1, 8, 23], m);
        self.voute_w(10, 24, 23, 27, 10, 5, toit, or, 2, &[26], m); for u in [11, 13, 15, 19, 21, 23] { self.colonnette(u, 26, 2, 9, or, t); } for u in 10..=24 { self.n(u, 10, 26, t); }
        for (u, v) in [(16, 12), (18, 12)] { self.n(u, v, 27, or); self.r(u, v + 1, 27, &format!("{or}_nub"), 0); } self.r(cu, 15, 27, &format!("{or}_column"), 0);
        for u in [12, 22] { for v in 4..=9 { self.r(u, v, 26, "banner_red", 0); } } for u in [8, 26] { for v in 4..=10 { self.r(u, v, 24, "banner_violet", 0); } }
        self.porte(cu, 2, 23, 0); for u in [16, 18] { for v in 2..=4 { self.n(u, v, 23, "verriere"); } } for u in 16..=18 { self.r(u, 5, 23, "stone_arch", 0); }
        for (u, w) in [(2, 23), (32, 23), (2, 1), (32, 1)] { self.tourelle(u, w, 2, 13, m, toit, or); }
        self.baies(hall, 4, 3, 3, &[(cu, 23)], true); self.r(cu, 22, 12, &format!("{or}_nub"), 0);
        // le parvis : réverbères, cerisiers, bancs
        for u in [12, 22] { for v in 0..=1 { self.r(u, v, 28, &format!("{or}_column"), 0); } self.r(u, 2, 28, "lantern", 0); }
        for u in [5, 29] { self.bx(u, 2, 25, u, 3, 25, "oak_log"); self.bx(u - 1, 4, 24, u + 1, 5, 26, "cherry_leaves"); } for u in [8, 26] { self.r(u, 2, 26, "bench", 0); }
        // la salle : la scène, le cadre de scène et ses rideaux, les sièges, les balcons et leurs escaliers, les lustres
        self.bx(3, 2, 2, 31, 3, 7, "planks_dark"); self.bx(3, 4, 8, 31, 11, 8, m); self.air(9, 4, 8, 25, 10, 8); for u in 16..=18 { self.r(u, 2, 8, "planks_stairs", 2); }
        for u in [9, 10, 24, 25] { for v in 5..=10 { self.r(u, v, 8, "banner_red", 0); } } for u in 11..=23 { self.r(u, 10, 8, "banner_red", 0); } for (u, v) in [(16, 11), (18, 11)] { self.n(u, v, 8, or); }
        for w in (11..=21).step_by(2) { for u in (7..=15).chain(19..=27) { self.r(u, 2, w, "chair", 2); } } for w in 9..=22 { self.r(cu, 2, w, "carpet_red", 0); }
        for (u0, u1, ui, s) in [(3, 5, 6, 1), (29, 31, 28, -1)] { self.bx(u0, 5, 9, u1, 5, 22, p.sol); for w in 9..=21 { self.r(ui, 6, w, "balustrade_stone", 0); }
            let us = if s == 1 { 5 } else { 29 }; self.air(us, 5, 22, us, 5, 22); for k in 0..3 { self.r(us + s * (2 - k) * 1, 2 + k, 22, "planks_stairs", if s == 1 { 3 } else { 1 }); } let _ = (u0, u1); }
        for (u, w) in [(cu, 12), (cu, 19)] { self.r(u, 20, w, "chandelier", 0); }
    }

    /// B46 — Serre d'Éther (17 × 13 × 11) : la verrière en berceau à côtes d'or sur ses piliers de pierre et ses murs de
    /// verre, le porche cintré à la bannière, trois massifs de culture (alimentaire A : blé, carottes, pommes de terre ;
    /// médicinale B : herbes et fleurs ; féerique C : champignons lumineux), la glycine pendue sous le verre, le cristal
    /// d'Éther dans son armille d'or au faîte.
    fn b46(&mut self, var: Var) {
        let p = pal(var); let (t, or) = (p.taille, p.fin); self.bx(0, 0, 0, 16, 0, 11, "ashlar"); self.perron(6, 10, 12, 1, "limestone");
        for u in 1..=15 { for w in 1..=11 { if u == 1 || u == 15 || w == 1 || w == 11 { self.n(u, 1, w, t); for y in 2..=5 { let pil = [1, 4, 12, 15].contains(&u) && (w == 1 || w == 11) || [1, 6, 11].contains(&w) && (u == 1 || u == 15); self.n(u, y, w, if pil { t } else { "verriere" }); } } } }
        self.berceau(1, 15, 1, 11, 6, 4, or); self.n(8, 11, 6, "crystal_blue"); for u in [7, 9] { self.r(u, 11, 6, &format!("{or}_nub"), 0); }
        self.porte(8, 1, 11, 0); self.r(8, 3, 11, "window_lit", 0); for u in [6, 10] { self.bx(u, 1, 12, u, 5, 12, t); } for u in 7..=9 { self.r(u, 5, 12, "stone_arch", 0); self.n(u, 6, 12, t); } self.n(8, 7, 12, t); for v in 3..=4 { self.r(8, v, 12, "banner_green", 0); }
        for u in [1, 15] { self.lianes(u, 1, 4, 12, true); } for u in [2, 14] { self.r(u, 0, 12, "flower_box", 0); }
        let plantes: [&str; 3] = match var { Var::A => ["wheat_3", "carrot_3", "potato_3"], Var::B => ["tall_grass", p.fleurs, "tall_grass"], Var::C => ["glowcap_violet", "glowcap_blue", "glowcap_pink"] };
        for (i, u0) in [2, 6, 10].into_iter().enumerate() { self.massif(u0 + 1, 3, u0 + 3, 9, 1, plantes[i]); }
        for u in [4, 8, 12] { self.r(u, 9, 4, "wisteria_leaves", 0); self.r(u, 9, 8, "wisteria_leaves", 0); }
    }

    /// B47 — Ferme urbaine (19 × 17 × 10) : la halle sous la verrière en berceau (les rangs de cultures, l'abreuvoir), le
    /// porche de pierre à la bannière agricole, l'appentis de stockage à l'ouest (tonneaux, caisses), l'enclos à l'est
    /// (clôture, foin, abreuvoir, son auvent d'ardoise), le cristal d'Éther au faîte.
    fn b47(&mut self, var: Var) {
        let p = pal(var); let (t, or) = (p.taille, p.fin); self.bx(0, 0, 0, 18, 0, 15, "ashlar"); self.perron(7, 11, 16, 1, "limestone");
        for u in 3..=15 { for w in 1..=13 { if u == 3 || u == 15 || w == 1 || w == 13 { self.n(u, 1, w, t); for y in 2..=4 { let pil = (u - 3) % 4 == 0 && (w == 1 || w == 13) || (w - 1) % 4 == 0 && (u == 3 || u == 15); self.n(u, y, w, if pil { t } else { "verriere" }); } } } }
        self.berceau(3, 15, 1, 13, 5, 4, or); self.n(9, 10, 7, "crystal_blue");
        self.porte(9, 1, 13, 0); self.r(9, 3, 13, "window_lit", 0); for u in [7, 11] { self.bx(u, 1, 14, u, 6, 14, t); } for u in 8..=10 { self.r(u, 5, 14, "stone_arch", 0); self.n(u, 6, 14, t); } self.n(9, 7, 14, t); for v in 3..=4 { self.r(9, v, 14, "banner_green", 0); }
        // l'appentis de stockage (ouest) et l'enclos (est), sous leurs auvents d'ardoise
        for w in [4, 8, 12] { self.bx(0, 1, w, 0, 3, w, "planks_dark"); } for w in 4..=12 { self.r(0, 4, w, "slate_slope", 1); self.r(1, 5, w, "slate_slope", 1); self.n(1, 4, w, "planks_dark"); self.n(2, 4, w, "planks_dark"); self.n(2, 5, w, "slate"); }
        for (u, w) in [(1, 5), (1, 6), (1, 9), (1, 10)] { self.r(u, 1, w, if w < 8 { "barrel" } else { "crate" }, 0); }
        for u in 16..=18 { self.r(u, 1, 5, "fence", 0); if u != 17 { self.r(u, 1, 13, "fence", 0); } } for w in 6..=12 { self.r(18, 1, w, "fence", 0); }
        for w in 5..=8 { self.r(18, 4, w, "slate_slope", 3); self.r(17, 5, w, "slate_slope", 3); self.n(16, 5, w, "slate"); self.n(16, 4, w, "planks_dark"); self.n(17, 4, w, "planks_dark"); } self.bx(18, 2, 5, 18, 3, 5, "planks_dark"); self.bx(18, 2, 8, 18, 3, 8, "planks_dark");
        self.n(17, 1, 7, "hay_bale"); self.n(16, 1, 7, "hay_bale"); self.r(17, 1, 11, "trough", 0);
        // la halle : les rangs de cultures, l'abreuvoir, les tonneaux ; la verdure dehors
        let pl: [&str; 3] = ["wheat_3", "carrot_3", "potato_3"]; for (i, w0) in [3, 6, 9].into_iter().enumerate() { self.massif(5, w0, 13, w0 + 2, 1, pl[(i + var as usize) % 3]); }
        self.r(14, 1, 2, "trough", 0); self.r(4, 1, 2, "barrel", 0); for u in [7, 11] { self.lianes(u, 1, 4, 15, false); } for u in [5, 13] { self.r(u, 0, 15, "flower_box", 0); }
    }

    /// B48 — Jardin botanique couvert (25 × 21 × 17) : le rez-de-chaussée de pierre aux baies cintrées vitrées, les serres
    /// d'exposition (quatre massifs autour du bassin central et ses allées en croix), la galerie de recherche en mezzanine
    /// sur trois côtés (balustrade, tables, l'escalier du fond), la grande verrière en berceau à côtes d'or, le cristal au
    /// faîte ; l'avant-corps de pierre à la bannière botanique, les réverbères et la glycine.
    fn b48(&mut self, var: Var) {
        let p = pal(var); let (m, t, or) = (p.mur, p.taille, p.fin); let plan: Plan = &[(1, 1, 23, 15), (9, 15, 15, 18)];
        self.bx(0, 0, 0, 24, 1, 18, "ashlar"); self.perron(6, 18, 20, 2, "limestone"); self.plancher(plan, 1, p.sol, t); self.corps(plan, 2, 10, m, t);
        for u in 1..=23 { for w in [1, 15] { if !(w == 15 && (9..=15).contains(&u)) && (u - 1) % 4 != 0 { for y in 9..=10 { self.n(u, y, w, "verriere"); } } } } for w in 1..=15 { if (w - 1) % 4 != 0 { for u in [1, 23] { for y in 9..=10 { self.n(u, y, w, "verriere"); } } } }
        for u in (3..=21).step_by(3) { for w in [1, 15] { if w == 15 && (8..=16).contains(&u) { continue; } for y in 3..=5 { self.n(u, y, w, "verriere"); } self.r(u, 6, w, "stone_arch", if w == 1 { 2 } else { 0 }); } }
        for w in (3..=13).step_by(3) { for u in [1, 23] { for y in 3..=5 { self.n(u, y, w, "verriere"); } } }
        self.berceau(1, 23, 1, 15, 11, 5, or); self.n(12, 17, 8, "crystal_blue");
        // l'avant-corps : la porte, la baie vitrée, la bannière, le couronnement ; les réverbères, la glycine
        self.porte(12, 2, 18, 0); for v in 4..=8 { self.n(12, v, 18, "verriere"); } self.r(12, 9, 18, "stone_arch", 0); for u in [10, 14] { for v in 4..=8 { self.r(u, v, 19, "banner_green", 0); } }
        for u in 9..=15 { self.n(u, 11, 18, t); } for u in [9, 15] { self.r(u, 12, 18, &format!("{or}_nub"), 0); } self.r(12, 12, 18, &format!("{or}_column"), 0);
        for u in [7, 17] { for v in 0..=1 { self.r(u, v, 20, &format!("{or}_column"), 0); } self.r(u, 2, 20, "lantern", 0); } for u in [8, 16] { self.lianes(u, 2, 9, 16, true); }
        // dedans : le bassin, les allées, les massifs, la mezzanine et son escalier, la glycine qui pend de la galerie
        self.vasque(12, 2, 8); for w in 2..=14 { self.r(12, 1, w, "limestone", 0); } for u in 2..=22 { self.n(u, 1, 8, "limestone"); } self.vasque(12, 2, 8);
        let pl: [&str; 2] = if var == Var::C { ["glowcap_blue", "glowcap_violet"] } else { [p.fleurs, "tall_grass"] };
        for (i, (u0, w0)) in [(5, 4), (15, 4), (5, 10), (15, 10)].into_iter().enumerate() { self.massif(u0, w0, u0 + 4, w0 + 2, 2, pl[i % 2]); }
        for u in 2..=22 { for w in 2..=14 { let gal = u <= 4 || u >= 20 || w <= 4; if gal { self.n(u, 8, w, p.sol); let bord = (u == 4 && w > 4) || (u == 20 && w > 4) || (w == 4 && u > 4 && u < 20); if bord { self.r(u, 9, w, "balustrade_stone", 0); if (u + w) % 3 == 0 { self.r(u, 7, w, "wisteria_leaves", 0); } } } } }
        self.air(5, 8, 2, 10, 8, 2); self.marches(5, 2, 2, 1, 0, 6, 1, "planks_stairs"); for j in 1..6 { self.bx(5 + j, 2, 2, 5 + j, 1 + j, 2, "planks"); }
        for (u, w) in [(2, 8), (22, 8), (15, 3)] { self.r(u, 9, w, "table", 0); } for (u, w) in [(3, 11), (21, 11), (18, 2)] { self.r(u, 9, w, "flower_pot", 0); }
    }

    /// B50 — Station de distribution d'Éther (15 × 13 × 12) : la salle de distribution (le cœur d'Éther dans sa colonne de
    /// verre cerclée d'or, les conduites bleues au sol en croix, les terminaux), la verrière en berceau à côtes d'or, les
    /// réservoirs de verre et leurs conduites d'or derrière, les bannières violettes, les jardinières.
    fn b50(&mut self, var: Var) {
        let p = pal(var); let (m, t, or) = (p.mur, p.taille, p.fin); let plan: Plan = &[(1, 1, 13, 10)];
        self.bx(0, 0, 0, 14, 0, 11, "ashlar"); self.perron(5, 9, 12, 1, "limestone"); self.plancher(plan, 0, p.sol, t); self.corps(plan, 1, 7, m, t);
        self.berceau(1, 13, 1, 10, 8, 3, or); self.n(7, 12, 5, "crystal_blue"); self.cordon(1, 13, 7, 11, or);
        self.porte(7, 1, 10, 0); self.r(7, 3, 10, "window_lit", 0); for u in 6..=8 { self.r(u, 4, 10, "stone_arch", 0); } for u in [4, 10] { for v in 2..=5 { self.r(u, v, 11, "banner_violet", 0); } } for u in [2, 12] { self.r(u, 1, 11, "flower_box", 0); }
        for (u, w, f) in [(1, 4, 3), (1, 7, 3), (13, 4, 1), (13, 7, 1)] { for y in 3..=4 { self.r(u, y, w, "window_lit", f); } }
        // le cœur, les conduites, les terminaux
        self.n(7, 1, 5, or); for y in 2..=5 { self.n(7, y, 5, "verriere"); } self.n(7, 6, 5, or); for (du, dw) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { self.r(7 + du, 1, 5 + dw, &format!("{or}_nub"), 0); self.r(7 + du, 6, 5 + dw, &format!("{or}_nub"), 0); }
        for u in 2..=12 { if u != 7 { self.r(u, 1, 5, "carpet_blue", 0); } } for w in 2..=9 { if w != 5 { self.r(7, 1, w, "carpet_blue", 0); } }
        for (u, w) in [(3, 3), (11, 3), (3, 8), (11, 8)] { self.r(u, 1, w, "table", 0); }
        // derrière : les réservoirs de verre et leurs conduites d'or
        for u in [3, 7, 11] { for y in 1..=3 { self.n(u, y, 0, "verriere"); } self.r(u, 4, 0, &format!("{or}_nub"), 0); } for u in 4..=10 { if u != 7 { self.r(u, 2, 0, &format!("{or}_moulding"), 0); } }
        // d'après la planche : la corniche de pierre au pied de la verrière, les chapiteaux d'or des angles, les lanternes et
        // les jardinières fleuries de la porte, le lierre des angles ; dedans, la galerie de l'étage (balustrade, rayonnages,
        // table de contrôle) et son escalier
        for u in 0..=14 { for w in 0..=11 { if u == 0 || u == 14 || w == 0 || w == 11 { self.n(u, 8, w, t); } } }
        for (u, w) in [(1, 1), (13, 1), (1, 10), (13, 10)] { self.n(u, 7, w, or); } for u in [5, 9] { self.r(u, 1, 11, "lantern", 0); } for u in [3, 11] { self.r(u, 1, 11, "flower_box", 0); }
        for u in [1, 13] { self.lianes(u, 1, 6, 11, true); }
        for u in 2..=12 { for w in 2..=6 { if u <= 3 || u >= 11 || w <= 3 { self.n(u, 4, w, p.sol); let bord = (u == 3 && w > 3) || (u == 11 && w > 3) || (w == 3 && u > 3 && u < 11) || (w == 6 && (u <= 3 || u >= 11)); if bord && !(u == 12 && w == 6) { self.r(u, 5, w, "balustrade_stone", 0); } } } }
        for (k, w) in [9, 8, 7].into_iter().enumerate() { self.r(12, 1 + k as i32, w, "planks_stairs", 2); if k > 0 { self.bx(12, 1, w, 12, k as i32, w, "planks"); } }
        for u in [2, 3] { self.n(u, 5, 2, "bookshelf"); self.n(u, 6, 2, "bookshelf"); } self.r(11, 5, 2, "table", 0);
    }


    /// B08 — Maison de notable (19 × 15 × 16). Sur une terrasse de pierre (couches 0 et 1) bordée de balustres, un corps de
    /// logis flanqué de deux pavillons qui avancent sur la façade, et l'avant-corps central de l'entrée : ses colonnes, son
    /// balcon, sa bannière, son fronton à oculus ; le rez-de-chaussée haut (2 à 7 : le hall à colonnes, la salle à manger,
    /// le salon), l'étage noble (9 à 12 : les chambres, le salon de musique), le toit en croupe (13 à 16) et ses souches.
    /// Variantes de la planche : classique (A), portique ouvert (B), terrasse jardin (C, le pavillon ouest en terrasse sous
    /// pergola). Planches 6490b0b3, 07421016.
    fn b08(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (19, 15); let toit = "roof_tiles";
        let plan: Plan = &[(1, 1, 17, 10), (1, 6, 5, 12), (13, 6, 17, 12), (7, 9, 11, 12)];
        // la terrasse, son perron, ses balustres, ses cyprès
        self.bx(0, 0, 0, l - 1, 1, d - 2, "ashlar"); self.perron(7, 11, d - 1, 2, "limestone"); self.perron(2, 4, d - 1, 2, "limestone"); self.perron(14, 16, d - 1, 2, "limestone");
        for u in 0..l { self.r(u, 2, 0, "balustrade_stone", 2); } for w in 1..d - 2 { self.r(0, 2, w, "balustrade_stone", 3); self.r(l - 1, 2, w, "balustrade_stone", 1); }
        for (u, w) in [(0, 13), (18, 13)] { self.cypres(u, 2, w, 3); } for u in [6, 12] { self.bx(u, 0, d - 1, u, 2, d - 1, p.taille); self.r(u, 3, d - 1, "lantern", 0); }
        // le volume : les murs suivent le plan (corps, pavillons, avant-corps), les deux planchers et leurs bandeaux
        self.plancher(plan, 1, p.sol, p.taille); self.corps(plan, 2, 12, p.mur, p.taille); self.plancher(plan, 8, p.sol, p.taille);
        // les toits : la croupe du corps de logis, celles des pavillons (la C fait du pavillon ouest une terrasse), le fronton
        self.croupe(0, 18, 0, 11, 13, toit, 16);
        if var == Var::C { self.plancher(&[(1, 6, 5, 12)], 13, "polished_stone", p.taille); for v in 9..=13 { self.air(2, v, 11, 2, v, 11); self.r(2, v, 11, "ladder", 0); } for u in 1..=5 { self.r(u, 14, 12, "balustrade_stone", 0); } for w in 6..=11 { self.r(1, 14, w, "balustrade_stone", 3); } self.pergola(2, 7, 4, 10, 14, 15); self.r(3, 14, 8, "table", 0); self.r(3, 14, 9, "bench", 0); for (u, w) in [(5, 7), (5, 11)] { self.r(u, 14, w, "flower_pot", 0); } }
        else { self.croupe(0, 6, 5, 13, 13, toit, 16); }
        self.croupe(12, 18, 5, 13, 13, toit, 16); self.fronton(6, 12, 8, 13, 13, toit, p.mur, 12);
        for u in [4, 14] { self.bx(u, 13, 3, u, 15, 3, "clay_bricks"); self.n(u, 16, 3, "chimney_pot"); }
        // l'avant-corps : la porte à deux battants, l'imposte, l'arc ; les colonnes et le balcon de l'étage, la bannière
        self.porte(9, 2, 12, 0); for v in 4..=5 { self.r(9, v, 12, "window_lit", 0); } self.r(9, 6, 12, "stone_arch", 0);
        for u in [7, 11] { self.colonnette(u, 13, 2, 7, p.fin, p.taille); } for u in 7..=11 { self.n(u, 8, 13, p.taille); self.r(u, 9, 13, "balustrade_stone", 0); } for v in 10..=11 { self.r(9, v, 13, p.banniere.unwrap_or("banner_violet"), 0); }
        if var == Var::B { for u in [8, 10] { self.air(u, 2, 12, u, 5, 12); self.r(u, 6, 12, "stone_arch", 0); } }
        // les baies : hautes au rez-de-chaussée (et cintrées), plus basses à l'étage ; les jardinières et les lianes
        self.baies(plan, 3, 3, 2, &[(9, 12)], true); self.baies(plan, 9, 3, 2, &[], false); for u in [8, 10] { self.vitre(u, 9, 12, 3, 0); }
        for u in [2, 3, 4, 14, 15, 16] { self.r(u, 2, 13, p.fleurs, 0); } if var != Var::B { for v in 2..=7 { self.r(1, v, 13, "vine", 0); self.r(17, v, 13, "vine", 0); } for u in [1, 17] { self.r(u, 8, 13, "wisteria_leaves", 0); } }
        // dedans : les cloisons (u 6 et 12), le hall à colonnes et son tapis, l'escalier du fond ; la salle à manger, le salon ;
        // à l'étage les chambres et le salon de musique
        for u in [6, 12] { self.bx(u, 2, 3, u, 7, 9, p.mur); self.air(u, 2, 7, u, 3, 7); self.bx(u, 9, 3, u, 12, 9, p.mur); self.air(u, 9, 7, u, 10, 7); }
        for (u, w) in [(7, 5), (11, 5), (7, 8), (11, 8)] { self.colonnette(u, w, 2, 7, p.fin, p.taille); } for w in 3..=11 { self.r(9, 2, w, "carpet_violet", 0); }
        self.marches(7, 2, 2, 1, 0, 7, 1, "planks_stairs"); self.air(7, 8, 2, 12, 8, 2); for u in 7..=12 { self.r(u, 9, 3, "balustrade_wood", 0); }
        for w in [4, 6, 8] { for u in 3..=4 { self.r(u, 2, w, "table", 0); } self.r(2, 2, w, "chair", 3); self.r(5, 2, w, "chair", 1); self.r(3, 3, w, "candle", 0); } self.r(3, 2, 2, "cupboard", 0);
        self.r(16, 2, 4, "fireplace", 1); for w in [3, 5] { self.r(14, 2, w, "armchair", 1); } for w in 3..=5 { self.r(15, 2, w, self.tapis(var), 0); } for u in 13..=15 { self.n(u, 2, 2, "bookshelf"); self.n(u, 3, 2, "bookshelf"); }
        for (u, s) in [(3, 1), (15, -1)] { self.n(u, 9, 3, "bed"); self.n(u, 9, 4, "bed_foot"); self.r(u + s, 9, 3, "chest", 0); self.r(u + 2 * s, 9, 9, "wardrobe", 2); self.r(u, 9, 8, "dresser", 0); }
        for u in 8..=10 { self.r(u, 9, 6, "carpet_violet", 0); } self.r(9, 9, 5, "table", 0); self.r(8, 9, 5, "chair", 3); self.r(10, 9, 5, "chair", 1); self.n(7, 9, 9, "bookshelf"); self.n(11, 9, 9, "bookshelf");
        for (u, w) in [(9, 5), (3, 6), (15, 6)] { self.r(u, 12, w, "chandelier", 0); }
    }

    /// B09 — Villa aristocratique (25 × 21 × 20). Une grande terrasse sur soubassement (couches 0 à 2) et son escalier
    /// monumental ; le corps de logis, deux ailes en avancée, le portique central à colonnes qui porte la terrasse de
    /// l'étage ; le rez-de-chaussée haut (3 à 9 : hall, réception, salle à manger, bibliothèque, cuisine), l'étage (11 à
    /// 15 : suites), le toit en croupe (16 à 20) et son fronton. Variantes : classique (A), patricienne (B), impériale (C,
    /// ornements dorés). Planche eccd0581.
    fn b09(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (25, 21); let toit = "roof_tiles";
        let plan: Plan = &[(1, 1, 23, 14), (0, 7, 6, 17), (18, 7, 24, 17)];
        self.bx(0, 0, 0, l - 1, 2, d - 3, "ashlar"); self.perron(8, 16, d - 1, 3, "limestone");
        for u in [7, 17] { self.r(u, 3, d - 3, "balustrade_stone", 0); } for w in 0..=6 { self.r(0, 3, w, "balustrade_stone", 3); self.r(l - 1, 3, w, "balustrade_stone", 1); } for u in 0..l { self.r(u, 3, 0, "balustrade_stone", 2); }
        for (u, w) in [(7, 17), (17, 17), (2, 1), (22, 1)] { self.cypres(u, 3, w, 4); } for u in [7, 17] { self.bx(u, 0, d - 2, u, 3, d - 2, p.taille); self.r(u, 4, d - 2, "lantern", 0); }
        self.plancher(plan, 2, p.sol, p.taille); self.corps(plan, 3, 15, p.mur, p.taille); self.plancher(plan, 10, p.sol, p.taille);
        // le portique : six colonnes, la terrasse de l'étage dessus, ses balustres ; la porte, son imposte, son arc
        for u in [9, 11, 13, 15] { self.colonnette(u, 17, 3, 9, p.fin, p.taille); } for u in [9, 15] { self.colonnette(u, 15, 3, 9, p.fin, p.taille); } self.bx(9, 10, 15, 15, 10, 17, p.taille); for u in 9..=15 { self.r(u, 11, 17, "balustrade_stone", 0); } for w in 15..=16 { self.r(9, 11, w, "balustrade_stone", 3); self.r(15, 11, w, "balustrade_stone", 1); }
        self.porte(12, 3, 14, 0); for v in 5..=7 { self.r(12, v, 14, "window_lit", 0); } self.r(12, 8, 14, "stone_arch", 0); self.porte(12, 11, 14, 0); for u in [10, 14] { self.r(u, 11, 16, "flower_pot", 0); }
        // les toits : la croupe du corps, celles des ailes, le fronton central et son oculus ; les souches
        self.croupe(0, 24, 0, 15, 16, toit, 20); self.croupe(0, 7, 6, 18, 16, toit, 20); self.croupe(17, 24, 6, 18, 16, toit, 20); self.fronton(8, 16, 9, 15, 16, toit, p.mur, 14);
        for u in [5, 19] { self.bx(u, 17, 3, u, 19, 3, "clay_bricks"); self.n(u, 20, 3, "chimney_pot"); } for u in [3, 21] { self.bx(u, 17, 11, u, 18, 11, "clay_bricks"); self.n(u, 19, 11, "chimney_pot"); }
        // les baies (hautes et cintrées en bas), les bannières des ailes, la verdure
        self.baies(plan, 4, 4, 2, &[(12, 14)], true); self.baies(plan, 11, 3, 2, &[(12, 14)], false);
        for u in [3, 21] { for v in 5..=8 { self.r(u, v, 18, p.banniere.unwrap_or("banner_violet"), 0); } } for u in [1, 2, 4, 5, 19, 20, 22, 23] { self.r(u, 3, 18, p.fleurs, 0); }
        if var != Var::B { for v in 3..=10 { self.r(7, v, 15, "vine", 3); self.r(17, v, 15, "vine", 1); } }
        // dedans : le hall à colonnes et l'escalier d'honneur (au fond, vers l'est), les cloisons (u 8 et 16), la réception,
        // la salle à manger, la bibliothèque, la cuisine (aile ouest) ; l'étage : les suites, le salon privé
        for u in [8, 16] { self.bx(u, 3, 4, u, 9, 13, p.mur); self.air(u, 3, 9, u, 5, 9); self.bx(u, 11, 4, u, 15, 13, p.mur); self.air(u, 11, 9, u, 12, 9); }
        for (u, w) in [(10, 6), (14, 6), (10, 10), (14, 10)] { self.colonnette(u, w, 3, 9, p.fin, p.taille); } for w in 4..=13 { self.r(12, 3, w, "carpet_violet", 0); }
        self.marches(9, 3, 3, 1, 0, 8, 1, "planks_stairs"); for k in 1..8 { self.bx(9 + k, 3, 3, 9 + k, 2 + k, 3, "planks"); } self.air(9, 10, 3, 15, 10, 3); for u in 9..=15 { self.r(u, 11, 4, "balustrade_wood", 0); }
        for w in [5, 8, 11] { for u in 4..=6 { self.r(u, 3, w, "table", 0); } for u in 4..=6 { self.r(u, 3, w - 1, "chair", 2); self.r(u, 3, w + 1, "chair", 0); } self.r(5, 4, w, "candle", 0); }
        for u in 17..=20 { self.n(u, 3, 3, "bookshelf"); self.n(u, 4, 3, "bookshelf"); } self.r(20, 3, 7, "fireplace", 1); for w in [6, 8] { self.r(18, 3, w, "armchair", 1); } self.r(18, 3, 11, "writing_desk", 2);
        for (u, w) in [(1, 9), (2, 9), (3, 9)] { self.r(u, 3, w, "furnace", 2); } for u in 1..=4 { self.r(u, 3, 16, "table", 0); } self.r(5, 3, 12, "barrel", 0);
        for (u, s) in [(4, 1), (20, -1)] { self.n(u, 11, 3, "bed"); self.n(u, 11, 4, "bed_foot"); self.r(u + s, 11, 3, "chest", 0); self.r(u + 3 * s, 11, 3, "wardrobe", 0); self.r(u, 11, 12, "dresser", 0); for w in 6..=8 { self.r(u + s, 11, w, "carpet_violet", 0); } }
        for (u, w) in [(12, 7), (5, 7), (19, 7)] { self.r(u, 15, w, "chandelier", 0); }
    }

    /// B10 — Villa à cour intérieure (29 × 25 × 18). Quatre ailes autour d'une cour plantée (11 × 8) et de sa fontaine, la
    /// cour bordée d'arcades ; deux pavillons d'angle en avancée et l'avant-corps de l'entrée, à fronton ; le
    /// rez-de-chaussée (2 à 7 : réception, salons, salle à manger, bibliothèque, aile de service), l'étage (9 à 12 :
    /// chambres et bureau), les toits en croupe (13 à 17). Variantes de la planche : résidence de luxe (A), siège de guilde
    /// noble (B), résidence d'ambassade (C). Planche 6050db86.
    fn b10(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (29, 25); let toit = "roof_tiles";
        let plan: Plan = &[(0, 0, 28, 6), (0, 15, 28, 21), (0, 7, 8, 14), (20, 7, 28, 14), (0, 16, 6, 22), (22, 16, 28, 22), (11, 21, 17, 22)];
        let cour = (9, 7, 19, 14); let cc = |u: i32, w: i32| (cour.0..=cour.2).contains(&u) && (cour.1..=cour.3).contains(&w);
        self.bx(0, 0, 0, l - 1, 1, d - 2, "ashlar"); self.perron(11, 17, d - 1, 2, "limestone"); for u in [10, 18] { self.bx(u, 0, d - 1, u, 2, d - 1, p.taille); self.r(u, 3, d - 1, "lantern", 0); }
        self.perron(2, 4, d - 1, 2, "limestone"); self.perron(24, 26, d - 1, 2, "limestone"); for (u, w) in [(9, 23), (19, 23)] { self.cypres(u, 2, w, 4); }
        self.plancher(plan, 1, p.sol, p.taille); self.corps(plan, 2, 12, p.mur, p.taille); self.plancher(plan, 8, p.sol, p.taille);
        // la cour : le jardin, les allées, la fontaine ; les arcades du rez-de-chaussée sur la cour (une pile, un arc)
        self.bx(cour.0, 1, cour.1, cour.2, 1, cour.3, "grass"); self.bx(14, 1, cour.1, 14, 1, cour.3, "setts"); self.bx(cour.0, 1, 10, cour.2, 1, 11, "setts");
        for u in 12..=16 { for w in [9, 12] { self.n(u, 2, w, "limestone_slab"); } } for w in 10..=11 { self.n(12, 2, w, "limestone_slab"); self.n(16, 2, w, "limestone_slab"); } self.bx(13, 1, 10, 15, 1, 11, "water"); self.colonnette(14, 10, 2, 4, p.fin, p.taille); self.r(14, 5, 10, &format!("{}_nub", p.fin), 0);
        for (u, w) in [(10, 8), (18, 8), (10, 13), (18, 13)] { self.cypres(u, 2, w, 3); } self.r(12, 2, 8, "bench", 0); self.r(16, 2, 13, "bench", 2);
        // les toits : une croupe par aile (elles se raccordent), les frontons de l'entrée et des pavillons ; les souches
        self.croupe(0, 28, 0, 7, 13, toit, 18); self.croupe(0, 28, 14, 23, 13, toit, 18); self.croupe(0, 9, 6, 15, 13, toit, 17); self.croupe(19, 28, 6, 15, 13, toit, 17);
        self.fronton(10, 18, 18, 23, 13, toit, p.mur, 22); self.fronton(0, 6, 18, 23, 13, toit, p.mur, 22); self.fronton(22, 28, 18, 23, 13, toit, p.mur, 22);
        for (u, w) in [(4, 2), (24, 2), (4, 19), (24, 19), (14, 3)] { self.bx(u, 14, w, u, 15, w, "clay_bricks"); self.n(u, 16, w, "chimney_pot"); }
        // l'entrée : la porte, son imposte et son arc, les colonnes de l'avant-corps, la bannière ; les baies, les bannières
        // des pavillons, la verdure
        self.porte(14, 2, 22, 0); for v in 4..=5 { self.r(14, v, 22, "window_lit", 0); } self.r(14, 6, 22, "stone_arch", 0); for u in [11, 13, 15, 17] { self.colonnette(u, 23, 2, 7, p.fin, p.taille); } for u in 11..=17 { self.n(u, 8, 23, p.taille); self.r(u, 9, 23, "balustrade_stone", 0); }
        self.baies(plan, 3, 3, 2, &[(14, 22)], true); self.baies(plan, 9, 3, 2, &[], false);
        for (u, w, _, f) in bord(plan) { if (cc(u, w + 1) || cc(u, w - 1) || cc(u + 1, w) || cc(u - 1, w)) && (u + w) % 2 == 1 { self.air(u, 2, w, u, 5, w); self.r(u, 6, w, "stone_arch", f % 2); } }
        for u in [3, 25] { for v in 3..=6 { self.r(u, v, 23, p.banniere.unwrap_or("banner_violet"), 0); } } for u in [7, 8, 9, 19, 20, 21] { self.r(u, 2, 22, p.fleurs, 0); }
        if var != Var::B { for v in 2..=7 { self.r(10, v, 22, "vine", 0); self.r(18, v, 22, "vine", 0); } }
        // dedans : les cloisons des ailes, l'escalier (aile du fond, vers l'est) ; les pièces meublées
        for u in [9, 19] { for (w0, w1) in [(1, 6), (15, 21)] { self.bx(u, 2, w0 + 1, u, 7, w1 - 1, p.mur); self.air(u, 2, (w0 + w1) / 2, u, 3, (w0 + w1) / 2); self.bx(u, 9, w0 + 1, u, 12, w1 - 1, p.mur); self.air(u, 9, (w0 + w1) / 2, u, 10, (w0 + w1) / 2); } }
        self.marches(11, 2, 2, 1, 0, 7, 1, "planks_stairs"); for k in 1..7 { self.bx(11 + k, 2, 2, 11 + k, 1 + k, 2, "planks"); } self.air(11, 8, 2, 16, 8, 2); for u in 11..=16 { self.r(u, 9, 3, "balustrade_wood", 0); }
        for w in [17, 19] { for u in 12..=16 { self.r(u, 2, w, "table", 0); } for u in [12, 13, 15, 16] { self.r(u, 2, w - 1, "chair", 2); self.r(u, 2, w + 1, "chair", 0); } self.r(14, 3, w, "candle", 0); } for w in 16..=20 { self.r(10, 2, w, "carpet_violet", 0); }
        self.r(2, 2, 18, "fireplace", 3); for w in [17, 19] { self.r(4, 2, w, "armchair", 3); } for w in 17..=19 { self.r(3, 2, w, self.tapis(var), 0); } for u in 21..=26 { self.n(u, 2, 16, "bookshelf"); self.n(u, 3, 16, "bookshelf"); } self.r(24, 2, 19, "writing_desk", 2);
        for (u, w) in [(2, 2), (3, 2), (4, 2)] { self.r(u, 2, w, "furnace", 0); } for u in 5..=7 { self.r(u, 2, 2, "table", 0); } for (u, w) in [(2, 9), (2, 10), (2, 11)] { self.r(u, 2, w, "barrel", 0); } for u in 21..=26 { self.r(u, 2, 2, "table", 0); }
        for (u, s) in [(2, 1), (26, -1)] { for w in [2, 17] { self.n(u, 9, w, "bed"); self.n(u, 9, w + 1, "bed_foot"); self.r(u + s, 9, w, "chest", 0); } self.r(u, 9, 10, "wardrobe", if s > 0 { 1 } else { 3 }); }
        for (u, w) in [(14, 4), (5, 18), (23, 18), (14, 18)] { self.r(u, 12, w, "chandelier", 0); }
    }

    /// B11 — Villa suspendue (27 × 21 × 24), d'après sa planche : l'ancrage (0 à 4) de roche au fond et sur les flancs,
    /// ouvert devant en une galerie d'arcades sur piliers (deux cascades tenues dans leurs fentes vitrées, l'escalier qui
    /// monte par l'arche du milieu) ; la grande terrasse balustrée au-dessus ; la villa en retrait : le corps de trois
    /// niveaux (services, réception à la loggia centrale et sa bannière, salon noble et bibliothèque) sous sa croupe de
    /// tuiles rouges, deux ailes de deux niveaux sous leurs croupes plus basses, le balcon de la réception, les souches ;
    /// pergola, cyprès, glycine. Variantes : (A) marbre, (B) pierre, (C) sans pergola, lierre.
    fn b11(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (27, 21); let (m, t, or, toit) = (p.mur, p.taille, p.fin, "roof_tiles");
        // l'ancrage : la roche pleine au fond, la galerie d'arcades devant (rangs 15 à 20), les piliers, les arcs, les cascades
        for u in 0..l { for w in 0..15 { let e = u.min(l - 1 - u); let bas = if e == 0 && w > 3 { 2 } else { 0 }; for v in bas..=4 { let roc = if crate::noise::hash_float(u, v, w, 91) < 0.35 { "fieldstone" } else { "stone" }; self.n(u, v, w, roc); } } }
        for u in 0..l { for v in 0..=4 { self.n(u, v, 15, t); } } for u in [0, 4, 8, 18, 22, 26] { self.bx(u, 0, 16, u, 4, 20, t); }
        for u in 0..l { if ![0, 4, 8, 18, 22, 26].contains(&u) { self.r(u, 3, 20, "stone_arch", 0); self.n(u, 4, 20, t); } }
        for u0 in [2, 24] { self.bx(u0 - 1, 0, 15, u0 + 1, 4, 15, t); for v in 0..=3 { self.n(u0, v, 15, "water"); self.n(u0, v, 16, "aether_glass"); } self.n(u0, 4, 15, "water"); self.bx(u0 - 1, 0, 16, u0 - 1, 3, 16, t); self.bx(u0 + 1, 0, 16, u0 + 1, 3, 16, t); }
        for k in 0..5 { let w = 20 - k; self.air(11, k, w, 15, 8, w); if k > 0 { self.bx(11, 0, w, 15, k - 1, w, "limestone"); } for u in 11..=15 { self.r(u, k, w, "limestone_stairs", 2); } }
        // la grande terrasse et ses balustrades
        self.bx(0, 5, 0, l - 1, 5, d - 1, p.sol); for w in 16..=20 { for u in 11..=15 { self.n(u, 5, w, "air"); } } self.air(11, 5, 15, 15, 5, 15);
        for u in 0..l { if !(11..=15).contains(&u) { self.r(u, 6, d - 1, "balustrade_stone", 0); } } for w in 1..d - 1 { self.r(0, 6, w, "balustrade_stone", 3); self.r(l - 1, 6, w, "balustrade_stone", 1); } for w in 16..=19 { self.r(10, 6, w, "balustrade_stone", 1); self.r(16, 6, w, "balustrade_stone", 3); }
        // la villa : le corps (trois niveaux) et ses deux ailes (deux niveaux), les planchers, les toits
        let corps_: Plan = &[(6, 1, 20, 13)]; let ailes: Plan = &[(2, 3, 5, 12), (21, 3, 24, 12)]; let tout: Plan = &[(6, 1, 20, 13), (2, 3, 5, 12), (21, 3, 24, 12)];
        self.plancher(tout, 5, p.sol, t); self.corps(tout, 6, 14, m, t); self.plancher(tout, 10, p.sol, t); self.plancher(ailes, 15, t, t); self.corps(corps_, 15, 19, m, t); self.plancher(corps_, 15, p.sol, t);
        for (u0, u1) in [(1, 6), (20, 25)] { self.croupe(u0, u1, 2, 13, 15, toit, 18); } self.croupe(5, 21, 0, 14, 20, toit, 24);
        for u in [9, 17] { self.bx(u, 21, 2, u, 23, 2, "clay_bricks"); self.n(u, 24, 2, "chimney_pot"); } self.cordon(6, 20, 10, 14, or); self.cordon(6, 20, 15, 14, or);
        // la façade : la porte, la loggia de la réception (arcs, bannière), le balcon, les baies cintrées
        self.porte(13, 6, 13, 0); for v in 8..=9 { self.r(13, v, 13, "window_lit", 0); }
        for u in [10, 12, 14, 16] { self.colonnette(u, 13, 11, 13, or, t); } self.air(11, 11, 13, 11, 13, 13); self.air(13, 11, 13, 13, 12, 13); self.air(15, 11, 13, 15, 13, 13); if let Some(b) = p.banniere { for v in 11..=13 { self.r(13, v, 12, b, 0); } }
        self.bx(9, 10, 14, 17, 10, 15, t); for u in 9..=17 { self.r(u, 11, 15, "balustrade_stone", 0); } for w in [14] { self.r(9, 11, w, "balustrade_stone", 3); self.r(17, 11, w, "balustrade_stone", 1); } for u in [9, 17] { self.r(u, 9, 14, "corbel", 0); }
        self.baies(tout, 7, 2, 2, &[(13, 13)], true); self.baies(tout, 12, 2, 2, &[(13, 13), (11, 13), (15, 13), (12, 13), (14, 13)], true); self.baies(corps_, 16, 2, 2, &[], true);
        // la verdure : pergola, cyprès, glycine du balcon, lianes ; les jardinières
        if var != Var::C { self.pergola(2, 15, 8, 18, 6, 8); self.r(19, 6, 17, "table", 0); for u in [18, 20] { self.r(u, 6, 17, "chair", if u < 19 { 1 } else { 3 }); } } else { for u in [1, 25] { self.lianes(u, 1, 4, 20, true); } }
        for (u, w) in [(1, 14), (25, 14), (1, 1), (25, 1)] { self.cypres(u, 6, w, 3); } for u in [9, 17] { self.r(u, 11, 16, "wisteria_leaves", 0); } for u in [20, 23] { self.r(u, 6, 14, p.fleurs, 0); }
        // dedans : les escaliers ; la cuisine, la réception, le salon et la bibliothèque ; les lustres
        self.air(7, 10, 2, 10, 10, 2); self.marches(7, 2, 6, 1, 0, 4, 1, "planks_stairs"); for k in 1..4 { self.bx(7 + k, 6, 2, 7 + k, 5 + k, 2, "planks"); }
        self.air(16, 15, 2, 19, 15, 2); self.marches(19, 2, 11, -1, 0, 4, 1, "planks_stairs"); for k in 1..4 { self.bx(19 - k, 11, 2, 19 - k, 10 + k, 2, "planks"); }
        for u in [22, 23] { self.r(u, 6, 4, "furnace", 0); } self.r(23, 6, 8, "barrel", 0); self.r(3, 6, 8, "table", 0);
        for u in 10..=16 { self.r(u, 11, 7, "table", 0); } for u in [10, 13, 16] { self.r(u, 11, 6, "chair", 0); self.r(u, 11, 8, "chair", 2); } self.r(3, 11, 6, "fireplace", 1); self.r(4, 11, 9, "armchair", 1);
        for w in 4..=10 { self.n(7, 16, w, "bookshelf"); self.n(7, 17, w, "bookshelf"); } self.r(10, 16, 7, "writing_desk", 1); for (u, w) in [(16, 6), (16, 9)] { self.r(u, 16, w, "armchair", 3); } self.r(13, 16, 7, "carpet_violet", 0);
        for (u, v, w) in [(13, 9, 7), (13, 14, 7), (13, 19, 7)] { self.r(u, v, w, "chandelier", 0); }
    }

    /// B12 — Petite maison (7 × 9 × 6). Une pièce principale (séjour et chambre) et un coin cuisine ; un toit-terrasse à
    /// parapet, sa pergola et ses jardinières ; un escalier intérieur qui y monte. Planche 277a13bd.
    fn b12(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (7, 9); let fw = d - 2; // le mur de façade (w = 7) ; w = 8 : le perron
        // le soubassement (couche 0) : un dallage de pierre sous toute l'emprise ; le plancher de bois, la pierre en cuisine
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, p.sol); self.bx(4, 0, 1, 5, 0, 3, "terracotta_floor");
        // les murs (couches 1 à 3), la pierre de taille aux angles
        self.murs(0, 0, l - 1, fw, 1, 3, &p);
        // les piliers d'angle de la façade, avancés d'un demi-bloc sur le perron jusqu'au parapet
        self.avancees(0, l - 1, 1, 5, d - 1, p.taille, &[]);
        // la corniche et le toit (couche 4) ; le parapet (couche 5), relevé aux angles et au milieu de la façade (couche 6)
        self.bx(0, 4, 0, l - 1, 4, fw, p.taille); self.bx(1, 4, 1, l - 2, 4, fw - 1, "polished_stone");
        for u in 0..l { self.n(u, 5, 0, p.mur); self.n(u, 5, fw, p.mur); } for w in 0..=fw { self.n(0, 5, w, p.mur); self.n(l - 1, 5, w, p.mur); }
        for (u, w) in [(0, 0), (l - 1, 0), (0, fw), (l - 1, fw), (3, fw)] { self.n(u, 6, w, p.taille); }
        // la porte, au milieu de la façade, sous un arc ; la marche du perron ; les jardinières de part et d'autre
        self.porte(3, 1, fw, 0); self.r(3, 3, fw, "stone_arch", 0); self.r(3, 0, d - 1, p.corniche_esc, 2);
        for u in [1, 5] { self.r(u, 1, d - 1, p.fleurs, 0); }
        // les fenêtres : deux sur la façade (volets à gauche, auvent à droite), une à l'arrière, une sur chaque côté
        self.vitre(1, 2, fw, 1, 0); self.vitre(5, 2, fw, 1, 0); self.r(2, 2, d - 1, p.volet, 0); self.r(5, 3, d - 1, p.auvent, 0);
        self.vitre(3, 2, 0, 1, 2); self.vitre(0, 2, 4, 1, 3); self.vitre(l - 1, 2, 4, 1, 1);
        // la corniche dorée qui court sous le parapet (moulure haute de la couche 4, sur le rang du perron)
        self.corniche(1, l - 2, 4, d - 1, p.fin);
        // la bannière au-dessus des volets, la lanterne d'Éther à droite de la porte, les lianes sur l'angle est du perron
        if let Some(b) = p.banniere { self.r(2, 3, d - 1, b, 0); }
        self.r(4, 2, d - 1, "wall_lantern", 0); if var != Var::B { for (u, v) in [(1, 4), (5, 4)] { self.r(u, v, d - 1, "wisteria_leaves", 0); } self.r(1, 3, d - 1, "vine", 0); }
        // le toit-terrasse : la pergola aux poutres débordantes (sur le côté est) au-dessus d'un banc, les plantes en pots,
        // un massif de feuillage dans l'angle nord-ouest
        self.pergola(3, 1, 5, 4, 5, 5); self.r(4, 5, 2, "bench", 0); self.r(4, 5, 3, "table", 0);
        for u in [4, 5] { self.r(u, 5, 6, "potted_fern", 0); } self.r(1, 5, 6, "flower_pot", 0); self.r(5, 5, 6, "oak_leaves", 0); self.r(2, 5, 6, "flower_pot", 0);
        if var == Var::C { for u in [1, 5] { self.r(u, 6, fw, "crystal_blue_point_up_1", 0); } self.r(2, 5, 6, "flower_pot", 0); }
        // l'escalier intérieur, le long du mur ouest, qui monte vers le nord jusqu'au toit (la trémie dans le toit)
        self.marches(1, 5, 1, 0, -1, 4, 1, "planks_stairs"); self.air(1, 4, 3, 1, 4, 5);
        // l'intérieur : le lit, le coffre, la table et deux chaises, le coin cuisine (le four, le plan de travail,
        // l'étagère, le tonneau), la bibliothèque, le tapis, une lanterne, une plante
        self.n(2, 1, 5, "bed"); self.n(2, 1, 6, "bed_foot"); self.r(5, 1, 6, "chest", 2);
        self.r(4, 1, 5, "table", 0); self.r(4, 1, 6, "chair", 0); self.r(5, 1, 5, "chair", 1);
        self.r(5, 1, 1, "furnace", 0); self.r(4, 1, 1, "table", 0); self.r(5, 1, 2, "barrel", 0); self.r(4, 3, 1, "wall_shelf", 0); self.r(4, 2, 1, "bread_basket", 0);
        self.n(3, 1, 1, "bookshelf"); self.n(3, 2, 1, "bookshelf"); for (u, w) in [(2, 3), (3, 3), (2, 4), (3, 4)] { self.r(u, 1, w, if var == Var::B { "carpet_red" } else { "carpet_blue" }, 0); }
        self.r(5, 3, 3, "wall_lantern", 1); if var != Var::B { self.r(5, 1, 4, "potted_fern", 0); }
    }

    /// B14 — Maison familiale (13 × 11 × 12). Au rez-de-chaussée : l'entrée et le séjour, la salle à manger, la cuisine,
    /// la réserve, l'escalier contre le mur du fond ; à l'étage : trois chambres, la salle d'eau, le palier-bibliothèque,
    /// la loggia de façade et son balcon sous la pergola ; un toit-terrasse (échelle depuis le palier). Planche 0d34cb64.
    fn b14(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (13, 11); let fw = d - 2; // façade w = 9, perron w = 10
        // le soubassement ; les planchers (bois ; pierre dans la cuisine et la salle d'eau)
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, p.sol); self.bx(1, 0, 1, 3, 0, 3, "terracotta_floor");
        // les murs extérieurs des deux étages (couches 1 à 9), le plancher de l'étage (5), le toit (10), le parapet (11),
        // relevé aux angles (12)
        self.murs(0, 0, l - 1, fw, 1, 9, &p);
        self.bx(0, 5, 0, l - 1, 5, fw, p.taille); self.bx(1, 5, 1, l - 2, 5, fw - 1, p.sol); self.bx(10, 5, 1, 11, 5, 4, "polished_stone");
        self.bx(0, 10, 0, l - 1, 10, fw, p.taille); self.bx(1, 10, 1, l - 2, 10, fw - 1, "polished_stone");
        for u in 0..l { self.n(u, 11, 0, p.mur); self.n(u, 11, fw, p.mur); } for w in 0..=fw { self.n(0, 11, w, p.mur); self.n(l - 1, 11, w, p.mur); }
        for (u, w) in [(0, 0), (l - 1, 0), (0, fw), (l - 1, fw), (6, fw)] { self.n(u, 12, w, p.taille); }
        // les cloisons du rez-de-chaussée : la cuisine (nord-ouest, ouverte sur le pied de l'escalier), la réserve (nord-est)
        self.bx(1, 1, 4, 3, 4, 4, p.mur); self.air(2, 1, 4, 2, 2, 4); self.bx(9, 1, 1, 9, 4, 3, p.mur); self.air(9, 1, 3, 9, 2, 3);
        // l'escalier, contre le mur du fond, qui monte vers l'est (u 4 à 8) jusqu'au palier ; la trémie au-dessus
        self.marches(4, 1, 1, 1, 0, 5, 2, "planks_stairs"); self.air(5, 5, 1, 7, 5, 2);
        // l'étage : la cloison nord-sud (w = 5), la chambre 1 (nord-ouest), la salle d'eau (nord-est), la chambre 2
        // (sud-ouest), la chambre 3 (sud-est) ; le couloir et le palier au milieu ; leurs passages
        self.bx(1, 6, 5, 11, 9, 5, p.mur); self.air(7, 6, 5, 7, 7, 5);
        self.bx(4, 6, 1, 4, 9, 4, p.mur); self.air(4, 6, 4, 4, 7, 4); self.bx(9, 6, 1, 9, 9, 4, p.mur); self.air(9, 6, 3, 9, 7, 3);
        self.bx(5, 6, 6, 5, 9, 8, p.mur); self.air(5, 6, 7, 5, 7, 7); self.bx(8, 6, 6, 8, 9, 8, p.mur); self.air(8, 6, 7, 8, 7, 7);
        // le garde-corps autour de la trémie ; l'échelle du toit ; la bibliothèque du palier (dans la cloison)
        for u in [5, 6, 7] { self.r(u, 6, 3, "balustrade_wood", 2); }
        for v in 6..=10 { self.r(6, v, 4, "ladder", 2); }
        self.n(6, 6, 5, "bookshelf"); self.n(6, 7, 5, "bookshelf");
        // la porte d'entrée (sous un arc), le perron (trois marches), la lanterne et les jardinières
        self.porte(6, 1, fw, 0); self.r(6, 3, fw, "stone_arch", 0); self.r(6, 0, d - 1, p.corniche_esc, 2);
        // le portique de l'entrée : deux pilastres sur leurs socles, l'arc, le linteau qui porte le balcon
        // l'avant-corps de l'entrée, comme sur la planche : deux piles pleines de pierre de taille, l'arc, le linteau
        for u in [5, 7] { self.bx(u, 0, d - 1, u, 4, d - 1, p.taille); } self.r(6, 3, d - 1, "stone_arch", 0); self.bx(5, 4, d - 1, 7, 4, d - 1, p.taille);
        self.r(4, 2, d - 1, "wall_lantern", 0); for u in [2, 3, 9, 10] { self.r(u, 1, d - 1, p.fleurs, 0); }
        // les fenêtres : deux par étage sur la façade (volets), trois au fond, deux sur chaque côté
        // les piliers de la façade, avancés d'un demi-bloc (angles et tous les quatre blocs, sauf devant l'avant-corps) ; le
        // cordon doré du plancher, la corniche dorée sous le parapet
        self.avancees(0, l - 1, 1, 11, d - 1, p.taille, &[4, 8]); self.cordon(1, l - 2, 5, d - 1, p.fin); self.corniche(1, l - 2, 10, d - 1, p.fin);
        for v in [2, 7] { for u in [2, 10] { self.vitre(u, v, fw, 2, 0); for s in [-1, 1] { for k in 0..2 { self.r(u + s, v + k, d - 1, p.volet, 0); } } self.r(u, v - 1, d - 1, p.fleurs, 0); } for u in [2, 6, 10] { self.vitre(u, v, 0, 2, 2); } for w in [2, 7] { self.vitre(0, v, w, 2, 3); self.vitre(l - 1, v, w, 2, 1); } }
        // la loggia de l'étage, au milieu de la façade : le mur recule d'un rang (w = 8), la porte du balcon, le balcon
        // (w = 9 et 10) sur consoles, sa balustrade, sa pergola
        self.air(5, 6, fw, 7, 9, fw); self.bx(5, 6, 8, 7, 9, 8, p.mur); self.porte(6, 6, 8, 0); self.bx(4, 5, d - 1, 8, 5, d - 1, p.taille); for u in [4, 8] { self.r(u, 4, d - 1, "corbel", 0); }
        for u in 5..=7 { self.r(u, 6, d - 1, "balustrade_stone", 0); } for u in [4, 8] { self.bx(u, 6, d - 1, u, 8, d - 1, "oak_post"); } for u in 4..=8 { self.r(u, 9, d - 1, "roof_tiles_slope", 2); } self.r(5, 7, 8, "flower_pot", 0); self.r(6, 6, d - 1, p.fleurs, 0);
        // la bannière (classique, raffinée) ; les lianes et la glycine sur l'angle est du perron
        if let Some(b) = p.banniere { for v in 6..=7 { self.r(11, v, d - 1, b, 0); } }
        // les lianes : l'angle ouest couvert jusqu'au parapet (glycine en haut), l'angle est jusqu'à l'étage
        if var != Var::B { for v in 4..=6 { self.r(1, v, d - 1, "vine", 0); self.r(11, v, d - 1, "vine", 0); } for v in 9..=10 { self.r(1, v, d - 1, "wisteria_leaves", 0); self.r(11, v, d - 1, "wisteria_leaves", 0); } }
        // le toit-terrasse : la pergola basse (au nord-est) au-dessus de son banc, des pots de fleurs le long du parapet
        // la pergola du toit, à l'avant ouest comme sur la planche (poteaux en 11, poutres débordantes en 12), sa table et son
        // banc ; les bacs de fleurs et de feuillage le long du parapet du fond
        self.pergola(2, 5, 4, 8, 11, 11); self.r(3, 11, 6, "table", 0); self.r(3, 11, 7, "bench", 0);
        for u in [8, 9, 10] { self.r(u, 11, 1, "flower_pot", 0); } self.bx(11, 11, 1, 11, 11, 3, "oak_leaves"); if var == Var::C { for u in [8, 10] { self.r(u, 11, 7, "crystal_blue_point_up_1", 0); } }
        // le rez-de-chaussée meublé : la cuisine (four, plans de travail, étagères, chaudron), la salle à manger (table et
        // quatre chaises), le séjour (fauteuils, tapis, cheminée, bibliothèque), la réserve (tonneaux, caisses, sac)
        self.r(1, 1, 1, "furnace", 0); self.r(2, 1, 1, "table", 0); self.r(3, 1, 1, "table", 0); self.r(2, 3, 1, "wall_shelf", 0); self.r(3, 3, 1, "wall_shelf", 0); self.r(2, 2, 1, "bread_basket", 0); self.r(1, 1, 3, "cauldron", 0);
        self.r(2, 1, 6, "table", 0); self.r(3, 1, 6, "table", 0); self.r(2, 1, 5, "chair", 2); self.r(3, 1, 7, "chair", 0); self.r(1, 1, 6, "chair", 3); self.r(4, 1, 6, "chair", 1); self.r(2, 2, 6, "candle", 0);
        self.r(11, 1, 6, "fireplace", 1); self.r(9, 1, 5, "armchair", 3); self.r(9, 1, 7, "armchair", 3); for w in 5..=7 { self.r(10, 1, w, if var == Var::B { "carpet_red" } else { "carpet_blue" }, 0); } self.n(11, 1, 8, "bookshelf"); self.n(11, 2, 8, "bookshelf");
        self.r(11, 1, 1, "barrel", 0); self.r(11, 1, 2, "crate", 0); self.r(10, 1, 1, "barrel", 0); self.r(11, 1, 3, "sack", 0);
        self.r(8, 3, 8, "wall_lantern", 2); self.r(2, 3, 8, "wall_lantern", 2);
        // l'étage meublé : les trois chambres (lits, armoire ou commode, coffre), la salle d'eau (chaudron-baignoire, seau)
        self.n(1, 6, 1, "bed"); self.n(1, 6, 2, "bed_foot"); self.n(3, 6, 1, "bed"); self.n(3, 6, 2, "bed_foot"); self.r(1, 6, 4, "wardrobe", 3);
        self.n(1, 6, 6, "bed"); self.n(1, 6, 7, "bed_foot"); self.r(4, 6, 8, "dresser", 1); self.r(2, 6, 8, "chest", 2);
        self.n(11, 6, 6, "bed"); self.n(11, 6, 7, "bed_foot"); self.r(10, 6, 8, "wardrobe", 2); self.r(9, 6, 8, "chest", 2);
        self.r(11, 6, 1, "cauldron", 0); self.r(11, 6, 2, "bucket", 0); self.r(10, 8, 1, "wall_lantern", 0);
        self.r(7, 8, 4, "wall_lantern", 2); self.r(3, 8, 6, "wall_lantern", 0); self.r(10, 8, 6, "wall_lantern", 0);
    }

    /// Les murs pleins d'un volume (u0..=u1, w0..=w1) sur les couches v0..=v1, la pierre de taille aux quatre angles.
    fn murs(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v0: i32, v1: i32, p: &Pal) { self.murs_m(u0, w0, u1, w1, v0, v1, p.mur, p.taille); }
    /// Les murs d'un volume, en relief comme sur les planches : entre les piliers pleins (les angles, et un pilier tous les
    /// quatre blocs le long de chaque face, dans la matière des angles), les murs du fond et des côtés ne sont qu'une
    /// demi-dalle posée côté intérieur : piliers, planchers et parapets y avancent d'un demi-bloc, sans rien prendre aux
    /// pièces. La façade (w1) reste pleine, car volets, jardinières et auvents s'y accrochent ; ses avancées sont posées
    /// sur le rang du perron (`avancees`). Une matière sans demi-dalle reste pleine.
    fn murs_m(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v0: i32, v1: i32, mur: &str, angle: &str) {
        let creux = by_name(&format!("{mur}_vslab")).map(|_| format!("{mur}_vslab"));
        let pilier = |a: i32, a0: i32, a1: i32| a == a0 || a == a1 || ((a - a0) % 4 == 0 && a1 - a >= 3);
        for v in v0..=v1 {
            for u in u0..=u1 { if pilier(u, u0, u1) { self.n(u, v, w0, angle); self.n(u, v, w1, angle); } else { if let Some(c) = &creux { self.r(u, v, w0, c, 0); } else { self.n(u, v, w0, mur); } self.n(u, v, w1, mur); } }
            for w in w0 + 1..w1 { for (u, f) in [(u0, 1u8), (u1, 3)] { if pilier(w, w0, w1) { self.n(u, v, w, angle); } else if let Some(c) = &creux { self.r(u, v, w, c, f); } else { self.n(u, v, w, mur); } } }
        }
    }
    /// Les avancées de la façade, sur le rang du perron w : une demi-dalle debout contre le mur aux angles u0 et u1 et tous
    /// les quatre blocs (comme les piliers des autres faces), de la couche v0 à v1 ; ce qui sera posé ensuite (volets,
    /// jardinières, marches) prend la place.
    fn avancees(&mut self, u0: i32, u1: i32, v0: i32, v1: i32, w: i32, m: &str, sauf: &[i32]) {
        let n = format!("{m}_vslab"); if by_name(&n).is_none() { return; }
        for u in u0..=u1 { if !sauf.contains(&u) && (u == u0 || u == u1 || ((u - u0) % 4 == 0 && u1 - u >= 3)) { for v in v0..=v1 { self.r(u, v, w, &n, 2); } } }
    }
    // -------- le relief des façades sud, posé sur le rang du perron (w = façade + 1), avec les pièces fines
    /// Un cordon : une moulure basse (un demi sur un demi, contre le mur) de u0 à u1, à la couche v.
    fn cordon(&mut self, u0: i32, u1: i32, v: i32, w: i32, m: &str) { let n = format!("{m}_moulding"); for u in u0..=u1 { self.r(u, v, w, &n, 2); } }
    /// Une corniche : la moulure haute (au sommet de la couche v).
    fn corniche(&mut self, u0: i32, u1: i32, v: i32, w: i32, m: &str) { let n = format!("{m}_moulding_top"); for u in u0..=u1 { self.r(u, v, w, &n, 2); } }
    /// L'appui d'une fenêtre dont le bas est en v : une baguette au sommet de la couche v - 1.
    fn appui(&mut self, u: i32, v: i32, w: i32, m: &str) { self.r(u, v - 1, w, &format!("{m}_fillet_top"), 2); }
    /// Les chaînes d'angle de la façade, aux deux bouts du rang du perron, de v0 à v1.
    fn chaines(&mut self, u0: i32, u1: i32, v0: i32, v1: i32, w: i32, m: &str) { let n = format!("{m}_quoin"); for v in v0..=v1 { self.r(u0, v, w, &n, 2); self.r(u1, v, w, &n, 1); } }
    /// Un pilastre de façade (un demi de large, un quart de saillie) de v0 à v1.
    fn pilastre(&mut self, u: i32, v0: i32, v1: i32, w: i32, m: &str) { let n = format!("{m}_pilaster"); for v in v0..=v1 { self.r(u, v, w, &n, 2); } }
    /// Les merlons d'un parapet (couche v) : un bloc sur deux devient une demi-dalle, le parapet se découpe en créneaux.
    fn creneaux(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, m: &str) {
        let d = format!("{m}_slab"); for u in u0 + 1..u1 { if (u - u0) % 2 == 1 { self.n(u, v, w0, &d); self.n(u, v, w1, &d); } } for w in w0 + 1..w1 { if (w - w0) % 2 == 1 { self.n(u0, v, w, &d); self.n(u1, v, w, &d); } }
    }
    /// Une dalle (plancher ou toit) : la bordure en pierre de taille, le dedans dans la matière donnée.
    fn dalle(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, p: &Pal, dedans: &str) { self.bx(u0, v, w0, u1, v, w1, p.taille); self.bx(u0 + 1, v, w0 + 1, u1 - 1, v, w1 - 1, dedans); }
    /// Le parapet d'un toit-terrasse (une couche) sur le pourtour du volume.
    fn parapet(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, p: &Pal) { for u in u0..=u1 { self.n(u, v, w0, p.mur); self.n(u, v, w1, p.mur); } for w in w0..=w1 { self.n(u0, v, w, p.mur); self.n(u1, v, w, p.mur); } }
    /// Une fenêtre de façade sud (`h` blocs) et ses deux volets, posés sur le rang du perron (w + 1).
    fn fenetre_volets(&mut self, u: i32, v: i32, w: i32, h: i32, p: &Pal) { self.fenetre(u, v, w, h, 0); for s in [-1, 1] { for k in 0..h { self.r(u + s, v + k, w + 1, p.volet, 0); } } }
    fn tapis(&self, var: Var) -> &'static str { if var == Var::B { "carpet_red" } else { "carpet_blue" } }

    /// B13 — Maison de citoyen (9 × 11 × 9). Rez-de-chaussée (couches 1 à 3) : séjour et salle à manger, cuisine, salle
    /// d'eau, l'escalier le long du mur est ; étage (5 à 7) en retrait d'est en ouest : la chambre, le rangement ; à
    /// l'ouest, sur le toit du rez-de-chaussée, la terrasse à balustrade sous sa pergola, et l'escalier extérieur qui monte
    /// au toit-terrasse (couche 8, parapet 9). Planche 579ce98c.
    fn b13(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (9, 11); let fw = d - 2; // façade w = 9, perron w = 10
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, p.sol); self.bx(1, 0, 1, 3, 0, 3, "terracotta_floor"); self.bx(6, 0, 1, 7, 0, 2, "polished_stone");
        // le rez-de-chaussée, le plancher de l'étage (et le sol de la terrasse ouest), l'étage en retrait (u 2 à 8)
        self.murs(0, 0, l - 1, fw, 1, 3, &p); self.dalle(0, 0, l - 1, fw, 4, &p, p.sol); self.bx(1, 4, 1, 1, 4, fw - 1, "polished_stone");
        self.murs(2, 0, l - 1, fw, 5, 7, &p); self.dalle(2, 0, l - 1, fw, 8, &p, "polished_stone"); self.parapet(2, 0, l - 1, fw, 9, &p);
        // les cloisons du rez-de-chaussée : la cuisine (nord-ouest), la salle d'eau (nord-est)
        self.bx(1, 1, 4, 3, 3, 4, p.mur); self.air(2, 1, 4, 2, 2, 4); self.bx(5, 1, 1, 5, 3, 3, p.mur); self.bx(6, 1, 3, 7, 3, 3, p.mur); self.air(6, 1, 3, 6, 2, 3);
        // l'escalier intérieur, contre le mur est, qui monte vers le nord ; sa trémie, son garde-corps
        self.marches(7, 8, 1, 0, -1, 4, 1, "planks_stairs"); self.air(7, 4, 6, 7, 4, 8); for w in 6..=8 { self.r(6, 5, w, "balustrade_wood", 1); }
        // l'étage : la cloison du rangement (au nord), la porte de la terrasse dans le mur ouest
        self.bx(3, 5, 3, 7, 7, 3, p.mur); self.air(4, 5, 3, 4, 6, 3); self.porte(2, 5, 7, 3);
        // la façade : la porte sous l'arc entre deux pilastres, les marches, la fenêtre à volets, la fenêtre sous l'auvent,
        // la lanterne, les jardinières ; à l'étage deux fenêtres à volets
        self.porte(4, 1, fw, 0); self.r(4, 3, fw, "stone_arch", 0); for u in [3, 5] { self.n(u, 0, d - 1, p.taille); self.bx(u, 1, d - 1, u, 2, d - 1, "stone_pillar"); self.n(u, 3, d - 1, p.taille); } self.r(4, 3, d - 1, "stone_arch", 0); self.r(4, 0, d - 1, p.corniche_esc, 2);
        self.fenetre(1, 2, fw, 1, 0); self.r(2, 2, d - 1, p.volet, 0); self.r(0, 2, d - 1, p.volet, 0); self.fenetre(6, 2, fw, 1, 0); self.fenetre(7, 2, fw, 1, 0); for u in [6, 7] { self.r(u, 3, d - 1, p.auvent, 0); self.r(u, 1, d - 1, p.fleurs, 0); }
        self.r(2, 1, d - 1, p.fleurs, 0); self.r(1, 1, d - 1, p.fleurs, 0); self.r(2, 3, d - 1, "wall_lantern", 0);
        self.fenetre_volets(4, 5, fw, 2, &p); self.fenetre_volets(7, 5, fw, 2, &p); self.r(7, 4, d - 1, p.fleurs, 0); self.r(4, 4, d - 1, p.fleurs, 0); for u in [3, 5] { self.r(u, 4, d - 1, "flower_pot", 0); }
        if let Some(b) = p.banniere { for v in 5..=6 { self.r(2, v, d - 1, b, 0); } }
        // les autres faces : fenêtres au fond, sur les côtés
        for u in [2, 6] { self.fenetre(u, 2, 0, 1, 2); } for u in [4, 6] { self.fenetre(u, 6, 0, 1, 2); } self.fenetre(0, 2, 6, 1, 3); self.fenetre(l - 1, 2, 6, 1, 1); self.fenetre(l - 1, 6, 6, 1, 1); self.fenetre(2, 6, 5, 1, 3);
        // la terrasse ouest : la balustrade, la pergola (poteaux sur le bord, poutres, traverses), le banc, les pots ; les lianes
        for w in 0..=fw { self.r(0, 5, w, "balustrade_stone", 3); } for u in [1] { self.r(u, 5, fw, "balustrade_stone", 0); self.r(u, 5, 0, "balustrade_stone", 2); }
        for w in [5, fw] { self.bx(0, 5, w, 0, 7, w, "oak_post"); } self.bx(0, 8, 5, 0, 8, fw, "oak_beam_z"); for w in [5, 7, fw] { self.r(1, 8, w, "planks_slab_top", 0); } self.r(1, 5, 8, "bench", 1);
        for v in 6..=7 { self.r(0, v, 6, "vine", 3); } if var != Var::B { for (v, w) in [(7, 6), (7, 8)] { self.r(0, v, w, "wisteria_leaves", 0); } }
        for v in 1..=3 { self.r(l - 1, v, d - 1, "vine", 0); }
        // l'escalier extérieur, de la terrasse au toit-terrasse (vers le nord, le long du mur de l'étage), la brèche du parapet
        self.marches(1, 4, 5, 0, -1, 4, 1, p.corniche_esc); self.air(2, 9, 1, 2, 9, 1);
        // le toit-terrasse : les angles relevés, les pots, la table et ses chaises, le cristal d'Éther (raffinée)
        for (u, w) in [(2, 0), (l - 1, 0), (2, fw), (l - 1, fw)] { self.n(u, 9, w, p.taille); }
        self.r(5, 9, 5, "table", 0); self.r(4, 9, 5, "chair", 3); self.r(6, 9, 5, "chair", 1); for u in [3, 7] { self.r(u, 9, 8, "flower_pot", 0); } self.r(7, 9, 1, "potted_fern", 0);
        if var == Var::C { self.r(5, 9, 8, "crystal_blue_point_up_1", 0); }
        // le rez-de-chaussée : la cuisine (four, plans de travail, étagère), la table et ses chaises, le séjour (fauteuil,
        // tapis, bibliothèque), la salle d'eau (chaudron, seau) ; l'étage : la chambre (lit, armoire, coffre, commode), le rangement
        self.r(1, 1, 1, "furnace", 0); self.r(2, 1, 1, "table", 0); self.r(3, 1, 1, "table", 0); self.r(2, 3, 1, "wall_shelf", 0); self.r(3, 2, 1, "bread_basket", 0); self.r(1, 1, 3, "barrel", 0);
        self.r(3, 1, 6, "table", 0); self.r(3, 1, 5, "chair", 2); self.r(3, 1, 7, "chair", 0); self.r(2, 1, 6, "chair", 3); self.r(3, 2, 6, "candle", 0);
        self.r(5, 1, 8, "armchair", 2); for (u, w) in [(4, 6), (5, 6), (4, 7), (5, 7)] { self.r(u, 1, w, self.tapis(var), 0); } self.n(1, 1, 8, "bookshelf"); self.n(1, 2, 8, "bookshelf");
        self.r(7, 1, 1, "cauldron", 0); self.r(6, 1, 1, "bucket", 0);
        self.n(4, 5, 7, "bed"); self.n(4, 5, 8, "bed_foot"); self.r(3, 5, 8, "chest", 2); self.r(3, 5, 4, "wardrobe", 3); self.r(5, 5, 8, "dresser", 0); for (u, w) in [(4, 5), (5, 5), (4, 6), (5, 6)] { self.r(u, 5, w, self.tapis(var), 0); }
        for (u, w) in [(3, 1), (3, 2), (7, 1)] { self.r(u, 5, w, if w == 1 { "barrel" } else { "crate" }, 0); } self.n(7, 5, 2, "bookshelf"); self.r(6, 5, 1, "chest", 2);
        self.r(4, 3, 8, "wall_lantern", 2); self.r(5, 7, 4, "wall_lantern", 0);
    }

    /// B15 — Maison mitoyenne (7 × 13 × 12). Trois niveaux sur une parcelle étroite, les murs latéraux aveugles (mitoyens) :
    /// rez-de-chaussée (couches 1 à 3) entrée, séjour, cuisine ; 1er étage (5 à 7) chambre et salle d'eau ; 2e étage (9 à
    /// 11) la chambre au fond et, sur rue, la terrasse sous sa pergola (poutres en 12). Deux volées d'escalier contre le mur
    /// est. Planches 18426af1, 987b0b90, 7ca956b0, c4666177.
    fn b15(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (7, 13); let fw = d - 2; // façade w = 11, perron w = 12
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, p.sol); self.bx(1, 0, 1, 4, 0, 3, "terracotta_floor");
        // les deux premiers niveaux, leurs planchers ; le 2e étage : la chambre du fond (w 0 à 7) et la terrasse sur rue
        self.murs(0, 0, l - 1, fw, 1, 7, &p); self.dalle(0, 0, l - 1, fw, 4, &p, p.sol); self.dalle(0, 0, l - 1, fw, 8, &p, p.sol); self.bx(1, 8, 8, l - 2, 8, fw - 1, "polished_stone");
        self.murs(0, 0, l - 1, 7, 9, 11, &p); self.dalle(0, 0, l - 1, 7, 12, &p, "polished_stone");
        // les murs mitoyens montent d'une couche le long de la terrasse ; la balustrade sur rue
        for w in 8..=fw { self.n(0, 9, w, p.mur); self.n(l - 1, 9, w, p.mur); } for u in 1..l - 1 { self.r(u, 9, fw, "balustrade_stone", 0); }
        // la première volée : contre le mur est, vers le nord, du rez-de-chaussée au 1er étage ; la seconde, vers le sud
        self.marches(5, 8, 1, 0, -1, 4, 1, "planks_stairs"); self.air(5, 4, 6, 5, 4, 8); for w in 6..=8 { self.r(4, 5, w, "balustrade_wood", 3); }
        self.marches(5, 2, 5, 0, 1, 4, 1, "planks_stairs"); self.air(5, 8, 2, 5, 8, 4); for w in 2..=4 { self.r(4, 9, w, "balustrade_wood", 3); }
        // la salle d'eau du 1er étage (nord-ouest) ; la porte de la chambre du 2e étage sur la terrasse
        self.bx(1, 5, 4, 2, 7, 4, p.mur); self.bx(3, 5, 1, 3, 7, 3, p.mur); self.air(3, 5, 3, 3, 6, 3); self.porte(2, 9, 7, 0);
        // la façade : la porte sous l'arc, l'auvent, la lanterne, la fenêtre et sa jardinière ; au 1er étage la fenêtre à
        // volets et sa jardinière, le petit auvent de bois à droite ; au 2e étage, la porte-fenêtre de la terrasse
        self.porte(3, 1, fw, 0); self.r(3, 3, fw, "stone_arch", 0); self.r(3, 0, d - 1, p.corniche_esc, 2); for u in [2, 3, 4] { self.r(u, 4, d - 1, p.auvent, 0); }
        self.r(2, 2, d - 1, "wall_lantern", 0); self.fenetre(5, 2, fw, 1, 0); self.r(5, 1, d - 1, p.fleurs, 0); self.r(1, 1, d - 1, p.fleurs, 0);
        self.fenetre_volets(3, 5, fw, 2, &p); self.fenetre(5, 6, fw, 1, 0); self.r(5, 7, d - 1, "awning_red", 0); self.r(5, 5, d - 1, p.fleurs, 0);
        self.fenetre(4, 10, 7, 1, 0); if let Some(b) = p.banniere { for v in 5..=6 { self.r(1, v, d - 1, b, 0); } }
        // le fond : une fenêtre à chaque niveau ; les lianes sur l'angle ouest de la façade
        for v in [2, 6, 10] { self.fenetre(3, v, 0, 1, 2); } for v in 1..=7 { self.r(0, v, d - 1, "vine", 0); }
        // la terrasse : la pergola (poteaux aux angles sur rue, poutres en 12, traverses), le banc, la table, les pots
        for u in [1, 5] { self.bx(u, 9, fw, u, 11, fw, "oak_post"); self.bx(u, 12, 8, u, 12, fw, "oak_beam_z"); } for w in [9, fw] { self.bx(2, 12, w, 4, 12, w, "oak_beam_x"); } self.r(2, 9, fw, "balustrade_stone", 0);
        self.r(1, 9, 9, "bench", 1); self.r(4, 9, 9, "table", 0); self.r(5, 9, 9, "chair", 1); for u in [2, 4] { self.r(u, 9, 10, "flower_pot", 0); } self.r(5, 9, 8, "potted_fern", 0);
        if var == Var::C { self.r(3, 9, 8, "crystal_blue_point_up_1", 0); }
        // le rez-de-chaussée : la cuisine au fond (four, plans de travail, étagère, tonneau), la table et ses chaises, le
        // fauteuil, le tapis, la bibliothèque ; le 1er étage : la chambre, la salle d'eau ; le 2e étage : la chambre du fond
        self.r(1, 1, 1, "furnace", 0); self.r(2, 1, 1, "table", 0); self.r(3, 1, 1, "table", 0); self.r(2, 3, 1, "wall_shelf", 0); self.r(4, 1, 1, "barrel", 0);
        self.r(2, 1, 5, "table", 0); self.r(2, 1, 4, "chair", 2); self.r(2, 1, 6, "chair", 0); self.r(1, 1, 5, "chair", 3); self.r(2, 2, 5, "candle", 0);
        self.r(1, 1, 9, "armchair", 3); for w in 8..=9 { self.r(2, 1, w, self.tapis(var), 0); } self.n(1, 1, 7, "bookshelf"); self.n(1, 2, 7, "bookshelf");
        self.n(2, 5, 8, "bed"); self.n(2, 5, 9, "bed_foot"); self.r(1, 5, 10, "chest", 3); self.r(1, 5, 6, "wardrobe", 3); self.r(1, 5, 1, "cauldron", 0); self.r(2, 5, 1, "bucket", 0);
        self.n(2, 9, 1, "bed"); self.n(2, 9, 2, "bed_foot"); self.r(1, 9, 4, "dresser", 3); self.r(3, 9, 1, "chest", 2); self.n(1, 9, 6, "bookshelf"); self.r(3, 9, 5, self.tapis(var), 0);
        self.r(3, 3, 10, "wall_lantern", 2); self.r(2, 7, 10, "wall_lantern", 2); self.r(3, 11, 6, "wall_lantern", 2);
    }

    /// B16 — Maison avec terrasse (11 × 11 × 12). Le corps de logis (u 0 à 9) : rez-de-chaussée haut (couches 1 à 4)
    /// séjour, salle à manger et cuisine ; étage (6 à 9) deux chambres et la salle d'eau, le balcon de bois sur la façade ;
    /// le toit-terrasse (10, parapet 11) avec sa pergola 3 × 3 ; l'escalier extérieur de pierre, plein, qui longe le mur
    /// est du perron jusqu'au toit. Planches 95c1409d, 026e1dd0, c4666177.
    fn b16(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (11, 11); let fw = d - 2; let e = l - 2; // façade w = 9, perron w = 10 ; le mur est du logis u = 9
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, e - 1, 0, fw - 1, p.sol); self.bx(1, 0, 1, 3, 0, 4, "terracotta_floor");
        self.murs(0, 0, e, fw, 1, 9, &p); self.dalle(0, 0, e, fw, 5, &p, p.sol); self.dalle(0, 0, e, fw, 10, &p, "polished_stone"); self.parapet(0, 0, e, fw, 11, &p);
        for (u, w) in [(0, 0), (e, fw), (0, fw)] { self.n(u, 12, w, p.taille); }
        // l'escalier extérieur : onze marches le long du mur est, du perron (w = 10) au toit (w = 0), maçonnées par-dessous
        for k in 0..=10 { let w = 10 - k; if k > 0 { self.bx(l - 1, 0, w, l - 1, k - 1, w, p.mur); } self.r(l - 1, k, w, p.corniche_esc, 2); } self.air(e, 11, 0, e, 11, 0);
                // le rez-de-chaussée : la cuisine (nord-ouest), l'escalier intérieur contre le mur est (vers le nord), sa trémie
        self.bx(1, 1, 5, 3, 4, 5, p.mur); self.air(2, 1, 5, 2, 2, 5);
        self.marches(8, 8, 1, 0, -1, 5, 1, "planks_stairs"); self.air(8, 5, 5, 8, 5, 8); for w in 5..=8 { self.r(7, 6, w, "balustrade_wood", 3); }
        // l'étage : le couloir (w = 4) depuis le palier de l'escalier ; au nord la chambre 1 et la salle d'eau, au sud la chambre 2
        self.bx(1, 6, 3, 6, 9, 3, p.mur); self.air(2, 6, 3, 2, 7, 3); self.air(5, 6, 3, 5, 7, 3); self.bx(4, 6, 1, 4, 9, 2, p.mur); self.bx(1, 6, 5, 6, 9, 5, p.mur); self.air(3, 6, 5, 3, 7, 5);
        // la façade : la porte sous l'arc, les marches, la fenêtre à volets, la vitrine sous l'auvent, la lanterne, les jardinières
        self.porte(4, 1, fw, 0); self.r(4, 3, fw, "stone_arch", 0); self.n(4, 4, fw, p.taille); self.r(4, 0, d - 1, p.corniche_esc, 2);
        self.fenetre_volets(2, 2, fw, 2, &p); for u in [6, 7] { self.fenetre(u, 2, fw, 2, 0); self.r(u, 4, d - 1, p.auvent, 0); self.r(u, 1, d - 1, p.fleurs, 0); } self.r(5, 3, d - 1, "wall_lantern", 0); self.r(1, 1, d - 1, p.fleurs, 0); self.r(3, 1, d - 1, p.fleurs, 0);
        // le balcon de l'étage (ouest de la façade) : la dalle sur consoles, la balustrade de bois, la porte-fenêtre ; une
        // fenêtre à volets à l'est
        self.bx(1, 5, d - 1, 4, 5, d - 1, p.taille); for u in [1, 4] { self.r(u, 4, d - 1, "corbel", 0); } for u in 1..=4 { self.r(u, 6, d - 1, "balustrade_wood", 0); } self.porte(2, 6, fw, 0); self.fenetre(3, 7, fw, 1, 0); self.r(4, 7, d - 1 - 1 + 1, p.fleurs, 0);
        self.fenetre_volets(7, 7, fw, 2, &p);
        if let Some(b) = p.banniere { for v in 6..=7 { self.r(5, v, d - 1, b, 0); } }
        // les autres faces
        for u in [2, 6] { for v in [2, 7] { self.fenetre(u, v, 0, 2, 2); } } for w in [2, 7] { self.fenetre(0, 2, w, 2, 3); self.fenetre(0, 7, w, 2, 3); } self.fenetre(e, 7, 2, 2, 1); self.fenetre(e, 7, 7, 2, 1);
        for v in 1..=8 { self.r(0, v, d - 1, "vine", 0); } if var != Var::B { for (v, u) in [(9, 0), (8, 0), (9, 1)] { self.r(u, v, d - 1, "wisteria_leaves", 0); } }
        // le toit-terrasse : la pergola (quatre poteaux, deux poutres, une traverse), la table et les chaises dessous, le
        // banc, les jardinières, le cristal d'Éther (raffinée)
        for (u, w) in [(1, 5), (3, 5), (1, 7), (3, 7)] { self.n(u, 11, w, "oak_post"); } for u in [1, 3] { self.bx(u, 12, 5, u, 12, 7, "oak_beam_z"); } self.r(2, 12, 6, "planks_slab_top", 0);
        self.r(2, 11, 6, "table", 0); self.r(2, 11, 5, "chair", 2); self.r(2, 11, 7, "chair", 0); self.r(6, 11, 1, "bench", 0); for u in [5, 6, 7] { self.r(u, 11, 8, "flower_pot", 0); } self.r(1, 11, 1, "potted_fern", 0);
        if var == Var::C { self.r(7, 11, 5, "crystal_blue_point_up_1", 0); }
        // le rez-de-chaussée meublé ; l'étage meublé
        self.r(1, 1, 1, "furnace", 0); self.r(2, 1, 1, "table", 0); self.r(3, 1, 1, "table", 0); self.r(2, 3, 1, "wall_shelf", 0); self.r(1, 1, 3, "barrel", 0); self.r(3, 2, 1, "bread_basket", 0);
        self.r(5, 1, 3, "table", 0); self.r(6, 1, 3, "table", 0); self.r(5, 1, 2, "chair", 2); self.r(6, 1, 4, "chair", 0); self.r(4, 1, 3, "chair", 3); self.r(7, 1, 3, "chair", 1);
        self.r(1, 1, 7, "fireplace", 3); self.r(3, 1, 6, "armchair", 1); self.r(3, 1, 8, "armchair", 1); for w in 6..=8 { self.r(2, 1, w, self.tapis(var), 0); } self.n(7, 1, 1, "bookshelf"); self.n(7, 2, 1, "bookshelf");
        self.n(1, 6, 1, "bed"); self.n(1, 6, 2, "bed_foot"); self.r(3, 6, 1, "wardrobe", 0); self.r(3, 6, 2, "chest", 1);
        self.r(6, 6, 1, "cauldron", 0); self.r(5, 6, 1, "bucket", 0); self.r(8, 6, 1, "chest", 0);
        self.n(1, 6, 6, "bed"); self.n(1, 6, 7, "bed_foot"); self.r(4, 6, 8, "dresser", 2); self.r(1, 6, 8, "chest", 3); for (u, w) in [(3, 6), (4, 6), (3, 7), (4, 7)] { self.r(u, 6, w, self.tapis(var), 0); }
        self.r(5, 3, 8, "wall_lantern", 2); self.r(2, 8, 8, "wall_lantern", 2); self.r(6, 8, 2, "wall_lantern", 2); self.r(6, 8, 4, "wall_lantern", 2);
    }

    /// B17 — Maison commerçante (11 × 13 × 13). Rez-de-chaussée (couches 1 à 4) : la boutique sur rue (comptoir, étagères,
    /// vitrine sous l'auvent rayé) et la réserve au fond ; 1er étage (6 à 8) : la chambre au nord, le salon sur rue ; 2e
    /// étage (10 à 12) : la chambre du fond et, sur rue, la terrasse sous sa pergola (poutres en 13). Relief : cordons à
    /// chaque plancher, chaînes d'angle, appuis de fenêtre. Planches 9c8fcb0c, 39b7bcff, c4666177.
    fn b17(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (11, 13); let fw = d - 2; let pr = d - 1; // façade w = 11, perron w = 12
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "polished_stone"); self.bx(1, 0, 1, l - 2, 0, 4, p.sol);
        self.murs(0, 0, l - 1, fw, 1, 8, &p); self.dalle(0, 0, l - 1, fw, 5, &p, p.sol); self.dalle(0, 0, l - 1, fw, 9, &p, p.sol); self.bx(1, 9, 8, l - 2, 9, fw - 1, "polished_stone");
        self.murs(0, 0, l - 1, 7, 10, 12, &p); self.dalle(0, 0, l - 1, 7, 13, &p, "polished_stone");
        for w in 8..=fw { self.n(0, 10, w, p.mur); self.n(l - 1, 10, w, p.mur); } for u in 1..l - 1 { self.r(u, 10, fw, "balustrade_stone", 0); }
        // le rez-de-chaussée : la cloison de la réserve (w = 5), l'escalier contre le mur est (vers le nord), sa trémie
        self.bx(1, 1, 5, 8, 4, 5, p.mur); self.air(4, 1, 5, 4, 2, 5);
        self.marches(9, 9, 1, 0, -1, 5, 1, "planks_stairs"); self.air(9, 5, 6, 9, 5, 8); for w in 6..=8 { self.r(8, 6, w, "balustrade_wood", 1); } self.r(9, 6, 9, "balustrade_wood", 0);
        // le 1er étage : la cloison (w = 5, porte en u = 6), la seconde volée contre le mur ouest (vers le sud), sa trémie
        self.bx(2, 6, 5, 8, 8, 5, p.mur); self.air(6, 6, 5, 6, 7, 5);
        self.marches(1, 3, 6, 0, 1, 4, 1, "planks_stairs"); self.air(1, 9, 3, 1, 9, 5); for w in 3..=5 { self.r(2, 10, w, "balustrade_wood", 1); }
        // la façade : la porte sous l'arc, la marche, la vitrine, la fenêtre de gauche, l'auvent rayé sur toute la boutique,
        // l'enseigne, les lanternes, l'étal ; au 1er étage deux fenêtres à volets ; au 2e la porte-fenêtre de la terrasse
        self.cordon(0, l - 1, 5, pr, p.fin); self.cordon(0, l - 1, 9, pr, p.fin); self.chaines(0, l - 1, 1, 10, pr, p.fin);
        self.porte(5, 1, fw, 0); self.r(5, 3, fw, "stone_arch", 0); self.r(5, 0, pr, p.corniche_esc, 2);
        for u in 6..=8 { self.fenetre(u, 2, fw, 2, 0); } for u in 2..=3 { self.fenetre(u, 2, fw, 2, 0); self.r(u, 1, pr, p.fleurs, 0); }
        for u in 2..=8 { self.r(u, 4, pr, p.auvent, 0); } self.r(1, 3, pr, "hanging_sign", 0); self.r(4, 2, pr, "wall_lantern", 0); self.r(9, 2, pr, "wall_lantern", 0);
        self.r(7, 1, pr, "table", 0); self.r(7, 2, pr, "bread_basket", 0); self.r(8, 1, pr, "crate", 0); self.r(6, 1, pr, "barrel", 0);
        for u in [2, 8] { self.fenetre_volets(u, 6, fw, 2, &p); self.r(u, 5, pr, p.fleurs, 0); } if let Some(b) = p.banniere { for v in 6..=7 { self.r(5, v, pr, b, 0); } } else { self.fenetre(5, 7, fw, 1, 0); self.appui(5, 7, pr, p.fin); }
        self.porte(5, 10, 7, 0); self.fenetre(8, 11, 7, 1, 0);
        // les autres faces : le fond et les côtés, une fenêtre par niveau ; la vigne sur l'angle ouest
        for u in [3, 7] { for v in [2, 7] { self.fenetre(u, v, 0, 1, 2); } self.fenetre(u, 11, 0, 1, 2); } for w in [3, 8] { self.fenetre(0, 7, w, 1, 3); self.fenetre(l - 1, 7, w, 1, 1); } self.fenetre(0, 2, 3, 1, 3); self.fenetre(l - 1, 11, 3, 1, 1);
        // la terrasse : la pergola (deux poutres sur poteaux, trois chevrons accrochés au toit de la chambre, la poutre de rive),
        // le banc, la table et ses chaises, les pots ; le cristal d'Éther (raffinée)
        for u in [1, 9] { self.bx(u, 10, fw, u, 12, fw, "oak_post"); self.bx(u, 13, 8, u, 13, fw, "oak_beam_z"); } self.bx(2, 13, fw, 8, 13, fw, "oak_beam_x"); for u in [3, 5, 7] { self.bx(u, 13, 8, u, 13, 10, "oak_beam_z"); }
        self.r(2, 10, 8, "bench", 0); self.r(7, 10, 9, "table", 0); self.r(6, 10, 9, "chair", 3); self.r(8, 10, 9, "chair", 1); for u in [3, 9] { self.r(u, 10, 10, "flower_pot", 0); } self.r(1, 10, 9, "potted_fern", 0);
        for v in 11..=12 { self.r(1, v, 10, "vine", 0); } if var == Var::C { self.r(4, 10, 10, "crystal_blue_point_up_1", 0); }
        // la boutique : le comptoir en L, le tabouret, les étagères murales, les marchandises ; la réserve : tonneaux, caisses,
        // coffres ; le 1er étage : la chambre (lit, armoire, coffre), le salon (table, fauteuils, bibliothèque, tapis) ; le
        // 2e étage : la chambre du fond
        for u in 2..=4 { self.r(u, 1, 7, "table", 0); } self.r(4, 1, 8, "table", 0); self.r(3, 1, 6, "stool", 0); self.r(2, 2, 7, "bread_basket", 0); self.r(4, 2, 8, "candle", 0);
        for w in 7..=9 { self.r(1, 2, w, "wall_shelf", 3); self.r(1, 1, w, if w == 8 { "barrel" } else { "crate" }, 0); } self.r(7, 1, 6, "chest", 2); self.r(6, 1, 10, "barrel", 0);
        for (u, w) in [(1, 1), (2, 1), (1, 2)] { self.r(u, 1, w, "barrel", 0); } for (u, w) in [(6, 1), (7, 1), (8, 1), (8, 2)] { self.r(u, 1, w, "crate", 0); } self.r(1, 1, 4, "chest", 3);
        self.n(4, 6, 1, "bed"); self.n(4, 6, 2, "bed_foot"); self.r(7, 6, 1, "wardrobe", 0); self.r(5, 6, 1, "chest", 0); self.r(3, 6, 4, self.tapis(var), 0);
        self.r(4, 6, 8, "table", 0); self.r(4, 6, 7, "chair", 2); self.r(4, 6, 9, "chair", 0); self.r(2, 6, 9, "armchair", 3); self.n(1, 6, 10, "bookshelf"); self.n(1, 7, 10, "bookshelf"); for u in 5..=6 { for w in 7..=9 { self.r(u, 6, w, self.tapis(var), 0); } }
        self.n(4, 10, 1, "bed"); self.n(4, 10, 2, "bed_foot"); self.r(6, 10, 1, "wardrobe", 0); self.r(8, 10, 1, "dresser", 0); self.r(3, 10, 1, "chest", 0); self.r(6, 10, 4, self.tapis(var), 0);
        self.r(7, 3, 10, "wall_lantern", 2); self.r(3, 8, 10, "wall_lantern", 2); self.r(7, 12, 6, "wall_lantern", 2);
    }

    /// B18 — Maison à cour intérieure (15 × 15 × 12). Les pièces font le tour d'une cour de 5 × 5 plantée d'un arbre : au
    /// rez-de-chaussée (couches 1 à 4) le vestibule, le salon et la cuisine (ouest), la salle à manger, la réserve et
    /// l'escalier de deux de large (est) ; la cour est bordée d'une colonnade à arcs ; à l'étage (6 à 9) trois chambres et
    /// le bureau ; le toit-terrasse (10, parapets 11) porte deux pergolas, on y monte à l'échelle. Planches 3a3aa378, a3cf2096.
    fn b18(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (15, 15); let fw = d - 2; let pr = d - 1; // façade w = 13, perron w = 14
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, p.sol); self.bx(5, 0, 4, 9, 0, 8, "grass"); self.bx(4, 0, 3, 10, 0, 3, "polished_stone"); self.bx(4, 0, 9, 10, 0, 9, "polished_stone"); self.bx(4, 0, 3, 4, 0, 9, "polished_stone"); self.bx(10, 0, 3, 10, 0, 9, "polished_stone");
        self.murs(0, 0, l - 1, fw, 1, 9, &p); self.dalle(0, 0, l - 1, fw, 5, &p, p.sol); self.dalle(0, 0, l - 1, fw, 10, &p, "polished_stone"); self.air(5, 5, 4, 9, 5, 8); self.air(5, 10, 4, 9, 10, 8);
        // la cour : la colonnade du rez-de-chaussée (piles de pierre de taille, arcs), les murs de l'étage percés de fenêtres
        for k in 0..=6 { let (a, b) = (4 + k, 3 + k); for (u, w, f) in [(a, 3, 0u8), (a, 9, 0), (4, b, 1), (10, b, 1)] {
            if k % 2 == 0 { self.bx(u, 1, w, u, 4, w, p.taille); } else { self.air(u, 1, w, u, 2, w); self.r(u, 3, w, "stone_arch", f); self.n(u, 4, w, p.mur); }
            self.bx(u, 6, w, u, 9, w, p.mur); if k % 2 == 1 { self.fenetre(u, 7, w, 2, f); } } }
        // l'arbre de la cour, les pots, le banc
        self.bx(7, 1, 6, 7, 5, 6, "oak_log"); self.bx(6, 5, 5, 8, 7, 7, "oak_leaves"); self.n(7, 5, 6, "oak_log"); self.n(7, 8, 6, "oak_leaves"); for (u, w) in [(5, 4), (9, 4), (5, 8), (9, 8)] { self.r(u, 1, w, "flower_pot", 0); } self.r(6, 1, 8, "bench", 0);
        // les cloisons du rez-de-chaussée
        for u in [4, 10] { self.bx(u, 1, 10, u, 4, 12, p.mur); self.air(u, 1, 11, u, 2, 11); } self.bx(1, 1, 7, 3, 4, 7, p.mur); self.air(2, 1, 7, 2, 2, 7); self.bx(11, 1, 6, 13, 4, 6, p.mur); self.air(12, 1, 6, 12, 2, 6);
        // l'escalier (deux de large) contre le mur est, vers le nord ; sa trémie et son garde-corps ; l'échelle du toit
        self.marches(12, 12, 1, 0, -1, 5, 2, "planks_stairs"); self.air(12, 5, 9, 13, 5, 11); for w in 9..=10 { self.r(11, 6, w, "balustrade_wood", 1); }
        for v in 6..=10 { self.r(13, v, 12, "ladder", 1); }
        // les cloisons de l'étage : ouest (w = 7), est (w = 5), le bureau au sud (u = 4 et 10)
        self.bx(1, 6, 7, 3, 9, 7, p.mur); self.air(2, 6, 7, 2, 7, 7); self.bx(11, 6, 5, 13, 9, 5, p.mur); self.air(12, 6, 5, 12, 7, 5);
        for u in [4, 10] { self.bx(u, 6, 10, u, 9, 12, p.mur); self.air(u, 6, 11, u, 7, 11); }
        // la façade : le portique d'entrée (pilastres, arc, marche), les lanternes, les fenêtres à volets, le balcon de l'étage ;
        // le relief : le cordon du plancher, les chaînes d'angle, les appuis
        self.cordon(0, l - 1, 5, pr, p.fin); self.chaines(0, l - 1, 1, 10, pr, p.fin);
        self.porte(7, 1, fw, 0); self.r(7, 3, fw, "stone_arch", 0); self.r(7, 0, pr, p.corniche_esc, 2);
        for u in [6, 8] { self.n(u, 0, pr, p.taille); self.bx(u, 1, pr, u, 2, pr, "stone_pillar"); self.n(u, 3, pr, p.taille); } self.r(7, 3, pr, "stone_arch", 0); self.r(7, 4, pr, &format!("{}_slab", p.mur), 0);
        for u in [5, 9] { self.r(u, 2, pr, "wall_lantern", 0); }
        for u in [2, 12] { self.fenetre_volets(u, 2, fw, 2, &p); self.r(u, 1, pr, p.fleurs, 0); self.fenetre_volets(u, 6, fw, 2, &p); self.appui(u, 6, pr, p.fin); }
        for u in [4, 10] { self.fenetre(u, 6, fw, 2, 0); self.appui(u, 6, pr, p.fin); }
        for u in 6..=8 { self.n(u, 5, pr, &format!("{}_slab_top", p.mur)); self.r(u, 6, pr, "balustrade_wood", 0); } self.porte(7, 6, fw, 0);
        if let Some(b) = p.banniere { for v in 7..=8 { self.r(6, v, pr, b, 0); self.r(8, v, pr, b, 0); } }
        for u in [3, 11] { self.r(u, 1, pr, "bench", 0); }
        // les autres faces : fenêtres au fond et sur les côtés, aux deux niveaux ; la glycine et la vigne
        for u in [2, 7, 12] { for v in [2, 7] { self.fenetre(u, v, 0, 2, 2); } } for w in [2, 6, 11] { for v in [2, 7] { self.fenetre(0, v, w, 2, 3); self.fenetre(l - 1, v, w, 2, 1); } }
        if var != Var::B { for u in [1, 13] { for v in 8..=9 { self.r(u, v, pr, "wisteria_leaves", 0); } } }
        // le toit-terrasse : les parapets (dehors et autour de la cour) en créneaux, deux pergolas avec leur table, les pots
        self.parapet(0, 0, l - 1, fw, 11, &p); self.parapet(4, 3, 10, 9, 11, &p); self.creneaux(0, 0, l - 1, fw, 11, p.mur); self.creneaux(4, 3, 10, 9, 11, p.mur);
        for u0 in [1, 11] { for (u, w) in [(u0, 1), (u0 + 2, 1), (u0, 3), (u0 + 2, 3)] { self.n(u, 11, w, "oak_post"); } for u in [u0, u0 + 2] { self.bx(u, 12, 1, u, 12, 3, "oak_beam_z"); } self.r(u0 + 1, 12, 2, "planks_slab_top", 0);
            self.r(u0 + 1, 11, 2, "table", 0); self.r(u0 + 1, 11, 1, "chair", 2); self.r(u0 + 1, 11, 3, "chair", 0); }
        for (u, w) in [(2, 8), (12, 8), (7, 12), (2, 12)] { self.r(u, 11, w, "flower_pot", 0); } if var == Var::C { self.r(7, 11, 11, "crystal_blue_point_up_1", 0); }
        // le rez-de-chaussée meublé : le salon (sud-ouest), la cuisine (nord-ouest), la salle à manger (nord-est), la réserve,
        // le vestibule ; l'étage : la chambre principale, les chambres 2 et 3, le bureau-bibliothèque
        self.r(1, 1, 10, "fireplace", 3); self.r(3, 1, 9, "armchair", 1); self.r(3, 1, 11, "armchair", 1); for w in 9..=11 { self.r(2, 1, w, self.tapis(var), 0); } self.n(1, 1, 12, "bookshelf"); self.n(1, 2, 12, "bookshelf");
        self.r(1, 1, 1, "furnace", 0); self.r(2, 1, 1, "table", 0); self.r(3, 1, 1, "table", 0); self.r(2, 3, 1, "wall_shelf", 0); self.r(1, 1, 3, "barrel", 0); self.r(3, 2, 1, "bread_basket", 0);
        for u in 11..=12 { self.r(u, 1, 3, "table", 0); } self.r(11, 1, 2, "chair", 2); self.r(12, 1, 2, "chair", 2); self.r(11, 1, 4, "chair", 0); self.r(12, 1, 4, "chair", 0); self.r(13, 1, 3, "chair", 1); self.r(11, 2, 3, "candle", 0); self.r(13, 1, 1, "cupboard", 0);
        self.r(11, 1, 8, "barrel", 0); self.r(11, 1, 9, "crate", 0); self.r(6, 1, 12, "bench", 3); self.r(8, 1, 10, "potted_fern", 0);
        self.n(1, 6, 10, "bed"); self.n(1, 6, 11, "bed_foot"); self.r(3, 6, 12, "wardrobe", 0); self.r(1, 6, 8, "chest", 3); self.r(3, 6, 9, self.tapis(var), 0);
        self.n(1, 6, 1, "bed"); self.n(1, 6, 2, "bed_foot"); self.r(3, 6, 1, "wardrobe", 0); self.r(3, 6, 5, "chest", 1);
        self.n(13, 6, 1, "bed"); self.n(13, 6, 2, "bed_foot"); self.r(11, 6, 1, "wardrobe", 0); self.r(11, 6, 4, "chest", 3);
        for u in 5..=9 { if u != 7 { self.n(u, 6, 12, "bookshelf"); self.n(u, 7, 12, "bookshelf"); } } self.r(6, 6, 11, "writing_desk", 2); self.r(8, 6, 11, "armchair", 2);
        for (u, w) in [(2, 12), (2, 1), (12, 1), (7, 12)] { self.r(u, 8, w, "wall_lantern", if w == 1 { 0 } else { 2 }); } self.r(2, 3, 12, "wall_lantern", 2); self.r(12, 3, 1, "wall_lantern", 0);
    }

    /// B19 — Immeuble collectif (17 × 15 × 23). Le rez-de-chaussée de pierre grise (couches 1 à 4) : le hall et sa cage
    /// d'escalier, une boutique et un café ; quatre étages d'habitation (6 à 8, 10 à 12, 14 à 16, 18 à 20), deux logements
    /// par étage avec leur balcon de bois ; la corniche (21) et le comble à la Mansart en ardoise bleue (22, 23) avec ses
    /// lucarnes et ses cheminées. Trois travées : pilastres, cordons à chaque plancher, chaînes d'angle. Planche a4a81ba0.
    fn b19(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (17, 15); let fw = d - 2; let pr = d - 1; // façade w = 13, perron w = 14
        let socle = if var == Var::C { "polished_stone" } else { "stone_bricks" };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "polished_stone");
        self.murs_m(0, 0, l - 1, fw, 1, 4, socle, p.taille); self.murs(0, 0, l - 1, fw, 6, 20, &p);
        for k in 0..5 { self.dalle(0, 0, l - 1, fw, 5 + 4 * k, &p, p.sol); }
        // la cage d'escalier (travée du milieu, au nord) : quatre volées, alternativement vers l'est (w = 1) et vers l'ouest
        // (w = 2), et leurs trémies
        self.marches(6, 1, 1, 1, 0, 5, 1, "planks_stairs"); self.air(6, 5, 1, 9, 5, 1);
        self.marches(10, 2, 6, -1, 0, 4, 1, "planks_stairs"); self.air(8, 9, 2, 10, 9, 2); for k in 1..=3 { self.bx(10 - k, 6, 2, 10 - k, 5 + k, 2, "planks"); }
        self.marches(6, 1, 10, 1, 0, 4, 1, "planks_stairs"); self.air(6, 13, 1, 8, 13, 1);
        self.marches(10, 2, 14, -1, 0, 4, 1, "planks_stairs"); self.air(8, 17, 2, 10, 17, 2); for k in 1..=3 { self.bx(10 - k, 14, 2, 10 - k, 13 + k, 2, "planks"); }
        // chaque niveau : les cloisons des logements (u = 5 et 11, portes en w = 8), le mobilier ; au rez-de-chaussée, la
        // boutique (est) et le café (ouest)
        for s in [1, 6, 10, 14, 18] { let h = if s == 1 { 3 } else { 2 };
            for u in [5, 11] { self.bx(u, s, 1, u, s + h, 12, p.mur); self.air(u, s, 8, u, s + 1, 8); }
            self.r(6, s + 1, 12, "wall_lantern", 2);
            if s == 1 { for w in [5, 9] { self.r(2, 1, w, "table", 0); self.r(1, 1, w, "chair", 3); self.r(3, 1, w, "chair", 1); self.r(2, 2, w, "candle", 0); } self.r(4, 1, 1, "barrel", 0); self.r(1, 1, 1, "cupboard", 0);
                for w in 2..=10 { self.r(15, 2, w, "wall_shelf", 1); } for w in [3, 4, 5] { self.r(13, 1, w, "table", 0); } self.r(14, 1, 4, "stool", 0); self.r(13, 2, 4, "bread_basket", 0); self.r(15, 1, 11, "crate", 0); self.r(15, 1, 12, "barrel", 0);
                self.r(7, 1, 10, "bench", 3); self.r(9, 1, 11, "potted_fern", 0); continue; }
            for (a, sg) in [(1, 1), (15, -1)] { let x = |k: i32| a + sg * k;
                self.n(x(0), s, 1, "bed"); self.n(x(0), s, 2, "bed_foot"); self.r(x(1), s, 1, "chest", 0); self.r(x(3), s, 1, "wardrobe", 0);
                self.r(x(1), s, 6, "table", 0); self.r(x(1), s, 5, "chair", 2); self.r(x(1), s, 7, "chair", 0); self.r(x(0), s, 10, "furnace", if sg > 0 { 3 } else { 1 }); self.r(x(0), s, 11, "barrel", 0); self.r(x(3), s, 10, "armchair", if sg > 0 { 1 } else { 3 }); self.r(x(2), s, 3, self.tapis(var), 0);
                self.r(x(2), s + 2, 12, "wall_lantern", 2); } }
        // la façade : la porte du hall sous son portique (pilastres, arc, marche) et le balcon de pierre au-dessus ; les
        // baies cintrées du rez-de-chaussée et leurs jardinières ; à chaque étage, les balcons de bois des travées de côté
        // (porte-fenêtre, fenêtre, lanterne) et la grande fenêtre fleurie de la travée du milieu
        for v in [5, 9, 13, 17] { self.cordon(0, l - 1, v, pr, p.fin); } self.chaines(0, l - 1, 1, 19, pr, p.fin); for u in [5, 11] { self.pilastre(u, 6, 19, pr, p.fin); } self.corniche(0, l - 1, 20, pr, p.fin);
        self.porte(8, 1, fw, 0); self.r(8, 3, fw, "stone_arch", 0); self.r(8, 0, pr, p.corniche_esc, 2); for u in [7, 9] { self.n(u, 0, pr, p.taille); self.bx(u, 1, pr, u, 2, pr, "stone_pillar"); self.n(u, 3, pr, p.taille); } self.r(8, 3, pr, "stone_arch", 0); self.n(8, 4, pr, p.taille);
        for u in [6, 10] { self.r(u, 2, pr, "wall_lantern", 0); }
        for u in [2, 3, 13, 14] { self.fenetre(u, 2, fw, 1, 0); self.r(u, 3, fw, "window_arched", 0); self.r(u, 1, pr, p.fleurs, 0); } for u in [1, 15] { self.r(u, 1, pr, "potted_fern", 0); }
        for u in 7..=9 { self.n(u, 5, pr, p.taille); self.r(u, 6, pr, "balustrade_stone", 0); }
        for s in [6, 10, 14, 18] {
            for (u0, door, win) in [(1, 2, 4), (12, 14, 12)] { for u in u0..u0 + 4 { self.n(u, s - 1, pr, "planks_slab_top"); self.r(u, s, pr, "balustrade_wood", 0); } self.porte(door, s, fw, 0); self.fenetre(win, s, fw, 2, 0); self.r(door + if door < 8 { 1 } else { -1 }, s + 2, pr, "wall_lantern", 0); }
            for u in 7..=9 { self.fenetre(u, s, fw, 2, 0); if s > 6 { self.r(u, s - 1, pr, p.fleurs, 0); } } }
        if let Some(b) = p.banniere { for v in 6..=7 { self.r(6, v, pr, b, 0); self.r(10, v, pr, b, 0); } }
        // les autres faces : le fond et les côtés percés à chaque étage
        for s in [2, 6, 10, 14, 18] { for u in [2, 8, 14] { self.fenetre(u, s, 0, 2, 2); } for w in [4, 9] { self.fenetre(0, s, w, 2, 3); self.fenetre(l - 1, s, w, 2, 1); } }
        // la corniche et le comble à la Mansart : deux rangs de pentes d'ardoise bleue et leurs arêtiers, le dessus plat
        let (pente, arete) = ("roof_tiles_blue_slope", "roof_tiles_blue_corner");
        for (v, k) in [(22, 0), (23, 1)] { let (u0, w0, u1, w1) = (k, k, l - 1 - k, fw - k);
            for u in u0 + 1..u1 { self.r(u, v, w0, pente, 0); self.r(u, v, w1, pente, 2); } for w in w0 + 1..w1 { self.r(u0, v, w, pente, 1); self.r(u1, v, w, pente, 3); }
            self.r(u0, v, w0, arete, 0); self.r(u1, v, w0, arete, 3); self.r(u1, v, w1, arete, 2); self.r(u0, v, w1, arete, 1); }
        self.bx(1, 22, 1, l - 2, 22, fw - 1, "roof_tiles_blue"); self.bx(2, 23, 2, l - 3, 23, fw - 2, "roof_tiles_blue");
        // les lucarnes de la façade (une fenêtre, un petit faîtage) ; les deux souches de cheminée
        for u in [3, 8, 13] { self.r(u, 22, fw, "window", 0); self.r(u, 23, fw, "roof_tiles_blue_ridge", 1); self.n(u, 23, fw - 1, "roof_tiles_blue"); if u == 8 { self.r(u, 21, pr, p.fleurs, 0); } }
        for u0 in [3, 12] { self.bx(u0, 22, 2, u0 + 1, 22, 3, "clay_bricks"); for u in [u0, u0 + 1] { self.n(u, 23, 2, "chimney_pot"); self.n(u, 23, 3, "clay_bricks"); } }
    }

    /// B20 — Maison de falaise (11 × 9 × 14). Une maison blanche nichée dans un éperon de roche : le rez-de-chaussée
    /// (couches 1 à 4) adossé à la falaise, la pièce de vie ; l'étage (6 à 8) en retrait, la chambre, sous un toit de
    /// tuiles à deux pans ; devant l'étage, le balcon de bois en surplomb sous sa pergola, au-dessus de la porte et de son
    /// auvent de tuiles. La roche monte jusqu'à 14 dans l'angle nord-ouest. Planche fc86e31a.
    fn b20(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (11, 9); let fw = d - 2; let pr = d - 1; // façade w = 7, perron w = 8
        // l'éperon : la roche (pierre et moellons mêlés) sur l'ouest, le fond et l'est, en gradins ; de l'herbe sur les replats
        let fond = [14, 14, 13, 13, 12, 12, 12, 11, 11, 10, 9];
        for u in 0..l { for w in 0..d {
            let h = if w == 0 { fond[u as usize] } else if u <= 1 { 13 - w - u } else if u == l - 1 { (9 - w).max(1) } else if w == pr && u >= 8 { 1 } else if w == pr && u == 2 { 0 } else { -1 };
            for v in 0..=h { let roc = if crate::noise::hash_float(u, v, w, 77) < 0.35 { "fieldstone" } else { "stone" }; self.n(u, v, w, roc); }
            if h >= 0 && crate::noise::hash_float(u, h, w, 78) < 0.55 { self.n(u, h, w, "grass"); } } }
        // le rez-de-chaussée : soubassement, sol, murs blancs (le fond contre la roche), plafond qui porte l'étage et le balcon
        self.bx(2, 0, 1, l - 2, 0, fw, "ashlar"); self.bx(3, 0, 2, l - 3, 0, fw - 1, p.sol); self.murs(2, 1, l - 2, fw, 1, 4, &p); self.dalle(2, 1, l - 2, fw, 5, &p, p.sol);
        // l'étage en retrait (u 4 à 9, w 1 à 5), l'escalier intérieur contre le mur est (vers le nord), sa trémie
        self.murs(4, 1, l - 2, 5, 6, 8, &p); self.marches(8, 6, 1, 0, -1, 5, 1, "planks_stairs"); self.air(8, 5, 3, 8, 5, 5); for w in 3..=4 { self.r(7, 6, w, "balustrade_wood", 1); }
        // le toit de tuiles à deux pans (faîte d'est en ouest), ses pignons enduits, la souche de cheminée
        let (pente, toit) = ("roof_tiles_slope", "roof_tiles");
        for u in 3..=l - 1 { for (v, wn, ws) in [(9, 0, 6), (10, 1, 5), (11, 2, 4)] { self.r(u, v, wn, pente, 0); self.r(u, v, ws, pente, 2); } self.n(u, 12, 3, toit); self.r(u, 11, 3, toit, 0); }
        for u in [4, l - 2] { self.bx(u, 9, 1, u, 9, 5, "plaster"); self.bx(u, 10, 2, u, 10, 4, "plaster"); }
        self.bx(8, 9, 2, 8, 12, 2, "clay_bricks"); self.n(8, 13, 2, "chimney_pot");
        // le balcon : sur le toit du rez-de-chaussée, en surplomb d'un rang sur des consoles, la balustrade de bois, la porte
        // de la chambre ; la pergola à l'ouest (poteaux, poutres, chevrons)
        self.bx(2, 5, pr, l - 2, 5, pr, "planks"); for u in [2, 5, 9] { self.r(u, 4, pr, "corbel", 0); } for u in 2..=l - 2 { self.r(u, 6, pr, "balustrade_wood", 0); } for w in [6, 7] { self.r(l - 2, 6, w, "balustrade_wood", 1); }
        self.porte(6, 6, 5, 0); self.fenetre_volets(8, 6, 5, 2, &p);
        for u in [2, 5] { self.bx(u, 6, pr, u, 8, pr, "oak_post"); self.bx(u, 9, 7, u, 9, pr, "oak_beam_z"); } self.n(2, 9, 6, "oak_beam_z"); self.bx(3, 9, pr, 4, 9, pr, "oak_beam_x"); self.r(3, 9, 7, "planks_slab_top", 0); self.r(4, 9, 7, "planks_slab_top", 0);
        self.r(3, 6, 6, "bench", 0); self.r(2, 6, 3, "table", 0); self.r(3, 6, 3, "chair", 1); self.r(2, 6, 1, "flower_pot", 0);
        // la façade : la porte, sa marche, l'auvent de tuiles sur consoles, les lanternes, deux fenêtres et leurs jardinières ;
        // le relief : la corniche sous le balcon, les appuis
        self.porte(5, 1, fw, 0); self.r(5, 0, pr, p.corniche_esc, 2); for u in 4..=6 { self.r(u, 3, pr, "roof_tiles_slope", 2); } for u in [4, 6] { self.r(u, 2, pr, "wall_lantern", 0); }
        for u in [3, 8] { self.fenetre(u, 2, fw, 1, 0); self.r(u, 1, pr, p.fleurs, 0); } self.corniche(3, 3, 4, pr, p.fin); self.corniche(7, 8, 4, pr, p.fin);
        if let Some(b) = p.banniere { self.r(7, 3, pr, b, 0); }
        // la vigne qui tombe de la roche, les touffes
        for v in 8..=10 { self.r(2, v, 2, "vine", 3); } for v in 7..=9 { self.r(3, v, 1, "vine", 0); }
        // la pièce de vie : la table au milieu, les chaises, le four, l'étagère, le tonneau, la bibliothèque ; la chambre de
        // l'étage : le lit, le coffre, l'armoire
        self.r(5, 1, 4, "table", 0); self.r(4, 1, 4, "chair", 3); self.r(6, 1, 4, "chair", 1); self.r(5, 1, 3, "chair", 2); self.r(5, 2, 4, "candle", 0);
        self.r(3, 1, 2, "furnace", 0); self.r(4, 1, 2, "table", 0); self.r(4, 3, 2, "wall_shelf", 0); self.r(3, 1, 6, "barrel", 0); self.n(6, 1, 2, "bookshelf"); self.r(6, 1, 6, "armchair", 2);
        self.n(5, 6, 2, "bed"); self.n(5, 6, 3, "bed_foot"); self.r(6, 6, 2, "chest", 0); self.r(5, 6, 4, "dresser", 3);
        self.r(4, 3, 6, "wall_lantern", 2); self.r(6, 8, 4, "wall_lantern", 2);
    }

    /// B21 — Maison d'artisan (13 × 11 × 12). Le rez-de-chaussée (couches 1 à 4) : à l'ouest l'entrée et la pièce de vie,
    /// à l'est l'atelier ouvert sur la rue sous son auvent (forge, enclume, établi) et l'escalier ; l'étage à pans de bois
    /// (6 à 8) : la chambre, la bibliothèque, le balcon couvert sur la façade ; le toit de tuiles à deux pans (9 à 12) et
    /// ses deux souches. Variantes de la planche : traditionnelle (A), urbaine (B, enduit clair), rurale (C, pierre brute
    /// et tuiles moussues). Planche a86213cb.
    fn b21(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (13, 11); let fw = d - 2; let pr = d - 1; // façade w = 9, perron w = 10
        let (rdc, haut, toit, bois) = match var { Var::A => ("limestone_masonry", "plaster", "roof_tiles", "planks"), Var::B => ("plaster", "plaster", "roof_tiles", "planks_dark"), Var::C => ("rubble_wall", "plaster", "mossy_roof_tiles", "planks") };
        let pente = format!("{toit}_slope");
        // (planche : le bois blond des pans, la pierre claire aux angles et aux cheminées, l'auvent rayé d'orangé de la variante A)
        let souche = match var { Var::A => "limestone_masonry", Var::B => "stone_bricks", Var::C => "rubble_wall" }; let auvent = match var { Var::A => "awning_red", Var::B => "awning_blue", Var::C => "awning_green" };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, 5, 0, fw - 1, p.sol); self.bx(7, 0, 1, l - 2, 0, fw, "polished_stone");
        self.murs_m(0, 0, l - 1, fw, 1, 4, rdc, bois); self.dalle(0, 0, l - 1, fw, 5, &p, p.sol); self.bx(0, 5, 0, l - 1, 5, 0, bois); self.bx(0, 5, fw, l - 1, 5, fw, bois);
        // l'étage à pans de bois : l'enduit entre les poteaux, les poutres
        self.murs_m(0, 0, l - 1, fw, 6, 8, haut, bois); for u in [4, 8] { for w in [0, fw] { self.bx(u, 6, w, u, 8, w, bois); } } for w in [4] { self.bx(0, 6, w, 0, 8, w, bois); self.bx(l - 1, 6, w, l - 1, 8, w, bois); }
        // le toit : deux pans de tuiles (faîte d'est en ouest), le dessus plat, les pignons, l'avant-toit qui couvre le balcon
        for u in 0..l { for (v, wn, ws) in [(9, 0, fw), (10, 1, fw - 1), (11, 2, fw - 2), (12, 3, fw - 3)] { self.r(u, v, wn, &pente, 0); self.r(u, v, ws, &pente, 2); } self.n(u, 12, 4, toit); self.n(u, 12, 5, toit); self.r(u, 8, pr, &pente, 2); }
        for u in [0, l - 1] { self.bx(u, 9, 1, u, 9, fw - 1, haut); self.bx(u, 10, 2, u, 10, fw - 2, haut); self.bx(u, 11, 3, u, 11, fw - 3, haut); self.n(u, 9, 4, bois); self.n(u, 10, 4, bois); }
        // l'atelier : la façade ouverte (u 7 à 11) sous une poutre, un poteau au milieu ; la forge sous sa souche de cheminée,
        // l'enclume, l'établi, la meule, le râtelier d'outils ; l'auvent ; l'escalier contre le mur nord (vers l'est)
        self.air(7, 1, fw, 11, 3, fw); self.bx(6, 4, fw, l - 1, 4, fw, bois); self.bx(9, 1, fw, 9, 3, fw, "oak_post");
        self.bx(11, 1, 1, 11, 11, 1, souche); self.n(11, 12, 1, "chimney_pot"); self.r(10, 1, 1, "furnace_lit", 0); self.r(9, 1, 5, "anvil", 0); self.r(8, 1, 7, "workbench", 0); self.r(11, 1, 6, "grindstone", 1); self.r(11, 2, 8, "tool_rack", 1); self.r(7, 1, 8, "barrel", 0); self.r(11, 1, 4, "crate", 0);
        self.marches(7, 2, 1, 1, 0, 4, 1, "planks_stairs"); self.r(11, 5, 2, "planks_stairs", 1); for k in 1..=3 { self.bx(7 + k, 1, 2, 7 + k, k, 2, "planks"); } self.air(7, 5, 2, 10, 5, 2); for u in 8..=10 { self.r(u, 6, 3, "balustrade_wood", 0); }
        for u in 7..=11 { self.r(u, 4, pr, auvent, 0); } if let Some(b) = p.banniere { for v in 2..=3 { self.r(6, v, pr, b, 0); } } else { self.r(6, 3, pr, "hanging_sign", 0); }
        // la maison : l'entrée sous l'arc, la marche, la fenêtre à volets, la lanterne, la jardinière ; la cloison de l'atelier
        self.bx(6, 1, 1, 6, 4, fw - 1, rdc); self.air(6, 1, 6, 6, 2, 6); self.porte(5, 1, fw, 0); self.r(5, 3, fw, "stone_arch", 0); self.r(5, 0, pr, p.corniche_esc, 2);
        self.fenetre_volets(2, 2, fw, 2, &p); self.r(2, 1, pr, p.fleurs, 0); self.r(4, 2, pr, "wall_lantern", 0);
        self.bx(1, 1, 6, 3, 4, 6, rdc); self.air(3, 1, 6, 3, 2, 6);
        // l'étage : la cloison (u = 7, porte en w = 5), le balcon couvert (sol, balustrade, poteaux sous l'avant-toit), la
        // porte-fenêtre, les fenêtres à volets de la bibliothèque ; le relief : la poutre moulurée du plancher, les chaînes
        self.bx(7, 6, 1, 7, 8, fw - 1, haut); self.bx(7, 9, 1, 7, 9, fw - 1, haut); self.bx(7, 10, 2, 7, 10, fw - 2, haut); self.bx(7, 11, 3, 7, 11, fw - 3, haut); self.air(7, 6, 5, 7, 7, 5); self.bx(7, 6, 1, 7, 8, 1, bois);
        self.cordon(0, l - 1, 5, pr, bois); self.chaines(0, l - 1, 1, 4, pr, "limestone");
        for u in 1..=5 { self.n(u, 5, pr, bois); self.r(u, 6, pr, "balustrade_wood", 0); } for u in [1, 5] { self.bx(u, 6, pr, u, 7, pr, "oak_post"); } self.porte(3, 6, fw, 0); self.fenetre(5, 7, fw, 1, 0);
        for u in [9, 11] { self.fenetre_volets(u, 6, fw, 2, &p); self.appui(u, 6, pr, p.fin); } self.r(4, 7, pr, "flower_box", 0);
        if var != Var::B { for v in 6..=7 { self.r(0, v, pr, "vine", 0); } }
        // la souche de la cheminée de la cuisine, au nord-ouest ; les autres faces
        self.bx(1, 1, 1, 1, 11, 1, souche); self.n(1, 12, 1, "chimney_pot"); for u in [4, 9] { self.fenetre(u, 2, 0, 2, 2); self.fenetre(u, 7, 0, 1, 2); } for w in [3, 7] { self.fenetre(0, 2, w, 2, 3); self.fenetre(l - 1, 2, w, 2, 1); self.fenetre(0, 7, w, 1, 3); self.fenetre(l - 1, 7, w, 1, 1); }
        // la pièce de vie : le four, la table et ses chaises, l'étagère, le tonneau ; la réserve ; l'entrée ; l'étage : la
        // chambre (lit, armoire, coffre, tapis), la bibliothèque (rayonnages, écritoire, fauteuil)
        self.r(1, 1, 2, "furnace", 3); self.r(3, 1, 3, "table", 0); self.r(3, 1, 2, "chair", 2); self.r(3, 1, 4, "chair", 0); self.r(4, 1, 3, "chair", 1); self.r(2, 3, 1, "wall_shelf", 0); self.r(5, 1, 1, "barrel", 0); self.r(3, 2, 3, "bread_basket", 0);
        self.r(1, 1, 7, "barrel", 0); self.r(1, 1, 8, "crate", 0); self.r(2, 1, 8, "chest", 0); self.r(4, 1, 8, "potted_fern", 0);
        self.n(3, 6, 1, "bed"); self.n(3, 6, 2, "bed_foot"); self.r(5, 6, 1, "wardrobe", 0); self.r(2, 6, 1, "chest", 0); self.r(4, 6, 4, self.tapis(var), 0); self.r(1, 6, 7, "dresser", 3);
        for u in 8..=10 { self.n(u, 6, 1, "bookshelf"); self.n(u, 7, 1, "bookshelf"); } self.r(10, 6, 5, "writing_desk", 1); self.r(8, 6, 5, "armchair", 1);
        self.r(3, 3, 8, "wall_lantern", 2); self.r(9, 3, 8, "wall_lantern", 2); self.r(4, 8, 8, "wall_lantern", 2);
    }

    // -------- les volumes articulés (plans faits de rectangles), les toits en croupe et les frontons
    /// Les murs qui suivent le contour d'un plan, des couches v0 à v1 : pierre de taille aux angles saillants.
    fn corps(&mut self, plan: Plan, v0: i32, v1: i32, mur: &str, angle: &str) { for (u, w, a, _) in bord(plan) { for v in v0..=v1 { self.n(u, v, w, if a { angle } else { mur }); } } }
    /// Un plancher qui couvre tout le plan, son bord (le bandeau qui court sur les façades) dans une autre matière.
    fn plancher(&mut self, plan: Plan, v: i32, sol: &str, rive: &str) { for (u, w) in cases(plan) { self.n(u, v, w, sol); } for (u, w, _, _) in bord(plan) { self.n(u, v, w, rive); } }
    /// Des fenêtres (éclairées) sur le contour, à la couche v, hautes de h : une case de bord sur `pas`, jamais aux angles
    /// ni à côté ; `arc` : une baie cintrée au-dessus.
    fn baies(&mut self, plan: Plan, v: i32, h: i32, pas: i32, sauf: &[(i32, i32)], arc: bool) {
        let b = bord(plan); let anglee = |u: i32, w: i32| b.iter().any(|&(x, y, a, _)| a && (x - u).abs() + (y - w).abs() <= 1);
        for &(u, w, _, f) in &b { if anglee(u, w) || sauf.contains(&(u, w)) { continue; } let k = if f % 2 == 0 { u } else { w }; if k.rem_euclid(pas) == 1 { self.vitre(u, v, w, h, f); if arc { self.r(u, v + h, w, "window_arched", f); } } }
    }
    /// Pose une pièce de toit si rien de plus haut n'est déjà posé sur la colonne.
    fn tuile(&mut self, u: i32, y: i32, w: i32, n: &str, f: u8) { let ok = TOITS.with(|t| { let mut t = t.borrow_mut(); let e = t.entry((u, w)).or_insert(i32::MIN); if y >= *e { *e = y; true } else { false } }); if ok { self.r(u, y, w, n, f); } }
    /// Un toit en croupe (quatre pans, arêtiers aux angles) sur u0..=u1 × w0..=w1 à partir de la couche v, plein dessous
    /// (le plafond du dernier étage), plat à hmax ; un faîtage si le rectangle s'amincit à une case.
    fn croupe(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, t: &str, hmax: i32) {
        let (pente, arete, faite, epi) = (format!("{t}_slope"), format!("{t}_corner"), format!("{t}_ridge"), format!("{t}_peak"));
        for k in 0.. { let (a0, a1, b0, b1, y) = (u0 + k, u1 - k, w0 + k, w1 - k, v + k); if a0 > a1 || b0 > b1 { break; }
            if y == hmax { for u in a0..=a1 { for w in b0..=b1 { self.tuile(u, y, w, t, 0); } } break; }
            if a0 == a1 && b0 == b1 { self.tuile(a0, y, b0, &epi, 0); break; }
            if a0 == a1 { for w in b0..=b1 { self.tuile(a0, y, w, &faite, 1); } break; }
            if b0 == b1 { for u in a0..=a1 { self.tuile(u, y, b0, &faite, 0); } break; }
            for u in a0 + 1..a1 { self.tuile(u, y, b0, &pente, 0); self.tuile(u, y, b1, &pente, 2); } for w in b0 + 1..b1 { self.tuile(a0, y, w, &pente, 1); self.tuile(a1, y, w, &pente, 3); }
            self.tuile(a0, y, b0, &arete, 0); self.tuile(a1, y, b0, &arete, 3); self.tuile(a1, y, b1, &arete, 2); self.tuile(a0, y, b1, &arete, 1);
            for u in a0 + 1..a1 { for w in b0 + 1..b1 { self.tuile(u, y, w, t, 0); } } }
    }
    /// Un rempart crénelé sur le pourtour d'un rectangle : le parapet plein en v, les merlons un sur deux en v + 1 (les
    /// angles toujours pleins).
    fn rempart(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, m: &str) {
        for u in u0..=u1 { for w in [w0, w1] { self.n(u, v, w, m); if (u - u0) % 2 == 0 || u == u1 { self.n(u, v + 1, w, m); } } }
        for w in w0..=w1 { for u in [u0, u1] { self.n(u, v, w, m); if (w - w0) % 2 == 0 || w == w1 { self.n(u, v + 1, w, m); } } }
    }
    /// Une verrière en berceau (le faîte selon u) sur u0..=u1 × w0..=w1, posée en v, haute de `haut` : une coque d'un bloc
    /// de verrière (du verre translucide serti d'or) ; les pignons des bouts, vitrés ; des carreaux en pente adoucissent
    /// chaque marche d'un bloc.
    fn berceau(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, haut: i32, fin: &str) {
        let (r, wc) = ((w1 - w0) as f64 / 2.0 + 0.5, (w0 + w1) as f64 / 2.0);
        let top = |w: i32| v + (haut as f64 * (1.0 - ((w as f64 - wc) / r).powi(2)).max(0.0).sqrt()).round() as i32;
        for w in w0..=w1 { let t = top(w); let bas = if w == w0 || w == w1 { v } else { (top(w - 1).min(top(w + 1)) + 1).clamp(v, t) };
            for u in u0..=u1 { for y in bas..=t { self.n(u, y, w, "verriere"); } let _ = fin; }
            for u in [u0, u1] { for y in v..bas { self.n(u, y, w, "verriere"); } } }
        // les carreaux en pente sur chaque marche d'un bloc : la voûte paraît courbe
        for w in w0 + 1..w1 { let tt = top(w); let wn = if (w as f64) < wc { w + 1 } else { w - 1 }; if (w as f64 - wc).abs() < 0.6 || top(wn) != tt + 1 { continue; }
            for u in u0..=u1 { self.r(u, tt + 1, w, &format!("verriere_pente_{}", if wn > w { 0 } else { 2 }), 0); } }
    }
    /// Un massif de culture : un cadre de planches, la terre au-dedans, la plante sur chaque case.
    fn massif(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, plante: &str) {
        for u in u0..=u1 { for w in w0..=w1 { let bord = u == u0 || u == u1 || w == w0 || w == w1; self.n(u, v, w, if bord { "planks" } else { "farmland" }); if !bord { self.r(u, v + 1, w, plante, 0); } } }
    }
    /// Une voûte en berceau de tuiles (le faîte selon w, l'arc en travers selon u) sur u0..=u1 × w0..=w1, posée en v, haute
    /// de `haut` : une coque d'un bloc dont chaque gradin est adouci d'une pente, une côte d'or toutes les `pas` rangées et
    /// aux deux bouts (le bord de l'arc). Le dessous reste creux : la salle monte jusque sous la voûte ; les rangées `pignons`
    /// sont murées de `mur` sous l'arc (les pignons pleins des bouts).
    fn voute_w(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, haut: i32, t: &str, cote: &str, pas: i32, pignons: &[i32], mur: &str) {
        let (r, uc) = ((u1 - u0) as f64 / 2.0 + 0.5, (u0 + u1) as f64 / 2.0);
        let top = |u: i32| if u < u0 || u > u1 { v - 1 } else { v + (haut as f64 * (1.0 - ((u as f64 - uc) / r).powi(2)).max(0.0).sqrt()).round() as i32 };
        for u in u0..=u1 { let tt = top(u); let bas = if u == u0 || u == u1 { v } else { (top(u - 1).min(top(u + 1)) + 1).clamp(v, tt) }; let vers = if (u as f64) < uc { 1 } else { 3 };
            let monte = top(if vers == 1 { u + 1 } else { u - 1 }) > tt;
            for w in w0..=w1 { let rive = w == w0 || w == w1 || (w - w0) % pas == 0; let m = if rive { cote } else { t };
                for y in bas..=tt { if y == tt && monte && !rive { self.r(u, y, w, &format!("{t}_slope"), vers); } else { self.n(u, y, w, m); } } }
            if u > u0 && u < u1 { for &w in pignons { for y in v..bas { self.n(u, y, w, mur); } } } }
    }
    /// Une coupole de verre (la verrière translucide) à côtes d'or (rayon r, posée en v) : pleine (creuse, elle ferait une poche
    /// qu'on ne peut atteindre) ; les côtes suivent les huit directions sur la coque, le fleuron d'or au sommet.
    fn coupole_verre(&mut self, cu: i32, cw: i32, v: i32, r: i32, fin: &str) {
        let rad = |k: i32| if k > r { -1.0 } else { (((r as f64 + 0.5).powi(2)) - (k * k) as f64).max(0.0).sqrt() };
        for k in 0..=r { let (rr, up) = (rad(k), rad(k + 1)); for du in -r..=r { for dw in -r..=r { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd > rr { continue; }
            let (x, y, z) = (cu + du, v + k, cw + dw); if dd <= up - 1.0 { self.n(x, y, z, "verriere"); continue; }
            let cote = du == 0 || dw == 0 || (r > 3 && du.abs() == dw.abs()); /* une petite coupole : quatre côtes, sinon l'or mangerait le verre */ self.n(x, y, z, if cote { fin } else { "verriere" }); } } }
        self.r(cu, v + r + 1, cw, &format!("{fin}_nub"), 0);
    }
    /// Une tourelle d'angle : un fût plein de 3 × 3 (h couches, une baie éclairée sur chaque face en haut), son toit en
    /// pointe de 3 × 3 sans débord (un débord ferait des poches sous l'avant-toit) et l'épi d'or (colonne et fleuron).
    fn tourelle(&mut self, u: i32, w: i32, v0: i32, h: i32, mur: &str, toit: &str, fin: &str) {
        self.bx(u - 1, v0, w - 1, u + 1, v0 + h - 1, w + 1, mur); for (du, dw, f) in [(0, 1, 0), (0, -1, 2), (1, 0, 3), (-1, 0, 1)] { self.r(u + du, v0 + h - 1, w + dw, "window_lit", f); }
        self.croupe(u - 1, u + 1, w - 1, w + 1, v0 + h, toit, 99); self.r(u, v0 + h + 2, w, &format!("{fin}_column"), 0); self.r(u, v0 + h + 3, w, &format!("{fin}_nub"), 0);
    }
    /// Une petite coupole de tuiles (rayon r) posée en v : chaque assise est un disque, sa lisière en pentes (arêtiers en
    /// biais), l'épi au sommet, un fleuron d'or dessus ; `cotes` : la matière des quatre côtes (dans l'axe), en pentes d'or.
    fn coupole(&mut self, cu: i32, cw: i32, v: i32, r: i32, t: &str, fin: &str, cotes: Option<&str>) {
        let rad = |k: i32| if k > r { -1.0 } else { (((r as f64 + 0.5).powi(2)) - (k * k) as f64).max(0.0).sqrt() };
        for k in 0..=r { let (rr, up) = (rad(k), rad(k + 1));
            for du in -r..=r { for dw in -r..=r { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd > rr { continue; } let (x, y, z) = (cu + du, v + k, cw + dw); let t = match cotes { Some(c) if du == 0 || dw == 0 => c, _ => t };
                if dd <= up - 0.5 { self.n(x, y, z, t); continue; }
                if (du, dw) == (0, 0) { self.r(x, y, z, &format!("{t}_peak"), 0); continue; }
                let (a, c) = (du.abs(), dw.abs());
                if a > 0 && c > 0 && (a - c).abs() <= 1 { let f = match (du > 0, dw > 0) { (true, true) => 2, (false, true) => 1, (false, false) => 0, (true, false) => 3 }; self.r(x, y, z, &format!("{t}_corner"), f); }
                else if a >= c { self.r(x, y, z, &format!("{t}_slope"), if du > 0 { 3 } else { 1 }); } else { self.r(x, y, z, &format!("{t}_slope"), if dw > 0 { 2 } else { 0 }); } } } }
        self.r(cu, v + r + 1, cw, &format!("{fin}_nub"), 0);
    }
    /// Une fontaine de parvis : la vasque (dalles, pleines : elles retiennent l'eau, qui coule dans le jeu) autour de l'eau.
    fn vasque(&mut self, u: i32, v: i32, w: i32) { for du in -1..=1 { for dw in -1..=1 { if (du, dw) != (0, 0) { self.r(u + du, v, w + dw, "limestone_slab", 0); } } } self.n(u, v, w, "water"); }
    /// Un fronton sur rue (faîte selon w, sur u0..=u1 × w0..=w1, de la couche v) : ses pans, sa rive blanche sur le rang
    /// w1, le tympan (`tympan`, au rang `rang`) et son oculus ; il s'efface là où un toit plus haut passe déjà.
    fn fronton(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, t: &str, tympan: &str, rang: i32) {
        let rv = rive(); for k in 0.. { let (a, b, y) = (u0 + k, u1 - k, v + k); if a > b { break; }
            for w in w0..=w1 { let (pe, fa) = if w == w1 { (format!("{rv}_slope"), format!("{rv}_ridge")) } else { (format!("{t}_slope"), format!("{t}_ridge")) };
                if a < b { self.tuile(a, y, w, &pe, 1); self.tuile(b, y, w, &pe, 3); } else { self.tuile(a, y, w, &fa, 1); } }
            for u in a + 1..b { self.n(u, y, rang, tympan); } if a + 1 >= b { break; } }
        let c = (u0 + u1) / 2; if u1 - u0 >= 4 { self.r(c, v + 1, rang, "window_lit", 0); }
    }
    /// Un perron monumental : des marches pleine largeur (u0..=u1) qui montent de la couche 0 (rang w0) jusqu'à la couche
    /// `haut` (rang w0 − haut), en direction de −w.
    fn perron(&mut self, u0: i32, u1: i32, w0: i32, haut: i32, m: &str) { for k in 0..haut { for u in u0..=u1 { self.r(u, k, w0 - k, &format!("{m}_stairs"), 2); if k > 0 { self.bx(u, 0, w0 - k, u, k - 1, w0 - k, m); } } } }
    /// Une colonne fine (colonnettes) de la couche v0 à v1 en (u, w) ; chapiteau et base en pierre de taille.
    fn colonnette(&mut self, u: i32, w: i32, v0: i32, v1: i32, m: &str, t: &str) { self.n(u, v0, w, t); for v in v0 + 1..v1 { self.r(u, v, w, &format!("{m}_column"), 0); } self.n(u, v1, w, t); }
    /// Un cyprès en pot sur la terrasse.
    fn cypres(&mut self, u: i32, v: i32, w: i32, h: i32) { self.n(u, v, w, "flower_pot"); for k in 1..=h { self.n(u, v + k, w, "spruce_leaves"); } }

    // -------- les toits à deux pans
    /// Un toit à deux pans dont le faîte court selon u (pans au nord et au sud), sur u0..=u1 × w0..=w1, à partir de la couche
    /// v : à chaque couche, une pente de chaque côté ; le faîtage quand les pans se rejoignent sur une case ; à la couche
    /// `hmax`, ce qui reste entre les pans est plein. Les pignons (u0 et u1) sont remplis de `pignon` sous les pentes.
    fn toit_u(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, t: &str, pignon: Option<&str>, hmax: i32) {
        // les deux colonnes des bouts (u0, u1) sont les rives : les mêmes pentes, en blanc
        let (pente, faite) = (format!("{t}_slope"), format!("{t}_ridge")); let rv = rive(); let (rpente, rfaite, rdessus) = (format!("{rv}_slope"), format!("{rv}_ridge"), format!("{rv}_slab"));
        for k in 0.. { let (a, b, y) = (w0 + k, w1 - k, v + k); if a > b { break; }
            for u in u0..=u1 { let bout = u == u0 || u == u1; let (pe, fa) = if bout { (&rpente, &rfaite) } else { (&pente, &faite) };
                if a < b { self.r(u, y, a, pe, 0); self.r(u, y, b, pe, 2); } else { self.r(u, y, a, fa, 0); } if y == hmax { for w in a + 1..b { if bout { self.n(u, y, w, &rdessus); } else { self.n(u, y, w, t); } } } }
            if let Some(g) = pignon { if y < hmax { for u in [u0, u1] { for w in a + 1..b { self.n(u, y, w, g); } } } }
            if y == hmax || a + 1 >= b { break; } }
    }
    /// Un toit à deux pans dont le faîte court selon w (pans à l'ouest et à l'est), sur u0..=u1 × w0..=w1, à partir de la
    /// couche v ; les pignons sont aux rangs w donnés.
    fn toit_w(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, t: &str, pignon: Option<(&str, &[i32])>, hmax: i32) { self.pignon_toit(u0, u1, w0, w1, v, t, pignon, hmax, None); }
    /// Un pignon sur rue (faîte selon w) qui perce le pan sud d'un toit principal à faîte selon u (`princ` : sa couche de
    /// départ, son rang d'égout sud, sa couche la plus haute). Sur chaque colonne ne reste que la surface la plus haute : là
    /// où le pan principal passe au-dessus, le pignon s'arrête (la pente principale reste dessous, cachée, là où le pignon
    /// est plus haut). Plus de gradins à la jonction des deux toits.
    fn pignon_toit(&mut self, u0: i32, u1: i32, w0: i32, w1: i32, v: i32, t: &str, pignon: Option<(&str, &[i32])>, hmax: i32, princ: Option<(i32, i32, i32)>) {
        // les rangs des bouts sont les rives (blanches) : w1 seul pour un pignon sur rue (son autre bout entre dans le toit
        // principal), w0 et w1 pour un toit à faîte selon w
        let (pente, faite) = (format!("{t}_slope"), format!("{t}_ridge")); let rv = rive(); let (rpente, rfaite, rdessus) = (format!("{rv}_slope"), format!("{rv}_ridge"), format!("{rv}_slab"));
        let hm = |w: i32| princ.and_then(|(v0, wb, hx)| if w <= wb { Some((v0 + wb - w).min(hx)) } else { None });
        for k in 0.. { let (a, b, y) = (u0 + k, u1 - k, v + k); if a > b { break; }
            for w in w0..=w1 { let m = hm(w); if m.is_some_and(|m| m > y) { continue; }
                let bout = w == w1 || (princ.is_none() && w == w0); let (pe, fa) = if bout { (&rpente, &rfaite) } else { (&pente, &faite) };
                let pose = |me: &mut Self, u: i32, n: &str, f: u8| me.r(u, y, w, n, f);
                if a < b { pose(self, a, pe, 1); pose(self, b, pe, 3); } else { pose(self, a, fa, 1); } if y == hmax { for u in a + 1..b { if bout { self.n(u, y, w, &rdessus); } else { pose(self, u, t, 0); } } } }
            if let Some((g, rangs)) = pignon { if y < hmax { for &w in rangs { for u in a + 1..b { self.n(u, y, w, g); } } } }
            if y == hmax || a + 1 >= b { break; } }
    }
    /// Monte une cloison (u0..=u1 × w0..=w1) de la couche `de` jusque sous les pentes d'un toit à deux pans (faîte selon u,
    /// pans de wa à wb à partir de la couche v, plafonné à hmax) : les pièces de l'étage ne communiquent plus par les combles.
    fn sous_toit(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, de: i32, (wa, wb, v, hmax): (i32, i32, i32, i32), m: &str) {
        for u in u0..=u1 { for w in w0..=w1 { let haut = (v + (w - wa).min(wb - w)).min(hmax) - 1; for y in de..=haut { self.n(u, y, w, m); } } }
    }
    /// Une porte ouverte (deux blocs), le battant rabattu contre le côté.
    fn porte_ouverte(&mut self, u: i32, v: i32, w: i32, f: u8) { let d = by_name("door").unwrap(); for (k, up) in [(0, false), (1, true)] { let id = variant(d, (f + self.rot) % 4, false, true, up); let p = self.at(u, v + k, w); self.b.put_id(p, p, id); } }

    /// B23 — Boutique spécialisée (13 × 11 × 10). Un seul niveau sous un haut plafond (murs 1 à 6, toit 7 à 10) : la boutique
    /// et ses rayonnages tout autour, les tables d'exposition au centre, le comptoir ; en façade le pignon central et sa
    /// grande baie cintrée, la porte, deux vitrines sous leurs auvents, les bannières. Variantes de la planche : artisanat
    /// (A, toit violet), alchimie (B, toit bleu), bijouterie (C, toit rouge). Planches 84740556, d6667c90.
    fn b23(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (13, 11); let fw = d - 2; let pr = d - 1;
        let (toit, auvent, banniere, cristal) = match var { Var::A => ("roof_tiles_violet", "awning_teal", "banner_violet", "crystal_violet_point_up_1"), Var::B => ("roof_tiles_blue", "awning_green", "banner_green", "crystal_white_point_up_1"), Var::C => ("roof_tiles", "awning_red", "banner_red", "crystal_pink_point_up_1") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, p.sol);
        self.murs_m(0, 0, l - 1, fw, 1, 6, p.mur, "planks_dark"); self.bx(0, 6, 0, l - 1, 6, 0, "planks_dark"); self.bx(0, 6, fw, l - 1, 6, fw, "planks_dark");
        self.toit_u(0, l - 1, 0, fw, 7, toit, Some(p.mur), 10);
        // le pignon de façade (faîte selon w, sur u 4 à 8) et son mur, la baie ronde
        self.pignon_toit(4, 8, 6, pr, 7, toit, Some((p.mur, &[fw])), 10, Some((7, fw, 10))); self.r(6, 7, fw, "window", 0);
        // la façade : la porte, la grande baie au-dessus (trois vitres, l'arc), la marche ; les vitrines, leurs auvents et
        // jardinières ; les bannières, les lanternes ; le relief : chaînes d'angle, corniche sous l'avant-toit
        self.chaines(0, l - 1, 1, 6, pr, p.fin); self.corniche(0, l - 1, 6, pr, p.fin);
        self.porte(6, 1, fw, 0); for v in 3..=5 { self.r(6, v, fw, "window", 0); } self.r(6, 6, fw, "window_arched", 0); self.r(6, 0, pr, p.corniche_esc, 2);
        for u in (2..=4).chain(8..=10) { self.fenetre(u, 2, fw, 3, 0); self.r(u, 5, pr, auvent, 0); self.r(u, 1, pr, p.fleurs, 0); }
        for u in [5, 7] { for v in 3..=5 { self.r(u, v, pr, banniere, 0); } } for u in [1, 11] { self.r(u, 3, pr, "wall_lantern", 0); }
        // les autres faces ; la souche de cheminée
        for u in [3, 9] { self.fenetre(u, 2, 0, 3, 2); } for w in [3, 6] { self.fenetre(0, 3, w, 2, 3); self.fenetre(l - 1, 3, w, 2, 1); }
        self.bx(10, 7, 2, 10, 9, 2, "clay_bricks"); self.n(10, 10, 2, "chimney_pot");
        // l'intérieur : les rayonnages le long des murs (deux étagères), les tonneaux et coffres dessous, les tables
        // d'exposition et leur marchandise, le comptoir et son tabouret, le tapis, le lustre
        for w in 2..=7 { for v in [2, 4] { self.r(1, v, w, "wall_shelf", 3); self.r(l - 2, v, w, "wall_shelf", 1); } } for u in 2..=10 { for v in [2, 4] { self.r(u, v, 1, "wall_shelf", 0); } }
        for (u, w) in [(1, 2), (1, 7), (11, 2), (11, 7)] { self.r(u, 1, w, "barrel", 0); } for (u, w) in [(1, 4), (11, 5)] { self.r(u, 1, w, "chest", if u == 1 { 3 } else { 1 }); }
        for u in 5..=7 { self.r(u, 1, 4, "table", 0); } self.r(5, 2, 4, cristal, 0); self.r(6, 2, 4, if var == Var::B { "bottles" } else { "books_pile" }, 0); self.r(7, 2, 4, cristal, 0);
        for w in 6..=7 { self.r(3, 1, w, "table", 0); self.r(9, 1, w, "table", 0); } self.r(3, 2, 6, if var == Var::B { "bottles" } else { "bread_basket" }, 0); self.r(9, 2, 7, "candle", 0); self.r(2, 1, 6, "stool", 0);
        for u in 5..=7 { for w in 6..=7 { self.r(u, 1, w, if var == Var::A { "carpet_violet" } else { self.tapis(var) }, 0); } } self.r(6, 9, 4, "chandelier", 0);
    }

    /// B24 — Grande boutique (17 × 13 × 12). Un grand volume (murs 1 à 8) avec sa mezzanine en U (plancher 5) autour d'un
    /// atrium, deux escaliers le long des murs ouest et est ; les étals au rez-de-chaussée, les rayonnages en mezzanine ; le
    /// toit (9 à 12) et ses trois pignons de façade. Variantes : grand bazar (A, rouge), maison des métiers (B, bleu),
    /// galerie marchande (C, vert d'eau). Planches 84740556, d6667c90.
    fn b24(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (17, 13); let fw = d - 2; let pr = d - 1;
        let (toit, auvent, banniere) = match var { Var::A => ("roof_tiles", "awning_red", "banner_red"), Var::B => ("roof_tiles_blue", "awning_blue", "banner_blue"), Var::C => ("roof_tiles_teal", "awning_green", "banner_green") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "polished_stone"); for w in 1..fw { self.r(8, 0, w, "setts", 0); }
        self.murs(0, 0, l - 1, fw, 1, 8, &p);
        // la mezzanine en U, l'atrium, les garde-corps ; les deux escaliers et leurs trémies
        self.bx(1, 5, 1, l - 2, 5, fw - 1, "planks"); self.air(5, 5, 4, 11, 5, fw - 1); for w in 4..fw { self.r(4, 6, w, "balustrade_wood", 1); self.r(12, 6, w, "balustrade_wood", 1); } for u in 5..=11 { self.r(u, 6, 3, "balustrade_wood", 0); }
        for u in [1, l - 2] { self.marches(u, 9, 1, 0, -1, 5, 1, "planks_stairs"); self.air(u, 5, 6, u, 5, 8); for w in 6..=8 { self.r(if u == 1 { 2 } else { l - 3 }, 6, w, "balustrade_wood", 1); } }
        // le toit, le pignon central (5 de large) et les deux pignons de côté (3 de large), leurs baies
        self.toit_u(0, l - 1, 0, fw, 9, toit, Some(p.mur), 12);
        self.pignon_toit(6, 10, 7, pr, 9, toit, Some((p.mur, &[fw])), 12, Some((9, fw, 12))); self.r(8, 9, fw, "window_arched", 0); self.r(8, 10, fw, "window", 0);
        for u0 in [1, 13] { self.pignon_toit(u0, u0 + 2, 8, pr, 9, toit, Some((p.mur, &[fw])), 12, Some((9, fw, 12))); self.r(u0 + 1, 9, fw, "window", 0); }
        // la façade : la porte sous l'arc entre deux fenêtres, les vitrines, trois auvents, les jardinières, les lanternes ; à
        // la mezzanine les fenêtres fleuries et la bannière ; le relief : cordon, corniche, chaînes d'angle, appuis
        self.cordon(0, l - 1, 5, pr, p.fin); self.corniche(0, l - 1, 8, pr, p.fin); self.chaines(0, l - 1, 1, 8, pr, p.fin);
        self.porte(8, 1, fw, 0); self.r(8, 3, fw, "stone_arch", 0); self.r(8, 0, pr, p.corniche_esc, 2); for u in [7, 9] { self.fenetre(u, 2, fw, 2, 0); }
        for u in (2..=5).chain(11..=14) { self.fenetre(u, 2, fw, 2, 0); self.r(u, 1, pr, p.fleurs, 0); } for u in (2..=5).chain(7..=9).chain(11..=14) { self.r(u, 4, pr, auvent, 0); } for u in [6, 10] { self.r(u, 2, pr, "wall_lantern", 0); }
        for u in (2..=4).chain(12..=14) { self.fenetre(u, 6, fw, 2, 0); self.r(u, 5, pr, p.fleurs, 0); } for u in [6, 10] { self.fenetre(u, 6, fw, 2, 0); self.appui(u, 6, pr, p.fin); } for v in 6..=7 { self.r(8, v, pr, banniere, 0); }
        // les autres faces ; les souches de cheminée
        for u in [3, 8, 13] { self.fenetre(u, 2, 0, 2, 2); self.fenetre(u, 6, 0, 2, 2); } for w in [3, 8] { for v in [2, 6] { self.fenetre(0, v, w, 2, 3); self.fenetre(l - 1, v, w, 2, 1); } }
        for u in [3, 13] { self.bx(u, 10, 3, u, 11, 3, "clay_bricks"); self.n(u, 12, 3, "chimney_pot"); }
        // le rez-de-chaussée : quatre îlots d'exposition et leur marchandise, le comptoir du fond, les rayonnages muraux, les
        // tonneaux ; la mezzanine : bibliothèques, caisses, coffres ; le lustre de l'atrium
        let biens = ["bread_basket", "books_pile", "bottles", "crystal_blue_point_up_1", "candle", "sack"];
        for (k, (u, w)) in [(5, 5), (10, 5), (5, 8), (10, 8)].into_iter().enumerate() { for du in 0..2 { self.r(u + du, 1, w, "table", 0); self.r(u + du, 2, w, biens[(k + du as usize) % biens.len()], 0); } }
        for u in 6..=10 { self.r(u, 1, 2, "table", 0); } self.r(8, 1, 1, "stool", 0); self.r(7, 2, 2, "candle", 0);
        for u in 3..=13 { if !(6..=10).contains(&u) { self.r(u, 2, 1, "wall_shelf", 0); self.r(u, 1, 1, if u % 2 == 0 { "barrel" } else { "crate" }, 0); } }
        for u in 2..=14 { if u != 8 { self.n(u, 6, 1, "bookshelf"); } } for (u, w) in [(2, 3), (14, 3), (3, 9), (13, 9)] { self.r(u, 6, w, if w == 3 { "chest" } else { "crate" }, 0); }
        self.r(8, 11, 5, "chandelier", 0); for w in 3..=9 { self.r(8, 1, w, self.tapis(var), 0); }
    }

    /// B25 — Taverne (17 × 15 × 12). Le rez-de-chaussée de pierre (couches 1 à 4) : la salle, ses longues tables et leurs
    /// bancs, le comptoir et les tonneaux, la cheminée ; l'étage à pans de bois (6, 7, sous les pentes) : quatre chambres
    /// autour d'un couloir ; le toit (8 à 12) et ses deux pignons sur rue. Variantes de la planche : rustique (A), du port
    /// (B, toit bleu), du désert (C, enduits clairs). Planche 2d113487.
    fn b25(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (17, 15); let fw = d - 2; let pr = d - 1;
        let (bas, haut, toit) = match var { Var::A => ("stone_bricks", "plaster", "roof_tiles"), Var::B => ("stone_bricks", "plaster", "roof_tiles_blue"), Var::C => ("sandstone", "plaster", "roof_tiles") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "planks");
        // (planche : la pierre au soubassement seulement, couches 1 et 2 ; au-dessus, l'enduit entre les poteaux de chêne)
        self.murs_m(0, 0, l - 1, fw, 1, 2, bas, p.taille); self.murs_m(0, 0, l - 1, fw, 3, 4, haut, "planks_dark"); for u in [4, 8, 12] { for w in [0, fw] { self.bx(u, 3, w, u, 4, w, "planks_dark"); } } for w in [4, 9] { for u in [0, l - 1] { self.bx(u, 3, w, u, 4, w, "planks_dark"); } }
        self.dalle(0, 0, l - 1, fw, 5, &p, "planks"); self.bx(0, 5, 0, l - 1, 5, 0, "planks_dark"); self.bx(0, 5, fw, l - 1, 5, fw, "planks_dark");
        self.murs_m(0, 0, l - 1, fw, 6, 7, haut, "planks_dark"); for u in [4, 8, 12] { for w in [0, fw] { self.bx(u, 6, w, u, 7, w, "planks_dark"); } }
        self.toit_u(0, l - 1, 0, fw, 8, toit, Some(haut), 12);
        for u0 in [1, 11] { self.pignon_toit(u0, u0 + 4, 9, pr, 8, toit, Some((haut, &[fw])), 12, Some((8, fw, 12))); self.fenetre(u0 + 2, 8, fw, 2, 0); }
        // la façade : la porte, la marche, les deux fenêtres sous leurs auvents rayés, l'enseigne, les lanternes, les bancs,
        // les tonneaux ; à l'étage la fenêtre fleurie du milieu ; le relief : la poutre moulurée du plancher, les chaînes
        self.cordon(0, l - 1, 5, pr, "planks_dark"); self.chaines(0, l - 1, 1, 4, pr, p.fin);
        self.porte(8, 1, fw, 0); self.r(8, 3, fw, "stone_arch", 0); self.r(8, 0, pr, p.corniche_esc, 2); for u in [7, 9] { self.r(u, 2, pr, "wall_lantern", 0); }
        for u in (3..=5).chain(11..=13) { self.fenetre(u, 2, fw, 2, 0); self.r(u, 4, pr, "awning_red", 0); } self.r(2, 1, pr, "bench", 0); self.r(14, 1, pr, "bench", 0); for u in [1, 15] { self.r(u, 1, pr, "barrel", 0); } self.r(1, 3, pr, "hanging_sign", 0);
        for u in 7..=9 { self.fenetre(u, 6, fw, 2, 0); self.r(u, 5, pr, p.fleurs, 0); } if var != Var::C { for v in 6..=7 { self.r(6, v, pr, "vine", 0); self.r(10, v, pr, "vine", 0); } }
        // les autres faces
        for u in [4, 12] { self.fenetre(u, 2, 0, 2, 2); self.fenetre(u, 6, 0, 2, 2); } for w in [4, 9] { self.fenetre(0, 2, w, 2, 3); self.fenetre(l - 1, 2, w, 2, 1); self.fenetre(0, 6, w, 2, 3); self.fenetre(l - 1, 6, w, 2, 1); }
        // la salle : la cheminée et sa souche (ouest), les longues tables et leurs bancs, le comptoir (est), ses tabourets, les
        // tonneaux et le casier à vin derrière, le tapis ; l'escalier contre le mur nord (vers l'est)
        self.r(1, 1, 6, "fireplace", 3); self.bx(1, 2, 6, 1, 11, 6, "stone_bricks"); /* la souche de pierre grise de la planche */ self.n(1, 12, 6, "chimney_pot");
        for (u, w) in [(3, 5), (3, 9), (8, 6), (8, 10)] { for du in 0..2 { self.r(u + du, 1, w, "table", 0); self.r(u + du, 1, w - 1, "bench", 2); self.r(u + du, 1, w + 1, "bench", 0); } self.r(u, 2, w, "candle", 0); }
        for w in 4..=9 { self.r(12, 1, w, "table", 0); self.r(11, 1, w, "stool", 0); } self.r(12, 2, 5, "bottles", 0); self.r(12, 2, 8, "bread_basket", 0);
        for w in 3..=10 { self.r(15, 1, w, if w % 3 == 0 { "wine_rack" } else { "barrel" }, 1); } for w in [3, 6, 9] { self.r(15, 2, w, "barrel", 0); } self.r(14, 1, 12, "cupboard", 1);
        for w in 6..=11 { self.r(7, 1, w, "carpet_violet", 0); }
        self.marches(4, 1, 1, 1, 0, 5, 1, "planks_stairs"); self.air(4, 5, 1, 7, 5, 1); for u in 5..=7 { self.r(u, 6, 2, "balustrade_wood", 0); }
        // l'étage : le couloir (w 6 et 7), les chambres du fond (ouest, est) et sur rue (ouest, est), leurs portes
        self.bx(1, 6, 5, 4, 7, 5, haut); self.bx(4, 6, 1, 4, 7, 4, haut); self.air(2, 6, 5, 2, 7, 5); self.bx(9, 6, 5, 15, 7, 5, haut); self.bx(9, 6, 1, 9, 7, 4, haut); self.air(12, 6, 5, 12, 7, 5);
        self.bx(1, 6, 8, 15, 7, 8, haut); self.bx(8, 6, 9, 8, 7, fw - 1, haut); self.air(4, 6, 8, 4, 7, 8); self.air(12, 6, 8, 12, 7, 8);
        let t = (0, fw, 8, 12); for (a, b, c, e) in [(1, 5, 4, 5), (4, 1, 4, 4), (9, 5, 15, 5), (9, 1, 9, 4), (1, 8, 15, 8), (8, 9, 8, fw - 1)] { self.sous_toit(a, b, c, e, 8, t, haut); }
        for (u, w, s) in [(1, 1, 1), (15, 1, -1), (1, 9, 1), (15, 9, -1)] { self.n(u, 6, w, "bed"); self.n(u, 6, w + 1, "bed_foot"); self.r(u + s, 6, w, "chest", 0); self.r(u + 2 * s, 6, w, "wardrobe", 0); self.r(u + s, 7, if w == 1 { 1 } else { 12 }, "wall_lantern", if w == 1 { 0 } else { 2 }); }
        self.r(3, 6, 11, "table", 0); self.r(13, 6, 11, "table", 0); self.r(10, 6, 3, "dresser", 0); self.r(6, 7, 7, "wall_lantern", 2);
    }

    /// B26 — Auberge (21 × 17 × 17). Le rez-de-chaussée haut (couches 1 à 6) : l'accueil, la grande salle à manger et sa
    /// cheminée, le comptoir, la cuisine ; l'étage (8 à 12) : un couloir, six chambres, la salle commune, les bains ; le
    /// grand toit (13 à 17) et ses trois pignons sur rue. Planche a1a69c8e.
    fn b26(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (21, 17); let fw = d - 2; let pr = d - 1;
        let (bas, toit) = match var { Var::A => ("stone_bricks", "roof_tiles"), Var::B => ("stone_bricks", "roof_tiles_blue"), Var::C => ("limestone_masonry", "roof_tiles_violet") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "planks");
        self.murs_m(0, 0, l - 1, fw, 1, 6, bas, p.taille); self.dalle(0, 0, l - 1, fw, 7, &p, "planks"); self.bx(0, 7, 0, l - 1, 7, 0, "planks_dark"); self.bx(0, 7, fw, l - 1, 7, fw, "planks_dark");
        // (planche : les pans de l'étage en bois blond, la pierre claire aux angles du rez-de-chaussée, les souches de pierre grise)
        self.murs_m(0, 0, l - 1, fw, 8, 12, "plaster", "planks"); for u in (4..l - 1).step_by(4) { for w in [0, fw] { self.bx(u, 8, w, u, 12, w, "planks"); } } for w in [5, 10] { self.bx(0, 8, w, 0, 12, w, "planks"); self.bx(l - 1, 8, w, l - 1, 12, w, "planks"); }
        self.toit_u(0, l - 1, 0, fw, 13, toit, Some("plaster"), 17);
        for u0 in [2, 8, 14] { self.pignon_toit(u0, u0 + 4, 11, pr, 13, toit, Some(("plaster", &[fw])), 17, Some((13, fw, 17))); self.fenetre(u0 + 2, 13, fw, 2, 0); }
        for (u, w) in [(5, 2), (15, 2)] { self.bx(u, 15, w, u, 16, w, "stone_bricks"); self.n(u, 17, w, "chimney_pot"); }
        // la façade : la porte sous son arc et la marche, les baies cintrées du rez-de-chaussée, l'auvent et la terrasse ; à
        // l'étage les fenêtres fleuries ; l'enseigne ; le relief : poutre du plancher, chaînes d'angle, corniche, appuis
        self.cordon(0, l - 1, 7, pr, "planks_dark"); self.chaines(0, l - 1, 1, 6, pr, "limestone"); self.corniche(0, l - 1, 12, pr, "planks_dark");
        self.porte(10, 1, fw, 0); for v in 3..=4 { self.r(10, v, fw, "window", 0); } self.r(10, 5, fw, "window_arched", 0); self.r(10, 0, pr, p.corniche_esc, 2); for u in [9, 11] { self.r(u, 3, pr, "wall_lantern", 0); }
        for u in [3, 4, 6, 7, 13, 14, 16, 17] { self.fenetre(u, 2, fw, 3, 0); self.r(u, 5, fw, "window_arched", 0); }
        for u in 2..=7 { self.r(u, 6, pr, "awning_red", 0); } for u in [3, 6] { self.r(u, 1, pr, "table", 0); self.r(u, 2, pr, "candle", 0); } for u in [2, 4, 5, 7] { self.r(u, 1, pr, "chair", 2); } for u in [13, 14, 16, 17] { self.r(u, 1, pr, p.fleurs, 0); }
        for u in [2, 3, 6, 7, 10, 13, 14, 17, 18] { self.fenetre(u, 9, fw, 2, 0); self.r(u, 8, pr, p.fleurs, 0); } self.r(19, 10, pr, "hanging_sign", 0);
        if var != Var::B { for v in 8..=12 { self.r(1, v, pr, "vine", 0); } }
        // les autres faces
        for u in [3, 8, 13, 17] { self.fenetre(u, 2, 0, 3, 2); self.fenetre(u, 9, 0, 2, 2); } for w in [4, 11] { self.fenetre(0, 2, w, 3, 3); self.fenetre(l - 1, 2, w, 3, 1); self.fenetre(0, 9, w, 2, 3); self.fenetre(l - 1, 9, w, 2, 1); }
        // le rez-de-chaussée : la cuisine au nord-est (cloisons), le comptoir (sud-est), la grande salle et la cheminée du
        // nord ; l'escalier contre le mur ouest (vers le sud)
        self.bx(13, 1, 1, 13, 6, 7, bas); self.air(13, 1, 4, 13, 2, 4); self.bx(14, 1, 8, l - 2, 6, 8, bas); self.air(16, 1, 8, 16, 2, 8);
        self.r(15, 1, 1, "furnace", 0); self.r(16, 1, 1, "furnace", 0); for u in 17..=19 { self.r(u, 1, 1, "table", 0); } self.r(18, 2, 1, "bread_basket", 0); self.r(19, 1, 4, "barrel", 0); self.r(19, 1, 5, "barrel", 0); self.r(14, 1, 6, "cauldron", 0); self.r(17, 3, 1, "wall_shelf", 0);
        for u in 15..=18 { self.r(u, 1, 11, "table", 0); self.r(u, 1, 12, "stool", 0); } self.r(16, 2, 11, "bottles", 0); for w in 10..=13 { self.r(19, 1, w, if w % 2 == 0 { "wine_rack" } else { "barrel" }, 1); }
        self.r(7, 1, 1, "fireplace", 0); for (u, w) in [(3, 4), (3, 8), (6, 5), (6, 9)] { for du in 0..3 { self.r(u + du, 1, w, "table", 0); self.r(u + du, 1, w - 1, "chair", 2); self.r(u + du, 1, w + 1, "chair", 0); } self.r(u + 1, 2, w, "candle", 0); }
        for w in 6..=14 { self.r(10, 1, w, self.tapis(var), 0); } self.r(10, 6, 8, "chandelier", 0);
        self.marches(1, 3, 1, 0, 1, 7, 1, "planks_stairs"); self.air(1, 7, 6, 1, 7, 8); self.r(2, 8, 8, "balustrade_wood", 1);
        // l'étage : le couloir (w 8 et 9), les chambres du fond (cloisons u 2, 8, 13 ; murs w 7), sur rue (murs w 10 ;
        // cloisons u 7 et 13) : la salle commune au milieu, les bains au nord-est
        self.bx(2, 8, 1, 2, 12, 7, "plaster"); self.bx(3, 8, 7, l - 2, 12, 7, "plaster"); for u in [8, 13] { self.bx(u, 8, 1, u, 12, 6, "plaster"); } for u in [5, 10, 16] { self.air(u, 8, 7, u, 9, 7); }
        self.bx(1, 8, 10, l - 2, 12, 10, "plaster"); for u in [7, 13] { self.bx(u, 8, 11, u, 12, fw - 1, "plaster"); } for u in [4, 10, 16] { self.air(u, 8, 10, u, 9, 10); }
        self.bx(1, 8, 1, 1, 12, 5, "plaster"); let t = (0, fw, 13, 17); for (a, b, c, e) in [(1, 1, 1, 5), (2, 1, 2, 7), (3, 7, l - 2, 7), (8, 1, 8, 6), (13, 1, 13, 6), (1, 10, l - 2, 10), (7, 11, 7, fw - 1), (13, 11, 13, fw - 1)] { self.sous_toit(a, b, c, e, 13, t, "plaster"); }
        for (u0, u1) in [(3, 7), (9, 12)] { for (k, u) in [u0, u1].into_iter().enumerate() { self.n(u, 8, 1, "bed"); self.n(u, 8, 2, "bed_foot"); self.r(u + if k == 0 { 1 } else { -1 }, 8, 1, "chest", 0); } }
        self.r(15, 8, 1, "cauldron", 0); self.r(17, 8, 1, "cauldron", 0); self.r(16, 8, 1, "bucket", 0); self.r(19, 8, 3, "cupboard", 1);
        for (u0, u1) in [(1, 6), (14, 19)] { for u in [u0, u1] { self.n(u, 8, 13, "bed"); self.n(u, 8, 14, "bed_foot"); } self.r(u0 + 1, 8, 14, "chest", 0); self.r(u1 - 1, 8, 14, "chest", 0); }
        for u in 9..=11 { self.r(u, 8, 12, "table", 0); } for u in 9..=11 { if u != 10 { self.r(u, 8, 11, "chair", 2); } self.r(u, 8, 13, "chair", 0); } self.r(10, 9, 12, "candle", 0);
        for (u, w, f) in [(5, 6, 2), (10, 6, 2), (16, 6, 2), (4, 11, 0), (10, 14, 2), (16, 11, 0), (12, 9, 2)] { self.r(u, 10, w, "wall_lantern", f); }
    }

    /// B27 — Halle marchande (29 × 23 × 15). Un seul grand volume : les murs à arcades (couches 1 à 11) rythmés de piles de
    /// pierre de taille, une vitrine marchande dans chaque travée sous son auvent ; l'entrée principale au sud et deux
    /// entrées latérales ; la voûte de tuiles en berceau (12 à 15) et sa verrière à nervures de bois, les entraits de la
    /// charpente ; quatre tours d'angle coiffées d'or. Dedans : l'allée centrale, seize étals sous leurs toiles, le parterre
    /// du milieu. Variantes : généraliste (A, vert d'eau), alimentaire (B, rouge), artisanal (C, bleu). Planche ee7f5a38.
    fn b27(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (29, 23); let fw = d - 2; let pr = d - 1;
        let toit = match var { Var::A => "roof_tiles_teal", Var::B => "roof_tiles", Var::C => "roof_tiles_blue" };
        let auvents = ["awning_red", "awning_blue", "awning_green", "awning_teal"]; let toiles = ["wool_red", "wool_blue", "wool_green", "wool_yellow", "wool_purple"];
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "polished_stone"); self.bx(13, 0, 1, 15, 0, fw, "setts"); self.bx(1, 0, 10, l - 2, 0, 11, "setts");
        self.murs(0, 0, l - 1, fw, 1, 11, &p);
        // les travées des façades (sud et nord : piles tous les 4 en u ; ouest et est : tous les 4 en w) : la vitrine (2 à
        // 4), l'arc, une petite baie haute (8, 9) ; l'auvent dehors
        for u in 1..l - 1 { let k = u % 4; for (w, f, dw) in [(fw, 0u8, 1), (0, 2, -1)] { if k == 0 { self.bx(u, 1, w, u, 11, w, p.taille); continue; }
            self.fenetre(u, 2, w, 3, f); if k == 2 { self.r(u, 5, w, "window_arched", f); self.fenetre(u, 8, w, 2, f); } if w == fw { self.r(u, 4, w + dw, auvents[(u / 4) as usize % 4], 0); } } }
        for w in 1..fw { let k = w % 4; for (u, f) in [(0, 3u8), (l - 1, 1)] { if k == 1 { self.bx(u, 1, w, u, 11, w, p.taille); continue; } self.fenetre(u, 2, w, 3, f); if k == 3 { self.r(u, 5, w, "window_arched", f); self.fenetre(u, 8, w, 2, f); } } }
        // l'entrée principale (u 13 à 15) : la baie haute de 7, les deux portes ouvertes, l'arc, le fronton et ses bannières ;
        // les entrées latérales (w 10 et 11)
        self.air(13, 1, fw, 15, 7, fw); self.porte_ouverte(13, 1, fw, 0); self.porte_ouverte(15, 1, fw, 0); for u in 13..=15 { self.r(u, 8, fw, "stone_arch", 0); }
        self.air(13, 4, pr, 15, 4, pr); for u in [12, 16] { for v in 6..=9 { self.r(u, v, pr, if var == Var::B { "banner_red" } else { "banner_violet" }, 0); } } self.r(14, 10, pr, "wall_lantern", 0);
        for u in [0, l - 1] { self.air(u, 1, 10, u, 4, 11); self.bx(u, 5, 10, u, 5, 11, p.taille); }
        // la corniche, les chaînes d'angle
        self.corniche(0, l - 1, 11, pr, p.fin);
        // la voûte en berceau (le profil suit un demi-cercle aplati de 12 à 15) : des marches de tuiles où le profil monte, la
        // verrière au milieu, nervurée de bois tous les 4 ; les tympans des deux bouts ; les entraits de la charpente
        let h = |w: i32| 12 + (3.6 * (std::f64::consts::PI * (w as f64 + 0.5) / d as f64).sin()).floor() as i32;
        let esc = format!("{toit}_stairs");
        for u in 0..l { for w in 0..d { let y = h(w); let (avant, apres) = (if w > 0 { h(w - 1) } else { y - 1 }, if w + 1 < d { h(w + 1) } else { y - 1 });
            let n: String = if apres > y { esc.clone() } else if avant > y { esc.clone() } else if (8..=d - 9).contains(&w) && u % 4 != 0 && u > 0 && u < l - 1 { "aether_glass".into() } else if (8..=d - 9).contains(&w) { "planks_dark".into() } /* (planche : une verrière étroite au faîte, les tuiles dominent la voûte) */ else { toit.into() };
            let f = if apres > y { 0 } else { 2 }; self.r(u, y, w, &n, f);
            if u == 0 || u == l - 1 { for v in 12..y { self.n(u, v, w, p.mur); } } } }
        for u in (4..l - 1).step_by(4) { self.bx(u, 12, 2, u, 12, d - 3, "oak_beam_z"); }
        // les tours d'angle (3 × 3) : pierre de taille jusqu'à 13, créneaux, une boule d'or
        for (u0, w0) in [(0, 0), (l - 3, 0), (0, fw - 2), (l - 3, fw - 2)] { self.bx(u0, 12, w0, u0 + 2, 13, w0 + 2, p.taille); self.parapet(u0, w0, u0 + 2, w0 + 2, 14, &p);
            for (u, w) in [(u0 + 1, w0), (u0, w0 + 1), (u0 + 2, w0 + 1), (u0 + 1, w0 + 2)] { self.n(u, 14, w, &format!("{}_slab", p.mur)); } self.n(u0 + 1, 14, w0 + 1, "aether_gold"); self.n(u0 + 1, 15, w0 + 1, "aether_gold_slab"); }
        // le fronton au-dessus de l'entrée : un pignon de pierre (11 à 17), l'emblème d'or
        for (k, v) in (12..=14).enumerate() { let k = k as i32; for u in 11 + k..=17 - k { self.n(u, v, pr, p.taille); } } self.n(14, 15, pr, "aether_gold");
        // dedans : seize étals sous leurs toiles (poteaux, toile de laine, tables et marchandise), le parterre du milieu, les
        // réserves d'angle, les bannières pendues aux entraits
        let biens = ["bread_basket", "sack", "bottles", "books_pile", "crate", "candle"];
        for (i, cu) in [4, 8, 19, 23].into_iter().enumerate() { for (j, cw) in [4, 8, 14, 18].into_iter().enumerate() { let k = i * 4 + j;
            for u in [cu - 1, cu + 2] { self.bx(u, 1, cw, u, 2, cw, "oak_post"); } for u in cu - 1..=cu + 2 { self.n(u, 3, cw, toiles[k % toiles.len()]); }
            for du in 0..2 { self.r(cu + du, 1, cw, "table", 0); self.r(cu + du, 2, cw, biens[(k + du as usize) % biens.len()], 0); } self.r(cu, 1, cw + 1, "stool", 0); } }
        self.bx(12, 1, 13, 16, 1, 15, "grass"); for (u, w) in [(12, 13), (14, 13), (16, 13), (12, 15), (14, 15), (16, 15)] { self.r(u, 2, w, "flower_pot", 0); } self.r(14, 2, 14, "potted_fern", 0);
        for (u, w) in [(1, 1), (2, 1), (1, 2), (l - 2, 1), (l - 3, 1), (l - 2, 2), (1, fw - 1), (l - 2, fw - 1)] { self.r(u, 1, w, if (u + w) % 2 == 0 { "crate" } else { "barrel" }, 0); } self.r(1, 2, 1, "sack", 0); self.r(l - 2, 2, 1, "sack", 0);
        if var != Var::B { for u in [8, 20] { for v in 10..=11 { self.r(u, v, 11, "banner_violet", 0); } } }
    }

    /// B28 — Entrepôt commercial (19 × 15 × 12). Le magasin à pans de bois (u 3 à 15) dont le pignon donne sur la rue :
    /// soubassement de pierre (couche 1), enduit et poteaux (2 à 5), le toit à deux pans (faîte selon w, 6 à 12), le grand
    /// portail aux battants ouverts, le grenier au fond (6) et son échelle ; à l'ouest la cour et la grue, sa caisse au bout
    /// de la chaîne ; à l'est le quai de chargement couvert sur ses piles de pierre. Planche 4cbf9fa6.
    fn b28(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (19, 15); let fw = d - 2; let pr = d - 1; let (u0, u1) = (3, 15);
        let (toit, bande) = match var { Var::A => ("roof_tiles", "wool_red"), Var::B => ("roof_tiles_blue", "wool_blue"), Var::C => ("mossy_roof_tiles", "wool_green") }; // (planche : la toile du quai rayée de rouge franc et de blanc)
        self.bx(0, 0, 0, l - 1, 0, d - 1, "setts"); self.bx(u0, 0, 0, u1, 0, fw, "stone_bricks"); self.bx(u0 + 1, 0, 1, u1 - 1, 0, fw - 1, "planks");
        self.murs_m(u0, 0, u1, fw, 1, 1, "stone_bricks", "stone_bricks"); self.murs_m(u0, 0, u1, fw, 2, 5, "plaster", "planks_dark");
        for u in (u0..=u1).step_by(3) { for w in [0, fw] { self.bx(u, 2, w, u, 5, w, "planks_dark"); } } for w in (0..=fw).step_by(3) { for u in [u0, u1] { self.bx(u, 2, w, u, 5, w, "planks_dark"); } } self.bx(u0, 5, 0, u1, 5, 0, "planks_dark"); self.bx(u0, 5, fw, u1, 5, fw, "planks_dark");
        self.toit_w(u0, u1, 0, pr, 6, toit, Some(("plaster", &[0, fw])), 12); for w in [0, fw] { for v in [8, 9] { self.r(9, v, w, "window", 0); } self.bx(9, 6, w, 9, 7, w, "planks_dark"); }
        self.bx(13, 8, 3, 13, 11, 3, "stone_bricks"); self.n(13, 12, 3, "chimney_pot"); /* (la souche de pierre grise de la planche) */
        // le portail : la baie (u 8 à 10, couches 1 à 3), les battants ouverts, le linteau, les marches ; la bannière, les lanternes
        self.air(8, 1, fw, 10, 3, fw); self.porte_ouverte(8, 1, fw, 0); self.porte_ouverte(10, 1, fw, 0); self.bx(8, 4, fw, 10, 4, fw, "planks_dark"); for u in 8..=10 { self.r(u, 0, pr, "stone_bricks_stairs", 2); }
        for v in 4..=5 { self.r(9, v, pr, if var == Var::B { "banner_blue" } else { "banner_red" }, 0); } for u in [7, 11] { self.r(u, 2, pr, "wall_lantern", 0); }
        for u in [5, 13] { self.fenetre(u, 3, fw, 2, 0); self.appui(u, 3, pr, p.fin); } for w in [4, 10] { self.fenetre(u0, 3, w, 2, 3); }
        // le grenier au fond (couche 6) et son échelle contre le mur nord
        self.bx(u0 + 1, 6, 1, u1 - 1, 6, 6, "planks"); for v in 1..=7 { self.r(7, v, 1, "ladder", 2); }
        // la cour et la grue : le mât, la flèche, la chaîne, la caisse ; les piles de caisses et de tonneaux
        self.bx(1, 1, 10, 1, 7, 10, "oak_log"); self.bx(1, 7, 11, 1, 7, pr, "oak_beam_z"); self.n(1, 6, 11, "oak_post_diag_2"); self.bx(1, 5, pr, 1, 6, pr, "chain"); self.n(1, 4, pr, "crate");
        for (u, w, h) in [(0, 2, 2), (1, 2, 1), (0, 3, 1), (2, 5, 1), (0, 7, 2), (1, 7, 1), (2, 12, 1), (0, 13, 1)] { for v in 1..=h { self.n(u, v, w, if (u + w + v) % 2 == 0 { "crate" } else { "barrel" }); } }
        // le quai de l'est : le plancher (couche 1) sur ses piles de pierre, les poteaux, la toiture rayée, les baies de
        // chargement dans le mur du magasin, les marches, les marchandises
        self.air(u1 + 1, 0, 1, l - 1, 0, fw - 1); for w in (1..fw).step_by(3) { for u in [u1 + 1, l - 1] { self.n(u, 0, w, "stone_bricks"); } } self.bx(u1 + 1, 1, 1, l - 1, 1, fw - 1, "planks");
        for w in [1, 4, 7, 10, fw - 1] { self.bx(l - 1, 2, w, l - 1, 4, w, "oak_post"); } for w in 1..=fw { for u in u1 + 1..l { self.n(u, 5, w, if w % 2 == 0 { bande } else { "planks_white" }); } }
        for w in [4, 9] { self.air(u1, 2, w, u1, 3, w + 1); } for u in u1 + 1..l { self.r(u, 0, fw, "planks_stairs", 2); }
        for (u, w) in [(17, 2), (18, 3), (16, 7), (18, 8), (17, 11)] { self.n(u, 2, w, if w % 2 == 0 { "crate" } else { "barrel" }); }
        // dedans : les piles de caisses, de tonneaux et de sacs, les étagères ; au grenier les sacs et les ballots de foin
        for (u, w, h) in [(5, 2, 2), (6, 2, 2), (5, 3, 1), (12, 2, 2), (13, 2, 1), (12, 3, 2), (5, 9, 1), (6, 10, 2), (12, 9, 1), (13, 10, 2), (13, 11, 1)] { for v in 1..=h { self.n(u, v, w, if (u + w) % 3 == 0 { "barrel" } else { "crate" }); } }
        for (u, w) in [(8, 4), (10, 4), (7, 7)] { self.r(u, 1, w, "sack", 0); } for w in 6..=8 { self.r(u1 - 1, 2, w, "wall_shelf", 1); } self.r(u1 - 1, 1, 6, "chest", 1);
        for (u, w) in [(6, 2), (7, 2), (11, 3), (12, 2)] { self.n(u, 7, w, if u % 2 == 0 { "hay_bale" } else { "sack" }); } self.r(9, 4, 12, "wall_lantern", 2);
    }

    /// B29 — Forge (15 × 13 × 11). À l'ouest la boutique close (murs de pierre, couches 1 à 4) et sa porte ; à l'est la
    /// halle ouverte sur la rue et sur le flanc, sous la charpente : le foyer de pierre et sa grande souche, l'enclume, la
    /// meule, le bac de trempe, le râtelier d'outils ; le toit à deux pans (5 à 11) déborde sur le perron. Variantes : forge
    /// commune (A, tuiles rouges), forge d'armes (B, ardoise), forge de campagne (C, tuiles moussues). Planche bed2cd26.
    fn b29(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (15, 13); let fw = d - 2; let pr = d - 1; let e = 7; // la boutique : u 0 à 7
        let (toit, banniere) = match var { Var::A => ("roof_tiles", "banner_red"), Var::B => ("roof_tiles_blue", "banner_blue"), Var::C => ("mossy_roof_tiles", "banner_green") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "stone_bricks"); self.bx(1, 0, 1, e - 1, 0, fw - 1, "planks"); self.bx(e + 1, 0, 1, l - 2, 0, fw - 1, "setts");
        // la boutique : murs de pierre, angles de bois ; la halle : le mur du fond, les poteaux, les poutres
        self.murs_m(0, 0, e, fw, 1, 4, "stone_bricks", "planks_dark"); self.bx(e + 1, 1, 0, l - 1, 4, 0, "stone_bricks");
        for (u, w) in [(11, fw), (l - 1, fw), (l - 1, 4), (l - 1, 8), (l - 1, 0)] { self.bx(u, 0, w, u, 0, w, "stone_bricks"); self.bx(u, 1, w, u, 4, w, "oak_post"); }
        self.bx(0, 5, 0, l - 1, 5, 0, "planks_dark"); self.bx(0, 5, fw, l - 1, 5, fw, "planks_dark"); self.bx(l - 1, 5, 0, l - 1, 5, fw, "planks_dark"); self.bx(0, 5, 0, 0, 5, fw, "planks_dark");
        self.toit_u(0, l - 1, 0, pr, 5, toit, Some("plaster"), 11); self.sous_toit(e, 1, e, fw - 1, 5, (0, pr, 5, 11), "plaster"); for w in [4, 8] { self.bx(0, 6, w, 0, 8, w, "planks_dark"); self.bx(l - 1, 6, w, l - 1, 8, w, "planks_dark"); } self.r(0, 7, 6, "window", 1); self.r(l - 1, 7, 6, "window", 1);
        // le foyer : la hotte de pierre au fond de la halle, le feu, la grande souche qui perce le toit
        self.bx(10, 1, 1, 12, 3, 2, "stone_bricks"); self.air(11, 1, 2, 11, 2, 2); self.r(11, 1, 2, "furnace_lit", 0); self.r(11, 1, 1, "magma", 0); self.bx(10, 4, 1, 12, 10, 2, "stone_bricks"); self.n(11, 11, 1, "chimney_pot");
        // la halle : l'enclume, la meule, le bac de trempe, l'établi, le râtelier d'outils et celui des armes, le charbon
        self.r(10, 1, 6, "anvil", 0); self.r(13, 1, 8, "grindstone", 1); self.r(13, 1, 2, "cauldron", 0); self.r(8, 1, 3, "workbench", 0); self.r(9, 2, 1, "tool_rack", 0); self.r(8, 2, 1, "weapon_rack", 0); self.r(13, 1, 5, "barrel", 0); self.r(8, 1, 7, "crate", 0); self.r(9, 1, 9, "log_pile", 0);
        // la boutique : la porte sous son arc et sa marche, la fenêtre à volets et sa jardinière, l'enseigne, la bannière, la
        // lanterne, les tonneaux fleuris ; dedans le comptoir, les armes exposées, le coffre
        self.porte(6, 1, fw, 0); self.r(6, 3, fw, "stone_arch", 0); self.r(6, 0, pr, "stone_bricks_stairs", 2); self.chaines(0, e, 1, 4, pr, p.fin);
        self.fenetre_volets(3, 2, fw, 2, &p); self.r(3, 1, pr, p.fleurs, 0); self.r(1, 4, pr, "hanging_sign", 0); for v in 2..=4 { self.r(e, v, pr, banniere, 0); } self.r(5, 3, pr, "wall_lantern", 0);
        for u in [1, 5] { self.r(u, 1, pr, "barrel", 0); self.r(u, 2, pr, "potted_fern", 0); }
        for u in 2..=4 { self.r(u, 1, 6, "table", 0); } self.r(3, 1, 5, "stool", 0); for w in 2..=8 { self.r(1, 2, w, "weapon_rack", 3); } self.r(6, 1, 1, "chest", 0); self.r(2, 2, 6, "candle", 0); for w in [3, 7] { self.fenetre(0, 2, w, 2, 3); } self.fenetre(3, 2, 0, 2, 2);
        self.r(4, 3, 1, "wall_lantern", 0); self.r(9, 3, 1, "wall_lantern", 0);
    }

    /// B30 — Atelier artisanal (11 × 13 × 9). Un seul niveau (murs 1 à 4) sous un toit à deux pans dont le pignon donne sur
    /// la rue (faîte selon w, 5 à 9) ; l'atelier : établis, étagères, enclume au milieu, tapis ; dehors l'établi de vente
    /// sous l'auvent rayé, l'enseigne. Variantes de la planche : tailleur (A, tissus), menuisier (B, bois), alchimiste (C,
    /// potions). Planche 6237b15f.
    fn b30(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (11, 13); let fw = d - 2; let pr = d - 1;
        let (auvent, banniere) = match var { Var::A => ("awning_blue", "banner_violet"), Var::B => ("awning_red", "banner_red"), Var::C => ("awning_red", "banner_violet") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "stone_bricks"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "polished_stone");
        // (planche : un soubassement de pierre grise de deux assises, puis l'enduit entre les poteaux de chêne)
        self.murs_m(0, 0, l - 1, fw, 1, 2, "stone_bricks", "stone_bricks"); self.murs_m(0, 0, l - 1, fw, 3, 4, p.mur, "planks"); self.bx(0, 4, 0, l - 1, 4, 0, "planks"); self.bx(0, 4, fw, l - 1, 4, fw, "planks");
        for w in [4, 8] { for u in [0, l - 1] { self.bx(u, 2, w, u, 4, w, "planks"); } }
        self.toit_w(0, l - 1, 0, pr, 5, "roof_tiles", Some(("plaster", &[0, fw])), 9); for w in [0, fw] { self.bx(5, 5, w, 5, 6, w, "planks"); self.r(5, 7, w, "window", 0); }
        self.bx(8, 7, 8, 8, 8, 8, "stone_bricks"); self.n(8, 9, 8, "chimney_pot");
        // la façade : la porte, sa marche, la fenêtre de gauche et sa lanterne, l'enseigne, la vitrine sous l'auvent rayé, l'établi
        // de vente devant, les tonneaux fleuris ; les chaînes d'angle
        self.chaines(0, l - 1, 1, 4, pr, p.fin); self.porte(5, 1, fw, 0); self.r(5, 0, pr, "stone_bricks_stairs", 2);
        self.fenetre(2, 2, fw, 2, 0); self.r(3, 3, pr, "wall_lantern", 0); self.r(1, 4, pr, "hanging_sign", 0); for u in 7..=9 { self.fenetre(u, 2, fw, 2, 0); self.r(u, 4, pr, auvent, 0); } self.r(8, 1, pr, "table", 0); self.r(8, 2, pr, if var == Var::C { "bottles" } else { "crate" }, 0); self.r(2, 1, pr, "barrel", 0); self.r(2, 2, pr, "potted_fern", 0);
        // dedans : les établis le long des murs, les étagères, l'enclume, le tapis, la bannière de la maison ; ce qui se fait
        // dans chaque variante
        for u in 2..=8 { self.r(u, 2, 1, "wall_shelf", 0); } for u in [2, 3, 7, 8] { self.r(u, 1, 1, "workbench", 0); } self.r(5, 1, 1, "chest", 0); for w in 3..=9 { if w != 6 { self.r(1, 1, w, "table", 0); } } self.r(9, 1, 3, "barrel", 0); self.r(9, 1, 4, "barrel", 0);
        self.r(5, 1, 5, "anvil", 0); for w in 6..=8 { self.r(5, 1, w, "carpet_red", 0); } for v in 2..=3 { self.r(9, v, 6, banniere, 1); }
        match var { Var::A => { self.r(9, 1, 8, "loom", 1); self.r(9, 1, 9, "spinning_wheel", 1); for w in [3, 5] { self.r(1, 2, w, "wool_blue", 0); } self.r(1, 2, 8, "wool_purple", 0); }
            Var::B => { self.r(9, 1, 8, "sawhorse", 1); self.r(9, 1, 9, "log_pile", 0); for w in [3, 5, 8] { self.r(1, 2, w, "planks_slab", 0); } }
            Var::C => { self.r(9, 1, 8, "cauldron", 0); self.r(9, 1, 9, "potted_fern", 0); for w in [3, 5, 8] { self.r(1, 2, w, "bottles", 0); } self.r(5, 2, 5, "crystal_violet_point_up_1", 0); } }
        for u in [3, 7] { self.fenetre(u, 2, 0, 2, 2); } for w in [3, 9] { self.fenetre(0, 2, w, 2, 3); self.fenetre(l - 1, 2, w, 2, 1); } self.r(3, 3, 10, "wall_lantern", 2);
    }

    /// B31 — Atelier de précision (13 × 11 × 10). Rez-de-chaussée de pierre (couches 1 à 4) : l'atelier d'assemblage, ses
    /// établis et sa grande roue dentée ; l'étage sous les combles (5 ; murs bas en 6) : l'étude et le calibrage ; le toit
    /// (7 à 10) et ses deux pignons sur rue ; l'auvent du petit établi de devant. Variantes de la planche : horlogerie (A),
    /// optique (B), alchimique (C). Planches a7014e93, d90e5825.
    fn b31(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (13, 11); let fw = d - 2; let pr = d - 1; let toit = "roof_tiles";
        self.bx(0, 0, 0, l - 1, 0, d - 1, "stone_bricks"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "planks");
        self.murs_m(0, 0, l - 1, fw, 1, 4, "stone_bricks", p.taille); self.dalle(0, 0, l - 1, fw, 5, &p, "planks"); self.bx(0, 5, 0, l - 1, 5, 0, "planks"); self.bx(0, 5, fw, l - 1, 5, fw, "planks");
        self.murs_m(0, 0, l - 1, fw, 6, 6, "planks", "planks");
        self.toit_u(0, l - 1, 0, pr, 7, toit, Some("planks"), 10);
        for u0 in [1, 7] { self.pignon_toit(u0, u0 + 4, 6, pr, 7, toit, Some(("plaster", &[fw])), 10, Some((7, pr, 10))); self.fenetre(u0 + 2, 7, fw, 2, 0); self.r(u0 + 2, 6, pr, p.fleurs, 0); }
        self.bx(9, 8, 2, 9, 9, 2, "stone_bricks"); self.n(9, 10, 2, "chimney_pot");
        // l'escalier contre le mur est (vers le nord), sa trémie, son garde-corps
        self.marches(11, 8, 1, 0, -1, 5, 1, "planks_stairs"); self.air(11, 5, 5, 11, 5, 7); for w in 5..=7 { self.r(10, 6, w, "balustrade_wood", 1); }
        // la façade : la porte sous l'arc de pierre et sa marche, la bannière à la roue dentée, les fenêtres, les lanternes, la
        // jardinière fleurie ; l'auvent rouge du petit établi ; le relief : chaînes, appuis
        self.chaines(0, l - 1, 1, 4, pr, p.fin); self.porte(6, 1, fw, 0); self.r(6, 3, fw, "stone_arch", 0); for u in [5, 7] { self.r(u, 1, pr, p.taille, 0); self.r(u, 2, pr, &format!("{}_column", p.fin), 0); } self.r(6, 0, pr, "stone_bricks_stairs", 2);
        for v in 2..=4 { self.r(4, v, pr, "banner_violet", 0); } for u in [9, 10] { self.fenetre(u, 2, fw, 2, 0); self.appui(u, 2, pr, p.fin); } self.r(9, 1, pr, p.fleurs, 0); self.r(11, 3, pr, "wall_lantern", 0); self.r(8, 3, pr, "wall_lantern", 0);
        self.fenetre(2, 2, fw, 2, 0); for u in 1..=3 { self.r(u, 4, pr, "awning_red", 0); } self.r(2, 1, pr, "table", 0); self.r(2, 2, pr, "candle", 0); self.r(1, 1, pr, "crate", 0);
        for u in [3, 9] { self.fenetre(u, 2, 0, 2, 2); } for w in [3, 6] { self.fenetre(0, 2, w, 2, 3); self.fenetre(l - 1, 2, w, 2, 1); self.r(0, 7, w + 1, "window", 1); self.r(l - 1, 7, w + 1, "window", 1); }
        // le rez-de-chaussée : les établis, la grande roue dentée (cadran), la table d'assemblage, les étagères ; l'étage : la
        // table d'étude sur le tapis violet, les bibliothèques, l'instrument de la variante
        for u in 2..=8 { self.r(u, 2, 1, "wall_shelf", 0); } for u in [2, 3, 4] { self.r(u, 1, 1, "workbench", 0); } self.r(6, 1, 4, "table", 0); self.r(7, 1, 4, "table", 0); self.r(6, 1, 3, "stool", 0); self.r(6, 2, 4, "candle", 0);
        self.r(1, 3, 6, "clock_face", 3); self.r(1, 1, 6, "chest", 3); self.r(9, 1, 1, "barrel", 0); self.r(4, 3, 8, "wall_lantern", 2);
        for (u, w) in [(4, 3), (5, 3), (4, 4), (5, 4), (6, 3), (6, 4)] { self.r(u, 6, w, "carpet_violet", 0); } self.r(5, 6, 6, "table", 0); self.r(6, 6, 6, "table", 0); self.r(5, 7, 6, "books_pile", 0); self.r(5, 6, 7, "chair", 0);
        for u in 1..=4 { self.n(u, 6, 1, "bookshelf"); } self.r(8, 6, 2, "chest", 0);
        match var { Var::A => { self.r(1, 6, 4, "clock_face", 3); self.r(9, 6, 1, "clock_face", 0); }
            Var::B => { self.bx(8, 6, 6, 8, 6, 6, "oak_post"); self.r(8, 7, 6, "oak_log_x", 0); self.r(9, 7, 6, "oak_log_x", 0); }
            Var::C => { self.r(8, 6, 6, "cauldron", 0); self.r(9, 6, 2, "crystal_violet_point_up_1", 0); self.r(6, 7, 6, "bottles", 0); } }
    }

    /// B32 — Manufacture (23 × 19 × 15). Le grand atelier de production : rez-de-chaussée de pierre (couches 1 à 5), les
    /// machines (métiers, cuves, forges légères) ; l'étage à pans de bois (7 à 10) : finition et contrôle ; le toit (11 à 15)
    /// et ses trois pignons sur rue ; à l'ouest la roue à aubes dans son canal. Variantes de la planche : textile (A),
    /// armement (B), alchimique (C). Planches 925501b8, d90e5825.
    fn b32(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (23, 19); let fw = d - 2; let pr = d - 1; let u0 = 2; let toit = "roof_tiles";
        let (banniere, auvent) = match var { Var::A => ("banner_violet", "awning_violet"), Var::B => ("banner_red", "awning_red"), Var::C => ("banner_green", "awning_green") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "stone_bricks"); self.bx(u0 + 1, 0, 1, l - 2, 0, fw - 1, "planks");
        self.murs_m(u0, 0, l - 1, fw, 1, 5, "stone_bricks", p.taille); self.dalle(u0, 0, l - 1, fw, 6, &p, "planks"); self.bx(u0, 6, 0, l - 1, 6, 0, "planks"); self.bx(u0, 6, fw, l - 1, 6, fw, "planks");
        self.murs_m(u0, 0, l - 1, fw, 7, 10, "plaster", "planks"); for u in (u0..l).step_by(4) { for w in [0, fw] { self.bx(u, 7, w, u, 10, w, "planks"); } } for w in [4, 8, 12] { for u in [u0, l - 1] { self.bx(u, 7, w, u, 10, w, "planks"); } }
        self.toit_u(u0, l - 1, 0, pr, 11, toit, Some("plaster"), 15);
        for a in [4, 10, 16] { self.pignon_toit(a, a + 4, 12, pr, 11, toit, Some(("plaster", &[fw])), 15, Some((11, pr, 15))); self.fenetre(a + 2, 11, fw, 2, 0); }
        for u in [6, 12, 18] { self.bx(u, 13, 2, u, 14, 2, "stone_bricks"); self.n(u, 15, 2, "chimney_pot"); }
        // la roue à aubes : le canal (u 0 et 1), la roue dans le plan w-v (rayon 4), son axe dans le mur
        self.bx(0, 0, 1, 1, 0, fw, "water"); let (cw, cv) = (9, 4);
        for w in cw - 4..=cw + 4 { for v in 0..=cv + 4 { let (dw, dv) = ((w - cw) as f64, (v - cv) as f64); let r = (dw * dw + dv * dv).sqrt(); if (3.0..=4.4).contains(&r) || ((dw == 0.0 || dv == 0.0) && r < 3.0) { self.n(0, v.max(1), w, if (w + v) % 2 == 0 { "planks" } else { "planks" }); } } }
        self.n(1, cv, cw, "oak_log_x"); for w in [1, fw] { self.bx(0, 1, w, 1, 1, w, "stone_bricks"); }
        // la façade : le grand portail en arc (u 10 à 12) et ses battants ouverts, les marches, deux bannières à la roue
        // dentée, la lanterne, l'auvent rayé de l'est et ses caisses ; les fenêtres des deux niveaux ; le relief
        self.cordon(u0, l - 1, 6, pr, "planks"); self.chaines(u0, l - 1, 1, 5, pr, p.fin);
        self.air(10, 1, fw, 12, 4, fw); self.porte_ouverte(10, 1, fw, 0); self.porte_ouverte(12, 1, fw, 0); for u in 10..=12 { self.r(u, 5, fw, "stone_arch", 0); self.r(u, 0, pr, "stone_bricks_stairs", 2); }
        for u in [7, 15] { for v in 3..=5 { self.r(u, v, pr, banniere, 0); } } self.r(9, 3, pr, "wall_lantern", 0); self.r(13, 3, pr, "wall_lantern", 0);
        for u in 17..=20 { self.r(u, 4, pr, auvent, 0); self.fenetre(u, 2, fw, 2, 0); } for (u, h) in [(17, 2), (18, 1), (20, 1)] { for v in 1..=h { self.n(u, v, pr, "crate"); } }
        for u in [4, 5] { self.fenetre(u, 2, fw, 2, 0); self.r(u, 1, pr, p.fleurs, 0); } for u in [4, 8, 12, 16, 20] { self.fenetre(u, 8, fw, 2, 0); self.appui(u, 8, pr, p.fin); }
        for u in [5, 11, 17] { self.fenetre(u, 2, 0, 2, 2); self.fenetre(u, 8, 0, 2, 2); } for w in [3, 7, 11, 15] { self.fenetre(l - 1, 2, w, 2, 1); self.fenetre(l - 1, 8, w, 2, 1); }
        // l'escalier contre le mur est (vers le nord), sa trémie
        self.marches(l - 2, 14, 1, 0, -1, 6, 1, "planks_stairs"); self.air(l - 2, 6, 10, l - 2, 6, 13); for w in 10..=13 { self.r(l - 3, 7, w, "balustrade_wood", 1); }
        // le rez-de-chaussée : cinq machines le long du mur nord (selon la variante), deux rangées d'établis, la réserve ;
        // l'étage : les tables de finition, les tapis, les étagères, les bannières
        let machine = match var { Var::A => "loom", Var::B => "furnace_lit", Var::C => "cauldron" };
        for u in [4, 7, 10, 13, 16] { self.r(u, 1, 1, machine, 0); self.r(u + 1, 1, 1, if var == Var::A { "spinning_wheel" } else { "barrel" }, 0); self.r(u, 3, 1, "wall_lantern", 0); }
        for w in [6, 10] { for u in 5..=15 { if u % 3 != 1 { self.r(u, 1, w, if var == Var::B && u % 3 == 0 { "anvil" } else { "workbench" }, 0); } } } for w in 3..=13 { if w % 2 == 1 { self.r(u0 + 1, 1, w, "crate", 0); } else { self.r(u0 + 1, 1, w, "barrel", 0); } }
        for w in [4, 9, 14] { for u in 6..=14 { if u % 2 == 0 { self.r(u, 7, w, "table", 0); } } } for w in 4..=14 { self.r(17, 7, w, if var == Var::A { "carpet_violet" } else { self.tapis(var) }, 0); } for u in 4..=16 { if u % 2 == 0 { self.n(u, 7, 1, "bookshelf"); } }
        for v in 8..=9 { self.r(10, v, 1, banniere, 0); }
    }

    /// B33 — Atelier d'automates (19 × 17 × 14). Le hall d'assemblage derrière le grand arc de la façade, où se dresse un
    /// automate ; la porte de la maison à l'ouest, sous la vigne ; le palan de l'est et sa caisse ; l'étage (7 à 9) : le
    /// bureau de l'ingénieur, les tables de plans, les archives ; le toit (10 à 14), le grand pignon central et sa roue
    /// dentée d'or, le petit pignon de l'ouest. Variantes de la planche : de guilde (A), arcanique (B, cristaux), nain (C,
    /// pierre massive). Planches 443fef0b, d90e5825.
    fn b33(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (19, 17); let fw = d - 2; let pr = d - 1;
        let (toit, mur, banniere, corps) = match var { Var::A => ("roof_tiles", p.mur, "banner_violet", "copper_roof"), Var::B => ("roof_tiles_violet", "stone_bricks", "banner_blue", "aether_glass"), Var::C => ("roof_tiles", "stone_bricks", "banner_red", "copper_roof") };
        self.bx(0, 0, 0, l - 1, 0, d - 1, "stone_bricks"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "planks");
        self.murs_m(0, 0, l - 1, fw, 1, 5, mur, p.taille); self.dalle(0, 0, l - 1, fw, 6, &p, "planks"); self.bx(0, 6, 0, l - 1, 6, 0, "planks"); self.bx(0, 6, fw, l - 1, 6, fw, "planks");
        self.murs_m(0, 0, l - 1, fw, 7, 9, if var == Var::C { "stone_bricks" } else { "plaster" }, "planks");
        self.toit_u(0, l - 1, 0, pr, 10, toit, Some("plaster"), 14);
        self.pignon_toit(5, 13, 8, pr, 10, toit, Some(("plaster", &[fw])), 14, Some((10, pr, 14))); self.pignon_toit(0, 4, 11, pr, 10, toit, Some(("plaster", &[fw])), 14, Some((10, pr, 14)));
        self.fenetre(2, 10, fw, 1, 0); for (u, w) in [(3, 3), (15, 3)] { self.bx(u, 12, w, u, 13, w, "stone_bricks"); self.n(u, 14, w, "chimney_pot"); }
        // la roue dentée d'or du grand pignon (sur le rang du perron) : la couronne, les dents, le moyeu
        for (du, dv) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (0, -2)] { self.n(9 + du, 12 + dv, pr, "aether_gold"); }
        // le grand arc du hall (u 7 à 11, couches 1 à 6), ses battants ouverts, les bannières, les lanternes ; l'automate dedans
        self.air(7, 1, fw, 11, 5, fw); for u in 7..=11 { self.r(u, 6, fw, "stone_arch", 0); self.r(u, 0, pr, "stone_bricks_stairs", 2); } self.porte_ouverte(8, 1, fw, 0); self.porte_ouverte(10, 1, fw, 0);
        for u in [6, 12] { for v in 3..=5 { self.r(u, v, pr, banniere, 0); } } self.r(13, 3, pr, "wall_lantern", 0); self.r(5, 3, pr, "wall_lantern", 0);
        for (u, v) in [(8, 1), (10, 1), (8, 2), (10, 2), (8, 3), (9, 3), (10, 3), (8, 4), (9, 4), (10, 4), (7, 3), (11, 3), (7, 4), (11, 4), (9, 5)] { self.n(u, v, 11, corps); }
        if var == Var::B { for u in [7, 11] { self.r(u, 1, 11, "crystal_blue_point_up_1", 0); } }
        // la porte de la maison (ouest) sous son arc, la vigne, les caisses ; l'escalier contre le mur ouest (vers le nord)
        self.porte(3, 1, fw, 0); self.r(3, 3, fw, "stone_arch", 0); self.r(3, 0, pr, "stone_bricks_stairs", 2); self.fenetre(1, 2, fw, 2, 0); if var != Var::C { for v in 4..=8 { self.r(1, v, pr, "vine", 0); self.r(2, v, pr, "vine", 0); } }
        for (u, h) in [(4, 2), (5, 1), (14, 1), (15, 2), (16, 1)] { for v in 1..=h { self.n(u, v, pr, "crate"); } } self.chaines(0, l - 1, 1, 5, pr, p.fin); self.cordon(0, l - 1, 6, pr, "planks");
        self.marches(1, 13, 1, 0, -1, 6, 1, "planks_stairs"); self.air(1, 6, 9, 1, 6, 12); for w in 9..=12 { self.r(2, 7, w, "balustrade_wood", 1); }
        // le palan de l'est : la potence qui sort de la façade, la chaîne, la caisse
        self.n(15, 9, pr, "oak_beam_z"); self.bx(15, 7, pr, 15, 8, pr, "chain"); self.n(15, 6, pr, "crate");
        // les autres faces : fenêtres aux deux niveaux
        for u in [4, 9, 14] { self.fenetre(u, 2, 0, 2, 2); self.fenetre(u, 7, 0, 2, 2); } for w in [4, 9] { self.fenetre(0, 2, w, 2, 3); self.fenetre(0, 7, w, 2, 3); self.fenetre(l - 1, 7, w, 2, 1); }
        for u in [5, 13] { self.fenetre(u, 7, fw, 2, 0); self.appui(u, 7, pr, p.fin); }
        // le hall : établis et outillage lourd, pièces détachées, forge légère ; l'étage : le bureau, les tables de plans, la
        // bibliothèque, le tapis violet à la roue dentée
        for u in [5, 6, 12, 13] { self.r(u, 1, 2, "workbench", 0); } for u in 5..=13 { self.r(u, 2, 1, "tool_rack", 0); } self.r(15, 1, 2, "furnace_lit", 0); self.r(16, 1, 2, "anvil", 0); for (u, w) in [(16, 6), (16, 7), (15, 9)] { self.n(u, 1, w, "crate"); } self.r(14, 1, 12, "barrel", 0);
        self.r(4, 1, 13, "chest", 0); for w in 3..=6 { self.r(3, 1, w, "table", 0); }
        for (u, w) in [(8, 5), (9, 5), (10, 5), (8, 6), (9, 6), (10, 6)] { self.r(u, 7, w, "carpet_violet", 0); } self.r(9, 8, 5, "aether_gold_slab", 0); self.r(9, 7, 5, "table", 0);
        for u in [5, 6, 12, 13] { self.r(u, 7, 3, "table", 0); self.r(u, 8, 3, "books_pile", 0); } for u in 4..=14 { if u % 2 == 0 { self.n(u, 7, 1, "bookshelf"); self.n(u, 8, 1, "bookshelf"); } } self.r(15, 7, 10, "writing_desk", 1); self.r(14, 7, 10, "chair", 3);
    }

    /// B22 — Petite boutique (9 × 9 × 7). Un soubassement de pierre sombre, des murs de pierre claire à pans de bois, un
    /// toit de tuiles bleues à deux pans, un auvent rayé, l'enseigne ; dedans le comptoir, les étals, les marchandises.
    /// Variantes : A marchand général, B herboriste, C librairie. Planches 84740556 et d6667c90.
    fn b22(&mut self, var: Var) {
        let (l, d) = (9, 9); let fw = d - 2; // façade w = 7, perron sous l'auvent w = 8
        let auvent = match var { Var::A => "awning_violet", Var::B => "awning_green", Var::C => "awning_blue" };
        let toit = "roof_tiles_blue"; let (pente, faite) = (format!("{toit}_slope"), format!("{toit}_ridge"));
        // le soubassement (couche 0) en pierre sombre ; le plancher de bois
        self.bx(0, 0, 0, l - 1, 0, d - 1, "stone_bricks_dark"); self.bx(1, 0, 1, l - 2, 0, fw - 1, "planks");
        // les murs (couches 1 à 3) : pierre claire, poteaux de bois aux angles et au milieu des côtés, sablière (couche 3)
        self.murs_m(0, 0, l - 1, fw, 1, 3, "planks", "limestone"); self.avancees(0, l - 1, 1, 3, d - 1, "limestone", &[4]);
        for u in 0..l { self.n(u, 3, 0, "planks_dark"); self.n(u, 3, fw, "planks_dark"); } for w in 0..=fw { self.n(0, 3, w, "planks_dark"); self.n(l - 1, 3, w, "planks_dark"); }
        // le toit à deux pans (faîtage est-ouest) : les rangs de tuiles des couches 4 à 6, le faîte ; les pignons enduits
        for u in 0..l { for (v, wn, ws) in [(4, 0, fw), (5, 1, 6), (6, 2, 5)] { self.r(u, v, wn, &pente, 0); self.r(u, v, ws, &pente, 2); } self.n(u, 6, 3, toit); self.r(u, 6, 4, &faite, 0); }
        for u in [0, l - 1] { self.bx(u, 4, 1, u, 4, fw - 1, "plaster"); self.bx(u, 5, 2, u, 5, 5, "plaster"); self.n(u, 4, 4, "planks_dark"); self.n(u, 5, 4, "planks_dark"); }
        // les rives maçonnées des pignons, comme sur la planche : la pierre claire suit les pentes en gradins
        { let rv = rive(); let (rp, rf) = (format!("{rv}_slope"), format!("{rv}_ridge")); for u in [0, l - 1] { for (v, wn, ws) in [(4, 0, fw), (5, 1, 6), (6, 2, 5)] { self.r(u, v, wn, &rp, 0); self.r(u, v, ws, &rp, 2); } self.n(u, 6, 3, &format!("{rv}_slab")); self.r(u, 6, 4, &rf, 0); } }
        // les piliers de pierre claire aux angles et au milieu des faces (à la place des poteaux de bois de la façade)
        // la lucarne de l'enseigne au milieu du pan avant : un petit pignon (u 3 à 5) qui perce le toit, sa plaque d'or
        self.pignon_toit(3, 5, 5, d - 1, 4, toit, Some(("limestone", &[fw])), 6, Some((4, fw, 6))); self.r(4, 4, d - 1, "aether_gold_cladding", 2);
        // la souche de cheminée, au nord-est
        self.bx(7, 4, 1, 7, 6, 1, "stone_bricks"); self.n(7, 7, 1, "chimney_pot");
        // la porte et la marche, l'auvent rayé au-dessus des vitrines, les vitrines, l'enseigne, les lanternes
        self.porte(4, 1, fw, 0); self.r(4, 0, d - 1, "stone_bricks_stairs", 2);
        for u in [1, 2, 3, 5, 6, 7] { self.vitre(u, 2, fw, 1, 0); } for u in 1..l - 1 { self.r(u, 3, d - 1, auvent, 0); }
        self.r(8, 2, d - 1, "hanging_sign", 0); for u in [3, 5] { self.r(u, 2, d - 1, "wall_lantern", 0); }
        for u in [1, 2, 6, 7] { self.r(u, 1, d - 1, "flower_box", 0); } self.r(0, 1, d - 1, "barrel", 0);
        self.vitre(2, 2, 0, 1, 2); self.vitre(6, 2, 0, 1, 2); self.vitre(0, 2, 2, 1, 3); self.vitre(0, 2, 6, 1, 3); self.vitre(l - 1, 2, 2, 1, 1); self.vitre(l - 1, 2, 6, 1, 1);
        if var != Var::B { self.lianes(0, 1, 2, d - 1, false); }
        // la bannière de la boutique, sur le poteau d'angle ouest de la façade
        self.r(0, 2, d - 1, match var { Var::A => "banner_violet", Var::B => "banner_green", Var::C => "banner_blue" }, 0);
        // l'intérieur : le tapis violet, le comptoir en équerre au fond (et son tabouret, son coffre), les étagères murales
        // et ce qu'elles portent, les marchandises de la variante au pied des murs, sur le comptoir ; deux lanternes
        for (u, w) in [(3, 4), (4, 4), (5, 4), (3, 5), (4, 5), (5, 5)] { self.r(u, 1, w, "carpet_violet", 0); }
        for u in 2..=6 { self.r(u, 1, 2, "table", 0); } self.r(2, 1, 3, "table", 0); self.r(4, 1, 1, "stool", 0); self.r(6, 1, 1, "chest", 2); self.r(1, 1, 1, "barrel", 0);
        for w in [2, 3, 4, 5, 6] { self.r(1, 2, w, "wall_shelf", 3); self.r(l - 2, 2, w, "wall_shelf", 1); }
        let (bas, dessus): (&[&str], &[&str]) = match var {
            Var::A => (&["barrel", "crate", "sack", "barrel", "crate"], &["bread_basket", "cheese", "bottles", "bread_basket", "amphora"]),
            Var::B => (&["flower_pot", "potted_fern", "flower_pot", "potted_fern", "cauldron"], &["bottles", "flower_pot", "bottles", "potted_fern", "bottles"]),
            Var::C => (&["bookshelf", "bookshelf", "bookshelf", "bookshelf", "bookshelf"], &["books_pile", "candle", "books_pile", "books_pile", "books_pile"]),
        };
        for (k, w) in [2, 3, 4, 5, 6].iter().enumerate() { self.r(1, 1, *w, bas[k], 1); self.r(l - 2, 1, *w, bas[(k + 2) % 5], 3); }
        for (k, u) in (2..=6).enumerate() { self.r(u, 2, 2, dessus[k], 0); }
        self.r(4, 3, 1, "wall_lantern", 0); self.r(4, 3, 6, "wall_lantern", 2);
    }
}
