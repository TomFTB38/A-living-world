//! La corruption du Néant : une progression liée au récit, jamais au temps de jeu (qui bâtit sa maison cent heures sans
//! suivre la campagne n'est pas puni). Cinq phases :
//! 1. **le calme** : avant le présage ; rien ;
//! 2. **le réveil** (le présage a eu lieu) : des créatures corrompues, ponctuellement (le danger de la nuit monte d'un cran
//!    près des sceaux brisés) ;
//! 3. **la propagation** (la cité engloutie visitée, ou la forêt sans vie en cours) : autour des sceaux brisés (cent
//!    soixante pas), le danger monte de deux crans, le ciel se voile de violet, la brume s'épaissit ; partout, un peu ;
//! 4. **la résistance** (la forêt sans vie libérée) : les villages s'organisent (la rumeur le dit), le danger monte encore ;
//! 5. **les conséquences** (la décision finale) : la renaissance efface la corruption ; le nouveau gardien la garde faible
//!    autour des sceaux ; l'héritier du Néant la laisse dans certaines régions.
//! À chaque changement de phase, une note et une rumeur. `Camp::void` (0 à 1, lissé) est ce que le rendu voit : le ciel et
//! la brume. Vérifié par `tests/campagne.rs`.
use crate::recit::St;
use crate::session::Session;

/// Les lieux autour desquels la corruption s'étend (ceux dont le sceau a cédé, et la capitale).
pub const ZONES: [&str; 4] = ["temple", "cite", "foret", "capitale"];
/// Le rayon d'une zone corrompue.
pub const RADIUS: f64 = 160.0;
pub const NAMES: [&str; 6] = ["", "le calme", "le réveil", "la propagation", "la résistance", "les conséquences"];

impl Session {
    /// La phase de la corruption (1 à 5), selon où en est le récit.
    pub fn corruption_phase(&self) -> u8 {
        if ["fin_renaissance", "fin_gardien", "fin_heritier"].iter().any(|f| self.flag(f)) { return 5; }
        if self.quest_state("ch5") == St::Terminee { return 4; }
        if self.quest_state("ch4") == St::Terminee || self.quest_state("ch5").active() { return 3; }
        if self.camp.started { 2 } else { 1 }
    }
    /// À quel point ce lieu est corrompu (0 à 1) : près d'une zone, selon la phase et la fin choisie.
    pub fn corruption_at(&self, p: [f64; 3]) -> f64 {
        let ph = self.corruption_phase(); if ph < 3 || self.flag("fin_renaissance") { return 0.0; }
        let k = if self.flag("fin_gardien") { 0.4 } else { 1.0 };
        ZONES.iter().filter_map(|l| self.site(l)).map(|o| { let d = (o[0] as f64 - p[0]).hypot(o[2] as f64 - p[2]); (1.0 - d / RADIUS).clamp(0.0, 1.0) }).fold(0.0, f64::max) * k
    }
    /// Le surcroît de danger (l'« événement » du calcul du danger) que la corruption ajoute ici.
    pub fn corruption_danger(&self, p: [f64; 3]) -> i32 {
        let ph = self.corruption_phase(); let base = match ph { 4 => 1, 5 if self.flag("fin_heritier") => 1, _ => 0 };
        let zone = self.corruption_at(p); base + if zone > 0.0 { (if ph >= 4 { 2 } else { 1 }) + (zone > 0.6) as i32 } else { 0 }
    }
    /// Chaque image : la phase (une note et une rumeur quand elle change), le voile du ciel autour du joueur.
    pub(crate) fn corruption_tick(&mut self, dt: f64) {
        let ph = self.corruption_phase();
        if ph != self.camp.phase { let was = self.camp.phase; self.camp.phase = ph; self.dirty = true;
            if was != 0 && ph > was || (was == 5) != (ph == 5) { let (note, rumor) = match ph {
                2 => ("La corruption s'éveille : des créatures étranges rôdent près des lieux anciens.", "Des bêtes qu'on n'avait jamais vues rôdent la nuit autour des vieilles pierres."),
                3 => ("La corruption se propage : autour des sceaux brisés, le ciel se voile et les créatures se multiplient.", "Autour des ruines, l'herbe grisaille et les bêtes deviennent folles. Des familles quittent les hameaux trop proches."),
                4 => ("La résistance s'organise : les villages renforcent leurs palissades et accueillent les réfugiés.", "Les villages se préparent : on double les guetteurs, on échange du grain contre des armes, on accueille ceux qui fuient."),
                _ => if self.flag("fin_renaissance") { ("Le monde se relève : la corruption reflue, région après région.", "Les bêtes corrompues ont disparu. On replante autour des vieilles pierres.") }
                     else if self.flag("fin_gardien") { ("Le monde retrouve une paix fragile : les sceaux tiennent, et il faudra les garder.", "On dit qu'un gardien veille désormais sur les sceaux. Les ruines restent froides la nuit.") }
                     else { ("Le Néant s'est glissé en vous. Certaines régions restent corrompues, et certains peuples vous craignent.", "On parle d'un voyageur qui porte le Néant en lui. Certains villages ferment leurs portes ; d'autres lui envoient des présents.") } };
                self.notes.push(format!("Corruption : {}. {note}", NAMES[ph as usize])); let day = (self.hours / 24.0).floor() as i64; self.politics.news.push((day, rumor.to_string())); } }
        let global = match ph { 3 => 0.08, 4 => 0.15, 5 if self.flag("fin_heritier") => 0.12, _ => 0.0 };
        let target = (self.corruption_at(self.player.p) + global).min(1.0); self.camp.void += (target - self.camp.void) * (dt / 3.0).min(1.0);
    }
}
