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
    p("B02", "Pavillon royal", "royal", (23, 19, 15), &["ecd50368"], AFaire, ""),
    p("B03", "Résidence des hauts dignitaires", "royal", (29, 23, 22), &["a43743bc"], AFaire, ""),
    p("B04", "Hôtel du Conseil", "institutionnel", (39, 29, 26), &["47401c17", "71e29938"], AFaire, "Deux planches : 4 niveaux (RDC + 2 étages + dôme) ou RDC + 3 étages ; on suit la première."),
    p("B05", "Administration centrale", "institutionnel", (25, 21, 18), &["702de0a3", "71e29938"], AFaire, "Volume annoncé 9 450 ou 13 450 : sans effet (les dimensions font foi)."),
    p("B06", "Tribunal d'Aethéria", "institutionnel", (31, 25, 24), &["8fade464", "02d8ec35"], AFaire, ""),
    p("B07", "Siège de faction", "institutionnel", (35, 29, 30), &["8fade464", "02d8ec35"], AFaire, "Les cinq variantes de faction des planches (impériale, maritime…) seront celles des cinq factions du jeu."),
    p("B08", "Maison de notable", "aristocratique", (19, 15, 16), &["6490b0b3", "07421016"], AFaire, "07421016 : planche sans légende, 19 × 15 × 16, rattachée ici."),
    p("B09", "Villa aristocratique", "aristocratique", (25, 21, 20), &["eccd0581", "7d262d32"], AFaire, "7d262d32 : villa à tour et dôme sans légende, rattachée ici."),
    p("B10", "Villa à cour intérieure", "aristocratique", (29, 25, 18), &["6050db86", "c7dd83f9"], AFaire, "c7dd83f9 : planche sans légende, 29 × 25 × 18."),
    p("B11", "Villa suspendue", "aristocratique", (27, 21, 24), &["0fdbcc03", "71e29938"], AFaire, ""),
    p("B12", "Petite maison", "résidentiel", (7, 9, 6), &["277a13bd"], EnCours, "Pilote. H = 6 : couches 0 (soubassement) à 6 (parapet), comme la coupe A-A de la planche. Le rang w = 8 est le perron (marche, jardinières)."),
    p("B13", "Maison de citoyen", "résidentiel", (9, 11, 9), &["579ce98c"], EnCours, "RDC couches 1 à 3, plancher 4, étage 5 à 7 en retrait de deux rangs à l'ouest (la terrasse et sa pergola), toit-terrasse 8, parapet 9 ; l'escalier extérieur monte de la terrasse au toit. La pergola du toit de la planche ne tient pas sous H = 9 : elle passe sur la terrasse ouest."),
    p("B14", "Maison familiale", "résidentiel", (13, 11, 12), &["0d34cb64"], EnCours, "Pilote. Étage 1 : couches 1 à 4 ; plancher 5 ; étage 2 : 6 à 9 ; toit-terrasse 10 ; parapet 11 ; angles et pergola basse 12 (la planche place le toit à 11-12 : on garde la hauteur totale). Le rang w = 10 est le perron."),
    p("B15", "Maison mitoyenne", "résidentiel", (7, 13, 12), &["18426af1", "987b0b90", "7ca956b0", "c4666177"], EnCours, "Hauteurs d'étages différentes selon les planches : on suit le catalogue. Niveaux 1-3, 5-7, 9-11 ; au 2e étage, la terrasse est sur rue (w 8 à 10) sous la pergola (poutres en 12) et la chambre au fond : le toit-terrasse de la planche (h = 12) ne laisse pas de place à un parapet."),
    p("B16", "Maison avec terrasse", "résidentiel", (11, 11, 12), &["95c1409d", "026e1dd0", "c4666177"], EnCours, "RDC couches 1 à 4, plancher 5, étage 6 à 9, toit-terrasse 10, parapet 11, pergola 12 (coupe A-A). Le logis occupe u 0 à 9 ; le rang u = 10 porte l'escalier extérieur, plein, du perron au toit."),
    p("B17", "Maison commerçante", "résidentiel", (11, 13, 13), &["9c8fcb0c", "39b7bcff", "c4666177"], AFaire, "3 niveaux ou 2 + mezzanine selon la planche."),
    p("B18", "Maison à cour intérieure", "résidentiel", (15, 15, 12), &["3a3aa378", "a3cf2096"], AFaire, ""),
    p("B19", "Immeuble collectif", "résidentiel", (17, 15, 23), &["a4a81ba0"], AFaire, ""),
    p("B20", "Maison de falaise", "résidentiel", (11, 9, 14), &["fc86e31a"], AFaire, ""),
    p("B21", "Maison d'artisan", "résidentiel", (13, 11, 12), &["a86213cb"], AFaire, ""),
    p("B22", "Petite boutique", "commercial", (9, 9, 7), &["84740556", "d6667c90"], EnCours, "Pilote. La planche « B22 — Moulin à grain » (27fcd006) contredit le catalogue : mise de côté, proposée comme variante de B47. Le rang w = 8 est le perron sous l'auvent ; la souche de cheminée dépasse d'une couche (v = 7)."),
    p("B23", "Boutique spécialisée", "commercial", (13, 11, 10), &["84740556", "d6667c90"], AFaire, ""),
    p("B24", "Grande boutique", "commercial", (17, 13, 12), &["84740556", "d6667c90"], AFaire, ""),
    p("B25", "Taverne", "commercial", (17, 15, 12), &["2d113487"], AFaire, ""),
    p("B26", "Auberge", "commercial", (21, 17, 17), &["a1a69c8e"], AFaire, ""),
    p("B27", "Halle marchande", "commercial", (29, 23, 15), &["ee7f5a38"], AFaire, ""),
    p("B28", "Entrepôt commercial", "commercial", (19, 15, 12), &["4cbf9fa6"], AFaire, ""),
    p("B29", "Forge", "artisanal", (15, 13, 11), &["bed2cd26"], AFaire, ""),
    p("B30", "Atelier artisanal", "artisanal", (11, 13, 9), &["6237b15f"], AFaire, ""),
    p("B31", "Atelier de précision", "artisanal", (13, 11, 10), &["a7014e93", "d90e5825"], AFaire, "a7014e93 annonce 13 × 11 × 11 : on suit le catalogue (10)."),
    p("B32", "Manufacture", "artisanal", (23, 19, 15), &["925501b8", "d90e5825"], AFaire, "925501b8 annonce 25 × 17 × 16 : on suit le catalogue."),
    p("B33", "Atelier d'automates", "artisanal", (19, 17, 14), &["443fef0b", "d90e5825"], AFaire, "443fef0b annonce 17 × 15 × 14 : on suit le catalogue."),
    p("B34", "Laboratoire d'Éther", "scientifique", (21, 17, 18), &["8fade464", "02d8ec35"], AFaire, ""),
    p("B35", "Académie scientifique", "scientifique", (35, 27, 24), &["f0bf690a"], AFaire, ""),
    p("B36", "Observatoire des Mondes oubliés", "scientifique", (49, 39, 35), &["b939b51b"], AFaire, "Les six portails gardent les noms du cahier (Astérion, Aetherion, Léviathan, Gaïaron, Nyx, Basilic) et l'aspect de la planche."),
    p("B37", "Centre médical", "scientifique", (23, 19, 16), &["aa2ffdb0"], AFaire, ""),
    p("B38", "Caserne", "militaire", (29, 23, 20), &["a7734a43"], AFaire, "« B41 — Centre stratégique » (fea54da2) et « Arsenal militaire » (2fb60078, c03e7784) : hors catalogue, proposés comme variantes de B38 et B40."),
    p("B39", "Poste de garde", "militaire", (11, 11, 12), &["6a145b12"], AFaire, ""),
    p("B40", "Bastion militaire", "militaire", (25, 25, 30), &["941ad828"], AFaire, ""),
    p("B41", "Grand temple de l'Éther", "sacré", (39, 31, 34), &["ffd902d2"], AFaire, ""),
    p("B42", "Petit sanctuaire", "sacré", (13, 13, 12), &["3afb9f4b"], AFaire, ""),
    p("B43", "Mausolée ancestral", "sacré", (21, 17, 17), &["95680d8b"], AFaire, ""),
    p("B44", "Grande bibliothèque", "culturel", (29, 23, 25), &["bd22f58f", "4d522985", "3c1da049", "0f0034ef"], AFaire, "« Bibliothèque sacrée » 31 × 23 × 22 (3c1da049) : on suit le catalogue."),
    p("B45", "Théâtre d'Aethéria", "culturel", (35, 29, 22), &["e2bb81c7", "d411fb6e"], AFaire, "« Oratoire des Jardins » (f302c6bd) : hors catalogue, mis de côté."),
    p("B46", "Serre d'Éther", "agricole", (17, 13, 11), &["046836e0", "858ff5bc", "c364be9b"], AFaire, "« Cloître de méditation » (31476cc1) : hors catalogue, mis de côté."),
    p("B47", "Ferme urbaine", "agricole", (19, 17, 10), &["0b026793"], AFaire, ""),
    p("B48", "Jardin botanique couvert", "agricole", (25, 21, 17), &["ca9c4f00"], AFaire, ""),
    p("B49", "Puits d'Éther", "énergétique", (80, 80, 98), &["6396d279"], AFaire, "La planche le montre en tour-fontaine : on suit la conception officielle du cahier (§34), un gouffre ouvert de 64 blocs."),
    p("B50", "Station de distribution d'Éther", "énergétique", (15, 13, 12), &["abf9d611"], AFaire, ""),
];
pub fn patron(id: &str) -> Option<&'static Patron> { REGISTRE.iter().find(|p| p.id == id) }

/// Les matériaux d'une variante : murs, pierre de taille (angles, encadrements), corniche, volets, auvent, bannière.
struct Pal { mur: &'static str, taille: &'static str, corniche_esc: &'static str, volet: &'static str, auvent: &'static str, banniere: Option<&'static str>, fleurs: &'static str, sol: &'static str }
fn pal(v: Var) -> Pal {
    match v {
        Var::A => Pal { mur: "limestone_masonry", taille: "limestone", corniche_esc: "limestone_stairs", volet: "shutter_blue", auvent: "awning_blue", banniere: Some("banner_blue"), fleurs: "flower_box", sol: "planks" },
        Var::B => Pal { mur: "sandstone", taille: "limestone_masonry", corniche_esc: "sandstone_stairs", volet: "shutter_green", auvent: "awning_red", banniere: None, fleurs: "flower_box", sol: "terracotta_floor" },
        Var::C => Pal { mur: "marble", taille: "aether_carved", corniche_esc: "marble_stairs", volet: "shutter_blue", auvent: "awning_blue", banniere: Some("banner_blue"), fleurs: "flower_box", sol: "planks_dark" },
    }
}

impl F<'_> {
    /// Un bloc tel quel, tourné (sans le style du quartier : la bannière bleue reste bleue).
    fn r(&mut self, u: i32, v: i32, w: i32, n: &str, f: u8) { let b = by_name(n).unwrap_or_else(|| panic!("bloc inconnu : {n}")); let id: Id = variant(b, (f + self.rot) % 4, false, false, false); let p = self.at(u, v, w); self.b.put_id(p, p, id); }
    /// Une porte d'entrée (deux blocs) dans un mur, ouvrant sur le côté `f`.
    fn porte(&mut self, u: i32, v: i32, w: i32, f: u8) { let d = by_name("door").unwrap(); for (k, up) in [(0, false), (1, true)] { let id = variant(d, (f + self.rot) % 4, false, false, up); let p = self.at(u, v + k, w); self.b.put_id(p, p, id); } }
    /// Une fenêtre (une colonne de `h` blocs) dans un mur dont la face regarde le côté `f`.
    fn fenetre(&mut self, u: i32, v: i32, w: i32, h: i32, f: u8) { for k in 0..h { self.r(u, v + k, w, "window", f); } }
    /// Un escalier droit de `n` marches qui monte de `v` vers (du, dw), large de `l` (sur le côté +u ou +w).
    fn marches(&mut self, u: i32, w: i32, v: i32, du: i32, dw: i32, n: i32, l: i32, mat: &str) {
        let f: u8 = match (du, dw) { (0, 1) => 0, (0, -1) => 2, (1, 0) => 1, _ => 3 };
        for k in 0..n { for j in 0..l { let (x, z) = (u + du * k + if dw != 0 { j } else { 0 }, w + dw * k + if du != 0 { j } else { 0 }); self.r(x, v + k, z, mat, f); } }
    }

    /// Pose un patron du catalogue (son coin nord-ouest à l'origine de `F`).
    pub fn patron(&mut self, id: &str, v: Var) {
        match id { "B12" => self.b12(v), "B13" => self.b13(v), "B14" => self.b14(v), "B15" => self.b15(v), "B16" => self.b16(v), "B22" => self.b22(v), _ => panic!("le patron {id} n'est pas encore bâti") }
    }

    /// B12 — Petite maison (7 × 9 × 6). Une pièce principale (séjour et chambre) et un coin cuisine ; un toit-terrasse à
    /// parapet, sa pergola et ses jardinières ; un escalier intérieur qui y monte. Planche 277a13bd.
    fn b12(&mut self, var: Var) {
        let p = pal(var); let (l, d) = (7, 9); let fw = d - 2; // le mur de façade (w = 7) ; w = 8 : le perron
        // le soubassement (couche 0) : un dallage de pierre sous toute l'emprise ; le plancher de bois, la pierre en cuisine
        self.bx(0, 0, 0, l - 1, 0, d - 1, "ashlar"); self.bx(1, 0, 1, l - 2, 0, fw - 1, p.sol); self.bx(4, 0, 1, 5, 0, 3, "terracotta_floor");
        // les murs (couches 1 à 3), la pierre de taille aux angles
        for v in 1..=3 { for u in 0..l { self.n(u, v, 0, p.mur); self.n(u, v, fw, p.mur); } for w in 0..=fw { self.n(0, v, w, p.mur); self.n(l - 1, v, w, p.mur); } for (u, w) in [(0, 0), (l - 1, 0), (0, fw), (l - 1, fw)] { self.n(u, v, w, p.taille); } }
        // la corniche et le toit (couche 4) ; le parapet (couche 5), relevé aux angles et au milieu de la façade (couche 6)
        self.bx(0, 4, 0, l - 1, 4, fw, p.taille); self.bx(1, 4, 1, l - 2, 4, fw - 1, "polished_stone");
        for u in 0..l { self.n(u, 5, 0, p.mur); self.n(u, 5, fw, p.mur); } for w in 0..=fw { self.n(0, 5, w, p.mur); self.n(l - 1, 5, w, p.mur); }
        for (u, w) in [(0, 0), (l - 1, 0), (0, fw), (l - 1, fw), (3, fw)] { self.n(u, 6, w, p.taille); }
        // la porte, au milieu de la façade, sous un arc ; la marche du perron ; les jardinières de part et d'autre
        self.porte(3, 1, fw, 0); self.r(3, 3, fw, "stone_arch", 0); self.r(3, 0, d - 1, p.corniche_esc, 2);
        for u in [1, 5] { self.r(u, 1, d - 1, p.fleurs, 0); }
        // les fenêtres : deux sur la façade (volets à gauche, auvent à droite), une à l'arrière, une sur chaque côté
        self.fenetre(1, 2, fw, 1, 0); self.fenetre(5, 2, fw, 1, 0); self.r(0, 2, d - 1, p.volet, 0); self.r(2, 2, d - 1, p.volet, 0); self.r(5, 3, d - 1, p.auvent, 0);
        self.fenetre(3, 2, 0, 1, 2); self.fenetre(0, 2, 4, 1, 3); self.fenetre(l - 1, 2, 4, 1, 1);
        // la bannière au-dessus des volets, la lanterne d'Éther à droite de la porte, les lianes sur l'angle est du perron
        if let Some(b) = p.banniere { self.r(2, 3, d - 1, b, 0); }
        self.r(4, 2, d - 1, "wall_lantern", 0); for v in 1..=3 { self.r(6, v, d - 1, "vine", 0); }
        // le toit-terrasse : la pergola (quatre poteaux, des poutres) au-dessus d'un banc, les plantes en pots
        for (u, w) in [(3, 1), (5, 1), (3, 3), (5, 3)] { self.n(u, 5, w, "oak_post"); } for u in [3, 5] { self.bx(u, 6, 1, u, 6, 3, "oak_beam_z"); } self.r(4, 6, 2, "planks_slab_top", 0); self.r(4, 5, 1, "bench", 0); self.r(5, 5, 2, "vine", 1);
        for u in [4, 5] { self.r(u, 5, 6, "potted_fern", 0); } self.r(1, 5, 6, "flower_pot", 0);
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
        for v in 1..=9 { for u in 0..l { self.n(u, v, 0, p.mur); self.n(u, v, fw, p.mur); } for w in 0..=fw { self.n(0, v, w, p.mur); self.n(l - 1, v, w, p.mur); } for (u, w) in [(0, 0), (l - 1, 0), (0, fw), (l - 1, fw)] { self.n(u, v, w, p.taille); } }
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
        for u in [5, 7] { self.n(u, 0, d - 1, p.taille); self.bx(u, 1, d - 1, u, 2, d - 1, "stone_pillar"); self.n(u, 3, d - 1, p.taille); } self.r(6, 3, d - 1, "stone_arch", 0); self.bx(5, 4, d - 1, 7, 4, d - 1, p.taille);
        self.r(4, 2, d - 1, "wall_lantern", 0); for u in [2, 3, 9, 10] { self.r(u, 1, d - 1, p.fleurs, 0); }
        // les fenêtres : deux par étage sur la façade (volets), trois au fond, deux sur chaque côté
        for v in [2, 7] { for u in [2, 10] { self.fenetre(u, v, fw, 2, 0); for s in [-1, 1] { for k in 0..2 { self.r(u + s, v + k, d - 1, p.volet, 0); } } } for u in [2, 6, 10] { self.fenetre(u, v, 0, 2, 2); } for w in [2, 7] { self.fenetre(0, v, w, 2, 3); self.fenetre(l - 1, v, w, 2, 1); } }
        // la loggia de l'étage, au milieu de la façade : le mur recule d'un rang (w = 8), la porte du balcon, le balcon
        // (w = 9 et 10) sur consoles, sa balustrade, sa pergola
        self.air(5, 6, fw, 7, 9, fw); self.bx(5, 6, 8, 7, 9, 8, p.mur); self.porte(6, 6, 8, 0); self.bx(4, 5, d - 1, 8, 5, d - 1, p.taille); for u in [4, 8] { self.r(u, 4, d - 1, "corbel", 0); }
        for u in 5..=7 { self.r(u, 6, d - 1, "balustrade_stone", 0); } for u in [4, 8] { self.bx(u, 6, d - 1, u, 8, d - 1, "oak_post"); } self.bx(4, 9, d - 1, 8, 9, d - 1, "oak_beam_x"); self.r(5, 7, 8, "flower_pot", 0);
        // la bannière (classique, raffinée) ; les lianes et la glycine sur l'angle est du perron
        if let Some(b) = p.banniere { for v in 6..=7 { self.r(11, v, d - 1, b, 0); } }
        for v in 1..=4 { self.r(12, v, d - 1, "vine", 0); } if var != Var::B { for (u, v) in [(11, 4), (12, 5), (12, 4)] { self.r(u, v, d - 1, "wisteria_leaves", 0); } }
        // le toit-terrasse : la pergola basse (au nord-est) au-dessus de son banc, des pots de fleurs le long du parapet
        for (u, w) in [(8, 1), (11, 1), (8, 3), (11, 3)] { self.n(u, 11, w, "oak_post"); } for w in [1, 3] { self.bx(8, 12, w, 11, 12, w, "oak_beam_x"); } for u in [8, 11] { self.r(u, 12, 2, "planks_slab_top", 0); }
        for u in [9, 10] { self.r(u, 11, 1, "bench", 0); } for u in [2, 3, 4] { self.r(u, 11, 8, "flower_pot", 0); } if var == Var::C { for u in [2, 4] { self.r(u, 11, 1, "potted_fern", 0); } }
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
    fn murs(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v0: i32, v1: i32, p: &Pal) {
        for v in v0..=v1 { for u in u0..=u1 { self.n(u, v, w0, p.mur); self.n(u, v, w1, p.mur); } for w in w0..=w1 { self.n(u0, v, w, p.mur); self.n(u1, v, w, p.mur); } for (u, w) in [(u0, w0), (u1, w0), (u0, w1), (u1, w1)] { self.n(u, v, w, p.taille); } }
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
        for v in 1..=3 { for u in 0..l { self.n(u, v, 0, "limestone_masonry"); self.n(u, v, fw, "limestone_masonry"); } for w in 0..=fw { self.n(0, v, w, "limestone_masonry"); self.n(l - 1, v, w, "limestone_masonry"); } }
        for (u, w) in [(0, 0), (l - 1, 0), (0, fw), (l - 1, fw), (0, 4), (l - 1, 4), (4, 0)] { self.bx(u, 1, w, u, 3, w, "planks_dark"); }
        for u in 0..l { self.n(u, 3, 0, "planks_dark"); self.n(u, 3, fw, "planks_dark"); } for w in 0..=fw { self.n(0, 3, w, "planks_dark"); self.n(l - 1, 3, w, "planks_dark"); }
        // le toit à deux pans (faîtage est-ouest) : les rangs de tuiles des couches 4 à 6, le faîte ; les pignons enduits
        for u in 0..l { for (v, wn, ws) in [(4, 0, fw), (5, 1, 6), (6, 2, 5)] { self.r(u, v, wn, &pente, 0); self.r(u, v, ws, &pente, 2); } self.n(u, 6, 3, toit); self.r(u, 6, 4, &faite, 0); }
        for u in [0, l - 1] { self.bx(u, 4, 1, u, 4, fw - 1, "plaster"); self.bx(u, 5, 2, u, 5, 5, "plaster"); self.n(u, 4, 4, "planks_dark"); self.n(u, 5, 4, "planks_dark"); }
        // la souche de cheminée, au nord-est
        self.bx(7, 4, 1, 7, 6, 1, "stone_bricks"); self.n(7, 7, 1, "chimney_pot");
        // la porte et la marche, l'auvent rayé au-dessus des vitrines, les vitrines, l'enseigne, les lanternes
        self.porte(4, 1, fw, 0); self.r(4, 0, d - 1, "stone_bricks_stairs", 2);
        for u in [1, 2, 3, 5, 6, 7] { self.fenetre(u, 2, fw, 1, 0); } for u in 1..l - 1 { self.r(u, 3, d - 1, auvent, 0); }
        self.r(8, 2, d - 1, "hanging_sign", 0); for u in [3, 5] { self.r(u, 2, d - 1, "wall_lantern", 0); }
        for u in [1, 2, 6, 7] { self.r(u, 1, d - 1, "flower_box", 0); } self.r(0, 1, d - 1, "barrel", 0);
        self.fenetre(2, 2, 0, 1, 2); self.fenetre(6, 2, 0, 1, 2); self.fenetre(0, 2, 2, 1, 3); self.fenetre(0, 2, 6, 1, 3); self.fenetre(l - 1, 2, 2, 1, 1); self.fenetre(l - 1, 2, 6, 1, 1);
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
