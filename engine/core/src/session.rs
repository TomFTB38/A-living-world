//! La partie en cours : joueur, monde, visée, casse et pose, sons, caméra. La survie, l'inventaire, le craft
//! et la sauvegarde sont dans play.rs. Aucun lien avec la fenêtre ou le rendu.
use crate::actors::{Anim, AnimIn, Draw, Models};
use crate::audio::Allure;
use crate::audio::{intensite_combat, pick_mood, Situation, SoundScape};
use crate::blocks::*;
use crate::data::def;
use crate::fauna::{Ev, Fauna};
use crate::felling::{Fall, Tree};
use crate::flow::Flow;
use crate::gen::WorldGen;
use crate::player::{Input, Player, Voxels};
use crate::stream::{Preset, Streamer};
use crate::survival::*;
use crate::weather::Weather;
use std::collections::{HashMap, HashSet};

pub const INV_SIZE: usize = 36; pub const STACK: u32 = 99; pub const CHEST_SIZE: usize = 27;
/// La clé, dans la carte des coffres, de la réserve commune à tous les coffres d'Éther (aucune case du monde n'est là).
pub const RESERVE_ETHER: [i32; 3] = [i32::MIN, i32::MIN, i32::MIN];
/// Cases de l'écran d'inventaire : le sac (0 à 35), le coffre ouvert (36 à 89, la seconde moitié pour le coffre voisin), l'équipement (90 à 95).
/// Deux coffres côte à côte s'ouvrent ensemble : un grand coffre de deux fois vingt-sept cases.
pub const CHEST_VIEW: usize = 2 * CHEST_SIZE;
pub const CHEST0: usize = INV_SIZE; pub const EQUIP0: usize = INV_SIZE + CHEST_VIEW; pub const SLOTS_ALL: usize = EQUIP0 + 6; /** la case de l'atelier de taille : le bloc qu'on y pose pour en tirer ses variantes */ pub const CUT0: usize = SLOTS_ALL; /** four et feu de camp : la case du matériau, puis celle du combustible */ pub const COOK0: usize = SLOTS_ALL + 1; pub const FUEL0: usize = SLOTS_ALL + 2;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Item { pub id: &'static str, pub label: &'static str, pub block: Option<crate::blocks::Id>, pub tool: Option<&'static str> }
/// Tous les objets, dans l'ordre du fichier de données (c'est aussi l'ordre des icônes).
pub fn order() -> &'static [&'static str] { &crate::data::db().order }
/// Onglets du catalogue créatif, un par catégorie d'objets.
pub fn tabs() -> &'static [(&'static str, Vec<&'static str>)] { &crate::data::db().tabs }
pub fn item(id: &str) -> Option<Item> { def(id).map(|d| Item { id: d.id, label: d.label, block: d.block, tool: d.tool.map(|t| t.kind) }) }
/// Une pile : l'objet, le nombre (aucun pour un outil, qui ne s'empile pas), l'usure d'un outil.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stack { pub item: &'static str, pub n: Option<u32>, pub wear: u32 }
impl Stack { pub fn new(item: &'static str, n: Option<u32>) -> Stack { Stack { item, n, wear: 0 } } }
#[derive(Clone, Copy, Debug)]
pub struct Target { pub x: i32, pub y: i32, pub z: i32, pub px: i32, pub py: i32, pub pz: i32, pub id: Id, /** le contour du bloc visé, dans sa case : le bord de son dessin */ pub bx: [f64; 6] }
/// Parcours de grille : premier bloc ciblable et case d'avant. Un bloc n'est touché que là où il est dessiné : on passe à côté
/// d'une poutre, au-dessus d'une dalle, entre les tiges d'une fleur, et le rayon continue vers ce qui est derrière.
pub fn raycast(w: &impl Voxels, o: [f64; 3], d: [f64; 3], max: f64, skip: &dyn Fn(i32, i32, i32, Id) -> bool) -> Option<(Target, f64)> {
    let (mut x, mut y, mut z) = (o[0].floor() as i32, o[1].floor() as i32, o[2].floor() as i32);
    let sg = |v: f64| if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 };
    let (sx, sy, sz) = (sg(d[0]), sg(d[1]), sg(d[2])); let (tdx, tdy, tdz) = ((1.0 / d[0]).abs(), (1.0 / d[1]).abs(), (1.0 / d[2]).abs());
    let side = |s: i32, c: i32, o: f64| if s > 0 { c as f64 + 1.0 - o } else { o - c as f64 };
    let (mut tx, mut ty, mut tz) = (side(sx, x, o[0]) * tdx, side(sy, y, o[1]) * tdy, side(sz, z, o[2]) * tdz);
    let (mut px, mut py, mut pz, mut t) = (x, y, z, 0.0);
    for _ in 0..80 {
        if t > max { break; }
        let b = w.get(x, y, z)?;
        if b > 0 && !is_water(b) && !skip(x, y, z, b) {
            let lo = [o[0] - x as f64, o[1] - y as f64, o[2] - z as f64];
            if let Some((th, bx)) = crate::shapes::ray_hit(w, x, y, z, b, lo, d) { if th <= max { return Some((Target { x, y, z, px, py, pz, id: b, bx }, th.max(t))); } }
        }
        px = x; py = y; pz = z;
        if tx < ty && tx < tz { x += sx; t = tx; tx += tdx; } else if ty < tz { y += sy; t = ty; ty += tdy; } else { z += sz; t = tz; tz += tdz; }
    }
    None
}
/// L'animal visé : un cerf ou une bête des biomes froids et secs, par son rang dans sa liste.
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Prey { Deer(usize), Wild(usize), Foe(usize) }
#[derive(Default, Clone, Copy)]
pub struct Actions { pub mine: bool, pub place: bool, pub guard: bool }
pub struct Session {
    /** Aethéria (la deuxième dimension) : d'où l'on vient, le dernier endroit sûr, les portes des ponts ouvertes */ pub aeth: crate::aetheria::State,
    /// La ligne du chat en cours de frappe (None : chat fermé) ; vitesse du temps (1 : une journée en 25 min) ; temps figé.
    pub chat: Option<String>, pub time_speed: f64, pub time_frozen: bool,
    pub world: Streamer, pub player: Player, pub inv: [Option<Stack>; INV_SIZE], pub sel: usize, pub creative: bool, pub target: Option<Target>, pub orient: u8, pub hour: f64, pub vit: [f64; 3], pub seed: i32, pub third: bool, pub cam_dist: f64, pub eye: [f64; 3], pub look: [f64; 3], pub anim: Anim, pub inv_open: bool, pub cursor: Option<Stack>, pub from: Option<usize>,
    pub(crate) mine_key: Option<(i32, i32, i32)>, pub mine_t: f64, pub(crate) cool: f64, axis: Option<char>, pub dirty: bool, pub tab: usize, /** catalogue créatif : première rangée affichée */ pub cat_row: usize,
    pub deep: f64, /** les bois autour du joueur (densité des arbres), lissés : une brume légère s'y attarde, où les rayons se dessinent */ pub woods: f64, pub taiga: f64, pub steppe: f64, pub desert: f64, pub highlands: f64, /** présence des hautes montagnes autour du joueur, lissée */ pub mountains: f64, /** part de mer autour du joueur, lissée */ pub sea: f64, /** mer chaude (récifs) plutôt que fraîche */ pub sea_warm: f64, /** grand large (océan profond) */ pub ocean: f64, pub(crate) glows: HashMap<(i32, i32), Vec<[i32; 4]>>, /** toutes les sources de lumière posées (torches, lanternes, feux…), par chunk : x, y, z, niveau */ pub(crate) lamps: HashMap<(i32, i32), Vec<[i32; 4]>>, scanned: HashSet<(i32, i32)>, pub fauna: Fauna, pub wild: crate::wild::Wild, /** créatures hostiles */ pub horde: crate::hostile::Horde, /** adaptation par région et par biome */ pub regions: HashMap<(i32, i32, u8), crate::hostile::Region>, /** le danger là où l'on est */ pub danger: crate::hostile::Danger, branch_t: f64, pub weather: Weather, pub sound: SoundScape, pub(crate) gen: WorldGen, pub elapsed: f64, pub hurt_at: f64, built: Vec<f64>, pub(crate) swing_t: f64, pub(crate) dig_t: f64, step_t: f64, inv_was: bool, /** éclats, poussière, gouttes, feuilles, fumée */ pub particules: crate::particules::Particules, /** le combat au corps à corps (voir `combat`) */ pub combat: crate::combat::Combat, /** sons de la refonte : le loup le plus proche, le golem le plus proche */ loup_t: f64, pub(crate) golem_t: f64, water_t: f64, env_t: f64, was_wet: bool, was_ground: bool, fall_v: f64, brook: Option<[f64; 3]>, fall: Option<[f64; 3]>, pub(crate) felling: Option<Tree>, pub falling: Option<Fall>, pub fall_serial: u64, pub flow: Flow,
    /// Survie : endurance, souffle et fatigue sur 100, température du corps, mort en cours, sacs laissés, point de réapparition, messages pour l'écran.
    pub stamina: f64, pub air: f64, pub fatigue: f64, pub body: f64, pub exposure: f64, pub winded: bool, pub(crate) spent_t: f64, pub dead: Option<Death>, pub stashes: Vec<Stash>, pub spawn: [f64; 3], pub bed: Option<[i32; 3]>, pub notes: Vec<String>, pub prey: Option<Prey>, pub cause: &'static str,
    pub(crate) low_v: f64, pub(crate) pain_t: f64, pub use_t: f64, pub(crate) hit_t: f64, pub(crate) mine_need: f64, pub(crate) climate_t: f64,
    /// Heures de jeu écoulées depuis le début ; buissons cueillis et blé semé, avec l'heure où ils l'ont été.
    pub hours: f64, pub regrow: Vec<([i32; 3], f64)>, pub crops: Vec<([i32; 3], f64)>, pub(crate) grow_t: f64,
    /// Équipement porté (tête, torse, jambes, pieds, dos), coffres du monde, coffre ouvert, feux qui brûlent (secondes restantes).
    pub equip: [Option<Stack>; 6], pub chests: HashMap<[i32; 3], Vec<Option<Stack>>>, /** les portes et les couvercles en mouvement */ pub battants: Vec<crate::battants::Battant>, /** le siège où l'on est assis */ pub seated: Option<[i32; 3]>, /** ce qui est posé sur les étagères et les tables */ pub shelves: HashMap<[i32; 3], Vec<Option<Stack>>>, pub chest: Option<[i32; 3]>, /** le coffre voisin, ouvert avec lui */ pub chest2: Option<[i32; 3]>, pub(crate) lids: Vec<[i32; 3]>, /** l'atelier dont l'interface est ouverte */ pub at_station: Option<(crate::data::Station, [i32; 3])>, /** l'ouvrage en cours à l'atelier */ pub job: Option<crate::play::Job>, /** le survol de l'écran titre */ pub tour: Option<crate::tour::Tour>, pub(crate) lit: Vec<([i32; 3], f64)>, pub fires: HashMap<[i32; 3], f64>,
    /// Profil de survie, compétences pratiquées, objets déjà eus en main (ils révèlent les recettes), recettes favorites.
    /// Objets posés au sol (jetés, ou rendus par un bloc cassé, une bête tuée).
    pub loose: Vec<crate::loose::Loose>,
    /** les étincelles de la lave proche */ pub lava_fx: crate::lave::LavaFx,
    pub arrows: Vec<crate::outdoors::Arrow>, pub line: Option<crate::outdoors::Line>, pub turn: u8, pub(crate) ray_t: f64, pub profile: usize, pub skills: [f64; 5], /** l'expérience, le niveau et l'arbre de compétences de l'explorateur */ pub prog: crate::niveaux::Prog, /** les mécanismes des donjons : fils, pièges */ pub mech: crate::mecanismes::Mech, pub seen: HashSet<&'static str>, pub taught: HashSet<&'static str>, pub fav: HashSet<&'static str>, pub last_gain: [f64; 6],
    /// Valeurs affichées des six indicateurs, lissées pour que l'icône se remplisse sans à-coup ; état du livre de recettes.
    pub gauge: [f64; 6], pub book: crate::play::Book,
    /// Villages proches et leurs habitants, réputation, villages connus, conversation en cours.
    pub town: crate::village::Town,
    /// Le terrain déjà vu, et la grande carte.
    pub map: crate::map::Atlas,
    /// Premiers pas : étape du guide et temps passé dessus.
    pub guide: usize, pub(crate) guide_t: f64,
    /// Combat : coup chargé (temps tenu depuis le dernier coup, -1 sans), garde levée (depuis quand, -1 sans).
    pub charge: f64, pub guard_t: f64, guard_cd: f64, /** corde de l'arc tendue depuis (s) */ pub bow_t: f64, /** la monture chevauchée (numéro de la bête) */ pub ride: Option<u32>, /** atelier de taille : le bloc posé, et si l'on est en mode taille (sinon : ses recettes) */ pub cut_in: Option<Stack>, pub cut_mode: bool, /** l'économie du village où l'on est (stocks, besoins, maisons bâties) */ pub econ: Option<crate::economie::Econ>, /** celles des autres villages, en sommeil tant qu'on est loin (elles rattrapent le temps au retour) */ pub econs: std::collections::BTreeMap<(i32, i32), crate::economie::Econ>, /** le village pilote (calculé une fois) */ pub(crate) pilot_id: Option<Option<(i32, i32)>>, /** les camps de brigands qu'on connaît : leur puissance, qui grandit */ pub camps: std::collections::BTreeMap<(i32, i32), crate::camps::Camp>, /** lieux de surface déjà réveillés : (maille, gardiens de nuit) → l'heure de jeu écoulée à ce moment */ pub sites_awake: HashMap<((i32, i32), bool), f64>, /** four et feu de camp : le matériau posé, le combustible posé, la cuisson en cours (s), ce qu'on a choisi d'en tirer */ pub cook_in: Option<Stack>, pub cook_fuel: Option<Stack>, pub cook_t: f64, pub cook_sel: Option<&'static str>, /** englué (morsure d'araignée) : secondes de ralenti restantes */ pub snare: f64, /** sous terre, de 0 à 1, lissé comme un œil qui s'habitue (voir `cave_step`) */ pub cave: f64, cave_t: f64, cave_goal: f64, /** le biome souterrain de la salle où l'on se trouve */ pub under_kind: Option<crate::karst::Under>, /** les deux coins de la boîte à exporter (`/coin1`, `/coin2`) */ pub coins: [Option<[i32; 3]>; 2], /** les gestes de bâtisseur à annuler, et ceux annulés à rétablir */ pub undo: Vec<Vec<crate::outils::Change>>, pub redo: Vec<Vec<crate::outils::Change>>, /** la boîte copiée (/copier), et son miroir */ pub clip: Option<crate::outils::Clip>, pub clip_turn: (u8, bool), /** les trésors révélés par une carte (le coffre enfoui) */ pub treasure_marks: Vec<[i32; 3]>, /** les barques posées sur l'eau, et celle où l'on est */ pub boats: Vec<crate::bateaux::Boat>, pub boat: Option<usize>, /** les machines volantes posées, et celle qu'on pilote */ pub flyers: Vec<crate::machine::Flyer>, pub flyer: Option<usize>, /** les points de vue faits (leur case) */ pub views: std::collections::BTreeSet<(i32, i32)>, /** les feuilles d'automne et les pétales qui tombent */ pub leaves_fall: Vec<crate::feuilles::Feuille>, /** la réputation des peuples (`factions`) */ pub factions: crate::factions::Standing, /** les peuples entre eux (`politique`) */ pub politics: crate::politique::Politics, /** l'histoire : les reliques des Anciens */ pub camp: crate::campagne::Camp, /** les tâches des villageois en cours, et celles déjà faites (village, maison, semaine) */ pub quests: Vec<crate::quetes::Quest>, pub quests_done: std::collections::HashSet<((i32, i32), usize, i64)>, /** fichiers à écrire : (nom, texte), que le jeu range dans « structures » */ pub exports: Vec<(String, String)>,
}
/// Un sol meuble, qui fume sous un pas appuyé : terre, sable, gravier, neige, chemin.
fn meuble(b: crate::blocks::Id) -> bool { matches!(crate::audio::matiere(crate::blocks::BLOCKS[b as usize].name), "terre" | "terre_seche" | "chemin" | "sable" | "gravier" | "neige" | "argile" | "humus") }
impl Session {
    pub fn new(seed: i32, p: &Preset, threads: usize, at: [f64; 3]) -> Self {
        let inv = [None; INV_SIZE]; // on commence les mains vides
        Session { aeth: Default::default(), chat: None, time_speed: 1.0, time_frozen: false, world: Streamer::new(seed, p, threads), player: Player::new(at[0], at[1], at[2]), inv, sel: 0, creative: false, target: None, orient: 0, hour: 16.4, vit: [100.0; 3], seed, third: true, cam_dist: 4.2, eye: [0.0; 3], look: [0.0, 0.0, 1.0], anim: Anim::default(), inv_open: false, cursor: None, from: None, mine_key: None, mine_t: 0.0, cool: 0.0, axis: None, dirty: false, tab: 0, cat_row: 0, deep: 0.0, woods: 0.0, taiga: 0.0, steppe: 0.0, desert: 0.0, highlands: 0.0, mountains: 0.0, sea: 0.0, sea_warm: 0.0, ocean: 0.0, glows: HashMap::new(), scanned: Default::default(), fauna: Fauna::new(seed), wild: crate::wild::Wild::new(seed), horde: crate::hostile::Horde::new(seed), regions: HashMap::new(), danger: Default::default(), branch_t: 10.0, weather: Weather::new(seed), sound: SoundScape::new(None), gen: WorldGen::new(seed), elapsed: 0.0, hurt_at: -99.0, built: Vec::new(), swing_t: 0.0, dig_t: 0.0, step_t: 0.0, inv_was: false, particules: crate::particules::Particules::new(), combat: crate::combat::Combat::new(), loup_t: 0.0, golem_t: 0.0, water_t: 0.0, env_t: 0.0, was_wet: false, was_ground: false, fall_v: 0.0, brook: None, fall: None, felling: None, falling: None, fall_serial: 0, flow: Flow::default(),
            stamina: 100.0, air: 100.0, fatigue: 0.0, body: 37.0, exposure: 0.0, winded: false, spent_t: 9.0, dead: None, stashes: Vec::new(), spawn: at, bed: None, notes: Vec::new(), prey: None, cause: "", low_v: 0.0, pain_t: 0.0, use_t: 0.0, hit_t: 0.0, mine_need: 1.0, climate_t: 0.0,
            hours: 0.0, regrow: Vec::new(), crops: Vec::new(), grow_t: 0.0, equip: [None; 6], chests: HashMap::new(), battants: Vec::new(), seated: None, shelves: HashMap::new(), lamps: HashMap::new(), chest2: None, lids: Vec::new(), at_station: None, job: None, tour: None, lit: Vec::new(), chest: None, fires: HashMap::new(), profile: 1, skills: [0.0; 5], prog: Default::default(), mech: Default::default(), bow_t: 0.0, ride: None, cut_in: None, cut_mode: true, econ: None, econs: Default::default(), pilot_id: None, camps: Default::default(), sites_awake: HashMap::new(), cook_in: None, cook_fuel: None, cook_t: 0.0, cook_sel: None, snare: 0.0, cave: 0.0, cave_t: 0.0, cave_goal: 0.0, under_kind: None, coins: [None; 2], undo: Vec::new(), redo: Vec::new(), clip: None, clip_turn: (0, false), treasure_marks: Vec::new(), boats: Vec::new(), boat: None, flyers: Vec::new(), flyer: None, views: Default::default(), leaves_fall: Vec::new(), factions: Default::default(), politics: crate::politique::Politics::new(seed), camp: Default::default(), quests: Vec::new(), quests_done: Default::default(), exports: Vec::new(), loose: Vec::new(), lava_fx: Default::default(), arrows: Vec::new(), line: None, turn: 0, ray_t: 0.0, taught: HashSet::new(), seen: HashSet::new(), fav: HashSet::new(), last_gain: [-99.0; 6], gauge: [1.0, 1.0, 1.0, 1.0, 0.5, 1.0], book: Default::default(), town: Default::default(), map: Default::default(), guide: 0, guide_t: 0.0, charge: -1.0, guard_t: -1.0, guard_cd: 0.0 }
    }
    /// L'ancien équipement de départ : outils de fer, lanternes et quelques blocs. Pour les bancs d'essai et les captures.
    pub fn give_kit(&mut self) { for (i, (it, n)) in [("pickaxe", None), ("axe", None), ("sword", None), ("lantern", Some(32)), ("dirt", Some(16)), ("stone", Some(16)), ("planks", Some(16))].into_iter().enumerate() { self.inv[i] = Some(Stack::new(it, n)); self.seen.insert(it); } }
    /// Le temps passe : l'heure du jour tourne, le compte des heures avance (baies et blé poussent sur ce compte).
    pub fn pass_hours(&mut self, h: f64) { self.hour = (self.hour + h).rem_euclid(24.0); self.hours += h; }
    pub fn held(&self) -> Option<Item> { self.inv[self.sel].and_then(|s| item(s.item)) }
    /// Ce qui tenait sur le bloc retiré tombe avec lui : plantes au-dessus, lianes en dessous, champignons sur les côtés.
    pub(crate) fn drop_attached(&mut self, x: i32, y: i32, z: i32) {
        let g = |s: &Self, a, b, c| s.world.get(a, b, c).unwrap_or(0);
        let up = g(self, x, y + 1, z);
        if up > 0 && is_deco(up) && up != B::VINE && up != B::SHELF_FUNGUS && up != B::FENCE { self.world.edit(x, y + 1, z, 0); }
        let (mut k, mut n) = (y - 1, 0); while (g(self, x, k, z) == B::VINE || g(self, x, k, z) == B::ICICLE) && n < 12 { self.world.edit(x, k, z, 0); k -= 1; n += 1; }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if g(self, x + dx, y, z + dz) == B::SHELF_FUNGUS {
            let kept = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| { let c = g(self, x + dx + a, y, z + dz + b); c > 0 && BLOCKS[c as usize].opaque });
            if !kept { self.world.edit(x + dx, y, z + dz, 0); }
        } }
    }
    fn place_spot(t: &Target) -> [i32; 3] { if is_deco(t.id) && emit(t.id) == 0 && !is_solid(t.id) { [t.x, t.y, t.z] } else { [t.px, t.py, t.pz] } }
    /// Ce que le clic droit poserait, et où : une ou deux cases (une porte en prend deux). `None` : rien de possible ici.
    /// La pose et l'aperçu passent tous deux par ici, de sorte que l'aperçu montre exactement ce qui sera posé.
    pub fn plan(&self) -> Option<Vec<([i32; 3], crate::blocks::Id)>> {
        let (t, st) = (self.target?, self.inv[self.sel]?); let block = item(st.item)?.block?;
        if !self.creative && st.n.unwrap_or(0) == 0 { return None; }
        // Une torche posée contre le flanc d'un bloc se fixe au mur, penchée vers soi.
        if block == B::TORCH && t.py == t.y && (t.px != t.x || t.pz != t.z) && is_solid(t.id) {
            let f = crate::shapes::facing_of((t.x - t.px) as f64, (t.z - t.pz) as f64); let id = crate::shapes::variant(by_name("torch_wall")?, f, false, false, false);
            if self.world.get(t.px, t.py, t.pz).is_some_and(|c| c == 0 || !is_solid(c)) { return Some(vec![([t.px, t.py, t.pz], id)]); }
        }
        if let Some(si) = crate::shapes::info(block) { return self.plan_shape(si, &t); }
        let [x, y, z] = Self::place_spot(&t); let cur = self.world.get(x, y, z)?; if is_solid(cur) { return None; }
        let id = if block == B::SNOW_LAYER && snow_level(cur) > 0 { snow_of(snow_level(cur) + 1) } else { let f = self.player.forward(); placed_variant(oriented_block(block, gaze_axis(f[0], f[1], f[2], self.orient, self.axis))) };
        // un meuble qui a un devant (coffre, armoire, chaise…) se pose face à soi ; R le tourne d'un quart de tour
        let id = { let f = self.player.forward(); crate::mobilier::turned(id, (crate::shapes::facing_of(f[0], f[2]) + self.turn) % 4).unwrap_or(id) };
        if self.blocks_player([x, y, z], id) { return None; }
        Some(vec![([x, y, z], id)])
    }
    /// Blocs de forme : sens du regard (plus les quarts de tour de R), dalle haute ou basse selon l'endroit visé, deux dalles
    /// qui font un bloc plein, porte sur deux cases.
    fn plan_shape(&self, si: crate::shapes::Info, t: &Target) -> Option<Vec<([i32; 3], crate::blocks::Id)>> {
        use crate::shapes::{facing_of, full_of_slab, info, variant, Kind};
        let f = self.player.forward(); let face = (facing_of(f[0], f[2]) + self.turn) % 4;
        if si.kind == Kind::Slab { if let Some(ti) = info(t.id) { if ti.kind == Kind::Slab && ti.base == si.base && ((!ti.top && t.py > t.y) || (ti.top && t.py < t.y)) { return full_of_slab(si.base).map(|b| vec![([t.x, t.y, t.z], b)]); } } }
        let [x, y, z] = Self::place_spot(t); let cur = self.world.get(x, y, z)?; if is_solid(cur) { return None; }
        let hit_y = self.eye[1] + self.look[1] * self.ray_t - t.y as f64;
        let top = matches!(si.kind, Kind::Slab | Kind::Stairs | Kind::Slope | Kind::Corner | Kind::Valley | Kind::Ridge | Kind::Peak | Kind::Sill | Kind::Moulding | Kind::Fillet | Kind::Nub) && (t.py < t.y || (t.py == t.y && hit_y > 0.5)); // sous un plafond ou sur le haut d'un mur : dalle haute, escalier et toit renversés
        // Poutres : la droite suit le regard comme un rondin (debout, en long, en travers : le mode de R) ; la diagonale monte
        // devant soi ; l'angle a son bras devant soi, et pend d'un plafond ou du haut d'un montant (vise la moitié haute).
        let top = top || (si.kind == Kind::Elbow && (t.py < t.y || (t.py == t.y && hit_y > 0.5)));
        // La jambe de force posée sur un sol ou sous un plafond se couche à plat, dans la diagonale du regard (R la bascule) ; contre un flanc, elle monte.
        let (top, face) = if si.kind == Kind::Brace && t.py != t.y { (true, (if f[0] * f[2] >= 0.0 { 0 } else { 1 } + self.turn) % 2) } else { (top, face) };
        let face = if si.kind == Kind::Post { match crate::blocks::gaze_axis(f[0], f[1], f[2], self.orient, self.axis) { 'x' => 1, 'z' => 2, _ => 0 } } else { face };
        let mut v = vec![([x, y, z], variant(si.base, face, top, false, false))];
        // Un lit : la tête là où l'on vise, le pied vers soi.
        if crate::shapes::is_bed(si.base) { let (dx, dz) = [(0, 1), (1, 0), (0, -1), (-1, 0)][face as usize % 4]; let q = [x - dx, y, z - dz];
            let c = self.world.get(q[0], q[1], q[2])?; if is_solid(c) || is_water(c) { return None; } if !self.world.get(q[0], q[1] - 1, q[2]).is_some_and(is_solid) { return None; }
            v.push((q, variant(crate::blocks::by_name("bed_foot")?, face, false, false, false))); }
        if si.kind == Kind::Door { let up = self.world.get(x, y + 1, z)?; if is_solid(up) || is_water(up) { return None; } v.push(([x, y + 1, z], variant(si.base, face, false, false, true))); }
        if v.iter().any(|(p, id)| self.blocks_player(*p, *id)) { return None; }
        Some(v)
    }
    /// Une pente posée et ses quatre voisines se lient : arêtier sur un angle sortant, noue sur un angle rentrant.
    pub fn join_roofs_at(&mut self, p: [i32; 3]) {
        for (dx, dz) in std::iter::once((0, 0)).chain(crate::shapes::DIRS) { let q = [p[0] + dx, p[1], p[2] + dz];
            let Some(b) = self.world.get(q[0], q[1], q[2]) else { continue }; let w = &self.world;
            let j = crate::shapes::roof_join(b, |a, c| w.get(q[0] + a, q[1], q[2] + c).unwrap_or(0)); if j != b { self.world.edit(q[0], q[1], q[2], j); } }
    }
    /// Le bloc posé là rentrerait-il dans le joueur ? (Une dalle au ras du sol, non ; une porte, oui.)
    fn blocks_player(&self, c: [i32; 3], id: Id) -> bool {
        let boxes = crate::shapes::own_boxes(id, true).unwrap_or_else(|| vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]); let p = self.player.p;
        boxes.iter().any(|b| { let (a, d) = ([c[0] as f64 + b[0], c[1] as f64 + b[1], c[2] as f64 + b[2]], [c[0] as f64 + b[3], c[1] as f64 + b[4], c[2] as f64 + b[5]]); a[0] < p[0] + 0.3 && d[0] > p[0] - 0.3 && a[2] < p[2] + 0.3 && d[2] > p[2] - 0.3 && a[1] < p[1] + 1.8 && d[1] > p[1] + 0.01 })
    }
    pub fn place(&mut self) -> bool {
        let Some(plan) = self.plan() else { return false }; let Some(st) = self.inv[self.sel] else { return false };
        if crate::shapes::info(plan[0].1).is_none_or(|i| i.kind == crate::shapes::Kind::Post) { let f = self.player.forward(); self.axis = Some(gaze_axis(f[0], f[1], f[2], self.orient, self.axis)); }
        if plan.iter().any(|(p, id)| self.sealed(*p, *id)) { self.notes.push("Lieu scellé : on n'y bâtit pas".into()); return false; }
        if let Some(m) = plan.iter().find_map(|(p, _)| self.aeth_refuse(*p)) { self.notes.push(m.into()); return false; }
        let before: Vec<Id> = plan.iter().map(|(p, _)| self.world.get(p[0], p[1], p[2]).unwrap_or(0)).collect();
        let edits: Vec<(i32, i32, i32, Id)> = plan.iter().map(|(p, id)| (p[0], p[1], p[2], *id)).collect();
        if self.world.edit_many(&edits) == 0 { return false; }
        for (p, id) in &plan { self.flow.touch(p[0], p[1], p[2]); self.on_placed(*p, *id); }
        // un pan de toit posé : lui et ses voisins prennent la forme qu'ils appellent (arêtier, noue), sans vide entre les pans
        for (p, id) in &plan { if crate::shapes::is_roof(*id) { self.join_roofs_at(*p); } }
        let step = plan.iter().zip(&before).map(|((p, _), was)| (*p, *was, self.world.get(p[0], p[1], p[2]).unwrap_or(0))).collect(); self.record(step); // /annuler la défait
        if !self.creative { let n = st.n.unwrap_or(0) - 1; self.inv[self.sel] = if n == 0 { None } else { Some(Stack { n: Some(n), ..st }) }; }
        self.sound.place(BLOCKS[plan[0].1 as usize].name); self.built.push(self.elapsed); self.dirty = true; true
    }
    /// Touche R : un quart de tour pour les blocs de forme, sinon le mode d'orientation des rondins et planches. Le message à afficher.
    pub fn rotate(&mut self) -> String {
        if self.inv[self.sel].and_then(|s| item(s.item)).and_then(|i| i.block).is_some_and(|b| crate::shapes::info(b).is_some_and(|i| i.kind != crate::shapes::Kind::Post) || crate::mobilier::turned(b, 1).is_some()) { self.turn = (self.turn + 1) % 4; return format!("Rotation : {} °", self.turn as u32 * 90); }
        self.orient = (self.orient + 1) % MODES.len() as u8; format!("Orientation : {}", MODES[self.orient as usize])
    }
    /// Une étape de jeu. Le reste (rendu, son) lit l'état.
    pub fn tick(&mut self, dt: f64, i: Input, a: Actions) {
        let dt = self.combat.temps(dt); // le micro-arrêt d'un impact, le ralenti d'une esquive parfaite : le monde suit ce temps-là
        if self.camp_play_tick(dt) { self.elapsed += dt; return; } // une conversation ou une cinématique de la campagne : le monde attend
        // Mort, on ne commande plus rien ; essoufflé ou trop chargé, on ne court plus et on ne roule plus.
        let alive = self.dead.is_none(); let i = if alive { let i = self.gate(i); self.combat_gate(i) } else { Input::default() };
        // Englué par une morsure ou pris dans une toile : on avance à moins de la moitié de son allure.
        self.snare = (self.snare - dt).max(0.0); self.player.slow = if self.snare > 0.0 || self.in_web() { 0.6 } else { 0.0 };
        // les compétences de l'explorateur : sa foulée, sa nage, son escalade (qui s'arrête quand l'endurance manque)
        self.player.stride = self.prog.stride(); self.player.swim_k = self.prog.swim(); self.player.climb = if self.stamina > 1.0 && !self.winded { self.prog.climb() } else { 0.0 }; self.player.climb_h = self.prog.climb_h();
        let (rolled, was_ground) = (self.player.rolling(), self.player.ground); if !self.seat_step(dt, i) && !self.ride_step(dt, i) && !self.boat_step(dt, i) && !self.flyer_step(dt, i) { self.player.update(&self.world, dt, i); }
        if self.player.climbing && !self.creative { self.spend(self.prog.climb_cost() * dt); } if alive { self.explore_tick(); } self.mech_tick(dt); self.aeth_tick(dt); self.pouvoirs_tick(dt); self.lava_fx_tick(dt); // en selle, c'est la monture qui marche
        let roll_start = self.player.rolling() && !rolled; if roll_start { self.sound.roll(); self.combat.annuler(); } // la roulade annule la fin d'un coup
        let jumped = was_ground && !self.player.ground && self.player.v[1] > 8.0;
        let reach = if self.creative { 13.0 } else { 9.5 };
        let (eye, f) = self.camera(dt); self.eye = eye; self.look = f; let (third, head) = (self.third, [self.player.p[0], self.player.p[1] + 1.5, self.player.p[2]]);
        let beams = (crate::blocks::by_name("light_beam").unwrap_or(0), crate::blocks::by_name("light_beam@1").unwrap_or(0)); // le rayon du Temple du Soleil ne se vise pas
        let hit = raycast(&self.world, eye, f, reach, &|x, y, z, b| (b != 0 && (b == beams.0 || b == beams.1)) || third && (x as f64 + 0.5 - head[0]) * f[0] + (y as f64 + 0.5 - head[1]) * f[1] + (z as f64 + 0.5 - head[2]) * f[2] < -0.5);
        self.target = hit.map(|t| t.0); self.ray_t = hit.map_or(0.0, |t| t.1); // Herbes et fleurs ne cachent pas le gibier : seul un bloc solide fait écran.
        self.prey = if alive { self.aim_prey(eye, f, hit.filter(|t| is_solid(t.0.id)).map_or(f64::INFINITY, |t| t.1)) } else { None };
        let open = self.inv_open || self.player.rolling() || !alive; // ni coup ni pose en pleine roulade
        // Un animal visé passe avant le bloc derrière lui : le clic gauche frappe au lieu de creuser.
        self.hit_t -= dt; self.use_t -= dt;
        // Le combat (voir `combat`) : un clic lance un coup (préparation, phase active où l'arme balaie son arc, prolongement,
        // récupération) quand une créature est visée ou devant soi ; tenu, le bouton charge un coup lourd qui part de lui-même ;
        // les clics pendant un coup s'enchaînent en combo. Sans personne à frapper, le clic creuse.
        let hunting = if alive && !open { self.combat_tick(dt, a.mine) } else { self.combat.annuler(); self.combat.prec = a.mine; self.charge = -1.0; false };
        // Clic droit tenu, bouclier au bras et rien à poser en main : la garde se lève.
        let bowing = self.inv[self.sel].is_some_and(|s| s.item == "bow"); self.bow_tick(dt, a.guard && !open && bowing);
        let guarding = a.guard && !open && !bowing && self.shield().is_some() && !self.held_places() && !self.combat.engage(); if guarding { self.combat.annuler(); } // la garde attend la fin du geste, puis l'annule
        // Baissée, la garde ne se relève qu'après un court instant : on ne pare pas en tapotant.
        self.guard_cd -= dt; if guarding && (self.guard_t >= 0.0 || self.guard_cd <= 0.0) { self.guard_t = self.guard_t.max(0.0) + dt; } else { if self.guard_t >= 0.0 { self.guard_cd = 0.6; } self.guard_t = -1.0; }
        self.mine_step(dt, a.mine && !open && !hunting); if a.place && !open && !self.interact() && self.place() { self.anim.trigger(); }
        self.job_tick(dt); self.lids_tick(dt); self.battants_tick(dt); self.cool_furnaces(dt);
        let mining = (a.mine && !open) || self.job.is_some_and(|j| j.swings()); self.anim.update(dt, AnimIn { speed: self.player.speed, ground: self.player.ground, vy: self.player.v[1], crouch: self.player.crouch && self.ride.is_none() && self.boat.is_none() && self.flyer.is_none(), seated: self.ride.is_some() || self.seated.is_some() || self.boat.is_some() || self.flyer.is_some(), fly: self.player.fly, mining, guard: self.guard_t >= 0.0 });
        self.anim.ether_broken = self.elapsed < self.aeth.ether_rompu; // le halo du Bouclier d'Éther ne paraît pas s'il est rompu
        if alive && !self.creative { self.survive(dt, i, jumped, roll_start, mining, was_ground); } else { self.low_v = 0.0; }
        self.outdoors(dt); self.loose_tick(dt); self.town_tick(dt); self.econ_tick(dt); self.map_tick(dt); self.view_tick(); self.leaves_tick(dt); self.politics_tick(); self.camp_tick(dt); self.fate_tick(); self.guide_tick(dt);
        self.cave_step(dt);
        self.elapsed += dt; self.weather.update(dt); let t = self.mix().strong(crate::biome::Biome::DeepForest); self.deep += (t - self.deep) * (dt / 2.5).min(1.0); let t = crate::noise::smooth(0.3, 0.75, self.gen.column(self.player.p[0], self.player.p[2]).forest); self.woods += (t - self.woods) * (dt / 4.0).min(1.0); let t = self.mix().strong(crate::biome::Biome::Taiga); self.taiga += (t - self.taiga) * (dt / 2.5).min(1.0); let t = self.mix().strong(crate::biome::Biome::Steppe); self.steppe += (t - self.steppe) * (dt / 2.5).min(1.0); let t = self.mix().strong(crate::biome::Biome::Desert); self.desert += (t - self.desert) * (dt / 2.5).min(1.0); let t = self.mix().strong(crate::biome::Biome::Highlands); self.highlands += (t - self.highlands) * (dt / 2.5).min(1.0); let m = self.mix(); let t = m.strong(crate::biome::Biome::Mountains); self.mountains += (t - self.mountains) * (dt / 2.5).min(1.0); self.sea += (m.sea - self.sea) * (dt / 2.5).min(1.0); self.ocean += (m.sea * m.deep - self.ocean) * (dt / 2.5).min(1.0); let t = crate::noise::smooth(0.2, 0.45, m.temp); self.sea_warm += (t - self.sea_warm) * (dt / 2.5).min(1.0);
        if self.in_aetheria() { for v in [&mut self.deep, &mut self.woods, &mut self.taiga, &mut self.steppe, &mut self.desert, &mut self.highlands, &mut self.mountains, &mut self.sea, &mut self.sea_warm, &mut self.ocean] { *v = 0.0; } } // Aethéria a son propre ciel : aucun biome du monde principal
        self.world_step(dt); // baies, blé, feux, dépouilles
        let changes = self.flow.step(dt, &self.world); if !changes.is_empty() { self.world.edit_many(&changes); self.dirty = true; }
        if let Some(mut f) = self.falling.take() { if f.step(dt, &self.world) { self.sound.tree_land(); } if !f.done() { self.falling = Some(f); } }
        if self.world.loaded() > 0 { let flat = self.gen.flat || (self.in_aetheria() && !self.pres_du_sanctuaire()); /* Aethéria : des oiseaux, seulement au-dessus des prés du Sanctuaire interdit */ // un monde plat reste vide de bêtes sauvages : on y construit tranquille (les œufs y font naître les leurs)
            { let vent = self.sound.breeze as f64 * 1.5; let nuit = 1.0 - self.sun_height().clamp(0.0, 1.0); let p = self.player.p;
              if !flat { self.particules.ambiance(&self.world, p, dt, vent, nuit); } self.particules.avance(&self.world, dt, vent); }
            if !flat { self.fauna.update(dt, &self.world, self.player.p, (self.sun_height() * 3.0).max(0.0)); if self.in_aetheria() { self.fauna.deer.clear(); } } // au Sanctuaire, des oiseaux seulement : aucun cerf n'a passé le pont
            for e in std::mem::take(&mut self.fauna.ev) { match e { Ev::Bird(p, v) => self.sound.bird(p, v), Ev::Wings(p) => self.sound.wings(p), Ev::Hoof(p, f) => self.sound.hoof(p, f), Ev::Alarm(p) => self.sound.deer_alarm(p), Ev::Call(p) => self.sound.deer_call(p) } }
            self.wild.threats = self.horde.foes.iter().enumerate().filter(|(_, f)| f.dead == 0.0).map(|(i, f)| (i, f.p)).collect();
            if self.cave > 0.6 && !flat { let (p, u) = (self.player.p, self.under_kind); self.wild.cave_life(dt, &self.world, p, u); } // la faune des grottes
            { let p = self.player.p; self.wild.dry_town = self.town.here.iter().min_by(|a, b| (a.c[0] as f64 - p[0]).hypot(a.c[2] as f64 - p[2]).total_cmp(&(b.c[0] as f64 - p[0]).hypot(b.c[2] as f64 - p[2]))).is_some_and(|v| v.kind == "desert"); }
            let on = self.player.ground && !self.player.fly; if flat || self.in_aetheria() /* au Sanctuaire, les oiseaux seulement : pas de troupeaux */ { self.wild.update(dt, &self.world, self.player.p, (self.sun_height() * 3.0).max(0.0), 0.0, 0.0, 0.0, on, [0.0; 6], 0.0); } else { self.wild.update(dt, &self.world, self.player.p, (self.sun_height() * 3.0).max(0.0), self.taiga, self.steppe, (1.0 - self.taiga - self.steppe - self.deep - self.desert).max(0.0) + 0.6 * self.highlands + 0.3 * self.mountains - self.sea, on, [self.deep, self.highlands.max(1.3 * self.mountains), self.desert, self.sea, self.sea_warm, self.ocean], self.farmland()); } /* les bouquetins des hautes terres peuplent aussi la montagne, en plus grand nombre */
            self.sound.outil = self.tool().map_or(("", ""), |t| (t.kind, t.mat.name));
            if self.inv_open != self.inv_was { self.inv_was = self.inv_open; if self.chest.is_none() && self.at_station.is_none() { self.sound.action(if self.inv_open { "ui_sac_ouvrir" } else { "ui_sac_fermer" }); } }
            self.loup_t -= dt; if self.loup_t <= 0.0 { self.loup_t = 0.45; let me = self.player.p; let near = self.wild.all.iter().filter(|c| c.kind == crate::wild::Kind::Wolf && !c.farm.tame).map(|c| (c.p, c.allure(), (c.p[0] - me[0]).hypot(c.p[2] - me[2]))).filter(|x| x.2 < 16.0).min_by(|a, b| a.2.total_cmp(&b.2));
                if let Some((q, v, d)) = near { if v > 0.5 { self.sound.voix(q, "creature_wolf_move", 16.0, 1.0); if v > 3.0 { self.loup_t = 0.25; } } else if d < 7.0 && crate::noise::hash_float(self.elapsed as i32, 11, self.seed, 5) < 0.25 { self.sound.voix(q, "creature_wolf_idle", 8.0, 1.0); self.loup_t = 2.5; } } }
            for e in std::mem::take(&mut self.wild.ev) { match e { crate::wild::Ev::Bite(p, n, cause) => { if cause.contains("loup") { self.sound.voix(p, "creature_wolf_attack", 24.0, 1.0); } else { self.sound.fox_bark(p); } let k = 1.0 - (self.worn().2 / 40.0).min(0.6); let n = self.block(p, n); if n > 0.0 { self.harm((n * k * crate::survival::PROFILES[self.profile].harm).round().max(1.0), cause, true); } }
                crate::wild::Ev::Lay(p) => self.spill("chicken_egg", 1, [p[0], p[1] + 0.2, p[2]]), crate::wild::Ev::Moo(p, k) => { if !self.sound.cri(p, crate::wild::nom_voix(k), "idle", 28.0, 0.9) && k == crate::wild::Kind::Horse { self.sound.hoof(p, false); } }, crate::wild::Ev::Defend(f, d) => { let me = self.player.p; if f < self.horde.foes.len() { self.horde.strike(f, d, me, "loup", false); } }, crate::wild::Ev::Howl(p) => self.sound.voix(p, "creature_wolf_alert", 40.0, 1.0), crate::wild::Ev::Voix(p, crate::wild::Kind::Wolf, v) => self.sound.voix(p, match v { crate::wild::Voix::Douleur => "creature_wolf_pain", crate::wild::Voix::Mort => "creature_wolf_death", crate::wild::Voix::Appel => "creature_wolf_special", _ => "creature_wolf_alert" }, if v == crate::wild::Voix::Appel { 140.0 } else { 30.0 }, 1.0), crate::wild::Ev::Voix(p, k, v) => { let porte = match v { crate::wild::Voix::Appel => 26.0, crate::wild::Voix::Alerte | crate::wild::Voix::Attaque => 36.0, _ => 30.0 }; if !self.sound.cri(p, crate::wild::nom_voix(k), crate::wild::evenement(v), porte, 1.0) && matches!(v, crate::wild::Voix::Appel | crate::wild::Voix::Alerte) && matches!(k, crate::wild::Kind::Boar | crate::wild::Kind::Bear) { self.sound.thump(p); } }, crate::wild::Ev::Grunt(p) => self.sound.thump(p), crate::wild::Ev::Caw(p) => { if !self.sound.cri(p, "crow", "idle", 45.0, 1.0) { self.sound.caw(p); } }, crate::wild::Ev::Cry(p) => self.sound.gull(p), crate::wild::Ev::Splash(p) => self.sound.splash_at(p), crate::wild::Ev::Blow(p) => self.sound.blow(p), crate::wild::Ev::Song(p) => self.sound.whale_song(p), crate::wild::Ev::Bark(p) => { if !self.sound.cri(p, "fox", "idle", 40.0, 1.0) { self.sound.fox_bark(p); } }, crate::wild::Ev::Scream(p) => self.sound.fox_scream(p), crate::wild::Ev::Thump(p) => self.sound.thump(p), crate::wild::Ev::Rustle(p) => self.sound.rustle(p) } }
        }
        if self.world.loaded() > 0 { self.hostile_step(dt); }
        self.audio_step(dt); self.smooth_gauges(dt);
    }
    /// Climat et biomes là où se tient le joueur.
    /// Les bois autour du joueur, tout de suite à leur valeur (pour une capture, ou après un saut au loin).
    pub fn woods_settle(&mut self) { self.woods = crate::noise::smooth(0.3, 0.75, self.gen.column(self.player.p[0], self.player.p[2]).forest); }
    pub fn mix(&self) -> crate::biome::Mix { self.gen.climate.at(self.player.p[0], self.player.p[2]) }
    /// Reçoit les chunks prêts. L'eau d'un chunk neuf peut couler aussitôt : celle qui touche le vide se réveille.
    pub fn sync(&mut self) -> (Vec<crate::stream::Built>, Vec<(i32, i32)>) {
        let p = self.player.p; let (built, gone) = self.world.update(p[0], p[2]);
        for g in &gone { self.scanned.remove(g); self.glows.remove(g); self.lamps.remove(g); }
        // Champignons lumineux de chaque chunk reçu : leur lumière colorée en dépend.
        for c in &built { if crate::stream::is_far(c.lod) { continue; } let n = CX as i32; let mut l = Vec::new(); for (i, b) in c.voxels.iter().enumerate() { if let Some(k) = glow_index(*b) { let i = i as i32; let p = [c.key.0 * n + i % n, i / (n * n), c.key.1 * n + (i / n) % n, k as i32]; if k >= 5 && (p[0] * 7 + p[1] * 3 + p[2] * 5).rem_euclid(if k >= 9 { 5 } else { 3 }) != 0 { continue; } l.push(p); } } if l.is_empty() { self.glows.remove(&c.key); } else { self.glows.insert(c.key, l); } }
        // Toutes les lumières posées : elles décident où la nuit peut enfanter ses créatures.
        for c in &built { if crate::stream::is_far(c.lod) { continue; } let n = CX as i32; let l: Vec<[i32; 4]> = c.voxels.iter().enumerate().filter(|(_, b)| emit(**b) > 0).map(|(i, b)| { let i = i as i32; [c.key.0 * n + i % n, i / (n * n), c.key.1 * n + (i / n) % n, emit(*b) as i32] }).collect();
            if l.is_empty() { self.lamps.remove(&c.key); } else { self.lamps.insert(c.key, l); } }
        for c in &built { if c.lod != 0 || !self.scanned.insert(c.key) { continue; } let n = CX as i32; let (ox, oz) = (c.key.0 * n, c.key.1 * n); let v = c.voxels.clone();
            // Aethéria : l'eau des canaux, des bassins et des cascades est bâtie (elle descend les terrasses en petites chutes,
            // tombe de la falaise) ; elle ne coule pas d'elle-même, sinon elle débordait des canaux à chaque marche et noyait
            // les avenues (les coulées déjà sauvegardées sont ôtées au chargement de la partie). Une brèche que fait le joueur
            // la réveille, comme partout.
            if crate::aetheria::inside(ox as f64 + 16.0, oz as f64 + 16.0) { continue; }
            for y in 2..CH as i32 - 1 { for z in 0..n { for x in 0..n { if v[idx(x as usize, y as usize, z as usize)] != B::WATER { continue; } let (wx, wz) = (ox + x, oz + z);
                let open = [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, -1, 0)].iter().any(|d| self.world.get(wx + d.0, y + d.1, wz + d.2) == Some(0));
                if open { self.flow.touch(wx, y, wz); }
            } } }
        }
        (built, gone)
    }
    /// Lumières colorées proches : position et couleur des champignons lumineux, les plus près d'abord.
    /// Lumières ponctuelles près de `e` : position et portée (0 : portée courte des champignons), couleur.
    /// La torche ou la lanterne tenue en main éclaire en premier, avec sa flamme qui vacille.
    pub fn lights(&self, e: [f64; 3], max: usize) -> Vec<([f32; 4], [f32; 3])> {
        let mut out = Vec::new();
        // l'éclair d'un coup qui porte : bref, il baisse en un dixième de seconde
        for (p, c, t) in self.combat.eclairs.iter().take(3) { let k = (t / 0.1).min(1.0) as f32 * 2.2; out.push(([p[0] as f32, p[1] as f32, p[2] as f32, 6.0], [c[0] * k, c[1] * k, c[2] * k])); }
        if let Some(k) = self.inv[self.sel].and_then(|s| match s.item { "torch" => Some(1.0), "lantern" => Some(1.15), _ => None }) {
            let t = self.elapsed; let fl = (0.9 + 0.06 * (t * 11.0).sin() + 0.04 * (t * 23.7).sin()) as f32 * k as f32; let f = self.look; let p = self.player.eye();
            out.push(([(p[0] + f[0] * 0.4) as f32, (p[1] - 0.25) as f32, (p[2] + f[2] * 0.4) as f32, 11.0], [1.0 * fl, 0.62 * fl, 0.3 * fl]));
        }
        // Les bêtes qui éclairent : le rampant de magma (orange), le scarabée lumineux (bleu-vert), les plus proches d'abord.
        let near = |p: [f64; 3]| (p[0] - e[0]).powi(2) + (p[1] - e[1]).powi(2) + (p[2] - e[2]).powi(2) < 30.0 * 30.0;
        for f in self.horde.foes.iter().filter(|f| f.dead == 0.0 && crate::hostile::bestiary().species[f.sp].ember && near(f.p)).take(4) { let fl = (0.9 + 0.1 * (self.elapsed * 9.0 + f.p[0]).sin()) as f32; out.push(([f.p[0] as f32, f.p[1] as f32 + 0.5, f.p[2] as f32, 7.0], [1.0 * fl, 0.45 * fl, 0.12 * fl])); }
        for c in self.wild.all.iter().filter(|c| c.kind == crate::wild::Kind::Glowbug && near(c.p)).take(6) { out.push(([c.p[0] as f32, c.p[1] as f32 + 0.25, c.p[2] as f32, 4.5], [0.35, 0.95, 0.85])); }
        let max = max.saturating_sub(out.len());
        let mut v: Vec<(f64, [i32; 4])> = self.glows.values().flatten().map(|p| ((p[0] as f64 + 0.5 - e[0]).powi(2) + (p[1] as f64 + 0.3 - e[1]).powi(2) + (p[2] as f64 + 0.5 - e[2]).powi(2), *p)).filter(|q| q.0 < 32.0 * 32.0).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.truncate(max);
        out.extend(v.into_iter().map(|(_, p)| { let c = crate::mesher::GLOW[p[3] as usize]; ([p[0] as f32 + 0.5, p[1] as f32 + 0.35, p[2] as f32 + 0.5, crate::mesher::glow_range(p[3] as usize)], [c[0] as f32, c[1] as f32, c[2] as f32]) })); out
    }
    /// Hauteur du soleil, négative la nuit.
    pub fn sun_height(&self) -> f64 { crate::det::sin((self.hour - 6.0) / 12.0 * std::f64::consts::PI) }
    /// Sous terre ? Neuf colonnes autour de l'œil : plus bas que le sol naturel et couvertes de roche. L'œil s'y fait en
    /// quelques secondes, dans un sens comme dans l'autre ; sous l'aven, la lumière du jour reprend le dessus.
    fn cave_step(&mut self, dt: f64) {
        self.cave_t -= dt;
        if self.cave_t <= 0.0 { self.cave_t = 0.25; let e = self.eye; let mut n = 0.0;
            for (dx, dz) in [(0, 0), (4, 0), (-4, 0), (0, 4), (0, -4), (3, 3), (-3, 3), (3, -3), (-3, -3)] {
                let (x, z) = (e[0].floor() as i32 + dx, e[2].floor() as i32 + dz); let ground = self.gen.column(x as f64, z as f64).h;
                if e[1] < ground - 3.0 && (e[1].floor() as i32 + 1..e[1].floor() as i32 + 48).any(|y| self.world.get(x, y, z).is_some_and(|b| is_opaque(b) && BLOCKS[b as usize].cat != "foliage")) { n += 1.0; } }
            self.cave_goal = n / 9.0; self.under_kind = if self.cave_goal > 0.3 { self.gen.hall_at(e) } else { None }; }
        let k = 1.0 - (-dt * if self.cave_goal > self.cave { 0.9 } else { 1.6 }).exp(); self.cave += (self.cave_goal - self.cave) * k;
    }
    /// La caméra est-elle sous l'eau ?
    pub fn under(&self) -> bool { self.world.get(self.eye[0].floor() as i32, self.eye[1].floor() as i32, self.eye[2].floor() as i32).is_some_and(is_wet) }
    /// Sous un toit ou dans une grotte, il ne pleut pas ; le feuillage laisse passer.
    pub fn covered(&self, e: [f64; 3]) -> bool {
        let (x, z, y0) = (e[0].floor() as i32, e[2].floor() as i32, e[1].floor() as i32 + 1);
        (y0..y0 + 24).any(|y| self.world.get(x, y, z).is_some_and(|b| b > 0 && BLOCKS[b as usize].cat != "foliage" && BLOCKS[b as usize].cat != "fluid"))
    }
    /// Eau qui coule autour du joueur : les étangs sont silencieux, seuls ruisseaux et chutes s'entendent.
    fn scan_water(&mut self) {
        let p = self.player.p; let (x0, z0) = (p[0].floor() as i32, p[2].floor() as i32); let (mut bd, mut fd) = (1e9, 1e9); self.brook = None; self.fall = None;
        for dz in (-24..=24).step_by(2) { for dx in (-24..=24).step_by(2) {
            let (x, z) = (x0 + dx, z0 + dz); let c = self.gen.column(x as f64, z as f64); let lvl = c.water; if lvl == 0.0 || c.still { continue; }
            let d = (dx * dx + dz * dz) as f64 + (lvl - p[1]) * (lvl - p[1]);
            if d < bd { bd = d; self.brook = Some([x as f64, lvl, z as f64]); }
            if d < fd { for (a, b) in [(2, 0), (-2, 0), (0, 2), (0, -2)] { let w = self.gen.column((x + a) as f64, (z + b) as f64).water; if w != 0.0 && lvl - w >= 3.0 { fd = d; self.fall = Some([x as f64, lvl - 2.0, z as f64]); break; } } }
        } }
    }
    /// Sons : ambiance, pas selon le bloc, musique selon la situation.
    fn audio_step(&mut self, dt: f64) {
        let (p, yaw) = (self.player.p, self.player.yaw); let eye = [p[0], p[1] + 1.6, p[2]]; self.sound.ear = eye; self.sound.yaw = yaw; let w = self.weather.state;
        self.water_t -= dt; if self.water_t <= 0.0 { self.water_t = 0.5; self.scan_water(); }
        let at = |s: &Self, q: [f64; 3]| s.world.get(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32);
        let wet = self.player.in_water; if wet && !self.was_wet && self.player.v[1] < -2.0 { self.sound.splash((-self.player.v[1] as f32 / 7.0).min(1.2)); let p = self.player.p; self.particules.gerbe(p, -self.player.v[1] / 7.0); } self.was_wet = wet;
        let below = at(self, [p[0], p[1] - 0.1, p[2]]).unwrap_or(0); let feet = at(self, [p[0], p[1] + 0.1, p[2]]).unwrap_or(0); let name = |b: Id| BLOCKS[b as usize].name; let pl = &self.player;
        if pl.ground && pl.speed > 1.0 {
            self.step_t -= dt * pl.speed;
            if self.step_t <= 0.0 { self.step_t = 2.1; let a = if pl.crouch { Allure::Accroupi } else if pl.speed > 5.8 { Allure::Course } else { Allure::Marche }; if a == Allure::Course && below > 0 && meuble(below) { let p = self.player.p; self.particules.poussiere(p, below, 3); } if snow_level(feet) > 0 { self.sound.pas(name(feet), None, a); } else if below > 0 { self.sound.pas(name(below), if feet != below && feet > 0 { Some(name(feet)) } else { None }, a); }
                // l'armure bouge avec le pas : la plus bruyante portée (plaques, mailles, chitine, cuir, fourrure ; le tissu se tait)
                let rang = |c: &str| ["fourrure", "cuir", "chitine", "mailles", "plaques"].iter().position(|x| *x == c);
                if let Some(c) = self.equip.iter().flatten().map(|st| crate::audio::armure_classe(st.item)).filter(|c| rang(c).is_some()).max_by_key(|c| rang(c)) { if a != Allure::Accroupi || c == "plaques" { self.sound.action(&format!("arm_bouge_{c}")); } } } // dans la neige, c'est elle qui craque
        } else if wet && pl.speed > 1.0 { self.step_t -= dt * pl.speed; if self.step_t <= 0.0 { self.step_t = 2.6; self.sound.step("water", None); } }
        if pl.ground && !self.was_ground && self.fall_v < -7.0 && !pl.fly && below > 0 { self.sound.land(name(below)); if meuble(below) { let p = self.player.p; self.particules.poussiere(p, below, 10); } }
        self.was_ground = pl.ground; let vy = pl.v[1]; self.fall_v = if vy < -1.0 { vy } else if pl.ground { self.fall_v * 0.5 } else { self.fall_v };
        // Taïga : le vent passe dans les sapins ; de temps en temps une branche casse sous le poids de la neige.
        self.sound.breeze = (0.13 * self.taiga + 0.07 * self.steppe + 0.16 * self.highlands + 0.2 * self.mountains * (0.5 + self.player.p[1].clamp(70.0, 115.0) / 90.0)) as f32; /* en montagne, le vent forcit avec l'altitude */ self.branch_t -= dt;
        if self.branch_t <= 0.0 { self.branch_t = 14.0 + 30.0 * (crate::noise::hash_float(self.elapsed as i32, 7, self.seed, 3)); if self.taiga > 0.5 { let a = self.elapsed * 2.39; self.sound.branch([p[0] + a.sin() * 22.0, p[1] + 4.0, p[2] + a.cos() * 22.0]); } }
        self.env_t -= dt;
        if self.env_t <= 0.0 {
            self.env_t = 0.2; let covered = self.covered(eye); let sub = at(self, eye).is_some_and(is_wet); let brook = if self.flow.quiet < 2.0 { self.flow.last.or(self.brook) } else { self.brook }; let surf = (self.sea * 2.5).min(1.0) * (0.55 + 0.45 * (self.elapsed * 0.75).sin().abs()) * if sub { 0.25 } else { 1.0 }; /* les vagues : un souffle qui enfle et retombe */ self.sound.env(w.cloud, w.rain * (1.0 - self.taiga), covered, sub, brook, self.fall, surf);
            self.sound.tk_tenu(self.aeth.pouvoirs.tenu.is_some()); /* le bloc tenu par la télékinésie : la boucle de maintien */
            let now = self.elapsed; self.built.retain(|t| now - t < 25.0);
            self.decor_sonore(p, covered, sub, w.cloud, w.rain);
            // l'intensité du combat : combien d'ennemis vous attaquent de près, un patron, votre vie, un coup reçu à l'instant
            let (mut assaillants, mut patron) = (0usize, false);
            for f in self.horde.foes.iter().filter(|f| f.dead == 0.0 && matches!(f.state, crate::hostile::Ai::Combat | crate::hostile::Ai::Poursuite)) {
                let d2 = (f.p[0] - p[0]).powi(2) + (f.p[1] - p[1]).powi(2) + (f.p[2] - p[2]).powi(2); if d2 < 18.0 * 18.0 { assaillants += 1; if crate::hostile::bestiary().species[f.sp].boss { patron = true; } } }
            let attaque = self.horde.foes.iter().any(|f| f.dead == 0.0 && f.state == crate::hostile::Ai::Combat && (f.p[0] - p[0]).powi(2) + (f.p[2] - p[2]).powi(2) < 14.0 * 14.0);
            self.sound.intensite(intensite_combat(assaillants, patron, self.vit[0] / 100.0, now - self.hurt_at));
            self.sound.mood(pick_mood(Situation { hurt: now - self.hurt_at < 12.0, enemy: attaque, food: self.vit[1], water: self.vit[2], submerged: sub, underground: p[1] < self.gen.column(p[0], p[2]).h - 4.0 && covered, building: self.built.len() >= 3, night: self.sun_height() < 0.0, rain: w.rain > 0.5, aetheria: crate::aetheria::inside(p[0], p[2]) }));
        }
    }
    /// Les éléments du décor qui font chacun leur bruit, à leur place (appelé tous les 0,2 s) : les oiseaux dans les arbres
    /// le jour, le hibou la nuit, les grillons dans l'herbe, les grenouilles près de l'eau, les gouttes dans les grottes, les
    /// rafales, le tonnerre de l'orage (de vraies prises : voir tools/sons/reels.py).
    fn decor_sonore(&mut self, p: [f64; 3], covered: bool, sub: bool, cloud: f64, rain: f64) {
        let t = (self.elapsed * 5.0) as i32; let seed = self.seed; let alea = |k: i32| crate::noise::hash_float(t, k, seed, 911);
        let sol = self.gen.column(p[0], p[2]).h; let sous_terre = p[1] < sol - 4.0 && covered; let soleil = self.sun_height();
        let dehors = !covered && !sub && !sous_terre && !crate::aetheria::inside(p[0], p[2]);
        let autour = |d0: f64, d1: f64, k: i32| { let a = alea(k) * std::f64::consts::TAU; let d = d0 + (d1 - d0) * alea(k + 1); [p[0] + a.cos() * d, p[1], p[2] + a.sin() * d] };
        let dt = 0.2;
        // les grillons : la nuit, dehors, au sec, là où pousse l'herbe (ni désert, ni taïga enneigée, ni plein bois)
        let herbe = (1.0 - self.desert - 0.7 * self.taiga - 0.5 * self.woods - self.sea).clamp(0.0, 1.0);
        let nuit = ((-soleil - 0.02) / 0.15).clamp(0.0, 1.0);
        self.sound.grillons(if dehors && rain < 0.15 { (nuit * herbe) as f32 } else { 0.0 });
        if !dehors && !sous_terre { return; }
        if sous_terre { // une goutte qui tombe quelque part dans la grotte
            if alea(1) < dt * 0.35 { let mut q = autour(3.0, 12.0, 2); q[1] = p[1] + 1.0 + 3.0 * alea(4); self.sound.decor(q, "amb_goutte", 18.0, 0.9); }
            return;
        }
        let bois = self.woods.clamp(0.0, 1.0);
        let dans_un_arbre = |q: [f64; 3], s: &Self| [q[0], s.gen.column(q[0], q[2]).h + 4.0 + 4.0 * alea(9), q[2]];
        if soleil > 0.05 && rain < 0.3 && bois > 0.12 && alea(5) < dt * 0.45 * bois { let q = dans_un_arbre(autour(6.0, 26.0, 6), self); self.sound.decor(q, "amb_oiseau", 34.0, 1.0); }
        if nuit > 0.5 && rain < 0.3 && bois > 0.25 && alea(10) < dt / 40.0 { let q = dans_un_arbre(autour(12.0, 35.0, 11), self); self.sound.decor(q, "amb_hibou", 55.0, 1.0); }
        if let Some(b) = self.brook { if (nuit > 0.3 || soleil < 0.12) && rain < 0.6 && alea(13) < dt * 0.25 { let q = [b[0] + 4.0 * (alea(14) - 0.5), b[1], b[2] + 4.0 * (alea(15) - 0.5)]; self.sound.decor(q, "amb_grenouille", 24.0, 1.0); } }
        let tempete = rain.max((cloud - 0.72).max(0.0) / 0.28 * 0.4);
        if (self.sound.breeze > 0.12 || tempete > 0.35) && alea(16) < dt / 18.0 { let mut q = autour(15.0, 30.0, 17); q[1] += 6.0; self.sound.decor(q, "amb_rafale", 50.0, 1.0); }
        if rain > 0.65 && cloud > 0.85 && alea(18) < dt / 22.0 { self.sound.tonnerre(alea(19) as f32); }
    }
    /// Caméra : tête du joueur, ou épaule retenue par le terrain pour garder le héros au tiers gauche.
    pub fn camera(&mut self, dt: f64) -> ([f64; 3], [f64; 3]) {
        let (head, f, yaw) = (self.player.eye(), self.player.forward(), self.player.yaw);
        if !self.third { return (head, f); }
        let (right, back) = ([yaw.cos(), 0.0, -yaw.sin()], [-f[0], -f[1], -f[2]]); let anchor = [head[0] - right[0] * 0.8, head[1] + 0.42, head[2] - right[2] * 0.8]; let mut d = 4.2;
        if let Some((_, t)) = raycast(&self.world, anchor, back, d + 0.3, &|_, _, _, b| is_deco(b) || is_leaf(b)) { d = (t - 0.3).max(0.5); }
        let k = if d < self.cam_dist { 0.5 } else { 0.08 }; self.cam_dist += (d - self.cam_dist) * if dt > 0.0 { k } else { 1.0 };
        ([anchor[0] + back[0] * self.cam_dist, anchor[1] + back[1] * self.cam_dist, anchor[2] + back[2] * self.cam_dist], f)
    }
    /// Ce que le rendu doit dessiner du personnage.
    pub fn draws(&self, md: &Models, view: &crate::view::M4) -> Vec<Draw> {
        let held = self.inv[self.sel].and_then(|s| md.held(s.item)); let p = &self.player;
        let roll = p.rolling().then_some((p.roll_t / crate::player::ROLL_TIME, p.roll_local));
        let mut o = if self.third { self.anim.third(md, p.p, match self.ride.and_then(|id| self.wild.by_id(id)) { Some(k) => self.wild.all[k].yaw /* en selle, le corps suit sa monture */, None if self.boat.is_some_and(|k| k < self.boats.len()) => self.boats[self.boat.unwrap()].yaw /* en barque, face à l'avant */, None if self.flyer.is_some_and(|k| k < self.flyers.len()) => self.flyers[self.flyer.unwrap()].yaw, None => if p.speed > 0.2 && roll.is_none() { p.move_yaw } else { p.yaw } }, p.pitch, held, roll, self.equip.map(|e| e.map(|st| crate::actors::family(st.item)))) } else { self.anim.first(md, view, held, self.shield().map(|st| crate::actors::family(st.item)), self.equip[1].as_ref().map(|st| crate::actors::family(st.item))) };
        let n0 = o.len(); o.extend(self.fauna.draws(md)); o.extend(self.wild.draws(md)); o.extend(self.horde.draws(md)); o.extend(self.town.draws(md)); o.extend(self.battants_draws(md)); if !self.aeth.folk.is_empty() { o.extend(crate::aeth_pnj::draws(&self.aeth.folk, md, self.eye, 90.0)); o.extend(self.marques(md)); o.extend(self.terres_draws(md)); } o.extend(self.loose_draws(md)); o.extend(self.shelf_draws(md)); o.extend(self.boat_draws(md)); o.extend(self.flyer_draws(md)); o.extend(self.leaves_draws(md));
        // Les torches et les feux éclairent aussi les bêtes, les créatures et les villageois : le niveau de lumière posée
        // là où se tient chaque pièce part avec elle (la partie entière paire de `hurt`, lue par le shader).
        for d in o[n0..].iter_mut() { let lv = self.lamp_at(d.m[12].floor() as i32, (d.m[13] + 0.3).floor() as i32, d.m[14].floor() as i32); if lv > 0 { d.hurt += 2.0 * lv as f32; } }
        o.extend(self.lava_fx_draws(md)); o.extend(self.pouvoirs_draws(md)); if self.in_aetheria() { o.extend(self.cachots_draws(md)); o.extend(self.geolier_draws(md)); o.extend(self.infini_draws(md)); o.extend(self.chronos_draws(md)); o.extend(self.crise_draws(md)); o.extend(self.puits_draws(md)); o.extend(self.azrael_draws(md)); o.extend(self.guerre_draws(md)); o.extend(self.siege_draws(md)); }
        // Flèches en vol ou plantées, dans l'axe de leur trajectoire ; le bouchon de la ligne, qui plonge quand ça mord.
        for a in &self.arrows { let h = a.v[0].hypot(a.v[2]).max(1e-6); o.push(Draw { m: crate::view::trs(a.p[0], a.p[1], a.p[2], a.v[0].atan2(a.v[2]), -(a.v[1] / h).atan(), 1.0), r: md.part("arrow"), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); }
        if let Some(l) = self.line { let dip = if self.elapsed >= l.bite && self.elapsed <= l.bite + crate::outdoors::BITE_WINDOW { -0.12 - 0.05 * (self.elapsed * 18.0).sin() } else { 0.02 * (self.elapsed * 2.0).sin() }; o.push(Draw { m: crate::view::trs(l.spot[0], l.spot[1] + dip, l.spot[2], 0.0, 0.0, 1.0), r: md.part("bobber"), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); }
        for (k, s) in self.stashes.iter().enumerate() { o.push(Draw { m: crate::view::trs(s.p[0], s.p[1], s.p[2], k as f64 * 2.4 + 0.6, 0.0, 1.0), r: md.part("stash"), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); } if let Some(f) = &self.falling { o.extend(f.draws(md)); } self.camp_draws(md, &mut o); o
    }
    /// Où irait le bloc tenu, et serait-il accepté ?
    /// Aperçu de pose : la case, si la pose est possible, et la forme (au plus deux boîtes, relatives à la case).
    pub fn ghost(&self) -> Option<([i32; 3], bool)> {
        if let Some((lo, _)) = self.select_box() { return Some((lo, true)); } // la boîte des coins, quand on ne tient rien à poser
        let (t, st) = (self.target?, self.inv[self.sel]?); item(st.item)?.block?;
        match self.plan() { Some(v) => Some((v[0].0, true)), None => Some((Self::place_spot(&t), false)) }
    }
    pub fn ghost_boxes(&self) -> Vec<[f64; 6]> {
        if let Some((lo, hi)) = self.select_box() { return vec![[-0.02, -0.02, -0.02, (hi[0] - lo[0]) as f64 + 1.02, (hi[1] - lo[1]) as f64 + 1.02, (hi[2] - lo[2]) as f64 + 1.02]]; }
        let Some(v) = self.plan() else { return Vec::new() }; let o = v[0].0; let mut out = Vec::new();
        for (p, id) in &v { let d = [(p[0] - o[0]) as f64, (p[1] - o[1]) as f64, (p[2] - o[2]) as f64]; for b in crate::shapes::own_boxes(*id, false).unwrap_or_else(|| vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]) { out.push([b[0] + d[0], b[1] + d[1], b[2] + d[2], b[3] + d[0], b[4] + d[1], b[5] + d[2]]); } }
        out.truncate(2); out
    }
    pub fn progress(&self) -> f64 { match self.target { Some(_) if self.mine_key.is_some() => (self.mine_t / self.mine_need.max(0.01)).min(1.0), _ => 0.0 } }
    pub fn set_creative(&mut self, on: bool) { self.creative = on; if !on { self.player.fly = false; } }
}
