//! Les patrons de bâtiments d'Aethéria, d'après les deux planches « Patrons de bâtiments » : plus de quarante modèles, en
//! dix familles (habitations, commerces, nature, recherche, culture, défense, spirituel, gouvernance, vie de la cité,
//! structures majeures), chacun à ses dimensions (largeur × profondeur × hauteur, en blocs).
//!
//! Le style commun : marbre blanc sur un socle de pierre sculptée, chaînes d'angle, corniches et coupoles d'or (le laiton),
//! fenêtres cintrées, portes en arc, colonnes cannelées, balustrades, bannières bleues, flèches couronnées d'un cristal
//! d'Éther, lanternes, jardinières, arbres en fleurs, verdure sur les toits. Les modèles se composent de quelques
//! archétypes (un corps de bâtiment, une halle, une serre, une rotonde, une tour, un théâtre, une place, un cloître, un
//! portail, une porte de pont, un jardin en terrasses, le palais) réglés par leurs dimensions et leurs options : on en
//! ajoute un en une ligne de `MODELS`.
//!
//! Chaque modèle se dessine dans son repère : largeur `u` (centrée sur 0), profondeur `w` (de 0 au fond jusqu'à la façade
//! en `d - 1`), hauteur `v` (0 : le sol) ; la façade regarde vers `+w`, et le repère se tourne d'un quart de tour à la fois.
use crate::aetheria::{id, B};
use crate::blocks::Id;
use crate::shapes::variant;

/// L'archétype d'un modèle et ses options.
#[derive(Clone, Copy, Debug)]
pub enum Arch {
    /// Un corps de bâtiment : sa hauteur de murs (en part de la hauteur), une coupole, une colonnade en façade, des flèches,
    /// des tours d'angle, des verrières, un toit-jardin, des auvents de boutique, et ce qu'on met dedans.
    Corps { walls: f32, dome: bool, colonnade: bool, spires: bool, towers: bool, glass: bool, garden: bool, awning: bool, inner: Inner, portal: bool },
    Serre { kind: u8 }, Rotonde { water: bool, ring: bool, beam: bool }, Tour { wide: bool, beam: bool }, Theatre, Place, Cloitre, Portail, Porte, Jardin, Palais,
    /// Un bassin grec : une margelle de marbre, l'eau, des colonnes aux angles coiffées d'or et de cristal, une statue.
    Bassin,
    /// Un obélisque de marbre sur un socle à degrés, pointe d'or et cristal, un anneau d'or qui flotte autour.
    Obelisque,
    /// La grande halle du marché : une nef de verre et d'or en arc brisé, des bas-côtés, un transept, une coupole à la
    /// croisée, un portique à fronton et deux tours.
    GrandeHalle,
    /// Le Puits d'Éther, cœur énergétique de la cité : un bassin creusé et sa chambre énergétique, la colonne d'Éther et la
    /// grande gemme suspendue sous deux arches d'or croisées, une promenade à colonnade, une couronne de jardins.
    Puits,
    /// Une statue d'un dieu (0 Zeus et sa foudre, 1 Athéna, sa lance et son bouclier, 2 Poséidon et son trident, 3 Apollon et
    /// son soleil), à l'échelle `scale` (1 : une vingtaine de blocs ; 2 : un colosse).
    Statue { pose: u8, scale: i32 },
    /// Une fontaine : à vasques étagées, ou un grand bassin autour de la statue d'un dieu, avec des jets.
    Fontaine { statue: bool },
}
/// Ce qui meuble l'intérieur.
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Inner { Rien, Livres, Tonneaux, Trone, Lits, Etabli, Cristaux }
/// Les pièces qu'on meuble (voir `F::piece`).
#[derive(Clone, Copy, Debug, PartialEq)] enum Piece { Chambre, Salon, Cuisine, Bibliotheque, Boutique, Reserve, Atelier, Labo, Garde, Salle }
/// Un modèle : son nom, sa famille, ses dimensions (largeur, profondeur, hauteur) et son archétype.
pub struct Model { pub name: &'static str, pub cat: &'static str, pub size: (i32, i32, i32), pub arch: Arch }
const fn corps(walls: f32, dome: bool, colonnade: bool, spires: bool, towers: bool, glass: bool, garden: bool, awning: bool, inner: Inner, portal: bool) -> Arch { Arch::Corps { walls, dome, colonnade, spires, towers, glass, garden, awning, inner, portal } }
use Inner::*;
pub const MODELS: &[Model] = &[
    // Habitations et résidences
    Model { name: "maison de citoyen", cat: "habitation", size: (15, 13, 16), arch: corps(0.62, true, false, true, false, false, false, false, Lits, false) },
    Model { name: "maison à terrasse", cat: "habitation", size: (17, 15, 17), arch: corps(0.7, false, false, true, false, false, true, false, Lits, false) },
    Model { name: "maison double", cat: "habitation", size: (21, 15, 17), arch: corps(0.72, true, false, true, false, false, false, false, Lits, false) },
    Model { name: "maison résidentielle", cat: "habitation", size: (15, 13, 12), arch: corps(0.7, true, false, true, false, false, false, false, Lits, false) },
    Model { name: "kiosque", cat: "cite", size: (9, 9, 10), arch: Arch::Rotonde { water: false, ring: false, beam: false } },
    Model { name: "petite fontaine", cat: "cite", size: (9, 9, 8), arch: Arch::Rotonde { water: true, ring: false, beam: false } },
    Model { name: "étal", cat: "commerce", size: (9, 7, 7), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "loge", cat: "habitation", size: (9, 9, 9), arch: corps(0.7, false, false, false, false, false, false, false, Lits, false) },
    Model { name: "maisonnette", cat: "habitation", size: (11, 11, 11), arch: corps(0.7, false, false, false, false, false, false, false, Lits, false) },
    Model { name: "maison étroite", cat: "habitation", size: (11, 13, 20), arch: corps(0.66, false, false, true, false, false, false, false, Lits, false) },
    Model { name: "maison au toit-jardin", cat: "habitation", size: (13, 11, 12), arch: corps(0.7, false, false, false, false, false, true, false, Lits, false) },
    Model { name: "atelier", cat: "commerce", size: (13, 11, 11), arch: corps(0.72, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "immeuble résidentiel", cat: "habitation", size: (19, 17, 22), arch: corps(0.85, false, false, true, false, false, true, false, Lits, false) },
    Model { name: "résidence de notable", cat: "habitation", size: (21, 17, 19), arch: corps(0.62, true, true, true, false, false, false, false, Lits, false) },
    Model { name: "maison noble", cat: "habitation", size: (21, 17, 14), arch: corps(0.78, true, true, true, false, false, false, false, Lits, false) },
    Model { name: "villa suspendue", cat: "habitation", size: (29, 23, 26), arch: corps(0.55, true, true, true, true, false, true, false, Lits, false) },
    // les maisons de rang : étroites et hautes, collées les unes aux autres le long des ruelles
    Model { name: "maison de rang", cat: "habitation", size: (7, 11, 15), arch: corps(0.7, false, false, false, false, false, false, false, Lits, false) },
    Model { name: "maison de rang large", cat: "habitation", size: (9, 11, 15), arch: corps(0.7, false, false, false, false, false, false, false, Lits, false) },
    Model { name: "maison-tour", cat: "habitation", size: (9, 9, 18), arch: corps(0.7, false, false, false, false, false, false, false, Lits, false) },
    Model { name: "hôtel particulier", cat: "habitation", size: (23, 19, 22), arch: corps(0.62, true, true, true, false, false, false, false, Lits, false) },
    // les métiers : chacun se reconnaît depuis la rue à ce qu'il pose devant sa façade (voir `F::trade`)
    Model { name: "boulangerie", cat: "commerce", size: (11, 11, 12), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "forge d'artisan", cat: "commerce", size: (13, 11, 12), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "atelier de tisserand", cat: "commerce", size: (13, 11, 13), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "teinturerie", cat: "commerce", size: (13, 11, 12), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "apothicairerie", cat: "commerce", size: (11, 11, 13), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "herboristerie", cat: "commerce", size: (9, 11, 11), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "librairie", cat: "commerce", size: (11, 13, 15), arch: corps(0.7, false, false, false, false, false, false, true, Livres, false) },
    Model { name: "poterie", cat: "commerce", size: (13, 11, 11), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "menuiserie", cat: "commerce", size: (13, 13, 12), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "brasserie", cat: "commerce", size: (15, 13, 13), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "auberge", cat: "commerce", size: (17, 15, 18), arch: corps(0.66, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "horlogerie", cat: "commerce", size: (11, 11, 14), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "fleuriste", cat: "commerce", size: (9, 9, 10), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "cristallerie", cat: "commerce", size: (11, 11, 13), arch: corps(0.7, false, false, false, false, false, false, true, Cristaux, false) },
    Model { name: "alchimiste", cat: "commerce", size: (11, 11, 14), arch: corps(0.7, false, false, false, false, false, false, true, Cristaux, false) },
    Model { name: "armurerie", cat: "commerce", size: (13, 11, 12), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "grainetier", cat: "commerce", size: (11, 11, 11), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "maison de change", cat: "commerce", size: (15, 13, 16), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "grand magasin", cat: "commerce", size: (23, 17, 18), arch: corps(0.7, false, false, false, false, false, false, true, Tonneaux, false) },
    // de grands édifices de quartier
    Model { name: "maison des guildes", cat: "gouvernance", size: (31, 23, 26), arch: corps(0.62, true, true, true, false, false, false, true, Etabli, false) },
    Model { name: "hospice", cat: "cite", size: (27, 21, 18), arch: corps(0.7, false, true, false, false, false, true, false, Lits, false) },
    Model { name: "école", cat: "culture", size: (25, 19, 18), arch: corps(0.66, true, false, true, false, false, false, false, Livres, false) },
    // Commerces et artisanat
    Model { name: "boutique", cat: "commerce", size: (17, 13, 14), arch: corps(0.72, true, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "échoppe d'artisan", cat: "commerce", size: (15, 11, 12), arch: corps(0.7, false, false, false, false, false, false, true, Etabli, false) },
    Model { name: "taverne", cat: "commerce", size: (23, 19, 18), arch: corps(0.62, true, false, true, false, false, false, true, Tonneaux, false) },
    Model { name: "puits d'Éther", cat: "majeur", size: (51, 51, 16), arch: Arch::Puits },
    Model { name: "grande halle", cat: "commerce", size: (55, 37, 50), arch: Arch::GrandeHalle },
    Model { name: "entrepôt", cat: "industrie", size: (25, 19, 17), arch: corps(0.8, false, false, false, false, false, false, true, Tonneaux, false) },
    Model { name: "forge technologique", cat: "industrie", size: (23, 19, 17), arch: corps(0.7, false, false, true, false, true, false, false, Etabli, false) },
    Model { name: "centre médical", cat: "recherche", size: (29, 25, 22), arch: corps(0.6, true, true, false, false, true, true, false, Lits, false) },
    Model { name: "prison", cat: "defense", size: (35, 29, 25), arch: corps(0.85, false, false, false, true, false, false, false, Rien, false) },
    Model { name: "mausolée", cat: "spirituel", size: (27, 23, 25), arch: corps(0.6, true, true, true, false, false, false, false, Rien, true) },
    // Agriculture et nature
    Model { name: "serre aethérienne", cat: "nature", size: (21, 17, 16), arch: Arch::Serre { kind: 0 } },
    Model { name: "jardin botanique", cat: "nature", size: (31, 25, 26), arch: Arch::Serre { kind: 1 } },
    Model { name: "ferme suspendue", cat: "nature", size: (27, 23, 18), arch: Arch::Serre { kind: 2 } },
    Model { name: "obélisque", cat: "monument", size: (5, 5, 15), arch: Arch::Obelisque },
    Model { name: "colonne votive", cat: "monument", size: (3, 3, 9), arch: Arch::Obelisque },
    Model { name: "statue de Zeus", cat: "monument", size: (9, 9, 24), arch: Arch::Statue { pose: 0, scale: 1 } },
    Model { name: "statue d'Athéna", cat: "monument", size: (11, 9, 24), arch: Arch::Statue { pose: 1, scale: 1 } },
    Model { name: "statue de Poséidon", cat: "monument", size: (11, 9, 24), arch: Arch::Statue { pose: 2, scale: 1 } },
    Model { name: "statue d'Apollon", cat: "monument", size: (9, 11, 24), arch: Arch::Statue { pose: 3, scale: 1 } },
    Model { name: "colosse de Zeus", cat: "monument", size: (15, 15, 50), arch: Arch::Statue { pose: 0, scale: 2 } },
    Model { name: "colosse d'Athéna", cat: "monument", size: (17, 15, 50), arch: Arch::Statue { pose: 1, scale: 2 } },
    Model { name: "colosse de Poséidon", cat: "monument", size: (17, 15, 50), arch: Arch::Statue { pose: 2, scale: 2 } },
    Model { name: "fontaine à vasques", cat: "monument", size: (13, 13, 14), arch: Arch::Fontaine { statue: false } },
    Model { name: "fontaine des dieux", cat: "monument", size: (21, 21, 26), arch: Arch::Fontaine { statue: true } },
    Model { name: "bassin grec", cat: "nature", size: (15, 11, 7), arch: Arch::Bassin },
    Model { name: "grand bassin", cat: "nature", size: (21, 15, 8), arch: Arch::Bassin },
    Model { name: "pavillon de jardin", cat: "nature", size: (19, 19, 18), arch: Arch::Rotonde { water: true, ring: false, beam: false } },
    // Recherche et technologie
    Model { name: "laboratoire", cat: "recherche", size: (29, 25, 26), arch: corps(0.5, true, false, true, false, true, false, false, Cristaux, false) },
    Model { name: "observatoire", cat: "recherche", size: (27, 27, 30), arch: Arch::Rotonde { water: false, ring: true, beam: false } },
    Model { name: "atelier d'automates", cat: "recherche", size: (23, 19, 17), arch: corps(0.7, false, false, true, false, false, false, false, Etabli, false) },
    Model { name: "centre de recherche", cat: "recherche", size: (41, 31, 34), arch: corps(0.5, true, true, true, true, true, false, false, Cristaux, false) },
    // Culture et savoir
    Model { name: "bibliothèque", cat: "culture", size: (39, 29, 32), arch: corps(0.5, true, true, true, false, false, false, false, Livres, false) },
    Model { name: "académie", cat: "culture", size: (45, 35, 28), arch: corps(0.58, true, true, true, true, false, false, false, Livres, false) },
    Model { name: "théâtre", cat: "culture", size: (37, 27, 24), arch: Arch::Theatre },
    Model { name: "musée des reliques", cat: "culture", size: (31, 25, 20), arch: corps(0.65, true, true, false, false, false, false, false, Cristaux, false) },
    // Puissance et défense
    Model { name: "caserne des Gardiens", cat: "defense", size: (35, 29, 25), arch: corps(0.6, false, false, true, true, false, false, false, Lits, false) },
    Model { name: "arsenal", cat: "defense", size: (27, 21, 18), arch: corps(0.7, false, false, false, true, false, false, true, Etabli, false) },
    Model { name: "tour de garde", cat: "defense", size: (13, 13, 35), arch: Arch::Tour { wide: false, beam: false } },
    Model { name: "bastion d'angle", cat: "defense", size: (25, 25, 28), arch: Arch::Tour { wide: true, beam: false } },
    // Spirituel et philosophie
    Model { name: "temple de l'Éther", cat: "spirituel", size: (41, 35, 40), arch: corps(0.5, true, true, true, true, false, false, false, Rien, true) },
    Model { name: "sanctuaire", cat: "spirituel", size: (25, 21, 24), arch: corps(0.55, true, true, true, false, false, false, false, Rien, true) },
    Model { name: "cloître", cat: "spirituel", size: (29, 23, 20), arch: Arch::Cloitre },
    Model { name: "autel céleste", cat: "spirituel", size: (19, 19, 16), arch: Arch::Rotonde { water: false, ring: false, beam: true } },
    // Gouvernance et institutions
    Model { name: "hôtel du Conseil", cat: "gouvernance", size: (45, 33, 30), arch: corps(0.55, true, true, true, true, false, false, false, Trone, false) },
    Model { name: "ambassade", cat: "gouvernance", size: (31, 23, 22), arch: corps(0.65, true, true, true, false, false, false, false, Rien, false) },
    Model { name: "tribunal", cat: "gouvernance", size: (33, 25, 24), arch: corps(0.6, false, true, true, true, false, false, false, Trone, false) },
    Model { name: "archives centrales", cat: "gouvernance", size: (39, 31, 30), arch: corps(0.55, true, true, true, false, false, false, false, Livres, false) },
    // Infrastructures et vie de la cité
    Model { name: "fontaine monumentale", cat: "cite", size: (17, 17, 18), arch: Arch::Rotonde { water: true, ring: false, beam: true } },
    Model { name: "bains publics", cat: "cite", size: (27, 21, 18), arch: corps(0.65, true, true, false, false, false, false, false, Rien, false) },
    Model { name: "place monumentale", cat: "cite", size: (45, 45, 12), arch: Arch::Place },
    Model { name: "relais de transport", cat: "cite", size: (23, 19, 16), arch: corps(0.7, true, true, false, false, false, false, true, Tonneaux, false) },
    // Structures majeures et uniques
    Model { name: "centrale d'Éther", cat: "majeur", size: (45, 35, 38), arch: corps(0.45, true, true, true, true, true, false, false, Cristaux, true) },
    Model { name: "portail dimensionnel", cat: "majeur", size: (39, 39, 35), arch: Arch::Portail },
    Model { name: "porte monumentale", cat: "majeur", size: (31, 15, 32), arch: Arch::Porte },
    Model { name: "ascenseur aethérien", cat: "majeur", size: (11, 11, 28), arch: Arch::Tour { wide: false, beam: true } },
    Model { name: "réservoir d'Éther", cat: "majeur", size: (27, 21, 24), arch: Arch::Rotonde { water: true, ring: true, beam: true } },
    Model { name: "jardin suspendu monumental", cat: "majeur", size: (61, 45, 34), arch: Arch::Jardin },
    Model { name: "jardin suspendu", cat: "nature", size: (35, 27, 28), arch: Arch::Jardin },
    Model { name: "petit jardin suspendu", cat: "nature", size: (25, 21, 22), arch: Arch::Jardin },
    Model { name: "palais de l'Éternité", cat: "majeur", size: (95, 75, 64), arch: Arch::Palais },
];
pub fn model(name: &str) -> &'static Model { MODELS.iter().find(|m| m.name == name).unwrap_or_else(|| panic!("modèle inconnu : {name}")) }

/// Un repère posé : origine (le milieu du bord du fond, au sol), quart de tour (0 : façade vers +z, 1 : +x, 2 : -z, 3 : -x).
pub struct F<'a> { pub(crate) b: &'a mut B, pub o: [i32; 3], pub rot: u8, pub seed: i32, pub st: u8, /** un miroir en w (w devient `s − w`), le temps de meubler une pièce dont la porte est au fond */ pub flip: Option<i32> }
/// Le style d'un quartier : les matériaux qui remplacent ceux du marbre aethérien (murs, et leurs dalles, escaliers et
/// pilastres ; pierre sculptée ; larmier), ceux des toits (à la place de l'émail bleu et de l'or), la couleur des
/// bannières, et ce que préfère le quartier (toits en pente, coupoles, verrières, étages).
pub struct Style { pub name: &'static str, pub walls: &'static [[&'static str; 4]], pub carved: &'static str, pub trim: &'static str, pub roofs: [&'static str; 2], pub banner: &'static str,
    /// la part des toits en pente, des coupoles, des toits-terrasses (le reste) ; le plus d'étages ; des verrières
    pub slope: f64, pub domes: f64, pub max_floors: i32, pub glass: bool }
const AE: [&str; 4] = ["aether_marble", "aether_marble_slab", "aether_marble_stairs", "aether_marble_vslab"];
pub const STYLES: [Style; 7] = [
    Style { name: "noble", walls: &[AE], carved: "aether_carved", trim: "brass_slab", roofs: ["aether_blue", "brass"], banner: "banner_blue", slope: 0.3, domes: 0.25, max_floors: 4, glass: false },
    Style { name: "populaire", walls: &[["plaster", "plaster_slab", "plaster_stairs", "plaster_vslab"], ["plaster_ochre", "limestone_slab", "limestone_stairs", "limestone_vslab"], ["plaster_rose", "plaster_slab", "plaster_stairs", "plaster_vslab"], ["limestone", "limestone_slab", "limestone_stairs", "limestone_vslab"], AE],
        carved: "aether_carved", trim: "brass_slab", roofs: ["roof_tiles", "roof_tiles"], banner: "banner_green", slope: 0.62, domes: 0.0, max_floors: 3, glass: false },
    Style { name: "commerçant", walls: &[["sandstone", "sandstone_slab", "sandstone_stairs", "sandstone_vslab"], ["plaster_ochre", "sandstone_slab", "sandstone_stairs", "sandstone_vslab"], ["plaster_rose", "plaster_slab", "plaster_stairs", "plaster_vslab"], AE],
        carved: "aether_carved", trim: "brass_slab", roofs: ["roof_tiles", "copper_roof"], banner: "banner_gold", slope: 0.5, domes: 0.05, max_floors: 3, glass: false },
    Style { name: "savant", walls: &[AE, ["limestone", "limestone_slab", "limestone_stairs", "limestone_vslab"]], carved: "aether_blue", trim: "aether_marble_slab", roofs: ["aether_blue", "aether_alloy"], banner: "banner_gold", slope: 0.15, domes: 0.5, max_floors: 4, glass: true },
    Style { name: "militaire", walls: &[["stone_bricks", "stone_bricks_slab", "stone_bricks_stairs", "stone_bricks_vslab"], ["ashlar", "ashlar_slab", "ashlar_stairs", "ashlar_vslab"]], carved: "stone_bricks_dark", trim: "brass_slab", roofs: ["slate", "slate"], banner: "banner_red", slope: 0.45, domes: 0.0, max_floors: 3, glass: false },
    Style { name: "sacré", walls: &[["limestone_masonry", "limestone_masonry_slab", "limestone_masonry_stairs", "limestone_masonry_vslab"], AE], carved: "aether_carved", trim: "brass_slab", roofs: ["copper_roof", "brass"], banner: "banner_blue", slope: 0.3, domes: 0.45, max_floors: 3, glass: false },
    Style { name: "industriel", walls: &[["clay_bricks", "stone_bricks_slab", "stone_bricks_stairs", "stone_bricks_vslab"], ["stone_bricks_dark", "stone_bricks_slab", "stone_bricks_stairs", "stone_bricks_vslab"], ["aether_alloy_diag", "aether_alloy_slab", "aether_alloy_stairs", "aether_alloy_vslab"]], carved: "brass_dark", trim: "brass_slab", roofs: ["copper_roof", "slate"], banner: "banner_gold", slope: 0.55, domes: 0.0, max_floors: 3, glass: true },
];
impl F<'_> {
    /// Le matériau du style du quartier à la place de celui du marbre aethérien (les murs changent d'une maison à l'autre).
    fn m<'x>(&self, n: &'x str) -> &'x str {
        let n = if self.st == 0 { n } else { let st = &STYLES[self.st as usize]; let w = &st.walls[(self.h(77) * st.walls.len() as f64) as usize % st.walls.len()];
            match n { "aether_marble" => w[0], "aether_marble_slab" => w[1], "aether_marble_stairs" => w[2], "aether_marble_vslab" => w[3], "aether_carved" => st.carved, "brass_slab" => st.trim, "aether_blue" => st.roofs[0], "brass" => st.roofs[1], "banner_blue" => st.banner, _ => n } };
        // l'or ancien poli partout à la place du laiton ; la bannière violette des planches dans la ville noble
        match n { "brass" => "aether_gold", "brass_slab" => "aether_gold_slab", "brass_stairs" => "aether_gold_stairs", "brass_peak" => "aether_gold_peak", "brass_ridge" => "aether_gold_ridge", "brass_slope" => "aether_gold_slope", "brass_corner" => "aether_gold_corner",
            "banner_blue" => "banner_violet", _ => n } }
    fn xz(&self, u: i32, w: i32) -> (i32, i32) { let w = self.flip.map_or(w, |s| s - w); let (x, z) = match self.rot % 4 { 0 => (u, w), 1 => (w, -u), 2 => (-u, -w), _ => (-w, u) }; (self.o[0] + x, self.o[2] + z) }
    pub(crate) fn at(&self, u: i32, v: i32, w: i32) -> [i32; 3] { let (x, z) = self.xz(u, w); [x, self.o[1] + v, z] }
    fn bx(&mut self, u0: i32, v0: i32, w0: i32, u1: i32, v1: i32, w1: i32, n: &str) { let n = self.m(n); let (a, b) = (self.at(u0, v0, w0), self.at(u1, v1, w1)); self.b.put(a, b, n); }
    fn air(&mut self, u0: i32, v0: i32, w0: i32, u1: i32, v1: i32, w1: i32) { let (a, b) = (self.at(u0, v0, w0), self.at(u1, v1, w1)); self.b.air(a, b); }
    fn n(&mut self, u: i32, v: i32, w: i32, n: &str) { self.bx(u, v, w, u, v, w, n); }
    /// Un bloc orienté (escalier, balustrade, fenêtre cintrée, bannière…) : `f` est son sens dans le repère du modèle.
    fn t(&mut self, u: i32, v: i32, w: i32, n: &str, f: u8) { let id: Id = variant(id(self.m(n)), (f + self.rot) % 4, false, false, false); let p = self.at(u, v, w); self.b.put_id(p, p, id); }
    fn h(&self, k: i32) -> f64 { crate::noise::hash_float(self.o[0], self.o[2], self.seed, k) }

    /// Un bloc orienté posé à l'envers (un escalier renversé sous une corniche : un corbeau).
    fn tt(&mut self, u: i32, v: i32, w: i32, n: &str, f: u8) { let id: Id = variant(id(self.m(n)), (f + self.rot) % 4, true, false, false); let p = self.at(u, v, w); self.b.put_id(p, p, id); }

    // -------- les éléments du style
    /// Un corps de bâtiment, en relief : soubassement de pierre sculptée qui déborde d'un demi-bloc, murs de marbre
    /// aethérien, fenêtres cintrées encadrées de pilastres en saillie, bandeaux sculptés entre les étages, chaînes d'angle,
    /// corniche moulurée (corbeaux, larmier d'or) et balustrade ; `glass` : des verrières à la place des fenêtres.
    fn body(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v0: i32, v1: i32, glass: bool) {
        self.bx(u0, v0, w0, u1, v1, w1, "aether_marble"); self.air(u0 + 1, v0 + 1, w0 + 1, u1 - 1, v1 - 1, w1 - 1);
        self.bx(u0, v0, w0, u1, v0, w1, "aether_carved"); self.bx(u0 + 1, v0, w0 + 1, u1 - 1, v0, w1 - 1, "polished_stone");
        // le socle déborde : une marche de dalles tout autour
        for u in u0 - 1..=u1 + 1 { self.n(u, v0, w0 - 1, "aether_marble_slab"); self.n(u, v0, w1 + 1, "aether_marble_slab"); } for w in w0..=w1 { self.n(u0 - 1, v0, w, "aether_marble_slab"); self.n(u1 + 1, v0, w, "aether_marble_slab"); }
        let (lu, lw) = (u1 - u0, w1 - w0);
        // les travées : une fenêtre tous les quatre blocs, un pilastre entre deux fenêtres
        let bays = |len: i32| -> Vec<i32> { let n = ((len - 2) / 4).max(1); let start = (len - (n - 1) * 4) / 2; (0..n).map(|k| start + k * 4).collect() };
        let mut v = v0 + 2; while v + 2 < v1 { let top = (v + 3).min(v1 - 1);
            for du in bays(lu) { let u = u0 + du; for (w, f) in [(w0, 2u8), (w1, 0)] { for y in v..top { if glass { self.n(u, y, w, "aether_glass"); } else { self.t(u, y, w, "window_arched", f); } } self.tt(u, top, w + if f == 0 { 1 } else { -1 }, "aether_marble_stairs", if f == 0 { 2 } else { 0 }); } }
            for dw in bays(lw) { let w = w0 + dw; for (u, f) in [(u0, 3u8), (u1, 1)] { for y in v..top { if glass { self.n(u, y, w, "aether_glass"); } else { self.t(u, y, w, "window_arched", f); } } self.tt(u + if f == 1 { 1 } else { -1 }, top, w, "aether_marble_stairs", if f == 1 { 3 } else { 1 }); } }
            if v > v0 + 2 { let k = self.h(15); let band = match self.st { 0 if k < 0.6 => "aether_rune", 3 => ["aether_rune", "aether_alloy_circuit", "aether_alloy_lattice"][(k * 3.0) as usize % 3], 6 => ["aether_alloy_diag", "aether_alloy_chevron", "aether_carved"][(k * 3.0) as usize % 3], 5 if k < 0.3 => "aether_rune", _ => "aether_carved" };
                self.bx(u0, v - 1, w0, u1, v - 1, w0, band); self.bx(u0, v - 1, w1, u1, v - 1, w1, band); self.bx(u0, v - 1, w0, u0, v - 1, w1, band); self.bx(u1, v - 1, w0, u1, v - 1, w1, band); }
            v += 4; }
        // les pilastres en saillie (des dalles verticales collées au mur), entre les travées et aux angles
        let pil = |len: i32| -> Vec<i32> { let b = bays(len); let mut p: Vec<i32> = b.windows(2).map(|x| (x[0] + x[1]) / 2).collect(); p.push(0); p.push(len); p };
        for du in pil(lu) { let u = u0 + du; for (w, f) in [(w0 - 1, 0u8), (w1 + 1, 2)] { for y in v0 + 1..v1 { self.t(u, y, w, "aether_marble_vslab", f); } } }
        for dw in pil(lw) { let w = w0 + dw; for (u, f) in [(u0 - 1, 1u8), (u1 + 1, 3)] { for y in v0 + 1..v1 { self.t(u, y, w, "aether_marble_vslab", f); } } }
        for u in [u0, u1] { for w in [w0, w1] { self.bx(u, v0 + 1, w, u, v1 - 1, w, "aether_carved"); } }
        self.cornice(u0, w0, u1, w1, v1);
    }
    /// La corniche moulurée : une rangée de corbeaux (escaliers renversés) sous un larmier de dalles d'or qui déborde, puis
    /// la balustrade du toit en terrasse.
    fn cornice(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32) {
        for u in u0 - 1..=u1 + 1 { self.tt(u, v - 1, w0 - 1, "aether_marble_stairs", 0); self.tt(u, v - 1, w1 + 1, "aether_marble_stairs", 2); }
        for w in w0..=w1 { self.tt(u0 - 1, v - 1, w, "aether_marble_stairs", 1); self.tt(u1 + 1, v - 1, w, "aether_marble_stairs", 3); }
        self.bx(u0 - 1, v, w0 - 1, u1 + 1, v, w1 + 1, "brass_slab"); self.bx(u0, v, w0, u1, v, w1, "aether_marble");
        for u in u0..=u1 { self.t(u, v + 1, w0, "balustrade_stone", 0); self.t(u, v + 1, w1, "balustrade_stone", 0); }
        for w in w0 + 1..w1 { self.t(u0, v + 1, w, "balustrade_stone", 1); self.t(u1, v + 1, w, "balustrade_stone", 1); }
        // des merlons pointus d'or tous les quatre blocs, et aux angles un pinacle : socle sculpté, fût, pointe de cristal
        for u in (u0 + 2..u1 - 1).step_by(4) { for w in [w0, w1] { self.n(u, v + 1, w, "aether_carved"); self.n(u, v + 2, w, "brass_peak"); } }
        for w in (w0 + 2..w1 - 1).step_by(4) { for u in [u0, u1] { self.n(u, v + 1, w, "aether_carved"); self.n(u, v + 2, w, "brass_peak"); } }
        for (u, w) in [(u0, w0), (u1, w0), (u0, w1), (u1, w1)] { self.bx(u, v + 1, w, u, v + 2, w, "aether_carved"); self.n(u, v + 3, w, "brass"); self.n(u, v + 4, w, "stone_pillar"); self.n(u, v + 5, w, "crystal_blue_point_up_1"); }
    }
    /// Un anneau d'or posé à plat, de rayon `r`, d'un seul tenant (chaque case touche sa voisine par un côté) ; un cristal
    /// tous les `gem` huitièmes de tour.
    fn ring(&mut self, cu: i32, cw: i32, v: i32, r: f64, gem: bool) { self.ring_of(cu, cw, v, r, gem, "brass_slab") }
    fn ring_of(&mut self, cu: i32, cw: i32, v: i32, r: f64, gem: bool, mat: &str) {
        // un cercle tracé finement ; là où deux cases ne se touchent que par un coin, on ajoute la case qui les relie
        let n = (r * 16.0) as i32; let pt = |k: i32| { let a = k as f64 / n as f64 * std::f64::consts::TAU; ((a.cos() * r).round() as i32, (a.sin() * r).round() as i32) };
        let mut prev = pt(0); for k in 1..=n { let p = pt(k); if p.0 != prev.0 && p.1 != prev.1 { self.n(cu + p.0, v, cw + prev.1, mat); } self.n(cu + p.0, v, cw + p.1, if gem && k % (n / 8).max(1) == 0 { "crystal_blue" } else { mat }); prev = p; }
    }
    /// Une aiguille : un fût fin, une bague d'or, une pointe de cristal.
    fn needle(&mut self, u: i32, w: i32, v: i32, h: i32) { if h > 2 { self.bx(u, v, w, u, v + h - 3, w, "stone_pillar"); } self.n(u, v + h - 2, w, "brass"); self.n(u, v + h - 1, w, "crystal_blue_point_up_2"); }
    /// Un toit pointu : deux blocs de montée pour chaque bloc de retrait (une pente raide, presque gothique), le faîte
    /// coiffé d'aiguilles d'or et de cristal.
    fn roof_pointed(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, mat: &str) {
        let mat = self.m(mat).to_string(); let (slope, corner, ridge, peak) = (format!("{mat}_slope"), format!("{mat}_corner"), format!("{mat}_ridge"), format!("{mat}_peak"));
        let (mut a0, mut b0, mut a1, mut b1, mut y) = (u0 - 1, w0 - 1, u1 + 1, w1 + 1, v);
        loop {
            if a1 - a0 < 1 || b1 - b0 < 1 { if a1 - a0 >= 0 && b1 - b0 >= 0 { self.bx(a0, y, b0, a1, y, b1, &mat);
                    if a0 == a1 && b0 == b1 { self.n(a0, y + 1, b0, &peak); self.needle(a0, b0, y + 2, 4); }
                    else if a0 == a1 { for w in b0..=b1 { self.t(a0, y + 1, w, &ridge, 1); } self.needle(a0, b0, y + 2, 3); self.needle(a0, b1, y + 2, 3); }
                    else { for u in a0..=a1 { self.t(u, y + 1, b0, &ridge, 0); } self.needle(a0, b0, y + 2, 3); self.needle(a1, b0, y + 2, 3); } } break; }
            self.bx(a0, y, b0, a1, y, b1, &mat);
            for u in a0 + 1..a1 { self.t(u, y + 1, b0, &slope, 0); self.t(u, y + 1, b1, &slope, 2); }
            for w in b0 + 1..b1 { self.t(a0, y + 1, w, &slope, 1); self.t(a1, y + 1, w, &slope, 3); }
            self.t(a0, y + 1, b0, &corner, 0); self.t(a0, y + 1, b1, &corner, 1); self.t(a1, y + 1, b1, &corner, 2); self.t(a1, y + 1, b0, &corner, 3);
            if a1 - a0 >= 2 && b1 - b0 >= 2 { self.bx(a0 + 1, y + 1, b0 + 1, a1 - 1, y + 1, b1 - 1, &mat); }
            a0 += 1; b0 += 1; a1 -= 1; b1 -= 1; y += 2;
        }
    }
    /// Un toit en croupe de pentes d'or (des pentes sur les quatre côtés, des arêtiers aux angles, un faîtage), posé en `v`.
    fn roof(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32) { self.roof_of(u0, w0, u1, w1, v, "brass"); }
    fn roof_of(&mut self, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, mat: &str) {
        let mat = self.m(mat); let (slope, corner, ridge, peak) = (format!("{mat}_slope"), format!("{mat}_corner"), format!("{mat}_ridge"), format!("{mat}_peak"));
        let (mut a0, mut b0, mut a1, mut b1, mut y) = (u0 - 1, w0 - 1, u1 + 1, w1 + 1, v);
        loop {
            if a1 - a0 < 1 || b1 - b0 < 1 { if a1 - a0 >= 0 && b1 - b0 >= 0 { if a0 == a1 && b0 == b1 { self.n(a0, y, b0, &peak); self.n(a0, y + 1, b0, "crystal_blue_point_up_1"); } else if a0 == a1 { for w in b0..=b1 { self.t(a0, y, w, &ridge, 1); } } else { for u in a0..=a1 { self.t(u, y, b0, &ridge, 0); } } } break; }
            for u in a0 + 1..a1 { self.t(u, y, b0, &slope, 0); self.t(u, y, b1, &slope, 2); }
            for w in b0 + 1..b1 { self.t(a0, y, w, &slope, 1); self.t(a1, y, w, &slope, 3); }
            self.t(a0, y, b0, &corner, 0); self.t(a0, y, b1, &corner, 1); self.t(a1, y, b1, &corner, 2); self.t(a1, y, b0, &corner, 3);
            if a1 - a0 >= 2 && b1 - b0 >= 2 { self.bx(a0 + 1, y, b0 + 1, a1 - 1, y, b1 - 1, "aether_marble"); }
            a0 += 1; b0 += 1; a1 -= 1; b1 -= 1; y += 1;
        }
    }
    /// Une porte cintrée de `wd` blocs de large dans la façade `w`, son perron (`v0` marches), une bannière et une lanterne de chaque côté.
    fn door(&mut self, u: i32, w: i32, v0: i32, wd: i32, h: i32) {
        let r = wd / 2; self.air(u - r, v0 + 1, w, u + r, v0 + h, w); self.air(u - r, v0 + 1, w + 1, u + r, v0 + h + 1, w + 1); for k in -r..=r { self.t(u + k, v0 + h + 1, w, "stone_arch", 0); }
        for k in [-r - 1, r + 1] { for y in v0 + 1..=v0 + h + 1 { self.t(u + k, y, w + 1, "aether_marble_vslab", 2); } } self.n(u, v0 + h + 2, w + 1, "aether_carved"); self.n(u, v0 + h + 3, w + 1, "brass_slab"); // les jambages et la clé
        for k in 1..=v0 { self.bx(u - r - 1, v0 - k, w + k, u + r + 1, v0 - k, w + k, "aether_marble"); for x in u - r - 1..=u + r + 1 { self.t(x, v0 - k + 1, w + k, "aether_marble_stairs", 2); } }
        if h >= 4 { for s in [-r - 2, r + 2] { self.t(u + s, v0 + h - 1, w + 1, "banner_blue", 0); self.t(u + s, v0 + h, w + 1, "banner_blue", 0); self.t(u + s, v0 + h + 1, w + 1, "wall_lantern", 0); } }
    }
    /// Une coupole (demi-sphère de rayon `r`) posée en `v`, couronnée d'une pointe de cristal d'Éther.
    fn dome(&mut self, cu: i32, cw: i32, v: i32, r: i32, mat: &str) {
        // une coupole lissée : chaque assise est un anneau ; là où l'assise du dessus ne la couvre pas, une pente (ou un
        // arêtier en biais) qui monte vers le centre, pour que la courbe ne fasse pas d'escalier
        let mat = self.m(mat); let sl = format!("{mat}_slope"); let co = format!("{mat}_corner"); let smooth = crate::blocks::by_name(&sl).is_some() && crate::blocks::by_name(&co).is_some();
        // en ogive (un arc brisé : deux cercles de rayon 1,6 r), plus haute qu'une demi-sphère et pointue
        let big = r as f64 * 1.6; let off = big - r as f64; let top = (big * big - off * off).sqrt().round() as i32;
        let rad = |k: i32| if k > top { -1.0 } else { ((big * big - (k * k) as f64).max(0.0)).sqrt() - off + 0.35 };
        for k in 0..=top { let rr = rad(k); if rr < 0.6 { continue; } let ri = rr.floor() as i32; let up = rad(k + 1); let inner = if up >= 0.6 { (rr - 1.5).min(up - 0.6) } else { -1.0 };
            for du in -ri..=ri { for dw in -ri..=ri { let d = ((du * du + dw * dw) as f64).sqrt(); if !(d <= rr && d > inner) { continue; }
                let open = d > up; // l'assise du dessus ne couvre pas cette case
                if k == 0 { self.n(cu + du, v, cw + dw, "brass"); }
                else if smooth && open && (du, dw) != (0, 0) { let (a, c) = (du.abs(), dw.abs());
                    if a > 0 && c > 0 && (a - c).abs() <= ((a.max(c)) / 3).max(0) { let f = match (du > 0, dw > 0) { (true, true) => 2, (false, true) => 1, (false, false) => 0, (true, false) => 3 }; self.t(cu + du, v + k, cw + dw, &co, f); }
                    else if a >= c { self.t(cu + du, v + k, cw + dw, &sl, if du > 0 { 3 } else { 1 }); } else { self.t(cu + du, v + k, cw + dw, &sl, if dw > 0 { 2 } else { 0 }); } }
                else { self.n(cu + du, v + k, cw + dw, mat); } } } }
        self.n(cu, v + top, cw, mat); self.n(cu, v + top + 1, cw, "brass"); self.n(cu, v + top + 2, cw, "crystal_blue"); self.n(cu, v + top + 3, cw, "crystal_blue_point_up_2");
        // l'Antiquité qui rencontre l'avenir : au-dessus d'une grande coupole, un anneau d'or qui flotte sans appui, serti de
        // cristaux
        if r >= 3 && self.h(900 + r) < 0.6 { let rr = r as f64 + 1.5; let n = (rr * 8.0) as i32; let hv = v + top / 2 + 2;
            let _ = n; self.ring(cu, cw, hv, rr, true);
            // quatre rayons d'or le tiennent à la coupole (rien ne flotte)
            let from = rad(hv - v).max(0.0).floor() as i32; for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for t in from..=rr.round() as i32 { self.n(cu + du * t, hv, cw + dw * t, "brass_slab"); } } }
    }
    /// Une flèche (un pinacle) de `h` blocs : un fût, un chapeau d'or, une pointe de cristal.
    fn spire(&mut self, u: i32, w: i32, v0: i32, h: i32) {
        let h = h.max(4) * 3 / 2; self.n(u, v0, w, "aether_carved"); self.bx(u, v0 + 1, w, u, v0 + h - 4, w, "stone_pillar"); self.n(u, v0 + h - 3, w, "brass"); self.n(u, v0 + h - 2, w, "crystal_blue"); self.n(u, v0 + h - 1, w, "crystal_blue_point_up_2");
    }
    /// Une colonnade : des colonnes cannelées sur une rangée, un entablement de marbre et d'or.
    fn colonnade(&mut self, u0: i32, u1: i32, w: i32, v0: i32, h: i32, step: i32) {
        let mut u = u0; while u <= u1 { self.n(u, v0, w, "column_base"); if h > 2 { self.bx(u, v0 + 1, w, u, v0 + h - 2, w, "column_shaft"); } self.n(u, v0 + h - 1, w, "column_capital"); u += step.max(1); }
        self.bx(u0, v0 + h, w, u1, v0 + h, w, "lintel"); self.bx(u0 - 1, v0 + h + 1, w, u1 + 1, v0 + h + 1, w, "brass");
    }
    /// Une tour carrée de côté `2r + 1`, haute de `h`, couronnée d'une corniche et d'une petite coupole.
    fn tower(&mut self, u: i32, w: i32, v0: i32, r: i32, h: i32) { self.body(u - r, w - r, u + r, w + r, v0, v0 + h, false); self.dome(u, w, v0 + h + 1, (r - 1).max(1), "brass"); }
    /// Un arbre en fleurs.
    fn tree(&mut self, u: i32, w: i32, v: i32) { let t = 3 + (self.h(u * 7 + w) * 3.0) as i32; self.bx(u, v, w, u, v + t, w, "oak_log"); self.bx(u - 2, v + t, w - 2, u + 2, v + t + 1, w + 2, "cherry_leaves"); self.bx(u - 1, v + t + 2, w - 1, u + 1, v + t + 2, w + 1, "cherry_leaves"); }
    /// Des jardinières sous les fenêtres d'une façade.
    fn boxes(&mut self, u0: i32, u1: i32, w: i32, v: i32) { for u in (u0..=u1).step_by(3) { if u.abs() > 3 { self.t(u, v, w + 1, "flower_box", 0); } } } // pas devant la porte
    /// Une rangée de marches d'escalier (montant vers -w) de `u0` à `u1`, en `w`, au niveau `v`.
    fn t_row(&mut self, u0: i32, u1: i32, v: i32, w: i32, k: i32) { let _ = k; for u in u0..=u1 { self.t(u, v, w, "aether_marble_stairs", 2); } }
    /// Un dieu grec en marbre, debout en contrapposto, face à +w, sur la case (cu, v0, cw), à l'échelle `s` (le colosse, à
    /// l'échelle 2, est sculpté deux fois plus finement, pas seulement grossi). Le corps est modelé en volumes arrondis, aux
    /// proportions d'une statue antique (un peu plus de six têtes de haut) : pieds, jambes écartées dont l'une avance, bassin,
    /// taille, poitrine large, épaules, cou, tête ; les cheveux et la barbe sculptés, le drapé en marbre ciselé. Zeus brandit
    /// la foudre de cristal, l'himation en écharpe ; Athéna porte le péplos long, l'égide d'or, le casque à cimier, la lance et
    /// le bouclier ; Poséidon, barbu, tient le trident, l'autre main sur la hanche ; Apollon, jeune et imberbe, tend un soleil
    /// d'or et porte une lyre, sa chlamyde bleue dans le dos.
    fn statue(&mut self, cu: i32, cw: i32, v0: i32, s: i32, pose: u8) {
        type F = Box<dyn Fn(f64, f64, f64) -> bool>;
        fn seg(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 { let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
            let t = ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / (ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2]).max(1e-9)).clamp(0.0, 1.0);
            let d = [ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t]; (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() }
        let cap = |a: [f64; 3], b: [f64; 3], r: f64| -> F { Box::new(move |x, y, z| seg([x, y, z], a, b) <= r) };
        let ell = |c: [f64; 3], r: [f64; 3]| -> F { Box::new(move |x, y, z| ((x - c[0]) / r[0]).powi(2) + ((y - c[1]) / r[1]).powi(2) + ((z - c[2]) / r[2]).powi(2) <= 1.0) };
        // une jupe de drapé : une ellipse qui s'évase de (y1, rx1, rz1) en haut à (y0, rx0, rz0) en bas
        let skirt = |y0: f64, y1: f64, r0: [f64; 2], r1: [f64; 2], dz: f64| -> F { Box::new(move |x, y, z| { if y < y0 || y > y1 { return false; } let t = (y - y0) / (y1 - y0);
            let (rx, rz) = (r0[0] + (r1[0] - r0[0]) * t, r0[1] + (r1[1] - r0[1]) * t); (x / rx).powi(2) + ((z - dz) / rz).powi(2) <= 1.0 }) };
        let (mar, drape, gold) = ("aether_marble", "aether_carved", "aether_gold");
        let mut parts: Vec<(F, &str)> = Vec::new(); // dans l'ordre : chaque pièce recouvre les précédentes
        // le corps
        let (sh_l, sh_r) = ([-2.9, 16.2, 0.0], [2.9, 16.2, 0.0]);
        parts.push((ell([1.4, 0.5, 0.4], [0.9, 0.7, 1.5]), mar)); parts.push((ell([-1.8, 0.5, 1.1], [0.9, 0.7, 1.5]), mar)); // les pieds, le gauche en avant
        parts.push((cap([1.4, 0.8, 0.0], [1.3, 5.5, 0.0], 1.1), mar)); parts.push((cap([1.3, 5.5, 0.0], [1.5, 10.0, 0.0], 1.2), mar)); // la jambe d'appui, droite
        parts.push((cap([-1.8, 0.8, 0.8], [-1.6, 5.5, 0.7], 1.1), mar)); parts.push((cap([-1.6, 5.5, 0.7], [-1.5, 10.0, 0.0], 1.2), mar)); // la jambe libre, le genou en avant
        parts.push((ell([0.0, 10.6, 0.0], [2.6, 1.5, 1.5]), mar)); parts.push((ell([0.0, 12.4, 0.0], [2.1, 1.6, 1.35]), mar)); // le bassin, la taille
        parts.push((ell([0.0, 14.8, 0.1], [2.8, 1.9, 1.7]), mar)); parts.push((cap(sh_l, sh_r, 0.95), mar)); // la poitrine, les épaules
        parts.push((cap([0.0, 16.5, 0.0], [0.0, 17.8, 0.1], 0.75), mar)); parts.push((ell([0.0, 19.4, 0.2], [1.45, 1.75, 1.5]), mar)); // le cou, la tête
        let bearded = pose == 0 || pose == 2;
        parts.push((Box::new(|x: f64, y: f64, z: f64| ((x / 1.55).powi(2) + ((y - 19.6) / 1.8).powi(2) + ((z - 0.1) / 1.6).powi(2) <= 1.0) && (z < -0.4 || y > 20.3)), drape)); // les cheveux
        if bearded { parts.push((ell([0.0, 18.1, 1.0], [1.0, 1.0, 0.75]), drape)); }
        // les bras et les attributs, selon le dieu
        let arm = |parts: &mut Vec<(F, &str)>, a: [f64; 3], e: [f64; 3], h: [f64; 3]| { parts.push((cap(a, e, 0.85), mar)); parts.push((cap(e, h, 0.75), mar)); };
        match pose {
            0 => { // Zeus : l'himation en écharpe et en jupe, la foudre levée, l'autre main tendue
                parts.push((skirt(4.0, 11.2, [3.1, 2.1], [2.8, 1.8], 0.2), drape)); parts.push((cap([-2.7, 16.4, 0.3], [2.3, 11.0, 0.3], 1.05), drape));
                arm(&mut parts, sh_r, [3.9, 18.8, -0.2], [3.6, 21.5, 0.0]); arm(&mut parts, sh_l, [-3.4, 12.9, 0.7], [-3.3, 10.8, 2.3]);
                for (a, b) in [([3.6, 21.0, 0.0], [4.4, 23.0, 0.0]), ([4.4, 23.0, 0.0], [3.0, 24.2, 0.0]), ([3.0, 24.2, 0.0], [3.9, 26.0, 0.0]), ([3.6, 21.0, 0.0], [2.9, 19.4, 0.0])] { parts.push((cap(a, b, 0.6), "crystal_blue")); }
                parts.push((ell([0.0, 20.9, 0.1], [1.6, 0.45, 1.65]), gold)); } // la couronne de laurier
            1 => { // Athéna : le péplos jusqu'aux pieds, l'égide, le casque, la lance et le bouclier
                parts.push((skirt(0.3, 12.0, [3.2, 2.3], [2.6, 1.7], 0.3), drape)); parts.push((ell([0.0, 15.6, 0.9], [1.9, 0.9, 1.0]), gold));
                parts.push((ell([0.0, 20.2, 0.1], [1.65, 1.35, 1.7]), gold)); parts.push((cap([0.0, 21.8, -1.6], [0.0, 22.0, 1.4], 0.6), "aether_blue"));
                arm(&mut parts, sh_r, [3.6, 13.3, 0.3], [4.3, 15.4, 0.9]); parts.push((cap([4.3, 0.0, 0.9], [4.3, 23.5, 0.9], 0.5), gold)); parts.push((ell([4.3, 24.4, 0.9], [0.5, 1.0, 0.5]), "crystal_blue"));
                arm(&mut parts, sh_l, [-3.5, 12.9, 0.2], [-3.8, 10.6, 0.9]); parts.push((ell([-4.5, 9.0, 0.6], [0.6, 3.2, 3.0]), gold)); parts.push((ell([-5.0, 9.0, 0.6], [0.5, 0.9, 0.9]), "crystal_blue")); }
            2 => { // Poséidon : un pagne de drapé, le trident, la main gauche sur la hanche
                parts.push((skirt(5.0, 11.2, [3.0, 2.0], [2.8, 1.8], 0.2), drape));
                arm(&mut parts, sh_r, [3.7, 13.1, 0.4], [4.3, 14.6, 1.0]); parts.push((cap([4.3, 0.0, 1.0], [4.3, 21.0, 1.0], 0.5), gold)); parts.push((cap([3.1, 21.3, 1.0], [5.4, 21.3, 1.0], 0.65), gold));
                for x in [3.1, 4.3, 5.4] { parts.push((cap([x, 21.3, 1.0], [x, 23.2, 1.0], 0.45), gold)); parts.push((cap([x, 23.6, 1.0], [x, 24.2, 1.0], 0.45), "crystal_blue")); }
                arm(&mut parts, sh_l, [-3.7, 13.0, -0.2], [-2.5, 11.2, 0.6]); parts.push((ell([0.0, 20.9, 0.1], [1.6, 0.45, 1.65]), gold)); }
            _ => { // Apollon : la chlamyde dans le dos, un pagne court, le soleil tendu, la lyre
                parts.push((Box::new(|x: f64, y: f64, z: f64| y > 6.5 && y < 16.8 && z < -0.6 && ((x / 3.0).powi(2) + ((z + 1.0) / 1.0).powi(2) <= 1.0)), "aether_blue"));
                parts.push((skirt(8.3, 11.2, [2.9, 1.9], [2.8, 1.8], 0.1), drape));
                arm(&mut parts, sh_r, [3.4, 14.6, 1.8], [3.2, 15.4, 3.9]); parts.push((ell([3.2, 16.6, 4.6], [1.25, 1.25, 1.0]), gold)); parts.push((ell([3.2, 16.6, 5.4], [0.55, 0.55, 0.55]), "crystal_white"));
                arm(&mut parts, sh_l, [-3.5, 12.9, 0.3], [-3.6, 10.6, 1.0]); parts.push((cap([-4.4, 7.6, 1.0], [-4.4, 11.4, 1.0], 0.5), gold)); parts.push((cap([-4.4, 11.4, 1.0], [-4.4, 11.4, 2.2], 0.5), gold)); parts.push((cap([-4.4, 7.6, 1.0], [-4.4, 7.6, 2.2], 0.5), gold));
                parts.push((ell([0.0, 20.9, 0.1], [1.6, 0.45, 1.65]), gold)); } // le laurier
        }
        // la taille réelle : chaque bloc regarde le centre de sa case, en unités de statue
        let sf = s as f64; let (ex, ey, ez) = ((6.0 * sf) as i32, (27.0 * sf) as i32, (6.5 * sf) as i32);
        for v in 0..=ey { for w in -ez..=ez { for u in -ex..=ex { let c = |k: i32| if s == 1 { k as f64 } else { (k as f64 + 0.5) / sf }; let (x, y, z) = (c(u), (v as f64 + 0.5) / sf, c(w));
            let mut hit = None; for (f, m) in &parts { if f(x, y, z) { hit = Some(*m); } }
            if let Some(m) = hit { self.n(cu + u, v0 + v, cw + w, m); } } } }
    }
    /// Un perron : `n` marches qui descendent de `v = n` vers la façade.
    fn steps(&mut self, u0: i32, u1: i32, w: i32, n: i32) { for k in 0..n { for u in u0..=u1 { self.bx(u, 0, w + k, u, n - k - 1, w + k, "aether_marble"); self.t(u, n - k, w + k, "aether_marble_stairs", 2); } } }

    /// Une maison des planches de patrons, composée au hasard (selon la graine) : un rez-de-chaussée, puis zéro à trois
    /// étages ; les étages se retirent pour laisser des terrasses à balustrade, ou une aile reste plus basse, ou une
    /// tourelle d'angle monte plus haut ; une loggia à colonnes en façade, parfois ; un toit en terrasse fleuri, un toit
    /// en croupe d'émail bleu ou d'or, ou une coupole bleue ; des bannières, de la glycine qui retombe des terrasses, du
    /// lierre, des jardinières. Une boutique a ses auvents et ses tonneaux.
    fn villa(&mut self, m: &Model, shop: bool) {
        let (wd, d, ht) = m.size; let (u0, u1, w1) = (-wd / 2 + 1, -wd / 2 + wd - 2, d - 2); const SH: i32 = 5;
        let mut floors = (ht / SH).clamp(if wd >= 13 { 2 } else { 1 }, 4); if floors > 1 && self.h(1) < 0.2 { floors -= 1; } else if self.h(1) > 0.85 && ht >= 14 { floors += 1; }
        let tall = m.name.starts_with("maison de rang") || m.name == "maison-tour"; // les maisons de rang montent sur trois étages
        floors = floors.min(if tall { 3 } else if wd <= 11 { 2 } else if wd <= 15 { 3 } else { 4 }).min(STYLES[self.st as usize].max_floors.max(if tall { 3 } else { 0 })); // une maison étroite ne devient pas une tour
        let kind = { let k = self.h(2); if k < 0.3 { 0 } else if k < 0.5 { 1 } else if k < 0.62 { 2 } else { 3 } }; // 0 en retraits, 1 avec une aile basse, 2 avec une tourelle, 3 avec une loggia
        let loggia = kind == 3 && d >= 11 && !shop; let fw = if loggia { w1 - 3 } else { w1 }; // la façade du corps
        // le corps, étage par étage
        let mut box_ = (u0, 1, u1, fw); let wing = if kind == 1 && wd >= 13 && floors >= 2 { if self.h(3) < 0.5 { 1 } else { -1 } } else { 0 }; let split = (u0 + u1) / 2;
        let mut tops: Vec<((i32, i32, i32, i32), i32)> = Vec::new();
        for f in 0..floors { let v0 = f * SH; let b = box_;
            if wing != 0 && f == floors - 1 { // l'aile basse : le dernier étage ne couvre qu'un côté
                let (a0, a1) = if wing > 0 { (b.0, split) } else { (split, b.2) }; self.body(a0, b.1, a1, b.3, v0, v0 + SH, false); tops.push(((a0, b.1, a1, b.3), v0 + SH)); continue; }
            self.body(b.0, b.1, b.2, b.3, v0, v0 + SH, (shop && f == 0 && self.h(4) < 0.3) || (STYLES[self.st as usize].glass && f > 0 && self.h(11) < 0.45));
            tops.push((b, v0 + SH));
            if kind == 0 && f + 1 < floors { let back = if b.3 - b.1 > 8 { 3 } else { 2 }; let side = if b.2 - b.0 > 12 && self.h(5 + f) < 0.5 { 2 } else { 0 };
                // la terrasse devant l'étage : fleurs et glycine qui retombe
                for u in b.0..=b.2 { if self.h(20 + u) < 0.45 { self.n(u, v0 + SH + 1, b.3 + 1, "wisteria_leaves"); self.n(u, v0 + SH, b.3 + 1, "wisteria_leaves"); if self.h(40 + u) < 0.4 { self.n(u, v0 + SH - 1, b.3 + 1, "wisteria_leaves"); } } }
                for u in (b.0 + 1..b.2).step_by(3) { self.n(u, v0 + SH + 1, b.3 - 1, if self.h(60 + u) < 0.5 { "pink_flower" } else { "gentian" }); }
                box_ = (b.0 + side, b.1, b.2 - side, b.3 - back); }
        }
        let top_v = floors * SH;
        // la loggia : des colonnes devant le rez-de-chaussée, sous une terrasse
        if loggia { self.colonnade(u0 + 1, u1 - 1, w1, 1, SH - 2, 3); self.bx(u0, SH - 1, fw + 1, u1, SH - 1, w1, "aether_marble"); self.bx(u0, 0, fw + 1, u1, 0, w1, "aether_carved");
            for u in u0..=u1 { self.t(u, SH, w1, "balustrade_stone", 0); } }
        // la porte, au milieu de la façade ; une boutique : ses auvents et ses tonneaux
        self.door(0, fw, 0, 3, 3);
        if shop { for u in u0 + 1..u1 { if u.abs() > 1 { self.t(u, 4, fw + 1, if (u / 2) % 2 == 0 { "awning_blue" } else { "awning_red" }, 0); } } for u in [u0 + 1, u1 - 1] { self.n(u, 1, fw + 1, "barrel"); } }
        // la tourelle d'angle
        if (kind == 2 || (wd >= 13 && self.h(10) < 0.3)) && wd >= 11 { let (tu, tw) = (if self.h(6) < 0.5 { u0 + 1 } else { u1 - 1 }, fw - 1); let th = top_v + SH + 1;
            self.body(tu - 1, tw - 1, tu + 1, tw + 1, 0, th, false); self.roof_of(tu - 1, tw - 1, tu + 1, tw + 1, th + 1, "aether_blue"); }
        // les toits
        let ((a0, b0, a1, b1), tv) = *tops.last().unwrap(); let st = &STYLES[self.st as usize];
        // le toit : surtout en terrasse (plate, ou végétale), puis en croupe (en angle), en coupole ; rarement pointu
        let rk = { let k = self.h(7); let (pt, hip, dome) = (0.04, 0.08 + st.slope * 0.2, 0.1 + st.domes * 0.35); if k < pt { 4 } else if k < pt + hip { 2 } else if k < pt + hip + dome { 3 } else if k < pt + hip + dome + (1.0 - pt - hip - dome) * 0.5 { 1 } else { 0 } };
        if rk == 0 { // une terrasse plate : un dallage, un puits de lumière de verre d'Éther, des pots de fleurs le long de la balustrade
            if a1 - a0 >= 6 && b1 - b0 >= 6 { let (cu, cw) = ((a0 + a1) / 2, (b0 + b1) / 2); self.bx(cu - 1, tv, cw - 1, cu + 1, tv, cw + 1, "aether_glass"); self.bx(cu - 2, tv, cw - 2, cu + 2, tv, cw - 2, "aether_gold_slab"); self.bx(cu - 2, tv, cw + 2, cu + 2, tv, cw + 2, "aether_gold_slab"); }
            for u in (a0 + 2..a1 - 1).step_by(3) { self.n(u, tv + 1, b1 - 1, if self.h(700 + u) < 0.5 { "flower_pot" } else { "potted_fern" }); } }
        else if rk == 1 { // un toit végétal : un jardin, un petit arbre, une pergola
            self.bx(a0 + 1, tv, b0 + 1, a1 - 1, tv, b1 - 1, "grass"); for u in a0 + 1..a1 { for w in b0 + 1..b1 { let k = self.h(100 + u * 31 + w); if k < 0.12 { self.n(u, tv + 1, w, "pink_flower"); } else if k < 0.2 { self.n(u, tv + 1, w, "gentian"); } else if k < 0.24 { self.n(u, tv + 1, w, "lupine"); } } }
            if a1 - a0 >= 8 && b1 - b0 >= 6 { self.tree(a0 + 3, b0 + 3, tv + 1); } }
        else if rk == 2 || rk == 4 { let mat = if self.h(12) < 0.7 { "aether_blue" } else { "brass" }; if rk == 4 { self.roof_pointed(a0, b0, a1, b1, tv + 1, mat); } else { self.roof_of(a0, b0, a1, b1, tv + 1, mat); } }
        else { let rr = ((a1 - a0).min(b1 - b0) / 2 - 1).clamp(2, 5); let (cu, cw) = ((a0 + a1) / 2, (b0 + b1) / 2); self.body(cu - rr - 1, cw - rr - 1, cu + rr + 1, cw + rr + 1, tv, tv + 3, false); self.dome(cu, cw, tv + 4, rr, "aether_blue"); }
        // l'aile basse et les retraits : leurs toits deviennent des terrasses fleuries
        if wing != 0 && floors >= 2 { let v = (floors - 1) * SH; let (c0, c1) = if wing > 0 { (split + 1, u1) } else { (u0, split - 1) };
            for u in c0..=c1 { for w in 2..fw { if self.h(200 + u * 17 + w) < 0.15 { self.n(u, v + 1, w, if self.h(300 + u) < 0.5 { "pink_flower" } else { "lupine" }); } } }
            self.tree((c0 + c1) / 2, fw / 2, v + 1); }
        // les balcons : aux étages, une travée sur deux a son balcon (un plancher sur corbeaux, une balustrade, des pots de
        // fleurs) ; les autres fenêtres, une jardinière
        for (fi, (b, vt)) in tops.iter().enumerate() { let v0 = vt - SH; if v0 < SH { continue; } let len = b.2 - b.0; let n = ((len - 2) / 4).max(1); let start = (len - (n - 1) * 4) / 2;
            for k in 0..n { let u = b.0 + start + k * 4; let w = b.3 + 1;
                if (k + fi as i32) % 2 == 0 && u - 1 > b.0 && u + 1 < b.2 { for du in -1..=1 { self.n(u + du, v0, w, "aether_marble_slab"); self.tt(u + du, v0 - 1, w, "aether_marble_stairs", 2); self.t(u + du, v0 + 1, w, "balustrade_stone", 0); } if self.h(600 + u + v0) < 0.6 { self.n(u - 1, v0 + 2, w, "flower_pot"); } }
                else { self.t(u, v0 + 1, w, "flower_box", 0); } } }
        // le porche : deux colonnes devant la porte, un linteau et un fronton
        if !loggia && !shop && wd >= 11 && self.h(13) < 0.75 { let w = fw + 1;
            for u in [-2, 2] { self.n(u, 1, w, "column_base"); self.n(u, 2, w, "column_shaft"); self.n(u, 3, w, "column_capital"); }
            self.bx(-2, 4, w, 2, 4, w, "aether_carved"); self.t(-2, 5, w, "aether_marble_stairs", 1); self.bx(-1, 5, w, 1, 5, w, "aether_marble"); self.t(2, 5, w, "aether_marble_stairs", 3);
            self.t(-1, 6, w, "aether_marble_stairs", 1); self.n(0, 6, w, "aether_carved"); self.t(1, 6, w, "aether_marble_stairs", 3); self.n(0, 7, w, "brass_slab"); }
        else if !shop { for u in [-2, 2] { self.t(u, 3, fw + 1, "wall_lantern", 0); } }
        // sur le toit en terrasse : une pergola couverte de glycine, des lanternes aux angles ; des pointes de cristal sur
        // les maisons nobles et savantes
        if rk <= 1 && a1 - a0 >= 7 && b1 - b0 >= 5 { let (p0, q0) = (a1 - 5, b0 + 1);
            for (u, w) in [(p0, q0), (p0 + 4, q0), (p0, q0 + 3), (p0 + 4, q0 + 3)] { self.bx(u, tv + 1, w, u, tv + 3, w, "stone_pillar"); }
            self.bx(p0, tv + 4, q0, p0 + 4, tv + 4, q0 + 3, "wisteria_leaves"); self.n(p0 + 2, tv + 1, q0 + 1, "bench"); }
        for (u, w) in [(a0, b0), (a1, b0), (a0, b1), (a1, b1)] { if rk <= 1 { self.n(u, tv + 2, w, if self.st == 0 || self.st == 3 { "crystal_blue_point_up_1" } else { "lantern" }); } }
        // les bannières sur la façade, le lierre sur un côté
        if floors >= 2 { for u in [u0 + 2, u1 - 2] { for k in 0..3 { self.t(u, SH + 1 + k, fw + 1, "banner_blue", 0); } } }
        if self.h(8) < 0.5 { let u = if self.h(9) < 0.5 { u0 - 1 } else { u1 + 1 }; for w in (2..fw).step_by(2) { let n = 2 + (self.h(500 + w) * (top_v as f64 - 2.0)) as i32; for v in 1..=n.min(top_v) { self.n(u, v, w, "vine"); } } }
        // l'intérieur, étage par étage : au rez-de-chaussée le salon et la cuisine (la boutique et sa réserve pour un
        // commerce), en haut les chambres
        for (fi, (b, vt)) in tops.iter().enumerate() { let v0 = vt - SH; let inner = if shop && fi == 0 { Tonneaux } else { Lits };
            self.meubler(inner, m.cat, b.0 + 1, b.1 + 1, b.2 - 1, b.3 - 1, v0 + 1, SH - 1, fi as i32); }
        if shop { self.trade(m.name, u0, u1, fw, top_v); }
    }

    /// Les métiers : ce qui se voit d'une échoppe depuis la rue — son enseigne pendue au mur, les objets du métier posés
    /// devant la façade de part et d'autre de la porte, et pour les fours et les forges une cheminée de briques.
    fn trade(&mut self, name: &str, u0: i32, u1: i32, fw: i32, top_v: i32) {
        let w = fw + 1; let spots: Vec<i32> = (u0 + 1..=u1 - 1).filter(|u| u.abs() >= 3).collect(); if spots.is_empty() { return; }
        let (first, last) = (spots[0], *spots.last().unwrap());
        let chimney = |s: &mut Self| { let u = u1 - 1; s.bx(u, 1, 2, u, top_v + 3, 3, "clay_bricks"); s.n(u, top_v + 4, 2, "chimney_pot"); s.n(u, top_v + 4, 3, "chimney_pot"); };
        let colours = ["banner_red", "banner_blue", "banner_gold", "banner_green"];
        let mut sign = true;
        match name {
            "boulangerie" => { chimney(self); self.n(first, 1, w, "table"); self.n(first, 2, w, "bread_basket"); self.n(last, 1, w, "sack"); self.n(u0 + 1, 1, 2, "furnace_lit"); }
            "forge d'artisan" | "armurerie" => { chimney(self); self.n(first, 1, w, "anvil"); self.t(last, 1, w, "grindstone", 0); if spots.len() > 2 { self.n(spots[1], 1, w, "log_pile"); } self.n(u0 + 1, 1, 2, "furnace_lit");
                if name == "armurerie" { for &u in &spots { self.t(u, 2, w, "weapon_rack", 0); } self.t(first, 3, w, "banner_red", 0); self.t(last, 3, w, "banner_red", 0); } }
            "atelier de tisserand" | "teinturerie" => { self.t(first, 1, w, if name == "teinturerie" { "cauldron" } else { "loom" }, 0); self.t(last, 1, w, "spinning_wheel", 0);
                // les étoffes teintes qui sèchent sur la façade
                for (k, &u) in spots.iter().enumerate() { for v in 2..=3 { self.t(u, v, w, colours[(k + (self.h(30) * 4.0) as usize) % 4], 0); } } }
            "apothicairerie" | "herboristerie" => { for (k, &u) in spots.iter().enumerate() { self.n(u, 1, w, if k % 2 == 0 { "potted_fern" } else { "flower_pot" }); self.t(u, 2, w, "lattice_roses", 0); }
                self.n(first, 1, w, "table"); self.n(first, 2, w, "bottles"); }
            "librairie" => { self.n(first, 1, w, "table"); self.n(first, 2, w, "books_pile"); self.n(last, 1, w, "table"); self.n(last, 2, w, "candle");
                self.bx(u0 + 1, 1, 2, u1 - 1, 3, 2, "bookshelf"); }
            "poterie" => { chimney(self); for (k, &u) in spots.iter().enumerate() { self.n(u, 1, w, if k % 2 == 0 { "amphora" } else { "flower_pot" }); } self.n(u0 + 1, 1, 2, "furnace_lit"); }
            "menuiserie" => { self.n(first, 1, w, "log_pile"); self.n(first, 2, w, "log_pile"); self.t(last, 1, w, "workbench", 0); if spots.len() > 2 { self.n(spots[1], 1, w, "crate"); self.n(spots[1], 2, w, "crate"); } self.t(last, 2, w, "tool_rack", 0); }
            "brasserie" => { chimney(self); for &u in &spots { self.n(u, 1, w, "barrel"); if self.h(70 + u) < 0.5 { self.n(u, 2, w, "barrel"); } } self.t(last, 1, w, "cart", 1); }
            "auberge" => { for (k, &u) in spots.iter().enumerate() { if k % 2 == 0 { self.n(u, 1, w, "round_table"); self.n(u, 2, w, "candle"); } else { self.t(u, 1, w, "stool", 0); } }
                for &u in &[first, last] { self.t(u, 3, w, "wall_lantern", 0); } }
            "horlogerie" => { self.t(0, 7, w, "clock_face", 0); self.n(first, 1, w, "table"); self.n(last, 1, w, "crate"); self.n(0, top_v + 1, 3, "bell"); }
            "fleuriste" => { for (k, &u) in spots.iter().enumerate() { self.n(u, 1, w, ["flower_pot", "potted_fern"][k % 2]); self.t(u, 2, w, "flower_box", 0); self.t(u, 3, w, "lattice_roses", 0); } }
            "cristallerie" | "alchimiste" => { for (k, &u) in spots.iter().enumerate() { let c = ["blue", "pink", "violet"][(k + (self.h(31) * 3.0) as usize) % 3];
                    if name == "cristallerie" { self.n(u, 1, w, "aether_carved"); self.n(u, 2, w, &format!("crystal_{c}_point_up_1")); } else if k % 2 == 0 { self.n(u, 1, w, "cauldron"); } else { self.n(u, 1, w, "table"); self.n(u, 2, w, "bottles"); } }
                if name == "alchimiste" { chimney(self); self.n(u0 + 1, 1, 2, "brazier"); } }
            "grainetier" => { for (k, &u) in spots.iter().enumerate() { self.n(u, 1, w, if k % 2 == 0 { "hay_bale" } else { "sack" }); } self.n(first, 2, w, "hay_bale"); self.t(last, 1, w, "cart", 1); }
            "maison de change" => { for &u in &spots { self.t(u, 2, w, "banner_gold", 0); self.t(u, 3, w, "banner_gold", 0); } self.n(first, 1, w, "chest"); self.n(last, 1, w, "chest"); }
            "grand magasin" => { for (k, &u) in spots.iter().enumerate() { self.n(u, 1, w, ["barrel", "crate", "sack", "amphora"][k % 4]); } }
            _ => sign = false,
        }
        if sign { self.t(-2, 4, w, "hanging_sign", 0); }
    }

    // -------- les intérieurs
    /// Meubler un intérieur (u0..u1, w0..w1 : les cases libres ; on marche à `v`, `h` cases de haut ; la porte au milieu
    /// du mur w1 + 1). Assez grand, il est partagé en deux pièces par une cloison percée d'une porte ; chaque pièce reçoit
    /// ce qui va à son usage, contre les murs ; l'allée du milieu (|u| ≤ 1) reste libre, de la porte au fond. Un lustre ou
    /// une lanterne pend du plafond, un tapis couvre le milieu, des plantes en pot garnissent les coins.
    fn meubler(&mut self, inner: Inner, cat: &str, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, h: i32, etage: i32) {
        if u1 - u0 < 3 || w1 - w0 < 3 || h < 3 { return; }
        let (front, back) = match inner { Lits => if etage == 0 { (Piece::Salon, Piece::Cuisine) } else { (Piece::Chambre, Piece::Chambre) }, Livres => (Piece::Bibliotheque, Piece::Bibliotheque),
            Tonneaux => (Piece::Boutique, Piece::Reserve), Etabli => (Piece::Atelier, Piece::Reserve), Cristaux => (Piece::Labo, Piece::Labo), Trone => (Piece::Salle, Piece::Salle),
            Rien => match cat { "recherche" => (Piece::Bibliotheque, Piece::Labo), "commerce" => (Piece::Boutique, Piece::Reserve), "defense" => (Piece::Garde, Piece::Garde), "habitation" => (Piece::Salon, Piece::Chambre),
                "industrie" => (Piece::Atelier, Piece::Reserve), "culture" | "gouvernance" => (Piece::Salle, Piece::Bibliotheque), _ => (Piece::Salle, Piece::Salle) } };
        if w1 - w0 >= 9 && u1 - u0 >= 6 { let wp = (w0 + w1) / 2;
            self.bx(u0, v, wp, u1, v + h - 1, wp, "aether_marble"); self.air(-1, v, wp, 1, v + 2.min(h - 1), wp);
            self.piece(back, u0, w0, u1, wp - 1, v, h); self.piece(front, u0, wp + 1, u1, w1, v, h); }
        else { self.piece(front, u0, w0, u1, w1, v, h); }
    }
    fn piece(&mut self, k: Piece, u0: i32, w0: i32, u1: i32, w1: i32, v: i32, h: i32) {
        let cu = (u0 + u1) / 2; // le milieu de la pièce (l'allée, le tapis, le lustre)
        let tapis = ["carpet_red", "carpet_blue", "carpet_green", "berber_rug"][((self.h(400 + u0 + w0 * 3) * 4.0) as usize) % 4];
        // la lumière, le tapis, les plantes des coins
        self.n(cu, v + h - 1, (w0 + w1) / 2, if h >= 5 && u1 - u0 >= 6 { "chandelier" } else { "lantern" });
        if u1 - u0 >= 4 && w1 - w0 >= 4 { self.bx(cu - 1, v, w0 + 1, cu + 1, v, w1 - 1, tapis); }
        for (u, w) in [(u0, w0), (u1, w0)] { self.n(u, v, w, if self.h(410 + u) < 0.5 { "potted_fern" } else { "flower_pot" }); }
        // le long des murs : la rangée du fond (w0), et les deux côtés (u0, u1), hors des coins et de l'allée
        let cote: Vec<i32> = (w0 + 1..=w1).collect(); let fond: Vec<i32> = (u0 + 1..u1).filter(|u| (u - cu).abs() > 1).collect();
        let pick = |s: &Self, k: i32, l: &[&'static str]| l[((s.h(k) * l.len() as f64) as usize) % l.len()];
        match k {
            Piece::Chambre => { // des lits au fond, leur coffre au pied, une armoire, un bureau et sa chaise
                for &u in fond.iter().step_by(3) { self.t(u, v, w0, "bed", 0); if w0 + 1 < w1 { self.n(u, v, w0 + 1, "chest"); } }
                if let Some(&w) = cote.get(1) { self.t(u0, v, w, "wardrobe", 3); } if let Some(&w) = cote.get(1) { self.t(u1, v, w, "writing_desk", 1); self.t(u1 - 1, v, w, "chair", 1); self.n(u1, v + 1, w, "candle"); }
                if let Some(&w) = cote.get(3) { self.t(u0, v, w, "shelf", 3); } }
            Piece::Salon => { // la cheminée, les fauteuils autour d'une table ronde, une bibliothèque, un tableau
                if let Some(&w) = cote.get(1) { self.t(u0, v, w, "fireplace", 3); self.t(u0 + 1, v, w + 1, "armchair", 3); self.t(u0 + 1, v, w - 1, "armchair", 3); if u0 + 2 < cu - 1 { self.n(u0 + 2, v, w, "round_table"); self.n(u0 + 2, v + 1, w, "candle"); } }
                for &u in fond.iter().take(3) { self.t(u, v, w0, "bookshelf", 0); } if let Some(&w) = cote.get(2) { self.t(u1, v + 1, w, "painting", 1); self.t(u1, v, w, "bench", 1); } }
            Piece::Cuisine => { // une table et ses chaises, le foyer, les tonneaux, l'étagère
                let (cu, cw) = ((u0 + 2).min(cu - 2), (w0 + w1) / 2); self.n(cu, v, cw, "table"); self.n(cu, v + 1, cw, "bread_basket"); self.t(cu, v, cw - 1, "chair", 2); self.t(cu, v, cw + 1, "chair", 0);
                if let Some(&u) = fond.last() { self.t(u, v, w0, "long_hearth", 0); self.n(u, v + 1, w0, "cauldron"); } for &w in cote.iter().take(3) { self.n(u1, v, w, "barrel"); } self.t(u1, v + 2, w0 + 1, "wall_shelf", 1); }
            Piece::Bibliotheque => { // des rayonnages sur deux hauteurs contre tous les murs, une table de lecture
                for &u in &fond { self.bx(u, v, w0, u, v + 1.min(h - 2), w0, "bookshelf"); } for &w in cote.iter().filter(|w| (*w - w0) % 4 != 3) { self.bx(u0, v, w, u0, v + 1.min(h - 2), w, "bookshelf"); self.bx(u1, v, w, u1, v + 1.min(h - 2), w, "bookshelf"); }
                let cw = (w0 + w1) / 2; for u in [u0 + 2, u1 - 2] { if (u - cu).abs() > 1 { self.n(u, v, cw, "writing_desk"); self.n(u, v + 1, cw, "candle"); self.t(u, v, cw + 1, "chair", 0); } } }
            Piece::Boutique => { // un comptoir de tables, des étagères, des caisses et des sacs
                for u in u0 + 1..u1 { if (u - cu).abs() > 1 { self.n(u, v, w0 + 1, "table"); if self.h(420 + u) < 0.4 { self.n(u, v + 1, w0 + 1, pick(self, 421 + u, &["bread_basket", "candle", "flower_pot"])); } } }
                for &u in &fond { self.t(u, v, w0, "shelf", 0); } for &w in cote.iter().skip(2).step_by(2) { self.n(u0, v, w, pick(self, 430 + w, &["crate", "barrel", "sack"])); self.n(u1, v, w, pick(self, 440 + w, &["crate", "barrel", "sack"])); } }
            Piece::Reserve => { for &w in &cote { self.n(u0, v, w, pick(self, 450 + w, &["crate", "barrel", "sack", "crate"])); if self.h(460 + w) < 0.5 { self.n(u0, v + 1, w, "crate"); } self.n(u1, v, w, pick(self, 470 + w, &["barrel", "crate", "sack"])); }
                for &u in &fond { self.n(u, v, w0, "crate"); } }
            Piece::Atelier => { if let Some(&u) = fond.first() { self.t(u, v, w0, "workbench", 0); } if let Some(&u) = fond.last() { self.n(u, v, w0, "anvil"); }
                for &w in cote.iter().take(4) { self.t(u0, v, w, "weapon_rack", 3); } for &w in cote.iter().skip(1).step_by(2) { self.n(u1, v, w, pick(self, 480 + w, &["crate", "barrel", "log_pile"])); } }
            Piece::Labo => { let cw = (w0 + w1) / 2; for u in [u0 + 1, u1 - 1] { if (u - cu).abs() > 1 { self.n(u, v, cw, "table"); self.n(u, v + 1, cw, pick(self, 490 + u, &["crystal_blue_point_up_1", "crystal_violet_point_up_1", "bottles", "candle"])); } }
                for &u in &fond { self.n(u, v, w0, if (u + w0) % 2 == 0 { "aether_alloy_circuit" } else { "bookshelf" }); } if let Some(&w) = cote.get(1) { self.n(u1, v, w, "cauldron"); } }
            Piece::Garde => { for &w in cote.iter().step_by(2) { self.t(u0, v, w, "weapon_rack", 3); self.n(u1, v, w, "bedroll"); } if let Some(&u) = fond.first() { self.n(u, v, w0 + 1, "table"); self.t(u, v, w0 + 2, "stool", 0); } }
            Piece::Salle => { // une salle commune : des bancs et des tables rondes, de part et d'autre de l'allée
                for w in (w0 + 1..w1).step_by(3) { for u in [u0 + 1, u1 - 1] { if (u - cu).abs() > 1 { if (w - w0) % 6 == 1 { self.n(u, v, w, "round_table"); self.n(u, v + 1, w, "candle"); } else { self.t(u, v, w, "bench", if u < 0 { 1 } else { 3 }); } } } } }
        }
    }

    /// La grande salle du palais de l'Éternité (u de -44 à 44, w de 1 à w1 − 13, on marche à v 1, plafond à 15) : le trône
    /// sur son estrade au nord, le tapis jusqu'à la porte, des lustres ; à l'ouest la table du banquet, à l'est les bancs
    /// de la cour ; des bannières et des plantes contre les murs ; les quatre tours d'angle deviennent des pièces (les
    /// archives, la salle du conseil, la salle des gardes, le trésor), ouvertes sur la salle.
    /// Un lustre au bout d'une chaîne pendue au plafond de la grande salle (à v 15).
    fn lustre(&mut self, u: i32, v: i32, w: i32) { self.bx(u, v + 1, w, u, 14, w, "chain"); self.n(u, v, w, "chandelier"); }
    fn palais_interieur(&mut self, w1: i32) {
        let fin = w1 - 13; // la dernière rangée libre, devant le mur de la façade
        // l'estrade, le trône, les cristaux de part et d'autre, les bannières derrière
        self.bx(-5, 1, 9, 5, 1, 15, "aether_carved"); self.bx(-4, 1, 10, 4, 1, 14, "aether_gold_slab"); for u in -3..=3 { self.t(u, 1, 16, "aether_marble_stairs", 0); }
        self.n(0, 2, 12, "throne"); for u in [-4, 4] { self.n(u, 2, 10, "aether_carved"); self.n(u, 3, 10, "crystal_blue_point_up_2"); }
        for u in [-3, 3] { for v in 4..=9 { self.t(u, v, 1, "banner_gold", 2); } } for u in [-8, 8] { for v in 5..=10 { self.t(u, v, 1, "banner_blue", 2); } }
        // le tapis, de l'estrade à la porte ; des lustres au-dessus, et de part et d'autre
        // (un lustre pend au bout d'une chaîne, à mi-hauteur : collé au plafond, à quatorze blocs du sol, sa lumière n'y
        // arrivait pas)
        self.bx(-1, 1, 17, 1, 1, fin, "carpet_red"); for w in (20..fin).step_by(10) { for u in [-20, 0, 20] { if u != 0 || (w != 30 && w != 40) { self.lustre(u, 9, w); } } }
        // le grand lustre, au centre de la salle : une couronne d'or pendue à une chaîne, huit lanternes dessous, des
        // chandelles dessus, un lustre au cœur
        let (cw, vr) = (35, 8); self.bx(0, vr + 1, cw, 0, 14, cw, "chain");
        for du in -3i32..=3 { for dw in -3i32..=3 { let d = ((du * du + dw * dw) as f64).sqrt(); if (2.2..=3.5).contains(&d) || du == 0 || dw == 0 { self.n(du, vr, cw + dw, "aether_gold"); } } }
        for (du, dw) in [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 2), (-2, 2), (2, -2), (-2, -2)] { self.n(du, vr - 1, cw + dw, "lantern"); self.n(du, vr + 1, cw + dw, "candle"); }
        self.n(0, vr - 1, cw, "chandelier");
        // des braseros le long de l'allée
        for w in (22..=58).step_by(12) { for u in [-3, 3] { self.n(u, 1, w, "brazier_stand"); } }
        // des tapis sous le banquet (à l'ouest) et sous la cour (à l'est)
        self.bx(-33, 1, 20, -14, 1, 48, "berber_rug"); self.bx(11, 1, 21, 33, 1, 47, "carpet_blue");
        // à l'ouest : trois grandes tablées (deux tables de large), leurs chaises, chandelles, corbeilles et bouteilles
        for (a, w0, w1_) in [(-18, 22, 46), (-30, 22, 46), (-40, 22, 36)] { for w in w0..=w1_ { self.n(a, 1, w, "table"); self.n(a + 1, 1, w, "table"); self.t(a - 1, 1, w, "chair", 1); self.t(a + 2, 1, w, "chair", 3);
                if w % 3 == 0 { self.n(a, 2, w, ["candle", "bread_basket", "bottles"][(w / 3 % 3) as usize]); } if w % 3 == 1 { self.n(a + 1, 2, w, ["bottles", "candle", "bread_basket"][(w / 3 % 3) as usize]); } }
            self.t(a, 1, w0 - 1, "armchair", 0); self.t(a + 1, 1, w1_ + 1, "armchair", 2); }
        // le comptoir du buffet, contre le mur ouest : des tables chargées, des tonneaux derrière
        for w in 14..=20 { self.n(-43, 1, w, "barrel"); self.n(-42, 1, w, "table"); if w % 2 == 0 { self.n(-42, 2, w, ["bread_basket", "bottles", "candle"][(w / 2 % 3) as usize]); } }
        // à l'est : les bancs de la cour, tournés vers l'allée, et la table ronde des pétitionnaires
        for w in (22..=46).step_by(4) { for u in (12..=32).step_by(2) { self.t(u, 1, w, "bench", 1); } } for (u, w) in [(26, 51), (34, 51)] { self.n(u, 1, w, "round_table"); self.n(u, 2, w, "candle"); for (du, dw, f) in [(-1, 0, 3u8), (1, 0, 1), (0, -1, 2), (0, 1, 0)] { self.t(u + du, 1, w + dw, "chair", f); } }
        // le comptoir des scribes, contre le mur est : des pupitres, leurs chaises, des rayonnages derrière
        for w in 14..=44 { self.t(43, 1, w, if w % 2 == 0 { "bookshelf" } else { "shelf" }, 1); if w % 3 != 0 { self.n(41, 1, w, "writing_desk"); self.t(40, 1, w, "chair", 3); if w % 3 == 1 { self.n(41, 2, w, "candle"); } } }
        // contre le mur du fond, de part et d'autre de l'estrade : armoires et bibliothèques
        for u in (10..=34).chain(-34..=-10) { let k = (u + 40) % 3; self.t(u, 1, 1, ["wardrobe", "bookshelf", "bookshelf"][k as usize], 2); if k != 0 { self.t(u, 2, 1, "bookshelf", 2); } }
        // des statues : deux devant l'estrade, d'autres le long de l'allée, deux près de la porte
        for (u, w) in [(-7, 11), (7, 11), (-9, 28), (9, 28), (-9, 40), (9, 40), (-9, 52), (9, 52), (-4, fin - 2), (4, fin - 2)] { self.n(u, 1, w, "aether_carved"); self.n(u, 2, w, "statue_base"); self.n(u, 3, w, "statue_top"); }
        // au nord, de part et d'autre : la galerie des reliques, des socles sculptés qui portent cristaux, coffres et statues
        for w in [13, 17] { for u in (14..=34).step_by(5).flat_map(|u| [u, -u]) { self.n(u, 1, w, "aether_carved"); match ((u.abs() / 5) + w) % 3 { 0 => { self.n(u, 2, w, "statue_base"); self.n(u, 3, w, "statue_top"); }
            1 => self.n(u, 2, w, "crystal_blue_point_up_2"), _ => self.n(u, 2, w, "chest") } } }
        // près de la porte, à l'ouest : un salon d'attente (des tables rondes, des fauteuils) et le comptoir d'accueil
        for (u, w) in [(-24, 54), (-34, 54)] { self.n(u, 1, w, "round_table"); self.n(u, 2, w, "candle"); for (du, dw, f) in [(-1, 0, 3u8), (1, 0, 1), (0, -1, 2), (0, 1, 0)] { self.t(u + du, 1, w + dw, "armchair", f); } }
        for u in -16..=-10 { self.n(u, 1, 50, "table"); self.t(u, 1, 49, "chair", 0); if u % 2 == 0 { self.n(u, 2, 50, "candle"); } }
        // à l'est, devant la porte : un second comptoir, des caisses et des tonneaux de l'intendance
        for u in 12..=20 { self.n(u, 1, 56, "table"); if u % 3 == 0 { self.n(u, 2, 56, "bottles"); } } for u in 12..=20 { self.n(u, 1, 58, if u % 2 == 0 { "crate" } else { "barrel" }); }
        // des fleurs au pied des colonnes, des lustres en plus
        for w in (28..=58).step_by(6) { for u in [-7, 7] { self.n(u, 1, w, if w % 12 == 4 { "potted_fern" } else { "flower_pot" }); } } for w in (20..fin).step_by(10) { for u in [-36, -10, 10, 36] { self.lustre(u, 9, w); } }
        // contre les grands murs : des plantes au pied, des bannières plus haut ; des gardes d'armes près de la porte
        for w in (12..=50).step_by(6) { for (u, f) in [(-44, 3u8), (44, 1)] { { self.n(u, 1, w, if (w / 6) % 2 == 0 { "potted_fern" } else { "flower_pot" }); for v in 6..=8 { self.t(u, v, w, if (w / 6) % 2 == 0 { "banner_gold" } else { "banner_blue" }, f); } } } }
        for u in [-6, 6] { for w in [fin - 1, fin - 3] { self.n(u, 1, w, "weapon_rack"); } }
        // les tours d'angle : une porte sur la salle, un plafond à mi-hauteur, une pièce meublée
        for (k, (cu, cw)) in [(-41, 4), (41, 4), (-41, w1 - 16), (41, w1 - 16)].into_iter().enumerate() {
            let nord = cw > 30; let dw = if nord { cw - 5 } else { cw + 5 }; self.air(cu - 1, 1, dw, cu + 1, 3, dw); self.bx(cu - 4, 6, cw - 4, cu + 4, 6, cw + 4, "aether_marble");
            if nord { self.flip = Some(2 * cw); }
            let (u0, w0, u1, w1_) = (cu - 4, cw - 4, cu + 4, cw + 4);
            match k { 0 => self.piece(Piece::Bibliotheque, u0, w0, u1, w1_, 1, 5),
                1 => { self.n(cu, 5, cw, "chandelier"); self.n(cu, 1, cw, "round_table"); self.n(cu, 2, cw, "candle"); for (du, dw, f) in [(-1, 0, 3u8), (1, 0, 1), (0, -1, 2), (0, 1, 0)] { self.t(cu + du, 1, cw + dw, "armchair", f); }
                    for u in u0..=u1 { if (u - cu).abs() > 1 { self.n(u, 1, w0, "bookshelf"); } } self.t(u0, 2, cw, "painting", 3); self.t(u1, 2, cw, "painting", 1); }
                2 => self.piece(Piece::Garde, u0, w0, u1, w1_, 1, 5),
                _ => { self.piece(Piece::Reserve, u0, w0, u1, w1_, 1, 5); for u in u0 + 2..=u1 - 2 { if (u - cu).abs() > 1 { self.n(u, 1, w0 + 1, "chest"); } } for v in 2..=4 { self.t(cu, v, w0, "banner_gold", 2); } } }
            self.flip = None; }
    }

    // -------- les modèles
    pub fn build(&mut self, m: &Model) {
        let (wd, d, ht) = m.size; let (u0, u1, w1) = (-wd / 2, -wd / 2 + wd - 1, d - 1);
        if (m.cat == "habitation" || m.cat == "commerce") && matches!(m.arch, Arch::Corps { towers: false, .. }) && wd <= 23 { return self.villa(m, m.cat == "commerce"); }
        match m.arch {
            Arch::Corps { walls, dome, colonnade, spires, towers, glass, garden, awning, inner, portal } => {
                let hw = ((ht as f32 * walls) as i32).max(6); let porch = if colonnade { 4 } else { 1 }; let base = if wd >= 25 { 2 } else { 0 };
                let (bu0, bu1, bw1) = (u0 + 1, u1 - 1, w1 - porch);
                if base > 0 { self.bx(u0, 0, 0, u1, base - 1, w1, "aether_carved"); self.steps(-wd / 4, wd / 4, w1 - base + 1, base); }
                self.body(bu0, 0, bu1, bw1, base, base + hw, glass);
                if colonnade { self.colonnade(-wd / 3, wd / 3, w1 - 1, base, (hw - 2).max(5), 3); }
                self.door(0, bw1, base, if wd >= 25 { 5 } else { 3 }, (hw / 2).clamp(4, 9));
                if awning { for u in bu0 + 1..bu1 { if u.abs() > 1 { self.t(u, base + 4, bw1 + 1, if (u / 2) % 2 == 0 { "awning_blue" } else { "awning_red" }, 0); } } }
                if !garden && hw < 20 { self.boxes(bu0 + 2, bu1 - 2, bw1, base + 3); }
                let top = base + hw + 1; let (cw, rmax) = (bw1 / 2, ((bu1 - bu0).min(bw1) / 2 - 1).max(2));
                if !dome && !garden && !towers && hw < 16 { self.roof(bu0, 0, bu1, bw1, top); } // un toit en croupe d'or
                if garden { self.bx(bu0 + 1, top - 1, 1, bu1 - 1, top - 1, bw1 - 1, "grass"); for (u, w) in [(bu0 + 3, 3), (bu1 - 3, bw1 - 3)] { self.tree(u, w, top); } }
                if towers { let r = (wd / 10).clamp(2, 4); let th = (ht - 6).max(hw + 4); for (u, w) in [(bu0 + r, r), (bu1 - r, r), (bu0 + r, bw1 - r), (bu1 - r, bw1 - r)] { self.tower(u, w, base, r, th - base); } }
                if dome { let r = rmax.min((ht - hw - base - 4).max(2)).min(9); if ht - base - hw > r + 8 { self.body(-r - 1, cw - r - 1, r + 1, cw + r + 1, top - 1, top + 3, glass); self.dome(0, cw, top + 4, r, if glass { "aether_glass" } else { "brass" }); } else { self.dome(0, cw, top, r, if glass { "aether_glass" } else { "brass" }); } }
                if spires { for (u, w) in [(bu0, 0), (bu1, 0), (bu0, bw1), (bu1, bw1)] { self.spire(u, w, top + 1, ((ht - top) / 2).max(4)); } }
                // l'intérieur (le trône garde sa salle et son tapis ; les autres pièces sont meublées)
                if inner == Trone { self.n(0, base + 1, 2, "throne"); self.bx(-1, base + 1, 3, 1, base + 1, bw1 - 1, "carpet_red"); } else { let cat = m.cat; self.meubler(inner, cat, bu0 + 1, 1, bu1 - 1, bw1 - 1, base + 1, hw - 1, 0); }
                if portal { let (pc, r) = (bw1 / 2, (hw / 3).clamp(2, 5)); for v in base + 1..base + 1 + 2 * r { for u in -r..=r { if (u * u) as f64 + ((v - base - r) as f64).powi(2) < (r * r) as f64 { self.n(u, v, pc, "light_beam"); } } } self.bx(-r - 1, base + 2 * r + 1, pc, r + 1, base + 2 * r + 1, pc, "crystal_blue"); for u in [-r - 1, r + 1] { self.bx(u, base + 1, pc, u, base + 2 * r, pc, "stone_pillar"); } }
                if wd >= 15 && !towers { self.tree(u0, w1, 0); self.tree(u1, w1, 0); }
            }
            Arch::Puits => { self.st = 0; let c = w1 / 2; let (r0, r1, r2) = (8.5f64, 16.5f64, 25.0f64);
                // Les proportions de la coupe de la planche : la couronne au niveau de la ville (v = -1), la promenade neuf blocs
                // plus bas (-10), le bassin six blocs plus bas encore (fond -16), la chambre énergétique dessous (-21 à -17) ;
                // l'arche culmine vingt-six blocs au-dessus du fond du bassin.
                let (pr, bf) = (-10, -16);
                let dist = |u: i32, w: i32| ((u * u + (w - c) * (w - c)) as f64).sqrt(); let axis = |u: i32, w: i32, half: i32| u.abs() <= half || (w - c).abs() <= half;
                // la fosse : tout ce qui est sous la couronne est creusé jusqu'au niveau de la promenade
                for w in 0..=w1 { for u in u0..=u1 { let d = dist(u, w); if d <= r1 + 1.0 { self.air(u, pr + 1, w, u, 4, w); self.n(u, pr, w, "polished_stone"); self.n(u, pr - 1, w, "aether_marble"); } } }
                // la chambre énergétique : murs d'alliage à circuits, sol d'alliage, la colonne de lumière, quatre cristaux
                for w in 0..=w1 { for u in u0..=u1 { let d = dist(u, w); if d > r0 - 0.5 { continue; } if d > r0 - 2.0 { self.bx(u, -21, w, u, bf - 1, w, "aether_alloy_circuit"); } else { self.air(u, -20, w, u, bf - 2, w); self.n(u, -21, w, "aether_alloy"); self.n(u, bf - 1, w, "aether_alloy_lattice"); } } }
                self.bx(0, -20, c, 0, bf - 1, c, "light_beam"); for (du, dw) in [(3, 0), (-3, 0), (0, 3), (0, -3)] { self.bx(du, -20, c + dw, du, -18, c + dw, "crystal_blue"); }
                // le bassin : paroi de marbre, fond sculpté de frises runiques, l'eau jusqu'à un bloc sous la promenade
                for w in 0..=w1 { for u in u0..=u1 { let d = dist(u, w); if d > r0 + 1.0 { continue; }
                    if d > r0 { self.bx(u, bf, w, u, pr - 1, w, "aether_marble"); self.n(u, pr, w, "aether_carved"); self.t(u, pr + 1, w, "balustrade_stone", if (w - c).abs() > u.abs() { 0 } else { 1 }); }
                    else { self.n(u, bf, w, if (u + w) % 3 == 0 { "aether_rune" } else { "aether_carved" }); self.bx(u, bf + 1, w, u, pr - 1, w, "water"); self.air(u, pr, w, u, pr + 1, w); } } }
                // le socle central à degrés qui sort de l'eau, couronné d'or, et la colonne d'Éther
                for w in c - 4..=c + 4 { for u in -4i32..=4 { let d = dist(u, w); if d <= 3.6 { self.bx(u, bf + 1, w, u, pr - 3, w, "aether_carved"); } if d <= 2.6 { self.bx(u, pr - 2, w, u, pr + 1, w, "aether_marble"); } if d <= 2.6 && d > 1.6 { self.n(u, pr + 2, w, "brass"); } } }
                self.bx(0, pr + 2, c, 0, 0, c, "light_beam");
                // la grande gemme, un losange de cristal d'Éther de onze blocs, pointe en bas sur la colonne de lumière
                let (g0, g1) = (1, 11); for v in g0..=g1 { let k = (v - g0).min(g1 - v); let rr = (k as f64 * 0.8).min(3.5); for du in -4i32..=4 { for dw in -4i32..=4 { if ((du * du + dw * dw) as f64).sqrt() <= rr + 0.3 { self.n(du, v, c + dw, if du.abs() + dw.abs() <= 1 { "crystal_white" } else { "crystal_blue" }); } } } }
                // deux arches d'or croisées, en arc brisé, posées sur la promenade ; leur clef tient la gemme
                let span = 13; let ogive = |x: i32| { let big = span as f64 * 1.6; let off = big - span as f64; ((big * big - (x as f64 + off).powi(2)).max(0.0)).sqrt() };
                let (spring, apex) = (-1, bf + 26); let hmax = ogive(0); let av = |x: i32| spring + (ogive(x.abs()) * (apex - spring) as f64 / hmax) as i32;
                for dir in 0..2 { for x in -span..=span { let v = av(x); let lo = if x.abs() == span { pr + 1 } else { v.min(av(x - 1)).min(av(x + 1)) }; for t in -1..=1 {
                        let (u, w) = if dir == 0 { (x, c + t) } else { (t, c + x) }; self.bx(u, lo, w, u, v, w, if t == 0 { "aether_marble" } else { "brass" }); } }
                    for side in [-span, span] { let (u, w) = if dir == 0 { (side, c) } else { (0, c + side) }; self.bx(u - 1, pr + 1, w - 1, u + 1, pr + 2, w + 1, "aether_carved"); for v in [pr + 4, pr + 5, pr + 6] { self.n(u, v, w, "banner_violet"); } } }
                self.bx(-1, g1 + 1, c - 1, 1, apex - 1, c + 1, "brass"); self.n(0, apex + 1, c, "brass"); self.n(0, apex + 2, c, "crystal_blue"); self.n(0, apex + 3, c, "crystal_blue_point_up_2");
                // la promenade : un dallage à cercles d'or et de marbre ; huit becs d'or d'où l'eau tombe dans le bassin
                for w in 0..=w1 { for u in u0..=u1 { let d = dist(u, w); if d <= r0 + 1.0 || d > r1 { continue; } self.n(u, pr, w, if (d * 2.0) as i32 % 5 == 0 { "aether_carved" } else if axis(u, w, 2) { "aether_rune" } else { "polished_stone" }); } }
                for k in 0..8 { let a = (k as f64 + 0.5) / 8.0 * std::f64::consts::TAU; let (u, w) = ((a.cos() * (r0 + 1.0)).round() as i32, c + (a.sin() * (r0 + 1.0)).round() as i32); self.n(u, pr + 1, w, "brass"); let (iu, iw) = ((a.cos() * r0).round() as i32, c + (a.sin() * r0).round() as i32); self.bx(iu, pr - 1, iw, iu, pr + 1, iw, "water"); }
                // l'arcade : le mur de la fosse, neuf blocs, percé d'arcs entre des pilastres, qui porte la couronne ; des bannières
                for w in 0..=w1 { for u in u0..=u1 { let d = dist(u, w); if d <= r1 || d > r1 + 1.0 { continue; } if axis(u, w, 3) { continue; }
                    let a = ((w - c) as f64).atan2(u as f64).rem_euclid(std::f64::consts::TAU); let k = (a / std::f64::consts::TAU * 36.0) as i32; let bay = (a / std::f64::consts::TAU * 36.0).fract();
                    self.bx(u, pr + 1, w, u, -1, w, if k % 3 == 0 && bay < 0.35 { "aether_carved" } else { "aether_marble" });
                    if k % 3 != 0 && (0.2..0.8).contains(&bay) { self.air(u, pr + 1, w, u, pr + 5, w); self.n(u, pr + 6, w, "aether_carved"); } if k % 6 == 3 && bay < 0.2 { for v in pr + 3..pr + 6 { self.n(u, v, w, "banner_violet"); } } } }
                // les escaliers des quatre axes, de la couronne à la promenade
                for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for k in 0..9 { let rad = r1 as i32 + 8 - k; let v = -1 - k - 1; let f = if du > 0 { 3u8 } else if du < 0 { 1 } else if dw > 0 { 2 } else { 0 };
                        for t in -3..=3 { let (u, w) = if du != 0 { (du * rad, c + t) } else { (t, c + dw * rad) }; self.air(u, v + 1, w, u, -1, w); self.bx(u, pr, w, u, v, w, "aether_marble"); self.t(u, v + 1, w, "aether_marble_stairs", f); } }
                    for side in [-4, 4] { for k in 0..10 { let rad = r1 as i32 + 9 - k; let (u, w) = if du != 0 { (du * rad, c + side) } else { (side, c + dw * rad) }; self.bx(u, pr, w, u, -1 - k + 1, w, "aether_marble"); self.n(u, -k + 1, w, "balustrade_stone"); } } }
                // la couronne, au niveau de la ville : un anneau de jardins, des arbres, des fleurs, des lanternes de cristal, la balustrade au bord de la fosse
                for w in 0..=w1 { for u in u0..=u1 { let d = dist(u, w); if d <= r1 + 1.0 || d > r2 { continue; } if axis(u, w, 3) { if d > r1 + 9.0 { self.n(u, -1, w, "aether_rune"); } continue; }
                    let edge = d <= r1 + 2.0 || d > r2 - 1.0; self.n(u, -1, w, if edge { "aether_carved" } else { "grass" });
                    if d <= r1 + 2.0 { self.t(u, 0, w, "balustrade_stone", if (w - c).abs() > u.abs() { 0 } else { 1 }); }
                    else if !edge { let h = self.h(1000 + u * 31 + w); if h < 0.05 { self.tree(u, w, 0); } else if h < 0.2 { self.n(u, 0, w, ["pink_flower", "gentian", "lupine", "edelweiss"][(h * 80.0) as usize % 4]); } } } }
                for k in 0..24 { let a = (k as f64 + 0.5) / 24.0 * std::f64::consts::TAU; let (u, w) = ((a.cos() * (r1 + 1.5)).round() as i32, c + (a.sin() * (r1 + 1.5)).round() as i32); if axis(u, w, 4) { continue; } self.n(u, 0, w, "aether_carved"); self.n(u, 1, w, "stone_pillar"); self.n(u, 2, w, "crystal_blue"); }
                // les entrées sur les quatre axes : des piliers à bannières, coiffés d'or et de cristal
                for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for side in [-4, 4] { let (u, w) = if du != 0 { (du * 25, c + side) } else { (side, c + dw * 25) }; self.bx(u, 0, w, u, 6, w, "aether_marble"); self.n(u, 7, w, "brass"); self.n(u, 8, w, "crystal_blue_point_up_2"); self.t(u, 4, w, "banner_violet", if du != 0 { if du > 0 { 1 } else { 3 } } else if dw > 0 { 0 } else { 2 }); } } }
            Arch::GrandeHalle => { self.st = 0; // toujours de marbre et d'or
                let (a, hc, ha) = (8, 14, 10); let wf = w1 - 5; let c = wf / 2 + 1; let (e0, e1) = (u0 + 1, u1 - 1);
                // l'arc brisé d'une voûte de demi-largeur `h` : la hauteur au-dessus de la naissance à la distance x de l'axe
                let ogive = |x: i32, h: i32| { let big = h as f64 * 1.6; let off = big - h as f64; ((big * big - (x as f64 + off).powi(2)).max(0.0)).sqrt() as i32 };
                // le socle, le dallage, les marches du portique
                self.bx(u0, 0, 0, u1, 0, w1, "aether_carved"); self.bx(e0, 0, 1, e1, 0, wf, "polished_stone");
                // les murs des bas-côtés, percés de fenêtres cintrées entre des pilastres ; le chevet
                for (u, f) in [(e0, 3u8), (e1, 1)] { self.bx(u, 1, 1, u, ha, wf, "aether_marble"); for w in (3..wf - 1).step_by(3) { for v in 3..ha - 2 { self.t(u, v, w, "window_arched", f); } } self.bx(u, ha, 1, u, ha, wf, "aether_carved"); }
                self.bx(e0, 1, 1, e1, ha, 1, "aether_marble");
                // les arcades de la nef : des colonnes, puis le mur haut percé de verrières (la claire-voie)
                for u in [-a, a] { for w in (3..wf - 1).step_by(4) { self.n(u, 1, w, "column_base"); self.bx(u, 2, w, u, hc - 1, w, "column_shaft"); self.n(u, hc, w, "column_capital"); }
                    self.bx(u, hc + 1, 1, u, hc + 5, wf, "aether_marble"); for w in (3..wf - 1).step_by(2) { self.bx(u, hc + 2, w, u, hc + 4, w, "aether_glass"); } self.bx(u, hc + 1, 1, u, hc + 1, wf, "aether_carved"); }
                // la voûte de la nef, en arc brisé : nervures d'or tous les quatre blocs, verre d'Éther entre elles
                let vn = |u: i32| hc + 6 + ogive(u.abs(), a + 1);
                for u in -(a + 1)..=a + 1 { let v = vn(u); let lo = v.min(vn(u - 1)).min(vn(u + 1)).min(v); let lo = if u.abs() == a + 1 { hc + 5 } else { lo };
                    for w in 1..=wf { self.bx(u, lo, w, u, v, w, if w % 4 == 1 { "brass" } else { "aether_glass" }); } }
                // les toits des bas-côtés : des pentes de verre et d'or du mur (ha) à la claire-voie
                let span = (e1 - a - 1).max(1); let va = |u: i32| ha + ((e1 - u.abs()) * (hc + 1 - ha) / span).clamp(0, hc + 1 - ha);
                for u in e0..=e1 { if u.abs() <= a { continue; } let v = va(u); let lo = v.min(va(u - 1)).min(va(u + 1)); for w in 1..=wf { self.bx(u, lo, w, u, v, w, if w % 4 == 1 { "brass" } else { "aether_glass" }); } }
                // le transept : une seconde voûte en travers, aussi haute, et ses pignons de marbre percés d'une rose de cristal
                let vt = |w: i32| hc + 6 + ogive((w - c).abs(), a + 1);
                for w in c - a - 1..=c + a + 1 { let v = vt(w); let lo = v.min(vt(w - 1)).min(vt(w + 1)); let lo = if (w - c).abs() == a + 1 { hc + 5 } else { lo }; for u in e0..=e1 { if u.abs() <= a { continue; } self.bx(u, lo, w, u, v, w, if u % 4 == 0 { "brass" } else { "aether_glass" }); } }
                for u in [e0, e1] { for w in c - a - 1..=c + a + 1 { self.bx(u, ha, w, u, vt(w), w, "aether_marble"); } self.bx(u, ha + 1, c - a, u, hc + 5, c + a, "aether_marble"); for dw in -3i32..=3 { for dv in -3i32..=3 { let d = ((dw * dw + dv * dv) as f64).sqrt(); if d <= 3.3 { self.n(u, hc + 6 + dv, c + dw, if d > 2.3 || dw == 0 || dv == 0 { "crystal_blue" } else { "aether_glass" }); } } } }
                for w in c - a..=c + a { for u in [e0, e1] { self.n(u, ha - 1, w, "aether_marble"); } }
                // la croisée : un tambour vitré, une coupole d'or en ogive, son anneau
                let top = hc + 6 + ogive(0, a + 1); self.body(-6, c - 6, 6, c + 6, top - 2, top + 3, true); self.dome(0, c, top + 4, 6, "brass");
                // la façade : le pignon de la nef qui suit la voûte, la rose, le grand portail ; le portique à colonnes et son fronton
                for u in -(a + 1)..=a + 1 { self.bx(u, ha + 1, wf, u, vn(u), wf, "aether_marble"); } self.bx(e0, 1, wf, e1, ha, wf, "aether_marble");
                for du in -4i32..=4 { for dv in -4i32..=4 { let d = ((du * du + dv * dv) as f64).sqrt(); if d <= 4.4 { self.n(du, hc + 6 + dv, wf, if d > 3.4 || du == 0 || dv == 0 || du == dv || du == -dv { "crystal_blue" } else { "aether_glass" }); } } }
                self.air(-2, 1, wf, 2, 8, wf); for k in -2..=2 { self.t(k, 9, wf, "stone_arch", 0); }
                self.bx(-15, 0, wf + 1, 15, 0, w1, "aether_marble"); for k in 0..3 { self.t_row(-15, 15, 0, w1 - k, k); }
                let mut u = -15; while u <= 15 { self.n(u, 1, w1 - 2, "column_base"); self.bx(u, 2, w1 - 2, u, hc - 1, w1 - 2, "column_shaft"); self.n(u, hc, w1 - 2, "column_capital"); u += 3; }
                self.bx(-16, hc + 1, wf + 1, 16, hc + 1, w1 - 1, "lintel"); self.bx(-16, hc + 2, wf + 1, 16, hc + 2, w1 - 1, "brass");
                for k in 0..8 { let (l, r) = (-16 + 2 * k, 16 - 2 * k); if l > r { break; } self.bx(l, hc + 3 + k, wf + 1, r, hc + 3 + k, w1 - 1, "aether_marble"); for w in wf + 1..w1 { self.t(l, hc + 3 + k, w, "aether_marble_stairs", 1); self.t(r, hc + 3 + k, w, "aether_marble_stairs", 3); } }
                self.n(0, hc + 4, w1, "aether_carved"); self.n(0, hc + 5, w1, "crystal_blue"); self.n(0, hc + 11, w1 - 2, "crystal_blue_point_up_2");
                // deux tours de façade, coiffées de coupoles, et les bannières
                for u in [e0 + 3, e1 - 3] { self.tower(u, wf - 3, 1, 3, hc + 14); for v in [hc - 2, hc - 1, hc] { self.t(u, v, wf + 1, "banner_violet", 0); } }
                // dedans : les étals sous leurs auvents le long des bas-côtés, une fontaine de cristal sous la coupole
                let mut w = 4; let mut k = 0; while w < wf - 3 { for u in [e0 + 3, e1 - 3] { self.n(u, 1, w, "barrel"); self.n(u + if u < 0 { 1 } else { -1 }, 1, w, "crate"); self.t(u, 2, w, if k % 2 == 0 { "awning_blue" } else { "awning_red" }, 0); } w += 4; k += 1; }
                self.bx(-2, 1, c - 2, 2, 1, c + 2, "aether_carved"); self.bx(-1, 1, c - 1, 1, 1, c + 1, "water"); self.n(0, 1, c, "aether_carved"); self.n(0, 2, c, "crystal_blue"); self.n(0, 3, c, "crystal_blue_point_up_2"); }
            Arch::Serre { kind: 0 } => { self.bx(u0, 0, 0, u1, 0, w1, "aether_carved"); let hw = ht / 2; // la serre : une nef de verre en berceau, des pignons vitrés
                for u in [u0, u1] { for w in (0..=w1).step_by(4) { self.bx(u, 1, w, u, hw, w, "aether_marble"); } } for w in [0, w1] { for u in (u0..=u1).step_by(4) { self.bx(u, 1, w, u, hw, w, "aether_marble"); } }
                for v in 1..=hw { for u in u0..=u1 { for w in [0, w1] { if (u - u0) % 4 != 0 { self.n(u, v, w, "aether_glass"); } } } for w in 1..w1 { for u in [u0, u1] { if w % 4 != 0 { self.n(u, v, w, "aether_glass"); } } } }
                let half = wd / 2; let vk = |k: i32| (hw + 1 + ((half * half - k * k) as f64).sqrt() as i32 * (ht - hw - 2) / half.max(1)).min(ht);
                for k in 0..=half { let v = vk(k); let lo = if k == half { hw + 1 } else { vk(k + 1).min(v) }; for w in 0..=w1 { for u in [-k, k] { self.bx(u, lo, w, u, v, w, if w % 5 == 0 { "brass" } else { "aether_glass" }); } } }
                for w in [0, w1] { for u in -half..=half { let v = vk(u.abs()); self.bx(u, hw + 1, w, u, v, w, if u % 3 == 0 { "brass" } else { "aether_glass" }); } }
                self.door(0, w1, 0, 3, 4); self.bx(u0 + 1, 0, 1, u1 - 1, 0, w1 - 1, "grass");
                for w in (3..w1 - 2).step_by(4) { for u in [u0 + 3, u1 - 3] { self.tree(u, w, 1); } } self.bx(-1, 0, 2, 1, 0, w1 - 3, "water"); }
            Arch::Serre { kind: 1 } => { // le jardin botanique : une grande coupole de verre sur un tambour, deux ailes basses en berceau, un bassin
                self.bx(u0, 0, 0, u1, 0, w1, "aether_carved"); self.bx(u0 + 1, 0, 1, u1 - 1, 0, w1 - 1, "grass"); let c = w1 / 2; let r = (d / 2 - 2).min(wd / 3); let (a, hw) = ((d / 4).max(3), 5);
                for du in -r..=r { for dw in -r..=r { let dd = ((du * du + dw * dw) as f64).sqrt(); if dd > r as f64 - 0.7 && dd <= r as f64 + 0.3 { self.bx(du, 1, c + dw, du, hw + 2, c + dw, if (du + dw).rem_euclid(3) == 0 { "aether_marble" } else { "aether_glass" }); } } }
                self.dome(0, c, hw + 3, r, "aether_glass"); self.ring(0, c, hw + 3, r as f64 + 0.5, true);
                let vk = |k: i32| hw + 1 + ((a * a - k * k).max(0) as f64).sqrt() as i32;
                for side in [-1, 1] { let (ua, ub) = (r - 1, wd / 2 - 1);
                    for u in ua..=ub { let uu = u * side; for w in [c - a, c + a] { self.bx(uu, 1, w, uu, hw, w, if u % 3 == 0 { "aether_marble" } else { "aether_glass" }); }
                        for k in 0..=a { let v = vk(k); let lo = if k == a { hw + 1 } else { vk(k + 1).min(v) }; for w in [c - k, c + k] { self.bx(uu, lo, w, uu, v, w, if u % 4 == 0 { "brass" } else { "aether_glass" }); } } }
                    for k in -a..=a { self.bx(ub * side, 1, c + k, ub * side, vk(k.abs()), c + k, if k % 2 == 0 { "aether_marble" } else { "aether_glass" }); }
                    for u in (ua + 2..ub - 1).step_by(4) { self.tree(u * side, c, 1); } }
                self.bx(-2, 0, c - 2, 2, 0, c + 2, "water"); self.n(0, 0, c, "aether_carved"); self.n(0, 1, c, "crystal_blue"); self.n(0, 2, c, "crystal_blue_point_up_2"); self.tree(-r + 3, c, 1); self.tree(r - 3, c, 1);
                self.air(-1, 1, c + r, 1, 4, c + r); self.bx(-1, 0, c + r + 1, 1, 0, w1, "aether_marble"); }
            Arch::Serre { .. } => { // la ferme suspendue : trois terrasses de champs décalées sur des arcades, des rigoles d'eau, un silo, une ferme
                self.bx(u0, 0, 0, u1, 0, w1, "aether_carved");
                let terr = [(u0, 0, u1, w1, 1), (u0, 0, u0 + wd * 3 / 5, w1 * 3 / 5, 6), (u1 - wd * 2 / 5, 0, u1, w1 * 2 / 5, 11)];
                for (k, &(a0, b0, a1, b1, top)) in terr.iter().enumerate() {
                    if k > 0 { self.bx(a0, 1, b0, a1, top - 1, b1, "aether_marble"); for u in (a0 + 2..a1 - 1).step_by(4) { self.air(u, 1, b1, u + 1, top - 3, b1); self.t(u, top - 2, b1, "stone_arch", 0); self.t(u + 1, top - 2, b1, "stone_arch", 0); } }
                    for (i, w) in (b0 + 1..b1).enumerate() { self.bx(a0 + 1, top - 1, w, a1 - 1, top - 1, w, if i % 3 == 2 { "water" } else { "farmland" }); if i % 3 != 2 { for u in a0 + 1..a1 { self.n(u, top, w, if (u + k as i32) % 7 == 0 { "hay_bale" } else { "wheat_3" }); } } }
                    for u in a0..=a1 { self.t(u, top, b1, "balustrade_stone", 0); } }
                // l'eau descend de terrasse en terrasse
                let (tx, tw) = (u1 - wd * 2 / 5 + 1, w1 * 2 / 5 + 1); self.bx(tx, 1, tw, tx, 10, tw, "water");
                // le silo : une tour ronde de marbre coiffée d'une coupole ; la ferme : un petit corps à toit en croupe
                let (su, sw) = (u0 + 3, w1 - 3); for du in -2i32..=2 { for dw in -2i32..=2 { if du * du + dw * dw <= 5 { self.bx(su + du, 1, sw + dw, su + du, 12, sw + dw, if (du + dw).rem_euclid(2) == 0 { "aether_marble" } else { "aether_carved" }); } } } self.dome(su, sw, 13, 2, "brass");
                self.body(u1 - 7, w1 - 7, u1 - 1, w1 - 1, 1, 6, false); self.roof_of(u1 - 7, w1 - 7, u1 - 1, w1 - 1, 7, "aether_blue"); self.n(u1 - 4, 1, w1 - 7, "hay_bale"); self.t(u1 - 2, 1, w1 - 8, "cart", 1); }
            Arch::Rotonde { water, ring, beam } => { let c = w1 / 2; let r = (wd / 2 - 2).max(3);
                self.bx(u0, 0, 0, u1, 0, w1, "aether_carved"); if water { self.bx(-(r - 3), 0, c - (r - 3), r - 3, 0, c + (r - 3), "water"); self.bx(-(r - 3), -1, c - (r - 3), r - 3, -1, c + (r - 3), "aether_marble"); }
                let hc = (ht / 2).max(6); let n = (r * 2).max(8);
                for k in 0..n { let a = k as f64 / n as f64 * std::f64::consts::TAU; let (u, w) = ((a.cos() * r as f64).round() as i32, c + (a.sin() * r as f64).round() as i32); self.n(u, 1, w, "column_base"); self.bx(u, 2, w, u, hc - 1, w, "column_shaft"); self.n(u, hc, w, "column_capital"); if k % 3 == 0 { self.n(u, 2, w, "vine"); } }
                self.ring_of(0, c, hc + 1, r as f64, false, "brass");
                if ring { let rr = (r - 1) as f64; let cv = hc + 1 + r - 1; let n = (rr * 16.0) as i32; let pt = |k: i32| { let a = k as f64 / n as f64 * std::f64::consts::TAU; ((a.cos() * rr).round() as i32, cv + (a.sin() * rr).round() as i32) };
                    let mut prev = pt(0); for k in 1..=n { let p = pt(k); if p.0 != prev.0 && p.1 != prev.1 { self.n(p.0, prev.1, c, "brass"); } self.n(p.0, p.1, c, "brass"); prev = p; }
                    // l'axe : une colonne de cristal du sol au cœur de l'anneau, qui le porte
                    self.bx(0, 1, c, 0, cv - r + 1, c, "column_shaft"); self.bx(0, cv - r + 2, c, 0, cv + r - 2, c, "crystal_blue"); self.n(0, cv, c, "crystal_white"); }
                else { let r2 = r.min(ht - hc - 4).max(3); for du in -r - 1..=r + 1 { for dw in -r - 1..=r + 1 { let d = ((du * du + dw * dw) as f64).sqrt(); if d > r2 as f64 - 0.8 && d <= r as f64 + 0.6 { self.n(du, hc + 1, c + dw, "brass"); } } } self.dome(0, c, hc + 1, r2, "brass"); }
                if beam { self.bx(0, 1, c, 0, hc - 1, c, "light_beam"); self.n(0, 0, c, "crystal_blue"); for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { self.n(du, 1, c + dw, "crystal_blue_point_up_1"); } }
                if !water { for (u, w) in [(u0 + 1, 1), (u1 - 1, 1), (u0 + 1, w1 - 1), (u1 - 1, w1 - 1)] { self.spire(u, w, 1, 6); } } }
            Arch::Tour { wide, beam } => { let r = if wide { wd / 2 - 2 } else { wd / 2 - 1 }; let c = w1 / 2; let h = ht - if wide { 4 } else { 6 };
                self.body(-r, c - r, r, c + r, 0, h, false); self.door(0, c + r, 0, 3, 4);
                if wide { for u in (-r..=r).step_by(2) { for w in [c - r, c + r] { self.n(u, h + 1, w, "aether_marble"); } } for w in (c - r..=c + r).step_by(2) { for u in [-r, r] { self.n(u, h + 1, w, "aether_marble"); } } for (u, w) in [(-r, c - r), (r, c - r), (-r, c + r), (r, c + r)] { self.spire(u, w, h + 1, 5); } }
                else { self.bx(-r + 1, h - 4, c - r + 1, r - 1, h - 1, c + r - 1, "aether_glass"); self.dome(0, c, h + 1, (r - 1).max(2), "brass"); for v in [h - 8, h - 7] { self.t(0, v, c + r + 1, "banner_blue", 0); } }
                if beam { self.air(-r + 1, 1, c - r + 1, r - 1, h - 1, c + r - 1); self.bx(0, 1, c, 0, h - 1, c, "light_beam"); for (du, dw) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { self.bx(du, 1, c + dw, du, h - 1, c + dw, "light_beam"); } } }
            Arch::Theatre => { let c = 0; let r = (wd / 2 - 1) as f64;
                for k in 0..8 { let rk = r - k as f64 * 1.6; if rk < 5.0 { break; } for a in 0..96 { let t = a as f64 / 96.0 * std::f64::consts::PI; let (u, w) = ((t.cos() * rk).round() as i32, c + (t.sin() * rk).round() as i32); self.bx(u, 0, w, u, 8 - k, w, "aether_marble"); self.t(u, 9 - k, w, "aether_marble_stairs", 2); } }
                self.bx(-8, 0, w1 - 6, 8, 2, w1, "aether_carved"); self.colonnade(-8, 8, w1, 3, 10, 2); for u in [-9, 9] { self.spire(u, w1, 3, 14); self.t(u, 9, w1 - 1, "banner_blue", 2); }
                for k in 0..48 { let t = k as f64 / 48.0 * std::f64::consts::PI; let (u, w) = ((t.cos() * (r + 0.5)) as i32, c + (t.sin() * (r + 0.5)) as i32); self.bx(u, 0, w, u, 12, w, "aether_marble"); if k % 4 == 0 { self.t(u, 13, w, "balustrade_stone", 0); } } }
            Arch::Place => { self.bx(u0, 0, 0, u1, 0, w1, "polished_stone"); let c = w1 / 2;
                for u in (u0..=u1).step_by(4) { self.bx(u, 0, 0, u, 0, w1, "aether_carved"); } for w in (0..=w1).step_by(4) { self.bx(u0, 0, w, u1, 0, w, "aether_carved"); }
                self.bx(-6, 0, c - 6, 6, 1, c + 6, "aether_marble"); self.bx(-5, 1, c - 5, 5, 1, c + 5, "water"); self.bx(-1, 1, c - 1, 1, 6, c + 1, "aether_marble"); self.n(0, 7, c, "crystal_blue"); self.n(0, 8, c, "crystal_blue_point_up_2");
                for (u, w) in [(u0 + 2, 2), (u1 - 2, 2), (u0 + 2, w1 - 2), (u1 - 2, w1 - 2)] { self.spire(u, w, 1, ht - 1); self.tree(u + if u < 0 { 4 } else { -4 }, w, 1); }
                for u in (u0 + 10..=u1 - 10).step_by(8) { for w in [2, w1 - 2] { self.n(u, 1, w, "statue_base"); self.n(u, 2, w, "statue_top"); } } }
            Arch::Cloitre => { self.body(u0 + 1, 0, u1 - 1, w1 - 1, 0, ht - 6, false); let (cu, cw) = (0, w1 / 2); let (ru, rw) = (wd / 2 - 5, d / 2 - 5);
                self.air(cu - ru, 1, cw - rw, cu + ru, ht, cw + rw); self.bx(cu - ru, 0, cw - rw, cu + ru, 0, cw + rw, "grass"); self.tree(0, cw, 1); self.bx(-1, 0, cw + 3, 1, 0, cw + 5, "water");
                self.colonnade(cu - ru, cu + ru, cw - rw, 1, 6, 2); self.colonnade(cu - ru, cu + ru, cw + rw, 1, 6, 2); self.door(0, w1 - 1, 0, 3, 4); self.spire(u0 + 1, 0, ht - 5, 8); self.dome(0, 2, ht - 5, 2, "brass"); }
            Arch::Portail => { let c = w1 / 2; for k in 0..4 { self.bx(u0 + 4 + k, k, 4 + k, u1 - 4 - k, k, w1 - 4 - k, "aether_carved"); } for k in 0..4 { for u in -6..=6 { self.t(u, 3 - k, w1 - 6 + k, "aether_marble_stairs", 2); } }
                let (rr, v0) = (11.0, 4); for a in 0..=80 { let t = a as f64 / 80.0 * std::f64::consts::PI; let (u, v) = ((t.cos() * rr).round() as i32, v0 + (t.sin() * (rr + 5.0)).round() as i32); for dw in -1..=1 { self.n(u, v, c + dw, if dw == 0 && a % 5 == 0 { "crystal_blue" } else if dw == 0 { "brass" } else { "aether_marble" }); } }
                for v in v0..v0 + 16 { for u in -10..=10 { if (u as f64 / 10.6).powi(2) + ((v - v0) as f64 / 15.6).powi(2) < 1.0 { self.n(u, v, c, "light_beam"); } } }
                for (u, w) in [(u0 + 4, 4), (u1 - 4, 4), (u0 + 4, w1 - 4), (u1 - 4, w1 - 4)] { self.tower(u, w, 0, 2, 14); self.spire(u, w, 18, ht - 18); } for u in [-14, 14] { self.colonnade(u, u, c, 2, 14, 1); } }
            Arch::Porte => { let r = 5; for u in [u0 + r, u1 - r] { self.tower(u, w1 / 2, 0, r, ht - 8); for v in [ht / 2, ht / 2 + 1] { self.t(u, v, w1 / 2 + r + 1, "banner_blue", 0); } }
                let span = u1 - r - (u0 + r) - 2 * r - 1; let _ = span; for u in u0 + 2 * r + 1..u1 - 2 * r { let x = u as f64 / (u1 - 2 * r) as f64; let v = 12 + ((1.0 - x * x) * 5.0) as i32; self.bx(u, v, w1 / 2 - 2, u, ht - 10, w1 / 2 + 2, "aether_marble"); self.n(u, ht - 9, w1 / 2, "brass"); }
                self.bx(u0 + 2 * r + 1, ht - 9, w1 / 2 - 3, u1 - 2 * r - 1, ht - 9, w1 / 2 + 3, "brass"); }
            Arch::Jardin => { // des plateaux arrondis de tailles et de hauteurs différentes, décalés les uns sur les autres, portés par
                // des colonnes et un pilier ; des glycines qui retombent de leurs bords, des cascades, des arbres, un pavillon au plus haut
                let np = if wd >= 50 { 6 } else if wd >= 30 { 5 } else { 4 };
                let mut plats: Vec<(f64, f64, f64, f64, i32)> = (0..np).map(|k| { let k = k as i32;
                    let rx = wd as f64 * (0.2 + 0.13 * self.h(500 + k)); let rz = d as f64 * (0.22 + 0.13 * self.h(510 + k));
                    let cu = u0 as f64 + rx + 1.0 + (wd as f64 - 2.0 * rx - 2.0).max(0.0) * self.h(520 + k); let cw = rz + 1.0 + (d as f64 - 2.0 * rz - 2.0).max(0.0) * self.h(530 + k);
                    let top = (ht as f64 * 0.2) as i32 + k * ((ht as f64 * 0.6 / np as f64) as i32).max(5); (cu, cw, rx, rz, top) }).collect();
                plats.sort_by_key(|p| p.4);
                for (k, &(cu, cw, rx, rz, top)) in plats.iter().enumerate() { let k = k as i32;
                    let e = |u: i32, w: i32| ((u as f64 - cu) / rx).powi(2) + ((w as f64 - cw) / rz).powi(2);
                    for w in 0..=w1 { for u in u0..=u1 { let q = e(u, w); if q > 1.0 { continue; }
                        let rim = e(u + 1, w) > 1.0 || e(u - 1, w) > 1.0 || e(u, w + 1) > 1.0 || e(u, w - 1) > 1.0;
                        self.bx(u, top - 1, w, u, top - 1, w, "aether_marble"); self.n(u, top, w, if rim { "aether_carved" } else { "grass" });
                        if rim { let f = if e(u, w + 1) > 1.0 || e(u, w - 1) > 1.0 { 0u8 } else { 1 }; self.t(u, top + 1, w, "balustrade_stone", f);
                            let hh = self.h(600 + u * 13 + w * 7 + k); if hh < 0.35 { let n = 2 + (hh * 12.0) as i32; self.bx(u, top - 1 - n, w, u, top - 2, w, "wisteria_leaves"); }
                            if hh > 0.86 { self.n(u, 0, w, "column_base"); self.bx(u, 1, w, u, top - 3, w, "column_shaft"); self.n(u, top - 2, w, "column_capital"); } }
                        else { let hh = self.h(700 + u * 11 + w * 5 + k); if hh < 0.1 { self.n(u, top + 1, w, ["pink_flower", "gentian", "lupine", "edelweiss"][(hh * 40.0) as usize % 4]); } } } }
                    // le pilier qui porte le plateau, et des arbres dessus
                    let (pu, pw) = (cu.round() as i32, cw.round() as i32); self.bx(pu - 1, 0, pw - 1, pu + 1, top - 2, pw + 1, "aether_marble"); self.bx(pu - 1, top - 3, pw - 1, pu + 1, top - 3, pw + 1, "aether_carved");
                    for t in 0..(rx.min(rz) / 3.0) as i32 { let (tu, tw) = (pu + ((self.h(800 + t + k * 9) - 0.5) * rx) as i32, pw + ((self.h(810 + t + k * 9) - 0.5) * rz) as i32); let covered = plats.iter().any(|p| p.4 > top && ((tu as f64 - p.0) / p.2).powi(2) + ((tw as f64 - p.1) / p.3).powi(2) <= 1.3); if e(tu, tw) < 0.5 && !covered { self.tree(tu, tw, top + 1); } }
                    // une cascade d'Éther qui tombe du bord vers le sol
                    if k > 0 { let a = self.h(900 + k) * std::f64::consts::TAU; let (fu, fw) = ((cu + a.cos() * (rx + 0.6)).round() as i32, (cw + a.sin() * (rz + 0.6)).round() as i32);
                        if e(fu, fw) > 1.0 && fu >= u0 && fu <= u1 && fw >= 0 && fw <= w1 { let (iu, iw) = ((cu + a.cos() * (rx - 0.8)).round() as i32, (cw + a.sin() * (rz - 0.8)).round() as i32); self.n(iu, top, iw, "water"); self.bx(fu, 1, fw, fu, top, fw, "water"); self.n(fu, 0, fw, "water"); } } }
                // au plus haut, un pavillon : une couronne de colonnes sous une coupole
                let &(cu, cw, rx, rz, top) = plats.last().unwrap(); let r = ((rx.min(rz) / 2.0) as i32).clamp(2, 4); let (pu, pw) = (cu.round() as i32, cw.round() as i32);
                for k in 0..10 { let a = k as f64 / 10.0 * std::f64::consts::TAU; let (u, w) = (pu + (a.cos() * r as f64).round() as i32, pw + (a.sin() * r as f64).round() as i32); self.bx(u, top + 1, w, u, top + 5, w, "column_shaft"); }
                self.ring_of(pu, pw, top + 6, r as f64, false, "brass"); self.dome(pu, pw, top + 6, r, "brass"); }
            Arch::Statue { pose, scale } => { let c = w1 / 2; let p = 3 * scale; // le socle à degrés, puis le dieu
                self.bx(-p - 1, 0, c - p - 1, p + 1, 0, c + p + 1, "aether_carved"); self.bx(-p, 1, c - p, p, 2 * scale + 1, c + p, "aether_marble"); self.bx(-p - 1, 2 * scale + 2, c - p - 1, p + 1, 2 * scale + 2, c + p + 1, "brass_slab");
                for u in [-p, p] { for w in [c - p, c + p] { self.n(u, 2 * scale + 3, w, "brass_peak"); } }
                self.statue(0, c, 2 * scale + 3, scale, pose); }
            Arch::Fontaine { statue } => { let c = w1 / 2; let r = wd / 2 - 1;
                // le bassin : octogonal pour la fontaine à vasques, rond pour celle des dieux ; une margelle sculptée, l'eau
                let inside = |du: i32, dw: i32, rr: i32| if statue { du * du + dw * dw <= rr * rr } else { du.abs() <= rr && dw.abs() <= rr && du.abs() + dw.abs() <= rr * 3 / 2 };
                for du in -r - 1..=r + 1 { for dw in -r - 1..=r + 1 { if !inside(du, dw, r + 1) { continue; } let edge = !inside(du, dw, r);
                    if edge { self.bx(du, 0, c + dw, du, 1, c + dw, "aether_carved"); self.n(du, 2, c + dw, "brass_slab"); } else { self.n(du, -1, c + dw, "aether_marble"); self.n(du, 0, c + dw, "water"); } } }
                if statue { // l'îlot, le dieu, quatre jets d'eau sortis de becs d'or
                    self.bx(-2, 0, c - 2, 2, 2, c + 2, "aether_carved"); self.bx(-3, 0, c - 1, 3, 1, c + 1, "aether_marble"); self.bx(-1, 0, c - 3, 1, 1, c + 3, "aether_marble");
                    self.statue(0, c, 3, 1, (self.h(5) * 4.0) as u8 % 4);
                    for (du, dw) in [(r - 3, 0), (-(r - 3), 0), (0, r - 3), (0, -(r - 3))] { self.n(du, 0, c + dw, "aether_carved"); self.n(du, 1, c + dw, "brass"); self.bx(du, 2, c + dw, du, 5, c + dw, "water"); } } // un jet d'eau (rien ne flotte dessus)
                else { // la colonne et trois vasques d'or étagées ; l'eau retombe de chacune par quatre filets
                    self.n(0, 0, c, "aether_carved"); self.n(0, 1, c, "column_base"); self.bx(0, 2, c, 0, ht - 4, c, "column_shaft");
                    for (rb, hv) in [(3, ht * 2 / 5), (2, ht * 3 / 5), (1, ht * 4 / 5)] { for du in -rb..=rb { for dw in -rb..=rb { let dd = du * du + dw * dw; if dd > rb * rb + 1 { continue; } self.n(du, hv - 1, c + dw, "brass"); if dd < rb * rb && (du, dw) != (0, 0) { self.n(du, hv, c + dw, "water"); } } }
                        self.ring_of(0, c, hv, rb as f64 + 0.4, false, "brass_slab"); for (du, dw) in [(rb + 1, 0), (-rb - 1, 0), (0, rb + 1), (0, -rb - 1)] { self.bx(du, 1, c + dw, du, hv, c + dw, "water"); } }
                    self.n(0, ht - 3, c, "brass"); self.n(0, ht - 2, c, "crystal_blue"); self.n(0, ht - 1, c, "crystal_blue_point_up_2"); } }
            Arch::Bassin => { // la margelle, l'eau (deux blocs de fond), un escalier qui y descend, les colonnes, la statue
                self.bx(u0, 0, 0, u1, 0, w1, "aether_carved"); self.bx(u0 + 1, -1, 1, u1 - 1, 0, w1 - 1, "water"); self.bx(u0 + 1, -2, 1, u1 - 1, -2, w1 - 1, "aether_marble");
                for u in u0..=u1 { self.n(u, 1, 0, "aether_marble_slab"); self.n(u, 1, w1, "aether_marble_slab"); } for w in 1..w1 { self.n(u0, 1, w, "aether_marble_slab"); self.n(u1, 1, w, "aether_marble_slab"); }
                for u in -1..=1 { self.air(u, 1, w1, u, 1, w1); self.t(u, 0, w1 - 1, "aether_marble_stairs", 0); }
                for (u, w) in [(u0, 0), (u1, 0), (u0, w1), (u1, w1)] { self.n(u, 1, w, "column_base"); self.bx(u, 2, w, u, ht - 3, w, "column_shaft"); self.n(u, ht - 2, w, "column_capital"); self.n(u, ht - 1, w, "brass"); self.n(u, ht, w, "crystal_blue_point_up_1"); }
                self.n(0, 1, 0, "statue_base"); self.n(0, 2, 0, "statue_top"); if wd >= 19 { for u in [u0 + 4, u1 - 4] { self.n(u, 1, 0, "funeral_urn"); } self.bx(-1, 1, w1 / 2, 1, 1, w1 / 2, "aether_carved"); self.n(0, 2, w1 / 2, "crystal_blue"); self.n(0, 3, w1 / 2, "crystal_blue_point_up_2"); }
                for k in 0..4 { let (u, w) = (u0 + 2 + (self.h(40 + k) * (wd - 4) as f64) as i32, 2 + (self.h(50 + k) * (d - 4) as f64) as i32); self.n(u, 1, w, "lily_pad"); } }
            Arch::Obelisque => { let c = w1 / 2;
                if wd >= 5 { self.bx(-2, 0, c - 2, 2, 0, c + 2, "aether_carved"); self.bx(-1, 1, c - 1, 1, 2, c + 1, "aether_marble"); for (u, w, f) in [(0, c + 2, 2u8), (0, c - 2, 0), (2, c, 3), (-2, c, 1)] { self.t(u, 1, w, "aether_marble_stairs", f); }
                    self.bx(0, 3, c, 0, ht - 4, c, if self.h(16) < 0.5 { "aether_alloy_chevron" } else { "aether_marble" }); self.n(0, 3, c, "aether_carved"); self.n(0, ht - 3, c, "brass"); self.n(0, ht - 2, c, "crystal_blue"); self.n(0, ht - 1, c, "crystal_blue_point_up_2");
                    for (k, (du, dw)) in [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)].iter().enumerate() { self.n(*du, ht - 7, c + dw, if k % 2 == 0 { "crystal_blue" } else { "brass_slab" }); } }
                else { self.n(0, 0, c, "aether_carved"); self.n(0, 1, c, "column_base"); self.bx(0, 2, c, 0, ht - 3, c, "column_shaft"); self.n(0, ht - 2, c, "column_capital"); self.n(0, ht - 1, c, "brass"); self.n(0, ht, c, "crystal_blue_point_up_1"); } }
            Arch::Palais => { // un grand corps à terrasses, une cour d'honneur, quatre tours d'angle, le donjon central et sa flèche de cristal
                let mid = (14 + w1 - 30) / 2;
                self.body(u0 + 2, 0, u1 - 2, w1 - 12, 0, 15, false); self.body(u0 + 12, 6, u1 - 12, w1 - 22, 15, 25, false); self.body(-12, 14, 12, w1 - 30, 25, 34, false);
                self.colonnade(-14, 14, w1 - 10, 1, 12, 2); self.door(0, w1 - 12, 0, 7, 9); self.steps(-16, 16, w1 - 11, 5);
                // la tour centrale : un fût de verre d'Éther serti de marbre, un second étage, une coupole d'or, la couronne de
                // cristal au plafond du monde ; autour, des anneaux d'or qui flottent sans appui, sertis de cristaux, et quatre
                // colonnes de lumière
                self.body(-9, mid - 9, 9, mid + 9, 34, 48, true); self.body(-6, mid - 6, 6, mid + 6, 48, 52, false); for (a, b) in [(-6, mid - 6), (6, mid + 6)] { self.bx(-6, 49, b, 6, 51, b, "aether_alloy_circuit"); self.bx(a, 49, mid - 6, a, 51, mid + 6, "aether_alloy_circuit"); } self.dome(0, mid, 53, 5, "brass");
                for (r, v, from) in [(15.5, 40, 9), (12.5, 47, 9), (9.5, 52, 6)] { for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for t in from..=r as i32 { self.n(du * t, v, mid + dw * t, "brass_slab"); } } self.ring(0, mid, v, r, true); }
                for (u, w) in [(-11, mid - 11), (11, mid - 11), (-11, mid + 11), (11, mid + 11)] { self.bx(u, 35, w, u, 46, w, "light_beam"); self.n(u, 34, w, "crystal_blue"); self.n(u, 47, w, "crystal_blue_point_up_2"); }
                for (u, w, h) in [(u0 + 6, 4, 44), (u1 - 6, 4, 44), (u0 + 6, w1 - 16, 38), (u1 - 6, w1 - 16, 38)] { self.tower(u, w, 0, 5, h); for v in [h / 2, h / 2 + 1, h / 2 + 2] { self.t(u, v, w + 6, "banner_blue", 0); }
                    for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for t in 5..=7 { self.n(u + du * t, h - 3, w + dw * t, "brass_slab"); } }
                    self.ring(u, w, h - 3, 7.5, true); }
                for (u, w) in [(u0 + 12, 6), (u1 - 12, 6), (u0 + 12, w1 - 22), (u1 - 12, w1 - 22)] { self.spire(u, w, 26, 14); } for (u, w) in [(-12, 14), (12, 14), (-12, w1 - 30), (12, w1 - 30)] { self.spire(u, w, 35, 16); }
                for u in [-24, -12, 12, 24] { self.t(u, 14, w1 - 11, "banner_blue", 0); self.t(u, 15, w1 - 11, "banner_blue", 0); }
                self.palais_interieur(w1); for u in [-6, 6] { for w in (16..w1 - 14).step_by(6) { self.n(u, 1, w, "column_base"); self.bx(u, 2, w, u, 15, w, "column_shaft"); self.n(u, 16, w, "column_capital"); } }
                for (u, w) in [(u0 + 2, w1), (u1 - 2, w1), (u0 + 14, w1 - 3), (u1 - 14, w1 - 3)] { self.tree(u, w, 0); } }
        }
    }
}
