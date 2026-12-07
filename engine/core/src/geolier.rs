//! Le niveau inférieur de la Prison des Sans-Noms (Aethéria, acte IV, quêtes 15 et 16) : la mère de Naelia, le dossier du
//! Puits, le levier qui ouvre les cellules ; puis la Fosse et son maître, le Geôlier éternel.
//!
//! Le combat du Geôlier (en plus de celui d'un gardien ordinaire ; non enregistré, il recommence avec le combat) :
//! 1. il fait tournoyer sa chaîne et la lance : qui est à portée et ne roule pas est ramené à lui ; les yeux de la Fosse le
//!    renseignent (s'ils vous voient, il relance aussitôt) ;
//! 2. à 66 % il ouvre les défenses de la Fosse : deux bouches de feu s'allument (on les voit rougir d'abord) et brûlent ;
//! 3. à 33 % ses protections tombent, la voûte craque, il s'enfuit par la galerie d'évacuation. La prison s'effondre : il
//!    reste 50 secondes. On le poursuit, ou l'on retourne faire sortir la mère de Naelia et les prisonniers.
use crate::aetheria::{citadelle, world, DIMS};
use crate::blocks::{by_name, BLOCKS};
use crate::player::Voxels;
use crate::session::Session;

pub const BOSS: &str = "geolier";
/// La chaîne : portée (blocs), la mise en garde (s), les dégâts. Les bouches de feu : l'avertissement, la brûlure (s),
/// les dégâts par demi-seconde. L'effondrement (s).
pub const CHAINE: (f64, f64, f64) = (11.0, 0.9, 8.0); pub const BOUCHE: (f64, f64, f64) = (1.2, 1.8, 5.0); pub const EFFONDREMENT: f64 = 50.0;

#[derive(Clone, Debug, Default)]
pub struct Geolier { /** la phase atteinte (1 à 3) */ pub phase: u8, /** avant le prochain jet de chaîne ; le jet qui se prépare ; la chaîne tendue (s) */ pub chain_cd: f64, pub wind: f64, pub pull: f64,
    /** le cycle des bouches de feu (s) ; les deux bouches du cycle ; brûlure (demi-seconde) */ pub bt: f64, pub bouches: [usize; 2], pub burn_t: f64,
    /** l'effondrement en cours (secondes restantes) ; les gravats déjà tombés */ pub chute: Option<f64>, pub gravats: usize,
    /** il s'enfuit : l'étape de son chemin */ pub fuit: Option<usize> }

impl Session {
    fn geo_w(q: [i32; 3]) -> [f64; 3] { let w = world(q); [w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5] }
    /// L'état d'une bouche de feu : 0 éteinte, 1 qui rougit (attention), 2 qui brûle.
    pub fn bouche_etat(&self, k: usize) -> u8 { let g = &self.aeth.geolier; if g.phase < 2 || g.fuit.is_some() || !g.bouches.contains(&k) { return 0; } if g.bt < BOUCHE.0 { 1 } else if g.bt < BOUCHE.0 + BOUCHE.1 { 2 } else { 0 } }
    /// Chaque image, près des cachots du bas.
    pub fn geolier_tick(&mut self, dt: f64) {
        let p = &citadelle().cachots; if p.bouches.is_empty() { return; } let me = self.player.p; let c = Self::geo_w(p.fosse_c);
        if (me[0] - c[0]).hypot(me[2] - c[2]) > 120.0 { return; }
        let (lo, hi) = (world(p.bas_niveau.0), world(p.bas_niveau.1)); let dedans = (0..3).all(|i| me[i] >= lo[i] as f64 - 1.0 && me[i] <= hi[i] as f64 + 1.0);
        let q15 = self.quest_state("a2_15"); let q16 = self.quest_state("a2_16");
        // le dossier du Puits, sur le bureau du Geôlier
        if dedans && q15.active() && !self.flag("aeth_dossier_pose") && { let b = Self::geo_w(p.bureau); (me[0] - b[0]).hypot(me[2] - b[2]) < 7.0 } { let b = Self::geo_w(p.bureau); // (posé quand on entre dans le bureau : le voir compte pour l'objectif)
            self.spill("dossier_puits", 1, [b[0], b[1] + 1.0, b[2]]); self.camp.flags.insert("aeth_dossier_pose".into()); self.dirty = true; }
        // le levier du bureau : les cellules s'ouvrent (une fois la mère retrouvée)
        if !self.flag("aeth_cellules_ouvertes") && (q15.active() || q16.active()) && self.camp.done.contains("a2_15.mere") { let q = world(p.levier);
            if self.world.get(q[0], q[1], q[2]).is_some_and(|b| BLOCKS[b as usize].name.starts_with("lever_on")) {
                let bars = by_name("iron_bars"); let e: Vec<(i32, i32, i32, crate::blocks::Id)> = p.barreaux.iter().map(|b| world(*b)).filter(|b| self.world.get(b[0], b[1], b[2]) == bars).map(|b| (b[0], b[1], b[2], 0)).collect(); self.world.edit_many(&e);
                self.camp.flags.insert("aeth_cellules_ouvertes".into()); self.notes.push("Les barreaux des cellules remontent dans un grincement. Les prisonniers sortent, hagards. La seule issue, dit-on : la galerie, au-delà de la Fosse.".into()); self.dirty = true; } }
        // le gardien de la Fosse : le Geôlier, une fois la quête 16 commencée
        if q16.active() && !self.flag("aeth_geolier_fini") && !self.mech.guards.iter().any(|g| g.species == BOSS) {
            let bars = by_name("iron_bars").unwrap_or(0); self.mech.guards.push(crate::mecanismes::Guard { min: world(p.fosse.0), max: world(p.fosse.1), species: BOSS.into(), at: c, doors: p.grilles.iter().map(|g| (world(*g), bars)).collect(), state: 0 }); self.dirty = true; }
        self.geolier_effondrement(dt);
        let sp = crate::hostile::species(BOSS); let Some(i) = self.horde.foes.iter().position(|f| Some(f.sp) == sp && f.dead == 0.0) else {
            // tombé sous vos coups (pendant sa fuite, ou avant qu'il ne fuie : la voûte s'effondre quand même) ; s'il a
            // seulement disparu (vous avez quitté la Fosse, le combat recommencera), rien n'est acquis
            if self.aeth.geolier.phase > 0 { let mort = self.horde.foes.iter().any(|f| Some(f.sp) == sp && f.dead > 0.0);
                if mort { self.camp.flags.insert("aeth_geolier_fini".into()); self.camp.flags.insert("aeth_geolier_mort".into());
                    self.notes.push("Le Geôlier éternel s'effondre, ses chaînes cliquetant une dernière fois.".into());
                    if self.aeth.geolier.chute.is_none() && !self.flag("aeth_effondrement_fini") { self.aeth.geolier.chute = Some(EFFONDREMENT); self.notes.push("En tombant, il arrache les chaînes de la voûte : la prison s'effondre ! Faites sortir la mère de Naelia.".into()); } }
                else if self.aeth.geolier.fuit.is_some() { self.camp.flags.insert("aeth_geolier_enfui".into()); self.notes.push("Le Geôlier s'est perdu dans les éboulis de la galerie. On le reverra.".into()); } // laissé loin derrière : il s'est échappé
                let (ch, gr) = (self.aeth.geolier.chute, self.aeth.geolier.gravats); self.aeth.geolier = Geolier { chute: ch, gravats: gr, ..Default::default() }; self.dirty = true; }
            return; };
        let (hp, max) = (self.horde.foes[i].hp, self.horde.foes[i].max); let frac = hp / max.max(1.0); let phase = if frac > 0.66 { 1 } else if frac > 0.33 { 2 } else { 3 };
        if phase > self.aeth.geolier.phase {
            self.notes.push(match phase { 1 => "Le Geôlier éternel se dresse au fond de la Fosse : « Encore un numéro. » Quand il fait tournoyer sa chaîne, roulez !",
                2 => "Le Geôlier abat son poing sur un levier : les défenses de la Fosse s'ouvrent. Des bouches de feu rougissent dans le sol !",
                _ => "Les plaques du Geôlier tombent, la voûte craque : il s'enfuit par la galerie ! La prison s'effondre. Le poursuivre, ou faire sortir la mère de Naelia ?" }.into());
            if phase == 3 { self.geolier_fuite_commence(i); }
            self.aeth.geolier.phase = phase; self.aeth.geolier.chain_cd = 2.0; }
        if let Some(step) = self.aeth.geolier.fuit { self.geolier_fuite(i, step, dt); return; }
        let ps = Self::geo_w(p.fosse_c);
        // les yeux de la Fosse : s'ils vous voient, il sait où vous êtes et relance sa chaîne
        let vu = p.yeux_fosse.iter().any(|(e, yaw, amp)| { let e = [e[0] + DIMS[0].center[0] as f64, e[1], e[2] + DIMS[0].center[1] as f64]; let cap = yaw + amp * (self.elapsed * 0.5).sin(); let d = [me[0] - e[0], me[2] - e[2]];
            d[0].hypot(d[1]) < 16.0 && ((d[0].atan2(d[1]) - cap + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI).abs() < 0.4 });
        // la chaîne : il la fait tournoyer, puis la lance ; tendue, elle vous ramène à lui
        let f = self.horde.foes[i].p; let d = (me[0] - f[0]).hypot(me[2] - f[2]); let g = &mut self.aeth.geolier;
        g.pull = (g.pull - dt).max(0.0); g.chain_cd -= dt * if vu { 3.0 } else { 1.0 };
        if g.wind > 0.0 { g.wind -= dt; if g.wind <= 0.0 { if d < CHAINE.0 + 1.0 && (me[1] - f[1]).abs() < 3.0 && !self.player.rolling() && !self.creative { g.pull = 0.35; self.harm(CHAINE.2, "La chaîne du Geôlier éternel", true);
                { let k = (d - 1.6).max(0.0) / d.max(0.1) * 3.2; self.player.v[0] -= (me[0] - f[0]) * k; self.player.v[2] -= (me[2] - f[2]) * k; self.player.v[1] = self.player.v[1].max(3.0); } } } }
        else if g.chain_cd <= 0.0 && d > 3.5 && d < CHAINE.0 { g.wind = CHAINE.1; g.chain_cd = if phase == 1 { 6.0 } else { 4.5 }; self.notes.push("Le Geôlier fait tournoyer sa chaîne au-dessus de sa tête !".into()); self.sound.swing(Some("sword"), 0.6); }
        // les bouches de feu (phase 2 et au-delà)
        if phase >= 2 { let g = &mut self.aeth.geolier; g.bt += dt; let cycle = BOUCHE.0 + BOUCHE.1 + 2.0;
            if g.bt >= cycle { g.bt = 0.0; let k = ((self.elapsed * 7.0) as usize) % 4; g.bouches = [k, (k + 1 + ((self.elapsed * 3.0) as usize) % 3) % 4]; }
            let brule = (0..4).any(|k| self.bouche_etat(k) == 2 && { let b = Self::geo_w(p.bouches[k]); (me[0] - b[0]).hypot(me[2] - b[2]) < 1.8 && (me[1] - b[1]).abs() < 1.5 });
            self.aeth.geolier.burn_t -= dt; if brule && self.aeth.geolier.burn_t <= 0.0 { self.aeth.geolier.burn_t = 0.5; self.harm(BOUCHE.2, "Les bouches de feu de la Fosse", false); } }
        let _ = ps;
    }
    /// À 33 % : la grille se relève, le combat de gardien s'arrête (il fuit hors de la Fosse), l'effondrement commence.
    fn geolier_fuite_commence(&mut self, _i: usize) {
        let p = &citadelle().cachots; if let Some(g) = self.mech.guards.iter_mut().find(|g| g.species == BOSS) { g.state = 2; }
        let bars = by_name("iron_bars"); let e: Vec<(i32, i32, i32, crate::blocks::Id)> = p.grilles.iter().map(|g| world(*g)).filter(|g| self.world.get(g[0], g[1], g[2]) == bars).map(|g| (g[0], g[1], g[2], 0)).collect(); self.world.edit_many(&e);
        self.aeth.geolier.fuit = Some(0); self.aeth.geolier.chute = Some(EFFONDREMENT); self.camp.flags.insert("aeth_geolier_fini".into()); self.dirty = true;
    }
    /// Sa fuite : vers la galerie, puis le long d'elle ; au bout, il disparaît.
    fn geolier_fuite(&mut self, i: usize, step: usize, dt: f64) {
        let p = &citadelle().cachots; let path = [Self::geo_w(p.fosse_c), Self::geo_w(p.galerie), Self::geo_w(p.fuite)];
        if step >= path.len() { self.horde.foes.remove(i); self.camp.flags.insert("aeth_geolier_enfui".into()); self.notes.push("Le Geôlier disparaît au bout de la galerie, dans les éboulis. On le reverra.".into()); self.aeth.geolier.fuit = None; self.aeth.geolier.phase = 0; self.dirty = true; return; }
        let t = path[step]; let f = &mut self.horde.foes[i]; let d = [t[0] - f.p[0], t[2] - f.p[2]]; let n = d[0].hypot(d[1]);
        if n < 0.6 { self.aeth.geolier.fuit = Some(step + 1); return; }
        let v = 3.1 * dt; f.p[0] += d[0] / n * v.min(n); f.p[2] += d[1] / n * v.min(n); f.p[1] = t[1]; f.yaw = d[0].atan2(d[1]); f.speed = 0.0; f.lunge = 0.0; f.wind = 0.0; f.state = crate::hostile::Ai::Combat;
    }
    /// L'effondrement : des gravats tombent dans le couloir des cellules du bas ; à la fin, ce qui n'en est pas sorti y reste.
    fn geolier_effondrement(&mut self, dt: f64) {
        let Some(t) = self.aeth.geolier.chute else { return }; let p = &citadelle().cachots; let t = t - dt; self.aeth.geolier.chute = Some(t);
        let n = (((EFFONDREMENT - t) / EFFONDREMENT) * p.gravats.len() as f64) as usize;
        while self.aeth.geolier.gravats < n.min(p.gravats.len()) { let g = world(p.gravats[self.aeth.geolier.gravats]); self.aeth.geolier.gravats += 1; self.world.edit(g[0], g[1], g[2], by_name("cobblestone").unwrap_or(1)); self.sound.thump([g[0] as f64, g[1] as f64, g[2] as f64]);
            if self.aeth.geolier.gravats % 4 == 1 { self.notes.push(format!("La voûte s'effondre ! Encore {} secondes.", t.max(0.0).round())); } }
        if t <= 0.0 { self.aeth.geolier.chute = None; self.camp.flags.insert("aeth_effondrement_fini".into());
            if !self.flag("aeth_mere_sauvee") { self.camp.flags.insert("aeth_mere_morte".into()); let _ = self.camp_do("retire iriane"); self.notes.push("Le couloir des cellules du bas s'est effondré. Personne n'en est sorti.".into()); }
            else { self.notes.push("Derrière vous, le niveau inférieur s'effondre. Les prisonniers sont dehors.".into()); }
            self.dirty = true; }
    }
    /// La chaîne tendue et les bouches de feu, à dessiner.
    pub(crate) fn geolier_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let p = &citadelle().cachots; let mut o = Vec::new(); if p.bouches.is_empty() || self.aeth.geolier.phase == 0 { return o; }
        let dr = |m, r| crate::actors::Draw { m, r, view: false, local: false, hero: false, dynamic: false, hurt: 0.0 };
        for k in 0..4 { let st = self.bouche_etat(k); if st == 0 { continue; } let b = Self::geo_w(p.bouches[k]); let h = if st == 2 { 2.2 + 0.4 * (self.elapsed * 20.0).sin() } else { 0.5 };
            o.push(dr(crate::view::trs(b[0], b[1], b[2], self.elapsed * 2.0, 0.0, h), md.part(if st == 2 { "bouche_feu" } else { "bouche_braise" }))); }
        if self.aeth.geolier.pull > 0.0 || self.aeth.geolier.wind > 0.0 { let sp = crate::hostile::species(BOSS);
            if let Some(f) = self.horde.foes.iter().find(|f| Some(f.sp) == sp && f.dead == 0.0) { let a = [f.p[0], f.p[1] + 2.0, f.p[2]];
                let b = if self.aeth.geolier.pull > 0.0 { [self.player.p[0], self.player.p[1] + 1.0, self.player.p[2]] } else { let t = self.elapsed * 9.0; [a[0] + t.cos() * 1.4, a[1] + 1.0, a[2] + t.sin() * 1.4] };
                let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); let k = (n / 0.22) as usize; let yaw = d[0].atan2(d[2]); let pitch = -(d[1] / n.max(0.01)).asin();
                for j in 0..k { let t = j as f64 / k.max(1) as f64; o.push(dr(crate::view::trs(a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t, yaw + j as f64 * 1.57, pitch, 1.0), md.part("geoMaillon"))); } } }
        o
    }
}
/// Les bouches de feu : une braise qui rougit (l'avertissement), une colonne de flammes.
pub fn parts() -> Vec<(&'static str, crate::mesher::VBuf)> {
    use crate::mesher::{bx, kind::EMIT, VBuf};
    let mut braise = VBuf::new(80); bx(&mut braise, -1.0, 0.0, -1.0, 1.0, 0.12, 1.0, 0.85, 0.18, 0.05, 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
    let mut feu = VBuf::new(240); for (r, y0, y1, c) in [(0.9, 0.0, 0.6, [1.0, 0.45, 0.1]), (0.65, 0.6, 1.2, [1.0, 0.62, 0.18]), (0.4, 1.2, 1.8, [1.0, 0.85, 0.4])] { bx(&mut feu, -r, y0, -r, r, y1, r, c[0], c[1], c[2], 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0); }
    vec![("bouche_braise", braise), ("bouche_feu", feu)]
}
