//! L'architecte du Néant (Aethéria, acte VI, quête 24) : Azrael s'est retranché au récepteur, l'anneau du niveau -64 des
//! profondeurs du Puits, au-dessus de la chambre du réacteur. Il paraît quand on entre dans l'anneau ; le verre ferme le
//! passage derrière vous ; mourir ou sortir remet le combat à zéro (les stabilisateurs posés restent posés).
//!
//! Trois phases, selon ses PV (qui se suivent d'une forme à l'autre : l'espèce change, pas la créature) :
//! - l'Aethérien (au-dessus des deux tiers) : des rafales d'énergie (elles s'annoncent par une lueur, puis touchent si l'on est
//!   dans sa vue), la foudre (un cercle s'annonce sous vos pieds), un bouclier qu'il lève par moments (ses blessures se
//!   referment tant qu'il tient ; la Foudre le brise) ;
//! - le Transcendant (jusqu'au tiers) : à demi fondu dans le Néant, il lévite (il vole) ; il vous soulève et vous projette
//!   (télékinésie), et allège la gravité ; la foudre continue ;
//! - l'Abomination (en dessous) : la transformation incontrôlée. Il se lie au Néant : tant que le lien tient, ses blessures se
//!   referment toutes. Les quatre socles, devant les quatre fenêtres de l'anneau, s'allument : on y pose les quatre
//!   stabilisateurs (il suffit de s'approcher avec), et le lien est coupé. Des ondes de choc partent de lui (sauter ou rouler
//!   les évite), des anomalies d'énergie s'ouvrent sous vos pas, et si le confinement du réacteur n'a pas été renforcé (la
//!   quête 23), le réacteur s'emballe et secoue tout l'anneau.
//!
//! Azrael vaincu : Naelia survit si le confinement a été renforcé (elle tenait le réacteur à la main ; il a tenu) ; sinon,
//! elle meurt en le retenant. Puis on reconfigure le Puits au pupitre du nord, et l'on remonte à la place.
use crate::aetheria::{profondeurs, world, L0};
use crate::blocks::{by_name, Id, BLOCKS};
use crate::hostile::Ai;
use crate::player::Voxels;
use crate::session::Session;

pub const FORMES: [&str; 3] = ["azrael", "azrael_transcendant", "azrael_abomination"];
/// Rafale : intervalle (s), annonce (s), dégâts, portée. Foudre : rayon, annonce (s), dégâts, intervalle par phase.
pub const RAFALE: (f64, f64, f64, f64) = (3.5, 0.7, 6.0, 22.0); pub const FOUDRE: (f64, f64, f64, [f64; 3]) = (2.5, 1.2, 12.0, [9.0, 7.0, 99.0]);
/// Bouclier : intervalle, durée (s). Télékinésie : intervalle (s). Onde : intervalle, annonce (s), rayon, dégâts.
pub const BOUCLIER: (f64, f64) = (12.0, 4.0); pub const TK: f64 = 8.0; pub const ONDE: (f64, f64, f64, f64) = (6.0, 1.0, 7.0, 10.0);
/// Anomalies : intervalle, annonce, durée (s), rayon, dégâts par seconde. Le réacteur instable : intervalle (s), dégâts.
pub const ANOMALIE: (f64, f64, f64, f64, f64) = (5.0, 1.0, 6.0, 1.8, 6.0); pub const SECOUSSE: (f64, f64) = (9.0, 5.0);

#[derive(Clone, Debug, Default)]
pub struct Azrael { /** la phase (0 : pas de combat) */ pub phase: u8, /** les PV que ses blessures retrouvent */ pub garde: f64,
    /** la rafale qui s'annonce (s), avant la prochaine ; son dernier trait (temps, d'où, où) */ pub vise: f64, rafale_cd: f64, pub trait_: Option<(f64, [f64; 3], [f64; 3])>,
    /** la foudre : où, son temps (négatif : elle s'annonce) ; avant la prochaine */ pub foudre: Option<([f64; 3], f64)>, foudre_cd: f64,
    /** le bouclier levé encore (s), avant le prochain */ pub bouclier: f64, bouclier_cd: f64,
    /** la télékinésie, la gravité allégée encore (s) et avant le prochain changement */ tk_cd: f64, pub grav: f64, grav_cd: f64,
    /** l'onde : d'où, son temps (négatif : elle s'annonce) ; avant la prochaine */ pub onde: Option<([f64; 3], f64)>, onde_cd: f64,
    /** les anomalies ouvertes : où, leur temps (négatif : elles s'annoncent) ; avant la prochaine */ pub anomalies: Vec<([f64; 3], f64)>, anom_cd: f64,
    /** avant la prochaine secousse du réacteur */ secousse_cd: f64 }

fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }
fn nom(b: Option<Id>) -> &'static str { b.map_or("", |b| BLOCKS[b as usize].name) }
fn centre(q: [i32; 3]) -> [f64; 3] { let w = world(q); [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5] }
fn d2(a: [f64; 3], b: [f64; 3]) -> f64 { (a[0] - b[0]).hypot(a[2] - b[2]) }

impl Session {
    /// Azrael (sous l'une de ses trois formes), s'il est là : son rang dans la horde.
    pub fn azrael_ici(&self) -> Option<usize> { let sp: Vec<usize> = FORMES.iter().filter_map(|f| crate::hostile::species(f)).collect(); self.horde.foes.iter().position(|f| sp.contains(&f.sp) && f.dead == 0.0) }
    fn barrage(&mut self, ferme: bool) { let s = profondeurs(); let verre = id("aether_glass");
        let e: Vec<(i32, i32, i32, Id)> = s.barrage.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], if ferme { verre } else { 0 }) }).filter(|(x, y, z, b)| { let now = self.world.get(*x, *y, *z); if *b == 0 { now == Some(verre) } else { now == Some(0) } }).collect();
        if !e.is_empty() { self.world.edit_many(&e); self.dirty = true; } }
    /// Chaque image, dans Aethéria.
    pub fn azrael_tick(&mut self, dt: f64) {
        let q = self.quest_state("a2_24"); if !(q.active() || q == crate::recit::St::Terminee) { return; }
        let s = profondeurs(); let me = self.player.p; let n = s.niveaux[3]; let (lo, hi) = (world(n.0), world(n.1));
        let dans = (0..3).all(|i| me[i] >= lo[i] as f64 - 0.5 && me[i] <= hi[i] as f64 + 1.5);
        if (me[0] - lo[0] as f64).hypot(me[2] - lo[2] as f64) > 120.0 { return; }
        // les socles : un stabilisateur posé y brille (on le repose quand les blocs sont chargés)
        for k in 0..4 { if !self.flag(&format!("aeth_socle{}", k + 1)) { continue; } let c = world(s.socles[k]); if self.world.get(c[0], c[1], c[2]) == Some(0) { self.world.edit(c[0], c[1], c[2], id("crystal_white")); self.dirty = true; } }
        // après la victoire : la reconfiguration du Puits, puis le retour à la surface
        if self.flag("aeth_azrael_vaincu") {
            let l = world(s.console); if !self.flag("aeth_puits_reconfigure") && nom(self.world.get(l[0], l[1], l[2])).starts_with("lever_on") { self.camp.flags.insert("aeth_puits_reconfigure".into()); self.dirty = true; self.sound.pickup();
                self.notes.push("Vous reprenez les schémas gravés sur l'autel du Sanctuaire originel, un réglage après l'autre. Derrière le verre, la colonne de lumière se resserre, s'apaise, puis remonte, bleue et mince : le Puits ne prélève plus qu'un filet d'énergie entre les dimensions.".into()); }
            if self.flag("aeth_puits_reconfigure") && !self.flag("aeth_cite_sauvee") && me[1] > (L0 - 2) as f64 && self.dans_la_cite() { self.camp.flags.insert("aeth_cite_sauvee".into()); self.dirty = true;
                self.notes.push("Sur la place, la gemme du Puits brille d'un bleu calme. Les habitants sortent, se comptent, s'embrassent. La cité est sauvée. Mais au palais, personne ne parle plus au nom du Conseil, et déjà, sur les marches, cinq voix réclament le pouvoir.".into()); }
            return; }
        // un coup mortel pendant qu'il est protégé (bouclier, lien au Néant) ne l'achève pas
        if self.aeth.azrael.phase != 0 { let sp: Vec<usize> = FORMES.iter().filter_map(|f| crate::hostile::species(f)).collect(); let a = &self.aeth.azrael;
            let protege = a.bouclier > 0.0 || (a.phase == 3 && (1..=4).any(|k| !self.camp.flags.contains(&format!("aeth_socle{k}")))); let g = a.garde;
            if protege { for f in self.horde.foes.iter_mut() { if sp.contains(&f.sp) && f.dead > 0.0 && f.dead < 0.5 { f.dead = 0.0; f.hp = g.min(f.max); f.state = Ai::Poursuite; } } } }
        // tombé (ses PV à zéro, hors de toute protection) : c'est fini
        if self.aeth.azrael.phase != 0 { let sp: Vec<usize> = FORMES.iter().filter_map(|f| crate::hostile::species(f)).collect(); if self.horde.foes.iter().any(|f| sp.contains(&f.sp) && f.dead > 0.0) { self.azrael_vaincu(); return; } }
        let i = self.azrael_ici();
        // l'entrée en scène, et la remise à zéro (mort, sortie)
        let Some(i) = i else {
            if self.aeth.azrael.phase != 0 { self.aeth.azrael = Azrael::default(); self.barrage(false); }
            if dans && self.dead.is_none() && q.active() { let Some(sp) = crate::hostile::species(FORMES[0]) else { return }; let at = centre(s.azrael);
                let k = self.horde.put(sp, at, (me[0] - at[0]).atan2(me[2] - at[2]), true); let f = &mut self.horde.foes[k]; f.kept = true; f.hp *= 2.0; f.max = f.hp; f.alert = 1.0; f.seen = Some(me); f.state = Ai::Poursuite;
                let a = &mut self.aeth.azrael; a.phase = 1; a.garde = f64::MAX; a.rafale_cd = 2.0; a.foudre_cd = 5.0; a.bouclier_cd = 7.0; self.barrage(true); self.dirty = true;
                self.notes.push("Azrael vous attendait. « Vous avez rallumé AION. Peu importe : le Néant n'a pas besoin d'elle. » Derrière vous, le verre referme le passage. Quelque part en dessous, Naelia court vers la chambre du réacteur.".into()); }
            return; };
        // sorti de l'anneau, ou mort : le combat s'arrête (il reprendra)
        if !dans || self.dead.is_some() { let sp: Vec<usize> = FORMES.iter().filter_map(|f| crate::hostile::species(f)).collect(); self.horde.foes.retain(|f| !sp.contains(&f.sp)); self.aeth.azrael = Azrael::default(); self.barrage(false); return; }
        let (hp, max) = (self.horde.foes[i].hp, self.horde.foes[i].max); let frac = hp / max.max(1.0);
        let phase = if frac > 2.0 / 3.0 { 1 } else if frac > 1.0 / 3.0 { 2 } else { 3 };
        if phase > self.aeth.azrael.phase { let a = &mut self.aeth.azrael; a.phase = phase; a.bouclier = 0.0; a.foudre = None;
            if let Some(sp) = crate::hostile::species(FORMES[phase as usize - 1]) { self.horde.foes[i].sp = sp; }
            if phase == 2 { a.tk_cd = 3.0; a.grav_cd = 5.0; a.foudre_cd = 4.0;
                self.notes.push("Azrael se déchire : une moitié de lui n'est plus de ce monde. Le Transcendant s'élève, lévite, et l'air se tord autour de vous.".into()); }
            if phase == 3 { a.onde_cd = 3.0; a.anom_cd = 2.0; a.secousse_cd = 4.0; a.garde = hp; a.grav = 0.0;
                self.notes.push("La transformation lui échappe : Azrael enfle, noir et sans forme, et se lie au Néant. Ses blessures se referment toutes ! Devant les quatre fenêtres de l'anneau, les socles des stabilisateurs s'allument : posez-y les quatre.".into()); } }
        let ph = self.aeth.azrael.phase; let boss = self.horde.foes[i].p; let poitrine = [boss[0], boss[1] + 1.6, boss[2]];
        // ce qui le protège : le bouclier (phase 1), le lien au Néant (phase 3, tant qu'un socle est vide)
        let poses = (0..4).filter(|k| self.flag(&format!("aeth_socle{}", k + 1))).count();
        let protege = self.aeth.azrael.bouclier > 0.0 || (ph == 3 && poses < 4);
        { let a = &mut self.aeth.azrael; let f = &mut self.horde.foes[i]; if protege { if f.hp < a.garde { f.hp = a.garde; } } else { a.garde = f.hp; } }
        // la Foudre brise son bouclier
        if self.aeth.azrael.bouclier > 0.0 { self.aeth.azrael.bouclier -= dt;
            if let Some((_, e, t)) = self.aeth.pouvoirs.eclair { if t > 0.25 && ((e[0] - poitrine[0]).powi(2) + (e[1] - poitrine[1]).powi(2) + (e[2] - poitrine[2]).powi(2)).sqrt() < 2.0 { self.aeth.azrael.bouclier = 0.0; self.notes.push("La Foudre fend le bouclier d'Azrael !".into()); } }
            if self.aeth.azrael.bouclier <= 0.0 { self.aeth.azrael.bouclier = 0.0; } }
        else if ph == 1 { self.aeth.azrael.bouclier_cd -= dt; if self.aeth.azrael.bouclier_cd <= 0.0 { self.aeth.azrael.bouclier = BOUCLIER.1; self.aeth.azrael.bouclier_cd = BOUCLIER.0; self.aeth.azrael.garde = self.horde.foes[i].hp;
            self.notes.push("Azrael lève un bouclier d'Éther : vos coups glissent dessus (la Foudre le brise).".into()); } }
        // les rafales d'énergie (phases 1 et 2)
        if let Some((t, _, _)) = self.aeth.azrael.trait_ { if self.elapsed - t > 0.25 { self.aeth.azrael.trait_ = None; } }
        if ph <= 2 { let eye = [me[0], me[1] + 1.4, me[2]]; let vue = ((eye[0] - poitrine[0]).powi(2) + (eye[1] - poitrine[1]).powi(2) + (eye[2] - poitrine[2]).powi(2)).sqrt() < RAFALE.3 && self.vue_libre(poitrine, eye);
            if self.aeth.azrael.vise > 0.0 { self.aeth.azrael.vise -= dt; if self.aeth.azrael.vise <= 0.0 { self.aeth.azrael.trait_ = Some((self.elapsed, poitrine, eye)); if vue { self.harm(RAFALE.2, "Une rafale d'Éther d'Azrael", true); } } }
            else { self.aeth.azrael.rafale_cd -= dt; if vue && self.aeth.azrael.rafale_cd <= 0.0 { self.aeth.azrael.rafale_cd = RAFALE.0; self.aeth.azrael.vise = RAFALE.1; } } }
        // la foudre : un cercle sous vos pieds
        if let Some((o, t)) = self.aeth.azrael.foudre { let t = t + dt; if t >= 0.0 { if d2(me, o) < FOUDRE.0 && (me[1] - o[1]).abs() < 3.0 { self.harm(FOUDRE.2, "La foudre d'Azrael", true); } self.aeth.azrael.foudre = None; self.aeth.azrael.trait_ = Some((self.elapsed, [o[0], o[1] + 9.0, o[2]], o)); self.sound.thump(o); } else { self.aeth.azrael.foudre = Some((o, t)); } }
        else { self.aeth.azrael.foudre_cd -= dt; if self.aeth.azrael.foudre_cd <= 0.0 { self.aeth.azrael.foudre = Some((me, -FOUDRE.1)); self.aeth.azrael.foudre_cd = FOUDRE.3[ph as usize - 1]; } }
        // la télékinésie et la gravité (phase 2)
        if ph == 2 { self.aeth.azrael.tk_cd -= dt; if self.aeth.azrael.tk_cd <= 0.0 { self.aeth.azrael.tk_cd = TK; let (dx, dz) = (me[0] - boss[0], me[2] - boss[2]); let l = dx.hypot(dz).max(0.5);
                if !self.player.fly && self.dead.is_none() && !self.creative { self.player.v = [dx / l * 7.0, 9.0, dz / l * 7.0]; self.player.ground = false; } self.notes.push("Azrael tend la main : une force vous arrache du sol et vous projette !".into()); }
            if self.aeth.azrael.grav > 0.0 { self.aeth.azrael.grav -= dt; if !self.player.fly && !self.player.ground && self.dead.is_none() { self.player.v[1] += 26.0 * 0.62 * dt; } }
            else { self.aeth.azrael.grav_cd -= dt; if self.aeth.azrael.grav_cd <= 0.0 { self.aeth.azrael.grav = 6.0; self.aeth.azrael.grav_cd = 11.0; self.notes.push("Azrael tord la gravité : vos pas vous portent trop haut.".into()); } } }
        if ph == 3 {
            // les socles : on y pose les stabilisateurs
            for k in 0..4 { let f = format!("aeth_socle{}", k + 1); if self.flag(&f) { continue; } let c = centre(s.socles[k]);
                if d2(me, c) < 2.4 && (me[1] - (c[1] - 1.0)).abs() < 2.5 { if self.count("stabilisateur") > 0 { self.take("stabilisateur", 1); self.camp.flags.insert(f); let w = world(s.socles[k]); self.world.edit(w[0], w[1], w[2], id("crystal_white")); self.dirty = true; self.sound.pickup();
                        let n = (1..=4).filter(|j| self.flag(&format!("aeth_socle{j}"))).count();
                        self.notes.push(if n == 4 { "Le quatrième stabilisateur s'enclenche. Les quatre ensemble tirent un trait de lumière à travers l'anneau : le lien d'Azrael avec le Néant se rompt ! Ses blessures ne se refermeront plus.".into() } else { format!("Le stabilisateur s'enclenche sur son socle ({n}/4) : le lien d'Azrael avec le Néant faiblit.") }); }
                    else if !self.notes.last().is_some_and(|n| n.starts_with("Un socle vide")) { self.notes.push("Un socle vide, mais plus de stabilisateur dans votre sac.".into()); } } }
            // l'onde de choc
            if let Some((o, t)) = self.aeth.azrael.onde { let t = t + dt; if t >= 0.0 { if d2(me, o) < ONDE.2 && self.player.ground { self.harm(ONDE.3, "L'onde de choc d'Azrael", true); } self.aeth.azrael.onde = None; self.sound.thump(o); } else { self.aeth.azrael.onde = Some((o, t)); } }
            else { self.aeth.azrael.onde_cd -= dt; if self.aeth.azrael.onde_cd <= 0.0 { self.aeth.azrael.onde = Some((boss, -ONDE.1)); self.aeth.azrael.onde_cd = ONDE.0; } }
            // les anomalies d'énergie
            self.aeth.azrael.anom_cd -= dt; if self.aeth.azrael.anom_cd <= 0.0 { self.aeth.azrael.anom_cd = ANOMALIE.0; self.aeth.azrael.anomalies.push((me, -ANOMALIE.1)); }
            let mut mal = 0.0; for a in self.aeth.azrael.anomalies.iter_mut() { a.1 += dt; if a.1 > 0.0 && d2(me, a.0) < ANOMALIE.3 && (me[1] - a.0[1]).abs() < 2.5 { mal += ANOMALIE.4 * dt; } }
            self.aeth.azrael.anomalies.retain(|a| a.1 < ANOMALIE.2); if mal > 0.0 { self.harm(mal, "Une anomalie d'énergie", false); }
            // le réacteur instable (sans le confinement)
            if !self.flag("aeth_confinement") { self.aeth.azrael.secousse_cd -= dt; if self.aeth.azrael.secousse_cd <= 0.0 { self.aeth.azrael.secousse_cd = SECOUSSE.0; self.harm(SECOUSSE.1, "Le réacteur instable", false); self.sound.thump(me);
                if !self.flag("aeth_reacteur_instable") { self.camp.flags.insert("aeth_reacteur_instable".into()); self.notes.push("Tout l'anneau tremble : sans confinement renforcé, le réacteur s'emballe. En bas, Naelia crie qu'elle le retient à la main.".into()); } } } }
    }
    /// Azrael tombe : le combat s'achève, Naelia survit ou non.
    pub(crate) fn azrael_vaincu(&mut self) {
        if self.flag("aeth_azrael_vaincu") { return; } self.camp.flags.insert("aeth_azrael_vaincu".into()); self.aeth.azrael = Azrael::default(); self.barrage(false); self.dirty = true;
        let vivante = self.flag("aeth_confinement");
        if vivante { self.camp.flags.insert("aeth_naelia_vivante".into()); let r = world(crate::aetheria::refuge()); if let Some(n) = self.camp.npcs.get_mut("naelia") { n.at = [r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5]; }
            self.notes.push("Azrael se défait en cendres noires, aspiré par la fissure qu'il voulait ouvrir. En bas, le réacteur gronde, puis se tait : le confinement a tenu. Naelia remonte l'escalier, noire de suie, vivante.".into()); }
        else { self.camp.flags.insert("aeth_naelia_morte".into()); self.camp.npcs.remove("naelia");
            self.notes.push("Azrael se défait en cendres noires, aspiré par la fissure qu'il voulait ouvrir. En bas, le réacteur rugit une dernière fois, puis se tait. Naelia l'a retenu à la main jusqu'au bout. Elle ne remontera pas.".into()); }
    }
    /// Ce que montre le combat : la foudre qui s'annonce (un cercle), le trait des rafales, l'onde, les anomalies, le bouclier.
    pub(crate) fn azrael_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); let a = &self.aeth.azrael; if a.phase == 0 { return o; }
        let dr = |m, r| crate::actors::Draw { m, r, view: false, local: false, hero: false, dynamic: false, hurt: 0.0 };
        let cercle = |o: &mut Vec<crate::actors::Draw>, c: [f64; 3], r: f64, n: usize, part: &str, tourne: f64| { for j in 0..n { let t = j as f64 / n as f64 * std::f64::consts::TAU + self.elapsed * tourne; o.push(dr(crate::view::trs(c[0] + t.sin() * r, c[1] + 0.15, c[2] + t.cos() * r, t, 0.0, 1.0), md.part(part))); } };
        if let Some((c, t)) = a.foudre { cercle(&mut o, c, FOUDRE.0 * (0.5 + 0.5 * (1.0 + t / FOUDRE.1)), 18, "tk_eclat", 2.0); }
        if let Some((c, t)) = a.onde { cercle(&mut o, c, ONDE.2 * (0.3 + 0.7 * (1.0 + t / ONDE.1)), 36, "onde_eclat", -1.0); }
        for (c, t) in &a.anomalies { cercle(&mut o, *c, ANOMALIE.3, 10, if *t < 0.0 { "tk_eclat" } else { "anomalie" }, 1.0); }
        if let Some((_, p, q)) = a.trait_ { let n = 14; for j in 0..=n { let t = j as f64 / n as f64; o.push(dr(crate::view::trs(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t, t * 9.0, 0.0, 1.0), md.part("foudre_trait"))); } }
        if let Some(i) = self.azrael_ici() { let b = self.horde.foes[i].p;
            if a.bouclier > 0.0 { for j in 0..16 { let t = j as f64 / 16.0 * std::f64::consts::TAU + self.elapsed * 1.5; o.push(dr(crate::view::trs(b[0] + t.sin() * 1.6, b[1] + 0.4 + (j % 4) as f64 * 0.7, b[2] + t.cos() * 1.6, t, 0.0, 1.0), md.part("vision_meca"))); } }
            if a.vise > 0.0 { for j in 0..6 { let t = self.elapsed * 6.0 + j as f64; o.push(dr(crate::view::trs(b[0] + t.cos() * 0.6, b[1] + 1.8, b[2] + t.sin() * 0.6, t, 0.0, 1.0), md.part("vision_ennemi"))); } }
            if a.phase == 3 && (0..4).any(|k| !self.flag(&format!("aeth_socle{}", k + 1))) { for j in 0..10 { let t = j as f64 / 10.0 * std::f64::consts::TAU - self.elapsed; o.push(dr(crate::view::trs(b[0] + t.sin() * 2.2, b[1] + 0.2 + (self.elapsed * 2.0 + j as f64).sin().abs() * 3.0, b[2] + t.cos() * 2.2, t, 0.0, 1.0), md.part("faille_eclat"))); } } }
        o
    }
}
