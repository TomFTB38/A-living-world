//! Acte VIII d'Aethéria, « Le héros d'Aethéria » (quêtes 31 et 32 ; le récit est dans data/campagne.txt).
//!
//! Quête 31, « Le héros de l'Éternité » : la cérémonie de victoire sur le parvis du palais (les dirigeants qui restent, et
//! Naelia, sur le palier du grand escalier), puis le nouveau gouvernement dans la salle du Conseil du palais : ce qui
//! change dans la cité, les récompenses de la faction, une maison au toit-jardin, à l'ouest du palais. Le joueur ne gouverne
//! pas : il reste libre, et le portail de la place le rend au monde quand il veut.
//!
//! Quête 32, « Au-delà des frontières » : le gouvernement ouvre le passage derrière le trône (le trône recule dans son
//! dossier, une trappe s'ouvre dans l'estrade : l'échelle descend au sanctuaire du Prisme des Mondes). Toucher le Prisme
//! montre la projection, et clôt le chapitre II.
//!
//! Drapeaux : aeth_ceremonie_vue (posé par la fin de la scène), aeth_prisme_ouvert (posé par le récit), aeth_passage_ouvert
//! (le moteur a ouvert l'estrade).
use crate::aetheria::{palais, world};
use crate::blocks::*;
use crate::guerre::{FACTIONS, DE};
use crate::player::Voxels;
use crate::session::Session;

/// Sur le palier du grand escalier (pendant la cérémonie) : le dirigeant de la faction du joueur au milieu, Naelia et les
/// autres dirigeants de part et d'autre (repère du palais).
pub const PALIER: [[i32; 3]; 5] = [[0, 3, 68], [-3, 3, 68], [3, 3, 68], [-5, 3, 68], [5, 3, 68]];
/// Dans la salle du Conseil, ensuite : le dirigeant dans l'allée du sud, face à la porte du hall ; les autres dans les
/// allées de l'est et de l'ouest.
pub const CONSEIL: [[i32; 3]; 5] = [[0, 14, 41], [-9, 14, 33], [9, 14, 33], [-9, 14, 35], [9, 14, 35]];
/// La trappe de l'estrade (sous le trône), le trône (avant, après) : repère du palais.
pub const TRAPPE: [i32; 3] = [0, 5, 3]; pub const TRONE: [i32; 3] = [0, 6, 3]; pub const TRONE_RECULE: [i32; 3] = [0, 6, 2];

fn npc_a(s: &mut Session, who: &str, q: [i32; 3]) {
    let w = world(palais(q[0], q[1], q[2])); let at = [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5];
    if s.camp.npcs.get(who).is_some_and(|n| (n.at[0] - at[0]).abs() < 0.1 && (n.at[2] - at[2]).abs() < 0.1 && (n.at[1] - at[1]).abs() < 0.1) { return; }
    s.camp.npcs.insert(who.into(), crate::campagne::Npc { at, fixed: true, village: None }); s.dirty = true;
}

/// Les cinq âges (Partie XI du cahier) : le nom de l'âge, selon la faction victorieuse (l'ordre de `FACTIONS`).
pub const AGES: [&str; 5] = ["l'Âge d'Or", "l'Âge du Savoir", "l'Âge de Fer", "l'Âge des Libertés", "l'Âge de l'Ascension"];
/// Le monument de l'âge, sur le parvis du palais (centre en coordonnées locales ; les pieds sur le parvis).
pub const MONUMENT: [i32; 3] = [crate::aetheria::PALACE[0], crate::aetheria::L5 + 1, crate::aetheria::PALACE[1] + 46];
/// Le monument de chaque âge : un socle de 7 × 7 (pierre sculptée, puis marbre), et dessus ce que la faction a voulu
/// montrer. Des blocs ordinaires, tous portés (pas de lumière ajoutée).
pub fn monument(f: usize) -> Vec<([i32; 3], &'static str)> {
    let mut o = Vec::new();
    for dx in -3i32..=3 { for dz in -3i32..=3 { o.push(([dx, 0, dz], "aether_carved")); if dx.abs() <= 2 && dz.abs() <= 2 { o.push(([dx, 1, dz], "aether_marble")); } } }
    let coins = [[-2, 2, -2], [2, 2, -2], [-2, 2, 2], [2, 2, 2]]; let bords = [[0, 2, -2], [0, 2, 2], [-2, 2, 0], [2, 2, 0]];
    match f {
        0 => { // l'Âge d'Or : la statue du commerce sur un piédestal d'or, de l'or aux coins, des fleurs
            o.extend([([0, 2, 0], "aether_gold"), ([0, 3, 0], "statue_base"), ([0, 4, 0], "statue_top")]); for c in coins { o.push((c, "aether_gold_slab")); } for b in bords { o.push((b, "flower_box")); } }
        1 => { // l'Âge du Savoir : une colonne qui porte un globe de cristal, quatre rayonnages et leurs livres
            o.extend([([0, 2, 0], "column_base"), ([0, 3, 0], "column_shaft"), ([0, 4, 0], "column_capital"), ([0, 5, 0], "crystal_blue")]); for b in bords { o.push((b, "bookshelf")); o.push(([b[0], 3, b[2]], "books_pile")); } }
        2 => { // l'Âge de Fer : la statue du Gardien, des râteliers d'armes, des enclumes aux coins
            o.extend([([0, 2, 0], "aether_carved"), ([0, 3, 0], "statue_base"), ([0, 4, 0], "statue_top")]); for b in bords { o.push((b, "weapon_rack")); } for c in coins { o.push((c, "anvil")); } }
        3 => { // l'Âge des Libertés : un arbre planté au milieu de la pierre, des bancs, des fleurs
            o.push(([0, 1, 0], "grass")); for y in 2..=4 { o.push(([0, y, 0], "oak_log")); } for dx in -1i32..=1 { for dz in -1i32..=1 { o.push(([dx, 5, dz], "oak_leaves_deep")); if dx == 0 || dz == 0 { o.push(([dx, 6, dz], "oak_leaves_deep")); } } }
            for b in bords { o.push((b, "bench")); } for c in coins { o.push((c, "flower_pot")); } }
        _ => { // l'Âge de l'Ascension : une colonne d'obsidienne et sa couronne de cristal violet, des pointes de cristal
            for y in 2..=4 { o.push(([0, y, 0], "obsidian")); } o.extend([([0, 5, 0], "crystal_violet"), ([0, 6, 0], "crystal_violet_point_up_2")]); for c in coins { o.push((c, "crystal_blue_point_up_1")); } for b in bords { o.push((b, "basalt")); } }
    }
    o
}

impl Session {
    /// L'âge de la cité : la faction victorieuse, une fois la guerre gagnée.
    pub fn age(&self) -> Option<usize> { if !self.flag("aeth_victoire") { return None; } (0..5).find(|k| self.flag(&format!("aeth_vainqueur_{}", FACTIONS[*k].0))) }
    /// Les dirigeants qui siègent au nouveau gouvernement (le premier : celui de la faction du joueur) : tous, sauf le
    /// vaincu s'il est mort, exilé ou emprisonné.
    pub fn gouvernement(&self) -> Vec<&'static str> {
        let Some(moi) = self.faction_choisie() else { return Vec::new() }; let adv = self.adversaire();
        let parti = self.flag("aeth_sort_tue") || self.flag("aeth_sort_exil") || self.flag("aeth_sort_prison");
        std::iter::once(moi).chain((0..5).filter(|k| *k != moi)).filter(|k| !(Some(*k) == adv && parti)).map(|k| FACTIONS[k].1).collect()
    }
    /// Le sort du vaincu, en une phrase (le récit l'écrit avec « {vaincu} »).
    pub fn texte_vaincu(&self) -> String {
        let Some(a) = self.adversaire() else { return String::new() }; let c = FACTIONS[a].1;
        let nom = crate::recit::book().perso(c).map_or(c.to_string(), |p| p.name.clone());
        if self.flag("aeth_sort_tue") { format!("{nom} est mort dans la salle du trône. Ses partisans se taisent, mais ils n'oublient pas.") }
        else if self.flag("aeth_sort_prison") { format!("{nom} est aux cellules, sous le palais. On le juge à la prochaine lune.") }
        else if self.flag("aeth_sort_exil") { format!("{nom} a pris le pont de l'est à l'aube, seul. Il ne reviendra pas.") }
        else { format!("{nom} a gardé la vie, et un siège au Conseil, sans voix ni garde. Beaucoup ont trouvé cela juste ; quelques-uns, imprudent.") }
    }
    /// Le prix d'une habitation sous le nouvel âge : l'Âge d'Or fait des remises aux amis du Conseil, l'Âge des Libertés
    /// distribue des terrains (moitié prix), l'Âge de Fer taxe ; les autres ne changent rien.
    pub fn prix_age(&self, prix: u32) -> u32 { match self.age() { Some(0) => prix * 3 / 4, Some(3) => prix / 2, Some(2) => prix * 11 / 10, _ => prix } }
    /// Ce que coûtent les pouvoirs d'Éther sous le nouvel âge : l'Âge du Savoir et celui de l'Ascension les rendent plus sûrs
    /// (un quart de moins) ; la recharge aussi, sous l'Ascension.
    pub fn cout_pouvoir(&self, cout: f64, recharge: f64) -> (f64, f64) { match self.age() { Some(1) => (cout * 0.75, recharge), Some(4) => (cout * 0.75, recharge * 0.75), _ => (cout, recharge) } }
    /// La vigilance des gardes sous le nouvel âge : l'Âge de Fer surveille davantage, l'Âge des Libertés relâche.
    pub fn vigilance_age(&self) -> f64 { match self.age() { Some(2) => 1.25, Some(3) => 0.85, _ => 1.0 } }
    /// Les récompenses de la faction victorieuse, une fois (Partie XI du cahier).
    fn recompenses_age(&mut self, a: usize) {
        let dons: &[(&str, u32)] = match a { 0 => &[("worn_coin", 400), ("aether_gold", 16)], 1 => &[("crystal_blue", 12), ("books_pile", 4), ("steel_ingot", 8)], 2 => &[("steel_sword", 1), ("steel_helmet", 1), ("steel_ingot", 16)], 3 => &[("stone_bricks", 64), ("planks", 64), ("worn_coin", 150)], _ => &[("crystal_violet", 12), ("crystal_blue", 12)] };
        let mut dit = Vec::new(); for (k, n) in dons { if let Some(it) = crate::session::item(k) { let reste = self.add_item(k, *n); if reste < *n { dit.push(format!("{} × {}", n - reste, it.label)); } } }
        let effet = ["les commerces vous font des remises, les habitations coûtent un quart de moins", "les pouvoirs d'Éther coûtent un quart de moins", "les rues sont sûres, mais les gardes voient plus loin ; les habitations sont taxées", "les terrains sont distribués : les habitations coûtent moitié prix ; les gardes relâchent la surveillance", "les pouvoirs d'Éther coûtent un quart de moins et se rechargent plus vite"][a];
        self.notes.push(format!("Récompenses {} : {}. Sous {}, {}.", DE[a], dit.join(", "), AGES[a], effet));
    }
    /// « de la faction » du joueur (« du Conseil de l'Éternité », « des Libres Penseurs »...).
    pub fn de_faction(&self) -> &'static str { self.faction_choisie().map_or("de votre faction", |k| DE[k]) }

    /// Chaque image, dans Aethéria : où se tiennent les dirigeants pendant l'acte, et l'ouverture du passage du trône.
    pub fn heros_tick(&mut self, _dt: f64) {
        use crate::recit::St;
        // le nouvel âge : les gardes en portent les couleurs, l'annonce une fois, le monument sur le parvis (enregistré avec
        // le monde, comme toute modification)
        let age = self.age(); crate::aeth_pnj::UNIFORME.store(age.map_or(255, |a| a as u8), std::sync::atomic::Ordering::Relaxed);
        if let Some(a) = age {
            if !self.flag("aeth_age_annonce") { self.camp.flags.insert("aeth_age_annonce".into()); let c = format!("age_{}", FACTIONS[a].0); if !self.camp.codex.contains(&c) { self.camp.codex.push(c); }
                self.notes.push(format!("Aethéria entre dans {}. (Codex : le nouvel âge)", AGES[a])); self.recompenses_age(a); self.dirty = true; }
            // les bannières de la cité aux couleurs du vainqueur (quelques morceaux par image ; les changements sont
            // enregistrés avec le monde, comme toute modification)
            if self.in_aetheria() { let teinte = by_name(FACTIONS[a].3).unwrap_or(0); let mut faits = 0;
                for k in self.world.voxel_keys() { if faits >= 6 { break; } if self.aeth.bannieres.contains(&k) { continue; } let Some(v) = self.world.voxels_of(k) else { continue }; faits += 1; self.aeth.bannieres.insert(k);
                    let mut changes = Vec::new();
                    for (i, &b) in v.iter().enumerate() { if b == 0 { continue; } let (base, inf) = match crate::shapes::info(b) { Some(i) => (i.base, Some(i)), None => (b, None) }; if base == teinte || !BLOCKS[base as usize].name.starts_with("banner_") { continue; }
                        let nb = inf.map_or(teinte, |i| crate::shapes::variant(teinte, i.facing, i.top, i.open, i.upper)); let (x, y, z) = (i % CX, i / (CX * CX), (i / CX) % CX); changes.push((k.0 * CX as i32 + x as i32, y as i32, k.1 * CX as i32 + z as i32, nb)); }
                    for (x, y, z, nb) in changes { self.world.edit(x, y, z, nb); } } }
            if !self.flag("aeth_monument") && self.in_aetheria() {
                let m = monument(a); let c = world(MONUMENT); let pts: Vec<[i32; 3]> = m.iter().map(|(d, _)| [c[0] + d[0], c[1] + d[1], c[2] + d[2]]).collect();
                if pts.iter().all(|q| self.world.get(q[0], q[1], q[2]).is_some()) { for (q, (_, n)) in pts.iter().zip(&m) { self.world.edit(q[0], q[1], q[2], by_name(n).unwrap_or(0)); } self.camp.flags.insert("aeth_monument".into()); self.dirty = true; }
            }
        }
        let (q31, q32) = (self.quest_state("a2_31"), self.quest_state("a2_32")); let actif = |q: St| matches!(q, St::Acceptee | St::EnCours);
        if actif(q31) || actif(q32) {
            let g = self.gouvernement(); let cer = !self.flag("aeth_ceremonie_vue");
            for (k, who) in g.iter().enumerate().take(5) { npc_a(self, who, if cer { PALIER[k] } else { CONSEIL[k] }); }
            if cer && self.camp.npcs.contains_key("naelia") { npc_a(self, "naelia", [-7, 3, 68]); }
        }
        if self.flag("aeth_prisme_ouvert") && !self.flag("aeth_passage_ouvert") {
            let (t, r, p) = (world(palais(TRONE[0], TRONE[1], TRONE[2])), world(palais(TRONE_RECULE[0], TRONE_RECULE[1], TRONE_RECULE[2])), world(palais(TRAPPE[0], TRAPPE[1], TRAPPE[2])));
            if [t, r, p].iter().any(|q| self.world.get(q[0], q[1], q[2]).is_none()) { return; } // (pas encore chargé)
            let trone = crate::shapes::variant(by_name("throne").unwrap_or(0), 2, false, false, false); let trappe = crate::shapes::variant(by_name("trapdoor").unwrap_or(0), 0, false, true, false);
            self.world.edit(r[0], r[1], r[2], trone); self.world.edit(t[0], t[1], t[2], 0); self.world.edit(p[0], p[1], p[2], trappe);
            self.camp.flags.insert("aeth_passage_ouvert".into()); self.dirty = true; self.sound.pickup();
            self.notes.push("Derrière vous, la pierre grince : le trône recule dans son dossier, et une trappe s'ouvre dans l'estrade. Une échelle descend dans le noir.".into());
        }
    }
}
