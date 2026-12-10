//! Le protocole d'extinction (Aethéria, acte VI, quête 23) : la salle du noyau d'AION, derrière la porte de verre du niveau
//! -44 des profondeurs du Puits. Sans la sentinelle, le sceau d'Azrael cède et la porte s'ouvre ; Naelia attend dans la
//! salle. Au milieu, le cœur d'AION (une colonne de cristal violet) : s'en approcher, c'est lire ses protocoles qui se
//! contredisent. Contre le mur est, quatre pupitres : on abaisse le levier, le système redémarre, et des automates encore
//! tenus par Azrael accourent pour l'en empêcher ; le redémarrage achevé et les automates à terre, le système est rétabli.
//! Les trois premiers (la distribution de l'Éther, l'éclairage et les portes, la sécurité des automates) sont nécessaires :
//! rétablis, la gemme du Puits redevient bleue et la crise prend fin. Le quatrième, le confinement du réacteur, ne l'est pas :
//! c'est une préparation, dont dépendra la survie de Naelia face à Azrael (la quête 24).
//! Le plan est dans `aetheria/profondeurs.rs`.
use crate::aetheria::{profondeurs, world, L0, PLAZA};
use crate::blocks::{by_name, Id, BLOCKS};
use crate::mecanismes::Hint;
use crate::player::Voxels;
use crate::session::Session;

/// Le redémarrage d'un système (s) ; celui du confinement est plus long, et attire plus d'automates.
pub const RELANCE: f64 = 15.0; pub const RELANCE_CONFINEMENT: f64 = 25.0;
/// Les noms des quatre pupitres (du nord au sud).
pub const SYSTEMES: [&str; 4] = ["la distribution de l'Éther", "l'éclairage et les portes", "la sécurité des automates", "le confinement du réacteur"];
const G_SYS: u32 = 95_000;

#[derive(Clone, Debug, Default)]
pub struct Extinction { /** chaque pupitre : le redémarrage en cours (s ; -1 : achevé, en attente des automates) */ pub relance: [f64; 4] }

fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }
fn nom(b: Option<Id>) -> &'static str { b.map_or("", |b| BLOCKS[b as usize].name) }
fn centre(q: [i32; 3]) -> [f64; 3] { let w = world(q); [w[0] as f64 + 0.5, w[1] as f64 + 0.5, w[2] as f64 + 0.5] }
/// Le drapeau d'un système rétabli.
pub fn drapeau(k: usize) -> String { if k == 3 { "aeth_confinement".into() } else { format!("aeth_systeme{}", k + 1) } }

impl Session {
    /// Chaque image, dans Aethéria.
    pub fn extinction_tick(&mut self, dt: f64) {
        let q = self.quest_state("a2_23"); if !(q.active() || q == crate::recit::St::Terminee) { return; }
        let s = profondeurs(); let me = self.player.p;
        // une fois la crise finie, la gemme reste bleue (on la repeint quand elle est chargée)
        if self.flag("aeth_crise_finie") { let g = world([PLAZA[0], L0 + 6, PLAZA[1]]); if nom(self.world.get(g[0], g[1], g[2])) == "crystal_violet" { self.gemme(false); } }
        let c = world(s.coeur); let pres = (me[0] - c[0] as f64).hypot(me[2] - c[2] as f64) < 90.0; if !pres { return; }
        if self.flag("aeth_crise_finie") { for y in 0..4 { if nom(self.world.get(c[0], c[1] + y, c[2])) == "crystal_violet" { self.world.edit(c[0], c[1] + y, c[2], id("crystal_blue")); self.dirty = true; } } }
        if !q.active() { return; }
        // la porte de verre cède ; Naelia descend
        let p0 = world(s.noyau[0]); if nom(self.world.get(p0[0], p0[1], p0[2])) == "aether_glass" {
            let e: Vec<(i32, i32, i32, Id)> = s.noyau.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&e); self.dirty = true;
            let n = world(s.naelia); if let Some(np) = self.camp.npcs.get_mut("naelia") { np.at = [n[0] as f64 + 0.5, n[1] as f64, n[2] as f64 + 0.5]; }
            self.notes.push("Au niveau -44, la porte de verre du noyau d'AION s'est fendue de haut en bas, puis effondrée : sans sa sentinelle, le sceau d'Azrael ne tient plus. Naelia est descendue vous y attendre.".into()); }
        if !self.mech.hints.iter().any(|h| h.text.starts_with("Le cœur d'AION")) { let n = s.salle_noyau;
            self.mech.hints.push(Hint { min: world(n.0), max: world(n.1), text: "Le cœur d'AION : une colonne de cristal violet, qui bat comme un pouls. Contre le mur est, quatre pupitres, du nord au sud : la distribution de l'Éther, l'éclairage et les portes, la sécurité des automates, le confinement du réacteur.".into(), shown: false, xp: 0.0 }); }
        // les protocoles
        let cf = centre(s.coeur); if !self.flag("aeth_protocoles") && (me[0] - cf[0]).hypot(me[2] - cf[2]) < 2.8 && (me[1] - cf[1]).abs() < 3.0 {
            self.camp.flags.insert("aeth_protocoles".into()); self.dirty = true; self.sound.pickup();
            self.notes.push("Le cœur d'AION s'éclaire sous votre main. Trois protocoles s'affichent, l'un sur l'autre : « Protéger la population ». « Maintenir la stabilité du Puits ». « Obéir au gouvernement ». Et, par-dessus, d'une autre clé : « Priorité absolue : le récepteur. Extinction des habitants autorisée. » Le sceau d'Azrael. AION, prise entre les quatre, s'est figée.".into()); }
        // les pupitres
        if !self.flag("aeth_protocoles") { return; }
        for k in 0..4 { if self.flag(&drapeau(k)) { continue; } let l = world(s.pupitres[k]); let on = nom(self.world.get(l[0], l[1], l[2])).starts_with("lever_on");
            if on && self.aeth.extinction.relance[k] == 0.0 { self.aeth.extinction.relance[k] = if k == 3 { RELANCE_CONFINEMENT } else { RELANCE };
                let n = s.salle_noyau; let bout = centre([(n.0[0] + n.1[0]) / 2, n.0[1], n.0[2] + 1]); self.lacher_ici([bout[0], bout[1] - 0.5, bout[2]], if k == 3 { 4 } else { 2 }, 1.5, G_SYS + k as u32);
                self.notes.push(format!("Le pupitre s'allume : {} redémarre ({} secondes). Au nord de la salle, une trappe de service s'ouvre : des automates d'Azrael !", SYSTEMES[k], if k == 3 { "vingt-cinq" } else { "quinze" })); }
            if self.aeth.extinction.relance[k] > 0.0 { self.aeth.extinction.relance[k] -= dt; if self.aeth.extinction.relance[k] <= 0.0 { self.aeth.extinction.relance[k] = -1.0; } }
            if self.aeth.extinction.relance[k] < 0.0 && self.vivants_g(G_SYS + k as u32) == 0 { self.aeth.extinction.relance[k] = 0.0; self.camp.flags.insert(drapeau(k)); self.dirty = true; self.sound.pickup();
                self.notes.push(match k { 0 => "Distribution de l'Éther : rétablie. Dans les conduits du plafond, un souffle bleu recommence à courir.".into(),
                    1 => "Éclairage et portes : rétablis. Là-haut, les rues de la cité se rallument une à une.".into(),
                    2 => { // la sécurité : AION reprend ses automates ; ceux d'Azrael s'arrêtent tous
                        let sp = crate::hostile::species(crate::crise::ESPECE); for f in self.horde.foes.iter_mut() { if Some(f.sp) == sp && f.dead == 0.0 { f.hp = 0.0; f.dead = 0.001; } }
                        "Sécurité des automates : rétablie. Partout dans la cité, les automates d'Azrael s'arrêtent net et s'affaissent.".into() }
                    _ => "Confinement du réacteur : renforcé. Tout en bas, le grondement du réacteur baisse d'un ton. Naelia souffle : « Ça, ça pourrait nous sauver la vie. »".into() }); }
        }
        if !self.flag("aeth_systemes") && (0..3).all(|k| self.flag(&drapeau(k))) { self.camp.flags.insert("aeth_systemes".into()); self.camp.flags.insert("aeth_crise_finie".into()); self.dirty = true; self.gemme(false);
            for y in 0..4 { self.world.edit(c[0], c[1] + y, c[2], id("crystal_blue")); }
            self.notes.push("Les trois systèmes essentiels tiennent. Le cœur d'AION passe du violet au bleu ; là-haut, sur la place, la grande gemme du Puits redevient bleue, et la colonne de lumière remonte. La nuit sans Éther est finie.".into()); }
    }
}
