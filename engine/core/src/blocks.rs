//! Registre de blocs. Ajouter un bloc revient à ajouter une ligne de données.
pub use crate::blocks_data::{BLOCKS, B, MATERIALS, VARIANTS};

pub const CX: usize = 32;
/// La hauteur du monde (224 : les sommets d'Aethéria, son grand volcan ; pas plus de 255, que les sommets des maillages
/// codent sur 16 bits au 1/128 de bloc).
pub const CH: usize = 224;
pub const CA: usize = CX * CX * CH;
/// Identifiant de bloc. Sur 16 bits : le registre peut dépasser 256 sortes (les sauvegardes d'avant restent lisibles).
pub type Id = u16;

#[inline(always)]
pub const fn idx(x: usize, y: usize, z: usize) -> usize { x + z * CX + y * CX * CX }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape { Air, Cube, Leaf, Water, Deco }

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub id: Id, pub name: &'static str, pub shape: Shape, pub hardness: f64,
    pub faces: [u16; 3], pub dir_faces: [u16; 4], pub grain: [u8; 4],
    pub solid: bool, pub opaque: bool, pub light: u8, pub tint: [f64; 3],
    pub model: Option<&'static str>, pub cat: &'static str, pub drop: Option<&'static str>,
}

#[inline(always)] pub fn is_solid(b: Id) -> bool { BLOCKS[b as usize].solid }
#[inline(always)] pub fn is_opaque(b: Id) -> bool { BLOCKS[b as usize].opaque }
#[inline(always)] pub fn is_water(b: Id) -> bool { BLOCKS[b as usize].shape == Shape::Water }
/// Plante immergée : sa case est pleine d'eau (on y nage, l'eau s'y dessine), la plante y pousse en plus.
#[inline(always)] pub fn is_aquatic(b: Id) -> bool { (B::SEAGRASS..=B::CORAL_FAN).contains(&b) }
/// De l'eau, avec ou sans plante dedans.
#[inline(always)] pub fn is_wet(b: Id) -> bool { is_water(b) || is_aquatic(b) }
/// Niveau d'eau : 8 pour une source, 1 à 7 pour l'eau qui coule, 0 sinon.
#[inline] pub fn water_level(b: Id) -> u8 { if b == B::WATER { 8 } else if is_water(b) { (b - B::WATER_1 + 1) as u8 } else { 0 } }
#[inline] pub fn flow_block(level: u8) -> Id { B::WATER_1 + level as Id - 1 }
/// La lave : la source (niveau 8) et sa coulée (niveaux 1 à 7), comme l'eau.
#[inline] pub fn is_lava(b: Id) -> bool { b == B::LAVA || (B::LAVA_1..=B::LAVA_7).contains(&b) }
#[inline] pub fn lava_level(b: Id) -> u8 { if b == B::LAVA { 8 } else if (B::LAVA_1..=B::LAVA_7).contains(&b) { (b - B::LAVA_1 + 1) as u8 } else { 0 } }
#[inline] pub fn lava_block(level: u8) -> Id { if level >= 8 { B::LAVA } else { B::LAVA_1 + level as Id - 1 } }
/// Vrai pour tous les troncs, quelle que soit leur orientation ; l'essence est le premier mot du nom.
pub fn is_log(b: Id) -> bool { BLOCKS[b as usize].name.contains("_log") }
/// Teinte de biome des faces pleines : numéro dans TONES, gardé dans le masque du maillage.
/// TONES[2] n'est pas une teinte : c'est la marque « neige posée dessus », lue par le rendu.
pub const TONES: [[f64; 3]; 4] = [[1.0, 1.0, 1.0], [0.6, 0.74, 0.62], [1.0, 1.0, 2.0], [1.2, 0.86, 0.5]]; // 3 : herbe de lande, olive et paille
#[inline] pub fn tone(b: Id) -> i32 { if b == B::GRASS_DEEP { 1 } else if b == B::MOOR_GRASS { 3 } else { 0 } }
#[inline] pub fn is_grass(b: Id) -> bool { b == B::GRASS || b == B::GRASS_DEEP }
/// Épaisseur d'une pellicule de neige en dixièmes de bloc (1 à 9), 0 si ce n'en est pas une.
pub fn snow_level(b: Id) -> u8 { if b == B::SNOW_LAYER { 1 } else if (B::SNOW_LAYER_2..=B::SNOW_LAYER_9).contains(&b) { (b - B::SNOW_LAYER_2 + 2) as u8 } else { 0 } }
/// Pellicule de n dixièmes ; à dix, c'est un bloc de neige plein.
pub fn snow_of(n: u8) -> Id { match n { 0 => 0, 1 => B::SNOW_LAYER, 2..=9 => B::SNOW_LAYER_2 + n as Id - 2, _ => B::SNOW } }
/// Variante sans mousse d'un bloc posé par le joueur, quand elle existe.
pub fn placed_variant(b: Id) -> Id { let n = BLOCKS[b as usize].name; if is_log(b) { by_name(&format!("{n}_c")).unwrap_or(b) } else { b } }
/// Branche fine : même essence qu'un tronc, mais une section plus petite qu'un bloc.
pub fn is_branch(b: Id) -> bool { BLOCKS[b as usize].name.ends_with("_branch") }
/// La branche fine d'une essence, à partir d'un de ses troncs.
pub fn branch_of(log: Id) -> Id { by_name(&format!("{}_branch", species(log))).unwrap_or(log) }
/// Le tronc d'une essence, à partir de sa branche fine.
pub fn log_of(b: Id) -> Id { if is_branch(b) { by_name(&format!("{}_log", species(b))).unwrap_or(b) } else { b } }
/// Le bloc de tronc creux d'une essence (chêne, épicéa ou bois mort).
pub fn hollow_of(log: Id) -> Id { by_name(&format!("{}_hollow", species(log))).unwrap_or(B::DEAD_HOLLOW) }
/// Couleur d'un champignon lumineux (indice dans mesher::GLOW), s'il en est un.
pub fn glow_index(b: Id) -> Option<usize> {
    // une table calculée une fois : cette question est posée pour chaque bloc de chaque chunk
    static T: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| BLOCKS.iter().map(|k| match k.id { B::GLOWCAP => 0, B::GLOWCAP_BLUE => 1, B::GLOWCAP_PINK => 2, B::GLOWCAP_VIOLET => 3, B::GLOWCAP_CYAN => 4, B::GLOW_VINE => 9, B::GLOW_JAR => 9, B::GLOW_MOSS => 10, _ => {
        // les pointes des cristaux portent la lumière de la grappe ; les blocs pleins brillent d'eux-mêmes sans éclairer alentour
        let n = k.name; if !n.starts_with("crystal_") || !n.contains("_point_") { 255 } else if n.starts_with("crystal_violet") { 5 } else if n.starts_with("crystal_blue") { 6 } else if n.starts_with("crystal_pink") { 7 } else { 8 } } }).collect());
    match t[b as usize] { 255 => None, k => Some(k as usize) }
}
/// Champignon lumineux de la couleur k.
pub fn glowcap_of(k: usize) -> Id { [B::GLOWCAP, B::GLOWCAP_BLUE, B::GLOWCAP_PINK, B::GLOWCAP_VIOLET, B::GLOWCAP_CYAN][k % 5] }
pub fn species(b: Id) -> &'static str { BLOCKS[b as usize].name.split('_').next().unwrap_or("") }
#[inline(always)] pub fn is_leaf(b: Id) -> bool { BLOCKS[b as usize].shape == Shape::Leaf }
#[inline(always)] pub fn is_deco(b: Id) -> bool { BLOCKS[b as usize].shape == Shape::Deco }
#[inline(always)] pub fn emit(b: Id) -> u8 { BLOCKS[b as usize].light }
pub fn mat_layer(name: &str) -> u16 { MATERIALS.iter().position(|m| *m == name).expect("matériau inconnu") as u16 * VARIANTS as u16 }

/// Bloc orientable : variante pour l'axe 'x', 'y' ou 'z'.
pub fn oriented_block(id: Id, axis: char) -> Id {
    let v = match id {
        B::OAK_LOG => [B::OAK_LOG_X, B::OAK_LOG, B::OAK_LOG_Z],
        B::BIRCH_LOG => [B::BIRCH_LOG_X, B::BIRCH_LOG, B::BIRCH_LOG_Z],
        B::BEECH_LOG => [B::BEECH_LOG_X, B::BEECH_LOG, B::BEECH_LOG_Z],
        B::SPRUCE_LOG => [B::SPRUCE_LOG_X, B::SPRUCE_LOG, B::SPRUCE_LOG_Z],
        B::DEAD_LOG => [B::DEAD_LOG_X, B::DEAD_LOG, B::DEAD_LOG_Z],
        B::ACACIA_LOG => [B::ACACIA_LOG_X, B::ACACIA_LOG, B::ACACIA_LOG_Z],
        B::OAK_HOLLOW => [B::OAK_HOLLOW_X, B::OAK_HOLLOW, B::OAK_HOLLOW_Z],
        B::SPRUCE_HOLLOW => [B::SPRUCE_HOLLOW_X, B::SPRUCE_HOLLOW, B::SPRUCE_HOLLOW_Z],
        B::DEAD_HOLLOW => [B::DEAD_HOLLOW_X, B::DEAD_HOLLOW, B::DEAD_HOLLOW_Z],
        B::PLANKS => [B::PLANKS, B::PLANKS_Y, B::PLANKS_Z],
        _ => return id,
    };
    v[match axis { 'x' => 0, 'y' => 1, _ => 2 }]
}

/// Axe de pose selon le regard. `prev` évite de basculer sans arrêt quand on vise entre deux directions.
/// Modes : 0 selon le regard, 1 debout, 2 dans le sens du regard, 3 en travers.
pub fn gaze_axis(dx: f64, dy: f64, dz: f64, mode: u8, prev: Option<char>) -> char {
    let (ax, az) = (dx.abs(), dz.abs()); let mut h = if ax >= az { 'x' } else { 'z' };
    if prev == Some('x') && ax * 1.25 > az { h = 'x'; } else if prev == Some('z') && az * 1.25 > ax { h = 'z'; }
    match mode { 1 => 'y', 2 => h, 3 => if h == 'x' { 'z' } else { 'x' }, _ => if dy.abs() > if prev == Some('y') { 0.74 } else { 0.84 } { 'y' } else { h } }
}
pub const MODES: [&str; 4] = ["selon le regard", "debout", "dans le sens du regard", "en travers du regard"];
pub fn by_name(n: &str) -> Option<Id> { BLOCKS.iter().find(|b| b.name == n).map(|b| b.id) }

/// Un coffre, fermé ou ouvert, quel que soit le côté où regarde son devant.
pub fn is_chest(id: Id) -> bool { matches!(chest_stem(id), "chest" | "chest_open" | "legendary_chest" | "legendary_chest_open" | "ether_chest" | "ether_chest_open") }
pub fn is_chest_shut(id: Id) -> bool { matches!(chest_stem(id), "chest" | "legendary_chest" | "ether_chest") }
/// Le coffre d'Éther, ouvert ou fermé : tous ouvrent sur la même réserve.
pub fn is_ether_chest(id: Id) -> bool { chest_stem(id).starts_with("ether_chest") }
/// Le coffre légendaire (récompense des boss), ouvert ou fermé.
pub fn is_legendary_chest(id: Id) -> bool { chest_stem(id).starts_with("legendary_chest") }
/// Le nom d'un coffre sans son sens ni son essence (« birch_chest_open@2 » → « chest_open »).
fn chest_stem(id: Id) -> &'static str { let n = crate::bois::sans(BLOCKS[id as usize].name).1; n.split('@').next().unwrap_or(n) }
/// Le même coffre, couvercle levé s'il était baissé et inversement (il garde son sens et son essence).
pub fn chest_flip(id: Id) -> Id {
    let (w, n) = crate::bois::sans(BLOCKS[id as usize].name); let (stem, f) = n.split_once('@').map_or((n, String::new()), |(a, b)| (a, format!("@{b}")));
    let autre = match stem { "chest" => "chest_open", "chest_open" => "chest", "legendary_chest" => "legendary_chest_open", "legendary_chest_open" => "legendary_chest", "ether_chest" => "ether_chest_open", "ether_chest_open" => "ether_chest", _ => return id };
    by_name(&crate::bois::nom_en(&format!("{autre}{f}"), w)).unwrap_or(id)
}
