//! La Forge primordiale (Aethéria, acte III, quête 12) : la salle ronde au cœur du grand volcan, où dort le Titan de
//! Bronze. Le maître des forges ouvre la grille de la tour d'escalier quand la quête commence ; la salle a son gardien
//! (le Titan, qui s'éveille quand on y entre, et la grille du couloir retombe derrière vous).
//!
//! Le combat, au-delà de celui d'un gardien ordinaire (non enregistré : il recommence avec le combat) :
//! 1. le Titan frappe le sol de ses deux poings (une onde de choc qu'on fuit, ou qu'on esquive d'une roulade) ;
//! 2. à 60 % il chauffe au rouge : il va plus vite, frappe plus souvent, et appelle des automates de la Forge ;
//! 3. à 30 % ses plaques se fendent : l'onde revient sans cesse.
//! Les quatre vannes de trempe (des leviers entre la douve et la paroi) versent l'eau froide sur le moule du centre : si le
//! Titan s'y tient, le bronze se contracte, il chancelle et se fend (une part de sa vie). Une vanne se recharge en 15 s.
use crate::aetheria::{forge, world};
use crate::blocks::{by_name, BLOCKS};
use crate::noise::hash_float;
use crate::player::Voxels;
use crate::session::Session;

pub const BOSS: &str = "titan_bronze";
/// L'onde de choc (portée, dégâts), le rayon du moule, la recharge d'une vanne (s), le chancellement de la trempe (s).
pub const ONDE: (f64, f64) = (7.0, 14.0); pub const MOULE: f64 = 6.5; pub const VANNE_CD: f64 = 15.0; pub const TREMPE: f64 = 4.0;

#[derive(Clone, Debug, Default)]
pub struct Titan { /** la phase atteinte (1 à 3) */ pub phase: u8, /** avant la prochaine onde ; l'onde qui se prépare (s) */ pub wave_cd: f64, pub wind: f64,
    /** il chancelle encore (s) */ pub stun: f64, /** la recharge de chaque vanne (s) */ pub vannes: [f64; 4] }

impl Session {
    /// Le centre du moule, dans le monde (les pieds).
    pub fn primo_centre() -> [f64; 3] { let c = world(forge().primo.centre); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] }
    /// Chaque image, près de la Forge primordiale : la grille de la tour, le gardien de la salle, le combat du Titan.
    pub fn primo_tick(&mut self, dt: f64) {
        let p = &forge().primo; if p.vannes.is_empty() { return; } let c = Self::primo_centre(); let me = self.player.p;
        if (me[0] - c[0]).hypot(me[2] - c[2]) > 90.0 { return; }
        let q = self.quest_state("a2_12"); let ouverte = q.active() || q == crate::recit::St::Terminee;
        // la grille du bas de la tour : le maître des forges l'a ouverte
        if ouverte { let bars = by_name("iron_bars"); let mut opened = false;
            for b in &p.porte { let w = world(*b); if self.world.get(w[0], w[1], w[2]) == bars { self.world.edit(w[0], w[1], w[2], 0); opened = true; } }
            if opened && !self.flag("aeth_tour_ouverte") { self.camp.flags.insert("aeth_tour_ouverte".into()); self.notes.push("La grille de la tour d'escalier est ouverte : le maître des forges a tiré le verrou.".into()); self.dirty = true; } }
        // le gardien de la salle : le Titan (une fois la quête commencée)
        if ouverte && !self.mech.guards.iter().any(|g| g.species == BOSS) {
            let bars = by_name("iron_bars").unwrap_or(0);
            self.mech.guards.push(crate::mecanismes::Guard { min: world(p.lo), max: world(p.hi), species: BOSS.into(), at: c, doors: p.grille.iter().map(|g| (world(*g), bars)).collect(), state: 0 }); self.dirty = true; }
        let sp = crate::hostile::species(BOSS); let boss = self.horde.foes.iter().position(|f| Some(f.sp) == sp && f.dead == 0.0);
        // les vannes de trempe : un levier abaissé se relève de lui-même, et se recharge
        let is_on = |s: &Self, q: [i32; 3]| s.world.get(q[0], q[1], q[2]).is_some_and(|x| BLOCKS[x as usize].name.split('@').next() == Some("lever_on"));
        for k in 0..4 { self.aeth.titan.vannes[k] = (self.aeth.titan.vannes[k] - dt).max(0.0); let v = world(p.vannes[k]); if !is_on(self, v) { continue; }
            let face = self.world.get(v[0], v[1], v[2]).map(|x| BLOCKS[x as usize].name.split('@').nth(1).unwrap_or("").to_string()).unwrap_or_default();
            if let Some(nid) = by_name(&if face.is_empty() { "lever".to_string() } else { format!("lever@{face}") }) { self.world.edit(v[0], v[1], v[2], nid); }
            if self.aeth.titan.vannes[k] > 0.0 { self.notes.push("La vanne gargouille : sa citerne n'est pas encore pleine.".into()); continue; }
            self.aeth.titan.vannes[k] = VANNE_CD; self.sound.splash(0.8);
            match boss { Some(i) if (self.horde.foes[i].p[0] - c[0]).hypot(self.horde.foes[i].p[2] - c[2]) < MOULE => { let f = &mut self.horde.foes[i]; f.hp = (f.hp - 0.12 * f.max).max(1.0); f.lunge = 0.0; self.aeth.titan.stun = TREMPE;
                    self.notes.push("L'eau froide s'abat sur le moule : le bronze du Titan se contracte et se fend, il chancelle !".into()); }
                Some(_) => self.notes.push("La trempe siffle sur le moule vide : attirez d'abord le Titan au centre.".into()),
                None => self.notes.push("La vanne crache un nuage de vapeur sur le moule.".into()) } }
        let Some(i) = boss else { if self.aeth.titan.phase != 0 { let v = self.aeth.titan.vannes; self.aeth.titan = Titan { vannes: v, ..Titan::default() }; } return; };
        let (hp, max) = (self.horde.foes[i].hp, self.horde.foes[i].max); let frac = hp / max.max(1.0); let phase = if frac > 0.6 { 1 } else if frac > 0.3 { 2 } else { 3 };
        if phase > self.aeth.titan.phase {
            self.notes.push(match phase { 1 => "Le Titan de Bronze se lève de son moule. Quand il lève les poings, éloignez-vous ou roulez ! Les vannes de trempe, autour, refroidissent le moule.",
                2 => "Le Titan chauffe au rouge : il frappe plus vite, et les automates de la Forge accourent !", _ => "Les plaques du Titan se fendent : son cœur d'Éther luit. Il frappe le sol sans relâche !" }.into());
            if phase >= 2 { self.horde.foes[i].speed *= 1.2; }
            self.aeth.titan.phase = phase; self.aeth.titan.wave_cd = if phase == 1 { 4.0 } else { 2.5 };
        }
        // la trempe : il chancelle, immobile
        self.aeth.titan.stun = (self.aeth.titan.stun - dt).max(0.0);
        let f = &mut self.horde.foes[i]; if self.aeth.titan.stun > 0.0 { f.broken = f.broken.max(self.aeth.titan.stun); f.state = crate::hostile::Ai::Combat; f.lost = 0.0; f.lunge = 0.0; f.wind = 0.0; f.speed = 0.0; }
        let stunned = f.broken > 0.0 || self.aeth.titan.stun > 0.0;
        // l'onde de choc : il lève les deux poings, puis frappe le sol
        if stunned { self.aeth.titan.wind = 0.0; return; }
        if self.aeth.titan.wind > 0.0 { self.aeth.titan.wind -= dt; if self.aeth.titan.wind <= 0.0 { let p = self.horde.foes[i].p; let d = (me[0] - p[0]).hypot(me[2] - p[2]); self.sound.thump(p);
                if d < ONDE.0 && (me[1] - p[1]).abs() < 2.5 { self.harm(ONDE.1 + 2.0 * (self.aeth.titan.phase as f64 - 1.0), "L'onde de choc du Titan de Bronze", true); let k = 10.0 / d.max(0.5); self.player.v[0] += (me[0] - p[0]) * k * 0.3; self.player.v[2] += (me[2] - p[2]) * k * 0.3; self.player.v[1] = self.player.v[1].max(5.5); } } }
        else { self.aeth.titan.wave_cd -= dt; if self.aeth.titan.wave_cd <= 0.0 { let ph = self.aeth.titan.phase; self.aeth.titan.wave_cd = [7.0, 5.0, 3.6][(ph.max(1) - 1) as usize] + hash_float((self.elapsed * 10.0) as i32, 5, 9, 2) * 1.5;
                self.aeth.titan.wind = 1.1; self.horde.foes[i].lunge = 0.0; self.notes.push("Le Titan lève les deux poings : éloignez-vous !".into()); } }
    }
}
