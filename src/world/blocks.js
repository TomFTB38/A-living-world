// VoxelWorld/blocks.js — registre de blocs défini par des données.
// Ajouter un bloc = ajouter une ligne ici, sans toucher au moteur.

export const CX = 32, CH = 128, CA = CX * CX * CH; // taille d'une colonne de chunk
export const idx = (x, y, z) => x + z * CX + y * CX * CX;

// Matériaux : chaque matériau occupe VARIANTS couches consécutives du texture array.
export const VARIANTS = 4;
export const MATERIALS = ['grass_top', 'grass_side', 'dirt', 'path', 'stone', 'mossy_stone', 'limestone', 'granite', 'gravel', 'sand',
  'bark_oak', 'bark_birch', 'bark_beech', 'leaf_oak', 'leaf_birch', 'leaf_beech', 'planks', 'forest_soil', 'water_foam', 'end_oak', 'end_birch', 'end_beech',
  'snow', 'snow_side', 'ice', 'bark_spruce', 'end_spruce', 'leaf_spruce', 'leaf_snow',
  'grass_dry_top', 'grass_dry_side', 'dry_earth', 'bark_dead', 'end_dead', 'lichen', 'bark_acacia', 'end_acacia', 'leaf_acacia', 'bone', 'wood_inner',
  'sandstone', 'sandstone_top', 'red_sandstone', 'cactus_side', 'cactus_top', 'bark_palm', 'end_palm', 'leaf_palm',
  // Survie : minerais, argile, matériaux de construction, terre labourée (moteur final)
  'ore_copper', 'ore_tin', 'ore_iron', 'ore_coal', 'clay', 'stone_bricks', 'bricks', 'thatch', 'planks_birch', 'planks_spruce', 'cobble', 'farmland_top',
  // Village médiéval : torchis blanc, poutres sombres, tuiles de terre cuite, ardoise (quatre de plus : le tableau de textures est plein à 256 couches).
  'plaster', 'dark_timber', 'roof_tiles', 'slate',
  // Richesse (au-delà de 256 couches : le moteur demande à la carte graphique la limite qu'elle offre) : pierres taillées, sols,
  // toits, tissus, pans de bois, mobilier.
  'marble', 'ashlar', 'fieldstone', 'setts', 'polished_stone', 'checker', 'terracotta', 'parquet', 'shingles', 'wool', 'rug',
  'frame_square', 'frame_cross', 'frame_diag', 'wattle', 'books', 'hay', 'crate', 'chiseled', 'stained_glass', 'iron_plate', 'verdigris',
  // Mer : corail massif (teinté par bloc) et bordages d'épave rongés d'algues.
  'coral', 'planks_wreck',
  // Refonte des villages : pierre calcaire appareillée, moellons gris, bout de poutre, bardage de grange, tuiles moussues, chemin de terre.
  'lime_masonry', 'rubble', 'beam_end', 'boards', 'tiles_moss', 'path_top', 'flowstone',
  'basalt', 'obsidian', 'lava', 'magma', 'crystal_violet', 'crystal_blue', 'crystal_pink', 'crystal_white', 'abyss_rock', 'glow_moss', 'mycelium', 'mushroom_stem', 'cap_red', 'cap_violet', 'cap_blue', 'gills', 'ice_blue', 'rail_bed', 'leaf_cherry', 'leaf_maple_red', 'leaf_maple_orange', 'leaf_birch_gold', 'turf', 'aether_pane', 'aether_gold', 'aether_alloy', 'aether_rune', 'aether_alloy_diag', 'aether_alloy_chevron', 'aether_alloy_lattice', 'aether_alloy_circuit',
  // La palette officielle de la capitale : marbre veiné, marbre poli, frise de grecques, bronze antique.
  'marble_veined', 'marble_polished', 'marble_frieze', 'bronze', 'gold_patina', 'dome_glass',
  // Le dessous des îles d'Aethéria : une roche grise parcourue de veines d'Éther qui luisent.
  'aether_vein',
  // Le grès ocre, mat : les rives des toits des maisons et ateliers de la capitale, comme sur leurs planches.
  'ochre_sandstone', 'planks_beech', 'planks_acacia', 'planks_palm', 'planks_dead'];
export const matLayer = (name) => MATERIALS.indexOf(name) * VARIANTS;

const defs = [
  // nom, shape, matériaux [haut, côté, bas], dureté (s), propriétés
  ['air', 'air', null, 0, {}],
  ['grass', 'cube', ['grass_top', 'grass_side', 'dirt'], 0.5, { drop: 'dirt', cat: 'terrain' }],
  ['dirt', 'cube', ['dirt', 'dirt', 'dirt'], 0.45, { cat: 'terrain' }],
  ['path', 'cube', ['path', 'dirt', 'dirt'], 0.45, { drop: 'dirt', cat: 'terrain' }],
  ['forest_soil', 'cube', ['forest_soil', 'dirt', 'dirt'], 0.5, { drop: 'dirt', cat: 'terrain' }],
  ['stone', 'cube', ['stone', 'stone', 'stone'], 1.3, { cat: 'rock' }],
  ['mossy_stone', 'cube', ['mossy_stone', 'mossy_stone', 'stone'], 1.3, { cat: 'rock' }],
  ['limestone', 'cube', ['limestone', 'limestone', 'limestone'], 1.2, { cat: 'rock' }],
  ['granite', 'cube', ['granite', 'granite', 'granite'], 1.6, { cat: 'rock' }],
  ['gravel', 'cube', ['gravel', 'gravel', 'gravel'], 0.5, { cat: 'terrain' }],
  ['sand', 'cube', ['sand', 'sand', 'sand'], 0.4, { cat: 'terrain' }],
  ['oak_log', 'cube', ['end_oak', 'bark_oak', 'end_oak'], 1.0, { cat: 'wood' }],
  ['birch_log', 'cube', ['end_birch', 'bark_birch', 'end_birch'], 0.9, { cat: 'wood' }],
  ['beech_log', 'cube', ['end_beech', 'bark_beech', 'end_beech'], 1.0, { cat: 'wood' }],
  ['oak_leaves', 'leaf', ['leaf_oak', 'leaf_oak', 'leaf_oak'], 0.12, { cat: 'foliage', drop: null, tint: [1, 1, 0.9] }],
  ['birch_leaves', 'leaf', ['leaf_birch', 'leaf_birch', 'leaf_birch'], 0.12, { cat: 'foliage', drop: null, tint: [1.08, 1.08, 0.82] }],
  ['beech_leaves', 'leaf', ['leaf_beech', 'leaf_beech', 'leaf_beech'], 0.12, { cat: 'foliage', drop: null, tint: [0.92, 1.02, 0.86] }],
  ['planks', 'cube', ['planks', 'planks', 'planks'], 0.8, { cat: 'wood' }],
  ['water', 'water', null, 0, { cat: 'fluid' }],
  // Décor : vrais blocs persistants, sans collision, rendus en géométrie enrichie.
  ['tall_grass', 'deco', null, 0.02, { model: 'grass', drop: null }],
  ['fern', 'deco', null, 0.02, { model: 'fern', drop: null }],
  ['daisy', 'deco', null, 0.02, { model: 'daisy', drop: null }],
  ['lupine', 'deco', null, 0.02, { model: 'lupine', drop: null }],
  ['pink_flower', 'deco', null, 0.02, { model: 'pink', drop: null }],
  ['yellow_flower', 'deco', null, 0.02, { model: 'yellow', drop: null }],
  ['mushroom', 'deco', null, 0.02, { model: 'mushroom', drop: null }],
  ['lily_pad', 'deco', null, 0.02, { model: 'lily', drop: null }],
  ['flagstone', 'deco', null, 0.3, { model: 'flagstone', drop: 'stone' }],
  ['lantern', 'deco', null, 0.3, { model: 'lantern', light: 14, cat: 'light' }],
  ['vine', 'deco', null, 0.02, { model: 'vine', drop: null }],
  ['shelf_fungus', 'deco', null, 0.02, { model: 'fungus', drop: null }],
  ['fence', 'deco', null, 0.6, { model: 'fence', solid: true, drop: 'planks', cat: 'wood' }],
  // Variantes orientées, toujours en fin de liste : les identifiants des sauvegardes restent stables.
  // Matériaux donnés dans l'ordre [faces Y, faces X, faces Z].
  ['oak_log_x', 'cube', ['bark_oak', 'end_oak', 'bark_oak'], 1.0, { cat: 'wood', drop: 'oak_log', axis: 'x' }],
  ['oak_log_z', 'cube', ['bark_oak', 'bark_oak', 'end_oak'], 1.0, { cat: 'wood', drop: 'oak_log', axis: 'z' }],
  ['birch_log_x', 'cube', ['bark_birch', 'end_birch', 'bark_birch'], 0.9, { cat: 'wood', drop: 'birch_log', axis: 'x' }],
  ['birch_log_z', 'cube', ['bark_birch', 'bark_birch', 'end_birch'], 0.9, { cat: 'wood', drop: 'birch_log', axis: 'z' }],
  ['beech_log_x', 'cube', ['bark_beech', 'end_beech', 'bark_beech'], 1.0, { cat: 'wood', drop: 'beech_log', axis: 'x' }],
  ['beech_log_z', 'cube', ['bark_beech', 'bark_beech', 'end_beech'], 1.0, { cat: 'wood', drop: 'beech_log', axis: 'z' }],
  ['planks_z', 'cube', ['planks', 'planks', 'planks'], 0.8, { cat: 'wood', drop: 'planks', axis: 'pz' }],
  ['planks_y', 'cube', ['planks', 'planks', 'planks'], 0.8, { cat: 'wood', drop: 'planks', axis: 'py' }],
  // eau qui coule : le chiffre est son niveau, de 1 (filet) à 7 (presque plein)
  ['water_1', 'water', null, 0, { cat: 'fluid', drop: null }],
  ['water_2', 'water', null, 0, { cat: 'fluid', drop: null }],
  ['water_3', 'water', null, 0, { cat: 'fluid', drop: null }],
  ['water_4', 'water', null, 0, { cat: 'fluid', drop: null }],
  ['water_5', 'water', null, 0, { cat: 'fluid', drop: null }],
  ['water_6', 'water', null, 0, { cat: 'fluid', drop: null }],
  ['water_7', 'water', null, 0, { cat: 'fluid', drop: null }],
  // variantes de biome : mêmes matériaux, teinte différente
  ['grass_deep', 'cube', ['grass_top', 'grass_side', 'dirt'], 0.5, { drop: 'dirt', cat: 'terrain' }],
  ['oak_leaves_deep', 'leaf', ['leaf_oak', 'leaf_oak', 'leaf_oak'], 0.12, { cat: 'foliage', drop: null, tint: [0.56, 0.68, 0.56] }],
  ['beech_leaves_deep', 'leaf', ['leaf_beech', 'leaf_beech', 'leaf_beech'], 0.12, { cat: 'foliage', drop: null, tint: [0.5, 0.66, 0.54] }],
  ['glowcap', 'deco', null, 0.02, { model: 'glowcap', drop: 'glowcap' }],
  // troncs posés par le joueur : mêmes matériaux, jamais de mousse (bit 4 du sens du fil)
  ['oak_log_c', 'cube', ['end_oak', 'bark_oak', 'end_oak'], 1.0, { cat: 'wood', drop: 'oak_log', clean: true }],
  ['oak_log_x_c', 'cube', ['bark_oak', 'end_oak', 'bark_oak'], 1.0, { cat: 'wood', drop: 'oak_log', axis: 'x', clean: true }],
  ['oak_log_z_c', 'cube', ['bark_oak', 'bark_oak', 'end_oak'], 1.0, { cat: 'wood', drop: 'oak_log', axis: 'z', clean: true }],
  ['beech_log_c', 'cube', ['end_beech', 'bark_beech', 'end_beech'], 1.0, { cat: 'wood', drop: 'beech_log', clean: true }],
  ['beech_log_x_c', 'cube', ['bark_beech', 'end_beech', 'bark_beech'], 1.0, { cat: 'wood', drop: 'beech_log', axis: 'x', clean: true }],
  ['beech_log_z_c', 'cube', ['bark_beech', 'bark_beech', 'end_beech'], 1.0, { cat: 'wood', drop: 'beech_log', axis: 'z', clean: true }],
  // Taïga. Nouveaux blocs toujours en fin de liste : les identifiants déjà sauvegardés ne bougent pas.
  ['snow', 'cube', ['snow', 'snow', 'snow'], 0.4, { cat: 'terrain' }], // bloc de neige plein, sur toutes ses faces
  ['ice', 'cube', ['ice', 'ice', 'ice'], 0.5, { cat: 'terrain' }],
  ['spruce_log', 'cube', ['end_spruce', 'bark_spruce', 'end_spruce'], 1.0, { cat: 'wood' }],
  ['spruce_log_x', 'cube', ['bark_spruce', 'end_spruce', 'bark_spruce'], 1.0, { cat: 'wood', drop: 'spruce_log', axis: 'x' }],
  ['spruce_log_z', 'cube', ['bark_spruce', 'bark_spruce', 'end_spruce'], 1.0, { cat: 'wood', drop: 'spruce_log', axis: 'z' }],
  ['spruce_log_c', 'cube', ['end_spruce', 'bark_spruce', 'end_spruce'], 1.0, { cat: 'wood', drop: 'spruce_log', clean: true }],
  ['spruce_log_x_c', 'cube', ['bark_spruce', 'end_spruce', 'bark_spruce'], 1.0, { cat: 'wood', drop: 'spruce_log', axis: 'x', clean: true }],
  ['spruce_log_z_c', 'cube', ['bark_spruce', 'bark_spruce', 'end_spruce'], 1.0, { cat: 'wood', drop: 'spruce_log', axis: 'z', clean: true }],
  ['spruce_leaves', 'leaf', ['leaf_spruce', 'leaf_spruce', 'leaf_spruce'], 0.12, { cat: 'foliage', drop: null }],
  ['spruce_leaves_snow', 'leaf', ['snow', 'leaf_snow', 'leaf_spruce'], 0.12, { cat: 'foliage', drop: null }],
  ['icicle', 'deco', null, 0.02, { model: 'icicle', drop: null }],
  ['snow_layer', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['pinecone', 'deco', null, 0.02, { model: 'pinecone', drop: 'pinecone' }],
  ['frost_grass', 'deco', null, 0.02, { model: 'frost', drop: null }],
  // pellicule de neige plus épaisse : n dixièmes de bloc
  ['snow_layer_2', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['snow_layer_3', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['snow_layer_4', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['snow_layer_5', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['snow_layer_6', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['snow_layer_7', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['snow_layer_8', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  ['snow_layer_9', 'deco', null, 0.1, { model: 'snowlayer', drop: 'snow_layer' }],
  // Steppe sèche
  ['steppe_grass', 'cube', ['grass_dry_top', 'grass_dry_side', 'dirt'], 0.5, { drop: 'dirt', cat: 'terrain' }],
  ['dry_earth', 'cube', ['dry_earth', 'dry_earth', 'dirt'], 0.45, { cat: 'terrain' }],
  ['feather_grass', 'deco', null, 0.02, { model: 'feather' }],
  ['sagebrush', 'deco', null, 0.05, { model: 'sage' }],
  ['dead_bush', 'deco', null, 0.02, { model: 'deadbush' }],
  // Bois mort (arbres secs de la steppe, sapins morts de la taïga), roche à lichens, sous-bois de la taïga
  ['dead_log', 'cube', ['end_dead', 'bark_dead', 'end_dead'], 0.9, { cat: 'wood' }],
  ['dead_log_x', 'cube', ['bark_dead', 'end_dead', 'bark_dead'], 0.9, { cat: 'wood', drop: 'dead_log', axis: 'x' }],
  ['dead_log_z', 'cube', ['bark_dead', 'bark_dead', 'end_dead'], 0.9, { cat: 'wood', drop: 'dead_log', axis: 'z' }],
  ['lichen_stone', 'cube', ['lichen', 'lichen', 'stone'], 1.3, { cat: 'rock' }],
  ['blueberry', 'deco', null, 0.03, { model: 'blueberry' }],
  ['rowan', 'deco', null, 0.06, { model: 'rowan' }],
  ['fern_dry', 'deco', null, 0.02, { model: 'fern_dry' }],
  // Acacias et ossements de la steppe
  ['acacia_log', 'cube', ['end_acacia', 'bark_acacia', 'end_acacia'], 1.0, { cat: 'wood' }],
  ['acacia_log_x', 'cube', ['bark_acacia', 'end_acacia', 'bark_acacia'], 1.0, { cat: 'wood', drop: 'acacia_log', axis: 'x' }],
  ['acacia_log_z', 'cube', ['bark_acacia', 'bark_acacia', 'end_acacia'], 1.0, { cat: 'wood', drop: 'acacia_log', axis: 'z' }],
  ['acacia_leaves', 'leaf', ['leaf_acacia', 'leaf_acacia', 'leaf_acacia'], 0.12, { cat: 'foliage', drop: null, tint: [0.66, 0.66, 0.46] }],
  ['bone', 'cube', ['bone', 'bone', 'bone'], 0.9, { cat: 'rock' }],
  ['birch_leaves_gold', 'leaf', ['leaf_birch_gold', 'leaf_birch_gold', 'leaf_birch_gold'], 0.12, { cat: 'foliage', drop: null }],
  // Branches fines : une section plus petite qu'un bloc, reliée aux bois et aux feuillages voisins
  ['oak_branch', 'deco', null, 0.4, { model: 'branch', solid: true, cat: 'wood', drop: 'oak_log' }],
  ['birch_branch', 'deco', null, 0.4, { model: 'branch', solid: true, cat: 'wood', drop: 'birch_log' }],
  ['beech_branch', 'deco', null, 0.4, { model: 'branch', solid: true, cat: 'wood', drop: 'beech_log' }],
  ['spruce_branch', 'deco', null, 0.4, { model: 'branch', solid: true, cat: 'wood', drop: 'spruce_log' }],
  ['dead_branch', 'deco', null, 0.4, { model: 'branch', solid: true, cat: 'wood', drop: 'dead_log' }],
  ['acacia_branch', 'deco', null, 0.4, { model: 'branch', solid: true, cat: 'wood', drop: 'acacia_log' }],
  // Troncs creux : un bloc de tronc vidé de son cœur, couché (x, z) ou debout
  ['oak_hollow', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood' }],
  ['oak_hollow_x', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood', drop: 'oak_hollow' }],
  ['oak_hollow_z', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood', drop: 'oak_hollow' }],
  ['spruce_hollow', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood' }],
  ['spruce_hollow_x', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood', drop: 'spruce_hollow' }],
  ['spruce_hollow_z', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood', drop: 'spruce_hollow' }],
  ['dead_hollow', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood' }],
  ['dead_hollow_x', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood', drop: 'dead_hollow' }],
  ['dead_hollow_z', 'deco', null, 0.8, { model: 'hollow', solid: true, cat: 'wood', drop: 'dead_hollow' }],
  // Champignons lumineux : une couleur par bloc (le premier, 'glowcap', est le vert)
  ['glowcap_blue', 'deco', null, 0.02, { model: 'glowcap', drop: 'glowcap_blue' }],
  ['glowcap_pink', 'deco', null, 0.02, { model: 'glowcap', drop: 'glowcap_pink' }],
  ['glowcap_violet', 'deco', null, 0.02, { model: 'glowcap', drop: 'glowcap_violet' }],
  ['glowcap_cyan', 'deco', null, 0.02, { model: 'glowcap', drop: 'glowcap_cyan' }],
  // Désert
  ['sandstone', 'cube', ['sandstone_top', 'sandstone', 'sandstone_top'], 1.0, { cat: 'rock' }],
  ['red_sandstone', 'cube', ['red_sandstone', 'red_sandstone', 'red_sandstone'], 1.0, { cat: 'rock' }],
  ['cactus', 'deco', null, 0.5, { model: 'cactus', solid: true, cat: 'foliage', drop: 'cactus' }], // un fût côtelé plus fin qu'un bloc, relié à ses voisins
  ['palm_log', 'cube', ['end_palm', 'bark_palm', 'end_palm'], 0.9, { cat: 'wood' }],
  ['palm_leaves', 'leaf', ['leaf_palm', 'leaf_palm', 'leaf_palm'], 0.12, { cat: 'foliage', drop: null, tint: [0.8, 0.86, 0.6] }],
  ['cherry_leaves', 'leaf', ['leaf_cherry', 'leaf_cherry', 'leaf_cherry'], 0.12, { cat: 'foliage', drop: null }],
  ['maple_leaves_red', 'leaf', ['leaf_maple_red', 'leaf_maple_red', 'leaf_maple_red'], 0.12, { cat: 'foliage', drop: null }],
  ['maple_leaves_orange', 'leaf', ['leaf_maple_orange', 'leaf_maple_orange', 'leaf_maple_orange'], 0.12, { cat: 'foliage', drop: null }],
  // Hautes terres
  ['moor_grass', 'cube', ['grass_top', 'grass_side', 'dirt'], 0.5, { drop: 'dirt', cat: 'terrain' }],
  ['heather', 'deco', null, 0.04, { model: 'heather' }],
  ['cotton_grass', 'deco', null, 0.02, { model: 'cotton' }],
  // Survie : stations de fabrication
  ['campfire', 'deco', null, 0.4, { model: 'campfire', light: 13, cat: 'light', drop: 'campfire' }], // cuit la viande, brûle qui marche dedans
  ['workbench', 'deco', null, 0.8, { model: 'workbench', solid: true, cat: 'wood', drop: 'workbench' }],
  // Survie : ce qui traîne au sol et se ramasse à la main ; buissons cueillis, qui repoussent en un jour
  ['twigs', 'deco', null, 0.05, { model: 'twigs', drop: 'stick' }],
  ['petals', 'deco', null, 0.05, { model: 'petals', drop: null }],
  ['fallen_leaves', 'deco', null, 0.05, { model: 'fallen_leaves', drop: null }],
  ['pebbles', 'deco', null, 0.05, { model: 'pebbles', drop: 'pebble' }],
  ['blueberry_picked', 'deco', null, 0.03, { model: 'blueberry', drop: 'blueberry' }],
  ['rowan_picked', 'deco', null, 0.06, { model: 'rowan', drop: 'rowan' }],
  // Sous terre : minerais en filons, charbon ; argile au bord de l'eau
  ['coal_ore', 'cube', ['ore_coal', 'ore_coal', 'ore_coal'], 1.6, { cat: 'rock', drop: 'coal' }],
  ['copper_ore', 'cube', ['ore_copper', 'ore_copper', 'ore_copper'], 2.0, { cat: 'rock' }],
  ['tin_ore', 'cube', ['ore_tin', 'ore_tin', 'ore_tin'], 2.0, { cat: 'rock' }],
  ['iron_ore', 'cube', ['ore_iron', 'ore_iron', 'ore_iron'], 2.4, { cat: 'rock' }],
  ['clay', 'cube', ['clay', 'clay', 'clay'], 0.55, { cat: 'terrain' }],
  // Construction
  ['stone_bricks', 'cube', ['stone_bricks', 'stone_bricks', 'stone_bricks'], 1.6, { cat: 'rock' }],
  ['clay_bricks', 'cube', ['bricks', 'bricks', 'bricks'], 1.5, { cat: 'rock' }],
  ['cobblestone', 'cube', ['cobble', 'cobble', 'cobble'], 1.5, { cat: 'rock' }],
  ['thatch', 'cube', ['thatch', 'thatch', 'thatch'], 0.35, { cat: 'foliage' }],
  // Le toit de gazon du Nord : des mottes d'herbe drue posées sur l'écorce, avec des touffes sèches et quelques fleurs.
  ['turf', 'cube', ['turf', 'turf', 'turf'], 0.5, { cat: 'foliage' }],
  ['birch_planks', 'cube', ['planks_birch', 'planks_birch', 'planks_birch'], 0.7, { cat: 'wood' }],
  ['spruce_planks', 'cube', ['planks_spruce', 'planks_spruce', 'planks_spruce'], 0.8, { cat: 'wood' }],
  ['farmland', 'cube', ['farmland_top', 'dirt', 'dirt'], 0.45, { cat: 'terrain', drop: 'dirt' }],
  // Ateliers, rangement, repos, lumière
  ['furnace', 'deco', null, 1.4, { model: 'furnace', solid: true, light: 7, cat: 'rock' }],
  ['anvil', 'deco', null, 2.0, { model: 'anvil', solid: true, cat: 'rock' }],
  ['mason_bench', 'deco', null, 1.0, { model: 'mason_bench', solid: true, cat: 'wood' }],
  ['chest', 'deco', null, 0.8, { model: 'chest', solid: true, cat: 'wood' }],
  ['bedroll', 'deco', null, 0.2, { model: 'bedroll' }],
  ['bed', 'deco', null, 0.8, { model: 'bed', solid: true, cat: 'wood' }],
  ['torch', 'deco', null, 0.05, { model: 'torch', light: 13, cat: 'light' }],
  ['campfire_out', 'deco', null, 0.4, { model: 'campfire', cat: 'light', drop: 'campfire' }], // feu éteint : il faut le recharger
  // Blé cultivé : quatre stades de croissance
  ['wheat_0', 'deco', null, 0.02, { model: 'wheat', drop: 'seeds' }],
  ['wheat_1', 'deco', null, 0.02, { model: 'wheat', drop: 'seeds' }],
  ['wheat_2', 'deco', null, 0.02, { model: 'wheat', drop: 'seeds' }],
  ['wheat_3', 'deco', null, 0.02, { model: 'wheat', drop: 'wheat' }],
  // Construction : formes orientées. Le nom porte l'orientation (_1 à _3 : un quart de tour de plus), la moitié haute (_top),
  // la porte ouverte et sa moitié haute (door_<sens><ouverte><haut>). La variante de base est l'objet que l'on pose.
  ['planks_slab', 'deco', null, 0.48, { model: 'slab', solid: true, cat: 'wood', drop: 'planks_slab' }],
  ['planks_slab_top', 'deco', null, 0.48, { model: 'slab', solid: true, cat: 'wood', drop: 'planks_slab' }],
  ['stone_bricks_slab', 'deco', null, 0.96, { model: 'slab', solid: true, cat: 'rock', drop: 'stone_bricks_slab' }],
  ['stone_bricks_slab_top', 'deco', null, 0.96, { model: 'slab', solid: true, cat: 'rock', drop: 'stone_bricks_slab' }],
  ['cobblestone_slab', 'deco', null, 0.9, { model: 'slab', solid: true, cat: 'rock', drop: 'cobblestone_slab' }],
  ['cobblestone_slab_top', 'deco', null, 0.9, { model: 'slab', solid: true, cat: 'rock', drop: 'cobblestone_slab' }],
  ['planks_stairs', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['planks_stairs_1', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['planks_stairs_2', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['planks_stairs_3', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['stone_bricks_stairs', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['stone_bricks_stairs_1', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['stone_bricks_stairs_2', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['stone_bricks_stairs_3', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['cobblestone_stairs', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['cobblestone_stairs_1', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['cobblestone_stairs_2', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['cobblestone_stairs_3', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['thatch_stairs', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['thatch_stairs_1', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['thatch_stairs_2', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['thatch_stairs_3', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['door', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_001', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['door_010', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_011', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['door_100', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_101', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['door_110', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_111', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['door_200', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_201', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['door_210', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_211', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['door_300', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_301', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['door_310', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: 'door' }],
  ['door_311', 'deco', null, 0.7, { model: 'door', solid: true, cat: 'wood', drop: null }],
  ['trapdoor', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['trapdoor_1', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['trapdoor_2', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['trapdoor_3', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['trapdoor_open', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['trapdoor_open_1', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['trapdoor_open_2', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['trapdoor_open_3', 'deco', null, 0.6, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'trapdoor' }],
  ['ladder', 'deco', null, 0.4, { model: 'ladder', cat: 'wood', drop: 'ladder' }],
  ['ladder_1', 'deco', null, 0.4, { model: 'ladder', cat: 'wood', drop: 'ladder' }],
  ['ladder_2', 'deco', null, 0.4, { model: 'ladder', cat: 'wood', drop: 'ladder' }],
  ['ladder_3', 'deco', null, 0.4, { model: 'ladder', cat: 'wood', drop: 'ladder' }],
  ['window', 'deco', null, 0.5, { model: 'window', solid: true, cat: 'wood', drop: 'window' }],
  ['window_x', 'deco', null, 0.5, { model: 'window', solid: true, cat: 'wood', drop: 'window' }],
  ['wood_pillar', 'deco', null, 0.9, { model: 'pillar', solid: true, cat: 'wood', drop: 'wood_pillar' }],
  ['stone_pillar', 'deco', null, 1.6, { model: 'pillar', solid: true, cat: 'rock', drop: 'stone_pillar' }],
  ['stone_wall', 'deco', null, 1.6, { model: 'wall', solid: true, cat: 'rock', drop: 'stone_wall' }],
  ['stone_wall_x', 'deco', null, 1.6, { model: 'wall', solid: true, cat: 'rock', drop: 'stone_wall' }],
  // Cultures : carottes et pommes de terre, quatre stades comme le blé ; on les trouve aussi à l'état sauvage dans les prairies.
  ['carrot_0', 'deco', null, 0.02, { model: 'carrot', drop: 'carrot' }],
  ['carrot_1', 'deco', null, 0.02, { model: 'carrot', drop: 'carrot' }],
  ['carrot_2', 'deco', null, 0.02, { model: 'carrot', drop: 'carrot' }],
  ['carrot_3', 'deco', null, 0.02, { model: 'carrot', drop: 'carrot' }],
  ['potato_0', 'deco', null, 0.02, { model: 'potato', drop: 'potato' }],
  ['potato_1', 'deco', null, 0.02, { model: 'potato', drop: 'potato' }],
  ['potato_2', 'deco', null, 0.02, { model: 'potato', drop: 'potato' }],
  ['potato_3', 'deco', null, 0.02, { model: 'potato', drop: 'potato' }],
  // Escaliers renversés (marche au plafond), dalles verticales, volets : ajoutés en fin de liste, les identifiants ne bougent pas.
  ['planks_stairs_top', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['planks_stairs_top_1', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['planks_stairs_top_2', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['planks_stairs_top_3', 'deco', null, 0.8, { model: 'stairs', solid: true, cat: 'wood', drop: 'planks_stairs' }],
  ['stone_bricks_stairs_top', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['stone_bricks_stairs_top_1', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['stone_bricks_stairs_top_2', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['stone_bricks_stairs_top_3', 'deco', null, 1.6, { model: 'stairs', solid: true, cat: 'rock', drop: 'stone_bricks_stairs' }],
  ['cobblestone_stairs_top', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['cobblestone_stairs_top_1', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['cobblestone_stairs_top_2', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['cobblestone_stairs_top_3', 'deco', null, 1.5, { model: 'stairs', solid: true, cat: 'rock', drop: 'cobblestone_stairs' }],
  ['thatch_stairs_top', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['thatch_stairs_top_1', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['thatch_stairs_top_2', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['thatch_stairs_top_3', 'deco', null, 0.35, { model: 'stairs', solid: true, cat: 'foliage', drop: 'thatch_stairs' }],
  ['planks_vslab', 'deco', null, 0.48, { model: 'slab', solid: true, cat: 'wood', drop: 'planks_vslab' }],
  ['planks_vslab_1', 'deco', null, 0.48, { model: 'slab', solid: true, cat: 'wood', drop: 'planks_vslab' }],
  ['planks_vslab_2', 'deco', null, 0.48, { model: 'slab', solid: true, cat: 'wood', drop: 'planks_vslab' }],
  ['planks_vslab_3', 'deco', null, 0.48, { model: 'slab', solid: true, cat: 'wood', drop: 'planks_vslab' }],
  ['stone_bricks_vslab', 'deco', null, 0.96, { model: 'slab', solid: true, cat: 'rock', drop: 'stone_bricks_vslab' }],
  ['stone_bricks_vslab_1', 'deco', null, 0.96, { model: 'slab', solid: true, cat: 'rock', drop: 'stone_bricks_vslab' }],
  ['stone_bricks_vslab_2', 'deco', null, 0.96, { model: 'slab', solid: true, cat: 'rock', drop: 'stone_bricks_vslab' }],
  ['stone_bricks_vslab_3', 'deco', null, 0.96, { model: 'slab', solid: true, cat: 'rock', drop: 'stone_bricks_vslab' }],
  ['cobblestone_vslab', 'deco', null, 0.9, { model: 'slab', solid: true, cat: 'rock', drop: 'cobblestone_vslab' }],
  ['cobblestone_vslab_1', 'deco', null, 0.9, { model: 'slab', solid: true, cat: 'rock', drop: 'cobblestone_vslab' }],
  ['cobblestone_vslab_2', 'deco', null, 0.9, { model: 'slab', solid: true, cat: 'rock', drop: 'cobblestone_vslab' }],
  ['cobblestone_vslab_3', 'deco', null, 0.9, { model: 'slab', solid: true, cat: 'rock', drop: 'cobblestone_vslab' }],
  ['shutter', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  ['shutter_1', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  ['shutter_2', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  ['shutter_3', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  ['shutter_open', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  ['shutter_open_1', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  ['shutter_open_2', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  ['shutter_open_3', 'deco', null, 0.5, { model: 'trapdoor', solid: true, cat: 'wood', drop: 'shutter' }],
  // Village médiéval. Les identifiants s'arrêtent à 255 : ce sont les derniers.
  ['plaster', 'cube', ['plaster', 'plaster', 'plaster'], 0.7, { cat: 'rock' }],
  ['timber', 'cube', ['dark_timber', 'dark_timber', 'dark_timber'], 0.9, { cat: 'wood' }],
  ['roof_tiles', 'cube', ['roof_tiles', 'roof_tiles', 'roof_tiles'], 0.9, { cat: 'rock' }],
  ['slate', 'cube', ['slate', 'slate', 'slate'], 1.1, { cat: 'rock' }],
  ['barrel', 'deco', null, 0.8, { model: 'barrel', solid: true, cat: 'wood' }],
];

// ---------------------------------------------------------------- richesse : identifiants 256 et au-delà (16 bits)
const cube = (n, m, h, cat, p = {}) => defs.push([n, 'cube', Array.isArray(m) ? m : [m, m, m], h, { cat, ...p }]);
// Escaliers (quatre sens, haut ou bas), dalles (basse, haute), dalles verticales (quatre sens) d'une matière.
const forms = (n, h, cat) => {
  for (const top of ['', '_top']) for (const f of ['', '_1', '_2', '_3']) defs.push([`${n}_stairs${top}${f}`, 'deco', null, h, { model: 'stairs', solid: true, cat, drop: `${n}_stairs` }]);
  defs.push([`${n}_slab`, 'deco', null, h * 0.6, { model: 'slab', solid: true, cat, drop: `${n}_slab` }], [`${n}_slab_top`, 'deco', null, h * 0.6, { model: 'slab', solid: true, cat, drop: `${n}_slab` }]);
  for (const f of ['', '_1', '_2', '_3']) defs.push([`${n}_vslab${f}`, 'deco', null, h * 0.6, { model: 'slab', solid: true, cat, drop: `${n}_vslab` }]);
};
// Couverture de toit : la pente à 45° (quatre sens, posée ou renversée), l'arêtier (angle sortant des croupes et des
// pyramides), la noue (angle rentrant où deux toits se croisent), le faîtage en Λ (deux sens) et l'épi qui coiffe une pyramide.
const slopes = (n, h, cat) => {
  const add = (k, d) => defs.push([k, 'deco', null, h, { model: 'slope', solid: true, cat, drop: d }]);
  for (const top of ['', '_top']) for (const f of ['', '_1', '_2', '_3']) add(`${n}_slope${top}${f}`, `${n}_slope`);
  for (const k of ['corner', 'valley']) for (const top of ['', '_top']) for (const f of ['', '_1', '_2', '_3']) add(`${n}_${k}${top}${f}`, `${n}_${k}`);
  for (const top of ['', '_top']) for (const f of ['', '_1']) add(`${n}_ridge${top}${f}`, `${n}_ridge`);
  for (const top of ['', '_top']) add(`${n}_peak${top}`, `${n}_peak`);
};
// Meuble orientable : quatre sens, « nom », « nom@1 » à « nom@3 ».
const turner = (n, h, cat, p = {}) => { for (const f of ['', '@1', '@2', '@3']) defs.push([`${n}${f}`, 'deco', null, h, { model: n, cat, drop: n, ...p }]); };
const deco = (n, h, cat, p = {}) => defs.push([n, 'deco', null, h, { model: n, cat, ...p }]);

// Pierres taillées, sols, toits.
for (const [n, m, h] of [['marble', 'marble', 1.8], ['ashlar', 'ashlar', 1.6], ['fieldstone', 'fieldstone', 1.5], ['setts', 'setts', 1.5], ['polished_stone', 'polished_stone', 1.6], ['shingles', 'shingles', 0.8], ['copper_roof', 'verdigris', 1.4]]) cube(n, m, h, n === 'shingles' ? 'wood' : 'rock');
cube('checker_floor', 'checker', 1.6, 'rock'); cube('terracotta_floor', 'terracotta', 1.0, 'rock'); cube('parquet', 'parquet', 0.8, 'wood');
cube('chiseled_stone', 'chiseled', 1.6, 'rock'); cube('stained_glass', 'stained_glass', 0.5, 'rock'); cube('iron_block', 'iron_plate', 2.5, 'rock');
cube('marble_black', 'marble', 1.8, 'rock', { tint: [0.3, 0.3, 0.32] }); cube('bricks_dark', 'bricks', 1.5, 'rock', { tint: [0.55, 0.5, 0.48] }); cube('stone_bricks_dark', 'stone_bricks', 1.6, 'rock', { tint: [0.62, 0.62, 0.66] });
// Pans de bois et matériaux de maison.
cube('timber_frame', 'frame_square', 0.9, 'wood'); cube('timber_cross', 'frame_cross', 0.9, 'wood'); cube('timber_brace', 'frame_diag', 0.9, 'wood'); cube('wattle', 'wattle', 0.5, 'wood');
cube('bookshelf', ['planks', 'books', 'planks'], 0.8, 'wood'); cube('hay_bale', 'hay', 0.4, 'foliage'); cube('crate', 'crate', 0.7, 'wood');
// Refonte des villages : les matériaux des planches architecturales.
cube('limestone_masonry', 'lime_masonry', 1.6, 'rock'); cube('rubble_wall', 'rubble', 1.6, 'rock'); cube('barn_boards', 'boards', 0.8, 'wood'); cube('mossy_roof_tiles', 'tiles_moss', 0.9, 'rock');
cube('dirt_path', ['path_top', 'dirt', 'dirt'], 0.5, 'terrain', { drop: 'dirt' });
defs.push(['oak_beam', 'cube', ['beam_end', 'dark_timber', 'beam_end'], 1.0, { cat: 'wood' }], ['oak_beam_x', 'cube', ['dark_timber', 'beam_end', 'dark_timber'], 1.0, { cat: 'wood', drop: 'oak_beam', axis: 'x' }], ['oak_beam_z', 'cube', ['dark_timber', 'dark_timber', 'beam_end'], 1.0, { cat: 'wood', drop: 'oak_beam', axis: 'z' }]);
// Bois peints et enduits colorés, laines teintes : une texture, une teinte.
for (const [n, t] of [['planks_dark', [0.55, 0.45, 0.4]], ['planks_red', [0.95, 0.5, 0.42]], ['planks_white', [1.45, 1.4, 1.3]], ['planks_blue', [0.6, 0.78, 1.0]], ['planks_green', [0.62, 0.85, 0.58]]]) cube(n, 'planks', 0.8, 'wood', { tint: t });
for (const [n, t] of [['plaster_ochre', [1.0, 0.82, 0.55]], ['plaster_rose', [1.0, 0.8, 0.76]], ['plaster_blue', [0.82, 0.9, 1.02]]]) cube(n, 'plaster', 0.7, 'rock', { tint: t });
for (const [n, t] of [['white', [1, 1, 1]], ['red', [0.75, 0.2, 0.18]], ['blue', [0.28, 0.4, 0.8]], ['green', [0.35, 0.6, 0.3]], ['yellow', [1.0, 0.85, 0.3]], ['black', [0.22, 0.22, 0.24]], ['brown', [0.55, 0.38, 0.25]], ['purple', [0.55, 0.3, 0.65]], ['orange', [1.0, 0.55, 0.22]]]) cube(`wool_${n}`, 'wool', 0.3, 'foliage', { tint: t });
// Formes (escaliers, dalles, dalles verticales) des matières qui en ont besoin.
for (const [n, h, c] of [['marble', 1.8, 'rock'], ['ashlar', 1.6, 'rock'], ['fieldstone', 1.5, 'rock'], ['setts', 1.5, 'rock'], ['polished_stone', 1.6, 'rock'], ['shingles', 0.8, 'wood'], ['roof_tiles', 0.9, 'rock'], ['slate', 1.1, 'rock'], ['copper_roof', 1.4, 'rock'], ['plaster', 0.7, 'rock'], ['timber', 0.9, 'wood'], ['limestone_masonry', 1.6, 'rock'], ['rubble_wall', 1.6, 'rock'], ['mossy_roof_tiles', 0.9, 'rock'], ['barn_boards', 0.8, 'wood']]) forms(n, h, c);
for (const [n, h, c] of [['roof_tiles', 0.9, 'rock'], ['slate', 1.1, 'rock'], ['mossy_roof_tiles', 0.9, 'rock'], ['shingles', 0.8, 'wood'], ['thatch', 0.35, 'foliage'], ['copper_roof', 1.4, 'rock'], ['planks', 0.8, 'wood'], ['turf', 0.5, 'foliage']]) slopes(n, h, c);
forms('turf', 0.5, 'foliage');
// Mobilier : orientable vers celui qui le pose.
for (const [n, h, p] of [['chair', 0.5, { solid: true }], ['bench', 0.6, { solid: true }], ['armchair', 0.6, { solid: true }], ['throne', 1.2, { solid: true }], ['cupboard', 0.9, { solid: true }],
  ['fireplace', 1.6, { solid: true, light: 13 }], ['loom', 0.8, { solid: true }], ['spinning_wheel', 0.6, { solid: true }], ['grindstone', 1.2, { solid: true }], ['signpost', 0.5, { solid: true }],
  ['painting', 0.3, {}], ['banner_red', 0.2, {}], ['banner_blue', 0.2, {}], ['banner_green', 0.2, {}], ['banner_gold', 0.2, {}], ['weapon_rack', 0.6, {}], ['wall_sconce', 0.3, { light: 11 }],
  ['curtain', 0.2, {}], ['wall_shelf', 0.4, {}]]) turner(n, h, 'wood', p);
// Objets posés.
for (const [n, h, p] of [['table', 0.8, { solid: true }], ['round_table', 0.8, { solid: true }], ['stool', 0.4, {}], ['candle', 0.1, { light: 9 }], ['candelabra', 0.4, { light: 12 }],
  ['chandelier', 0.5, { light: 14 }], ['brazier', 0.8, { light: 14, solid: true }], ['sack', 0.3, {}], ['amphora', 0.5, {}], ['flower_pot', 0.3, {}], ['potted_fern', 0.3, {}],
  ['cauldron', 1.2, { solid: true }], ['bucket', 0.3, {}], ['log_pile', 0.8, { solid: true }], ['carpet_red', 0.1, {}], ['carpet_blue', 0.1, {}], ['carpet_green', 0.1, {}],
  ['iron_bars', 1.5, { solid: true, cat: 'rock' }], ['books_pile', 0.2, {}], ['bottles', 0.2, {}], ['beehive', 0.5, {}], ['cheese', 0.2, {}], ['bread_basket', 0.2, {}]]) deco(n, h, 'wood', p);
// Les blocs ajoutés ensuite vont toujours en fin de liste : les numéros des blocs déjà sauvegardés ne bougent pas.
// Torche fixée au mur, penchée hors du mur : quatre sens.
turner('torch_wall', 0.05, 'light', { light: 13, drop: 'torch' });
// Le lit fait deux blocs de long : la tête (le bloc « bed » d'origine, désormais orientable) et le pied.
for (const f of ['@1', '@2', '@3']) defs.push([`bed${f}`, 'deco', null, 0.8, { model: 'bed', solid: true, cat: 'wood', drop: 'bed' }]);
turner('bed_foot', 0.8, 'wood', { solid: true, drop: 'bed' });
// Le coffre ouvert (couvercle levé, le temps qu'on y fouille) et le four allumé (pendant une fonte, puis il refroidit).
defs.push(['chest_open', 'deco', null, 0.8, { model: 'chest_open', solid: true, cat: 'wood', drop: 'chest' }]);
// Le coffre a un devant : il regarde celui qui le pose (trois autres sens, fermé et ouvert).
for (const f of ['@1', '@2', '@3']) { defs.push([`chest${f}`, 'deco', null, 0.8, { model: 'chest', solid: true, cat: 'wood', drop: 'chest' }]); defs.push([`chest_open${f}`, 'deco', null, 0.8, { model: 'chest_open', solid: true, cat: 'wood', drop: 'chest' }]); }
defs.push(['furnace_lit', 'deco', null, 1.4, { model: 'furnace', solid: true, light: 14, cat: 'rock', drop: 'furnace' }]);
// Fleurs d'altitude : l'edelweiss laineux des rocailles et la gentiane bleue des alpages.
defs.push(['edelweiss', 'deco', null, 0.02, { model: 'edelweiss', drop: null }]);
defs.push(['gentian', 'deco', null, 0.02, { model: 'gentian', drop: null }]);
// Mer : plantes immergées (l'eau remplit leur case), coquillages et oyats sur les plages.
defs.push(['seagrass', 'deco', null, 0.02, { model: 'seagrass', drop: null }]);
defs.push(['kelp', 'deco', null, 0.02, { model: 'kelp', drop: null }]);
defs.push(['kelp_top', 'deco', null, 0.02, { model: 'kelp_top', drop: null }]);
defs.push(['coral', 'deco', null, 0.3, { model: 'coral', drop: null }]);
defs.push(['coral_fan', 'deco', null, 0.2, { model: 'coral_fan', drop: null }]);
defs.push(['shell', 'deco', null, 0.05, { model: 'shell' }]);
defs.push(['marram', 'deco', null, 0.02, { model: 'marram', drop: null }]);
// Grands coraux : des blocs pleins de cinq couleurs, sur une même matière poreuse ; bois d'épave.
for (const [n, t] of [['coral_block_red', [1.06, 0.44, 0.4]], ['coral_block_orange', [1.1, 0.62, 0.26]], ['coral_block_purple', [0.78, 0.4, 0.94]], ['coral_block_yellow', [1.1, 0.94, 0.42]], ['coral_block_blue', [0.4, 0.8, 0.98]]]) cube(n, 'coral', 0.9, 'rock', { tint: t });
cube('wreck_planks', 'planks_wreck', 0.8, 'wood');
// Patrons médiévaux : cloche, chaîne, horloge, croix, drapeau, cuves, peaux, chevalet de sciage, billot.
for (const [n, h, p] of [['wall_clock', 0.4, {}], ['hides', 0.3, {}], ['sawhorse', 0.6, { solid: true }]]) turner(n, h, 'wood', p);
defs.push(['bell', 'deco', null, 0.8, { model: 'bell', cat: 'rock' }], ['chain', 'deco', null, 0.5, { model: 'chain', cat: 'rock' }], ['cross', 'deco', null, 0.6, { model: 'cross', cat: 'rock' }], ['flag', 'deco', null, 0.3, { model: 'flag', cat: 'wood' }],
  ['tanning_vat', 'deco', null, 1.5, { model: 'tanning_vat', solid: true, cat: 'rock' }], ['lime_vat', 'deco', null, 1.5, { model: 'lime_vat', solid: true, cat: 'rock' }], ['chopping_block', 'deco', null, 0.8, { model: 'chopping_block', solid: true, cat: 'wood' }]);
// Refonte des villages : charrette, abreuvoir, râtelier d'outils des champs (orientables), tas de charbon de bois.
for (const [n, h, p] of [['cart', 0.8, { solid: true }], ['trough', 0.6, { solid: true }], ['tool_rack', 0.4, {}]]) turner(n, h, 'wood', p);
defs.push(['coal_heap', 'deco', null, 0.6, { model: 'coal_heap', cat: 'rock', drop: 'charcoal' }]);
// Port de pêche : filets, séchoirs, nasses, bittes, bouées, ancre, avirons, garde-corps de corde, voiles, fanion.
for (const [n, h, p] of [['fishing_net', 0.2, {}], ['fish_rack', 0.5, {}], ['anchor', 1.5, {}], ['oars', 0.4, {}], ['rope_rail', 0.5, { solid: true }], ['sail', 0.2, {}], ['boat_bench', 0.4, {}]]) turner(n, h, 'wood', p);
for (const [n, h, p] of [['creel', 0.3, {}], ['mooring_post', 1.0, { solid: true }], ['buoy', 0.3, {}], ['net_pile', 0.2, {}], ['pennant', 0.3, {}], ['fish_crate', 0.5, {}]]) defs.push([n, 'deco', null, h, { model: n, cat: 'wood', ...p }]);

// Grottes karstiques : la calcite des concrétions, et les pointes des stalactites (vers le bas) et des stalagmites (vers le haut),
// trois épaisseurs de la base à la pointe : une vraie géométrie, avec ses collisions, qui se casse et rend de la calcite.
cube('flowstone', 'flowstone', 1.3, 'rock');
for (const d of ['down', 'up']) for (const k of [0, 1, 2]) defs.push([`dripstone_${d}_${k}`, 'deco', null, 0.8, { model: 'dripstone', solid: true, cat: 'rock', drop: 'flowstone' }]);

// Les grottes : roche volcanique, cristaux, abysses, champignons géants, glace bleue. La lave est un cube qu'on traverse,
// qui éclaire et qui brûle ; le magma est une croûte où rougeoient des fissures.
cube('basalt', 'basalt', 1.8, 'rock'); cube('obsidian', 'obsidian', 6.0, 'rock'); cube('lava', 'lava', 100.0, 'liquid', { solid: false, light: 15, drop: null }); cube('magma', 'magma', 1.6, 'rock', { light: 9 });
for (const c of ['violet', 'blue', 'pink', 'white']) cube(`crystal_${c}`, `crystal_${c}`, 1.2, 'rock');
cube('abyss_rock', 'abyss_rock', 2.2, 'rock'); cube('glow_moss', 'glow_moss', 0.6, 'terrain'); cube('mycelium', ['mycelium', 'dirt', 'mycelium'], 0.6, 'terrain');
cube('mushroom_stem', 'mushroom_stem', 0.6, 'wood'); for (const c of ['red', 'violet', 'blue']) cube(`mushroom_cap_${c}`, `cap_${c}`, 0.5, 'wood'); cube('mushroom_gills', 'gills', 0.4, 'wood', { light: 10 });
cube('ice_blue', 'ice_blue', 0.8, 'terrain');
// Poutres fines en rondin (section de 0,4 bloc), dans l'écorce et le bois de bout de leur essence : droites (debout, en long
// selon x ou z), en diagonale (une jambe de force qui monte vers son sens) et en angle (un coude, bras vers le bas pour le haut
// d'un cadre, vers le haut pour le pied). Chaque forme rend la poutre de base qu'on a posée.
for (const sp of ['oak', 'birch', 'beech', 'spruce', 'acacia']) {
  for (const a of ['', '_x', '_z']) defs.push([`${sp}_post${a}`, 'deco', null, 0.8, { model: 'post', solid: true, cat: 'wood', drop: `${sp}_post` }]);
  for (const f of ['', '_1', '_2', '_3']) defs.push([`${sp}_post_diag${f}`, 'deco', null, 0.8, { model: 'post', solid: true, cat: 'wood', drop: `${sp}_post_diag` }]);
  for (const f of ['', '_1']) defs.push([`${sp}_post_diag_flat${f}`, 'deco', null, 0.8, { model: 'post', solid: true, cat: 'wood', drop: `${sp}_post_diag` }]); // à plat : la diagonale d'un plancher ou d'un plafond
  for (const t of ['', '_top']) for (const f of ['', '_1', '_2', '_3']) defs.push([`${sp}_post_angle${t}${f}`, 'deco', null, 0.8, { model: 'post', solid: true, cat: 'wood', drop: `${sp}_post_angle` }]);
}
// Pointes (stalactites vers le bas, stalagmites vers le haut) de chaque roche de grotte : la forme est celle des concrétions.
for (const m of ['stone', 'ice', 'basalt', 'sandstone', 'crystal_violet', 'crystal_blue', 'crystal_pink', 'crystal_white']) for (const d of ['down', 'up']) for (const k of [0, 1, 2])
  defs.push([`${m}_point_${d}_${k}`, 'deco', null, 0.8, { model: 'dripstone', solid: true, cat: 'rock', drop: m }]);
// Le plant de chêne que replantent les bûcherons du village (il devient un jeune chêne au bout de quelques jours).
defs.push(['sapling', 'deco', null, 0.05, { model: 'sapling', cat: 'plant' }]);
// Tombes : stèle de pierre et croix de bois (cimetières abandonnés).
turner('gravestone', 1.2, 'rock', { solid: true }); turner('grave_cross', 0.6, 'wood', { solid: true });
// Les roches brutes se taillent aussi : dalle (basse, haute), escalier (quatre sens, à l'endroit, renversé), dalle debout.
for (const [m, h] of [['stone', 1.3], ['limestone', 1.2], ['granite', 1.6], ['sandstone', 1.0]]) {
  for (const t of ['', '_top']) defs.push([`${m}_slab${t}`, 'deco', null, h * 0.6, { model: 'slab', solid: true, cat: 'rock', drop: `${m}_slab` }]);
  for (const t of ['', '_top']) for (const f of ['', '_1', '_2', '_3']) defs.push([`${m}_stairs${t}${f}`, 'deco', null, h, { model: 'stairs', solid: true, cat: 'rock', drop: `${m}_stairs` }]);
  for (const f of ['', '_1', '_2', '_3']) defs.push([`${m}_vslab${f}`, 'deco', null, h * 0.6, { model: 'slab', solid: true, cat: 'rock', drop: `${m}_vslab` }]);
}
// Lianes lumineuses (turquoise), racines qui percent les voûtes, rails des vieilles mines (dans les deux sens).
// Toile d'araignée (on la traverse, engluée : elle ralentit ; coupée, elle rend sa soie) et bocal à scarabée (une lanterne vivante).
defs.push(['cobweb', 'deco', null, 0.3, { model: 'cobweb', cat: 'foliage', drop: 'silk' }], ['glow_jar', 'deco', null, 0.3, { model: 'glow_jar', solid: true, light: 9, cat: 'light', drop: 'glow_jar' }]);
defs.push(['glow_vine', 'deco', null, 0.05, { model: 'glow_vine', cat: 'foliage', drop: 'glow_vine' }], ['roots', 'deco', null, 0.1, { model: 'roots', cat: 'foliage', drop: 'stick' }],
  ['rail_x', 'deco', null, 0.6, { model: 'rail', cat: 'wood', drop: 'rail' }], ['rail_z', 'deco', null, 0.6, { model: 'rail', cat: 'wood', drop: 'rail' }]);

// Les barreaux de fer tournent comme un meuble (une grille qui court selon z : la herse d'une porte orientée nord-sud).
for (const f of ['@1', '@2', '@3']) defs.push([`iron_bars${f}`, 'deco', null, 1.5, { model: 'iron_bars', solid: true, cat: 'rock', drop: 'iron_bars' }]);
// Mécanismes des donjons : le levier contre un mur (levé ou abaissé), la dalle à pression (enfoncée quand on marche dessus, ou
// qu'un bloc la charge), les pics (sortis ou rentrés), le bloc à pousser, le sol qui s'effondre, le lance-fléchettes.
for (const f of ['', '@1', '@2', '@3']) defs.push([`lever${f}`, 'deco', null, 0.8, { model: 'lever', solid: false, cat: 'wood', drop: 'lever' }], [`lever_on${f}`, 'deco', null, 0.8, { model: 'lever_on', solid: false, cat: 'wood', drop: 'lever' }]);
cube('pressure_plate', 'chiseled', 1.6, 'rock', { tint: [0.95, 0.82, 0.58] }); cube('pressure_plate_on', 'chiseled', 1.6, 'rock', { tint: [0.62, 0.52, 0.36], drop: 'pressure_plate' });
cube('push_block', 'ashlar', 2.5, 'rock', { tint: [0.78, 0.86, 1.05] }); cube('crumbling_floor', 'fieldstone', 0.4, 'rock', { tint: [0.82, 0.72, 0.6] }); defs.push(['dart_trap', 'deco', null, 2.0, { model: 'dart_trap', solid: true, cat: 'rock', drop: 'dart_trap' }]); // un bloc de pierre au masque grimaçant : par sa bouche, trois fléchettes
defs.push(['spikes', 'deco', null, 1.2, { model: 'spikes', solid: false, cat: 'rock', drop: 'spikes' }], ['spikes_down', 'deco', null, 1.2, { model: 'spikes_down', solid: false, cat: 'rock', drop: 'spikes' }]);
// L'architecture ancestrale des donjons : colonne cannelée (base, fût, chapiteau), urne funéraire et brasier sur pied (sans
// sens), puis les pièces orientées : statue de gardien (deux blocs), sarcophage à gisant (deux blocs), bas-relief, linteau, autel.
for (const [n, h, p] of [['column_base', 2.0, {}], ['column_shaft', 2.0, {}], ['column_capital', 2.0, {}], ['funeral_urn', 1.2, {}], ['brazier_stand', 1.6, { light: 14 }]]) defs.push([n, 'deco', null, h, { model: n, solid: true, cat: 'rock', drop: n, ...p }]);
// Le Temple du Soleil : le miroir d'or tournant (quatre sens), le disque solaire, le réceptacle (éteint, embrasé), le rayon (en z, en x).
for (const f of ['', '@1', '@2', '@3']) { defs.push([`sun_mirror${f}`, 'deco', null, 3.0, { model: 'sun_mirror', solid: true, cat: 'rock', drop: 'stone' }]); defs.push([`sun_disc${f}`, 'deco', null, 3.0, { model: 'sun_disc', solid: true, cat: 'rock', drop: 'stone', light: 9 }]);
  defs.push([`sun_receptor${f}`, 'deco', null, 3.0, { model: 'sun_receptor', solid: true, cat: 'rock', drop: 'stone' }]); defs.push([`sun_receptor_on${f}`, 'deco', null, 3.0, { model: 'sun_receptor_on', solid: true, cat: 'rock', drop: 'stone', light: 13 }]); }
for (const f of ['', '@1', '@2', '@3']) defs.push([`light_beam${f}`, 'deco', null, 0.0, { model: 'light_beam', cat: 'light', light: 11, drop: 'stone' }]);
defs.push(['great_chain', 'deco', null, 3.0, { model: 'great_chain', solid: true, cat: 'rock', drop: 'iron_ingot' }]);
for (const f of ['', '@1', '@2', '@3']) defs.push([`ossuary_wall${f}`, 'deco', null, 2.0, { model: 'ossuary_wall', solid: true, cat: 'rock', drop: 'bone' }]); defs.push(['bone_pile', 'deco', null, 0.4, { model: 'bone_pile', cat: 'rock', drop: 'bone' }]); // les Catacombes des Rois : murs de crânes, tas d'ossements
for (const f of ['', '@1', '@2', '@3']) for (const [n, drop] of [['statue_base', 'stone'], ['statue_top', 'stone'], ['tomb_head', 'stone'], ['tomb_foot', 'stone'], ['wall_relief', 'wall_relief'], ['lintel', 'lintel'], ['altar', 'altar']]) defs.push([`${n}${f}`, 'deco', null, 2.2, { model: n, solid: true, cat: 'rock', drop }]);
// la Tour de l'Horloge : le laiton des rouages (clair, sombre) et l'émail du cadran
cube('brass', 'marble', 2.5, 'rock', { tint: [0.98, 0.74, 0.32], drop: 'iron_ingot' }); cube('brass_dark', 'polished_stone', 2.5, 'rock', { tint: [0.86, 0.58, 0.26], drop: 'iron_ingot' }); cube('clock_face', 'marble', 1.8, 'rock', { tint: [1.0, 0.95, 0.84], drop: 'marble' });
// l'Observatoire céleste : l'étoile allumée, l'étoile éteinte, la pierre de nuit du dôme
cube('star_lit', 'marble', 2.0, 'rock', { tint: [1.0, 0.94, 0.62], light: 13, drop: 'marble' }); cube('star_dark', 'polished_stone', 2.0, 'rock', { tint: [0.32, 0.36, 0.6], drop: 'stone' }); cube('night_stone', 'polished_stone', 2.0, 'rock', { tint: [0.24, 0.27, 0.5], drop: 'stone' });
// la Serre empoisonnée : la liane vivante (ligneuse, verte)
cube('liana', 'bark_oak', 0.8, 'wood', { tint: [0.62, 0.95, 0.45], drop: 'stick' });
// l'Épave du navire-fantôme : le canon (sa culasse de fonte noire)
cube('cannon', 'iron_plate', 3.0, 'rock', { tint: [0.42, 0.42, 0.45], drop: 'iron_ingot' });
// la Mine des nains : le wagonnet (sa caisse de fer rouillé)
cube('minecart', 'iron_plate', 2.0, 'rock', { tint: [0.62, 0.42, 0.3], drop: 'iron_ingot' });
// le Tombeau du Pharaon : l'idole d'or qui luit sur son socle, le rocher roulant, les murs peints, le mur fragile
cube('gold_idol', 'marble', 1.5, 'rock', { tint: [1.0, 0.8, 0.28], light: 8, drop: 'sandstone' }); cube('boulder', 'cobble', 4.0, 'rock', { tint: [0.78, 0.7, 0.58], drop: 'cobblestone' });
cube('painted_blue', 'sandstone', 2.0, 'rock', { tint: [0.42, 0.6, 0.95], drop: 'sandstone' }); cube('painted_red', 'sandstone', 2.0, 'rock', { tint: [0.95, 0.5, 0.36], drop: 'sandstone' }); cube('painted_green', 'sandstone', 2.0, 'rock', { tint: [0.5, 0.78, 0.55], drop: 'sandstone' });
cube('cracked_wall', 'cobble', 1.0, 'rock', { tint: [0.98, 0.88, 0.68], drop: 'cobblestone' });
// Le catalogue des bâtisseurs : balustrades, garde-corps, palissade, portillon, jardinière, auvents, lanterne murale, fenêtre cintrée,
// console, souche de cheminée, arc de pierre, treillis fleuri, descente d'eau, enseigne ; et quatre vitraux de couleur.
for (const [n, h, cat, p] of [['balustrade_stone', 1.6, 'rock', { solid: true }], ['balustrade_wood', 0.6, 'wood', { solid: true }], ['iron_railing', 2.0, 'rock', { solid: true }], ['picket_fence', 0.6, 'wood', { solid: true }],
  ['garden_gate', 0.6, 'wood', { solid: true }], ['flower_box', 0.5, 'wood', {}], ['awning_red', 0.4, 'wood', {}], ['awning_blue', 0.4, 'wood', {}], ['wall_lantern', 0.5, 'light', { light: 13 }],
  ['window_arched', 1.6, 'rock', { solid: true }], ['corbel', 1.6, 'rock', { solid: true }], ['stone_arch', 1.6, 'rock', { solid: true }], ['lattice_roses', 0.4, 'wood', {}],
  ['drainpipe', 0.8, 'rock', {}], ['hanging_sign', 0.6, 'wood', {}]]) turner(n, h, cat, p);
deco('chimney_pot', 1.6, 'rock', { solid: true }); deco('cairn', 1.4, 'rock', { solid: true }); turner('shelf', 0.6, 'wood', { solid: true });
// Le mobilier des civilisations : le désert, la côte, la montagne viking, le médiéval.
for (const [n, h, cat, p] of [['sedari', 0.5, 'wood', { solid: true }], ['tray_table', 0.8, 'rock', { solid: true }], ['mashrabiya', 0.5, 'wood', {}], ['sea_chest', 0.8, 'wood', { solid: true }], ['ship_wheel', 0.6, 'wood', {}],
  ['fur_bench', 0.6, 'wood', { solid: true }], ['rune_chest', 0.8, 'wood', { solid: true }], ['round_shield', 0.6, 'wood', {}], ['antlers', 0.4, 'wood', {}], ['wardrobe', 0.8, 'wood', { solid: true }],
  ['dresser', 0.8, 'wood', { solid: true }], ['writing_desk', 0.6, 'wood', { solid: true }], ['wine_rack', 0.8, 'wood', { solid: true }]]) turner(n, h, cat, p);
deco('pouf', 0.3, 'wood', { solid: true }); deco('moroccan_lantern', 0.5, 'light', { light: 13 }); deco('berber_rug', 0.2, 'wood', {}); deco('storm_lantern', 0.5, 'light', { light: 12 }); deco('rope_coil', 0.3, 'wood', {}); deco('long_hearth', 1.2, 'light', { light: 14 });
for (const [n, t] of [['stained_glass_blue', [0.55, 0.7, 1.15]], ['stained_glass_red', [1.2, 0.55, 0.5]], ['stained_glass_green', [0.6, 1.1, 0.6]], ['stained_glass_amber', [1.2, 0.95, 0.45]]]) cube(n, 'stained_glass', 0.5, 'rock', { tint: t });
// Aethéria : le marbre aethérien (plus blanc), sa pierre sculptée et ses formes ; l'or ancien en formes (escaliers, dalles,
// dalles verticales, pentes de toit) pour des corniches, des toits et des coupoles en relief ; un verre d'Éther lumineux.
cube('aether_marble', 'marble', 1.8, 'rock', { tint: [0.97, 0.95, 0.92] }); cube('aether_carved', 'chiseled', 1.8, 'rock', { tint: [1.0, 0.94, 0.84] });
forms('aether_marble', 1.8, 'rock'); forms('brass', 2.5, 'rock'); slopes('brass', 2.5, 'rock'); slopes('aether_marble', 1.8, 'rock');
cube('aether_glass', 'aether_pane', 0.5, 'rock');
// Aethéria, les maisons des planches de patrons : une glycine (feuillage mauve qui retombe), des tuiles d'émail bleu (coupoles, toits)
defs.push(['wisteria_leaves', 'leaf', ['leaf_cherry', 'leaf_cherry', 'leaf_cherry'], 0.12, { cat: 'foliage', drop: null, tint: [0.78, 0.62, 1.35] }]);
cube('aether_blue', 'marble', 1.8, 'rock', { tint: [0.42, 0.6, 1.2] }); slopes('aether_blue', 1.8, 'rock');
// Aethéria, l'Antiquité et l'avenir : l'or ancien poli (corniches, faîtes, coupoles), l'alliage aethérien aux joints de
// lumière (toits et flèches), le marbre runique (une frise d'Éther qui luit), la bannière violette des planches.
cube('aether_gold', 'aether_gold', 2.5, 'rock'); forms('aether_gold', 2.5, 'rock'); slopes('aether_gold', 2.5, 'rock');
cube('aether_alloy', 'aether_alloy', 3.0, 'rock'); forms('aether_alloy', 3.0, 'rock'); slopes('aether_alloy', 3.0, 'rock');
cube('aether_rune', 'aether_rune', 1.8, 'rock', { light: 6 });
// Les variantes de l'alliage : des joints de lumière en diagonales, en chevrons, en losanges, en circuits.
for (const k of ['diag', 'chevron', 'lattice', 'circuit']) cube(`aether_alloy_${k}`, `aether_alloy_${k}`, 3.0, 'rock', { light: 3 });
turner('banner_violet', 0.2, 'wood', {});
// La lave qui coule (ajoutée à la fin : les identifiants sont stables) : sept niveaux, comme l'eau, du plus mince au plus haut.
for (let k = 1; k <= 7; k++) cube(`lava_${k}`, 'lava', 100.0, 'liquid', { solid: false, light: 15, drop: null, opaque: false });
// La capitale d'Aethéria d'après les planches du catalogue (B01 à B50) : des tuiles bleues, violettes et vert d'eau (en
// formes et en pentes de toit), des volets peints, des auvents de toile violette, verte et vert d'eau, un tapis violet.
for (const [n, t] of [['roof_tiles_blue', [0.55, 0.68, 1.35]], ['roof_tiles_violet', [0.9, 0.6, 1.3]], ['roof_tiles_teal', [0.5, 1.05, 1.0]]]) { cube(n, 'slate', 0.9, 'rock', { tint: t }); forms(n, 0.9, 'rock'); slopes(n, 0.9, 'rock'); }
for (const n of ['shutter_blue', 'shutter_green', 'shutter_red', 'awning_violet', 'awning_green', 'awning_teal']) turner(n, 0.5, 'wood', {});
deco('carpet_violet', 0.2, 'wood', {});
// Les pièces fines du bâtisseur, pour le relief des façades : la couche d'un quart (sill), la plaque debout d'un quart
// (cladding), la barre d'un demi sur un demi (moulding, la « demi-demi-dalle »), la baguette d'un quart sur un quart (fillet),
// le pilastre, la chaîne d'angle (quoin), le dé d'un demi-bloc (nub) et la colonnette. La géométrie est dans shapes.rs.
const fines = (n, h, cat) => {
  const add = (k, d, hh) => defs.push([k, 'deco', null, hh, { model: 'slab', solid: true, cat, drop: d }]);
  for (const t of ['', '_top']) add(`${n}_sill${t}`, `${n}_sill`, h * 0.3);
  for (const f of ['', '_1', '_2', '_3']) { add(`${n}_cladding${f}`, `${n}_cladding`, h * 0.3); add(`${n}_pilaster${f}`, `${n}_pilaster`, h * 0.3); add(`${n}_quoin${f}`, `${n}_quoin`, h * 0.4); }
  for (const t of ['', '_top']) for (const f of ['', '_1', '_2', '_3']) { add(`${n}_moulding${t}${f}`, `${n}_moulding`, h * 0.3); add(`${n}_fillet${t}${f}`, `${n}_fillet`, h * 0.2); add(`${n}_nub${t}${f}`, `${n}_nub`, h * 0.2); }
  add(`${n}_column`, `${n}_column`, h * 0.4);
};
for (const [n, h, c] of [['limestone_masonry', 1.6, 'rock'], ['limestone', 1.4, 'rock'], ['sandstone', 1.3, 'rock'], ['marble', 1.8, 'rock'], ['ashlar', 1.6, 'rock'], ['polished_stone', 1.6, 'rock'], ['plaster', 0.7, 'rock'], ['stone_bricks', 1.5, 'rock'], ['aether_marble', 1.8, 'rock'], ['planks', 0.8, 'wood'], ['planks_dark', 0.8, 'wood']]) fines(n, h, c);
// La palette officielle de la capitale (prompt maître, § 27) : marbre ivoire, veiné, poli, sculpté (frise), bronze antique ;
// leurs formes et leurs pièces fines, et celles de l'or (corniches et filets dorés).
cube('marble_ivory', 'marble', 1.8, 'rock', { tint: [1.0, 0.93, 0.8] }); cube('marble_veined', 'marble_veined', 1.8, 'rock'); cube('marble_polished', 'marble_polished', 1.8, 'rock'); cube('marble_frieze', 'marble_frieze', 1.8, 'rock'); cube('bronze', 'bronze', 2.5, 'rock');
for (const n of ['marble_ivory', 'marble_veined', 'marble_polished', 'bronze']) { forms(n, 1.8, 'rock'); fines(n, 1.8, 'rock'); } fines('aether_gold', 2.5, 'rock');
// La fenêtre éclairée : le cadre de la fenêtre et une vitre chaude, légèrement lumineuse, qui éclaire un peu la pièce et la façade.
defs.push(['window_lit', 'deco', null, 0.5, { model: 'window', solid: true, cat: 'wood', drop: 'window_lit', light: 6 }], ['window_lit_x', 'deco', null, 0.5, { model: 'window', solid: true, cat: 'wood', drop: 'window_lit', light: 6 }]);
// L'or patiné de la capitale : plus sourd que l'or aethérien, pour les corniches, filets et chaînes d'angle.
cube('gold_patina', 'gold_patina', 2.5, 'rock'); forms('gold_patina', 2.5, 'rock'); fines('gold_patina', 2.5, 'rock');
// Les rives blanches des toits (bordures des pignons) : des pentes de marbre, de marbre ivoire et de calcaire.
for (const n of ['marble', 'marble_ivory', 'limestone']) slopes(n, 1.6, 'rock');
// Le verre des coupoles savantes (académie, observatoire) : un bleu clair et lumineux de ciel, en carreaux sertis.
cube('dome_glass', 'dome_glass', 0.5, 'rock');
// Les côtes d'or des coupoles et les toits de pierre en gradins (mausolée) : des pentes d'or patiné et de pierre taillée.
slopes('gold_patina', 2.5, 'rock'); slopes('stone_bricks', 1.5, 'rock');
// La verrière : du vrai verre, transparent ; on n'en voit que le fin cadre d'or des carreaux, sur les faces qui donnent
// dehors (les carreaux voisins se fondent en un seul vitrage).
defs.push(['verriere', 'deco', null, 0.5, { model: 'verriere', solid: true, cat: 'rock' }]);
// Les carreaux en pente qui adoucissent les marches d'une voûte de verre (le chiffre : le sens où elle monte, comme les pentes).
for (const f of [0, 1, 2, 3]) defs.push([`verriere_pente_${f}`, 'deco', null, 0.5, { model: 'verriere_pente', solid: true, cat: 'rock', drop: 'verriere' }]);
// La roche du dessous des îles d'Aethéria, veinée d'Éther qui luit.
cube('aether_vein', 'aether_vein', 2.0, 'rock', { light: 4 });
// Le grès ocre mat des rives de toit (maisons et ateliers de la capitale), et ses formes.
cube('ochre_sandstone', 'ochre_sandstone', 1.5, 'rock'); forms('ochre_sandstone', 1.5, 'rock'); slopes('ochre_sandstone', 1.5, 'rock');
// Les essences (ajoutées à la fin : les identifiants sont stables). Chaque bois donne ses planches ; ce qu'on bâtit et ce
// qu'on meuble en planches existe dans chaque bois : « bouleau_porte », « birch_planks_slab »… La porte, la trappe, le
// volet, la clôture, la barrière, le portillon, la balustrade, le coffre et les meubles de bois gardent leur modèle ; le
// mailleur leur donne la texture et la couleur de l'essence (engine/core/src/bois.rs). Le chêne reste le bloc d'origine.
{
  const FAMILLES = [/^door(_\d{3})?$/, /^trapdoor(_open)?(_\d)?$/, /^shutter(_open)?(_\d)?$/, /^fence$/, /^chest(_open)?(@\d)?$/,
    /^(garden_gate|picket_fence|balustrade_wood|chair|bench|armchair|cupboard|wardrobe|dresser|writing_desk|wine_rack|shelf|sawhorse)(@\d)?$/, /^(table|round_table|stool)$/];
  const modeles = defs.filter((d) => FAMILLES.some((r) => r.test(d[0])));
  for (const [w, pl, mat] of [['birch', 'birch_planks', 'planks_birch'], ['spruce', 'spruce_planks', 'planks_spruce'], ['beech', 'beech_planks', 'planks_beech'], ['acacia', 'acacia_planks', 'planks_acacia'], ['palm', 'palm_planks', 'planks_palm'], ['dead', 'dead_planks', 'planks_dead']]) {
    if (!defs.some((d) => d[0] === pl)) cube(pl, mat, 0.8, 'wood');
    forms(pl, 0.8, 'wood'); slopes(pl, 0.8, 'wood'); fines(pl, 0.8, 'wood');
    for (const [n, sh, m, h, p] of modeles) { const q = { ...p }; const d = p.drop === undefined ? n : p.drop; q.drop = d === null ? null : d === 'planks' ? pl : `${w}_${d}`; defs.push([`${w}_${n}`, sh, m, h, q]); }
  }
}
// Le coffre légendaire : jamais fabriqué, il apparaît là où tombe un boss, avec son butin. Bois sombre, ferrures d'or,
// gemmes aux coins, une serrure de runes qui luit ; ouvert, son fond rayonne.
defs.push(['legendary_chest', 'deco', null, 2.5, { model: 'legendary_chest', solid: true, cat: 'wood', light: 7 }], ['legendary_chest_open', 'deco', null, 2.5, { model: 'legendary_chest_open', solid: true, cat: 'wood', light: 11, drop: 'legendary_chest' }]);
for (const f of ['@1', '@2', '@3']) defs.push([`legendary_chest${f}`, 'deco', null, 2.5, { model: 'legendary_chest', solid: true, cat: 'wood', light: 7, drop: 'legendary_chest' }], [`legendary_chest_open${f}`, 'deco', null, 2.5, { model: 'legendary_chest_open', solid: true, cat: 'wood', light: 11, drop: 'legendary_chest' }]);
// Le coffre d'Éther : d'obsidienne, cerclé d'alliage aethérien, un œil d'Éther pour serrure. Tous les coffres d'Éther
// ouvrent sur la même réserve, où qu'ils soient posés (le monde d'en bas, Aethéria).
defs.push(['ether_chest', 'deco', null, 3.0, { model: 'ether_chest', solid: true, cat: 'rock', light: 6 }], ['ether_chest_open', 'deco', null, 3.0, { model: 'ether_chest_open', solid: true, cat: 'rock', light: 10, drop: 'ether_chest' }]);
for (const f of ['@1', '@2', '@3']) defs.push([`ether_chest${f}`, 'deco', null, 3.0, { model: 'ether_chest', solid: true, cat: 'rock', light: 6, drop: 'ether_chest' }], [`ether_chest_open${f}`, 'deco', null, 3.0, { model: 'ether_chest_open', solid: true, cat: 'rock', light: 10, drop: 'ether_chest' }]);
export const BLOCKS = defs.map(([name, shape, mats, hardness, p], id) => ({
  id, name, shape, hardness,
  faces: mats ? mats.map(matLayer) : null,
  // Matériau par direction [X, Y+, Y-, Z], et sens du fil : 0 libre, 1 tourné d'un quart, 2 fixe.
  dirFaces: !mats ? null : p.axis === 'x' || p.axis === 'z' ? [mats[1], mats[0], mats[0], mats[2]].map(matLayer) : [mats[1], mats[0], mats[2], mats[1]].map(matLayer),
  grain: (p.axis === 'x' ? [0, 1, 1, 1] : p.axis === 'z' ? [1, 2, 2, 0] : p.axis === 'pz' ? [0, 1, 1, 0] : p.axis === 'py' ? [1, 0, 0, 1] : name.endsWith('planks') ? [0, 2, 2, 0] : [0, 0, 0, 0]).map((g) => g + (p.clean ? 4 : 0)),
  solid: p.solid === false ? false : shape === 'cube' || shape === 'leaf' || !!p.solid,
  opaque: shape === 'cube' && p.opaque !== false && name !== 'lava', // la lave se dessine à part : sa surface est plus basse
  light: p.light || 0,
  tint: p.tint || [1, 1, 1],
  model: p.model || null,
  cat: p.cat || 'decor',
  drop: p.drop === undefined ? name : p.drop,
}));
export const B = Object.fromEntries(BLOCKS.map((b) => [b.name, b.id]));

// Tables plates, pour les boucles critiques.
export const IS_SOLID = Uint8Array.from(BLOCKS.map((b) => (b.solid ? 1 : 0)));
export const IS_OPAQUE = Uint8Array.from(BLOCKS.map((b) => (b.opaque ? 1 : 0)));
export const IS_LEAF = Uint8Array.from(BLOCKS.map((b) => (b.shape === 'leaf' ? 1 : 0)));
export const IS_DECO = Uint8Array.from(BLOCKS.map((b) => (b.shape === 'deco' ? 1 : 0)));
export const EMIT = Uint8Array.from(BLOCKS.map((b) => b.light));

// Orientation : les bois suivent la direction donnée, verticale dès qu'elle s'écarte assez de l'horizon.
// Blocs orientables, par axe x, y, z.
const ORIENT = { oak_hollow: ['oak_hollow_x', 'oak_hollow', 'oak_hollow_z'], spruce_hollow: ['spruce_hollow_x', 'spruce_hollow', 'spruce_hollow_z'], dead_hollow: ['dead_hollow_x', 'dead_hollow', 'dead_hollow_z'], acacia_log: ['acacia_log_x', 'acacia_log', 'acacia_log_z'], dead_log: ['dead_log_x', 'dead_log', 'dead_log_z'], spruce_log: ['spruce_log_x', 'spruce_log', 'spruce_log_z'], oak_log: ['oak_log_x', 'oak_log', 'oak_log_z'], birch_log: ['birch_log_x', 'birch_log', 'birch_log_z'], beech_log: ['beech_log_x', 'beech_log', 'beech_log_z'], planks: ['planks', 'planks_y', 'planks_z'] };
export const canOrient = (id) => !!ORIENT[BLOCKS[id].name];
export const axisOf = (id) => { const n = BLOCKS[id].name; for (const k in ORIENT) { const i = ORIENT[k].indexOf(n); if (i >= 0) return 'xyz'[i]; } return null; };
export const MODES = ['selon le regard', 'debout', 'dans le sens du regard', 'en travers du regard'];
// Axe du bloc selon le regard (vecteur unitaire). `prev` évite de basculer sans arrêt quand on vise juste entre deux directions.
export function gazeAxis(dx, dy, dz, mode = 0, prev = null) {
  const ax = Math.abs(dx), az = Math.abs(dz);
  let h = ax >= az ? 'x' : 'z';
  if (prev === 'x' && ax * 1.25 > az) h = 'x'; else if (prev === 'z' && az * 1.25 > ax) h = 'z';
  if (mode === 1) return 'y';
  if (mode === 2) return h;
  if (mode === 3) return h === 'x' ? 'z' : 'x';
  return Math.abs(dy) > (prev === 'y' ? 0.74 : 0.84) ? 'y' : h; // au-delà d'environ 57° vers le haut ou le bas, le bloc se dresse
}
export function orientedBlock(id, axis) { const v = ORIENT[BLOCKS[id].name]; return v ? B[v['xyz'.indexOf(axis)]] : id; }
