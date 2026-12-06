//! La lave vivante : des gerbes d'étincelles qui jaillissent quand une bulle crève à sa surface, des braises qui montent
//! lentement, et le crépitement qui va avec. Rien n'est enregistré : ce ne sont que des effets autour du joueur.
use crate::actors::{Draw, Models};
use crate::blocks::{is_lava, is_opaque};
use crate::player::Voxels;
use crate::session::Session;

/// Une étincelle : sa position, sa vitesse, le temps qui lui reste et sa durée ; `float` : une braise qui monte doucement.
#[derive(Clone, Copy)] pub struct Spark { p: [f64; 3], v: [f64; 3], t: f64, life: f64, float: bool }
#[derive(Default)] pub struct LavaFx { /** les surfaces de lave proches (le dessus d'un bloc de lave à l'air libre) */ spots: Vec<[i32; 3]>, scan_t: f64, sparks: Vec<Spark>, seed: u32, /** l'endroit du dernier relevé */ at: [i32; 3] }
const R: i32 = 22; const MAX_SPOTS: usize = 600; const MAX_SPARKS: usize = 220;
impl LavaFx {
    fn rnd(&mut self) -> f64 { self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223); (self.seed >> 8) as f64 / 16777216.0 }
    pub fn count(&self) -> usize { self.sparks.len() }
    pub fn spots(&self) -> usize { self.spots.len() }
}
impl Session {
    /// Chaque image : relever la lave proche (deux fois par seconde), faire naître et vivre les étincelles.
    pub(crate) fn lava_fx_tick(&mut self, dt: f64) {
        let me = [self.player.p[0].floor() as i32, self.player.p[1].floor() as i32, self.player.p[2].floor() as i32];
        let fx = &mut self.lava_fx; fx.scan_t -= dt;
        if fx.scan_t <= 0.0 { fx.scan_t = 0.5; fx.at = me; fx.spots.clear();
            // une colonne sur deux suffit à trouver la lave ; on garde la case du dessus libre
            'scan: for dz in -R..=R { for dx in -R..=R { if dx * dx + dz * dz > R * R { continue; } for dy in -12..=10 {
                let (x, y, z) = (me[0] + dx, me[1] + dy, me[2] + dz); let Some(b) = self.world.get(x, y, z) else { continue }; if !is_lava(b) { continue; }
                let Some(up) = self.world.get(x, y + 1, z) else { continue }; if is_lava(up) || is_opaque(up) { continue; }
                fx.spots.push([x, y, z]); if fx.spots.len() >= MAX_SPOTS { break 'scan; } } } } }
        // les étincelles vivent : les gerbes retombent, les braises montent en ondulant
        for s in fx.sparks.iter_mut() { s.t -= dt;
            if s.float { s.v[1] = (s.v[1] + 0.4 * dt).min(1.6); s.p[0] += (s.t * 3.1 + s.p[2]).sin() * 0.4 * dt; } else { s.v[1] -= 9.0 * dt; }
            for k in 0..3 { s.p[k] += s.v[k] * dt; } }
        let world = &self.world; fx.sparks.retain(|s| s.t > 0.0 && !world.get(s.p[0].floor() as i32, s.p[1].floor() as i32, s.p[2].floor() as i32).is_some_and(|b| is_opaque(b) || (is_lava(b) && s.v[1] < 0.0)));
        if fx.spots.is_empty() { return; }
        // des bulles qui crèvent : d'autant plus souvent qu'il y a de lave autour (au plus quelques-unes par seconde)
        let rate = (fx.spots.len() as f64 * 0.05).min(7.0); let mut pops = Vec::new();
        let mut n = rate * dt; while n > 0.0 { if fx.rnd() < n.min(1.0) && fx.sparks.len() < MAX_SPARKS {
                let k = (fx.rnd() * fx.spots.len() as f64) as usize % fx.spots.len(); let c = fx.spots[k];
                let o = [c[0] as f64 + 0.2 + 0.6 * fx.rnd(), c[1] as f64 + 0.9, c[2] as f64 + 0.2 + 0.6 * fx.rnd()];
                let big = fx.rnd() < 0.35; let many = if big { 6 + (fx.rnd() * 6.0) as usize } else { 2 + (fx.rnd() * 3.0) as usize };
                for _ in 0..many { let a = fx.rnd() * std::f64::consts::TAU; let h = 0.4 + 1.4 * fx.rnd(); let up = if big { 3.5 + 3.0 * fx.rnd() } else { 2.0 + 2.0 * fx.rnd() };
                    let life = 0.5 + 0.7 * fx.rnd(); fx.sparks.push(Spark { p: o, v: [a.cos() * h, up, a.sin() * h], t: life, life, float: false }); }
                if fx.rnd() < 0.6 { let life = 2.0 + 2.0 * fx.rnd(); let up = 0.5 + 0.5 * fx.rnd(); fx.sparks.push(Spark { p: o, v: [0.0, up, 0.0], t: life, life, float: true }); }
                pops.push((o, big)); }
            n -= 1.0; }
        for (o, big) in pops { self.sound.lava_pop(o, big); }
    }
    /// Les étincelles à dessiner : de petits cubes qui luisent et rapetissent en refroidissant.
    pub(crate) fn lava_fx_draws(&self, md: &Models) -> Vec<Draw> {
        self.lava_fx.sparks.iter().map(|s| { let k = (s.t / s.life).clamp(0.0, 1.0); let sc = if s.float { 0.5 + 0.5 * k } else { 0.35 + 0.65 * k };
            Draw { m: crate::view::trs(s.p[0], s.p[1], s.p[2], s.p[0] * 7.0, s.p[2] * 5.0, sc), r: md.part(if k > 0.45 { "spark" } else { "spark_cool" }), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 } }).collect()
    }
}
/// Les deux étincelles : jaune-blanc quand elle jaillit, orange sombre quand elle s'éteint.
pub fn parts() -> Vec<(&'static str, crate::mesher::VBuf)> {
    let cube = |c: [f64; 3], r: f64| { let mut o = crate::mesher::VBuf::new(40); crate::mesher::bx(&mut o, -r, -r, -r, r, r, r, c[0], c[1], c[2], 0.0, 255.0, 255.0, crate::mesher::kind::EMIT, true, 0.0, 255.0); o };
    vec![("spark", cube([1.0, 0.78, 0.38], 0.035)), ("spark_cool", cube([0.95, 0.42, 0.12], 0.03))]
}
