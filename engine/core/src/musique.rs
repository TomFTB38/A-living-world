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
pub enum Inst { Harpe, Guitare, Piano, Celesta, Flute, Cordes, Bourdon, Violoncelle, Cor, Choeur, Timbale }
/// Une note à jouer : quand (secondes, horloge du mélangeur), quel instrument, une à trois fréquences (une nappe joue un
/// accord), combien de temps, quel volume, où (−1 à gauche, 1 à droite).
#[derive(Clone, Copy, Debug)]
pub struct Ev { pub t: f64, pub inst: Inst, pub f: [f32; 3], pub n: u8, pub dur: f32, pub vol: f32, pub pan: f32 }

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
            Inst::Violoncelle | Inst::Cor => {
                // une scie adoucie qui enfle ; le cor s'ouvre en montant (son filtre suit l'attaque)
                let vib = 1.0 + 0.005 * ((t - 0.25).max(0.0) * 2.0).min(1.0) * (TAU * 5.3 * t).sin(); let fq = f * vib; self.ph[0] = (self.ph[0] + fq * dt).fract(); self.ph[1] = (self.ph[1] + fq * dt).fract();
                let s = 0.7 * scie(self.ph[0], fq * dt) + 0.5 * (self.ph[1] * TAU).sin();
                let (att, fc) = if e.inst == Inst::Cor { (0.16, f * (1.5 + 2.5 * (t / 0.25).min(1.0))) } else { (0.12, (f * 4.0).min(1300.0)) };
                let y = self.pb[0].run(s, fc, sr); self.pb[1].run(y, fc * 1.5, sr) * tenu(att, 0.25)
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
enum Acc { /** l'accord égrené en croches, selon un motif */ Arpege(Inst, &'static [u8]), /** l'accord plaqué, une ou deux fois par mesure */ Accords(Inst), /** à trois temps : la basse, puis l'accord deux fois */ Valse(Inst), /** une note répétée en croches, la quinte en accent */ Ostinato(Inst), Rien }
/// Un style de morceau : de quoi en composer beaucoup de différents.
struct Style {
    tempo: (f32, f32), mesure: u8, toniques: &'static [f32], modes: &'static [&'static [f32; 7]], grilles: &'static [[u8; 8]],
    chant: &'static [Inst], acc: &'static [Acc], basse: Option<Inst>, nappe: Option<Inst>,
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
    static CALME: [Style; 5] = [
        // la prairie : harpe égrenée, flûte, cordes
        Style { tempo: (70., 82.), mesure: 4, toniques: &[62., 64., 65., 67.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Flute], acc: &[Acc::Arpege(Harpe, UP), Acc::Arpege(Harpe, BERCE)], basse: Some(Violoncelle), nappe: Some(Cordes), densite: 1, silences: 0.12, sections: &["AB", "AA", "ABA"], timbales: &[], vol: 1.0 },
        // une valse des champs, au piano
        Style { tempo: (96., 112.), mesure: 3, toniques: &[60., 62., 65.], modes: &[&IONIEN, &MIXO], grilles: &G_PAISIBLE, chant: &[Piano], acc: &[Acc::Valse(Piano)], basse: None, nappe: None, densite: 1, silences: 0.1, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // le ruisseau : guitare en arpèges, flûte, violoncelle
        Style { tempo: (66., 78.), mesure: 4, toniques: &[62., 64., 67.], modes: &[&MIXO, &IONIEN], grilles: &G_PAISIBLE, chant: &[Flute, Piano], acc: &[Acc::Arpege(Guitare, MONTE), Acc::Arpege(Guitare, UP)], basse: Some(Violoncelle), nappe: None, densite: 1, silences: 0.15, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
        // le matin : piano posé, célesta en écho, cordes
        Style { tempo: (60., 70.), mesure: 4, toniques: &[60., 62., 65.], modes: &[&LYDIEN, &IONIEN], grilles: &G_PAISIBLE, chant: &[Celesta, Piano], acc: &[Acc::Accords(Piano)], basse: None, nappe: Some(Cordes), densite: 0, silences: 0.08, sections: &["AB", "A"], timbales: &[], vol: 1.0 },
        // une chanson de chemin : dorien, guitare et flûte
        Style { tempo: (80., 92.), mesure: 4, toniques: &[62., 64.], modes: &[&DORIEN], grilles: &G_MODAL, chant: &[Flute], acc: &[Acc::Arpege(Guitare, BERCE)], basse: Some(Guitare), nappe: None, densite: 2, silences: 0.18, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
    ];
    static NUIT: [Style; 4] = [
        // piano seul, lent, mineur
        Style { tempo: (54., 64.), mesure: 4, toniques: &[57., 60., 62.], modes: &[&EOLIEN], grilles: &G_SOMBRE, chant: &[Piano], acc: &[Acc::Arpege(Piano, LARGE)], basse: None, nappe: None, densite: 0, silences: 0.15, sections: &["A", "AB"], timbales: &[], vol: 1.0 },
        // harpe et violoncelle sous les étoiles
        Style { tempo: (52., 60.), mesure: 4, toniques: &[57., 59., 62.], modes: &[&DORIEN, &EOLIEN], grilles: &G_SOMBRE, chant: &[Violoncelle, Flute], acc: &[Acc::Arpege(Harpe, MONTE)], basse: None, nappe: Some(Cordes), densite: 0, silences: 0.1, sections: &["A", "AB"], timbales: &[], vol: 0.9 },
        // une berceuse au célesta, à trois temps
        Style { tempo: (72., 84.), mesure: 3, toniques: &[64., 65., 67.], modes: &[&EOLIEN, &DORIEN], grilles: &G_SOMBRE, chant: &[Celesta], acc: &[Acc::Valse(Harpe)], basse: None, nappe: Some(Cordes), densite: 1, silences: 0.12, sections: &["AA", "AB"], timbales: &[], vol: 0.9 },
        // la flûte grave sur une nappe
        Style { tempo: (50., 58.), mesure: 4, toniques: &[55., 57.], modes: &[&EOLIEN, &PHRYG], grilles: &G_SOMBRE, chant: &[Flute], acc: &[Acc::Rien], basse: Some(Violoncelle), nappe: Some(Cordes), densite: 0, silences: 0.2, sections: &["A", "AB"], timbales: &[], vol: 1.0 },
    ];
    static CONSTRUCTION: [Style; 3] = [
        // guitare enjouée, piano qui chante
        Style { tempo: (92., 104.), mesure: 4, toniques: &[64., 67.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Piano], acc: &[Acc::Arpege(Guitare, UP)], basse: Some(Violoncelle), nappe: None, densite: 2, silences: 0.1, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // une ritournelle mixolydienne : harpe et flûte
        Style { tempo: (96., 108.), mesure: 4, toniques: &[62., 67.], modes: &[&MIXO], grilles: &G_MODAL, chant: &[Flute], acc: &[Acc::Arpege(Harpe, MONTE)], basse: Some(Guitare), nappe: None, densite: 2, silences: 0.12, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
        // une valse d'atelier
        Style { tempo: (108., 120.), mesure: 3, toniques: &[60., 65.], modes: &[&IONIEN], grilles: &G_PAISIBLE, chant: &[Piano, Flute], acc: &[Acc::Valse(Guitare)], basse: None, nappe: None, densite: 1, silences: 0.1, sections: &["AB"], timbales: &[], vol: 1.0 },
    ];
    static SUSPENSE: [Style; 3] = [
        // une nappe sourde, quelques notes de célesta qui tombent de loin
        Style { tempo: (44., 52.), mesure: 4, toniques: &[50., 52.], modes: &[&PHRYG, &EOLIEN], grilles: &G_DRONE, chant: &[Celesta], acc: &[Acc::Rien], basse: None, nappe: Some(Bourdon), densite: 0, silences: 0.45, sections: &["A", "AA"], timbales: &[], vol: 0.9 },
        // la harpe qui hésite, le violoncelle
        Style { tempo: (48., 56.), mesure: 4, toniques: &[50., 53.], modes: &[&HARMO, &EOLIEN], grilles: &G_DRONE, chant: &[Harpe], acc: &[Acc::Rien], basse: Some(Violoncelle), nappe: Some(Bourdon), densite: 0, silences: 0.4, sections: &["A"], timbales: &[], vol: 0.9 },
        // la flûte dans la grotte, qui résonne
        Style { tempo: (46., 54.), mesure: 3, toniques: &[52., 55.], modes: &[&DORIEN, &PHRYG], grilles: &G_DRONE, chant: &[Flute], acc: &[Acc::Rien], basse: None, nappe: Some(Bourdon), densite: 0, silences: 0.35, sections: &["A", "AA"], timbales: &[], vol: 0.9 },
    ];
    static DANGER: [Style; 3] = [
        // cordes en ostinato, timbales, le cor qui appelle
        Style { tempo: (104., 116.), mesure: 4, toniques: &[50., 52.], modes: &[&HARMO], grilles: &G_SOMBRE, chant: &[Cor], acc: &[Acc::Ostinato(Violoncelle)], basse: None, nappe: Some(Cordes), densite: 0, silences: 0.1, sections: &["AA", "AB"], timbales: &[0., 2.5, 3.0], vol: 1.0 },
        // la guitare qui presse, les timbales
        Style { tempo: (112., 124.), mesure: 4, toniques: &[52., 55.], modes: &[&EOLIEN, &PHRYG], grilles: &G_SOMBRE, chant: &[Cor, Violoncelle], acc: &[Acc::Ostinato(Guitare)], basse: Some(Violoncelle), nappe: None, densite: 1, silences: 0.1, sections: &["AB"], timbales: &[0., 1.5, 2.0], vol: 1.0 },
        // à trois temps, grave, le chœur
        Style { tempo: (96., 108.), mesure: 3, toniques: &[50., 53.], modes: &[&HARMO], grilles: &G_SOMBRE, chant: &[Cor], acc: &[Acc::Ostinato(Violoncelle)], basse: None, nappe: Some(Choeur), densite: 0, silences: 0.1, sections: &["AA"], timbales: &[0., 2.0], vol: 1.0 },
    ];
    static LEGENDE: [Style; 2] = [
        // ré dorien : la harpe en arpèges, la flûte, les cordes
        Style { tempo: (58., 66.), mesure: 4, toniques: &[62.], modes: &[&DORIEN], grilles: &G_MODAL, chant: &[Flute], acc: &[Acc::Arpege(Harpe, LARGE)], basse: Some(Violoncelle), nappe: Some(Cordes), densite: 1, silences: 0.08, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // le chœur et le célesta, lents
        Style { tempo: (52., 60.), mesure: 3, toniques: &[60., 62.], modes: &[&DORIEN, &EOLIEN], grilles: &G_MODAL, chant: &[Celesta, Cor], acc: &[Acc::Arpege(Harpe, BERCE)], basse: None, nappe: Some(Choeur), densite: 0, silences: 0.08, sections: &["AB"], timbales: &[], vol: 1.0 },
    ];
    static OMBRE: [Style; 2] = [
        // un cœur de timbales, un bourdon, le cor grave, le chœur
        Style { tempo: (68., 76.), mesure: 4, toniques: &[45., 47.], modes: &[&PHRYG, &HARMO], grilles: &G_DRONE, chant: &[Cor], acc: &[Acc::Ostinato(Violoncelle)], basse: None, nappe: Some(Choeur), densite: 0, silences: 0.15, sections: &["AA"], timbales: &[0., 0.5, 2.0, 2.5], vol: 1.0 },
        Style { tempo: (72., 80.), mesure: 4, toniques: &[45., 48.], modes: &[&HARMO], grilles: &G_SOMBRE, chant: &[Violoncelle, Cor], acc: &[Acc::Ostinato(Violoncelle)], basse: None, nappe: Some(Bourdon), densite: 0, silences: 0.12, sections: &["AB"], timbales: &[0., 0.5, 2.0, 2.5], vol: 1.0 },
    ];
    static FIN: [Style; 2] = [
        // ré majeur, ample : piano, cordes, flûte
        Style { tempo: (66., 74.), mesure: 4, toniques: &[62.], modes: &[&IONIEN], grilles: &[[0, 4, 5, 3, 0, 4, 3, 4], [5, 3, 0, 4, 5, 3, 4, 4]], chant: &[Flute, Piano], acc: &[Acc::Arpege(Piano, LARGE)], basse: Some(Violoncelle), nappe: Some(Cordes), densite: 1, silences: 0.06, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        Style { tempo: (60., 68.), mesure: 3, toniques: &[62., 65.], modes: &[&IONIEN, &LYDIEN], grilles: &G_PAISIBLE, chant: &[Cor, Flute], acc: &[Acc::Arpege(Harpe, UP)], basse: None, nappe: Some(Choeur), densite: 0, silences: 0.05, sections: &["AB"], timbales: &[], vol: 1.0 },
    ];
    static CELESTE: [Style; 3] = [
        // Aethéria : lydien, célesta et harpe, le chœur au loin
        Style { tempo: (60., 70.), mesure: 4, toniques: &[64., 65., 67.], modes: &[&LYDIEN], grilles: &G_PAISIBLE, chant: &[Celesta], acc: &[Acc::Arpege(Harpe, LARGE)], basse: None, nappe: Some(Choeur), densite: 1, silences: 0.12, sections: &["AB", "ABA"], timbales: &[], vol: 1.0 },
        // la flûte au-dessus des nuages, les cordes
        Style { tempo: (54., 64.), mesure: 3, toniques: &[62., 64.], modes: &[&LYDIEN, &IONIEN], grilles: &G_PAISIBLE, chant: &[Flute], acc: &[Acc::Arpege(Harpe, MONTE)], basse: Some(Violoncelle), nappe: Some(Cordes), densite: 1, silences: 0.12, sections: &["AA", "AB"], timbales: &[], vol: 1.0 },
        // le piano dans la grande salle, le célesta en écho
        Style { tempo: (66., 76.), mesure: 4, toniques: &[60., 65.], modes: &[&LYDIEN, &MIXO], grilles: &G_PAISIBLE, chant: &[Piano, Celesta], acc: &[Acc::Accords(Celesta)], basse: Some(Violoncelle), nappe: Some(Choeur), densite: 1, silences: 0.1, sections: &["AB"], timbales: &[], vol: 1.0 },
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
        let chant = s.chant[self.pick(s.chant.len())]; let acc = s.acc[self.pick(s.acc.len())]; let plan = s.sections[self.pick(s.sections.len())];
        // une hauteur en degrés de la gamme → en demi-tons (MIDI)
        let midi = |deg: i32, base: f32| base + 12.0 * deg.div_euclid(7) as f32 + mode[deg.rem_euclid(7) as usize];
        let reg_chant = match chant { Inst::Violoncelle => tonique - 12.0, Inst::Cor => if tonique < 55.0 { tonique + 12.0 } else { tonique }, Inst::Celesta => if tonique < 60.0 { tonique + 12.0 } else { tonique }, Inst::Flute => if tonique < 62.0 { tonique + 12.0 } else { tonique }, _ => tonique };
        let mut ev: Vec<Ev> = Vec::new(); let v = s.vol;
        let vol_chant = v * match chant { Inst::Piano => 0.2, Inst::Celesta => 0.13, Inst::Flute => 0.085, Inst::Cor => 0.07, Inst::Violoncelle => 0.08, Inst::Harpe | Inst::Guitare => 0.18, _ => 0.08 };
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
                ev.push(Ev { t, inst: n, f: lo, n: 3, dur: if der { bar * 1.5 } else { bar * 2.0 * 1.02 }, vol: v * if n == Inst::Choeur { 0.05 } else if n == Inst::Bourdon { 0.045 } else { 0.03 }, pan: 0.0 }); } }
            if let Some(bs) = s.basse { if *sec != '-' || i > 0 { ev.push(Ev { t, inst: bs, f: [hz(fond), 0.0, 0.0], n: 1, dur: if bs == Inst::Guitare { bar * 0.9 } else { bar * 0.98 }, vol: v * if bs == Inst::Guitare { 0.16 } else { 0.07 }, pan: -0.1 }); } }
            if der { break; }
            match acc {
                Acc::Arpege(ins, motif) => { let tons = [accord[0], accord[1], accord[2], accord[0] + 12.0, accord[1] + 12.0]; let n = (mes * 2.0) as usize;
                    for j in 0..n { let k = motif[j % motif.len()] as usize % tons.len(); ev.push(Ev { t: t + (j as f32 * b * 0.5) as f64, inst: ins, f: [hz(tons[k]), 0.0, 0.0], n: 1, dur: b * 1.6, vol: v * if ins == Inst::Piano { 0.075 } else { 0.1 } * if j == 0 { 1.2 } else { 1.0 }, pan: -0.35 }); } }
                Acc::Accords(ins) => { for (j, at) in [0.0f32, if mes == 4.0 { 2.0 } else { 99.0 }].iter().enumerate() { if *at >= mes { continue; } for (q, x) in accord.iter().enumerate() {
                    ev.push(Ev { t: t + (at * b + q as f32 * 0.012) as f64, inst: ins, f: [hz(*x), 0.0, 0.0], n: 1, dur: b * 1.8, vol: v * 0.055 * if j == 0 { 1.0 } else { 0.8 }, pan: -0.25 }); } } }
                Acc::Valse(ins) => { ev.push(Ev { t, inst: ins, f: [hz(fond + 12.0), 0.0, 0.0], n: 1, dur: b * 1.4, vol: v * 0.09, pan: -0.15 });
                    for at in 1..s.mesure { for (q, x) in accord.iter().enumerate() { ev.push(Ev { t: t + (at as f32 * b + q as f32 * 0.01) as f64, inst: ins, f: [hz(*x), 0.0, 0.0], n: 1, dur: b * 0.8, vol: v * 0.045, pan: -0.3 }); } } }
                Acc::Ostinato(ins) => { let n = (mes * 2.0) as usize; for j in 0..n { let x = if j % 4 == 3 { fond + 19.0 } else { fond + 12.0 };
                    ev.push(Ev { t: t + (j as f32 * b * 0.5) as f64, inst: ins, f: [hz(x), 0.0, 0.0], n: 1, dur: b * 0.42, vol: v * if ins == Inst::Guitare { 0.12 } else { 0.06 } * if j % 2 == 0 { 1.0 } else { 0.7 }, pan: -0.2 }); } }
                Acc::Rien => {}
            }
            for at in s.timbales { if *at < mes && *sec != '-' { ev.push(Ev { t: t + (at * b) as f64, inst: Inst::Timbale, f: [hz(fond + 12.0).max(55.0), 0.0, 0.0], n: 1, dur: 1.2, vol: v * if *at == 0.0 { 0.32 } else { 0.22 }, pan: 0.05 }); } }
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
                        ev.push(Ev { t: t + (pos * b) as f64 + self.entre(0.0, 0.012) as f64, inst: chant, f: [hz(midi(deg, reg_chant)), 0.0, 0.0], n: 1, dur: long, vol: vol_chant * crescendo * if fort { 1.0 } else { 0.85 }, pan: 0.15 }); }
                    pos += dur;
                }
                if nouveau && i == 1 { // le contour du motif : les écarts d'une note à l'autre
                    let abs = std::mem::take(&mut contour); contour = abs.windows(2).map(|w| w[1] - w[0]).collect(); contour.insert(0, 0); }
            }
            motifs.insert(sec, (r1, r2, contour));
        }
        // le dernier accord : la tonique, longue, au chant
        ev.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());
        (ev, fin)
    }
}
