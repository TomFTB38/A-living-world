//! La nuit sans Éther (Aethéria, acte VI, quête 21). De retour à la cité, le joueur trouve la gemme du Puits devenue
//! violette, la colonne de lumière éteinte, la nuit tombée, les rues vides : des automates corrompus (Azrael tient une
//! partie d'AION) attaquent les habitants. Naelia, dans son refuge de la ville basse, fait choisir où ira le peu
//! d'Éther qui reste : aux barrières des quartiers, ou aux défenses du palais. Puis, dans l'ordre (chaque étape révèle la
//! suivante) :
//! 1. réactiver les trois relais d'Éther des avenues (ouest, nord, est) : abaisser le levier, puis tenir le temps que le
//!    relais se recharge, contre les automates qu'il attire ;
//! 2. secourir les six habitants pris au piège dans les quartiers, avant qu'il ne soit trop tard pour chacun ;
//! 3. protéger le quartier du refuge : trois vagues d'automates marchent sur les habitants qui s'y sont réunis ;
//! 4. évacuer l'hospice en feu : quatre malades, avant que le toit ne cède.
//! Le nombre de survivants (et l'estime des rebelles de Kessa ou des Gardiens) dépend de ces choix et de la vitesse.
//! Le compte est gardé dans les relations du récit (`aeth_survivants`, `gardiens`) : il survit à la sauvegarde.
use crate::aetheria::{capital_top, placed_near, refuge, walk_level, world, PALACE, PLAZA, L0};
use crate::blocks::{by_name, Id, BLOCKS};
use crate::hostile::Ai;
use crate::player::Voxels;
use crate::session::Session;

pub const ESPECE: &str = "automate_corrompu";
/// La recharge d'un relais (s) ; le temps laissé à chaque habitant pris au piège (s, le premier ; puis un peu plus pour
/// chacun) ; les vagues sur le quartier ; le temps avant que le toit de l'hospice ne cède (s).
pub const RECHARGE: f64 = 20.0; pub const PIEGE: (f64, f64) = (210.0, 45.0); pub const VAGUES: usize = 3; pub const HOSPICE: f64 = 150.0;
/// Combien d'habitants se sont réunis au refuge ; combien de malades dans l'hospice.
pub const REUNIS: usize = 8; pub const MALADES: usize = 4;
/// Les étiquettes de groupe des automates de la crise (pour les retrouver dans la horde).
const G_RELAIS: u32 = 91_000; const G_PIEGE: u32 = 92_000; const G_VAGUE: u32 = 93_000;

#[derive(Clone, Debug, Default)]
pub struct Crise { /** les relais en recharge (s restantes, 0 : rien ; <0 : rechargé, on attend la fin des automates) */ pub charge: [f64; 3],
    /** le temps laissé à chaque habitant pris au piège ; ses automates sont-ils là */ pub piege: [f64; 6], pub piege_g: [bool; 6], pub piege_init: bool,
    /** la vague en cours (0 : pas commencé), le temps avant la suivante, les habitants encore en vie au refuge, la recharge des coups portés */ pub vague: usize, pub vague_t: f64, pub reunis: usize, pub frappe: f64,
    /** l'hospice : le temps avant que le toit ne cède (<0 : pas commencé) ; les places des malades ; ceux qu'on a sortis */ pub hosp_t: f64, pub malades: Vec<[f64; 3]>, pub sortis: Vec<bool> }

/// Les trois relais d'Éther, sur la chaussée des avenues ouest, nord et est (le pied du fût, local).
pub fn relais() -> [[i32; 3]; 3] {
    [(-160, 5), (5, -160), (160, -5)].map(|(u, w)| { let y = capital_top(u as f64 + 0.5, w as f64 + 0.5).map_or(L0, |t| t.0 as i32); [u, y + 1, w] })
}
/// La case du cristal d'un relais, celle de son levier (local).
pub fn relais_cristal(k: usize) -> [i32; 3] { let r = relais()[k]; [r[0], r[1] + 5, r[2]] }
pub fn relais_levier(k: usize) -> [i32; 3] { let r = relais()[k]; [r[0] + 1, r[1] + 1, r[2]] }
/// Une place où l'on peut se tenir, au plus près d'un point (local), dans les rues de la cité.
fn praticable(u0: i32, w0: i32) -> [i32; 3] {
    for r in 0..40 { for k in 0..(8 * r.max(1)) { let a = k as f64 / (8 * r.max(1)) as f64 * std::f64::consts::TAU; let (u, w) = (u0 + (a.cos() * r as f64) as i32, w0 + (a.sin() * r as f64) as i32);
        let l = walk_level(u, w); if l >= 0 && (-1..=1).all(|d| walk_level(u + d, w) == l && walk_level(u, w + d) == l) { return [u, l as i32 + 1, w]; } } }
    [u0, L0 + 1, w0]
}
/// Les six habitants pris au piège, dans les quartiers d'habitation (loin des avenues et de la place).
pub fn pieges() -> &'static [[i32; 3]; 6] {
    static P: std::sync::OnceLock<[[i32; 3]; 6]> = std::sync::OnceLock::new();
    P.get_or_init(|| [(-205, -95), (-110, -205), (95, -215), (215, -70), (205, 125), (85, 205)].map(|(u, w)| praticable(u, w)))
}
/// Le quartier du refuge (la ville basse de Naelia) : où se sont réunis les habitants ; d'où viennent les automates.
pub fn quartier() -> ([i32; 3], [[i32; 3]; 4]) {
    static Q: std::sync::OnceLock<([i32; 3], [[i32; 3]; 4])> = std::sync::OnceLock::new();
    *Q.get_or_init(|| { let r = refuge(); let c = praticable(r[0] + 6, r[2] + 4); (c, [(30, 0), (-28, 8), (6, 30), (4, -30)].map(|(du, dw)| praticable(c[0] + du, c[2] + dw))) })
}
/// L'hospice, près de la place du Puits : son emprise, son sol.
pub fn hospice() -> Option<([i32; 4], i32)> { placed_near("hospice", PLAZA).map(|(r, y, _)| (r, y)) }
fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }

impl Session {
    /// La crise est en cours : la gemme violette, les rues vides.
    pub fn crise_active(&self) -> bool { self.flag("aeth_crise") && !self.flag("aeth_crise_finie") }
    /// Dans la capitale ?
    pub fn dans_la_cite(&self) -> bool { let c = world([PALACE[0], 0, PALACE[1]]); let (du, dw) = (self.player.p[0] - c[0] as f64, self.player.p[2] - c[2] as f64); self.in_aetheria() && du.hypot(dw) < crate::aetheria::capital_r(dw.atan2(du)) + 15.0 }
    fn survivants(&mut self, n: i32) { *self.camp.rel.entry("aeth_survivants".into()).or_insert(0) += n; self.dirty = true; }
    /// Des automates corrompus autour d'un point (monde), tout de suite à la poursuite du joueur.
    fn lacher(&mut self, autour: [f64; 3], n: usize, r: f64, g: u32) {
        let Some(sp) = crate::hostile::species(ESPECE) else { return };
        for j in 0..n { let a = j as f64 / n as f64 * std::f64::consts::TAU + self.horde.roll() * 0.8; let (x, z) = (autour[0] + a.cos() * r, autour[2] + a.sin() * r);
            let y = crate::aetheria::local([x, 0.0, z]); let l = walk_level(y[0].floor() as i32, y[2].floor() as i32); let gy = if l >= 0 { l as f64 + 1.0 } else { autour[1] };
            let i = self.horde.put(sp, [x, gy, z], a + std::f64::consts::PI, false); let f = &mut self.horde.foes[i]; f.group = g; f.kept = true; f.state = Ai::Poursuite; f.seen = Some(self.player.p); f.alert = 1.0; }
    }
    fn vivants(&self, g: u32) -> usize { self.horde.foes.iter().filter(|f| f.group == g && f.dead == 0.0).count() }
    /// Chaque image, dans Aethéria.
    pub fn crise_tick(&mut self, dt: f64) {
        let q = self.quest_state("a2_21"); if !q.active() { return; } let me = self.player.p;
        // le retour : la gemme violette, la colonne éteinte, la nuit, les rues vides
        if !self.flag("aeth_crise") { if !self.dans_la_cite() { return; }
            self.camp.flags.insert("aeth_crise".into()); self.hour = 21.5; self.dirty = true;
            self.notes.push("La cité est plongée dans le noir. Au-dessus du Puits, la grande gemme est devenue violette ; la colonne de lumière s'est éteinte. Les rues sont vides, et quelque part, du métal frappe une porte.".into()); }
        if !self.dans_la_cite() { return; }
        // la gemme et les relais prennent leur couleur quand on est assez près pour qu'ils soient chargés (une fois changés,
        // ils le restent : c'est enregistré avec le monde)
        let g = world([PLAZA[0], L0 + 6, PLAZA[1]]); if let Some(b) = self.world.get(g[0], g[1], g[2]) { let n = BLOCKS[b as usize].name; if ((n == "crystal_blue" || n == "crystal_white") && self.crise_active()) || (n == "crystal_violet" && !self.crise_active()) { self.gemme(self.crise_active()); } }
        for k in 0..3 { let c = world(relais_cristal(k)); let Some(b) = self.world.get(c[0], c[1], c[2]) else { continue }; let n = BLOCKS[b as usize].name; if !n.starts_with("crystal_") { continue; }
            let veut = if self.crise_active() && !self.flag(&format!("aeth_relais{}", k + 1)) { "crystal_violet" } else { "crystal_blue" }; if n != veut { self.world.edit(c[0], c[1], c[2], id(veut)); self.dirty = true; } }
        // 1. les relais : on abaisse le levier, on tient pendant la recharge
        let choisi = self.flag("aeth_crise_quartiers") || self.flag("aeth_crise_palais");
        if choisi && self.flag("aeth_crise_palais") && !self.flag("aeth_crise_gardiens") { self.camp.flags.insert("aeth_crise_gardiens".into()); *self.camp.rel.entry("gardiens".into()).or_insert(0) += 2; }
        if choisi && !self.flag("aeth_relais") {
            for k in 0..3 { if self.flag(&format!("aeth_relais{}", k + 1)) { continue; } let l = world(relais_levier(k)); let c = world(relais_cristal(k)); let cf = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5];
                let on = self.world.get(l[0], l[1], l[2]).is_some_and(|b| BLOCKS[b as usize].name.starts_with("lever_on"));
                if on && self.aeth.crise.charge[k] == 0.0 { self.aeth.crise.charge[k] = RECHARGE; self.lacher([cf[0], cf[1] - 4.0, cf[2]], 3, 12.0, G_RELAIS + k as u32); self.sound.thump(cf);
                    self.notes.push("Le relais bourdonne et se recharge : tenez bon, le temps qu'il revienne (vingt secondes). Son bruit attire les automates !".into()); }
                if self.aeth.crise.charge[k] > 0.0 { self.aeth.crise.charge[k] -= dt; if self.aeth.crise.charge[k] <= 0.0 { self.aeth.crise.charge[k] = -1.0; } }
                if self.aeth.crise.charge[k] < 0.0 && self.vivants(G_RELAIS + k as u32) == 0 {
                    self.aeth.crise.charge[k] = 0.0; self.camp.flags.insert(format!("aeth_relais{}", k + 1)); self.world.edit(c[0], c[1], c[2], id("crystal_blue")); self.dirty = true; self.sound.pickup();
                    let n = (1..=3).filter(|j| self.flag(&format!("aeth_relais{j}"))).count();
                    self.notes.push(if n == 3 { "Le troisième relais se rallume. Dans les quartiers, des lumières reviennent : on voit maintenant des gens pris au piège, encerclés.".into() } else { format!("Le relais se rallume : une lueur bleue court le long de l'avenue ({n}/3).") });
                    if n == 3 { self.camp.flags.insert("aeth_relais".into()); } }
                else if self.aeth.crise.charge[k] < 0.0 && (me[0] - cf[0]).hypot(me[2] - cf[2]) < 30.0 && self.horde.roll() < dt * 0.2 { self.notes.push("Le relais est chargé : achevez les automates qui l'assiègent.".into()); } } }
        // 2. les habitants pris au piège
        if self.flag("aeth_relais") && !self.flag("aeth_secours") {
            if !self.aeth.crise.piege_init { self.aeth.crise.piege_init = true; for k in 0..6 { self.aeth.crise.piege[k] = PIEGE.0 + PIEGE.1 * k as f64; } }
            for k in 0..6 { let (s, p) = (format!("aeth_cit{}_sauve", k + 1), format!("aeth_cit{}_perdu", k + 1)); if self.flag(&s) || self.flag(&p) { continue; }
                let c = world(pieges()[k]); let cf = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; let d = (me[0] - cf[0]).hypot(me[2] - cf[2]);
                if !self.aeth.crise.piege_g[k] && d < 50.0 { self.aeth.crise.piege_g[k] = true; self.lacher(cf, 2, 5.0, G_PIEGE + k as u32); }
                if d < 3.0 && (me[1] - cf[1]).abs() < 3.0 && self.vivants(G_PIEGE + k as u32) == 0 { self.camp.flags.insert(s); self.survivants(1); self.sound.pickup(); self.notes.push(format!("{} : « Merci… merci ! Je file au refuge de la ville basse. »", crate::aeth_pnj::NAMES[k * 2 % 12])); continue; }
                self.aeth.crise.piege[k] -= dt; if self.aeth.crise.piege[k] <= 0.0 { self.camp.flags.insert(p); self.dirty = true; self.notes.push("Un cri, quelque part dans les quartiers, puis plus rien. Pour quelqu'un, il est trop tard.".into()); } }
            if (1..=6).all(|k| self.flag(&format!("aeth_cit{k}_sauve")) || self.flag(&format!("aeth_cit{k}_perdu"))) { self.camp.flags.insert("aeth_secours".into());
                self.notes.push("Les rescapés convergent vers le refuge de la ville basse, et les automates les suivent. Il faut tenir le quartier.".into()); } }
        // 3. le quartier du refuge : trois vagues
        if self.flag("aeth_secours") && !self.flag("aeth_quartier") {
            let (c, from) = quartier(); let cf = { let c = world(c); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
            if self.aeth.crise.vague == 0 && (me[0] - cf[0]).hypot(me[2] - cf[2]) < 40.0 { self.aeth.crise.vague = 1; self.aeth.crise.vague_t = 3.0; self.aeth.crise.reunis = REUNIS;
                self.notes.push(format!("{REUNIS} habitants se sont réunis devant le refuge. Les automates arrivent par les ruelles : ne les laissez pas les atteindre !")); }
            if self.aeth.crise.vague > 0 && self.aeth.crise.vague <= VAGUES {
                let g = G_VAGUE + self.aeth.crise.vague as u32;
                if self.aeth.crise.vague_t > 0.0 { self.aeth.crise.vague_t -= dt; if self.aeth.crise.vague_t <= 0.0 { let n = 2 + self.aeth.crise.vague - usize::from(self.flag("aeth_crise_quartiers"));
                    for k in 0..n { let s = world(from[(k + self.aeth.crise.vague) % 4]); self.lacher([s[0] as f64 + 0.5, s[1] as f64, s[2] as f64 + 0.5], 1, 1.5, g); }
                    self.notes.push(format!("Vague {} : {n} automates sortent des ruelles.", self.aeth.crise.vague)); } }
                else {
                    // un automate qui atteint les habitants en tue un (au plus un toutes les quatre secondes)
                    self.aeth.crise.frappe -= dt; let proche = self.horde.foes.iter().any(|f| f.group == g && f.dead == 0.0 && (f.p[0] - cf[0]).hypot(f.p[2] - cf[2]) < 4.0);
                    if proche && self.aeth.crise.frappe <= 0.0 && self.aeth.crise.reunis > 0 { self.aeth.crise.reunis -= 1; self.aeth.crise.frappe = 4.0; self.notes.push(format!("Un automate a frappé les habitants ! (encore {} debout)", self.aeth.crise.reunis)); }
                    // les automates marchent sur le refuge quand le joueur n'est pas sur leur chemin
                    for f in self.horde.foes.iter_mut().filter(|f| f.group == g && f.dead == 0.0) { if (f.p[0] - me[0]).hypot(f.p[2] - me[2]) > 9.0 { f.seen = Some(cf); f.state = Ai::Poursuite; } }
                    if self.vivants(g) == 0 { self.aeth.crise.vague += 1; self.aeth.crise.vague_t = 4.0; if self.aeth.crise.vague > VAGUES {
                        let n = self.aeth.crise.reunis as i32; self.survivants(n); self.camp.flags.insert("aeth_quartier".into());
                        self.notes.push(format!("Les ruelles se taisent. {n} habitants sur {REUNIS} sont saufs. Au loin, du côté de la place, une lueur orange : l'hospice brûle !")); } } } } }
        // 4. l'hospice en feu
        if self.flag("aeth_quartier") && !self.flag("aeth_hospice") { let Some((r, y)) = hospice() else { self.camp.flags.insert("aeth_hospice".into()); return };
            if self.aeth.crise.malades.is_empty() { self.aeth.crise.malades = self.places_malades(r, y); self.aeth.crise.sortis = vec![false; self.aeth.crise.malades.len()]; self.aeth.crise.hosp_t = -1.0; }
            let ctr = world([(r[0] + r[2]) / 2, y, (r[1] + r[3]) / 2]);
            if self.aeth.crise.hosp_t < 0.0 && (me[0] - ctr[0] as f64).hypot(me[2] - ctr[2] as f64) < 40.0 { self.aeth.crise.hosp_t = HOSPICE;
                self.notes.push(format!("L'hospice brûle, et {} malades sont encore à l'intérieur. Le toit tiendra deux minutes et demie, pas plus.", self.aeth.crise.malades.len())); }
            if self.aeth.crise.hosp_t > 0.0 {
                for k in 0..self.aeth.crise.malades.len() { if self.aeth.crise.sortis[k] { continue; } let p = self.aeth.crise.malades[k];
                    if (me[0] - p[0]).hypot(me[2] - p[2]) < 2.5 && (me[1] - p[1]).abs() < 2.5 { self.aeth.crise.sortis[k] = true; self.survivants(1); self.sound.pickup(); self.notes.push("Vous soulevez le malade et le portez dehors, à travers la fumée.".into()); } }
                self.aeth.crise.hosp_t -= dt; let reste = self.aeth.crise.sortis.iter().filter(|s| !**s).count();
                if reste == 0 || self.aeth.crise.hosp_t <= 0.0 { self.aeth.crise.hosp_t = 0.0; self.camp.flags.insert("aeth_hospice".into()); self.dirty = true;
                    if reste > 0 { self.effondrer(r, y); self.notes.push(format!("Dans un fracas, le toit de l'hospice s'effondre. {reste} malade{} n'en {} pas sorti{}.", if reste > 1 { "s" } else { "" }, if reste > 1 { "sont" } else { "est" }, if reste > 1 { "s" } else { "" })); }
                    else { self.notes.push("Le dernier malade est dehors. Derrière vous, le toit de l'hospice s'effondre dans une gerbe d'étincelles.".into()); self.effondrer(r, y); } } } }
    }
    /// La gemme du Puits : violette (la crise), ou de nouveau bleue ; la colonne de lumière s'éteint ou se rallume.
    pub fn gemme(&mut self, violette: bool) {
        let c = world([PLAZA[0], 0, PLAZA[1]]); let mut e = Vec::new(); let beam = id("light_beam");
        for x in c[0] - 5..=c[0] + 5 { for z in c[2] - 5..=c[2] + 5 { for y in L0 - 16..L0 + 14 { let Some(b) = self.world.get(x, y, z) else { continue }; let n = BLOCKS[b as usize].name;
            if violette { if (n == "crystal_blue" || n == "crystal_white") && y > L0 { e.push((x, y, z, id("crystal_violet"))); } else if b == beam && (x - c[0]).abs() + (z - c[2]).abs() == 0 { e.push((x, y, z, 0)); } }
            // de nouveau bleue : le cœur (la croix du milieu) est blanc, le pourtour bleu, comme la gemme était faite
            else if n == "crystal_violet" && y > L0 { e.push((x, y, z, id(if x == c[0] || z == c[2] { "crystal_white" } else { "crystal_blue" }))); } } } }
        if !violette { for y in L0 - 7..=L0 { if self.world.get(c[0], y, c[2]) == Some(0) { e.push((c[0], y, c[2], beam)); } } }
        self.world.edit_many(&e); self.dirty = true;
    }
    /// Où sont couchés les malades : des cases du rez-de-chaussée de l'hospice où l'on peut se tenir.
    fn places_malades(&self, r: [i32; 4], y: i32) -> Vec<[f64; 3]> {
        let mut o: Vec<[f64; 3]> = Vec::new();
        for (fu, fw) in [(0.25, 0.3), (0.75, 0.3), (0.3, 0.72), (0.7, 0.7), (0.5, 0.5), (0.2, 0.5), (0.8, 0.5)] { if o.len() >= MALADES { break; }
            let (u, w) = (r[0] + ((r[2] - r[0]) as f64 * fu) as i32, r[1] + ((r[3] - r[1]) as f64 * fw) as i32); let c = world([u, 0, w]);
            for yy in y..y + 5 { let ok = self.world.get(c[0], yy, c[2]).is_some_and(|b| b != 0) && self.world.get(c[0], yy + 1, c[2]) == Some(0) && self.world.get(c[0], yy + 2, c[2]) == Some(0);
                if ok { o.push([c[0] as f64 + 0.5, (yy + 1) as f64, c[2] as f64 + 0.5]); break; } } }
        o
    }
    /// Le toit de l'hospice cède : son milieu s'effondre (des gravats au sol).
    fn effondrer(&mut self, r: [i32; 4], y: i32) {
        let (a, b) = (world([r[0] + (r[2] - r[0]) / 4, 0, r[1] + (r[3] - r[1]) / 4]), world([r[2] - (r[2] - r[0]) / 4, 0, r[3] - (r[3] - r[1]) / 4])); let mut e = Vec::new();
        for x in a[0]..=b[0] { for z in a[2]..=b[2] { let mut top = None; for yy in (y + 4..y + 24).rev() { if self.world.get(x, yy, z).is_some_and(|b| b != 0) { top = Some(yy); break; } }
            if let Some(t) = top { if crate::noise::hash_float(x, z, 3, 71) < 0.7 { for yy in (t - 2).max(y + 4)..=t { e.push((x, yy, z, 0)); } } } } }
        self.world.edit_many(&e); self.dirty = true; self.sound.thump([(a[0] + b[0]) as f64 / 2.0, (y + 6) as f64, (a[2] + b[2]) as f64 / 2.0]);
    }
    /// Ce que montre la crise : les habitants pris au piège (assis, recroquevillés) et une lueur au-dessus d'eux ; ceux du
    /// refuge ; les malades couchés dans l'hospice ; les flammes sur son toit.
    pub(crate) fn crise_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); if !self.crise_active() || !self.dans_la_cite() { return o; } let me = self.player.p;
        let dr = |m, r| crate::actors::Draw { m, r, view: false, local: false, hero: false, dynamic: false, hurt: 0.0 };
        let gens = |o: &mut Vec<crate::actors::Draw>, k: usize, p: [f64; 3], yaw: f64, pose: u8, marque: bool| { let mut w = crate::aeth_pnj::posed(k, p, yaw, self.elapsed + k as f64); w[0].pose = pose; o.extend(crate::aeth_pnj::draws(&w, md, me, 120.0));
            if marque { for j in 0..6 { let a = self.elapsed * 2.0 + j as f64 * std::f64::consts::TAU / 6.0; o.push(dr(crate::view::trs(p[0] + a.cos() * 0.5, p[1] + 2.6 + 0.15 * (self.elapsed * 3.0 + j as f64).sin(), p[2] + a.sin() * 0.5, a, 0.0, 1.0), md.part("tk_eclat"))); } } };
        if self.flag("aeth_relais") { for k in 0..6 { if self.flag(&format!("aeth_cit{}_sauve", k + 1)) || self.flag(&format!("aeth_cit{}_perdu", k + 1)) { continue; } let c = world(pieges()[k]);
            gens(&mut o, (k * 2) % 12, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5], k as f64, 2, true); } }
        if self.flag("aeth_secours") { let (c, _) = quartier(); let c = world(c); let n = if self.aeth.crise.vague > 0 { self.aeth.crise.reunis } else { REUNIS };
            for j in 0..n { let a = j as f64 / REUNIS as f64 * std::f64::consts::TAU; gens(&mut o, (j * 5 + 1) % 12, [c[0] as f64 + 0.5 + a.cos() * 2.2, c[1] as f64, c[2] as f64 + 0.5 + a.sin() * 2.2], a + std::f64::consts::PI, if j % 3 == 0 { 2 } else { 0 }, false); } }
        if self.flag("aeth_quartier") && !self.flag("aeth_hospice") { if let Some((r, y)) = hospice() {
            for (k, p) in self.aeth.crise.malades.iter().enumerate() { if self.aeth.crise.sortis.get(k) == Some(&true) { continue; } gens(&mut o, (k * 3 + 2) % 12, *p, k as f64 * 1.3, 3, true); }
            for j in 0..40 { let h = |n: i32| crate::noise::hash_float(j, n, 81, 3); let (u, w) = (r[0] as f64 + h(1) * (r[2] - r[0]) as f64, r[1] as f64 + h(2) * (r[3] - r[1]) as f64); let c = world([0, 0, 0]);
                let t = (self.elapsed * (0.8 + h(3)) + h(4)).fract(); let base = y as f64 + 9.0 + h(5) * 6.0;
                o.push(dr(crate::view::trs(u + c[0] as f64, base + t * 3.0, w + c[2] as f64, h(6) * 6.0, 0.0, 1.6 * (1.0 - t)), md.part("bouche_feu"))); } } }
        o
    }
}
/// Les relais d'Éther, posés sur la chaussée : un socle, un fût, le cristal (bleu ; la crise le rend violet), le levier sur
/// le socle.
pub fn bati_relais(put: &mut dyn FnMut([i32; 3], [i32; 3], &str)) {
    for k in 0..3 { let r = relais()[k]; put([r[0] - 1, r[1], r[2] - 1], [r[0] + 1, r[1], r[2] + 1], "aether_carved"); put([r[0], r[1] + 1, r[2]], [r[0], r[1] + 4, r[2]], "stone_pillar");
        let c = relais_cristal(k); put(c, c, "crystal_blue"); put([c[0], c[1] + 1, c[2]], [c[0], c[1] + 1, c[2]], "crystal_blue_point_up_2"); let l = relais_levier(k); put(l, l, "lever");
        for (du, dw) in [(-1, -1), (1, 1), (-1, 1), (1, -1)] { put([r[0] + du, r[1] + 1, r[2] + dw], [r[0] + du, r[1] + 1, r[2] + dw], "aether_rune"); } }
}
