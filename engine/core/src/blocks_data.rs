// Généré par engine/tools/gen_blocks.mjs. Les identifiants sont stables : ils vivent dans les sauvegardes.
use crate::blocks::{Block, Shape};

pub const VARIANTS: u32 = 4;
pub const MATERIALS: [&str; 134] = ["grass_top", "grass_side", "dirt", "path", "stone", "mossy_stone", "limestone", "granite", "gravel", "sand", "bark_oak", "bark_birch", "bark_beech", "leaf_oak", "leaf_birch", "leaf_beech", "planks", "forest_soil", "water_foam", "end_oak", "end_birch", "end_beech", "snow", "snow_side", "ice", "bark_spruce", "end_spruce", "leaf_spruce", "leaf_snow", "grass_dry_top", "grass_dry_side", "dry_earth", "bark_dead", "end_dead", "lichen", "bark_acacia", "end_acacia", "leaf_acacia", "bone", "wood_inner", "sandstone", "sandstone_top", "red_sandstone", "cactus_side", "cactus_top", "bark_palm", "end_palm", "leaf_palm", "ore_copper", "ore_tin", "ore_iron", "ore_coal", "clay", "stone_bricks", "bricks", "thatch", "planks_birch", "planks_spruce", "cobble", "farmland_top", "plaster", "dark_timber", "roof_tiles", "slate", "marble", "ashlar", "fieldstone", "setts", "polished_stone", "checker", "terracotta", "parquet", "shingles", "wool", "rug", "frame_square", "frame_cross", "frame_diag", "wattle", "books", "hay", "crate", "chiseled", "stained_glass", "iron_plate", "verdigris", "coral", "planks_wreck", "lime_masonry", "rubble", "beam_end", "boards", "tiles_moss", "path_top", "flowstone", "basalt", "obsidian", "lava", "magma", "crystal_violet", "crystal_blue", "crystal_pink", "crystal_white", "abyss_rock", "glow_moss", "mycelium", "mushroom_stem", "cap_red", "cap_violet", "cap_blue", "gills", "ice_blue", "rail_bed", "leaf_cherry", "leaf_maple_red", "leaf_maple_orange", "leaf_birch_gold", "turf", "aether_pane", "aether_gold", "aether_alloy", "aether_rune", "aether_alloy_diag", "aether_alloy_chevron", "aether_alloy_lattice", "aether_alloy_circuit", "marble_veined", "marble_polished", "marble_frieze", "bronze", "gold_patina", "dome_glass", "aether_vein", "ochre_sandstone"];

pub const BLOCKS: [Block; 2756] = [
    Block { id: 0, name: "air", shape: Shape::Air, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "decor", drop: Some("air") },
    Block { id: 1, name: "grass", shape: Shape::Cube, hardness: 0.5, faces: [0,4,8], dir_faces: [4,0,8,4], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 2, name: "dirt", shape: Shape::Cube, hardness: 0.45, faces: [8,8,8], dir_faces: [8,8,8,8], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 3, name: "path", shape: Shape::Cube, hardness: 0.45, faces: [12,8,8], dir_faces: [8,12,8,8], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 4, name: "forest_soil", shape: Shape::Cube, hardness: 0.5, faces: [68,8,8], dir_faces: [8,68,8,8], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 5, name: "stone", shape: Shape::Cube, hardness: 1.3, faces: [16,16,16], dir_faces: [16,16,16,16], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("stone") },
    Block { id: 6, name: "mossy_stone", shape: Shape::Cube, hardness: 1.3, faces: [20,20,16], dir_faces: [20,20,16,20], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("mossy_stone") },
    Block { id: 7, name: "limestone", shape: Shape::Cube, hardness: 1.2, faces: [24,24,24], dir_faces: [24,24,24,24], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("limestone") },
    Block { id: 8, name: "granite", shape: Shape::Cube, hardness: 1.6, faces: [28,28,28], dir_faces: [28,28,28,28], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("granite") },
    Block { id: 9, name: "gravel", shape: Shape::Cube, hardness: 0.5, faces: [32,32,32], dir_faces: [32,32,32,32], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("gravel") },
    Block { id: 10, name: "sand", shape: Shape::Cube, hardness: 0.4, faces: [36,36,36], dir_faces: [36,36,36,36], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("sand") },
    Block { id: 11, name: "oak_log", shape: Shape::Cube, hardness: 1.0, faces: [76,40,76], dir_faces: [40,76,76,40], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_log") },
    Block { id: 12, name: "birch_log", shape: Shape::Cube, hardness: 0.9, faces: [80,44,80], dir_faces: [44,80,80,44], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("birch_log") },
    Block { id: 13, name: "beech_log", shape: Shape::Cube, hardness: 1.0, faces: [84,48,84], dir_faces: [48,84,84,48], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("beech_log") },
    Block { id: 14, name: "oak_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [52,52,52], dir_faces: [52,52,52,52], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,0.9], model: None, cat: "foliage", drop: None },
    Block { id: 15, name: "birch_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [56,56,56], dir_faces: [56,56,56,56], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.08,1.08,0.82], model: None, cat: "foliage", drop: None },
    Block { id: 16, name: "beech_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [60,60,60], dir_faces: [60,60,60,60], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [0.92,1.02,0.86], model: None, cat: "foliage", drop: None },
    Block { id: 17, name: "planks", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [0,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("planks") },
    Block { id: 18, name: "water", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: Some("water") },
    Block { id: 19, name: "tall_grass", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grass"), cat: "decor", drop: None },
    Block { id: 20, name: "fern", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fern"), cat: "decor", drop: None },
    Block { id: 21, name: "daisy", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("daisy"), cat: "decor", drop: None },
    Block { id: 22, name: "lupine", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lupine"), cat: "decor", drop: None },
    Block { id: 23, name: "pink_flower", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("pink"), cat: "decor", drop: None },
    Block { id: 24, name: "yellow_flower", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("yellow"), cat: "decor", drop: None },
    Block { id: 25, name: "mushroom", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("mushroom"), cat: "decor", drop: None },
    Block { id: 26, name: "lily_pad", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lily"), cat: "decor", drop: None },
    Block { id: 27, name: "flagstone", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("flagstone"), cat: "decor", drop: Some("stone") },
    Block { id: 28, name: "lantern", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 14, tint: [1.0,1.0,1.0], model: Some("lantern"), cat: "light", drop: Some("lantern") },
    Block { id: 29, name: "vine", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("vine"), cat: "decor", drop: None },
    Block { id: 30, name: "shelf_fungus", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fungus"), cat: "decor", drop: None },
    Block { id: 31, name: "fence", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fence"), cat: "wood", drop: Some("planks") },
    Block { id: 32, name: "oak_log_x", shape: Shape::Cube, hardness: 1.0, faces: [40,76,40], dir_faces: [76,40,40,40], grain: [0,1,1,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_log") },
    Block { id: 33, name: "oak_log_z", shape: Shape::Cube, hardness: 1.0, faces: [40,40,76], dir_faces: [40,40,40,76], grain: [1,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_log") },
    Block { id: 34, name: "birch_log_x", shape: Shape::Cube, hardness: 0.9, faces: [44,80,44], dir_faces: [80,44,44,44], grain: [0,1,1,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("birch_log") },
    Block { id: 35, name: "birch_log_z", shape: Shape::Cube, hardness: 0.9, faces: [44,44,80], dir_faces: [44,44,44,80], grain: [1,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("birch_log") },
    Block { id: 36, name: "beech_log_x", shape: Shape::Cube, hardness: 1.0, faces: [48,84,48], dir_faces: [84,48,48,48], grain: [0,1,1,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("beech_log") },
    Block { id: 37, name: "beech_log_z", shape: Shape::Cube, hardness: 1.0, faces: [48,48,84], dir_faces: [48,48,48,84], grain: [1,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("beech_log") },
    Block { id: 38, name: "planks_z", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [0,1,1,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("planks") },
    Block { id: 39, name: "planks_y", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [1,0,0,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("planks") },
    Block { id: 40, name: "water_1", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: None },
    Block { id: 41, name: "water_2", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: None },
    Block { id: 42, name: "water_3", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: None },
    Block { id: 43, name: "water_4", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: None },
    Block { id: 44, name: "water_5", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: None },
    Block { id: 45, name: "water_6", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: None },
    Block { id: 46, name: "water_7", shape: Shape::Water, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "fluid", drop: None },
    Block { id: 47, name: "grass_deep", shape: Shape::Cube, hardness: 0.5, faces: [0,4,8], dir_faces: [4,0,8,4], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 48, name: "oak_leaves_deep", shape: Shape::Leaf, hardness: 0.12, faces: [52,52,52], dir_faces: [52,52,52,52], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [0.56,0.68,0.56], model: None, cat: "foliage", drop: None },
    Block { id: 49, name: "beech_leaves_deep", shape: Shape::Leaf, hardness: 0.12, faces: [60,60,60], dir_faces: [60,60,60,60], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [0.5,0.66,0.54], model: None, cat: "foliage", drop: None },
    Block { id: 50, name: "glowcap", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("glowcap"), cat: "decor", drop: Some("glowcap") },
    Block { id: 51, name: "oak_log_c", shape: Shape::Cube, hardness: 1.0, faces: [76,40,76], dir_faces: [40,76,76,40], grain: [4,4,4,4], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_log") },
    Block { id: 52, name: "oak_log_x_c", shape: Shape::Cube, hardness: 1.0, faces: [40,76,40], dir_faces: [76,40,40,40], grain: [4,5,5,5], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_log") },
    Block { id: 53, name: "oak_log_z_c", shape: Shape::Cube, hardness: 1.0, faces: [40,40,76], dir_faces: [40,40,40,76], grain: [5,6,6,4], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_log") },
    Block { id: 54, name: "beech_log_c", shape: Shape::Cube, hardness: 1.0, faces: [84,48,84], dir_faces: [48,84,84,48], grain: [4,4,4,4], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("beech_log") },
    Block { id: 55, name: "beech_log_x_c", shape: Shape::Cube, hardness: 1.0, faces: [48,84,48], dir_faces: [84,48,48,48], grain: [4,5,5,5], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("beech_log") },
    Block { id: 56, name: "beech_log_z_c", shape: Shape::Cube, hardness: 1.0, faces: [48,48,84], dir_faces: [48,48,48,84], grain: [5,6,6,4], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("beech_log") },
    Block { id: 57, name: "snow", shape: Shape::Cube, hardness: 0.4, faces: [88,88,88], dir_faces: [88,88,88,88], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("snow") },
    Block { id: 58, name: "ice", shape: Shape::Cube, hardness: 0.5, faces: [96,96,96], dir_faces: [96,96,96,96], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("ice") },
    Block { id: 59, name: "spruce_log", shape: Shape::Cube, hardness: 1.0, faces: [104,100,104], dir_faces: [100,104,104,100], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("spruce_log") },
    Block { id: 60, name: "spruce_log_x", shape: Shape::Cube, hardness: 1.0, faces: [100,104,100], dir_faces: [104,100,100,100], grain: [0,1,1,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("spruce_log") },
    Block { id: 61, name: "spruce_log_z", shape: Shape::Cube, hardness: 1.0, faces: [100,100,104], dir_faces: [100,100,100,104], grain: [1,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("spruce_log") },
    Block { id: 62, name: "spruce_log_c", shape: Shape::Cube, hardness: 1.0, faces: [104,100,104], dir_faces: [100,104,104,100], grain: [4,4,4,4], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("spruce_log") },
    Block { id: 63, name: "spruce_log_x_c", shape: Shape::Cube, hardness: 1.0, faces: [100,104,100], dir_faces: [104,100,100,100], grain: [4,5,5,5], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("spruce_log") },
    Block { id: 64, name: "spruce_log_z_c", shape: Shape::Cube, hardness: 1.0, faces: [100,100,104], dir_faces: [100,100,100,104], grain: [5,6,6,4], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("spruce_log") },
    Block { id: 65, name: "spruce_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [108,108,108], dir_faces: [108,108,108,108], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: None },
    Block { id: 66, name: "spruce_leaves_snow", shape: Shape::Leaf, hardness: 0.12, faces: [88,112,108], dir_faces: [112,88,108,112], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: None },
    Block { id: 67, name: "icicle", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("icicle"), cat: "decor", drop: None },
    Block { id: 68, name: "snow_layer", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 69, name: "pinecone", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("pinecone"), cat: "decor", drop: Some("pinecone") },
    Block { id: 70, name: "frost_grass", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("frost"), cat: "decor", drop: None },
    Block { id: 71, name: "snow_layer_2", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 72, name: "snow_layer_3", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 73, name: "snow_layer_4", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 74, name: "snow_layer_5", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 75, name: "snow_layer_6", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 76, name: "snow_layer_7", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 77, name: "snow_layer_8", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 78, name: "snow_layer_9", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("snowlayer"), cat: "decor", drop: Some("snow_layer") },
    Block { id: 79, name: "steppe_grass", shape: Shape::Cube, hardness: 0.5, faces: [116,120,8], dir_faces: [120,116,8,120], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 80, name: "dry_earth", shape: Shape::Cube, hardness: 0.45, faces: [124,124,8], dir_faces: [124,124,8,124], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dry_earth") },
    Block { id: 81, name: "feather_grass", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("feather"), cat: "decor", drop: Some("feather_grass") },
    Block { id: 82, name: "sagebrush", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sage"), cat: "decor", drop: Some("sagebrush") },
    Block { id: 83, name: "dead_bush", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("deadbush"), cat: "decor", drop: Some("dead_bush") },
    Block { id: 84, name: "dead_log", shape: Shape::Cube, hardness: 0.9, faces: [132,128,132], dir_faces: [128,132,132,128], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("dead_log") },
    Block { id: 85, name: "dead_log_x", shape: Shape::Cube, hardness: 0.9, faces: [128,132,128], dir_faces: [132,128,128,128], grain: [0,1,1,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("dead_log") },
    Block { id: 86, name: "dead_log_z", shape: Shape::Cube, hardness: 0.9, faces: [128,128,132], dir_faces: [128,128,128,132], grain: [1,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("dead_log") },
    Block { id: 87, name: "lichen_stone", shape: Shape::Cube, hardness: 1.3, faces: [136,136,16], dir_faces: [136,136,16,136], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("lichen_stone") },
    Block { id: 88, name: "blueberry", shape: Shape::Deco, hardness: 0.03, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("blueberry"), cat: "decor", drop: Some("blueberry") },
    Block { id: 89, name: "rowan", shape: Shape::Deco, hardness: 0.06, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rowan"), cat: "decor", drop: Some("rowan") },
    Block { id: 90, name: "fern_dry", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fern_dry"), cat: "decor", drop: Some("fern_dry") },
    Block { id: 91, name: "acacia_log", shape: Shape::Cube, hardness: 1.0, faces: [144,140,144], dir_faces: [140,144,144,140], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("acacia_log") },
    Block { id: 92, name: "acacia_log_x", shape: Shape::Cube, hardness: 1.0, faces: [140,144,140], dir_faces: [144,140,140,140], grain: [0,1,1,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("acacia_log") },
    Block { id: 93, name: "acacia_log_z", shape: Shape::Cube, hardness: 1.0, faces: [140,140,144], dir_faces: [140,140,140,144], grain: [1,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("acacia_log") },
    Block { id: 94, name: "acacia_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [148,148,148], dir_faces: [148,148,148,148], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [0.66,0.66,0.46], model: None, cat: "foliage", drop: None },
    Block { id: 95, name: "bone", shape: Shape::Cube, hardness: 0.9, faces: [152,152,152], dir_faces: [152,152,152,152], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("bone") },
    Block { id: 96, name: "birch_leaves_gold", shape: Shape::Leaf, hardness: 0.12, faces: [464,464,464], dir_faces: [464,464,464,464], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: None },
    Block { id: 97, name: "oak_branch", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("branch"), cat: "wood", drop: Some("oak_log") },
    Block { id: 98, name: "birch_branch", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("branch"), cat: "wood", drop: Some("birch_log") },
    Block { id: 99, name: "beech_branch", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("branch"), cat: "wood", drop: Some("beech_log") },
    Block { id: 100, name: "spruce_branch", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("branch"), cat: "wood", drop: Some("spruce_log") },
    Block { id: 101, name: "dead_branch", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("branch"), cat: "wood", drop: Some("dead_log") },
    Block { id: 102, name: "acacia_branch", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("branch"), cat: "wood", drop: Some("acacia_log") },
    Block { id: 103, name: "oak_hollow", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("oak_hollow") },
    Block { id: 104, name: "oak_hollow_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("oak_hollow") },
    Block { id: 105, name: "oak_hollow_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("oak_hollow") },
    Block { id: 106, name: "spruce_hollow", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("spruce_hollow") },
    Block { id: 107, name: "spruce_hollow_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("spruce_hollow") },
    Block { id: 108, name: "spruce_hollow_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("spruce_hollow") },
    Block { id: 109, name: "dead_hollow", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("dead_hollow") },
    Block { id: 110, name: "dead_hollow_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("dead_hollow") },
    Block { id: 111, name: "dead_hollow_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hollow"), cat: "wood", drop: Some("dead_hollow") },
    Block { id: 112, name: "glowcap_blue", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("glowcap"), cat: "decor", drop: Some("glowcap_blue") },
    Block { id: 113, name: "glowcap_pink", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("glowcap"), cat: "decor", drop: Some("glowcap_pink") },
    Block { id: 114, name: "glowcap_violet", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("glowcap"), cat: "decor", drop: Some("glowcap_violet") },
    Block { id: 115, name: "glowcap_cyan", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("glowcap"), cat: "decor", drop: Some("glowcap_cyan") },
    Block { id: 116, name: "sandstone", shape: Shape::Cube, hardness: 1.0, faces: [164,160,164], dir_faces: [160,164,164,160], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("sandstone") },
    Block { id: 117, name: "red_sandstone", shape: Shape::Cube, hardness: 1.0, faces: [168,168,168], dir_faces: [168,168,168,168], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("red_sandstone") },
    Block { id: 118, name: "cactus", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cactus"), cat: "foliage", drop: Some("cactus") },
    Block { id: 119, name: "palm_log", shape: Shape::Cube, hardness: 0.9, faces: [184,180,184], dir_faces: [180,184,184,180], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("palm_log") },
    Block { id: 120, name: "palm_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [188,188,188], dir_faces: [188,188,188,188], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [0.8,0.86,0.6], model: None, cat: "foliage", drop: None },
    Block { id: 121, name: "cherry_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [452,452,452], dir_faces: [452,452,452,452], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: None },
    Block { id: 122, name: "maple_leaves_red", shape: Shape::Leaf, hardness: 0.12, faces: [456,456,456], dir_faces: [456,456,456,456], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: None },
    Block { id: 123, name: "maple_leaves_orange", shape: Shape::Leaf, hardness: 0.12, faces: [460,460,460], dir_faces: [460,460,460,460], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: None },
    Block { id: 124, name: "moor_grass", shape: Shape::Cube, hardness: 0.5, faces: [0,4,8], dir_faces: [4,0,8,4], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 125, name: "heather", shape: Shape::Deco, hardness: 0.04, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("heather"), cat: "decor", drop: Some("heather") },
    Block { id: 126, name: "cotton_grass", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cotton"), cat: "decor", drop: Some("cotton_grass") },
    Block { id: 127, name: "campfire", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("campfire"), cat: "light", drop: Some("campfire") },
    Block { id: 128, name: "workbench", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("workbench"), cat: "wood", drop: Some("workbench") },
    Block { id: 129, name: "twigs", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("twigs"), cat: "decor", drop: Some("stick") },
    Block { id: 130, name: "petals", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("petals"), cat: "decor", drop: None },
    Block { id: 131, name: "fallen_leaves", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fallen_leaves"), cat: "decor", drop: None },
    Block { id: 132, name: "pebbles", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("pebbles"), cat: "decor", drop: Some("pebble") },
    Block { id: 133, name: "blueberry_picked", shape: Shape::Deco, hardness: 0.03, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("blueberry"), cat: "decor", drop: Some("blueberry") },
    Block { id: 134, name: "rowan_picked", shape: Shape::Deco, hardness: 0.06, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rowan"), cat: "decor", drop: Some("rowan") },
    Block { id: 135, name: "coal_ore", shape: Shape::Cube, hardness: 1.6, faces: [204,204,204], dir_faces: [204,204,204,204], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("coal") },
    Block { id: 136, name: "copper_ore", shape: Shape::Cube, hardness: 2.0, faces: [192,192,192], dir_faces: [192,192,192,192], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("copper_ore") },
    Block { id: 137, name: "tin_ore", shape: Shape::Cube, hardness: 2.0, faces: [196,196,196], dir_faces: [196,196,196,196], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("tin_ore") },
    Block { id: 138, name: "iron_ore", shape: Shape::Cube, hardness: 2.4, faces: [200,200,200], dir_faces: [200,200,200,200], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("iron_ore") },
    Block { id: 139, name: "clay", shape: Shape::Cube, hardness: 0.55, faces: [208,208,208], dir_faces: [208,208,208,208], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("clay") },
    Block { id: 140, name: "stone_bricks", shape: Shape::Cube, hardness: 1.6, faces: [212,212,212], dir_faces: [212,212,212,212], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("stone_bricks") },
    Block { id: 141, name: "clay_bricks", shape: Shape::Cube, hardness: 1.5, faces: [216,216,216], dir_faces: [216,216,216,216], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("clay_bricks") },
    Block { id: 142, name: "cobblestone", shape: Shape::Cube, hardness: 1.5, faces: [232,232,232], dir_faces: [232,232,232,232], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("cobblestone") },
    Block { id: 143, name: "thatch", shape: Shape::Cube, hardness: 0.35, faces: [220,220,220], dir_faces: [220,220,220,220], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: Some("thatch") },
    Block { id: 144, name: "turf", shape: Shape::Cube, hardness: 0.5, faces: [468,468,468], dir_faces: [468,468,468,468], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: Some("turf") },
    Block { id: 145, name: "birch_planks", shape: Shape::Cube, hardness: 0.7, faces: [224,224,224], dir_faces: [224,224,224,224], grain: [0,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("birch_planks") },
    Block { id: 146, name: "spruce_planks", shape: Shape::Cube, hardness: 0.8, faces: [228,228,228], dir_faces: [228,228,228,228], grain: [0,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("spruce_planks") },
    Block { id: 147, name: "farmland", shape: Shape::Cube, hardness: 0.45, faces: [236,8,8], dir_faces: [8,236,8,8], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 148, name: "furnace", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 7, tint: [1.0,1.0,1.0], model: Some("furnace"), cat: "rock", drop: Some("furnace") },
    Block { id: 149, name: "anvil", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("anvil"), cat: "rock", drop: Some("anvil") },
    Block { id: 150, name: "mason_bench", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("mason_bench"), cat: "wood", drop: Some("mason_bench") },
    Block { id: 151, name: "chest", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest"), cat: "wood", drop: Some("chest") },
    Block { id: 152, name: "bedroll", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bedroll"), cat: "decor", drop: Some("bedroll") },
    Block { id: 153, name: "bed", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed"), cat: "wood", drop: Some("bed") },
    Block { id: 154, name: "torch", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("torch"), cat: "light", drop: Some("torch") },
    Block { id: 155, name: "campfire_out", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("campfire"), cat: "light", drop: Some("campfire") },
    Block { id: 156, name: "wheat_0", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wheat"), cat: "decor", drop: Some("seeds") },
    Block { id: 157, name: "wheat_1", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wheat"), cat: "decor", drop: Some("seeds") },
    Block { id: 158, name: "wheat_2", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wheat"), cat: "decor", drop: Some("seeds") },
    Block { id: 159, name: "wheat_3", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wheat"), cat: "decor", drop: Some("wheat") },
    Block { id: 160, name: "planks_slab", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_slab") },
    Block { id: 161, name: "planks_slab_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_slab") },
    Block { id: 162, name: "stone_bricks_slab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_slab") },
    Block { id: 163, name: "stone_bricks_slab_top", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_slab") },
    Block { id: 164, name: "cobblestone_slab", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("cobblestone_slab") },
    Block { id: 165, name: "cobblestone_slab_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("cobblestone_slab") },
    Block { id: 166, name: "planks_stairs", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 167, name: "planks_stairs_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 168, name: "planks_stairs_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 169, name: "planks_stairs_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 170, name: "stone_bricks_stairs", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 171, name: "stone_bricks_stairs_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 172, name: "stone_bricks_stairs_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 173, name: "stone_bricks_stairs_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 174, name: "cobblestone_stairs", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 175, name: "cobblestone_stairs_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 176, name: "cobblestone_stairs_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 177, name: "cobblestone_stairs_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 178, name: "thatch_stairs", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 179, name: "thatch_stairs_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 180, name: "thatch_stairs_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 181, name: "thatch_stairs_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 182, name: "door", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 183, name: "door_001", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 184, name: "door_010", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 185, name: "door_011", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 186, name: "door_100", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 187, name: "door_101", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 188, name: "door_110", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 189, name: "door_111", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 190, name: "door_200", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 191, name: "door_201", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 192, name: "door_210", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 193, name: "door_211", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 194, name: "door_300", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 195, name: "door_301", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 196, name: "door_310", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: Some("door") },
    Block { id: 197, name: "door_311", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("door"), cat: "wood", drop: None },
    Block { id: 198, name: "trapdoor", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 199, name: "trapdoor_1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 200, name: "trapdoor_2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 201, name: "trapdoor_3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 202, name: "trapdoor_open", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 203, name: "trapdoor_open_1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 204, name: "trapdoor_open_2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 205, name: "trapdoor_open_3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("trapdoor") },
    Block { id: 206, name: "ladder", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ladder"), cat: "wood", drop: Some("ladder") },
    Block { id: 207, name: "ladder_1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ladder"), cat: "wood", drop: Some("ladder") },
    Block { id: 208, name: "ladder_2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ladder"), cat: "wood", drop: Some("ladder") },
    Block { id: 209, name: "ladder_3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ladder"), cat: "wood", drop: Some("ladder") },
    Block { id: 210, name: "window", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("window"), cat: "wood", drop: Some("window") },
    Block { id: 211, name: "window_x", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("window"), cat: "wood", drop: Some("window") },
    Block { id: 212, name: "wood_pillar", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("pillar"), cat: "wood", drop: Some("wood_pillar") },
    Block { id: 213, name: "stone_pillar", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("pillar"), cat: "rock", drop: Some("stone_pillar") },
    Block { id: 214, name: "stone_wall", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall"), cat: "rock", drop: Some("stone_wall") },
    Block { id: 215, name: "stone_wall_x", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall"), cat: "rock", drop: Some("stone_wall") },
    Block { id: 216, name: "carrot_0", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carrot"), cat: "decor", drop: Some("carrot") },
    Block { id: 217, name: "carrot_1", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carrot"), cat: "decor", drop: Some("carrot") },
    Block { id: 218, name: "carrot_2", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carrot"), cat: "decor", drop: Some("carrot") },
    Block { id: 219, name: "carrot_3", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carrot"), cat: "decor", drop: Some("carrot") },
    Block { id: 220, name: "potato_0", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("potato"), cat: "decor", drop: Some("potato") },
    Block { id: 221, name: "potato_1", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("potato"), cat: "decor", drop: Some("potato") },
    Block { id: 222, name: "potato_2", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("potato"), cat: "decor", drop: Some("potato") },
    Block { id: 223, name: "potato_3", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("potato"), cat: "decor", drop: Some("potato") },
    Block { id: 224, name: "planks_stairs_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 225, name: "planks_stairs_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 226, name: "planks_stairs_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 227, name: "planks_stairs_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("planks_stairs") },
    Block { id: 228, name: "stone_bricks_stairs_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 229, name: "stone_bricks_stairs_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 230, name: "stone_bricks_stairs_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 231, name: "stone_bricks_stairs_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_bricks_stairs") },
    Block { id: 232, name: "cobblestone_stairs_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 233, name: "cobblestone_stairs_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 234, name: "cobblestone_stairs_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 235, name: "cobblestone_stairs_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("cobblestone_stairs") },
    Block { id: 236, name: "thatch_stairs_top", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 237, name: "thatch_stairs_top_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 238, name: "thatch_stairs_top_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 239, name: "thatch_stairs_top_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("thatch_stairs") },
    Block { id: 240, name: "planks_vslab", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_vslab") },
    Block { id: 241, name: "planks_vslab_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_vslab") },
    Block { id: 242, name: "planks_vslab_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_vslab") },
    Block { id: 243, name: "planks_vslab_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_vslab") },
    Block { id: 244, name: "stone_bricks_vslab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_vslab") },
    Block { id: 245, name: "stone_bricks_vslab_1", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_vslab") },
    Block { id: 246, name: "stone_bricks_vslab_2", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_vslab") },
    Block { id: 247, name: "stone_bricks_vslab_3", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_vslab") },
    Block { id: 248, name: "cobblestone_vslab", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("cobblestone_vslab") },
    Block { id: 249, name: "cobblestone_vslab_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("cobblestone_vslab") },
    Block { id: 250, name: "cobblestone_vslab_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("cobblestone_vslab") },
    Block { id: 251, name: "cobblestone_vslab_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("cobblestone_vslab") },
    Block { id: 252, name: "shutter", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 253, name: "shutter_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 254, name: "shutter_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 255, name: "shutter_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 256, name: "shutter_open", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 257, name: "shutter_open_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 258, name: "shutter_open_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 259, name: "shutter_open_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trapdoor"), cat: "wood", drop: Some("shutter") },
    Block { id: 260, name: "plaster", shape: Shape::Cube, hardness: 0.7, faces: [240,240,240], dir_faces: [240,240,240,240], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("plaster") },
    Block { id: 261, name: "timber", shape: Shape::Cube, hardness: 0.9, faces: [244,244,244], dir_faces: [244,244,244,244], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("timber") },
    Block { id: 262, name: "roof_tiles", shape: Shape::Cube, hardness: 0.9, faces: [248,248,248], dir_faces: [248,248,248,248], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("roof_tiles") },
    Block { id: 263, name: "slate", shape: Shape::Cube, hardness: 1.1, faces: [252,252,252], dir_faces: [252,252,252,252], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("slate") },
    Block { id: 264, name: "barrel", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("barrel"), cat: "wood", drop: Some("barrel") },
    Block { id: 265, name: "marble", shape: Shape::Cube, hardness: 1.8, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("marble") },
    Block { id: 266, name: "ashlar", shape: Shape::Cube, hardness: 1.6, faces: [260,260,260], dir_faces: [260,260,260,260], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("ashlar") },
    Block { id: 267, name: "fieldstone", shape: Shape::Cube, hardness: 1.5, faces: [264,264,264], dir_faces: [264,264,264,264], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("fieldstone") },
    Block { id: 268, name: "setts", shape: Shape::Cube, hardness: 1.5, faces: [268,268,268], dir_faces: [268,268,268,268], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("setts") },
    Block { id: 269, name: "polished_stone", shape: Shape::Cube, hardness: 1.6, faces: [272,272,272], dir_faces: [272,272,272,272], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("polished_stone") },
    Block { id: 270, name: "shingles", shape: Shape::Cube, hardness: 0.8, faces: [288,288,288], dir_faces: [288,288,288,288], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("shingles") },
    Block { id: 271, name: "copper_roof", shape: Shape::Cube, hardness: 1.4, faces: [340,340,340], dir_faces: [340,340,340,340], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("copper_roof") },
    Block { id: 272, name: "checker_floor", shape: Shape::Cube, hardness: 1.6, faces: [276,276,276], dir_faces: [276,276,276,276], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("checker_floor") },
    Block { id: 273, name: "terracotta_floor", shape: Shape::Cube, hardness: 1.0, faces: [280,280,280], dir_faces: [280,280,280,280], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("terracotta_floor") },
    Block { id: 274, name: "parquet", shape: Shape::Cube, hardness: 0.8, faces: [284,284,284], dir_faces: [284,284,284,284], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("parquet") },
    Block { id: 275, name: "chiseled_stone", shape: Shape::Cube, hardness: 1.6, faces: [328,328,328], dir_faces: [328,328,328,328], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("chiseled_stone") },
    Block { id: 276, name: "stained_glass", shape: Shape::Cube, hardness: 0.5, faces: [332,332,332], dir_faces: [332,332,332,332], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("stained_glass") },
    Block { id: 277, name: "iron_block", shape: Shape::Cube, hardness: 2.5, faces: [336,336,336], dir_faces: [336,336,336,336], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("iron_block") },
    Block { id: 278, name: "marble_black", shape: Shape::Cube, hardness: 1.8, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.3,0.3,0.32], model: None, cat: "rock", drop: Some("marble_black") },
    Block { id: 279, name: "bricks_dark", shape: Shape::Cube, hardness: 1.5, faces: [216,216,216], dir_faces: [216,216,216,216], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.55,0.5,0.48], model: None, cat: "rock", drop: Some("bricks_dark") },
    Block { id: 280, name: "stone_bricks_dark", shape: Shape::Cube, hardness: 1.6, faces: [212,212,212], dir_faces: [212,212,212,212], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.62,0.62,0.66], model: None, cat: "rock", drop: Some("stone_bricks_dark") },
    Block { id: 281, name: "timber_frame", shape: Shape::Cube, hardness: 0.9, faces: [300,300,300], dir_faces: [300,300,300,300], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("timber_frame") },
    Block { id: 282, name: "timber_cross", shape: Shape::Cube, hardness: 0.9, faces: [304,304,304], dir_faces: [304,304,304,304], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("timber_cross") },
    Block { id: 283, name: "timber_brace", shape: Shape::Cube, hardness: 0.9, faces: [308,308,308], dir_faces: [308,308,308,308], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("timber_brace") },
    Block { id: 284, name: "wattle", shape: Shape::Cube, hardness: 0.5, faces: [312,312,312], dir_faces: [312,312,312,312], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("wattle") },
    Block { id: 285, name: "bookshelf", shape: Shape::Cube, hardness: 0.8, faces: [64,316,64], dir_faces: [316,64,64,316], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("bookshelf") },
    Block { id: 286, name: "hay_bale", shape: Shape::Cube, hardness: 0.4, faces: [320,320,320], dir_faces: [320,320,320,320], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: Some("hay_bale") },
    Block { id: 287, name: "crate", shape: Shape::Cube, hardness: 0.7, faces: [324,324,324], dir_faces: [324,324,324,324], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("crate") },
    Block { id: 288, name: "limestone_masonry", shape: Shape::Cube, hardness: 1.6, faces: [352,352,352], dir_faces: [352,352,352,352], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("limestone_masonry") },
    Block { id: 289, name: "rubble_wall", shape: Shape::Cube, hardness: 1.6, faces: [356,356,356], dir_faces: [356,356,356,356], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("rubble_wall") },
    Block { id: 290, name: "barn_boards", shape: Shape::Cube, hardness: 0.8, faces: [364,364,364], dir_faces: [364,364,364,364], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("barn_boards") },
    Block { id: 291, name: "mossy_roof_tiles", shape: Shape::Cube, hardness: 0.9, faces: [368,368,368], dir_faces: [368,368,368,368], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("mossy_roof_tiles") },
    Block { id: 292, name: "dirt_path", shape: Shape::Cube, hardness: 0.5, faces: [372,8,8], dir_faces: [8,372,8,8], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("dirt") },
    Block { id: 293, name: "oak_beam", shape: Shape::Cube, hardness: 1.0, faces: [360,244,360], dir_faces: [244,360,360,244], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_beam") },
    Block { id: 294, name: "oak_beam_x", shape: Shape::Cube, hardness: 1.0, faces: [244,360,244], dir_faces: [360,244,244,244], grain: [0,1,1,1], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_beam") },
    Block { id: 295, name: "oak_beam_z", shape: Shape::Cube, hardness: 1.0, faces: [244,244,360], dir_faces: [244,244,244,360], grain: [1,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("oak_beam") },
    Block { id: 296, name: "planks_dark", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.55,0.45,0.4], model: None, cat: "wood", drop: Some("planks_dark") },
    Block { id: 297, name: "planks_red", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.95,0.5,0.42], model: None, cat: "wood", drop: Some("planks_red") },
    Block { id: 298, name: "planks_white", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.45,1.4,1.3], model: None, cat: "wood", drop: Some("planks_white") },
    Block { id: 299, name: "planks_blue", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.6,0.78,1.0], model: None, cat: "wood", drop: Some("planks_blue") },
    Block { id: 300, name: "planks_green", shape: Shape::Cube, hardness: 0.8, faces: [64,64,64], dir_faces: [64,64,64,64], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.62,0.85,0.58], model: None, cat: "wood", drop: Some("planks_green") },
    Block { id: 301, name: "plaster_ochre", shape: Shape::Cube, hardness: 0.7, faces: [240,240,240], dir_faces: [240,240,240,240], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,0.82,0.55], model: None, cat: "rock", drop: Some("plaster_ochre") },
    Block { id: 302, name: "plaster_rose", shape: Shape::Cube, hardness: 0.7, faces: [240,240,240], dir_faces: [240,240,240,240], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,0.8,0.76], model: None, cat: "rock", drop: Some("plaster_rose") },
    Block { id: 303, name: "plaster_blue", shape: Shape::Cube, hardness: 0.7, faces: [240,240,240], dir_faces: [240,240,240,240], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.82,0.9,1.02], model: None, cat: "rock", drop: Some("plaster_blue") },
    Block { id: 304, name: "wool_white", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "foliage", drop: Some("wool_white") },
    Block { id: 305, name: "wool_red", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.75,0.2,0.18], model: None, cat: "foliage", drop: Some("wool_red") },
    Block { id: 306, name: "wool_blue", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.28,0.4,0.8], model: None, cat: "foliage", drop: Some("wool_blue") },
    Block { id: 307, name: "wool_green", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.35,0.6,0.3], model: None, cat: "foliage", drop: Some("wool_green") },
    Block { id: 308, name: "wool_yellow", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,0.85,0.3], model: None, cat: "foliage", drop: Some("wool_yellow") },
    Block { id: 309, name: "wool_black", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.22,0.22,0.24], model: None, cat: "foliage", drop: Some("wool_black") },
    Block { id: 310, name: "wool_brown", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.55,0.38,0.25], model: None, cat: "foliage", drop: Some("wool_brown") },
    Block { id: 311, name: "wool_purple", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.55,0.3,0.65], model: None, cat: "foliage", drop: Some("wool_purple") },
    Block { id: 312, name: "wool_orange", shape: Shape::Cube, hardness: 0.3, faces: [292,292,292], dir_faces: [292,292,292,292], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,0.55,0.22], model: None, cat: "foliage", drop: Some("wool_orange") },
    Block { id: 313, name: "marble_stairs", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 314, name: "marble_stairs_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 315, name: "marble_stairs_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 316, name: "marble_stairs_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 317, name: "marble_stairs_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 318, name: "marble_stairs_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 319, name: "marble_stairs_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 320, name: "marble_stairs_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_stairs") },
    Block { id: 321, name: "marble_slab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_slab") },
    Block { id: 322, name: "marble_slab_top", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_slab") },
    Block { id: 323, name: "marble_vslab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_vslab") },
    Block { id: 324, name: "marble_vslab_1", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_vslab") },
    Block { id: 325, name: "marble_vslab_2", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_vslab") },
    Block { id: 326, name: "marble_vslab_3", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_vslab") },
    Block { id: 327, name: "ashlar_stairs", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 328, name: "ashlar_stairs_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 329, name: "ashlar_stairs_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 330, name: "ashlar_stairs_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 331, name: "ashlar_stairs_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 332, name: "ashlar_stairs_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 333, name: "ashlar_stairs_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 334, name: "ashlar_stairs_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ashlar_stairs") },
    Block { id: 335, name: "ashlar_slab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_slab") },
    Block { id: 336, name: "ashlar_slab_top", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_slab") },
    Block { id: 337, name: "ashlar_vslab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_vslab") },
    Block { id: 338, name: "ashlar_vslab_1", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_vslab") },
    Block { id: 339, name: "ashlar_vslab_2", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_vslab") },
    Block { id: 340, name: "ashlar_vslab_3", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_vslab") },
    Block { id: 341, name: "fieldstone_stairs", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 342, name: "fieldstone_stairs_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 343, name: "fieldstone_stairs_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 344, name: "fieldstone_stairs_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 345, name: "fieldstone_stairs_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 346, name: "fieldstone_stairs_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 347, name: "fieldstone_stairs_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 348, name: "fieldstone_stairs_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("fieldstone_stairs") },
    Block { id: 349, name: "fieldstone_slab", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("fieldstone_slab") },
    Block { id: 350, name: "fieldstone_slab_top", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("fieldstone_slab") },
    Block { id: 351, name: "fieldstone_vslab", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("fieldstone_vslab") },
    Block { id: 352, name: "fieldstone_vslab_1", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("fieldstone_vslab") },
    Block { id: 353, name: "fieldstone_vslab_2", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("fieldstone_vslab") },
    Block { id: 354, name: "fieldstone_vslab_3", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("fieldstone_vslab") },
    Block { id: 355, name: "setts_stairs", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 356, name: "setts_stairs_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 357, name: "setts_stairs_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 358, name: "setts_stairs_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 359, name: "setts_stairs_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 360, name: "setts_stairs_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 361, name: "setts_stairs_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 362, name: "setts_stairs_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("setts_stairs") },
    Block { id: 363, name: "setts_slab", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("setts_slab") },
    Block { id: 364, name: "setts_slab_top", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("setts_slab") },
    Block { id: 365, name: "setts_vslab", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("setts_vslab") },
    Block { id: 366, name: "setts_vslab_1", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("setts_vslab") },
    Block { id: 367, name: "setts_vslab_2", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("setts_vslab") },
    Block { id: 368, name: "setts_vslab_3", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("setts_vslab") },
    Block { id: 369, name: "polished_stone_stairs", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 370, name: "polished_stone_stairs_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 371, name: "polished_stone_stairs_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 372, name: "polished_stone_stairs_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 373, name: "polished_stone_stairs_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 374, name: "polished_stone_stairs_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 375, name: "polished_stone_stairs_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 376, name: "polished_stone_stairs_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("polished_stone_stairs") },
    Block { id: 377, name: "polished_stone_slab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_slab") },
    Block { id: 378, name: "polished_stone_slab_top", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_slab") },
    Block { id: 379, name: "polished_stone_vslab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_vslab") },
    Block { id: 380, name: "polished_stone_vslab_1", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_vslab") },
    Block { id: 381, name: "polished_stone_vslab_2", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_vslab") },
    Block { id: 382, name: "polished_stone_vslab_3", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_vslab") },
    Block { id: 383, name: "shingles_stairs", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 384, name: "shingles_stairs_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 385, name: "shingles_stairs_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 386, name: "shingles_stairs_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 387, name: "shingles_stairs_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 388, name: "shingles_stairs_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 389, name: "shingles_stairs_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 390, name: "shingles_stairs_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("shingles_stairs") },
    Block { id: 391, name: "shingles_slab", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("shingles_slab") },
    Block { id: 392, name: "shingles_slab_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("shingles_slab") },
    Block { id: 393, name: "shingles_vslab", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("shingles_vslab") },
    Block { id: 394, name: "shingles_vslab_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("shingles_vslab") },
    Block { id: 395, name: "shingles_vslab_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("shingles_vslab") },
    Block { id: 396, name: "shingles_vslab_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("shingles_vslab") },
    Block { id: 397, name: "roof_tiles_stairs", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 398, name: "roof_tiles_stairs_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 399, name: "roof_tiles_stairs_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 400, name: "roof_tiles_stairs_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 401, name: "roof_tiles_stairs_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 402, name: "roof_tiles_stairs_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 403, name: "roof_tiles_stairs_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 404, name: "roof_tiles_stairs_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_stairs") },
    Block { id: 405, name: "roof_tiles_slab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_slab") },
    Block { id: 406, name: "roof_tiles_slab_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_slab") },
    Block { id: 407, name: "roof_tiles_vslab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_vslab") },
    Block { id: 408, name: "roof_tiles_vslab_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_vslab") },
    Block { id: 409, name: "roof_tiles_vslab_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_vslab") },
    Block { id: 410, name: "roof_tiles_vslab_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_vslab") },
    Block { id: 411, name: "slate_stairs", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 412, name: "slate_stairs_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 413, name: "slate_stairs_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 414, name: "slate_stairs_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 415, name: "slate_stairs_top", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 416, name: "slate_stairs_top_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 417, name: "slate_stairs_top_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 418, name: "slate_stairs_top_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("slate_stairs") },
    Block { id: 419, name: "slate_slab", shape: Shape::Deco, hardness: 0.66, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("slate_slab") },
    Block { id: 420, name: "slate_slab_top", shape: Shape::Deco, hardness: 0.66, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("slate_slab") },
    Block { id: 421, name: "slate_vslab", shape: Shape::Deco, hardness: 0.66, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("slate_vslab") },
    Block { id: 422, name: "slate_vslab_1", shape: Shape::Deco, hardness: 0.66, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("slate_vslab") },
    Block { id: 423, name: "slate_vslab_2", shape: Shape::Deco, hardness: 0.66, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("slate_vslab") },
    Block { id: 424, name: "slate_vslab_3", shape: Shape::Deco, hardness: 0.66, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("slate_vslab") },
    Block { id: 425, name: "copper_roof_stairs", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 426, name: "copper_roof_stairs_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 427, name: "copper_roof_stairs_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 428, name: "copper_roof_stairs_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 429, name: "copper_roof_stairs_top", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 430, name: "copper_roof_stairs_top_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 431, name: "copper_roof_stairs_top_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 432, name: "copper_roof_stairs_top_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("copper_roof_stairs") },
    Block { id: 433, name: "copper_roof_slab", shape: Shape::Deco, hardness: 0.84, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("copper_roof_slab") },
    Block { id: 434, name: "copper_roof_slab_top", shape: Shape::Deco, hardness: 0.84, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("copper_roof_slab") },
    Block { id: 435, name: "copper_roof_vslab", shape: Shape::Deco, hardness: 0.84, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("copper_roof_vslab") },
    Block { id: 436, name: "copper_roof_vslab_1", shape: Shape::Deco, hardness: 0.84, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("copper_roof_vslab") },
    Block { id: 437, name: "copper_roof_vslab_2", shape: Shape::Deco, hardness: 0.84, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("copper_roof_vslab") },
    Block { id: 438, name: "copper_roof_vslab_3", shape: Shape::Deco, hardness: 0.84, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("copper_roof_vslab") },
    Block { id: 439, name: "plaster_stairs", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 440, name: "plaster_stairs_1", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 441, name: "plaster_stairs_2", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 442, name: "plaster_stairs_3", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 443, name: "plaster_stairs_top", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 444, name: "plaster_stairs_top_1", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 445, name: "plaster_stairs_top_2", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 446, name: "plaster_stairs_top_3", shape: Shape::Deco, hardness: 0.7, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("plaster_stairs") },
    Block { id: 447, name: "plaster_slab", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_slab") },
    Block { id: 448, name: "plaster_slab_top", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_slab") },
    Block { id: 449, name: "plaster_vslab", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_vslab") },
    Block { id: 450, name: "plaster_vslab_1", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_vslab") },
    Block { id: 451, name: "plaster_vslab_2", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_vslab") },
    Block { id: 452, name: "plaster_vslab_3", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_vslab") },
    Block { id: 453, name: "timber_stairs", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 454, name: "timber_stairs_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 455, name: "timber_stairs_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 456, name: "timber_stairs_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 457, name: "timber_stairs_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 458, name: "timber_stairs_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 459, name: "timber_stairs_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 460, name: "timber_stairs_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("timber_stairs") },
    Block { id: 461, name: "timber_slab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("timber_slab") },
    Block { id: 462, name: "timber_slab_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("timber_slab") },
    Block { id: 463, name: "timber_vslab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("timber_vslab") },
    Block { id: 464, name: "timber_vslab_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("timber_vslab") },
    Block { id: 465, name: "timber_vslab_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("timber_vslab") },
    Block { id: 466, name: "timber_vslab_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("timber_vslab") },
    Block { id: 467, name: "limestone_masonry_stairs", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 468, name: "limestone_masonry_stairs_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 469, name: "limestone_masonry_stairs_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 470, name: "limestone_masonry_stairs_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 471, name: "limestone_masonry_stairs_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 472, name: "limestone_masonry_stairs_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 473, name: "limestone_masonry_stairs_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 474, name: "limestone_masonry_stairs_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_masonry_stairs") },
    Block { id: 475, name: "limestone_masonry_slab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_slab") },
    Block { id: 476, name: "limestone_masonry_slab_top", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_slab") },
    Block { id: 477, name: "limestone_masonry_vslab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_vslab") },
    Block { id: 478, name: "limestone_masonry_vslab_1", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_vslab") },
    Block { id: 479, name: "limestone_masonry_vslab_2", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_vslab") },
    Block { id: 480, name: "limestone_masonry_vslab_3", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_vslab") },
    Block { id: 481, name: "rubble_wall_stairs", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 482, name: "rubble_wall_stairs_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 483, name: "rubble_wall_stairs_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 484, name: "rubble_wall_stairs_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 485, name: "rubble_wall_stairs_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 486, name: "rubble_wall_stairs_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 487, name: "rubble_wall_stairs_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 488, name: "rubble_wall_stairs_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("rubble_wall_stairs") },
    Block { id: 489, name: "rubble_wall_slab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("rubble_wall_slab") },
    Block { id: 490, name: "rubble_wall_slab_top", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("rubble_wall_slab") },
    Block { id: 491, name: "rubble_wall_vslab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("rubble_wall_vslab") },
    Block { id: 492, name: "rubble_wall_vslab_1", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("rubble_wall_vslab") },
    Block { id: 493, name: "rubble_wall_vslab_2", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("rubble_wall_vslab") },
    Block { id: 494, name: "rubble_wall_vslab_3", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("rubble_wall_vslab") },
    Block { id: 495, name: "mossy_roof_tiles_stairs", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 496, name: "mossy_roof_tiles_stairs_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 497, name: "mossy_roof_tiles_stairs_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 498, name: "mossy_roof_tiles_stairs_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 499, name: "mossy_roof_tiles_stairs_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 500, name: "mossy_roof_tiles_stairs_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 501, name: "mossy_roof_tiles_stairs_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 502, name: "mossy_roof_tiles_stairs_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("mossy_roof_tiles_stairs") },
    Block { id: 503, name: "mossy_roof_tiles_slab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("mossy_roof_tiles_slab") },
    Block { id: 504, name: "mossy_roof_tiles_slab_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("mossy_roof_tiles_slab") },
    Block { id: 505, name: "mossy_roof_tiles_vslab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("mossy_roof_tiles_vslab") },
    Block { id: 506, name: "mossy_roof_tiles_vslab_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("mossy_roof_tiles_vslab") },
    Block { id: 507, name: "mossy_roof_tiles_vslab_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("mossy_roof_tiles_vslab") },
    Block { id: 508, name: "mossy_roof_tiles_vslab_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("mossy_roof_tiles_vslab") },
    Block { id: 509, name: "barn_boards_stairs", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 510, name: "barn_boards_stairs_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 511, name: "barn_boards_stairs_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 512, name: "barn_boards_stairs_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 513, name: "barn_boards_stairs_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 514, name: "barn_boards_stairs_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 515, name: "barn_boards_stairs_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 516, name: "barn_boards_stairs_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "wood", drop: Some("barn_boards_stairs") },
    Block { id: 517, name: "barn_boards_slab", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("barn_boards_slab") },
    Block { id: 518, name: "barn_boards_slab_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("barn_boards_slab") },
    Block { id: 519, name: "barn_boards_vslab", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("barn_boards_vslab") },
    Block { id: 520, name: "barn_boards_vslab_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("barn_boards_vslab") },
    Block { id: 521, name: "barn_boards_vslab_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("barn_boards_vslab") },
    Block { id: 522, name: "barn_boards_vslab_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("barn_boards_vslab") },
    Block { id: 523, name: "roof_tiles_slope", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 524, name: "roof_tiles_slope_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 525, name: "roof_tiles_slope_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 526, name: "roof_tiles_slope_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 527, name: "roof_tiles_slope_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 528, name: "roof_tiles_slope_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 529, name: "roof_tiles_slope_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 530, name: "roof_tiles_slope_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_slope") },
    Block { id: 531, name: "roof_tiles_corner", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 532, name: "roof_tiles_corner_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 533, name: "roof_tiles_corner_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 534, name: "roof_tiles_corner_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 535, name: "roof_tiles_corner_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 536, name: "roof_tiles_corner_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 537, name: "roof_tiles_corner_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 538, name: "roof_tiles_corner_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_corner") },
    Block { id: 539, name: "roof_tiles_valley", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 540, name: "roof_tiles_valley_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 541, name: "roof_tiles_valley_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 542, name: "roof_tiles_valley_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 543, name: "roof_tiles_valley_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 544, name: "roof_tiles_valley_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 545, name: "roof_tiles_valley_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 546, name: "roof_tiles_valley_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_valley") },
    Block { id: 547, name: "roof_tiles_ridge", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_ridge") },
    Block { id: 548, name: "roof_tiles_ridge_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_ridge") },
    Block { id: 549, name: "roof_tiles_ridge_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_ridge") },
    Block { id: 550, name: "roof_tiles_ridge_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_ridge") },
    Block { id: 551, name: "roof_tiles_peak", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_peak") },
    Block { id: 552, name: "roof_tiles_peak_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_peak") },
    Block { id: 553, name: "slate_slope", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 554, name: "slate_slope_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 555, name: "slate_slope_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 556, name: "slate_slope_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 557, name: "slate_slope_top", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 558, name: "slate_slope_top_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 559, name: "slate_slope_top_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 560, name: "slate_slope_top_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_slope") },
    Block { id: 561, name: "slate_corner", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 562, name: "slate_corner_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 563, name: "slate_corner_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 564, name: "slate_corner_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 565, name: "slate_corner_top", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 566, name: "slate_corner_top_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 567, name: "slate_corner_top_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 568, name: "slate_corner_top_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_corner") },
    Block { id: 569, name: "slate_valley", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 570, name: "slate_valley_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 571, name: "slate_valley_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 572, name: "slate_valley_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 573, name: "slate_valley_top", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 574, name: "slate_valley_top_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 575, name: "slate_valley_top_2", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 576, name: "slate_valley_top_3", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_valley") },
    Block { id: 577, name: "slate_ridge", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_ridge") },
    Block { id: 578, name: "slate_ridge_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_ridge") },
    Block { id: 579, name: "slate_ridge_top", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_ridge") },
    Block { id: 580, name: "slate_ridge_top_1", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_ridge") },
    Block { id: 581, name: "slate_peak", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_peak") },
    Block { id: 582, name: "slate_peak_top", shape: Shape::Deco, hardness: 1.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("slate_peak") },
    Block { id: 583, name: "mossy_roof_tiles_slope", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 584, name: "mossy_roof_tiles_slope_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 585, name: "mossy_roof_tiles_slope_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 586, name: "mossy_roof_tiles_slope_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 587, name: "mossy_roof_tiles_slope_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 588, name: "mossy_roof_tiles_slope_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 589, name: "mossy_roof_tiles_slope_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 590, name: "mossy_roof_tiles_slope_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_slope") },
    Block { id: 591, name: "mossy_roof_tiles_corner", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 592, name: "mossy_roof_tiles_corner_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 593, name: "mossy_roof_tiles_corner_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 594, name: "mossy_roof_tiles_corner_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 595, name: "mossy_roof_tiles_corner_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 596, name: "mossy_roof_tiles_corner_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 597, name: "mossy_roof_tiles_corner_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 598, name: "mossy_roof_tiles_corner_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_corner") },
    Block { id: 599, name: "mossy_roof_tiles_valley", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 600, name: "mossy_roof_tiles_valley_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 601, name: "mossy_roof_tiles_valley_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 602, name: "mossy_roof_tiles_valley_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 603, name: "mossy_roof_tiles_valley_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 604, name: "mossy_roof_tiles_valley_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 605, name: "mossy_roof_tiles_valley_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 606, name: "mossy_roof_tiles_valley_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_valley") },
    Block { id: 607, name: "mossy_roof_tiles_ridge", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_ridge") },
    Block { id: 608, name: "mossy_roof_tiles_ridge_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_ridge") },
    Block { id: 609, name: "mossy_roof_tiles_ridge_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_ridge") },
    Block { id: 610, name: "mossy_roof_tiles_ridge_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_ridge") },
    Block { id: 611, name: "mossy_roof_tiles_peak", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_peak") },
    Block { id: 612, name: "mossy_roof_tiles_peak_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("mossy_roof_tiles_peak") },
    Block { id: 613, name: "shingles_slope", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 614, name: "shingles_slope_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 615, name: "shingles_slope_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 616, name: "shingles_slope_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 617, name: "shingles_slope_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 618, name: "shingles_slope_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 619, name: "shingles_slope_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 620, name: "shingles_slope_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_slope") },
    Block { id: 621, name: "shingles_corner", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 622, name: "shingles_corner_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 623, name: "shingles_corner_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 624, name: "shingles_corner_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 625, name: "shingles_corner_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 626, name: "shingles_corner_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 627, name: "shingles_corner_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 628, name: "shingles_corner_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_corner") },
    Block { id: 629, name: "shingles_valley", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 630, name: "shingles_valley_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 631, name: "shingles_valley_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 632, name: "shingles_valley_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 633, name: "shingles_valley_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 634, name: "shingles_valley_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 635, name: "shingles_valley_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 636, name: "shingles_valley_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_valley") },
    Block { id: 637, name: "shingles_ridge", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_ridge") },
    Block { id: 638, name: "shingles_ridge_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_ridge") },
    Block { id: 639, name: "shingles_ridge_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_ridge") },
    Block { id: 640, name: "shingles_ridge_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_ridge") },
    Block { id: 641, name: "shingles_peak", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_peak") },
    Block { id: 642, name: "shingles_peak_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("shingles_peak") },
    Block { id: 643, name: "thatch_slope", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 644, name: "thatch_slope_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 645, name: "thatch_slope_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 646, name: "thatch_slope_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 647, name: "thatch_slope_top", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 648, name: "thatch_slope_top_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 649, name: "thatch_slope_top_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 650, name: "thatch_slope_top_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_slope") },
    Block { id: 651, name: "thatch_corner", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 652, name: "thatch_corner_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 653, name: "thatch_corner_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 654, name: "thatch_corner_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 655, name: "thatch_corner_top", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 656, name: "thatch_corner_top_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 657, name: "thatch_corner_top_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 658, name: "thatch_corner_top_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_corner") },
    Block { id: 659, name: "thatch_valley", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 660, name: "thatch_valley_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 661, name: "thatch_valley_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 662, name: "thatch_valley_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 663, name: "thatch_valley_top", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 664, name: "thatch_valley_top_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 665, name: "thatch_valley_top_2", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 666, name: "thatch_valley_top_3", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_valley") },
    Block { id: 667, name: "thatch_ridge", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_ridge") },
    Block { id: 668, name: "thatch_ridge_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_ridge") },
    Block { id: 669, name: "thatch_ridge_top", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_ridge") },
    Block { id: 670, name: "thatch_ridge_top_1", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_ridge") },
    Block { id: 671, name: "thatch_peak", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_peak") },
    Block { id: 672, name: "thatch_peak_top", shape: Shape::Deco, hardness: 0.35, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("thatch_peak") },
    Block { id: 673, name: "copper_roof_slope", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 674, name: "copper_roof_slope_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 675, name: "copper_roof_slope_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 676, name: "copper_roof_slope_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 677, name: "copper_roof_slope_top", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 678, name: "copper_roof_slope_top_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 679, name: "copper_roof_slope_top_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 680, name: "copper_roof_slope_top_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_slope") },
    Block { id: 681, name: "copper_roof_corner", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 682, name: "copper_roof_corner_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 683, name: "copper_roof_corner_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 684, name: "copper_roof_corner_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 685, name: "copper_roof_corner_top", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 686, name: "copper_roof_corner_top_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 687, name: "copper_roof_corner_top_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 688, name: "copper_roof_corner_top_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_corner") },
    Block { id: 689, name: "copper_roof_valley", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 690, name: "copper_roof_valley_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 691, name: "copper_roof_valley_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 692, name: "copper_roof_valley_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 693, name: "copper_roof_valley_top", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 694, name: "copper_roof_valley_top_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 695, name: "copper_roof_valley_top_2", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 696, name: "copper_roof_valley_top_3", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_valley") },
    Block { id: 697, name: "copper_roof_ridge", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_ridge") },
    Block { id: 698, name: "copper_roof_ridge_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_ridge") },
    Block { id: 699, name: "copper_roof_ridge_top", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_ridge") },
    Block { id: 700, name: "copper_roof_ridge_top_1", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_ridge") },
    Block { id: 701, name: "copper_roof_peak", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_peak") },
    Block { id: 702, name: "copper_roof_peak_top", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("copper_roof_peak") },
    Block { id: 703, name: "planks_slope", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 704, name: "planks_slope_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 705, name: "planks_slope_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 706, name: "planks_slope_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 707, name: "planks_slope_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 708, name: "planks_slope_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 709, name: "planks_slope_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 710, name: "planks_slope_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_slope") },
    Block { id: 711, name: "planks_corner", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 712, name: "planks_corner_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 713, name: "planks_corner_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 714, name: "planks_corner_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 715, name: "planks_corner_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 716, name: "planks_corner_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 717, name: "planks_corner_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 718, name: "planks_corner_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_corner") },
    Block { id: 719, name: "planks_valley", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 720, name: "planks_valley_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 721, name: "planks_valley_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 722, name: "planks_valley_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 723, name: "planks_valley_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 724, name: "planks_valley_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 725, name: "planks_valley_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 726, name: "planks_valley_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_valley") },
    Block { id: 727, name: "planks_ridge", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_ridge") },
    Block { id: 728, name: "planks_ridge_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_ridge") },
    Block { id: 729, name: "planks_ridge_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_ridge") },
    Block { id: 730, name: "planks_ridge_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_ridge") },
    Block { id: 731, name: "planks_peak", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_peak") },
    Block { id: 732, name: "planks_peak_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "wood", drop: Some("planks_peak") },
    Block { id: 733, name: "turf_slope", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 734, name: "turf_slope_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 735, name: "turf_slope_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 736, name: "turf_slope_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 737, name: "turf_slope_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 738, name: "turf_slope_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 739, name: "turf_slope_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 740, name: "turf_slope_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_slope") },
    Block { id: 741, name: "turf_corner", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 742, name: "turf_corner_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 743, name: "turf_corner_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 744, name: "turf_corner_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 745, name: "turf_corner_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 746, name: "turf_corner_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 747, name: "turf_corner_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 748, name: "turf_corner_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_corner") },
    Block { id: 749, name: "turf_valley", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 750, name: "turf_valley_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 751, name: "turf_valley_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 752, name: "turf_valley_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 753, name: "turf_valley_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 754, name: "turf_valley_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 755, name: "turf_valley_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 756, name: "turf_valley_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_valley") },
    Block { id: 757, name: "turf_ridge", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_ridge") },
    Block { id: 758, name: "turf_ridge_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_ridge") },
    Block { id: 759, name: "turf_ridge_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_ridge") },
    Block { id: 760, name: "turf_ridge_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_ridge") },
    Block { id: 761, name: "turf_peak", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_peak") },
    Block { id: 762, name: "turf_peak_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "foliage", drop: Some("turf_peak") },
    Block { id: 763, name: "turf_stairs", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 764, name: "turf_stairs_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 765, name: "turf_stairs_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 766, name: "turf_stairs_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 767, name: "turf_stairs_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 768, name: "turf_stairs_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 769, name: "turf_stairs_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 770, name: "turf_stairs_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "foliage", drop: Some("turf_stairs") },
    Block { id: 771, name: "turf_slab", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "foliage", drop: Some("turf_slab") },
    Block { id: 772, name: "turf_slab_top", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "foliage", drop: Some("turf_slab") },
    Block { id: 773, name: "turf_vslab", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "foliage", drop: Some("turf_vslab") },
    Block { id: 774, name: "turf_vslab_1", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "foliage", drop: Some("turf_vslab") },
    Block { id: 775, name: "turf_vslab_2", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "foliage", drop: Some("turf_vslab") },
    Block { id: 776, name: "turf_vslab_3", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "foliage", drop: Some("turf_vslab") },
    Block { id: 777, name: "chair", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chair"), cat: "wood", drop: Some("chair") },
    Block { id: 778, name: "chair@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chair"), cat: "wood", drop: Some("chair") },
    Block { id: 779, name: "chair@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chair"), cat: "wood", drop: Some("chair") },
    Block { id: 780, name: "chair@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chair"), cat: "wood", drop: Some("chair") },
    Block { id: 781, name: "bench", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bench"), cat: "wood", drop: Some("bench") },
    Block { id: 782, name: "bench@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bench"), cat: "wood", drop: Some("bench") },
    Block { id: 783, name: "bench@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bench"), cat: "wood", drop: Some("bench") },
    Block { id: 784, name: "bench@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bench"), cat: "wood", drop: Some("bench") },
    Block { id: 785, name: "armchair", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("armchair"), cat: "wood", drop: Some("armchair") },
    Block { id: 786, name: "armchair@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("armchair"), cat: "wood", drop: Some("armchair") },
    Block { id: 787, name: "armchair@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("armchair"), cat: "wood", drop: Some("armchair") },
    Block { id: 788, name: "armchair@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("armchair"), cat: "wood", drop: Some("armchair") },
    Block { id: 789, name: "throne", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("throne"), cat: "wood", drop: Some("throne") },
    Block { id: 790, name: "throne@1", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("throne"), cat: "wood", drop: Some("throne") },
    Block { id: 791, name: "throne@2", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("throne"), cat: "wood", drop: Some("throne") },
    Block { id: 792, name: "throne@3", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("throne"), cat: "wood", drop: Some("throne") },
    Block { id: 793, name: "cupboard", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cupboard"), cat: "wood", drop: Some("cupboard") },
    Block { id: 794, name: "cupboard@1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cupboard"), cat: "wood", drop: Some("cupboard") },
    Block { id: 795, name: "cupboard@2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cupboard"), cat: "wood", drop: Some("cupboard") },
    Block { id: 796, name: "cupboard@3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cupboard"), cat: "wood", drop: Some("cupboard") },
    Block { id: 797, name: "fireplace", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("fireplace"), cat: "wood", drop: Some("fireplace") },
    Block { id: 798, name: "fireplace@1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("fireplace"), cat: "wood", drop: Some("fireplace") },
    Block { id: 799, name: "fireplace@2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("fireplace"), cat: "wood", drop: Some("fireplace") },
    Block { id: 800, name: "fireplace@3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("fireplace"), cat: "wood", drop: Some("fireplace") },
    Block { id: 801, name: "loom", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("loom"), cat: "wood", drop: Some("loom") },
    Block { id: 802, name: "loom@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("loom"), cat: "wood", drop: Some("loom") },
    Block { id: 803, name: "loom@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("loom"), cat: "wood", drop: Some("loom") },
    Block { id: 804, name: "loom@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("loom"), cat: "wood", drop: Some("loom") },
    Block { id: 805, name: "spinning_wheel", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("spinning_wheel"), cat: "wood", drop: Some("spinning_wheel") },
    Block { id: 806, name: "spinning_wheel@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("spinning_wheel"), cat: "wood", drop: Some("spinning_wheel") },
    Block { id: 807, name: "spinning_wheel@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("spinning_wheel"), cat: "wood", drop: Some("spinning_wheel") },
    Block { id: 808, name: "spinning_wheel@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("spinning_wheel"), cat: "wood", drop: Some("spinning_wheel") },
    Block { id: 809, name: "grindstone", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grindstone"), cat: "wood", drop: Some("grindstone") },
    Block { id: 810, name: "grindstone@1", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grindstone"), cat: "wood", drop: Some("grindstone") },
    Block { id: 811, name: "grindstone@2", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grindstone"), cat: "wood", drop: Some("grindstone") },
    Block { id: 812, name: "grindstone@3", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grindstone"), cat: "wood", drop: Some("grindstone") },
    Block { id: 813, name: "signpost", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("signpost"), cat: "wood", drop: Some("signpost") },
    Block { id: 814, name: "signpost@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("signpost"), cat: "wood", drop: Some("signpost") },
    Block { id: 815, name: "signpost@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("signpost"), cat: "wood", drop: Some("signpost") },
    Block { id: 816, name: "signpost@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("signpost"), cat: "wood", drop: Some("signpost") },
    Block { id: 817, name: "painting", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("painting"), cat: "wood", drop: Some("painting") },
    Block { id: 818, name: "painting@1", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("painting"), cat: "wood", drop: Some("painting") },
    Block { id: 819, name: "painting@2", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("painting"), cat: "wood", drop: Some("painting") },
    Block { id: 820, name: "painting@3", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("painting"), cat: "wood", drop: Some("painting") },
    Block { id: 821, name: "banner_red", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_red"), cat: "wood", drop: Some("banner_red") },
    Block { id: 822, name: "banner_red@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_red"), cat: "wood", drop: Some("banner_red") },
    Block { id: 823, name: "banner_red@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_red"), cat: "wood", drop: Some("banner_red") },
    Block { id: 824, name: "banner_red@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_red"), cat: "wood", drop: Some("banner_red") },
    Block { id: 825, name: "banner_blue", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_blue"), cat: "wood", drop: Some("banner_blue") },
    Block { id: 826, name: "banner_blue@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_blue"), cat: "wood", drop: Some("banner_blue") },
    Block { id: 827, name: "banner_blue@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_blue"), cat: "wood", drop: Some("banner_blue") },
    Block { id: 828, name: "banner_blue@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_blue"), cat: "wood", drop: Some("banner_blue") },
    Block { id: 829, name: "banner_green", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_green"), cat: "wood", drop: Some("banner_green") },
    Block { id: 830, name: "banner_green@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_green"), cat: "wood", drop: Some("banner_green") },
    Block { id: 831, name: "banner_green@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_green"), cat: "wood", drop: Some("banner_green") },
    Block { id: 832, name: "banner_green@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_green"), cat: "wood", drop: Some("banner_green") },
    Block { id: 833, name: "banner_gold", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_gold"), cat: "wood", drop: Some("banner_gold") },
    Block { id: 834, name: "banner_gold@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_gold"), cat: "wood", drop: Some("banner_gold") },
    Block { id: 835, name: "banner_gold@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_gold"), cat: "wood", drop: Some("banner_gold") },
    Block { id: 836, name: "banner_gold@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_gold"), cat: "wood", drop: Some("banner_gold") },
    Block { id: 837, name: "weapon_rack", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("weapon_rack"), cat: "wood", drop: Some("weapon_rack") },
    Block { id: 838, name: "weapon_rack@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("weapon_rack"), cat: "wood", drop: Some("weapon_rack") },
    Block { id: 839, name: "weapon_rack@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("weapon_rack"), cat: "wood", drop: Some("weapon_rack") },
    Block { id: 840, name: "weapon_rack@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("weapon_rack"), cat: "wood", drop: Some("weapon_rack") },
    Block { id: 841, name: "wall_sconce", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("wall_sconce"), cat: "wood", drop: Some("wall_sconce") },
    Block { id: 842, name: "wall_sconce@1", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("wall_sconce"), cat: "wood", drop: Some("wall_sconce") },
    Block { id: 843, name: "wall_sconce@2", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("wall_sconce"), cat: "wood", drop: Some("wall_sconce") },
    Block { id: 844, name: "wall_sconce@3", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("wall_sconce"), cat: "wood", drop: Some("wall_sconce") },
    Block { id: 845, name: "curtain", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("curtain"), cat: "wood", drop: Some("curtain") },
    Block { id: 846, name: "curtain@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("curtain"), cat: "wood", drop: Some("curtain") },
    Block { id: 847, name: "curtain@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("curtain"), cat: "wood", drop: Some("curtain") },
    Block { id: 848, name: "curtain@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("curtain"), cat: "wood", drop: Some("curtain") },
    Block { id: 849, name: "wall_shelf", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_shelf"), cat: "wood", drop: Some("wall_shelf") },
    Block { id: 850, name: "wall_shelf@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_shelf"), cat: "wood", drop: Some("wall_shelf") },
    Block { id: 851, name: "wall_shelf@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_shelf"), cat: "wood", drop: Some("wall_shelf") },
    Block { id: 852, name: "wall_shelf@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_shelf"), cat: "wood", drop: Some("wall_shelf") },
    Block { id: 853, name: "table", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("table"), cat: "wood", drop: Some("table") },
    Block { id: 854, name: "round_table", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("round_table"), cat: "wood", drop: Some("round_table") },
    Block { id: 855, name: "stool", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stool"), cat: "wood", drop: Some("stool") },
    Block { id: 856, name: "candle", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 9, tint: [1.0,1.0,1.0], model: Some("candle"), cat: "wood", drop: Some("candle") },
    Block { id: 857, name: "candelabra", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 12, tint: [1.0,1.0,1.0], model: Some("candelabra"), cat: "wood", drop: Some("candelabra") },
    Block { id: 858, name: "chandelier", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 14, tint: [1.0,1.0,1.0], model: Some("chandelier"), cat: "wood", drop: Some("chandelier") },
    Block { id: 859, name: "brazier", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 14, tint: [1.0,1.0,1.0], model: Some("brazier"), cat: "wood", drop: Some("brazier") },
    Block { id: 860, name: "sack", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sack"), cat: "wood", drop: Some("sack") },
    Block { id: 861, name: "amphora", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("amphora"), cat: "wood", drop: Some("amphora") },
    Block { id: 862, name: "flower_pot", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("flower_pot"), cat: "wood", drop: Some("flower_pot") },
    Block { id: 863, name: "potted_fern", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("potted_fern"), cat: "wood", drop: Some("potted_fern") },
    Block { id: 864, name: "cauldron", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cauldron"), cat: "wood", drop: Some("cauldron") },
    Block { id: 865, name: "bucket", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bucket"), cat: "wood", drop: Some("bucket") },
    Block { id: 866, name: "log_pile", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("log_pile"), cat: "wood", drop: Some("log_pile") },
    Block { id: 867, name: "carpet_red", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carpet_red"), cat: "wood", drop: Some("carpet_red") },
    Block { id: 868, name: "carpet_blue", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carpet_blue"), cat: "wood", drop: Some("carpet_blue") },
    Block { id: 869, name: "carpet_green", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carpet_green"), cat: "wood", drop: Some("carpet_green") },
    Block { id: 870, name: "iron_bars", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_bars"), cat: "rock", drop: Some("iron_bars") },
    Block { id: 871, name: "books_pile", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("books_pile"), cat: "wood", drop: Some("books_pile") },
    Block { id: 872, name: "bottles", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bottles"), cat: "wood", drop: Some("bottles") },
    Block { id: 873, name: "beehive", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("beehive"), cat: "wood", drop: Some("beehive") },
    Block { id: 874, name: "cheese", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cheese"), cat: "wood", drop: Some("cheese") },
    Block { id: 875, name: "bread_basket", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bread_basket"), cat: "wood", drop: Some("bread_basket") },
    Block { id: 876, name: "torch_wall", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("torch_wall"), cat: "light", drop: Some("torch") },
    Block { id: 877, name: "torch_wall@1", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("torch_wall"), cat: "light", drop: Some("torch") },
    Block { id: 878, name: "torch_wall@2", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("torch_wall"), cat: "light", drop: Some("torch") },
    Block { id: 879, name: "torch_wall@3", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("torch_wall"), cat: "light", drop: Some("torch") },
    Block { id: 880, name: "bed@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed"), cat: "wood", drop: Some("bed") },
    Block { id: 881, name: "bed@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed"), cat: "wood", drop: Some("bed") },
    Block { id: 882, name: "bed@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed"), cat: "wood", drop: Some("bed") },
    Block { id: 883, name: "bed_foot", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed_foot"), cat: "wood", drop: Some("bed") },
    Block { id: 884, name: "bed_foot@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed_foot"), cat: "wood", drop: Some("bed") },
    Block { id: 885, name: "bed_foot@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed_foot"), cat: "wood", drop: Some("bed") },
    Block { id: 886, name: "bed_foot@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bed_foot"), cat: "wood", drop: Some("bed") },
    Block { id: 887, name: "chest_open", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest_open"), cat: "wood", drop: Some("chest") },
    Block { id: 888, name: "chest@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest"), cat: "wood", drop: Some("chest") },
    Block { id: 889, name: "chest_open@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest_open"), cat: "wood", drop: Some("chest") },
    Block { id: 890, name: "chest@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest"), cat: "wood", drop: Some("chest") },
    Block { id: 891, name: "chest_open@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest_open"), cat: "wood", drop: Some("chest") },
    Block { id: 892, name: "chest@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest"), cat: "wood", drop: Some("chest") },
    Block { id: 893, name: "chest_open@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chest_open"), cat: "wood", drop: Some("chest") },
    Block { id: 894, name: "furnace_lit", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 14, tint: [1.0,1.0,1.0], model: Some("furnace"), cat: "rock", drop: Some("furnace") },
    Block { id: 895, name: "edelweiss", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("edelweiss"), cat: "decor", drop: None },
    Block { id: 896, name: "gentian", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("gentian"), cat: "decor", drop: None },
    Block { id: 897, name: "seagrass", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("seagrass"), cat: "decor", drop: None },
    Block { id: 898, name: "kelp", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("kelp"), cat: "decor", drop: None },
    Block { id: 899, name: "kelp_top", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("kelp_top"), cat: "decor", drop: None },
    Block { id: 900, name: "coral", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("coral"), cat: "decor", drop: None },
    Block { id: 901, name: "coral_fan", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("coral_fan"), cat: "decor", drop: None },
    Block { id: 902, name: "shell", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shell"), cat: "decor", drop: Some("shell") },
    Block { id: 903, name: "marram", shape: Shape::Deco, hardness: 0.02, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("marram"), cat: "decor", drop: None },
    Block { id: 904, name: "coral_block_red", shape: Shape::Cube, hardness: 0.9, faces: [344,344,344], dir_faces: [344,344,344,344], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.06,0.44,0.4], model: None, cat: "rock", drop: Some("coral_block_red") },
    Block { id: 905, name: "coral_block_orange", shape: Shape::Cube, hardness: 0.9, faces: [344,344,344], dir_faces: [344,344,344,344], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.1,0.62,0.26], model: None, cat: "rock", drop: Some("coral_block_orange") },
    Block { id: 906, name: "coral_block_purple", shape: Shape::Cube, hardness: 0.9, faces: [344,344,344], dir_faces: [344,344,344,344], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.78,0.4,0.94], model: None, cat: "rock", drop: Some("coral_block_purple") },
    Block { id: 907, name: "coral_block_yellow", shape: Shape::Cube, hardness: 0.9, faces: [344,344,344], dir_faces: [344,344,344,344], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.1,0.94,0.42], model: None, cat: "rock", drop: Some("coral_block_yellow") },
    Block { id: 908, name: "coral_block_blue", shape: Shape::Cube, hardness: 0.9, faces: [344,344,344], dir_faces: [344,344,344,344], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.4,0.8,0.98], model: None, cat: "rock", drop: Some("coral_block_blue") },
    Block { id: 909, name: "wreck_planks", shape: Shape::Cube, hardness: 0.8, faces: [348,348,348], dir_faces: [348,348,348,348], grain: [0,2,2,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("wreck_planks") },
    Block { id: 910, name: "wall_clock", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_clock"), cat: "wood", drop: Some("wall_clock") },
    Block { id: 911, name: "wall_clock@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_clock"), cat: "wood", drop: Some("wall_clock") },
    Block { id: 912, name: "wall_clock@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_clock"), cat: "wood", drop: Some("wall_clock") },
    Block { id: 913, name: "wall_clock@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_clock"), cat: "wood", drop: Some("wall_clock") },
    Block { id: 914, name: "hides", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hides"), cat: "wood", drop: Some("hides") },
    Block { id: 915, name: "hides@1", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hides"), cat: "wood", drop: Some("hides") },
    Block { id: 916, name: "hides@2", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hides"), cat: "wood", drop: Some("hides") },
    Block { id: 917, name: "hides@3", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hides"), cat: "wood", drop: Some("hides") },
    Block { id: 918, name: "sawhorse", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sawhorse"), cat: "wood", drop: Some("sawhorse") },
    Block { id: 919, name: "sawhorse@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sawhorse"), cat: "wood", drop: Some("sawhorse") },
    Block { id: 920, name: "sawhorse@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sawhorse"), cat: "wood", drop: Some("sawhorse") },
    Block { id: 921, name: "sawhorse@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sawhorse"), cat: "wood", drop: Some("sawhorse") },
    Block { id: 922, name: "bell", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bell"), cat: "rock", drop: Some("bell") },
    Block { id: 923, name: "chain", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chain"), cat: "rock", drop: Some("chain") },
    Block { id: 924, name: "cross", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cross"), cat: "rock", drop: Some("cross") },
    Block { id: 925, name: "flag", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("flag"), cat: "wood", drop: Some("flag") },
    Block { id: 926, name: "tanning_vat", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tanning_vat"), cat: "rock", drop: Some("tanning_vat") },
    Block { id: 927, name: "lime_vat", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lime_vat"), cat: "rock", drop: Some("lime_vat") },
    Block { id: 928, name: "chopping_block", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chopping_block"), cat: "wood", drop: Some("chopping_block") },
    Block { id: 929, name: "cart", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cart"), cat: "wood", drop: Some("cart") },
    Block { id: 930, name: "cart@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cart"), cat: "wood", drop: Some("cart") },
    Block { id: 931, name: "cart@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cart"), cat: "wood", drop: Some("cart") },
    Block { id: 932, name: "cart@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cart"), cat: "wood", drop: Some("cart") },
    Block { id: 933, name: "trough", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trough"), cat: "wood", drop: Some("trough") },
    Block { id: 934, name: "trough@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trough"), cat: "wood", drop: Some("trough") },
    Block { id: 935, name: "trough@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trough"), cat: "wood", drop: Some("trough") },
    Block { id: 936, name: "trough@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("trough"), cat: "wood", drop: Some("trough") },
    Block { id: 937, name: "tool_rack", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tool_rack"), cat: "wood", drop: Some("tool_rack") },
    Block { id: 938, name: "tool_rack@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tool_rack"), cat: "wood", drop: Some("tool_rack") },
    Block { id: 939, name: "tool_rack@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tool_rack"), cat: "wood", drop: Some("tool_rack") },
    Block { id: 940, name: "tool_rack@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tool_rack"), cat: "wood", drop: Some("tool_rack") },
    Block { id: 941, name: "coal_heap", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("coal_heap"), cat: "rock", drop: Some("charcoal") },
    Block { id: 942, name: "fishing_net", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fishing_net"), cat: "wood", drop: Some("fishing_net") },
    Block { id: 943, name: "fishing_net@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fishing_net"), cat: "wood", drop: Some("fishing_net") },
    Block { id: 944, name: "fishing_net@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fishing_net"), cat: "wood", drop: Some("fishing_net") },
    Block { id: 945, name: "fishing_net@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fishing_net"), cat: "wood", drop: Some("fishing_net") },
    Block { id: 946, name: "fish_rack", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fish_rack"), cat: "wood", drop: Some("fish_rack") },
    Block { id: 947, name: "fish_rack@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fish_rack"), cat: "wood", drop: Some("fish_rack") },
    Block { id: 948, name: "fish_rack@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fish_rack"), cat: "wood", drop: Some("fish_rack") },
    Block { id: 949, name: "fish_rack@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fish_rack"), cat: "wood", drop: Some("fish_rack") },
    Block { id: 950, name: "anchor", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("anchor"), cat: "wood", drop: Some("anchor") },
    Block { id: 951, name: "anchor@1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("anchor"), cat: "wood", drop: Some("anchor") },
    Block { id: 952, name: "anchor@2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("anchor"), cat: "wood", drop: Some("anchor") },
    Block { id: 953, name: "anchor@3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("anchor"), cat: "wood", drop: Some("anchor") },
    Block { id: 954, name: "oars", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("oars"), cat: "wood", drop: Some("oars") },
    Block { id: 955, name: "oars@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("oars"), cat: "wood", drop: Some("oars") },
    Block { id: 956, name: "oars@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("oars"), cat: "wood", drop: Some("oars") },
    Block { id: 957, name: "oars@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("oars"), cat: "wood", drop: Some("oars") },
    Block { id: 958, name: "rope_rail", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rope_rail"), cat: "wood", drop: Some("rope_rail") },
    Block { id: 959, name: "rope_rail@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rope_rail"), cat: "wood", drop: Some("rope_rail") },
    Block { id: 960, name: "rope_rail@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rope_rail"), cat: "wood", drop: Some("rope_rail") },
    Block { id: 961, name: "rope_rail@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rope_rail"), cat: "wood", drop: Some("rope_rail") },
    Block { id: 962, name: "sail", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sail"), cat: "wood", drop: Some("sail") },
    Block { id: 963, name: "sail@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sail"), cat: "wood", drop: Some("sail") },
    Block { id: 964, name: "sail@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sail"), cat: "wood", drop: Some("sail") },
    Block { id: 965, name: "sail@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sail"), cat: "wood", drop: Some("sail") },
    Block { id: 966, name: "boat_bench", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("boat_bench"), cat: "wood", drop: Some("boat_bench") },
    Block { id: 967, name: "boat_bench@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("boat_bench"), cat: "wood", drop: Some("boat_bench") },
    Block { id: 968, name: "boat_bench@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("boat_bench"), cat: "wood", drop: Some("boat_bench") },
    Block { id: 969, name: "boat_bench@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("boat_bench"), cat: "wood", drop: Some("boat_bench") },
    Block { id: 970, name: "creel", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("creel"), cat: "wood", drop: Some("creel") },
    Block { id: 971, name: "mooring_post", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("mooring_post"), cat: "wood", drop: Some("mooring_post") },
    Block { id: 972, name: "buoy", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("buoy"), cat: "wood", drop: Some("buoy") },
    Block { id: 973, name: "net_pile", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("net_pile"), cat: "wood", drop: Some("net_pile") },
    Block { id: 974, name: "pennant", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("pennant"), cat: "wood", drop: Some("pennant") },
    Block { id: 975, name: "fish_crate", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fish_crate"), cat: "wood", drop: Some("fish_crate") },
    Block { id: 976, name: "flowstone", shape: Shape::Cube, hardness: 1.3, faces: [376,376,376], dir_faces: [376,376,376,376], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("flowstone") },
    Block { id: 977, name: "dripstone_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("flowstone") },
    Block { id: 978, name: "dripstone_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("flowstone") },
    Block { id: 979, name: "dripstone_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("flowstone") },
    Block { id: 980, name: "dripstone_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("flowstone") },
    Block { id: 981, name: "dripstone_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("flowstone") },
    Block { id: 982, name: "dripstone_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("flowstone") },
    Block { id: 983, name: "basalt", shape: Shape::Cube, hardness: 1.8, faces: [380,380,380], dir_faces: [380,380,380,380], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("basalt") },
    Block { id: 984, name: "obsidian", shape: Shape::Cube, hardness: 6.0, faces: [384,384,384], dir_faces: [384,384,384,384], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("obsidian") },
    Block { id: 985, name: "lava", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 986, name: "magma", shape: Shape::Cube, hardness: 1.6, faces: [392,392,392], dir_faces: [392,392,392,392], grain: [0,0,0,0], solid: true, opaque: true, light: 9, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("magma") },
    Block { id: 987, name: "crystal_violet", shape: Shape::Cube, hardness: 1.2, faces: [396,396,396], dir_faces: [396,396,396,396], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("crystal_violet") },
    Block { id: 988, name: "crystal_blue", shape: Shape::Cube, hardness: 1.2, faces: [400,400,400], dir_faces: [400,400,400,400], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("crystal_blue") },
    Block { id: 989, name: "crystal_pink", shape: Shape::Cube, hardness: 1.2, faces: [404,404,404], dir_faces: [404,404,404,404], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("crystal_pink") },
    Block { id: 990, name: "crystal_white", shape: Shape::Cube, hardness: 1.2, faces: [408,408,408], dir_faces: [408,408,408,408], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("crystal_white") },
    Block { id: 991, name: "abyss_rock", shape: Shape::Cube, hardness: 2.2, faces: [412,412,412], dir_faces: [412,412,412,412], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("abyss_rock") },
    Block { id: 992, name: "glow_moss", shape: Shape::Cube, hardness: 0.6, faces: [416,416,416], dir_faces: [416,416,416,416], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("glow_moss") },
    Block { id: 993, name: "mycelium", shape: Shape::Cube, hardness: 0.6, faces: [420,8,420], dir_faces: [8,420,420,8], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("mycelium") },
    Block { id: 994, name: "mushroom_stem", shape: Shape::Cube, hardness: 0.6, faces: [424,424,424], dir_faces: [424,424,424,424], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("mushroom_stem") },
    Block { id: 995, name: "mushroom_cap_red", shape: Shape::Cube, hardness: 0.5, faces: [428,428,428], dir_faces: [428,428,428,428], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("mushroom_cap_red") },
    Block { id: 996, name: "mushroom_cap_violet", shape: Shape::Cube, hardness: 0.5, faces: [432,432,432], dir_faces: [432,432,432,432], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("mushroom_cap_violet") },
    Block { id: 997, name: "mushroom_cap_blue", shape: Shape::Cube, hardness: 0.5, faces: [436,436,436], dir_faces: [436,436,436,436], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("mushroom_cap_blue") },
    Block { id: 998, name: "mushroom_gills", shape: Shape::Cube, hardness: 0.4, faces: [440,440,440], dir_faces: [440,440,440,440], grain: [0,0,0,0], solid: true, opaque: true, light: 10, tint: [1.0,1.0,1.0], model: None, cat: "wood", drop: Some("mushroom_gills") },
    Block { id: 999, name: "ice_blue", shape: Shape::Cube, hardness: 0.8, faces: [444,444,444], dir_faces: [444,444,444,444], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "terrain", drop: Some("ice_blue") },
    Block { id: 1000, name: "oak_post", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post") },
    Block { id: 1001, name: "oak_post_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post") },
    Block { id: 1002, name: "oak_post_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post") },
    Block { id: 1003, name: "oak_post_diag", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_diag") },
    Block { id: 1004, name: "oak_post_diag_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_diag") },
    Block { id: 1005, name: "oak_post_diag_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_diag") },
    Block { id: 1006, name: "oak_post_diag_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_diag") },
    Block { id: 1007, name: "oak_post_diag_flat", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_diag") },
    Block { id: 1008, name: "oak_post_diag_flat_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_diag") },
    Block { id: 1009, name: "oak_post_angle", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1010, name: "oak_post_angle_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1011, name: "oak_post_angle_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1012, name: "oak_post_angle_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1013, name: "oak_post_angle_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1014, name: "oak_post_angle_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1015, name: "oak_post_angle_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1016, name: "oak_post_angle_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("oak_post_angle") },
    Block { id: 1017, name: "birch_post", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post") },
    Block { id: 1018, name: "birch_post_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post") },
    Block { id: 1019, name: "birch_post_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post") },
    Block { id: 1020, name: "birch_post_diag", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_diag") },
    Block { id: 1021, name: "birch_post_diag_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_diag") },
    Block { id: 1022, name: "birch_post_diag_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_diag") },
    Block { id: 1023, name: "birch_post_diag_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_diag") },
    Block { id: 1024, name: "birch_post_diag_flat", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_diag") },
    Block { id: 1025, name: "birch_post_diag_flat_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_diag") },
    Block { id: 1026, name: "birch_post_angle", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1027, name: "birch_post_angle_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1028, name: "birch_post_angle_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1029, name: "birch_post_angle_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1030, name: "birch_post_angle_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1031, name: "birch_post_angle_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1032, name: "birch_post_angle_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1033, name: "birch_post_angle_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("birch_post_angle") },
    Block { id: 1034, name: "beech_post", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post") },
    Block { id: 1035, name: "beech_post_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post") },
    Block { id: 1036, name: "beech_post_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post") },
    Block { id: 1037, name: "beech_post_diag", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_diag") },
    Block { id: 1038, name: "beech_post_diag_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_diag") },
    Block { id: 1039, name: "beech_post_diag_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_diag") },
    Block { id: 1040, name: "beech_post_diag_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_diag") },
    Block { id: 1041, name: "beech_post_diag_flat", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_diag") },
    Block { id: 1042, name: "beech_post_diag_flat_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_diag") },
    Block { id: 1043, name: "beech_post_angle", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1044, name: "beech_post_angle_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1045, name: "beech_post_angle_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1046, name: "beech_post_angle_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1047, name: "beech_post_angle_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1048, name: "beech_post_angle_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1049, name: "beech_post_angle_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1050, name: "beech_post_angle_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("beech_post_angle") },
    Block { id: 1051, name: "spruce_post", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post") },
    Block { id: 1052, name: "spruce_post_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post") },
    Block { id: 1053, name: "spruce_post_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post") },
    Block { id: 1054, name: "spruce_post_diag", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_diag") },
    Block { id: 1055, name: "spruce_post_diag_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_diag") },
    Block { id: 1056, name: "spruce_post_diag_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_diag") },
    Block { id: 1057, name: "spruce_post_diag_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_diag") },
    Block { id: 1058, name: "spruce_post_diag_flat", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_diag") },
    Block { id: 1059, name: "spruce_post_diag_flat_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_diag") },
    Block { id: 1060, name: "spruce_post_angle", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1061, name: "spruce_post_angle_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1062, name: "spruce_post_angle_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1063, name: "spruce_post_angle_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1064, name: "spruce_post_angle_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1065, name: "spruce_post_angle_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1066, name: "spruce_post_angle_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1067, name: "spruce_post_angle_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("spruce_post_angle") },
    Block { id: 1068, name: "acacia_post", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post") },
    Block { id: 1069, name: "acacia_post_x", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post") },
    Block { id: 1070, name: "acacia_post_z", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post") },
    Block { id: 1071, name: "acacia_post_diag", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_diag") },
    Block { id: 1072, name: "acacia_post_diag_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_diag") },
    Block { id: 1073, name: "acacia_post_diag_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_diag") },
    Block { id: 1074, name: "acacia_post_diag_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_diag") },
    Block { id: 1075, name: "acacia_post_diag_flat", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_diag") },
    Block { id: 1076, name: "acacia_post_diag_flat_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_diag") },
    Block { id: 1077, name: "acacia_post_angle", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1078, name: "acacia_post_angle_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1079, name: "acacia_post_angle_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1080, name: "acacia_post_angle_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1081, name: "acacia_post_angle_top", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1082, name: "acacia_post_angle_top_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1083, name: "acacia_post_angle_top_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1084, name: "acacia_post_angle_top_3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("post"), cat: "wood", drop: Some("acacia_post_angle") },
    Block { id: 1085, name: "stone_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("stone") },
    Block { id: 1086, name: "stone_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("stone") },
    Block { id: 1087, name: "stone_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("stone") },
    Block { id: 1088, name: "stone_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("stone") },
    Block { id: 1089, name: "stone_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("stone") },
    Block { id: 1090, name: "stone_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("stone") },
    Block { id: 1091, name: "ice_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("ice") },
    Block { id: 1092, name: "ice_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("ice") },
    Block { id: 1093, name: "ice_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("ice") },
    Block { id: 1094, name: "ice_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("ice") },
    Block { id: 1095, name: "ice_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("ice") },
    Block { id: 1096, name: "ice_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("ice") },
    Block { id: 1097, name: "basalt_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("basalt") },
    Block { id: 1098, name: "basalt_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("basalt") },
    Block { id: 1099, name: "basalt_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("basalt") },
    Block { id: 1100, name: "basalt_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("basalt") },
    Block { id: 1101, name: "basalt_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("basalt") },
    Block { id: 1102, name: "basalt_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("basalt") },
    Block { id: 1103, name: "sandstone_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("sandstone") },
    Block { id: 1104, name: "sandstone_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("sandstone") },
    Block { id: 1105, name: "sandstone_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("sandstone") },
    Block { id: 1106, name: "sandstone_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("sandstone") },
    Block { id: 1107, name: "sandstone_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("sandstone") },
    Block { id: 1108, name: "sandstone_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("sandstone") },
    Block { id: 1109, name: "crystal_violet_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_violet") },
    Block { id: 1110, name: "crystal_violet_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_violet") },
    Block { id: 1111, name: "crystal_violet_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_violet") },
    Block { id: 1112, name: "crystal_violet_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_violet") },
    Block { id: 1113, name: "crystal_violet_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_violet") },
    Block { id: 1114, name: "crystal_violet_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_violet") },
    Block { id: 1115, name: "crystal_blue_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_blue") },
    Block { id: 1116, name: "crystal_blue_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_blue") },
    Block { id: 1117, name: "crystal_blue_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_blue") },
    Block { id: 1118, name: "crystal_blue_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_blue") },
    Block { id: 1119, name: "crystal_blue_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_blue") },
    Block { id: 1120, name: "crystal_blue_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_blue") },
    Block { id: 1121, name: "crystal_pink_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_pink") },
    Block { id: 1122, name: "crystal_pink_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_pink") },
    Block { id: 1123, name: "crystal_pink_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_pink") },
    Block { id: 1124, name: "crystal_pink_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_pink") },
    Block { id: 1125, name: "crystal_pink_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_pink") },
    Block { id: 1126, name: "crystal_pink_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_pink") },
    Block { id: 1127, name: "crystal_white_point_down_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_white") },
    Block { id: 1128, name: "crystal_white_point_down_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_white") },
    Block { id: 1129, name: "crystal_white_point_down_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_white") },
    Block { id: 1130, name: "crystal_white_point_up_0", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_white") },
    Block { id: 1131, name: "crystal_white_point_up_1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_white") },
    Block { id: 1132, name: "crystal_white_point_up_2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dripstone"), cat: "rock", drop: Some("crystal_white") },
    Block { id: 1133, name: "sapling", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sapling"), cat: "plant", drop: Some("sapling") },
    Block { id: 1134, name: "gravestone", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("gravestone"), cat: "rock", drop: Some("gravestone") },
    Block { id: 1135, name: "gravestone@1", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("gravestone"), cat: "rock", drop: Some("gravestone") },
    Block { id: 1136, name: "gravestone@2", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("gravestone"), cat: "rock", drop: Some("gravestone") },
    Block { id: 1137, name: "gravestone@3", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("gravestone"), cat: "rock", drop: Some("gravestone") },
    Block { id: 1138, name: "grave_cross", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grave_cross"), cat: "wood", drop: Some("grave_cross") },
    Block { id: 1139, name: "grave_cross@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grave_cross"), cat: "wood", drop: Some("grave_cross") },
    Block { id: 1140, name: "grave_cross@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grave_cross"), cat: "wood", drop: Some("grave_cross") },
    Block { id: 1141, name: "grave_cross@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("grave_cross"), cat: "wood", drop: Some("grave_cross") },
    Block { id: 1142, name: "stone_slab", shape: Shape::Deco, hardness: 0.78, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_slab") },
    Block { id: 1143, name: "stone_slab_top", shape: Shape::Deco, hardness: 0.78, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_slab") },
    Block { id: 1144, name: "stone_stairs", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1145, name: "stone_stairs_1", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1146, name: "stone_stairs_2", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1147, name: "stone_stairs_3", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1148, name: "stone_stairs_top", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1149, name: "stone_stairs_top_1", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1150, name: "stone_stairs_top_2", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1151, name: "stone_stairs_top_3", shape: Shape::Deco, hardness: 1.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("stone_stairs") },
    Block { id: 1152, name: "stone_vslab", shape: Shape::Deco, hardness: 0.78, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_vslab") },
    Block { id: 1153, name: "stone_vslab_1", shape: Shape::Deco, hardness: 0.78, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_vslab") },
    Block { id: 1154, name: "stone_vslab_2", shape: Shape::Deco, hardness: 0.78, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_vslab") },
    Block { id: 1155, name: "stone_vslab_3", shape: Shape::Deco, hardness: 0.78, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_vslab") },
    Block { id: 1156, name: "limestone_slab", shape: Shape::Deco, hardness: 0.72, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_slab") },
    Block { id: 1157, name: "limestone_slab_top", shape: Shape::Deco, hardness: 0.72, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_slab") },
    Block { id: 1158, name: "limestone_stairs", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1159, name: "limestone_stairs_1", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1160, name: "limestone_stairs_2", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1161, name: "limestone_stairs_3", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1162, name: "limestone_stairs_top", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1163, name: "limestone_stairs_top_1", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1164, name: "limestone_stairs_top_2", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1165, name: "limestone_stairs_top_3", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("limestone_stairs") },
    Block { id: 1166, name: "limestone_vslab", shape: Shape::Deco, hardness: 0.72, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_vslab") },
    Block { id: 1167, name: "limestone_vslab_1", shape: Shape::Deco, hardness: 0.72, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_vslab") },
    Block { id: 1168, name: "limestone_vslab_2", shape: Shape::Deco, hardness: 0.72, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_vslab") },
    Block { id: 1169, name: "limestone_vslab_3", shape: Shape::Deco, hardness: 0.72, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_vslab") },
    Block { id: 1170, name: "granite_slab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("granite_slab") },
    Block { id: 1171, name: "granite_slab_top", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("granite_slab") },
    Block { id: 1172, name: "granite_stairs", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1173, name: "granite_stairs_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1174, name: "granite_stairs_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1175, name: "granite_stairs_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1176, name: "granite_stairs_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1177, name: "granite_stairs_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1178, name: "granite_stairs_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1179, name: "granite_stairs_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("granite_stairs") },
    Block { id: 1180, name: "granite_vslab", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("granite_vslab") },
    Block { id: 1181, name: "granite_vslab_1", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("granite_vslab") },
    Block { id: 1182, name: "granite_vslab_2", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("granite_vslab") },
    Block { id: 1183, name: "granite_vslab_3", shape: Shape::Deco, hardness: 0.96, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("granite_vslab") },
    Block { id: 1184, name: "sandstone_slab", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_slab") },
    Block { id: 1185, name: "sandstone_slab_top", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_slab") },
    Block { id: 1186, name: "sandstone_stairs", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1187, name: "sandstone_stairs_1", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1188, name: "sandstone_stairs_2", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1189, name: "sandstone_stairs_3", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1190, name: "sandstone_stairs_top", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1191, name: "sandstone_stairs_top_1", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1192, name: "sandstone_stairs_top_2", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1193, name: "sandstone_stairs_top_3", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("sandstone_stairs") },
    Block { id: 1194, name: "sandstone_vslab", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_vslab") },
    Block { id: 1195, name: "sandstone_vslab_1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_vslab") },
    Block { id: 1196, name: "sandstone_vslab_2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_vslab") },
    Block { id: 1197, name: "sandstone_vslab_3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_vslab") },
    Block { id: 1198, name: "cobweb", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cobweb"), cat: "foliage", drop: Some("silk") },
    Block { id: 1199, name: "glow_jar", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 9, tint: [1.0,1.0,1.0], model: Some("glow_jar"), cat: "light", drop: Some("glow_jar") },
    Block { id: 1200, name: "glow_vine", shape: Shape::Deco, hardness: 0.05, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("glow_vine"), cat: "foliage", drop: Some("glow_vine") },
    Block { id: 1201, name: "roots", shape: Shape::Deco, hardness: 0.1, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("roots"), cat: "foliage", drop: Some("stick") },
    Block { id: 1202, name: "rail_x", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rail"), cat: "wood", drop: Some("rail") },
    Block { id: 1203, name: "rail_z", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rail"), cat: "wood", drop: Some("rail") },
    Block { id: 1204, name: "iron_bars@1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_bars"), cat: "rock", drop: Some("iron_bars") },
    Block { id: 1205, name: "iron_bars@2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_bars"), cat: "rock", drop: Some("iron_bars") },
    Block { id: 1206, name: "iron_bars@3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_bars"), cat: "rock", drop: Some("iron_bars") },
    Block { id: 1207, name: "lever", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever"), cat: "wood", drop: Some("lever") },
    Block { id: 1208, name: "lever_on", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever_on"), cat: "wood", drop: Some("lever") },
    Block { id: 1209, name: "lever@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever"), cat: "wood", drop: Some("lever") },
    Block { id: 1210, name: "lever_on@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever_on"), cat: "wood", drop: Some("lever") },
    Block { id: 1211, name: "lever@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever"), cat: "wood", drop: Some("lever") },
    Block { id: 1212, name: "lever_on@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever_on"), cat: "wood", drop: Some("lever") },
    Block { id: 1213, name: "lever@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever"), cat: "wood", drop: Some("lever") },
    Block { id: 1214, name: "lever_on@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lever_on"), cat: "wood", drop: Some("lever") },
    Block { id: 1215, name: "pressure_plate", shape: Shape::Cube, hardness: 1.6, faces: [328,328,328], dir_faces: [328,328,328,328], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.95,0.82,0.58], model: None, cat: "rock", drop: Some("pressure_plate") },
    Block { id: 1216, name: "pressure_plate_on", shape: Shape::Cube, hardness: 1.6, faces: [328,328,328], dir_faces: [328,328,328,328], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.62,0.52,0.36], model: None, cat: "rock", drop: Some("pressure_plate") },
    Block { id: 1217, name: "push_block", shape: Shape::Cube, hardness: 2.5, faces: [260,260,260], dir_faces: [260,260,260,260], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.78,0.86,1.05], model: None, cat: "rock", drop: Some("push_block") },
    Block { id: 1218, name: "crumbling_floor", shape: Shape::Cube, hardness: 0.4, faces: [264,264,264], dir_faces: [264,264,264,264], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.82,0.72,0.6], model: None, cat: "rock", drop: Some("crumbling_floor") },
    Block { id: 1219, name: "dart_trap", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dart_trap"), cat: "rock", drop: Some("dart_trap") },
    Block { id: 1220, name: "spikes", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("spikes"), cat: "rock", drop: Some("spikes") },
    Block { id: 1221, name: "spikes_down", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("spikes_down"), cat: "rock", drop: Some("spikes") },
    Block { id: 1222, name: "column_base", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("column_base"), cat: "rock", drop: Some("column_base") },
    Block { id: 1223, name: "column_shaft", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("column_shaft"), cat: "rock", drop: Some("column_shaft") },
    Block { id: 1224, name: "column_capital", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("column_capital"), cat: "rock", drop: Some("column_capital") },
    Block { id: 1225, name: "funeral_urn", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("funeral_urn"), cat: "rock", drop: Some("funeral_urn") },
    Block { id: 1226, name: "brazier_stand", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 14, tint: [1.0,1.0,1.0], model: Some("brazier_stand"), cat: "rock", drop: Some("brazier_stand") },
    Block { id: 1227, name: "sun_mirror", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_mirror"), cat: "rock", drop: Some("stone") },
    Block { id: 1228, name: "sun_disc", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 9, tint: [1.0,1.0,1.0], model: Some("sun_disc"), cat: "rock", drop: Some("stone") },
    Block { id: 1229, name: "sun_receptor", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_receptor"), cat: "rock", drop: Some("stone") },
    Block { id: 1230, name: "sun_receptor_on", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("sun_receptor_on"), cat: "rock", drop: Some("stone") },
    Block { id: 1231, name: "sun_mirror@1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_mirror"), cat: "rock", drop: Some("stone") },
    Block { id: 1232, name: "sun_disc@1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 9, tint: [1.0,1.0,1.0], model: Some("sun_disc"), cat: "rock", drop: Some("stone") },
    Block { id: 1233, name: "sun_receptor@1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_receptor"), cat: "rock", drop: Some("stone") },
    Block { id: 1234, name: "sun_receptor_on@1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("sun_receptor_on"), cat: "rock", drop: Some("stone") },
    Block { id: 1235, name: "sun_mirror@2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_mirror"), cat: "rock", drop: Some("stone") },
    Block { id: 1236, name: "sun_disc@2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 9, tint: [1.0,1.0,1.0], model: Some("sun_disc"), cat: "rock", drop: Some("stone") },
    Block { id: 1237, name: "sun_receptor@2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_receptor"), cat: "rock", drop: Some("stone") },
    Block { id: 1238, name: "sun_receptor_on@2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("sun_receptor_on"), cat: "rock", drop: Some("stone") },
    Block { id: 1239, name: "sun_mirror@3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_mirror"), cat: "rock", drop: Some("stone") },
    Block { id: 1240, name: "sun_disc@3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 9, tint: [1.0,1.0,1.0], model: Some("sun_disc"), cat: "rock", drop: Some("stone") },
    Block { id: 1241, name: "sun_receptor@3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sun_receptor"), cat: "rock", drop: Some("stone") },
    Block { id: 1242, name: "sun_receptor_on@3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("sun_receptor_on"), cat: "rock", drop: Some("stone") },
    Block { id: 1243, name: "light_beam", shape: Shape::Deco, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("light_beam"), cat: "light", drop: Some("stone") },
    Block { id: 1244, name: "light_beam@1", shape: Shape::Deco, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("light_beam"), cat: "light", drop: Some("stone") },
    Block { id: 1245, name: "light_beam@2", shape: Shape::Deco, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("light_beam"), cat: "light", drop: Some("stone") },
    Block { id: 1246, name: "light_beam@3", shape: Shape::Deco, hardness: 0.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 11, tint: [1.0,1.0,1.0], model: Some("light_beam"), cat: "light", drop: Some("stone") },
    Block { id: 1247, name: "great_chain", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("great_chain"), cat: "rock", drop: Some("iron_ingot") },
    Block { id: 1248, name: "ossuary_wall", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ossuary_wall"), cat: "rock", drop: Some("bone") },
    Block { id: 1249, name: "ossuary_wall@1", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ossuary_wall"), cat: "rock", drop: Some("bone") },
    Block { id: 1250, name: "ossuary_wall@2", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ossuary_wall"), cat: "rock", drop: Some("bone") },
    Block { id: 1251, name: "ossuary_wall@3", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ossuary_wall"), cat: "rock", drop: Some("bone") },
    Block { id: 1252, name: "bone_pile", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("bone_pile"), cat: "rock", drop: Some("bone") },
    Block { id: 1253, name: "statue_base", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_base"), cat: "rock", drop: Some("stone") },
    Block { id: 1254, name: "statue_top", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_top"), cat: "rock", drop: Some("stone") },
    Block { id: 1255, name: "tomb_head", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_head"), cat: "rock", drop: Some("stone") },
    Block { id: 1256, name: "tomb_foot", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_foot"), cat: "rock", drop: Some("stone") },
    Block { id: 1257, name: "wall_relief", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_relief"), cat: "rock", drop: Some("wall_relief") },
    Block { id: 1258, name: "lintel", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lintel"), cat: "rock", drop: Some("lintel") },
    Block { id: 1259, name: "altar", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("altar"), cat: "rock", drop: Some("altar") },
    Block { id: 1260, name: "statue_base@1", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_base"), cat: "rock", drop: Some("stone") },
    Block { id: 1261, name: "statue_top@1", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_top"), cat: "rock", drop: Some("stone") },
    Block { id: 1262, name: "tomb_head@1", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_head"), cat: "rock", drop: Some("stone") },
    Block { id: 1263, name: "tomb_foot@1", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_foot"), cat: "rock", drop: Some("stone") },
    Block { id: 1264, name: "wall_relief@1", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_relief"), cat: "rock", drop: Some("wall_relief") },
    Block { id: 1265, name: "lintel@1", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lintel"), cat: "rock", drop: Some("lintel") },
    Block { id: 1266, name: "altar@1", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("altar"), cat: "rock", drop: Some("altar") },
    Block { id: 1267, name: "statue_base@2", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_base"), cat: "rock", drop: Some("stone") },
    Block { id: 1268, name: "statue_top@2", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_top"), cat: "rock", drop: Some("stone") },
    Block { id: 1269, name: "tomb_head@2", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_head"), cat: "rock", drop: Some("stone") },
    Block { id: 1270, name: "tomb_foot@2", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_foot"), cat: "rock", drop: Some("stone") },
    Block { id: 1271, name: "wall_relief@2", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_relief"), cat: "rock", drop: Some("wall_relief") },
    Block { id: 1272, name: "lintel@2", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lintel"), cat: "rock", drop: Some("lintel") },
    Block { id: 1273, name: "altar@2", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("altar"), cat: "rock", drop: Some("altar") },
    Block { id: 1274, name: "statue_base@3", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_base"), cat: "rock", drop: Some("stone") },
    Block { id: 1275, name: "statue_top@3", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("statue_top"), cat: "rock", drop: Some("stone") },
    Block { id: 1276, name: "tomb_head@3", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_head"), cat: "rock", drop: Some("stone") },
    Block { id: 1277, name: "tomb_foot@3", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tomb_foot"), cat: "rock", drop: Some("stone") },
    Block { id: 1278, name: "wall_relief@3", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wall_relief"), cat: "rock", drop: Some("wall_relief") },
    Block { id: 1279, name: "lintel@3", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lintel"), cat: "rock", drop: Some("lintel") },
    Block { id: 1280, name: "altar@3", shape: Shape::Deco, hardness: 2.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("altar"), cat: "rock", drop: Some("altar") },
    Block { id: 1281, name: "brass", shape: Shape::Cube, hardness: 2.5, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.98,0.74,0.32], model: None, cat: "rock", drop: Some("iron_ingot") },
    Block { id: 1282, name: "brass_dark", shape: Shape::Cube, hardness: 2.5, faces: [272,272,272], dir_faces: [272,272,272,272], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.86,0.58,0.26], model: None, cat: "rock", drop: Some("iron_ingot") },
    Block { id: 1283, name: "clock_face", shape: Shape::Cube, hardness: 1.8, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,0.95,0.84], model: None, cat: "rock", drop: Some("marble") },
    Block { id: 1284, name: "star_lit", shape: Shape::Cube, hardness: 2.0, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 13, tint: [1.0,0.94,0.62], model: None, cat: "rock", drop: Some("marble") },
    Block { id: 1285, name: "star_dark", shape: Shape::Cube, hardness: 2.0, faces: [272,272,272], dir_faces: [272,272,272,272], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.32,0.36,0.6], model: None, cat: "rock", drop: Some("stone") },
    Block { id: 1286, name: "night_stone", shape: Shape::Cube, hardness: 2.0, faces: [272,272,272], dir_faces: [272,272,272,272], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.24,0.27,0.5], model: None, cat: "rock", drop: Some("stone") },
    Block { id: 1287, name: "liana", shape: Shape::Cube, hardness: 0.8, faces: [40,40,40], dir_faces: [40,40,40,40], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.62,0.95,0.45], model: None, cat: "wood", drop: Some("stick") },
    Block { id: 1288, name: "cannon", shape: Shape::Cube, hardness: 3.0, faces: [336,336,336], dir_faces: [336,336,336,336], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.42,0.42,0.45], model: None, cat: "rock", drop: Some("iron_ingot") },
    Block { id: 1289, name: "minecart", shape: Shape::Cube, hardness: 2.0, faces: [336,336,336], dir_faces: [336,336,336,336], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.62,0.42,0.3], model: None, cat: "rock", drop: Some("iron_ingot") },
    Block { id: 1290, name: "gold_idol", shape: Shape::Cube, hardness: 1.5, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 8, tint: [1.0,0.8,0.28], model: None, cat: "rock", drop: Some("sandstone") },
    Block { id: 1291, name: "boulder", shape: Shape::Cube, hardness: 4.0, faces: [232,232,232], dir_faces: [232,232,232,232], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.78,0.7,0.58], model: None, cat: "rock", drop: Some("cobblestone") },
    Block { id: 1292, name: "painted_blue", shape: Shape::Cube, hardness: 2.0, faces: [160,160,160], dir_faces: [160,160,160,160], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.42,0.6,0.95], model: None, cat: "rock", drop: Some("sandstone") },
    Block { id: 1293, name: "painted_red", shape: Shape::Cube, hardness: 2.0, faces: [160,160,160], dir_faces: [160,160,160,160], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.95,0.5,0.36], model: None, cat: "rock", drop: Some("sandstone") },
    Block { id: 1294, name: "painted_green", shape: Shape::Cube, hardness: 2.0, faces: [160,160,160], dir_faces: [160,160,160,160], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.5,0.78,0.55], model: None, cat: "rock", drop: Some("sandstone") },
    Block { id: 1295, name: "cracked_wall", shape: Shape::Cube, hardness: 1.0, faces: [232,232,232], dir_faces: [232,232,232,232], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.98,0.88,0.68], model: None, cat: "rock", drop: Some("cobblestone") },
    Block { id: 1296, name: "balustrade_stone", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_stone"), cat: "rock", drop: Some("balustrade_stone") },
    Block { id: 1297, name: "balustrade_stone@1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_stone"), cat: "rock", drop: Some("balustrade_stone") },
    Block { id: 1298, name: "balustrade_stone@2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_stone"), cat: "rock", drop: Some("balustrade_stone") },
    Block { id: 1299, name: "balustrade_stone@3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_stone"), cat: "rock", drop: Some("balustrade_stone") },
    Block { id: 1300, name: "balustrade_wood", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_wood"), cat: "wood", drop: Some("balustrade_wood") },
    Block { id: 1301, name: "balustrade_wood@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_wood"), cat: "wood", drop: Some("balustrade_wood") },
    Block { id: 1302, name: "balustrade_wood@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_wood"), cat: "wood", drop: Some("balustrade_wood") },
    Block { id: 1303, name: "balustrade_wood@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("balustrade_wood"), cat: "wood", drop: Some("balustrade_wood") },
    Block { id: 1304, name: "iron_railing", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_railing"), cat: "rock", drop: Some("iron_railing") },
    Block { id: 1305, name: "iron_railing@1", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_railing"), cat: "rock", drop: Some("iron_railing") },
    Block { id: 1306, name: "iron_railing@2", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_railing"), cat: "rock", drop: Some("iron_railing") },
    Block { id: 1307, name: "iron_railing@3", shape: Shape::Deco, hardness: 2.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("iron_railing"), cat: "rock", drop: Some("iron_railing") },
    Block { id: 1308, name: "picket_fence", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("picket_fence"), cat: "wood", drop: Some("picket_fence") },
    Block { id: 1309, name: "picket_fence@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("picket_fence"), cat: "wood", drop: Some("picket_fence") },
    Block { id: 1310, name: "picket_fence@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("picket_fence"), cat: "wood", drop: Some("picket_fence") },
    Block { id: 1311, name: "picket_fence@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("picket_fence"), cat: "wood", drop: Some("picket_fence") },
    Block { id: 1312, name: "garden_gate", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("garden_gate"), cat: "wood", drop: Some("garden_gate") },
    Block { id: 1313, name: "garden_gate@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("garden_gate"), cat: "wood", drop: Some("garden_gate") },
    Block { id: 1314, name: "garden_gate@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("garden_gate"), cat: "wood", drop: Some("garden_gate") },
    Block { id: 1315, name: "garden_gate@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("garden_gate"), cat: "wood", drop: Some("garden_gate") },
    Block { id: 1316, name: "flower_box", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("flower_box"), cat: "wood", drop: Some("flower_box") },
    Block { id: 1317, name: "flower_box@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("flower_box"), cat: "wood", drop: Some("flower_box") },
    Block { id: 1318, name: "flower_box@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("flower_box"), cat: "wood", drop: Some("flower_box") },
    Block { id: 1319, name: "flower_box@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("flower_box"), cat: "wood", drop: Some("flower_box") },
    Block { id: 1320, name: "awning_red", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_red"), cat: "wood", drop: Some("awning_red") },
    Block { id: 1321, name: "awning_red@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_red"), cat: "wood", drop: Some("awning_red") },
    Block { id: 1322, name: "awning_red@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_red"), cat: "wood", drop: Some("awning_red") },
    Block { id: 1323, name: "awning_red@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_red"), cat: "wood", drop: Some("awning_red") },
    Block { id: 1324, name: "awning_blue", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_blue"), cat: "wood", drop: Some("awning_blue") },
    Block { id: 1325, name: "awning_blue@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_blue"), cat: "wood", drop: Some("awning_blue") },
    Block { id: 1326, name: "awning_blue@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_blue"), cat: "wood", drop: Some("awning_blue") },
    Block { id: 1327, name: "awning_blue@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_blue"), cat: "wood", drop: Some("awning_blue") },
    Block { id: 1328, name: "wall_lantern", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("wall_lantern"), cat: "light", drop: Some("wall_lantern") },
    Block { id: 1329, name: "wall_lantern@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("wall_lantern"), cat: "light", drop: Some("wall_lantern") },
    Block { id: 1330, name: "wall_lantern@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("wall_lantern"), cat: "light", drop: Some("wall_lantern") },
    Block { id: 1331, name: "wall_lantern@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("wall_lantern"), cat: "light", drop: Some("wall_lantern") },
    Block { id: 1332, name: "window_arched", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("window_arched"), cat: "rock", drop: Some("window_arched") },
    Block { id: 1333, name: "window_arched@1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("window_arched"), cat: "rock", drop: Some("window_arched") },
    Block { id: 1334, name: "window_arched@2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("window_arched"), cat: "rock", drop: Some("window_arched") },
    Block { id: 1335, name: "window_arched@3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("window_arched"), cat: "rock", drop: Some("window_arched") },
    Block { id: 1336, name: "corbel", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("corbel"), cat: "rock", drop: Some("corbel") },
    Block { id: 1337, name: "corbel@1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("corbel"), cat: "rock", drop: Some("corbel") },
    Block { id: 1338, name: "corbel@2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("corbel"), cat: "rock", drop: Some("corbel") },
    Block { id: 1339, name: "corbel@3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("corbel"), cat: "rock", drop: Some("corbel") },
    Block { id: 1340, name: "stone_arch", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stone_arch"), cat: "rock", drop: Some("stone_arch") },
    Block { id: 1341, name: "stone_arch@1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stone_arch"), cat: "rock", drop: Some("stone_arch") },
    Block { id: 1342, name: "stone_arch@2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stone_arch"), cat: "rock", drop: Some("stone_arch") },
    Block { id: 1343, name: "stone_arch@3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stone_arch"), cat: "rock", drop: Some("stone_arch") },
    Block { id: 1344, name: "lattice_roses", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lattice_roses"), cat: "wood", drop: Some("lattice_roses") },
    Block { id: 1345, name: "lattice_roses@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lattice_roses"), cat: "wood", drop: Some("lattice_roses") },
    Block { id: 1346, name: "lattice_roses@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lattice_roses"), cat: "wood", drop: Some("lattice_roses") },
    Block { id: 1347, name: "lattice_roses@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("lattice_roses"), cat: "wood", drop: Some("lattice_roses") },
    Block { id: 1348, name: "drainpipe", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("drainpipe"), cat: "rock", drop: Some("drainpipe") },
    Block { id: 1349, name: "drainpipe@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("drainpipe"), cat: "rock", drop: Some("drainpipe") },
    Block { id: 1350, name: "drainpipe@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("drainpipe"), cat: "rock", drop: Some("drainpipe") },
    Block { id: 1351, name: "drainpipe@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("drainpipe"), cat: "rock", drop: Some("drainpipe") },
    Block { id: 1352, name: "hanging_sign", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hanging_sign"), cat: "wood", drop: Some("hanging_sign") },
    Block { id: 1353, name: "hanging_sign@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hanging_sign"), cat: "wood", drop: Some("hanging_sign") },
    Block { id: 1354, name: "hanging_sign@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hanging_sign"), cat: "wood", drop: Some("hanging_sign") },
    Block { id: 1355, name: "hanging_sign@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("hanging_sign"), cat: "wood", drop: Some("hanging_sign") },
    Block { id: 1356, name: "chimney_pot", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("chimney_pot"), cat: "rock", drop: Some("chimney_pot") },
    Block { id: 1357, name: "cairn", shape: Shape::Deco, hardness: 1.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("cairn"), cat: "rock", drop: Some("cairn") },
    Block { id: 1358, name: "shelf", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shelf"), cat: "wood", drop: Some("shelf") },
    Block { id: 1359, name: "shelf@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shelf"), cat: "wood", drop: Some("shelf") },
    Block { id: 1360, name: "shelf@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shelf"), cat: "wood", drop: Some("shelf") },
    Block { id: 1361, name: "shelf@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shelf"), cat: "wood", drop: Some("shelf") },
    Block { id: 1362, name: "sedari", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sedari"), cat: "wood", drop: Some("sedari") },
    Block { id: 1363, name: "sedari@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sedari"), cat: "wood", drop: Some("sedari") },
    Block { id: 1364, name: "sedari@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sedari"), cat: "wood", drop: Some("sedari") },
    Block { id: 1365, name: "sedari@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sedari"), cat: "wood", drop: Some("sedari") },
    Block { id: 1366, name: "tray_table", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tray_table"), cat: "rock", drop: Some("tray_table") },
    Block { id: 1367, name: "tray_table@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tray_table"), cat: "rock", drop: Some("tray_table") },
    Block { id: 1368, name: "tray_table@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tray_table"), cat: "rock", drop: Some("tray_table") },
    Block { id: 1369, name: "tray_table@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("tray_table"), cat: "rock", drop: Some("tray_table") },
    Block { id: 1370, name: "mashrabiya", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("mashrabiya"), cat: "wood", drop: Some("mashrabiya") },
    Block { id: 1371, name: "mashrabiya@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("mashrabiya"), cat: "wood", drop: Some("mashrabiya") },
    Block { id: 1372, name: "mashrabiya@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("mashrabiya"), cat: "wood", drop: Some("mashrabiya") },
    Block { id: 1373, name: "mashrabiya@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("mashrabiya"), cat: "wood", drop: Some("mashrabiya") },
    Block { id: 1374, name: "sea_chest", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sea_chest"), cat: "wood", drop: Some("sea_chest") },
    Block { id: 1375, name: "sea_chest@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sea_chest"), cat: "wood", drop: Some("sea_chest") },
    Block { id: 1376, name: "sea_chest@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sea_chest"), cat: "wood", drop: Some("sea_chest") },
    Block { id: 1377, name: "sea_chest@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("sea_chest"), cat: "wood", drop: Some("sea_chest") },
    Block { id: 1378, name: "ship_wheel", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ship_wheel"), cat: "wood", drop: Some("ship_wheel") },
    Block { id: 1379, name: "ship_wheel@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ship_wheel"), cat: "wood", drop: Some("ship_wheel") },
    Block { id: 1380, name: "ship_wheel@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ship_wheel"), cat: "wood", drop: Some("ship_wheel") },
    Block { id: 1381, name: "ship_wheel@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("ship_wheel"), cat: "wood", drop: Some("ship_wheel") },
    Block { id: 1382, name: "fur_bench", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fur_bench"), cat: "wood", drop: Some("fur_bench") },
    Block { id: 1383, name: "fur_bench@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fur_bench"), cat: "wood", drop: Some("fur_bench") },
    Block { id: 1384, name: "fur_bench@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fur_bench"), cat: "wood", drop: Some("fur_bench") },
    Block { id: 1385, name: "fur_bench@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("fur_bench"), cat: "wood", drop: Some("fur_bench") },
    Block { id: 1386, name: "rune_chest", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rune_chest"), cat: "wood", drop: Some("rune_chest") },
    Block { id: 1387, name: "rune_chest@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rune_chest"), cat: "wood", drop: Some("rune_chest") },
    Block { id: 1388, name: "rune_chest@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rune_chest"), cat: "wood", drop: Some("rune_chest") },
    Block { id: 1389, name: "rune_chest@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rune_chest"), cat: "wood", drop: Some("rune_chest") },
    Block { id: 1390, name: "round_shield", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("round_shield"), cat: "wood", drop: Some("round_shield") },
    Block { id: 1391, name: "round_shield@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("round_shield"), cat: "wood", drop: Some("round_shield") },
    Block { id: 1392, name: "round_shield@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("round_shield"), cat: "wood", drop: Some("round_shield") },
    Block { id: 1393, name: "round_shield@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("round_shield"), cat: "wood", drop: Some("round_shield") },
    Block { id: 1394, name: "antlers", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("antlers"), cat: "wood", drop: Some("antlers") },
    Block { id: 1395, name: "antlers@1", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("antlers"), cat: "wood", drop: Some("antlers") },
    Block { id: 1396, name: "antlers@2", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("antlers"), cat: "wood", drop: Some("antlers") },
    Block { id: 1397, name: "antlers@3", shape: Shape::Deco, hardness: 0.4, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("antlers"), cat: "wood", drop: Some("antlers") },
    Block { id: 1398, name: "wardrobe", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wardrobe"), cat: "wood", drop: Some("wardrobe") },
    Block { id: 1399, name: "wardrobe@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wardrobe"), cat: "wood", drop: Some("wardrobe") },
    Block { id: 1400, name: "wardrobe@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wardrobe"), cat: "wood", drop: Some("wardrobe") },
    Block { id: 1401, name: "wardrobe@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wardrobe"), cat: "wood", drop: Some("wardrobe") },
    Block { id: 1402, name: "dresser", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dresser"), cat: "wood", drop: Some("dresser") },
    Block { id: 1403, name: "dresser@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dresser"), cat: "wood", drop: Some("dresser") },
    Block { id: 1404, name: "dresser@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dresser"), cat: "wood", drop: Some("dresser") },
    Block { id: 1405, name: "dresser@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("dresser"), cat: "wood", drop: Some("dresser") },
    Block { id: 1406, name: "writing_desk", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("writing_desk"), cat: "wood", drop: Some("writing_desk") },
    Block { id: 1407, name: "writing_desk@1", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("writing_desk"), cat: "wood", drop: Some("writing_desk") },
    Block { id: 1408, name: "writing_desk@2", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("writing_desk"), cat: "wood", drop: Some("writing_desk") },
    Block { id: 1409, name: "writing_desk@3", shape: Shape::Deco, hardness: 0.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("writing_desk"), cat: "wood", drop: Some("writing_desk") },
    Block { id: 1410, name: "wine_rack", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wine_rack"), cat: "wood", drop: Some("wine_rack") },
    Block { id: 1411, name: "wine_rack@1", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wine_rack"), cat: "wood", drop: Some("wine_rack") },
    Block { id: 1412, name: "wine_rack@2", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wine_rack"), cat: "wood", drop: Some("wine_rack") },
    Block { id: 1413, name: "wine_rack@3", shape: Shape::Deco, hardness: 0.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("wine_rack"), cat: "wood", drop: Some("wine_rack") },
    Block { id: 1414, name: "pouf", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("pouf"), cat: "wood", drop: Some("pouf") },
    Block { id: 1415, name: "moroccan_lantern", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 13, tint: [1.0,1.0,1.0], model: Some("moroccan_lantern"), cat: "light", drop: Some("moroccan_lantern") },
    Block { id: 1416, name: "berber_rug", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("berber_rug"), cat: "wood", drop: Some("berber_rug") },
    Block { id: 1417, name: "storm_lantern", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 12, tint: [1.0,1.0,1.0], model: Some("storm_lantern"), cat: "light", drop: Some("storm_lantern") },
    Block { id: 1418, name: "rope_coil", shape: Shape::Deco, hardness: 0.3, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("rope_coil"), cat: "wood", drop: Some("rope_coil") },
    Block { id: 1419, name: "long_hearth", shape: Shape::Deco, hardness: 1.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 14, tint: [1.0,1.0,1.0], model: Some("long_hearth"), cat: "light", drop: Some("long_hearth") },
    Block { id: 1420, name: "stained_glass_blue", shape: Shape::Cube, hardness: 0.5, faces: [332,332,332], dir_faces: [332,332,332,332], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.55,0.7,1.15], model: None, cat: "rock", drop: Some("stained_glass_blue") },
    Block { id: 1421, name: "stained_glass_red", shape: Shape::Cube, hardness: 0.5, faces: [332,332,332], dir_faces: [332,332,332,332], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.2,0.55,0.5], model: None, cat: "rock", drop: Some("stained_glass_red") },
    Block { id: 1422, name: "stained_glass_green", shape: Shape::Cube, hardness: 0.5, faces: [332,332,332], dir_faces: [332,332,332,332], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.6,1.1,0.6], model: None, cat: "rock", drop: Some("stained_glass_green") },
    Block { id: 1423, name: "stained_glass_amber", shape: Shape::Cube, hardness: 0.5, faces: [332,332,332], dir_faces: [332,332,332,332], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.2,0.95,0.45], model: None, cat: "rock", drop: Some("stained_glass_amber") },
    Block { id: 1424, name: "aether_marble", shape: Shape::Cube, hardness: 1.8, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.97,0.95,0.92], model: None, cat: "rock", drop: Some("aether_marble") },
    Block { id: 1425, name: "aether_carved", shape: Shape::Cube, hardness: 1.8, faces: [328,328,328], dir_faces: [328,328,328,328], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,0.94,0.84], model: None, cat: "rock", drop: Some("aether_carved") },
    Block { id: 1426, name: "aether_marble_stairs", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1427, name: "aether_marble_stairs_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1428, name: "aether_marble_stairs_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1429, name: "aether_marble_stairs_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1430, name: "aether_marble_stairs_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1431, name: "aether_marble_stairs_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1432, name: "aether_marble_stairs_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1433, name: "aether_marble_stairs_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_marble_stairs") },
    Block { id: 1434, name: "aether_marble_slab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_slab") },
    Block { id: 1435, name: "aether_marble_slab_top", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_slab") },
    Block { id: 1436, name: "aether_marble_vslab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_vslab") },
    Block { id: 1437, name: "aether_marble_vslab_1", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_vslab") },
    Block { id: 1438, name: "aether_marble_vslab_2", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_vslab") },
    Block { id: 1439, name: "aether_marble_vslab_3", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_vslab") },
    Block { id: 1440, name: "brass_stairs", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1441, name: "brass_stairs_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1442, name: "brass_stairs_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1443, name: "brass_stairs_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1444, name: "brass_stairs_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1445, name: "brass_stairs_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1446, name: "brass_stairs_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1447, name: "brass_stairs_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("brass_stairs") },
    Block { id: 1448, name: "brass_slab", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("brass_slab") },
    Block { id: 1449, name: "brass_slab_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("brass_slab") },
    Block { id: 1450, name: "brass_vslab", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("brass_vslab") },
    Block { id: 1451, name: "brass_vslab_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("brass_vslab") },
    Block { id: 1452, name: "brass_vslab_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("brass_vslab") },
    Block { id: 1453, name: "brass_vslab_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("brass_vslab") },
    Block { id: 1454, name: "brass_slope", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1455, name: "brass_slope_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1456, name: "brass_slope_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1457, name: "brass_slope_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1458, name: "brass_slope_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1459, name: "brass_slope_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1460, name: "brass_slope_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1461, name: "brass_slope_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_slope") },
    Block { id: 1462, name: "brass_corner", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1463, name: "brass_corner_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1464, name: "brass_corner_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1465, name: "brass_corner_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1466, name: "brass_corner_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1467, name: "brass_corner_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1468, name: "brass_corner_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1469, name: "brass_corner_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_corner") },
    Block { id: 1470, name: "brass_valley", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1471, name: "brass_valley_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1472, name: "brass_valley_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1473, name: "brass_valley_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1474, name: "brass_valley_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1475, name: "brass_valley_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1476, name: "brass_valley_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1477, name: "brass_valley_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_valley") },
    Block { id: 1478, name: "brass_ridge", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_ridge") },
    Block { id: 1479, name: "brass_ridge_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_ridge") },
    Block { id: 1480, name: "brass_ridge_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_ridge") },
    Block { id: 1481, name: "brass_ridge_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_ridge") },
    Block { id: 1482, name: "brass_peak", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_peak") },
    Block { id: 1483, name: "brass_peak_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("brass_peak") },
    Block { id: 1484, name: "aether_marble_slope", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1485, name: "aether_marble_slope_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1486, name: "aether_marble_slope_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1487, name: "aether_marble_slope_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1488, name: "aether_marble_slope_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1489, name: "aether_marble_slope_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1490, name: "aether_marble_slope_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1491, name: "aether_marble_slope_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_slope") },
    Block { id: 1492, name: "aether_marble_corner", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1493, name: "aether_marble_corner_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1494, name: "aether_marble_corner_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1495, name: "aether_marble_corner_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1496, name: "aether_marble_corner_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1497, name: "aether_marble_corner_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1498, name: "aether_marble_corner_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1499, name: "aether_marble_corner_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_corner") },
    Block { id: 1500, name: "aether_marble_valley", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1501, name: "aether_marble_valley_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1502, name: "aether_marble_valley_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1503, name: "aether_marble_valley_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1504, name: "aether_marble_valley_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1505, name: "aether_marble_valley_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1506, name: "aether_marble_valley_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1507, name: "aether_marble_valley_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_valley") },
    Block { id: 1508, name: "aether_marble_ridge", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_ridge") },
    Block { id: 1509, name: "aether_marble_ridge_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_ridge") },
    Block { id: 1510, name: "aether_marble_ridge_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_ridge") },
    Block { id: 1511, name: "aether_marble_ridge_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_ridge") },
    Block { id: 1512, name: "aether_marble_peak", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_peak") },
    Block { id: 1513, name: "aether_marble_peak_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_marble_peak") },
    Block { id: 1514, name: "aether_glass", shape: Shape::Cube, hardness: 0.5, faces: [472,472,472], dir_faces: [472,472,472,472], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_glass") },
    Block { id: 1515, name: "wisteria_leaves", shape: Shape::Leaf, hardness: 0.12, faces: [452,452,452], dir_faces: [452,452,452,452], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [0.78,0.62,1.35], model: None, cat: "foliage", drop: None },
    Block { id: 1516, name: "aether_blue", shape: Shape::Cube, hardness: 1.8, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.42,0.6,1.2], model: None, cat: "rock", drop: Some("aether_blue") },
    Block { id: 1517, name: "aether_blue_slope", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1518, name: "aether_blue_slope_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1519, name: "aether_blue_slope_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1520, name: "aether_blue_slope_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1521, name: "aether_blue_slope_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1522, name: "aether_blue_slope_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1523, name: "aether_blue_slope_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1524, name: "aether_blue_slope_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_slope") },
    Block { id: 1525, name: "aether_blue_corner", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1526, name: "aether_blue_corner_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1527, name: "aether_blue_corner_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1528, name: "aether_blue_corner_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1529, name: "aether_blue_corner_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1530, name: "aether_blue_corner_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1531, name: "aether_blue_corner_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1532, name: "aether_blue_corner_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_corner") },
    Block { id: 1533, name: "aether_blue_valley", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1534, name: "aether_blue_valley_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1535, name: "aether_blue_valley_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1536, name: "aether_blue_valley_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1537, name: "aether_blue_valley_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1538, name: "aether_blue_valley_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1539, name: "aether_blue_valley_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1540, name: "aether_blue_valley_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_valley") },
    Block { id: 1541, name: "aether_blue_ridge", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_ridge") },
    Block { id: 1542, name: "aether_blue_ridge_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_ridge") },
    Block { id: 1543, name: "aether_blue_ridge_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_ridge") },
    Block { id: 1544, name: "aether_blue_ridge_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_ridge") },
    Block { id: 1545, name: "aether_blue_peak", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_peak") },
    Block { id: 1546, name: "aether_blue_peak_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_blue_peak") },
    Block { id: 1547, name: "aether_gold", shape: Shape::Cube, hardness: 2.5, faces: [476,476,476], dir_faces: [476,476,476,476], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_gold") },
    Block { id: 1548, name: "aether_gold_stairs", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1549, name: "aether_gold_stairs_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1550, name: "aether_gold_stairs_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1551, name: "aether_gold_stairs_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1552, name: "aether_gold_stairs_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1553, name: "aether_gold_stairs_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1554, name: "aether_gold_stairs_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1555, name: "aether_gold_stairs_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_gold_stairs") },
    Block { id: 1556, name: "aether_gold_slab", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_slab") },
    Block { id: 1557, name: "aether_gold_slab_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_slab") },
    Block { id: 1558, name: "aether_gold_vslab", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_vslab") },
    Block { id: 1559, name: "aether_gold_vslab_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_vslab") },
    Block { id: 1560, name: "aether_gold_vslab_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_vslab") },
    Block { id: 1561, name: "aether_gold_vslab_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_vslab") },
    Block { id: 1562, name: "aether_gold_slope", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1563, name: "aether_gold_slope_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1564, name: "aether_gold_slope_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1565, name: "aether_gold_slope_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1566, name: "aether_gold_slope_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1567, name: "aether_gold_slope_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1568, name: "aether_gold_slope_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1569, name: "aether_gold_slope_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_slope") },
    Block { id: 1570, name: "aether_gold_corner", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1571, name: "aether_gold_corner_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1572, name: "aether_gold_corner_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1573, name: "aether_gold_corner_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1574, name: "aether_gold_corner_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1575, name: "aether_gold_corner_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1576, name: "aether_gold_corner_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1577, name: "aether_gold_corner_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_corner") },
    Block { id: 1578, name: "aether_gold_valley", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1579, name: "aether_gold_valley_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1580, name: "aether_gold_valley_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1581, name: "aether_gold_valley_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1582, name: "aether_gold_valley_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1583, name: "aether_gold_valley_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1584, name: "aether_gold_valley_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1585, name: "aether_gold_valley_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_valley") },
    Block { id: 1586, name: "aether_gold_ridge", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_ridge") },
    Block { id: 1587, name: "aether_gold_ridge_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_ridge") },
    Block { id: 1588, name: "aether_gold_ridge_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_ridge") },
    Block { id: 1589, name: "aether_gold_ridge_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_ridge") },
    Block { id: 1590, name: "aether_gold_peak", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_peak") },
    Block { id: 1591, name: "aether_gold_peak_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_gold_peak") },
    Block { id: 1592, name: "aether_alloy", shape: Shape::Cube, hardness: 3.0, faces: [480,480,480], dir_faces: [480,480,480,480], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_alloy") },
    Block { id: 1593, name: "aether_alloy_stairs", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1594, name: "aether_alloy_stairs_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1595, name: "aether_alloy_stairs_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1596, name: "aether_alloy_stairs_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1597, name: "aether_alloy_stairs_top", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1598, name: "aether_alloy_stairs_top_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1599, name: "aether_alloy_stairs_top_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1600, name: "aether_alloy_stairs_top_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("aether_alloy_stairs") },
    Block { id: 1601, name: "aether_alloy_slab", shape: Shape::Deco, hardness: 1.7999999999999998, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_alloy_slab") },
    Block { id: 1602, name: "aether_alloy_slab_top", shape: Shape::Deco, hardness: 1.7999999999999998, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_alloy_slab") },
    Block { id: 1603, name: "aether_alloy_vslab", shape: Shape::Deco, hardness: 1.7999999999999998, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_alloy_vslab") },
    Block { id: 1604, name: "aether_alloy_vslab_1", shape: Shape::Deco, hardness: 1.7999999999999998, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_alloy_vslab") },
    Block { id: 1605, name: "aether_alloy_vslab_2", shape: Shape::Deco, hardness: 1.7999999999999998, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_alloy_vslab") },
    Block { id: 1606, name: "aether_alloy_vslab_3", shape: Shape::Deco, hardness: 1.7999999999999998, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_alloy_vslab") },
    Block { id: 1607, name: "aether_alloy_slope", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1608, name: "aether_alloy_slope_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1609, name: "aether_alloy_slope_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1610, name: "aether_alloy_slope_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1611, name: "aether_alloy_slope_top", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1612, name: "aether_alloy_slope_top_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1613, name: "aether_alloy_slope_top_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1614, name: "aether_alloy_slope_top_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_slope") },
    Block { id: 1615, name: "aether_alloy_corner", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1616, name: "aether_alloy_corner_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1617, name: "aether_alloy_corner_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1618, name: "aether_alloy_corner_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1619, name: "aether_alloy_corner_top", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1620, name: "aether_alloy_corner_top_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1621, name: "aether_alloy_corner_top_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1622, name: "aether_alloy_corner_top_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_corner") },
    Block { id: 1623, name: "aether_alloy_valley", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1624, name: "aether_alloy_valley_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1625, name: "aether_alloy_valley_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1626, name: "aether_alloy_valley_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1627, name: "aether_alloy_valley_top", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1628, name: "aether_alloy_valley_top_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1629, name: "aether_alloy_valley_top_2", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1630, name: "aether_alloy_valley_top_3", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_valley") },
    Block { id: 1631, name: "aether_alloy_ridge", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_ridge") },
    Block { id: 1632, name: "aether_alloy_ridge_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_ridge") },
    Block { id: 1633, name: "aether_alloy_ridge_top", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_ridge") },
    Block { id: 1634, name: "aether_alloy_ridge_top_1", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_ridge") },
    Block { id: 1635, name: "aether_alloy_peak", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_peak") },
    Block { id: 1636, name: "aether_alloy_peak_top", shape: Shape::Deco, hardness: 3.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("aether_alloy_peak") },
    Block { id: 1637, name: "aether_rune", shape: Shape::Cube, hardness: 1.8, faces: [484,484,484], dir_faces: [484,484,484,484], grain: [0,0,0,0], solid: true, opaque: true, light: 6, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_rune") },
    Block { id: 1638, name: "aether_alloy_diag", shape: Shape::Cube, hardness: 3.0, faces: [488,488,488], dir_faces: [488,488,488,488], grain: [0,0,0,0], solid: true, opaque: true, light: 3, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_alloy_diag") },
    Block { id: 1639, name: "aether_alloy_chevron", shape: Shape::Cube, hardness: 3.0, faces: [492,492,492], dir_faces: [492,492,492,492], grain: [0,0,0,0], solid: true, opaque: true, light: 3, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_alloy_chevron") },
    Block { id: 1640, name: "aether_alloy_lattice", shape: Shape::Cube, hardness: 3.0, faces: [496,496,496], dir_faces: [496,496,496,496], grain: [0,0,0,0], solid: true, opaque: true, light: 3, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_alloy_lattice") },
    Block { id: 1641, name: "aether_alloy_circuit", shape: Shape::Cube, hardness: 3.0, faces: [500,500,500], dir_faces: [500,500,500,500], grain: [0,0,0,0], solid: true, opaque: true, light: 3, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_alloy_circuit") },
    Block { id: 1642, name: "banner_violet", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_violet"), cat: "wood", drop: Some("banner_violet") },
    Block { id: 1643, name: "banner_violet@1", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_violet"), cat: "wood", drop: Some("banner_violet") },
    Block { id: 1644, name: "banner_violet@2", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_violet"), cat: "wood", drop: Some("banner_violet") },
    Block { id: 1645, name: "banner_violet@3", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("banner_violet"), cat: "wood", drop: Some("banner_violet") },
    Block { id: 1646, name: "lava_1", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 1647, name: "lava_2", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 1648, name: "lava_3", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 1649, name: "lava_4", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 1650, name: "lava_5", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 1651, name: "lava_6", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 1652, name: "lava_7", shape: Shape::Cube, hardness: 100.0, faces: [388,388,388], dir_faces: [388,388,388,388], grain: [0,0,0,0], solid: false, opaque: false, light: 15, tint: [1.0,1.0,1.0], model: None, cat: "liquid", drop: None },
    Block { id: 1653, name: "roof_tiles_blue", shape: Shape::Cube, hardness: 0.9, faces: [252,252,252], dir_faces: [252,252,252,252], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.55,0.68,1.35], model: None, cat: "rock", drop: Some("roof_tiles_blue") },
    Block { id: 1654, name: "roof_tiles_blue_stairs", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1655, name: "roof_tiles_blue_stairs_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1656, name: "roof_tiles_blue_stairs_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1657, name: "roof_tiles_blue_stairs_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1658, name: "roof_tiles_blue_stairs_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1659, name: "roof_tiles_blue_stairs_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1660, name: "roof_tiles_blue_stairs_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1661, name: "roof_tiles_blue_stairs_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_blue_stairs") },
    Block { id: 1662, name: "roof_tiles_blue_slab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_blue_slab") },
    Block { id: 1663, name: "roof_tiles_blue_slab_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_blue_slab") },
    Block { id: 1664, name: "roof_tiles_blue_vslab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_blue_vslab") },
    Block { id: 1665, name: "roof_tiles_blue_vslab_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_blue_vslab") },
    Block { id: 1666, name: "roof_tiles_blue_vslab_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_blue_vslab") },
    Block { id: 1667, name: "roof_tiles_blue_vslab_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_blue_vslab") },
    Block { id: 1668, name: "roof_tiles_blue_slope", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1669, name: "roof_tiles_blue_slope_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1670, name: "roof_tiles_blue_slope_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1671, name: "roof_tiles_blue_slope_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1672, name: "roof_tiles_blue_slope_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1673, name: "roof_tiles_blue_slope_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1674, name: "roof_tiles_blue_slope_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1675, name: "roof_tiles_blue_slope_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_slope") },
    Block { id: 1676, name: "roof_tiles_blue_corner", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1677, name: "roof_tiles_blue_corner_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1678, name: "roof_tiles_blue_corner_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1679, name: "roof_tiles_blue_corner_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1680, name: "roof_tiles_blue_corner_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1681, name: "roof_tiles_blue_corner_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1682, name: "roof_tiles_blue_corner_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1683, name: "roof_tiles_blue_corner_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_corner") },
    Block { id: 1684, name: "roof_tiles_blue_valley", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1685, name: "roof_tiles_blue_valley_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1686, name: "roof_tiles_blue_valley_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1687, name: "roof_tiles_blue_valley_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1688, name: "roof_tiles_blue_valley_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1689, name: "roof_tiles_blue_valley_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1690, name: "roof_tiles_blue_valley_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1691, name: "roof_tiles_blue_valley_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_valley") },
    Block { id: 1692, name: "roof_tiles_blue_ridge", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_ridge") },
    Block { id: 1693, name: "roof_tiles_blue_ridge_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_ridge") },
    Block { id: 1694, name: "roof_tiles_blue_ridge_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_ridge") },
    Block { id: 1695, name: "roof_tiles_blue_ridge_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_ridge") },
    Block { id: 1696, name: "roof_tiles_blue_peak", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_peak") },
    Block { id: 1697, name: "roof_tiles_blue_peak_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_blue_peak") },
    Block { id: 1698, name: "roof_tiles_violet", shape: Shape::Cube, hardness: 0.9, faces: [252,252,252], dir_faces: [252,252,252,252], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.9,0.6,1.3], model: None, cat: "rock", drop: Some("roof_tiles_violet") },
    Block { id: 1699, name: "roof_tiles_violet_stairs", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1700, name: "roof_tiles_violet_stairs_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1701, name: "roof_tiles_violet_stairs_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1702, name: "roof_tiles_violet_stairs_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1703, name: "roof_tiles_violet_stairs_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1704, name: "roof_tiles_violet_stairs_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1705, name: "roof_tiles_violet_stairs_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1706, name: "roof_tiles_violet_stairs_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_violet_stairs") },
    Block { id: 1707, name: "roof_tiles_violet_slab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_violet_slab") },
    Block { id: 1708, name: "roof_tiles_violet_slab_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_violet_slab") },
    Block { id: 1709, name: "roof_tiles_violet_vslab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_violet_vslab") },
    Block { id: 1710, name: "roof_tiles_violet_vslab_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_violet_vslab") },
    Block { id: 1711, name: "roof_tiles_violet_vslab_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_violet_vslab") },
    Block { id: 1712, name: "roof_tiles_violet_vslab_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_violet_vslab") },
    Block { id: 1713, name: "roof_tiles_violet_slope", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1714, name: "roof_tiles_violet_slope_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1715, name: "roof_tiles_violet_slope_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1716, name: "roof_tiles_violet_slope_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1717, name: "roof_tiles_violet_slope_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1718, name: "roof_tiles_violet_slope_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1719, name: "roof_tiles_violet_slope_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1720, name: "roof_tiles_violet_slope_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_slope") },
    Block { id: 1721, name: "roof_tiles_violet_corner", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1722, name: "roof_tiles_violet_corner_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1723, name: "roof_tiles_violet_corner_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1724, name: "roof_tiles_violet_corner_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1725, name: "roof_tiles_violet_corner_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1726, name: "roof_tiles_violet_corner_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1727, name: "roof_tiles_violet_corner_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1728, name: "roof_tiles_violet_corner_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_corner") },
    Block { id: 1729, name: "roof_tiles_violet_valley", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1730, name: "roof_tiles_violet_valley_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1731, name: "roof_tiles_violet_valley_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1732, name: "roof_tiles_violet_valley_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1733, name: "roof_tiles_violet_valley_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1734, name: "roof_tiles_violet_valley_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1735, name: "roof_tiles_violet_valley_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1736, name: "roof_tiles_violet_valley_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_valley") },
    Block { id: 1737, name: "roof_tiles_violet_ridge", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_ridge") },
    Block { id: 1738, name: "roof_tiles_violet_ridge_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_ridge") },
    Block { id: 1739, name: "roof_tiles_violet_ridge_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_ridge") },
    Block { id: 1740, name: "roof_tiles_violet_ridge_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_ridge") },
    Block { id: 1741, name: "roof_tiles_violet_peak", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_peak") },
    Block { id: 1742, name: "roof_tiles_violet_peak_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_violet_peak") },
    Block { id: 1743, name: "roof_tiles_teal", shape: Shape::Cube, hardness: 0.9, faces: [252,252,252], dir_faces: [252,252,252,252], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [0.5,1.05,1.0], model: None, cat: "rock", drop: Some("roof_tiles_teal") },
    Block { id: 1744, name: "roof_tiles_teal_stairs", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1745, name: "roof_tiles_teal_stairs_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1746, name: "roof_tiles_teal_stairs_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1747, name: "roof_tiles_teal_stairs_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1748, name: "roof_tiles_teal_stairs_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1749, name: "roof_tiles_teal_stairs_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1750, name: "roof_tiles_teal_stairs_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1751, name: "roof_tiles_teal_stairs_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("roof_tiles_teal_stairs") },
    Block { id: 1752, name: "roof_tiles_teal_slab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_teal_slab") },
    Block { id: 1753, name: "roof_tiles_teal_slab_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_teal_slab") },
    Block { id: 1754, name: "roof_tiles_teal_vslab", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_teal_vslab") },
    Block { id: 1755, name: "roof_tiles_teal_vslab_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_teal_vslab") },
    Block { id: 1756, name: "roof_tiles_teal_vslab_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_teal_vslab") },
    Block { id: 1757, name: "roof_tiles_teal_vslab_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("roof_tiles_teal_vslab") },
    Block { id: 1758, name: "roof_tiles_teal_slope", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1759, name: "roof_tiles_teal_slope_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1760, name: "roof_tiles_teal_slope_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1761, name: "roof_tiles_teal_slope_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1762, name: "roof_tiles_teal_slope_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1763, name: "roof_tiles_teal_slope_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1764, name: "roof_tiles_teal_slope_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1765, name: "roof_tiles_teal_slope_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_slope") },
    Block { id: 1766, name: "roof_tiles_teal_corner", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1767, name: "roof_tiles_teal_corner_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1768, name: "roof_tiles_teal_corner_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1769, name: "roof_tiles_teal_corner_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1770, name: "roof_tiles_teal_corner_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1771, name: "roof_tiles_teal_corner_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1772, name: "roof_tiles_teal_corner_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1773, name: "roof_tiles_teal_corner_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_corner") },
    Block { id: 1774, name: "roof_tiles_teal_valley", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1775, name: "roof_tiles_teal_valley_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1776, name: "roof_tiles_teal_valley_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1777, name: "roof_tiles_teal_valley_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1778, name: "roof_tiles_teal_valley_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1779, name: "roof_tiles_teal_valley_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1780, name: "roof_tiles_teal_valley_top_2", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1781, name: "roof_tiles_teal_valley_top_3", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_valley") },
    Block { id: 1782, name: "roof_tiles_teal_ridge", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_ridge") },
    Block { id: 1783, name: "roof_tiles_teal_ridge_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_ridge") },
    Block { id: 1784, name: "roof_tiles_teal_ridge_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_ridge") },
    Block { id: 1785, name: "roof_tiles_teal_ridge_top_1", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_ridge") },
    Block { id: 1786, name: "roof_tiles_teal_peak", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_peak") },
    Block { id: 1787, name: "roof_tiles_teal_peak_top", shape: Shape::Deco, hardness: 0.9, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("roof_tiles_teal_peak") },
    Block { id: 1788, name: "shutter_blue", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_blue"), cat: "wood", drop: Some("shutter_blue") },
    Block { id: 1789, name: "shutter_blue@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_blue"), cat: "wood", drop: Some("shutter_blue") },
    Block { id: 1790, name: "shutter_blue@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_blue"), cat: "wood", drop: Some("shutter_blue") },
    Block { id: 1791, name: "shutter_blue@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_blue"), cat: "wood", drop: Some("shutter_blue") },
    Block { id: 1792, name: "shutter_green", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_green"), cat: "wood", drop: Some("shutter_green") },
    Block { id: 1793, name: "shutter_green@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_green"), cat: "wood", drop: Some("shutter_green") },
    Block { id: 1794, name: "shutter_green@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_green"), cat: "wood", drop: Some("shutter_green") },
    Block { id: 1795, name: "shutter_green@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_green"), cat: "wood", drop: Some("shutter_green") },
    Block { id: 1796, name: "shutter_red", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_red"), cat: "wood", drop: Some("shutter_red") },
    Block { id: 1797, name: "shutter_red@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_red"), cat: "wood", drop: Some("shutter_red") },
    Block { id: 1798, name: "shutter_red@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_red"), cat: "wood", drop: Some("shutter_red") },
    Block { id: 1799, name: "shutter_red@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("shutter_red"), cat: "wood", drop: Some("shutter_red") },
    Block { id: 1800, name: "awning_violet", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_violet"), cat: "wood", drop: Some("awning_violet") },
    Block { id: 1801, name: "awning_violet@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_violet"), cat: "wood", drop: Some("awning_violet") },
    Block { id: 1802, name: "awning_violet@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_violet"), cat: "wood", drop: Some("awning_violet") },
    Block { id: 1803, name: "awning_violet@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_violet"), cat: "wood", drop: Some("awning_violet") },
    Block { id: 1804, name: "awning_green", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_green"), cat: "wood", drop: Some("awning_green") },
    Block { id: 1805, name: "awning_green@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_green"), cat: "wood", drop: Some("awning_green") },
    Block { id: 1806, name: "awning_green@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_green"), cat: "wood", drop: Some("awning_green") },
    Block { id: 1807, name: "awning_green@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_green"), cat: "wood", drop: Some("awning_green") },
    Block { id: 1808, name: "awning_teal", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_teal"), cat: "wood", drop: Some("awning_teal") },
    Block { id: 1809, name: "awning_teal@1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_teal"), cat: "wood", drop: Some("awning_teal") },
    Block { id: 1810, name: "awning_teal@2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_teal"), cat: "wood", drop: Some("awning_teal") },
    Block { id: 1811, name: "awning_teal@3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("awning_teal"), cat: "wood", drop: Some("awning_teal") },
    Block { id: 1812, name: "carpet_violet", shape: Shape::Deco, hardness: 0.2, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: false, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("carpet_violet"), cat: "wood", drop: Some("carpet_violet") },
    Block { id: 1813, name: "limestone_masonry_sill", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_sill") },
    Block { id: 1814, name: "limestone_masonry_sill_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_sill") },
    Block { id: 1815, name: "limestone_masonry_cladding", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_cladding") },
    Block { id: 1816, name: "limestone_masonry_pilaster", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_pilaster") },
    Block { id: 1817, name: "limestone_masonry_quoin", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_quoin") },
    Block { id: 1818, name: "limestone_masonry_cladding_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_cladding") },
    Block { id: 1819, name: "limestone_masonry_pilaster_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_pilaster") },
    Block { id: 1820, name: "limestone_masonry_quoin_1", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_quoin") },
    Block { id: 1821, name: "limestone_masonry_cladding_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_cladding") },
    Block { id: 1822, name: "limestone_masonry_pilaster_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_pilaster") },
    Block { id: 1823, name: "limestone_masonry_quoin_2", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_quoin") },
    Block { id: 1824, name: "limestone_masonry_cladding_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_cladding") },
    Block { id: 1825, name: "limestone_masonry_pilaster_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_pilaster") },
    Block { id: 1826, name: "limestone_masonry_quoin_3", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_quoin") },
    Block { id: 1827, name: "limestone_masonry_moulding", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1828, name: "limestone_masonry_fillet", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1829, name: "limestone_masonry_nub", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1830, name: "limestone_masonry_moulding_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1831, name: "limestone_masonry_fillet_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1832, name: "limestone_masonry_nub_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1833, name: "limestone_masonry_moulding_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1834, name: "limestone_masonry_fillet_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1835, name: "limestone_masonry_nub_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1836, name: "limestone_masonry_moulding_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1837, name: "limestone_masonry_fillet_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1838, name: "limestone_masonry_nub_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1839, name: "limestone_masonry_moulding_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1840, name: "limestone_masonry_fillet_top", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1841, name: "limestone_masonry_nub_top", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1842, name: "limestone_masonry_moulding_top_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1843, name: "limestone_masonry_fillet_top_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1844, name: "limestone_masonry_nub_top_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1845, name: "limestone_masonry_moulding_top_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1846, name: "limestone_masonry_fillet_top_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1847, name: "limestone_masonry_nub_top_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1848, name: "limestone_masonry_moulding_top_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_moulding") },
    Block { id: 1849, name: "limestone_masonry_fillet_top_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_fillet") },
    Block { id: 1850, name: "limestone_masonry_nub_top_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_nub") },
    Block { id: 1851, name: "limestone_masonry_column", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_masonry_column") },
    Block { id: 1852, name: "limestone_sill", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_sill") },
    Block { id: 1853, name: "limestone_sill_top", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_sill") },
    Block { id: 1854, name: "limestone_cladding", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_cladding") },
    Block { id: 1855, name: "limestone_pilaster", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_pilaster") },
    Block { id: 1856, name: "limestone_quoin", shape: Shape::Deco, hardness: 0.5599999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_quoin") },
    Block { id: 1857, name: "limestone_cladding_1", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_cladding") },
    Block { id: 1858, name: "limestone_pilaster_1", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_pilaster") },
    Block { id: 1859, name: "limestone_quoin_1", shape: Shape::Deco, hardness: 0.5599999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_quoin") },
    Block { id: 1860, name: "limestone_cladding_2", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_cladding") },
    Block { id: 1861, name: "limestone_pilaster_2", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_pilaster") },
    Block { id: 1862, name: "limestone_quoin_2", shape: Shape::Deco, hardness: 0.5599999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_quoin") },
    Block { id: 1863, name: "limestone_cladding_3", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_cladding") },
    Block { id: 1864, name: "limestone_pilaster_3", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_pilaster") },
    Block { id: 1865, name: "limestone_quoin_3", shape: Shape::Deco, hardness: 0.5599999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_quoin") },
    Block { id: 1866, name: "limestone_moulding", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1867, name: "limestone_fillet", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1868, name: "limestone_nub", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1869, name: "limestone_moulding_1", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1870, name: "limestone_fillet_1", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1871, name: "limestone_nub_1", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1872, name: "limestone_moulding_2", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1873, name: "limestone_fillet_2", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1874, name: "limestone_nub_2", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1875, name: "limestone_moulding_3", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1876, name: "limestone_fillet_3", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1877, name: "limestone_nub_3", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1878, name: "limestone_moulding_top", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1879, name: "limestone_fillet_top", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1880, name: "limestone_nub_top", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1881, name: "limestone_moulding_top_1", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1882, name: "limestone_fillet_top_1", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1883, name: "limestone_nub_top_1", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1884, name: "limestone_moulding_top_2", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1885, name: "limestone_fillet_top_2", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1886, name: "limestone_nub_top_2", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1887, name: "limestone_moulding_top_3", shape: Shape::Deco, hardness: 0.42, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_moulding") },
    Block { id: 1888, name: "limestone_fillet_top_3", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_fillet") },
    Block { id: 1889, name: "limestone_nub_top_3", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_nub") },
    Block { id: 1890, name: "limestone_column", shape: Shape::Deco, hardness: 0.5599999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("limestone_column") },
    Block { id: 1891, name: "sandstone_sill", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_sill") },
    Block { id: 1892, name: "sandstone_sill_top", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_sill") },
    Block { id: 1893, name: "sandstone_cladding", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_cladding") },
    Block { id: 1894, name: "sandstone_pilaster", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_pilaster") },
    Block { id: 1895, name: "sandstone_quoin", shape: Shape::Deco, hardness: 0.52, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_quoin") },
    Block { id: 1896, name: "sandstone_cladding_1", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_cladding") },
    Block { id: 1897, name: "sandstone_pilaster_1", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_pilaster") },
    Block { id: 1898, name: "sandstone_quoin_1", shape: Shape::Deco, hardness: 0.52, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_quoin") },
    Block { id: 1899, name: "sandstone_cladding_2", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_cladding") },
    Block { id: 1900, name: "sandstone_pilaster_2", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_pilaster") },
    Block { id: 1901, name: "sandstone_quoin_2", shape: Shape::Deco, hardness: 0.52, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_quoin") },
    Block { id: 1902, name: "sandstone_cladding_3", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_cladding") },
    Block { id: 1903, name: "sandstone_pilaster_3", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_pilaster") },
    Block { id: 1904, name: "sandstone_quoin_3", shape: Shape::Deco, hardness: 0.52, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_quoin") },
    Block { id: 1905, name: "sandstone_moulding", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1906, name: "sandstone_fillet", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1907, name: "sandstone_nub", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1908, name: "sandstone_moulding_1", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1909, name: "sandstone_fillet_1", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1910, name: "sandstone_nub_1", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1911, name: "sandstone_moulding_2", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1912, name: "sandstone_fillet_2", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1913, name: "sandstone_nub_2", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1914, name: "sandstone_moulding_3", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1915, name: "sandstone_fillet_3", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1916, name: "sandstone_nub_3", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1917, name: "sandstone_moulding_top", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1918, name: "sandstone_fillet_top", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1919, name: "sandstone_nub_top", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1920, name: "sandstone_moulding_top_1", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1921, name: "sandstone_fillet_top_1", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1922, name: "sandstone_nub_top_1", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1923, name: "sandstone_moulding_top_2", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1924, name: "sandstone_fillet_top_2", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1925, name: "sandstone_nub_top_2", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1926, name: "sandstone_moulding_top_3", shape: Shape::Deco, hardness: 0.39, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_moulding") },
    Block { id: 1927, name: "sandstone_fillet_top_3", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_fillet") },
    Block { id: 1928, name: "sandstone_nub_top_3", shape: Shape::Deco, hardness: 0.26, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_nub") },
    Block { id: 1929, name: "sandstone_column", shape: Shape::Deco, hardness: 0.52, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("sandstone_column") },
    Block { id: 1930, name: "marble_sill", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_sill") },
    Block { id: 1931, name: "marble_sill_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_sill") },
    Block { id: 1932, name: "marble_cladding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_cladding") },
    Block { id: 1933, name: "marble_pilaster", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_pilaster") },
    Block { id: 1934, name: "marble_quoin", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_quoin") },
    Block { id: 1935, name: "marble_cladding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_cladding") },
    Block { id: 1936, name: "marble_pilaster_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_pilaster") },
    Block { id: 1937, name: "marble_quoin_1", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_quoin") },
    Block { id: 1938, name: "marble_cladding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_cladding") },
    Block { id: 1939, name: "marble_pilaster_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_pilaster") },
    Block { id: 1940, name: "marble_quoin_2", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_quoin") },
    Block { id: 1941, name: "marble_cladding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_cladding") },
    Block { id: 1942, name: "marble_pilaster_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_pilaster") },
    Block { id: 1943, name: "marble_quoin_3", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_quoin") },
    Block { id: 1944, name: "marble_moulding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1945, name: "marble_fillet", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1946, name: "marble_nub", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1947, name: "marble_moulding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1948, name: "marble_fillet_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1949, name: "marble_nub_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1950, name: "marble_moulding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1951, name: "marble_fillet_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1952, name: "marble_nub_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1953, name: "marble_moulding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1954, name: "marble_fillet_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1955, name: "marble_nub_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1956, name: "marble_moulding_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1957, name: "marble_fillet_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1958, name: "marble_nub_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1959, name: "marble_moulding_top_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1960, name: "marble_fillet_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1961, name: "marble_nub_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1962, name: "marble_moulding_top_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1963, name: "marble_fillet_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1964, name: "marble_nub_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1965, name: "marble_moulding_top_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_moulding") },
    Block { id: 1966, name: "marble_fillet_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_fillet") },
    Block { id: 1967, name: "marble_nub_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_nub") },
    Block { id: 1968, name: "marble_column", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_column") },
    Block { id: 1969, name: "ashlar_sill", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_sill") },
    Block { id: 1970, name: "ashlar_sill_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_sill") },
    Block { id: 1971, name: "ashlar_cladding", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_cladding") },
    Block { id: 1972, name: "ashlar_pilaster", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_pilaster") },
    Block { id: 1973, name: "ashlar_quoin", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_quoin") },
    Block { id: 1974, name: "ashlar_cladding_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_cladding") },
    Block { id: 1975, name: "ashlar_pilaster_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_pilaster") },
    Block { id: 1976, name: "ashlar_quoin_1", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_quoin") },
    Block { id: 1977, name: "ashlar_cladding_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_cladding") },
    Block { id: 1978, name: "ashlar_pilaster_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_pilaster") },
    Block { id: 1979, name: "ashlar_quoin_2", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_quoin") },
    Block { id: 1980, name: "ashlar_cladding_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_cladding") },
    Block { id: 1981, name: "ashlar_pilaster_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_pilaster") },
    Block { id: 1982, name: "ashlar_quoin_3", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_quoin") },
    Block { id: 1983, name: "ashlar_moulding", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 1984, name: "ashlar_fillet", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 1985, name: "ashlar_nub", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 1986, name: "ashlar_moulding_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 1987, name: "ashlar_fillet_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 1988, name: "ashlar_nub_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 1989, name: "ashlar_moulding_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 1990, name: "ashlar_fillet_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 1991, name: "ashlar_nub_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 1992, name: "ashlar_moulding_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 1993, name: "ashlar_fillet_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 1994, name: "ashlar_nub_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 1995, name: "ashlar_moulding_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 1996, name: "ashlar_fillet_top", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 1997, name: "ashlar_nub_top", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 1998, name: "ashlar_moulding_top_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 1999, name: "ashlar_fillet_top_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 2000, name: "ashlar_nub_top_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 2001, name: "ashlar_moulding_top_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 2002, name: "ashlar_fillet_top_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 2003, name: "ashlar_nub_top_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 2004, name: "ashlar_moulding_top_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_moulding") },
    Block { id: 2005, name: "ashlar_fillet_top_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_fillet") },
    Block { id: 2006, name: "ashlar_nub_top_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_nub") },
    Block { id: 2007, name: "ashlar_column", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ashlar_column") },
    Block { id: 2008, name: "polished_stone_sill", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_sill") },
    Block { id: 2009, name: "polished_stone_sill_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_sill") },
    Block { id: 2010, name: "polished_stone_cladding", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_cladding") },
    Block { id: 2011, name: "polished_stone_pilaster", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_pilaster") },
    Block { id: 2012, name: "polished_stone_quoin", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_quoin") },
    Block { id: 2013, name: "polished_stone_cladding_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_cladding") },
    Block { id: 2014, name: "polished_stone_pilaster_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_pilaster") },
    Block { id: 2015, name: "polished_stone_quoin_1", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_quoin") },
    Block { id: 2016, name: "polished_stone_cladding_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_cladding") },
    Block { id: 2017, name: "polished_stone_pilaster_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_pilaster") },
    Block { id: 2018, name: "polished_stone_quoin_2", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_quoin") },
    Block { id: 2019, name: "polished_stone_cladding_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_cladding") },
    Block { id: 2020, name: "polished_stone_pilaster_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_pilaster") },
    Block { id: 2021, name: "polished_stone_quoin_3", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_quoin") },
    Block { id: 2022, name: "polished_stone_moulding", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2023, name: "polished_stone_fillet", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2024, name: "polished_stone_nub", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2025, name: "polished_stone_moulding_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2026, name: "polished_stone_fillet_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2027, name: "polished_stone_nub_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2028, name: "polished_stone_moulding_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2029, name: "polished_stone_fillet_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2030, name: "polished_stone_nub_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2031, name: "polished_stone_moulding_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2032, name: "polished_stone_fillet_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2033, name: "polished_stone_nub_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2034, name: "polished_stone_moulding_top", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2035, name: "polished_stone_fillet_top", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2036, name: "polished_stone_nub_top", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2037, name: "polished_stone_moulding_top_1", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2038, name: "polished_stone_fillet_top_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2039, name: "polished_stone_nub_top_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2040, name: "polished_stone_moulding_top_2", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2041, name: "polished_stone_fillet_top_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2042, name: "polished_stone_nub_top_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2043, name: "polished_stone_moulding_top_3", shape: Shape::Deco, hardness: 0.48, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_moulding") },
    Block { id: 2044, name: "polished_stone_fillet_top_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_fillet") },
    Block { id: 2045, name: "polished_stone_nub_top_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_nub") },
    Block { id: 2046, name: "polished_stone_column", shape: Shape::Deco, hardness: 0.6400000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("polished_stone_column") },
    Block { id: 2047, name: "plaster_sill", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_sill") },
    Block { id: 2048, name: "plaster_sill_top", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_sill") },
    Block { id: 2049, name: "plaster_cladding", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_cladding") },
    Block { id: 2050, name: "plaster_pilaster", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_pilaster") },
    Block { id: 2051, name: "plaster_quoin", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_quoin") },
    Block { id: 2052, name: "plaster_cladding_1", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_cladding") },
    Block { id: 2053, name: "plaster_pilaster_1", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_pilaster") },
    Block { id: 2054, name: "plaster_quoin_1", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_quoin") },
    Block { id: 2055, name: "plaster_cladding_2", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_cladding") },
    Block { id: 2056, name: "plaster_pilaster_2", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_pilaster") },
    Block { id: 2057, name: "plaster_quoin_2", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_quoin") },
    Block { id: 2058, name: "plaster_cladding_3", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_cladding") },
    Block { id: 2059, name: "plaster_pilaster_3", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_pilaster") },
    Block { id: 2060, name: "plaster_quoin_3", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_quoin") },
    Block { id: 2061, name: "plaster_moulding", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2062, name: "plaster_fillet", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2063, name: "plaster_nub", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2064, name: "plaster_moulding_1", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2065, name: "plaster_fillet_1", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2066, name: "plaster_nub_1", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2067, name: "plaster_moulding_2", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2068, name: "plaster_fillet_2", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2069, name: "plaster_nub_2", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2070, name: "plaster_moulding_3", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2071, name: "plaster_fillet_3", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2072, name: "plaster_nub_3", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2073, name: "plaster_moulding_top", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2074, name: "plaster_fillet_top", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2075, name: "plaster_nub_top", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2076, name: "plaster_moulding_top_1", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2077, name: "plaster_fillet_top_1", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2078, name: "plaster_nub_top_1", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2079, name: "plaster_moulding_top_2", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2080, name: "plaster_fillet_top_2", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2081, name: "plaster_nub_top_2", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2082, name: "plaster_moulding_top_3", shape: Shape::Deco, hardness: 0.21, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_moulding") },
    Block { id: 2083, name: "plaster_fillet_top_3", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_fillet") },
    Block { id: 2084, name: "plaster_nub_top_3", shape: Shape::Deco, hardness: 0.13999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_nub") },
    Block { id: 2085, name: "plaster_column", shape: Shape::Deco, hardness: 0.27999999999999997, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("plaster_column") },
    Block { id: 2086, name: "stone_bricks_sill", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_sill") },
    Block { id: 2087, name: "stone_bricks_sill_top", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_sill") },
    Block { id: 2088, name: "stone_bricks_cladding", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_cladding") },
    Block { id: 2089, name: "stone_bricks_pilaster", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_pilaster") },
    Block { id: 2090, name: "stone_bricks_quoin", shape: Shape::Deco, hardness: 0.6000000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_quoin") },
    Block { id: 2091, name: "stone_bricks_cladding_1", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_cladding") },
    Block { id: 2092, name: "stone_bricks_pilaster_1", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_pilaster") },
    Block { id: 2093, name: "stone_bricks_quoin_1", shape: Shape::Deco, hardness: 0.6000000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_quoin") },
    Block { id: 2094, name: "stone_bricks_cladding_2", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_cladding") },
    Block { id: 2095, name: "stone_bricks_pilaster_2", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_pilaster") },
    Block { id: 2096, name: "stone_bricks_quoin_2", shape: Shape::Deco, hardness: 0.6000000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_quoin") },
    Block { id: 2097, name: "stone_bricks_cladding_3", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_cladding") },
    Block { id: 2098, name: "stone_bricks_pilaster_3", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_pilaster") },
    Block { id: 2099, name: "stone_bricks_quoin_3", shape: Shape::Deco, hardness: 0.6000000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_quoin") },
    Block { id: 2100, name: "stone_bricks_moulding", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2101, name: "stone_bricks_fillet", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2102, name: "stone_bricks_nub", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2103, name: "stone_bricks_moulding_1", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2104, name: "stone_bricks_fillet_1", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2105, name: "stone_bricks_nub_1", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2106, name: "stone_bricks_moulding_2", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2107, name: "stone_bricks_fillet_2", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2108, name: "stone_bricks_nub_2", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2109, name: "stone_bricks_moulding_3", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2110, name: "stone_bricks_fillet_3", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2111, name: "stone_bricks_nub_3", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2112, name: "stone_bricks_moulding_top", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2113, name: "stone_bricks_fillet_top", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2114, name: "stone_bricks_nub_top", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2115, name: "stone_bricks_moulding_top_1", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2116, name: "stone_bricks_fillet_top_1", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2117, name: "stone_bricks_nub_top_1", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2118, name: "stone_bricks_moulding_top_2", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2119, name: "stone_bricks_fillet_top_2", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2120, name: "stone_bricks_nub_top_2", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2121, name: "stone_bricks_moulding_top_3", shape: Shape::Deco, hardness: 0.44999999999999996, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_moulding") },
    Block { id: 2122, name: "stone_bricks_fillet_top_3", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_fillet") },
    Block { id: 2123, name: "stone_bricks_nub_top_3", shape: Shape::Deco, hardness: 0.30000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_nub") },
    Block { id: 2124, name: "stone_bricks_column", shape: Shape::Deco, hardness: 0.6000000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("stone_bricks_column") },
    Block { id: 2125, name: "aether_marble_sill", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_sill") },
    Block { id: 2126, name: "aether_marble_sill_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_sill") },
    Block { id: 2127, name: "aether_marble_cladding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_cladding") },
    Block { id: 2128, name: "aether_marble_pilaster", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_pilaster") },
    Block { id: 2129, name: "aether_marble_quoin", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_quoin") },
    Block { id: 2130, name: "aether_marble_cladding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_cladding") },
    Block { id: 2131, name: "aether_marble_pilaster_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_pilaster") },
    Block { id: 2132, name: "aether_marble_quoin_1", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_quoin") },
    Block { id: 2133, name: "aether_marble_cladding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_cladding") },
    Block { id: 2134, name: "aether_marble_pilaster_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_pilaster") },
    Block { id: 2135, name: "aether_marble_quoin_2", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_quoin") },
    Block { id: 2136, name: "aether_marble_cladding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_cladding") },
    Block { id: 2137, name: "aether_marble_pilaster_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_pilaster") },
    Block { id: 2138, name: "aether_marble_quoin_3", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_quoin") },
    Block { id: 2139, name: "aether_marble_moulding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2140, name: "aether_marble_fillet", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2141, name: "aether_marble_nub", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2142, name: "aether_marble_moulding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2143, name: "aether_marble_fillet_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2144, name: "aether_marble_nub_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2145, name: "aether_marble_moulding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2146, name: "aether_marble_fillet_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2147, name: "aether_marble_nub_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2148, name: "aether_marble_moulding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2149, name: "aether_marble_fillet_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2150, name: "aether_marble_nub_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2151, name: "aether_marble_moulding_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2152, name: "aether_marble_fillet_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2153, name: "aether_marble_nub_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2154, name: "aether_marble_moulding_top_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2155, name: "aether_marble_fillet_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2156, name: "aether_marble_nub_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2157, name: "aether_marble_moulding_top_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2158, name: "aether_marble_fillet_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2159, name: "aether_marble_nub_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2160, name: "aether_marble_moulding_top_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_moulding") },
    Block { id: 2161, name: "aether_marble_fillet_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_fillet") },
    Block { id: 2162, name: "aether_marble_nub_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_nub") },
    Block { id: 2163, name: "aether_marble_column", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_marble_column") },
    Block { id: 2164, name: "planks_sill", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_sill") },
    Block { id: 2165, name: "planks_sill_top", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_sill") },
    Block { id: 2166, name: "planks_cladding", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_cladding") },
    Block { id: 2167, name: "planks_pilaster", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_pilaster") },
    Block { id: 2168, name: "planks_quoin", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_quoin") },
    Block { id: 2169, name: "planks_cladding_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_cladding") },
    Block { id: 2170, name: "planks_pilaster_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_pilaster") },
    Block { id: 2171, name: "planks_quoin_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_quoin") },
    Block { id: 2172, name: "planks_cladding_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_cladding") },
    Block { id: 2173, name: "planks_pilaster_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_pilaster") },
    Block { id: 2174, name: "planks_quoin_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_quoin") },
    Block { id: 2175, name: "planks_cladding_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_cladding") },
    Block { id: 2176, name: "planks_pilaster_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_pilaster") },
    Block { id: 2177, name: "planks_quoin_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_quoin") },
    Block { id: 2178, name: "planks_moulding", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2179, name: "planks_fillet", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2180, name: "planks_nub", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2181, name: "planks_moulding_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2182, name: "planks_fillet_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2183, name: "planks_nub_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2184, name: "planks_moulding_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2185, name: "planks_fillet_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2186, name: "planks_nub_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2187, name: "planks_moulding_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2188, name: "planks_fillet_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2189, name: "planks_nub_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2190, name: "planks_moulding_top", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2191, name: "planks_fillet_top", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2192, name: "planks_nub_top", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2193, name: "planks_moulding_top_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2194, name: "planks_fillet_top_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2195, name: "planks_nub_top_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2196, name: "planks_moulding_top_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2197, name: "planks_fillet_top_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2198, name: "planks_nub_top_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2199, name: "planks_moulding_top_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_moulding") },
    Block { id: 2200, name: "planks_fillet_top_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_fillet") },
    Block { id: 2201, name: "planks_nub_top_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_nub") },
    Block { id: 2202, name: "planks_column", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_column") },
    Block { id: 2203, name: "planks_dark_sill", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_sill") },
    Block { id: 2204, name: "planks_dark_sill_top", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_sill") },
    Block { id: 2205, name: "planks_dark_cladding", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_cladding") },
    Block { id: 2206, name: "planks_dark_pilaster", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_pilaster") },
    Block { id: 2207, name: "planks_dark_quoin", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_quoin") },
    Block { id: 2208, name: "planks_dark_cladding_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_cladding") },
    Block { id: 2209, name: "planks_dark_pilaster_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_pilaster") },
    Block { id: 2210, name: "planks_dark_quoin_1", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_quoin") },
    Block { id: 2211, name: "planks_dark_cladding_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_cladding") },
    Block { id: 2212, name: "planks_dark_pilaster_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_pilaster") },
    Block { id: 2213, name: "planks_dark_quoin_2", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_quoin") },
    Block { id: 2214, name: "planks_dark_cladding_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_cladding") },
    Block { id: 2215, name: "planks_dark_pilaster_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_pilaster") },
    Block { id: 2216, name: "planks_dark_quoin_3", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_quoin") },
    Block { id: 2217, name: "planks_dark_moulding", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2218, name: "planks_dark_fillet", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2219, name: "planks_dark_nub", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2220, name: "planks_dark_moulding_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2221, name: "planks_dark_fillet_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2222, name: "planks_dark_nub_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2223, name: "planks_dark_moulding_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2224, name: "planks_dark_fillet_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2225, name: "planks_dark_nub_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2226, name: "planks_dark_moulding_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2227, name: "planks_dark_fillet_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2228, name: "planks_dark_nub_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2229, name: "planks_dark_moulding_top", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2230, name: "planks_dark_fillet_top", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2231, name: "planks_dark_nub_top", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2232, name: "planks_dark_moulding_top_1", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2233, name: "planks_dark_fillet_top_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2234, name: "planks_dark_nub_top_1", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2235, name: "planks_dark_moulding_top_2", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2236, name: "planks_dark_fillet_top_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2237, name: "planks_dark_nub_top_2", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2238, name: "planks_dark_moulding_top_3", shape: Shape::Deco, hardness: 0.24, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_moulding") },
    Block { id: 2239, name: "planks_dark_fillet_top_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_fillet") },
    Block { id: 2240, name: "planks_dark_nub_top_3", shape: Shape::Deco, hardness: 0.16000000000000003, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_nub") },
    Block { id: 2241, name: "planks_dark_column", shape: Shape::Deco, hardness: 0.32000000000000006, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "wood", drop: Some("planks_dark_column") },
    Block { id: 2242, name: "marble_ivory", shape: Shape::Cube, hardness: 1.8, faces: [256,256,256], dir_faces: [256,256,256,256], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,0.93,0.8], model: None, cat: "rock", drop: Some("marble_ivory") },
    Block { id: 2243, name: "marble_veined", shape: Shape::Cube, hardness: 1.8, faces: [504,504,504], dir_faces: [504,504,504,504], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("marble_veined") },
    Block { id: 2244, name: "marble_polished", shape: Shape::Cube, hardness: 1.8, faces: [508,508,508], dir_faces: [508,508,508,508], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("marble_polished") },
    Block { id: 2245, name: "marble_frieze", shape: Shape::Cube, hardness: 1.8, faces: [512,512,512], dir_faces: [512,512,512,512], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("marble_frieze") },
    Block { id: 2246, name: "bronze", shape: Shape::Cube, hardness: 2.5, faces: [516,516,516], dir_faces: [516,516,516,516], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("bronze") },
    Block { id: 2247, name: "marble_ivory_stairs", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2248, name: "marble_ivory_stairs_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2249, name: "marble_ivory_stairs_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2250, name: "marble_ivory_stairs_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2251, name: "marble_ivory_stairs_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2252, name: "marble_ivory_stairs_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2253, name: "marble_ivory_stairs_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2254, name: "marble_ivory_stairs_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_ivory_stairs") },
    Block { id: 2255, name: "marble_ivory_slab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_slab") },
    Block { id: 2256, name: "marble_ivory_slab_top", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_slab") },
    Block { id: 2257, name: "marble_ivory_vslab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_vslab") },
    Block { id: 2258, name: "marble_ivory_vslab_1", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_vslab") },
    Block { id: 2259, name: "marble_ivory_vslab_2", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_vslab") },
    Block { id: 2260, name: "marble_ivory_vslab_3", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_vslab") },
    Block { id: 2261, name: "marble_ivory_sill", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_sill") },
    Block { id: 2262, name: "marble_ivory_sill_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_sill") },
    Block { id: 2263, name: "marble_ivory_cladding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_cladding") },
    Block { id: 2264, name: "marble_ivory_pilaster", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_pilaster") },
    Block { id: 2265, name: "marble_ivory_quoin", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_quoin") },
    Block { id: 2266, name: "marble_ivory_cladding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_cladding") },
    Block { id: 2267, name: "marble_ivory_pilaster_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_pilaster") },
    Block { id: 2268, name: "marble_ivory_quoin_1", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_quoin") },
    Block { id: 2269, name: "marble_ivory_cladding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_cladding") },
    Block { id: 2270, name: "marble_ivory_pilaster_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_pilaster") },
    Block { id: 2271, name: "marble_ivory_quoin_2", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_quoin") },
    Block { id: 2272, name: "marble_ivory_cladding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_cladding") },
    Block { id: 2273, name: "marble_ivory_pilaster_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_pilaster") },
    Block { id: 2274, name: "marble_ivory_quoin_3", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_quoin") },
    Block { id: 2275, name: "marble_ivory_moulding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2276, name: "marble_ivory_fillet", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2277, name: "marble_ivory_nub", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2278, name: "marble_ivory_moulding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2279, name: "marble_ivory_fillet_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2280, name: "marble_ivory_nub_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2281, name: "marble_ivory_moulding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2282, name: "marble_ivory_fillet_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2283, name: "marble_ivory_nub_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2284, name: "marble_ivory_moulding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2285, name: "marble_ivory_fillet_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2286, name: "marble_ivory_nub_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2287, name: "marble_ivory_moulding_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2288, name: "marble_ivory_fillet_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2289, name: "marble_ivory_nub_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2290, name: "marble_ivory_moulding_top_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2291, name: "marble_ivory_fillet_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2292, name: "marble_ivory_nub_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2293, name: "marble_ivory_moulding_top_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2294, name: "marble_ivory_fillet_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2295, name: "marble_ivory_nub_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2296, name: "marble_ivory_moulding_top_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_moulding") },
    Block { id: 2297, name: "marble_ivory_fillet_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_fillet") },
    Block { id: 2298, name: "marble_ivory_nub_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_nub") },
    Block { id: 2299, name: "marble_ivory_column", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_ivory_column") },
    Block { id: 2300, name: "marble_veined_stairs", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2301, name: "marble_veined_stairs_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2302, name: "marble_veined_stairs_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2303, name: "marble_veined_stairs_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2304, name: "marble_veined_stairs_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2305, name: "marble_veined_stairs_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2306, name: "marble_veined_stairs_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2307, name: "marble_veined_stairs_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_veined_stairs") },
    Block { id: 2308, name: "marble_veined_slab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_slab") },
    Block { id: 2309, name: "marble_veined_slab_top", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_slab") },
    Block { id: 2310, name: "marble_veined_vslab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_vslab") },
    Block { id: 2311, name: "marble_veined_vslab_1", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_vslab") },
    Block { id: 2312, name: "marble_veined_vslab_2", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_vslab") },
    Block { id: 2313, name: "marble_veined_vslab_3", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_vslab") },
    Block { id: 2314, name: "marble_veined_sill", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_sill") },
    Block { id: 2315, name: "marble_veined_sill_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_sill") },
    Block { id: 2316, name: "marble_veined_cladding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_cladding") },
    Block { id: 2317, name: "marble_veined_pilaster", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_pilaster") },
    Block { id: 2318, name: "marble_veined_quoin", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_quoin") },
    Block { id: 2319, name: "marble_veined_cladding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_cladding") },
    Block { id: 2320, name: "marble_veined_pilaster_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_pilaster") },
    Block { id: 2321, name: "marble_veined_quoin_1", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_quoin") },
    Block { id: 2322, name: "marble_veined_cladding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_cladding") },
    Block { id: 2323, name: "marble_veined_pilaster_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_pilaster") },
    Block { id: 2324, name: "marble_veined_quoin_2", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_quoin") },
    Block { id: 2325, name: "marble_veined_cladding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_cladding") },
    Block { id: 2326, name: "marble_veined_pilaster_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_pilaster") },
    Block { id: 2327, name: "marble_veined_quoin_3", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_quoin") },
    Block { id: 2328, name: "marble_veined_moulding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2329, name: "marble_veined_fillet", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2330, name: "marble_veined_nub", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2331, name: "marble_veined_moulding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2332, name: "marble_veined_fillet_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2333, name: "marble_veined_nub_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2334, name: "marble_veined_moulding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2335, name: "marble_veined_fillet_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2336, name: "marble_veined_nub_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2337, name: "marble_veined_moulding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2338, name: "marble_veined_fillet_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2339, name: "marble_veined_nub_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2340, name: "marble_veined_moulding_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2341, name: "marble_veined_fillet_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2342, name: "marble_veined_nub_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2343, name: "marble_veined_moulding_top_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2344, name: "marble_veined_fillet_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2345, name: "marble_veined_nub_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2346, name: "marble_veined_moulding_top_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2347, name: "marble_veined_fillet_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2348, name: "marble_veined_nub_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2349, name: "marble_veined_moulding_top_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_moulding") },
    Block { id: 2350, name: "marble_veined_fillet_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_fillet") },
    Block { id: 2351, name: "marble_veined_nub_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_nub") },
    Block { id: 2352, name: "marble_veined_column", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_veined_column") },
    Block { id: 2353, name: "marble_polished_stairs", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2354, name: "marble_polished_stairs_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2355, name: "marble_polished_stairs_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2356, name: "marble_polished_stairs_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2357, name: "marble_polished_stairs_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2358, name: "marble_polished_stairs_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2359, name: "marble_polished_stairs_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2360, name: "marble_polished_stairs_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("marble_polished_stairs") },
    Block { id: 2361, name: "marble_polished_slab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_slab") },
    Block { id: 2362, name: "marble_polished_slab_top", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_slab") },
    Block { id: 2363, name: "marble_polished_vslab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_vslab") },
    Block { id: 2364, name: "marble_polished_vslab_1", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_vslab") },
    Block { id: 2365, name: "marble_polished_vslab_2", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_vslab") },
    Block { id: 2366, name: "marble_polished_vslab_3", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_vslab") },
    Block { id: 2367, name: "marble_polished_sill", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_sill") },
    Block { id: 2368, name: "marble_polished_sill_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_sill") },
    Block { id: 2369, name: "marble_polished_cladding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_cladding") },
    Block { id: 2370, name: "marble_polished_pilaster", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_pilaster") },
    Block { id: 2371, name: "marble_polished_quoin", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_quoin") },
    Block { id: 2372, name: "marble_polished_cladding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_cladding") },
    Block { id: 2373, name: "marble_polished_pilaster_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_pilaster") },
    Block { id: 2374, name: "marble_polished_quoin_1", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_quoin") },
    Block { id: 2375, name: "marble_polished_cladding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_cladding") },
    Block { id: 2376, name: "marble_polished_pilaster_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_pilaster") },
    Block { id: 2377, name: "marble_polished_quoin_2", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_quoin") },
    Block { id: 2378, name: "marble_polished_cladding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_cladding") },
    Block { id: 2379, name: "marble_polished_pilaster_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_pilaster") },
    Block { id: 2380, name: "marble_polished_quoin_3", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_quoin") },
    Block { id: 2381, name: "marble_polished_moulding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2382, name: "marble_polished_fillet", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2383, name: "marble_polished_nub", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2384, name: "marble_polished_moulding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2385, name: "marble_polished_fillet_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2386, name: "marble_polished_nub_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2387, name: "marble_polished_moulding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2388, name: "marble_polished_fillet_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2389, name: "marble_polished_nub_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2390, name: "marble_polished_moulding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2391, name: "marble_polished_fillet_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2392, name: "marble_polished_nub_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2393, name: "marble_polished_moulding_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2394, name: "marble_polished_fillet_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2395, name: "marble_polished_nub_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2396, name: "marble_polished_moulding_top_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2397, name: "marble_polished_fillet_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2398, name: "marble_polished_nub_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2399, name: "marble_polished_moulding_top_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2400, name: "marble_polished_fillet_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2401, name: "marble_polished_nub_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2402, name: "marble_polished_moulding_top_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_moulding") },
    Block { id: 2403, name: "marble_polished_fillet_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_fillet") },
    Block { id: 2404, name: "marble_polished_nub_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_nub") },
    Block { id: 2405, name: "marble_polished_column", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("marble_polished_column") },
    Block { id: 2406, name: "bronze_stairs", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2407, name: "bronze_stairs_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2408, name: "bronze_stairs_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2409, name: "bronze_stairs_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2410, name: "bronze_stairs_top", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2411, name: "bronze_stairs_top_1", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2412, name: "bronze_stairs_top_2", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2413, name: "bronze_stairs_top_3", shape: Shape::Deco, hardness: 1.8, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("bronze_stairs") },
    Block { id: 2414, name: "bronze_slab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_slab") },
    Block { id: 2415, name: "bronze_slab_top", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_slab") },
    Block { id: 2416, name: "bronze_vslab", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_vslab") },
    Block { id: 2417, name: "bronze_vslab_1", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_vslab") },
    Block { id: 2418, name: "bronze_vslab_2", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_vslab") },
    Block { id: 2419, name: "bronze_vslab_3", shape: Shape::Deco, hardness: 1.08, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_vslab") },
    Block { id: 2420, name: "bronze_sill", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_sill") },
    Block { id: 2421, name: "bronze_sill_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_sill") },
    Block { id: 2422, name: "bronze_cladding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_cladding") },
    Block { id: 2423, name: "bronze_pilaster", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_pilaster") },
    Block { id: 2424, name: "bronze_quoin", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_quoin") },
    Block { id: 2425, name: "bronze_cladding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_cladding") },
    Block { id: 2426, name: "bronze_pilaster_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_pilaster") },
    Block { id: 2427, name: "bronze_quoin_1", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_quoin") },
    Block { id: 2428, name: "bronze_cladding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_cladding") },
    Block { id: 2429, name: "bronze_pilaster_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_pilaster") },
    Block { id: 2430, name: "bronze_quoin_2", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_quoin") },
    Block { id: 2431, name: "bronze_cladding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_cladding") },
    Block { id: 2432, name: "bronze_pilaster_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_pilaster") },
    Block { id: 2433, name: "bronze_quoin_3", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_quoin") },
    Block { id: 2434, name: "bronze_moulding", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2435, name: "bronze_fillet", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2436, name: "bronze_nub", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2437, name: "bronze_moulding_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2438, name: "bronze_fillet_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2439, name: "bronze_nub_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2440, name: "bronze_moulding_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2441, name: "bronze_fillet_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2442, name: "bronze_nub_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2443, name: "bronze_moulding_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2444, name: "bronze_fillet_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2445, name: "bronze_nub_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2446, name: "bronze_moulding_top", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2447, name: "bronze_fillet_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2448, name: "bronze_nub_top", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2449, name: "bronze_moulding_top_1", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2450, name: "bronze_fillet_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2451, name: "bronze_nub_top_1", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2452, name: "bronze_moulding_top_2", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2453, name: "bronze_fillet_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2454, name: "bronze_nub_top_2", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2455, name: "bronze_moulding_top_3", shape: Shape::Deco, hardness: 0.54, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_moulding") },
    Block { id: 2456, name: "bronze_fillet_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_fillet") },
    Block { id: 2457, name: "bronze_nub_top_3", shape: Shape::Deco, hardness: 0.36000000000000004, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_nub") },
    Block { id: 2458, name: "bronze_column", shape: Shape::Deco, hardness: 0.7200000000000001, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("bronze_column") },
    Block { id: 2459, name: "aether_gold_sill", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_sill") },
    Block { id: 2460, name: "aether_gold_sill_top", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_sill") },
    Block { id: 2461, name: "aether_gold_cladding", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_cladding") },
    Block { id: 2462, name: "aether_gold_pilaster", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_pilaster") },
    Block { id: 2463, name: "aether_gold_quoin", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_quoin") },
    Block { id: 2464, name: "aether_gold_cladding_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_cladding") },
    Block { id: 2465, name: "aether_gold_pilaster_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_pilaster") },
    Block { id: 2466, name: "aether_gold_quoin_1", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_quoin") },
    Block { id: 2467, name: "aether_gold_cladding_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_cladding") },
    Block { id: 2468, name: "aether_gold_pilaster_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_pilaster") },
    Block { id: 2469, name: "aether_gold_quoin_2", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_quoin") },
    Block { id: 2470, name: "aether_gold_cladding_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_cladding") },
    Block { id: 2471, name: "aether_gold_pilaster_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_pilaster") },
    Block { id: 2472, name: "aether_gold_quoin_3", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_quoin") },
    Block { id: 2473, name: "aether_gold_moulding", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2474, name: "aether_gold_fillet", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2475, name: "aether_gold_nub", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2476, name: "aether_gold_moulding_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2477, name: "aether_gold_fillet_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2478, name: "aether_gold_nub_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2479, name: "aether_gold_moulding_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2480, name: "aether_gold_fillet_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2481, name: "aether_gold_nub_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2482, name: "aether_gold_moulding_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2483, name: "aether_gold_fillet_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2484, name: "aether_gold_nub_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2485, name: "aether_gold_moulding_top", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2486, name: "aether_gold_fillet_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2487, name: "aether_gold_nub_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2488, name: "aether_gold_moulding_top_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2489, name: "aether_gold_fillet_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2490, name: "aether_gold_nub_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2491, name: "aether_gold_moulding_top_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2492, name: "aether_gold_fillet_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2493, name: "aether_gold_nub_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2494, name: "aether_gold_moulding_top_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_moulding") },
    Block { id: 2495, name: "aether_gold_fillet_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_fillet") },
    Block { id: 2496, name: "aether_gold_nub_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_nub") },
    Block { id: 2497, name: "aether_gold_column", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("aether_gold_column") },
    Block { id: 2498, name: "window_lit", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 6, tint: [1.0,1.0,1.0], model: Some("window"), cat: "wood", drop: Some("window_lit") },
    Block { id: 2499, name: "window_lit_x", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 6, tint: [1.0,1.0,1.0], model: Some("window"), cat: "wood", drop: Some("window_lit") },
    Block { id: 2500, name: "gold_patina", shape: Shape::Cube, hardness: 2.5, faces: [520,520,520], dir_faces: [520,520,520,520], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("gold_patina") },
    Block { id: 2501, name: "gold_patina_stairs", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2502, name: "gold_patina_stairs_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2503, name: "gold_patina_stairs_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2504, name: "gold_patina_stairs_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2505, name: "gold_patina_stairs_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2506, name: "gold_patina_stairs_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2507, name: "gold_patina_stairs_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2508, name: "gold_patina_stairs_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("gold_patina_stairs") },
    Block { id: 2509, name: "gold_patina_slab", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_slab") },
    Block { id: 2510, name: "gold_patina_slab_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_slab") },
    Block { id: 2511, name: "gold_patina_vslab", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_vslab") },
    Block { id: 2512, name: "gold_patina_vslab_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_vslab") },
    Block { id: 2513, name: "gold_patina_vslab_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_vslab") },
    Block { id: 2514, name: "gold_patina_vslab_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_vslab") },
    Block { id: 2515, name: "gold_patina_sill", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_sill") },
    Block { id: 2516, name: "gold_patina_sill_top", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_sill") },
    Block { id: 2517, name: "gold_patina_cladding", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_cladding") },
    Block { id: 2518, name: "gold_patina_pilaster", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_pilaster") },
    Block { id: 2519, name: "gold_patina_quoin", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_quoin") },
    Block { id: 2520, name: "gold_patina_cladding_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_cladding") },
    Block { id: 2521, name: "gold_patina_pilaster_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_pilaster") },
    Block { id: 2522, name: "gold_patina_quoin_1", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_quoin") },
    Block { id: 2523, name: "gold_patina_cladding_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_cladding") },
    Block { id: 2524, name: "gold_patina_pilaster_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_pilaster") },
    Block { id: 2525, name: "gold_patina_quoin_2", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_quoin") },
    Block { id: 2526, name: "gold_patina_cladding_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_cladding") },
    Block { id: 2527, name: "gold_patina_pilaster_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_pilaster") },
    Block { id: 2528, name: "gold_patina_quoin_3", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_quoin") },
    Block { id: 2529, name: "gold_patina_moulding", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2530, name: "gold_patina_fillet", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2531, name: "gold_patina_nub", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2532, name: "gold_patina_moulding_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2533, name: "gold_patina_fillet_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2534, name: "gold_patina_nub_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2535, name: "gold_patina_moulding_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2536, name: "gold_patina_fillet_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2537, name: "gold_patina_nub_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2538, name: "gold_patina_moulding_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2539, name: "gold_patina_fillet_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2540, name: "gold_patina_nub_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2541, name: "gold_patina_moulding_top", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2542, name: "gold_patina_fillet_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2543, name: "gold_patina_nub_top", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2544, name: "gold_patina_moulding_top_1", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2545, name: "gold_patina_fillet_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2546, name: "gold_patina_nub_top_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2547, name: "gold_patina_moulding_top_2", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2548, name: "gold_patina_fillet_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2549, name: "gold_patina_nub_top_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2550, name: "gold_patina_moulding_top_3", shape: Shape::Deco, hardness: 0.75, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_moulding") },
    Block { id: 2551, name: "gold_patina_fillet_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_fillet") },
    Block { id: 2552, name: "gold_patina_nub_top_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_nub") },
    Block { id: 2553, name: "gold_patina_column", shape: Shape::Deco, hardness: 1.0, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("gold_patina_column") },
    Block { id: 2554, name: "marble_slope", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2555, name: "marble_slope_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2556, name: "marble_slope_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2557, name: "marble_slope_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2558, name: "marble_slope_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2559, name: "marble_slope_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2560, name: "marble_slope_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2561, name: "marble_slope_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_slope") },
    Block { id: 2562, name: "marble_corner", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2563, name: "marble_corner_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2564, name: "marble_corner_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2565, name: "marble_corner_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2566, name: "marble_corner_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2567, name: "marble_corner_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2568, name: "marble_corner_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2569, name: "marble_corner_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_corner") },
    Block { id: 2570, name: "marble_valley", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2571, name: "marble_valley_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2572, name: "marble_valley_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2573, name: "marble_valley_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2574, name: "marble_valley_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2575, name: "marble_valley_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2576, name: "marble_valley_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2577, name: "marble_valley_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_valley") },
    Block { id: 2578, name: "marble_ridge", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ridge") },
    Block { id: 2579, name: "marble_ridge_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ridge") },
    Block { id: 2580, name: "marble_ridge_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ridge") },
    Block { id: 2581, name: "marble_ridge_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ridge") },
    Block { id: 2582, name: "marble_peak", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_peak") },
    Block { id: 2583, name: "marble_peak_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_peak") },
    Block { id: 2584, name: "marble_ivory_slope", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2585, name: "marble_ivory_slope_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2586, name: "marble_ivory_slope_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2587, name: "marble_ivory_slope_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2588, name: "marble_ivory_slope_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2589, name: "marble_ivory_slope_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2590, name: "marble_ivory_slope_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2591, name: "marble_ivory_slope_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_slope") },
    Block { id: 2592, name: "marble_ivory_corner", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2593, name: "marble_ivory_corner_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2594, name: "marble_ivory_corner_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2595, name: "marble_ivory_corner_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2596, name: "marble_ivory_corner_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2597, name: "marble_ivory_corner_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2598, name: "marble_ivory_corner_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2599, name: "marble_ivory_corner_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_corner") },
    Block { id: 2600, name: "marble_ivory_valley", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2601, name: "marble_ivory_valley_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2602, name: "marble_ivory_valley_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2603, name: "marble_ivory_valley_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2604, name: "marble_ivory_valley_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2605, name: "marble_ivory_valley_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2606, name: "marble_ivory_valley_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2607, name: "marble_ivory_valley_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_valley") },
    Block { id: 2608, name: "marble_ivory_ridge", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_ridge") },
    Block { id: 2609, name: "marble_ivory_ridge_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_ridge") },
    Block { id: 2610, name: "marble_ivory_ridge_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_ridge") },
    Block { id: 2611, name: "marble_ivory_ridge_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_ridge") },
    Block { id: 2612, name: "marble_ivory_peak", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_peak") },
    Block { id: 2613, name: "marble_ivory_peak_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("marble_ivory_peak") },
    Block { id: 2614, name: "limestone_slope", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2615, name: "limestone_slope_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2616, name: "limestone_slope_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2617, name: "limestone_slope_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2618, name: "limestone_slope_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2619, name: "limestone_slope_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2620, name: "limestone_slope_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2621, name: "limestone_slope_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_slope") },
    Block { id: 2622, name: "limestone_corner", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2623, name: "limestone_corner_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2624, name: "limestone_corner_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2625, name: "limestone_corner_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2626, name: "limestone_corner_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2627, name: "limestone_corner_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2628, name: "limestone_corner_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2629, name: "limestone_corner_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_corner") },
    Block { id: 2630, name: "limestone_valley", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2631, name: "limestone_valley_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2632, name: "limestone_valley_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2633, name: "limestone_valley_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2634, name: "limestone_valley_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2635, name: "limestone_valley_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2636, name: "limestone_valley_top_2", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2637, name: "limestone_valley_top_3", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_valley") },
    Block { id: 2638, name: "limestone_ridge", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_ridge") },
    Block { id: 2639, name: "limestone_ridge_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_ridge") },
    Block { id: 2640, name: "limestone_ridge_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_ridge") },
    Block { id: 2641, name: "limestone_ridge_top_1", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_ridge") },
    Block { id: 2642, name: "limestone_peak", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_peak") },
    Block { id: 2643, name: "limestone_peak_top", shape: Shape::Deco, hardness: 1.6, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("limestone_peak") },
    Block { id: 2644, name: "dome_glass", shape: Shape::Cube, hardness: 0.5, faces: [524,524,524], dir_faces: [524,524,524,524], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("dome_glass") },
    Block { id: 2645, name: "gold_patina_slope", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2646, name: "gold_patina_slope_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2647, name: "gold_patina_slope_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2648, name: "gold_patina_slope_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2649, name: "gold_patina_slope_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2650, name: "gold_patina_slope_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2651, name: "gold_patina_slope_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2652, name: "gold_patina_slope_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_slope") },
    Block { id: 2653, name: "gold_patina_corner", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2654, name: "gold_patina_corner_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2655, name: "gold_patina_corner_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2656, name: "gold_patina_corner_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2657, name: "gold_patina_corner_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2658, name: "gold_patina_corner_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2659, name: "gold_patina_corner_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2660, name: "gold_patina_corner_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_corner") },
    Block { id: 2661, name: "gold_patina_valley", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2662, name: "gold_patina_valley_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2663, name: "gold_patina_valley_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2664, name: "gold_patina_valley_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2665, name: "gold_patina_valley_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2666, name: "gold_patina_valley_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2667, name: "gold_patina_valley_top_2", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2668, name: "gold_patina_valley_top_3", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_valley") },
    Block { id: 2669, name: "gold_patina_ridge", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_ridge") },
    Block { id: 2670, name: "gold_patina_ridge_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_ridge") },
    Block { id: 2671, name: "gold_patina_ridge_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_ridge") },
    Block { id: 2672, name: "gold_patina_ridge_top_1", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_ridge") },
    Block { id: 2673, name: "gold_patina_peak", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_peak") },
    Block { id: 2674, name: "gold_patina_peak_top", shape: Shape::Deco, hardness: 2.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("gold_patina_peak") },
    Block { id: 2675, name: "stone_bricks_slope", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2676, name: "stone_bricks_slope_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2677, name: "stone_bricks_slope_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2678, name: "stone_bricks_slope_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2679, name: "stone_bricks_slope_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2680, name: "stone_bricks_slope_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2681, name: "stone_bricks_slope_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2682, name: "stone_bricks_slope_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_slope") },
    Block { id: 2683, name: "stone_bricks_corner", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2684, name: "stone_bricks_corner_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2685, name: "stone_bricks_corner_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2686, name: "stone_bricks_corner_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2687, name: "stone_bricks_corner_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2688, name: "stone_bricks_corner_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2689, name: "stone_bricks_corner_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2690, name: "stone_bricks_corner_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_corner") },
    Block { id: 2691, name: "stone_bricks_valley", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2692, name: "stone_bricks_valley_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2693, name: "stone_bricks_valley_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2694, name: "stone_bricks_valley_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2695, name: "stone_bricks_valley_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2696, name: "stone_bricks_valley_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2697, name: "stone_bricks_valley_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2698, name: "stone_bricks_valley_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_valley") },
    Block { id: 2699, name: "stone_bricks_ridge", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_ridge") },
    Block { id: 2700, name: "stone_bricks_ridge_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_ridge") },
    Block { id: 2701, name: "stone_bricks_ridge_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_ridge") },
    Block { id: 2702, name: "stone_bricks_ridge_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_ridge") },
    Block { id: 2703, name: "stone_bricks_peak", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_peak") },
    Block { id: 2704, name: "stone_bricks_peak_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("stone_bricks_peak") },
    Block { id: 2705, name: "verriere", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("verriere"), cat: "rock", drop: Some("verriere") },
    Block { id: 2706, name: "verriere_pente_0", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("verriere_pente"), cat: "rock", drop: Some("verriere") },
    Block { id: 2707, name: "verriere_pente_1", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("verriere_pente"), cat: "rock", drop: Some("verriere") },
    Block { id: 2708, name: "verriere_pente_2", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("verriere_pente"), cat: "rock", drop: Some("verriere") },
    Block { id: 2709, name: "verriere_pente_3", shape: Shape::Deco, hardness: 0.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("verriere_pente"), cat: "rock", drop: Some("verriere") },
    Block { id: 2710, name: "aether_vein", shape: Shape::Cube, hardness: 2.0, faces: [528,528,528], dir_faces: [528,528,528,528], grain: [0,0,0,0], solid: true, opaque: true, light: 4, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("aether_vein") },
    Block { id: 2711, name: "ochre_sandstone", shape: Shape::Cube, hardness: 1.5, faces: [532,532,532], dir_faces: [532,532,532,532], grain: [0,0,0,0], solid: true, opaque: true, light: 0, tint: [1.0,1.0,1.0], model: None, cat: "rock", drop: Some("ochre_sandstone") },
    Block { id: 2712, name: "ochre_sandstone_stairs", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2713, name: "ochre_sandstone_stairs_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2714, name: "ochre_sandstone_stairs_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2715, name: "ochre_sandstone_stairs_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2716, name: "ochre_sandstone_stairs_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2717, name: "ochre_sandstone_stairs_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2718, name: "ochre_sandstone_stairs_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2719, name: "ochre_sandstone_stairs_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("stairs"), cat: "rock", drop: Some("ochre_sandstone_stairs") },
    Block { id: 2720, name: "ochre_sandstone_slab", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ochre_sandstone_slab") },
    Block { id: 2721, name: "ochre_sandstone_slab_top", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ochre_sandstone_slab") },
    Block { id: 2722, name: "ochre_sandstone_vslab", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ochre_sandstone_vslab") },
    Block { id: 2723, name: "ochre_sandstone_vslab_1", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ochre_sandstone_vslab") },
    Block { id: 2724, name: "ochre_sandstone_vslab_2", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ochre_sandstone_vslab") },
    Block { id: 2725, name: "ochre_sandstone_vslab_3", shape: Shape::Deco, hardness: 0.8999999999999999, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slab"), cat: "rock", drop: Some("ochre_sandstone_vslab") },
    Block { id: 2726, name: "ochre_sandstone_slope", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2727, name: "ochre_sandstone_slope_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2728, name: "ochre_sandstone_slope_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2729, name: "ochre_sandstone_slope_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2730, name: "ochre_sandstone_slope_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2731, name: "ochre_sandstone_slope_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2732, name: "ochre_sandstone_slope_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2733, name: "ochre_sandstone_slope_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_slope") },
    Block { id: 2734, name: "ochre_sandstone_corner", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2735, name: "ochre_sandstone_corner_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2736, name: "ochre_sandstone_corner_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2737, name: "ochre_sandstone_corner_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2738, name: "ochre_sandstone_corner_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2739, name: "ochre_sandstone_corner_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2740, name: "ochre_sandstone_corner_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2741, name: "ochre_sandstone_corner_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_corner") },
    Block { id: 2742, name: "ochre_sandstone_valley", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2743, name: "ochre_sandstone_valley_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2744, name: "ochre_sandstone_valley_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2745, name: "ochre_sandstone_valley_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2746, name: "ochre_sandstone_valley_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2747, name: "ochre_sandstone_valley_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2748, name: "ochre_sandstone_valley_top_2", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2749, name: "ochre_sandstone_valley_top_3", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_valley") },
    Block { id: 2750, name: "ochre_sandstone_ridge", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_ridge") },
    Block { id: 2751, name: "ochre_sandstone_ridge_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_ridge") },
    Block { id: 2752, name: "ochre_sandstone_ridge_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_ridge") },
    Block { id: 2753, name: "ochre_sandstone_ridge_top_1", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_ridge") },
    Block { id: 2754, name: "ochre_sandstone_peak", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_peak") },
    Block { id: 2755, name: "ochre_sandstone_peak_top", shape: Shape::Deco, hardness: 1.5, faces: [0, 0, 0], dir_faces: [0, 0, 0, 0], grain: [0,0,0,0], solid: true, opaque: false, light: 0, tint: [1.0,1.0,1.0], model: Some("slope"), cat: "rock", drop: Some("ochre_sandstone_peak") },
];

#[allow(non_snake_case)]
pub mod B {
    pub const AIR: crate::blocks::Id = 0;
    pub const GRASS: crate::blocks::Id = 1;
    pub const DIRT: crate::blocks::Id = 2;
    pub const PATH: crate::blocks::Id = 3;
    pub const FOREST_SOIL: crate::blocks::Id = 4;
    pub const STONE: crate::blocks::Id = 5;
    pub const MOSSY_STONE: crate::blocks::Id = 6;
    pub const LIMESTONE: crate::blocks::Id = 7;
    pub const GRANITE: crate::blocks::Id = 8;
    pub const GRAVEL: crate::blocks::Id = 9;
    pub const SAND: crate::blocks::Id = 10;
    pub const OAK_LOG: crate::blocks::Id = 11;
    pub const BIRCH_LOG: crate::blocks::Id = 12;
    pub const BEECH_LOG: crate::blocks::Id = 13;
    pub const OAK_LEAVES: crate::blocks::Id = 14;
    pub const BIRCH_LEAVES: crate::blocks::Id = 15;
    pub const BEECH_LEAVES: crate::blocks::Id = 16;
    pub const PLANKS: crate::blocks::Id = 17;
    pub const WATER: crate::blocks::Id = 18;
    pub const TALL_GRASS: crate::blocks::Id = 19;
    pub const FERN: crate::blocks::Id = 20;
    pub const DAISY: crate::blocks::Id = 21;
    pub const LUPINE: crate::blocks::Id = 22;
    pub const PINK_FLOWER: crate::blocks::Id = 23;
    pub const YELLOW_FLOWER: crate::blocks::Id = 24;
    pub const MUSHROOM: crate::blocks::Id = 25;
    pub const LILY_PAD: crate::blocks::Id = 26;
    pub const FLAGSTONE: crate::blocks::Id = 27;
    pub const LANTERN: crate::blocks::Id = 28;
    pub const VINE: crate::blocks::Id = 29;
    pub const SHELF_FUNGUS: crate::blocks::Id = 30;
    pub const FENCE: crate::blocks::Id = 31;
    pub const OAK_LOG_X: crate::blocks::Id = 32;
    pub const OAK_LOG_Z: crate::blocks::Id = 33;
    pub const BIRCH_LOG_X: crate::blocks::Id = 34;
    pub const BIRCH_LOG_Z: crate::blocks::Id = 35;
    pub const BEECH_LOG_X: crate::blocks::Id = 36;
    pub const BEECH_LOG_Z: crate::blocks::Id = 37;
    pub const PLANKS_Z: crate::blocks::Id = 38;
    pub const PLANKS_Y: crate::blocks::Id = 39;
    pub const WATER_1: crate::blocks::Id = 40;
    pub const WATER_2: crate::blocks::Id = 41;
    pub const WATER_3: crate::blocks::Id = 42;
    pub const WATER_4: crate::blocks::Id = 43;
    pub const WATER_5: crate::blocks::Id = 44;
    pub const WATER_6: crate::blocks::Id = 45;
    pub const WATER_7: crate::blocks::Id = 46;
    pub const GRASS_DEEP: crate::blocks::Id = 47;
    pub const OAK_LEAVES_DEEP: crate::blocks::Id = 48;
    pub const BEECH_LEAVES_DEEP: crate::blocks::Id = 49;
    pub const GLOWCAP: crate::blocks::Id = 50;
    pub const OAK_LOG_C: crate::blocks::Id = 51;
    pub const OAK_LOG_X_C: crate::blocks::Id = 52;
    pub const OAK_LOG_Z_C: crate::blocks::Id = 53;
    pub const BEECH_LOG_C: crate::blocks::Id = 54;
    pub const BEECH_LOG_X_C: crate::blocks::Id = 55;
    pub const BEECH_LOG_Z_C: crate::blocks::Id = 56;
    pub const SNOW: crate::blocks::Id = 57;
    pub const ICE: crate::blocks::Id = 58;
    pub const SPRUCE_LOG: crate::blocks::Id = 59;
    pub const SPRUCE_LOG_X: crate::blocks::Id = 60;
    pub const SPRUCE_LOG_Z: crate::blocks::Id = 61;
    pub const SPRUCE_LOG_C: crate::blocks::Id = 62;
    pub const SPRUCE_LOG_X_C: crate::blocks::Id = 63;
    pub const SPRUCE_LOG_Z_C: crate::blocks::Id = 64;
    pub const SPRUCE_LEAVES: crate::blocks::Id = 65;
    pub const SPRUCE_LEAVES_SNOW: crate::blocks::Id = 66;
    pub const ICICLE: crate::blocks::Id = 67;
    pub const SNOW_LAYER: crate::blocks::Id = 68;
    pub const PINECONE: crate::blocks::Id = 69;
    pub const FROST_GRASS: crate::blocks::Id = 70;
    pub const SNOW_LAYER_2: crate::blocks::Id = 71;
    pub const SNOW_LAYER_3: crate::blocks::Id = 72;
    pub const SNOW_LAYER_4: crate::blocks::Id = 73;
    pub const SNOW_LAYER_5: crate::blocks::Id = 74;
    pub const SNOW_LAYER_6: crate::blocks::Id = 75;
    pub const SNOW_LAYER_7: crate::blocks::Id = 76;
    pub const SNOW_LAYER_8: crate::blocks::Id = 77;
    pub const SNOW_LAYER_9: crate::blocks::Id = 78;
    pub const STEPPE_GRASS: crate::blocks::Id = 79;
    pub const DRY_EARTH: crate::blocks::Id = 80;
    pub const FEATHER_GRASS: crate::blocks::Id = 81;
    pub const SAGEBRUSH: crate::blocks::Id = 82;
    pub const DEAD_BUSH: crate::blocks::Id = 83;
    pub const DEAD_LOG: crate::blocks::Id = 84;
    pub const DEAD_LOG_X: crate::blocks::Id = 85;
    pub const DEAD_LOG_Z: crate::blocks::Id = 86;
    pub const LICHEN_STONE: crate::blocks::Id = 87;
    pub const BLUEBERRY: crate::blocks::Id = 88;
    pub const ROWAN: crate::blocks::Id = 89;
    pub const FERN_DRY: crate::blocks::Id = 90;
    pub const ACACIA_LOG: crate::blocks::Id = 91;
    pub const ACACIA_LOG_X: crate::blocks::Id = 92;
    pub const ACACIA_LOG_Z: crate::blocks::Id = 93;
    pub const ACACIA_LEAVES: crate::blocks::Id = 94;
    pub const BONE: crate::blocks::Id = 95;
    pub const BIRCH_LEAVES_GOLD: crate::blocks::Id = 96;
    pub const OAK_BRANCH: crate::blocks::Id = 97;
    pub const BIRCH_BRANCH: crate::blocks::Id = 98;
    pub const BEECH_BRANCH: crate::blocks::Id = 99;
    pub const SPRUCE_BRANCH: crate::blocks::Id = 100;
    pub const DEAD_BRANCH: crate::blocks::Id = 101;
    pub const ACACIA_BRANCH: crate::blocks::Id = 102;
    pub const OAK_HOLLOW: crate::blocks::Id = 103;
    pub const OAK_HOLLOW_X: crate::blocks::Id = 104;
    pub const OAK_HOLLOW_Z: crate::blocks::Id = 105;
    pub const SPRUCE_HOLLOW: crate::blocks::Id = 106;
    pub const SPRUCE_HOLLOW_X: crate::blocks::Id = 107;
    pub const SPRUCE_HOLLOW_Z: crate::blocks::Id = 108;
    pub const DEAD_HOLLOW: crate::blocks::Id = 109;
    pub const DEAD_HOLLOW_X: crate::blocks::Id = 110;
    pub const DEAD_HOLLOW_Z: crate::blocks::Id = 111;
    pub const GLOWCAP_BLUE: crate::blocks::Id = 112;
    pub const GLOWCAP_PINK: crate::blocks::Id = 113;
    pub const GLOWCAP_VIOLET: crate::blocks::Id = 114;
    pub const GLOWCAP_CYAN: crate::blocks::Id = 115;
    pub const SANDSTONE: crate::blocks::Id = 116;
    pub const RED_SANDSTONE: crate::blocks::Id = 117;
    pub const CACTUS: crate::blocks::Id = 118;
    pub const PALM_LOG: crate::blocks::Id = 119;
    pub const PALM_LEAVES: crate::blocks::Id = 120;
    pub const CHERRY_LEAVES: crate::blocks::Id = 121;
    pub const MAPLE_LEAVES_RED: crate::blocks::Id = 122;
    pub const MAPLE_LEAVES_ORANGE: crate::blocks::Id = 123;
    pub const MOOR_GRASS: crate::blocks::Id = 124;
    pub const HEATHER: crate::blocks::Id = 125;
    pub const COTTON_GRASS: crate::blocks::Id = 126;
    pub const CAMPFIRE: crate::blocks::Id = 127;
    pub const WORKBENCH: crate::blocks::Id = 128;
    pub const TWIGS: crate::blocks::Id = 129;
    pub const PETALS: crate::blocks::Id = 130;
    pub const FALLEN_LEAVES: crate::blocks::Id = 131;
    pub const PEBBLES: crate::blocks::Id = 132;
    pub const BLUEBERRY_PICKED: crate::blocks::Id = 133;
    pub const ROWAN_PICKED: crate::blocks::Id = 134;
    pub const COAL_ORE: crate::blocks::Id = 135;
    pub const COPPER_ORE: crate::blocks::Id = 136;
    pub const TIN_ORE: crate::blocks::Id = 137;
    pub const IRON_ORE: crate::blocks::Id = 138;
    pub const CLAY: crate::blocks::Id = 139;
    pub const STONE_BRICKS: crate::blocks::Id = 140;
    pub const CLAY_BRICKS: crate::blocks::Id = 141;
    pub const COBBLESTONE: crate::blocks::Id = 142;
    pub const THATCH: crate::blocks::Id = 143;
    pub const TURF: crate::blocks::Id = 144;
    pub const BIRCH_PLANKS: crate::blocks::Id = 145;
    pub const SPRUCE_PLANKS: crate::blocks::Id = 146;
    pub const FARMLAND: crate::blocks::Id = 147;
    pub const FURNACE: crate::blocks::Id = 148;
    pub const ANVIL: crate::blocks::Id = 149;
    pub const MASON_BENCH: crate::blocks::Id = 150;
    pub const CHEST: crate::blocks::Id = 151;
    pub const BEDROLL: crate::blocks::Id = 152;
    pub const BED: crate::blocks::Id = 153;
    pub const TORCH: crate::blocks::Id = 154;
    pub const CAMPFIRE_OUT: crate::blocks::Id = 155;
    pub const WHEAT_0: crate::blocks::Id = 156;
    pub const WHEAT_1: crate::blocks::Id = 157;
    pub const WHEAT_2: crate::blocks::Id = 158;
    pub const WHEAT_3: crate::blocks::Id = 159;
    pub const PLANKS_SLAB: crate::blocks::Id = 160;
    pub const PLANKS_SLAB_TOP: crate::blocks::Id = 161;
    pub const STONE_BRICKS_SLAB: crate::blocks::Id = 162;
    pub const STONE_BRICKS_SLAB_TOP: crate::blocks::Id = 163;
    pub const COBBLESTONE_SLAB: crate::blocks::Id = 164;
    pub const COBBLESTONE_SLAB_TOP: crate::blocks::Id = 165;
    pub const PLANKS_STAIRS: crate::blocks::Id = 166;
    pub const PLANKS_STAIRS_1: crate::blocks::Id = 167;
    pub const PLANKS_STAIRS_2: crate::blocks::Id = 168;
    pub const PLANKS_STAIRS_3: crate::blocks::Id = 169;
    pub const STONE_BRICKS_STAIRS: crate::blocks::Id = 170;
    pub const STONE_BRICKS_STAIRS_1: crate::blocks::Id = 171;
    pub const STONE_BRICKS_STAIRS_2: crate::blocks::Id = 172;
    pub const STONE_BRICKS_STAIRS_3: crate::blocks::Id = 173;
    pub const COBBLESTONE_STAIRS: crate::blocks::Id = 174;
    pub const COBBLESTONE_STAIRS_1: crate::blocks::Id = 175;
    pub const COBBLESTONE_STAIRS_2: crate::blocks::Id = 176;
    pub const COBBLESTONE_STAIRS_3: crate::blocks::Id = 177;
    pub const THATCH_STAIRS: crate::blocks::Id = 178;
    pub const THATCH_STAIRS_1: crate::blocks::Id = 179;
    pub const THATCH_STAIRS_2: crate::blocks::Id = 180;
    pub const THATCH_STAIRS_3: crate::blocks::Id = 181;
    pub const DOOR: crate::blocks::Id = 182;
    pub const DOOR_001: crate::blocks::Id = 183;
    pub const DOOR_010: crate::blocks::Id = 184;
    pub const DOOR_011: crate::blocks::Id = 185;
    pub const DOOR_100: crate::blocks::Id = 186;
    pub const DOOR_101: crate::blocks::Id = 187;
    pub const DOOR_110: crate::blocks::Id = 188;
    pub const DOOR_111: crate::blocks::Id = 189;
    pub const DOOR_200: crate::blocks::Id = 190;
    pub const DOOR_201: crate::blocks::Id = 191;
    pub const DOOR_210: crate::blocks::Id = 192;
    pub const DOOR_211: crate::blocks::Id = 193;
    pub const DOOR_300: crate::blocks::Id = 194;
    pub const DOOR_301: crate::blocks::Id = 195;
    pub const DOOR_310: crate::blocks::Id = 196;
    pub const DOOR_311: crate::blocks::Id = 197;
    pub const TRAPDOOR: crate::blocks::Id = 198;
    pub const TRAPDOOR_1: crate::blocks::Id = 199;
    pub const TRAPDOOR_2: crate::blocks::Id = 200;
    pub const TRAPDOOR_3: crate::blocks::Id = 201;
    pub const TRAPDOOR_OPEN: crate::blocks::Id = 202;
    pub const TRAPDOOR_OPEN_1: crate::blocks::Id = 203;
    pub const TRAPDOOR_OPEN_2: crate::blocks::Id = 204;
    pub const TRAPDOOR_OPEN_3: crate::blocks::Id = 205;
    pub const LADDER: crate::blocks::Id = 206;
    pub const LADDER_1: crate::blocks::Id = 207;
    pub const LADDER_2: crate::blocks::Id = 208;
    pub const LADDER_3: crate::blocks::Id = 209;
    pub const WINDOW: crate::blocks::Id = 210;
    pub const WINDOW_X: crate::blocks::Id = 211;
    pub const WOOD_PILLAR: crate::blocks::Id = 212;
    pub const STONE_PILLAR: crate::blocks::Id = 213;
    pub const STONE_WALL: crate::blocks::Id = 214;
    pub const STONE_WALL_X: crate::blocks::Id = 215;
    pub const CARROT_0: crate::blocks::Id = 216;
    pub const CARROT_1: crate::blocks::Id = 217;
    pub const CARROT_2: crate::blocks::Id = 218;
    pub const CARROT_3: crate::blocks::Id = 219;
    pub const POTATO_0: crate::blocks::Id = 220;
    pub const POTATO_1: crate::blocks::Id = 221;
    pub const POTATO_2: crate::blocks::Id = 222;
    pub const POTATO_3: crate::blocks::Id = 223;
    pub const PLANKS_STAIRS_TOP: crate::blocks::Id = 224;
    pub const PLANKS_STAIRS_TOP_1: crate::blocks::Id = 225;
    pub const PLANKS_STAIRS_TOP_2: crate::blocks::Id = 226;
    pub const PLANKS_STAIRS_TOP_3: crate::blocks::Id = 227;
    pub const STONE_BRICKS_STAIRS_TOP: crate::blocks::Id = 228;
    pub const STONE_BRICKS_STAIRS_TOP_1: crate::blocks::Id = 229;
    pub const STONE_BRICKS_STAIRS_TOP_2: crate::blocks::Id = 230;
    pub const STONE_BRICKS_STAIRS_TOP_3: crate::blocks::Id = 231;
    pub const COBBLESTONE_STAIRS_TOP: crate::blocks::Id = 232;
    pub const COBBLESTONE_STAIRS_TOP_1: crate::blocks::Id = 233;
    pub const COBBLESTONE_STAIRS_TOP_2: crate::blocks::Id = 234;
    pub const COBBLESTONE_STAIRS_TOP_3: crate::blocks::Id = 235;
    pub const THATCH_STAIRS_TOP: crate::blocks::Id = 236;
    pub const THATCH_STAIRS_TOP_1: crate::blocks::Id = 237;
    pub const THATCH_STAIRS_TOP_2: crate::blocks::Id = 238;
    pub const THATCH_STAIRS_TOP_3: crate::blocks::Id = 239;
    pub const PLANKS_VSLAB: crate::blocks::Id = 240;
    pub const PLANKS_VSLAB_1: crate::blocks::Id = 241;
    pub const PLANKS_VSLAB_2: crate::blocks::Id = 242;
    pub const PLANKS_VSLAB_3: crate::blocks::Id = 243;
    pub const STONE_BRICKS_VSLAB: crate::blocks::Id = 244;
    pub const STONE_BRICKS_VSLAB_1: crate::blocks::Id = 245;
    pub const STONE_BRICKS_VSLAB_2: crate::blocks::Id = 246;
    pub const STONE_BRICKS_VSLAB_3: crate::blocks::Id = 247;
    pub const COBBLESTONE_VSLAB: crate::blocks::Id = 248;
    pub const COBBLESTONE_VSLAB_1: crate::blocks::Id = 249;
    pub const COBBLESTONE_VSLAB_2: crate::blocks::Id = 250;
    pub const COBBLESTONE_VSLAB_3: crate::blocks::Id = 251;
    pub const SHUTTER: crate::blocks::Id = 252;
    pub const SHUTTER_1: crate::blocks::Id = 253;
    pub const SHUTTER_2: crate::blocks::Id = 254;
    pub const SHUTTER_3: crate::blocks::Id = 255;
    pub const SHUTTER_OPEN: crate::blocks::Id = 256;
    pub const SHUTTER_OPEN_1: crate::blocks::Id = 257;
    pub const SHUTTER_OPEN_2: crate::blocks::Id = 258;
    pub const SHUTTER_OPEN_3: crate::blocks::Id = 259;
    pub const PLASTER: crate::blocks::Id = 260;
    pub const TIMBER: crate::blocks::Id = 261;
    pub const ROOF_TILES: crate::blocks::Id = 262;
    pub const SLATE: crate::blocks::Id = 263;
    pub const BARREL: crate::blocks::Id = 264;
    pub const MARBLE: crate::blocks::Id = 265;
    pub const ASHLAR: crate::blocks::Id = 266;
    pub const FIELDSTONE: crate::blocks::Id = 267;
    pub const SETTS: crate::blocks::Id = 268;
    pub const POLISHED_STONE: crate::blocks::Id = 269;
    pub const SHINGLES: crate::blocks::Id = 270;
    pub const COPPER_ROOF: crate::blocks::Id = 271;
    pub const CHECKER_FLOOR: crate::blocks::Id = 272;
    pub const TERRACOTTA_FLOOR: crate::blocks::Id = 273;
    pub const PARQUET: crate::blocks::Id = 274;
    pub const CHISELED_STONE: crate::blocks::Id = 275;
    pub const STAINED_GLASS: crate::blocks::Id = 276;
    pub const IRON_BLOCK: crate::blocks::Id = 277;
    pub const MARBLE_BLACK: crate::blocks::Id = 278;
    pub const BRICKS_DARK: crate::blocks::Id = 279;
    pub const STONE_BRICKS_DARK: crate::blocks::Id = 280;
    pub const TIMBER_FRAME: crate::blocks::Id = 281;
    pub const TIMBER_CROSS: crate::blocks::Id = 282;
    pub const TIMBER_BRACE: crate::blocks::Id = 283;
    pub const WATTLE: crate::blocks::Id = 284;
    pub const BOOKSHELF: crate::blocks::Id = 285;
    pub const HAY_BALE: crate::blocks::Id = 286;
    pub const CRATE: crate::blocks::Id = 287;
    pub const LIMESTONE_MASONRY: crate::blocks::Id = 288;
    pub const RUBBLE_WALL: crate::blocks::Id = 289;
    pub const BARN_BOARDS: crate::blocks::Id = 290;
    pub const MOSSY_ROOF_TILES: crate::blocks::Id = 291;
    pub const DIRT_PATH: crate::blocks::Id = 292;
    pub const OAK_BEAM: crate::blocks::Id = 293;
    pub const OAK_BEAM_X: crate::blocks::Id = 294;
    pub const OAK_BEAM_Z: crate::blocks::Id = 295;
    pub const PLANKS_DARK: crate::blocks::Id = 296;
    pub const PLANKS_RED: crate::blocks::Id = 297;
    pub const PLANKS_WHITE: crate::blocks::Id = 298;
    pub const PLANKS_BLUE: crate::blocks::Id = 299;
    pub const PLANKS_GREEN: crate::blocks::Id = 300;
    pub const PLASTER_OCHRE: crate::blocks::Id = 301;
    pub const PLASTER_ROSE: crate::blocks::Id = 302;
    pub const PLASTER_BLUE: crate::blocks::Id = 303;
    pub const WOOL_WHITE: crate::blocks::Id = 304;
    pub const WOOL_RED: crate::blocks::Id = 305;
    pub const WOOL_BLUE: crate::blocks::Id = 306;
    pub const WOOL_GREEN: crate::blocks::Id = 307;
    pub const WOOL_YELLOW: crate::blocks::Id = 308;
    pub const WOOL_BLACK: crate::blocks::Id = 309;
    pub const WOOL_BROWN: crate::blocks::Id = 310;
    pub const WOOL_PURPLE: crate::blocks::Id = 311;
    pub const WOOL_ORANGE: crate::blocks::Id = 312;
    pub const MARBLE_STAIRS: crate::blocks::Id = 313;
    pub const MARBLE_STAIRS_1: crate::blocks::Id = 314;
    pub const MARBLE_STAIRS_2: crate::blocks::Id = 315;
    pub const MARBLE_STAIRS_3: crate::blocks::Id = 316;
    pub const MARBLE_STAIRS_TOP: crate::blocks::Id = 317;
    pub const MARBLE_STAIRS_TOP_1: crate::blocks::Id = 318;
    pub const MARBLE_STAIRS_TOP_2: crate::blocks::Id = 319;
    pub const MARBLE_STAIRS_TOP_3: crate::blocks::Id = 320;
    pub const MARBLE_SLAB: crate::blocks::Id = 321;
    pub const MARBLE_SLAB_TOP: crate::blocks::Id = 322;
    pub const MARBLE_VSLAB: crate::blocks::Id = 323;
    pub const MARBLE_VSLAB_1: crate::blocks::Id = 324;
    pub const MARBLE_VSLAB_2: crate::blocks::Id = 325;
    pub const MARBLE_VSLAB_3: crate::blocks::Id = 326;
    pub const ASHLAR_STAIRS: crate::blocks::Id = 327;
    pub const ASHLAR_STAIRS_1: crate::blocks::Id = 328;
    pub const ASHLAR_STAIRS_2: crate::blocks::Id = 329;
    pub const ASHLAR_STAIRS_3: crate::blocks::Id = 330;
    pub const ASHLAR_STAIRS_TOP: crate::blocks::Id = 331;
    pub const ASHLAR_STAIRS_TOP_1: crate::blocks::Id = 332;
    pub const ASHLAR_STAIRS_TOP_2: crate::blocks::Id = 333;
    pub const ASHLAR_STAIRS_TOP_3: crate::blocks::Id = 334;
    pub const ASHLAR_SLAB: crate::blocks::Id = 335;
    pub const ASHLAR_SLAB_TOP: crate::blocks::Id = 336;
    pub const ASHLAR_VSLAB: crate::blocks::Id = 337;
    pub const ASHLAR_VSLAB_1: crate::blocks::Id = 338;
    pub const ASHLAR_VSLAB_2: crate::blocks::Id = 339;
    pub const ASHLAR_VSLAB_3: crate::blocks::Id = 340;
    pub const FIELDSTONE_STAIRS: crate::blocks::Id = 341;
    pub const FIELDSTONE_STAIRS_1: crate::blocks::Id = 342;
    pub const FIELDSTONE_STAIRS_2: crate::blocks::Id = 343;
    pub const FIELDSTONE_STAIRS_3: crate::blocks::Id = 344;
    pub const FIELDSTONE_STAIRS_TOP: crate::blocks::Id = 345;
    pub const FIELDSTONE_STAIRS_TOP_1: crate::blocks::Id = 346;
    pub const FIELDSTONE_STAIRS_TOP_2: crate::blocks::Id = 347;
    pub const FIELDSTONE_STAIRS_TOP_3: crate::blocks::Id = 348;
    pub const FIELDSTONE_SLAB: crate::blocks::Id = 349;
    pub const FIELDSTONE_SLAB_TOP: crate::blocks::Id = 350;
    pub const FIELDSTONE_VSLAB: crate::blocks::Id = 351;
    pub const FIELDSTONE_VSLAB_1: crate::blocks::Id = 352;
    pub const FIELDSTONE_VSLAB_2: crate::blocks::Id = 353;
    pub const FIELDSTONE_VSLAB_3: crate::blocks::Id = 354;
    pub const SETTS_STAIRS: crate::blocks::Id = 355;
    pub const SETTS_STAIRS_1: crate::blocks::Id = 356;
    pub const SETTS_STAIRS_2: crate::blocks::Id = 357;
    pub const SETTS_STAIRS_3: crate::blocks::Id = 358;
    pub const SETTS_STAIRS_TOP: crate::blocks::Id = 359;
    pub const SETTS_STAIRS_TOP_1: crate::blocks::Id = 360;
    pub const SETTS_STAIRS_TOP_2: crate::blocks::Id = 361;
    pub const SETTS_STAIRS_TOP_3: crate::blocks::Id = 362;
    pub const SETTS_SLAB: crate::blocks::Id = 363;
    pub const SETTS_SLAB_TOP: crate::blocks::Id = 364;
    pub const SETTS_VSLAB: crate::blocks::Id = 365;
    pub const SETTS_VSLAB_1: crate::blocks::Id = 366;
    pub const SETTS_VSLAB_2: crate::blocks::Id = 367;
    pub const SETTS_VSLAB_3: crate::blocks::Id = 368;
    pub const POLISHED_STONE_STAIRS: crate::blocks::Id = 369;
    pub const POLISHED_STONE_STAIRS_1: crate::blocks::Id = 370;
    pub const POLISHED_STONE_STAIRS_2: crate::blocks::Id = 371;
    pub const POLISHED_STONE_STAIRS_3: crate::blocks::Id = 372;
    pub const POLISHED_STONE_STAIRS_TOP: crate::blocks::Id = 373;
    pub const POLISHED_STONE_STAIRS_TOP_1: crate::blocks::Id = 374;
    pub const POLISHED_STONE_STAIRS_TOP_2: crate::blocks::Id = 375;
    pub const POLISHED_STONE_STAIRS_TOP_3: crate::blocks::Id = 376;
    pub const POLISHED_STONE_SLAB: crate::blocks::Id = 377;
    pub const POLISHED_STONE_SLAB_TOP: crate::blocks::Id = 378;
    pub const POLISHED_STONE_VSLAB: crate::blocks::Id = 379;
    pub const POLISHED_STONE_VSLAB_1: crate::blocks::Id = 380;
    pub const POLISHED_STONE_VSLAB_2: crate::blocks::Id = 381;
    pub const POLISHED_STONE_VSLAB_3: crate::blocks::Id = 382;
    pub const SHINGLES_STAIRS: crate::blocks::Id = 383;
    pub const SHINGLES_STAIRS_1: crate::blocks::Id = 384;
    pub const SHINGLES_STAIRS_2: crate::blocks::Id = 385;
    pub const SHINGLES_STAIRS_3: crate::blocks::Id = 386;
    pub const SHINGLES_STAIRS_TOP: crate::blocks::Id = 387;
    pub const SHINGLES_STAIRS_TOP_1: crate::blocks::Id = 388;
    pub const SHINGLES_STAIRS_TOP_2: crate::blocks::Id = 389;
    pub const SHINGLES_STAIRS_TOP_3: crate::blocks::Id = 390;
    pub const SHINGLES_SLAB: crate::blocks::Id = 391;
    pub const SHINGLES_SLAB_TOP: crate::blocks::Id = 392;
    pub const SHINGLES_VSLAB: crate::blocks::Id = 393;
    pub const SHINGLES_VSLAB_1: crate::blocks::Id = 394;
    pub const SHINGLES_VSLAB_2: crate::blocks::Id = 395;
    pub const SHINGLES_VSLAB_3: crate::blocks::Id = 396;
    pub const ROOF_TILES_STAIRS: crate::blocks::Id = 397;
    pub const ROOF_TILES_STAIRS_1: crate::blocks::Id = 398;
    pub const ROOF_TILES_STAIRS_2: crate::blocks::Id = 399;
    pub const ROOF_TILES_STAIRS_3: crate::blocks::Id = 400;
    pub const ROOF_TILES_STAIRS_TOP: crate::blocks::Id = 401;
    pub const ROOF_TILES_STAIRS_TOP_1: crate::blocks::Id = 402;
    pub const ROOF_TILES_STAIRS_TOP_2: crate::blocks::Id = 403;
    pub const ROOF_TILES_STAIRS_TOP_3: crate::blocks::Id = 404;
    pub const ROOF_TILES_SLAB: crate::blocks::Id = 405;
    pub const ROOF_TILES_SLAB_TOP: crate::blocks::Id = 406;
    pub const ROOF_TILES_VSLAB: crate::blocks::Id = 407;
    pub const ROOF_TILES_VSLAB_1: crate::blocks::Id = 408;
    pub const ROOF_TILES_VSLAB_2: crate::blocks::Id = 409;
    pub const ROOF_TILES_VSLAB_3: crate::blocks::Id = 410;
    pub const SLATE_STAIRS: crate::blocks::Id = 411;
    pub const SLATE_STAIRS_1: crate::blocks::Id = 412;
    pub const SLATE_STAIRS_2: crate::blocks::Id = 413;
    pub const SLATE_STAIRS_3: crate::blocks::Id = 414;
    pub const SLATE_STAIRS_TOP: crate::blocks::Id = 415;
    pub const SLATE_STAIRS_TOP_1: crate::blocks::Id = 416;
    pub const SLATE_STAIRS_TOP_2: crate::blocks::Id = 417;
    pub const SLATE_STAIRS_TOP_3: crate::blocks::Id = 418;
    pub const SLATE_SLAB: crate::blocks::Id = 419;
    pub const SLATE_SLAB_TOP: crate::blocks::Id = 420;
    pub const SLATE_VSLAB: crate::blocks::Id = 421;
    pub const SLATE_VSLAB_1: crate::blocks::Id = 422;
    pub const SLATE_VSLAB_2: crate::blocks::Id = 423;
    pub const SLATE_VSLAB_3: crate::blocks::Id = 424;
    pub const COPPER_ROOF_STAIRS: crate::blocks::Id = 425;
    pub const COPPER_ROOF_STAIRS_1: crate::blocks::Id = 426;
    pub const COPPER_ROOF_STAIRS_2: crate::blocks::Id = 427;
    pub const COPPER_ROOF_STAIRS_3: crate::blocks::Id = 428;
    pub const COPPER_ROOF_STAIRS_TOP: crate::blocks::Id = 429;
    pub const COPPER_ROOF_STAIRS_TOP_1: crate::blocks::Id = 430;
    pub const COPPER_ROOF_STAIRS_TOP_2: crate::blocks::Id = 431;
    pub const COPPER_ROOF_STAIRS_TOP_3: crate::blocks::Id = 432;
    pub const COPPER_ROOF_SLAB: crate::blocks::Id = 433;
    pub const COPPER_ROOF_SLAB_TOP: crate::blocks::Id = 434;
    pub const COPPER_ROOF_VSLAB: crate::blocks::Id = 435;
    pub const COPPER_ROOF_VSLAB_1: crate::blocks::Id = 436;
    pub const COPPER_ROOF_VSLAB_2: crate::blocks::Id = 437;
    pub const COPPER_ROOF_VSLAB_3: crate::blocks::Id = 438;
    pub const PLASTER_STAIRS: crate::blocks::Id = 439;
    pub const PLASTER_STAIRS_1: crate::blocks::Id = 440;
    pub const PLASTER_STAIRS_2: crate::blocks::Id = 441;
    pub const PLASTER_STAIRS_3: crate::blocks::Id = 442;
    pub const PLASTER_STAIRS_TOP: crate::blocks::Id = 443;
    pub const PLASTER_STAIRS_TOP_1: crate::blocks::Id = 444;
    pub const PLASTER_STAIRS_TOP_2: crate::blocks::Id = 445;
    pub const PLASTER_STAIRS_TOP_3: crate::blocks::Id = 446;
    pub const PLASTER_SLAB: crate::blocks::Id = 447;
    pub const PLASTER_SLAB_TOP: crate::blocks::Id = 448;
    pub const PLASTER_VSLAB: crate::blocks::Id = 449;
    pub const PLASTER_VSLAB_1: crate::blocks::Id = 450;
    pub const PLASTER_VSLAB_2: crate::blocks::Id = 451;
    pub const PLASTER_VSLAB_3: crate::blocks::Id = 452;
    pub const TIMBER_STAIRS: crate::blocks::Id = 453;
    pub const TIMBER_STAIRS_1: crate::blocks::Id = 454;
    pub const TIMBER_STAIRS_2: crate::blocks::Id = 455;
    pub const TIMBER_STAIRS_3: crate::blocks::Id = 456;
    pub const TIMBER_STAIRS_TOP: crate::blocks::Id = 457;
    pub const TIMBER_STAIRS_TOP_1: crate::blocks::Id = 458;
    pub const TIMBER_STAIRS_TOP_2: crate::blocks::Id = 459;
    pub const TIMBER_STAIRS_TOP_3: crate::blocks::Id = 460;
    pub const TIMBER_SLAB: crate::blocks::Id = 461;
    pub const TIMBER_SLAB_TOP: crate::blocks::Id = 462;
    pub const TIMBER_VSLAB: crate::blocks::Id = 463;
    pub const TIMBER_VSLAB_1: crate::blocks::Id = 464;
    pub const TIMBER_VSLAB_2: crate::blocks::Id = 465;
    pub const TIMBER_VSLAB_3: crate::blocks::Id = 466;
    pub const LIMESTONE_MASONRY_STAIRS: crate::blocks::Id = 467;
    pub const LIMESTONE_MASONRY_STAIRS_1: crate::blocks::Id = 468;
    pub const LIMESTONE_MASONRY_STAIRS_2: crate::blocks::Id = 469;
    pub const LIMESTONE_MASONRY_STAIRS_3: crate::blocks::Id = 470;
    pub const LIMESTONE_MASONRY_STAIRS_TOP: crate::blocks::Id = 471;
    pub const LIMESTONE_MASONRY_STAIRS_TOP_1: crate::blocks::Id = 472;
    pub const LIMESTONE_MASONRY_STAIRS_TOP_2: crate::blocks::Id = 473;
    pub const LIMESTONE_MASONRY_STAIRS_TOP_3: crate::blocks::Id = 474;
    pub const LIMESTONE_MASONRY_SLAB: crate::blocks::Id = 475;
    pub const LIMESTONE_MASONRY_SLAB_TOP: crate::blocks::Id = 476;
    pub const LIMESTONE_MASONRY_VSLAB: crate::blocks::Id = 477;
    pub const LIMESTONE_MASONRY_VSLAB_1: crate::blocks::Id = 478;
    pub const LIMESTONE_MASONRY_VSLAB_2: crate::blocks::Id = 479;
    pub const LIMESTONE_MASONRY_VSLAB_3: crate::blocks::Id = 480;
    pub const RUBBLE_WALL_STAIRS: crate::blocks::Id = 481;
    pub const RUBBLE_WALL_STAIRS_1: crate::blocks::Id = 482;
    pub const RUBBLE_WALL_STAIRS_2: crate::blocks::Id = 483;
    pub const RUBBLE_WALL_STAIRS_3: crate::blocks::Id = 484;
    pub const RUBBLE_WALL_STAIRS_TOP: crate::blocks::Id = 485;
    pub const RUBBLE_WALL_STAIRS_TOP_1: crate::blocks::Id = 486;
    pub const RUBBLE_WALL_STAIRS_TOP_2: crate::blocks::Id = 487;
    pub const RUBBLE_WALL_STAIRS_TOP_3: crate::blocks::Id = 488;
    pub const RUBBLE_WALL_SLAB: crate::blocks::Id = 489;
    pub const RUBBLE_WALL_SLAB_TOP: crate::blocks::Id = 490;
    pub const RUBBLE_WALL_VSLAB: crate::blocks::Id = 491;
    pub const RUBBLE_WALL_VSLAB_1: crate::blocks::Id = 492;
    pub const RUBBLE_WALL_VSLAB_2: crate::blocks::Id = 493;
    pub const RUBBLE_WALL_VSLAB_3: crate::blocks::Id = 494;
    pub const MOSSY_ROOF_TILES_STAIRS: crate::blocks::Id = 495;
    pub const MOSSY_ROOF_TILES_STAIRS_1: crate::blocks::Id = 496;
    pub const MOSSY_ROOF_TILES_STAIRS_2: crate::blocks::Id = 497;
    pub const MOSSY_ROOF_TILES_STAIRS_3: crate::blocks::Id = 498;
    pub const MOSSY_ROOF_TILES_STAIRS_TOP: crate::blocks::Id = 499;
    pub const MOSSY_ROOF_TILES_STAIRS_TOP_1: crate::blocks::Id = 500;
    pub const MOSSY_ROOF_TILES_STAIRS_TOP_2: crate::blocks::Id = 501;
    pub const MOSSY_ROOF_TILES_STAIRS_TOP_3: crate::blocks::Id = 502;
    pub const MOSSY_ROOF_TILES_SLAB: crate::blocks::Id = 503;
    pub const MOSSY_ROOF_TILES_SLAB_TOP: crate::blocks::Id = 504;
    pub const MOSSY_ROOF_TILES_VSLAB: crate::blocks::Id = 505;
    pub const MOSSY_ROOF_TILES_VSLAB_1: crate::blocks::Id = 506;
    pub const MOSSY_ROOF_TILES_VSLAB_2: crate::blocks::Id = 507;
    pub const MOSSY_ROOF_TILES_VSLAB_3: crate::blocks::Id = 508;
    pub const BARN_BOARDS_STAIRS: crate::blocks::Id = 509;
    pub const BARN_BOARDS_STAIRS_1: crate::blocks::Id = 510;
    pub const BARN_BOARDS_STAIRS_2: crate::blocks::Id = 511;
    pub const BARN_BOARDS_STAIRS_3: crate::blocks::Id = 512;
    pub const BARN_BOARDS_STAIRS_TOP: crate::blocks::Id = 513;
    pub const BARN_BOARDS_STAIRS_TOP_1: crate::blocks::Id = 514;
    pub const BARN_BOARDS_STAIRS_TOP_2: crate::blocks::Id = 515;
    pub const BARN_BOARDS_STAIRS_TOP_3: crate::blocks::Id = 516;
    pub const BARN_BOARDS_SLAB: crate::blocks::Id = 517;
    pub const BARN_BOARDS_SLAB_TOP: crate::blocks::Id = 518;
    pub const BARN_BOARDS_VSLAB: crate::blocks::Id = 519;
    pub const BARN_BOARDS_VSLAB_1: crate::blocks::Id = 520;
    pub const BARN_BOARDS_VSLAB_2: crate::blocks::Id = 521;
    pub const BARN_BOARDS_VSLAB_3: crate::blocks::Id = 522;
    pub const ROOF_TILES_SLOPE: crate::blocks::Id = 523;
    pub const ROOF_TILES_SLOPE_1: crate::blocks::Id = 524;
    pub const ROOF_TILES_SLOPE_2: crate::blocks::Id = 525;
    pub const ROOF_TILES_SLOPE_3: crate::blocks::Id = 526;
    pub const ROOF_TILES_SLOPE_TOP: crate::blocks::Id = 527;
    pub const ROOF_TILES_SLOPE_TOP_1: crate::blocks::Id = 528;
    pub const ROOF_TILES_SLOPE_TOP_2: crate::blocks::Id = 529;
    pub const ROOF_TILES_SLOPE_TOP_3: crate::blocks::Id = 530;
    pub const ROOF_TILES_CORNER: crate::blocks::Id = 531;
    pub const ROOF_TILES_CORNER_1: crate::blocks::Id = 532;
    pub const ROOF_TILES_CORNER_2: crate::blocks::Id = 533;
    pub const ROOF_TILES_CORNER_3: crate::blocks::Id = 534;
    pub const ROOF_TILES_CORNER_TOP: crate::blocks::Id = 535;
    pub const ROOF_TILES_CORNER_TOP_1: crate::blocks::Id = 536;
    pub const ROOF_TILES_CORNER_TOP_2: crate::blocks::Id = 537;
    pub const ROOF_TILES_CORNER_TOP_3: crate::blocks::Id = 538;
    pub const ROOF_TILES_VALLEY: crate::blocks::Id = 539;
    pub const ROOF_TILES_VALLEY_1: crate::blocks::Id = 540;
    pub const ROOF_TILES_VALLEY_2: crate::blocks::Id = 541;
    pub const ROOF_TILES_VALLEY_3: crate::blocks::Id = 542;
    pub const ROOF_TILES_VALLEY_TOP: crate::blocks::Id = 543;
    pub const ROOF_TILES_VALLEY_TOP_1: crate::blocks::Id = 544;
    pub const ROOF_TILES_VALLEY_TOP_2: crate::blocks::Id = 545;
    pub const ROOF_TILES_VALLEY_TOP_3: crate::blocks::Id = 546;
    pub const ROOF_TILES_RIDGE: crate::blocks::Id = 547;
    pub const ROOF_TILES_RIDGE_1: crate::blocks::Id = 548;
    pub const ROOF_TILES_RIDGE_TOP: crate::blocks::Id = 549;
    pub const ROOF_TILES_RIDGE_TOP_1: crate::blocks::Id = 550;
    pub const ROOF_TILES_PEAK: crate::blocks::Id = 551;
    pub const ROOF_TILES_PEAK_TOP: crate::blocks::Id = 552;
    pub const SLATE_SLOPE: crate::blocks::Id = 553;
    pub const SLATE_SLOPE_1: crate::blocks::Id = 554;
    pub const SLATE_SLOPE_2: crate::blocks::Id = 555;
    pub const SLATE_SLOPE_3: crate::blocks::Id = 556;
    pub const SLATE_SLOPE_TOP: crate::blocks::Id = 557;
    pub const SLATE_SLOPE_TOP_1: crate::blocks::Id = 558;
    pub const SLATE_SLOPE_TOP_2: crate::blocks::Id = 559;
    pub const SLATE_SLOPE_TOP_3: crate::blocks::Id = 560;
    pub const SLATE_CORNER: crate::blocks::Id = 561;
    pub const SLATE_CORNER_1: crate::blocks::Id = 562;
    pub const SLATE_CORNER_2: crate::blocks::Id = 563;
    pub const SLATE_CORNER_3: crate::blocks::Id = 564;
    pub const SLATE_CORNER_TOP: crate::blocks::Id = 565;
    pub const SLATE_CORNER_TOP_1: crate::blocks::Id = 566;
    pub const SLATE_CORNER_TOP_2: crate::blocks::Id = 567;
    pub const SLATE_CORNER_TOP_3: crate::blocks::Id = 568;
    pub const SLATE_VALLEY: crate::blocks::Id = 569;
    pub const SLATE_VALLEY_1: crate::blocks::Id = 570;
    pub const SLATE_VALLEY_2: crate::blocks::Id = 571;
    pub const SLATE_VALLEY_3: crate::blocks::Id = 572;
    pub const SLATE_VALLEY_TOP: crate::blocks::Id = 573;
    pub const SLATE_VALLEY_TOP_1: crate::blocks::Id = 574;
    pub const SLATE_VALLEY_TOP_2: crate::blocks::Id = 575;
    pub const SLATE_VALLEY_TOP_3: crate::blocks::Id = 576;
    pub const SLATE_RIDGE: crate::blocks::Id = 577;
    pub const SLATE_RIDGE_1: crate::blocks::Id = 578;
    pub const SLATE_RIDGE_TOP: crate::blocks::Id = 579;
    pub const SLATE_RIDGE_TOP_1: crate::blocks::Id = 580;
    pub const SLATE_PEAK: crate::blocks::Id = 581;
    pub const SLATE_PEAK_TOP: crate::blocks::Id = 582;
    pub const MOSSY_ROOF_TILES_SLOPE: crate::blocks::Id = 583;
    pub const MOSSY_ROOF_TILES_SLOPE_1: crate::blocks::Id = 584;
    pub const MOSSY_ROOF_TILES_SLOPE_2: crate::blocks::Id = 585;
    pub const MOSSY_ROOF_TILES_SLOPE_3: crate::blocks::Id = 586;
    pub const MOSSY_ROOF_TILES_SLOPE_TOP: crate::blocks::Id = 587;
    pub const MOSSY_ROOF_TILES_SLOPE_TOP_1: crate::blocks::Id = 588;
    pub const MOSSY_ROOF_TILES_SLOPE_TOP_2: crate::blocks::Id = 589;
    pub const MOSSY_ROOF_TILES_SLOPE_TOP_3: crate::blocks::Id = 590;
    pub const MOSSY_ROOF_TILES_CORNER: crate::blocks::Id = 591;
    pub const MOSSY_ROOF_TILES_CORNER_1: crate::blocks::Id = 592;
    pub const MOSSY_ROOF_TILES_CORNER_2: crate::blocks::Id = 593;
    pub const MOSSY_ROOF_TILES_CORNER_3: crate::blocks::Id = 594;
    pub const MOSSY_ROOF_TILES_CORNER_TOP: crate::blocks::Id = 595;
    pub const MOSSY_ROOF_TILES_CORNER_TOP_1: crate::blocks::Id = 596;
    pub const MOSSY_ROOF_TILES_CORNER_TOP_2: crate::blocks::Id = 597;
    pub const MOSSY_ROOF_TILES_CORNER_TOP_3: crate::blocks::Id = 598;
    pub const MOSSY_ROOF_TILES_VALLEY: crate::blocks::Id = 599;
    pub const MOSSY_ROOF_TILES_VALLEY_1: crate::blocks::Id = 600;
    pub const MOSSY_ROOF_TILES_VALLEY_2: crate::blocks::Id = 601;
    pub const MOSSY_ROOF_TILES_VALLEY_3: crate::blocks::Id = 602;
    pub const MOSSY_ROOF_TILES_VALLEY_TOP: crate::blocks::Id = 603;
    pub const MOSSY_ROOF_TILES_VALLEY_TOP_1: crate::blocks::Id = 604;
    pub const MOSSY_ROOF_TILES_VALLEY_TOP_2: crate::blocks::Id = 605;
    pub const MOSSY_ROOF_TILES_VALLEY_TOP_3: crate::blocks::Id = 606;
    pub const MOSSY_ROOF_TILES_RIDGE: crate::blocks::Id = 607;
    pub const MOSSY_ROOF_TILES_RIDGE_1: crate::blocks::Id = 608;
    pub const MOSSY_ROOF_TILES_RIDGE_TOP: crate::blocks::Id = 609;
    pub const MOSSY_ROOF_TILES_RIDGE_TOP_1: crate::blocks::Id = 610;
    pub const MOSSY_ROOF_TILES_PEAK: crate::blocks::Id = 611;
    pub const MOSSY_ROOF_TILES_PEAK_TOP: crate::blocks::Id = 612;
    pub const SHINGLES_SLOPE: crate::blocks::Id = 613;
    pub const SHINGLES_SLOPE_1: crate::blocks::Id = 614;
    pub const SHINGLES_SLOPE_2: crate::blocks::Id = 615;
    pub const SHINGLES_SLOPE_3: crate::blocks::Id = 616;
    pub const SHINGLES_SLOPE_TOP: crate::blocks::Id = 617;
    pub const SHINGLES_SLOPE_TOP_1: crate::blocks::Id = 618;
    pub const SHINGLES_SLOPE_TOP_2: crate::blocks::Id = 619;
    pub const SHINGLES_SLOPE_TOP_3: crate::blocks::Id = 620;
    pub const SHINGLES_CORNER: crate::blocks::Id = 621;
    pub const SHINGLES_CORNER_1: crate::blocks::Id = 622;
    pub const SHINGLES_CORNER_2: crate::blocks::Id = 623;
    pub const SHINGLES_CORNER_3: crate::blocks::Id = 624;
    pub const SHINGLES_CORNER_TOP: crate::blocks::Id = 625;
    pub const SHINGLES_CORNER_TOP_1: crate::blocks::Id = 626;
    pub const SHINGLES_CORNER_TOP_2: crate::blocks::Id = 627;
    pub const SHINGLES_CORNER_TOP_3: crate::blocks::Id = 628;
    pub const SHINGLES_VALLEY: crate::blocks::Id = 629;
    pub const SHINGLES_VALLEY_1: crate::blocks::Id = 630;
    pub const SHINGLES_VALLEY_2: crate::blocks::Id = 631;
    pub const SHINGLES_VALLEY_3: crate::blocks::Id = 632;
    pub const SHINGLES_VALLEY_TOP: crate::blocks::Id = 633;
    pub const SHINGLES_VALLEY_TOP_1: crate::blocks::Id = 634;
    pub const SHINGLES_VALLEY_TOP_2: crate::blocks::Id = 635;
    pub const SHINGLES_VALLEY_TOP_3: crate::blocks::Id = 636;
    pub const SHINGLES_RIDGE: crate::blocks::Id = 637;
    pub const SHINGLES_RIDGE_1: crate::blocks::Id = 638;
    pub const SHINGLES_RIDGE_TOP: crate::blocks::Id = 639;
    pub const SHINGLES_RIDGE_TOP_1: crate::blocks::Id = 640;
    pub const SHINGLES_PEAK: crate::blocks::Id = 641;
    pub const SHINGLES_PEAK_TOP: crate::blocks::Id = 642;
    pub const THATCH_SLOPE: crate::blocks::Id = 643;
    pub const THATCH_SLOPE_1: crate::blocks::Id = 644;
    pub const THATCH_SLOPE_2: crate::blocks::Id = 645;
    pub const THATCH_SLOPE_3: crate::blocks::Id = 646;
    pub const THATCH_SLOPE_TOP: crate::blocks::Id = 647;
    pub const THATCH_SLOPE_TOP_1: crate::blocks::Id = 648;
    pub const THATCH_SLOPE_TOP_2: crate::blocks::Id = 649;
    pub const THATCH_SLOPE_TOP_3: crate::blocks::Id = 650;
    pub const THATCH_CORNER: crate::blocks::Id = 651;
    pub const THATCH_CORNER_1: crate::blocks::Id = 652;
    pub const THATCH_CORNER_2: crate::blocks::Id = 653;
    pub const THATCH_CORNER_3: crate::blocks::Id = 654;
    pub const THATCH_CORNER_TOP: crate::blocks::Id = 655;
    pub const THATCH_CORNER_TOP_1: crate::blocks::Id = 656;
    pub const THATCH_CORNER_TOP_2: crate::blocks::Id = 657;
    pub const THATCH_CORNER_TOP_3: crate::blocks::Id = 658;
    pub const THATCH_VALLEY: crate::blocks::Id = 659;
    pub const THATCH_VALLEY_1: crate::blocks::Id = 660;
    pub const THATCH_VALLEY_2: crate::blocks::Id = 661;
    pub const THATCH_VALLEY_3: crate::blocks::Id = 662;
    pub const THATCH_VALLEY_TOP: crate::blocks::Id = 663;
    pub const THATCH_VALLEY_TOP_1: crate::blocks::Id = 664;
    pub const THATCH_VALLEY_TOP_2: crate::blocks::Id = 665;
    pub const THATCH_VALLEY_TOP_3: crate::blocks::Id = 666;
    pub const THATCH_RIDGE: crate::blocks::Id = 667;
    pub const THATCH_RIDGE_1: crate::blocks::Id = 668;
    pub const THATCH_RIDGE_TOP: crate::blocks::Id = 669;
    pub const THATCH_RIDGE_TOP_1: crate::blocks::Id = 670;
    pub const THATCH_PEAK: crate::blocks::Id = 671;
    pub const THATCH_PEAK_TOP: crate::blocks::Id = 672;
    pub const COPPER_ROOF_SLOPE: crate::blocks::Id = 673;
    pub const COPPER_ROOF_SLOPE_1: crate::blocks::Id = 674;
    pub const COPPER_ROOF_SLOPE_2: crate::blocks::Id = 675;
    pub const COPPER_ROOF_SLOPE_3: crate::blocks::Id = 676;
    pub const COPPER_ROOF_SLOPE_TOP: crate::blocks::Id = 677;
    pub const COPPER_ROOF_SLOPE_TOP_1: crate::blocks::Id = 678;
    pub const COPPER_ROOF_SLOPE_TOP_2: crate::blocks::Id = 679;
    pub const COPPER_ROOF_SLOPE_TOP_3: crate::blocks::Id = 680;
    pub const COPPER_ROOF_CORNER: crate::blocks::Id = 681;
    pub const COPPER_ROOF_CORNER_1: crate::blocks::Id = 682;
    pub const COPPER_ROOF_CORNER_2: crate::blocks::Id = 683;
    pub const COPPER_ROOF_CORNER_3: crate::blocks::Id = 684;
    pub const COPPER_ROOF_CORNER_TOP: crate::blocks::Id = 685;
    pub const COPPER_ROOF_CORNER_TOP_1: crate::blocks::Id = 686;
    pub const COPPER_ROOF_CORNER_TOP_2: crate::blocks::Id = 687;
    pub const COPPER_ROOF_CORNER_TOP_3: crate::blocks::Id = 688;
    pub const COPPER_ROOF_VALLEY: crate::blocks::Id = 689;
    pub const COPPER_ROOF_VALLEY_1: crate::blocks::Id = 690;
    pub const COPPER_ROOF_VALLEY_2: crate::blocks::Id = 691;
    pub const COPPER_ROOF_VALLEY_3: crate::blocks::Id = 692;
    pub const COPPER_ROOF_VALLEY_TOP: crate::blocks::Id = 693;
    pub const COPPER_ROOF_VALLEY_TOP_1: crate::blocks::Id = 694;
    pub const COPPER_ROOF_VALLEY_TOP_2: crate::blocks::Id = 695;
    pub const COPPER_ROOF_VALLEY_TOP_3: crate::blocks::Id = 696;
    pub const COPPER_ROOF_RIDGE: crate::blocks::Id = 697;
    pub const COPPER_ROOF_RIDGE_1: crate::blocks::Id = 698;
    pub const COPPER_ROOF_RIDGE_TOP: crate::blocks::Id = 699;
    pub const COPPER_ROOF_RIDGE_TOP_1: crate::blocks::Id = 700;
    pub const COPPER_ROOF_PEAK: crate::blocks::Id = 701;
    pub const COPPER_ROOF_PEAK_TOP: crate::blocks::Id = 702;
    pub const PLANKS_SLOPE: crate::blocks::Id = 703;
    pub const PLANKS_SLOPE_1: crate::blocks::Id = 704;
    pub const PLANKS_SLOPE_2: crate::blocks::Id = 705;
    pub const PLANKS_SLOPE_3: crate::blocks::Id = 706;
    pub const PLANKS_SLOPE_TOP: crate::blocks::Id = 707;
    pub const PLANKS_SLOPE_TOP_1: crate::blocks::Id = 708;
    pub const PLANKS_SLOPE_TOP_2: crate::blocks::Id = 709;
    pub const PLANKS_SLOPE_TOP_3: crate::blocks::Id = 710;
    pub const PLANKS_CORNER: crate::blocks::Id = 711;
    pub const PLANKS_CORNER_1: crate::blocks::Id = 712;
    pub const PLANKS_CORNER_2: crate::blocks::Id = 713;
    pub const PLANKS_CORNER_3: crate::blocks::Id = 714;
    pub const PLANKS_CORNER_TOP: crate::blocks::Id = 715;
    pub const PLANKS_CORNER_TOP_1: crate::blocks::Id = 716;
    pub const PLANKS_CORNER_TOP_2: crate::blocks::Id = 717;
    pub const PLANKS_CORNER_TOP_3: crate::blocks::Id = 718;
    pub const PLANKS_VALLEY: crate::blocks::Id = 719;
    pub const PLANKS_VALLEY_1: crate::blocks::Id = 720;
    pub const PLANKS_VALLEY_2: crate::blocks::Id = 721;
    pub const PLANKS_VALLEY_3: crate::blocks::Id = 722;
    pub const PLANKS_VALLEY_TOP: crate::blocks::Id = 723;
    pub const PLANKS_VALLEY_TOP_1: crate::blocks::Id = 724;
    pub const PLANKS_VALLEY_TOP_2: crate::blocks::Id = 725;
    pub const PLANKS_VALLEY_TOP_3: crate::blocks::Id = 726;
    pub const PLANKS_RIDGE: crate::blocks::Id = 727;
    pub const PLANKS_RIDGE_1: crate::blocks::Id = 728;
    pub const PLANKS_RIDGE_TOP: crate::blocks::Id = 729;
    pub const PLANKS_RIDGE_TOP_1: crate::blocks::Id = 730;
    pub const PLANKS_PEAK: crate::blocks::Id = 731;
    pub const PLANKS_PEAK_TOP: crate::blocks::Id = 732;
    pub const TURF_SLOPE: crate::blocks::Id = 733;
    pub const TURF_SLOPE_1: crate::blocks::Id = 734;
    pub const TURF_SLOPE_2: crate::blocks::Id = 735;
    pub const TURF_SLOPE_3: crate::blocks::Id = 736;
    pub const TURF_SLOPE_TOP: crate::blocks::Id = 737;
    pub const TURF_SLOPE_TOP_1: crate::blocks::Id = 738;
    pub const TURF_SLOPE_TOP_2: crate::blocks::Id = 739;
    pub const TURF_SLOPE_TOP_3: crate::blocks::Id = 740;
    pub const TURF_CORNER: crate::blocks::Id = 741;
    pub const TURF_CORNER_1: crate::blocks::Id = 742;
    pub const TURF_CORNER_2: crate::blocks::Id = 743;
    pub const TURF_CORNER_3: crate::blocks::Id = 744;
    pub const TURF_CORNER_TOP: crate::blocks::Id = 745;
    pub const TURF_CORNER_TOP_1: crate::blocks::Id = 746;
    pub const TURF_CORNER_TOP_2: crate::blocks::Id = 747;
    pub const TURF_CORNER_TOP_3: crate::blocks::Id = 748;
    pub const TURF_VALLEY: crate::blocks::Id = 749;
    pub const TURF_VALLEY_1: crate::blocks::Id = 750;
    pub const TURF_VALLEY_2: crate::blocks::Id = 751;
    pub const TURF_VALLEY_3: crate::blocks::Id = 752;
    pub const TURF_VALLEY_TOP: crate::blocks::Id = 753;
    pub const TURF_VALLEY_TOP_1: crate::blocks::Id = 754;
    pub const TURF_VALLEY_TOP_2: crate::blocks::Id = 755;
    pub const TURF_VALLEY_TOP_3: crate::blocks::Id = 756;
    pub const TURF_RIDGE: crate::blocks::Id = 757;
    pub const TURF_RIDGE_1: crate::blocks::Id = 758;
    pub const TURF_RIDGE_TOP: crate::blocks::Id = 759;
    pub const TURF_RIDGE_TOP_1: crate::blocks::Id = 760;
    pub const TURF_PEAK: crate::blocks::Id = 761;
    pub const TURF_PEAK_TOP: crate::blocks::Id = 762;
    pub const TURF_STAIRS: crate::blocks::Id = 763;
    pub const TURF_STAIRS_1: crate::blocks::Id = 764;
    pub const TURF_STAIRS_2: crate::blocks::Id = 765;
    pub const TURF_STAIRS_3: crate::blocks::Id = 766;
    pub const TURF_STAIRS_TOP: crate::blocks::Id = 767;
    pub const TURF_STAIRS_TOP_1: crate::blocks::Id = 768;
    pub const TURF_STAIRS_TOP_2: crate::blocks::Id = 769;
    pub const TURF_STAIRS_TOP_3: crate::blocks::Id = 770;
    pub const TURF_SLAB: crate::blocks::Id = 771;
    pub const TURF_SLAB_TOP: crate::blocks::Id = 772;
    pub const TURF_VSLAB: crate::blocks::Id = 773;
    pub const TURF_VSLAB_1: crate::blocks::Id = 774;
    pub const TURF_VSLAB_2: crate::blocks::Id = 775;
    pub const TURF_VSLAB_3: crate::blocks::Id = 776;
    pub const CHAIR: crate::blocks::Id = 777;
    pub const BENCH: crate::blocks::Id = 781;
    pub const ARMCHAIR: crate::blocks::Id = 785;
    pub const THRONE: crate::blocks::Id = 789;
    pub const CUPBOARD: crate::blocks::Id = 793;
    pub const FIREPLACE: crate::blocks::Id = 797;
    pub const LOOM: crate::blocks::Id = 801;
    pub const SPINNING_WHEEL: crate::blocks::Id = 805;
    pub const GRINDSTONE: crate::blocks::Id = 809;
    pub const SIGNPOST: crate::blocks::Id = 813;
    pub const PAINTING: crate::blocks::Id = 817;
    pub const BANNER_RED: crate::blocks::Id = 821;
    pub const BANNER_BLUE: crate::blocks::Id = 825;
    pub const BANNER_GREEN: crate::blocks::Id = 829;
    pub const BANNER_GOLD: crate::blocks::Id = 833;
    pub const WEAPON_RACK: crate::blocks::Id = 837;
    pub const WALL_SCONCE: crate::blocks::Id = 841;
    pub const CURTAIN: crate::blocks::Id = 845;
    pub const WALL_SHELF: crate::blocks::Id = 849;
    pub const TABLE: crate::blocks::Id = 853;
    pub const ROUND_TABLE: crate::blocks::Id = 854;
    pub const STOOL: crate::blocks::Id = 855;
    pub const CANDLE: crate::blocks::Id = 856;
    pub const CANDELABRA: crate::blocks::Id = 857;
    pub const CHANDELIER: crate::blocks::Id = 858;
    pub const BRAZIER: crate::blocks::Id = 859;
    pub const SACK: crate::blocks::Id = 860;
    pub const AMPHORA: crate::blocks::Id = 861;
    pub const FLOWER_POT: crate::blocks::Id = 862;
    pub const POTTED_FERN: crate::blocks::Id = 863;
    pub const CAULDRON: crate::blocks::Id = 864;
    pub const BUCKET: crate::blocks::Id = 865;
    pub const LOG_PILE: crate::blocks::Id = 866;
    pub const CARPET_RED: crate::blocks::Id = 867;
    pub const CARPET_BLUE: crate::blocks::Id = 868;
    pub const CARPET_GREEN: crate::blocks::Id = 869;
    pub const IRON_BARS: crate::blocks::Id = 870;
    pub const BOOKS_PILE: crate::blocks::Id = 871;
    pub const BOTTLES: crate::blocks::Id = 872;
    pub const BEEHIVE: crate::blocks::Id = 873;
    pub const CHEESE: crate::blocks::Id = 874;
    pub const BREAD_BASKET: crate::blocks::Id = 875;
    pub const TORCH_WALL: crate::blocks::Id = 876;
    pub const BED_FOOT: crate::blocks::Id = 883;
    pub const CHEST_OPEN: crate::blocks::Id = 887;
    pub const FURNACE_LIT: crate::blocks::Id = 894;
    pub const EDELWEISS: crate::blocks::Id = 895;
    pub const GENTIAN: crate::blocks::Id = 896;
    pub const SEAGRASS: crate::blocks::Id = 897;
    pub const KELP: crate::blocks::Id = 898;
    pub const KELP_TOP: crate::blocks::Id = 899;
    pub const CORAL: crate::blocks::Id = 900;
    pub const CORAL_FAN: crate::blocks::Id = 901;
    pub const SHELL: crate::blocks::Id = 902;
    pub const MARRAM: crate::blocks::Id = 903;
    pub const CORAL_BLOCK_RED: crate::blocks::Id = 904;
    pub const CORAL_BLOCK_ORANGE: crate::blocks::Id = 905;
    pub const CORAL_BLOCK_PURPLE: crate::blocks::Id = 906;
    pub const CORAL_BLOCK_YELLOW: crate::blocks::Id = 907;
    pub const CORAL_BLOCK_BLUE: crate::blocks::Id = 908;
    pub const WRECK_PLANKS: crate::blocks::Id = 909;
    pub const WALL_CLOCK: crate::blocks::Id = 910;
    pub const HIDES: crate::blocks::Id = 914;
    pub const SAWHORSE: crate::blocks::Id = 918;
    pub const BELL: crate::blocks::Id = 922;
    pub const CHAIN: crate::blocks::Id = 923;
    pub const CROSS: crate::blocks::Id = 924;
    pub const FLAG: crate::blocks::Id = 925;
    pub const TANNING_VAT: crate::blocks::Id = 926;
    pub const LIME_VAT: crate::blocks::Id = 927;
    pub const CHOPPING_BLOCK: crate::blocks::Id = 928;
    pub const CART: crate::blocks::Id = 929;
    pub const TROUGH: crate::blocks::Id = 933;
    pub const TOOL_RACK: crate::blocks::Id = 937;
    pub const COAL_HEAP: crate::blocks::Id = 941;
    pub const FISHING_NET: crate::blocks::Id = 942;
    pub const FISH_RACK: crate::blocks::Id = 946;
    pub const ANCHOR: crate::blocks::Id = 950;
    pub const OARS: crate::blocks::Id = 954;
    pub const ROPE_RAIL: crate::blocks::Id = 958;
    pub const SAIL: crate::blocks::Id = 962;
    pub const BOAT_BENCH: crate::blocks::Id = 966;
    pub const CREEL: crate::blocks::Id = 970;
    pub const MOORING_POST: crate::blocks::Id = 971;
    pub const BUOY: crate::blocks::Id = 972;
    pub const NET_PILE: crate::blocks::Id = 973;
    pub const PENNANT: crate::blocks::Id = 974;
    pub const FISH_CRATE: crate::blocks::Id = 975;
    pub const FLOWSTONE: crate::blocks::Id = 976;
    pub const DRIPSTONE_DOWN_0: crate::blocks::Id = 977;
    pub const DRIPSTONE_DOWN_1: crate::blocks::Id = 978;
    pub const DRIPSTONE_DOWN_2: crate::blocks::Id = 979;
    pub const DRIPSTONE_UP_0: crate::blocks::Id = 980;
    pub const DRIPSTONE_UP_1: crate::blocks::Id = 981;
    pub const DRIPSTONE_UP_2: crate::blocks::Id = 982;
    pub const BASALT: crate::blocks::Id = 983;
    pub const OBSIDIAN: crate::blocks::Id = 984;
    pub const LAVA: crate::blocks::Id = 985;
    pub const MAGMA: crate::blocks::Id = 986;
    pub const CRYSTAL_VIOLET: crate::blocks::Id = 987;
    pub const CRYSTAL_BLUE: crate::blocks::Id = 988;
    pub const CRYSTAL_PINK: crate::blocks::Id = 989;
    pub const CRYSTAL_WHITE: crate::blocks::Id = 990;
    pub const ABYSS_ROCK: crate::blocks::Id = 991;
    pub const GLOW_MOSS: crate::blocks::Id = 992;
    pub const MYCELIUM: crate::blocks::Id = 993;
    pub const MUSHROOM_STEM: crate::blocks::Id = 994;
    pub const MUSHROOM_CAP_RED: crate::blocks::Id = 995;
    pub const MUSHROOM_CAP_VIOLET: crate::blocks::Id = 996;
    pub const MUSHROOM_CAP_BLUE: crate::blocks::Id = 997;
    pub const MUSHROOM_GILLS: crate::blocks::Id = 998;
    pub const ICE_BLUE: crate::blocks::Id = 999;
    pub const OAK_POST: crate::blocks::Id = 1000;
    pub const OAK_POST_X: crate::blocks::Id = 1001;
    pub const OAK_POST_Z: crate::blocks::Id = 1002;
    pub const OAK_POST_DIAG: crate::blocks::Id = 1003;
    pub const OAK_POST_DIAG_1: crate::blocks::Id = 1004;
    pub const OAK_POST_DIAG_2: crate::blocks::Id = 1005;
    pub const OAK_POST_DIAG_3: crate::blocks::Id = 1006;
    pub const OAK_POST_DIAG_FLAT: crate::blocks::Id = 1007;
    pub const OAK_POST_DIAG_FLAT_1: crate::blocks::Id = 1008;
    pub const OAK_POST_ANGLE: crate::blocks::Id = 1009;
    pub const OAK_POST_ANGLE_1: crate::blocks::Id = 1010;
    pub const OAK_POST_ANGLE_2: crate::blocks::Id = 1011;
    pub const OAK_POST_ANGLE_3: crate::blocks::Id = 1012;
    pub const OAK_POST_ANGLE_TOP: crate::blocks::Id = 1013;
    pub const OAK_POST_ANGLE_TOP_1: crate::blocks::Id = 1014;
    pub const OAK_POST_ANGLE_TOP_2: crate::blocks::Id = 1015;
    pub const OAK_POST_ANGLE_TOP_3: crate::blocks::Id = 1016;
    pub const BIRCH_POST: crate::blocks::Id = 1017;
    pub const BIRCH_POST_X: crate::blocks::Id = 1018;
    pub const BIRCH_POST_Z: crate::blocks::Id = 1019;
    pub const BIRCH_POST_DIAG: crate::blocks::Id = 1020;
    pub const BIRCH_POST_DIAG_1: crate::blocks::Id = 1021;
    pub const BIRCH_POST_DIAG_2: crate::blocks::Id = 1022;
    pub const BIRCH_POST_DIAG_3: crate::blocks::Id = 1023;
    pub const BIRCH_POST_DIAG_FLAT: crate::blocks::Id = 1024;
    pub const BIRCH_POST_DIAG_FLAT_1: crate::blocks::Id = 1025;
    pub const BIRCH_POST_ANGLE: crate::blocks::Id = 1026;
    pub const BIRCH_POST_ANGLE_1: crate::blocks::Id = 1027;
    pub const BIRCH_POST_ANGLE_2: crate::blocks::Id = 1028;
    pub const BIRCH_POST_ANGLE_3: crate::blocks::Id = 1029;
    pub const BIRCH_POST_ANGLE_TOP: crate::blocks::Id = 1030;
    pub const BIRCH_POST_ANGLE_TOP_1: crate::blocks::Id = 1031;
    pub const BIRCH_POST_ANGLE_TOP_2: crate::blocks::Id = 1032;
    pub const BIRCH_POST_ANGLE_TOP_3: crate::blocks::Id = 1033;
    pub const BEECH_POST: crate::blocks::Id = 1034;
    pub const BEECH_POST_X: crate::blocks::Id = 1035;
    pub const BEECH_POST_Z: crate::blocks::Id = 1036;
    pub const BEECH_POST_DIAG: crate::blocks::Id = 1037;
    pub const BEECH_POST_DIAG_1: crate::blocks::Id = 1038;
    pub const BEECH_POST_DIAG_2: crate::blocks::Id = 1039;
    pub const BEECH_POST_DIAG_3: crate::blocks::Id = 1040;
    pub const BEECH_POST_DIAG_FLAT: crate::blocks::Id = 1041;
    pub const BEECH_POST_DIAG_FLAT_1: crate::blocks::Id = 1042;
    pub const BEECH_POST_ANGLE: crate::blocks::Id = 1043;
    pub const BEECH_POST_ANGLE_1: crate::blocks::Id = 1044;
    pub const BEECH_POST_ANGLE_2: crate::blocks::Id = 1045;
    pub const BEECH_POST_ANGLE_3: crate::blocks::Id = 1046;
    pub const BEECH_POST_ANGLE_TOP: crate::blocks::Id = 1047;
    pub const BEECH_POST_ANGLE_TOP_1: crate::blocks::Id = 1048;
    pub const BEECH_POST_ANGLE_TOP_2: crate::blocks::Id = 1049;
    pub const BEECH_POST_ANGLE_TOP_3: crate::blocks::Id = 1050;
    pub const SPRUCE_POST: crate::blocks::Id = 1051;
    pub const SPRUCE_POST_X: crate::blocks::Id = 1052;
    pub const SPRUCE_POST_Z: crate::blocks::Id = 1053;
    pub const SPRUCE_POST_DIAG: crate::blocks::Id = 1054;
    pub const SPRUCE_POST_DIAG_1: crate::blocks::Id = 1055;
    pub const SPRUCE_POST_DIAG_2: crate::blocks::Id = 1056;
    pub const SPRUCE_POST_DIAG_3: crate::blocks::Id = 1057;
    pub const SPRUCE_POST_DIAG_FLAT: crate::blocks::Id = 1058;
    pub const SPRUCE_POST_DIAG_FLAT_1: crate::blocks::Id = 1059;
    pub const SPRUCE_POST_ANGLE: crate::blocks::Id = 1060;
    pub const SPRUCE_POST_ANGLE_1: crate::blocks::Id = 1061;
    pub const SPRUCE_POST_ANGLE_2: crate::blocks::Id = 1062;
    pub const SPRUCE_POST_ANGLE_3: crate::blocks::Id = 1063;
    pub const SPRUCE_POST_ANGLE_TOP: crate::blocks::Id = 1064;
    pub const SPRUCE_POST_ANGLE_TOP_1: crate::blocks::Id = 1065;
    pub const SPRUCE_POST_ANGLE_TOP_2: crate::blocks::Id = 1066;
    pub const SPRUCE_POST_ANGLE_TOP_3: crate::blocks::Id = 1067;
    pub const ACACIA_POST: crate::blocks::Id = 1068;
    pub const ACACIA_POST_X: crate::blocks::Id = 1069;
    pub const ACACIA_POST_Z: crate::blocks::Id = 1070;
    pub const ACACIA_POST_DIAG: crate::blocks::Id = 1071;
    pub const ACACIA_POST_DIAG_1: crate::blocks::Id = 1072;
    pub const ACACIA_POST_DIAG_2: crate::blocks::Id = 1073;
    pub const ACACIA_POST_DIAG_3: crate::blocks::Id = 1074;
    pub const ACACIA_POST_DIAG_FLAT: crate::blocks::Id = 1075;
    pub const ACACIA_POST_DIAG_FLAT_1: crate::blocks::Id = 1076;
    pub const ACACIA_POST_ANGLE: crate::blocks::Id = 1077;
    pub const ACACIA_POST_ANGLE_1: crate::blocks::Id = 1078;
    pub const ACACIA_POST_ANGLE_2: crate::blocks::Id = 1079;
    pub const ACACIA_POST_ANGLE_3: crate::blocks::Id = 1080;
    pub const ACACIA_POST_ANGLE_TOP: crate::blocks::Id = 1081;
    pub const ACACIA_POST_ANGLE_TOP_1: crate::blocks::Id = 1082;
    pub const ACACIA_POST_ANGLE_TOP_2: crate::blocks::Id = 1083;
    pub const ACACIA_POST_ANGLE_TOP_3: crate::blocks::Id = 1084;
    pub const STONE_POINT_DOWN_0: crate::blocks::Id = 1085;
    pub const STONE_POINT_DOWN_1: crate::blocks::Id = 1086;
    pub const STONE_POINT_DOWN_2: crate::blocks::Id = 1087;
    pub const STONE_POINT_UP_0: crate::blocks::Id = 1088;
    pub const STONE_POINT_UP_1: crate::blocks::Id = 1089;
    pub const STONE_POINT_UP_2: crate::blocks::Id = 1090;
    pub const ICE_POINT_DOWN_0: crate::blocks::Id = 1091;
    pub const ICE_POINT_DOWN_1: crate::blocks::Id = 1092;
    pub const ICE_POINT_DOWN_2: crate::blocks::Id = 1093;
    pub const ICE_POINT_UP_0: crate::blocks::Id = 1094;
    pub const ICE_POINT_UP_1: crate::blocks::Id = 1095;
    pub const ICE_POINT_UP_2: crate::blocks::Id = 1096;
    pub const BASALT_POINT_DOWN_0: crate::blocks::Id = 1097;
    pub const BASALT_POINT_DOWN_1: crate::blocks::Id = 1098;
    pub const BASALT_POINT_DOWN_2: crate::blocks::Id = 1099;
    pub const BASALT_POINT_UP_0: crate::blocks::Id = 1100;
    pub const BASALT_POINT_UP_1: crate::blocks::Id = 1101;
    pub const BASALT_POINT_UP_2: crate::blocks::Id = 1102;
    pub const SANDSTONE_POINT_DOWN_0: crate::blocks::Id = 1103;
    pub const SANDSTONE_POINT_DOWN_1: crate::blocks::Id = 1104;
    pub const SANDSTONE_POINT_DOWN_2: crate::blocks::Id = 1105;
    pub const SANDSTONE_POINT_UP_0: crate::blocks::Id = 1106;
    pub const SANDSTONE_POINT_UP_1: crate::blocks::Id = 1107;
    pub const SANDSTONE_POINT_UP_2: crate::blocks::Id = 1108;
    pub const CRYSTAL_VIOLET_POINT_DOWN_0: crate::blocks::Id = 1109;
    pub const CRYSTAL_VIOLET_POINT_DOWN_1: crate::blocks::Id = 1110;
    pub const CRYSTAL_VIOLET_POINT_DOWN_2: crate::blocks::Id = 1111;
    pub const CRYSTAL_VIOLET_POINT_UP_0: crate::blocks::Id = 1112;
    pub const CRYSTAL_VIOLET_POINT_UP_1: crate::blocks::Id = 1113;
    pub const CRYSTAL_VIOLET_POINT_UP_2: crate::blocks::Id = 1114;
    pub const CRYSTAL_BLUE_POINT_DOWN_0: crate::blocks::Id = 1115;
    pub const CRYSTAL_BLUE_POINT_DOWN_1: crate::blocks::Id = 1116;
    pub const CRYSTAL_BLUE_POINT_DOWN_2: crate::blocks::Id = 1117;
    pub const CRYSTAL_BLUE_POINT_UP_0: crate::blocks::Id = 1118;
    pub const CRYSTAL_BLUE_POINT_UP_1: crate::blocks::Id = 1119;
    pub const CRYSTAL_BLUE_POINT_UP_2: crate::blocks::Id = 1120;
    pub const CRYSTAL_PINK_POINT_DOWN_0: crate::blocks::Id = 1121;
    pub const CRYSTAL_PINK_POINT_DOWN_1: crate::blocks::Id = 1122;
    pub const CRYSTAL_PINK_POINT_DOWN_2: crate::blocks::Id = 1123;
    pub const CRYSTAL_PINK_POINT_UP_0: crate::blocks::Id = 1124;
    pub const CRYSTAL_PINK_POINT_UP_1: crate::blocks::Id = 1125;
    pub const CRYSTAL_PINK_POINT_UP_2: crate::blocks::Id = 1126;
    pub const CRYSTAL_WHITE_POINT_DOWN_0: crate::blocks::Id = 1127;
    pub const CRYSTAL_WHITE_POINT_DOWN_1: crate::blocks::Id = 1128;
    pub const CRYSTAL_WHITE_POINT_DOWN_2: crate::blocks::Id = 1129;
    pub const CRYSTAL_WHITE_POINT_UP_0: crate::blocks::Id = 1130;
    pub const CRYSTAL_WHITE_POINT_UP_1: crate::blocks::Id = 1131;
    pub const CRYSTAL_WHITE_POINT_UP_2: crate::blocks::Id = 1132;
    pub const SAPLING: crate::blocks::Id = 1133;
    pub const GRAVESTONE: crate::blocks::Id = 1134;
    pub const GRAVE_CROSS: crate::blocks::Id = 1138;
    pub const STONE_SLAB: crate::blocks::Id = 1142;
    pub const STONE_SLAB_TOP: crate::blocks::Id = 1143;
    pub const STONE_STAIRS: crate::blocks::Id = 1144;
    pub const STONE_STAIRS_1: crate::blocks::Id = 1145;
    pub const STONE_STAIRS_2: crate::blocks::Id = 1146;
    pub const STONE_STAIRS_3: crate::blocks::Id = 1147;
    pub const STONE_STAIRS_TOP: crate::blocks::Id = 1148;
    pub const STONE_STAIRS_TOP_1: crate::blocks::Id = 1149;
    pub const STONE_STAIRS_TOP_2: crate::blocks::Id = 1150;
    pub const STONE_STAIRS_TOP_3: crate::blocks::Id = 1151;
    pub const STONE_VSLAB: crate::blocks::Id = 1152;
    pub const STONE_VSLAB_1: crate::blocks::Id = 1153;
    pub const STONE_VSLAB_2: crate::blocks::Id = 1154;
    pub const STONE_VSLAB_3: crate::blocks::Id = 1155;
    pub const LIMESTONE_SLAB: crate::blocks::Id = 1156;
    pub const LIMESTONE_SLAB_TOP: crate::blocks::Id = 1157;
    pub const LIMESTONE_STAIRS: crate::blocks::Id = 1158;
    pub const LIMESTONE_STAIRS_1: crate::blocks::Id = 1159;
    pub const LIMESTONE_STAIRS_2: crate::blocks::Id = 1160;
    pub const LIMESTONE_STAIRS_3: crate::blocks::Id = 1161;
    pub const LIMESTONE_STAIRS_TOP: crate::blocks::Id = 1162;
    pub const LIMESTONE_STAIRS_TOP_1: crate::blocks::Id = 1163;
    pub const LIMESTONE_STAIRS_TOP_2: crate::blocks::Id = 1164;
    pub const LIMESTONE_STAIRS_TOP_3: crate::blocks::Id = 1165;
    pub const LIMESTONE_VSLAB: crate::blocks::Id = 1166;
    pub const LIMESTONE_VSLAB_1: crate::blocks::Id = 1167;
    pub const LIMESTONE_VSLAB_2: crate::blocks::Id = 1168;
    pub const LIMESTONE_VSLAB_3: crate::blocks::Id = 1169;
    pub const GRANITE_SLAB: crate::blocks::Id = 1170;
    pub const GRANITE_SLAB_TOP: crate::blocks::Id = 1171;
    pub const GRANITE_STAIRS: crate::blocks::Id = 1172;
    pub const GRANITE_STAIRS_1: crate::blocks::Id = 1173;
    pub const GRANITE_STAIRS_2: crate::blocks::Id = 1174;
    pub const GRANITE_STAIRS_3: crate::blocks::Id = 1175;
    pub const GRANITE_STAIRS_TOP: crate::blocks::Id = 1176;
    pub const GRANITE_STAIRS_TOP_1: crate::blocks::Id = 1177;
    pub const GRANITE_STAIRS_TOP_2: crate::blocks::Id = 1178;
    pub const GRANITE_STAIRS_TOP_3: crate::blocks::Id = 1179;
    pub const GRANITE_VSLAB: crate::blocks::Id = 1180;
    pub const GRANITE_VSLAB_1: crate::blocks::Id = 1181;
    pub const GRANITE_VSLAB_2: crate::blocks::Id = 1182;
    pub const GRANITE_VSLAB_3: crate::blocks::Id = 1183;
    pub const SANDSTONE_SLAB: crate::blocks::Id = 1184;
    pub const SANDSTONE_SLAB_TOP: crate::blocks::Id = 1185;
    pub const SANDSTONE_STAIRS: crate::blocks::Id = 1186;
    pub const SANDSTONE_STAIRS_1: crate::blocks::Id = 1187;
    pub const SANDSTONE_STAIRS_2: crate::blocks::Id = 1188;
    pub const SANDSTONE_STAIRS_3: crate::blocks::Id = 1189;
    pub const SANDSTONE_STAIRS_TOP: crate::blocks::Id = 1190;
    pub const SANDSTONE_STAIRS_TOP_1: crate::blocks::Id = 1191;
    pub const SANDSTONE_STAIRS_TOP_2: crate::blocks::Id = 1192;
    pub const SANDSTONE_STAIRS_TOP_3: crate::blocks::Id = 1193;
    pub const SANDSTONE_VSLAB: crate::blocks::Id = 1194;
    pub const SANDSTONE_VSLAB_1: crate::blocks::Id = 1195;
    pub const SANDSTONE_VSLAB_2: crate::blocks::Id = 1196;
    pub const SANDSTONE_VSLAB_3: crate::blocks::Id = 1197;
    pub const COBWEB: crate::blocks::Id = 1198;
    pub const GLOW_JAR: crate::blocks::Id = 1199;
    pub const GLOW_VINE: crate::blocks::Id = 1200;
    pub const ROOTS: crate::blocks::Id = 1201;
    pub const RAIL_X: crate::blocks::Id = 1202;
    pub const RAIL_Z: crate::blocks::Id = 1203;
    pub const LEVER: crate::blocks::Id = 1207;
    pub const LEVER_ON: crate::blocks::Id = 1208;
    pub const PRESSURE_PLATE: crate::blocks::Id = 1215;
    pub const PRESSURE_PLATE_ON: crate::blocks::Id = 1216;
    pub const PUSH_BLOCK: crate::blocks::Id = 1217;
    pub const CRUMBLING_FLOOR: crate::blocks::Id = 1218;
    pub const DART_TRAP: crate::blocks::Id = 1219;
    pub const SPIKES: crate::blocks::Id = 1220;
    pub const SPIKES_DOWN: crate::blocks::Id = 1221;
    pub const COLUMN_BASE: crate::blocks::Id = 1222;
    pub const COLUMN_SHAFT: crate::blocks::Id = 1223;
    pub const COLUMN_CAPITAL: crate::blocks::Id = 1224;
    pub const FUNERAL_URN: crate::blocks::Id = 1225;
    pub const BRAZIER_STAND: crate::blocks::Id = 1226;
    pub const SUN_MIRROR: crate::blocks::Id = 1227;
    pub const SUN_DISC: crate::blocks::Id = 1228;
    pub const SUN_RECEPTOR: crate::blocks::Id = 1229;
    pub const SUN_RECEPTOR_ON: crate::blocks::Id = 1230;
    pub const LIGHT_BEAM: crate::blocks::Id = 1243;
    pub const GREAT_CHAIN: crate::blocks::Id = 1247;
    pub const OSSUARY_WALL: crate::blocks::Id = 1248;
    pub const BONE_PILE: crate::blocks::Id = 1252;
    pub const STATUE_BASE: crate::blocks::Id = 1253;
    pub const STATUE_TOP: crate::blocks::Id = 1254;
    pub const TOMB_HEAD: crate::blocks::Id = 1255;
    pub const TOMB_FOOT: crate::blocks::Id = 1256;
    pub const WALL_RELIEF: crate::blocks::Id = 1257;
    pub const LINTEL: crate::blocks::Id = 1258;
    pub const ALTAR: crate::blocks::Id = 1259;
    pub const BRASS: crate::blocks::Id = 1281;
    pub const BRASS_DARK: crate::blocks::Id = 1282;
    pub const CLOCK_FACE: crate::blocks::Id = 1283;
    pub const STAR_LIT: crate::blocks::Id = 1284;
    pub const STAR_DARK: crate::blocks::Id = 1285;
    pub const NIGHT_STONE: crate::blocks::Id = 1286;
    pub const LIANA: crate::blocks::Id = 1287;
    pub const CANNON: crate::blocks::Id = 1288;
    pub const MINECART: crate::blocks::Id = 1289;
    pub const GOLD_IDOL: crate::blocks::Id = 1290;
    pub const BOULDER: crate::blocks::Id = 1291;
    pub const PAINTED_BLUE: crate::blocks::Id = 1292;
    pub const PAINTED_RED: crate::blocks::Id = 1293;
    pub const PAINTED_GREEN: crate::blocks::Id = 1294;
    pub const CRACKED_WALL: crate::blocks::Id = 1295;
    pub const BALUSTRADE_STONE: crate::blocks::Id = 1296;
    pub const BALUSTRADE_WOOD: crate::blocks::Id = 1300;
    pub const IRON_RAILING: crate::blocks::Id = 1304;
    pub const PICKET_FENCE: crate::blocks::Id = 1308;
    pub const GARDEN_GATE: crate::blocks::Id = 1312;
    pub const FLOWER_BOX: crate::blocks::Id = 1316;
    pub const AWNING_RED: crate::blocks::Id = 1320;
    pub const AWNING_BLUE: crate::blocks::Id = 1324;
    pub const WALL_LANTERN: crate::blocks::Id = 1328;
    pub const WINDOW_ARCHED: crate::blocks::Id = 1332;
    pub const CORBEL: crate::blocks::Id = 1336;
    pub const STONE_ARCH: crate::blocks::Id = 1340;
    pub const LATTICE_ROSES: crate::blocks::Id = 1344;
    pub const DRAINPIPE: crate::blocks::Id = 1348;
    pub const HANGING_SIGN: crate::blocks::Id = 1352;
    pub const CHIMNEY_POT: crate::blocks::Id = 1356;
    pub const CAIRN: crate::blocks::Id = 1357;
    pub const SHELF: crate::blocks::Id = 1358;
    pub const SEDARI: crate::blocks::Id = 1362;
    pub const TRAY_TABLE: crate::blocks::Id = 1366;
    pub const MASHRABIYA: crate::blocks::Id = 1370;
    pub const SEA_CHEST: crate::blocks::Id = 1374;
    pub const SHIP_WHEEL: crate::blocks::Id = 1378;
    pub const FUR_BENCH: crate::blocks::Id = 1382;
    pub const RUNE_CHEST: crate::blocks::Id = 1386;
    pub const ROUND_SHIELD: crate::blocks::Id = 1390;
    pub const ANTLERS: crate::blocks::Id = 1394;
    pub const WARDROBE: crate::blocks::Id = 1398;
    pub const DRESSER: crate::blocks::Id = 1402;
    pub const WRITING_DESK: crate::blocks::Id = 1406;
    pub const WINE_RACK: crate::blocks::Id = 1410;
    pub const POUF: crate::blocks::Id = 1414;
    pub const MOROCCAN_LANTERN: crate::blocks::Id = 1415;
    pub const BERBER_RUG: crate::blocks::Id = 1416;
    pub const STORM_LANTERN: crate::blocks::Id = 1417;
    pub const ROPE_COIL: crate::blocks::Id = 1418;
    pub const LONG_HEARTH: crate::blocks::Id = 1419;
    pub const STAINED_GLASS_BLUE: crate::blocks::Id = 1420;
    pub const STAINED_GLASS_RED: crate::blocks::Id = 1421;
    pub const STAINED_GLASS_GREEN: crate::blocks::Id = 1422;
    pub const STAINED_GLASS_AMBER: crate::blocks::Id = 1423;
    pub const AETHER_MARBLE: crate::blocks::Id = 1424;
    pub const AETHER_CARVED: crate::blocks::Id = 1425;
    pub const AETHER_MARBLE_STAIRS: crate::blocks::Id = 1426;
    pub const AETHER_MARBLE_STAIRS_1: crate::blocks::Id = 1427;
    pub const AETHER_MARBLE_STAIRS_2: crate::blocks::Id = 1428;
    pub const AETHER_MARBLE_STAIRS_3: crate::blocks::Id = 1429;
    pub const AETHER_MARBLE_STAIRS_TOP: crate::blocks::Id = 1430;
    pub const AETHER_MARBLE_STAIRS_TOP_1: crate::blocks::Id = 1431;
    pub const AETHER_MARBLE_STAIRS_TOP_2: crate::blocks::Id = 1432;
    pub const AETHER_MARBLE_STAIRS_TOP_3: crate::blocks::Id = 1433;
    pub const AETHER_MARBLE_SLAB: crate::blocks::Id = 1434;
    pub const AETHER_MARBLE_SLAB_TOP: crate::blocks::Id = 1435;
    pub const AETHER_MARBLE_VSLAB: crate::blocks::Id = 1436;
    pub const AETHER_MARBLE_VSLAB_1: crate::blocks::Id = 1437;
    pub const AETHER_MARBLE_VSLAB_2: crate::blocks::Id = 1438;
    pub const AETHER_MARBLE_VSLAB_3: crate::blocks::Id = 1439;
    pub const BRASS_STAIRS: crate::blocks::Id = 1440;
    pub const BRASS_STAIRS_1: crate::blocks::Id = 1441;
    pub const BRASS_STAIRS_2: crate::blocks::Id = 1442;
    pub const BRASS_STAIRS_3: crate::blocks::Id = 1443;
    pub const BRASS_STAIRS_TOP: crate::blocks::Id = 1444;
    pub const BRASS_STAIRS_TOP_1: crate::blocks::Id = 1445;
    pub const BRASS_STAIRS_TOP_2: crate::blocks::Id = 1446;
    pub const BRASS_STAIRS_TOP_3: crate::blocks::Id = 1447;
    pub const BRASS_SLAB: crate::blocks::Id = 1448;
    pub const BRASS_SLAB_TOP: crate::blocks::Id = 1449;
    pub const BRASS_VSLAB: crate::blocks::Id = 1450;
    pub const BRASS_VSLAB_1: crate::blocks::Id = 1451;
    pub const BRASS_VSLAB_2: crate::blocks::Id = 1452;
    pub const BRASS_VSLAB_3: crate::blocks::Id = 1453;
    pub const BRASS_SLOPE: crate::blocks::Id = 1454;
    pub const BRASS_SLOPE_1: crate::blocks::Id = 1455;
    pub const BRASS_SLOPE_2: crate::blocks::Id = 1456;
    pub const BRASS_SLOPE_3: crate::blocks::Id = 1457;
    pub const BRASS_SLOPE_TOP: crate::blocks::Id = 1458;
    pub const BRASS_SLOPE_TOP_1: crate::blocks::Id = 1459;
    pub const BRASS_SLOPE_TOP_2: crate::blocks::Id = 1460;
    pub const BRASS_SLOPE_TOP_3: crate::blocks::Id = 1461;
    pub const BRASS_CORNER: crate::blocks::Id = 1462;
    pub const BRASS_CORNER_1: crate::blocks::Id = 1463;
    pub const BRASS_CORNER_2: crate::blocks::Id = 1464;
    pub const BRASS_CORNER_3: crate::blocks::Id = 1465;
    pub const BRASS_CORNER_TOP: crate::blocks::Id = 1466;
    pub const BRASS_CORNER_TOP_1: crate::blocks::Id = 1467;
    pub const BRASS_CORNER_TOP_2: crate::blocks::Id = 1468;
    pub const BRASS_CORNER_TOP_3: crate::blocks::Id = 1469;
    pub const BRASS_VALLEY: crate::blocks::Id = 1470;
    pub const BRASS_VALLEY_1: crate::blocks::Id = 1471;
    pub const BRASS_VALLEY_2: crate::blocks::Id = 1472;
    pub const BRASS_VALLEY_3: crate::blocks::Id = 1473;
    pub const BRASS_VALLEY_TOP: crate::blocks::Id = 1474;
    pub const BRASS_VALLEY_TOP_1: crate::blocks::Id = 1475;
    pub const BRASS_VALLEY_TOP_2: crate::blocks::Id = 1476;
    pub const BRASS_VALLEY_TOP_3: crate::blocks::Id = 1477;
    pub const BRASS_RIDGE: crate::blocks::Id = 1478;
    pub const BRASS_RIDGE_1: crate::blocks::Id = 1479;
    pub const BRASS_RIDGE_TOP: crate::blocks::Id = 1480;
    pub const BRASS_RIDGE_TOP_1: crate::blocks::Id = 1481;
    pub const BRASS_PEAK: crate::blocks::Id = 1482;
    pub const BRASS_PEAK_TOP: crate::blocks::Id = 1483;
    pub const AETHER_MARBLE_SLOPE: crate::blocks::Id = 1484;
    pub const AETHER_MARBLE_SLOPE_1: crate::blocks::Id = 1485;
    pub const AETHER_MARBLE_SLOPE_2: crate::blocks::Id = 1486;
    pub const AETHER_MARBLE_SLOPE_3: crate::blocks::Id = 1487;
    pub const AETHER_MARBLE_SLOPE_TOP: crate::blocks::Id = 1488;
    pub const AETHER_MARBLE_SLOPE_TOP_1: crate::blocks::Id = 1489;
    pub const AETHER_MARBLE_SLOPE_TOP_2: crate::blocks::Id = 1490;
    pub const AETHER_MARBLE_SLOPE_TOP_3: crate::blocks::Id = 1491;
    pub const AETHER_MARBLE_CORNER: crate::blocks::Id = 1492;
    pub const AETHER_MARBLE_CORNER_1: crate::blocks::Id = 1493;
    pub const AETHER_MARBLE_CORNER_2: crate::blocks::Id = 1494;
    pub const AETHER_MARBLE_CORNER_3: crate::blocks::Id = 1495;
    pub const AETHER_MARBLE_CORNER_TOP: crate::blocks::Id = 1496;
    pub const AETHER_MARBLE_CORNER_TOP_1: crate::blocks::Id = 1497;
    pub const AETHER_MARBLE_CORNER_TOP_2: crate::blocks::Id = 1498;
    pub const AETHER_MARBLE_CORNER_TOP_3: crate::blocks::Id = 1499;
    pub const AETHER_MARBLE_VALLEY: crate::blocks::Id = 1500;
    pub const AETHER_MARBLE_VALLEY_1: crate::blocks::Id = 1501;
    pub const AETHER_MARBLE_VALLEY_2: crate::blocks::Id = 1502;
    pub const AETHER_MARBLE_VALLEY_3: crate::blocks::Id = 1503;
    pub const AETHER_MARBLE_VALLEY_TOP: crate::blocks::Id = 1504;
    pub const AETHER_MARBLE_VALLEY_TOP_1: crate::blocks::Id = 1505;
    pub const AETHER_MARBLE_VALLEY_TOP_2: crate::blocks::Id = 1506;
    pub const AETHER_MARBLE_VALLEY_TOP_3: crate::blocks::Id = 1507;
    pub const AETHER_MARBLE_RIDGE: crate::blocks::Id = 1508;
    pub const AETHER_MARBLE_RIDGE_1: crate::blocks::Id = 1509;
    pub const AETHER_MARBLE_RIDGE_TOP: crate::blocks::Id = 1510;
    pub const AETHER_MARBLE_RIDGE_TOP_1: crate::blocks::Id = 1511;
    pub const AETHER_MARBLE_PEAK: crate::blocks::Id = 1512;
    pub const AETHER_MARBLE_PEAK_TOP: crate::blocks::Id = 1513;
    pub const AETHER_GLASS: crate::blocks::Id = 1514;
    pub const WISTERIA_LEAVES: crate::blocks::Id = 1515;
    pub const AETHER_BLUE: crate::blocks::Id = 1516;
    pub const AETHER_BLUE_SLOPE: crate::blocks::Id = 1517;
    pub const AETHER_BLUE_SLOPE_1: crate::blocks::Id = 1518;
    pub const AETHER_BLUE_SLOPE_2: crate::blocks::Id = 1519;
    pub const AETHER_BLUE_SLOPE_3: crate::blocks::Id = 1520;
    pub const AETHER_BLUE_SLOPE_TOP: crate::blocks::Id = 1521;
    pub const AETHER_BLUE_SLOPE_TOP_1: crate::blocks::Id = 1522;
    pub const AETHER_BLUE_SLOPE_TOP_2: crate::blocks::Id = 1523;
    pub const AETHER_BLUE_SLOPE_TOP_3: crate::blocks::Id = 1524;
    pub const AETHER_BLUE_CORNER: crate::blocks::Id = 1525;
    pub const AETHER_BLUE_CORNER_1: crate::blocks::Id = 1526;
    pub const AETHER_BLUE_CORNER_2: crate::blocks::Id = 1527;
    pub const AETHER_BLUE_CORNER_3: crate::blocks::Id = 1528;
    pub const AETHER_BLUE_CORNER_TOP: crate::blocks::Id = 1529;
    pub const AETHER_BLUE_CORNER_TOP_1: crate::blocks::Id = 1530;
    pub const AETHER_BLUE_CORNER_TOP_2: crate::blocks::Id = 1531;
    pub const AETHER_BLUE_CORNER_TOP_3: crate::blocks::Id = 1532;
    pub const AETHER_BLUE_VALLEY: crate::blocks::Id = 1533;
    pub const AETHER_BLUE_VALLEY_1: crate::blocks::Id = 1534;
    pub const AETHER_BLUE_VALLEY_2: crate::blocks::Id = 1535;
    pub const AETHER_BLUE_VALLEY_3: crate::blocks::Id = 1536;
    pub const AETHER_BLUE_VALLEY_TOP: crate::blocks::Id = 1537;
    pub const AETHER_BLUE_VALLEY_TOP_1: crate::blocks::Id = 1538;
    pub const AETHER_BLUE_VALLEY_TOP_2: crate::blocks::Id = 1539;
    pub const AETHER_BLUE_VALLEY_TOP_3: crate::blocks::Id = 1540;
    pub const AETHER_BLUE_RIDGE: crate::blocks::Id = 1541;
    pub const AETHER_BLUE_RIDGE_1: crate::blocks::Id = 1542;
    pub const AETHER_BLUE_RIDGE_TOP: crate::blocks::Id = 1543;
    pub const AETHER_BLUE_RIDGE_TOP_1: crate::blocks::Id = 1544;
    pub const AETHER_BLUE_PEAK: crate::blocks::Id = 1545;
    pub const AETHER_BLUE_PEAK_TOP: crate::blocks::Id = 1546;
    pub const AETHER_GOLD: crate::blocks::Id = 1547;
    pub const AETHER_GOLD_STAIRS: crate::blocks::Id = 1548;
    pub const AETHER_GOLD_STAIRS_1: crate::blocks::Id = 1549;
    pub const AETHER_GOLD_STAIRS_2: crate::blocks::Id = 1550;
    pub const AETHER_GOLD_STAIRS_3: crate::blocks::Id = 1551;
    pub const AETHER_GOLD_STAIRS_TOP: crate::blocks::Id = 1552;
    pub const AETHER_GOLD_STAIRS_TOP_1: crate::blocks::Id = 1553;
    pub const AETHER_GOLD_STAIRS_TOP_2: crate::blocks::Id = 1554;
    pub const AETHER_GOLD_STAIRS_TOP_3: crate::blocks::Id = 1555;
    pub const AETHER_GOLD_SLAB: crate::blocks::Id = 1556;
    pub const AETHER_GOLD_SLAB_TOP: crate::blocks::Id = 1557;
    pub const AETHER_GOLD_VSLAB: crate::blocks::Id = 1558;
    pub const AETHER_GOLD_VSLAB_1: crate::blocks::Id = 1559;
    pub const AETHER_GOLD_VSLAB_2: crate::blocks::Id = 1560;
    pub const AETHER_GOLD_VSLAB_3: crate::blocks::Id = 1561;
    pub const AETHER_GOLD_SLOPE: crate::blocks::Id = 1562;
    pub const AETHER_GOLD_SLOPE_1: crate::blocks::Id = 1563;
    pub const AETHER_GOLD_SLOPE_2: crate::blocks::Id = 1564;
    pub const AETHER_GOLD_SLOPE_3: crate::blocks::Id = 1565;
    pub const AETHER_GOLD_SLOPE_TOP: crate::blocks::Id = 1566;
    pub const AETHER_GOLD_SLOPE_TOP_1: crate::blocks::Id = 1567;
    pub const AETHER_GOLD_SLOPE_TOP_2: crate::blocks::Id = 1568;
    pub const AETHER_GOLD_SLOPE_TOP_3: crate::blocks::Id = 1569;
    pub const AETHER_GOLD_CORNER: crate::blocks::Id = 1570;
    pub const AETHER_GOLD_CORNER_1: crate::blocks::Id = 1571;
    pub const AETHER_GOLD_CORNER_2: crate::blocks::Id = 1572;
    pub const AETHER_GOLD_CORNER_3: crate::blocks::Id = 1573;
    pub const AETHER_GOLD_CORNER_TOP: crate::blocks::Id = 1574;
    pub const AETHER_GOLD_CORNER_TOP_1: crate::blocks::Id = 1575;
    pub const AETHER_GOLD_CORNER_TOP_2: crate::blocks::Id = 1576;
    pub const AETHER_GOLD_CORNER_TOP_3: crate::blocks::Id = 1577;
    pub const AETHER_GOLD_VALLEY: crate::blocks::Id = 1578;
    pub const AETHER_GOLD_VALLEY_1: crate::blocks::Id = 1579;
    pub const AETHER_GOLD_VALLEY_2: crate::blocks::Id = 1580;
    pub const AETHER_GOLD_VALLEY_3: crate::blocks::Id = 1581;
    pub const AETHER_GOLD_VALLEY_TOP: crate::blocks::Id = 1582;
    pub const AETHER_GOLD_VALLEY_TOP_1: crate::blocks::Id = 1583;
    pub const AETHER_GOLD_VALLEY_TOP_2: crate::blocks::Id = 1584;
    pub const AETHER_GOLD_VALLEY_TOP_3: crate::blocks::Id = 1585;
    pub const AETHER_GOLD_RIDGE: crate::blocks::Id = 1586;
    pub const AETHER_GOLD_RIDGE_1: crate::blocks::Id = 1587;
    pub const AETHER_GOLD_RIDGE_TOP: crate::blocks::Id = 1588;
    pub const AETHER_GOLD_RIDGE_TOP_1: crate::blocks::Id = 1589;
    pub const AETHER_GOLD_PEAK: crate::blocks::Id = 1590;
    pub const AETHER_GOLD_PEAK_TOP: crate::blocks::Id = 1591;
    pub const AETHER_ALLOY: crate::blocks::Id = 1592;
    pub const AETHER_ALLOY_STAIRS: crate::blocks::Id = 1593;
    pub const AETHER_ALLOY_STAIRS_1: crate::blocks::Id = 1594;
    pub const AETHER_ALLOY_STAIRS_2: crate::blocks::Id = 1595;
    pub const AETHER_ALLOY_STAIRS_3: crate::blocks::Id = 1596;
    pub const AETHER_ALLOY_STAIRS_TOP: crate::blocks::Id = 1597;
    pub const AETHER_ALLOY_STAIRS_TOP_1: crate::blocks::Id = 1598;
    pub const AETHER_ALLOY_STAIRS_TOP_2: crate::blocks::Id = 1599;
    pub const AETHER_ALLOY_STAIRS_TOP_3: crate::blocks::Id = 1600;
    pub const AETHER_ALLOY_SLAB: crate::blocks::Id = 1601;
    pub const AETHER_ALLOY_SLAB_TOP: crate::blocks::Id = 1602;
    pub const AETHER_ALLOY_VSLAB: crate::blocks::Id = 1603;
    pub const AETHER_ALLOY_VSLAB_1: crate::blocks::Id = 1604;
    pub const AETHER_ALLOY_VSLAB_2: crate::blocks::Id = 1605;
    pub const AETHER_ALLOY_VSLAB_3: crate::blocks::Id = 1606;
    pub const AETHER_ALLOY_SLOPE: crate::blocks::Id = 1607;
    pub const AETHER_ALLOY_SLOPE_1: crate::blocks::Id = 1608;
    pub const AETHER_ALLOY_SLOPE_2: crate::blocks::Id = 1609;
    pub const AETHER_ALLOY_SLOPE_3: crate::blocks::Id = 1610;
    pub const AETHER_ALLOY_SLOPE_TOP: crate::blocks::Id = 1611;
    pub const AETHER_ALLOY_SLOPE_TOP_1: crate::blocks::Id = 1612;
    pub const AETHER_ALLOY_SLOPE_TOP_2: crate::blocks::Id = 1613;
    pub const AETHER_ALLOY_SLOPE_TOP_3: crate::blocks::Id = 1614;
    pub const AETHER_ALLOY_CORNER: crate::blocks::Id = 1615;
    pub const AETHER_ALLOY_CORNER_1: crate::blocks::Id = 1616;
    pub const AETHER_ALLOY_CORNER_2: crate::blocks::Id = 1617;
    pub const AETHER_ALLOY_CORNER_3: crate::blocks::Id = 1618;
    pub const AETHER_ALLOY_CORNER_TOP: crate::blocks::Id = 1619;
    pub const AETHER_ALLOY_CORNER_TOP_1: crate::blocks::Id = 1620;
    pub const AETHER_ALLOY_CORNER_TOP_2: crate::blocks::Id = 1621;
    pub const AETHER_ALLOY_CORNER_TOP_3: crate::blocks::Id = 1622;
    pub const AETHER_ALLOY_VALLEY: crate::blocks::Id = 1623;
    pub const AETHER_ALLOY_VALLEY_1: crate::blocks::Id = 1624;
    pub const AETHER_ALLOY_VALLEY_2: crate::blocks::Id = 1625;
    pub const AETHER_ALLOY_VALLEY_3: crate::blocks::Id = 1626;
    pub const AETHER_ALLOY_VALLEY_TOP: crate::blocks::Id = 1627;
    pub const AETHER_ALLOY_VALLEY_TOP_1: crate::blocks::Id = 1628;
    pub const AETHER_ALLOY_VALLEY_TOP_2: crate::blocks::Id = 1629;
    pub const AETHER_ALLOY_VALLEY_TOP_3: crate::blocks::Id = 1630;
    pub const AETHER_ALLOY_RIDGE: crate::blocks::Id = 1631;
    pub const AETHER_ALLOY_RIDGE_1: crate::blocks::Id = 1632;
    pub const AETHER_ALLOY_RIDGE_TOP: crate::blocks::Id = 1633;
    pub const AETHER_ALLOY_RIDGE_TOP_1: crate::blocks::Id = 1634;
    pub const AETHER_ALLOY_PEAK: crate::blocks::Id = 1635;
    pub const AETHER_ALLOY_PEAK_TOP: crate::blocks::Id = 1636;
    pub const AETHER_RUNE: crate::blocks::Id = 1637;
    pub const AETHER_ALLOY_DIAG: crate::blocks::Id = 1638;
    pub const AETHER_ALLOY_CHEVRON: crate::blocks::Id = 1639;
    pub const AETHER_ALLOY_LATTICE: crate::blocks::Id = 1640;
    pub const AETHER_ALLOY_CIRCUIT: crate::blocks::Id = 1641;
    pub const BANNER_VIOLET: crate::blocks::Id = 1642;
    pub const LAVA_1: crate::blocks::Id = 1646;
    pub const LAVA_2: crate::blocks::Id = 1647;
    pub const LAVA_3: crate::blocks::Id = 1648;
    pub const LAVA_4: crate::blocks::Id = 1649;
    pub const LAVA_5: crate::blocks::Id = 1650;
    pub const LAVA_6: crate::blocks::Id = 1651;
    pub const LAVA_7: crate::blocks::Id = 1652;
    pub const ROOF_TILES_BLUE: crate::blocks::Id = 1653;
    pub const ROOF_TILES_BLUE_STAIRS: crate::blocks::Id = 1654;
    pub const ROOF_TILES_BLUE_STAIRS_1: crate::blocks::Id = 1655;
    pub const ROOF_TILES_BLUE_STAIRS_2: crate::blocks::Id = 1656;
    pub const ROOF_TILES_BLUE_STAIRS_3: crate::blocks::Id = 1657;
    pub const ROOF_TILES_BLUE_STAIRS_TOP: crate::blocks::Id = 1658;
    pub const ROOF_TILES_BLUE_STAIRS_TOP_1: crate::blocks::Id = 1659;
    pub const ROOF_TILES_BLUE_STAIRS_TOP_2: crate::blocks::Id = 1660;
    pub const ROOF_TILES_BLUE_STAIRS_TOP_3: crate::blocks::Id = 1661;
    pub const ROOF_TILES_BLUE_SLAB: crate::blocks::Id = 1662;
    pub const ROOF_TILES_BLUE_SLAB_TOP: crate::blocks::Id = 1663;
    pub const ROOF_TILES_BLUE_VSLAB: crate::blocks::Id = 1664;
    pub const ROOF_TILES_BLUE_VSLAB_1: crate::blocks::Id = 1665;
    pub const ROOF_TILES_BLUE_VSLAB_2: crate::blocks::Id = 1666;
    pub const ROOF_TILES_BLUE_VSLAB_3: crate::blocks::Id = 1667;
    pub const ROOF_TILES_BLUE_SLOPE: crate::blocks::Id = 1668;
    pub const ROOF_TILES_BLUE_SLOPE_1: crate::blocks::Id = 1669;
    pub const ROOF_TILES_BLUE_SLOPE_2: crate::blocks::Id = 1670;
    pub const ROOF_TILES_BLUE_SLOPE_3: crate::blocks::Id = 1671;
    pub const ROOF_TILES_BLUE_SLOPE_TOP: crate::blocks::Id = 1672;
    pub const ROOF_TILES_BLUE_SLOPE_TOP_1: crate::blocks::Id = 1673;
    pub const ROOF_TILES_BLUE_SLOPE_TOP_2: crate::blocks::Id = 1674;
    pub const ROOF_TILES_BLUE_SLOPE_TOP_3: crate::blocks::Id = 1675;
    pub const ROOF_TILES_BLUE_CORNER: crate::blocks::Id = 1676;
    pub const ROOF_TILES_BLUE_CORNER_1: crate::blocks::Id = 1677;
    pub const ROOF_TILES_BLUE_CORNER_2: crate::blocks::Id = 1678;
    pub const ROOF_TILES_BLUE_CORNER_3: crate::blocks::Id = 1679;
    pub const ROOF_TILES_BLUE_CORNER_TOP: crate::blocks::Id = 1680;
    pub const ROOF_TILES_BLUE_CORNER_TOP_1: crate::blocks::Id = 1681;
    pub const ROOF_TILES_BLUE_CORNER_TOP_2: crate::blocks::Id = 1682;
    pub const ROOF_TILES_BLUE_CORNER_TOP_3: crate::blocks::Id = 1683;
    pub const ROOF_TILES_BLUE_VALLEY: crate::blocks::Id = 1684;
    pub const ROOF_TILES_BLUE_VALLEY_1: crate::blocks::Id = 1685;
    pub const ROOF_TILES_BLUE_VALLEY_2: crate::blocks::Id = 1686;
    pub const ROOF_TILES_BLUE_VALLEY_3: crate::blocks::Id = 1687;
    pub const ROOF_TILES_BLUE_VALLEY_TOP: crate::blocks::Id = 1688;
    pub const ROOF_TILES_BLUE_VALLEY_TOP_1: crate::blocks::Id = 1689;
    pub const ROOF_TILES_BLUE_VALLEY_TOP_2: crate::blocks::Id = 1690;
    pub const ROOF_TILES_BLUE_VALLEY_TOP_3: crate::blocks::Id = 1691;
    pub const ROOF_TILES_BLUE_RIDGE: crate::blocks::Id = 1692;
    pub const ROOF_TILES_BLUE_RIDGE_1: crate::blocks::Id = 1693;
    pub const ROOF_TILES_BLUE_RIDGE_TOP: crate::blocks::Id = 1694;
    pub const ROOF_TILES_BLUE_RIDGE_TOP_1: crate::blocks::Id = 1695;
    pub const ROOF_TILES_BLUE_PEAK: crate::blocks::Id = 1696;
    pub const ROOF_TILES_BLUE_PEAK_TOP: crate::blocks::Id = 1697;
    pub const ROOF_TILES_VIOLET: crate::blocks::Id = 1698;
    pub const ROOF_TILES_VIOLET_STAIRS: crate::blocks::Id = 1699;
    pub const ROOF_TILES_VIOLET_STAIRS_1: crate::blocks::Id = 1700;
    pub const ROOF_TILES_VIOLET_STAIRS_2: crate::blocks::Id = 1701;
    pub const ROOF_TILES_VIOLET_STAIRS_3: crate::blocks::Id = 1702;
    pub const ROOF_TILES_VIOLET_STAIRS_TOP: crate::blocks::Id = 1703;
    pub const ROOF_TILES_VIOLET_STAIRS_TOP_1: crate::blocks::Id = 1704;
    pub const ROOF_TILES_VIOLET_STAIRS_TOP_2: crate::blocks::Id = 1705;
    pub const ROOF_TILES_VIOLET_STAIRS_TOP_3: crate::blocks::Id = 1706;
    pub const ROOF_TILES_VIOLET_SLAB: crate::blocks::Id = 1707;
    pub const ROOF_TILES_VIOLET_SLAB_TOP: crate::blocks::Id = 1708;
    pub const ROOF_TILES_VIOLET_VSLAB: crate::blocks::Id = 1709;
    pub const ROOF_TILES_VIOLET_VSLAB_1: crate::blocks::Id = 1710;
    pub const ROOF_TILES_VIOLET_VSLAB_2: crate::blocks::Id = 1711;
    pub const ROOF_TILES_VIOLET_VSLAB_3: crate::blocks::Id = 1712;
    pub const ROOF_TILES_VIOLET_SLOPE: crate::blocks::Id = 1713;
    pub const ROOF_TILES_VIOLET_SLOPE_1: crate::blocks::Id = 1714;
    pub const ROOF_TILES_VIOLET_SLOPE_2: crate::blocks::Id = 1715;
    pub const ROOF_TILES_VIOLET_SLOPE_3: crate::blocks::Id = 1716;
    pub const ROOF_TILES_VIOLET_SLOPE_TOP: crate::blocks::Id = 1717;
    pub const ROOF_TILES_VIOLET_SLOPE_TOP_1: crate::blocks::Id = 1718;
    pub const ROOF_TILES_VIOLET_SLOPE_TOP_2: crate::blocks::Id = 1719;
    pub const ROOF_TILES_VIOLET_SLOPE_TOP_3: crate::blocks::Id = 1720;
    pub const ROOF_TILES_VIOLET_CORNER: crate::blocks::Id = 1721;
    pub const ROOF_TILES_VIOLET_CORNER_1: crate::blocks::Id = 1722;
    pub const ROOF_TILES_VIOLET_CORNER_2: crate::blocks::Id = 1723;
    pub const ROOF_TILES_VIOLET_CORNER_3: crate::blocks::Id = 1724;
    pub const ROOF_TILES_VIOLET_CORNER_TOP: crate::blocks::Id = 1725;
    pub const ROOF_TILES_VIOLET_CORNER_TOP_1: crate::blocks::Id = 1726;
    pub const ROOF_TILES_VIOLET_CORNER_TOP_2: crate::blocks::Id = 1727;
    pub const ROOF_TILES_VIOLET_CORNER_TOP_3: crate::blocks::Id = 1728;
    pub const ROOF_TILES_VIOLET_VALLEY: crate::blocks::Id = 1729;
    pub const ROOF_TILES_VIOLET_VALLEY_1: crate::blocks::Id = 1730;
    pub const ROOF_TILES_VIOLET_VALLEY_2: crate::blocks::Id = 1731;
    pub const ROOF_TILES_VIOLET_VALLEY_3: crate::blocks::Id = 1732;
    pub const ROOF_TILES_VIOLET_VALLEY_TOP: crate::blocks::Id = 1733;
    pub const ROOF_TILES_VIOLET_VALLEY_TOP_1: crate::blocks::Id = 1734;
    pub const ROOF_TILES_VIOLET_VALLEY_TOP_2: crate::blocks::Id = 1735;
    pub const ROOF_TILES_VIOLET_VALLEY_TOP_3: crate::blocks::Id = 1736;
    pub const ROOF_TILES_VIOLET_RIDGE: crate::blocks::Id = 1737;
    pub const ROOF_TILES_VIOLET_RIDGE_1: crate::blocks::Id = 1738;
    pub const ROOF_TILES_VIOLET_RIDGE_TOP: crate::blocks::Id = 1739;
    pub const ROOF_TILES_VIOLET_RIDGE_TOP_1: crate::blocks::Id = 1740;
    pub const ROOF_TILES_VIOLET_PEAK: crate::blocks::Id = 1741;
    pub const ROOF_TILES_VIOLET_PEAK_TOP: crate::blocks::Id = 1742;
    pub const ROOF_TILES_TEAL: crate::blocks::Id = 1743;
    pub const ROOF_TILES_TEAL_STAIRS: crate::blocks::Id = 1744;
    pub const ROOF_TILES_TEAL_STAIRS_1: crate::blocks::Id = 1745;
    pub const ROOF_TILES_TEAL_STAIRS_2: crate::blocks::Id = 1746;
    pub const ROOF_TILES_TEAL_STAIRS_3: crate::blocks::Id = 1747;
    pub const ROOF_TILES_TEAL_STAIRS_TOP: crate::blocks::Id = 1748;
    pub const ROOF_TILES_TEAL_STAIRS_TOP_1: crate::blocks::Id = 1749;
    pub const ROOF_TILES_TEAL_STAIRS_TOP_2: crate::blocks::Id = 1750;
    pub const ROOF_TILES_TEAL_STAIRS_TOP_3: crate::blocks::Id = 1751;
    pub const ROOF_TILES_TEAL_SLAB: crate::blocks::Id = 1752;
    pub const ROOF_TILES_TEAL_SLAB_TOP: crate::blocks::Id = 1753;
    pub const ROOF_TILES_TEAL_VSLAB: crate::blocks::Id = 1754;
    pub const ROOF_TILES_TEAL_VSLAB_1: crate::blocks::Id = 1755;
    pub const ROOF_TILES_TEAL_VSLAB_2: crate::blocks::Id = 1756;
    pub const ROOF_TILES_TEAL_VSLAB_3: crate::blocks::Id = 1757;
    pub const ROOF_TILES_TEAL_SLOPE: crate::blocks::Id = 1758;
    pub const ROOF_TILES_TEAL_SLOPE_1: crate::blocks::Id = 1759;
    pub const ROOF_TILES_TEAL_SLOPE_2: crate::blocks::Id = 1760;
    pub const ROOF_TILES_TEAL_SLOPE_3: crate::blocks::Id = 1761;
    pub const ROOF_TILES_TEAL_SLOPE_TOP: crate::blocks::Id = 1762;
    pub const ROOF_TILES_TEAL_SLOPE_TOP_1: crate::blocks::Id = 1763;
    pub const ROOF_TILES_TEAL_SLOPE_TOP_2: crate::blocks::Id = 1764;
    pub const ROOF_TILES_TEAL_SLOPE_TOP_3: crate::blocks::Id = 1765;
    pub const ROOF_TILES_TEAL_CORNER: crate::blocks::Id = 1766;
    pub const ROOF_TILES_TEAL_CORNER_1: crate::blocks::Id = 1767;
    pub const ROOF_TILES_TEAL_CORNER_2: crate::blocks::Id = 1768;
    pub const ROOF_TILES_TEAL_CORNER_3: crate::blocks::Id = 1769;
    pub const ROOF_TILES_TEAL_CORNER_TOP: crate::blocks::Id = 1770;
    pub const ROOF_TILES_TEAL_CORNER_TOP_1: crate::blocks::Id = 1771;
    pub const ROOF_TILES_TEAL_CORNER_TOP_2: crate::blocks::Id = 1772;
    pub const ROOF_TILES_TEAL_CORNER_TOP_3: crate::blocks::Id = 1773;
    pub const ROOF_TILES_TEAL_VALLEY: crate::blocks::Id = 1774;
    pub const ROOF_TILES_TEAL_VALLEY_1: crate::blocks::Id = 1775;
    pub const ROOF_TILES_TEAL_VALLEY_2: crate::blocks::Id = 1776;
    pub const ROOF_TILES_TEAL_VALLEY_3: crate::blocks::Id = 1777;
    pub const ROOF_TILES_TEAL_VALLEY_TOP: crate::blocks::Id = 1778;
    pub const ROOF_TILES_TEAL_VALLEY_TOP_1: crate::blocks::Id = 1779;
    pub const ROOF_TILES_TEAL_VALLEY_TOP_2: crate::blocks::Id = 1780;
    pub const ROOF_TILES_TEAL_VALLEY_TOP_3: crate::blocks::Id = 1781;
    pub const ROOF_TILES_TEAL_RIDGE: crate::blocks::Id = 1782;
    pub const ROOF_TILES_TEAL_RIDGE_1: crate::blocks::Id = 1783;
    pub const ROOF_TILES_TEAL_RIDGE_TOP: crate::blocks::Id = 1784;
    pub const ROOF_TILES_TEAL_RIDGE_TOP_1: crate::blocks::Id = 1785;
    pub const ROOF_TILES_TEAL_PEAK: crate::blocks::Id = 1786;
    pub const ROOF_TILES_TEAL_PEAK_TOP: crate::blocks::Id = 1787;
    pub const SHUTTER_BLUE: crate::blocks::Id = 1788;
    pub const SHUTTER_GREEN: crate::blocks::Id = 1792;
    pub const SHUTTER_RED: crate::blocks::Id = 1796;
    pub const AWNING_VIOLET: crate::blocks::Id = 1800;
    pub const AWNING_GREEN: crate::blocks::Id = 1804;
    pub const AWNING_TEAL: crate::blocks::Id = 1808;
    pub const CARPET_VIOLET: crate::blocks::Id = 1812;
    pub const LIMESTONE_MASONRY_SILL: crate::blocks::Id = 1813;
    pub const LIMESTONE_MASONRY_SILL_TOP: crate::blocks::Id = 1814;
    pub const LIMESTONE_MASONRY_CLADDING: crate::blocks::Id = 1815;
    pub const LIMESTONE_MASONRY_PILASTER: crate::blocks::Id = 1816;
    pub const LIMESTONE_MASONRY_QUOIN: crate::blocks::Id = 1817;
    pub const LIMESTONE_MASONRY_CLADDING_1: crate::blocks::Id = 1818;
    pub const LIMESTONE_MASONRY_PILASTER_1: crate::blocks::Id = 1819;
    pub const LIMESTONE_MASONRY_QUOIN_1: crate::blocks::Id = 1820;
    pub const LIMESTONE_MASONRY_CLADDING_2: crate::blocks::Id = 1821;
    pub const LIMESTONE_MASONRY_PILASTER_2: crate::blocks::Id = 1822;
    pub const LIMESTONE_MASONRY_QUOIN_2: crate::blocks::Id = 1823;
    pub const LIMESTONE_MASONRY_CLADDING_3: crate::blocks::Id = 1824;
    pub const LIMESTONE_MASONRY_PILASTER_3: crate::blocks::Id = 1825;
    pub const LIMESTONE_MASONRY_QUOIN_3: crate::blocks::Id = 1826;
    pub const LIMESTONE_MASONRY_MOULDING: crate::blocks::Id = 1827;
    pub const LIMESTONE_MASONRY_FILLET: crate::blocks::Id = 1828;
    pub const LIMESTONE_MASONRY_NUB: crate::blocks::Id = 1829;
    pub const LIMESTONE_MASONRY_MOULDING_1: crate::blocks::Id = 1830;
    pub const LIMESTONE_MASONRY_FILLET_1: crate::blocks::Id = 1831;
    pub const LIMESTONE_MASONRY_NUB_1: crate::blocks::Id = 1832;
    pub const LIMESTONE_MASONRY_MOULDING_2: crate::blocks::Id = 1833;
    pub const LIMESTONE_MASONRY_FILLET_2: crate::blocks::Id = 1834;
    pub const LIMESTONE_MASONRY_NUB_2: crate::blocks::Id = 1835;
    pub const LIMESTONE_MASONRY_MOULDING_3: crate::blocks::Id = 1836;
    pub const LIMESTONE_MASONRY_FILLET_3: crate::blocks::Id = 1837;
    pub const LIMESTONE_MASONRY_NUB_3: crate::blocks::Id = 1838;
    pub const LIMESTONE_MASONRY_MOULDING_TOP: crate::blocks::Id = 1839;
    pub const LIMESTONE_MASONRY_FILLET_TOP: crate::blocks::Id = 1840;
    pub const LIMESTONE_MASONRY_NUB_TOP: crate::blocks::Id = 1841;
    pub const LIMESTONE_MASONRY_MOULDING_TOP_1: crate::blocks::Id = 1842;
    pub const LIMESTONE_MASONRY_FILLET_TOP_1: crate::blocks::Id = 1843;
    pub const LIMESTONE_MASONRY_NUB_TOP_1: crate::blocks::Id = 1844;
    pub const LIMESTONE_MASONRY_MOULDING_TOP_2: crate::blocks::Id = 1845;
    pub const LIMESTONE_MASONRY_FILLET_TOP_2: crate::blocks::Id = 1846;
    pub const LIMESTONE_MASONRY_NUB_TOP_2: crate::blocks::Id = 1847;
    pub const LIMESTONE_MASONRY_MOULDING_TOP_3: crate::blocks::Id = 1848;
    pub const LIMESTONE_MASONRY_FILLET_TOP_3: crate::blocks::Id = 1849;
    pub const LIMESTONE_MASONRY_NUB_TOP_3: crate::blocks::Id = 1850;
    pub const LIMESTONE_MASONRY_COLUMN: crate::blocks::Id = 1851;
    pub const LIMESTONE_SILL: crate::blocks::Id = 1852;
    pub const LIMESTONE_SILL_TOP: crate::blocks::Id = 1853;
    pub const LIMESTONE_CLADDING: crate::blocks::Id = 1854;
    pub const LIMESTONE_PILASTER: crate::blocks::Id = 1855;
    pub const LIMESTONE_QUOIN: crate::blocks::Id = 1856;
    pub const LIMESTONE_CLADDING_1: crate::blocks::Id = 1857;
    pub const LIMESTONE_PILASTER_1: crate::blocks::Id = 1858;
    pub const LIMESTONE_QUOIN_1: crate::blocks::Id = 1859;
    pub const LIMESTONE_CLADDING_2: crate::blocks::Id = 1860;
    pub const LIMESTONE_PILASTER_2: crate::blocks::Id = 1861;
    pub const LIMESTONE_QUOIN_2: crate::blocks::Id = 1862;
    pub const LIMESTONE_CLADDING_3: crate::blocks::Id = 1863;
    pub const LIMESTONE_PILASTER_3: crate::blocks::Id = 1864;
    pub const LIMESTONE_QUOIN_3: crate::blocks::Id = 1865;
    pub const LIMESTONE_MOULDING: crate::blocks::Id = 1866;
    pub const LIMESTONE_FILLET: crate::blocks::Id = 1867;
    pub const LIMESTONE_NUB: crate::blocks::Id = 1868;
    pub const LIMESTONE_MOULDING_1: crate::blocks::Id = 1869;
    pub const LIMESTONE_FILLET_1: crate::blocks::Id = 1870;
    pub const LIMESTONE_NUB_1: crate::blocks::Id = 1871;
    pub const LIMESTONE_MOULDING_2: crate::blocks::Id = 1872;
    pub const LIMESTONE_FILLET_2: crate::blocks::Id = 1873;
    pub const LIMESTONE_NUB_2: crate::blocks::Id = 1874;
    pub const LIMESTONE_MOULDING_3: crate::blocks::Id = 1875;
    pub const LIMESTONE_FILLET_3: crate::blocks::Id = 1876;
    pub const LIMESTONE_NUB_3: crate::blocks::Id = 1877;
    pub const LIMESTONE_MOULDING_TOP: crate::blocks::Id = 1878;
    pub const LIMESTONE_FILLET_TOP: crate::blocks::Id = 1879;
    pub const LIMESTONE_NUB_TOP: crate::blocks::Id = 1880;
    pub const LIMESTONE_MOULDING_TOP_1: crate::blocks::Id = 1881;
    pub const LIMESTONE_FILLET_TOP_1: crate::blocks::Id = 1882;
    pub const LIMESTONE_NUB_TOP_1: crate::blocks::Id = 1883;
    pub const LIMESTONE_MOULDING_TOP_2: crate::blocks::Id = 1884;
    pub const LIMESTONE_FILLET_TOP_2: crate::blocks::Id = 1885;
    pub const LIMESTONE_NUB_TOP_2: crate::blocks::Id = 1886;
    pub const LIMESTONE_MOULDING_TOP_3: crate::blocks::Id = 1887;
    pub const LIMESTONE_FILLET_TOP_3: crate::blocks::Id = 1888;
    pub const LIMESTONE_NUB_TOP_3: crate::blocks::Id = 1889;
    pub const LIMESTONE_COLUMN: crate::blocks::Id = 1890;
    pub const SANDSTONE_SILL: crate::blocks::Id = 1891;
    pub const SANDSTONE_SILL_TOP: crate::blocks::Id = 1892;
    pub const SANDSTONE_CLADDING: crate::blocks::Id = 1893;
    pub const SANDSTONE_PILASTER: crate::blocks::Id = 1894;
    pub const SANDSTONE_QUOIN: crate::blocks::Id = 1895;
    pub const SANDSTONE_CLADDING_1: crate::blocks::Id = 1896;
    pub const SANDSTONE_PILASTER_1: crate::blocks::Id = 1897;
    pub const SANDSTONE_QUOIN_1: crate::blocks::Id = 1898;
    pub const SANDSTONE_CLADDING_2: crate::blocks::Id = 1899;
    pub const SANDSTONE_PILASTER_2: crate::blocks::Id = 1900;
    pub const SANDSTONE_QUOIN_2: crate::blocks::Id = 1901;
    pub const SANDSTONE_CLADDING_3: crate::blocks::Id = 1902;
    pub const SANDSTONE_PILASTER_3: crate::blocks::Id = 1903;
    pub const SANDSTONE_QUOIN_3: crate::blocks::Id = 1904;
    pub const SANDSTONE_MOULDING: crate::blocks::Id = 1905;
    pub const SANDSTONE_FILLET: crate::blocks::Id = 1906;
    pub const SANDSTONE_NUB: crate::blocks::Id = 1907;
    pub const SANDSTONE_MOULDING_1: crate::blocks::Id = 1908;
    pub const SANDSTONE_FILLET_1: crate::blocks::Id = 1909;
    pub const SANDSTONE_NUB_1: crate::blocks::Id = 1910;
    pub const SANDSTONE_MOULDING_2: crate::blocks::Id = 1911;
    pub const SANDSTONE_FILLET_2: crate::blocks::Id = 1912;
    pub const SANDSTONE_NUB_2: crate::blocks::Id = 1913;
    pub const SANDSTONE_MOULDING_3: crate::blocks::Id = 1914;
    pub const SANDSTONE_FILLET_3: crate::blocks::Id = 1915;
    pub const SANDSTONE_NUB_3: crate::blocks::Id = 1916;
    pub const SANDSTONE_MOULDING_TOP: crate::blocks::Id = 1917;
    pub const SANDSTONE_FILLET_TOP: crate::blocks::Id = 1918;
    pub const SANDSTONE_NUB_TOP: crate::blocks::Id = 1919;
    pub const SANDSTONE_MOULDING_TOP_1: crate::blocks::Id = 1920;
    pub const SANDSTONE_FILLET_TOP_1: crate::blocks::Id = 1921;
    pub const SANDSTONE_NUB_TOP_1: crate::blocks::Id = 1922;
    pub const SANDSTONE_MOULDING_TOP_2: crate::blocks::Id = 1923;
    pub const SANDSTONE_FILLET_TOP_2: crate::blocks::Id = 1924;
    pub const SANDSTONE_NUB_TOP_2: crate::blocks::Id = 1925;
    pub const SANDSTONE_MOULDING_TOP_3: crate::blocks::Id = 1926;
    pub const SANDSTONE_FILLET_TOP_3: crate::blocks::Id = 1927;
    pub const SANDSTONE_NUB_TOP_3: crate::blocks::Id = 1928;
    pub const SANDSTONE_COLUMN: crate::blocks::Id = 1929;
    pub const MARBLE_SILL: crate::blocks::Id = 1930;
    pub const MARBLE_SILL_TOP: crate::blocks::Id = 1931;
    pub const MARBLE_CLADDING: crate::blocks::Id = 1932;
    pub const MARBLE_PILASTER: crate::blocks::Id = 1933;
    pub const MARBLE_QUOIN: crate::blocks::Id = 1934;
    pub const MARBLE_CLADDING_1: crate::blocks::Id = 1935;
    pub const MARBLE_PILASTER_1: crate::blocks::Id = 1936;
    pub const MARBLE_QUOIN_1: crate::blocks::Id = 1937;
    pub const MARBLE_CLADDING_2: crate::blocks::Id = 1938;
    pub const MARBLE_PILASTER_2: crate::blocks::Id = 1939;
    pub const MARBLE_QUOIN_2: crate::blocks::Id = 1940;
    pub const MARBLE_CLADDING_3: crate::blocks::Id = 1941;
    pub const MARBLE_PILASTER_3: crate::blocks::Id = 1942;
    pub const MARBLE_QUOIN_3: crate::blocks::Id = 1943;
    pub const MARBLE_MOULDING: crate::blocks::Id = 1944;
    pub const MARBLE_FILLET: crate::blocks::Id = 1945;
    pub const MARBLE_NUB: crate::blocks::Id = 1946;
    pub const MARBLE_MOULDING_1: crate::blocks::Id = 1947;
    pub const MARBLE_FILLET_1: crate::blocks::Id = 1948;
    pub const MARBLE_NUB_1: crate::blocks::Id = 1949;
    pub const MARBLE_MOULDING_2: crate::blocks::Id = 1950;
    pub const MARBLE_FILLET_2: crate::blocks::Id = 1951;
    pub const MARBLE_NUB_2: crate::blocks::Id = 1952;
    pub const MARBLE_MOULDING_3: crate::blocks::Id = 1953;
    pub const MARBLE_FILLET_3: crate::blocks::Id = 1954;
    pub const MARBLE_NUB_3: crate::blocks::Id = 1955;
    pub const MARBLE_MOULDING_TOP: crate::blocks::Id = 1956;
    pub const MARBLE_FILLET_TOP: crate::blocks::Id = 1957;
    pub const MARBLE_NUB_TOP: crate::blocks::Id = 1958;
    pub const MARBLE_MOULDING_TOP_1: crate::blocks::Id = 1959;
    pub const MARBLE_FILLET_TOP_1: crate::blocks::Id = 1960;
    pub const MARBLE_NUB_TOP_1: crate::blocks::Id = 1961;
    pub const MARBLE_MOULDING_TOP_2: crate::blocks::Id = 1962;
    pub const MARBLE_FILLET_TOP_2: crate::blocks::Id = 1963;
    pub const MARBLE_NUB_TOP_2: crate::blocks::Id = 1964;
    pub const MARBLE_MOULDING_TOP_3: crate::blocks::Id = 1965;
    pub const MARBLE_FILLET_TOP_3: crate::blocks::Id = 1966;
    pub const MARBLE_NUB_TOP_3: crate::blocks::Id = 1967;
    pub const MARBLE_COLUMN: crate::blocks::Id = 1968;
    pub const ASHLAR_SILL: crate::blocks::Id = 1969;
    pub const ASHLAR_SILL_TOP: crate::blocks::Id = 1970;
    pub const ASHLAR_CLADDING: crate::blocks::Id = 1971;
    pub const ASHLAR_PILASTER: crate::blocks::Id = 1972;
    pub const ASHLAR_QUOIN: crate::blocks::Id = 1973;
    pub const ASHLAR_CLADDING_1: crate::blocks::Id = 1974;
    pub const ASHLAR_PILASTER_1: crate::blocks::Id = 1975;
    pub const ASHLAR_QUOIN_1: crate::blocks::Id = 1976;
    pub const ASHLAR_CLADDING_2: crate::blocks::Id = 1977;
    pub const ASHLAR_PILASTER_2: crate::blocks::Id = 1978;
    pub const ASHLAR_QUOIN_2: crate::blocks::Id = 1979;
    pub const ASHLAR_CLADDING_3: crate::blocks::Id = 1980;
    pub const ASHLAR_PILASTER_3: crate::blocks::Id = 1981;
    pub const ASHLAR_QUOIN_3: crate::blocks::Id = 1982;
    pub const ASHLAR_MOULDING: crate::blocks::Id = 1983;
    pub const ASHLAR_FILLET: crate::blocks::Id = 1984;
    pub const ASHLAR_NUB: crate::blocks::Id = 1985;
    pub const ASHLAR_MOULDING_1: crate::blocks::Id = 1986;
    pub const ASHLAR_FILLET_1: crate::blocks::Id = 1987;
    pub const ASHLAR_NUB_1: crate::blocks::Id = 1988;
    pub const ASHLAR_MOULDING_2: crate::blocks::Id = 1989;
    pub const ASHLAR_FILLET_2: crate::blocks::Id = 1990;
    pub const ASHLAR_NUB_2: crate::blocks::Id = 1991;
    pub const ASHLAR_MOULDING_3: crate::blocks::Id = 1992;
    pub const ASHLAR_FILLET_3: crate::blocks::Id = 1993;
    pub const ASHLAR_NUB_3: crate::blocks::Id = 1994;
    pub const ASHLAR_MOULDING_TOP: crate::blocks::Id = 1995;
    pub const ASHLAR_FILLET_TOP: crate::blocks::Id = 1996;
    pub const ASHLAR_NUB_TOP: crate::blocks::Id = 1997;
    pub const ASHLAR_MOULDING_TOP_1: crate::blocks::Id = 1998;
    pub const ASHLAR_FILLET_TOP_1: crate::blocks::Id = 1999;
    pub const ASHLAR_NUB_TOP_1: crate::blocks::Id = 2000;
    pub const ASHLAR_MOULDING_TOP_2: crate::blocks::Id = 2001;
    pub const ASHLAR_FILLET_TOP_2: crate::blocks::Id = 2002;
    pub const ASHLAR_NUB_TOP_2: crate::blocks::Id = 2003;
    pub const ASHLAR_MOULDING_TOP_3: crate::blocks::Id = 2004;
    pub const ASHLAR_FILLET_TOP_3: crate::blocks::Id = 2005;
    pub const ASHLAR_NUB_TOP_3: crate::blocks::Id = 2006;
    pub const ASHLAR_COLUMN: crate::blocks::Id = 2007;
    pub const POLISHED_STONE_SILL: crate::blocks::Id = 2008;
    pub const POLISHED_STONE_SILL_TOP: crate::blocks::Id = 2009;
    pub const POLISHED_STONE_CLADDING: crate::blocks::Id = 2010;
    pub const POLISHED_STONE_PILASTER: crate::blocks::Id = 2011;
    pub const POLISHED_STONE_QUOIN: crate::blocks::Id = 2012;
    pub const POLISHED_STONE_CLADDING_1: crate::blocks::Id = 2013;
    pub const POLISHED_STONE_PILASTER_1: crate::blocks::Id = 2014;
    pub const POLISHED_STONE_QUOIN_1: crate::blocks::Id = 2015;
    pub const POLISHED_STONE_CLADDING_2: crate::blocks::Id = 2016;
    pub const POLISHED_STONE_PILASTER_2: crate::blocks::Id = 2017;
    pub const POLISHED_STONE_QUOIN_2: crate::blocks::Id = 2018;
    pub const POLISHED_STONE_CLADDING_3: crate::blocks::Id = 2019;
    pub const POLISHED_STONE_PILASTER_3: crate::blocks::Id = 2020;
    pub const POLISHED_STONE_QUOIN_3: crate::blocks::Id = 2021;
    pub const POLISHED_STONE_MOULDING: crate::blocks::Id = 2022;
    pub const POLISHED_STONE_FILLET: crate::blocks::Id = 2023;
    pub const POLISHED_STONE_NUB: crate::blocks::Id = 2024;
    pub const POLISHED_STONE_MOULDING_1: crate::blocks::Id = 2025;
    pub const POLISHED_STONE_FILLET_1: crate::blocks::Id = 2026;
    pub const POLISHED_STONE_NUB_1: crate::blocks::Id = 2027;
    pub const POLISHED_STONE_MOULDING_2: crate::blocks::Id = 2028;
    pub const POLISHED_STONE_FILLET_2: crate::blocks::Id = 2029;
    pub const POLISHED_STONE_NUB_2: crate::blocks::Id = 2030;
    pub const POLISHED_STONE_MOULDING_3: crate::blocks::Id = 2031;
    pub const POLISHED_STONE_FILLET_3: crate::blocks::Id = 2032;
    pub const POLISHED_STONE_NUB_3: crate::blocks::Id = 2033;
    pub const POLISHED_STONE_MOULDING_TOP: crate::blocks::Id = 2034;
    pub const POLISHED_STONE_FILLET_TOP: crate::blocks::Id = 2035;
    pub const POLISHED_STONE_NUB_TOP: crate::blocks::Id = 2036;
    pub const POLISHED_STONE_MOULDING_TOP_1: crate::blocks::Id = 2037;
    pub const POLISHED_STONE_FILLET_TOP_1: crate::blocks::Id = 2038;
    pub const POLISHED_STONE_NUB_TOP_1: crate::blocks::Id = 2039;
    pub const POLISHED_STONE_MOULDING_TOP_2: crate::blocks::Id = 2040;
    pub const POLISHED_STONE_FILLET_TOP_2: crate::blocks::Id = 2041;
    pub const POLISHED_STONE_NUB_TOP_2: crate::blocks::Id = 2042;
    pub const POLISHED_STONE_MOULDING_TOP_3: crate::blocks::Id = 2043;
    pub const POLISHED_STONE_FILLET_TOP_3: crate::blocks::Id = 2044;
    pub const POLISHED_STONE_NUB_TOP_3: crate::blocks::Id = 2045;
    pub const POLISHED_STONE_COLUMN: crate::blocks::Id = 2046;
    pub const PLASTER_SILL: crate::blocks::Id = 2047;
    pub const PLASTER_SILL_TOP: crate::blocks::Id = 2048;
    pub const PLASTER_CLADDING: crate::blocks::Id = 2049;
    pub const PLASTER_PILASTER: crate::blocks::Id = 2050;
    pub const PLASTER_QUOIN: crate::blocks::Id = 2051;
    pub const PLASTER_CLADDING_1: crate::blocks::Id = 2052;
    pub const PLASTER_PILASTER_1: crate::blocks::Id = 2053;
    pub const PLASTER_QUOIN_1: crate::blocks::Id = 2054;
    pub const PLASTER_CLADDING_2: crate::blocks::Id = 2055;
    pub const PLASTER_PILASTER_2: crate::blocks::Id = 2056;
    pub const PLASTER_QUOIN_2: crate::blocks::Id = 2057;
    pub const PLASTER_CLADDING_3: crate::blocks::Id = 2058;
    pub const PLASTER_PILASTER_3: crate::blocks::Id = 2059;
    pub const PLASTER_QUOIN_3: crate::blocks::Id = 2060;
    pub const PLASTER_MOULDING: crate::blocks::Id = 2061;
    pub const PLASTER_FILLET: crate::blocks::Id = 2062;
    pub const PLASTER_NUB: crate::blocks::Id = 2063;
    pub const PLASTER_MOULDING_1: crate::blocks::Id = 2064;
    pub const PLASTER_FILLET_1: crate::blocks::Id = 2065;
    pub const PLASTER_NUB_1: crate::blocks::Id = 2066;
    pub const PLASTER_MOULDING_2: crate::blocks::Id = 2067;
    pub const PLASTER_FILLET_2: crate::blocks::Id = 2068;
    pub const PLASTER_NUB_2: crate::blocks::Id = 2069;
    pub const PLASTER_MOULDING_3: crate::blocks::Id = 2070;
    pub const PLASTER_FILLET_3: crate::blocks::Id = 2071;
    pub const PLASTER_NUB_3: crate::blocks::Id = 2072;
    pub const PLASTER_MOULDING_TOP: crate::blocks::Id = 2073;
    pub const PLASTER_FILLET_TOP: crate::blocks::Id = 2074;
    pub const PLASTER_NUB_TOP: crate::blocks::Id = 2075;
    pub const PLASTER_MOULDING_TOP_1: crate::blocks::Id = 2076;
    pub const PLASTER_FILLET_TOP_1: crate::blocks::Id = 2077;
    pub const PLASTER_NUB_TOP_1: crate::blocks::Id = 2078;
    pub const PLASTER_MOULDING_TOP_2: crate::blocks::Id = 2079;
    pub const PLASTER_FILLET_TOP_2: crate::blocks::Id = 2080;
    pub const PLASTER_NUB_TOP_2: crate::blocks::Id = 2081;
    pub const PLASTER_MOULDING_TOP_3: crate::blocks::Id = 2082;
    pub const PLASTER_FILLET_TOP_3: crate::blocks::Id = 2083;
    pub const PLASTER_NUB_TOP_3: crate::blocks::Id = 2084;
    pub const PLASTER_COLUMN: crate::blocks::Id = 2085;
    pub const STONE_BRICKS_SILL: crate::blocks::Id = 2086;
    pub const STONE_BRICKS_SILL_TOP: crate::blocks::Id = 2087;
    pub const STONE_BRICKS_CLADDING: crate::blocks::Id = 2088;
    pub const STONE_BRICKS_PILASTER: crate::blocks::Id = 2089;
    pub const STONE_BRICKS_QUOIN: crate::blocks::Id = 2090;
    pub const STONE_BRICKS_CLADDING_1: crate::blocks::Id = 2091;
    pub const STONE_BRICKS_PILASTER_1: crate::blocks::Id = 2092;
    pub const STONE_BRICKS_QUOIN_1: crate::blocks::Id = 2093;
    pub const STONE_BRICKS_CLADDING_2: crate::blocks::Id = 2094;
    pub const STONE_BRICKS_PILASTER_2: crate::blocks::Id = 2095;
    pub const STONE_BRICKS_QUOIN_2: crate::blocks::Id = 2096;
    pub const STONE_BRICKS_CLADDING_3: crate::blocks::Id = 2097;
    pub const STONE_BRICKS_PILASTER_3: crate::blocks::Id = 2098;
    pub const STONE_BRICKS_QUOIN_3: crate::blocks::Id = 2099;
    pub const STONE_BRICKS_MOULDING: crate::blocks::Id = 2100;
    pub const STONE_BRICKS_FILLET: crate::blocks::Id = 2101;
    pub const STONE_BRICKS_NUB: crate::blocks::Id = 2102;
    pub const STONE_BRICKS_MOULDING_1: crate::blocks::Id = 2103;
    pub const STONE_BRICKS_FILLET_1: crate::blocks::Id = 2104;
    pub const STONE_BRICKS_NUB_1: crate::blocks::Id = 2105;
    pub const STONE_BRICKS_MOULDING_2: crate::blocks::Id = 2106;
    pub const STONE_BRICKS_FILLET_2: crate::blocks::Id = 2107;
    pub const STONE_BRICKS_NUB_2: crate::blocks::Id = 2108;
    pub const STONE_BRICKS_MOULDING_3: crate::blocks::Id = 2109;
    pub const STONE_BRICKS_FILLET_3: crate::blocks::Id = 2110;
    pub const STONE_BRICKS_NUB_3: crate::blocks::Id = 2111;
    pub const STONE_BRICKS_MOULDING_TOP: crate::blocks::Id = 2112;
    pub const STONE_BRICKS_FILLET_TOP: crate::blocks::Id = 2113;
    pub const STONE_BRICKS_NUB_TOP: crate::blocks::Id = 2114;
    pub const STONE_BRICKS_MOULDING_TOP_1: crate::blocks::Id = 2115;
    pub const STONE_BRICKS_FILLET_TOP_1: crate::blocks::Id = 2116;
    pub const STONE_BRICKS_NUB_TOP_1: crate::blocks::Id = 2117;
    pub const STONE_BRICKS_MOULDING_TOP_2: crate::blocks::Id = 2118;
    pub const STONE_BRICKS_FILLET_TOP_2: crate::blocks::Id = 2119;
    pub const STONE_BRICKS_NUB_TOP_2: crate::blocks::Id = 2120;
    pub const STONE_BRICKS_MOULDING_TOP_3: crate::blocks::Id = 2121;
    pub const STONE_BRICKS_FILLET_TOP_3: crate::blocks::Id = 2122;
    pub const STONE_BRICKS_NUB_TOP_3: crate::blocks::Id = 2123;
    pub const STONE_BRICKS_COLUMN: crate::blocks::Id = 2124;
    pub const AETHER_MARBLE_SILL: crate::blocks::Id = 2125;
    pub const AETHER_MARBLE_SILL_TOP: crate::blocks::Id = 2126;
    pub const AETHER_MARBLE_CLADDING: crate::blocks::Id = 2127;
    pub const AETHER_MARBLE_PILASTER: crate::blocks::Id = 2128;
    pub const AETHER_MARBLE_QUOIN: crate::blocks::Id = 2129;
    pub const AETHER_MARBLE_CLADDING_1: crate::blocks::Id = 2130;
    pub const AETHER_MARBLE_PILASTER_1: crate::blocks::Id = 2131;
    pub const AETHER_MARBLE_QUOIN_1: crate::blocks::Id = 2132;
    pub const AETHER_MARBLE_CLADDING_2: crate::blocks::Id = 2133;
    pub const AETHER_MARBLE_PILASTER_2: crate::blocks::Id = 2134;
    pub const AETHER_MARBLE_QUOIN_2: crate::blocks::Id = 2135;
    pub const AETHER_MARBLE_CLADDING_3: crate::blocks::Id = 2136;
    pub const AETHER_MARBLE_PILASTER_3: crate::blocks::Id = 2137;
    pub const AETHER_MARBLE_QUOIN_3: crate::blocks::Id = 2138;
    pub const AETHER_MARBLE_MOULDING: crate::blocks::Id = 2139;
    pub const AETHER_MARBLE_FILLET: crate::blocks::Id = 2140;
    pub const AETHER_MARBLE_NUB: crate::blocks::Id = 2141;
    pub const AETHER_MARBLE_MOULDING_1: crate::blocks::Id = 2142;
    pub const AETHER_MARBLE_FILLET_1: crate::blocks::Id = 2143;
    pub const AETHER_MARBLE_NUB_1: crate::blocks::Id = 2144;
    pub const AETHER_MARBLE_MOULDING_2: crate::blocks::Id = 2145;
    pub const AETHER_MARBLE_FILLET_2: crate::blocks::Id = 2146;
    pub const AETHER_MARBLE_NUB_2: crate::blocks::Id = 2147;
    pub const AETHER_MARBLE_MOULDING_3: crate::blocks::Id = 2148;
    pub const AETHER_MARBLE_FILLET_3: crate::blocks::Id = 2149;
    pub const AETHER_MARBLE_NUB_3: crate::blocks::Id = 2150;
    pub const AETHER_MARBLE_MOULDING_TOP: crate::blocks::Id = 2151;
    pub const AETHER_MARBLE_FILLET_TOP: crate::blocks::Id = 2152;
    pub const AETHER_MARBLE_NUB_TOP: crate::blocks::Id = 2153;
    pub const AETHER_MARBLE_MOULDING_TOP_1: crate::blocks::Id = 2154;
    pub const AETHER_MARBLE_FILLET_TOP_1: crate::blocks::Id = 2155;
    pub const AETHER_MARBLE_NUB_TOP_1: crate::blocks::Id = 2156;
    pub const AETHER_MARBLE_MOULDING_TOP_2: crate::blocks::Id = 2157;
    pub const AETHER_MARBLE_FILLET_TOP_2: crate::blocks::Id = 2158;
    pub const AETHER_MARBLE_NUB_TOP_2: crate::blocks::Id = 2159;
    pub const AETHER_MARBLE_MOULDING_TOP_3: crate::blocks::Id = 2160;
    pub const AETHER_MARBLE_FILLET_TOP_3: crate::blocks::Id = 2161;
    pub const AETHER_MARBLE_NUB_TOP_3: crate::blocks::Id = 2162;
    pub const AETHER_MARBLE_COLUMN: crate::blocks::Id = 2163;
    pub const PLANKS_SILL: crate::blocks::Id = 2164;
    pub const PLANKS_SILL_TOP: crate::blocks::Id = 2165;
    pub const PLANKS_CLADDING: crate::blocks::Id = 2166;
    pub const PLANKS_PILASTER: crate::blocks::Id = 2167;
    pub const PLANKS_QUOIN: crate::blocks::Id = 2168;
    pub const PLANKS_CLADDING_1: crate::blocks::Id = 2169;
    pub const PLANKS_PILASTER_1: crate::blocks::Id = 2170;
    pub const PLANKS_QUOIN_1: crate::blocks::Id = 2171;
    pub const PLANKS_CLADDING_2: crate::blocks::Id = 2172;
    pub const PLANKS_PILASTER_2: crate::blocks::Id = 2173;
    pub const PLANKS_QUOIN_2: crate::blocks::Id = 2174;
    pub const PLANKS_CLADDING_3: crate::blocks::Id = 2175;
    pub const PLANKS_PILASTER_3: crate::blocks::Id = 2176;
    pub const PLANKS_QUOIN_3: crate::blocks::Id = 2177;
    pub const PLANKS_MOULDING: crate::blocks::Id = 2178;
    pub const PLANKS_FILLET: crate::blocks::Id = 2179;
    pub const PLANKS_NUB: crate::blocks::Id = 2180;
    pub const PLANKS_MOULDING_1: crate::blocks::Id = 2181;
    pub const PLANKS_FILLET_1: crate::blocks::Id = 2182;
    pub const PLANKS_NUB_1: crate::blocks::Id = 2183;
    pub const PLANKS_MOULDING_2: crate::blocks::Id = 2184;
    pub const PLANKS_FILLET_2: crate::blocks::Id = 2185;
    pub const PLANKS_NUB_2: crate::blocks::Id = 2186;
    pub const PLANKS_MOULDING_3: crate::blocks::Id = 2187;
    pub const PLANKS_FILLET_3: crate::blocks::Id = 2188;
    pub const PLANKS_NUB_3: crate::blocks::Id = 2189;
    pub const PLANKS_MOULDING_TOP: crate::blocks::Id = 2190;
    pub const PLANKS_FILLET_TOP: crate::blocks::Id = 2191;
    pub const PLANKS_NUB_TOP: crate::blocks::Id = 2192;
    pub const PLANKS_MOULDING_TOP_1: crate::blocks::Id = 2193;
    pub const PLANKS_FILLET_TOP_1: crate::blocks::Id = 2194;
    pub const PLANKS_NUB_TOP_1: crate::blocks::Id = 2195;
    pub const PLANKS_MOULDING_TOP_2: crate::blocks::Id = 2196;
    pub const PLANKS_FILLET_TOP_2: crate::blocks::Id = 2197;
    pub const PLANKS_NUB_TOP_2: crate::blocks::Id = 2198;
    pub const PLANKS_MOULDING_TOP_3: crate::blocks::Id = 2199;
    pub const PLANKS_FILLET_TOP_3: crate::blocks::Id = 2200;
    pub const PLANKS_NUB_TOP_3: crate::blocks::Id = 2201;
    pub const PLANKS_COLUMN: crate::blocks::Id = 2202;
    pub const PLANKS_DARK_SILL: crate::blocks::Id = 2203;
    pub const PLANKS_DARK_SILL_TOP: crate::blocks::Id = 2204;
    pub const PLANKS_DARK_CLADDING: crate::blocks::Id = 2205;
    pub const PLANKS_DARK_PILASTER: crate::blocks::Id = 2206;
    pub const PLANKS_DARK_QUOIN: crate::blocks::Id = 2207;
    pub const PLANKS_DARK_CLADDING_1: crate::blocks::Id = 2208;
    pub const PLANKS_DARK_PILASTER_1: crate::blocks::Id = 2209;
    pub const PLANKS_DARK_QUOIN_1: crate::blocks::Id = 2210;
    pub const PLANKS_DARK_CLADDING_2: crate::blocks::Id = 2211;
    pub const PLANKS_DARK_PILASTER_2: crate::blocks::Id = 2212;
    pub const PLANKS_DARK_QUOIN_2: crate::blocks::Id = 2213;
    pub const PLANKS_DARK_CLADDING_3: crate::blocks::Id = 2214;
    pub const PLANKS_DARK_PILASTER_3: crate::blocks::Id = 2215;
    pub const PLANKS_DARK_QUOIN_3: crate::blocks::Id = 2216;
    pub const PLANKS_DARK_MOULDING: crate::blocks::Id = 2217;
    pub const PLANKS_DARK_FILLET: crate::blocks::Id = 2218;
    pub const PLANKS_DARK_NUB: crate::blocks::Id = 2219;
    pub const PLANKS_DARK_MOULDING_1: crate::blocks::Id = 2220;
    pub const PLANKS_DARK_FILLET_1: crate::blocks::Id = 2221;
    pub const PLANKS_DARK_NUB_1: crate::blocks::Id = 2222;
    pub const PLANKS_DARK_MOULDING_2: crate::blocks::Id = 2223;
    pub const PLANKS_DARK_FILLET_2: crate::blocks::Id = 2224;
    pub const PLANKS_DARK_NUB_2: crate::blocks::Id = 2225;
    pub const PLANKS_DARK_MOULDING_3: crate::blocks::Id = 2226;
    pub const PLANKS_DARK_FILLET_3: crate::blocks::Id = 2227;
    pub const PLANKS_DARK_NUB_3: crate::blocks::Id = 2228;
    pub const PLANKS_DARK_MOULDING_TOP: crate::blocks::Id = 2229;
    pub const PLANKS_DARK_FILLET_TOP: crate::blocks::Id = 2230;
    pub const PLANKS_DARK_NUB_TOP: crate::blocks::Id = 2231;
    pub const PLANKS_DARK_MOULDING_TOP_1: crate::blocks::Id = 2232;
    pub const PLANKS_DARK_FILLET_TOP_1: crate::blocks::Id = 2233;
    pub const PLANKS_DARK_NUB_TOP_1: crate::blocks::Id = 2234;
    pub const PLANKS_DARK_MOULDING_TOP_2: crate::blocks::Id = 2235;
    pub const PLANKS_DARK_FILLET_TOP_2: crate::blocks::Id = 2236;
    pub const PLANKS_DARK_NUB_TOP_2: crate::blocks::Id = 2237;
    pub const PLANKS_DARK_MOULDING_TOP_3: crate::blocks::Id = 2238;
    pub const PLANKS_DARK_FILLET_TOP_3: crate::blocks::Id = 2239;
    pub const PLANKS_DARK_NUB_TOP_3: crate::blocks::Id = 2240;
    pub const PLANKS_DARK_COLUMN: crate::blocks::Id = 2241;
    pub const MARBLE_IVORY: crate::blocks::Id = 2242;
    pub const MARBLE_VEINED: crate::blocks::Id = 2243;
    pub const MARBLE_POLISHED: crate::blocks::Id = 2244;
    pub const MARBLE_FRIEZE: crate::blocks::Id = 2245;
    pub const BRONZE: crate::blocks::Id = 2246;
    pub const MARBLE_IVORY_STAIRS: crate::blocks::Id = 2247;
    pub const MARBLE_IVORY_STAIRS_1: crate::blocks::Id = 2248;
    pub const MARBLE_IVORY_STAIRS_2: crate::blocks::Id = 2249;
    pub const MARBLE_IVORY_STAIRS_3: crate::blocks::Id = 2250;
    pub const MARBLE_IVORY_STAIRS_TOP: crate::blocks::Id = 2251;
    pub const MARBLE_IVORY_STAIRS_TOP_1: crate::blocks::Id = 2252;
    pub const MARBLE_IVORY_STAIRS_TOP_2: crate::blocks::Id = 2253;
    pub const MARBLE_IVORY_STAIRS_TOP_3: crate::blocks::Id = 2254;
    pub const MARBLE_IVORY_SLAB: crate::blocks::Id = 2255;
    pub const MARBLE_IVORY_SLAB_TOP: crate::blocks::Id = 2256;
    pub const MARBLE_IVORY_VSLAB: crate::blocks::Id = 2257;
    pub const MARBLE_IVORY_VSLAB_1: crate::blocks::Id = 2258;
    pub const MARBLE_IVORY_VSLAB_2: crate::blocks::Id = 2259;
    pub const MARBLE_IVORY_VSLAB_3: crate::blocks::Id = 2260;
    pub const MARBLE_IVORY_SILL: crate::blocks::Id = 2261;
    pub const MARBLE_IVORY_SILL_TOP: crate::blocks::Id = 2262;
    pub const MARBLE_IVORY_CLADDING: crate::blocks::Id = 2263;
    pub const MARBLE_IVORY_PILASTER: crate::blocks::Id = 2264;
    pub const MARBLE_IVORY_QUOIN: crate::blocks::Id = 2265;
    pub const MARBLE_IVORY_CLADDING_1: crate::blocks::Id = 2266;
    pub const MARBLE_IVORY_PILASTER_1: crate::blocks::Id = 2267;
    pub const MARBLE_IVORY_QUOIN_1: crate::blocks::Id = 2268;
    pub const MARBLE_IVORY_CLADDING_2: crate::blocks::Id = 2269;
    pub const MARBLE_IVORY_PILASTER_2: crate::blocks::Id = 2270;
    pub const MARBLE_IVORY_QUOIN_2: crate::blocks::Id = 2271;
    pub const MARBLE_IVORY_CLADDING_3: crate::blocks::Id = 2272;
    pub const MARBLE_IVORY_PILASTER_3: crate::blocks::Id = 2273;
    pub const MARBLE_IVORY_QUOIN_3: crate::blocks::Id = 2274;
    pub const MARBLE_IVORY_MOULDING: crate::blocks::Id = 2275;
    pub const MARBLE_IVORY_FILLET: crate::blocks::Id = 2276;
    pub const MARBLE_IVORY_NUB: crate::blocks::Id = 2277;
    pub const MARBLE_IVORY_MOULDING_1: crate::blocks::Id = 2278;
    pub const MARBLE_IVORY_FILLET_1: crate::blocks::Id = 2279;
    pub const MARBLE_IVORY_NUB_1: crate::blocks::Id = 2280;
    pub const MARBLE_IVORY_MOULDING_2: crate::blocks::Id = 2281;
    pub const MARBLE_IVORY_FILLET_2: crate::blocks::Id = 2282;
    pub const MARBLE_IVORY_NUB_2: crate::blocks::Id = 2283;
    pub const MARBLE_IVORY_MOULDING_3: crate::blocks::Id = 2284;
    pub const MARBLE_IVORY_FILLET_3: crate::blocks::Id = 2285;
    pub const MARBLE_IVORY_NUB_3: crate::blocks::Id = 2286;
    pub const MARBLE_IVORY_MOULDING_TOP: crate::blocks::Id = 2287;
    pub const MARBLE_IVORY_FILLET_TOP: crate::blocks::Id = 2288;
    pub const MARBLE_IVORY_NUB_TOP: crate::blocks::Id = 2289;
    pub const MARBLE_IVORY_MOULDING_TOP_1: crate::blocks::Id = 2290;
    pub const MARBLE_IVORY_FILLET_TOP_1: crate::blocks::Id = 2291;
    pub const MARBLE_IVORY_NUB_TOP_1: crate::blocks::Id = 2292;
    pub const MARBLE_IVORY_MOULDING_TOP_2: crate::blocks::Id = 2293;
    pub const MARBLE_IVORY_FILLET_TOP_2: crate::blocks::Id = 2294;
    pub const MARBLE_IVORY_NUB_TOP_2: crate::blocks::Id = 2295;
    pub const MARBLE_IVORY_MOULDING_TOP_3: crate::blocks::Id = 2296;
    pub const MARBLE_IVORY_FILLET_TOP_3: crate::blocks::Id = 2297;
    pub const MARBLE_IVORY_NUB_TOP_3: crate::blocks::Id = 2298;
    pub const MARBLE_IVORY_COLUMN: crate::blocks::Id = 2299;
    pub const MARBLE_VEINED_STAIRS: crate::blocks::Id = 2300;
    pub const MARBLE_VEINED_STAIRS_1: crate::blocks::Id = 2301;
    pub const MARBLE_VEINED_STAIRS_2: crate::blocks::Id = 2302;
    pub const MARBLE_VEINED_STAIRS_3: crate::blocks::Id = 2303;
    pub const MARBLE_VEINED_STAIRS_TOP: crate::blocks::Id = 2304;
    pub const MARBLE_VEINED_STAIRS_TOP_1: crate::blocks::Id = 2305;
    pub const MARBLE_VEINED_STAIRS_TOP_2: crate::blocks::Id = 2306;
    pub const MARBLE_VEINED_STAIRS_TOP_3: crate::blocks::Id = 2307;
    pub const MARBLE_VEINED_SLAB: crate::blocks::Id = 2308;
    pub const MARBLE_VEINED_SLAB_TOP: crate::blocks::Id = 2309;
    pub const MARBLE_VEINED_VSLAB: crate::blocks::Id = 2310;
    pub const MARBLE_VEINED_VSLAB_1: crate::blocks::Id = 2311;
    pub const MARBLE_VEINED_VSLAB_2: crate::blocks::Id = 2312;
    pub const MARBLE_VEINED_VSLAB_3: crate::blocks::Id = 2313;
    pub const MARBLE_VEINED_SILL: crate::blocks::Id = 2314;
    pub const MARBLE_VEINED_SILL_TOP: crate::blocks::Id = 2315;
    pub const MARBLE_VEINED_CLADDING: crate::blocks::Id = 2316;
    pub const MARBLE_VEINED_PILASTER: crate::blocks::Id = 2317;
    pub const MARBLE_VEINED_QUOIN: crate::blocks::Id = 2318;
    pub const MARBLE_VEINED_CLADDING_1: crate::blocks::Id = 2319;
    pub const MARBLE_VEINED_PILASTER_1: crate::blocks::Id = 2320;
    pub const MARBLE_VEINED_QUOIN_1: crate::blocks::Id = 2321;
    pub const MARBLE_VEINED_CLADDING_2: crate::blocks::Id = 2322;
    pub const MARBLE_VEINED_PILASTER_2: crate::blocks::Id = 2323;
    pub const MARBLE_VEINED_QUOIN_2: crate::blocks::Id = 2324;
    pub const MARBLE_VEINED_CLADDING_3: crate::blocks::Id = 2325;
    pub const MARBLE_VEINED_PILASTER_3: crate::blocks::Id = 2326;
    pub const MARBLE_VEINED_QUOIN_3: crate::blocks::Id = 2327;
    pub const MARBLE_VEINED_MOULDING: crate::blocks::Id = 2328;
    pub const MARBLE_VEINED_FILLET: crate::blocks::Id = 2329;
    pub const MARBLE_VEINED_NUB: crate::blocks::Id = 2330;
    pub const MARBLE_VEINED_MOULDING_1: crate::blocks::Id = 2331;
    pub const MARBLE_VEINED_FILLET_1: crate::blocks::Id = 2332;
    pub const MARBLE_VEINED_NUB_1: crate::blocks::Id = 2333;
    pub const MARBLE_VEINED_MOULDING_2: crate::blocks::Id = 2334;
    pub const MARBLE_VEINED_FILLET_2: crate::blocks::Id = 2335;
    pub const MARBLE_VEINED_NUB_2: crate::blocks::Id = 2336;
    pub const MARBLE_VEINED_MOULDING_3: crate::blocks::Id = 2337;
    pub const MARBLE_VEINED_FILLET_3: crate::blocks::Id = 2338;
    pub const MARBLE_VEINED_NUB_3: crate::blocks::Id = 2339;
    pub const MARBLE_VEINED_MOULDING_TOP: crate::blocks::Id = 2340;
    pub const MARBLE_VEINED_FILLET_TOP: crate::blocks::Id = 2341;
    pub const MARBLE_VEINED_NUB_TOP: crate::blocks::Id = 2342;
    pub const MARBLE_VEINED_MOULDING_TOP_1: crate::blocks::Id = 2343;
    pub const MARBLE_VEINED_FILLET_TOP_1: crate::blocks::Id = 2344;
    pub const MARBLE_VEINED_NUB_TOP_1: crate::blocks::Id = 2345;
    pub const MARBLE_VEINED_MOULDING_TOP_2: crate::blocks::Id = 2346;
    pub const MARBLE_VEINED_FILLET_TOP_2: crate::blocks::Id = 2347;
    pub const MARBLE_VEINED_NUB_TOP_2: crate::blocks::Id = 2348;
    pub const MARBLE_VEINED_MOULDING_TOP_3: crate::blocks::Id = 2349;
    pub const MARBLE_VEINED_FILLET_TOP_3: crate::blocks::Id = 2350;
    pub const MARBLE_VEINED_NUB_TOP_3: crate::blocks::Id = 2351;
    pub const MARBLE_VEINED_COLUMN: crate::blocks::Id = 2352;
    pub const MARBLE_POLISHED_STAIRS: crate::blocks::Id = 2353;
    pub const MARBLE_POLISHED_STAIRS_1: crate::blocks::Id = 2354;
    pub const MARBLE_POLISHED_STAIRS_2: crate::blocks::Id = 2355;
    pub const MARBLE_POLISHED_STAIRS_3: crate::blocks::Id = 2356;
    pub const MARBLE_POLISHED_STAIRS_TOP: crate::blocks::Id = 2357;
    pub const MARBLE_POLISHED_STAIRS_TOP_1: crate::blocks::Id = 2358;
    pub const MARBLE_POLISHED_STAIRS_TOP_2: crate::blocks::Id = 2359;
    pub const MARBLE_POLISHED_STAIRS_TOP_3: crate::blocks::Id = 2360;
    pub const MARBLE_POLISHED_SLAB: crate::blocks::Id = 2361;
    pub const MARBLE_POLISHED_SLAB_TOP: crate::blocks::Id = 2362;
    pub const MARBLE_POLISHED_VSLAB: crate::blocks::Id = 2363;
    pub const MARBLE_POLISHED_VSLAB_1: crate::blocks::Id = 2364;
    pub const MARBLE_POLISHED_VSLAB_2: crate::blocks::Id = 2365;
    pub const MARBLE_POLISHED_VSLAB_3: crate::blocks::Id = 2366;
    pub const MARBLE_POLISHED_SILL: crate::blocks::Id = 2367;
    pub const MARBLE_POLISHED_SILL_TOP: crate::blocks::Id = 2368;
    pub const MARBLE_POLISHED_CLADDING: crate::blocks::Id = 2369;
    pub const MARBLE_POLISHED_PILASTER: crate::blocks::Id = 2370;
    pub const MARBLE_POLISHED_QUOIN: crate::blocks::Id = 2371;
    pub const MARBLE_POLISHED_CLADDING_1: crate::blocks::Id = 2372;
    pub const MARBLE_POLISHED_PILASTER_1: crate::blocks::Id = 2373;
    pub const MARBLE_POLISHED_QUOIN_1: crate::blocks::Id = 2374;
    pub const MARBLE_POLISHED_CLADDING_2: crate::blocks::Id = 2375;
    pub const MARBLE_POLISHED_PILASTER_2: crate::blocks::Id = 2376;
    pub const MARBLE_POLISHED_QUOIN_2: crate::blocks::Id = 2377;
    pub const MARBLE_POLISHED_CLADDING_3: crate::blocks::Id = 2378;
    pub const MARBLE_POLISHED_PILASTER_3: crate::blocks::Id = 2379;
    pub const MARBLE_POLISHED_QUOIN_3: crate::blocks::Id = 2380;
    pub const MARBLE_POLISHED_MOULDING: crate::blocks::Id = 2381;
    pub const MARBLE_POLISHED_FILLET: crate::blocks::Id = 2382;
    pub const MARBLE_POLISHED_NUB: crate::blocks::Id = 2383;
    pub const MARBLE_POLISHED_MOULDING_1: crate::blocks::Id = 2384;
    pub const MARBLE_POLISHED_FILLET_1: crate::blocks::Id = 2385;
    pub const MARBLE_POLISHED_NUB_1: crate::blocks::Id = 2386;
    pub const MARBLE_POLISHED_MOULDING_2: crate::blocks::Id = 2387;
    pub const MARBLE_POLISHED_FILLET_2: crate::blocks::Id = 2388;
    pub const MARBLE_POLISHED_NUB_2: crate::blocks::Id = 2389;
    pub const MARBLE_POLISHED_MOULDING_3: crate::blocks::Id = 2390;
    pub const MARBLE_POLISHED_FILLET_3: crate::blocks::Id = 2391;
    pub const MARBLE_POLISHED_NUB_3: crate::blocks::Id = 2392;
    pub const MARBLE_POLISHED_MOULDING_TOP: crate::blocks::Id = 2393;
    pub const MARBLE_POLISHED_FILLET_TOP: crate::blocks::Id = 2394;
    pub const MARBLE_POLISHED_NUB_TOP: crate::blocks::Id = 2395;
    pub const MARBLE_POLISHED_MOULDING_TOP_1: crate::blocks::Id = 2396;
    pub const MARBLE_POLISHED_FILLET_TOP_1: crate::blocks::Id = 2397;
    pub const MARBLE_POLISHED_NUB_TOP_1: crate::blocks::Id = 2398;
    pub const MARBLE_POLISHED_MOULDING_TOP_2: crate::blocks::Id = 2399;
    pub const MARBLE_POLISHED_FILLET_TOP_2: crate::blocks::Id = 2400;
    pub const MARBLE_POLISHED_NUB_TOP_2: crate::blocks::Id = 2401;
    pub const MARBLE_POLISHED_MOULDING_TOP_3: crate::blocks::Id = 2402;
    pub const MARBLE_POLISHED_FILLET_TOP_3: crate::blocks::Id = 2403;
    pub const MARBLE_POLISHED_NUB_TOP_3: crate::blocks::Id = 2404;
    pub const MARBLE_POLISHED_COLUMN: crate::blocks::Id = 2405;
    pub const BRONZE_STAIRS: crate::blocks::Id = 2406;
    pub const BRONZE_STAIRS_1: crate::blocks::Id = 2407;
    pub const BRONZE_STAIRS_2: crate::blocks::Id = 2408;
    pub const BRONZE_STAIRS_3: crate::blocks::Id = 2409;
    pub const BRONZE_STAIRS_TOP: crate::blocks::Id = 2410;
    pub const BRONZE_STAIRS_TOP_1: crate::blocks::Id = 2411;
    pub const BRONZE_STAIRS_TOP_2: crate::blocks::Id = 2412;
    pub const BRONZE_STAIRS_TOP_3: crate::blocks::Id = 2413;
    pub const BRONZE_SLAB: crate::blocks::Id = 2414;
    pub const BRONZE_SLAB_TOP: crate::blocks::Id = 2415;
    pub const BRONZE_VSLAB: crate::blocks::Id = 2416;
    pub const BRONZE_VSLAB_1: crate::blocks::Id = 2417;
    pub const BRONZE_VSLAB_2: crate::blocks::Id = 2418;
    pub const BRONZE_VSLAB_3: crate::blocks::Id = 2419;
    pub const BRONZE_SILL: crate::blocks::Id = 2420;
    pub const BRONZE_SILL_TOP: crate::blocks::Id = 2421;
    pub const BRONZE_CLADDING: crate::blocks::Id = 2422;
    pub const BRONZE_PILASTER: crate::blocks::Id = 2423;
    pub const BRONZE_QUOIN: crate::blocks::Id = 2424;
    pub const BRONZE_CLADDING_1: crate::blocks::Id = 2425;
    pub const BRONZE_PILASTER_1: crate::blocks::Id = 2426;
    pub const BRONZE_QUOIN_1: crate::blocks::Id = 2427;
    pub const BRONZE_CLADDING_2: crate::blocks::Id = 2428;
    pub const BRONZE_PILASTER_2: crate::blocks::Id = 2429;
    pub const BRONZE_QUOIN_2: crate::blocks::Id = 2430;
    pub const BRONZE_CLADDING_3: crate::blocks::Id = 2431;
    pub const BRONZE_PILASTER_3: crate::blocks::Id = 2432;
    pub const BRONZE_QUOIN_3: crate::blocks::Id = 2433;
    pub const BRONZE_MOULDING: crate::blocks::Id = 2434;
    pub const BRONZE_FILLET: crate::blocks::Id = 2435;
    pub const BRONZE_NUB: crate::blocks::Id = 2436;
    pub const BRONZE_MOULDING_1: crate::blocks::Id = 2437;
    pub const BRONZE_FILLET_1: crate::blocks::Id = 2438;
    pub const BRONZE_NUB_1: crate::blocks::Id = 2439;
    pub const BRONZE_MOULDING_2: crate::blocks::Id = 2440;
    pub const BRONZE_FILLET_2: crate::blocks::Id = 2441;
    pub const BRONZE_NUB_2: crate::blocks::Id = 2442;
    pub const BRONZE_MOULDING_3: crate::blocks::Id = 2443;
    pub const BRONZE_FILLET_3: crate::blocks::Id = 2444;
    pub const BRONZE_NUB_3: crate::blocks::Id = 2445;
    pub const BRONZE_MOULDING_TOP: crate::blocks::Id = 2446;
    pub const BRONZE_FILLET_TOP: crate::blocks::Id = 2447;
    pub const BRONZE_NUB_TOP: crate::blocks::Id = 2448;
    pub const BRONZE_MOULDING_TOP_1: crate::blocks::Id = 2449;
    pub const BRONZE_FILLET_TOP_1: crate::blocks::Id = 2450;
    pub const BRONZE_NUB_TOP_1: crate::blocks::Id = 2451;
    pub const BRONZE_MOULDING_TOP_2: crate::blocks::Id = 2452;
    pub const BRONZE_FILLET_TOP_2: crate::blocks::Id = 2453;
    pub const BRONZE_NUB_TOP_2: crate::blocks::Id = 2454;
    pub const BRONZE_MOULDING_TOP_3: crate::blocks::Id = 2455;
    pub const BRONZE_FILLET_TOP_3: crate::blocks::Id = 2456;
    pub const BRONZE_NUB_TOP_3: crate::blocks::Id = 2457;
    pub const BRONZE_COLUMN: crate::blocks::Id = 2458;
    pub const AETHER_GOLD_SILL: crate::blocks::Id = 2459;
    pub const AETHER_GOLD_SILL_TOP: crate::blocks::Id = 2460;
    pub const AETHER_GOLD_CLADDING: crate::blocks::Id = 2461;
    pub const AETHER_GOLD_PILASTER: crate::blocks::Id = 2462;
    pub const AETHER_GOLD_QUOIN: crate::blocks::Id = 2463;
    pub const AETHER_GOLD_CLADDING_1: crate::blocks::Id = 2464;
    pub const AETHER_GOLD_PILASTER_1: crate::blocks::Id = 2465;
    pub const AETHER_GOLD_QUOIN_1: crate::blocks::Id = 2466;
    pub const AETHER_GOLD_CLADDING_2: crate::blocks::Id = 2467;
    pub const AETHER_GOLD_PILASTER_2: crate::blocks::Id = 2468;
    pub const AETHER_GOLD_QUOIN_2: crate::blocks::Id = 2469;
    pub const AETHER_GOLD_CLADDING_3: crate::blocks::Id = 2470;
    pub const AETHER_GOLD_PILASTER_3: crate::blocks::Id = 2471;
    pub const AETHER_GOLD_QUOIN_3: crate::blocks::Id = 2472;
    pub const AETHER_GOLD_MOULDING: crate::blocks::Id = 2473;
    pub const AETHER_GOLD_FILLET: crate::blocks::Id = 2474;
    pub const AETHER_GOLD_NUB: crate::blocks::Id = 2475;
    pub const AETHER_GOLD_MOULDING_1: crate::blocks::Id = 2476;
    pub const AETHER_GOLD_FILLET_1: crate::blocks::Id = 2477;
    pub const AETHER_GOLD_NUB_1: crate::blocks::Id = 2478;
    pub const AETHER_GOLD_MOULDING_2: crate::blocks::Id = 2479;
    pub const AETHER_GOLD_FILLET_2: crate::blocks::Id = 2480;
    pub const AETHER_GOLD_NUB_2: crate::blocks::Id = 2481;
    pub const AETHER_GOLD_MOULDING_3: crate::blocks::Id = 2482;
    pub const AETHER_GOLD_FILLET_3: crate::blocks::Id = 2483;
    pub const AETHER_GOLD_NUB_3: crate::blocks::Id = 2484;
    pub const AETHER_GOLD_MOULDING_TOP: crate::blocks::Id = 2485;
    pub const AETHER_GOLD_FILLET_TOP: crate::blocks::Id = 2486;
    pub const AETHER_GOLD_NUB_TOP: crate::blocks::Id = 2487;
    pub const AETHER_GOLD_MOULDING_TOP_1: crate::blocks::Id = 2488;
    pub const AETHER_GOLD_FILLET_TOP_1: crate::blocks::Id = 2489;
    pub const AETHER_GOLD_NUB_TOP_1: crate::blocks::Id = 2490;
    pub const AETHER_GOLD_MOULDING_TOP_2: crate::blocks::Id = 2491;
    pub const AETHER_GOLD_FILLET_TOP_2: crate::blocks::Id = 2492;
    pub const AETHER_GOLD_NUB_TOP_2: crate::blocks::Id = 2493;
    pub const AETHER_GOLD_MOULDING_TOP_3: crate::blocks::Id = 2494;
    pub const AETHER_GOLD_FILLET_TOP_3: crate::blocks::Id = 2495;
    pub const AETHER_GOLD_NUB_TOP_3: crate::blocks::Id = 2496;
    pub const AETHER_GOLD_COLUMN: crate::blocks::Id = 2497;
    pub const WINDOW_LIT: crate::blocks::Id = 2498;
    pub const WINDOW_LIT_X: crate::blocks::Id = 2499;
    pub const GOLD_PATINA: crate::blocks::Id = 2500;
    pub const GOLD_PATINA_STAIRS: crate::blocks::Id = 2501;
    pub const GOLD_PATINA_STAIRS_1: crate::blocks::Id = 2502;
    pub const GOLD_PATINA_STAIRS_2: crate::blocks::Id = 2503;
    pub const GOLD_PATINA_STAIRS_3: crate::blocks::Id = 2504;
    pub const GOLD_PATINA_STAIRS_TOP: crate::blocks::Id = 2505;
    pub const GOLD_PATINA_STAIRS_TOP_1: crate::blocks::Id = 2506;
    pub const GOLD_PATINA_STAIRS_TOP_2: crate::blocks::Id = 2507;
    pub const GOLD_PATINA_STAIRS_TOP_3: crate::blocks::Id = 2508;
    pub const GOLD_PATINA_SLAB: crate::blocks::Id = 2509;
    pub const GOLD_PATINA_SLAB_TOP: crate::blocks::Id = 2510;
    pub const GOLD_PATINA_VSLAB: crate::blocks::Id = 2511;
    pub const GOLD_PATINA_VSLAB_1: crate::blocks::Id = 2512;
    pub const GOLD_PATINA_VSLAB_2: crate::blocks::Id = 2513;
    pub const GOLD_PATINA_VSLAB_3: crate::blocks::Id = 2514;
    pub const GOLD_PATINA_SILL: crate::blocks::Id = 2515;
    pub const GOLD_PATINA_SILL_TOP: crate::blocks::Id = 2516;
    pub const GOLD_PATINA_CLADDING: crate::blocks::Id = 2517;
    pub const GOLD_PATINA_PILASTER: crate::blocks::Id = 2518;
    pub const GOLD_PATINA_QUOIN: crate::blocks::Id = 2519;
    pub const GOLD_PATINA_CLADDING_1: crate::blocks::Id = 2520;
    pub const GOLD_PATINA_PILASTER_1: crate::blocks::Id = 2521;
    pub const GOLD_PATINA_QUOIN_1: crate::blocks::Id = 2522;
    pub const GOLD_PATINA_CLADDING_2: crate::blocks::Id = 2523;
    pub const GOLD_PATINA_PILASTER_2: crate::blocks::Id = 2524;
    pub const GOLD_PATINA_QUOIN_2: crate::blocks::Id = 2525;
    pub const GOLD_PATINA_CLADDING_3: crate::blocks::Id = 2526;
    pub const GOLD_PATINA_PILASTER_3: crate::blocks::Id = 2527;
    pub const GOLD_PATINA_QUOIN_3: crate::blocks::Id = 2528;
    pub const GOLD_PATINA_MOULDING: crate::blocks::Id = 2529;
    pub const GOLD_PATINA_FILLET: crate::blocks::Id = 2530;
    pub const GOLD_PATINA_NUB: crate::blocks::Id = 2531;
    pub const GOLD_PATINA_MOULDING_1: crate::blocks::Id = 2532;
    pub const GOLD_PATINA_FILLET_1: crate::blocks::Id = 2533;
    pub const GOLD_PATINA_NUB_1: crate::blocks::Id = 2534;
    pub const GOLD_PATINA_MOULDING_2: crate::blocks::Id = 2535;
    pub const GOLD_PATINA_FILLET_2: crate::blocks::Id = 2536;
    pub const GOLD_PATINA_NUB_2: crate::blocks::Id = 2537;
    pub const GOLD_PATINA_MOULDING_3: crate::blocks::Id = 2538;
    pub const GOLD_PATINA_FILLET_3: crate::blocks::Id = 2539;
    pub const GOLD_PATINA_NUB_3: crate::blocks::Id = 2540;
    pub const GOLD_PATINA_MOULDING_TOP: crate::blocks::Id = 2541;
    pub const GOLD_PATINA_FILLET_TOP: crate::blocks::Id = 2542;
    pub const GOLD_PATINA_NUB_TOP: crate::blocks::Id = 2543;
    pub const GOLD_PATINA_MOULDING_TOP_1: crate::blocks::Id = 2544;
    pub const GOLD_PATINA_FILLET_TOP_1: crate::blocks::Id = 2545;
    pub const GOLD_PATINA_NUB_TOP_1: crate::blocks::Id = 2546;
    pub const GOLD_PATINA_MOULDING_TOP_2: crate::blocks::Id = 2547;
    pub const GOLD_PATINA_FILLET_TOP_2: crate::blocks::Id = 2548;
    pub const GOLD_PATINA_NUB_TOP_2: crate::blocks::Id = 2549;
    pub const GOLD_PATINA_MOULDING_TOP_3: crate::blocks::Id = 2550;
    pub const GOLD_PATINA_FILLET_TOP_3: crate::blocks::Id = 2551;
    pub const GOLD_PATINA_NUB_TOP_3: crate::blocks::Id = 2552;
    pub const GOLD_PATINA_COLUMN: crate::blocks::Id = 2553;
    pub const MARBLE_SLOPE: crate::blocks::Id = 2554;
    pub const MARBLE_SLOPE_1: crate::blocks::Id = 2555;
    pub const MARBLE_SLOPE_2: crate::blocks::Id = 2556;
    pub const MARBLE_SLOPE_3: crate::blocks::Id = 2557;
    pub const MARBLE_SLOPE_TOP: crate::blocks::Id = 2558;
    pub const MARBLE_SLOPE_TOP_1: crate::blocks::Id = 2559;
    pub const MARBLE_SLOPE_TOP_2: crate::blocks::Id = 2560;
    pub const MARBLE_SLOPE_TOP_3: crate::blocks::Id = 2561;
    pub const MARBLE_CORNER: crate::blocks::Id = 2562;
    pub const MARBLE_CORNER_1: crate::blocks::Id = 2563;
    pub const MARBLE_CORNER_2: crate::blocks::Id = 2564;
    pub const MARBLE_CORNER_3: crate::blocks::Id = 2565;
    pub const MARBLE_CORNER_TOP: crate::blocks::Id = 2566;
    pub const MARBLE_CORNER_TOP_1: crate::blocks::Id = 2567;
    pub const MARBLE_CORNER_TOP_2: crate::blocks::Id = 2568;
    pub const MARBLE_CORNER_TOP_3: crate::blocks::Id = 2569;
    pub const MARBLE_VALLEY: crate::blocks::Id = 2570;
    pub const MARBLE_VALLEY_1: crate::blocks::Id = 2571;
    pub const MARBLE_VALLEY_2: crate::blocks::Id = 2572;
    pub const MARBLE_VALLEY_3: crate::blocks::Id = 2573;
    pub const MARBLE_VALLEY_TOP: crate::blocks::Id = 2574;
    pub const MARBLE_VALLEY_TOP_1: crate::blocks::Id = 2575;
    pub const MARBLE_VALLEY_TOP_2: crate::blocks::Id = 2576;
    pub const MARBLE_VALLEY_TOP_3: crate::blocks::Id = 2577;
    pub const MARBLE_RIDGE: crate::blocks::Id = 2578;
    pub const MARBLE_RIDGE_1: crate::blocks::Id = 2579;
    pub const MARBLE_RIDGE_TOP: crate::blocks::Id = 2580;
    pub const MARBLE_RIDGE_TOP_1: crate::blocks::Id = 2581;
    pub const MARBLE_PEAK: crate::blocks::Id = 2582;
    pub const MARBLE_PEAK_TOP: crate::blocks::Id = 2583;
    pub const MARBLE_IVORY_SLOPE: crate::blocks::Id = 2584;
    pub const MARBLE_IVORY_SLOPE_1: crate::blocks::Id = 2585;
    pub const MARBLE_IVORY_SLOPE_2: crate::blocks::Id = 2586;
    pub const MARBLE_IVORY_SLOPE_3: crate::blocks::Id = 2587;
    pub const MARBLE_IVORY_SLOPE_TOP: crate::blocks::Id = 2588;
    pub const MARBLE_IVORY_SLOPE_TOP_1: crate::blocks::Id = 2589;
    pub const MARBLE_IVORY_SLOPE_TOP_2: crate::blocks::Id = 2590;
    pub const MARBLE_IVORY_SLOPE_TOP_3: crate::blocks::Id = 2591;
    pub const MARBLE_IVORY_CORNER: crate::blocks::Id = 2592;
    pub const MARBLE_IVORY_CORNER_1: crate::blocks::Id = 2593;
    pub const MARBLE_IVORY_CORNER_2: crate::blocks::Id = 2594;
    pub const MARBLE_IVORY_CORNER_3: crate::blocks::Id = 2595;
    pub const MARBLE_IVORY_CORNER_TOP: crate::blocks::Id = 2596;
    pub const MARBLE_IVORY_CORNER_TOP_1: crate::blocks::Id = 2597;
    pub const MARBLE_IVORY_CORNER_TOP_2: crate::blocks::Id = 2598;
    pub const MARBLE_IVORY_CORNER_TOP_3: crate::blocks::Id = 2599;
    pub const MARBLE_IVORY_VALLEY: crate::blocks::Id = 2600;
    pub const MARBLE_IVORY_VALLEY_1: crate::blocks::Id = 2601;
    pub const MARBLE_IVORY_VALLEY_2: crate::blocks::Id = 2602;
    pub const MARBLE_IVORY_VALLEY_3: crate::blocks::Id = 2603;
    pub const MARBLE_IVORY_VALLEY_TOP: crate::blocks::Id = 2604;
    pub const MARBLE_IVORY_VALLEY_TOP_1: crate::blocks::Id = 2605;
    pub const MARBLE_IVORY_VALLEY_TOP_2: crate::blocks::Id = 2606;
    pub const MARBLE_IVORY_VALLEY_TOP_3: crate::blocks::Id = 2607;
    pub const MARBLE_IVORY_RIDGE: crate::blocks::Id = 2608;
    pub const MARBLE_IVORY_RIDGE_1: crate::blocks::Id = 2609;
    pub const MARBLE_IVORY_RIDGE_TOP: crate::blocks::Id = 2610;
    pub const MARBLE_IVORY_RIDGE_TOP_1: crate::blocks::Id = 2611;
    pub const MARBLE_IVORY_PEAK: crate::blocks::Id = 2612;
    pub const MARBLE_IVORY_PEAK_TOP: crate::blocks::Id = 2613;
    pub const LIMESTONE_SLOPE: crate::blocks::Id = 2614;
    pub const LIMESTONE_SLOPE_1: crate::blocks::Id = 2615;
    pub const LIMESTONE_SLOPE_2: crate::blocks::Id = 2616;
    pub const LIMESTONE_SLOPE_3: crate::blocks::Id = 2617;
    pub const LIMESTONE_SLOPE_TOP: crate::blocks::Id = 2618;
    pub const LIMESTONE_SLOPE_TOP_1: crate::blocks::Id = 2619;
    pub const LIMESTONE_SLOPE_TOP_2: crate::blocks::Id = 2620;
    pub const LIMESTONE_SLOPE_TOP_3: crate::blocks::Id = 2621;
    pub const LIMESTONE_CORNER: crate::blocks::Id = 2622;
    pub const LIMESTONE_CORNER_1: crate::blocks::Id = 2623;
    pub const LIMESTONE_CORNER_2: crate::blocks::Id = 2624;
    pub const LIMESTONE_CORNER_3: crate::blocks::Id = 2625;
    pub const LIMESTONE_CORNER_TOP: crate::blocks::Id = 2626;
    pub const LIMESTONE_CORNER_TOP_1: crate::blocks::Id = 2627;
    pub const LIMESTONE_CORNER_TOP_2: crate::blocks::Id = 2628;
    pub const LIMESTONE_CORNER_TOP_3: crate::blocks::Id = 2629;
    pub const LIMESTONE_VALLEY: crate::blocks::Id = 2630;
    pub const LIMESTONE_VALLEY_1: crate::blocks::Id = 2631;
    pub const LIMESTONE_VALLEY_2: crate::blocks::Id = 2632;
    pub const LIMESTONE_VALLEY_3: crate::blocks::Id = 2633;
    pub const LIMESTONE_VALLEY_TOP: crate::blocks::Id = 2634;
    pub const LIMESTONE_VALLEY_TOP_1: crate::blocks::Id = 2635;
    pub const LIMESTONE_VALLEY_TOP_2: crate::blocks::Id = 2636;
    pub const LIMESTONE_VALLEY_TOP_3: crate::blocks::Id = 2637;
    pub const LIMESTONE_RIDGE: crate::blocks::Id = 2638;
    pub const LIMESTONE_RIDGE_1: crate::blocks::Id = 2639;
    pub const LIMESTONE_RIDGE_TOP: crate::blocks::Id = 2640;
    pub const LIMESTONE_RIDGE_TOP_1: crate::blocks::Id = 2641;
    pub const LIMESTONE_PEAK: crate::blocks::Id = 2642;
    pub const LIMESTONE_PEAK_TOP: crate::blocks::Id = 2643;
    pub const DOME_GLASS: crate::blocks::Id = 2644;
    pub const GOLD_PATINA_SLOPE: crate::blocks::Id = 2645;
    pub const GOLD_PATINA_SLOPE_1: crate::blocks::Id = 2646;
    pub const GOLD_PATINA_SLOPE_2: crate::blocks::Id = 2647;
    pub const GOLD_PATINA_SLOPE_3: crate::blocks::Id = 2648;
    pub const GOLD_PATINA_SLOPE_TOP: crate::blocks::Id = 2649;
    pub const GOLD_PATINA_SLOPE_TOP_1: crate::blocks::Id = 2650;
    pub const GOLD_PATINA_SLOPE_TOP_2: crate::blocks::Id = 2651;
    pub const GOLD_PATINA_SLOPE_TOP_3: crate::blocks::Id = 2652;
    pub const GOLD_PATINA_CORNER: crate::blocks::Id = 2653;
    pub const GOLD_PATINA_CORNER_1: crate::blocks::Id = 2654;
    pub const GOLD_PATINA_CORNER_2: crate::blocks::Id = 2655;
    pub const GOLD_PATINA_CORNER_3: crate::blocks::Id = 2656;
    pub const GOLD_PATINA_CORNER_TOP: crate::blocks::Id = 2657;
    pub const GOLD_PATINA_CORNER_TOP_1: crate::blocks::Id = 2658;
    pub const GOLD_PATINA_CORNER_TOP_2: crate::blocks::Id = 2659;
    pub const GOLD_PATINA_CORNER_TOP_3: crate::blocks::Id = 2660;
    pub const GOLD_PATINA_VALLEY: crate::blocks::Id = 2661;
    pub const GOLD_PATINA_VALLEY_1: crate::blocks::Id = 2662;
    pub const GOLD_PATINA_VALLEY_2: crate::blocks::Id = 2663;
    pub const GOLD_PATINA_VALLEY_3: crate::blocks::Id = 2664;
    pub const GOLD_PATINA_VALLEY_TOP: crate::blocks::Id = 2665;
    pub const GOLD_PATINA_VALLEY_TOP_1: crate::blocks::Id = 2666;
    pub const GOLD_PATINA_VALLEY_TOP_2: crate::blocks::Id = 2667;
    pub const GOLD_PATINA_VALLEY_TOP_3: crate::blocks::Id = 2668;
    pub const GOLD_PATINA_RIDGE: crate::blocks::Id = 2669;
    pub const GOLD_PATINA_RIDGE_1: crate::blocks::Id = 2670;
    pub const GOLD_PATINA_RIDGE_TOP: crate::blocks::Id = 2671;
    pub const GOLD_PATINA_RIDGE_TOP_1: crate::blocks::Id = 2672;
    pub const GOLD_PATINA_PEAK: crate::blocks::Id = 2673;
    pub const GOLD_PATINA_PEAK_TOP: crate::blocks::Id = 2674;
    pub const STONE_BRICKS_SLOPE: crate::blocks::Id = 2675;
    pub const STONE_BRICKS_SLOPE_1: crate::blocks::Id = 2676;
    pub const STONE_BRICKS_SLOPE_2: crate::blocks::Id = 2677;
    pub const STONE_BRICKS_SLOPE_3: crate::blocks::Id = 2678;
    pub const STONE_BRICKS_SLOPE_TOP: crate::blocks::Id = 2679;
    pub const STONE_BRICKS_SLOPE_TOP_1: crate::blocks::Id = 2680;
    pub const STONE_BRICKS_SLOPE_TOP_2: crate::blocks::Id = 2681;
    pub const STONE_BRICKS_SLOPE_TOP_3: crate::blocks::Id = 2682;
    pub const STONE_BRICKS_CORNER: crate::blocks::Id = 2683;
    pub const STONE_BRICKS_CORNER_1: crate::blocks::Id = 2684;
    pub const STONE_BRICKS_CORNER_2: crate::blocks::Id = 2685;
    pub const STONE_BRICKS_CORNER_3: crate::blocks::Id = 2686;
    pub const STONE_BRICKS_CORNER_TOP: crate::blocks::Id = 2687;
    pub const STONE_BRICKS_CORNER_TOP_1: crate::blocks::Id = 2688;
    pub const STONE_BRICKS_CORNER_TOP_2: crate::blocks::Id = 2689;
    pub const STONE_BRICKS_CORNER_TOP_3: crate::blocks::Id = 2690;
    pub const STONE_BRICKS_VALLEY: crate::blocks::Id = 2691;
    pub const STONE_BRICKS_VALLEY_1: crate::blocks::Id = 2692;
    pub const STONE_BRICKS_VALLEY_2: crate::blocks::Id = 2693;
    pub const STONE_BRICKS_VALLEY_3: crate::blocks::Id = 2694;
    pub const STONE_BRICKS_VALLEY_TOP: crate::blocks::Id = 2695;
    pub const STONE_BRICKS_VALLEY_TOP_1: crate::blocks::Id = 2696;
    pub const STONE_BRICKS_VALLEY_TOP_2: crate::blocks::Id = 2697;
    pub const STONE_BRICKS_VALLEY_TOP_3: crate::blocks::Id = 2698;
    pub const STONE_BRICKS_RIDGE: crate::blocks::Id = 2699;
    pub const STONE_BRICKS_RIDGE_1: crate::blocks::Id = 2700;
    pub const STONE_BRICKS_RIDGE_TOP: crate::blocks::Id = 2701;
    pub const STONE_BRICKS_RIDGE_TOP_1: crate::blocks::Id = 2702;
    pub const STONE_BRICKS_PEAK: crate::blocks::Id = 2703;
    pub const STONE_BRICKS_PEAK_TOP: crate::blocks::Id = 2704;
    pub const VERRIERE: crate::blocks::Id = 2705;
    pub const VERRIERE_PENTE_0: crate::blocks::Id = 2706;
    pub const VERRIERE_PENTE_1: crate::blocks::Id = 2707;
    pub const VERRIERE_PENTE_2: crate::blocks::Id = 2708;
    pub const VERRIERE_PENTE_3: crate::blocks::Id = 2709;
    pub const AETHER_VEIN: crate::blocks::Id = 2710;
    pub const OCHRE_SANDSTONE: crate::blocks::Id = 2711;
    pub const OCHRE_SANDSTONE_STAIRS: crate::blocks::Id = 2712;
    pub const OCHRE_SANDSTONE_STAIRS_1: crate::blocks::Id = 2713;
    pub const OCHRE_SANDSTONE_STAIRS_2: crate::blocks::Id = 2714;
    pub const OCHRE_SANDSTONE_STAIRS_3: crate::blocks::Id = 2715;
    pub const OCHRE_SANDSTONE_STAIRS_TOP: crate::blocks::Id = 2716;
    pub const OCHRE_SANDSTONE_STAIRS_TOP_1: crate::blocks::Id = 2717;
    pub const OCHRE_SANDSTONE_STAIRS_TOP_2: crate::blocks::Id = 2718;
    pub const OCHRE_SANDSTONE_STAIRS_TOP_3: crate::blocks::Id = 2719;
    pub const OCHRE_SANDSTONE_SLAB: crate::blocks::Id = 2720;
    pub const OCHRE_SANDSTONE_SLAB_TOP: crate::blocks::Id = 2721;
    pub const OCHRE_SANDSTONE_VSLAB: crate::blocks::Id = 2722;
    pub const OCHRE_SANDSTONE_VSLAB_1: crate::blocks::Id = 2723;
    pub const OCHRE_SANDSTONE_VSLAB_2: crate::blocks::Id = 2724;
    pub const OCHRE_SANDSTONE_VSLAB_3: crate::blocks::Id = 2725;
    pub const OCHRE_SANDSTONE_SLOPE: crate::blocks::Id = 2726;
    pub const OCHRE_SANDSTONE_SLOPE_1: crate::blocks::Id = 2727;
    pub const OCHRE_SANDSTONE_SLOPE_2: crate::blocks::Id = 2728;
    pub const OCHRE_SANDSTONE_SLOPE_3: crate::blocks::Id = 2729;
    pub const OCHRE_SANDSTONE_SLOPE_TOP: crate::blocks::Id = 2730;
    pub const OCHRE_SANDSTONE_SLOPE_TOP_1: crate::blocks::Id = 2731;
    pub const OCHRE_SANDSTONE_SLOPE_TOP_2: crate::blocks::Id = 2732;
    pub const OCHRE_SANDSTONE_SLOPE_TOP_3: crate::blocks::Id = 2733;
    pub const OCHRE_SANDSTONE_CORNER: crate::blocks::Id = 2734;
    pub const OCHRE_SANDSTONE_CORNER_1: crate::blocks::Id = 2735;
    pub const OCHRE_SANDSTONE_CORNER_2: crate::blocks::Id = 2736;
    pub const OCHRE_SANDSTONE_CORNER_3: crate::blocks::Id = 2737;
    pub const OCHRE_SANDSTONE_CORNER_TOP: crate::blocks::Id = 2738;
    pub const OCHRE_SANDSTONE_CORNER_TOP_1: crate::blocks::Id = 2739;
    pub const OCHRE_SANDSTONE_CORNER_TOP_2: crate::blocks::Id = 2740;
    pub const OCHRE_SANDSTONE_CORNER_TOP_3: crate::blocks::Id = 2741;
    pub const OCHRE_SANDSTONE_VALLEY: crate::blocks::Id = 2742;
    pub const OCHRE_SANDSTONE_VALLEY_1: crate::blocks::Id = 2743;
    pub const OCHRE_SANDSTONE_VALLEY_2: crate::blocks::Id = 2744;
    pub const OCHRE_SANDSTONE_VALLEY_3: crate::blocks::Id = 2745;
    pub const OCHRE_SANDSTONE_VALLEY_TOP: crate::blocks::Id = 2746;
    pub const OCHRE_SANDSTONE_VALLEY_TOP_1: crate::blocks::Id = 2747;
    pub const OCHRE_SANDSTONE_VALLEY_TOP_2: crate::blocks::Id = 2748;
    pub const OCHRE_SANDSTONE_VALLEY_TOP_3: crate::blocks::Id = 2749;
    pub const OCHRE_SANDSTONE_RIDGE: crate::blocks::Id = 2750;
    pub const OCHRE_SANDSTONE_RIDGE_1: crate::blocks::Id = 2751;
    pub const OCHRE_SANDSTONE_RIDGE_TOP: crate::blocks::Id = 2752;
    pub const OCHRE_SANDSTONE_RIDGE_TOP_1: crate::blocks::Id = 2753;
    pub const OCHRE_SANDSTONE_PEAK: crate::blocks::Id = 2754;
    pub const OCHRE_SANDSTONE_PEAK_TOP: crate::blocks::Id = 2755;
}
