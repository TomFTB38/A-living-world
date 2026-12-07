//! Le Sanctuaire interdit et le Temple de l'Infini (Aethéria, acte V, quêtes 17 et 18), ce qui y bouge : les colonnes
//! d'anomalie (qui soulèvent ce qui y entre) et les champs où l'air est lent (on y tombe sans se blesser), la stèle qui
//! enseigne la télékinésie, les mécanismes du temple (branchés une fois, à l'approche : ils s'enregistrent ensuite avec
//! la partie), la porte, le pont d'Éther, la colonne de gravité, le sablier, le passage que montre la Vision, le Cristal.
//! Le plan est dans `aetheria/infini.rs`.
use crate::aetheria::{infini, world, LANDS};
use crate::blocks::{by_name, Id, BLOCKS};
use crate::mecanismes::{Dial, Hint, Home, Mech, Wire};
use crate::player::Voxels;
use crate::session::Session;

pub const TAG: &str = "infini:";
/// La poussée d'une colonne d'anomalie (blocs/s vers le haut) ; la chute la plus rapide dans un champ d'air lent.
pub const POUSSEE: f64 = 6.0; pub const CHUTE_LENTE: f64 = -7.0;
/// Les rouages : le pivot tourne d'un quart de tour toutes les… ; les pierres changent toutes les… ; le radeau avance toutes les… (s).
pub const PIVOT_T: f64 = 3.0; pub const PIERRES_T: f64 = 1.3; pub const RADEAU_T: f64 = 0.8;

fn id(n: &str) -> Id { by_name(n).unwrap_or(0) }
fn wb(a: ([i32; 3], [i32; 3])) -> ([i32; 3], [i32; 3]) { (world(a.0), world(a.1)) }
fn dedans(p: [f64; 3], b: ([i32; 3], [i32; 3])) -> bool { (0..3).all(|i| p[i] >= b.0[i] as f64 && p[i] < (b.1[i] + 1) as f64) }

/// Les projections mémorielles du Sanctuaire originel (les quatre des archives, puis celle de la salle du Puits).
pub const MEMOIRES: [&str; 5] = [
    "Projection mémorielle : une Ancienne devant un pupitre de cristal. « Nous avons percé le ciel. Sous le Puits, une autre lumière : un monde qui n'est pas le nôtre, dont l'énergie ne s'épuise pas. »",
    "Projection mémorielle : deux Anciens penchés sur une maquette. « Le Puits ne produit rien. Il puise. Chaque goutte d'Éther qui fait voler nos îles est prise de l'autre côté. »",
    "Projection mémorielle : un Ancien, inquiet, montre des fissures dans l'air. « La frontière s'use. Là où nous puisons, elle s'amincit. Les anomalies de la gravité en sont les premières fissures. »",
    "Projection mémorielle : des ouvriers scellent un cristal. « Nous avons bâti quatre stabilisateurs pour retenir la frontière, aux quatre points du Puits. Qu'on ne les retire jamais. »",
    "Une projection plus récente, d'une autre main : Azrael, devant la maquette du Puits. « Pourquoi retenir la frontière ? De l'autre côté est la source. Ouvrons-la, et Aethéria ne manquera plus jamais de rien. » La faille, au-dessus de la maquette, frémit.",
];
/// Les mécanismes du temple (dans le monde).
pub fn mechs() -> Mech {
    let s = infini(); let mut m = Mech::default(); let w = world;
    m.wires.push(Wire { name: format!("{TAG}puits"), inputs: vec![w(s.levier_puits)], doors: s.grille_puits.iter().map(|q| (w(*q), id("iron_bars"))).collect(), latch: true, ..Default::default() });
    m.wires.push(Wire { name: format!("{TAG}porte"), inputs: s.dalles.iter().map(|q| w(*q)).collect(), all: true, latch: true, ..Default::default() });
    m.wires.push(Wire { name: format!("{TAG}pont"), inputs: vec![w(s.dalle1)], ..Default::default() });
    m.wires.push(Wire { name: format!("{TAG}grav"), inputs: vec![w(s.levier_grav)], latch: true, ..Default::default() });
    // le pivot : deux bras de huit cases en équerre, qui tournent d'un quart de tour (qui s'y tient tourne avec eux)
    let dirs = [(0, -1), (1, 0), (0, 1), (-1, 0)]; let pc = s.pivot; let bras = id("aether_marble");
    let arm = |k: usize| -> Vec<([i32; 3], Id)> { let (du, dw) = dirs[k % 4]; (1..=8).map(|i| (w([pc[0] + du * i, pc[1], pc[2] + dw * i]), bras)).collect() };
    m.dials.push(Dial { name: format!("{TAG}pivot"), n: 4, draw: (0..4).map(|k| [arm(k), arm(k + 1)].concat()).collect(), auto: PIVOT_T, carry: true, ..Default::default() });
    // les pierres qui paraissent et disparaissent : A, A et B, B, A et B
    let verre = id("aether_glass"); let jeu = |k: usize| -> Vec<([i32; 3], Id)> { s.pierres[k].iter().map(|q| (w(*q), verre)).collect() };
    m.dials.push(Dial { name: format!("{TAG}pierres"), n: 4, draw: vec![jeu(0), [jeu(0), jeu(1)].concat(), jeu(1), [jeu(0), jeu(1)].concat()], auto: PIERRES_T, ..Default::default() });
    // le radeau : il va et vient le long du gouffre, deux cases par cran
    m.dials.push(Dial { name: format!("{TAG}radeau"), n: 5, draw: (0..5).map(|k| s.radeau.iter().map(|q| (w([q[0], q[1], q[2] + 2 * k]), bras)).collect()).collect(), auto: RADEAU_T, swing: true, carry: true, ..Default::default() });
    // les blocs d'Éther reviennent à leur place quand on s'éloigne (tant que la porte, ou le pont, n'en a pas besoin)
    m.homes.push(Home { min: world([-44, s.gp - 10, 586]), max: world([44, s.gp + 24, 626]), homes: s.blocs.iter().map(|q| w(*q)).collect(), keep: format!("{TAG}porte") });
    let r1 = wb(s.salles[1]); m.homes.push(Home { min: r1.0, max: r1.1, homes: vec![w(s.bloc1)], keep: format!("{TAG}pont") });
    let hint = |m: &mut Mech, b: ([i32; 3], [i32; 3]), t: &str| { let b = wb(b); m.hints.push(Hint { min: b.0, max: b.1, text: t.into(), shown: false, xp: 0.0 }) };
    hint(&mut m, s.salles[0], "Trois dalles serties de runes devant la porte du temple. Quelque part alentour, trois blocs d'Éther attendent qu'on les y pose.");
    hint(&mut m, s.salles[1], "Sur le seuil : « Ce qui pèse sur l'autre rive fait naître le pont. » Près de l'entrée, un sablier de bronze (un levier) ramène les blocs à leur place.");
    hint(&mut m, s.salles[2], "Gravé sur le rebord : « Le monde tourne autour de qui sait attendre. »");
    hint(&mut m, s.salles[3], "Gravé sur le rebord : « Ce qui paraît s'efface, ce qui s'efface reparaît. » Tout au bout, une colonne de gravité dort : un levier la réveille.");
    hint(&mut m, s.salles[4], "Une frise court sur les murs de la galerie : « Ce que l'œil ne voit pas, l'Éther le révèle. »");
    m
}

impl Session {
    /// Près du Sanctuaire interdit ?
    pub fn pres_du_sanctuaire(&self) -> bool { let c = world([LANDS[3].1[0], 0, LANDS[3].1[1]]); self.in_aetheria() && (self.player.p[0] - c[0] as f64).hypot(self.player.p[2] - c[2] as f64) < LANDS[3].2 + 90.0 }
    /// Les colonnes d'anomalie actives.
    pub fn colonnes_actives(&self) -> Vec<&'static crate::aetheria::Colonne> { infini().colonnes.iter().filter(|c| c.fil.is_empty() || self.mech.is_on_pub(&format!("{TAG}{}", c.fil))).collect() }
    /// Ramener les blocs d'Éther d'une salle à leur place (le sablier ; un bloc lâché dans le vide).
    pub fn infini_ramener(&mut self, b: ([i32; 3], [i32; 3]), homes: &[[i32; 3]]) -> bool {
        let pb = id("push_block"); let mut found = Vec::new();
        for x in b.0[0]..=b.1[0] { for y in b.0[1]..=b.1[1] { for z in b.0[2]..=b.1[2] { if self.world.get(x, y, z) == Some(pb) { found.push([x, y, z]); } } } }
        if homes.iter().all(|h| found.contains(h)) { return false; }
        let mut e: Vec<(i32, i32, i32, Id)> = found.iter().filter(|q| !homes.contains(q)).map(|q| (q[0], q[1], q[2], 0)).collect();
        for h in homes { if !found.contains(h) { e.push((h[0], h[1], h[2], pb)); } }
        if self.aeth.pouvoirs.tenu.is_some_and(|t| found.contains(&t.0)) { self.aeth.pouvoirs.tenu = None; }
        self.world.edit_many(&e); self.dirty = true; true
    }
    /// Chaque image, près du Sanctuaire interdit.
    pub fn infini_tick(&mut self, dt: f64) {
        if !self.pres_du_sanctuaire() { return; } let s = infini(); if s.porte.is_empty() { return; }
        if !self.mech.wires.iter().any(|w| w.name.starts_with(TAG)) { self.mech.absorb(mechs()); self.dirty = true; }
        let me = self.player.p; let _ = dt;
        // la stèle des lois oubliées
        let q17 = self.quest_state("a2_17"); let st = world(s.stele);
        if (q17.active() || q17 == crate::recit::St::Terminee) && !self.flag("aeth_pouvoir_telekinesie") && (me[0] - st[0] as f64 - 0.5).hypot(me[2] - st[2] as f64 - 0.5) < 4.0 && (me[1] - st[1] as f64).abs() < 3.0 {
            self.camp.flags.insert("aeth_pouvoir_telekinesie".into()); self.aeth.pouvoirs.sel = crate::pouvoirs::TK; self.sound.pickup(); self.dirty = true;
            self.notes.push("La stèle s'éveille sous votre main : les lois qu'elle grave entrent en vous. Nouveau pouvoir d'Éther : la Télékinésie (touche X visée sur un bloc d'Éther pour le saisir, X encore pour le lâcher ; visée sur un levier, elle l'actionne de loin).".into()); }
        // la porte du temple : les trois dalles portent leur bloc
        let verre = id("aether_glass");
        if self.mech.is_on_pub(&format!("{TAG}porte")) { let p0 = world(s.porte[0]); if self.world.get(p0[0], p0[1], p0[2]) == Some(verre) {
            let e: Vec<(i32, i32, i32, Id)> = s.porte.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&e); self.dirty = true; self.sound.thump([p0[0] as f64, p0[1] as f64, p0[2] as f64]);
            self.camp.flags.insert("aeth_infini_ouvert".into()); self.notes.push("Les trois dalles s'enfoncent ensemble : le voile d'Éther de la porte se dissipe. Le Temple de l'Infini est ouvert.".into()); } }
        // le pont d'Éther : il existe tant que la dalle de l'autre rive porte quelque chose
        let pont = self.mech.is_on_pub(&format!("{TAG}pont")); let q0 = world(s.pont[0]); let now = self.world.get(q0[0], q0[1], q0[2]);
        if (pont && now == Some(0)) || (!pont && now == Some(verre)) { let e: Vec<(i32, i32, i32, Id)> = s.pont.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], if pont { verre } else { 0 }) }).filter(|q| self.world.get(q.0, q.1, q.2) == Some(if pont { 0 } else { verre })).collect();
            self.world.edit_many(&e); self.dirty = true; self.notes.push(if pont { "Un pont d'Éther se tisse au-dessus de la tranchée." } else { "Le pont d'Éther s'effiloche et disparaît." }.into()); }
        // les colonnes qui dorment : réveillées, on le dit une fois
        for c in s.colonnes.iter().filter(|c| !c.fil.is_empty()) { let key = format!("aeth_colonne_{}", c.fil); if !self.mech.is_on_pub(&format!("{TAG}{}", c.fil)) || self.flag(&key) { continue; }
            self.camp.flags.insert(key); self.dirty = true;
            self.notes.push(if c.fil == "grav" { "Un grondement sourd : la colonne de gravité s'éveille, et sa lumière monte jusqu'à l'étage." } else { "La grille s'escamote ; au fond du puits, une colonne de lumière s'allume dans un coin." }.into()); }
        // le sablier : il ramène les blocs de la salle des Équilibres
        let sab = world(s.sablier); if let Some(b) = self.world.get(sab[0], sab[1], sab[2]) { let n = BLOCKS[b as usize].name; if n.starts_with("lever_on") {
            let f = n.split_once('@').map(|x| format!("lever@{}", x.1)).unwrap_or("lever".into()); self.world.edit(sab[0], sab[1], sab[2], id(&f));
            let moved = self.infini_ramener(wb(s.salles[1]), &[world(s.bloc1)]); self.notes.push(if moved { "Le sablier se retourne : le bloc d'Éther s'efface et reparaît à sa place." } else { "Le sablier se retourne : rien n'a quitté sa place." }.into()); self.sound.place("stone"); self.dirty = true; } }
        // le passage que montre la Vision
        if !self.flag("aeth_passage_cache") && self.aeth.pouvoirs.vision > 0.0 { let c = world(s.cache[1]); if (me[0] - c[0] as f64).hypot(me[2] - c[2] as f64) < 10.0 && (me[1] - c[1] as f64).abs() < 4.0 {
            let e: Vec<(i32, i32, i32, Id)> = s.cache.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&e); self.camp.flags.insert("aeth_passage_cache".into()); self.dirty = true;
            self.notes.push("Sous la Vision d'Éther, un pan du mur se dissout : il n'a jamais existé. Un passage s'ouvre vers le cœur du temple.".into()); self.sound.pickup(); } }
        // le Cristal de l'Infini
        let cr = world(s.cristal); if !self.flag("aeth_coeur_infini") && self.quest_state("a2_18").active() && (me[0] - cr[0] as f64 - 0.5).hypot(me[2] - cr[2] as f64 - 0.5) < 4.0 && (me[1] - cr[1] as f64).abs() < 3.0 {
            self.camp.flags.insert("aeth_coeur_infini".into()); self.dirty = true; self.sound.pickup();
            self.notes.push("Le Cristal de l'Infini tourne lentement sur lui-même. Dans ses facettes passent des images : des Anciens, un puits de lumière, une porte ouverte sur un ciel qui n'est pas le nôtre.".into()); }
        // le Sanctuaire originel : le couvercle du puits s'efface quand la quête 20 commence ; les projections parlent ; l'autel
        let q20 = self.quest_state("a2_20"); let q20_ouvert = q20.active() || q20 == crate::recit::St::Terminee;
        if q20_ouvert { let c0 = world(s.couvercle[0]); if self.world.get(c0[0], c0[1], c0[2]) == Some(verre) {
            let e: Vec<(i32, i32, i32, Id)> = s.couvercle.iter().map(|q| { let q = world(*q); (q[0], q[1], q[2], 0) }).collect(); self.world.edit_many(&e); self.dirty = true;
            self.notes.push("Devant le sanctuaire, au bout de l'avenue, le couvercle de verre d'un puits s'est dissous : il descend sous l'île.".into()); } }
        if q20.active() {
            for (k, m) in s.memoires.iter().enumerate() { let key = format!("aeth_memoire{}", k + 1); if self.flag(&key) { continue; } let p = world(*m);
                if (me[0] - p[0] as f64 - 0.5).hypot(me[2] - p[2] as f64 - 0.5) < 3.5 && (me[1] - p[1] as f64).abs() < 3.0 {
                    if k == 4 && !(0..4).all(|j| self.flag(&format!("aeth_memoire{}", j + 1))) { continue; } // la dernière, quand on a entendu les autres
                    self.camp.flags.insert(key); self.dirty = true; self.sound.pickup(); self.notes.push(MEMOIRES[k].into());
                    if (0..4).all(|j| self.flag(&format!("aeth_memoire{}", j + 1))) { self.camp.flags.insert("aeth_memoires".into()); }
                    if k == 4 { self.camp.flags.insert("aeth_revelation".into()); } } }
            let a = world(s.autel); if !self.flag("aeth_stab4") && self.flag("aeth_revelation") && (me[0] - a[0] as f64 - 0.5).hypot(me[2] - a[2] as f64 - 0.5) < 3.0 && (me[1] - a[1] as f64).abs() < 3.0 {
                self.camp.flags.insert("aeth_stab4".into()); let _ = self.camp_do("donne stabilisateur 1"); self.dirty = true; self.sound.pickup();
                self.notes.push("Sur l'autel, le quatrième stabilisateur, et gravés autour, les schémas qui permettent de reconfigurer le Puits d'Éther.".into()); } }
        // les colonnes d'anomalie soulèvent ; dans les champs d'air lent, on tombe doucement
        if self.dead.is_none() && !self.player.fly {
            if self.colonnes_actives().iter().any(|c| { let (a, z) = (world([c.a[0], c.y0, c.a[1]]), world([c.a[0] + c.n[0] - 1, c.y1, c.a[1] + c.n[1] - 1])); me[0] >= a[0] as f64 - 0.25 && me[0] < z[0] as f64 + 1.25 && me[2] >= a[2] as f64 - 0.25 && me[2] < z[2] as f64 + 1.25 && me[1] >= a[1] as f64 - 0.5 && me[1] <= z[1] as f64 }) {
                self.player.v[1] = self.player.v[1].max(POUSSEE); self.player.ground = false; }
            else if s.champs.iter().any(|b| dedans(me, wb(*b))) { self.player.v[1] = self.player.v[1].max(CHUTE_LENTE); } }
    }
    /// Ce que montrent les anomalies : dans chaque colonne active, quatre fils de lumière aux coins et des éclats qui montent ;
    /// au Sanctuaire originel, les projections mémorielles (des silhouettes de lumière qui vacillent) et la faille.
    pub(crate) fn infini_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        let mut o = Vec::new(); if !self.pres_du_sanctuaire() { return o; } let me = self.player.p; let s = infini();
        let dr = |m, r| crate::actors::Draw { m, r, view: false, local: false, hero: false, dynamic: false, hurt: 0.0 };
        let fa = world([0, 0, 0]); let fa = [s.faille[0] + fa[0] as f64, s.faille[1], s.faille[2] + fa[2] as f64];
        if (fa[0] - me[0]).hypot(fa[2] - me[2]) < 60.0 && me[1] < s.gp as f64 {
            for (k, m) in s.memoires.iter().enumerate() { let p = world(*m); let vac = 0.85 + 0.15 * (self.elapsed * 7.0 + k as f64 * 1.7).sin(); let yaw = (me[0] - p[0] as f64 - 0.5).atan2(me[2] - p[2] as f64 - 0.5);
                o.push(dr(crate::view::trs(p[0] as f64 + 0.5, p[1] as f64 + 1.0 + 0.05 * (self.elapsed * 2.0).sin(), p[2] as f64 + 0.5, yaw, 0.0, vac), md.part(if k == 4 { "projection_azrael" } else { "projection" }))); }
            for j in 0..36 { let a = j as f64 / 36.0 * std::f64::consts::TAU; let r = 1.2 + 0.9 * ((j % 3) as f64 / 2.0); let sp = self.elapsed * (0.8 + (j % 3) as f64 * 0.5);
                o.push(dr(crate::view::trs(fa[0] + (a + sp).sin() * r, fa[1] + 0.3 * (a * 3.0 + self.elapsed).sin(), fa[2] + (a + sp).cos() * r, a + sp, 0.3, 1.0), md.part("faille_eclat"))); } }
        for (k, c) in self.colonnes_actives().iter().enumerate() { let a = world([c.a[0], c.y0, c.a[1]]); if (a[0] as f64 - me[0]).hypot(a[2] as f64 - me[2]) > 70.0 { continue; }
            let h = (c.y1 - c.y0 + 1) as f64; let n = (h * 1.5) as usize + 6;
            for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] { let mut m = crate::view::trs(a[0] as f64 + du * c.n[0] as f64, a[1] as f64, a[2] as f64 + dw * c.n[1] as f64, 0.0, -std::f64::consts::FRAC_PI_2, 1.0); for r in 8..11 { m[r] *= h as f32; }
                o.push(crate::actors::Draw { m, r: md.part("colonne_fil"), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); }
            for j in 0..n { let f = crate::noise::hash_float(j as i32, k as i32, 61, 1); let t = (self.elapsed * 0.35 + f).fract(); let (ru, rw) = (crate::noise::hash_float(j as i32, k as i32, 61, 2), crate::noise::hash_float(j as i32, k as i32, 61, 3));
                let p = [a[0] as f64 + ru * c.n[0] as f64, a[1] as f64 + t * h, a[2] as f64 + rw * c.n[1] as f64];
                o.push(crate::actors::Draw { m: crate::view::trs(p[0], p[1], p[2], self.elapsed + f * 6.0, 0.0, 1.0 - t * 0.5), r: md.part("anomalie"), view: false, local: false, hero: false, dynamic: false, hurt: 0.0 }); } }
        o
    }
}
/// La pièce des anomalies : un éclat de lumière bleu pâle.
pub fn parts() -> Vec<(&'static str, crate::mesher::VBuf)> {
    use crate::mesher::{bx, kind::EMIT, VBuf};
    let mut e = VBuf::new(80); bx(&mut e, -0.08, -0.22, -0.08, 0.08, 0.22, 0.08, 0.7, 0.9, 1.0, 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
    let mut t = VBuf::new(80); bx(&mut t, -0.07, -0.07, -0.07, 0.07, 0.07, 0.07, 0.55, 0.95, 1.0, 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
    let mut fil = VBuf::new(80); bx(&mut fil, -0.03, -0.03, 0.0, 0.03, 0.03, 1.0, 0.6, 0.85, 1.0, 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
    // une projection mémorielle : une silhouette de lumière bleu pâle (tête, robe, bras) ; celle d'Azrael, violette
    let silhouette = |c: [f64; 3]| { let mut o = VBuf::new(400); let q = |o: &mut VBuf, a: [f64; 6]| bx(o, a[0], a[1], a[2], a[3], a[4], a[5], c[0], c[1], c[2], 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
        q(&mut o, [-0.12, 1.5, -0.12, 0.12, 1.76, 0.12]); q(&mut o, [-0.2, 0.75, -0.13, 0.2, 1.45, 0.13]); q(&mut o, [-0.26, 0.0, -0.18, 0.26, 0.8, 0.18]);
        for sx in [-1.0f64, 1.0] { q(&mut o, [sx * 0.21 - 0.06, 0.8, -0.06, sx * 0.21 + 0.06, 1.42, 0.06]); } q(&mut o, [-0.03, 1.38, -0.03, 0.03, 1.5, 0.03]); o };
    let mut f = VBuf::new(80); bx(&mut f, -0.05, -0.05, -0.25, 0.05, 0.05, 0.25, 0.85, 0.55, 1.0, 0.0, 255.0, 255.0, EMIT, true, 0.0, 255.0);
    vec![("anomalie", e), ("tk_eclat", t), ("colonne_fil", fil), ("projection", silhouette([0.45, 0.78, 1.0])), ("projection_azrael", silhouette([0.78, 0.45, 1.0])), ("faille_eclat", f)]
}
