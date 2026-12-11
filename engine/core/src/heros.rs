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

impl Session {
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
    /// « de la faction » du joueur (« du Conseil de l'Éternité », « des Libres Penseurs »...).
    pub fn de_faction(&self) -> &'static str { self.faction_choisie().map_or("de votre faction", |k| DE[k]) }

    /// Chaque image, dans Aethéria : où se tiennent les dirigeants pendant l'acte, et l'ouverture du passage du trône.
    pub fn heros_tick(&mut self, _dt: f64) {
        use crate::recit::St;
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
