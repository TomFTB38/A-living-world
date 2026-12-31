//! Interface dessinée en quads : réticule, barre d'objets, indicateurs de survie, inventaire avec équipement et statut,
//! coffre, livre de recettes, menu. Le texte vient d'un atlas Inter ; les icônes sont les vrais objets, rendus en 3D une fois.
use crate::font_data as fd;
use crate::gpu::ICON_COLS;
use crate::needs;
use alw_core::data::{def, Station, SLOTS};
use alw_core::map::{unpack, Atlas, STEP, ZOOMS};
use alw_core::play::{book, cook_variants, cut_variants, unknown, BOOK_CATS};
use alw_core::session::{item, order, tabs, Session, CHEST0, CHEST_SIZE, COOK0, CUT0, EQUIP0, FUEL0, INV_SIZE};
use alw_core::survival::{group_label, recipes, PROFILES, SKILLS};
pub const VERT: usize = 36; // octets par sommet : position, uv, couleur, couche
#[derive(Default)]
pub struct Ui { pub data: Vec<f32>, w: f32, h: f32 }
type C = [f32; 4];
const LAYER_FLAT: f32 = -1.0; const LAYER_TEXT: f32 = -2.0; const LAYER_ICON: f32 = -3.0; const LAYER_LOGO: f32 = -4.0;
const INK: C = [0.96, 0.95, 0.9, 1.0]; const DIM: C = [0.74, 0.76, 0.69, 0.95]; const PANEL: C = [0.075, 0.09, 0.08, 0.93]; const WELL: C = [0.0, 0.0, 0.0, 0.32]; const ACCENT: C = [0.55, 0.78, 0.42, 1.0]; const BAD: C = [1.0, 0.45, 0.38, 1.0]; const GOLD: C = [0.95, 0.78, 0.36, 1.0];
/// Ce que la souris peut viser dans l'inventaire. `Slot` couvre le sac, le coffre ouvert et l'équipement.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Hit { Slot(usize), Catalog(&'static str), Tab(usize), Book(usize), BookCat(usize), Page(i32), Search, Craft(bool), Scroll(i32), /** atelier de taille : une variante à tailler */ Cut(&'static str), /** four, feu de camp : ce qu'on choisit de tirer du matériau posé */ Cook(&'static str), /** atelier de taille : tailler (true) ou ses recettes (false) */ Mode(bool) }
fn scale(h: f32) -> f32 { (h / 900.0).clamp(0.8, 2.0) }
/// Échelle de l'inventaire de survie : assez petite pour que les trois panneaux tiennent en largeur.
fn inv_scale(w: f32, h: f32) -> f32 { scale(h).min(w / 1300.0).max(0.6) }
const BOOK_COLS: usize = 5; const BOOK_ROWS: usize = 4;
/// Rangées visibles du catalogue créatif, et rangées de l'onglet en cours.
pub const CAT_ROWS: usize = 4;
pub fn cat_rows(s: &Session) -> usize { tabs()[s.tab.min(tabs().len() - 1)].1.len().div_ceil(9) }
/// Disposition de l'écran d'inventaire, partagée par le dessin et la souris : [x, y, largeur, hauteur].
/// La souris est-elle hors du panneau de l'inventaire (là où lâcher un objet le jette au sol) ?
pub fn outside_panel(s: &Session, w: f32, h: f32, m: [f32; 2]) -> bool {
    let l = layout(s, w, h); if l.is_empty() { return false; } let pad = 40.0 * scale(h);
    let (x0, y0) = l.iter().fold((f32::MAX, f32::MAX), |a, r| (a.0.min(r.1[0]), a.1.min(r.1[1]))); let (x1, y1) = l.iter().fold((f32::MIN, f32::MIN), |a, r| (a.0.max(r.1[0] + r.1[2]), a.1.max(r.1[1] + r.1[3])));
    m[0] < x0 - pad || m[0] > x1 + pad || m[1] < y0 - pad - 30.0 * scale(h) || m[1] > y1 + pad
}
pub fn layout(s: &Session, w: f32, h: f32) -> Vec<(Hit, [f32; 4])> {
    let creative = s.creative; let k = if creative { scale(h) } else { inv_scale(w, h) }; let c = 58.0 * k; let g = 5.0 * k; let cell = c + g; let tw = 9.0 * c + 8.0 * g; let mut o = Vec::new();
    if creative {
        // Les onglets sur deux rangées : avec Mobilier et Décor, une seule rangée serait illisible.
        let x0 = (w - tw) * 0.5; let top = h * 0.5 - 300.0 * k; let per = tabs().len().div_ceil(2); let tb = (tw - (per as f32 - 1.0) * g) / per as f32; let th = 28.0 * k; let half = (th + g) * 0.5;
        for i in 0..tabs().len() { let (r, cl) = (i / per, i % per); o.push((Hit::Tab(i), [x0 + cl as f32 * (tb + g), top - half + r as f32 * (th + g), tb, th])); }
        let y1 = top + th + half + 10.0 * k;
        // Le catalogue défile par rangées (molette, ou les flèches à droite) : tout l'onglet reste accessible.
        let list = &tabs()[s.tab.min(tabs().len() - 1)].1; let row0 = s.cat_row.min(cat_rows(s).saturating_sub(CAT_ROWS));
        for (i, id) in list.iter().skip(row0 * 9).take(CAT_ROWS * 9).enumerate() { let (r, cl) = (i / 9, i % 9); o.push((Hit::Catalog(id), [x0 + cl as f32 * cell, y1 + r as f32 * cell, c, c])); }
        if cat_rows(s) > CAT_ROWS { let sx = x0 + tw + 10.0 * k; o.push((Hit::Scroll(-1), [sx, y1, 22.0 * k, 26.0 * k])); o.push((Hit::Scroll(1), [sx, y1 + 4.0 * cell - g - 26.0 * k, 22.0 * k, 26.0 * k])); }
        let y = y1 + 4.0 * cell + 16.0 * k; inv_grid(&mut o, x0, y, c, cell, k); return o;
    }
    let (lw, bw, gap) = (250.0 * k, BOOK_COLS as f32 * cell - g, 46.0 * k); let total = lw + gap + tw + gap + bw; let xl = (w - total) * 0.5; let x0 = xl + lw + gap; let xb = x0 + tw + gap;
    // Un coffre : trois rangées au-dessus du sac ; deux coffres côte à côte : six rangées, le tout remonte.
    let cells = s.chest_cells(); let rows = (cells / 9) as f32; let y = h * 0.5 - 110.0 * k + if cells > 0 { 115.0 * k + (rows - 3.0) * 30.0 * k } else { 0.0 };
    if cells > 0 { let yc = y - rows * cell - 50.0 * k; for i in 0..cells { o.push((Hit::Slot(CHEST0 + i), [x0 + (i % 9) as f32 * cell, yc + (i / 9) as f32 * cell + if i >= CHEST_SIZE { 6.0 * k } else { 0.0 }, c, c])); } }
    inv_grid(&mut o, x0, y, c, cell, k);
    // L'équipement ne remonte pas avec un grand coffre : il resterait sinon coupé en bas de l'écran.
    let ye = y.min(h * 0.5 - 70.0 * k); for i in 0..SLOTS.len() { o.push((Hit::Slot(EQUIP0 + i), [xl, ye + i as f32 * cell, c, c])); }
    // L'atelier de taille : deux boutons dans l'en-tête (tailler, ou ses recettes) ; en mode taille, la case où poser le bloc
    // et la grille de ses variantes remplacent le livre.
    let yb = h * 0.5 - 300.0 * k;
    if s.at_station.is_some_and(|a| matches!(a.0, Station::Mason | Station::Furnace | Station::Fire)) { let (mw, mh) = (84.0 * k, 24.0 * k); o.push((Hit::Mode(true), [xb + bw - 2.0 * mw - g, yb - 78.0 * k, mw, mh])); o.push((Hit::Mode(false), [xb + bw - mw, yb - 78.0 * k, mw, mh])); }
    // Four et feu de camp : la case du matériau, dessous celle du combustible, puis ce qu'on peut tirer du matériau posé.
    if let Some(at) = s.cooking() {
        let big = c * 1.3; let y0 = yb + 16.0 * k; o.push((Hit::Slot(COOK0), [xb + 8.0 * k, y0, big, big])); o.push((Hit::Slot(FUEL0), [xb + 8.0 * k, y0 + big + 52.0 * k, big, big]));
        if let Some(src) = s.cook_in { let yg = y0 + 2.0 * big + 52.0 * k + 84.0 * k; for (j, v) in cook_variants(at, src.item).into_iter().take(BOOK_COLS * 4).enumerate() { o.push((Hit::Cook(v.out), [xb + (j % BOOK_COLS) as f32 * cell, yg + (j / BOOK_COLS) as f32 * cell, c, c])); } }
        return o;
    }
    if s.cutting() {
        let big = c * 1.3; o.push((Hit::Slot(CUT0), [xb, yb + 8.0 * k, big, big]));
        if let Some(src) = s.cut_in { let yg = yb + 8.0 * k + big + 44.0 * k; for (j, v) in cut_variants(src.item).into_iter().take(BOOK_COLS * 6).enumerate() { o.push((Hit::Cut(v.out), [xb + (j % BOOK_COLS) as f32 * cell, yg + (j / BOOK_COLS) as f32 * cell, c, c])); } }
        return o;
    }
    // Livre de recettes : deux rangées d'onglets, la recherche, la grille, les pages, le détail et ses boutons.
    let th = 26.0 * k; let names = 1 + BOOK_CATS.len(); let per = names.div_ceil(2);
    for i in 0..names { let (r, cl) = (i / per, i % per); let n = if r == 0 { per } else { names - per }; let tbw = (bw - (n as f32 - 1.0) * g) / n as f32; o.push((Hit::BookCat(i), [xb + cl as f32 * (tbw + g), yb + r as f32 * (th + g), tbw, th])); }
    let ys = yb + 2.0 * (th + g) + 4.0 * k; o.push((Hit::Search, [xb, ys, bw, 28.0 * k]));
    let yg = ys + 36.0 * k; let list = book(s, cat_of(s.book.cat), &s.book.search); let page = s.book.page.min(list.len().saturating_sub(1) / (BOOK_COLS * BOOK_ROWS));
    for (j, r) in list.iter().skip(page * BOOK_COLS * BOOK_ROWS).take(BOOK_COLS * BOOK_ROWS).enumerate() { o.push((Hit::Book(*r), [xb + (j % BOOK_COLS) as f32 * cell, yg + (j / BOOK_COLS) as f32 * cell, c, c])); }
    let yp = yg + BOOK_ROWS as f32 * cell + 2.0 * k; o.push((Hit::Page(-1), [xb, yp, 40.0 * k, 26.0 * k])); o.push((Hit::Page(1), [xb + bw - 40.0 * k, yp, 40.0 * k, 26.0 * k]));
    let yd = yp + 36.0 * k; let bh = 32.0 * k; let yc = yd + 222.0 * k; o.push((Hit::Craft(false), [xb, yc, bw * 0.62, bh])); o.push((Hit::Craft(true), [xb + bw * 0.62 + g, yc, bw * 0.38 - g, bh]));
    o
}
fn inv_grid(o: &mut Vec<(Hit, [f32; 4])>, x0: f32, y: f32, c: f32, cell: f32, k: f32) {
    for r in 0..3 { for cl in 0..9 { o.push((Hit::Slot(9 + r * 9 + cl), [x0 + cl as f32 * cell, y + r as f32 * cell, c, c])); } }
    for cl in 0..9 { o.push((Hit::Slot(cl), [x0 + cl as f32 * cell, y + 3.0 * cell + 12.0 * k, c, c])); }
}
/// Catégorie du livre : 0 montre tout.
pub fn cat_of(i: usize) -> Option<&'static str> { if i == 0 { None } else { BOOK_CATS.get(i - 1).map(|c| c.0) } }
fn inside(m: [f32; 2], r: [f32; 4]) -> bool { m[0] >= r[0] && m[1] >= r[1] && m[0] < r[0] + r[2] && m[1] < r[1] + r[3] }
pub fn hit_at(s: &Session, w: f32, h: f32, m: [f32; 2]) -> Option<Hit> { layout(s, w, h).into_iter().find(|x| inside(m, x.1)).map(|x| x.0) }
/// La recette montrée en détail : celle sous la souris, sinon la dernière choisie.
pub fn shown(s: &Session, w: f32, h: f32, m: [f32; 2]) -> Option<usize> { match hit_at(s, w, h, m) { Some(Hit::Book(r)) => Some(r), _ => s.book.sel } }
pub const WEATHERS: [&str; 5] = ["Auto", "Clair", "Nuageux", "Pluie", "Brouillard"];
pub const QUALITIES: [&str; 5] = ["Minimale", "Basse", "Moyenne", "Haute", "Ultra"];
pub const MOODS: [&str; 6] = ["Auto", "Calme", "Nuit", "Construction", "Suspense", "Danger"];
const VOLS: [&str; 6] = ["Volume général", "Effets", "Musique", "Luminosité", "Sensibilité de la souris", "Champ de vision"];
/// Curseur de luminosité vers exposition : au milieu, l'image validée, plus sobre que la première version.
pub fn bright(v: f32) -> f32 { 0.6 + 0.5 * v }
const CREDITS: [&str; 19] = ["Musique générée par le jeu. Sons retravaillés pour le jeu.", "# Licence CC BY 3.0 · creativecommons.org/licenses/by/3.0", "crack : Benboncan · splash : AGFX · hurt : sonictechtonic (freesound.org)", "Ours : tbsounddesigns, YleArkisto · Cheval : GoodListener, ERH", "Mouton : Blender Foundation · Araignée : columbia23 · Chauve-souris : suonho", "Hibou : Mike Koenig · Cardinal : PsychoBird · Rouge-gorge : reinsamba", "Corbeau : inchadney · Renard : rogerforeman (prises réunies par VoxeLibre et Ambience)", "# Licence CC BY-SA 3.0 · creativecommons.org/licenses/by-sa/3.0", "Armes, impacts, arc, animaux, voix d'hommes, tonnerre, chute d'eau, rafales :", "0 A.D. par Wildfire Games, wildfiregames.com (sons modifiés, même licence)", "# Licence MIT", "Cochon, ver des sables : TenPlus1 (mobs_redo) · Oiseaux, grenouilles : ElCeejo (Animalia)", "# Licence CC0", "Kenney (Impact Sounds), worthahep88, lolamadeus, Sheyvan, blukotek, Yuval, Zozzy,", "Bird_man, evsecrets, kessir, rubberduck, toefur, Darsycho, Under7dude, haratman,", "spookymodem, Cribbler, pauliw, felix.blume, richwise, RutgerMuller, SecureSubset,", "IceVFX, UncleSigmund, kddekadenz, VoxeLibre, Mineclonia", "# Police de l'interface", "Inter, SIL Open Font License 1.1"]; // « # » : un intitulé
/// Réglages du menu. `profile` reflète le profil de survie de la partie ; `hud` : mode des indicateurs ; `alt` : touche Alt tenue.
pub struct Menu { pub open: bool, pub credits: bool, pub weather: usize, pub mood: usize, pub vol: [f32; 6], pub quality: usize, pub confirm: bool, pub profile: usize, pub hud: usize, pub reduce: bool, pub marker: bool, pub alt: bool, pub autostep: bool,
    /// Page des commandes, conseils de départ, touches (deux par action, par leur nom), touche attendue pour une action, écran titre.
    pub controls: bool, pub tips: bool, pub binds: Vec<[String; 2]>, pub listen: Option<(usize, usize)>, pub title: Option<Title> }
/// Les actions qu'on peut attribuer à une touche, dans l'ordre de `Menu::binds`.
pub const ACTIONS: [&str; 19] = ["Avancer", "Reculer", "Aller à gauche", "Aller à droite", "Sauter", "Courir", "S'accroupir", "Roulade", "Inventaire et recettes", "Carte", "Journal des villages", "Vue à la troisième personne", "Tourner le bloc", "Jeter (Maj : toute la pile)", "Carnet de quête", "Lame d'Éther", "Pouvoir d'Éther", "Changer de pouvoir", "Verrouiller la cible"];
pub const A_FWD: usize = 0; pub const A_BACK: usize = 1; pub const A_LEFT: usize = 2; pub const A_RIGHT: usize = 3; pub const A_JUMP: usize = 4; pub const A_SPRINT: usize = 5; pub const A_CROUCH: usize = 6; pub const A_ROLL: usize = 7;
pub const A_INV: usize = 8; pub const A_MAP: usize = 9; pub const A_JOURNAL: usize = 10; pub const A_VIEW: usize = 11; pub const A_TURN: usize = 12; pub const A_DROP: usize = 13; pub const A_QUEST: usize = 14; pub const A_BLADE: usize = 15; pub const A_POWER: usize = 16; pub const A_POWER_NEXT: usize = 17; pub const A_LOCK: usize = 18;
/// Touches par défaut, par leur nom affiché : ZQSD et WASD marchent toutes deux.
pub fn default_binds() -> Vec<[String; 2]> {
    [["Z", "W"], ["S", ""], ["Q", "A"], ["D", ""], ["Espace", ""], ["Maj", ""], ["Ctrl", ""], ["V", ""], ["E", ""], ["M", ""], ["J", ""], ["C", ""], ["R", ""], ["G", ""], ["L", ""], ["F", ""], ["X", ""], ["B", ""], ["Tab", ""]].iter().map(|b| [b[0].to_string(), b[1].to_string()]).collect()
}
impl Menu {
    pub fn new() -> Menu { Menu { open: false, credits: false, weather: 0, mood: 0, vol: [0.7, 0.7, 0.5, 0.5, 0.5, 0.5], quality: 0, confirm: false, profile: 1, hud: 1, reduce: false, marker: true, alt: false, autostep: true, controls: false, tips: true, binds: default_binds(), listen: None, title: None } }
    /// Une touche (par son nom) déclenche-t-elle cette action ?
    pub fn is(&self, a: usize, key: &str) -> bool { !key.is_empty() && self.binds[a].iter().any(|b| b == key) }
    /// Sensibilité de la souris en radians par point, champ de vision vertical en radians.
    pub fn sens(&self) -> f64 { 0.0008 + 0.003 * self.vol[4] as f64 }
    pub fn fov(&self) -> f64 { (55.0 + 50.0 * self.vol[5] as f64).to_radians() }
}
impl Default for Menu { fn default() -> Self { Menu::new() } }

/// Un monde enregistré : nom (celui du fichier), graine, profil, heures jouées, ancienneté de la dernière partie.
#[derive(Clone, Debug)] pub struct WorldInfo { pub name: String, pub seed: i32, pub profile: usize, pub hours: f64, pub age: String }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum TPage { Main, Worlds, New }
/// L'écran titre : page, mondes, monde choisi, champs du nouveau monde (nom, graine), profil, champ actif, suppression à confirmer.
#[derive(Clone, Debug)] pub struct Title { pub page: TPage, pub worlds: Vec<WorldInfo>, pub sel: usize, pub name: String, pub seed: String, pub profile: usize, pub field: usize, pub confirm: bool, pub current: String, pub scroll: usize, /** monde plat, pour construire */ pub flat: bool }
impl Title { pub fn new(worlds: Vec<WorldInfo>, current: &str) -> Title { Title { page: TPage::Main, sel: 0, name: String::new(), seed: String::new(), profile: 1, field: 0, confirm: false, current: current.to_string(), scroll: 0, worlds, flat: false } } }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum T { Continue, New, Worlds, Settings, Quit, Row(usize), Play, Delete, Back, Field(usize), Profile(usize), Create, Flat }
const ROWS: usize = 7;
pub fn title_layout(t: &Title, w: f32, h: f32) -> Vec<(T, [f32; 4])> {
    let k = scale(h); let mut o = Vec::new();
    match t.page {
        TPage::Main => {
            let (x, bw, bh) = (90.0 * k, 400.0 * k, 52.0 * k); let mut y = h * 0.42;
            if !t.current.is_empty() { o.push((T::Continue, [x, y, bw, bh + 14.0 * k])); y += bh + 26.0 * k; }
            for a in [T::New, T::Worlds, T::Settings, T::Quit] { o.push((a, [x, y, bw, bh])); y += bh + 12.0 * k; }
        }
        TPage::Worlds => {
            let (pw, rh) = ((820.0 * k).min(w - 40.0), 60.0 * k); let x = (w - pw) * 0.5; let y = h * 0.16;
            for (i, _) in t.worlds.iter().enumerate().skip(t.scroll).take(ROWS) { o.push((T::Row(i), [x + 20.0 * k, y + 80.0 * k + (i - t.scroll) as f32 * (rh + 6.0 * k), pw - 40.0 * k, rh])); }
            let by = y + 80.0 * k + ROWS as f32 * (rh + 6.0 * k) + 16.0 * k; let b = (pw - 40.0 * k - 2.0 * 12.0 * k) / 3.0;
            for (j, a) in [T::Play, T::Delete, T::Back].into_iter().enumerate() { o.push((a, [x + 20.0 * k + j as f32 * (b + 12.0 * k), by, b, 46.0 * k])); }
        }
        TPage::New => {
            let pw = (820.0 * k).min(w - 40.0); let x = (w - pw) * 0.5 + 20.0 * k; let iw = pw - 40.0 * k; let y = h * 0.16;
            o.push((T::Field(0), [x, y + 104.0 * k, iw, 44.0 * k])); let fw = iw * 0.6; o.push((T::Field(1), [x, y + 190.0 * k, fw, 44.0 * k])); o.push((T::Flat, [x + fw + 12.0 * k, y + 190.0 * k, iw - fw - 12.0 * k, 44.0 * k]));
            let b = (iw - 2.0 * 12.0 * k) / 3.0; for i in 0..PROFILES.len() { o.push((T::Profile(i), [x + i as f32 * (b + 12.0 * k), y + 276.0 * k, b, 96.0 * k])); }
            let b = (iw - 12.0 * k) / 2.0; o.push((T::Create, [x, y + 400.0 * k, b, 50.0 * k])); o.push((T::Back, [x + b + 12.0 * k, y + 400.0 * k, b, 50.0 * k]));
        }
    }
    o
}
pub fn title_at(t: &Title, w: f32, h: f32, p: [f32; 2]) -> Option<T> { title_layout(t, w, h).into_iter().find(|x| inside(p, x.1)).map(|x| x.0) }
/// Ce que change chaque profil, en une ligne.
pub fn profile_line(i: usize) -> String { let p = &PROFILES[i]; match i { 0 => "Besoins lents, blessures légères, dépouille gardée longtemps".into(), 1 => "Le jeu tel qu'il est pensé".into(), _ => format!("Besoins x{:.1}, blessures x{:.1}, dépouille {:.0} jours", p.needs, p.harm, p.stash_days) } }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum M { Resume, Weather(usize), Mood(usize), Quality(usize), Vol(usize), Credits, Back, Quit, NewWorld, Profile(usize), Hud(usize), Reduce, Marker, Tips, Controls, Bind(usize, usize), ResetKeys, AutoStep }
fn menu_panel(w: f32, h: f32) -> ([f32; 4], f32) { let k = scale(h).min(h / 800.0); let (pw, ph) = (680.0 * k, 702.0 * k); ([(w - pw) * 0.5, (h - ph) * 0.5, pw, ph], k) }
pub fn menu_layout(w: f32, h: f32, m: &Menu) -> Vec<(M, [f32; 4])> {
    let (p, k) = menu_panel(w, h); let (x0, tw) = (p[0] + 34.0 * k, p[2] - 68.0 * k); let bh = 40.0 * k; let g = 8.0 * k; let mut o = Vec::new();
    if m.credits { o.push((M::Back, [x0, p[1] + p[3] - 66.0 * k, tw, bh])); return o; }
    if m.controls {
        // Commandes : deux touches par action, puis sensibilité et champ de vision.
        let rh = 28.0 * k; let mut y = p[1] + 86.0 * k; let kw = 120.0 * k;
        for a in 0..ACTIONS.len() { for sl in 0..2 { o.push((M::Bind(a, sl), [x0 + tw - 2.0 * kw - g + sl as f32 * (kw + g), y, kw, rh - 4.0 * k])); } y += rh; }
        y += 14.0 * k; for i in 4..6 { o.push((M::Vol(i), [x0 + 230.0 * k, y + (i - 4) as f32 * 30.0 * k, tw - 230.0 * k, 22.0 * k])); }
        y += 72.0 * k; let b = (tw - 2.0 * g) / 3.0; o.push((M::AutoStep, [x0, y, b, bh])); o.push((M::ResetKeys, [x0 + b + g, y, b, bh])); o.push((M::Back, [x0 + 2.0 * (b + g), y, b, bh])); return o;
    }
    let mut y = p[1] + 70.0 * k; o.push((M::Resume, [x0, y, tw, bh])); y += bh + 32.0 * k;
    let row = |n: usize, y: f32, f: &dyn Fn(usize) -> M, o: &mut Vec<(M, [f32; 4])>| { let b = (tw - (n as f32 - 1.0) * g) / n as f32; for i in 0..n { o.push((f(i), [x0 + i as f32 * (b + g), y, b, 32.0 * k])); } };
    row(WEATHERS.len(), y, &M::Weather, &mut o); y += 64.0 * k;
    row(MOODS.len(), y, &M::Mood, &mut o); y += 64.0 * k;
    row(QUALITIES.len(), y, &M::Quality, &mut o); y += 64.0 * k;
    row(PROFILES.len(), y, &M::Profile, &mut o); y += 64.0 * k;
    row(needs::MODES.len(), y, &M::Hud, &mut o); y += 40.0 * k;
    let b = (tw - 2.0 * g) / 3.0; o.push((M::Reduce, [x0, y, b, 32.0 * k])); o.push((M::Marker, [x0 + b + g, y, b, 32.0 * k])); o.push((M::Tips, [x0 + 2.0 * (b + g), y, b, 32.0 * k])); y += 50.0 * k;
    for i in 0..4 { o.push((M::Vol(i), [x0 + 190.0 * k, y + i as f32 * 30.0 * k, tw - 190.0 * k, 22.0 * k])); }
    y += 4.0 * 30.0 * k + 12.0 * k;
    let b = (tw - 3.0 * g) / 4.0; for (j, a) in [M::Controls, M::Credits, M::NewWorld, M::Quit].into_iter().enumerate() { o.push((a, [x0 + j as f32 * (b + g), y, b, bh])); } o
}
pub fn menu_at(w: f32, h: f32, m: &Menu, p: [f32; 2]) -> Option<M> { menu_layout(w, h, m).into_iter().find(|x| inside(p, x.1)).map(|x| x.0) }
/// Bouton « Réapparaître » de l'écran de mort.
/// Fenêtre de dialogue d'un villageois, en images comme les ateliers : l'accueil en tuiles (une icône par réponse), les
/// échanges, commandes et projets en cartes (ce qu'on donne, ce qu'on reçoit) ; « Retour », « Au revoir » en boutons au pied.
/// Partagé par le dessin et la souris : le cadre, puis un rectangle par réponse, dans l'ordre des réponses.
pub fn dialog_layout(d: &alw_core::village::Dialog, w: f32, h: f32) -> ([f32; 4], Vec<[f32; 4]>) {
    use alw_core::village::DKind;
    let k = scale(h); let n = d.options.len(); let pw = (if d.kind == DKind::Main { 760.0 } else { 900.0 } * k).min(w - 40.0); let gap = 8.0 * k; let top = 168.0 * k;
    let card = |i: usize| d.kind != DKind::Main && d.pics.get(i).is_some_and(|p| !p.give.is_empty() || !p.get.is_empty());
    let (cw, ch) = if d.kind == DKind::Main { ((pw - 36.0 * k - gap) * 0.5, 54.0 * k) } else { ((pw - 36.0 * k - gap) * 0.5, if d.kind == DKind::Projects { 92.0 * k } else { 80.0 * k }) };
    let cards: Vec<usize> = (0..n).filter(|i| d.kind == DKind::Main || card(*i)).collect(); let rows = cards.len().div_ceil(2) as f32;
    let foot: Vec<usize> = (0..n).filter(|i| !cards.contains(i)).collect(); let fh = if foot.is_empty() { 0.0 } else { 46.0 * k };
    let ph = top + rows * (ch + gap) + fh + 34.0 * k; let (x, y) = ((w - pw) * 0.5, ((h - ph) * 0.5).max(12.0));
    let mut out = vec![[0.0; 4]; n];
    for (j, i) in cards.iter().enumerate() { out[*i] = [x + 18.0 * k + (j % 2) as f32 * (cw + gap), y + top + (j / 2) as f32 * (ch + gap), cw, ch]; }
    let bw = 170.0 * k; for (j, i) in foot.iter().enumerate() { out[*i] = [x + pw - 18.0 * k - (foot.len() - j) as f32 * (bw + gap) + gap, y + top + rows * (ch + gap) + 4.0 * k, bw, 36.0 * k]; }
    ([x, y, pw, ph], out)
}
pub fn dialog_at(s: &Session, w: f32, h: f32, m: [f32; 2]) -> Option<usize> { let d = s.dialog()?; dialog_layout(&d, w, h).1.iter().position(|r| inside(m, *r)) }
/// L'écran des compétences : le cadre, et les neuf cartes (trois branches en colonnes, trois étages en lignes), dans l'ordre de `SKILLS`.
pub fn skills_layout(w: f32, h: f32) -> ([f32; 4], Vec<[f32; 4]>) {
    let k = inv_scale(w, h); let (pw, ph) = (960.0 * k, 700.0 * k); let r = [(w - pw) * 0.5, (h - ph) * 0.5, pw, ph];
    let (cw, ch, gx, gy) = (282.0 * k, 142.0 * k, 27.0 * k, 34.0 * k); let x0 = r[0] + (pw - 3.0 * cw - 2.0 * gx) * 0.5; let y0 = r[1] + 150.0 * k;
    let mut o = Vec::new(); for b in 0..3 { for t in 0..3 { o.push([x0 + b as f32 * (cw + gx), y0 + t as f32 * (ch + gy), cw, ch]); } } (r, o)
}
pub fn skill_at(w: f32, h: f32, m: [f32; 2]) -> Option<usize> { skills_layout(w, h).1.iter().position(|r| inside(m, *r)) }
pub fn death_button(w: f32, h: f32) -> [f32; 4] { let k = scale(h); let (bw, bh) = (300.0 * k, 48.0 * k); [(w - bw) * 0.5, h * 0.58, bw, bh] }
pub fn death_at(w: f32, h: f32, m: [f32; 2]) -> bool { inside(m, death_button(w, h)) }
/// Coupe un texte en lignes qui tiennent dans une largeur.
/// Un texte tenu dans une largeur : coupé, avec des points de suspension s'il déborde.
fn fit(t: &str, z: f32, width: f32) -> String { if Ui::text_width(t, z) <= width { return t.to_string(); } let mut c: Vec<char> = t.chars().collect(); while !c.is_empty() { c.pop(); let s: String = c.iter().collect::<String>() + "..."; if Ui::text_width(&s, z) <= width { return s; } } "...".into() }
/// Où sont les réponses d'une conversation de la campagne (au-dessus de la réplique).
pub fn camp_choice_rects(n: usize, w: f32, h: f32) -> Vec<[f32; 4]> {
    let k = scale(h); let (bw, bh, bar) = ((760.0 * k).min(w - 80.0 * k), 150.0 * k, 58.0 * k); let top = h - bar - bh - 22.0 * k - 12.0 * k; let (x, rh, gap) = ((w - bw) * 0.5, 40.0 * k, 6.0 * k);
    (0..n).map(|i| [x, top - (n - i) as f32 * (rh + gap), bw, rh]).collect()
}
/// La réponse sous la souris.
pub fn camp_choice_at(s: &Session, w: f32, h: f32, m: [f32; 2]) -> Option<usize> { let v = s.camp_view()?; camp_choice_rects(v.choices.len(), w, h).iter().position(|r| inside(m, *r)) }
fn wrap(t: &str, z: f32, width: f32) -> Vec<String> { let mut out = Vec::new(); let mut line = String::new(); for w in t.split_whitespace() { let next = if line.is_empty() { w.to_string() } else { format!("{line} {w}") }; if Ui::text_width(&next, z) > width && !line.is_empty() { out.push(std::mem::replace(&mut line, w.to_string())); } else { line = next; } } if !line.is_empty() { out.push(line); } out }
impl Ui {
    /// Un cadre aux coins adoucis. Les grands panneaux ont une ombre portée, un liseré et un filet de couleur en tête ;
    /// les petits (cases, boutons) un relief discret : clair en haut, sombre en bas.
    fn panel(&mut self, r: [f32; 4], k: f32, c: C) {
        let e = 2.0 * k; let big = r[2] > 200.0 * k && r[3] > 140.0 * k;
        if big { let o = 6.0 * k; self.rect(r[0] + o, r[1] + o + e, r[2] - e, r[3] - e, [0.0, 0.0, 0.0, 0.22 * c[3]]); }
        self.rect(r[0] + e, r[1], r[2] - 2.0 * e, r[3], c); self.rect(r[0], r[1] + e, e, r[3] - 2.0 * e, c); self.rect(r[0] + r[2] - e, r[1] + e, e, r[3] - 2.0 * e, c);
        let t = k.max(1.0);
        if big {
            let line: C = [0.5, 0.58, 0.44, 0.35 * c[3]];
            self.rect(r[0] + e, r[1] + r[3] - t, r[2] - 2.0 * e, t, line); self.rect(r[0], r[1] + e, t, r[3] - 2.0 * e, line); self.rect(r[0] + r[2] - t, r[1] + e, t, r[3] - 2.0 * e, line);
            self.rect(r[0] + e, r[1], r[2] - 2.0 * e, 2.0 * t, [ACCENT[0], ACCENT[1], ACCENT[2], 0.8 * c[3]]);
            // Bandeau de titre, un peu plus clair, séparé du contenu par un filet.
            self.rect(r[0] + e, r[1] + 2.0 * t, r[2] - 2.0 * e, 48.0 * k, [1.0, 1.0, 1.0, 0.035 * c[3]]); self.rect(r[0] + 12.0 * k, r[1] + 50.0 * k, r[2] - 24.0 * k, t, [1.0, 1.0, 1.0, 0.07 * c[3]]);
        } else if c[3] > 0.05 {
            // Une case sombre est creusée (ombre en haut), un bouton est en relief (lumière en haut).
            let (hi, lo): (C, C) = ([1.0, 1.0, 1.0, 0.07 + 0.05 * c[3]], [0.0, 0.0, 0.0, 0.3 * c[3].max(0.4)]); let dark = c[0] + c[1] + c[2] < 0.15; let (a, b) = if dark { (lo, [1.0, 1.0, 1.0, 0.06]) } else { (hi, lo) };
            self.rect(r[0] + e, r[1], r[2] - 2.0 * e, t, a); self.rect(r[0] + e, r[1] + r[3] - t, r[2] - 2.0 * e, t, b);
        }
    }
    fn centered(&mut self, t: &str, r: [f32; 4], z: f32, c: C) { self.text(t, r[0] + (r[2] - Ui::text_width(t, z)) * 0.5, r[1] + (r[3] - z * 1.35) * 0.5, z, c); }
    /// Une case avec son objet : icône, nombre, usure d'un outil.
    fn slot_view(&mut self, s: &Session, st: Option<alw_core::session::Stack>, r: [f32; 4], k: f32, on: bool) {
        self.panel(r, k, if on { [1.0, 1.0, 1.0, 0.2] } else { WELL });
        let Some(st) = st else { return }; self.icon(st.item, r[0] + r[2] * 0.5, r[1] + r[3] * 0.5, r[2] * 0.43);
        if let Some(n) = st.n { if n > 1 || def(st.item).is_some_and(|d| d.stack > 1) { let t = n.to_string(); let z = 16.0 * k; self.text(&t, r[0] + r[2] - Ui::text_width(&t, z) - 4.0 * k, r[1] + r[3] - z - 4.0 * k, z, [1.0; 4]); } }
        if let Some(wv) = s.wear_of(&st) { if st.wear > 0 { let left = (1.0 - wv as f32).clamp(0.0, 1.0); let (bx, by, bw) = (r[0] + 6.0 * k, r[1] + r[3] - 7.0 * k, r[2] - 12.0 * k); self.rect(bx, by, bw, 3.0 * k, [0.0, 0.0, 0.0, 0.6]); self.rect(bx, by, bw * left, 3.0 * k, if left > 0.5 { ACCENT } else if left > 0.2 { GOLD } else { BAD }); } }
    }
    /// Bulle d'aide : plusieurs lignes, la première en titre.
    fn bubble(&mut self, lines: &[(String, C)], mouse: [f32; 2], k: f32) {
        if lines.is_empty() { return; } let z = 15.5 * k; let lh = 21.0 * k; let tw = lines.iter().enumerate().fold(0.0f32, |a, (i, l)| a.max(Ui::text_width(&l.0, if i == 0 { 18.0 * k } else { z })));
        let (bx, by) = ((mouse[0] + 16.0 * k).min(self.w - tw - 30.0 * k), (mouse[1] + 10.0 * k).min(self.h - lines.len() as f32 * lh - 20.0 * k));
        self.panel([bx, by, tw + 18.0 * k, lines.len() as f32 * lh + 12.0 * k], k, [0.03, 0.04, 0.03, 0.96]); for (i, (t, c)) in lines.iter().enumerate() { self.text(t, bx + 9.0 * k, by + 6.0 * k + i as f32 * lh, if i == 0 { 18.0 * k } else { z }, *c); }
    }
    fn item_lines(s: &Session, st: &alw_core::session::Stack, k: f32) -> Vec<(String, C)> {
        let Some(d) = def(st.item) else { return Vec::new() }; let mut l = vec![(d.label.to_string(), INK)];
        for line in wrap(d.desc, 15.5 * k, 320.0 * k) { l.push((line, DIM)); }
        if let Some(t) = d.tool { let (dmg, _) = t.strike(); let max = (t.mat.dur as f64 / PROFILES[s.profile].wear).round(); l.push((format!("Usure {} / {}  ·  coup {:.0}", st.wear, max, dmg), DIM)); }
        if let Some(f) = d.food { l.push((format!("Faim +{:.0}{}{}", f.hunger, if f.thirst != 0.0 { format!("  ·  soif {:+.0}", f.thirst) } else { String::new() }, if f.health != 0.0 { format!("  ·  vie {:+.0}", f.health) } else { String::new() }), if f.health < 0.0 { BAD } else { ACCENT })); }
        if let Some(w) = d.wear { l.push((format!("Se porte : {}{}{}{}", SLOTS.iter().find(|x| x.0 == w.slot).map_or("", |x| x.1), if w.warm != 0.0 { format!("  ·  chaleur {:+.0}", w.warm) } else { String::new() }, if w.armor > 0.0 { format!("  ·  armure {:.0}", w.armor) } else { String::new() }, if w.bag > 0.0 { format!("  ·  +{:.0} kg", w.bag) } else { String::new() }), ACCENT)); }
        if d.fuel > 0.0 { l.push((format!("Combustible : {:.0} s de feu", d.fuel * alw_core::survival::FUEL_SCALE), DIM)); }
        l.push((format!("{:.1} kg", d.mass * st.n.unwrap_or(1) as f64), DIM)); l
    }
    fn inventory(&mut self, s: &Session, w: f32, h: f32, mouse: [f32; 2]) {
        // Le monde s'assombrit, plus fort sur les bords.
        self.rect(0.0, 0.0, w, h, [0.02, 0.03, 0.03, 0.42]); for i in 0..10 { let f = i as f32 / 10.0; let b = w.min(h) * 0.05 * (1.0 - f); let a = [0.0, 0.0, 0.0, 0.05]; self.rect(0.0, 0.0, w, b, a); self.rect(0.0, h - b, w, b, a); self.rect(0.0, b, b, h - 2.0 * b, a); self.rect(w - b, b, b, h - 2.0 * b, a); }
        let k = if s.creative { scale(h) } else { inv_scale(w, h) }; let l = layout(s, w, h); let m = 22.0 * k; let cell = 63.0 * k; let tw = 9.0 * 58.0 * k + 8.0 * 5.0 * k;
        let first = l.iter().find(|r| matches!(r.0, Hit::Slot(i) if (9..INV_SIZE).contains(&i))).map(|r| r.1).unwrap(); let (x0, y0) = (first[0], first[1]); let bottom = y0 + 4.0 * cell + 12.0 * k;
        let rows = (s.chest_cells() / 9) as f32; let top = if s.creative { l[0].1[1] } else if s.chest.is_some() { y0 - rows * cell - 50.0 * k } else { y0 };
        self.panel([x0 - m, top - m - 30.0 * k, tw + 2.0 * m, bottom - top + 2.0 * m + 30.0 * k], k, PANEL);
        self.text(if s.creative { "Catalogue" } else if s.chest2.is_some() { "Grand coffre" } else if s.chest.is_some() { "Coffre" } else { "Inventaire" }, x0, top - 38.0 * k, 22.0 * k, INK);
        if s.chest.is_some() { self.text("Inventaire", x0, y0 - 30.0 * k, 17.0 * k, DIM); }
        if s.creative { let t = "Maj + clic : vers la barre  ·  clic droit : moitié du tas"; let z = 15.0 * k; self.text(t, x0 + tw - Ui::text_width(t, z), top - 33.0 * k, z, DIM); }
        else { let (c, cap) = (s.carried(), s.capacity()); let t = format!("{c:.1} / {cap:.0} kg"); let z = 15.0 * k; self.text(&t, x0 + tw - Ui::text_width(&t, z), top - 33.0 * k, z, if c > cap { BAD } else { DIM }); }
        let hover = hit_at(s, w, h, mouse); let mut tip: Vec<(String, C)> = Vec::new();
        let st6 = if s.creative { [true; 6] } else { s.stations() };
        if !s.creative {
            // Équipement et état du personnage, à gauche.
            let e0 = l.iter().find(|r| r.0 == Hit::Slot(EQUIP0)).map(|r| r.1).unwrap(); let (xl, lw) = (e0[0], 250.0 * k); let y0 = e0[1];
            self.panel([xl - m, y0 - m - 30.0 * k, lw + 2.0 * m, SLOTS.len() as f32 * cell + 100.0 * k + if s.skills.iter().any(|v| *v >= 1.0) { 44.0 * k } else { 0.0 } + 2.0 * m + 30.0 * k], k, PANEL); self.text("Personnage", xl, y0 - 38.0 * k, 22.0 * k, INK);
            // Emplacements vides : la silhouette de ce qui s'y porte, en sourdine.
            for (i, ghost) in ["leather_cap", "leather_jacket", "leather_pants", "leather_boots", "backpack", "wooden_shield"].iter().enumerate() { if s.equip[i].is_none() { let c = 58.0 * k; let (gx, gy) = (xl + c * 0.5, y0 + i as f32 * cell + c * 0.5); self.icon(ghost, gx, gy, c * 0.36); self.rect(xl, y0 + i as f32 * cell, c, c, [0.06, 0.07, 0.06, 0.72]); } }
            for (i, (_, name)) in SLOTS.iter().enumerate() { self.text(name, xl + cell + 4.0 * k, y0 + i as f32 * cell + 8.0 * k, 15.5 * k, DIM); if let Some(st) = s.equip[i] { if let Some(d) = def(st.item) { self.text(d.label, xl + cell + 4.0 * k, y0 + i as f32 * cell + 29.0 * k, 13.5 * k, INK); } } }
            let (warm, cool, armor, _, _) = s.worn(); let z = 14.5 * k; let mut y = y0 + SLOTS.len() as f32 * cell + 8.0 * k;
            let lines = [format!("Ressenti {:.0} °C  ·  corps {:.1} °C", s.air_here(), s.body), format!("Fatigue {:.0} %  ·  armure {:.0}", s.fatigue, armor), format!("Chaleur des habits {:+.0}{}", warm, if cool > 0.0 { format!(", fraîcheur {cool:.0}") } else { String::new() }), format!("Survie : {}", PROFILES[s.profile].name)];
            for t in lines { self.text(&t, xl, y, z, DIM); y += 20.0 * k; }
            let sk: Vec<String> = SKILLS.iter().zip(s.skills.iter()).filter(|(_, v)| **v >= 1.0).map(|(n, v)| format!("{n} {:+.0} %", (alw_core::survival::skill_bonus(*v) - 1.0) * 100.0)).collect();
            if !sk.is_empty() { for t in wrap(&sk.join("  ·  "), z, lw) { self.text(&t, xl, y, z, ACCENT); y += 20.0 * k; } }
            if s.cutting() { self.cutter(s, &l, w, h, k, hover, &mut tip); } else if let Some(at) = s.cooking() { self.cooker(s, at, &l, k, hover, &mut tip); } else {
            // Livre de recettes, à droite.
            let c0 = l.iter().find(|r| r.0 == Hit::BookCat(0)).map(|r| r.1).unwrap(); let bw = BOOK_COLS as f32 * cell - 5.0 * k; let xb = c0[0];
            let craft = l.iter().find(|r| r.0 == Hit::Craft(false)).map(|r| r.1).unwrap();
            // À un atelier, le livre devient son interface : son nom, sa teinte, son image, ses seuls ouvrages, son geste et sa jauge.
            let station = s.at_station.map(|a| a.0); let theme = station.map_or(PANEL, station_tint);
            let box_ = [xb - m, c0[1] - m - 30.0 * k, bw + 2.0 * m, craft[1] + craft[3] - c0[1] + 2.0 * m + 30.0 * k + if s.job.is_some() { 44.0 * k } else { 0.0 }]; self.panel(box_, k, theme); if let Some(st) = station { self.station_frame(st, box_, k, s.elapsed as f32); }
            if let Some(st) = station { let (name, icon, ..) = station_look(st); self.text(name, xb + 34.0 * k, c0[1] - 38.0 * k, 22.0 * k, INK);
                if st == Station::Furnace || st == Station::Fire { for i in 0..6 { let f = i as f32 / 6.0; self.rect(xb - 4.0 * k + f * 10.0 * k, c0[1] - 46.0 * k + f * 10.0 * k, 36.0 * k - f * 20.0 * k, 36.0 * k - f * 20.0 * k, [1.0, 0.45 + 0.3 * f, 0.1, 0.06 + 0.04 * f]); } }
                self.icon(icon, xb + 14.0 * k, c0[1] - 28.0 * k, 16.0 * k); }
            else { self.text("Recettes", xb, c0[1] - 38.0 * k, 22.0 * k, INK); }
            let left = if station == Some(Station::Mason) { 0 } else { unknown(s) }; if left > 0 { let t = format!("{left} à découvrir"); let z = 14.0 * k; self.text(&t, xb + bw - Ui::text_width(&t, z), c0[1] - 32.0 * k, z, DIM); }
            let list = book(s, cat_of(s.book.cat), &s.book.search); let pages = list.len().div_ceil(BOOK_COLS * BOOK_ROWS).max(1);
            for (hit, r) in &l { let on = hover == Some(*hit); match hit {
                Hit::BookCat(i) => { let sel = *i == s.book.cat; self.panel(*r, k, if sel { [0.28, 0.4, 0.22, 1.0] } else if on { [0.2, 0.24, 0.2, 1.0] } else { [0.0, 0.0, 0.0, 0.34] }); self.centered(if *i == 0 { "Tout" } else { BOOK_CATS[i - 1].1 }, *r, 14.0 * k, if sel { INK } else { DIM }); }
                Hit::Search => { self.panel(*r, k, if s.book.typing { [0.16, 0.2, 0.16, 1.0] } else { [0.0, 0.0, 0.0, 0.4] }); let (t, c) = if s.book.search.is_empty() && !s.book.typing { ("Rechercher...".to_string(), DIM) } else { (format!("{}{}", s.book.search, if s.book.typing && (s.elapsed * 2.0) as i64 % 2 == 0 { "|" } else { "" }), INK) }; self.text(&t, r[0] + 8.0 * k, r[1] + 5.0 * k, 15.0 * k, c); }
                Hit::Book(ri) => { let rc = &recipes()[*ri]; let ok = s.can_craft(rc, &st6); let sel = s.book.sel == Some(*ri); self.panel(*r, k, if sel { [0.28, 0.4, 0.22, 0.9] } else if on { [1.0, 1.0, 1.0, 0.16] } else { station.map_or(WELL, station_well) });
                    self.icon(rc.out, r[0] + r[2] * 0.5, r[1] + r[3] * 0.5, r[2] * 0.43); if rc.n > 1 { let t = rc.n.to_string(); let z = 15.0 * k; self.text(&t, r[0] + r[2] - Ui::text_width(&t, z) - 4.0 * k, r[1] + r[3] - z - 4.0 * k, z, [1.0; 4]); }
                    if s.fav.contains(rc.out) { self.rect(r[0] + 4.0 * k, r[1] + 4.0 * k, 7.0 * k, 7.0 * k, GOLD); }
                    if !ok { self.rect(r[0] + 2.0 * k, r[1] + 2.0 * k, r[2] - 4.0 * k, r[3] - 4.0 * k, [0.05, 0.06, 0.05, 0.6]); } }
                Hit::Page(d) => { if pages > 1 { self.panel(*r, k, if on { [0.2, 0.24, 0.2, 1.0] } else { [0.0, 0.0, 0.0, 0.34] }); self.centered(if *d < 0 { "<" } else { ">" }, *r, 17.0 * k, INK); } }
                _ => {}
            } }
            let pr = l.iter().find(|r| r.0 == Hit::Page(-1)).map(|r| r.1).unwrap();
            if pages > 1 { let t = format!("{} / {}", s.book.page.min(pages - 1) + 1, pages); self.centered(&t, [xb, pr[1], bw, pr[3]], 15.0 * k, DIM); }
            // Détail de la recette : ce qu'elle fait, ce qu'il faut, où, et les boutons.
            let mut y = pr[1] + 36.0 * k;
            if let Some(ri) = shown(s, w, h, mouse) { let rc = &recipes()[ri]; let ok = s.can_craft(rc, &st6);
                if let Some(d) = def(rc.out) { self.icon(rc.out, xb + 22.0 * k, y + 20.0 * k, 20.0 * k); let name = if rc.n > 1 { format!("{} (x{})", d.label, rc.n) } else { d.label.to_string() }; self.text(&name, xb + 50.0 * k, y + 4.0 * k, 18.0 * k, INK); y += 44.0 * k;
                    for line in wrap(d.desc, 14.0 * k, bw).into_iter().take(3) { self.text(&line, xb, y, 14.0 * k, DIM); y += 18.0 * k; } }
                y += 4.0 * k;
                for n in &rc.need { let have = s.count(n.id); let label = group_label(n.id).or(item(n.id).map(|i| i.label)).unwrap_or(n.id); let t = if n.keep { format!("{label} (outil, conservé)") } else { format!("{} {label}  ·  {have}", n.n) }; self.text(&t, xb, y, 14.5 * k, if have >= n.n { DIM } else { BAD }); y += 19.0 * k; }
                let here = Session::station_ok(&st6, rc.at); self.text(rc.at.label(), xb, y, 14.5 * k, if here || rc.at == Station::Hand { DIM } else { BAD });
                // Au-delà du fer : le métier qui sait le faire, et où le trouver.
                if let Some(a) = rc.artisan { if let Some(c) = alw_core::data::db().craftsmen.iter().find(|c| c.id == a) { y += 19.0 * k; let got = s.creative || s.taught.contains(a); let t = if got { format!("Technique apprise auprès d'un {}", c.name.to_lowercase()) } else { format!("Demande un {} : villages de {}", c.name.to_lowercase(), c.villages.iter().map(|v| v.replace('_', " ")).collect::<Vec<_>>().join(", ")) }; for line in wrap(&t, 14.0 * k, bw) { self.text(&line, xb, y, 14.0 * k, if got { DIM } else { BAD }); y += 18.0 * k; } } }
                let verb = station.map_or("Fabriquer", |st| station_look(st).2); let busy = s.job.is_some();
                for (hit, r) in l.iter().filter(|x| matches!(x.0, Hit::Craft(_))) { let on = hover == Some(*hit) && !busy; self.panel(*r, k, if ok && !busy { if on { [0.4, 0.58, 0.3, 1.0] } else { [0.28, 0.4, 0.22, 1.0] } } else { [0.12, 0.13, 0.12, 1.0] }); self.centered(if *hit == Hit::Craft(false) { verb } else { "Tout" }, *r, 16.0 * k, if ok && !busy { INK } else { DIM }); }
                // L'ouvrage en cours : ce qu'on fait, et la jauge qui avance au rythme du geste.
                if let Some(j) = s.job { let cr = l.iter().find(|r| r.0 == Hit::Craft(false)).map(|r| r.1).unwrap(); let (by, bh) = (cr[1] + cr[3] + 10.0 * k, 12.0 * k);
                    let what = format!("{} : {}", station_look(j.at).3, item(recipes()[j.r].out).map_or("", |i| i.label).to_lowercase()); self.text(&what, xb, by, 14.0 * k, DIM);
                    self.rect(xb, by + 20.0 * k, bw, bh, [0.0, 0.0, 0.0, 0.5]); let p = j.progress() as f32; let fill = station_look(j.at).4; self.rect(xb + 2.0 * k, by + 22.0 * k, (bw - 4.0 * k) * p, bh - 4.0 * k, fill);
                    if j.all && j.made > 0 { let t = format!("{} faits", j.made); let z = 13.0 * k; self.text(&t, xb + bw - Ui::text_width(&t, z), by, z, DIM); } }
            } else { self.text("Choisissez une recette.", xb, y, 14.5 * k, DIM); y += 20.0 * k; for t in wrap("Clic droit : favori. Les recettes apparaissent dès qu'on a eu en main l'un de leurs ingrédients.", 14.0 * k, bw) { self.text(&t, xb, y, 14.0 * k, DIM); y += 18.0 * k; } }
            if let Some(Hit::Book(ri)) = hover { let rc = &recipes()[ri]; tip = vec![(item(rc.out).map_or(rc.out, |i| i.label).to_string(), INK), (if s.can_craft(rc, &st6) { "Clic : choisir  ·  clic droit : favori" } else { "Il manque quelque chose : voir le détail" }.to_string(), DIM)]; }
            }
            // Les deux boutons de l'atelier de taille.
            for (hit, r) in &l { if let Hit::Mode(cut) = hit { let sel = *cut == s.cut_mode; let on = hover == Some(*hit); self.panel(*r, k, if sel { [0.5, 0.5, 0.46, 1.0] } else if on { [0.3, 0.3, 0.28, 1.0] } else { [0.0, 0.0, 0.0, 0.4] }); self.centered(if !*cut { "Recettes" } else { match s.at_station.map(|a| a.0) { Some(Station::Furnace) => "Fondre", Some(Station::Fire) => "Cuire", _ => "Tailler" } }, *r, 14.0 * k, if sel { [0.08, 0.08, 0.07, 1.0] } else { INK }); } }
        }
        for (hit, r) in &l {
            let on = hover == Some(*hit);
            match hit {
                Hit::Tab(i) => { let sel = *i == s.tab; self.panel(*r, k, if sel { [0.28, 0.4, 0.22, 1.0] } else if on { [0.2, 0.24, 0.2, 1.0] } else { [0.0, 0.0, 0.0, 0.34] }); self.centered(tabs()[*i].0, *r, 13.5 * k, if sel { INK } else { DIM }); }
                Hit::Slot(i) => { let st = s.slot(*i); self.slot_view(s, st, *r, k, on); if on { if let Some(st) = st { tip = Ui::item_lines(s, &st, k); } } }
                Hit::Scroll(d) => {
                    // Flèches et ascenseur du catalogue : la barre montre où l'on est dans l'onglet.
                    self.panel(*r, k, if on { [0.25, 0.32, 0.24, 1.0] } else { [0.0, 0.0, 0.0, 0.4] }); let (cx, cy) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5); let a = 6.0 * k * *d as f32;
                    self.quad([[cx - 6.0 * k, cy - a * 0.5], [cx + 6.0 * k, cy - a * 0.5], [cx, cy + a * 0.5], [cx, cy + a * 0.5]], [[0.0; 2]; 4], INK, LAYER_FLAT);
                    if *d < 0 { let total = cat_rows(s).max(1); let top = r[1] + r[3] + 6.0 * k; let len = 4.0 * 63.0 * k - 2.0 * r[3] - 22.0 * k; let row0 = s.cat_row.min(total.saturating_sub(CAT_ROWS));
                        self.rect(cx - 2.0 * k, top, 4.0 * k, len, [0.0, 0.0, 0.0, 0.45]); let th = len * (CAT_ROWS as f32 / total as f32).min(1.0); let ty = top + (len - th) * (row0 as f32 / (total - CAT_ROWS).max(1) as f32); self.rect(cx - 3.0 * k, ty, 6.0 * k, th, ACCENT); }
                }
                Hit::Catalog(id) => { self.panel(*r, k, if on { [1.0, 1.0, 1.0, 0.2] } else { WELL }); self.icon(id, r[0] + r[2] * 0.5, r[1] + r[2] * 0.5, r[2] * 0.43); if on { tip = vec![(item(id).map_or(*id, |i| i.label).to_string(), INK)]; } }
                _ => {}
            }
        }
        if let Some(c) = s.cursor { self.icon(c.item, mouse[0], mouse[1], 30.0 * k); if let Some(n) = c.n { self.text(&n.to_string(), mouse[0] + 12.0 * k, mouse[1] + 10.0 * k, 16.0 * k, [1.0; 4]); } }
        else { self.bubble(&tip, mouse, k); }
    }
    /// Le décor propre à chaque atelier, peint sur son panneau : planches clouées de l'établi, tôle rivetée et braises de l'enclume,
    /// briques et gueule ardente du four, nuit, pierres et flammes du feu de camp, dalle ciselée de l'atelier de taille.
    fn station_frame(&mut self, st: Station, r: [f32; 4], k: f32, t: f32) {
        let (x, y, w, h) = (r[0], r[1], r[2], r[3]); let head = 58.0 * k; let hash = |i: i32, j: i32| { let v = ((i * 7919 + j * 104729) as f32 * 0.618_034).fract().abs(); v };
        let frame = |ui: &mut Ui, light: C, dark: C, z: f32| { ui.rect(x, y, w, z, light); ui.rect(x, y, z, h, light); ui.rect(x, y + h - z, w, z, dark); ui.rect(x + w - z, y, z, h, dark); };
        match st {
            Station::Bench => { // des planches en travers, leurs joints, leurs clous ; un bandeau d'en-tête plus sombre au bord en dents de scie
                let ph = 44.0 * k; let n = (h / ph).ceil() as i32;
                for i in 0..n { let yy = y + i as f32 * ph; let hh = ph.min(y + h - yy); self.rect(x, yy, w, hh, if i % 2 == 0 { [0.42, 0.27, 0.13, 0.16] } else { [0.2, 0.12, 0.05, 0.14] }); self.rect(x, yy, w, 2.0 * k, [0.05, 0.03, 0.01, 0.5]);
                    let cut = x + w * (0.25 + 0.5 * hash(i, 3)); self.rect(cut, yy, 2.0 * k, hh, [0.05, 0.03, 0.01, 0.22]);
                    for nx in [x + 8.0 * k, x + w - 12.0 * k] { self.rect(nx, yy + hh * 0.5 - 2.0 * k, 4.0 * k, 4.0 * k, [0.75, 0.7, 0.6, 0.55]); } }
                self.rect(x, y, w, head, [0.1, 0.06, 0.03, 0.55]); let tw = 14.0 * k; for i in 0..(w / tw) as i32 { let tx = x + i as f32 * tw; self.quad([[tx, y + head], [tx + tw, y + head], [tx + tw * 0.5, y + head + 7.0 * k], [tx + tw * 0.5, y + head + 7.0 * k]], [[0.0; 2]; 4], [0.1, 0.06, 0.03, 0.55], LAYER_FLAT); }
                frame(self, [0.62, 0.42, 0.22, 0.9], [0.22, 0.13, 0.06, 0.9], 4.0 * k);
            }
            Station::Anvil => { // une tôle sombre brossée, des rivets tout autour, la lueur des braises qui monte du bas
                for i in 0..(h / (6.0 * k)) as i32 { if hash(i, 1) < 0.5 { self.rect(x, y + i as f32 * 6.0 * k, w, 1.0 * k, [1.0, 1.0, 1.0, 0.025]); } }
                for i in 0..12 { let f = i as f32 / 12.0; let a = 0.03 + 0.2 * f * (0.8 + 0.2 * (t * 2.3 + f * 4.0).sin()); self.rect(x, y + h - 70.0 * k * (1.0 - f), w, 70.0 * k / 12.0 + 1.0, [1.0, 0.36, 0.06, a]); }
                self.rect(x, y, w, head, [0.32, 0.34, 0.4, 0.45]); self.rect(x, y, w, head * 0.45, [1.0, 1.0, 1.0, 0.05]); for (px, py) in [(x, y), (x + w - 30.0 * k, y), (x, y + h - 30.0 * k), (x + w - 30.0 * k, y + h - 30.0 * k)] { self.rect(px, py, 30.0 * k, 30.0 * k, [0.36, 0.38, 0.44, 0.9]); self.rect(px + 2.0 * k, py + 2.0 * k, 26.0 * k, 26.0 * k, [0.22, 0.23, 0.27, 0.9]); } self.rect(x, y + head, w, 3.0 * k, [0.62, 0.64, 0.7, 0.8]); self.rect(x, y + head + 3.0 * k, w, 2.0 * k, [0.0, 0.0, 0.0, 0.6]);
                frame(self, [0.5, 0.52, 0.58, 0.95], [0.18, 0.19, 0.22, 0.95], 5.0 * k);
                let step = 56.0 * k; let rv = |ui: &mut Ui, cx: f32, cy: f32| { ui.rect(cx - 4.0 * k, cy - 4.0 * k, 8.0 * k, 8.0 * k, [0.1, 0.1, 0.12, 0.9]); ui.rect(cx - 3.0 * k, cy - 3.0 * k, 5.0 * k, 5.0 * k, [0.72, 0.74, 0.8, 0.95]); };
                let mut cx = x + 14.0 * k; while cx < x + w - 8.0 * k { rv(self, cx, y + 13.0 * k); rv(self, cx, y + h - 13.0 * k); cx += step; }
                let mut cy = y + 13.0 * k + step; while cy < y + h - 20.0 * k { rv(self, x + 13.0 * k, cy); rv(self, x + w - 13.0 * k, cy); cy += step; }
            }
            Station::Furnace => { // un mur de briques à joints croisés ; en haut, la gueule du four où dansent les flammes
                let (bh, bw) = (24.0 * k, 58.0 * k); let rows = (h / bh).ceil() as i32;
                for i in 0..rows { let yy = y + i as f32 * bh; self.rect(x, yy, w, 2.0 * k, [0.85, 0.78, 0.66, 0.2]); let off = if i % 2 == 0 { 0.0 } else { bw * 0.5 }; let mut bx = x + off; let mut j = 0;
                    while bx < x + w { self.rect(bx, yy, 2.0 * k, bh.min(y + h - yy), [0.85, 0.78, 0.66, 0.2]); if hash(i, j) < 0.3 { self.rect(bx + 2.0 * k, yy + 2.0 * k, (bw - 2.0 * k).min(x + w - bx - 2.0 * k), (bh - 2.0 * k).min(y + h - yy - 2.0 * k), [0.0, 0.0, 0.0, 0.12]); } bx += bw; j += 1; } }
                let (mx, mw, mh) = (x + 12.0 * k, 126.0 * k, 40.0 * k); let my = y - mh - 3.0 * k; /* la gueule dépasse au-dessus du panneau, comme une hotte */ self.rect(mx - 5.0 * k, my - 3.0 * k, mw + 10.0 * k, mh + 6.0 * k, [0.3, 0.14, 0.08, 1.0]); self.rect(mx, my, mw, mh, [0.03, 0.01, 0.0, 1.0]);
                for i in 0..9 { let f = i as f32 / 9.0; let fh = mh * (0.45 + 0.4 * (t * (5.0 + f * 3.0) + i as f32 * 1.7).sin().abs()); let fw = mw / 9.0; self.rect(mx + i as f32 * fw + 1.0, my + mh - fh, fw - 2.0, fh, [1.0, 0.42, 0.08, 0.9]); self.rect(mx + i as f32 * fw + fw * 0.25, my + mh - fh * 0.55, fw * 0.5, fh * 0.55, [1.0, 0.85, 0.3, 0.95]); }
                frame(self, [0.62, 0.3, 0.2, 0.95], [0.2, 0.08, 0.05, 0.95], 5.0 * k);
            }
            Station::Fire => { // la nuit autour ; en bas, le cercle de pierres, les flammes, des étincelles qui montent
                for i in 0..10 { let f = i as f32 / 10.0; self.rect(x, y + h * f, w, h / 10.0 + 1.0, [0.02, 0.03, 0.09, 0.3 * (1.0 - f)]); }
                let (cx, by) = (x + w * 0.5, y + h - 10.0 * k);
                for i in 0..14 { let f = i as f32 / 14.0; self.rect(cx - 150.0 * k * (1.0 - f * 0.6), by - 120.0 * k * f, 300.0 * k * (1.0 - f * 0.6), 120.0 * k / 14.0 + 1.0, [1.0, 0.45, 0.1, 0.05 * (1.0 - f)]); }
                for i in 0..7 { let f = (i as f32 - 3.0) / 3.0; let fh = (46.0 - 24.0 * f.abs()) * k * (0.7 + 0.3 * (t * (6.0 + i as f32) + i as f32 * 2.1).sin().abs()); let fx = cx + f * 34.0 * k; self.rect(fx - 6.0 * k, by - 12.0 * k - fh, 12.0 * k, fh, [1.0, 0.4, 0.08, 0.85]); self.rect(fx - 3.0 * k, by - 12.0 * k - fh * 0.6, 6.0 * k, fh * 0.6, [1.0, 0.86, 0.32, 0.9]); }
                for i in 0..7 { let f = (i as f32 - 3.0) / 3.0; let sw = (17.0 + 6.0 * hash(i, 5)) * k; let sh = (11.0 + 5.0 * hash(i, 4)) * k; let (sx, sy) = (cx + f * 78.0 * k - sw * 0.5, by - sh + 3.0 * k * (1.0 - f.abs())); let g = 0.34 + 0.12 * hash(i, 6); self.rect(sx, sy + 3.0 * k, sw, sh - 3.0 * k, [g, g * 0.97, g * 0.93, 1.0]); self.rect(sx + 3.0 * k, sy, sw - 6.0 * k, 4.0 * k, [g + 0.14, g + 0.12, g + 0.1, 1.0]); self.rect(sx, sy + sh - 3.0 * k, sw, 3.0 * k, [0.0, 0.0, 0.0, 0.35]); }
                for i in 0..10 { let ph = (t * (0.25 + 0.1 * hash(i, 7)) + hash(i, 8)).fract(); self.rect(cx + (hash(i, 9) - 0.5) * 120.0 * k + (t * 1.3 + i as f32).sin() * 8.0 * k, by - 40.0 * k - ph * h * 0.55, 3.0 * k, 3.0 * k, [1.0, 0.7, 0.25, 0.8 * (1.0 - ph)]); }
                frame(self, [0.4, 0.22, 0.12, 0.9], [0.08, 0.05, 0.05, 0.9], 4.0 * k);
            }
            Station::Mason => { // une dalle de pierre : le grain, des éclats, un biseau taillé tout autour, une frise de coups de ciseau sous l'en-tête
                for i in 0..160 { let (px, py) = (x + hash(i, 11) * w, y + hash(i, 12) * h); let z = (2.0 + 3.0 * hash(i, 13)) * k; self.rect(px, py, z, z * 0.6, if i % 3 == 0 { [1.0, 1.0, 1.0, 0.05] } else { [0.0, 0.0, 0.0, 0.1] }); }
                self.rect(x, y, w, head, [0.0, 0.0, 0.0, 0.28]); let n = (w / (16.0 * k)) as i32; for i in 0..n { let tx = x + 8.0 * k + i as f32 * 16.0 * k; self.quad([[tx, y + head + 2.0 * k], [tx + 8.0 * k, y + head + 2.0 * k], [tx + 12.0 * k, y + head + 9.0 * k], [tx + 4.0 * k, y + head + 9.0 * k]], [[0.0; 2]; 4], [0.0, 0.0, 0.0, 0.35], LAYER_FLAT); }
                frame(self, [0.78, 0.78, 0.74, 0.95], [0.26, 0.26, 0.25, 0.95], 6.0 * k); let z = 6.0 * k; self.rect(x + z, y + z, w - 2.0 * z, 2.0 * k, [0.0, 0.0, 0.0, 0.3]); self.rect(x + z, y + z, 2.0 * k, h - 2.0 * z, [0.0, 0.0, 0.0, 0.3]); self.rect(x + z, y + h - z - 2.0 * k, w - 2.0 * z, 2.0 * k, [1.0, 1.0, 1.0, 0.18]); self.rect(x + w - z - 2.0 * k, y + z, 2.0 * k, h - 2.0 * z, [1.0, 1.0, 1.0, 0.18]);
            }
            Station::Hand => {}
        }
    }
    /// Le four et le feu de camp : en haut la case du matériau, dessous la flamme puis la case du combustible ; à droite ce qui en sort,
    /// avec la flèche qui se remplit ; en bas, le choix quand un matériau peut donner plusieurs choses.
    fn cooker(&mut self, s: &Session, at: Station, l: &[(Hit, [f32; 4])], k: f32, hover: Option<Hit>, tip: &mut Vec<(String, C)>) {
        let m = 22.0 * k; let find = |h: Hit| l.iter().find(|r| r.0 == h).map(|r| r.1); let (Some(ms), Some(fs)) = (find(Hit::Slot(COOK0)), find(Hit::Slot(FUEL0))) else { return };
        let cell = 63.0 * k; let bw = BOOK_COLS as f32 * cell - 5.0 * k; let (xb, yb) = (ms[0] - 8.0 * k, ms[1] - 16.0 * k); let t = s.elapsed as f32; let fire = at == Station::Fire;
        let box_ = [xb - m, yb - m - 30.0 * k, bw + 2.0 * m, 646.0 * k + 2.0 * m + 30.0 * k]; self.panel(box_, k, station_tint(at)); self.station_frame(at, box_, k, t);
        let (name, icon, ..) = station_look(at); self.icon(icon, xb + 14.0 * k, yb - 28.0 * k, 16.0 * k); self.text(name, xb + 34.0 * k, yb - 38.0 * k, 22.0 * k, INK);
        let now = s.cook_now(); let block = s.cook_block(); let going = block.is_none(); let dur = alw_core::play::Job::time(at) as f32; let prog = if going { (s.cook_t as f32 / dur).clamp(0.0, 1.0) } else { 0.0 };
        // un fond sombre derrière les cases, pour qu'elles se lisent sur les briques comme sur la nuit
        self.rect(xb - 4.0 * k, ms[1] - 12.0 * k, bw + 8.0 * k, fs[1] + fs[3] - ms[1] + 44.0 * k, [0.0, 0.0, 0.0, 0.42]);
        for (r, label, hint) in [(ms, "Matériau", if fire { "viande, poisson, blé..." } else { "minerai, argile, sable..." }), (fs, "Combustible", if fire { "bois, charbon" } else { "charbon, charbon de bois" })] {
            self.rect(r[0] - 4.0 * k, r[1] - 4.0 * k, r[2] + 8.0 * k, r[3] + 8.0 * k, if fire { [0.45, 0.42, 0.4, 0.95] } else { [0.62, 0.3, 0.2, 0.95] }); self.rect(r[0] - 1.0 * k, r[1] - 1.0 * k, r[2] + 2.0 * k, r[3] + 2.0 * k, [0.05, 0.03, 0.03, 1.0]);
            self.text(label, r[0], r[1] + r[3] + 6.0 * k, 13.0 * k, DIM); if s.slot(if r == ms { COOK0 } else { FUEL0 }).is_none() { self.text(hint, r[0] + r[2] + 12.0 * k, r[1] + r[3] + 6.0 * k, 12.0 * k, [0.6, 0.6, 0.56, 0.7]); } }
        // la flamme entre les deux cases : vive quand ça cuit, braise sinon
        let (fx, fy) = (ms[0] + ms[2] * 0.5, fs[1] - 8.0 * k); let lit = if fire { block != Some("Le feu est éteint") } else { going };
        for i in 0..5 { let f = (i as f32 - 2.0) / 2.0; let fh = if lit { (22.0 - 9.0 * f.abs()) * k * (0.65 + 0.35 * (t * (7.0 + i as f32) + i as f32 * 1.9).sin().abs()) } else { 4.0 * k }; let x = fx + f * 16.0 * k; self.rect(x - 4.0 * k, fy - fh, 8.0 * k, fh, if lit { [1.0, 0.42, 0.08, 0.95] } else { [0.35, 0.12, 0.06, 0.9] }); if lit { self.rect(x - 2.0 * k, fy - fh * 0.55, 4.0 * k, fh * 0.55, [1.0, 0.86, 0.32, 0.95]); } }
        // la flèche qui se remplit, puis ce qui sort
        let big = ms[2]; let (ax, ay, aw, ah) = (ms[0] + big + 22.0 * k, ms[1] + big + 14.0 * k, 78.0 * k, 12.0 * k); self.rect(ax, ay, aw, ah, [0.0, 0.0, 0.0, 0.7]); self.rect(ax, ay, aw * prog, ah, [1.0, 0.6, 0.15, 1.0]);
        let tip_c = if prog > 0.97 { [1.0, 0.6, 0.15, 1.0] } else { [0.0, 0.0, 0.0, 0.7] }; self.quad([[ax + aw, ay - 9.0 * k], [ax + aw + 20.0 * k, ay + ah * 0.5], [ax + aw + 20.0 * k, ay + ah * 0.5], [ax + aw, ay + ah + 9.0 * k]], [[0.0; 2]; 4], tip_c, LAYER_FLAT);
        let out = [ax + aw + 34.0 * k, ay + ah * 0.5 - big * 0.5, big, big]; self.rect(out[0] - 4.0 * k, out[1] - 4.0 * k, big + 8.0 * k, big + 8.0 * k, [0.8, 0.66, 0.3, 0.95]); self.rect(out[0] - 1.0 * k, out[1] - 1.0 * k, big + 2.0 * k, big + 2.0 * k, [0.05, 0.03, 0.03, 1.0]);
        if let Some(c) = now { self.icon(c.out, out[0] + big * 0.5, out[1] + big * 0.5, big * 0.43); if c.n > 1 { let tx = c.n.to_string(); let z = 16.0 * k; self.text(&tx, out[0] + big - Ui::text_width(&tx, z) - 4.0 * k, out[1] + big - z - 4.0 * k, z, [1.0; 4]); }
            let lbl = item(c.out).map_or(c.out, |i| i.label); let z = 13.0 * k; self.text(lbl, (out[0] + big * 0.5 - Ui::text_width(lbl, z) * 0.5).min(xb + bw - Ui::text_width(lbl, z)), out[1] + big + 8.0 * k, z, INK); }
        // l'état, en une ligne
        let ys = fs[1] + fs[3] + 30.0 * k; let line = match block { Some(b) => b.to_string(), None => now.map_or(String::new(), |c| if c.fuel > 0 { format!("{} + {} charbon donne {}", c.need, c.fuel, c.n) } else { format!("{} donne {}  ·  dans le sac", c.need, c.n) }) };
        self.text(&line, xb, ys, 14.0 * k, if going { ACCENT } else { DIM }); self.rect(xb, ys + 24.0 * k, bw, 2.0 * k, [0.0, 0.0, 0.0, 0.4]);
        let variants = s.cook_in.map(|c| cook_variants(at, c.item)).unwrap_or_default(); if variants.len() > 1 { self.text("Ce matériau peut donner", xb, ys + 30.0 * k, 13.0 * k, DIM); }
        let have = s.cook_in.and_then(|c| c.n).unwrap_or(0);
        for (hit, r) in l { if let Hit::Cook(o) = hit { if variants.len() < 2 { continue; } let Some(v) = variants.iter().find(|v| v.out == *o) else { continue }; let sel = now.is_some_and(|c| c.out == v.out); let on = hover == Some(*hit);
            self.panel(*r, k, if sel { [0.85, 0.5, 0.12, 0.85] } else if on { [1.0, 1.0, 1.0, 0.22] } else { station_well(at) }); self.icon(o, r[0] + r[2] * 0.5, r[1] + r[3] * 0.5, r[2] * 0.43);
            if v.n > 1 { let tx = v.n.to_string(); let z = 15.0 * k; self.text(&tx, r[0] + r[2] - Ui::text_width(&tx, z) - 4.0 * k, r[1] + r[3] - z - 4.0 * k, z, [1.0; 4]); }
            if on { *tip = vec![(item(o).map_or(*o, |i| i.label).to_string(), INK), (if v.fuel > 0 { format!("{} matériau + {} combustible donne {}", v.need, v.fuel, v.n) } else { format!("{} matériau donne {}", v.need, v.n) }, if have >= v.need { ACCENT } else { BAD }), ("Clic : choisir".to_string(), DIM)]; } } }
    }
    /// L'atelier de taille : à gauche la case où l'on pose un bloc ; dessous, la grille de tout ce qu'on peut en tirer.
    fn cutter(&mut self, s: &Session, l: &[(Hit, [f32; 4])], w: f32, h: f32, k: f32, hover: Option<Hit>, tip: &mut Vec<(String, C)>) {
        let _ = w; let m = 22.0 * k; let Some(slot) = l.iter().find(|r| r.0 == Hit::Slot(CUT0)).map(|r| r.1) else { return }; let cell = 63.0 * k; let bw = BOOK_COLS as f32 * cell - 5.0 * k; let (xb, yb) = (slot[0], slot[1] - 8.0 * k);
        let box_ = [xb - m, yb - m - 30.0 * k, bw + 2.0 * m, 646.0 * k + 2.0 * m + 30.0 * k]; let _ = h; self.panel(box_, k, station_tint(Station::Mason)); self.station_frame(Station::Mason, box_, k, s.elapsed as f32);
        self.icon("mason_bench", xb + 14.0 * k, yb - 28.0 * k, 16.0 * k); self.text("Atelier de taille", xb + 34.0 * k, yb - 38.0 * k, 22.0 * k, INK);
        // le socle de la case : une dalle plus claire, comme un billot de pierre
        self.rect(slot[0] - 5.0 * k, slot[1] - 5.0 * k, slot[2] + 10.0 * k, slot[3] + 10.0 * k, [0.62, 0.62, 0.58, 0.9]); self.rect(slot[0] - 2.0 * k, slot[1] - 2.0 * k, slot[2] + 4.0 * k, slot[3] + 4.0 * k, [0.12, 0.12, 0.11, 1.0]);
        let tx = slot[0] + slot[2] + 16.0 * k; let variants = s.cut_in.map(|c| cut_variants(c.item)).unwrap_or_default();
        match s.cut_in {
            None => { self.text("Posez un bloc ici", tx, slot[1] + 6.0 * k, 18.0 * k, INK); for (i, t) in ["Pierre, bois, brique, tuile...", "Maj + clic sur un bloc du sac,", "ou glissez-le dans la case."].iter().enumerate() { self.text(t, tx, slot[1] + 32.0 * k + i as f32 * 18.0 * k, 14.0 * k, DIM); } }
            Some(c) => { self.text(item(c.item).map_or(c.item, |i| i.label), tx, slot[1] + 6.0 * k, 18.0 * k, INK); let t = match variants.len() { 0 => "Rien à en tirer".to_string(), 1 => "1 taille possible".to_string(), n => format!("{n} tailles possibles") }; self.text(&t, tx, slot[1] + 32.0 * k, 14.0 * k, DIM); self.text("Clic : une taille  ·  Maj : tout le tas", tx, slot[1] + 50.0 * k, 13.0 * k, DIM); }
        }
        let have = s.cut_in.and_then(|c| c.n).unwrap_or(0); let yt = slot[1] + slot[3] + 18.0 * k; self.rect(xb, yt, bw, 2.0 * k, [0.0, 0.0, 0.0, 0.4]); self.rect(xb, yt + 2.0 * k, bw, 1.0 * k, [1.0, 1.0, 1.0, 0.15]);
        if s.cut_in.is_some() { self.text("Ses formes et ses déclinaisons", xb, yt + 6.0 * k, 14.0 * k, DIM); }
        for (hit, r) in l { if let Hit::Cut(out) = hit { let Some(v) = variants.iter().find(|v| v.out == *out) else { continue }; let ok = have >= v.need; let on = hover == Some(*hit);
            self.panel(*r, k, if on && ok { [1.0, 1.0, 1.0, 0.22] } else { station_well(Station::Mason) }); self.icon(out, r[0] + r[2] * 0.5, r[1] + r[3] * 0.5, r[2] * 0.43);
            if v.n > 1 { let t = v.n.to_string(); let z = 15.0 * k; self.text(&t, r[0] + r[2] - Ui::text_width(&t, z) - 4.0 * k, r[1] + r[3] - z - 4.0 * k, z, [1.0; 4]); }
            if !ok { self.rect(r[0] + 2.0 * k, r[1] + 2.0 * k, r[2] - 4.0 * k, r[3] - 4.0 * k, [0.05, 0.05, 0.05, 0.6]); }
            if on { *tip = vec![(item(out).map_or(*out, |i| i.label).to_string(), INK), (format!("{} bloc{} donne {}", v.need, if v.need > 1 { "s" } else { "" }, v.n), if ok { ACCENT } else { BAD }), ((if ok { "Clic : tailler  ·  Maj + clic : tout le tas" } else { "Il n'y en a pas assez dans la case" }).to_string(), DIM)]; } } }
    }
    fn menu(&mut self, m: &Menu, w: f32, h: f32, mouse: [f32; 2]) {
        self.rect(0.0, 0.0, w, h, [0.02, 0.03, 0.03, 0.6]);
        let (p, k) = menu_panel(w, h); let (x0, z) = (p[0] + 34.0 * k, 18.0 * k); self.panel(p, k, PANEL); let hover = menu_at(w, h, m, mouse);
        self.text(if m.credits { "Crédits" } else if m.controls { "Commandes" } else { "A Living World" }, x0, p[1] + 10.0 * k, 28.0 * k, INK);
        if m.controls { let t = if m.listen.is_some() { "Appuyez sur une touche · Échap : annuler · Retour arrière : effacer" } else { "Cliquez une case puis appuyez sur la touche voulue" }; self.text(t, x0, p[1] + 58.0 * k, 14.0 * k, if m.listen.is_some() { GOLD } else { DIM }); }
        if m.credits { let mut y = p[1] + 66.0 * k; for l in CREDITS { if let Some(t) = l.strip_prefix("# ") { y += 8.0 * k; self.text(t, x0, y, 15.0 * k, ACCENT); } else { self.text(l, x0, y, 13.0 * k, INK); } y += 21.0 * k; } let _ = z; }
        for (a, r) in menu_layout(w, h, m) {
            let on = hover == Some(a); let plain: C = if on { [0.25, 0.3, 0.24, 1.0] } else { [0.0, 0.0, 0.0, 0.34] }; let sel: C = [0.28, 0.4, 0.22, 1.0];
            let label = |t: &str, u: &mut Ui| u.text(t, x0, r[1] - 24.0 * k, 16.0 * k, DIM);
            match a {
                M::Resume | M::Credits | M::Back | M::Quit | M::NewWorld | M::Controls | M::ResetKeys => { self.panel(r, k, plain); self.centered(match a { M::Resume => "Reprendre", M::Credits => "Crédits", M::Back => "Retour", M::NewWorld => "Mondes", M::Controls => "Commandes", M::ResetKeys => "Touches par défaut", _ => "Quitter" }, r, 16.0 * k, INK); }
                M::Tips => { self.panel(r, k, if m.tips { sel } else { plain }); self.centered(if m.tips { "Conseils : oui" } else { "Conseils : non" }, r, 14.5 * k, INK); }
                M::Bind(i, sl) => {
                    if sl == 0 { self.text(ACTIONS[i], x0, r[1] + 3.0 * k, 16.0 * k, INK); }
                    let wait = m.listen == Some((i, sl)); let name = &m.binds[i][sl];
                    self.panel(r, k, if wait { [0.55, 0.42, 0.15, 1.0] } else if on { [0.25, 0.3, 0.24, 1.0] } else { [0.0, 0.0, 0.0, 0.34] });
                    self.centered(if wait { "..." } else if name.is_empty() { "-" } else { name }, r, 14.5 * k, if name.is_empty() && !wait { DIM } else { INK });
                }
                M::Weather(i) => { if i == 0 { label("Météo", self); } self.panel(r, k, if m.weather == i { sel } else { plain }); self.centered(WEATHERS[i], r, 15.0 * k, INK); }
                M::Mood(i) => { if i == 0 { label("Ambiance musicale", self); } self.panel(r, k, if m.mood == i { sel } else { plain }); self.centered(MOODS[i], r, 14.0 * k, INK); }
                M::Quality(i) => { if i == 0 { label("Qualité graphique (au prochain lancement)", self); } self.panel(r, k, if m.quality == i { sel } else { plain }); self.centered(QUALITIES[i], r, 15.0 * k, INK); }
                M::Profile(i) => { if i == 0 { label("Survie (pour ce monde)", self); } self.panel(r, k, if m.profile == i { sel } else { plain }); self.centered(PROFILES[i].name, r, 15.0 * k, INK); }
                M::Hud(i) => { if i == 0 { label("Indicateurs de survie (Alt : tout afficher)", self); } self.panel(r, k, if m.hud == i { sel } else { plain }); self.centered(needs::MODES[i], r, 15.0 * k, INK); }
                M::Reduce => { self.panel(r, k, if m.reduce { sel } else { plain }); self.centered(if m.reduce { "Animations réduites : oui" } else { "Animations réduites : non" }, r, 14.5 * k, INK); }
                M::AutoStep => { self.panel(r, k, if m.autostep { sel } else { plain }); self.centered(if m.autostep { "Saut automatique : oui" } else { "Saut automatique : non" }, r, 14.5 * k, INK); }
                M::Marker => { self.panel(r, k, if m.marker { sel } else { plain }); self.centered(if m.marker { "Marqueur de dépouille : oui" } else { "Marqueur de dépouille : non" }, r, 14.5 * k, INK); }
                M::Vol(i) => { self.text(VOLS[i], x0, r[1], 16.0 * k, DIM); let t = 6.0 * k; let y = r[1] + (r[3] - t) * 0.5; self.rect(r[0], y, r[2], t, [0.0, 0.0, 0.0, 0.5]); self.rect(r[0], y, r[2] * m.vol[i], t, ACCENT); let hx = r[0] + r[2] * m.vol[i]; self.panel([hx - 7.0 * k, r[1] + 1.0 * k, 14.0 * k, r[3] - 2.0 * k], k, INK); }
            }
        }
    }
    /// L'écran titre, sur le monde qui tourne lentement derrière.
    fn title(&mut self, t: &Title, w: f32, h: f32, mouse: [f32; 2], menu_open: bool) {
        let k = scale(h); let hover = if menu_open { None } else { title_at(t, w, h, mouse) };
        let btn = |u: &mut Ui, r: [f32; 4], on: bool, main: bool| u.panel(r, k, if on { [0.3, 0.42, 0.24, 0.98] } else if main { [0.2, 0.3, 0.17, 0.92] } else { [0.05, 0.07, 0.06, 0.78] });
        match t.page {
            TPage::Main => {
                // Un voile sombre à gauche, qui s'efface vers le monde.
                for i in 0..24 { self.rect(0.0, 0.0, w * 0.75 * (1.0 - i as f32 / 24.0), h, [0.02, 0.03, 0.02, 0.055]); }
                // Le logo du jeu, au-dessus des boutons, et la devise dessous.
                let z = (h * 0.34).min(400.0 * k); let (lx, ly) = (90.0 * k + (400.0 * k - z) * 0.5, h * 0.03);
                self.quad([[lx, ly], [lx + z, ly], [lx + z, ly + z], [lx, ly + z]], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], [1.0; 4], LAYER_LOGO);
                let tag = "Survivre, bâtir, explorer un monde qui vit"; let tz = 17.0 * k; self.text(tag, 90.0 * k + (400.0 * k - Ui::text_width(tag, tz)) * 0.5, ly + z + 6.0 * k, tz, [0.92, 0.88, 0.74, 0.95]);
                for (a, r) in title_layout(t, w, h) {
                    let on = hover == Some(a); btn(self, r, on, a == T::Continue);
                    match a {
                        T::Continue => { self.text("Continuer", r[0] + 20.0 * k, r[1] + 9.0 * k, 22.0 * k, INK); self.text(&t.current, r[0] + 20.0 * k, r[1] + 39.0 * k, 15.0 * k, [0.85, 0.9, 0.78, 0.9]); }
                        _ => { let l = match a { T::New => "Nouveau monde", T::Worlds => "Mondes", T::Settings => "Réglages", _ => "Quitter" }; self.text(l, r[0] + 20.0 * k, r[1] + (r[3] - 20.0 * k * 1.35) * 0.5, 20.0 * k, INK); }
                    }
                }
                let v = &format!("Version {} · V1 en préparation", env!("CARGO_PKG_VERSION")); self.text(v, w - Ui::text_width(v, 14.0 * k) - 18.0 * k, h - 30.0 * k, 14.0 * k, [0.85, 0.88, 0.8, 0.7]);
            }
            TPage::Worlds => {
                self.rect(0.0, 0.0, w, h, [0.02, 0.03, 0.03, 0.55]); let pw = (820.0 * k).min(w - 40.0); let x = (w - pw) * 0.5; let y = h * 0.16; let rh = 60.0 * k;
                self.panel([x, y, pw, 80.0 * k + ROWS as f32 * (rh + 6.0 * k) + 80.0 * k], k, PANEL); self.text("Mondes", x + 20.0 * k, y + 18.0 * k, 28.0 * k, INK);
                let n = format!("{} monde{}", t.worlds.len(), if t.worlds.len() > 1 { "s" } else { "" }); self.text(&n, x + pw - Ui::text_width(&n, 15.0 * k) - 20.0 * k, y + 30.0 * k, 15.0 * k, DIM);
                if t.worlds.is_empty() { self.text("Aucun monde pour l'instant : créez-en un.", x + 20.0 * k, y + 90.0 * k, 17.0 * k, DIM); }
                for (a, r) in title_layout(t, w, h) {
                    let on = hover == Some(a);
                    match a {
                        T::Row(i) => {
                            let wi = &t.worlds[i]; let sel = t.sel == i; self.panel(r, k, if sel { [0.24, 0.34, 0.2, 1.0] } else if on { [0.16, 0.2, 0.15, 1.0] } else { WELL });
                            let cur = if wi.name == t.current { "  (en cours)" } else { "" }; self.text(&format!("{}{cur}", wi.name), r[0] + 14.0 * k, r[1] + 8.0 * k, 19.0 * k, INK);
                            let days = (wi.hours / 24.0).floor(); let d = format!("{} · {} jour{} de jeu · graine {} · {}", PROFILES[wi.profile.min(PROFILES.len() - 1)].name, days, if days > 1.0 { "s" } else { "" }, wi.seed, wi.age);
                            self.text(&d, r[0] + 14.0 * k, r[1] + 34.0 * k, 14.0 * k, DIM);
                        }
                        T::Delete => { let warn = t.confirm; self.panel(r, k, if warn { [0.5, 0.2, 0.14, 1.0] } else if on { [0.3, 0.16, 0.12, 1.0] } else { [0.0, 0.0, 0.0, 0.34] }); self.centered(if warn { "Confirmer la suppression" } else { "Supprimer" }, r, 17.0 * k, INK); }
                        _ => { btn(self, r, on, a == T::Play); self.centered(if a == T::Play { "Jouer" } else { "Retour" }, r, 18.0 * k, INK); }
                    }
                }
                if t.worlds.len() > ROWS { let h2 = "Molette : faire défiler"; self.text(h2, x + 20.0 * k, y + 56.0 * k, 13.0 * k, DIM); }
            }
            TPage::New => {
                self.rect(0.0, 0.0, w, h, [0.02, 0.03, 0.03, 0.55]); let pw = (820.0 * k).min(w - 40.0); let x = (w - pw) * 0.5; let y = h * 0.16;
                self.panel([x, y, pw, 480.0 * k], k, PANEL); self.text("Nouveau monde", x + 20.0 * k, y + 18.0 * k, 28.0 * k, INK);
                for (a, r) in title_layout(t, w, h) {
                    let on = hover == Some(a);
                    match a {
                        T::Field(f) => {
                            self.text(if f == 0 { "Nom du monde" } else { "Graine (facultative : un nombre ou un mot)" }, r[0], r[1] - 26.0 * k, 16.0 * k, DIM);
                            let act = t.field == f; self.panel(r, k, if act { [0.12, 0.16, 0.12, 1.0] } else { WELL }); let v = if f == 0 { &t.name } else { &t.seed };
                            let shown = if v.is_empty() && !act { if f == 0 { "Mon monde".to_string() } else { "au hasard".to_string() } } else { format!("{v}{}", if act { "_" } else { "" }) };
                            self.text(&shown, r[0] + 14.0 * k, r[1] + 11.0 * k, 18.0 * k, if v.is_empty() && !act { DIM } else { INK });
                        }
                        T::Flat => {
                            self.text("Type de monde", r[0], r[1] - 26.0 * k, 16.0 * k, DIM);
                            self.panel(r, k, if t.flat { [0.24, 0.36, 0.2, 1.0] } else if on { [0.16, 0.2, 0.15, 1.0] } else { WELL });
                            self.centered(if t.flat { "Monde plat (construction)" } else { "Monde naturel" }, r, 17.0 * k, INK);
                        }
                        T::Profile(i) => {
                            if i == 0 { self.text("Survie", r[0], r[1] - 26.0 * k, 16.0 * k, DIM); }
                            let sel = t.profile == i; self.panel(r, k, if sel { [0.24, 0.36, 0.2, 1.0] } else if on { [0.16, 0.2, 0.15, 1.0] } else { WELL });
                            self.text(PROFILES[i].name, r[0] + 12.0 * k, r[1] + 10.0 * k, 18.0 * k, INK);
                            for (j, l) in wrap(&profile_line(i), 13.5 * k, r[2] - 24.0 * k).iter().take(3).enumerate() { self.text(l, r[0] + 12.0 * k, r[1] + 38.0 * k + j as f32 * 18.0 * k, 13.5 * k, DIM); }
                        }
                        _ => { btn(self, r, on, a == T::Create); self.centered(if a == T::Create { "Créer et jouer" } else { "Retour" }, r, 18.0 * k, INK); }
                    }
                }
                self.text("Tab : champ suivant · Entrée : créer", x + 20.0 * k, y + 456.0 * k, 13.0 * k, DIM);
            }
        }
    }
    /// Les tâches en cours, à droite sous la boussole : ce qu'on fait pour qui, et où on en est (doré : c'est fait).
    fn quests(&mut self, s: &Session, w: f32, k: f32) {
        let l = s.quest_lines(); if l.is_empty() { return; } let z = 14.0 * k; let pw = l.iter().fold(230.0 * k, |a, (t, p, _)| a.max(Ui::text_width(t, z)).max(Ui::text_width(p, z))) + 28.0 * k;
        let r = [w - pw - 16.0 * k, 232.0 * k, pw, 30.0 * k + l.len() as f32 * 40.0 * k]; self.panel(r, k, [0.06, 0.08, 0.06, 0.78]); self.rect(r[0] + r[2] - 3.0 * k, r[1], 3.0 * k, r[3], GOLD);
        let main = s.camp_line().is_some(); // la quête principale, en tête, en or
        self.text(if main { "Quête (L : le journal) et tâches" } else { "Tâches" }, r[0] + 14.0 * k, r[1] + 8.0 * k, 13.5 * k, GOLD);
        for (i, (t, p, done)) in l.iter().enumerate() { let y = r[1] + 28.0 * k + i as f32 * 40.0 * k; self.text(t, r[0] + 14.0 * k, y, z, if main && i == 0 { GOLD } else { INK }); self.text(&if *done { format!("{p} · c'est fait : allez rendre la tâche") } else { p.clone() }, r[0] + 14.0 * k, y + 17.0 * k, 13.0 * k, if *done { GOLD } else { DIM }); }
    }
    /// Le conseil de départ en cours, en haut à gauche.
    fn hint(&mut self, s: &Session, k: f32) {
        let Some((n, total, t)) = s.hint() else { return }; let z = 16.0 * k; let lines = wrap(&t, z, 400.0 * k); let bw = lines.iter().fold(0.0f32, |a, l| a.max(Ui::text_width(l, z))).max(160.0 * k) + 28.0 * k;
        let r = [16.0 * k, 16.0 * k, bw, 42.0 * k + lines.len() as f32 * 22.0 * k]; self.panel(r, k, [0.06, 0.08, 0.06, 0.78]); self.rect(r[0], r[1], 3.0 * k, r[3], ACCENT);
        self.text(&format!("Premiers pas · {n}/{total}"), r[0] + 14.0 * k, r[1] + 9.0 * k, 13.5 * k, ACCENT);
        for (i, l) in lines.iter().enumerate() { self.text(l, r[0] + 14.0 * k, r[1] + 32.0 * k + i as f32 * 22.0 * k, z, INK); }
    }
    fn death(&mut self, s: &Session, d: &alw_core::survival::Death, w: f32, h: f32, k: f32, mouse: [f32; 2]) {
        self.rect(0.0, 0.0, w, h, [0.16, 0.02, 0.02, 0.72]);
        let line = |u: &mut Ui, t: &str, y: f32, z: f32, c: C| u.text(t, (w - Ui::text_width(t, z)) * 0.5, y, z, c);
        line(self, "Vous êtes mort", h * 0.33, 46.0 * k, INK);
        if !d.cause.is_empty() { line(self, &format!("Cause : {}", d.cause), h * 0.33 + 66.0 * k, 20.0 * k, [0.95, 0.75, 0.7, 1.0]); }
        if !s.stashes.is_empty() { line(self, &format!("Vos affaires sont restées dans un sac, là où vous êtes tombé. Il y restera {:.0} jours.", PROFILES[s.profile].stash_days), h * 0.33 + 98.0 * k, 17.0 * k, DIM); }
        let r = death_button(w, h); let on = inside(mouse, r); self.panel(r, k, if on { [0.5, 0.2, 0.14, 1.0] } else { [0.3, 0.1, 0.08, 1.0] }); self.centered(if s.bed.is_some() { "Réapparaître au lit" } else { "Réapparaître" }, r, 19.0 * k, INK);
        line(self, "ou Entrée", r[1] + r[3] + 12.0 * k, 15.0 * k, DIM);
    }
    /// Une icône d'objet, teintée (pour la faire apparaître en fondu).
    fn icon_c(&mut self, id: &str, cx: f32, cy: f32, r: f32, c: C) {
        let Some(i) = order().iter().position(|o| *o == id) else { return }; let n = ICON_COLS as usize; let cc = 1.0 / n as f32; let (u, v) = ((i % n) as f32 * cc, (i / n) as f32 * cc);
        self.quad([[cx - r, cy - r], [cx + r, cy - r], [cx + r, cy + r], [cx - r, cy + r]], [[u, v], [u + cc, v], [u + cc, v + cc], [u, v + cc]], c, LAYER_ICON);
    }
    /// Un anneau (de `r0` à `r1`), en `n` segments.
    fn ring(&mut self, cx: f32, cy: f32, r0: f32, r1: f32, c: C, n: usize) {
        let tau = std::f32::consts::TAU; for i in 0..n { let (a, b) = (i as f32 / n as f32 * tau, (i + 1) as f32 / n as f32 * tau); let p = |r: f32, t: f32| [cx + r * t.cos(), cy + r * t.sin()]; self.quad([p(r0, a), p(r1, a), p(r1, b), p(r0, b)], [[0.0; 2]; 4], c, LAYER_FLAT); }
    }
    /// Une conversation ou une cinématique de la campagne : bandes de cinéma qui glissent, le fondu au noir, le voile bleuté du
    /// souvenir et ses poussières de lumière, l'éclair du présage, le titre ; la réplique qui s'écrit sous le nom de qui parle
    /// (sur le noir, la narration au milieu de l'écran) ; les réponses, au clavier (1 à 4, flèches, Entrée) ou à la souris.
    fn camp_scene(&mut self, v: &alw_core::campagne::View, w: f32, h: f32, reduce: bool, mouse: [f32; 2]) {
        let k = scale(h); let age = v.age; let f = (age / 0.6).min(1.0); let e = 1.0 - (1.0 - f).powi(3); let tau = std::f32::consts::TAU;
        // le souvenir : un voile froid, des poussières qui montent
        if v.tint > 0.0 { self.rect(0.0, 0.0, w, h, [0.5, 0.7, 1.0, 0.14 * v.tint]);
            for i in 0..36 { let t = (age * 0.08 + i as f32 * 0.071).fract(); let x = w * ((i * 53 % 37) as f32 / 37.0) + if reduce { 0.0 } else { 18.0 * k * (age * 0.7 + i as f32).sin() }; let y = h * (1.0 - t); let a = (t * (1.0 - t) * 4.0) * 0.55 * v.tint; let r = (1.5 + (i % 3) as f32) * k; self.rect(x - r, y - r, 2.0 * r, 2.0 * r, [0.85, 0.92, 1.0, a]); }
            let edge = 140.0 * k; for i in 0..8 { let a = 0.05 * v.tint * (8 - i) as f32 / 8.0; let d = i as f32 * edge / 8.0; self.rect(0.0, 0.0, w, edge / 8.0 + d * 0.0, [0.1, 0.15, 0.3, a]); self.rect(0.0, d, edge / 8.0, h - 2.0 * d, [0.1, 0.15, 0.3, a]); self.rect(w - d - edge / 8.0, d, edge / 8.0, h - 2.0 * d, [0.1, 0.15, 0.3, a]); } }
        // l'éclair : une traînée de lumière qui traverse le haut du ciel, puis l'éclat
        if let Some(t) = v.streak { let p = (t / 2.6).clamp(0.0, 1.0); let (x0, y0, x1, y1) = (w * 0.04, h * 0.1, w * 0.86, h * 0.36);
            if p < 1.0 { for j in 0..28 { let q = (p - j as f32 * 0.012).max(0.0); let (x, y) = (x0 + (x1 - x0) * q, y0 + (y1 - y0) * q * q.sqrt()); let r = (7.0 - j as f32 * 0.22).max(1.0) * k; let a = (1.0 - j as f32 / 28.0) * 0.9; self.rect(x - r, y - r * 0.6, 2.0 * r, 1.2 * r, [1.0, 0.92, 0.75, a]); }
                let (x, y) = (x0 + (x1 - x0) * p, y0 + (y1 - y0) * p * p.sqrt()); for (j, a) in [(0, 0.35), (1, 0.18), (2, 0.08)] { let rr = (16.0 + j as f32 * 14.0) * k; self.ring(x, y, 0.0, rr, [1.0, 0.85, 0.6, a], 24); } }
            let flash = ((t - 2.6) / 0.9).clamp(0.0, 1.0); if t >= 2.6 && flash < 1.0 { self.rect(0.0, 0.0, w, h, [1.0, 0.95, 0.85, 0.55 * (1.0 - flash)]); } }
        if v.black > 0.0 { self.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, v.black.min(1.0)]); }
        // les bandes de cinéma (plus fines pour une conversation), le titre de la scène dans la bande du haut
        let bar = (if v.talk { 58.0 } else { 78.0 }) * k * e; self.rect(0.0, 0.0, w, bar, [0.0, 0.0, 0.0, 0.97]); self.rect(0.0, h - bar, w, bar, [0.0, 0.0, 0.0, 0.97]);
        let ta = ((age - 0.3) / 0.6).clamp(0.0, 1.0); self.centered(&v.title, [0.0, 0.0, w, bar], (if v.talk { 17.0 } else { 21.0 }) * k, [GOLD[0], GOLD[1], GOLD[2], ta]);
        // le titre du jeu
        if let Some(t) = v.title_card { let (a1, a2) = (((t - 0.3) / 1.2).clamp(0.0, 1.0), ((t - 1.3) / 1.2).clamp(0.0, 1.0)); let y = h * 0.36;
            self.rect(0.0, y - 40.0 * k, w, 170.0 * k, [0.0, 0.0, 0.0, 0.35 * a1]); self.centered("A LIVING WORLD", [0.0, y, w, 70.0 * k], 58.0 * k, [GOLD[0], GOLD[1], GOLD[2], a1]);
            let lw = 380.0 * k * a2; self.rect((w - lw) * 0.5, y + 76.0 * k, lw, 2.0 * k, [GOLD[0], GOLD[1], GOLD[2], 0.8 * a2]); self.centered("L'Héritage des Oubliés", [0.0, y + 86.0 * k, w, 44.0 * k], 30.0 * k, [INK[0], INK[1], INK[2], a2]); }
        if v.text.is_empty() { return; }
        let z = 19.0 * k; let typed = |u: &mut Ui, text: &str, x: f32, y: f32, width: f32, center: bool, c: C| { let mut left = v.shown; for (i, l) in wrap(text, z, width).iter().enumerate() { if left == 0 { break; } let n = l.chars().count(); let part: String = l.chars().take(left).collect(); left = left.saturating_sub(n + 1);
            let xx = if center { x + (width - Ui::text_width(l, z)) * 0.5 } else { x }; u.text(&part, xx, y + i as f32 * 26.0 * k, z, c); } };
        // Sur le noir, la voix au milieu de l'écran.
        if v.black >= 0.95 && !v.talk { let bw = (900.0 * k).min(w - 80.0 * k); let x = (w - bw) * 0.5; self.centered(&v.who, [0.0, h * 0.4 - 40.0 * k, w, 22.0 * k], 15.0 * k, [0.7, 0.66, 0.58, 0.8]); typed(self, &v.text, x, h * 0.4, bw, true, INK);
            let tip = "Espace : continuer · Échap : passer"; let tz = 14.0 * k; self.text(tip, w - Ui::text_width(tip, tz) - 24.0 * k, h - 34.0 * k, tz, [0.6, 0.6, 0.6, 0.6]); return; }
        let (bw, bh) = ((1000.0 * k).min(w - 60.0 * k), 150.0 * k); let (x, y) = ((w - bw) * 0.5, h - bar - bh - 22.0 * k + (1.0 - e) * 30.0 * k);
        self.panel([x, y, bw, bh], k, [0.05, 0.045, 0.06, 0.88 * e]); self.rect(x, y, bw, 3.0 * k, [GOLD[0], GOLD[1], GOLD[2], e]);
        let who_c = if v.who == "Vaelkar" { [0.78, 0.6, 1.0, e] } else { [GOLD[0], GOLD[1], GOLD[2], e] }; self.text(&v.who, x + 28.0 * k, y + 14.0 * k, 20.0 * k, who_c);
        let mood = match v.mood { alw_core::recit::Mood::Grave => "grave", alw_core::recit::Mood::Inquiet => "inquiet", alw_core::recit::Mood::Sourire => "un sourire", _ => "" };
        if !mood.is_empty() && v.talk { let mz = 13.0 * k; self.text(mood, x + 36.0 * k + Ui::text_width(&v.who, 20.0 * k), y + 20.0 * k, mz, [0.7, 0.66, 0.58, 0.7 * e]); }
        typed(self, &v.text, x + 28.0 * k, y + 48.0 * k, bw - 56.0 * k, false, [INK[0], INK[1], INK[2], e]);
        for i in 0..v.n { let c = if i <= v.i { GOLD } else { [1.0, 1.0, 1.0, 0.25] }; self.rect(x + 28.0 * k + i as f32 * 14.0 * k, y + bh - 18.0 * k, 8.0 * k, 4.0 * k, [c[0], c[1], c[2], c[3] * e]); }
        // Les réponses, au-dessus de la réplique.
        let rects = camp_choice_rects(v.choices.len(), w, h); let hover = rects.iter().position(|r| inside(mouse, *r));
        for (i, (c, r)) in v.choices.iter().zip(&rects).enumerate() { let on = hover.map_or(i == v.sel, |hv| hv == i); let a = ((age * 3.0) - i as f32 * 0.3).clamp(0.0, 1.0).max(if reduce { 1.0 } else { 0.0 });
            self.panel(*r, k, if on { [0.32, 0.24, 0.1, 0.95 * a] } else { [0.06, 0.055, 0.07, 0.88 * a] }); if on { self.rect(r[0], r[1], 3.0 * k, r[3], [GOLD[0], GOLD[1], GOLD[2], a]); }
            self.text(&format!("{}", i + 1), r[0] + 16.0 * k, r[1] + (r[3] - 17.0 * k * 1.35) * 0.5, 17.0 * k, [GOLD[0], GOLD[1], GOLD[2], a]); self.text(c, r[0] + 44.0 * k, r[1] + (r[3] - 17.0 * k * 1.35) * 0.5, 17.0 * k, [INK[0], INK[1], INK[2], a]); }
        let tip = if !v.choices.is_empty() { "1 à 4, clic ou flèches et Entrée : répondre · Échap : partir" } else if v.complete { if v.talk { "Espace ou clic : continuer · Échap : partir" } else { "Espace : continuer · Échap : passer" } } else { "Espace : tout afficher" };
        let a = if reduce || !v.complete { 0.7 } else { 0.55 + 0.45 * (age * 4.0).sin().abs() }; let tz = 14.0 * k; self.text(tip, x + bw - Ui::text_width(tip, tz) - 24.0 * k, y + bh - 24.0 * k, tz, [0.85, 0.83, 0.76, a * e]);
        let _ = tau;
    }
    /// Le journal de la campagne (touche L) : un livre ouvert qui monte en fondu ; deux onglets, les quêtes (la liste à gauche,
    /// celle en cours à droite : son résumé, ses objectifs faits et celui qui reste) et le codex (ce qu'on a appris du passé).
    fn camp_journal(&mut self, s: &Session, w: f32, h: f32, reduce: bool) {
        use alw_core::recit::St;
        let k = scale(h); let t = (s.elapsed - s.camp.book_at) as f32; let f = if reduce { 1.0 } else { (t / 0.4).clamp(0.0, 1.0) }; let e = 1.0 - (1.0 - f).powi(3);
        self.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, 0.58 * e]);
        let (bw, bh) = ((1080.0 * k).min(w - 40.0 * k), (640.0 * k).min(h - 40.0 * k)); let (x, y) = ((w - bw) * 0.5, (h - bh) * 0.5 + (1.0 - e) * 80.0 * k);
        let a = e; let ink: C = [0.2, 0.13, 0.07, a]; let faint: C = [0.44, 0.35, 0.25, 0.8 * a]; let gold: C = [0.6, 0.38, 0.06, a]; let violet: C = [0.4, 0.22, 0.55, a];
        self.rect(x - 16.0 * k, y - 14.0 * k, bw + 32.0 * k, bh + 28.0 * k, [0.29, 0.17, 0.09, a]); self.rect(x - 10.0 * k, y - 8.0 * k, bw + 20.0 * k, bh + 16.0 * k, [0.4, 0.25, 0.13, a]);
        let pw = bw * 0.5; self.rect(x, y, pw, bh, [0.89, 0.83, 0.69, a]); self.rect(x + pw, y, pw, bh, [0.91, 0.85, 0.71, a]);
        for i in 0..12 { let c = [0.3, 0.2, 0.1, 0.028 * (12 - i) as f32 * a]; self.rect(x + pw - (i + 1) as f32 * 3.0 * k, y, 3.0 * k, bh, c); self.rect(x + pw + i as f32 * 3.0 * k, y, 3.0 * k, bh, c); }
        let (lx, ly, tw) = (x + 40.0 * k, y + 32.0 * k, pw - 80.0 * k); let (rx, rtw) = (x + pw + 40.0 * k, pw - 80.0 * k); let z = 15.0 * k;
        self.text("Journal", lx, ly, 28.0 * k, ink);
        for (i, name) in ["Quêtes", "Codex"].iter().enumerate() { let tx = lx + 150.0 * k + i as f32 * 110.0 * k; let on = s.camp.tab == i; self.text(name, tx, ly + 10.0 * k, 17.0 * k, if on { gold } else { faint }); if on { self.rect(tx, ly + 34.0 * k, Ui::text_width(name, 17.0 * k), 2.0 * k, gold); } }
        self.text("Tab : changer d'onglet · L ou Échap : fermer", lx, y + bh - 30.0 * k, 13.0 * k, faint);
        let fade = |i: usize| if reduce { 1.0 } else { ((t - 0.2 - i as f32 * 0.12) / 0.4).clamp(0.0, 1.0) }; let fc = |c: C, i: usize| [c[0], c[1], c[2], c[3] * fade(i)];
        if s.camp.tab == 0 {
            let qs = s.camp_journal(); let mut yy = ly + 70.0 * k;
            if qs.is_empty() { for (i, l) in wrap("Aucune quête pour l'instant. Le monde vit sa vie : explorez, bâtissez. Il se passera bientôt quelque chose.", z, tw).iter().enumerate() { self.text(l, lx, yy + i as f32 * 21.0 * k, z, faint); } }
            for (i, q) in qs.iter().enumerate() { if yy > y + bh - 90.0 * k { break; }
                let sc = match q.state { St::EnCours | St::Acceptee => gold, St::Terminee => faint, St::Echouee => violet, _ => ink };
                self.text(&q.chapter, lx, yy, 13.0 * k, fc(faint, i)); self.text(&q.title, lx, yy + 17.0 * k, 17.0 * k, fc(if i == 0 { ink } else { faint }, i));
                let st = if q.later { "à venir".to_string() } else { q.state.label().to_lowercase() }; self.text(&st, lx + tw - Ui::text_width(&st, 13.0 * k), yy + 20.0 * k, 13.0 * k, fc(sc, i)); yy += 50.0 * k; }
            // la quête en tête, en détail
            if let Some(q) = qs.first() { let mut ry = y + 40.0 * k;
                self.text(&q.chapter, rx, ry, 14.0 * k, gold); ry += 22.0 * k; self.text(&q.title, rx, ry, 24.0 * k, ink); ry += 40.0 * k;
                for l in wrap(&q.summary, z, rtw) { self.text(&l, rx, ry, z, fc(faint, 1)); ry += 21.0 * k; } ry += 14.0 * k;
                self.text("Objectifs", rx, ry, 15.0 * k, gold); ry += 26.0 * k;
                for (j, (o, done)) in q.objectives.iter().enumerate() { if ry > y + bh - 50.0 * k { break; } let ls = wrap(o, z, rtw - 22.0 * k);
                    for (n, l) in ls.iter().enumerate() { self.text(l, rx + 22.0 * k, ry + n as f32 * 21.0 * k, z, fc(if *done { faint } else { ink }, j + 2)); if *done { self.rect(rx + 22.0 * k, ry + n as f32 * 21.0 * k + 10.0 * k, Ui::text_width(l, z), 1.5 * k, fc(faint, j + 2)); } }
                    self.rect(rx + 4.0 * k, ry + 6.0 * k, 9.0 * k, 9.0 * k, fc(if *done { gold } else { faint }, j + 2)); if !*done { self.rect(rx + 6.0 * k, ry + 8.0 * k, 5.0 * k, 5.0 * k, fc([0.91, 0.85, 0.71, a], j + 2)); }
                    ry += ls.len() as f32 * 21.0 * k + 8.0 * k; }
                if q.later { ry += 10.0 * k; for l in wrap("Ce chapitre n'est pas encore écrit dans cette version du jeu.", 14.0 * k, rtw) { self.text(&l, rx, ry, 14.0 * k, violet); ry += 20.0 * k; } } }
        } else {
            let c = s.camp_codex(); let (mut px, mut py, mut pw2) = (lx, ly + 70.0 * k, tw); let bottom = y + bh - 50.0 * k; let mut right = false;
            if c.is_empty() { for (i, l) in wrap("Rien encore. Les inscriptions, les ruines et ceux qui savent lire le passé rempliront ces pages.", z, tw).iter().enumerate() { self.text(l, lx, py + i as f32 * 21.0 * k, z, faint); } }
            for (i, (title, text)) in c.iter().enumerate() { let ls = wrap(text, z, pw2); let need = 24.0 * k + ls.len() as f32 * 20.0 * k + 14.0 * k;
                if py + need > bottom { if right { break; } right = true; px = rx; py = y + 40.0 * k; pw2 = rtw; }
                let ls = wrap(text, z, pw2); self.text(title, px, py, 17.0 * k, fc(gold, i)); py += 24.0 * k; for l in ls { self.text(&l, px, py, z, fc(ink, i)); py += 20.0 * k; } py += 14.0 * k; }
        }
    }
    fn quad(&mut self, p: [[f32; 2]; 4], uv: [[f32; 2]; 4], c: C, l: f32) { for i in [0, 1, 2, 0, 2, 3] { self.data.extend_from_slice(&[p[i][0], p[i][1], uv[i][0], uv[i][1], c[0], c[1], c[2], c[3], l]); } }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: C) { self.quad([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], [[0.0; 2]; 4], c, LAYER_FLAT); }
    /// Une croix de carte au trésor : deux traits en X, sur un contour sombre.
    /// Un trait en tirets de `a` à `b` : des tirets de longueur `dash`, autant d'espace entre eux.
    fn dashed(&mut self, a: [f32; 2], b: [f32; 2], w: f32, dash: f32, c: C) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l = dx.hypot(dy); if l < 1.0 { return; } let (ux, uy) = (dx / l, dy / l); let (nx, ny) = (-uy * w * 0.5, ux * w * 0.5);
        let mut t = 0.0; while t < l { let e = (t + dash).min(l); let (p, q) = ([a[0] + ux * t, a[1] + uy * t], [a[0] + ux * e, a[1] + uy * e]);
            self.quad([[p[0] + nx, p[1] + ny], [q[0] + nx, q[1] + ny], [q[0] - nx, q[1] - ny], [p[0] - nx, p[1] - ny]], [[0.0; 2]; 4], c, LAYER_FLAT); t += dash * 2.0; }
    }
    fn cross(&mut self, x: f32, y: f32, r: f32, w: f32, c: C) {
        for (a, b) in [([-1.0f32, -1.0f32], [1.0f32, 1.0f32]), ([-1.0, 1.0], [1.0, -1.0])] { let (ux, uy) = ((b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5); let l = ux.hypot(uy); let (nx, ny) = (-uy / l * w, ux / l * w);
            self.quad([[x + a[0] * r + nx, y + a[1] * r + ny], [x + b[0] * r + nx, y + b[1] * r + ny], [x + b[0] * r - nx, y + b[1] * r - ny], [x + a[0] * r - nx, y + a[1] * r - ny]], [[0.0; 2]; 4], c, LAYER_FLAT); }
    }
    fn diamond(&mut self, x: f32, y: f32, r: f32, c: C) { self.quad([[x, y - r], [x + r, y], [x, y + r], [x - r, y]], [[0.0; 2]; 4], c, LAYER_FLAT); }
    pub fn text_width(s: &str, size: f32) -> f32 { s.chars().map(|c| fd::CHARS.chars().position(|k| k == c).map_or(10, |i| fd::ADV[i] as u32) as f32).sum::<f32>() * size / 30.0 }
    pub fn text(&mut self, s: &str, x: f32, y: f32, size: f32, c: C) {
        let (k, mut pen) = (size / 30.0, x); let (cw, ch) = (fd::CELL as f32 / fd::W as f32, fd::CELL as f32 / fd::H as f32); let cell = fd::CELL as f32 * k;
        for g in s.chars() {
            let Some(i) = fd::CHARS.chars().position(|q| q == g) else { pen += 10.0 * k; continue };
            let (u, v) = ((i as u32 % fd::COLS) as f32 * cw, (i as u32 / fd::COLS) as f32 * ch);
            for (o, col) in [(1.0, [0.0, 0.0, 0.0, 0.7 * c[3]]), (0.0, c)] { let (a, b) = (pen + o, y + o); self.quad([[a, b], [a + cell, b], [a + cell, b + cell], [a, b + cell]], [[u, v], [u + cw, v], [u + cw, v + ch], [u, v + ch]], col, LAYER_TEXT); }
            pen += fd::ADV[i] as f32 * k;
        }
    }
    /// Icône : une case de l'atlas 3D, centrée, de demi-largeur r.
    fn icon(&mut self, id: &str, cx: f32, cy: f32, r: f32) {
        let Some(i) = order().iter().position(|o| *o == id) else { return }; let n = ICON_COLS as usize; let c = 1.0 / n as f32; let (u, v) = ((i % n) as f32 * c, (i / n) as f32 * c);
        self.quad([[cx - r, cy - r], [cx + r, cy - r], [cx + r, cy + r], [cx - r, cy + r]], [[u, v], [u + c, v], [u + c, v + c], [u, v + c]], [1.0; 4], LAYER_ICON);
    }
    fn dialog(&mut self, s: &Session, w: f32, h: f32, mouse: [f32; 2]) {
        use alw_core::village::DKind;
        let Some(d) = s.dialog() else { return }; let k = scale(h); let (r, rows) = dialog_layout(&d, w, h);
        // le décor : celui de l'atelier de l'artisan, la pierre de la mairie, le bois des maisons
        let st = d.station.unwrap_or(if d.mayor { Station::Mason } else { Station::Bench }); self.panel(r, k, station_tint(st)); self.station_frame(st, r, k, s.elapsed as f32);
        // l'en-tête : l'emblème du métier dans son médaillon, le nom, le village, la réputation en jauge
        let (cx, cy, rr) = (r[0] + 52.0 * k, r[1] + 58.0 * k, 34.0 * k); self.rect(cx - rr - 3.0 * k, cy - rr - 3.0 * k, 2.0 * rr + 6.0 * k, 2.0 * rr + 6.0 * k, [0.0, 0.0, 0.0, 0.45]); self.rect(cx - rr, cy - rr, 2.0 * rr, 2.0 * rr, [0.95, 0.88, 0.7, 0.16]);
        let emblem = if d.mayor { "bell" } else { match d.station { Some(st) => station_look(st).1, None => "bread" } }; self.icon(emblem, cx, cy, rr * 0.8);
        let tx = r[0] + 100.0 * k; self.text(&d.title, tx, r[1] + 22.0 * k, 24.0 * k, INK); self.text(&d.sub, tx, r[1] + 56.0 * k, 14.0 * k, DIM);
        let rep = d.rep.clamp(-50, 100) as f32; let (gx, gy, gw) = (r[0] + r[2] - 200.0 * k, r[1] + 24.0 * k, 170.0 * k); self.text(&format!("Réputation {}{} · {}", if d.rep > 0 { "+" } else { "" }, d.rep, alw_core::factions::Tier::of(d.rep).label()), gx, gy - 2.0 * k, 13.0 * k, DIM);
        self.rect(gx, gy + 18.0 * k, gw, 8.0 * k, [0.0, 0.0, 0.0, 0.5]); let z0 = gw * 50.0 / 150.0; if rep >= 0.0 { self.rect(gx + z0, gy + 18.0 * k, gw * rep / 150.0, 8.0 * k, ACCENT); } else { self.rect(gx + z0 + gw * rep / 150.0, gy + 18.0 * k, -gw * rep / 150.0, 8.0 * k, BAD); } self.rect(gx + z0, gy + 15.0 * k, 2.0 * k, 14.0 * k, INK);
        // ce qu'il dit, dans une bulle de parchemin
        let (bx, by, bw) = (r[0] + 18.0 * k, r[1] + 100.0 * k, r[2] - 36.0 * k); self.rect(bx, by, bw, 56.0 * k, [0.93, 0.87, 0.72, 0.94]); self.quad([[bx + 22.0 * k, by], [bx + 38.0 * k, by], [bx + 26.0 * k, by - 12.0 * k], [bx + 26.0 * k, by - 12.0 * k]], [[0.0; 2]; 4], [0.93, 0.87, 0.72, 0.94], LAYER_FLAT);
        for (i, l) in wrap(&d.said, 16.0 * k, bw - 24.0 * k).iter().take(2).enumerate() { self.text(l, bx + 12.0 * k, by + 8.0 * k + i as f32 * 21.0 * k, 16.0 * k, [0.2, 0.14, 0.08, 1.0]); }
        let num = |s: &mut Ui, i: usize, row: [f32; 4]| { if i < 9 { let t = format!("{}", i + 1); s.text(&t, row[0] + row[2] - 14.0 * k, row[1] + 4.0 * k, 12.0 * k, [1.0, 1.0, 1.0, 0.35]); } };
        let chip = |s: &mut Ui, id: &str, x: f32, y: f32, z: f32, label: &str, c: C| -> f32 { s.rect(x, y, z, z, [0.0, 0.0, 0.0, 0.35]); s.icon(id, x + z * 0.5, y + z * 0.5, z * 0.42); let tz = 14.0 * k; s.text(label, x + z + 4.0 * k, y + (z - tz * 1.3) * 0.5, tz, c); z + 10.0 * k + Ui::text_width(label, tz) };
        for (i, (row, (t, ok))) in rows.iter().zip(d.options.iter()).enumerate() {
            let on = inside(mouse, *row); let p = d.pics.get(i).cloned().unwrap_or_default(); let dim = if *ok { 1.0 } else { 0.5 };
            let is_card = row[3] > 50.0 * k && (d.kind == DKind::Main || !p.give.is_empty() || !p.get.is_empty());
            self.panel(*row, k, if on && *ok { [1.0, 1.0, 1.0, 0.18] } else if is_card { [0.0, 0.0, 0.0, 0.42] } else { [0.0, 0.0, 0.0, 0.3] });
            if !is_card { self.centered(t, *row, 15.0 * k, INK); num(self, i, *row); continue; }
            let title = t.split(" · ").next().unwrap_or(t).trim_start_matches("► ").to_string(); let tc = [INK[0], INK[1], INK[2], dim];
            match d.kind {
                DKind::Main => { let z = row[3] - 12.0 * k; if let Some(ic) = p.icon { self.rect(row[0] + 6.0 * k, row[1] + 6.0 * k, z, z, [1.0, 1.0, 1.0, 0.06]); self.icon(ic, row[0] + 6.0 * k + z * 0.5, row[1] + 6.0 * k + z * 0.5, z * 0.4); }
                    let lx = row[0] + z + 16.0 * k; let mut l = title.clone(); let tz = 15.0 * k; l = fit(&l, tz, row[0] + row[2] - lx - 18.0 * k); self.text(&l, lx, row[1] + (row[3] - tz * 1.35) * 0.5, tz, tc); }
                DKind::Trade => {
                    // ce qu'on donne → ce qu'on reçoit, en grand ; ce qu'on a dans le sac, en dessous
                    let z = 46.0 * k; let y = row[1] + 8.0 * k; let mut x = row[0] + 10.0 * k;
                    for (id, n, have) in &p.give { self.rect(x, y, z, z, [0.0, 0.0, 0.0, 0.35]); self.icon(id, x + z * 0.5, y + z * 0.5, z * 0.42); self.text(&format!("×{n}"), x + z - 8.0 * k, y + z - 16.0 * k, 15.0 * k, INK); self.text(&format!("vous : {have}"), x, y + z + 4.0 * k, 12.0 * k, if have >= n { DIM } else { BAD }); x += z + 12.0 * k; }
                    let ax = x + 4.0 * k; let ay = y + z * 0.5; self.rect(ax, ay - 3.0 * k, 22.0 * k, 6.0 * k, GOLD); self.quad([[ax + 22.0 * k, ay - 11.0 * k], [ax + 36.0 * k, ay], [ax + 22.0 * k, ay + 11.0 * k], [ax + 22.0 * k, ay + 11.0 * k]], [[0.0; 2]; 4], GOLD, LAYER_FLAT); x = ax + 46.0 * k;
                    for (id, n) in &p.get { self.rect(x, y, z, z, [0.95, 0.85, 0.55, 0.16]); self.icon(id, x + z * 0.5, y + z * 0.5, z * 0.42); self.text(&format!("×{n}"), x + z - 8.0 * k, y + z - 16.0 * k, 15.0 * k, INK);
                        // au village pilote : ce qu'il lui en reste, en réserve (sa caisse quand il paie en pièces)
                        if let Some(st) = p.stock { self.text(&format!("{} : {st}", if *id == "worn_coin" { "caisse" } else { "réserve" }), x, y + z + 4.0 * k, 12.0 * k, if *ok { DIM } else { BAD }); } x += z + 10.0 * k; }
                    let name = p.get.first().and_then(|g| item(g.0)).map_or(String::new(), |i| i.label.to_string()); let mut l = name; let tz = 15.0 * k; l = fit(&l, tz, row[0] + row[2] - x - 14.0 * k);
                    let ty = if p.tag > 0 { y + 2.0 * k } else { y + (z - tz * 1.35) * 0.5 }; self.text(&l, x + 2.0 * k, ty, tz, tc);
                    // l'étiquette du marché : le village se débarrasse de son surplus, ou cherche ce qui lui manque
                    if p.tag > 0 { let (lab, c) = if p.tag == 1 { ("surplus", ACCENT) } else { ("recherché", GOLD) }; let lz = 12.0 * k; let lw = Ui::text_width(lab, lz) + 10.0 * k;
                        self.rect(x + 2.0 * k, ty + tz * 1.4 + 2.0 * k, lw, lz * 1.5, [c[0], c[1], c[2], 0.22]); self.text(lab, x + 7.0 * k, ty + tz * 1.4 + 2.0 * k + lz * 0.12, lz, c); }
                }
                DKind::Order | DKind::Projects => {
                    // l'ouvrage en grand à gauche ; son nom ; ses matières en petites cases, rouges quand il en manque (projets : avec leur jauge)
                    let z = 52.0 * k; let (x0, y0) = (row[0] + 10.0 * k, row[1] + 10.0 * k); self.rect(x0, y0, z, z, [0.95, 0.85, 0.55, 0.14]); if let Some(ic) = p.icon { self.icon(ic, x0 + z * 0.5, y0 + z * 0.5, z * 0.42); }
                    if let Some(g) = p.get.first().filter(|g| g.1 > 1) { self.text(&format!("×{}", g.1), x0 + z - 10.0 * k, y0 + z - 16.0 * k, 15.0 * k, INK); }
                    let lx = x0 + z + 12.0 * k; let tz = 16.0 * k; self.text(&title, lx, y0 - 2.0 * k, tz, if t.starts_with("► ") { GOLD } else { tc });
                    if d.kind == DKind::Projects { if let Some(what) = t.split(" · ").nth(1) { self.text(what, lx, y0 + 18.0 * k, 12.5 * k, DIM); } }
                    let cz = 22.0 * k; let mut cx = lx; let cy = row[1] + row[3] - cz - 10.0 * k;
                    for (id, n, have) in &p.give { let enough = have >= n; let lab = if d.kind == DKind::Projects { format!("{}/{}", have.min(n), n) } else { format!("{n}") };
                        if cx + cz + Ui::text_width(&lab, 14.0 * k) > row[0] + row[2] - 8.0 * k { break; }
                        cx += chip(self, *id, cx, cy, cz, &lab, if enough { INK } else { BAD });
                        if d.kind == DKind::Projects { let f = (*have as f32 / *n.max(&1) as f32).min(1.0); let bw = cz; self.rect(cx - 10.0 * k - Ui::text_width(&lab, 14.0 * k) - cz - 4.0 * k, cy + cz + 2.0 * k, bw, 3.0 * k, [0.0, 0.0, 0.0, 0.5]); self.rect(cx - 10.0 * k - Ui::text_width(&lab, 14.0 * k) - cz - 4.0 * k, cy + cz + 2.0 * k, bw * f, 3.0 * k, if f >= 1.0 { ACCENT } else { GOLD }); } }
                }
            }
            num(self, i, *row);
        }
        let t = "Clic ou chiffre pour répondre · Échap pour partir"; let z = 13.0 * k; self.text(t, r[0] + 18.0 * k, r[1] + r[3] - 24.0 * k, z, DIM);
    }
    /// Journal des villages : connus, du plus proche au plus lointain, avec leurs artisans (rencontrés en couleur).
    /// L'arbre de compétences : trois branches côte à côte, trois étages chacune, du plus simple au plus fort.
    fn skill_tree(&mut self, s: &Session, w: f32, h: f32, mouse: [f32; 2]) {
        use alw_core::niveaux::{BRANCHES, RANKS, UNLOCK};
        let k = inv_scale(w, h); let (r, cards) = skills_layout(w, h); self.panel(r, k, PANEL);
        let (lv, into, need) = s.prog.level(); let pts = s.prog.points();
        self.text("Compétences de l'explorateur", r[0] + 24.0 * k, r[1] + 18.0 * k, 26.0 * k, INK);
        let info = format!("Niveau {lv} · {:.0} / {:.0} XP · {pts} point{} à dépenser", into, need, if pts > 1 { "s" } else { "" }); self.text(&info, r[0] + 24.0 * k, r[1] + 60.0 * k, 16.0 * k, if pts > 0 { GOLD } else { DIM });
        let (bx, by, bw) = (r[0] + 24.0 * k, r[1] + 86.0 * k, r[2] - 48.0 * k); self.rect(bx, by, bw, 8.0 * k, WELL); self.rect(bx, by, bw * (into / need) as f32, 8.0 * k, GOLD);
        let tip = "Explorer, combattre et aider les villages donne de l'expérience ; chaque niveau donne un point. Chaque rang coûte plus cher que le précédent. K ou Échap pour fermer";
        for (i, l) in wrap(tip, 13.0 * k, bw).iter().take(2).enumerate() { self.text(l, bx, r[1] + r[3] - 46.0 * k + i as f32 * 18.0 * k, 13.0 * k, DIM); }
        let cards_v = s.skill_cards();
        for b in 0..3 { let c0 = cards[b * 3]; let spent = s.prog.branch_spent(b); let head = format!("{} · {spent} pt{}", BRANCHES[b], if spent > 1 { "s" } else { "" }); let z = 18.0 * k; self.text(&head, c0[0] + (c0[2] - Ui::text_width(&head, z)) * 0.5, c0[1] - 32.0 * k, z, INK);
            // le fil qui relie les étages d'une branche
            for t in 0..2 { let (a, d) = (cards[b * 3 + t], cards[b * 3 + t + 1]); let open = spent >= UNLOCK[t + 1]; self.rect(a[0] + a[2] * 0.5 - 2.0 * k, a[1] + a[3], 4.0 * k, d[1] - a[1] - a[3], if open { GOLD } else { [1.0, 1.0, 1.0, 0.15] }); } }
        for (i, (cr, c)) in cards.iter().zip(cards_v.iter()).enumerate() {
            let _ = i; let on = inside(mouse, *cr); let locked = c.why.as_deref().is_some_and(|w| w.starts_with("S'ouvre")); let full = c.rank >= RANKS;
            self.panel(*cr, k, if on && c.can { [1.0, 1.0, 1.0, 0.2] } else if full { [0.95, 0.78, 0.36, 0.16] } else { [0.0, 0.0, 0.0, if locked { 0.55 } else { 0.38 }] });
            let a = if locked { 0.45 } else { 1.0 }; let ink = [INK[0], INK[1], INK[2], a];
            let z = 44.0 * k; let (ix, iy) = (cr[0] + 10.0 * k, cr[1] + 10.0 * k); self.rect(ix, iy, z, z, [1.0, 1.0, 1.0, 0.06]); self.icon(c.skill.icon, ix + z * 0.5, iy + z * 0.5, z * 0.42);
            let tx = ix + z + 10.0 * k; self.text(c.skill.name, tx, cr[1] + 10.0 * k, 17.0 * k, ink);
            // les rangs : trois cases, dorées quand elles sont prises
            for q in 0..RANKS { let (px, py, ps) = (tx + q as f32 * 18.0 * k, cr[1] + 36.0 * k, 12.0 * k); self.rect(px, py, ps, ps, [0.0, 0.0, 0.0, 0.5]); if q < c.rank { self.rect(px + 2.0 * k, py + 2.0 * k, ps - 4.0 * k, ps - 4.0 * k, GOLD); } }
            for (j, l) in wrap(c.skill.what, 13.0 * k, cr[2] - 20.0 * k).iter().take(3).enumerate() { self.text(l, cr[0] + 10.0 * k, cr[1] + 62.0 * k + j as f32 * 17.0 * k, 13.0 * k, [DIM[0], DIM[1], DIM[2], a]); }
            let foot = if full { "Au maximum".to_string() } else if c.can { format!("Rang {} : {} point{} · cliquer", c.rank + 1, c.next_cost, if c.next_cost > 1 { "s" } else { "" }) } else { c.why.clone().unwrap_or_default() };
            let fz = 13.0 * k; let foot = fit(&foot, fz, cr[2] - 20.0 * k); self.text(&foot, cr[0] + 10.0 * k, cr[1] + cr[3] - 24.0 * k, fz, if full { GOLD } else if c.can { ACCENT } else { [BAD[0], BAD[1], BAD[2], 0.8 * a.max(0.7)] });
        }
    }
    fn journal(&mut self, s: &Session, w: f32, h: f32) {
        let k = scale(h); let l = s.journal(); let lh = 46.0 * k; let pw = (760.0 * k).min(w - 40.0); let ph = 150.0 * k + l.len().clamp(1, 9) as f32 * lh; let (x, y) = ((w - pw) * 0.5, h * 0.1);
        self.panel([x, y, pw, ph], k, PANEL); self.text("Journal des villages", x + 18.0 * k, y + 14.0 * k, 23.0 * k, INK);
        self.text("Chiffre : marquer le village sur votre route · J pour fermer", x + 18.0 * k, y + 58.0 * k, 14.0 * k, DIM);
        // les peuples : leur réputation, leur regard, le titre qu'on y porte
        { let mut fx = x + 18.0 * k; let z = 13.0 * k; for (f, r, t, title) in s.faction_lines() { let line = format!("{} {}{} · {}{}", f.short(), if r > 0 { "+" } else { "" }, r, t.label(), title.map_or(String::new(), |x| format!(" · {x}"))); let c = match t { alw_core::factions::Tier::Hostile | alw_core::factions::Tier::Mefiant => BAD, alw_core::factions::Tier::Ami | alw_core::factions::Tier::Heros => GOLD, _ => DIM }; self.text(&line, fx, y + 38.0 * k, z, c); fx += Ui::text_width(&line, z) + 16.0 * k; } }
        if l.is_empty() { self.text("Aucun village connu. Suivez les chemins, ou demandez aux voyageurs.", x + 18.0 * k, y + 80.0 * k, 16.0 * k, DIM); }
        for (i, (v, at, crafts)) in l.iter().take(9).enumerate() {
            let yy = y + 90.0 * k + i as f32 * lh; let marked = s.town.marked == Some(v.id);
            self.text(&format!("{}. {}{} · {} · {}", i + 1, v.name, if marked { " (marqué)" } else { "" }, alw_core::village::kind_label(v.kind), at), x + 18.0 * k, yy, 17.0 * k, if marked { GOLD } else { INK });
            let mut px = x + 40.0 * k;
            for (c, met) in crafts { let n = alw_core::village::craftsman(c).map_or(*c, |x| x.name); let z = 14.0 * k; self.text(n, px, yy + 22.0 * k, z, if *met { ACCENT } else { DIM }); px += Ui::text_width(n, z) + 18.0 * k; }
            let st = s.stage(v); let r = format!("{}réputation {} · {}", if st != alw_core::destin::Stage::Stable { format!("{} · ", st.label()) } else { String::new() }, s.standing(v.id), s.tier(v.id).label()); let z = 14.0 * k; self.text(&r, x + pw - Ui::text_width(&r, z) - 18.0 * k, yy + 22.0 * k, z, DIM);
        }
        // les peuples entre eux : alliances et guerres, et la dernière nouvelle
        let yb = y + ph - 50.0 * k; let z = 14.0 * k; let mut fx = x + 18.0 * k; let links = s.politics_lines();
        if links.is_empty() { self.text("Les peuples sont en paix.", fx, yb, z, DIM); }
        for (a, b, bond) in links { let t = format!("{} et {} : {}", a.short(), b.short(), bond.label()); let c = match bond { alw_core::politique::Bond::Guerre => BAD, alw_core::politique::Bond::Allies => GOLD, _ => DIM }; self.text(&t, fx, yb, z, c); fx += Ui::text_width(&t, z) + 18.0 * k; }
        if let Some((_, n)) = s.politics.news.last() { self.text(&format!("Nouvelles : {n}"), x + 18.0 * k, yb + 22.0 * k, z, DIM); }
    }
    /// Repère en haut de l'écran : un losange dans la direction d'un point, avec un nom et la distance.
    fn pin(&mut self, s: &Session, at: [f64; 2], label: &str, c: C, w: f32, k: f32) {
        let p = s.player.p; let (dx, dz) = (at[0] - p[0], at[1] - p[2]); let dist = dx.hypot(dz); if dist < 12.0 { return; }
        let mut rel = dx.atan2(dz) - s.player.yaw; while rel > std::f64::consts::PI { rel -= std::f64::consts::TAU; } while rel < -std::f64::consts::PI { rel += std::f64::consts::TAU; }
        let x = w * 0.5 - (rel / std::f64::consts::FRAC_PI_2).clamp(-1.0, 1.0) as f32 * w * 0.3; let y = 26.0 * k;
        self.diamond(x, y, 7.0 * k, c); let t = format!("{label} · {:.0} m", dist); self.text(&t, x - Ui::text_width(&t, 14.0 * k) * 0.5, y + 10.0 * k, 14.0 * k, [0.92, 0.92, 0.88, 0.85]);
    }
    /// Le terrain vu, en cases de `cell` blocs de `px` pixels, centré sur `at` (x, z du monde) et découpé au cadre `r`.
    /// Le relief s'ombre comme éclairé du nord-ouest ; l'inexploré reste vide (le fond du cadre).
    fn terrain(&mut self, a: &Atlas, r: [f32; 4], at: [f64; 2], cell: i32, px: f32, alpha: f32) {
        let g = (cell / STEP).max(1); let (cw, ch) = (r[2] / px, r[3] / px);
        let (fx, fz) = (at[0] / cell as f64 - cw as f64 * 0.5, at[1] / cell as f64 - ch as f64 * 0.5); let (i0, j0) = (fx.floor() as i32, fz.floor() as i32);
        let (ox, oz) = (r[0] - (fx - i0 as f64) as f32 * px, r[1] - (fz - j0 as f64) as f32 * px);
        let shade = |i: i32, j: i32| -> Option<[f32; 3]> {
            let (mx, mz) = (i * g, j * g); let (c, h) = unpack(a.get(mx, mz))?; let hn = unpack(a.get(mx - g, mz - g)).map_or(h, |v| v.1);
            let f = (1.0 + (h as f32 - hn as f32) / g as f32 * 0.09).clamp(0.7, 1.3); Some([0, 1, 2].map(|k| ((c[k] as f32 / 255.0 * f).min(1.0) * 24.0).round() / 24.0))
        };
        for j in 0..=ch.ceil() as i32 + 1 {
            let y = oz + j as f32 * px; let (y0, y1) = (y.max(r[1]), (y + px).min(r[1] + r[3])); if y1 <= y0 { continue; }
            let mut i = 0; let n = cw.ceil() as i32 + 2;
            while i < n {
                let Some(c) = shade(i0 + i, j0 + j) else { i += 1; continue };
                let mut e = i + 1; while e < n && shade(i0 + e, j0 + j) == Some(c) { e += 1; }
                let (x0, x1) = ((ox + i as f32 * px).max(r[0]), (ox + e as f32 * px).min(r[0] + r[2])); if x1 > x0 { self.rect(x0, y0, x1 - x0, y1 - y0, [c[0], c[1], c[2], alpha]); }
                i = e;
            }
        }
    }
    /// Position à l'écran d'un point du monde dans un cadre de carte, s'il y tombe.
    fn on_map(r: [f32; 4], at: [f64; 2], cell: i32, px: f32, q: [f64; 2]) -> Option<[f32; 2]> {
        let x = r[0] + r[2] * 0.5 + ((q[0] - at[0]) / cell as f64) as f32 * px; let y = r[1] + r[3] * 0.5 + ((q[1] - at[1]) / cell as f64) as f32 * px;
        (x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3]).then_some([x, y])
    }
    /// La flèche du joueur : pointe dans le sens du regard (le nord en haut).
    fn arrow(&mut self, p: [f32; 2], yaw: f64, z: f32, c: C) {
        let (f, q) = ([yaw.sin() as f32, yaw.cos() as f32], [-(yaw.cos() as f32), yaw.sin() as f32]);
        let at = |a: f32, b: f32| [p[0] + f[0] * a + q[0] * b, p[1] + f[1] * a + q[1] * b];
        self.quad([at(z, 0.0), at(-z * 0.7, z * 0.65), at(-z * 0.35, 0.0), at(-z * 0.7, -z * 0.65)], [[0.0; 2]; 4], c, LAYER_FLAT);
    }
    fn places(s: &Session) -> Vec<(alw_core::village::Village, bool)> {
        s.town.known.iter().filter_map(|id| s.town.here.iter().find(|v| v.id == *id).or(s.town.atlas.get(id)).cloned()).map(|v| { let m = s.town.marked == Some(v.id); (v, m) }).collect()
    }
    /// Mini-carte en boussole, en haut à droite : la carte tourne avec le regard (devant soi en haut), couronne graduée,
    /// points cardinaux qui tournent autour ; couleurs lissées et relief ombré pour se lire d'un coup d'œil.
    fn minimap(&mut self, s: &Session, w: f32, k: f32) {
        const R_BLOCKS: f64 = 60.0; let rad = 92.0 * k; let ring = 17.0 * k; let c = [w - rad - ring - 16.0 * k, rad + ring + 14.0 * k];
        let sc = rad / R_BLOCKS as f32; let yaw = s.player.yaw; let (f, r) = ([yaw.sin(), yaw.cos()], [-yaw.cos(), yaw.sin()]); let me = [s.player.p[0], s.player.p[2]];
        let to = |dx: f64, dz: f64| [c[0] + ((dx * r[0] + dz * r[1]) as f32) * sc, c[1] - ((dx * f[0] + dz * f[1]) as f32) * sc];
        let circle = |u: &mut Ui, r0: f32, r1: f32, col: C, n: usize| for i in 0..n {
            let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU);
            let p = |rr: f32, t: f32| [c[0] + rr * t.cos(), c[1] + rr * t.sin()]; u.quad([p(r0, a), p(r1, a), p(r1, b), p(r0, b)], [[0.0; 2]; 4], col, LAYER_FLAT);
        };
        // Le fond : l'inexploré, sombre.
        circle(self, 0.0, rad, [0.1, 0.12, 0.1, 0.88], 48);
        // Le terrain, par rangées de cases de 4 blocs, coupé au cercle. Couleur lissée sur les voisines, relief ombré.
        let a = &s.map; let g = STEP; let (pi, pj) = ((me[0] / g as f64).floor() as i32, (me[1] / g as f64).floor() as i32); let n = (R_BLOCKS / g as f64).ceil() as i32 + 1;
        // dans la capitale d'Aethéria, le plan de la ville (avenues, rues, jardins, bâtiments dans la teinte de leur quartier)
        // plutôt que la bigarrure des toits, illisible à cette échelle
        let ville = s.in_aetheria(); let ctr = alw_core::aetheria::DIMS[0].center;
        let plan = |i: i32, j: i32| -> Option<[f32; 3]> { let mut acc = [0u32; 3]; let mut n = 0;
            for dj in 0..g { for di in 0..g { if let Some(c) = alw_core::aetheria::plan_couleur(i * g + di - ctr[0], j * g + dj - ctr[1]) { for q in 0..3 { acc[q] += c[q] as u32; } n += 1; } } }
            if n * 2 < g * g { return None; } Some([0, 1, 2].map(|q| ((acc[q] as f32 / n as f32 / 255.0) * 16.0).round() / 16.0)) };
        let col = |i: i32, j: i32| -> Option<[f32; 3]> {
            if ville { if let Some(c) = plan(i, j) { return Some(c); } }
            let (c0, h) = unpack(a.get(i, j))?; let mut acc = [c0[0] as f32 * 4.0, c0[1] as f32 * 4.0, c0[2] as f32 * 4.0]; let mut wsum = 4.0;
            for (di, dj, wt) in [(1, 0, 2.0), (-1, 0, 2.0), (0, 1, 2.0), (0, -1, 2.0), (1, 1, 1.0), (-1, 1, 1.0), (1, -1, 1.0), (-1, -1, 1.0)] { if let Some((cn, _)) = unpack(a.get(i + di, j + dj)) { for q in 0..3 { acc[q] += cn[q] as f32 * wt; } wsum += wt; } }
            let hn = unpack(a.get(i - 1, j - 1)).map_or(h, |v| v.1); let fshade = (1.0 + (h as f32 - hn as f32) * 0.12).clamp(0.65, 1.35);
            Some([0, 1, 2].map(|q| ((acc[q] / wsum / 255.0 * fshade * 1.08).min(1.0) * 16.0).round() / 16.0))
        };
        for j in pj - n..=pj + n {
            let (z0, z1) = ((j * g) as f64 - me[1], ((j + 1) * g) as f64 - me[1]); let zc = (z0 + z1) * 0.5; if zc.abs() >= R_BLOCKS { continue; }
            let hw = (R_BLOCKS * R_BLOCKS - zc * zc).sqrt(); let mut i = pi - n;
            while i <= pi + n {
                let Some(cc) = col(i, j) else { i += 1; continue }; let mut e = i + 1; while e <= pi + n && col(e, j) == Some(cc) { e += 1; }
                let (x0, x1) = (((i * g) as f64 - me[0]).max(-hw), ((e * g) as f64 - me[0]).min(hw));
                if x1 > x0 { self.quad([to(x0, z0), to(x1, z0), to(x1, z1), to(x0, z1)], [[0.0; 2]; 4], [cc[0], cc[1], cc[2], 1.0], LAYER_FLAT); }
                i = e;
            }
        }
        // Villages et dépouilles ; le village marqué hors de portée reste indiqué au bord.
        for (v, m) in Ui::places(s) {
            let (dx, dz) = (v.c[0] as f64 + 0.5 - me[0], v.c[2] as f64 + 0.5 - me[1]); let d = dx.hypot(dz);
            if d < R_BLOCKS - 4.0 { let p = to(dx, dz); self.diamond(p[0], p[1], 7.5 * k, [0.1, 0.08, 0.05, 0.95]); self.diamond(p[0], p[1], 5.5 * k, if m { GOLD } else { [0.97, 0.94, 0.85, 1.0] }); }
            else if m { let p = to(dx / d * (R_BLOCKS - 5.0), dz / d * (R_BLOCKS - 5.0)); self.diamond(p[0], p[1], 6.5 * k, [0.1, 0.08, 0.05, 0.95]); self.diamond(p[0], p[1], 4.5 * k, GOLD); }
        }
        for st in &s.stashes { let (dx, dz) = (st.p[0] - me[0], st.p[2] - me[1]); if dx.hypot(dz) < R_BLOCKS - 3.0 { let p = to(dx, dz); self.diamond(p[0], p[1], 5.0 * k, BAD); } }
        for (q, done) in s.known_views(R_BLOCKS) { let (dx, dz) = (q[0] - me[0], q[2] - me[1]); if dx.hypot(dz) < R_BLOCKS - 3.0 { let p = to(dx, dz); self.diamond(p[0], p[1], 5.0 * k, if done { [0.95, 0.75, 0.2, 1.0] } else { [0.85, 0.85, 0.85, 1.0] }); } }
        // Les trésors marqués par une carte : une croix rouge ; hors de portée, au bord, dans leur direction.
        for t in s.treasure_targets() { let (dx, dz) = (t[0] - me[0], t[2] - me[1]); let d = dx.hypot(dz); let p = if d < R_BLOCKS - 4.0 { to(dx, dz) } else { to(dx / d * (R_BLOCKS - 5.0), dz / d * (R_BLOCKS - 5.0)) };
            self.cross(p[0], p[1], 6.0 * k, 2.6 * k, [0.12, 0.06, 0.03, 0.95]); self.cross(p[0], p[1], 5.0 * k, 1.4 * k, [0.92, 0.18, 0.1, 1.0]); }
        // La couronne : bronze, graduée tous les 15°, avec N (rouge), E, S, O qui tournent avec le regard.
        circle(self, rad, rad + ring, [0.2, 0.15, 0.1, 0.96], 64); circle(self, rad - 1.5 * k, rad + 1.0 * k, [0.78, 0.63, 0.38, 1.0], 64); circle(self, rad + ring - 1.5 * k, rad + ring, [0.55, 0.42, 0.25, 1.0], 64);
        let north = { let p = to(0.0, -1.0); (p[1] - c[1]).atan2(p[0] - c[0]) };
        for t in 0..24 { if t % 6 == 0 { continue; } let a = north + t as f32 * std::f32::consts::TAU / 24.0; let (l0, l1) = (rad + 3.0 * k, rad + if t % 2 == 0 { 8.0 } else { 5.0 } * k); let (ca, sa) = (a.cos(), a.sin()); let (px, py) = (-sa * 0.9 * k, ca * 0.9 * k);
            self.quad([[c[0] + ca * l0 + px, c[1] + sa * l0 + py], [c[0] + ca * l1 + px, c[1] + sa * l1 + py], [c[0] + ca * l1 - px, c[1] + sa * l1 - py], [c[0] + ca * l0 - px, c[1] + sa * l0 - py]], [[0.0; 2]; 4], [0.86, 0.74, 0.52, 0.9], LAYER_FLAT); }
        let z = 14.0 * k;
        for (q, l) in ["N", "E", "S", "O"].iter().enumerate() {
            let a = north + q as f32 * std::f32::consts::FRAC_PI_2; let p = [c[0] + (rad + ring * 0.5) * a.cos(), c[1] + (rad + ring * 0.5) * a.sin()];
            if q == 0 { self.diamond(p[0], p[1], 9.5 * k, [0.72, 0.16, 0.12, 1.0]); }
            self.text(l, p[0] - Ui::text_width(l, z) * 0.5, p[1] - z * 0.62, z, if q == 0 { [1.0, 1.0, 1.0, 1.0] } else { [0.95, 0.88, 0.7, 1.0] });
        }
        // Soi-même au centre, tourné vers le haut.
        self.arrow(c, std::f64::consts::PI, 13.0 * k, [0.08, 0.06, 0.04, 1.0]); self.arrow(c, std::f64::consts::PI, 9.5 * k, [1.0, 1.0, 1.0, 1.0]);
        let t = format!("{:.0}, {:.0}", s.player.p[0].floor(), s.player.p[2].floor()); let z = 13.0 * k; let tw = Ui::text_width(&t, z);
        self.rect(c[0] - tw * 0.5 - 6.0 * k, c[1] + rad + ring + 4.0 * k, tw + 12.0 * k, z * 1.5, [0.0, 0.0, 0.0, 0.45]); self.text(&t, c[0] - tw * 0.5, c[1] + rad + ring + 5.0 * k, z, [0.95, 0.93, 0.86, 0.95]);
    }
    /// La grande carte : un parchemin qui se déroule depuis le milieu, puis le terrain qui s'y dessine ; les plis s'estompent.
    fn big_map(&mut self, s: &Session, w: f32, h: f32, k: f32) {
        let a = s.map.anim as f32; if a <= 0.0 { return; } let e = 1.0 - (1.0 - a).powi(3);
        let t1 = (e / 0.55).min(1.0); let t2 = ((e - 0.45) / 0.55).clamp(0.0, 1.0);
        self.rect(0.0, 0.0, w, h, [0.02, 0.03, 0.02, 0.5 * e]);
        let full = [44.0 * k, 44.0 * k, w - 88.0 * k, h - 88.0 * k]; let pw = full[2] * t1; let ph = full[3] * (0.9 + 0.1 * t1);
        let r = [full[0] + (full[2] - pw) * 0.5, full[1] + (full[3] - ph) * 0.5, pw, ph];
        let paper = [0.79, 0.71, 0.54, 0.97 * t1.max(0.3)]; let edge = 6.0 * k;
        self.rect(r[0] - edge, r[1] - edge, r[2] + 2.0 * edge, r[3] + 2.0 * edge, [0.36, 0.27, 0.16, 0.95 * t1.max(0.3)]); self.rect(r[0], r[1], r[2], r[3], paper);
        // Les rouleaux de chaque côté pendant le déroulé.
        if t1 < 1.0 { for x in [r[0] - edge * 1.8, r[0] + r[2] - edge * 0.2] { self.rect(x, r[1] - edge * 2.0, edge * 2.0, r[3] + edge * 4.0, [0.45, 0.33, 0.2, 1.0]); } }
        if t2 <= 0.0 { return; }
        // La carte est centrée sur soi, décalée de ce qu'on l'a fait glisser à la souris.
        let cell = ZOOMS[s.map.zoom]; let px = map_px(h); let me = [s.player.p[0] + s.map.pan[0], s.player.p[2] + s.map.pan[1]]; let you = [s.player.p[0], s.player.p[2]]; let inner = [r[0] + 10.0 * k, r[1] + 54.0 * k, r[2] - 20.0 * k, r[3] - 84.0 * k];
        self.terrain(&s.map, inner, me, cell, px, 0.9 * t2);
        for i in 1..4 { let x = r[0] + r[2] * i as f32 / 4.0; self.rect(x - k, r[1], 2.0 * k, r[3], [0.3, 0.22, 0.12, 0.12 + 0.45 * (1.0 - t2)]); }
        self.rect(r[0], r[1] + r[3] * 0.5 - k, r[2], 2.0 * k, [0.3, 0.22, 0.12, 0.12 + 0.45 * (1.0 - t2)]);
        let ink = [0.22, 0.15, 0.08, t2]; let z = 15.0 * k;
        for (v, m) in Ui::places(s) { if let Some(p) = Ui::on_map(inner, me, cell, px, [v.c[0] as f64 + 0.5, v.c[2] as f64 + 0.5]) {
            self.diamond(p[0], p[1], 8.0 * k, [0.22, 0.15, 0.08, t2]); self.diamond(p[0], p[1], 5.5 * k, if m { [0.95, 0.75, 0.2, t2] } else { [0.95, 0.9, 0.78, t2] });
            self.text(&v.name, p[0] - Ui::text_width(&v.name, z) * 0.5, p[1] + 9.0 * k, z, ink);
        } }
        // les lieux repérés, et les points de vue (dorés une fois faits)
        // les routes commerciales : dorées si elles sont ouvertes, rouges si la guerre les coupe
        for r in s.trade_routes() { let (Some(a), Some(b)) = (Ui::on_map(inner, me, cell, px, r.pa), Ui::on_map(inner, me, cell, px, r.pb)) else { continue };
            let c = if r.open { [0.62, 0.42, 0.12, 0.85 * t2] } else { [0.72, 0.12, 0.08, 0.85 * t2] }; self.dashed(a, b, 2.2 * k, 9.0 * k, c); }
        for (q, name) in s.known_places(2000.0) { if let Some(p) = Ui::on_map(inner, me, cell, px, q) { self.diamond(p[0], p[1], 5.0 * k, [0.25, 0.16, 0.1, t2]); self.text(name, p[0] + 8.0 * k, p[1] - 7.0 * k, z * 0.85, ink); } }
        for (q, done) in s.known_views(2000.0) { if let Some(p) = Ui::on_map(inner, me, cell, px, [q[0], q[2]]) { self.diamond(p[0], p[1], 7.0 * k, [0.15, 0.1, 0.05, t2]); self.diamond(p[0], p[1], 5.0 * k, if done { [0.95, 0.75, 0.2, t2] } else { [0.7, 0.7, 0.7, t2] }); if !done { self.text("Point de vue", p[0] + 9.0 * k, p[1] - 7.0 * k, z * 0.85, ink); } } }
        for t in s.treasure_targets() { if let Some(p) = Ui::on_map(inner, me, cell, px, [t[0], t[2]]) { self.cross(p[0], p[1], 9.0 * k, 2.4 * k, [0.75, 0.12, 0.08, t2]); self.text("Trésor", p[0] + 11.0 * k, p[1] - 8.0 * k, z, ink); } }
        for st in &s.stashes { if let Some(p) = Ui::on_map(inner, me, cell, px, [st.p[0], st.p[2]]) { self.diamond(p[0], p[1], 6.0 * k, [0.75, 0.15, 0.1, t2]); self.text("Dépouille", p[0] + 8.0 * k, p[1] - 8.0 * k, z, ink); } }
        if let Some(c) = Ui::on_map(inner, me, cell, px, you) { self.arrow(c, s.player.yaw, 13.0 * k, [0.22, 0.15, 0.08, t2]); self.arrow(c, s.player.yaw, 9.0 * k, [1.0, 1.0, 1.0, t2]); }
        self.text("Carte", r[0] + 18.0 * k, r[1] + 14.0 * k, 24.0 * k, ink);
        let ha = s.map.explored() as f64 * (STEP * STEP) as f64 / 1e4; let info = format!("1 case = {cell} blocs · exploré : {ha:.0} hectares · nord en haut"); self.text(&info, r[0] + 110.0 * k, r[1] + 22.0 * k, z, [0.3, 0.22, 0.12, t2]);
        let help = "Glisser : déplacer · clic droit : recentrer · molette : échelle · M ou Échap : fermer"; self.text(help, r[0] + r[2] - Ui::text_width(help, z) - 18.0 * k, r[1] + r[3] - 24.0 * k, z, [0.3, 0.22, 0.12, t2]);
    }
    /// Marqueur discret de la dépouille : un losange sur un arc en haut de l'écran, et la distance.
    fn marker(&mut self, s: &Session, w: f32, k: f32) {
        let p = s.player.p; let Some(st) = s.stashes.iter().min_by(|a, b| ((a.p[0] - p[0]).hypot(a.p[2] - p[2])).total_cmp(&(b.p[0] - p[0]).hypot(b.p[2] - p[2]))) else { return };
        let (dx, dz) = (st.p[0] - p[0], st.p[2] - p[2]); let dist = dx.hypot(dz); if dist < 3.0 { return; }
        let mut rel = dx.atan2(dz) - s.player.yaw; while rel > std::f64::consts::PI { rel -= std::f64::consts::TAU; } while rel < -std::f64::consts::PI { rel += std::f64::consts::TAU; }
        let x = w * 0.5 - (rel / std::f64::consts::FRAC_PI_2).clamp(-1.0, 1.0) as f32 * w * 0.3; let y = 26.0 * k; // regarder vers +z place +x à gauche
        self.diamond(x, y, 7.0 * k, [0.95, 0.78, 0.36, 0.9]); let t = format!("{:.0} m", dist); self.text(&t, x - Ui::text_width(&t, 14.0 * k) * 0.5, y + 10.0 * k, 14.0 * k, [0.95, 0.9, 0.8, 0.85]);
    }
    /// Le repère de la cible verrouillée : quatre coins dorés autour d'elle, qui se resserrent en battant doucement.
    fn verrou(&mut self, s: &Session, p: [f64; 3], w: f32, h: f32, k: f32, fov: f64) {
        let e = s.eye; let (dx, dy, dz) = (p[0] - e[0], p[1] - e[1], p[2] - e[2]); let l = s.look;
        let mut ry = dx.atan2(dz) - l[0].atan2(l[2]); while ry > std::f64::consts::PI { ry -= std::f64::consts::TAU; } while ry < -std::f64::consts::PI { ry += std::f64::consts::TAU; } if ry.abs() > 1.3 { return; }
        let rp = (dy / dx.hypot(dz).max(0.3)).atan() - l[1].clamp(-1.0, 1.0).asin(); let t = (fov * 0.5).tan(); let asp = w as f64 / h as f64;
        let x = w * 0.5 - (ry.tan() / (t * asp)) as f32 * w * 0.5; let y = h * 0.5 - (rp.tan() / t) as f32 * h * 0.5; // regarder vers +z place +x à gauche
        let r = (26.0 + 3.0 * (s.elapsed as f32 * 5.0).sin()) * k; let (a, b) = (9.0 * k, 2.5 * k); let c = [1.0, 0.78, 0.32, 0.92];
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { let (cx, cy) = (x + sx * r, y + sy * r); self.rect(cx - if sx > 0.0 { a } else { 0.0 }, cy - if sy > 0.0 { b } else { 0.0 }, a, b, c); self.rect(cx - if sx > 0.0 { b } else { 0.0 }, cy - if sy > 0.0 { a } else { 0.0 }, b, a, c); }
        self.diamond(x, y, 3.0 * k, c);
    }
    /// Un message au centre de l'écran, coupé en lignes s'il est plus large que les trois quarts de l'écran.
    fn notice(&mut self, m: &str, w: f32, y: f32, z: f32, col: [f32; 4]) {
        let mut lines: Vec<String> = Vec::new(); let mut cur = String::new();
        for word in m.split(' ') { let t = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") }; if !cur.is_empty() && Ui::text_width(&t, z) > w * 0.75 { lines.push(std::mem::take(&mut cur)); cur = word.to_string(); } else { cur = t; } }
        if !cur.is_empty() { lines.push(cur); }
        for (i, l) in lines.iter().enumerate() { self.text(l, (w - Ui::text_width(l, z)) * 0.5, y + i as f32 * z * 1.35, z, col); }
    }
    pub fn build(s: &Session, w: f32, h: f32, msg: Option<&str>, mouse: [f32; 2], menu: &Menu, info: &[String]) -> Ui {
        let mut u = Ui { data: Vec::with_capacity(12000), w, h }; let k = scale(h); let w1 = [1.0, 1.0, 1.0, 0.9];
        if let Some(t) = &menu.title { u.title(t, w, h, mouse, menu.open); if menu.open { u.menu(menu, w, h, mouse); } if let Some(m) = msg { u.notice(m, w, h * 0.08, 20.0 * k, w1); } return u; }
        // Une conversation ou une cinématique de la campagne : rien d'autre à l'écran.
        if let Some(v) = s.camp_view() { u.camp_scene(&v, w, h, menu.reduce, mouse); if menu.open { u.menu(menu, w, h, mouse); } return u; }
        // Blessure : l'écran rougit un instant ; à bout de forces, les bords restent rouges et battent.
        let fl = s.flash() as f32; if fl > 0.0 { u.rect(0.0, 0.0, w, h, [0.62, 0.04, 0.03, 0.3 * fl]); }
        if !s.creative && s.dead.is_none() && s.vit[0] < 25.0 { let a = (0.16 + 0.1 * if menu.reduce { 0.5 } else { (s.elapsed as f32 * 4.0).sin() }) * (1.0 - s.vit[0] as f32 / 25.0).max(0.35); let e = 60.0 * k; let c = [0.55, 0.03, 0.02, a];
            u.rect(0.0, 0.0, w, e, c); u.rect(0.0, h - e, w, e, c); u.rect(0.0, e, e, h - 2.0 * e, c); u.rect(w - e, e, e, h - 2.0 * e, c); }
        // Coup chargé : un anneau qui se remplit autour du réticule ; garde levée : un écu sous le réticule, doré tant qu'elle pare.
        if s.charge > 0.04 { let f = (s.charge / s.heavy_t()).min(1.0) as f32; let n = 28; let (r0, r1) = (13.0 * k, 17.0 * k); let (cx, cy) = (w * 0.5, h * 0.5);
            for i in 0..n { let (a, b) = (-std::f32::consts::FRAC_PI_2 + i as f32 / n as f32 * std::f32::consts::TAU, -std::f32::consts::FRAC_PI_2 + (i + 1) as f32 / n as f32 * std::f32::consts::TAU); let on = (i as f32 + 0.5) / n as f32 <= f;
                let p = |r: f32, t: f32| [cx + r * t.cos(), cy + r * t.sin()]; u.quad([p(r0, a), p(r1, a), p(r1, b), p(r0, b)], [[0.0; 2]; 4], if on { if f >= 0.98 { [1.0, 0.55, 0.3, 0.95] } else { [1.0, 1.0, 1.0, 0.85] } } else { [0.0, 0.0, 0.0, 0.3] }, LAYER_FLAT); } }
        if s.guard_t >= 0.0 { let parry = s.guard_t <= s.parry_t(); let c = if parry { GOLD } else { [0.85, 0.88, 0.9, 0.85] }; let (x, y, r) = (w * 0.5, h * 0.5 + 30.0 * k, 9.0 * k);
            u.quad([[x - r, y - r], [x + r, y - r], [x + r * 0.7, y + r * 0.4], [x - r * 0.7, y + r * 0.4]], [[0.0; 2]; 4], c, LAYER_FLAT); u.quad([[x - r * 0.7, y + r * 0.4], [x + r * 0.7, y + r * 0.4], [x, y + r * 1.3], [x, y + r * 1.3]], [[0.0; 2]; 4], c, LAYER_FLAT); }
        // Un siège : la solidité de ce que les brigands frappent (la herse, la muraille), en haut de l'écran.
        if let Some((name, f)) = s.siege_bar() { let (bw, bh, z) = (360.0 * k, 12.0 * k, 18.0 * k); let (x, y) = ((w - bw) * 0.5, 70.0 * k); let f = f.clamp(0.0, 1.0) as f32;
            let label = if f <= 0.0 { format!("{name} · tombée") } else { format!("{name} · {:.0} %", f * 100.0) };
            u.text(&label, (w - Ui::text_width(&label, z)) * 0.5, y - 24.0 * k, z, INK); u.rect(x - 3.0 * k, y - 3.0 * k, bw + 6.0 * k, bh + 6.0 * k, PANEL);
            u.rect(x, y, bw, bh, WELL); u.rect(x, y, bw * f, bh, if f > 0.5 { GOLD } else if f > 0.2 { [0.95, 0.55, 0.25, 1.0] } else { BAD }); }
        // Le boss qui vous combat : son nom, sa vie (rouge), et dessous sa garde, qui s'emplit depuis le milieu à chaque parade et se brise.
        if let Some((name, life, post, reel)) = s.boss_bar() { let (bw, bh, z) = (520.0 * k, 12.0 * k, 18.0 * k); let (x, y) = ((w - bw) * 0.5, (if s.siege_bar().is_some() { 132.0 } else { 70.0 }) * k);
            u.text(name, (w - Ui::text_width(name, z)) * 0.5, y - 24.0 * k, z, INK); u.rect(x - 3.0 * k, y - 3.0 * k, bw + 6.0 * k, bh + 6.0 * k, PANEL); u.rect(x, y, bw, bh, WELL); u.rect(x, y, bw * life as f32, bh, [0.78, 0.16, 0.12, 1.0]);
            let (pw, py) = (bw * 0.6, y + bh + 7.0 * k); let px = (w - pw) * 0.5; u.rect(px - 2.0 * k, py - 2.0 * k, pw + 4.0 * k, 6.0 * k + 4.0 * k, PANEL); u.rect(px, py, pw, 6.0 * k, WELL);
            let f = post as f32; let c: C = if reel { [1.0, 0.92, 0.55, 1.0] } else if f > 0.7 { [0.98, 0.55, 0.2, 1.0] } else { GOLD }; u.rect(w * 0.5 - pw * 0.5 * f, py, pw * f, 6.0 * k, c); }
        // Le réticule rougit quand il est sur un animal à portée.
        let ch = if s.prey.is_some() { [1.0, 0.5, 0.4, 1.0] } else { w1 }; let t = if s.prey.is_some() { 3.0 } else { 2.0 };
        u.rect(w * 0.5 - t * 0.5, h * 0.5 - 8.0, t, 16.0, ch); u.rect(w * 0.5 - 8.0, h * 0.5 - t * 0.5, 16.0, t, ch);
        // Accroupi : caché (personne ne vous traque alentour : un coup porté en traître frappe triple), ou repéré.
        if let Some(hid) = s.stealth() { let (lab, c) = if hid { ("Caché", [0.62, 0.86, 0.62, 0.9]) } else { ("Repéré", [1.0, 0.45, 0.35, 0.95]) }; let z = 14.0 * k; u.text(lab, (w - Ui::text_width(lab, z)) * 0.5, h * 0.5 + 18.0 * k, z, c); }
        let cell = 62.0 * k; let gap = 5.0 * k; let total = 9.0 * cell + 8.0 * gap; let (x0, y0) = ((w - total) * 0.5, h - cell - 16.0 * k);
        // Aethéria : la vigilance des gardes (la jauge d'Éther et la lame sont avec les rangées, au-dessus de la barre d'objets)
        if s.in_aetheria() {
            if let Some((sus, e)) = s.vigilance() { use alw_core::infiltration::Etat as E;
                let (lab, c) = match e { E::Alerte | E::Combat => ("ALERTE", [1.0, 0.3, 0.25, 1.0]), E::Recherche => ("La garde vous cherche", [1.0, 0.55, 0.3, 0.95]), E::Enquete => ("Un garde enquête", [1.0, 0.72, 0.3, 0.95]), _ => ("Un garde vous observe", [1.0, 0.9, 0.4, 0.9]) };
                let zz = 15.0 * k; let tw = Ui::text_width(lab, zz); u.text(lab, (w - tw) * 0.5, 54.0 * k, zz, c); let mw = 120.0 * k; u.rect((w - mw) * 0.5, 74.0 * k, mw, 4.0 * k, [0.1, 0.1, 0.1, 0.5]); u.rect((w - mw) * 0.5, 74.0 * k, mw * sus as f32, 4.0 * k, c); }
        }
        // le pouvoir d'Éther choisi, son coût et sa recharge (au-dessus de la barre d'objets, à gauche)
        if let Some((name, cost, cd)) = s.pouvoir_affiche() { let z = 14.0 * k; let lab = if cd > 0.0 { format!("{name} · {:.0} s", cd.ceil()) } else { format!("{name} · {cost:.0} (X)") };
            let c = if cd > 0.0 || s.aeth.ether < cost { [0.6, 0.7, 0.75, 0.85] } else { [0.55, 0.92, 1.0, 1.0] }; u.text(&lab, x0, y0 - z - 40.0 * k, z, c); }
        for i in 0..9.min(INV_SIZE) {
            let x = x0 + i as f32 * (cell + gap); let on = i == s.sel;
            u.panel([x, y0, cell, cell], k, if on { [1.0, 1.0, 1.0, 0.3] } else { [0.08, 0.1, 0.09, 0.55] });
            if on { let b = 2.0 * k; let g: C = [0.96, 0.84, 0.5, 1.0]; u.rect(x - b, y0 - b, cell + 2.0 * b, b, g); u.rect(x - b, y0 + cell, cell + 2.0 * b, b, g); u.rect(x - b, y0, b, cell, g); u.rect(x + cell, y0, b, cell, g); u.rect(x, y0 + cell - 3.0 * k, cell, 3.0 * k, [0.96, 0.84, 0.5, 0.5]); }
            if let Some(st) = s.inv[i] {
                u.icon(st.item, x + cell * 0.5, y0 + cell * 0.5, cell * 0.43);
                if let (Some(n), false) = (st.n, s.creative) { if n > 1 || def(st.item).is_some_and(|d| d.stack > 1) { let t = n.to_string(); let z = 17.0 * k; u.text(&t, x + cell - Ui::text_width(&t, z) - 5.0 * k, y0 + cell - z - 5.0 * k, z, w1); } }
                if let (Some(wv), false) = (s.wear_of(&st), s.creative) { if st.wear > 0 { let left = (1.0 - wv as f32).clamp(0.0, 1.0); let (bx, by, bw) = (x + 7.0 * k, y0 + cell - 7.0 * k, cell - 14.0 * k); u.rect(bx, by, bw, 3.0 * k, [0.0, 0.0, 0.0, 0.6]); u.rect(bx, by, bw * left, 3.0 * k, if left > 0.5 { ACCENT } else if left > 0.2 { GOLD } else { BAD }); } }
            }
        }
        if let Some(it) = s.held() { let z = 22.0 * k; u.text(it.label, (w - Ui::text_width(it.label, z)) * 0.5, y0 - z - 12.0 * k, z, w1); }
        if !s.creative {
            let o = needs::Opts { mode: menu.hud, reduce: menu.reduce, alt: menu.alt }; needs::row(&mut u, s, h, k, &o); needs::bars(&mut u, s, x0, y0, total, k, &o);
            if s.carried() > s.capacity() { u.text("Surchargé", 18.0 * k, h - 126.0 * k, 15.0 * k, BAD); }
            // le niveau de l'explorateur : une fine jauge d'expérience au-dessus de la barre d'objets, son niveau à gauche (et les points à dépenser)
            let (lv, into, need) = s.prog.level(); let pts = s.prog.points(); let (bx, by) = (x0, y0 - 9.0 * k); u.rect(bx, by, total, 4.0 * k, [0.0, 0.0, 0.0, 0.45]); u.rect(bx, by, total * (into / need) as f32, 4.0 * k, GOLD);
            let lab = if pts > 0 { format!("Niv. {lv} · {pts} point{} (K)", if pts > 1 { "s" } else { "" }) } else { format!("Niv. {lv}") }; let z = 15.0 * k; u.text(&lab, x0 - Ui::text_width(&lab, z) - 12.0 * k, y0 + cell * 0.5 - z * 0.65, z, if pts > 0 { GOLD } else { DIM });
            if menu.marker && s.dead.is_none() && !s.stashes.is_empty() { u.marker(s, w, k); }
            if let Some(p) = s.verrou_pos() { u.verrou(s, p, w, h, k, menu.fov()); }
        } else { let z = 18.0 * k; u.text("Mode créatif", 18.0 * k, h - 34.0 * k, z, w1); }
        if !info.is_empty() { let z = 16.0 * k; let bw = info.iter().fold(0.0f32, |a, l| a.max(Ui::text_width(l, z))); u.rect(10.0 * k, 10.0 * k, bw + 24.0 * k, info.len() as f32 * 22.0 * k + 14.0 * k, [0.0, 0.0, 0.0, 0.5]); for (i, l) in info.iter().enumerate() { u.text(l, 22.0 * k, 16.0 * k + i as f32 * 22.0 * k, z, INK); } }
        if s.dead.is_none() && !menu.open && !s.inv_open && s.town.talk.is_none() && s.map.anim <= 0.0 { u.minimap(s, w, k); }
        if menu.tips && !menu.open && info.is_empty() && s.dead.is_none() && !s.inv_open && s.town.talk.is_none() && s.map.anim <= 0.0 { u.hint(s, k); }
        if let (Some(v), None) = (s.marked_village(), &s.dead) { let c = [v.c[0] as f64 + 0.5, v.c[2] as f64 + 0.5]; u.pin(s, c, &v.name, [0.55, 0.75, 0.95, 0.9], w, k); }
        if s.dead.is_none() { for (c, name) in s.letter_targets() { u.pin(s, c, &format!("Lettre · {name}"), [0.95, 0.78, 0.36, 0.9], w, k); } }
        if s.dead.is_none() { if let Some((c, name)) = s.camp_pin() { u.pin(s, c, &name, [0.74, 0.56, 0.98, 0.95], w, k); } } // la campagne : Eldran, ou la ruine
        if !menu.open && s.dead.is_none() && !s.inv_open && s.map.anim <= 0.0 { u.quests(s, w, k); }
        // Le point de vue aperçu le plus proche qui reste à faire.
        if s.dead.is_none() { let me = s.player.p; if let Some((q, _)) = s.known_views(alw_core::panoramas::VIEW_PIN).into_iter().filter(|v| !v.1).min_by(|a, b| (a.0[0] - me[0]).hypot(a.0[2] - me[2]).total_cmp(&(b.0[0] - me[0]).hypot(b.0[2] - me[2]))) { u.pin(s, [q[0], q[2]], "Point de vue", [0.95, 0.78, 0.3, 0.9], w, k); } }
        // Le trésor marqué le plus proche, sur l'arc de la boussole.
        if s.dead.is_none() { let me = s.player.p; if let Some(t) = s.treasure_targets().into_iter().min_by(|a, b| (a[0] - me[0]).hypot(a[2] - me[2]).total_cmp(&(b[0] - me[0]).hypot(b[2] - me[2]))) { u.pin(s, [t[0], t[2]], "Trésor", [0.92, 0.25, 0.14, 0.95], w, k); } }
        // Eldran sous le réticule : on peut lui parler.
        if let Some(who) = s.aim_npc().filter(|_| s.town.talk.is_none() && !s.inv_open) { let t = match who { "nayra" => "Clic droit : parler à Nayra, la gardienne des mémoires", "thoren" => "Clic droit : parler à Thoren, le chef des montagnes", "lyra" => "Clic droit : parler à Lyra, l'exploratrice", "aren" => "Clic droit : parler à Aren", "vaelkar" => "Clic droit : parler à Vaelkar", _ => "Clic droit : parler à Eldran, l'érudit" }; let z = 17.0 * k; let tw = Ui::text_width(t, z); let r = [(w - tw) * 0.5 - 12.0 * k, h * 0.5 + 30.0 * k, tw + 24.0 * k, 30.0 * k]; u.panel(r, k, [0.05, 0.045, 0.06, 0.75]); u.text(t, (w - tw) * 0.5, r[1] + 5.0 * k, z, [0.95, 0.88, 0.7, 0.95]); }
        // Un villageois sous le réticule : on peut lui parler.
        if s.town.talk.is_none() && !s.inv_open { if let Some(f) = s.aim_folk().and_then(|i| s.town.folk.get(i)) { let t = format!("Clic droit : parler à {}{}", f.name, f.craft.and_then(alw_core::village::craftsman).map_or(String::new(), |c| format!(" ({})", c.name.to_lowercase()))); let z = 17.0 * k; u.text(&t, (w - Ui::text_width(&t, z)) * 0.5, h * 0.5 + 26.0 * k, z, w1); } }
        // La boîte des coins, montrée la main vide : sa taille et ce qu'on peut en faire.
        if s.town.talk.is_none() && !s.inv_open { if let Some((lo, hi)) = s.select_box() { let t = format!("Boîte {} x {} x {}  ·  /remplir  /vider  /murs  /sol  /copier  /oublier", hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1); let z = 16.0 * k; u.text(&t, (w - Ui::text_width(&t, z)) * 0.5, h * 0.5 + 48.0 * k, z, w1); } }
        if s.town.journal && s.town.talk.is_none() && !s.inv_open { u.journal(s, w, h); }
        if s.town.talk.is_some() { u.dialog(s, w, h, mouse); }
        if s.inv_open { u.inventory(s, w, h, mouse); }
        if s.prog.open && !s.inv_open { u.skill_tree(s, w, h, mouse); }
        u.big_map(s, w, h, k);
        if s.camp.book && s.dead.is_none() && !s.inv_open && !s.map.open { u.camp_journal(s, w, h, menu.reduce); }
        if let Some(d) = &s.dead { u.death(s, d, w, h, k, mouse); }
        if menu.open { u.menu(menu, w, h, mouse); }
        if let Some(m) = msg { u.notice(m, w, h * 0.16, 20.0 * k, w1); }
        // Le chat des commandes, en bas à gauche, au-dessus de la barre d'objets.
        if let Some(c) = &s.chat { let z = 20.0 * k; let line = format!("{c}_"); let (x, y) = (16.0 * k, h - 150.0 * k); let tw = Ui::text_width(&line, z).max(360.0 * k);
            u.rect(x - 8.0 * k, y - 6.0 * k, tw + 16.0 * k, z + 12.0 * k, [0.0, 0.0, 0.0, 0.62]); u.text(&line, x, y, z, w1);
            let hint = "Entrée : valider · Échap : fermer · /aide"; u.text(hint, x, y - 24.0 * k, 14.0 * k, [0.8, 0.8, 0.8, 0.9]); }
        let _ = (u.w, u.h); u
    }
}

/// L'allure de chaque atelier : son nom, son image, le verbe de son bouton, ce qu'on y fait, la couleur de sa jauge.
fn station_look(st: Station) -> (&'static str, &'static str, &'static str, &'static str, C) {
    match st {
        Station::Bench => ("Établi", "workbench", "Assembler", "On scie, on cloue", [0.78, 0.58, 0.32, 1.0]),
        Station::Anvil => ("Enclume", "anvil", "Forger", "On bat le métal", [0.85, 0.85, 0.9, 1.0]),
        Station::Furnace => ("Four", "furnace", "Fondre", "Le four ronfle", [1.0, 0.55, 0.15, 1.0]),
        Station::Mason => ("Atelier de taille", "mason_bench", "Tailler", "On taille la pierre", [0.72, 0.72, 0.68, 1.0]),
        Station::Fire => ("Feu de camp", "campfire", "Cuire", "Ça cuit doucement", [0.95, 0.42, 0.12, 1.0]),
        Station::Hand => ("Recettes", "workbench", "Fabriquer", "On fabrique", ACCENT),
    }
}
/// La teinte du panneau d'un atelier : le bois de l'établi, le fer de l'enclume, la braise du four, la pierre du tailleur.
fn station_tint(st: Station) -> C { match st { Station::Bench => [0.13, 0.095, 0.06, 0.95], Station::Anvil => [0.07, 0.075, 0.085, 0.95], Station::Furnace => [0.14, 0.07, 0.04, 0.95], Station::Mason => [0.1, 0.1, 0.095, 0.95], Station::Fire => [0.13, 0.07, 0.045, 0.95], Station::Hand => PANEL } }

/// La taille d'une case de la grande carte à l'écran, en pixels (pour faire glisser la carte à la souris).
pub fn map_px(h: f32) -> f32 { 6.0 * scale(h) }

/// Le fond des cases d'ouvrage de chaque atelier : niche de bois, de tôle, de brique, de cendre, de pierre.
fn station_well(st: Station) -> C { match st { Station::Bench => [0.05, 0.03, 0.01, 0.5], Station::Anvil => [0.0, 0.0, 0.02, 0.55], Station::Furnace => [0.08, 0.02, 0.0, 0.55], Station::Mason => [0.03, 0.03, 0.03, 0.5], Station::Fire => [0.0, 0.0, 0.03, 0.5], Station::Hand => WELL } }
