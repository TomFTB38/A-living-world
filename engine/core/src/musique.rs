//! La musique d'ambiance : de vrais instruments et des morceaux composés, pas des bips.
//!
//! **Les instruments** sont synthétisés sans fichier : la harpe et la guitare sont des cordes pincées (Karplus-Strong :
//! un bruit bref qui tourne dans une boucle et s'y amortit comme une corde), le piano et le célesta des sommes de
//! partiels qui s'éteignent chacun à leur vitesse, la flûte une onde douce avec son souffle et un vibrato qui vient après
//! l'attaque, les cordes et le chœur des nappes lentes (le chœur passe par deux formants, comme une voix sur « ah »), le
//! violoncelle et le cor des notes tenues qui enflent, les timbales un coup grave qui descend.
//!
//! **Les morceaux** sont composés à chaque fois, d'un style tiré parmi plusieurs pour chaque ambiance (`STYLES`) : une
//! tonalité, un mode, une grille d'accords de huit mesures, une mesure (à trois ou quatre temps), une instrumentation.
//! La mélodie se construit en phrases : un motif de deux mesures, sa réponse, le motif repris sur d'autres accords, une
//! cadence qui pose la phrase ; les temps forts tombent sur les notes de l'accord, les temps faibles passent par degrés,
//! un saut se rattrape par un pas en sens inverse, la phrase respire (des silences) et finit sur une note longue. Une
//! introduction de deux mesures (l'accompagnement seul), une ou plusieurs sections (« A », « AB », « ABA »…), une fin
//! sur l'accord de tonique qui s'éteint. Un morceau dure d'une à deux minutes.
//!
//! **Quand** (`audio::Mixer`) : la musique d'ambiance ne joue pas tout le temps : un premier morceau après une demi-minute
//! environ, puis deux à cinq minutes de silence entre deux morceaux. Le danger, les scènes, le combat de l'Ombre et la fin
//! commencent tout de suite et durent tant qu'il le faut.
use crate::audio::Mood;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Inst { Harpe, Guitare, Piano, Celesta, Flute, Cordes, Bourdon, Violon, Violoncelle, Contrebasse, Cor, Choeur, Timbale }
/// Une note à jouer : quand (secondes, horloge du mélangeur), quel instrument, une à trois fréquences (une nappe joue un
/// accord), combien de temps, quel volume, où (−1 à gauche, 1 à droite).
#[derive(Clone, Copy, Debug)]
pub struct Ev { pub t: f64, pub inst: Inst, pub f: [f32; 3], pub n: u8, pub dur: f32, pub vol: f32, pub pan: f32,
    /// La couche de la musique de combat : 0 joue toujours, 1 (l'accompagnement qui presse) quand le combat s'intensifie, 2 (les
    /// timbales, les violons à l'octave) au plus fort. Le mélangeur choisit au moment de jouer chaque note (`audio::Mixer`).
    pub couche: u8 }

pub fn hz(m: f32) -> f32 { 440.0 * 2f32.powf((m - 69.0) / 12.0) }

// ————————————————————————————————————————————————— les instruments —————————————————————————————————————————————————

/// Filtre d'état (Chamberlin) : passe-bande pour les formants du chœur et le souffle de la flûte.
#[derive(Clone, Copy, Default)] struct Svf { lo: f32, bd: f32 }
impl Svf { #[inline] fn bande(&mut self, x: f32, fc: f32, q: f32, sr: f32) -> f32 { let f = 2.0 * (std::f32::consts::PI * fc.min(sr * 0.2) / sr).sin(); let hi = x - self.lo - q * self.bd; self.bd += f * hi; self.lo += f * self.bd; self.bd } }
#[derive(Clone, Copy, Default)] struct Pb { z: f32 }
impl Pb { #[inline] fn run(&mut self, x: f32, fc: f32, sr: f32) -> f32 { let a = 1.0 - (-TAU * fc / sr).exp(); self.z += a * (x - self.z); self.z } }
#[inline] fn blep(t: f32, d: f32) -> f32 { if t < d { let x = t / d; x + x - x * x - 1.0 } else if t > 1.0 - d { let x = (t - 1.0) / d; x * x + x + x + 1.0 } else { 0.0 } }
#[inline] fn scie(ph: f32, d: f32) -> f32 { ph * 2.0 - 1.0 - blep(ph, d) }

/// Une voix d'instrument en train de sonner.
pub struct Synth {
    e: Ev, t: f32, pub wait: u32, pub group: u32, g: [f32; 2], ph: [f32; 8], ks: Vec<f32>, w: usize, prev: f32, pb: [Pb; 4], svf: [Svf; 4], rnd: u32, fin: f32,
}
impl Synth {
    pub fn new(e: Ev, sr: f32, wait: u32, group: u32, graine: u32) -> Synth {
        let a = (e.pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI; let g = [a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2];
        let mut s = Synth { e, t: 0.0, wait, group, g, ph: [0.0; 8], ks: Vec::new(), w: 0, prev: 0.0, pb: [Pb::default(); 4], svf: [Svf::default(); 4], rnd: graine | 1, fin: 0.0 };
        for (i, p) in s.ph.iter_mut().enumerate() { *p = (graine.wrapping_mul(2654435761).wrapping_add(i as u32 * 40503) >> 8) as f32 / 16777216.0; }
        s.fin = match e.inst { Inst::Harpe | Inst::Guitare => e.dur.max(1.6) + 0.4, Inst::Piano => e.dur + 0.7, Inst::Celesta => e.dur.max(1.2) + 0.5, Inst::Timbale => 1.6, Inst::Cordes | Inst::Bourdon => e.dur + 1.2, Inst::Choeur => e.dur + 1.4, _ => e.dur + 0.35 };
        if matches!(e.inst, Inst::Harpe | Inst::Guitare) {
            // la corde : un bruit bref, adouci (plus pour la guitare), qui tournera dans la boucle
            let n = (sr / e.f[0]) as usize + 3; let clair = if e.inst == Inst::Harpe { 0.55 } else { 0.32 }; let mut z = 0.0;
            s.ks = (0..n).map(|_| { let x = s.bruit(); z += clair * (x - z); z }).collect();
            let m = s.ks.iter().sum::<f32>() / n as f32; for x in s.ks.iter_mut() { *x -= m; }
        }
        s
    }
    fn bruit(&mut self) -> f32 { let mut x = self.rnd; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.rnd = x; (x >> 8) as f32 / 8388608.0 - 1.0 }
    /// L'échantillon suivant (gauche, droite), ou `None` quand la note s'est tue.
    pub fn sample(&mut self, sr: f32) -> Option<[f32; 2]> {
        if self.t >= self.fin { return None; }
        let (t, e) = (self.t, self.e); let f = e.f[0]; let dt = 1.0 / sr;
        // l'extinction après la durée de la note (chaque instrument à sa façon), pour les voix tenues
        let tenu = |att: f32, rel: f32| { let a = (t / att).min(1.0); let r = if t > e.dur { (-(t - e.dur) / rel).exp() } else { 1.0 }; a * a * (3.0 - 2.0 * a) * r };
        let x = match e.inst {
            Inst::Harpe | Inst::Guitare => {
                let n = self.ks.len(); let d = sr / f - 0.5; let mut r = self.w as f32 - d; if r < 0.0 { r += n as f32; }
                let i0 = r as usize % n; let fr = r.fract(); let y = self.ks[i0] * (1.0 - fr) + self.ks[(i0 + 1) % n] * fr;
                let perte = if e.inst == Inst::Harpe { 0.9975 } else { 0.996 }; let v = perte * 0.5 * (y + self.prev); self.prev = y; self.ks[self.w] = v; self.w = (self.w + 1) % n;
                let fin = if t > self.fin - 0.4 { (self.fin - t) / 0.4 } else { 1.0 }; y * 0.9 * fin
            }
            Inst::Piano => {
                // six partiels un peu étirés (la raideur de la corde), chacun s'éteint à sa vitesse ; plus long dans le grave
                let tau0 = 1.5 * (440.0 / f).powf(0.35); let mut s = 0.0;
                for k in 0..6 { let kk = (k + 1) as f32; let fk = f * kk * (1.0 + 0.00035 * kk * kk).sqrt(); if fk > sr * 0.45 { break; }
                    self.ph[k] = (self.ph[k] + fk * dt).fract(); s += [1.0, 0.45, 0.25, 0.14, 0.08, 0.05][k] * (-t / (tau0 / kk.powf(0.7))).exp() * (self.ph[k] * TAU).sin(); }
                let a = (t / 0.004).min(1.0); let r = if t > e.dur { (-(t - e.dur) / 0.14).exp() } else { 1.0 }; self.pb[0].run(s * a * r, 3800.0, sr) * 0.7
            }
            Inst::Celesta => {
                // une petite cloche : des partiels inharmoniques qui s'éteignent vite, le fondamental qui reste
                let mut s = 0.0; for (k, (m, a, tau)) in [(1.0f32, 1.0f32, 1.3f32), (2.0, 0.28, 0.5), (3.0, 0.1, 0.25), (4.17, 0.08, 0.16), (5.43, 0.04, 0.1)].iter().enumerate() {
                    self.ph[k] = (self.ph[k] + f * m * dt).fract(); s += a * (-t / tau).exp() * (self.ph[k] * TAU).sin(); }
                s * (t / 0.002).min(1.0) * 0.8
            }
            Inst::Flute => {
                // l'onde douce, le vibrato qui vient après l'attaque, le souffle autour du deuxième harmonique
                let vib = 1.0 + 0.0045 * ((t - 0.3).max(0.0) * 2.0).min(1.0) * (TAU * 5.0 * t).sin(); let fq = f * vib;
                self.ph[0] = (self.ph[0] + fq * dt).fract(); let p = self.ph[0] * TAU;
                let ton = p.sin() + 0.22 * (2.0 * p).sin() + 0.06 * (3.0 * p).sin(); let b = self.bruit(); let souffle = self.svf[0].bande(b, fq * 2.0, 0.35, sr) * 0.09;
                (ton * 0.8 + souffle) * tenu(0.07, 0.16)
            }
            Inst::Cordes | Inst::Bourdon | Inst::Choeur => {
                // une nappe : chaque note, deux scies un peu désaccordées, un vibrato lent ; le chœur, par deux formants (« ah »)
                let n = e.n.clamp(1, 3) as usize; let (mut l, mut r) = (0.0, 0.0); let lent = 1.0 + 0.0025 * (TAU * 4.6 * t).sin();
                for k in 0..n { for j in 0..2 { let i = k * 2 + j; let fq = e.f[k] * lent * if j == 0 { 0.9975 } else { 1.0029 }; self.ph[i] = (self.ph[i] + fq * dt).fract(); let s = scie(self.ph[i], fq * dt); if j == 0 { l += s; } else { r += s; } } }
                let (l, r) = if e.inst == Inst::Choeur { (self.svf[0].bande(l, 680.0, 0.25, sr) + 0.6 * self.svf[1].bande(l, 1100.0, 0.3, sr), self.svf[2].bande(r, 690.0, 0.25, sr) + 0.6 * self.svf[3].bande(r, 1120.0, 0.3, sr)) } else { (l, r) };
                let fc = match e.inst { Inst::Bourdon => 420.0, Inst::Choeur => 2400.0, _ => 1500.0 }; let env = tenu((e.dur * 0.3).min(if e.inst == Inst::Choeur { 1.2 } else { 1.5 }), if e.inst == Inst::Choeur { 1.2 } else { 1.0 });
                let a = self.pb[0].run(l, fc, sr) * env / n as f32; let b = self.pb[1].run(r, fc, sr) * env / n as f32; self.t += dt;
                return Some([a * e.vol * self.g[0], b * e.vol * self.g[1]]);
            }
            Inst::Violon | Inst::Violoncelle | Inst::Contrebasse => {
                // une corde frottée : l'archet tire une onde en dents de scie (avec son grain), le vibrato vient après
                // l'attaque, la caisse la colore par ses résonances (plus graves pour le violoncelle et la contrebasse)
                let (vd, vf, att, caisse): (f32, f32, f32, [(f32, f32); 3]) = match e.inst {
                    Inst::Violon => (0.006, 5.8, 0.09, [(290.0, 1.0), (470.0, 0.8), (2800.0, 0.55)]),
                    Inst::Violoncelle => (0.005, 5.3, 0.12, [(110.0, 1.0), (230.0, 0.9), (1300.0, 0.4)]),
                    _ => (0.004, 4.8, 0.16, [(60.0, 1.0), (120.0, 0.9), (700.0, 0.35)]) };
                let vib = 1.0 + vd * ((t - 0.22).max(0.0) * 2.5).min(1.0) * (TAU * vf * t).sin(); let fq = f * vib; self.ph[0] = (self.ph[0] + fq * dt).fract();
                let grain = self.bruit() * 0.08; let s = scie(self.ph[0], fq * dt) * (1.0 + grain);
                let mut y = 0.25 * s; for (k, (fc, g)) in caisse.iter().enumerate() { y += g * self.svf[k].bande(s, *fc, 0.9, sr); }
                let haut = match e.inst { Inst::Violon => 4800.0, Inst::Violoncelle => 2600.0, _ => 1100.0 };
                let y = self.pb[0].run(y, haut, sr); self.pb[1].run(y, haut * 1.3, sr) * 0.55 * tenu(att, 0.22)
            }
            Inst::Cor => {
                // une scie adoucie qui enfle et s'ouvre en montant (son filtre suit l'attaque)
                let vib = 1.0 + 0.004 * ((t - 0.25).max(0.0) * 2.0).min(1.0) * (TAU * 5.0 * t).sin(); let fq = f * vib; self.ph[0] = (self.ph[0] + fq * dt).fract(); self.ph[1] = (self.ph[1] + fq * dt).fract();
                let s = 0.7 * scie(self.ph[0], fq * dt) + 0.5 * (self.ph[1] * TAU).sin(); let fc = f * (1.5 + 2.5 * (t / 0.25).min(1.0));
                let y = self.pb[0].run(s, fc, sr); self.pb[1].run(y, fc * 1.5, sr) * tenu(0.16, 0.25)
            }
            Inst::Timbale => {
                // un coup grave qui descend un peu, la peau qui frémit
                let fq = f * (1.0 - 0.18 * (1.0 - (-t / 0.08).exp())); self.ph[0] = (self.ph[0] + fq * dt).fract(); let b = self.bruit();
                let s = (self.ph[0] * TAU).sin() * (-t / 0.55).exp() + self.pb[0].run(b, 260.0, sr) * 2.5 * (-t / 0.06).exp(); s * (t / 0.003).min(1.0)
            }
        };
        self.t += dt; let v = x * e.vol; Some([v * self.g[0], v * self.g[1]])
    }
}

// ————————————————————————————————————————————————— la composition ——————————————————————————————————————————————————

const IONIEN: [f32; 7] = [0., 2., 4., 5., 7., 9., 11.]; const DORIEN: [f32; 7] = [0., 2., 3., 5., 7., 9., 10.]; const EOLIEN: [f32; 7] = [0., 2., 3., 5., 7., 8., 10.];
const LYDIEN: [f32; 7] = [0., 2., 4., 6., 7., 9., 11.]; const MIXO: [f32; 7] = [0., 2., 4., 5., 7., 9., 10.]; const HARMO: [f32; 7] = [0., 2., 3., 5., 7., 8., 11.]; const PHRYG: [f32; 7] = [0., 1., 3., 5., 7., 8., 10.];

/// Ce qui accompagne la mélodie.
#[derive(Clone, Copy)]
enum Acc { /** le piano à deux mains : la main gauche dans le grave (la basse, son octave), la droite égrène l'accord */ Piano(&'static [u8]), /** l'accord égrené en croches, selon un motif */ Arpege(Inst, &'static [u8]), /** l'accord plaqué, une ou deux fois par mesure */ Accords(Inst), /** à trois temps : la basse, puis l'accord deux fois */ Valse(Inst), /** une note répétée en croches, la quinte en accent */ Ostinato(Inst), Rien }
/// Un style de morceau : de quoi en composer beaucoup de différents.
struct Style {
    tempo: (f32, f32), mesure: u8, toniques: &'static [f32], modes: &'static [&'static [f32; 7]], grilles: &'static [[u8; 8]],
    /** le chant : un instrument par section, tiré de cette liste (un nom répété y pèse plus) */ chant: &'static [Inst], acc: &'static [Acc], /** la basse, tirée de cette liste (vide : aucune) */ basse: &'static [Inst], nappe: Option<Inst>,
    /** 0 des notes longues, 1 des noires, 2 des croches */ densite: u8, /** la part des notes faibles qui se taisent */ silences: f32,
    sections: &'static [&'static str], timbales: &'static [f32], vol: f32,
}
const UP: &[u8] = &[0, 1, 2, 3, 2, 1, 0, 1]; const MONTE: &[u8] = &[0, 2, 1, 3, 2, 4, 3, 1]; const BERCE: &[u8] = &[0, 2, 1, 2, 0, 2, 1, 2]; const LARGE: &[u8] = &[0, 1, 2, 4, 3, 2, 1, 2];

/// Les styles de chaque ambiance (dans l'ordre de `Mood`).
fn styles(m: Mood) -> &'static [Style] {
    // les grilles : des degrés (0 la tonique), une mesure chacun
    const G_PAISIBLE: [[u8; 8]; 5] = [[0, 4, 5, 3, 0, 4, 3, 4], [0, 3, 0, 4, 5, 3, 1, 4], [0, 5, 3, 4, 0, 5, 1, 4], [0, 2, 3, 0, 5, 3, 4, 4], [3, 0, 3, 4, 5, 3, 1, 4]];
    const G_SOMBRE: [[u8; 8]; 4] = [[0, 5, 3, 4, 0, 5, 6, 4], [0, 6, 5, 6, 0, 3, 4, 4], [0, 3, 6, 2, 5, 3, 4, 4], [0, 5, 2, 6, 3, 0, 4, 4]];
    const G_MODAL: [[u8; 8]; 3] = [[0, 6, 0, 3, 0, 6, 3, 0], [0, 3, 0, 6, 5, 6, 0, 0], [0, 1, 0, 6, 0, 1, 6, 0]];
    const G_DRONE: [[u8; 8]; 2] = [[0, 0, 5, 5, 3, 3, 0, 0], [0, 0, 0, 1, 0, 0, 6, 0]];
    use Inst::*;
    const P: Acc = Acc::Piano(LARGE); const PM: Acc = Acc::Piano(MONTE); const PU: Acc = Acc::Piano(UP); const PB: Acc = Acc::Piano(BERCE);
    static CALME: [Style; 6] = [
        // une romance au piano seul, les deux mains
        Style { tempo: (64., 76.), mesure: 4, toniques: &[60., 62., 64., 65.], modes: &[&IONIEN, &LYDIEN], grilles: &G_PAISIBLE, chant: &[Piano], acc: &[P, PM], basse: &[], nappe: None, densite: 1, silences: 0.1, sections: &["AB", "ABA", "AA"], timbales: &[], vol: 1.0 },
        // le piano et le violon, une contrebasse, des cordes
        Style { tempo: (60., 72.), mesure: 4, toniques: &[60., 62., 65.], modes: &[&IONIEN, &MIXO], grilles: &G_PAISIBLE, chant: &[Violon, Piano, Violon], acc: &[PM, PU], basse: &[Contrebasse], nappe: Some(Cordes), densite: 1, silences: 0.08, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // une valse au piano, le violon ou le violoncelle qui chante
        Style { tempo: (92., 108.), mesure: 3, toniques: &[60., 62., 65.], modes: &[&IONIEN, &MIXO], grilles: &G_PAISIBLE, chant: &[Piano, Violon, Violoncelle], acc: &[Acc::Valse(Piano)], basse: &[], nappe: None, densite: 1, silences: 0.1, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // la prairie : harpe ou piano égrenés, la flûte ou le violon, le violoncelle
        Style { tempo: (68., 80.), mesure: 4, toniques: &[62., 64., 65., 67.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Flute, Violon, Piano], acc: &[Acc::Arpege(Harpe, UP), PB], basse: &[Violoncelle, Contrebasse], nappe: Some(Cordes), densite: 1, silences: 0.12, sections: &["AB", "AA", "ABA"], timbales: &[], vol: 1.0 },
        // le ruisseau : la guitare, le piano, une contrebasse
        Style { tempo: (66., 78.), mesure: 4, toniques: &[60., 62., 64.], modes: &[&MIXO, &IONIEN], grilles: &G_PAISIBLE, chant: &[Piano, Flute, Violon], acc: &[Acc::Arpege(Guitare, MONTE), PM], basse: &[Contrebasse], nappe: None, densite: 1, silences: 0.15, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
        // le matin : piano posé, célesta, cordes graves
        Style { tempo: (58., 68.), mesure: 4, toniques: &[60., 62., 65.], modes: &[&LYDIEN, &IONIEN], grilles: &G_PAISIBLE, chant: &[Piano, Celesta, Piano], acc: &[Acc::Accords(Piano), P], basse: &[Contrebasse, Violoncelle], nappe: Some(Cordes), densite: 0, silences: 0.08, sections: &["AB", "A"], timbales: &[], vol: 1.0 },
    ];
    static NUIT: [Style; 5] = [
        // piano seul, grave, mineur
        Style { tempo: (52., 62.), mesure: 4, toniques: &[55., 57., 60.], modes: &[&EOLIEN, &DORIEN], grilles: &G_SOMBRE, chant: &[Piano], acc: &[P, PB], basse: &[], nappe: None, densite: 0, silences: 0.15, sections: &["A", "AB"], timbales: &[], vol: 1.0 },
        // le violoncelle qui chante sur le piano
        Style { tempo: (50., 60.), mesure: 4, toniques: &[57., 59., 62.], modes: &[&DORIEN, &EOLIEN], grilles: &G_SOMBRE, chant: &[Violoncelle, Piano], acc: &[PM, Acc::Arpege(Harpe, MONTE)], basse: &[Contrebasse], nappe: Some(Cordes), densite: 0, silences: 0.1, sections: &["A", "AB"], timbales: &[], vol: 1.0 },
        // une complainte au violon
        Style { tempo: (54., 64.), mesure: 4, toniques: &[57., 60., 62.], modes: &[&EOLIEN, &HARMO], grilles: &G_SOMBRE, chant: &[Violon, Violon, Piano], acc: &[PB, P], basse: &[Contrebasse], nappe: Some(Cordes), densite: 0, silences: 0.12, sections: &["AB", "A"], timbales: &[], vol: 1.0 },
        // une berceuse au célesta et au piano, à trois temps
        Style { tempo: (70., 82.), mesure: 3, toniques: &[60., 62., 64.], modes: &[&EOLIEN, &DORIEN], grilles: &G_SOMBRE, chant: &[Celesta, Piano], acc: &[Acc::Valse(Piano)], basse: &[], nappe: Some(Cordes), densite: 1, silences: 0.12, sections: &["AA", "AB"], timbales: &[], vol: 0.95 },
        // la flûte grave sur les cordes, une contrebasse
        Style { tempo: (50., 58.), mesure: 4, toniques: &[55., 57.], modes: &[&EOLIEN, &PHRYG], grilles: &G_SOMBRE, chant: &[Flute, Violoncelle], acc: &[Acc::Rien, PB], basse: &[Contrebasse], nappe: Some(Cordes), densite: 0, silences: 0.2, sections: &["A", "AB"], timbales: &[], vol: 1.0 },
    ];
    static CONSTRUCTION: [Style; 4] = [
        // le piano enjoué, la guitare, une contrebasse
        Style { tempo: (90., 104.), mesure: 4, toniques: &[60., 62., 64.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Piano], acc: &[Acc::Arpege(Guitare, UP), PU], basse: &[Contrebasse], nappe: None, densite: 2, silences: 0.1, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // un air de violon, la guitare qui presse doucement
        Style { tempo: (96., 108.), mesure: 4, toniques: &[60., 62.], modes: &[&MIXO, &DORIEN], grilles: &G_MODAL, chant: &[Violon, Violon, Flute], acc: &[Acc::Arpege(Guitare, MONTE), PM], basse: &[Contrebasse, Guitare], nappe: None, densite: 2, silences: 0.12, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
        // une valse d'atelier, au piano
        Style { tempo: (104., 118.), mesure: 3, toniques: &[60., 62., 65.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Piano, Violon], acc: &[Acc::Valse(Piano)], basse: &[], nappe: None, densite: 1, silences: 0.1, sections: &["AB"], timbales: &[], vol: 1.0 },
        // une ritournelle : harpe et piano, la flûte par moments
        Style { tempo: (92., 104.), mesure: 4, toniques: &[62., 65.], modes: &[&MIXO, &IONIEN], grilles: &G_MODAL, chant: &[Piano, Flute], acc: &[Acc::Arpege(Harpe, MONTE), PB], basse: &[Violoncelle], nappe: None, densite: 2, silences: 0.12, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
    ];
    static SUSPENSE: [Style; 4] = [
        // les contrebasses pincées qui rôdent, un violon très haut, très loin
        Style { tempo: (50., 58.), mesure: 4, toniques: &[50., 52.], modes: &[&HARMO, &PHRYG], grilles: &G_DRONE, chant: &[Violon, Celesta], acc: &[Acc::Arpege(Guitare, BERCE)], basse: &[Contrebasse], nappe: Some(Bourdon), densite: 0, silences: 0.45, sections: &["A"], timbales: &[], vol: 0.85 },
        // une nappe sourde, une contrebasse, quelques notes de piano grave qui tombent de loin
        Style { tempo: (44., 52.), mesure: 4, toniques: &[48., 50., 52.], modes: &[&PHRYG, &EOLIEN], grilles: &G_DRONE, chant: &[Piano, Celesta], acc: &[Acc::Rien], basse: &[Contrebasse], nappe: Some(Bourdon), densite: 0, silences: 0.45, sections: &["A", "AA"], timbales: &[], vol: 0.9 },
        // la harpe qui hésite, le violoncelle
        Style { tempo: (48., 56.), mesure: 4, toniques: &[50., 53.], modes: &[&HARMO, &EOLIEN], grilles: &G_DRONE, chant: &[Harpe, Violoncelle], acc: &[Acc::Rien], basse: &[Contrebasse], nappe: Some(Bourdon), densite: 0, silences: 0.4, sections: &["A"], timbales: &[], vol: 0.9 },
        // la flûte dans la grotte, qui résonne
        Style { tempo: (46., 54.), mesure: 3, toniques: &[52., 55.], modes: &[&DORIEN, &PHRYG], grilles: &G_DRONE, chant: &[Flute, Violon], acc: &[Acc::Rien], basse: &[], nappe: Some(Bourdon), densite: 0, silences: 0.35, sections: &["A", "AA"], timbales: &[], vol: 0.9 },
    ];
    // le danger : rien que des cordes, des timbales et le cor (ni piano ni guitare)
    static DANGER: [Style; 4] = [
        // les cordes à l'unisson, en croches pressées, le chœur et les timbales
        Style { tempo: (120., 132.), mesure: 4, toniques: &[47., 50.], modes: &[&PHRYG, &HARMO], grilles: &G_SOMBRE, chant: &[Violon, Violoncelle], acc: &[Acc::Ostinato(Violoncelle)], basse: &[Contrebasse], nappe: Some(Choeur), densite: 1, silences: 0.08, sections: &["AB", "AA"], timbales: &[0., 1.0, 2.0, 3.0], vol: 1.0 },
        // les violoncelles en ostinato, la contrebasse, les timbales, le cor qui appelle
        Style { tempo: (104., 116.), mesure: 4, toniques: &[50., 52.], modes: &[&HARMO], grilles: &G_SOMBRE, chant: &[Cor, Violon], acc: &[Acc::Ostinato(Violoncelle)], basse: &[Contrebasse], nappe: Some(Cordes), densite: 0, silences: 0.1, sections: &["AA", "AB"], timbales: &[0., 2.5, 3.0], vol: 1.0 },
        // les violons qui pressent sur les contrebasses
        Style { tempo: (112., 124.), mesure: 4, toniques: &[52., 55.], modes: &[&EOLIEN, &PHRYG], grilles: &G_SOMBRE, chant: &[Violon, Cor], acc: &[Acc::Ostinato(Contrebasse)], basse: &[Violoncelle], nappe: None, densite: 1, silences: 0.1, sections: &["AB"], timbales: &[0., 1.5, 2.0], vol: 1.0 },
        // à trois temps, grave, le chœur
        Style { tempo: (96., 108.), mesure: 3, toniques: &[50., 53.], modes: &[&HARMO], grilles: &G_SOMBRE, chant: &[Cor, Violoncelle], acc: &[Acc::Ostinato(Violoncelle)], basse: &[Contrebasse], nappe: Some(Choeur), densite: 0, silences: 0.1, sections: &["AA"], timbales: &[0., 2.0], vol: 1.0 },
    ];
    static LEGENDE: [Style; 4] = [
        // le cor qui ouvre le récit, les cordes, la harpe
        Style { tempo: (54., 62.), mesure: 4, toniques: &[57., 60.], modes: &[&DORIEN, &MIXO], grilles: &G_MODAL, chant: &[Cor, Violon, Flute], acc: &[Acc::Arpege(Harpe, UP), P], basse: &[Contrebasse], nappe: Some(Cordes), densite: 0, silences: 0.08, sections: &["AB"], timbales: &[0.], vol: 1.0 },
        // ré dorien : la harpe en arpèges, la flûte ou le violon, les cordes
        Style { tempo: (58., 66.), mesure: 4, toniques: &[62.], modes: &[&DORIEN], grilles: &G_MODAL, chant: &[Flute, Violon], acc: &[Acc::Arpege(Harpe, LARGE)], basse: &[Violoncelle, Contrebasse], nappe: Some(Cordes), densite: 1, silences: 0.08, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // le piano qui raconte, le violoncelle qui répond
        Style { tempo: (56., 64.), mesure: 4, toniques: &[57., 62.], modes: &[&DORIEN, &EOLIEN], grilles: &G_MODAL, chant: &[Piano, Violoncelle], acc: &[P, PM], basse: &[Contrebasse], nappe: Some(Cordes), densite: 1, silences: 0.08, sections: &["AB"], timbales: &[], vol: 1.0 },
        // le chœur et le célesta, lents
        Style { tempo: (52., 60.), mesure: 3, toniques: &[60., 62.], modes: &[&DORIEN, &EOLIEN], grilles: &G_MODAL, chant: &[Celesta, Cor, Violon], acc: &[Acc::Arpege(Harpe, BERCE), PB], basse: &[], nappe: Some(Choeur), densite: 0, silences: 0.08, sections: &["AB"], timbales: &[], vol: 1.0 },
    ];
    static OMBRE: [Style; 4] = [
        // le chœur seul sur un bourdon, le violoncelle, des timbales lentes
        Style { tempo: (56., 64.), mesure: 3, toniques: &[45., 47.], modes: &[&PHRYG], grilles: &G_DRONE, chant: &[Violoncelle, Cor], acc: &[Acc::Rien], basse: &[Contrebasse], nappe: Some(Choeur), densite: 0, silences: 0.15, sections: &["AA", "AB"], timbales: &[0.], vol: 1.0 },
        // les violons qui montent, les contrebasses qui grondent
        Style { tempo: (84., 92.), mesure: 4, toniques: &[46., 48.], modes: &[&HARMO, &PHRYG], grilles: &G_SOMBRE, chant: &[Violon, Violon, Cor], acc: &[Acc::Ostinato(Violoncelle)], basse: &[Contrebasse], nappe: Some(Cordes), densite: 1, silences: 0.1, sections: &["AB"], timbales: &[0., 2.0], vol: 1.0 },
        // un cœur de timbales, une contrebasse, le cor grave, le chœur
        Style { tempo: (68., 76.), mesure: 4, toniques: &[45., 47.], modes: &[&PHRYG, &HARMO], grilles: &G_DRONE, chant: &[Cor, Violoncelle], acc: &[Acc::Ostinato(Violoncelle)], basse: &[Contrebasse], nappe: Some(Choeur), densite: 0, silences: 0.15, sections: &["AA"], timbales: &[0., 0.5, 2.0, 2.5], vol: 1.0 },
        Style { tempo: (72., 80.), mesure: 4, toniques: &[45., 48.], modes: &[&HARMO], grilles: &G_SOMBRE, chant: &[Violon, Cor], acc: &[Acc::Ostinato(Contrebasse)], basse: &[Violoncelle], nappe: Some(Bourdon), densite: 0, silences: 0.12, sections: &["AB"], timbales: &[0., 0.5, 2.0, 2.5], vol: 1.0 },
    ];
    static FIN: [Style; 4] = [
        // la valse du retour, piano et violon
        Style { tempo: (84., 96.), mesure: 3, toniques: &[60., 62.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Violon, Piano], acc: &[Acc::Valse(Piano)], basse: &[Contrebasse], nappe: Some(Cordes), densite: 1, silences: 0.06, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // ré majeur, ample : piano, cordes, violon
        Style { tempo: (66., 74.), mesure: 4, toniques: &[62.], modes: &[&IONIEN], grilles: &[[0, 4, 5, 3, 0, 4, 3, 4], [5, 3, 0, 4, 5, 3, 4, 4]], chant: &[Violon, Piano, Flute], acc: &[P, PM], basse: &[Contrebasse, Violoncelle], nappe: Some(Cordes), densite: 1, silences: 0.06, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        Style { tempo: (60., 68.), mesure: 3, toniques: &[62., 65.], modes: &[&IONIEN, &LYDIEN], grilles: &G_PAISIBLE, chant: &[Cor, Violon, Piano], acc: &[Acc::Arpege(Harpe, UP), PU], basse: &[Contrebasse], nappe: Some(Choeur), densite: 0, silences: 0.05, sections: &["AB"], timbales: &[], vol: 1.0 },
        Style { tempo: (62., 70.), mesure: 4, toniques: &[60., 62.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Piano], acc: &[P], basse: &[], nappe: Some(Cordes), densite: 1, silences: 0.06, sections: &["ABA"], timbales: &[], vol: 1.0 },
    ];
    static CELESTE: [Style; 4] = [
        // Aethéria : lydien, célesta et harpe, le chœur au loin
        Style { tempo: (60., 70.), mesure: 4, toniques: &[62., 64., 65.], modes: &[&LYDIEN], grilles: &G_PAISIBLE, chant: &[Celesta, Piano], acc: &[Acc::Arpege(Harpe, LARGE), P], basse: &[Contrebasse], nappe: Some(Choeur), densite: 1, silences: 0.12, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // le violon au-dessus des nuages, les cordes
        Style { tempo: (54., 64.), mesure: 3, toniques: &[60., 62., 64.], modes: &[&LYDIEN, &IONIEN], grilles: &G_PAISIBLE, chant: &[Violon, Flute, Violon], acc: &[Acc::Arpege(Harpe, MONTE), PB], basse: &[Violoncelle, Contrebasse], nappe: Some(Cordes), densite: 1, silences: 0.12, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
        // le piano dans la grande salle, le célesta en écho
        Style { tempo: (64., 74.), mesure: 4, toniques: &[60., 62., 65.], modes: &[&LYDIEN, &MIXO], grilles: &G_PAISIBLE, chant: &[Piano, Celesta, Piano], acc: &[Acc::Accords(Celesta), PM], basse: &[Contrebasse], nappe: Some(Choeur), densite: 1, silences: 0.1, sections: &["AB"], timbales: &[], vol: 1.0 },
        // piano seul, clair, très lent
        Style { tempo: (50., 58.), mesure: 4, toniques: &[60., 64.], modes: &[&LYDIEN], grilles: &G_PAISIBLE, chant: &[Piano], acc: &[P, PB], basse: &[], nappe: None, densite: 0, silences: 0.1, sections: &["AB", "A"], timbales: &[], vol: 1.0 },
    ];
    match m { Mood::Calme => &CALME, Mood::Nuit => &NUIT, Mood::Construction => &CONSTRUCTION, Mood::Suspense => &SUSPENSE, Mood::Danger => &DANGER, Mood::Legende => &LEGENDE, Mood::Ombre => &OMBRE, Mood::Fin => &FIN, Mood::Celeste => &CELESTE }
}
/// Combien de styles a chaque ambiance (pour les essais).
pub fn nombre_de_styles(m: Mood) -> usize { styles(m).len() }

/// Les rythmes d'une mesure, en temps, selon la densité.
fn rythmes(mesure: u8, d: u8) -> &'static [&'static [f32]] {
    match (mesure, d.min(2)) {
        (3, 0) => &[&[3.], &[2., 1.], &[1., 2.]], (3, 1) => &[&[2., 1.], &[1., 1., 1.], &[1.5, 0.5, 1.], &[1., 2.]], (3, _) => &[&[1., 0.5, 0.5, 1.], &[0.5, 0.5, 1., 1.], &[1., 1., 0.5, 0.5], &[1.5, 0.5, 1.]],
        (_, 0) => &[&[4.], &[2., 2.], &[3., 1.], &[2., 1., 1.]], (_, 1) => &[&[2., 1., 1.], &[1., 1., 2.], &[3., 1.], &[1.5, 0.5, 2.], &[1., 1., 1., 1.]],
        _ => &[&[1., 1., 1., 1.], &[1., 0.5, 0.5, 2.], &[0.5, 0.5, 1., 2.], &[1.5, 0.5, 1., 1.], &[1., 1., 0.5, 0.5, 1.]],
    }
}

pub struct Compositeur { rnd: u32, dernier: [usize; 9] }
impl Compositeur {
    pub fn new(graine: u32) -> Self { Compositeur { rnd: graine | 1, dernier: [usize::MAX; 9] } }
    fn u(&mut self) -> f32 { let mut x = self.rnd; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.rnd = x; (x >> 8) as f32 / 16777216.0 }
    fn pick(&mut self, n: usize) -> usize { ((self.u() * n as f32) as usize).min(n.max(1) - 1) }
    fn entre(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.u() }
    /// Un morceau de cette ambiance, qui commence à `t0` : ses notes (dans l'ordre), et l'heure où il finit.
    pub fn morceau(&mut self, m: Mood, t0: f64) -> (Vec<Ev>, f64) {
        let st = styles(m); let mut k = self.pick(st.len()); if st.len() > 1 && k == self.dernier[m as usize] { k = (k + 1 + self.pick(st.len() - 1)) % st.len(); } self.dernier[m as usize] = k; let s = &st[k];
        let tempo = self.entre(s.tempo.0, s.tempo.1); let b = 60.0 / tempo; let mes = s.mesure as f32; let bar = b * mes;
        let tonique = s.toniques[self.pick(s.toniques.len())]; let mode = *s.modes[self.pick(s.modes.len())]; let grille = s.grilles[self.pick(s.grilles.len())];
        let acc = s.acc[self.pick(s.acc.len())]; let plan = s.sections[self.pick(s.sections.len())]; let basse = if s.basse.is_empty() { None } else { Some(s.basse[self.pick(s.basse.len())]) };
        // le chant : un instrument par section (la section B passe souvent à un autre)
        let chant_a = s.chant[self.pick(s.chant.len())]; let chant_b = { let mut c = s.chant[self.pick(s.chant.len())]; if c == chant_a && s.chant.len() > 1 { c = s.chant[(s.chant.iter().position(|x| *x == chant_a).unwrap_or(0) + 1) % s.chant.len()]; } c };
        // une doublure : à la reprise, un autre instrument chante avec lui (le violoncelle à l'octave grave, le violon à l'octave)
        let doublure = if self.u() < 0.4 && !matches!(m, Mood::Suspense) { Some(if self.u() < 0.6 { (Inst::Violoncelle, -12.0) } else { (Inst::Violon, 12.0) }) } else { None };
        // une hauteur en degrés de la gamme → en demi-tons (MIDI)
        let midi = |deg: i32, base: f32| base + 12.0 * deg.div_euclid(7) as f32 + mode[deg.rem_euclid(7) as usize];
        let v = s.vol; let adaptatif = matches!(m, Mood::Danger | Mood::Ombre);
        // la tessiture et le volume de chaque instrument qui chante
        let reg = |c: Inst| match c { Inst::Violoncelle => tonique - 12.0, Inst::Cor => if tonique < 55.0 { tonique + 12.0 } else { tonique }, Inst::Celesta => if tonique < 60.0 { tonique + 12.0 } else { tonique }, Inst::Flute | Inst::Violon => if tonique < 60.0 { tonique + 12.0 } else { tonique }, Inst::Piano => if tonique < 55.0 { tonique + 12.0 } else { tonique }, _ => tonique };
        let vol_de = |c: Inst| v * match c { Inst::Piano => 0.2, Inst::Celesta => 0.13, Inst::Flute => 0.085, Inst::Cor => 0.07, Inst::Violon => 0.075, Inst::Violoncelle => 0.085, Inst::Harpe | Inst::Guitare => 0.18, _ => 0.08 };
        let mut ev: Vec<Ev> = Vec::new();
        let intro = 2usize; let mut mesures: Vec<(usize, char, usize)> = Vec::new(); // (degré de l'accord, section, mesure dans la section)
        for _ in 0..intro { mesures.push((grille[0] as usize, '-', 0)); }
        for c in plan.chars() { for i in 0..8 { mesures.push((grille[i] as usize, c, i)); } }
        mesures.push((0, '.', 0));
        let n_mes = mesures.len(); let fin = t0 + (n_mes as f32 * bar) as f64 + 4.0;
        // l'accompagnement et la nappe
        let mut voix_prec = tonique - 7.0;
        for (i, (d, sec, _)) in mesures.iter().enumerate() {
            let t = t0 + (i as f32 * bar) as f64; let d = *d as i32; let der = *sec == '.';
            let accord: Vec<f32> = { let mut c: Vec<f32> = [d, d + 2, d + 4].iter().map(|x| midi(*x, tonique - 12.0)).collect();
                // la position la plus proche de la précédente (un mouvement doux entre les accords)
                for _ in 0..3 { let m = c.iter().sum::<f32>() / 3.0; if m > voix_prec + 4.0 { let hi = c.iter().cloned().fold(f32::MIN, f32::max); for x in c.iter_mut() { if *x == hi { *x -= 12.0; } } } else if m < voix_prec - 4.0 { let lo = c.iter().cloned().fold(f32::MAX, f32::min); for x in c.iter_mut() { if *x == lo { *x += 12.0; } } } }
                c.sort_by(|a, b| a.partial_cmp(b).unwrap()); voix_prec = c.iter().sum::<f32>() / 3.0; c };
            let fond = midi(d, tonique - 24.0);
            if let Some(n) = s.nappe { if i % 2 == 0 || der { let f = [hz(accord[0]), hz(accord[1]), hz(accord[2])]; let lo = if n == Inst::Bourdon { [hz(fond), hz(fond + 7.0), hz(fond + 12.0)] } else { f };
                ev.push(Ev { couche: 0, t, inst: n, f: lo, n: 3, dur: if der { bar * 1.5 } else { bar * 2.0 * 1.02 }, vol: v * if n == Inst::Choeur { 0.05 } else if n == Inst::Bourdon { 0.045 } else { 0.03 }, pan: 0.0 }); } }
            if let Some(bs) = basse { if *sec != '-' || i > 0 { let f = if bs == Inst::Contrebasse && fond > 45.0 { fond - 12.0 } else { fond }; ev.push(Ev { couche: 0, t, inst: bs, f: [hz(f), 0.0, 0.0], n: 1, dur: if bs == Inst::Guitare { bar * 0.9 } else { bar * 0.98 }, vol: v * match bs { Inst::Guitare => 0.16, Inst::Contrebasse => 0.11, _ => 0.07 }, pan: -0.1 }); } }
            if der { break; }
            let avant_acc = ev.len();
            match acc {
                Acc::Piano(motif) => {
                    // main gauche : la basse dans le grave, son octave au milieu de la mesure ; main droite : l'accord égrené
                    let gauche = if fond > 43.0 { fond - 12.0 } else { fond }; ev.push(Ev { couche: 0, t, inst: Inst::Piano, f: [hz(gauche), 0.0, 0.0], n: 1, dur: bar * 0.95, vol: v * 0.14, pan: -0.2 });
                    ev.push(Ev { couche: 0, t: t + (b * (mes / 2.0).floor()) as f64, inst: Inst::Piano, f: [hz(gauche + 12.0), 0.0, 0.0], n: 1, dur: bar * 0.5, vol: v * 0.08, pan: -0.2 });
                    let tons = [accord[0], accord[1], accord[2], accord[0] + 12.0, accord[1] + 12.0]; let n = (mes * 2.0) as usize;
                    for j in 1..n { let k = motif[j % motif.len()] as usize % tons.len(); ev.push(Ev { couche: 0, t: t + (j as f32 * b * 0.5) as f64, inst: Inst::Piano, f: [hz(tons[k]), 0.0, 0.0], n: 1, dur: b * 1.4, vol: v * 0.06, pan: -0.3 }); } }
                Acc::Arpege(ins, motif) => { let tons = [accord[0], accord[1], accord[2], accord[0] + 12.0, accord[1] + 12.0]; let n = (mes * 2.0) as usize;
                    for j in 0..n { let k = motif[j % motif.len()] as usize % tons.len(); ev.push(Ev { couche: 0, t: t + (j as f32 * b * 0.5) as f64, inst: ins, f: [hz(tons[k]), 0.0, 0.0], n: 1, dur: b * 1.6, vol: v * if ins == Inst::Piano { 0.075 } else { 0.1 } * if j == 0 { 1.2 } else { 1.0 }, pan: -0.35 }); } }
                Acc::Accords(ins) => { for (j, at) in [0.0f32, if mes == 4.0 { 2.0 } else { 99.0 }].iter().enumerate() { if *at >= mes { continue; } for (q, x) in accord.iter().enumerate() {
                    ev.push(Ev { couche: 0, t: t + (at * b + q as f32 * 0.012) as f64, inst: ins, f: [hz(*x), 0.0, 0.0], n: 1, dur: b * 1.8, vol: v * 0.055 * if j == 0 { 1.0 } else { 0.8 }, pan: -0.25 }); } } }
                Acc::Valse(ins) => { ev.push(Ev { couche: 0, t, inst: ins, f: [hz(fond + 12.0), 0.0, 0.0], n: 1, dur: b * 1.4, vol: v * 0.09, pan: -0.15 });
                    for at in 1..s.mesure { for (q, x) in accord.iter().enumerate() { ev.push(Ev { couche: 0, t: t + (at as f32 * b + q as f32 * 0.01) as f64, inst: ins, f: [hz(*x), 0.0, 0.0], n: 1, dur: b * 0.8, vol: v * 0.045, pan: -0.3 }); } } }
                Acc::Ostinato(ins) => { let n = (mes * 2.0) as usize; for j in 0..n { let x = if j % 4 == 3 { fond + 19.0 } else { fond + 12.0 };
                    ev.push(Ev { couche: 0, t: t + (j as f32 * b * 0.5) as f64, inst: ins, f: [hz(x), 0.0, 0.0], n: 1, dur: b * 0.42, vol: v * if ins == Inst::Guitare { 0.12 } else { 0.06 } * if j % 2 == 0 { 1.0 } else { 0.7 }, pan: -0.2 }); } }
                Acc::Rien => {}
            }
            if adaptatif { for e in &mut ev[avant_acc..] { e.couche = 1; } }
            for at in s.timbales { if *at < mes && *sec != '-' { ev.push(Ev { couche: if adaptatif { 2 } else { 0 }, t: t + (at * b) as f64, inst: Inst::Timbale, f: [hz(fond + 12.0).max(55.0), 0.0, 0.0], n: 1, dur: 1.2, vol: v * if *at == 0.0 { 0.32 } else { 0.22 }, pan: 0.05 }); } }
        }
        // la mélodie, section par section
        let mut deg: i32 = 4 + self.pick(3) as i32; let mut dir: i32 = if self.u() < 0.5 { 1 } else { -1 };
        let mut motifs: std::collections::HashMap<char, (usize, usize, Vec<i32>)> = std::collections::HashMap::new();
        let rs = rythmes(s.mesure, s.densite); let rs_long = rythmes(s.mesure, s.densite.saturating_sub(1));
        let derniere_section = plan.chars().count() - 1;
        for (si, sec) in plan.chars().enumerate() {
            // le motif de la section (deux mesures de rythme et un contour), repris s'il revient (A … A)
            let (r1, r2, mut contour) = motifs.get(&sec).cloned().unwrap_or_else(|| (self.pick(rs.len()), self.pick(rs.len()), Vec::new()));
            let haut = if sec == 'B' { 2 } else { 0 }; let nouveau = contour.is_empty();
            let chant = if sec == 'B' { chant_b } else { chant_a }; let (reg_chant, vol_chant) = (reg(chant), vol_de(chant)); let double = if si > 0 && sec != 'B' { doublure.filter(|(d, _)| *d != chant) } else { None };
            let debut_sec = intro + si * 8;
            for i in 0..8 {
                let t = t0 + ((debut_sec + i) as f32 * bar) as f64; let d = grille[i] as i32;
                let cadence = i == 7; let derniere = si == derniere_section && cadence;
                let ry: &[f32] = if cadence { &[mes] } else if i == 6 { rs_long[(r2 + i) % rs_long.len()] } else if i % 2 == 0 { rs[r1] } else if i == 3 { rs_long[r2 % rs_long.len()] } else { rs[r2] };
                let reprise = (i == 4 || i == 5) && !contour.is_empty(); let mut pos = 0.0f32;
                for (j, dur) in ry.iter().enumerate() {
                    let fort = j == 0 || (s.mesure == 4 && (pos - 2.0).abs() < 0.01);
                    let accordant = |x: i32| { let r = (x - d).rem_euclid(7); r == 0 || r == 2 || r == 4 };
                    if cadence { // la cadence : la tonique à la fin du morceau, sinon une note de l'accord (souvent la quinte)
                        let cible = if derniere { 0 } else { d + if self.u() < 0.5 { 4 } else { 0 } }; let base = 7 + haut; deg = (0..15).map(|x| x - 2).filter(|x| (x - cible).rem_euclid(7) == 0 && (x - base).abs() <= 5).min_by_key(|x| (x - deg).abs() + (x - base).abs() / 3).unwrap_or(deg);
                    } else if reprise && j < contour.len() { // le motif repris, transposé sur l'accord présent
                        if j == 0 { let c = deg; deg = (c - 3..=c + 3).filter(|x| accordant(*x)).min_by_key(|x| (x - c).abs()).unwrap_or(c); } else { deg += contour[j]; }
                    } else if fort {
                        let c = deg + dir; deg = (c - 3..=c + 3).filter(|x| accordant(*x) && *x != deg).min_by_key(|x| (x - c).abs() * 2 + if (x - deg).abs() > 4 { 3 } else { 0 }).unwrap_or(c);
                    } else {
                        if self.u() < 0.25 { dir = -dir; } let pas = if self.u() < 0.15 { 2 } else { 1 }; deg += dir * pas;
                    }
                    // rester dans la tessiture : un saut se rattrape, le chant revient vers le milieu
                    let centre = 7 + haut; if !cadence { if deg > centre + 5 { deg -= 2; dir = -1; } if deg < centre - 6 { deg += 2; dir = 1; } }
                    if nouveau && i < 2 { contour.push(deg); }
                    let tais = !fort && !cadence && self.u() < s.silences;
                    if !tais { let crescendo = 0.85 + 0.15 * (i as f32 / 7.0); let long = if cadence { bar * 0.95 } else { dur * b * 0.98 };
                        let tn = t + (pos * b) as f64 + self.entre(0.0, 0.012) as f64; let h = midi(deg, reg_chant);
                        ev.push(Ev { couche: 0, t: tn, inst: chant, f: [hz(h), 0.0, 0.0], n: 1, dur: long, vol: vol_chant * crescendo * if fort { 1.0 } else { 0.85 }, pan: 0.15 });
                        if let Some((di, oct)) = double { ev.push(Ev { couche: u8::from(adaptatif), t: tn + 0.008, inst: di, f: [hz(h + oct), 0.0, 0.0], n: 1, dur: long, vol: vol_de(di) * 0.55 * crescendo, pan: -0.15 }); } }
                    pos += dur;
                }
                if nouveau && i == 1 { // le contour du motif : les écarts d'une note à l'autre
                    let abs = std::mem::take(&mut contour); contour = abs.windows(2).map(|w| w[1] - w[0]).collect(); contour.insert(0, 0); }
            }
            motifs.insert(sec, (r1, r2, contour));
        }
        // au plus fort du combat, les violons doublent le chant à l'octave
        if adaptatif { let hauts: Vec<Ev> = ev.iter().filter(|e| e.pan == 0.15 && e.couche == 0 && e.inst != Inst::Violon).map(|e| Ev { inst: Inst::Violon, f: [e.f[0] * 2.0, 0.0, 0.0], vol: vol_de(Inst::Violon) * 0.5, pan: 0.3, couche: 2, ..*e }).collect(); ev.extend(hauts); }
        // le dernier accord : la tonique, longue, au chant
        ev.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());
        (ev, fin)
    }
}
