//! Le palais de l'Éternité (la capitale d'Aethéria), d'après la maquette du propriétaire : 95 × 75 blocs, 65 de haut ;
//! trois niveaux (le rez-de-chaussée, le premier et le deuxième étage), deux sous-sols (les services, et à vingt-cinq
//! blocs sous le rez-de-chaussée le sanctuaire du Prisme des Mondes), des toits en terrasse.
//!
//! Le repère est celui du modèle : u de -47 à 47 (l'ouest à gauche quand on regarde la façade), w de 0 (le fond, au nord)
//! à 74 (le bas du grand escalier, au sud), v la hauteur (v = 0 au ras du parvis, qui est à v = -1). Le bâtiment occupe
//! u de -45 à 45 et w de 0 à 67 (murs extérieurs de deux blocs) ; devant, le grand escalier et les jardins.
//!
//! On le bâtit en creusant : un massif de marbre, puis les salles, les couloirs, les portes et les fenêtres ; les murs
//! sont ce qui reste entre deux salles (un bloc de cloison). Les niveaux (le sol est le bloc où l'on pose les pieds) :
//! - sous-sol 2 (le sanctuaire) : sol v = -22, de -21 à -6 ;
//! - sous-sol 1 (les services) : sol v = -5, de -4 à 1 ;
//! - rez-de-chaussée : sol v = 2, de 3 à 12 (le grand hall monte jusqu'à 18, la salle du trône jusqu'à 26) ;
//! - premier étage : sol v = 13, de 14 à 22 (la salle du Conseil monte jusqu'à 27, les archives jusqu'à 28) ;
//! - deuxième étage : sol v = 23, de 24 à 31 ;
//! - les toits : v = 32 (on y marche à 33) ; l'observatoire au-dessus de la salle du Conseil (sol 32, jusqu'à 44), sous
//!   une coupole ; quatre tourelles d'angle.
//! Les plans et la liste des salles (pour les vérifications, les plans, les captures) sont dans `SALLES`.
use super::*;

/// Les niveaux : le bloc du sol de chacun.
pub const SOL_SS2: i32 = -22; pub const SOL_SS1: i32 = -5; pub const SOL_RDC: i32 = 2; pub const SOL_N1: i32 = 13; pub const SOL_N2: i32 = 23; pub const TOIT: i32 = 32;

/// Une salle : son nom, son niveau (-2, -1, 0, 1, 2, 3 pour les toits), sa boîte intérieure (u0, w0, u1, w1, v0, v1).
#[derive(Clone, Copy, Debug)]
pub struct Salle { pub nom: &'static str, pub niveau: i32, pub b: (i32, i32, i32, i32, i32, i32) }
const fn s(nom: &'static str, niveau: i32, u0: i32, w0: i32, u1: i32, w1: i32, v0: i32, v1: i32) -> Salle { Salle { nom, niveau, b: (u0, w0, u1, w1, v0, v1) } }

/// Toutes les salles, niveau par niveau.
pub const SALLES: &[Salle] = &[
    // ---- sous-sol 2
    s("Sanctuaire du Prisme des Mondes", -2, -12, 2, 12, 26, -21, -6),
    // ---- sous-sol 1 (un couloir est-ouest en w 34..36, un couloir nord-sud en u -1..1)
    s("Couloir de service (est-ouest)", -1, -43, 34, 43, 36, -4, 1), s("Couloir de service (nord-sud)", -1, -1, 6, 1, 64, -4, 1),
    s("Cellules de détention", -1, -43, 6, -23, 20, -4, 1), s("Trésorerie royale", -1, -21, 6, -3, 20, -4, 1),
    s("Réseau énergétique", -1, 3, 6, 27, 32, -4, 1), s("Salle de maintenance", -1, 29, 6, 43, 20, -4, 1),
    s("Entrepôts", -1, -43, 22, -3, 32, -4, 1), s("Ateliers", -1, 29, 22, 43, 32, -4, 1),
    s("Celliers", -1, -43, 38, -39, 64, -4, 1), s("Cuisines royales", -1, -37, 50, -23, 62, -4, 1), s("Réserves alimentaires", -1, -21, 38, -3, 48, -4, 1),
    s("Quartiers du personnel (ouest)", -1, -21, 50, -3, 64, -4, 1), s("Ateliers des artisans", -1, 3, 38, 20, 64, -4, 1), s("Quartiers du personnel (est)", -1, 22, 38, 43, 64, -4, 1),
    // ---- rez-de-chaussée
    s("Grand hall d'entrée", 0, -12, 47, 12, 65, 3, 18), s("Galerie de l'Éternité", 0, -7, 24, 7, 45, 3, 12), s("Salle du trône", 0, -17, 2, 17, 21, 3, 26),
    s("Salle de banquet", 0, -37, 48, -15, 64, 3, 12), s("Office du banquet", 0, -43, 48, -39, 64, 3, 12), s("Salle de réception", 0, 15, 48, 35, 64, 3, 12), s("Antichambre de l'est", 0, 37, 48, 43, 64, 3, 12),
    s("Jardin intérieur ouest", 0, -34, 27, -18, 43, 3, 40), s("Jardin intérieur est", 0, 18, 27, 34, 43, 3, 40),
    s("Galeries du jardin ouest", 0, -36, 25, -16, 45, 3, 12), s("Galeries du jardin est", 0, 16, 25, 36, 45, 3, 12),
    s("Poste de garde ouest", 0, -14, 24, -9, 45, 3, 12), s("Poste de garde est", 0, 9, 24, 14, 45, 3, 12),
    s("Escalier ouest", 0, -43, 24, -38, 45, 3, 31), s("Escalier est", 0, 38, 24, 43, 45, 3, 31),
    s("Garde royale : salle de repos", 0, -43, 2, -31, 11, 3, 12), s("Garde royale : armurerie", 0, -43, 13, -31, 22, 3, 12),
    s("Garde royale : bureau du capitaine", 0, -29, 2, -19, 9, 3, 12), s("Garde royale : salle d'entraînement", 0, -29, 11, -19, 22, 3, 12),
    s("Salle des trophées", 0, 19, 2, 43, 11, 3, 12), s("Salle d'armes de l'est", 0, 19, 13, 43, 22, 3, 12),
    // ---- premier étage
    s("Salle du Conseil des cinq factions", 1, -12, 23, 12, 45, 14, 27), s("Archives royales", 1, -43, 48, -15, 64, 14, 28),
    s("Quartier diplomatique : couloir", 1, 15, 55, 43, 57, 14, 22), s("Salle de négociation", 1, 15, 48, 27, 53, 14, 22), s("Bureau des ambassadeurs", 1, 29, 48, 35, 53, 14, 22),
    s("Salle de réunion", 1, 37, 48, 43, 53, 14, 22), s("Salon privé des invités", 1, 15, 59, 23, 64, 14, 22), s("Chambre d'invité (1)", 1, 25, 59, 33, 64, 14, 22), s("Chambre d'invité (2)", 1, 35, 59, 43, 64, 14, 22),
    s("Galeries supérieures ouest", 1, -36, 25, -15, 45, 14, 22), s("Galeries supérieures est", 1, 15, 25, 36, 45, 14, 22),
    s("Couloir des appartements ouest", 1, -43, 20, -18, 22, 14, 22), s("Couloir des appartements est", 1, 18, 20, 43, 22, 14, 22),
    s("Appartement de dignitaire (1)", 1, -43, 2, -31, 18, 14, 22), s("Appartement de dignitaire (2)", 1, -29, 2, -19, 18, 14, 22),
    s("Appartement de dignitaire (3)", 1, 19, 2, 29, 18, 14, 22), s("Appartement de dignitaire (4)", 1, 31, 2, 43, 18, 14, 22),
    // ---- deuxième étage
    s("Appartements royaux : chambre", 2, 27, 50, 43, 64, 24, 31), s("Appartements royaux : dressing", 2, 15, 59, 25, 64, 24, 31), s("Appartements royaux : salle de bains", 2, 15, 48, 25, 57, 24, 31),
    s("Appartements royaux : salon privé", 2, -12, 56, 12, 64, 24, 31), s("Appartements royaux : bureau", 2, 3, 47, 12, 54, 24, 31), s("Appartements royaux : salle à manger", 2, -12, 47, 1, 54, 24, 31),
    s("Appartements royaux : bibliothèque", 2, 27, 47, 43, 48, 24, 31),
    s("Galeries du deuxième ouest", 2, -36, 25, -15, 45, 24, 31), s("Galeries du deuxième est", 2, 15, 25, 36, 45, 24, 31),
    s("Couloir du deuxième ouest", 2, -43, 20, -18, 22, 24, 31), s("Couloir du deuxième est", 2, 18, 20, 43, 22, 24, 31),
    s("Appartement de dignitaire (5)", 2, -43, 2, -19, 18, 24, 31), s("Appartement de dignitaire (6)", 2, 19, 2, 43, 18, 24, 31),
    // ---- les toits
    s("Observatoire royal", 3, -7, 27, 7, 41, 33, 44),
];
/// Le point (u, v, w) est-il dans une salle ?
pub fn dans_salle(u: i32, v: i32, w: i32) -> bool { SALLES.iter().any(|s| { let (u0, w0, u1, w1, v0, v1) = s.b; (u0..=u1).contains(&u) && (w0..=w1).contains(&w) && (v0..=v1).contains(&v) }) }
/// Les vues du palais pour les captures : le nom de la scène, la caméra, le point regardé (repère du modèle).
pub const VUES: &[(&str, [i32; 3], [i32; 3])] = &[
    ("palais_facade", [34, 26, 118], [0, 18, 50]), ("palais_hall", [6, 10, 64], [-2, 9, 48]), ("palais_conseil", [-9, 22, 44], [0, 15, 33]),
    ("palais_archives", [-16, 19, 60], [-40, 20, 50]), ("palais_trone", [0, 10, 21], [0, 9, 3]), ("palais_chambre", [41, 28, 63], [33, 25, 52]), ("palais_jardin", [-33, 9, 42], [-22, 4, 29]),
    ("palais_sanctuaire", [-9, -11, 4], [0, -16, 15]),
];
pub fn vue(nom: &str) -> Option<([i32; 3], [i32; 3])> { VUES.iter().find(|v| v.0 == nom).map(|v| (super::super::aetheria::palais(v.1[0], v.1[1], v.1[2]), super::super::aetheria::palais(v.2[0], v.2[1], v.2[2]))) }
/// Trouver une salle par son nom.
pub fn salle(nom: &str) -> Option<Salle> { SALLES.iter().copied().find(|s| s.nom == nom) }

impl F<'_> {
    /// Un bloc tel quel (sans le style du quartier : la bannière bleue reste bleue).
    fn brut(&mut self, u: i32, v: i32, w: i32, n: &str) { let p = self.at(u, v, w); self.b.put(p, p, n); }
    fn brut_t(&mut self, u: i32, v: i32, w: i32, n: &str, f: u8) { let id: Id = variant(id(n), (f + self.rot) % 4, false, false, false); let p = self.at(u, v, w); self.b.put_id(p, p, id); }
    /// Creuser une salle (sa boîte intérieure) et poser son sol.
    fn creuser(&mut self, s: &Salle, sol: &str) { let (u0, w0, u1, w1, v0, v1) = s.b; self.air(u0, v0, w0, u1, v1, w1); self.bx(u0, v0 - 1, w0, u1, v0 - 1, w1, sol); }
    /// Une porte de `l` de large, `h` de haut, dans le mur en w (sens nord-sud) ou en u ; le seuil au niveau `v`.
    /// Le passage traverse toute l'épaisseur du mur : depuis le bloc donné, on creuse encore de part et d'autre (deux blocs
    /// au plus) tant qu'on n'est pas entré dans une salle.
    fn porte_w(&mut self, u: i32, w0: i32, w1: i32, v: i32, h: i32) { self.air(u, v, w0, u, v + h - 1, w1); for d in [-1, 1] { for k in 1..=2 { let x = u + d * k; if dans_salle(x, v, w0) { break; } self.air(x, v, w0, x, v + h - 1, w1); } } }
    fn porte_u(&mut self, w: i32, u0: i32, u1: i32, v: i32, h: i32) { self.air(u0, v, w, u1, v + h - 1, w); for d in [-1, 1] { for k in 1..=2 { let z = w + d * k; if dans_salle(u0, v, z) { break; } self.air(u0, v, z, u1, v + h - 1, z); } } }
    /// Un escalier droit de `n` marches montant de `v` (le niveau où l'on marche au pied) dans la direction (du, dw),
    /// `l` cases de large (vers +u si l'on monte en w, vers +w si l'on monte en u) ; dessous, la maçonnerie le porte.
    fn escalier(&mut self, u: i32, w: i32, v: i32, du: i32, dw: i32, n: i32, l: i32, mat: &str) {
        let f: u8 = match (du, dw) { (0, 1) => 0, (0, -1) => 2, (1, 0) => 1, _ => 3 };
        for k in 0..n { for j in 0..l { let (x, z) = (u + du * k + if dw != 0 { j } else { 0 }, w + dw * k + if du != 0 { j } else { 0 });
            self.bx(x, v - 1, z, x, v + k - 1, z, "aether_marble"); self.t(x, v + k, z, mat, f); self.air(x, v + k + 1, z, x, v + k + 3, z); } }
    }
    /// Des fenêtres dans un mur extérieur : en w = `w` (façade nord ou sud) de u0 à u1, ou en u = `u` de w0 à w1 ;
    /// deux de large, trois de haut (`v` le bas), tous les `pas` blocs ; du verre dans la première épaisseur, rien dans la
    /// seconde (on voit dehors).
    /// Des fenêtres dans un mur extérieur : en w = `w` (façade nord ou sud) de u0 à u1, ou en u = `u` de w0 à w1 ; deux
    /// de large, trois de haut (`v` le bas), tous les `pas` blocs. Des vitres en arc (elles laissent passer le jour : le
    /// verre plein, lui, l'arrête), et l'embrasure percée jusqu'à la pièce (trois blocs au plus). `dedans` : inutilisé.
    fn fenetres_w(&mut self, w: i32, _dedans: i32, u0: i32, u1: i32, v: i32, pas: i32) { let (f, d) = if w > 30 { (0, -1) } else { (2, 1) }; let mut u = u0; while u + 1 <= u1 {
        for x in [u, u + 1] { for y in v..=v + 2 { self.t(x, y, w, "window_arched", f); } for k in 1..=3 { if dans_salle(x, v, w + d * k) { break; } self.air(x, v, w + d * k, x, v + 2, w + d * k); } }
        self.t(u, v + 3, w, "aether_marble_stairs_top", 0); self.t(u + 1, v + 3, w, "aether_marble_stairs_top", 0); u += pas; } }
    fn fenetres_u(&mut self, u: i32, _dedans: i32, w0: i32, w1: i32, v: i32, pas: i32) { let (f, d) = if u > 0 { (1, -1) } else { (3, 1) }; let mut w = w0; while w + 1 <= w1 {
        for z in [w, w + 1] { for y in v..=v + 2 { self.t(u, y, z, "window_arched", f); } for k in 1..=3 { if dans_salle(u + d * k, v, z) { break; } self.air(u + d * k, v, z, u + d * k, v + 2, z); } } w += pas; } }
    /// Une colonne de marbre (base, fût, chapiteau) de v à v + h - 1.
    fn colonne(&mut self, u: i32, w: i32, v: i32, h: i32) { self.n(u, v, w, "column_base"); if h > 2 { self.bx(u, v + 1, w, u, v + h - 2, w, "column_shaft"); } self.n(u, v + h - 1, w, "column_capital"); }
    /// Un lustre pendu à une chaîne jusqu'au plafond (`plafond` : le premier bloc plein au-dessus).
    fn lustre_a(&mut self, u: i32, v: i32, w: i32, plafond: i32) { if plafond > v + 1 { self.bx(u, v + 1, w, u, plafond - 1, w, "chain"); } self.n(u, v, w, "chandelier"); }
    /// Une statue sur un socle sculpté (deux blocs).
    fn statuette(&mut self, u: i32, v: i32, w: i32) { self.n(u, v, w, "aether_carved"); self.n(u, v + 1, w, "statue_base"); self.n(u, v + 2, w, "statue_top"); }
    /// Une petite fontaine : un bassin de 5 × 5, une vasque au centre.
    fn fontaine(&mut self, u: i32, v: i32, w: i32) {
        for du in -2i32..=2 { for dw in -2i32..=2 { let bord = du.abs() == 2 || dw.abs() == 2; if bord { self.n(u + du, v, w + dw, "aether_carved"); } else { self.n(u + du, v - 1, w + dw, "aether_marble"); self.n(u + du, v, w + dw, "water"); } } }
        self.n(u, v, w, "aether_carved"); self.n(u, v + 1, w, "column_shaft"); self.n(u, v + 2, w, "aether_gold_slab"); self.n(u, v + 3, w, "crystal_blue_point_up_1");
    }
    /// Un arbre d'ornement (un tronc, une couronne de fleurs).
    fn arbre(&mut self, u: i32, v: i32, w: i32, h: i32, feuilles: &str) { self.bx(u, v, w, u, v + h, w, "oak_log"); self.bx(u - 2, v + h, w - 2, u + 2, v + h + 1, w + 2, feuilles); self.bx(u - 1, v + h + 2, w - 1, u + 1, v + h + 2, w + 1, feuilles); self.n(u, v + h + 3, w, feuilles); }
    /// Une haie de `l` cases (en u si `en_u`).
    fn haie(&mut self, u: i32, v: i32, w: i32, l: i32, en_u: bool) { for k in 0..l { if en_u { self.n(u + k, v, w, "oak_leaves_deep"); } else { self.n(u, v, w + k, "oak_leaves_deep"); } } }

    /// Le palais entier.
    pub(super) fn palais(&mut self) {
        // ===== le massif, et sous lui la coque du sanctuaire (de la pierre noire)
        self.bx(-45, SOL_SS1 - 1, 0, 45, TOIT, 67, "aether_marble");
        self.bx(-15, SOL_SS2 - 1, -1, 15, SOL_SS1 - 1, 29, "marble_black");
        // le soubassement visible : une bande sculptée de v = -1 à 2, des corniches d'or à chaque étage
        self.bx(-45, -1, 0, 45, 2, 0, "aether_carved"); self.bx(-45, -1, 67, 45, 2, 67, "aether_carved"); self.bx(-45, -1, 0, -45, 2, 67, "aether_carved"); self.bx(45, -1, 0, 45, 2, 67, "aether_carved");
        for v in [SOL_N1, SOL_N2, TOIT] { for u in -45..=45 { self.n(u, v, 0, "brass"); self.n(u, v, 67, "brass"); } for w in 0..=67 { self.n(-45, v, w, "brass"); self.n(45, v, w, "brass"); } }
        // ===== toutes les salles
        for s in SALLES { let sol = match s.niveau { -2 => "obsidian", -1 => "stone_bricks", _ => "polished_stone" }; self.creuser(s, sol); }
        self.panneaux();
        self.sous_sols(); self.rdc(); self.premier(); self.deuxieme(); self.toits(); self.eclairer(); self.facades(); self.jardins(); self.passages();
    }

    fn sous_sols(&mut self) {
        // ---- le sanctuaire du Prisme : de la pierre noire, de l'obsidienne, du bronze, des runes, six piliers autour d'un socle,
        // le Prisme au-dessus (relié au socle par un rayon de lumière), un balcon au nord où arrive le passage secret, et le
        // long escalier qui descend le long du mur ouest
        let (cu, cw) = (0, 14); let (f, h) = (SOL_SS2 + 1, -6);
        self.bx(-12, f - 1, 2, 12, f - 1, 26, "obsidian"); for k in 0..25 { if k % 3 == 0 { self.n(-12 + k, f - 1, cw, "aether_rune"); self.n(cu, f - 1, 2 + k, "aether_rune"); } }
        for v in [f + 3, f + 8, f + 12] { for u in -12..=12 { if (u + v) % 4 == 0 { self.n(u, v, 1, "aether_rune"); self.n(u, v, 27, "aether_rune"); } } for w in 2..=26 { if (w + v) % 4 == 0 { self.n(-13, v, w, "aether_rune"); self.n(13, v, w, "aether_rune"); } } }
        for k in 0..6 { let a = k as f64 / 6.0 * std::f64::consts::TAU; let (u, w) = (cu + (a.cos() * 8.0).round() as i32, cw + (a.sin() * 8.0).round() as i32);
            self.n(u, f, w, "brass_dark"); self.bx(u, f + 1, w, u, h, w, "basalt"); self.n(u, f + 9, w, "brass_dark"); self.n(u, f + 10, w, "crystal_blue"); self.n(u, f + 4, w, "aether_rune"); }
        self.bx(cu - 2, f, cw - 2, cu + 2, f, cw + 2, "brass_dark"); self.bx(cu - 1, f + 1, cw - 1, cu + 1, f + 1, cw + 1, "obsidian"); self.n(cu, f + 2, cw, "crystal_blue");
        self.bx(cu, f + 3, cw, cu, f + 6, cw, "light_beam"); // le Prisme flotte au-dessus, porté par le rayon
        self.n(cu, f + 7, cw, "crystal_blue"); self.n(cu, f + 8, cw, "crystal_white"); for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { self.n(cu + du, f + 8, cw + dw, "crystal_blue"); } self.n(cu, f + 9, cw, "crystal_white"); self.n(cu, f + 10, cw, "crystal_blue_point_up_2");
        for (du, dw) in [(-6, -6), (6, -6), (-6, 6), (6, 6)] { self.n(cu + du, f, cw + dw, "crystal_blue_point_up_1"); }
        for (u, w) in [(-10, 8), (10, 8), (-10, 22), (10, 22), (-4, 24), (4, 24)] { self.n(u, f, w, "brazier_stand"); } // des braseros (la seule lumière, avec les cristaux)
        // le balcon du nord (le passage secret y débouche) et l'escalier qui descend le long du mur ouest
        self.bx(-12, -10, 2, 12, -9, 5, "marble_black"); self.air(-12, -8, 2, 12, -6, 5); for u in -10i32..=12 { if u.abs() > 1 { self.n(u, -8, 6, "balustrade_stone"); } }
        self.escalier(-12, 18, f, 0, -1, 13, 2, "stone_bricks_stairs"); // de w 18 (en bas) à w 6 (en haut, au niveau du balcon)
        // ---- le sous-sol 1 : les portes de chaque salle sur les couloirs, et ce qu'elles contiennent
        let v = SOL_SS1 + 1;
        for (u0, u1) in [(-35, -33), (-13, -11), (13, 15), (35, 37)] { self.porte_u(33, u0, u1, v, 3); self.porte_u(37, u0, u1, v, 3); } // vers le nord et le sud du couloir est-ouest
        for w in [12, 27, 44, 57] { self.porte_w(-2, w, w + 1, v, 3); self.porte_w(2, w, w + 1, v, 3); } // de part et d'autre du couloir nord-sud
        self.porte_w(-22, 12, 13, v, 3); self.porte_w(28, 12, 13, v, 3); self.porte_w(28, 26, 27, v, 3); self.porte_w(-38, 44, 45, v, 3); self.porte_w(-22, 55, 56, v, 3); self.porte_w(21, 44, 45, v, 3); self.porte_u(49, -30, -28, v, 3);
        self.porte_w(-38, 55, 56, v, 3); // celliers <-> cuisines
        // les cellules : six cachots de 3 × 4 derrière des barreaux, le long du mur nord
        for k in 0..5 { let u = -43 + k * 4; self.bx(u + 3, v, 6, u + 3, v + 5, 10, "stone_bricks"); self.bx(u, v, 11, u + 2, v + 2, 11, "iron_bars"); self.n(u + 1, v, 7, "bedroll"); self.n(u, v, 6, "bucket"); }
        for u in [-42, -34, -26] { self.n(u, v + 4, 16, "lantern"); }
        // la trésorerie : coffres, or, une grille
        for u in (-20..=-4).step_by(2) { self.n(u, v, 6, "chest"); self.n(u, v, 20, "chest"); } for u in [-18, -12, -6] { self.bx(u, v, 10, u + 1, v, 16, "aether_gold"); self.n(u, v + 1, 13, "crystal_white_point_up_1"); } self.lustre_a(-12, v + 4, 13, SOL_RDC);
        // le réseau énergétique : des cristaux de distribution, des conduits (alliage à circuits) qui montent vers les étages, un pupitre
        for (u, w) in [(8, 12), (15, 19), (22, 12), (8, 26), (22, 26)] { self.bx(u - 1, v, w - 1, u + 1, v, w + 1, "aether_alloy"); self.n(u, v + 1, w, "crystal_blue"); self.n(u, v + 2, w, "crystal_blue_point_up_2"); }
        for w in [8, 30] { self.bx(3, v + 4, w, 27, v + 4, w, "aether_alloy_circuit"); } for u in [5, 25] { self.bx(u, v, 7, u, v + 5, 7, "aether_alloy_circuit"); }
        self.bx(14, v, 30, 16, v, 30, "aether_alloy_circuit"); self.n(15, v + 1, 30, "lever"); self.n(13, v, 31, "aether_alloy_lattice");
        // la maintenance et les ateliers : établis, enclumes, caisses, tonneaux
        self.piece(Piece::Atelier, 29, 6, 43, 20, v, 6); self.piece(Piece::Atelier, 29, 22, 43, 32, v, 6); self.piece(Piece::Atelier, 3, 38, 20, 64, v, 6);
        self.piece(Piece::Reserve, -43, 22, -3, 32, v, 6); self.piece(Piece::Reserve, -43, 38, -39, 64, v, 6); self.piece(Piece::Reserve, -21, 38, -3, 48, v, 6);
        self.piece(Piece::Chambre, -21, 50, -3, 64, v, 6); self.piece(Piece::Chambre, 22, 38, 43, 64, v, 6);
        // les cuisines : fours, plans de travail, étagères, vaisselle, chaudrons
        for u in (-36..=-24).step_by(3) { self.t(u, v, 50, "long_hearth", 0); self.n(u + 1, v, 50, "furnace_lit"); } for u in -36..=-24 { if u % 4 != 0 { self.n(u, v, 62, "table"); if u % 2 == 0 { self.n(u, v + 1, 62, "bread_basket"); } } }
        for w in 53..=60 { self.n(-37, v, w, if w % 2 == 0 { "barrel" } else { "crate" }); self.t(-23, v + 2, w, "wall_shelf", 1); } self.bx(-31, v, 55, -28, v, 57, "table"); self.n(-30, v + 1, 56, "cauldron"); self.lustre_a(-30, v + 4, 56, SOL_RDC);
        // la lumière des couloirs
        for u in (-40..=40).step_by(8) { self.n(u, v + 5, 35, "lantern"); } for w in (10..=62).step_by(8) { self.n(0, v + 5, w, "lantern"); }
    }

    fn rdc(&mut self) {
        let v = SOL_RDC + 1;
        // ---- le grand hall : une mosaïque, des colonnes, deux escaliers symétriques jusqu'aux balcons du premier étage, un
        // grand lustre de cristal, des statues, deux postes de garde près de la porte, des portes vers les ailes
        for u in -12i32..=12 { for w in 47i32..=65 { let (du, dw) = (u.abs(), (w - 56).abs()); let n = if du + dw <= 3 { "crystal_blue" } else if (du + dw) % 4 == 0 { "aether_gold" } else if (du + dw) % 4 == 2 { "aether_marble" } else { "polished_stone" }; self.n(u, SOL_RDC, w, n); } }
        for u in [-12, -11, -10, 10, 11, 12] { let _ = u; } // (les escaliers)
        self.escalier(-12, 63, v, 0, -1, 11, 3, "aether_marble_stairs"); self.escalier(10, 63, v, 0, -1, 11, 3, "aether_marble_stairs");
        // les balcons du premier étage tout autour du vide du hall (le sol du premier étage, en v = 13), avec balustrade
        self.bx(-12, SOL_N1, 47, -9, SOL_N1, 52, "polished_stone"); self.bx(9, SOL_N1, 47, 12, SOL_N1, 52, "polished_stone"); self.bx(-12, SOL_N1, 47, 12, SOL_N1, 49, "polished_stone");
        for w in 50..=52 { self.n(-9, SOL_N1 + 1, w, "balustrade_stone"); self.n(9, SOL_N1 + 1, w, "balustrade_stone"); } for u in -8i32..=8 { if u.abs() > 1 { self.n(u, SOL_N1 + 1, 50, "balustrade_stone"); } }
        for (u, w) in [(-8, 53), (8, 53), (-8, 59), (8, 59), (-8, 64), (8, 64)] { self.colonne(u, w, v, 16); }
        for w in [55, 61] { self.statuette(-6, v, w); self.statuette(6, v, w); }
        for (u, w) in [(-11, 64), (11, 64)] { self.t(u, v, w, "weapon_rack", if u < 0 { 3 } else { 1 }); self.brut(u, v + 2, w, "lantern"); }
        // le grand lustre de cristal : une couronne d'or et de cristaux au bout d'une chaîne, au centre du hall
        let (cw, vr) = (57, 9); self.bx(0, vr + 1, cw, 0, 18, cw, "chain");
        self.ring_of(0, cw, vr, 3.0, false, "brass"); for k in -2i32..=2 { self.n(k, vr, cw, "brass"); self.n(0, vr, cw + k, "brass"); } // une couronne fine, quatre rayons
        for (du, dw) in [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 2), (-2, 2), (2, -2), (-2, -2)] { self.n(du, vr - 1, cw + dw, "lantern"); self.n(du, vr + 1, cw + dw, "crystal_blue_point_up_1"); } self.n(0, vr - 1, cw, "chandelier");
        self.porte_w(-13, 57, 59, v, 3); self.porte_w(13, 57, 59, v, 3); // vers le banquet, vers la réception
        self.porte_u(46, -2, 2, v, 5); // vers la galerie
        // ---- la galerie de l'Éternité : statues des anciens souverains, fresques (tableaux), vitrines (cristaux sous verre),
        // tapis, colonnes, conduits d'Éther dans les murs, fenêtres sur les postes de garde (et au-delà, les jardins)
        self.bx(-1, SOL_RDC, 24, 1, SOL_RDC, 45, "carpet_blue");
        for w in (26..=44).step_by(4) { self.colonne(-6, w, v, 10); self.colonne(6, w, v, 10); self.statuette(-5, v, w + 2); self.statuette(5, v, w + 2);
            self.t(-7, v + 4, w + 1, "painting", 1); self.t(7, v + 4, w + 1, "painting", 3); self.n(-7, v + 7, w, "aether_alloy_circuit"); self.n(7, v + 7, w, "aether_alloy_circuit"); self.lustre_a(0, v + 6, w, 13); }
        for w in [28, 36] { for u in [-3, 3] { self.n(u, v, w, "aether_carved"); self.n(u, v + 1, w, "crystal_white_point_up_1"); self.n(u, v + 2, w, "aether_glass"); } }
        for w in (26..=44).step_by(6) { self.bx(-8, v + 2, w, -8, v + 4, w + 1, "aether_glass"); self.bx(8, v + 2, w, 8, v + 4, w + 1, "aether_glass"); }
        self.porte_u(23, -2, 2, v, 5); self.porte_w(-8, 34, 36, v, 3); self.porte_w(8, 34, 36, v, 3); // vers la salle du trône, vers les postes de garde
        // ---- la salle du trône : l'allée, l'estrade à marches, le trône (marbre, bronze, cristaux), de grandes colonnes, des
        // bannières, des balcons latéraux au premier étage, une baie vitrée au fond, des cristaux suspendus, des statues, des
        // portes latérales ; derrière le trône, l'entrée (scellée) du passage vers le Prisme
        self.bx(-2, SOL_RDC, 10, 2, SOL_RDC, 21, "carpet_blue"); self.bx(-1, SOL_RDC, 10, 1, SOL_RDC, 21, "carpet_red");
        self.bx(-6, v, 2, 6, v, 7, "aether_marble"); self.bx(-4, v + 1, 2, 4, v + 1, 5, "aether_marble"); self.bx(-2, v + 2, 2, 2, v + 2, 4, "brass_dark");
        for u in -6..=6 { self.t(u, v, 8, "aether_marble_stairs", 2); } for u in -4..=4 { self.t(u, v + 1, 6, "aether_marble_stairs", 2); } for u in -2..=2 { self.t(u, v + 2, 5, "aether_marble_stairs", 2); }
        self.t(0, v + 3, 3, "throne", 2); for u in [-1, 1] { self.n(u, v + 3, 3, "crystal_blue_point_up_1"); } self.bx(-2, v + 3, 2, 2, v + 6, 2, "aether_marble"); self.bx(-1, v + 7, 2, 1, v + 8, 2, "crystal_blue");
        for (u, w) in [(-9, 4), (9, 4)] { self.statuette(u, v, w); }
        for (u, w) in [(-4, 2), (4, 2), (-4, 6), (4, 6)] { let b = if w == 2 { v + 2 } else { v + 2 }; self.bx(u, b, w, u, v + 11, w, "brass"); }
        self.bx(-4, v + 12, 2, 4, v + 12, 6, "aether_gold_slab"); for u in [-2, 0, 2] { for k in 0..3 { self.brut_t(u, v + 11 - k, 6, "banner_blue", 0); } }
        for (u, w) in [(-6, 7), (6, 7)] { self.n(u, v + 1, w, "brazier_stand"); } for w in (11..=19).step_by(4) { for u in [-4, 4] { self.n(u, v, w, "brazier_stand"); } }
        for w in (8..=20).step_by(4) { for u in [-10, 10] { self.colonne(u, w, v, 24); } }
        for u in [-16, 16] { for w in (4..=16).step_by(4) { for k in 0..5 { self.brut_t(u + if u < 0 { -1 } else { 1 }, v + 15 + k, w, "banner_blue", if u < 0 { 1 } else { 3 }); } } }
        // la baie vitrée du fond, sur deux étages
        for u in -7..=7 { for y in v + 7..=v + 20 { self.t(u, y, 0, "window_arched", 2); self.n(u, y, 1, "air"); } } for u in [-8, 8] { self.bx(u, v + 7, 0, u, v + 20, 1, "aether_carved"); }
        // le dossier du trône (un éventail d'or et de cristaux contre le mur du fond), le baldaquin sur ses quatre colonnes
        for (du, h) in [(-3, 5), (-2, 7), (-1, 9), (0, 10), (1, 9), (2, 7), (3, 5)] { self.bx(du, v + 3, 1, du, v + 2 + h, 1, "aether_gold"); self.n(du, v + 3 + h, 1, if du == 0 { "crystal_blue_point_up_2" } else { "crystal_blue_point_up_1" }); }
        for (du, dv) in [(0, 8), (-1, 6), (1, 6), (0, 5)] { self.n(du, v + 3 + dv, 2, "crystal_blue"); }
        // l'oculus : une ouverture dans le toit, au-dessus de l'allée (le soleil tombe jusqu'au tapis)
        self.air(-3, 27, 11, 3, TOIT, 17);
        // les balcons latéraux (au premier étage), et leurs balustrades
        for (a, b, e) in [(-17, -14, -13), (14, 17, 13)] { self.bx(a, SOL_N1, 3, b, SOL_N1, 21, "polished_stone"); for w in 3..=21 { self.n(if a < 0 { b } else { a }, SOL_N1 + 1, w, "balustrade_stone"); } let _ = e; }
        // des cristaux suspendus et des lustres
        for (u, w) in [(-5, 10), (5, 10), (-5, 18), (5, 18)] { self.bx(u, v + 18, w, u, 26, w, "chain"); self.n(u, v + 17, w, "crystal_blue"); self.n(u, v + 16, w, "crystal_blue_point_down_2"); }
        for w in [6, 12, 18] { for u in [-13, 13] { self.lustre_a(u, v + 7, w, 27); } } for w in [10, 18] { self.lustre_a(0, v + 9, w, 27); }
        self.porte_w(-18, 12, 14, v, 3); self.porte_w(18, 12, 14, v, 3); // les portes secondaires
        // ---- le banquet : la table royale, des tables secondaires, des chaises, des lustres, des buffets, des tapis, l'office
        self.bx(-36, SOL_RDC, 50, -16, SOL_RDC, 62, "berber_rug");
        for u in -33..=-19 { self.n(u, v, 55, "table"); self.n(u, v, 56, "table"); self.t(u, v, 54, "chair", 2); self.t(u, v, 57, "chair", 0); if u % 3 == 0 { self.n(u, v + 1, 55, "candelabra"); } if u % 3 == 1 { self.n(u, v + 1, 56, "bread_basket"); } }
        self.t(-34, v, 55, "throne", 3); self.t(-18, v, 56, "armchair", 1);
        for (u0, w) in [(-34, 50), (-34, 61), (-22, 50), (-22, 61)] { for u in u0..u0 + 6 { self.n(u, v, w, "table"); if u % 2 == 0 { self.n(u, v + 1, w, "bottles"); } } for u in u0..u0 + 6 { self.t(u, v, if w == 50 { 51 } else { 60 }, "chair", if w == 50 { 0 } else { 2 }); } }
        for w in (50..=62).step_by(3) { self.n(-16, v, w, "barrel"); self.n(-36, v, w, "crate"); } for w in [52, 58] { for u in [-30, -22] { self.lustre_a(u, v + 6, w, 13); } }
        self.porte_w(-38, 56, 58, v, 3); // vers l'office
        self.escalier(-43, 50, SOL_SS1 + 1, 0, 1, 7, 3, "stone_bricks_stairs"); // l'escalier de service : des celliers (w 49) à l'office (w 57)
        // ---- la réception : un salon d'apparat (fauteuils, tables rondes, tapis, un piano de cristal : une harpe d'or)
        self.bx(16, SOL_RDC, 49, 34, SOL_RDC, 63, "carpet_blue");
        for (u, w) in [(19, 52), (25, 52), (31, 52), (19, 60), (25, 60), (31, 60)] { self.n(u, v, w, "round_table"); self.n(u, v + 1, w, "candle"); for (du, dw, f) in [(-1, 0, 3u8), (1, 0, 1), (0, -1, 2), (0, 1, 0)] { self.t(u + du, v, w + dw, "armchair", f); } }
        for u in (17..=33).step_by(4) { self.t(u, v, 48, "bookshelf", 2); self.t(u + 1, v, 48, "potted_fern", 2); } self.n(35, v, 56, "fireplace"); for w in [52, 60] { self.lustre_a(25, v + 6, w, 13); }
        self.porte_w(36, 56, 58, v, 3); // vers l'antichambre
        // ---- les deux jardins intérieurs : un arbre central, des fleurs, des bancs, des chemins, une fontaine, des galeries
        for (a, b) in [(-34, -18), (18, 34)] { let c = (a + b) / 2;
            self.bx(a, SOL_RDC, 27, b, SOL_RDC, 43, "grass"); self.bx(c - 1, SOL_RDC, 27, c + 1, SOL_RDC, 43, "flagstone"); self.bx(a, SOL_RDC, 34, b, SOL_RDC, 36, "flagstone");
            self.fontaine(c, v, 35); self.arbre(c - 5, v, 30, 5, "cherry_leaves"); self.arbre(c + 5, v, 40, 5, "wisteria_leaves");
            for (u, w) in [(a + 1, 28), (b - 1, 28), (a + 1, 42), (b - 1, 42), (c - 4, 35), (c + 4, 35)] { self.n(u, v, w, if (u + w) % 2 == 0 { "pink_flower" } else { "yellow_flower" }); }
            for w in [31, 39] { self.t(a + 2, v, w, "bench", 1); self.t(b - 2, v, w, "bench", 3); }
            // la galerie couverte autour : des colonnes au bord du jardin
            for w in (27..=43).step_by(3) { self.colonne(a, w, v, 10); self.colonne(b, w, v, 10); } for u in (a..=b).step_by(3) { self.colonne(u, 27, v, 10); self.colonne(u, 43, v, 10); }
            for w in [26, 44] { for u in (a - 1..=b + 1).step_by(6) { self.n(u, v + 8, w, "lantern"); } } }
        // les portes des galeries des jardins : vers les escaliers, les postes de garde, la galerie, l'arrière
        for (u, w0) in [(-37, 25), (37, 25), (-15, 34), (15, 34)] { self.porte_w(u, w0, w0 + 2, v, 3); } self.porte_u(46, -27, -25, v, 3); self.porte_u(46, 25, 27, v, 3); self.porte_u(23, -27, -25, v, 3); self.porte_u(23, 25, 27, v, 3);
        // ---- les postes de garde (ouest et est) : râteliers, tables, tabourets
        for u in [-14, 9] { self.piece(Piece::Garde, u, 24, u + 5, 45, v, 10); }
        // ---- la garde royale : repos (lits), armurerie (râteliers, armures), bureau du capitaine, salle d'entraînement
        self.piece(Piece::Chambre, -43, 2, -31, 11, v, 10); self.piece(Piece::Garde, -43, 13, -31, 22, v, 10); self.piece(Piece::Bibliotheque, -29, 2, -19, 9, v, 10);
        for u in (-28..=-20).step_by(3) { for w in [14, 18] { self.n(u, v, w, "fence"); self.n(u, v + 1, w, "hay_bale"); self.n(u, v + 2, w, "round_shield"); } } for w in [12, 21] { self.t(-29, v, w, "weapon_rack", 3); self.t(-19, v, w, "weapon_rack", 1); }
        self.porte_u(12, -38, -36, v, 3); self.porte_w(-30, 5, 7, v, 3); self.porte_w(-30, 15, 17, v, 3); self.porte_w(-24, 10, 10, v, 3); self.porte_u(10, -25, -23, v, 3); self.porte_u(23, -36, -34, v, 3);
        // ---- à l'est : la salle des trophées (statues, bannières, coffres) et la salle d'armes
        for u in (21..=41).step_by(5) { self.statuette(u, v, 3); self.t(u, v + 6, 2, "banner_red", 0); } for u in (22..=40).step_by(4) { self.n(u, v, 9, "chest"); } self.piece(Piece::Garde, 19, 13, 43, 22, v, 10);
        self.porte_u(12, 30, 32, v, 3); self.porte_u(23, 34, 36, v, 3);
        // ---- les escaliers des ailes : de l'aile au premier étage (vers le sud), puis au deuxième (vers le nord)
        for (a, c, f1, f2, d) in [(-43, -38, -43, -40, -37), (38, 43, 42, 39, 37)] {
            self.air(a, v, 24, c, 31, 45);
            self.escalier(f1, 26, v, 0, 1, 11, 2, "aether_marble_stairs"); // du rdc (v 3) au premier (v 14), w 26..36
            self.bx(a, SOL_N1, 37, c, SOL_N1, 40, "polished_stone"); // le palier du premier
            self.escalier(f2, 39, SOL_N1 + 1, 0, -1, 10, 2, "aether_marble_stairs"); // du premier (v 14) au deuxième (v 24), w 39..30
            self.bx(a, SOL_N2, 24, c, SOL_N2, 29, "polished_stone"); // le palier du deuxième
            self.porte_w(d, 25, 25, v, 3); self.porte_w(d, 38, 39, SOL_N1 + 1, 3); self.porte_w(d, 25, 27, SOL_N2 + 1, 3); self.n(if d < 0 { d - 1 } else { d + 1 }, v + 7, 31, "lantern"); }
        // ---- l'escalier qui descend aux sous-sols, depuis l'armurerie et la salle d'armes ; la lumière des salles
        self.escalier(-42, 21, SOL_SS1 + 1, 0, -1, 7, 2, "stone_bricks_stairs"); self.air(-42, SOL_SS1 + 1, 21, -41, SOL_RDC, 22); self.porte_u(21, -42, -41, SOL_SS1 + 1, 3);
        self.escalier(41, 21, SOL_SS1 + 1, 0, -1, 7, 2, "stone_bricks_stairs"); self.air(41, SOL_SS1 + 1, 21, 42, SOL_RDC, 22);
        for s in SALLES.iter().filter(|s| s.niveau == 0 && s.b.5 <= 12) { let (u0, w0, u1, w1, _, _) = s.b; if u1 - u0 >= 4 && w1 - w0 >= 4 && !s.nom.starts_with("Galeries") && !s.nom.starts_with("Escalier") { self.lustre_a((u0 + u1) / 2, v + 6, (w0 + w1) / 2, SOL_N1); } }
    }

    fn premier(&mut self) {
        let v = SOL_N1 + 1;
        // ---- la salle du Conseil des cinq factions : une table ronde, la projection de la capitale (un cercle de cristal et un
        // rayon de lumière au-dessus du Puits en miniature), cinq sièges aux couleurs des factions, des gradins, des places
        // pour les conseillers, des balcons d'observation au deuxième étage
        // trois gradins en anneaux (un, deux, trois blocs de haut) autour de l'arène, coupés par trois allées au niveau du sol
        // (vers la porte du hall au sud, vers les galeries à l'est et à l'ouest) ; sur le bord de chaque gradin, des sièges
        // des marches de marbre qui montent vers l'extérieur
        let (cu, cw) = (0, 34); let dos = |du: i32, dw: i32| -> u8 { if dw.abs() >= du.abs() { if dw > 0 { 0 } else { 2 } } else if du > 0 { 1 } else { 3 } };
        for du in -12i32..=12 { for dw in -11i32..=11 { let d = ((du * du + dw * dw) as f64).sqrt(); let (u, w) = (cu + du, cw + dw);
            if (4.5..5.5).contains(&d) { self.n(u, v, w, "round_table"); continue; }
            let allee = (du.abs() <= 1 && dw > 0) || (dw.abs() <= 1 && du.abs() > 5); if allee || d < 7.5 { continue; }
            // le bord de chaque gradin est une marche (on s'y assoit), le dessus du gradin derrière elle est plein
            let h = if d < 9.0 { 1 } else if d < 10.5 { 2 } else { 3 }; self.bx(u, v, w, u, v + h - 2, w, "aether_marble");
            let bord = [7.5, 9.0, 10.5][(h - 1) as usize]; if d < bord + 0.9 { self.t(u, v + h - 1, w, "aether_marble_stairs", dos(du, dw)); } else { self.n(u, v + h - 1, w, "polished_stone"); } } }
        self.bx(cu - 1, v - 1, cw - 1, cu + 1, v - 1, cw + 1, "aether_rune"); self.n(cu, v - 1, cw, "crystal_blue"); self.bx(cu, v, cw, cu, v + 6, cw, "light_beam"); self.n(cu, v + 7, cw, "crystal_blue"); self.lustre_a(cu, v + 10, cw, 28);
        let couleurs = ["wool_white", "wool_blue", "wool_red", "wool_green", "wool_purple"]; let bannieres = ["banner_gold", "banner_blue", "banner_red", "banner_green", "banner_violet"];
        for k in 0..5 { let a = k as f64 / 5.0 * std::f64::consts::TAU + std::f64::consts::FRAC_PI_2; let (du, dw) = ((a.cos() * 6.5).round() as i32, (a.sin() * 6.5).round() as i32);
            self.n(cu + du, v - 1, cw + dw, couleurs[k]); self.t(cu + du, v, cw + dw, "armchair", dos(du, dw));
            let (bu, bw, f) = [(0, -11, 0), (-12, -6, 1), (12, -6, 3), (-12, 8, 1), (12, 8, 3)][k]; for y in v + 3..=v + 7 { self.brut_t(cu + bu, y, cw + bw, bannieres[k], f); } } // à plat contre les murs
        self.bx(-12, SOL_N2, 23, -10, SOL_N2, 45, "polished_stone"); self.bx(10, SOL_N2, 23, 12, SOL_N2, 45, "polished_stone"); for w in 23..=45 { self.n(-10, SOL_N2 + 1, w, "balustrade_stone"); self.n(10, SOL_N2 + 1, w, "balustrade_stone"); }
        self.porte_u(46, -2, 2, v, 3); self.porte_u(47, -2, 2, v, 3); self.porte_w(-13, 33, 35, v, 3); self.porte_w(13, 33, 35, v, 3); self.porte_w(-13, 33, 35, SOL_N2 + 1, 3); self.porte_w(13, 33, 35, SOL_N2 + 1, 3);
        // ---- les archives royales, sur deux hauteurs : rayonnages contre les murs, une passerelle au deuxième (avec échelles et
        // un escalier), des tables de lecture, des cristaux de mémoire ; les archives interdites derrière des barreaux ; une
        // salle de consultation privée
        let (a0, a1) = (-43, -15); let p = SOL_N2;
        // les rayonnages, du sol jusqu'au plafond, contre les quatre murs (la porte de l'est exceptée)
        for y in v..=28 { for u in a0..=a1 { self.n(u, y, 48, "bookshelf"); self.n(u, y, 64, "bookshelf"); } for w in 49..=63 { self.n(a0, y, w, "bookshelf"); if !((50..=51).contains(&w) && y <= v + 2) { self.n(a1, y, w, "bookshelf"); } } }
        // la passerelle (au niveau du deuxième étage) le long des rayonnages du nord, du sud et de l'ouest, sa balustrade
        self.bx(a0 + 1, p, 49, a1 - 1, p, 51, "planks_dark"); self.bx(a0 + 1, p, 61, a1 - 1, p, 63, "planks_dark"); self.bx(a0 + 1, p, 49, a0 + 3, p, 63, "planks_dark");
        for u in a0 + 4..=a1 - 1 { if u != -38 && u != -37 { self.n(u, p + 1, 52, "balustrade_wood"); } self.n(u, p + 1, 60, "balustrade_wood"); } for w in 52..=60 { self.n(a0 + 4, p + 1, w, "balustrade_wood"); }
        self.escalier(-38, 61, v, 0, -1, 10, 2, "planks_stairs"); // l'escalier de la passerelle, de w 61 (en bas) à w 52
        // des échelles contre les rayonnages, du sol au plafond (elles traversent la passerelle)
        for u in [-33, -25, -19] { self.bx(u, p, 49, u, p, 49, "air"); for y in v..=28 { self.t(u, y, 49, "ladder", 2); } }
        for u in [-30, -22] { self.bx(u, p, 63, u, p, 63, "air"); for y in v..=28 { self.t(u, y, 63, "ladder", 0); } }
        for w in [53, 58] { self.bx(a0 + 1, p, w, a0 + 1, p, w, "air"); for y in v..=28 { self.t(a0 + 1, y, w, "ladder", 3); } }
        for u in [-34, -28, -22] { for w in [54, 58] { self.n(u, v, w, "table"); self.n(u + 1, v, w, "table"); self.n(u, v + 1, w, "candle"); self.n(u + 1, v + 1, w, "books_pile"); self.t(u, v, w - 1, "chair", 2); self.t(u + 1, v, w + 1, "chair", 0); } }
        for u in [-31, -25] { self.n(u, v, 56, "aether_carved"); self.n(u, v + 1, 56, "crystal_violet_point_up_1"); } 
        self.bx(-42, v, 55, -40, v + 2, 55, "iron_bars"); self.n(-42, v, 52, "rune_chest"); self.n(-41, v, 52, "rune_chest"); // les archives interdites (un coin fermé)
        self.porte_w(-14, 50, 51, v, 3); // depuis le balcon du hall
        // ---- le quartier diplomatique : un couloir, et chaque pièce meublée ; de petites terrasses sur la façade
        self.piece(Piece::Salle, 15, 48, 27, 53, v, 9); self.piece(Piece::Bibliotheque, 29, 48, 35, 53, v, 9); self.piece(Piece::Salle, 37, 48, 43, 53, v, 9);
        self.piece(Piece::Salon, 15, 59, 23, 64, v, 9); self.piece(Piece::Chambre, 25, 59, 33, 64, v, 9); self.piece(Piece::Chambre, 35, 59, 43, 64, v, 9);
        for u in [21, 32, 40] { self.porte_u(54, u, u + 1, v, 3); self.porte_u(58, u - 2, u - 1, v, 3); } self.porte_w(13, 50, 51, v, 3); // depuis le balcon du hall
        for u in [29, 39] { self.air(u, v, 65, u + 1, v + 2, 67); self.bx(u - 1, SOL_N1, 68, u + 2, SOL_N1, 69, "aether_marble"); for (x, z) in [(u - 1, 69), (u, 69), (u + 1, 69), (u + 2, 69), (u - 1, 68), (u + 2, 68)] { self.n(x, v, z, "balustrade_stone"); } self.n(u - 1, v + 1, 69, "flower_pot"); }
        // ---- les galeries supérieures (autour des jardins, au-dessus des galeries du rez-de-chaussée) : des balcons sur les
        // jardins, des passages entre les ailes ; les couloirs des appartements ; quatre appartements de dignitaires
        for (a, b) in [(-34, -18), (18, 34)] { for w in [26, 44] { for u in a..=b { self.n(u, v, w, "balustrade_stone"); } } for u in [a - 1, b + 1] { for w in 27..=43 { self.n(u, v, w, "balustrade_stone"); } }
            self.air(a, SOL_N1, 27, b, SOL_N1 + 9, 43); } // (le vide des jardins jusqu'au ciel)
        self.porte_u(46, -29, -27, v, 3); self.porte_u(46, 27, 29, v, 3); self.porte_u(23, -29, -27, v, 3); self.porte_u(23, 27, 29, v, 3);
        for (u0, u1) in [(-43, -31), (-29, -19), (19, 29), (31, 43)] { self.porte_u(19, (u0 + u1) / 2 - 1, (u0 + u1) / 2, v, 3); self.appartement(u0, 2, u1, 18, v, 9); }
        self.porte_w(-18, 20, 22, v, 3); self.porte_w(18, 20, 22, v, 3); // vers les balcons de la salle du trône
        for (u, w) in [(-30, 21), (30, 21)] { self.n(u, v + 6, w, "lantern"); }
        for s in SALLES.iter().filter(|s| s.niveau == 1 && s.nom.starts_with("Galeries")) { let (u0, w0, u1, w1, _, _) = s.b; for w in (w0..=w1).step_by(10) { for u in [u0, u1] { self.n(u, v + 7, w, "lantern"); } } }
    }
    /// Un appartement de dignitaire : une chambre, un bureau, un rangement, un petit salon, une salle d'eau (porte au sud).
    fn appartement(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, h: i32) {
        let wm = (w0 + w1) / 2; self.bx(u0, v, wm, u1, v + h - 1, wm, "aether_marble"); self.air((u0 + u1) / 2, v, wm, (u0 + u1) / 2, v + 2, wm);
        self.piece(Piece::Chambre, u0, w0, u1, wm - 1, v, h); self.piece(Piece::Salon, u0, wm + 1, u1, w1, v, h);
        self.n(u1, v, wm - 2, "wardrobe"); self.n(u0, v, wm + 2, "writing_desk"); self.t(u0 + 1, v, wm + 2, "chair", 1); self.n(u1, v, wm + 2, "cauldron"); self.n(u1, v, wm + 3, "bucket");
    }

    fn deuxieme(&mut self) {
        let v = SOL_N2 + 1;
        // ---- les appartements royaux : chambre (17 × 15), dressing, salle de bains, salon privé, bureau, salle à manger,
        // bibliothèque ; des tissus bleu royal, du bois sombre, du marbre ; la terrasse panoramique au-dessus de l'entrée
        self.bx(28, SOL_N2, 51, 42, SOL_N2, 63, "carpet_blue");
        for u in [33, 37] { self.n(u, v, 52, "bed"); self.n(u, v, 53, "bed_foot"); } self.bx(32, v + 3, 51, 38, v + 3, 54, "wool_blue"); for (u, w) in [(32, 51), (38, 51), (32, 54), (38, 54)] { self.bx(u, v, w, u, v + 2, w, "planks_dark"); }
        self.n(31, v, 52, "chest"); self.n(39, v, 52, "chest"); self.t(42, v, 58, "fireplace", 1); self.t(40, v, 57, "armchair", 1); self.t(40, v, 59, "armchair", 1); self.n(28, v, 63, "wardrobe"); self.n(29, v, 63, "wardrobe"); self.lustre_a(35, v + 5, 57, TOIT);
        for u in 16..=24 { self.n(u, v, 64, "wardrobe"); } for u in 16..=24 { if u % 2 == 0 { self.n(u, v, 59, "dresser"); } } self.n(20, v, 62, "sun_mirror");
        self.bx(17, SOL_N2, 50, 23, SOL_N2, 55, "aether_marble"); self.bx(18, v - 1, 51, 22, v - 1, 54, "water"); for u in 17..=23 { self.n(u, v, 50, "aether_carved"); self.n(u, v, 55, "aether_carved"); } for w in 51..=54 { self.n(17, v, w, "aether_carved"); self.n(23, v, w, "aether_carved"); } self.n(16, v, 49, "flower_pot");
        self.piece(Piece::Salon, -12, 56, 12, 64, v, 8); self.piece(Piece::Bibliotheque, 3, 47, 12, 54, v, 8);
        for u in -10..=-2 { self.n(u, v, 50, "table"); self.n(u, v, 51, "table"); self.t(u, v, 49, "chair", 2); self.t(u, v, 52, "chair", 0); if u % 2 == 0 { self.n(u, v + 1, 50, "candelabra"); } } self.lustre_a(-6, v + 5, 50, TOIT);
        for u in 27..=43 { self.t(u, v, 47, "bookshelf", 0); }
        self.porte_w(26, 57, 59, v, 3); self.porte_u(58, 21, 22, v, 3); self.porte_u(46, 30, 31, v, 3); /* l'entrée des appartements, depuis la galerie est */ self.porte_w(13, 59, 61, v, 3); self.porte_w(14, 59, 61, v, 3); self.porte_u(55, 6, 7, v, 3); self.porte_u(55, -6, -5, v, 3); self.porte_w(2, 50, 52, v, 3); self.porte_u(49, 33, 34, v, 3);
        self.porte_w(13, 47, 48, v, 3); self.porte_w(14, 47, 48, v, 3); // vers la galerie du deuxième est
        // la terrasse panoramique : sur le portique, au-dessus de l'entrée
        self.air(-3, v, 65, 3, v + 2, 67); self.bx(-13, SOL_N2, 68, 13, SOL_N2, 72, "aether_marble"); for u in -13..=13 { self.n(u, v, 72, "balustrade_stone"); } for w in 68..=71 { self.n(-13, v, w, "balustrade_stone"); self.n(13, v, w, "balustrade_stone"); }
        for u in [-10, -6, 6, 10] { self.n(u, v, 70, "potted_fern"); } self.t(-2, v, 70, "bench", 0); self.t(2, v, 70, "bench", 0);
        // ---- les galeries et couloirs du deuxième, deux appartements de dignitaires
        for (a, b) in [(-34, -18), (18, 34)] { self.air(a, SOL_N2, 27, b, SOL_N2 + 9, 43); for w in [26, 44] { for u in a..=b { self.n(u, v, w, "balustrade_stone"); } } }
        self.porte_u(23, -29, -27, v, 3); self.porte_u(23, 27, 29, v, 3); self.porte_u(46, -29, -27, v, 3); self.porte_u(19, -32, -30, v, 3); self.porte_u(19, 30, 32, v, 3);
        self.appartement(-43, 2, -19, 18, v, 8); self.appartement(19, 2, 43, 18, v, 8);
        // ---- l'escalier du toit : depuis les couloirs du deuxième (aux deux bouts), vers le nord
        self.escalier(-40, 20, v, 1, 0, 9, 2, "aether_marble_stairs"); self.escalier(40, 20, v, -1, 0, 9, 2, "aether_marble_stairs"); // le long des couloirs, vers le centre
    }

    fn toits(&mut self) {
        let v = TOIT + 1;
        // ---- les terrasses : des balustrades au bord, des jardins suspendus (jardinières, arbres en pot), des pergolas, des
        // bancs, des points de vue ; les jardins intérieurs restent ouverts sur le ciel
        for u in -45..=45 { self.n(u, v, 0, "balustrade_stone"); self.n(u, v, 67, "balustrade_stone"); } for w in 0..=67 { self.n(-45, v, w, "balustrade_stone"); self.n(45, v, w, "balustrade_stone"); }
        for (a, b) in [(-34, -18), (18, 34)] { for w in [26, 44] { for u in a - 1..=b + 1 { self.n(u, v, w, "balustrade_stone"); } } for u in [a - 1, b + 1] { for w in 26..=44 { self.n(u, v, w, "balustrade_stone"); } } }
        for (u0, u1) in [(-42, -16), (16, 42)] { for w in (50..=64).step_by(7) { for u in (u0..=u1).step_by(4) { self.n(u, v, w, "flower_box"); self.n(u + 1, v, w, "potted_fern"); } } }
        for (u, w) in [(-40, 10), (-25, 10), (25, 10), (40, 10), (-40, 58), (40, 58)] { self.n(u, v, w, "aether_carved"); self.arbre(u, v + 1, w, 3, "cherry_leaves"); }
        for (u0, w0) in [(-38, 52), (26, 52), (-30, 4), (22, 4)] { for (du, dw) in [(0, 0), (6, 0), (0, 5), (6, 5)] { self.bx(u0 + du, v, w0 + dw, u0 + du, v + 3, w0 + dw, "wood_pillar"); } self.bx(u0, v + 4, w0, u0 + 6, v + 4, w0 + 5, "wisteria_leaves"); self.t(u0 + 3, v, w0 + 2, "bench", 0); }
        for (u, w) in [(-12, 6), (12, 6), (-12, 60), (12, 60)] { self.t(u, v, w, "bench", if w < 30 { 0 } else { 2 }); }
        // l'escalier du toit débouche : une petite loge au-dessus de chacun
        for (a, c) in [(-41, -30), (30, 41)] { for (u, w) in [(a, 19), (c, 19), (a, 23), (c, 23)] { self.bx(u, v, w, u, v + 3, w, "column_shaft"); } self.bx(a, v + 4, 19, c, v + 4, 23, "aether_marble_slab"); }
        // ---- quatre tourelles d'angle et leurs petites coupoles ; le bâtiment central plus haut : l'observatoire sous sa coupole
        for (u, w) in [(-41, 4), (41, 4), (-41, 63), (41, 63)] { self.body(u - 3, w - 3, u + 3, w + 3, v, v + 10, false); self.porte_w(if u < 0 { u + 3 } else { u - 3 }, w, w, v + 1, 3); self.dome(u, w, v + 11, 2, "aether_blue"); self.brut_t(u, v + 6, if w < 30 { w + 4 } else { w - 4 }, "banner_blue", if w < 30 { 0 } else { 2 }); }
        // l'observatoire : des fenêtres panoramiques, l'instrument (des anneaux d'or autour d'un globe de cristal), des cartes
        // du ciel, des cristaux ; une porte sur le toit
        self.body(-8, 26, 8, 42, TOIT, TOIT + 13, true); self.creuser(&salle("Observatoire royal").unwrap(), "polished_stone");
        for w in (28..=40).step_by(3) { self.bx(-8, v + 2, w, -8, v + 8, w + 1, "aether_glass"); self.bx(8, v + 2, w, 8, v + 8, w + 1, "aether_glass"); } for u in (-6..=5).step_by(3) { self.bx(u, v + 2, 26, u + 1, v + 8, 26, "aether_glass"); self.bx(u, v + 2, 42, u + 1, v + 8, 42, "aether_glass"); }
        let (cu, cw) = (0, 34); self.bx(cu - 1, v, cw - 1, cu + 1, v, cw + 1, "brass_dark"); self.n(cu, v + 1, cw, "column_shaft"); self.n(cu, v + 2, cw, "column_shaft"); self.n(cu, v + 4, cw, "crystal_blue");
        self.n(cu, v + 3, cw, "brass"); for dw in [-3, 3] { self.n(cu, v, cw + dw, "brass_dark"); self.n(cu, v + 1, cw + dw, "column_shaft"); self.n(cu, v + 2, cw + dw, "column_shaft"); self.n(cu, v + 3, cw + dw, "brass"); }
        self.ring_of(cu, cw, v + 4, 3.0, true, "brass"); // l'anneau de l'horizon, et le méridien (dans le plan u-v), ses cases reliées
        let mut prev = (3, 0); for k in 1..=48 { let a = k as f64 / 48.0 * std::f64::consts::TAU; let p = ((a.cos() * 3.0).round() as i32, (a.sin() * 3.0).round() as i32);
            if p.0 != prev.0 && p.1 != prev.1 { self.n(cu + p.0, v + 4 + prev.1, cw, "brass"); } if (p.0, p.1) != (0, -3) { self.n(cu + p.0, v + 4 + p.1, cw, "brass"); } prev = p; }
        for w in [28, 40] { self.brut_t(-7, v + 3, w, "painting", 1); self.brut_t(7, v + 3, w, "painting", 3); } for (u, w) in [(-6, 28), (6, 28), (-6, 40), (6, 40)] { self.n(u, v, w, "table"); self.n(u, v + 1, w, "crystal_violet_point_up_1"); }
        self.porte_u(42, -1, 1, v, 3); self.dome(0, 34, TOIT + 14, 6, "aether_blue"); self.n(0, TOIT + 26, 34, "crystal_blue_point_up_2"); self.lustre_a(0, v + 9, 34, TOIT + 13);
        // le toit du hall et du conseil (plus haut) : des terrasses à balustrade
        for u in -13..=13 { self.n(u, v, 46, "balustrade_stone"); }
    }

    /// La lumière : une lanterne ne porte qu'à quatorze blocs, en perdant un niveau à chaque bloc (en ligne brisée, pas à vol
    /// d'oiseau), et le jour n'entre que par le haut ; une grande salle éclairée par un seul lustre au plafond reste donc dans
    /// la pénombre. Ici : des lanternes murales tout autour de chaque pièce (tous les quatre blocs, au-dessus des portes), des
    /// lustres bas (quatre blocs au-dessus du sol, tous les six blocs) dans les pièces d'un étage, et des lumières posées à la
    /// main dans les grandes salles (le hall, le trône, le Conseil, les archives, le sanctuaire).
    fn eclairer(&mut self) {
        let a_la_main = ["Grand hall", "Galerie de", "Salle du trône", "Salle du Conseil", "Archives", "Jardin", "Sanctuaire"];
        for s in SALLES { if a_la_main.iter().any(|n| s.nom.starts_with(n)) { continue; } let (u0, w0, u1, w1, v0, v1) = s.b; let y = v0 + 3.min(v1 - v0);
            // (contre un mur seulement : pas devant une fenêtre, dont les embrasures tombent en u ≡ 2 ou 3 (mod 5) et en w ≡ 3
            // ou 4 (mod 6), ni là où la pièce s'ouvre sur une autre)
            for u in u0..=u1 { if u.rem_euclid(5) == 4 { if !dans_salle(u, y, w0 - 1) { self.n(u, y, w0, "wall_lantern"); } if !dans_salle(u, y, w1 + 1) { self.n(u, y, w1, "wall_lantern"); } } }
            for w in w0..=w1 { if w.rem_euclid(6) == 0 { if !dans_salle(u0 - 1, y, w) { self.n(u0, y, w, "wall_lantern"); } if !dans_salle(u1 + 1, y, w) { self.n(u1, y, w, "wall_lantern"); } } }
            if v1 - v0 <= 12 && u1 - u0 >= 6 && !s.nom.starts_with("Galeries") && w1 - w0 >= 6 { let h = (v0 + 4).min(v1); let (nu, nw) = ((u1 - u0) / 7 + 1, (w1 - w0) / 7 + 1); for i in 0..nu { for j in 0..nw { let u = u0 + (u1 - u0) * (2 * i + 1) / (2 * nu); let w = w0 + (w1 - w0) * (2 * j + 1) / (2 * nw); self.lustre_a(u, h, w, v1 + 1); } } } }
        // le grand hall : des lanternes aux murs, des lustres sous les balcons
        let v = SOL_RDC + 1; for u in [-8, -4, 4, 8] { self.n(u, v + 3, 65, "wall_lantern"); self.n(u, v + 3, 47, "wall_lantern"); } // (les murs de l'est et de l'ouest portent les escaliers)
        for (u, w) in [(-10, 48), (10, 48), (-5, 48), (5, 48)] { self.lustre_a(u, v + 5, w, SOL_N1); }
        for w in [53, 59, 64] { for u in [-9, -7, 7, 9] { self.n(u, v + 3, w, "wall_lantern"); } } // (contre les colonnes)
        // la galerie de l'Éternité : des lanternes contre les colonnes
        for w in (26..=44).step_by(4) { for u in [-5, 5] { self.n(u, v + 3, w, "wall_lantern"); } }
        // les cages d'escalier des ailes : des lanternes à chaque étage, contre le mur intérieur
        for (u, w) in [(-38, 31), (-38, 43), (38, 31), (38, 43)] { for y in [v + 3, SOL_N1 + 4, SOL_N2 + 4] { self.n(u, y, w, "wall_lantern"); } }
        // la salle du trône : des lanternes le long des murs (sous les balcons), et sur le mur du sud
        for w in (4..=20).step_by(4) { self.n(-17, v + 3, w, "wall_lantern"); self.n(17, v + 3, w, "wall_lantern"); } for w in (8..=20).step_by(4) { for u in [-11, -9, 9, 11] { self.n(u, v + 3, w, "wall_lantern"); } } for u in [-14, -9, 9, 14] { self.n(u, v + 3, 21, "wall_lantern"); }
        for (u, w) in [(-15, 5), (15, 5), (-15, 12), (15, 12), (-15, 19), (15, 19)] { self.lustre_a(u, v + 5, w, SOL_N1); }
        // le Conseil : des lanternes sur le haut des gradins contre les murs, quatre lustres au-dessus de l'arène
        let v = SOL_N1 + 1; for w in [26, 30, 38, 42] { self.n(-12, v + 3, w, "wall_lantern"); self.n(12, v + 3, w, "wall_lantern"); } for u in [-8, -4, 4, 8] { self.n(u, v + 3, 23, "wall_lantern"); self.n(u, v + 3, 45, "wall_lantern"); }
        for (du, dw) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] { self.lustre_a(du, v + 6, 34 + dw, 28); }
        for k in 0..5 { let a = (k as f64 + 0.5) / 5.0 * std::f64::consts::TAU + std::f64::consts::FRAC_PI_2; self.n((a.cos() * 6.5).round() as i32, v, 34 + (a.sin() * 6.5).round() as i32, "brazier_stand"); } // entre les sièges des dirigeants
        // les archives : des lanternes dans les rayonnages, en bas et au niveau de la passerelle ; plus de lustres, plus bas
        for u in (-41..=-17).step_by(3) { for y in [v + 2, v + 6, SOL_N2 + 3] { if u != -25 && u != -19 && u != -33 { self.n(u, y, 48, "wall_lantern"); } if u != -30 && u != -22 { self.n(u, y, 64, "wall_lantern"); } } } /* (pas sur les échelles) */ for w in (51..=61).step_by(5) { for y in [v + 3, SOL_N2 + 3] { self.n(-43, y, w, "wall_lantern"); } self.n(-15, v + 3, w + 1, "wall_lantern"); }
        for (u, w) in [(-34, 53), (-34, 59), (-19, 56)] { self.lustre_a(u, v + 5, w, 29); } for (u, w) in [(-34, 52), (-26, 52), (-34, 60), (-26, 60)] { self.n(u, v, w, "candelabra"); }
        // le jour, dans les grandes salles du milieu : de hautes fenêtres de part et d'autre de la grande porte (le hall) ; de
        // grandes baies du Conseil sur les galeries des jardins, et deux fentes dans le toit le long de l'observatoire ; un
        // puits de lumière au-dessus de la salle de lecture des archives (une balustrade autour, sur le toit)
        for u in [-11, -10, -7, -6, 6, 7, 10, 11] { for y in SOL_RDC + 3..=SOL_RDC + 12 { self.t(u, y, 67, "window_arched", 0); self.n(u, y, 66, "air"); } }
        for u in [-14i32, -13, 13, 14] { for w in [26, 27, 28, 29, 30, 38, 39, 40, 41, 42] { for y in SOL_N1 + 2..=SOL_N1 + 8 { if u.abs() == 14 { self.t(u, y, w, "window_arched", if u < 0 { 3 } else { 1 }); } else { self.n(u, y, w, "air"); } } } }
        for u in [-9, 9] { self.air(u, 28, 25, u, TOIT, 43); for w in 24..=44 { self.n(u + if u < 0 { -1 } else { 1 }, TOIT + 1, w, "balustrade_stone"); } }
        self.air(-30, 29, 54, -22, TOIT + 1, 58); for u in -31..=-21 { self.n(u, TOIT + 1, 53, "balustrade_stone"); self.n(u, TOIT + 1, 59, "balustrade_stone"); } for w in 54..=58 { self.n(-31, TOIT + 1, w, "balustrade_stone"); self.n(-21, TOIT + 1, w, "balustrade_stone"); }
        for (u, w) in [(-3, 10), (3, 10), (-3, 18), (3, 18)] { self.n(u, TOIT + 1, w, "balustrade_stone"); } for u in -4..=4 { self.n(u, TOIT + 1, 10, "balustrade_stone"); self.n(u, TOIT + 1, 18, "balustrade_stone"); } for w in 10..=18 { self.n(-4, TOIT + 1, w, "balustrade_stone"); self.n(4, TOIT + 1, w, "balustrade_stone"); }
        // le sanctuaire : quatre braseros de plus (il reste plus sombre que le reste, c'est voulu)
        for (u, w) in [(-6, 4), (6, 4), (-9, 14), (10, 14)] { self.n(u, SOL_SS2 + 1, w, "brazier_stand"); }
    }

    /// Des panneaux de pierre d'Éther lumineuse (« star_lit ») dans l'épaisseur des murs de chaque pièce, tous les deux
    /// blocs, à deux hauteurs. Posés juste après le creusement des salles : les portes et les fenêtres, percées ensuite, les
    /// retirent là où elles passent (rien ne reste en l'air dans une embrasure).
    fn panneaux(&mut self) {
        for s in SALLES { if ["Jardin", "Archives", "Sanctuaire", "Observatoire"].iter().any(|n| s.nom.starts_with(n)) { continue; } let (u0, w0, u1, w1, v0, v1) = s.b;
            // des panneaux de pierre d'Éther lumineuse dans l'épaisseur des murs, tous les deux blocs, à deux hauteurs
            for y in [v0 + 1, (v0 + 5).min(v1)] { for u in u0..=u1 { if u.rem_euclid(2) == 0 { if !dans_salle(u, y, w0 - 1) { self.n(u, y, w0 - 1, "star_lit"); } if !dans_salle(u, y, w1 + 1) { self.n(u, y, w1 + 1, "star_lit"); } } }
                for w in w0..=w1 { if w.rem_euclid(2) == 0 { if !dans_salle(u0 - 1, y, w) { self.n(u0 - 1, y, w, "star_lit"); } if !dans_salle(u1 + 1, y, w) { self.n(u1 + 1, y, w, "star_lit"); } } } }
        }
    }

    fn facades(&mut self) {
        // ---- les fenêtres de tous les étages, sur les quatre façades (à l'extérieur du verre, à l'intérieur l'embrasure)
        for (v, _) in [(SOL_RDC + 3, 0), (SOL_N1 + 3, 1), (SOL_N2 + 3, 2)] {
            self.fenetres_w(67, 66, -43, -16, v, 5); self.fenetres_w(67, 66, 16, 43, v, 5); self.fenetres_w(0, 1, -43, -20, v, 5); self.fenetres_w(0, 1, 20, 43, v, 5);
            self.fenetres_u(-45, -44, 3, 64, v, 6); self.fenetres_u(45, 44, 3, 64, v, 6); }
        // ---- la façade principale : le grand escalier (29 de large), le portique de colonnes, l'entrée de 9 blocs (portes de
        // bronze ouvertes), un fronton sculpté, une frise d'inscriptions, des bannières royales, des luminaires d'Éther,
        // les statues des anciens dirigeants
        for k in 0..4 { for u in -14..=14 { self.bx(u, -1, 68 + k, u, SOL_RDC - k, 68 + k, "aether_marble"); if k > 0 { self.t(u, SOL_RDC - k + 1, 68 + k, "aether_marble_stairs", 2); } } }
        for u in -14..=14 { self.n(u, SOL_RDC, 68, "polished_stone"); }
        self.air(-4, SOL_RDC + 1, 66, 4, SOL_RDC + 10, 67); for v in SOL_RDC + 1..=SOL_RDC + 10 { self.n(-5, v, 68, "brass_dark"); self.n(5, v, 68, "brass_dark"); } for u in -5..=5 { self.n(u, SOL_RDC + 11, 68, "brass_dark"); }
        for v in SOL_RDC + 1..=SOL_RDC + 9 { self.brut_t(-4, v, 68, "door", 0); self.brut_t(4, v, 68, "door", 0); }
        for u in (-13i32..=13).step_by(4) { if u.abs() > 5 { self.colonne(u, 69, SOL_RDC + 1, 18); } } for u in [-6, 6] { self.colonne(u, 69, SOL_RDC + 1, 18); }
        self.bx(-14, SOL_RDC + 19, 68, 14, SOL_RDC + 19, 70, "lintel"); self.bx(-15, SOL_RDC + 20, 68, 15, SOL_RDC + 20, 70, "aether_gold_slab");
        for k in 0..7 { let (a, b) = (-14 + 2 * k, 14 - 2 * k); for u in a..=b { self.n(u, SOL_RDC + 21 + k, 69, if u == a || u == b { "aether_marble" } else { "aether_carved" }); } } self.n(0, SOL_RDC + 25, 70, "crystal_blue");
        for u in -9..=9 { if u % 2 == 0 { self.n(u, SOL_RDC + 12, 67, "aether_rune"); } }
        for u in [-12, -8, 8, 12] { for k in 0..4 { self.brut_t(u, SOL_RDC + 13 + k, 68, "banner_blue", 0); } }
        for u in [-16, 16] { self.n(u, 0, 72, "aether_carved"); self.n(u, 1, 72, "brazier_stand"); self.n(u, 2, 72, "crystal_blue_point_up_1"); }
        for u in [-20, 20] { self.bx(u - 1, -1, 70, u + 1, 1, 72, "aether_carved"); self.statue(u, 71, 2, 1, if u < 0 { 0 } else { 1 }); }
        // des pilastres et des bannières le long des ailes, des corniches
        for u in (-43i32..=43).step_by(10) { if u.abs() > 15 { self.bx(u, SOL_RDC + 1, 68, u, TOIT, 68, "aether_carved"); self.brut_t(u, SOL_N1 + 2, 69, "banner_blue", 0); self.brut_t(u, SOL_N1 + 3, 69, "banner_blue", 0); } }
        // ---- les accès secondaires : la porte des ambassades (ouest), la porte de service de la galerie technique (est)
        self.air(-45, SOL_RDC + 1, 56, -44, SOL_RDC + 3, 57); self.bx(-45, SOL_RDC + 1, 56, -45, SOL_RDC + 3, 57, "aether_alloy_lattice");
        self.air(44, SOL_RDC + 1, 30, 45, SOL_RDC + 3, 31); self.bx(45, SOL_RDC + 1, 30, 45, SOL_RDC + 3, 31, "aether_alloy_lattice"); self.n(46, 0, 33, "aether_alloy_circuit"); self.n(46, 1, 33, "lever");
        // trois marches du parvis au seuil de chacune des deux portes (le rez-de-chaussée est trois blocs plus haut)
        for k in 0..3 { for w in [30, 31] { self.bx(46 + k, -1, w, 46 + k, 1 - k, w, "aether_marble"); self.t(46 + k, 2 - k, w, "aether_marble_stairs", 3); } for w in [56, 57] { self.bx(-46 - k, -1, w, -46 - k, 1 - k, w, "aether_marble"); self.t(-46 - k, 2 - k, w, "aether_marble_stairs", 1); } }
        self.air(-43, SOL_RDC + 1, 56, -43, SOL_RDC + 3, 57);
    }

    fn jardins(&mut self) {
        // ---- les jardins royaux devant les ailes : parterres de fleurs, haies, bancs, petites fontaines, statues, pergolas,
        // chemins de pierre, arbres
        for (a, b) in [(-45, -16), (16, 45)] { self.bx(a, -1, 68, b, -1, 74, "grass"); self.bx(a, -1, 71, b, -1, 71, "flagstone"); let c = (a + b) / 2;
            self.haie(a, 0, 68, b - a + 1, true); self.haie(a, 0, 74, b - a + 1, true); for w in 69..=73 { if w != 71 { self.n(a, 0, w, "oak_leaves_deep"); } }
            self.fontaine(c, 0, 71); for u in [c - 9, c + 9] { self.arbre(u, 0, 70, 4, "cherry_leaves"); self.t(u, 0, 73, "bench", 2); }
            for u in (a + 2..=b - 2).step_by(3) { if (u - c).abs() > 3 && (u - c + 9).abs() > 1 && (u - c - 9).abs() > 1 { self.n(u, 0, 69, if u % 2 == 0 { "pink_flower" } else { "yellow_flower" }); } } self.statuette(c, 0, 73 - 4); }
    }

    fn passages(&mut self) {
        // ---- les passages secrets
        // derrière le trône : un puits (une échelle) sous l'estrade, de l'estrade au balcon du sanctuaire ; scellé (une
        // dalle sculptée sous le trône) jusqu'à la fin de la quête principale
        self.bx(0, -8, 3, 0, SOL_RDC + 2, 3, "ladder"); // (le bloc de bronze de l'estrade, sous le trône, le ferme)
        // derrière une bibliothèque des archives : un réduit secret (une étagère qui cache une pièce dans le mur)
        self.air(-44, SOL_N1 + 1, 59, -44, SOL_N1 + 2, 61); self.n(-43, SOL_N1 + 1, 60, "air"); self.n(-43, SOL_N1 + 2, 60, "bookshelf"); self.n(-44, SOL_N1 + 1, 60, "rune_chest");
        // sous le jardin ouest : une trappe dans un coin, une échelle jusqu'aux entrepôts
        self.n(-33, SOL_RDC, 28, "trapdoor"); self.bx(-33, SOL_SS1 + 1, 28, -33, SOL_RDC - 1, 28, "ladder");
        // depuis l'armurerie de la garde : une trappe vers les cellules
        self.n(-42, SOL_RDC, 15, "trapdoor"); self.bx(-42, SOL_SS1 + 1, 15, -42, SOL_RDC - 1, 15, "ladder");
        // depuis une terrasse : une trappe dans le toit, une échelle jusqu'à la chambre royale
        self.n(30, TOIT, 60, "trapdoor"); self.bx(30, SOL_N2 + 1, 60, 30, TOIT - 1, 60, "ladder");
        // entre les réserves et les appartements royaux : un conduit dans l'épaisseur du mur (u 14, w 46), une échelle du
        // sous-sol au deuxième étage ; on y entre par une étagère, on en sort par une armoire
        self.bx(14, SOL_SS1 + 1, 46, 14, SOL_N2 + 2, 46, "ladder"); self.air(14, SOL_SS1 + 1, 45, 14, SOL_SS1 + 2, 45); self.n(14, SOL_SS1 + 2, 45, "shelf"); self.air(14, SOL_N2 + 1, 47, 14, SOL_N2 + 2, 47); self.n(14, SOL_N2 + 2, 47, "wardrobe");
        // (la tranchée du conduit au sous-sol rejoint les réserves alimentaires par le couloir)
    }
}
