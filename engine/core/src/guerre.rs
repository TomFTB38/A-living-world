//! La guerre des cinq factions (Aethéria, acte VII, quêtes 25 à 28) : ce qui bouge dans la cité.
//!
//! - Les cinq factions, leurs dirigeants (des personnages du récit) et la réputation de chacune (la relation avec son
//!   dirigeant, de -100 à +100 : hostile, méfiant, neutre, amical, allié, honoré). Elle part de ce que le joueur a fait aux
//!   actes précédents (le choix des quartiers ou du palais pendant la nuit sans Éther, le sort d'AION, Kessa, le Puits).
//! - Quête 25, un trône contesté : les cinq dirigeants se réunissent sur le parvis du palais ; on les écoute tous.
//! - Quête 26, l'heure du choix : chacun propose une mission (on peut toutes les faire) ; il en faut deux avant de choisir.
//!   L'engagement se prend auprès d'un dirigeant, conséquences affichées ; il est définitif (le récit ne propose plus rien
//!   aux autres). Une faction méfiante (réputation sous -10) demande d'abord sa mission : la réconciliation.
//! - Quête 27, la guerre des quartiers : sept quartiers, chacun tenu par une faction, marqué d'un étendard à ses couleurs
//!   devant son grand édifice. On le prend :
//!   - par la force : ses défenseurs à terre, on tient l'étendard ;
//!   - par l'infiltration : arriver à l'étendard sans qu'aucun défenseur ne vous ait repéré (accroupi, dans l'ombre) ;
//!   - par le sabotage : briser le cristal de la réserve d'Éther, au pied de l'étendard (à la main, à la Foudre) : les
//!     défenseurs, sonnés, perdent l'essentiel de leurs forces ;
//!   - par la négociation : le levier de la table des pourparlers, au pied de l'étendard ; elle aboutit si la faction qui
//!     tient le quartier vous estime (amicale ou mieux), sinon contre cent pièces ;
//!   - avec l'appui des alliés : quand on tient le quartier militaire, deux défenseurs de moins partout.
//!   Chaque quartier pris donne un avantage (le commerce : des ressources ; la science : un équipement d'énergie ;
//!   l'industrie : des automates, qui affaibliront la garde du palais ; le militaire : des renforts ; le résidentiel : des
//!   abris pour les civils ; le gouvernement : l'accès diplomatique au palais ; le sacré : une bénédiction). Il en faut cinq
//!   sur sept (ceux de sa propre faction comptent).
//! - Quête 28, le cœur de la cité : à la place du Puits, trois charges sont posées sur le Puits, et dans les ruelles du refuge
//!   des partisans s'en prennent aux civils, au même moment. On ne peut pas tout sauver : un levier désamorce une charge, les
//!   civils sont sauvés quand leurs agresseurs tombent. Une charge qui saute abîme le Puits ; des civils qu'on n'a pas
//!   secourus ne sont plus là.
use crate::aetheria::{capital_top, placed_near, walk_level, world, PALACE, PLAZA};
use crate::blocks::{by_name, Id, BLOCKS};
use crate::hostile::Ai;
use crate::player::Voxels;
use crate::session::Session;

/// Les cinq factions : (id, le dirigeant, le nom, la bannière, le rival — l'index de la faction que l'aider froisse,
/// le dernier adversaire si l'on s'engage avec elle).
pub const FACTIONS: [(&str, &str, &str, &str, usize, usize); 5] = [
    ("conseil", "seraphis", "le Conseil de l'Éternité", "banner_gold", 3, 2),
    ("savoir", "elara", "les Héritiers du Savoir", "banner_blue", 4, 4),
    ("ordre", "kaelos", "les Gardiens de l'Ordre", "banner_red", 3, 0),
    ("libres", "orvann", "les Libres Penseurs", "banner_green", 2, 0),
    ("transc", "lysandra", "les Transcendants", "banner_violet", 1, 1),
];
/// Les factions avec leur article, après « de » et après « à » : « du Conseil… », « des Gardiens… ».
pub const DE: [&str; 5] = ["du Conseil de l'Éternité", "des Héritiers du Savoir", "des Gardiens de l'Ordre", "des Libres Penseurs", "des Transcendants"];
/// Les quartiers : (id, nom, le grand édifice où flotte l'étendard, la faction qui le tient au début).
pub const SECTEURS: [(&str, &str, &str, usize); 7] = [
    ("residentiel", "le quartier résidentiel", "maison résidentielle", 3),
    ("commercial", "le quartier commerçant", "échoppe d'artisan", 0),
    ("scientifique", "le quartier savant", "centre de recherche", 1),
    ("industriel", "le quartier industriel", "réservoir d'Éther", 2),
    ("militaire", "le quartier militaire", "caserne des Gardiens", 2),
    ("gouvernemental", "le quartier du gouvernement", "hôtel du Conseil", 0),
    ("religieux", "le quartier sacré", "temple de l'Éther", 4),
];
/// Les défenseurs d'un quartier ; à quelle distance de l'étendard ils paraissent ; combien de temps tenir l'étendard (s).
pub const DEFENSEURS: usize = 5; pub const ALERTE: f64 = 30.0; pub const TENIR: f64 = 2.0;
/// Le prix de la négociation (sans l'estime de la faction) ; l'estime qui suffit.
pub const PRIX: u32 = 100; pub const ESTIME: i32 = 30;
/// Le cœur de la cité : le temps avant que les charges sautent, avant que les civils soient perdus (s), le temps gagné
/// quand on tient le quartier résidentiel (abris).
pub const MECHE: f64 = 75.0; pub const CIVILS: f64 = 75.0; pub const ABRIS: f64 = 40.0;
pub const PARTISAN: &str = "partisan"; pub const TIREUR: &str = "tireur";
const G_SECT: u32 = 97_000; const G_MISSION: u32 = 97_100; const G_CHARGE: u32 = 97_200; const G_CIVILS: u32 = 97_300;

#[derive(Clone, Debug, Default)]
pub struct Guerre { /** le quartier dont les défenseurs sont là, combien il en est venu */ pub actif: Option<usize>, pub venus: usize,
    /** le temps passé à l'étendard ; la réserve sabotée */ pub tenu: f64, pub sabote: bool,
    /** le cœur de la cité : commencé, le temps écoulé, chaque charge (0 posée, 1 désamorcée, 2 sautée), les civils (0, 1 sauvés, 2 perdus) */ pub coeur: bool, pub t: f64, pub charges: [u8; 3], pub civils: u8, /** les agresseurs des civils sont là (ils paraissent quand on approche du refuge) */ pub lache: bool,
    /** la patrouille perdue (la mission de Kaelos) : ses automates lâchés */ pub patrouille: bool }

fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }
fn nom(b: Option<Id>) -> &'static str { b.map_or("", |b| BLOCKS[b as usize].name) }
fn centre(q: [i32; 3]) -> [f64; 3] { let w = world(q); [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5] }
fn d2(a: [f64; 3], b: [f64; 3]) -> f64 { (a[0] - b[0]).hypot(a[2] - b[2]) }

/// L'index de la faction d'un dirigeant.
pub fn faction_de(chef: &str) -> Option<usize> { FACTIONS.iter().position(|f| f.1 == chef) }
/// L'état d'une réputation.
pub fn etat(r: i32) -> &'static str { if r < -50 { "hostile" } else if r < -10 { "méfiant" } else if r < 15 { "neutre" } else if r < 40 { "amical" } else if r < 75 { "allié" } else { "honoré" } }
/// Où se tient le dirigeant `k` pendant la réunion : sur le parvis du palais, en arc devant la table du conseil (local).
pub fn place_reunion(k: usize) -> [i32; 3] { [PALACE[0] - 8 + 4 * k as i32, crate::aetheria::L5 + 1, PALACE[1] + 36] }
/// La table du conseil, sur le parvis (local) : ses cases.
pub fn table_reunion() -> Vec<[i32; 3]> { (-6..=6).map(|u| [PALACE[0] + u, crate::aetheria::L5 + 1, PALACE[1] + 39]).collect() }

/// L'étendard d'un quartier (local) : la case du pied du mât, au bord de la rue devant son grand édifice ; la réserve
/// d'Éther (le cristal), la table des pourparlers (le levier).
#[derive(Clone, Copy, Debug)]
pub struct Etendard { pub pied: [i32; 3], pub reserve: [i32; 3], pub levier: [i32; 3] }
pub fn etendards() -> &'static [Option<Etendard>; 7] {
    static E: std::sync::OnceLock<[Option<Etendard>; 7]> = std::sync::OnceLock::new();
    E.get_or_init(|| std::array::from_fn(|k| {
        let (r, _, _) = placed_near(SECTEURS[k].2, PALACE)?; let c = [(r[0] + r[2]) / 2, (r[1] + r[3]) / 2];
        // une case de rue libre près de l'édifice, avec deux voisines libres (la réserve, le levier), au sol plat
        let libre = |u: i32, w: i32| walk_level(u, w) >= 0 && !((r[0]..=r[2]).contains(&u) && (r[1]..=r[3]).contains(&w));
        let haut = |u: i32, w: i32| capital_top(u as f64 + 0.5, w as f64 + 0.5).map(|t| t.0.floor() as i32);
        let mut best: Option<(i32, [i32; 2])> = None;
        for d in 2..10 { for u in r[0] - d..=r[2] + d { for w in r[1] - d..=r[3] + d { if u != r[0] - d && u != r[2] + d && w != r[1] - d && w != r[3] + d { continue; }
            if !(libre(u, w) && libre(u + 1, w) && libre(u - 1, w) && libre(u, w + 1) && libre(u, w - 1)) { continue; }
            let (Some(y), Some(y1), Some(y2), Some(y3), Some(y4)) = (haut(u, w), haut(u + 1, w), haut(u - 1, w), haut(u, w + 1), haut(u, w - 1)) else { continue }; if [y1, y2, y3, y4].iter().any(|v| *v != y) { continue; }
            let s = (u - c[0]).abs() + (w - c[1]).abs(); if best.is_none_or(|b| s < b.0) { best = Some((s, [u, w])); } } } if best.is_some() { break; } }
        let (_, [u, w]) = best?; let y = haut(u, w)? + 1;
        Some(Etendard { pied: [u, y, w], reserve: [u + 1, y + 1, w], levier: [u - 1, y, w] })
    }))
}

impl Session {
    /// La faction choisie (définitivement), s'il y en a une.
    pub fn faction_choisie(&self) -> Option<usize> { FACTIONS.iter().position(|f| self.flag(&format!("aeth_faction_{}", f.0))) }
    /// La réputation auprès d'une faction (la relation avec son dirigeant).
    pub fn reputation(&self, k: usize) -> i32 { self.relation(FACTIONS[k].1).clamp(-100, 100) }
    /// Qui tient le quartier `k`.
    pub fn tenu_par(&self, k: usize) -> usize { self.camp.rel.get(&format!("secteur_{}", SECTEURS[k].0)).map_or(SECTEURS[k].3, |v| (*v).clamp(0, 4) as usize) }
    /// Les quartiers que tient la faction du joueur.
    pub fn quartiers_tenus(&self) -> usize { let Some(f) = self.faction_choisie() else { return 0 }; (0..7).filter(|k| self.tenu_par(*k) == f).count() }
    /// Le texte des réputations (pour le codex).
    pub fn texte_reputations(&self) -> String {
        FACTIONS.iter().enumerate().map(|(k, f)| { let r = self.reputation(k); let nom = f.2.chars().next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + &f.2[c.len_utf8()..]);
            format!("{nom} : {} ({r:+}){}", etat(r), if self.faction_choisie() == Some(k) { ", votre faction" } else { "" }) }).collect::<Vec<_>>().join(" · ")
    }
    fn mettre_chef(&mut self, chef: &str, at: [i32; 3]) { let w = world(at); self.camp.npcs.insert(chef.into(), crate::campagne::Npc { at: [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5], fixed: true, village: None }); self.dirty = true; }
    /// Placer un dirigeant (l'effet « place » du récit) : à la réunion, sur le parvis.
    pub(crate) fn placer_chef(&mut self, chef: &str) { if let Some(k) = faction_de(chef) { self.mettre_chef(chef, place_reunion(k)); } }
    fn lacher_partisans(&mut self, autour: [f64; 3], n: usize, r: f64, g: u32, tir: bool) {
        let (Some(a), b) = (crate::hostile::species(PARTISAN), crate::hostile::species(TIREUR)) else { return };
        for j in 0..n { let t = j as f64 / n.max(1) as f64 * std::f64::consts::TAU + self.horde.roll() * 0.5; let sp = if tir && j % 3 == 2 { b.unwrap_or(a) } else { a };
            let (mut x, mut z) = (autour[0] + t.cos() * r, autour[2] + t.sin() * r);
            for k in 0..8 { let y = autour[1].floor() as i32; if self.world.get(x.floor() as i32, y, z.floor() as i32) == Some(0) && self.world.get(x.floor() as i32, y + 1, z.floor() as i32) == Some(0) { break; } let s = 1.0 - k as f64 / 8.0; x = autour[0] + t.cos() * r * s; z = autour[2] + t.sin() * r * s; }
            let i = self.horde.put(sp, [x, autour[1], z], t + std::f64::consts::PI, false); let f = &mut self.horde.foes[i]; f.group = g; f.kept = true; }
    }
    fn vivants_de(&self, g: u32) -> usize { self.horde.foes.iter().filter(|f| f.group == g && f.dead == 0.0).count() }
    fn chasser(&mut self, g: u32) { self.horde.foes.retain(|f| f.group != g); }

    /// Chaque image, dans Aethéria.
    pub fn guerre_tick(&mut self, dt: f64) {
        let q25 = self.quest_state("a2_25"); if q25 == crate::recit::St::Indisponible { return; }
        // les réputations de départ, d'après les actes précédents
        if !self.flag("aeth_rep_init") { self.camp.flags.insert("aeth_rep_init".into()); self.dirty = true;
            let habitants = self.flag("aeth_aion_habitants"); let palais = self.flag("aeth_crise_palais"); let kessa = self.relation("kessa");
            let r = [if habitants { -10 } else { 5 } + if palais { 5 } else { 0 }, if self.flag("aeth_aion_autonome") { 15 } else { 5 },
                5 * self.relation("gardiens").clamp(0, 4) - if habitants { 5 } else { 0 }, (3 * kessa).clamp(-15, 20) + if habitants { 10 } else { 0 }, -15];
            for (k, v) in r.into_iter().enumerate() { *self.camp.rel.entry(FACTIONS[k].1.into()).or_insert(0) += v; } }
        // la réunion : les cinq dirigeants sur le parvis (jusqu'au choix)
        if q25.active() { for k in 0..5 { if !self.camp.npcs.contains_key(FACTIONS[k].1) { self.placer_chef(FACTIONS[k].1); } }
            if !self.flag("aeth_ecoute_toutes") && FACTIONS.iter().all(|f| self.flag(&format!("aeth_ecoute_{}", f.1))) { self.camp.flags.insert("aeth_ecoute_toutes".into()); self.dirty = true;
                self.notes.push("Vous avez entendu les cinq. Autour de la table, le ton monte : Seraphis demande la parole.".into()); } }
        self.missions_tick(dt);
        // l'engagement : le dirigeant choisi rejoint son quartier, les autres quittent le parvis
        if let Some(f) = self.faction_choisie() { if !self.flag("aeth_chefs_partis") { self.camp.flags.insert("aeth_chefs_partis".into()); self.dirty = true;
                for k in 0..5 { if k != f { self.camp.npcs.remove(FACTIONS[k].1); } }
                let s = (0..7).find(|s| SECTEURS[*s].3 == f).and_then(|s| etendards()[s]); if let Some(e) = s { self.mettre_chef(FACTIONS[f].1, [e.pied[0] + 2, e.pied[1], e.pied[2] + 1]); }
                self.notes.push(format!("Vous voilà engagé auprès {}. Les autres dirigeants quittent le parvis sans un regard ; la ville se divise.", DE[f])); } }
        self.quartiers_tick(dt);
        self.coeur_tick(dt);
    }

    /// Les missions de la quête 26 (celles qu'un déplacement ou un combat accomplit ; le pain d'Orvann se rend au dialogue).
    fn missions_tick(&mut self, _dt: f64) {
        if !self.quest_state("a2_26").active() { return; } let me = self.player.p;
        let rendues = FACTIONS.iter().filter(|f| self.flag(&format!("aeth_mission_{}_rendue", f.1))).count();
        if rendues >= 2 && !self.flag("aeth_missions_2") { self.camp.flags.insert("aeth_missions_2".into()); self.dirty = true; }
        let fait = |s: &mut Session, chef: &str, note: &str| { let f = format!("aeth_mission_{chef}_faite"); if !s.flag(&f) { s.camp.flags.insert(f); s.dirty = true; s.sound.pickup(); s.notes.push(note.into()); } };
        // Seraphis, un traité fragile : le porter à Kessa, à la Citadelle
        if self.flag("aeth_mission_seraphis") { if let Some(k) = self.npc("kessa") { if d2(me, k) < 4.0 && (me[1] - k[1]).abs() < 3.0 { fait(self, "seraphis", "Kessa brise le sceau, lit, relit. « Le Conseil propose une trêve aux rebelles ? Dites à Seraphis que je la signerai... quand il aura ouvert la prison. » Elle signe quand même, en marge."); } } }
        // Elara, une énergie inconnue : une mesure au pupitre du récepteur
        if self.flag("aeth_mission_elara") { let c = centre(crate::aetheria::profondeurs().console); if d2(me, c) < 3.0 && (me[1] - c[1]).abs() < 3.0 { fait(self, "elara", "L'instrument d'Elara grésille devant le pupitre du récepteur : l'aiguille ne retombe pas à zéro. Même reconfiguré, le Puits laisse passer quelque chose, d'ailleurs."); } }
        // Lysandra, au-delà de la gravité : entrer dans l'anomalie du Sanctuaire interdit
        if self.flag("aeth_mission_lysandra") && crate::aetheria::zone_contains("anomalie", me) { fait(self, "lysandra", "Dans l'anomalie, la pesanteur se retourne une seconde : vous flottez, et vous voyez la cité d'en dessous. Le cristal de Lysandra, dans votre poche, a bu la lumière."); }
        // Kaelos, la patrouille perdue : les automates corrompus qui l'ont prise, près de l'étendard du quartier industriel
        if self.flag("aeth_mission_kaelos") && !self.flag("aeth_mission_kaelos_faite") { if let Some(e) = etendards()[3] { let c = centre(e.pied);
            if !self.aeth.guerre.patrouille && d2(me, c) < 35.0 { self.aeth.guerre.patrouille = true; let sp = crate::hostile::species(crate::crise::ESPECE);
                if let Some(sp) = sp { for j in 0..4 { let a = j as f64 * 1.57; let i = self.horde.put(sp, [c[0] + a.cos() * 4.0, c[1], c[2] + a.sin() * 4.0], a, false); let f = &mut self.horde.foes[i]; f.group = G_MISSION; f.kept = true; f.state = Ai::Poursuite; f.seen = Some(me); } }
                self.notes.push("Près du réservoir d'Éther, un casque des Gardiens roule sur les pavés. Quatre automates corrompus, que la sécurité d'AION n'a pas arrêtés, gardent ce qui reste de la patrouille.".into()); }
            if self.aeth.guerre.patrouille && self.vivants_de(G_MISSION) == 0 { fait(self, "kaelos", "Le dernier automate tombe. Derrière le réservoir, trois Gardiens blessés, barricadés depuis la nuit sans Éther : la patrouille de Kaelos est vivante."); } } }
    }

    /// La guerre des quartiers (quête 27, et après) : les étendards, leurs défenseurs, la prise.
    fn quartiers_tick(&mut self, dt: f64) {
        let q = self.quest_state("a2_27"); if !(q.active() || q == crate::recit::St::Terminee) { return; } let Some(moi) = self.faction_choisie() else { return }; let me = self.player.p;
        // les étendards (posés quand leurs blocs sont chargés), aux couleurs de qui les tient
        for k in 0..7 { let Some(e) = etendards()[k] else { continue }; let p = world(e.pied); let Some(b) = self.world.get(p[0], p[1], p[2]) else { continue };
            let veut = FACTIONS[self.tenu_par(k)].3; let ban = world([e.pied[0], e.pied[1] + 3, e.pied[2] + 1]);
            if b == 0 { let mut v: Vec<(i32, i32, i32, Id)> = (0..4).map(|y| (p[0], p[1] + y, p[2], id(if y == 0 { "aether_carved" } else { "stone_pillar" }))).collect();
                v.push((ban[0], ban[1], ban[2], id(veut))); v.push((ban[0], ban[1] - 1, ban[2], id(veut))); let r = world(e.reserve); v.push((r[0], r[1] - 1, r[2], id("aether_alloy"))); v.push((r[0], r[1], r[2], id("crystal_blue")));
                let l = world(e.levier); v.push((l[0], l[1], l[2], id("lever"))); self.world.edit_many(&v); self.dirty = true; }
            else if nom(self.world.get(ban[0], ban[1], ban[2])) != veut && nom(self.world.get(ban[0], ban[1], ban[2])).starts_with("banner") { self.world.edit_many(&[(ban[0], ban[1], ban[2], id(veut)), (ban[0], ban[1] - 1, ban[2], id(veut))]); self.dirty = true; } }
        // (on peut encore prendre des quartiers après la quête : la guerre continue jusqu'au palais)
        let pris = (0..7).filter(|k| self.tenu_par(*k) == moi).count(); if pris >= 5 && q.active() && !self.flag("aeth_quartiers") { self.camp.flags.insert("aeth_quartiers".into()); self.dirty = true;
            self.notes.push(format!("{pris} quartiers sur sept flottent à vos couleurs : la ville basse et la ville haute sont à vous. Il reste le cœur de la cité, le Puits, puis le palais.")); }
        // le quartier où l'on est : ses défenseurs paraissent à l'approche de l'étendard, s'en vont quand on s'éloigne
        let proche = (0..7).filter(|k| self.tenu_par(*k) != moi).filter_map(|k| etendards()[k].map(|e| (k, d2(me, centre(e.pied))))).filter(|x| x.1 < ALERTE).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
        if let Some(k) = self.aeth.guerre.actif { let e = etendards()[k].unwrap(); if d2(me, centre(e.pied)) > ALERTE * 2.0 || self.dead.is_some() || self.tenu_par(k) == moi { self.chasser(G_SECT + k as u32); self.aeth.guerre.actif = None; self.aeth.guerre.tenu = 0.0; self.aeth.guerre.sabote = false; } }
        if self.aeth.guerre.actif.is_none() { if let Some(k) = proche { let e = etendards()[k].unwrap(); let renforts = (0..7).any(|s| SECTEURS[s].0 == "militaire" && self.tenu_par(s) == moi);
                let n = if renforts { DEFENSEURS - 2 } else { DEFENSEURS }; self.lacher_partisans(centre(e.pied), n, 6.0, G_SECT + k as u32, true);
                let a = &mut self.aeth.guerre; a.actif = Some(k); a.venus = n; a.tenu = 0.0; a.sabote = false; let r = world(e.reserve); if self.world.get(r[0], r[1], r[2]) == Some(0) { self.world.edit(r[0], r[1], r[2], id("crystal_blue")); }
                let l = world(e.levier); if nom(self.world.get(l[0], l[1], l[2])).starts_with("lever_on") { self.world.edit(l[0], l[1], l[2], id("lever")); }
                self.notes.push(format!("{} : l'étendard {}{}. Par la force, en s'infiltrant jusqu'à lui sans être vu, en sabotant la réserve d'Éther à son pied, ou par les pourparlers (le levier).", cap(SECTEURS[k].1), DE[self.tenu_par(k)], if renforts { " ; vos renforts tiennent la rue avec vous, deux défenseurs de moins" } else { "" })); } }
        let Some(k) = self.aeth.guerre.actif else { return }; let e = etendards()[k].unwrap(); let g = G_SECT + k as u32; let tient = self.tenu_par(k);
        // le sabotage : la réserve d'Éther brisée
        let r = world(e.reserve); if !self.aeth.guerre.sabote && (self.world.get(r[0], r[1], r[2]) == Some(0) || self.aeth.pouvoirs.eclair.is_some_and(|(_, p, t)| t > 0.25 && d2(p, centre(e.reserve)) < 1.4 && (p[1] - r[1] as f64 - 0.5).abs() < 1.5)) {
            self.aeth.guerre.sabote = true; self.world.edit(r[0], r[1], r[2], 0); self.sound.thump(centre(e.reserve));
            for f in self.horde.foes.iter_mut() { if f.group == g && f.dead == 0.0 { f.hp *= 0.25; f.speed *= 0.6; } }
            self.notes.push("La réserve d'Éther éclate : l'onde jette les défenseurs à genoux. Il ne leur reste presque plus de forces.".into()); }
        // la négociation : le levier des pourparlers
        let l = world(e.levier); if nom(self.world.get(l[0], l[1], l[2])).starts_with("lever_on") {
            let estime = self.reputation(tient) >= ESTIME; let paie = !estime && self.count("worn_coin") >= PRIX;
            if estime || paie { if paie { self.take("worn_coin", PRIX); } self.capturer(k, if estime { "les pourparlers" } else { "les pourparlers (et cent pièces)" }); return; }
            self.world.edit(l[0], l[1], l[2], id("lever")); self.notes.push(format!("Pas de pourparlers : {} ne vous estime pas assez (il faudrait être en bons termes avec eux, ou poser cent pièces sur la table).", FACTIONS[tient].2)); }
        // tenir l'étendard : personne debout (la force, le sabotage), ou personne ne vous a vu (l'infiltration)
        let pied = centre(e.pied); if d2(me, pied) < 3.0 && (me[1] - pied[1]).abs() < 2.5 && self.dead.is_none() {
            let vivants = self.vivants_de(g); let vu = self.horde.foes.iter().any(|f| f.group == g && f.dead == 0.0 && (matches!(f.state, Ai::Poursuite | Ai::Combat) || f.alert > 0.5));
            if vivants == 0 || !vu { self.aeth.guerre.tenu += dt; if self.aeth.guerre.tenu >= TENIR { let comment = if vivants > 0 { "l'infiltration" } else if self.aeth.guerre.sabote { "le sabotage" } else { "la force" }; self.capturer(k, comment); } }
            else { self.aeth.guerre.tenu = 0.0; } } else { self.aeth.guerre.tenu = 0.0; }
    }
    /// Le quartier `k` passe à la faction du joueur.
    fn capturer(&mut self, k: usize, comment: &str) {
        let Some(moi) = self.faction_choisie() else { return }; let avant = self.tenu_par(k); self.camp.rel.insert(format!("secteur_{}", SECTEURS[k].0), moi as i32);
        self.chasser(G_SECT + k as u32); self.aeth.guerre.actif = None; self.aeth.guerre.tenu = 0.0; self.dirty = true; self.sound.pickup();
        // la faction délogée vous en veut ; on garde trace de la manière
        *self.camp.rel.entry(FACTIONS[avant].1.into()).or_insert(0) -= if comment.starts_with("les pourparlers") { 2 } else { 8 };
        self.camp.flags.insert(format!("aeth_pris_{}", SECTEURS[k].0));
        let avantage = match SECTEURS[k].0 {
            "commercial" => { let _ = self.camp_do("donne worn_coin 120"); "les marchands ouvrent leurs réserves : cent vingt pièces." }
            "scientifique" => { let _ = self.camp_do("donne noyau_ether 1"); "les laboratoires vous confient un noyau d'Éther." }
            "industriel" => "les ateliers mettent leurs automates à votre service : ils affaibliront la garde du palais.",
            "militaire" => "la caserne vous envoie des renforts : deux défenseurs de moins à chaque quartier.",
            "residentiel" => "les habitants ouvrent leurs caves : des abris, si les civils sont menacés.",
            "gouvernemental" => "les archives du gouvernement vous ouvrent l'accès diplomatique au palais.",
            _ => { self.vit[0] = self.vit[0].max(100.0); "les prêtres vous bénissent : vos forces reviennent, et le dernier adversaire en sera affaibli." } };
        self.notes.push(format!("{} est à vous, par {comment}. Les bannières {} descendent, les vôtres montent. Avantage : {avantage}", cap(SECTEURS[k].1), DE[avant]));
    }

    /// Le cœur de la cité (quête 28).
    fn coeur_tick(&mut self, dt: f64) {
        if !self.quest_state("a2_28").active() || self.flag("aeth_coeur") { return; } let me = self.player.p; let pl = centre([PLAZA[0], crate::aetheria::L0 + 1, PLAZA[1]]);
        let charges = charges_coeur(); let (civ, _) = crate::crise::quartier();
        if !self.aeth.guerre.coeur { if d2(me, pl) > 26.0 || me[1] < pl[1] - 3.0 { return; }
            let g = &mut self.aeth.guerre; g.coeur = true; g.t = 0.0; g.charges = [0; 3]; g.civils = 0;
            for (k, c) in charges.iter().enumerate() { let w = world(*c); self.world.edit_many(&[(w[0], w[1], w[2], id("crate")), (w[0], w[1] + 1, w[2], id("lever"))]); self.lacher_partisans(centre(*c), 2, 3.0, G_CHARGE + k as u32, false); }
            self.aeth.guerre.lache = false; self.dirty = true;
            let delai = CIVILS + if self.flag("aeth_pris_residentiel") { ABRIS } else { 0.0 };
            self.notes.push(format!("Des cris, de deux côtés à la fois. Sur la place, trois charges sont collées au Puits, mèche allumée (soixante-quinze secondes : le levier posé dessus les désamorce). Et dans les ruelles du refuge, des partisans s'en prennent aux civils ({:.0} secondes). Vous ne pourrez pas être partout.", delai)); }
        let g = &mut self.aeth.guerre; g.t += dt; let t = g.t;
        for k in 0..3 { if self.aeth.guerre.charges[k] != 0 { continue; } let w = world(charges[k]);
            if nom(self.world.get(w[0], w[1] + 1, w[2])).starts_with("lever_on") { self.aeth.guerre.charges[k] = 1; self.world.edit_many(&[(w[0], w[1], w[2], 0), (w[0], w[1] + 1, w[2], 0)]); self.sound.pickup(); self.notes.push(format!("Charge désamorcée ({}/3).", self.aeth.guerre.charges.iter().filter(|c| **c != 0).count())); continue; }
            if t >= MECHE { self.aeth.guerre.charges[k] = 2; let c = centre(charges[k]); let mut v = Vec::new();
                for x in -2..=2 { for z in -2..=2 { for y in 0..=2 { if x * x + z * z + y * y <= 5 { v.push((w[0] + x, w[1] - 1 + y, w[2] + z, 0)); } } } } v.push((w[0], w[1] + 1, w[2], 0)); self.world.edit_many(&v); self.sound.thump(c); self.dirty = true;
                if d2(me, c) < 5.0 { self.harm(25.0, "Une charge sur le Puits", false); } *self.camp.rel.entry("aeth_puits_degats".into()).or_insert(0) += 1;
                self.notes.push("Une charge saute : un pan de la promenade du Puits s'effondre dans la fosse.".into()); } }
        if self.aeth.guerre.civils == 0 && !self.aeth.guerre.lache && d2(me, centre(civ)) < 45.0 { self.aeth.guerre.lache = true; self.lacher_partisans(centre(civ), 3, 3.0, G_CIVILS, false); }
        if self.aeth.guerre.civils == 0 { let delai = CIVILS + if self.flag("aeth_pris_residentiel") { ABRIS } else { 0.0 };
            if self.aeth.guerre.lache && self.vivants_de(G_CIVILS) == 0 { self.aeth.guerre.civils = 1; self.camp.flags.insert("aeth_civils_sauves".into()); self.sound.pickup(); self.notes.push("Les agresseurs à terre, les civils sortent des caves du refuge. Ils sont tous vivants.".into()); }
            else if t >= delai { self.aeth.guerre.civils = 2; self.chasser(G_CIVILS); self.camp.flags.insert("aeth_civils_perdus".into()); self.notes.push("Dans les ruelles du refuge, le silence. Quand vous arrivez, les partisans sont partis, et les civils ne se relèveront pas.".into()); } }
        if self.aeth.guerre.charges.iter().all(|c| *c != 0) && self.aeth.guerre.civils != 0 { for k in 0..3 { self.chasser(G_CHARGE + k); }
            self.camp.flags.insert("aeth_coeur".into()); self.dirty = true; let sautees = self.aeth.guerre.charges.iter().filter(|c| **c == 2).count();
            self.notes.push(format!("La place est à vous, et le Puits avec elle{}{}.", if sautees == 0 { ", intact" } else { ", abîmé" }, if self.flag("aeth_civils_sauves") { " ; les civils du refuge sont saufs" } else { " ; mais au refuge, des civils sont morts" })); }
    }
    /// Ce que montre la guerre : les civils menacés, agenouillés, au refuge.
    pub(crate) fn guerre_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); if !self.aeth.guerre.coeur || self.aeth.guerre.civils == 2 { return o; } let (c, _) = crate::crise::quartier(); let cf = centre(c);
        let mut w: Vec<crate::aeth_pnj::Walker> = Vec::new(); for j in 0..4 { let a = j as f64 * 1.6; w.extend(crate::aeth_pnj::posed(j % 3, [cf[0] + a.cos() * 1.6, cf[1], cf[2] + a.sin() * 1.6], a + 3.14, self.elapsed)); }
        if self.aeth.guerre.civils == 0 { for x in w.iter_mut() { x.pose = 3; } } o.extend(crate::aeth_pnj::draws(&w, md, self.player.p, 120.0)); o
    }
}

/// Les trois charges du cœur de la cité : sur la promenade du Puits, à l'ouest, à l'est et au nord de la fosse (local).
pub fn charges_coeur() -> [[i32; 3]; 3] { let y = crate::aetheria::L0 - 6; [[PLAZA[0] - 14, y, PLAZA[1]], [PLAZA[0] + 14, y, PLAZA[1]], [PLAZA[0], y, PLAZA[1] - 14]] }
fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }
