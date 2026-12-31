//! Écoute de la musique de combat adaptative : un même morceau joué à trois intensités (tension, combat, au plus fort),
//! écrit en WAV. `cargo run --release --example ecoute_combat -- sortie.wav`
use alw_core::audio::{poids_couche, Mood};
use alw_core::musique::{Compositeur, Synth};
fn main() {
    let out = std::env::args().nth(1).unwrap_or("/tmp/combat_adaptatif.wav".into()); let sr = 44100.0f32; let duree = 24.0f64;
    let mut c = Compositeur::new(7); let (ev, _) = c.morceau(Mood::Danger, 0.0); let mut pcm: Vec<i16> = Vec::new();
    for i in [0.2f32, 0.5, 1.0] {
        let mut v: Vec<Synth> = Vec::new(); let mut k = 0; let n = (duree * sr as f64) as usize; let mut buf = vec![[0f32; 2]; n + (sr as usize) * 2];
        for (s, o) in buf.iter_mut().enumerate() {
            let t = s as f64 / sr as f64;
            while k < ev.len() && ev[k].t <= t { let mut e = ev[k]; k += 1; if t > duree { continue; } let w = poids_couche(e.couche, i); if w < 0.05 { continue; } e.vol *= w; v.push(Synth::new(e, sr, 0, 1, k as u32 * 2654435761)); }
            let mut a = [0f32; 2]; v.retain_mut(|x| match x.sample(sr) { Some(y) => { a[0] += y[0]; a[1] += y[1]; true } None => false }); *o = a;
        }
        for (s, o) in buf.iter().enumerate() { let f = if s < n { 1.0 } else { 1.0 - (s - n) as f32 / (sr * 2.0) }; for ch in 0..2 { pcm.push(((o[ch] * 0.9 * f).tanh() * 32000.0) as i16); } }
    }
    let mut w = Vec::new(); let len = (pcm.len() * 2) as u32;
    w.extend(b"RIFF"); w.extend((36 + len).to_le_bytes()); w.extend(b"WAVEfmt "); w.extend(16u32.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(2u16.to_le_bytes()); w.extend(44100u32.to_le_bytes()); w.extend((44100u32 * 4).to_le_bytes()); w.extend(4u16.to_le_bytes()); w.extend(16u16.to_le_bytes()); w.extend(b"data"); w.extend(len.to_le_bytes());
    for x in pcm { w.extend(x.to_le_bytes()); } std::fs::write(&out, w).unwrap(); println!("{out}");
}
