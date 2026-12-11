//! Le siège de l'Éternité et le dernier adversaire (Aethéria, acte VII, quêtes 29 et 30).
//!
//! Le palais de l'Éternité : un grand corps à arcades (u de -45 à 45, w de -37 à 25 en local), la grande salle au rez-de-
//! chaussée (sol à y 63), le trône au nord (0, 64, -23). Le palais est tenu par la faction du dernier adversaire (celui de
//! la faction choisie ; pour le Conseil, ce sont les Gardiens de Kaelos qui s'en sont emparés). Cinq chemins y mènent :
//! - l'entrée principale, au sud : une herse et sa garde (six, deux de moins quand on tient le quartier industriel et ses
//!   automates) ; la herse se lève quand la garde est tombée ;
//! - les souterrains : une trappe sur le parvis, à l'ouest, une échelle, un tunnel sous la façade, une échelle qui remonte
//!   dans la salle par une trappe (deux gardes dans le tunnel) ;
//! - les toits : une échelle sur la façade sud, à l'est ; la terrasse du toit (deux tireurs) ; une trappe et une échelle
//!   qui descendent dans la salle ;
//! - la galerie technique : la porte de service de l'est (des barreaux d'alliage), qu'ouvre le panneau d'accès d'AION si
//!   l'on y a ses entrées (les clés d'AION confiées aux habitants, ou les quartiers savant ou industriel tenus) ;
//! - les ambassades : la porte de l'ouest, qu'on vous ouvre si l'on vous y reçoit (le quartier du gouvernement tenu, ou
//!   l'estime de la faction du palais).
//! Dans la salle, le dernier adversaire, chacun avec sa manière de se battre :
//! - Kaelos (les Gardiens) : il appelle sa garde rapprochée, lève un bouclier (la Foudre le brise) ;
//! - Seraphis (le Conseil) : deux piliers d'or le rendent intouchable tant qu'ils tiennent (les briser : à la main, à la
//!   Foudre) ; ils se reforment ; il appelle la garde du Conseil ;
//! - Elara (le Savoir) : elle tire à distance et pose des tourelles de cristal qui tirent à vue (les briser) ;
//! - Lysandra (les Transcendants) : elle vole, vous soulève et vous projette, ouvre des orbes du Néant sous vos pas et se
//!   déplace d'un bond à travers la salle.
//! À bout de forces, il se rend : à genoux devant le trône. On décide de son sort (l'épargner, l'emprisonner si l'on tient la
//! caserne et ses cachots, l'exiler si les routes ou la Citadelle l'accueillent, le tuer). Puis la faction victorieuse prend
//! toute la cité : chaque quartier, et les bannières du palais, à ses couleurs.
use crate::aetheria::world;
use crate::blocks::{by_name, Id, BLOCKS};
use crate::guerre::{DE, FACTIONS, SECTEURS};
use crate::hostile::Ai;
use crate::player::Voxels;
use crate::session::Session;

/// Les espèces du dernier adversaire, par faction (Orvann n'est jamais le dernier adversaire).
pub const BOSS: [&str; 5] = ["boss_seraphis", "boss_elara", "boss_kaelos", "", "boss_lysandra"];
/// Les chemins du palais (les drapeaux aeth_route_<id>).
pub const ROUTES: [&str; 5] = ["principale", "souterrains", "toits", "galerie", "ambassade"];
/// Il se rend à cette part de ses forces.
pub const REDDITION: f64 = 0.1;
/// Garde de la porte principale ; tourelle d'Elara : portée, intervalle, dégâts ; ses tourelles au plus ; le bouclier de
/// Kaelos : intervalle, durée ; les piliers de Seraphis se reforment au bout de (s).
pub const GARDE: usize = 6; pub const TOURELLE: (f64, f64, f64) = (16.0, 2.6, 6.0); pub const TOURELLES: usize = 3; pub const BOUCLIER: (f64, f64) = (14.0, 4.0); pub const PILIERS: f64 = 20.0;
const G_ROUTE: u32 = 98_000; const G_ESCORTE: u32 = 98_100;

#[derive(Clone, Debug, Default)]
pub struct Siege { /** les gardes des chemins sont là */ pub gardes: bool, /** le dernier chemin approché */ pub route: Option<usize>,
    /** le duel : commencé, les PV que ses blessures retrouvent, le temps */ pub duel: bool, pub garde: f64, pub t: f64,
    /** les cadences : appel de la garde, bouclier, bond, soulèvement, orbes, tourelle */ cd: [f64; 6], pub bouclier: f64,
    /** les piliers de Seraphis : brisés depuis (s), 0 debout */ pub piliers: [f64; 2], /** les tourelles d'Elara : où, avant le prochain tir */ pub tourelles: Vec<([i32; 3], f64)>,
    /** les orbes du Néant de Lysandra : où, leur temps (négatif : ils s'annoncent) */ pub orbes: Vec<([f64; 3], f64)>, /** le trait d'un tir (temps, d'où, où) */ pub trait_: Option<(f64, [f64; 3], [f64; 3])> }

fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }
fn nom(b: Option<Id>) -> &'static str { b.map_or("", |b| BLOCKS[b as usize].name) }
fn centre(q: [i32; 3]) -> [f64; 3] { let w = world(q); [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5] }
fn d2(a: [f64; 3], b: [f64; 3]) -> f64 { (a[0] - b[0]).hypot(a[2] - b[2]) }

/// Un point du palais, dans le repère de son modèle (`aeth_palais.rs` : u d'ouest en est, w du fond à la façade, v la
/// hauteur au-dessus du parvis), en coordonnées locales.
fn pal(u: i32, v: i32, w: i32) -> [i32; 3] { crate::aetheria::palais(u, v, w) }
/// Le niveau du parvis (on y marche) ; le rez-de-chaussée du palais est trois blocs plus haut.
pub const SOL: i32 = 63;
/// La salle du trône (ses coins intérieurs, depuis le sol même).
pub fn salle() -> ([i32; 3], [i32; 3]) { (pal(-17, 2, 2), pal(17, 26, 21)) }
/// Le trône ; où se tient le vaincu (au pied de l'estrade).
pub fn trone() -> [i32; 3] { pal(0, 6, 3) }
pub fn genoux() -> [i32; 3] { pal(0, 3, 10) }
/// La herse de l'entrée principale (ses cases : toute la baie de la grande porte), la garde au bas du grand escalier.
pub fn herse() -> Vec<[i32; 3]> { (-4..=4).flat_map(|u| (3..=12).map(move |v| pal(u, v, 67))).collect() }
pub fn marches() -> [i32; 3] { pal(0, 0, 74) }
/// Les souterrains : la trappe du parvis (dans le jardin ouest ; un tunnel mène aux celliers du sous-sol), et la trappe
/// de l'armurerie de la garde (une échelle monte des cellules du sous-sol), le chemin le plus court vers la salle du trône.
pub fn trappe_parvis() -> [i32; 3] { pal(-40, -1, 72) } pub fn trappe_salle() -> [i32; 3] { pal(-42, 2, 15) }
/// Le tunnel : son sol (le bloc), sa case du milieu.
pub fn tunnel() -> [i32; 3] { pal(-40, -4, 68) }
/// Les toits : le pied de l'échelle de la façade (côté est), la trappe du toit (elle descend dans la chambre royale).
pub fn echelle_toit() -> [i32; 3] { pal(35, 0, 68) } pub fn trappe_toit() -> [i32; 3] { pal(30, 32, 60) }
/// La galerie technique (la porte de service, à l'est) et son panneau ; la porte des ambassades (à l'ouest) : des
/// barreaux d'alliage, posés par le palais lui-même.
pub fn porte_service() -> Vec<[i32; 3]> { (3..=5).flat_map(|v| [pal(45, v, 30), pal(45, v, 31)]).collect() } pub fn panneau() -> [i32; 3] { pal(46, 1, 33) }
pub fn porte_ambassade() -> Vec<[i32; 3]> { (3..=5).flat_map(|v| [pal(-45, v, 56), pal(-45, v, 57)]).collect() }
/// Les piliers d'or de Seraphis (de part et d'autre de l'allée, devant l'estrade).
pub fn piliers() -> [[i32; 3]; 2] { [pal(-6, 3, 13), pal(6, 3, 13)] }

/// Les chemins du palais, dans le plan de la cité (après le palais) : la trappe du parvis et le tunnel jusqu'aux celliers,
/// l'échelle de la façade jusqu'au toit, la trappe du toit ouverte (les portes latérales, leurs marches et le panneau
/// d'accès sont ceux du palais).
pub fn bati_palais(put: &mut dyn FnMut([i32; 3], [i32; 3], &str)) {
    let one = |put: &mut dyn FnMut([i32; 3], [i32; 3], &str), q: [i32; 3], n: &str| put(q, q, n);
    // le souterrain : la trappe dans le jardin ouest, l'échelle, le tunnel (trois de large) vers le nord, sous la façade,
    // jusqu'au mur sud des celliers (w 64)
    let a = trappe_parvis(); let f = tunnel()[1] - 1; let (n0, n1) = (pal(-41, 0, 64), pal(-39, 0, 72));
    put([n0[0], f + 1, n0[2]], [n1[0], f + 3, n1[2]], "air"); put([n0[0], f, n0[2]], [n1[0], f, n1[2]], "stone_bricks"); put([n0[0], f + 4, n0[2] + 1], [n1[0], f + 4, n1[2]], "stone_bricks");
    for y in f + 1..a[1] { one(put, [a[0], y, a[2]], "ladder"); } one(put, a, "trapdoor_open");
    one(put, [a[0] - 1, f + 3, a[2] - 4], "lantern");
    // les toits : l'échelle contre la façade sud, du parvis au toit (un balustre de moins, en haut, pour passer)
    let e = echelle_toit(); let haut = pal(0, 33, 0)[1]; for y in e[1]..=haut { one(put, [e[0], y, e[2]], "ladder"); } one(put, [e[0], haut, e[2] - 1], "air");
    one(put, trappe_toit(), "trapdoor_open");
}

impl Session {
    /// Le dernier adversaire : la faction (son index), s'il y a une faction choisie.
    pub fn adversaire(&self) -> Option<usize> { self.faction_choisie().map(|f| FACTIONS[f].5) }
    fn boss_ici(&self) -> Option<usize> { let sp = self.adversaire().and_then(|a| crate::hostile::species(BOSS[a]))?; self.horde.foes.iter().position(|f| f.sp == sp && f.dead == 0.0) }
    fn dans_salle(&self, me: [f64; 3]) -> bool { let (a, b) = salle(); let (a, b) = (world(a), world(b)); (0..3).all(|i| me[i] >= a[i] as f64 && me[i] <= b[i] as f64 + 1.0) }
    fn gardes_de(&mut self, autour: [f64; 3], n: usize, g: u32, tir: bool) {
        let (Some(a), b) = (crate::hostile::species(crate::guerre::PARTISAN), crate::hostile::species(crate::guerre::TIREUR)) else { return };
        for j in 0..n { let t = j as f64 / n.max(1) as f64 * std::f64::consts::TAU; let sp = if tir || j % 3 == 2 { b.unwrap_or(a) } else { a };
            let (x, z) = (autour[0] + t.cos() * 1.8, autour[2] + t.sin() * 1.8); let (x, z) = if self.world.get(x.floor() as i32, autour[1].floor() as i32, z.floor() as i32) == Some(0) { (x, z) } else { (autour[0], autour[2]) };
            let i = self.horde.put(sp, [x, autour[1], z], t, false); let f = &mut self.horde.foes[i]; f.group = g; f.kept = true; }
    }
    fn vivants_siege(&self, g: u32) -> usize { self.horde.foes.iter().filter(|f| f.group == g && f.dead == 0.0).count() }

    /// Chaque image, dans Aethéria.
    pub fn siege_tick(&mut self, dt: f64) {
        let q29 = self.quest_state("a2_29"); let q30 = self.quest_state("a2_30"); if !(q29.active() || q30.active()) && !self.flag("aeth_sort_decide") { return; }
        let Some(adv) = self.adversaire() else { return }; let me = self.player.p; let front = centre(marches());
        if self.flag("aeth_sort_decide") { self.victoire_tick(); return; }
        if d2(me, front) > 140.0 { return; }
        if q29.active() { self.chemins_tick(adv, me); }
        if q30.active() { self.duel_tick(adv, dt, me); }
    }

    fn chemins_tick(&mut self, adv: usize, me: [f64; 3]) {
        let moi = self.faction_choisie().unwrap_or(0); let front = centre(marches());
        if !self.flag("aeth_siege_annonce") { self.camp.flags.insert("aeth_siege_annonce".into()); self.dirty = true;
            self.notes.push(format!("Le palais de l'Éternité est aux mains {}{}. Cinq chemins : la grande porte et sa herse, la trappe des souterrains sur le parvis (à l'ouest), l'échelle des toits (sur la façade, à l'est), la porte de service de la galerie technique (à l'est), la porte des ambassades (à l'ouest).", DE[adv], if moi == 0 { " : Kaelos en a profité pour s'en emparer" } else { "" })); }
        // la herse : posée tant que la garde tient
        let h = herse(); let h0 = world(h[0]); let porte_ouverte = self.flag("aeth_herse_levee");
        if !porte_ouverte && self.world.get(h0[0], h0[1], h0[2]) == Some(0) { let v: Vec<(i32, i32, i32, Id)> = h.iter().map(|q| world(*q)).filter(|q| self.world.get(q[0], q[1], q[2]) == Some(0)).map(|q| (q[0], q[1], q[2], id("iron_bars"))).collect(); self.world.edit_many(&v); self.dirty = true; }
        // les gardes des chemins, à l'approche
        if !self.aeth.siege.gardes && d2(me, front) < 45.0 { self.aeth.siege.gardes = true; let n = if self.flag("aeth_pris_industriel") { GARDE - 2 } else { GARDE };
            self.gardes_de(front, n, G_ROUTE, false); let t = centre(tunnel()); self.gardes_de(t, 2, G_ROUTE + 1, false); let r = centre(pal(30, 33, 56)); self.gardes_de(r, 2, G_ROUTE + 2, true);
            if self.flag("aeth_pris_industriel") { self.notes.push("Vos automates de l'industrie occupent une partie de la garde de la grande porte : deux gardes de moins.".into()); } }
        if self.aeth.siege.gardes && !porte_ouverte && self.vivants_siege(G_ROUTE) == 0 { self.camp.flags.insert("aeth_herse_levee".into()); let v: Vec<(i32, i32, i32, Id)> = h.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).filter(|x| nom(self.world.get(x.0, x.1, x.2)) == "iron_bars").collect(); self.world.edit_many(&v); self.dirty = true;
            self.notes.push("La garde de la grande porte est tombée : vos partisans lèvent la herse.".into()); }
        // la galerie technique : le panneau d'accès d'AION
        let pn = world(panneau()); if nom(self.world.get(pn[0], pn[1], pn[2])).starts_with("lever_on") && !self.flag("aeth_galerie_ouverte") {
            if self.flag("aeth_aion_habitants") || self.flag("aeth_pris_scientifique") || self.flag("aeth_pris_industriel") { self.camp.flags.insert("aeth_galerie_ouverte".into());
                let v: Vec<(i32, i32, i32, Id)> = porte_service().iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&v); self.dirty = true;
                self.notes.push(if self.flag("aeth_aion_habitants") { "Le panneau reconnaît votre clé : « Accès accordé. » AION ouvre la porte de service de la galerie technique.".into() } else { "Les codes des ateliers et des laboratoires que vous tenez passent : la porte de service de la galerie technique s'ouvre.".into() }); }
            else { self.world.edit(pn[0], pn[1], pn[2], id("lever")); self.notes.push("« Accès refusé. » Il faudrait une clé d'AION, ou les codes des quartiers savant ou industriel.".into()); } }
        // les ambassades : on vous ouvre, ou non
        let am = centre(porte_ambassade()[0]); if !self.flag("aeth_ambassade_ouverte") && d2(me, am) < 4.0 && (me[1] - am[1]).abs() < 3.0 {
            if self.flag("aeth_pris_gouvernemental") || self.reputation(adv) >= crate::guerre::ESTIME { self.camp.flags.insert("aeth_ambassade_ouverte".into());
                let v: Vec<(i32, i32, i32, Id)> = porte_ambassade().iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&v); self.dirty = true;
                self.notes.push("Un huissier entrouvre la porte des ambassades, regarde à droite, à gauche, et s'efface : « On vous attend, au fond de la salle. »".into()); }
            else if !self.flag("aeth_ambassade_refus") { self.camp.flags.insert("aeth_ambassade_refus".into()); self.notes.push("La porte des ambassades reste close : personne, au palais, ne vous y recevra (il faudrait tenir le quartier du gouvernement, ou l'estime de ceux qui tiennent le palais).".into()); } }
        // par où l'on entre
        let pres = |q: [i32; 3], r: f64| { let c = centre(q); d2(me, c) < r && (me[1] - c[1]).abs() < 4.0 };
        let r = if pres(herse()[3], 4.0) { Some(0) } else if pres(trappe_salle(), 3.0) || pres(trappe_parvis(), 3.0) { Some(1) } else if pres(trappe_toit(), 3.0) || pres(echelle_toit(), 2.5) { Some(2) } else if pres(porte_service()[0], 3.0) { Some(3) } else if pres(porte_ambassade()[0], 3.0) { Some(4) } else { None };
        if r.is_some() { self.aeth.siege.route = r; }
        if self.dans_salle(me) && !self.flag("aeth_palais_pris") { let r = self.aeth.siege.route.unwrap_or(0); self.camp.flags.insert("aeth_palais_pris".into()); self.camp.flags.insert(format!("aeth_route_{}", ROUTES[r])); self.dirty = true;
            self.notes.push(format!("Vous voilà dans la salle du trône, par {}. Au fond, devant le trône, on vous attend.", ["la grande porte", "les souterrains", "les toits", "la galerie technique", "les ambassades"][r])); }
    }

    fn duel_tick(&mut self, adv: usize, dt: f64, me: [f64; 3]) {
        if self.flag("aeth_dernier_vaincu") { return; } let chef = FACTIONS[adv].1;
        let Some(sp) = crate::hostile::species(BOSS[adv]) else { return };
        // un coup qui l'abat : s'il est protégé (bouclier, piliers), il se relève ; sinon, il se rend
        if self.aeth.siege.duel { let protege = self.aeth.siege.bouclier > 0.0 || (adv == 0 && self.aeth.siege.piliers.iter().any(|x| *x == 0.0)); let g = self.aeth.siege.garde;
            if let Some(f) = self.horde.foes.iter_mut().find(|f| f.sp == sp && f.dead > 0.0 && f.dead < 0.5) { if protege { f.dead = 0.0; f.hp = g.min(f.max); f.state = Ai::Poursuite; } else { self.reddition(adv); return; } } }
        let i = self.boss_ici();
        // l'entrée en scène, la remise à zéro (mort, sortie)
        let Some(i) = i else {
            if self.aeth.siege.duel { self.aeth.siege.duel = false; self.fin_duel(); }
            if self.dans_salle(me) && self.dead.is_none() { let at = centre(genoux()); let beni = if self.flag("aeth_pris_religieux") { 0.85 } else { 1.0 }; let k = self.horde.put(sp, at, 3.14, true); let f = &mut self.horde.foes[k]; f.kept = true; f.hp *= 2.0 * beni; f.max = f.hp; f.alert = 1.0; f.seen = Some(me); f.state = Ai::Poursuite;
                let s = &mut self.aeth.siege; s.duel = true; s.garde = f64::MAX; s.t = 0.0; s.cd = [6.0, 9.0, 8.0, 7.0, 4.0, 5.0]; s.bouclier = 0.0; s.piliers = [0.0; 2]; self.camp.npcs.remove(chef); self.dirty = true;
                if adv == 0 { for q in piliers() { let w = world(q); self.world.edit_many(&[(w[0], w[1], w[2], id("aether_carved")), (w[0], w[1] + 1, w[2], id("crystal_white")), (w[0], w[1] + 2, w[2], id("crystal_white"))]); } }
                self.notes.push(match adv { 0 => "Seraphis se lève du trône. « Trois siècles de lois, et vous voudriez les jeter aux chiens ? » Deux piliers d'or s'allument de part et d'autre : tant qu'ils tiennent, rien ne le touche.",
                    1 => "Elara recule derrière une console. « Je n'ai jamais voulu me battre. Mais je ne vous laisserai pas livrer le Puits aux fous. » Des tourelles de cristal se déplient du sol.",
                    2 => "Kaelos dégaine. « Vous avez choisi le désordre. Je vais vous montrer ce qu'il coûte. » Sa garde rapprochée se range derrière lui.",
                    _ => "Lysandra s'élève au-dessus du trône, les cheveux dressés par l'Éther. « Vous avez senti la pesanteur céder, dans l'anomalie. Voyons si vous savez tomber. »" }.into()); }
            return; };
        if !self.dans_salle(me) || self.dead.is_some() { self.horde.foes.retain(|f| f.sp != sp && f.group != G_ESCORTE); self.aeth.siege.duel = false; self.fin_duel(); return; }
        self.aeth.siege.t += dt; let b = self.horde.foes[i].p; let poitrine = [b[0], b[1] + 1.5, b[2]];
        let eclair = self.aeth.pouvoirs.eclair.filter(|(_, _, t)| *t > 0.25).map(|(_, e, _)| e);
        for c in self.aeth.siege.cd.iter_mut() { *c -= dt; }
        // ce qui le protège : le bouclier de Kaelos, les piliers de Seraphis
        let mut protege = self.aeth.siege.bouclier > 0.0;
        match adv {
            2 => { // Kaelos : la garde rapprochée, le bouclier
                if self.aeth.siege.cd[0] <= 0.0 { self.aeth.siege.cd[0] = 12.0; if self.vivants_siege(G_ESCORTE) < 3 { self.gardes_de(poitrine, 2, G_ESCORTE, false); self.notes.push("« À moi, la garde ! » Deux Gardiens accourent.".into()); } }
                if self.aeth.siege.bouclier > 0.0 { self.aeth.siege.bouclier -= dt; if eclair.is_some_and(|e| ((e[0] - poitrine[0]).powi(2) + (e[1] - poitrine[1]).powi(2) + (e[2] - poitrine[2]).powi(2)).sqrt() < 2.0) { self.aeth.siege.bouclier = 0.0; self.notes.push("La Foudre fend le bouclier de Kaelos !".into()); } }
                else if self.aeth.siege.cd[1] <= 0.0 { self.aeth.siege.cd[1] = BOUCLIER.0; self.aeth.siege.bouclier = BOUCLIER.1; self.aeth.siege.garde = self.horde.foes[i].hp; protege = true; self.notes.push("Kaelos s'abrite derrière son grand bouclier (la Foudre le brise).".into()); } }
            0 => { // Seraphis : les piliers d'or ; la garde du Conseil
                for k in 0..2 { let q = world(piliers()[k]); let c = [q[0] as f64 + 0.5, q[1] as f64 + 1.5, q[2] as f64 + 0.5];
                    if self.aeth.siege.piliers[k] == 0.0 { let brise = nom(self.world.get(q[0], q[1] + 1, q[2])) != "crystal_white" || eclair.is_some_and(|e| ((e[0] - c[0]).powi(2) + (e[1] - c[1]).powi(2) + (e[2] - c[2]).powi(2)).sqrt() < 1.8);
                        if brise { self.aeth.siege.piliers[k] = 1e-3; self.world.edit_many(&[(q[0], q[1] + 1, q[2], 0), (q[0], q[1] + 2, q[2], 0)]); self.sound.thump(c); self.notes.push(format!("Un pilier d'or vole en éclats{}", if self.aeth.siege.piliers.iter().all(|x| *x > 0.0) { " : Seraphis n'est plus protégé !" } else { "." })); } }
                    else { self.aeth.siege.piliers[k] += dt; if self.aeth.siege.piliers[k] > PILIERS { self.aeth.siege.piliers[k] = 0.0; self.world.edit_many(&[(q[0], q[1] + 1, q[2], id("crystal_white")), (q[0], q[1] + 2, q[2], id("crystal_white"))]); self.notes.push("Un pilier d'or se reforme.".into()); } } }
                if self.aeth.siege.piliers.iter().any(|x| *x == 0.0) { protege = true; }
                if self.aeth.siege.cd[0] <= 0.0 { self.aeth.siege.cd[0] = 16.0; if self.vivants_siege(G_ESCORTE) < 2 { self.gardes_de(poitrine, 2, G_ESCORTE, false); self.notes.push("« Garde du Conseil ! » Deux gardes en blanc et or entrent par les arcades.".into()); } } }
            1 => { // Elara : les tourelles de cristal
                if self.aeth.siege.cd[5] <= 0.0 { self.aeth.siege.cd[5] = 10.0; if self.aeth.siege.tourelles.len() < TOURELLES { let a = self.aeth.siege.t * 1.7; let c = [me[0] + a.cos() * 6.0, me[1], me[2] + a.sin() * 6.0]; let q = [c[0].floor() as i32, me[1].floor() as i32, c[2].floor() as i32];
                    if self.world.get(q[0], q[1], q[2]) == Some(0) && self.world.get(q[0], q[1] - 1, q[2]).is_some_and(|b| b != 0) { self.world.edit(q[0], q[1], q[2], id("crystal_blue")); self.aeth.siege.tourelles.push((q, 1.5)); self.notes.push("Une tourelle de cristal se déplie du sol (brisez-la).".into()); } } }
                let eye = [me[0], me[1] + 1.4, me[2]]; let mut garde = Vec::new();
                for (q, cd) in self.aeth.siege.tourelles.clone() { if nom(self.world.get(q[0], q[1], q[2])) != "crystal_blue" || eclair.is_some_and(|e| d2(e, [q[0] as f64 + 0.5, 0.0, q[2] as f64 + 0.5]) < 1.4) { self.world.edit(q[0], q[1], q[2], 0); continue; }
                    let o = [q[0] as f64 + 0.5, q[1] as f64 + 0.5, q[2] as f64 + 0.5]; let cd = cd - dt;
                    if cd <= 0.0 { let vue = ((eye[0] - o[0]).powi(2) + (eye[1] - o[1]).powi(2) + (eye[2] - o[2]).powi(2)).sqrt() < TOURELLE.0 && self.vue_libre(o, eye); if vue { self.aeth.siege.trait_ = Some((self.elapsed, o, eye)); self.harm(TOURELLE.2, "Une tourelle d'Elara", true); } garde.push((q, TOURELLE.1)); } else { garde.push((q, cd)); } }
                self.aeth.siege.tourelles = garde; }
            _ => { // Lysandra : soulèvement, orbes du Néant, bond
                if self.aeth.siege.cd[3] <= 0.0 { self.aeth.siege.cd[3] = 8.0; let (dx, dz) = (me[0] - b[0], me[2] - b[2]); let l = dx.hypot(dz).max(0.5); if !self.creative && !self.player.fly { self.player.v = [dx / l * 6.0, 9.5, dz / l * 6.0]; self.player.ground = false; } self.notes.push("Lysandra lève la main : la pesanteur vous lâche, puis vous rattrape.".into()); }
                if self.aeth.siege.cd[4] <= 0.0 { self.aeth.siege.cd[4] = 4.5; self.aeth.siege.orbes.push((me, -1.0)); }
                let mut mal = 0.0; for o in self.aeth.siege.orbes.iter_mut() { o.1 += dt; if o.1 > 0.0 && d2(me, o.0) < 1.8 && (me[1] - o.0[1]).abs() < 2.5 { mal += 6.0 * dt; } } self.aeth.siege.orbes.retain(|o| o.1 < 5.0); if mal > 0.0 { self.harm(mal, "Un orbe du Néant", false); }
                if self.aeth.siege.cd[2] <= 0.0 { self.aeth.siege.cd[2] = 10.0; let a = self.aeth.siege.t * 2.3; let c = centre(pal((a.cos() * 7.0) as i32, 3, 12 + (a.sin() * 6.0) as i32)); let f = &mut self.horde.foes[i]; f.p = [c[0], c[1] + 2.0, c[2]]; self.notes.push("Lysandra se dissout et reparaît à l'autre bout de la salle.".into()); } }
        }
        if let Some((t, _, _)) = self.aeth.siege.trait_ { if self.elapsed - t > 0.25 { self.aeth.siege.trait_ = None; } }
        // les blessures se referment tant qu'il est protégé ; un coup mortel ne l'achève pas : il se rend
        { let s = &mut self.aeth.siege; let f = &mut self.horde.foes[i]; if protege { if f.hp < s.garde { f.hp = s.garde.min(f.max); } } else { s.garde = f.hp; } }
        let (hp, max) = (self.horde.foes[i].hp, self.horde.foes[i].max);
        if hp <= max * REDDITION { self.reddition(adv); }
    }
    fn fin_duel(&mut self) {
        for q in piliers() { let w = world(q); for y in 1..=2 { if nom(self.world.get(w[0], w[1] + y, w[2])) == "crystal_white" { self.world.edit(w[0], w[1] + y, w[2], 0); } } }
        for (q, _) in std::mem::take(&mut self.aeth.siege.tourelles) { self.world.edit(q[0], q[1], q[2], 0); } self.aeth.siege.orbes.clear(); self.aeth.siege.bouclier = 0.0;
        if let Some(a) = self.adversaire() { if !self.flag("aeth_dernier_vaincu") { let c = FACTIONS[a].1; let w = world(trone()); self.camp.npcs.insert(c.into(), crate::campagne::Npc { at: [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5], fixed: true, village: None }); } }
    }
    /// Le dernier adversaire se rend : à genoux devant le trône, il attend qu'on décide de son sort.
    fn reddition(&mut self, adv: usize) {
        let sp = crate::hostile::species(BOSS[adv]); self.horde.foes.retain(|f| Some(f.sp) != sp && f.group != G_ESCORTE); self.aeth.siege.duel = false; self.fin_duel();
        let chef = FACTIONS[adv].1; let w = world(genoux()); self.camp.npcs.insert(chef.into(), crate::campagne::Npc { at: [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5], fixed: true, village: None });
        self.camp.flags.insert("aeth_dernier_vaincu".into()); self.camp.flags.insert(format!("aeth_vaincu_{chef}")); self.dirty = true; self.sound.pickup();
        // ce qu'on peut faire de lui dépend de ce qu'on tient
        let moi = self.faction_choisie().unwrap_or(0);
        if (0..7).any(|k| SECTEURS[k].0 == "militaire" && self.tenu_par(k) == moi) { self.camp.flags.insert("aeth_prison_dispo".into()); }
        if self.flag("aeth_pris_commercial") || self.flag("aeth_mission_seraphis_rendue") { self.camp.flags.insert("aeth_exil_dispo".into()); }
        self.notes.push(format!("{} lâche son arme et tombe à genoux devant le trône. « C'est fini. Faites ce que vous avez à faire. »", crate::recit::book().perso(chef).map_or(chef, |p| p.name.as_str())));
    }
    /// Après la décision : la faction victorieuse prend toute la cité (une fois), et les bannières du palais prennent ses
    /// couleurs (quand ses blocs sont chargés).
    fn victoire_tick(&mut self) {
        let Some(moi) = self.faction_choisie() else { return };
        if !self.flag("aeth_victoire") { self.camp.flags.insert("aeth_victoire".into()); self.camp.flags.insert(format!("aeth_vainqueur_{}", FACTIONS[moi].0)); self.dirty = true;
            for k in 0..7 { self.camp.rel.insert(format!("secteur_{}", SECTEURS[k].0), moi as i32); }
            if let Some(a) = self.adversaire() { let c = FACTIONS[a].1; if self.flag("aeth_sort_tue") || self.flag("aeth_sort_exil") || self.flag("aeth_sort_prison") { self.camp.npcs.remove(c); } }
            self.notes.push(format!("Sur la plus haute tour du palais, la bannière {} monte. Les autres descendent, une à une, dans toute la ville. Aethéria a un nouveau gouvernement.", DE[moi])); }
        // (on repeint ce qui est chargé, toutes les trois secondes, jusqu'à ce que tout le palais l'ait été)
        if self.flag("aeth_palais_couleurs") { return; } let me = self.player.p; if d2(me, centre(trone())) > 90.0 { return; }
        self.aeth.siege.t += 1.0 / 60.0; if self.aeth.siege.t < 3.0 { return; } self.aeth.siege.t = 0.0;
        let (a, b) = (world(pal(-50, -3, -5)), world(pal(50, 64, 80))); let tout = [a, b, [a[0], 60, b[2]], [b[0], 60, a[2]]].iter().all(|q| self.world.get(q[0], q[1], q[2]).is_some());
        let veut = id(FACTIONS[moi].3); /* une bannière garde son sens : « banner_blue@1 » devient « banner_green@1 » */ let mut v = Vec::new();
        for x in a[0]..=b[0] { for z in a[2]..=b[2] { if self.world.get(x, 64, z).is_none() { continue; } for y in a[1]..=b[1] { if let Some(bk) = self.world.get(x, y, z) { let n = BLOCKS[bk as usize].name; if n.starts_with("banner_") && !n.starts_with("banner_red") { let (base, sens) = n.split_once('@').map_or((n, None), |(b, f)| (b, Some(f))); if base != FACTIONS[moi].3 { v.push((x, y, z, sens.and_then(|f| by_name(&format!("{}@{f}", FACTIONS[moi].3))).unwrap_or(veut))); } } } } } }
        if !v.is_empty() { self.world.edit_many(&v); self.dirty = true; } if tout { self.camp.flags.insert("aeth_palais_couleurs".into()); }
    }
    /// Ce que montre le duel : le trait des tourelles, les orbes du Néant, le bouclier de Kaelos.
    pub(crate) fn siege_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); let s = &self.aeth.siege; if !s.duel { return o; }
        let dr = |m, r| crate::actors::Draw { m, r, view: false, local: false, hero: false, dynamic: false, hurt: 0.0 };
        if let Some((_, a, b)) = s.trait_ { for j in 0..=12 { let t = j as f64 / 12.0; o.push(dr(crate::view::trs(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, t * 9.0, 0.0, 1.0), md.part("foudre_trait"))); } }
        for (c, t) in &s.orbes { for j in 0..10 { let a = j as f64 / 10.0 * std::f64::consts::TAU + self.elapsed; o.push(dr(crate::view::trs(c[0] + a.sin() * 1.8, c[1] + 0.15, c[2] + a.cos() * 1.8, a, 0.0, 1.0), md.part(if *t < 0.0 { "tk_eclat" } else { "anomalie" }))); } }
        if s.bouclier > 0.0 { if let Some(i) = self.boss_ici() { let b = self.horde.foes[i].p; for j in 0..14 { let a = j as f64 / 14.0 * std::f64::consts::TAU + self.elapsed; o.push(dr(crate::view::trs(b[0] + a.sin() * 1.4, b[1] + 0.3 + (j % 3) as f64 * 0.8, b[2] + a.cos() * 1.4, a, 0.0, 1.0), md.part("vision_meca"))); } } }
        o
    }
}
