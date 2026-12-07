//! Chronos, le Gardien du Temps (Aethéria, acte V, quête 19) : sur le toit du Temple de l'Infini, la salle du Temps (un
//! grand cadran), où veille l'entité que les Anciens ont chargée de garder leurs connaissances. L'escalier du cœur du
//! temple s'ouvre quand la quête commence ; la salle a son gardien (Chronos s'éveille quand on y monte, un voile ferme
//! l'escalier derrière vous).
//!
//! Le combat alterne entre l'affrontement et les mécanismes (non enregistré : il recommence avec le combat) :
//! - quatre ancres du temps (des cristaux sur des fûts, aux quatre points du cadran) le tiennent hors du temps : tant qu'il
//!   en reste une, ses blessures se referment ; on brise une ancre en abaissant son verrou (le levier posé dessus, à la main
//!   ou par la télékinésie), par la Foudre, ou par l'Onde de choc si l'on est au pied ;
//! - il restaure ce qu'on lui brise : une ancre brisée se reforme au bout d'un temps (20 s, puis 15, puis 12) ;
//! - les quatre brisées ensemble, il se fige : huit secondes où les coups portent pour de bon ; puis les ancres reviennent ;
//! - il ralentit le temps : une bulle s'annonce sous vos pieds (un cercle), puis vous englue si vous y restez ;
//! - à 60 %, il élève les ancres hors de portée de la main (la télékinésie, la Foudre, ou un saut quand la gravité
//!   s'allège) et change la gravité (allégée : on saute trois fois plus haut ; à 30 %, alourdie : on ne saute plus) ;
//! - à 30 %, il remonte votre temps : ses aiguilles tournent à rebours, et vous voilà où vous étiez quatre secondes plus tôt.
use crate::aetheria::{infini, world, ANCRE_H};
use crate::blocks::{by_name, Id, BLOCKS};
use crate::player::Voxels;
use crate::session::Session;

pub const BOSS: &str = "chronos";
/// La bulle de temps lent : son rayon, sa durée, son annonce (s) ; le temps avant qu'une ancre brisée se reforme (par phase) ;
/// le temps où il reste figé ; la vitesse où ses blessures se referment (PV/s) ; le retour en arrière (s).
pub const BULLE: (f64, f64, f64) = (4.0, 5.0, 1.2); pub const RESTAURE: [f64; 3] = [20.0, 15.0, 12.0]; pub const FIGE: f64 = 8.0; pub const REFERME: f64 = 12.0; pub const RETOUR: f64 = 4.0;

#[derive(Clone, Debug, Default)]
pub struct Chronos { /** la phase atteinte (1 à 3) */ pub phase: u8, /** chaque ancre : 0 intacte, sinon depuis quand elle est brisée (s) */ pub brisees: [f64; 4],
    /** figé encore (s) ; les PV que ses blessures retrouvent */ pub fige: f64, pub garde: f64,
    /** la bulle de temps lent : son centre, son temps (négatif : elle s'annonce) ; avant la prochaine */ pub bulle: Option<([f64; 3], f64)>, bulle_cd: f64,
    /** la gravité changée encore (s), alourdie ou allégée ; avant le prochain changement */ pub grav: f64, pub lourde: bool, grav_cd: f64,
    /** le retour en arrière : avant le prochain, l'annonce en cours ; où l'on était */ retour_cd: f64, pub retour: f64, hist: std::collections::VecDeque<([f64; 3], f64)>,
    /** la hauteur des fûts des ancres */ pub h: i32 }

fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }
fn nom(b: Option<Id>) -> &'static str { b.map_or("", |b| BLOCKS[b as usize].name) }

impl Session {
    /// Le centre du cadran (les pieds, dans le monde).
    pub fn chronos_centre() -> [f64; 3] { let c = world(infini().cadran); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] }
    /// La case du cristal de l'ancre `k` (dans le monde), pour une hauteur de fût.
    pub fn ancre_cristal(k: usize, h: i32) -> [i32; 3] { let a = world(infini().ancres[k]); [a[0], a[1] + 1 + h, a[2]] }
    /// Poser l'ancre `k` : son fût à la hauteur `h`, son cristal (intact, ou un éclat) et son verrou.
    fn poser_ancre(&mut self, k: usize, h: i32, intacte: bool) {
        let a = world(infini().ancres[k]); let mut e: Vec<(i32, i32, i32, Id)> = (a[1] + 1..=a[1] + 3 + ANCRE_H[1]).map(|y| (a[0], y, a[2], 0)).collect();
        for y in a[1] + 1..=a[1] + h { e.push((a[0], y, a[2], id("stone_pillar"))); }
        e.push((a[0], a[1] + 1 + h, a[2], id(if intacte { "crystal_white" } else { "crystal_blue_point_up_2" }))); if intacte { e.push((a[0], a[1] + 2 + h, a[2], id("lever"))); }
        // la case est écrite deux fois (vidée, puis remplie) : la dernière l'emporte
        let mut seen = std::collections::HashMap::new(); for (x, y, z, b) in e { seen.insert((x, y, z), b); } let e: Vec<(i32, i32, i32, Id)> = seen.into_iter().map(|((x, y, z), b)| (x, y, z, b)).collect();
        self.world.edit_many(&e); self.dirty = true;
    }
    fn briser_ancre(&mut self, k: usize, comment: &str) {
        if self.aeth.chronos.brisees[k] > 0.0 { return; } self.aeth.chronos.brisees[k] = 1e-3; let h = self.aeth.chronos.h; self.poser_ancre(k, h, false);
        let c = Self::ancre_cristal(k, h); self.sound.thump([c[0] as f64, c[1] as f64, c[2] as f64]); let reste = self.aeth.chronos.brisees.iter().filter(|b| **b == 0.0).count();
        self.notes.push(if reste == 0 { format!("{comment} : la dernière ancre du temps vole en éclats !") } else { format!("{comment} : une ancre du temps vole en éclats ({reste} encore).") });
    }
    /// Chaque image, près du Temple de l'Infini : l'escalier du toit, le gardien de la salle du Temps, le combat de Chronos.
    pub fn chronos_tick(&mut self, dt: f64) {
        let s = infini(); if s.ancres.len() < 4 { return; } let c = Self::chronos_centre(); let me = self.player.p;
        if !self.in_aetheria() || (me[0] - c[0]).hypot(me[2] - c[2]) > 80.0 { return; }
        let q = self.quest_state("a2_19"); let ouvert = q.active() || q == crate::recit::St::Terminee;
        // le sceau de l'escalier du toit : il s'efface quand la quête commence
        if ouvert { let verre = by_name("aether_glass"); let p0 = world(s.sceau[0]); if self.world.get(p0[0], p0[1], p0[2]) == verre {
            let e: Vec<(i32, i32, i32, Id)> = s.sceau.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&e); self.dirty = true;
            self.notes.push("Le voile d'Éther qui scellait l'escalier du toit s'est dissipé. Là-haut, quelque chose fait tourner le temps.".into()); } }
        if ouvert && !self.mech.guards.iter().any(|g| g.species == BOSS) {
            let verre = by_name("aether_glass").unwrap_or(0);
            self.mech.guards.push(crate::mecanismes::Guard { min: world(s.arene.0), max: world(s.arene.1), species: BOSS.into(), at: c, doors: s.trou.iter().map(|q| (world(*q), verre)).collect(), state: 0 }); self.dirty = true; }
        if !self.flag("aeth_chronos_vaincu") && self.mech.guards.iter().any(|g| g.species == BOSS && g.state == 2) { self.camp.flags.insert("aeth_chronos_vaincu".into()); self.dirty = true;
            self.notes.push("Chronos s'arrête, ses aiguilles retombent. Le cadran du toit s'éteint, et le temps reprend son cours ordinaire.".into()); }
        let sp = crate::hostile::species(BOSS); let boss = self.horde.foes.iter().position(|f| Some(f.sp) == sp && f.dead == 0.0);
        let Some(i) = boss else {
            // pas de combat : les ancres reviennent à leur repos (intactes, basses)
            if self.aeth.chronos.phase != 0 || self.aeth.chronos.h != ANCRE_H[0] || self.aeth.chronos.brisees.iter().any(|b| *b > 0.0) { if self.world.get(world(s.ancres[0])[0], world(s.ancres[0])[1], world(s.ancres[0])[2]).is_some() {
                self.aeth.chronos = Chronos { h: ANCRE_H[0], ..Chronos::default() }; for k in 0..4 { self.poser_ancre(k, ANCRE_H[0], true); } } }
            return; };
        if self.aeth.chronos.h == 0 { self.aeth.chronos.h = ANCRE_H[0]; }
        let (hp, max) = (self.horde.foes[i].hp, self.horde.foes[i].max); if self.aeth.chronos.phase == 0 { self.aeth.chronos.garde = max; }
        let frac = hp / max.max(1.0); let phase = if frac > 0.6 { 1 } else if frac > 0.3 { 2 } else { 3 };
        if phase > self.aeth.chronos.phase {
            self.notes.push(match phase { 1 => "Chronos, le Gardien du Temps, s'éveille. Quatre ancres le tiennent hors du temps : brisez-les (leur verrou, la Foudre, l'Onde), et il se figera.",
                2 => "Chronos élève ses ancres hors de portée de la main et tord la gravité ! (télékinésie, Foudre, ou un saut quand elle s'allège)", _ => "Les aiguilles de Chronos s'affolent : il remonte le temps, le vôtre aussi !" }.into());
            if phase == 2 { self.aeth.chronos.h = ANCRE_H[1]; for k in 0..4 { let intacte = self.aeth.chronos.brisees[k] == 0.0; self.poser_ancre(k, ANCRE_H[1], intacte); } }
            if phase >= 2 { self.horde.foes[i].speed *= 1.15; }
            let ch = &mut self.aeth.chronos; ch.phase = phase; ch.bulle_cd = 5.0; ch.grav_cd = 4.0; ch.retour_cd = 6.0;
        }
        let h = self.aeth.chronos.h; let ph = self.aeth.chronos.phase.max(1) as usize - 1;
        // les verrous abaissés, la Foudre, l'Onde : les ancres se brisent
        for k in 0..4 { if self.aeth.chronos.brisees[k] > 0.0 { continue; } let cr = Self::ancre_cristal(k, h); let l = [cr[0], cr[1] + 1, cr[2]];
            if nom(self.world.get(l[0], l[1], l[2])).starts_with("lever_on") { self.briser_ancre(k, "Le verrou cède"); continue; }
            let ctr = [cr[0] as f64 + 0.5, cr[1] as f64 + 0.5, cr[2] as f64 + 0.5];
            if let Some((_, e, t)) = self.aeth.pouvoirs.eclair { if t > 0.25 && ((e[0] - ctr[0]).powi(2) + (e[1] - ctr[1]).powi(2) + (e[2] - ctr[2]).powi(2)).sqrt() < 1.3 { self.briser_ancre(k, "La Foudre frappe le cristal"); continue; } }
            if let Some((o, age)) = self.aeth.pouvoirs.onde { if age < 0.06 && (o[0] - ctr[0]).hypot(o[2] - ctr[2]) < crate::pouvoirs::ONDE.0 + 0.5 && (ctr[1] - o[1]).abs() < 4.5 { self.briser_ancre(k, "L'Onde de choc ébranle le fût"); continue; } } }
        // il restaure ce qu'on lui brise (sauf s'il est figé)
        let fige = self.aeth.chronos.fige > 0.0;
        if !fige { for k in 0..4 { if self.aeth.chronos.brisees[k] == 0.0 { continue; } self.aeth.chronos.brisees[k] += dt;
            if self.aeth.chronos.brisees[k] > RESTAURE[ph] && self.aeth.chronos.brisees.iter().any(|b| *b == 0.0) { self.aeth.chronos.brisees[k] = 0.0; self.poser_ancre(k, h, true); self.notes.push("Chronos remonte le temps : une ancre brisée se reforme, éclat par éclat.".into()); } } }
        // les quatre brisées : il se fige
        if !fige && self.aeth.chronos.brisees.iter().all(|b| *b > 0.0) { self.aeth.chronos.fige = FIGE; self.sound.thump(self.horde.foes[i].p); self.notes.push("Chronos se fige, ses aiguilles arrêtées : frappez, ses blessures ne se refermeront pas !".into()); }
        if self.aeth.chronos.fige > 0.0 { self.aeth.chronos.fige -= dt; let f = &mut self.horde.foes[i]; f.broken = f.broken.max(0.2); f.wind = 0.0; f.lunge = 0.0; f.speed = 0.0; self.aeth.chronos.garde = f.hp;
            if self.aeth.chronos.fige <= 0.0 { self.aeth.chronos.fige = 0.0; self.aeth.chronos.brisees = [0.0; 4]; for k in 0..4 { self.poser_ancre(k, h, true); } self.notes.push("Les aiguilles repartent : les quatre ancres du temps se reforment.".into()); }
            return; }
        // tant qu'une ancre tient, ses blessures se referment
        { let f = &mut self.horde.foes[i]; let g = self.aeth.chronos.garde; if f.hp < g { f.hp = (f.hp + REFERME * dt).min(g); } else { self.aeth.chronos.garde = f.hp; } }
        // la bulle de temps lent
        self.aeth.chronos.bulle_cd -= dt;
        if let Some((o, t)) = self.aeth.chronos.bulle { let t = t + dt; self.aeth.chronos.bulle = if t > BULLE.1 { None } else { Some((o, t)) };
            if t > 0.0 && (me[0] - o[0]).hypot(me[2] - o[2]) < BULLE.0 && (me[1] - o[1]).abs() < 3.0 { if self.snare < 0.05 { self.notes.push("Le temps s'épaissit autour de vous : sortez de la bulle !".into()); } self.snare = self.snare.max(0.2); } }
        else if self.aeth.chronos.bulle_cd <= 0.0 { self.aeth.chronos.bulle = Some((me, -BULLE.2)); self.aeth.chronos.bulle_cd = [11.0, 9.0, 7.0][ph]; }
        // la gravité (à partir de la phase 2)
        if self.aeth.chronos.phase >= 2 { if self.aeth.chronos.grav > 0.0 { self.aeth.chronos.grav -= dt; let lourde = self.aeth.chronos.lourde; if self.aeth.chronos.grav <= 0.0 { self.notes.push("La gravité redevient ce qu'elle était.".into()); }
                if !self.player.fly && self.dead.is_none() { if lourde { if self.player.v[1] > 1.0 { self.player.v[1] = 1.0; } } else if !self.player.ground { self.player.v[1] += 26.0 * 0.62 * dt; } } }
            else { let ch = &mut self.aeth.chronos; ch.grav_cd -= dt; if ch.grav_cd <= 0.0 { ch.grav = 6.0; ch.lourde = ch.phase >= 3 && !ch.lourde; ch.grav_cd = 9.0; let l = ch.lourde;
                self.notes.push(if l { "Chronos alourdit la gravité : impossible de sauter !" } else { "Chronos allège la gravité : un saut vous porte trois fois plus haut !" }.into()); } } }
        // le retour en arrière (phase 3)
        let now = self.elapsed; { let ch = &mut self.aeth.chronos; ch.hist.push_back((me, now)); while ch.hist.front().is_some_and(|x| now - x.1 > RETOUR + 1.0) { ch.hist.pop_front(); } }
        if self.aeth.chronos.phase >= 3 { if self.aeth.chronos.retour > 0.0 { self.aeth.chronos.retour -= dt; if self.aeth.chronos.retour <= 0.0 { if let Some((p, _)) = self.aeth.chronos.hist.iter().find(|x| now - x.1 <= RETOUR).copied() { self.player.p = p; self.player.v = [0.0; 3]; self.notes.push("Le monde se rembobine : vous voilà où vous étiez quatre secondes plus tôt.".into()); } } }
            else { self.aeth.chronos.retour_cd -= dt; if self.aeth.chronos.retour_cd <= 0.0 { self.aeth.chronos.retour = 1.3; self.aeth.chronos.retour_cd = 13.0; self.notes.push("Les aiguilles de Chronos tournent à rebours…".into()); } } }
    }
    /// Ce que montre le combat : la bulle de temps lent (un cercle d'éclats qui se resserre quand elle s'annonce).
    pub(crate) fn chronos_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); let Some((c, t)) = self.aeth.chronos.bulle else { return o };
        let r = if t < 0.0 { BULLE.0 * (0.6 + 0.4 * (1.0 + t / BULLE.2)) } else { BULLE.0 }; let n = 28;
        for j in 0..n { let a = j as f64 / n as f64 * std::f64::consts::TAU + self.elapsed * if t < 0.0 { 2.0 } else { -0.6 }; let y = c[1] + 0.15 + if t < 0.0 { 0.0 } else { 0.25 * (self.elapsed * 3.0 + j as f64).sin().abs() };
            o.push(crate::actors::Draw { m: crate::view::trs(c[0] + a.sin() * r, y, c[2] + a.cos() * r, a, 0.0, 1.0), r: md.part(if t < 0.0 { "tk_eclat" } else { "anomalie" }), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); }
        o
    }
}
