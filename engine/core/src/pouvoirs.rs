//! Les pouvoirs d'Éther (chapitre II) : le dispositif de canalisation puise dans la jauge d'Éther (distincte de la santé et
//! de la faim). On en choisit un (touche B, « Changer de pouvoir »), on le lance (touche X, « Pouvoir d'Éther »). Ils se
//! débloquent avec l'histoire :
//! - Vision d'Éther (fin de l'acte II, Prototype Zéro) : 5 points, 5 s de recharge ; 8 s durant, les ennemis, les gardes,
//!   les leviers et les mécanismes proches sont marqués d'une lueur, même derrière les murs ;
//! - Foudre (fin de l'acte III, le Titan de Bronze) : 20 points, 8 s ; une décharge devant soi, qui blesse la première
//!   créature touchée (double contre les automates, qu'elle surcharge) ou assomme un garde ;
//! - Onde de choc (fin de l'acte IV, le Geôlier) : 25 points, 12 s ; repousse et ébranle tout ce qui est à 6 blocs, et
//!   brise les murs fissurés prévus pour elle.
//! Les autres (télékinésie, impulsion, barrière, lévitation, voile) viendront avec les actes suivants.
use crate::infiltration::ETHER_MAX;
use crate::player::Voxels;
use crate::session::Session;

/// Les pouvoirs : nom, drapeau qui le débloque, coût, recharge (s).
pub const POUVOIRS: [(&str, &str, f64, f64); 3] = [("Vision d'Éther", "aeth_pouvoir_vision", 5.0, 5.0), ("Foudre", "aeth_pouvoir_foudre", 20.0, 8.0), ("Onde de choc", "aeth_pouvoir_onde", 25.0, 12.0)];
/// La durée de la Vision (s), la portée de la Foudre et de l'Onde (blocs), leurs dégâts.
pub const VISION: f64 = 8.0; pub const FOUDRE: (f64, f64) = (18.0, 14.0); pub const ONDE: (f64, f64) = (6.0, 6.0);
/// Les espèces faites de mécanique, que la Foudre surcharge.
const AUTOMATES: [&str; 4] = ["automate_forge", "titan_bronze", "automate", "geolier"];

#[derive(Clone, Debug, Default)]
pub struct Pouvoirs { /** le pouvoir choisi */ pub sel: usize, /** la recharge de chacun (s) */ pub cd: [f64; 3], /** la Vision encore active (s) */ pub vision: f64,
    /** l'éclair à dessiner (du bras à l'impact, le temps qui lui reste) ; l'onde (son centre, son âge) */ pub eclair: Option<([f64; 3], [f64; 3], f64)>, pub onde: Option<([f64; 3], f64)> }

impl Session {
    /// Les pouvoirs débloqués (leurs indices).
    pub fn pouvoirs(&self) -> Vec<usize> { (0..POUVOIRS.len()).filter(|k| self.flag(POUVOIRS[*k].1)).collect() }
    /// Ce que montre l'écran : le pouvoir choisi, son coût, sa recharge restante.
    pub fn pouvoir_affiche(&self) -> Option<(&'static str, f64, f64)> { let l = self.pouvoirs(); if l.is_empty() { return None; } let k = if l.contains(&self.aeth.pouvoirs.sel) { self.aeth.pouvoirs.sel } else { l[0] }; Some((POUVOIRS[k].0, POUVOIRS[k].2, self.aeth.pouvoirs.cd[k])) }
    /// Touche « Changer de pouvoir » : le suivant parmi ceux qu'on a.
    pub fn pouvoir_suivant(&mut self) -> String {
        let l = self.pouvoirs(); if l.is_empty() { return "Vous ne maîtrisez encore aucun pouvoir d'Éther.".into(); }
        let i = l.iter().position(|k| *k == self.aeth.pouvoirs.sel).map_or(0, |i| (i + 1) % l.len()); self.aeth.pouvoirs.sel = l[i]; format!("Pouvoir choisi : {} ({} points d'Éther)", POUVOIRS[l[i]].0, POUVOIRS[l[i]].2)
    }
    /// Touche « Pouvoir d'Éther » : lancer celui qu'on a choisi. Rend ce qu'il faut afficher.
    pub fn pouvoir(&mut self) -> String {
        let l = self.pouvoirs(); if l.is_empty() { return "Vous ne maîtrisez encore aucun pouvoir d'Éther.".into(); }
        let k = if l.contains(&self.aeth.pouvoirs.sel) { self.aeth.pouvoirs.sel } else { l[0] }; let (name, _, cost, cd) = POUVOIRS[k];
        if self.aeth.pouvoirs.cd[k] > 0.0 { return format!("{name} : encore {:.0} s.", self.aeth.pouvoirs.cd[k].ceil()); }
        if !self.creative && self.aeth.ether < cost { return format!("{name} : pas assez d'Éther ({:.0} sur {cost:.0}).", self.aeth.ether); }
        if !self.creative { self.aeth.ether -= cost; } self.aeth.pouvoirs.cd[k] = cd;
        match k { 0 => self.vision(), 1 => self.foudre(), _ => self.onde() }
    }
    fn vision(&mut self) -> String { self.aeth.pouvoirs.vision = VISION; self.sound.pickup(); "Vision d'Éther : le monde se teinte de bleu, ce qui vous guette s'allume.".into() }
    /// La Foudre : le long du regard, la première créature (ou le premier garde) touchée ; un mur l'arrête.
    fn foudre(&mut self) -> String {
        let eye = [self.player.p[0], self.player.p[1] + 1.5, self.player.p[2]]; let (yaw, pitch) = (self.player.yaw, self.player.pitch); let d = [yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()];
        let mut end = [eye[0] + d[0] * FOUDRE.0, eye[1] + d[1] * FOUDRE.0, eye[2] + d[2] * FOUDRE.0]; let mut hit: Option<(f64, bool, usize)> = None; // (distance, garde ?, indice)
        let near = |p: [f64; 3], h: f64| -> Option<f64> { let v = [p[0] - eye[0], p[1] + h - eye[1], p[2] - eye[2]]; let t = v[0] * d[0] + v[1] * d[1] + v[2] * d[2]; if t < 0.5 || t > FOUDRE.0 { return None; }
            let q = [eye[0] + d[0] * t - p[0], eye[1] + d[1] * t - p[1] - h, eye[2] + d[2] * t - p[2]]; if (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() < 1.3 { Some(t) } else { None } };
        for (i, f) in self.horde.foes.iter().enumerate() { if f.dead > 0.0 { continue; } if let Some(t) = near(f.p, 1.0) { if hit.is_none_or(|h| t < h.0) { hit = Some((t, false, i)); } } }
        for (i, w) in self.aeth.folk.iter().enumerate() { if !matches!(w.kind, 6 | 7 | 11) || w.pose != 0 { continue; } if let Some(t) = near(w.p, 1.0) { if hit.is_none_or(|h| t < h.0) { hit = Some((t, true, i)); } } }
        // un mur avant la cible l'arrête
        let reach = hit.map_or(FOUDRE.0, |h| h.0); let mut t = 0.4; while t < reach { let q = [eye[0] + d[0] * t, eye[1] + d[1] * t, eye[2] + d[2] * t]; if self.world.get(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32).is_some_and(crate::blocks::is_opaque) { hit = None; end = q; break; } t += 0.25; }
        self.sound.thump(eye);
        let msg = match hit {
            Some((t, false, i)) => { end = [eye[0] + d[0] * t, eye[1] + d[1] * t, eye[2] + d[2] * t]; let s = &crate::hostile::bestiary().species[self.horde.foes[i].sp]; let auto = AUTOMATES.contains(&s.id);
                let me = self.player.p; self.horde.strike(i, FOUDRE.1 * if auto { 2.0 } else { 1.0 }, me, "foudre", true); self.horde.stagger(i, me, if auto { 2.5 } else { 1.0 });
                if auto { format!("Foudre : {} surchargé, ses rouages grésillent !", s.name) } else { format!("Foudre : {} frappé.", s.name) } }
            Some((t, true, i)) => { end = [eye[0] + d[0] * t, eye[1] + d[1] * t, eye[2] + d[2] * t]; self.assommer(i); "Foudre : le garde s'effondre, assommé. Ceux qui sont près ont entendu le claquement.".into() }
            None => "Foudre : la décharge claque dans le vide.".into() };
        let hand = [eye[0] + yaw.cos() * 0.35, eye[1] - 0.35, eye[2] - yaw.sin() * 0.35]; self.aeth.pouvoirs.eclair = Some((hand, end, 0.3)); msg
    }
    /// Un garde mis hors de combat par un pouvoir : il tombe (comme sous la lame), les voisins accourent au bruit.
    fn assommer(&mut self, i: usize) {
        let Some(w) = self.aeth.folk.get_mut(i) else { return }; let at = w.p; w.pose = 3; w.roam = None; w.a = [at[0], at[2]]; w.b = w.a; w.speed = 0.0; w.pause = 0.0; w.moving = false; w.seed = w.seed.saturating_add(1_000_000);
        self.aeth.gardes.remove(&i);
        for g in self.aeth.gardes.values_mut() { if (g.pos[0] - at[0]).hypot(g.pos[2] - at[2]) < 12.0 && !matches!(g.etat, crate::infiltration::Etat::Combat) { g.etat = crate::infiltration::Etat::Enquete; g.vu = at; g.sus = g.sus.max(0.7); g.t = 0.0; } }
    }
    /// L'Onde de choc : tout ce qui est à portée est repoussé et ébranlé ; les murs fissurés tombent.
    fn onde(&mut self) -> String {
        let me = self.player.p; let mut n = 0;
        for i in 0..self.horde.foes.len() { let f = &self.horde.foes[i]; if f.dead > 0.0 || (f.p[0] - me[0]).hypot(f.p[2] - me[2]) > ONDE.0 || (f.p[1] - me[1]).abs() > 3.0 { continue; } self.horde.strike(i, ONDE.1, me, "onde", true); self.horde.stagger(i, me, 2.0); n += 1; }
        let gardes: Vec<usize> = self.aeth.folk.iter().enumerate().filter(|(_, w)| matches!(w.kind, 6 | 7 | 11) && w.pose == 0 && (w.p[0] - me[0]).hypot(w.p[2] - me[2]) < ONDE.0 * 0.6 && (w.p[1] - me[1]).abs() < 3.0).map(|(i, _)| i).collect();
        for i in &gardes { self.assommer(*i); } n += gardes.len();
        // les murs fissurés (des blocs prévus pour l'onde) tombent
        let cracked = crate::blocks::by_name("cracked_wall"); let mut murs = Vec::new(); let c = [me[0].floor() as i32, me[1].floor() as i32, me[2].floor() as i32];
        if let Some(cb) = cracked { for x in -5..=5 { for y in -1..=4 { for z in -5..=5 { if x * x + z * z > 25 { continue; } let q = [c[0] + x, c[1] + y, c[2] + z]; if self.world.get(q[0], q[1], q[2]) == Some(cb) { murs.push((q[0], q[1], q[2], 0)); } } } } }
        let brises = murs.len(); if brises > 0 { self.world.edit_many(&murs); self.dirty = true; }
        self.aeth.pouvoirs.onde = Some(([me[0], me[1] + 0.2, me[2]], 0.0)); self.sound.thump(me);
        if brises > 0 { format!("Onde de choc : le mur fissuré vole en éclats ({brises} bloc{}).", if brises > 1 { "s" } else { "" }) } else if n > 0 { format!("Onde de choc : {n} adversaire{} repoussé{}.", if n > 1 { "s" } else { "" }, if n > 1 { "s" } else { "" }) } else { "Onde de choc : l'air vibre autour de vous.".into() }
    }
    /// Chaque image : recharges, durée de la Vision, effets à dessiner ; hors d'Aethéria, l'Éther revient lentement ; les
    /// pouvoirs se débloquent avec les actes (aussi pour une partie déjà avancée).
    pub fn pouvoirs_tick(&mut self, dt: f64) {
        for (q, f) in [("a2_08", "aeth_pouvoir_vision"), ("a2_12", "aeth_pouvoir_foudre"), ("a2_16", "aeth_pouvoir_onde")] {
            if !self.flag(f) && self.quest_state(q) == crate::recit::St::Terminee { self.camp.flags.insert(f.into()); let k = POUVOIRS.iter().position(|p| p.1 == f).unwrap_or(0); self.aeth.pouvoirs.sel = k;
                self.notes.push(format!("Nouveau pouvoir d'Éther : {}. Touche X pour le lancer, B pour changer de pouvoir.", POUVOIRS[k].0)); let _ = self.camp_do("codex pouvoirs_ether"); self.dirty = true; } }
        // les stabilisateurs : un à la fin de chacun des actes II, III et IV (le quatrième viendra au Sanctuaire)
        for (q, f) in [("a2_08", "aeth_stab1"), ("a2_12", "aeth_stab2"), ("a2_16", "aeth_stab3")] {
            if !self.flag(f) && self.quest_state(q) == crate::recit::St::Terminee { self.camp.flags.insert(f.into()); let _ = self.camp_do("donne stabilisateur 1"); self.notes.push("Vous recevez un stabilisateur d'Éther.".into()); self.dirty = true; } }
        let p = &mut self.aeth.pouvoirs; for c in p.cd.iter_mut() { *c = (*c - dt).max(0.0); } p.vision = (p.vision - dt).max(0.0);
        if let Some(e) = &mut p.eclair { e.2 -= dt; if e.2 <= 0.0 { p.eclair = None; } } if let Some(o) = &mut p.onde { o.1 += dt; if o.1 > 0.6 { p.onde = None; } }
        if !self.in_aetheria() && self.aeth.blade > 0 { self.aeth.ether = (self.aeth.ether + 1.0 * dt).min(ETHER_MAX); }
    }
    /// Ce que montrent les pouvoirs : les marques de la Vision, l'éclair, l'anneau de l'onde.
    pub(crate) fn pouvoirs_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let p = &self.aeth.pouvoirs; let mut o = Vec::new(); let dr = |m, r| crate::actors::Draw { m, r, view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }; let me = self.player.p;
        if p.vision > 0.0 { let k = (p.vision / 0.5).min(1.0); let bob = 0.1 * (self.elapsed * 4.0).sin();
            for f in self.horde.foes.iter().filter(|f| f.dead == 0.0 && (f.p[0] - me[0]).hypot(f.p[2] - me[2]) < 40.0) { o.push(dr(crate::view::trs(f.p[0], f.p[1] + 2.4 + bob, f.p[2], self.elapsed * 2.0, 0.0, k), md.part("vision_ennemi"))); }
            for w in self.aeth.folk.iter().filter(|w| matches!(w.kind, 6 | 7 | 11) && w.pose == 0 && (w.p[0] - me[0]).hypot(w.p[2] - me[2]) < 40.0) { o.push(dr(crate::view::trs(w.p[0], w.p[1] + 2.4 + bob, w.p[2], self.elapsed * 2.0, 0.0, k), md.part("vision_ennemi"))); }
            // les leviers et les mécanismes proches
            let c = [me[0].floor() as i32, me[1].floor() as i32, me[2].floor() as i32]; let mut n = 0;
            'l: for x in -12..=12 { for y in -4..=4 { for z in -12..=12 { let q = [c[0] + x, c[1] + y, c[2] + z]; if let Some(b) = self.world.get(q[0], q[1], q[2]) { let nm = crate::blocks::BLOCKS[b as usize].name; if nm.starts_with("lever") || nm.starts_with("pressure_plate") || nm.starts_with("push_block") || nm == "cracked_wall" {
                o.push(dr(crate::view::trs(q[0] as f64 + 0.5, q[1] as f64 + 1.3 + bob, q[2] as f64 + 0.5, self.elapsed * 2.0, 0.0, k * 0.7), md.part("vision_meca"))); n += 1; if n > 40 { break 'l; } } } } } } }
        if let Some((a, b, t)) = p.eclair { let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.01); let k = ((n / 0.7) as usize).max(2);
            let mut prev = a; for j in 1..=k { let s = j as f64 / k as f64; let jit = if j == k { 0.0 } else { 0.35 }; let h = |q: i32| crate::noise::hash_float(j as i32, q, (self.elapsed * 30.0) as i32, 77) - 0.5;
                let q = [a[0] + d[0] * s + h(1) * jit, a[1] + d[1] * s + h(2) * jit, a[2] + d[2] * s + h(3) * jit]; let e = [q[0] - prev[0], q[1] - prev[1], q[2] - prev[2]]; let l = (e[0] * e[0] + e[1] * e[1] + e[2] * e[2]).sqrt().max(0.01);
                let m = crate::view::trs((q[0] + prev[0]) * 0.5, (q[1] + prev[1]) * 0.5, (q[2] + prev[2]) * 0.5, e[0].atan2(e[2]), -(e[1] / l).asin(), 1.0); let mut m = m; for r in 8..11 { m[r] *= l as f32; } let _ = t;
                o.push(dr(m, md.part("foudre_trait"))); prev = q; } }
        if let Some((c, age)) = p.onde { let r = 0.6 + age / 0.6 * ONDE.0; for j in 0..24 { let a = j as f64 / 24.0 * std::f64::consts::TAU; o.push(dr(crate::view::trs(c[0] + a.sin() * r, c[1], c[2] + a.cos() * r, a, 0.0, 1.0 - age / 0.6 * 0.6), md.part("onde_eclat"))); } }
        o
    }
}
/// Les pièces des pouvoirs : la marque d'un ennemi (un losange rouge), d'un mécanisme (un losange doré), le trait de
/// l'éclair (une baguette cyan d'un bloc de long, qu'on étire), l'éclat de l'onde.
pub fn parts() -> Vec<(&'static str, crate::mesher::VBuf)> {
    use crate::mesher::{bx, kind::EMIT, VBuf};
    let losange = |c: [f64; 3]| { let mut o = VBuf::new(160); bx(&mut o, -0.14, -0.14, -0.14, 0.14, 0.14, 0.14, c[0], c[1], c[2], 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0); bx(&mut o, -0.05, -0.32, -0.05, 0.05, 0.32, 0.05, c[0], c[1], c[2], 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0); o };
    let mut trait_ = VBuf::new(80); bx(&mut trait_, -0.04, -0.04, -0.5, 0.04, 0.04, 0.5, 0.7, 0.95, 1.0, 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
    let mut eclat = VBuf::new(80); bx(&mut eclat, -0.25, 0.0, -0.06, 0.25, 0.5, 0.06, 0.55, 0.9, 1.0, 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
    vec![("vision_ennemi", losange([1.0, 0.3, 0.25])), ("vision_meca", losange([1.0, 0.82, 0.3])), ("foudre_trait", trait_), ("onde_eclat", eclat)]
}
