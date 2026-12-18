//! Des extraits de la musique, rendus hors du jeu par le vrai mélangeur : musique_extraits <ambiance> <secondes> <sortie.wav> [graine]
//! (l'ambiance imposée, comme le menu de débogage : le morceau commence tout de suite).
use alw_core::audio::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let secs: f32 = a[2].parse().unwrap(); let sr = 48000.0;
    let m = match a[1].as_str() { "calme" => Mood::Calme, "nuit" => Mood::Nuit, "construction" => Mood::Construction, "suspense" => Mood::Suspense, "danger" => Mood::Danger, "legende" => Mood::Legende, "ombre" => Mood::Ombre, "fin" => Mood::Fin, _ => Mood::Celeste };
    let bank = Bank::parse(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../game/assets/bank.bin")).unwrap()).unwrap();
    let (mut mx, tx) = Mixer::new(sr, bank); let s = SoundScape::new(Some(tx)); s.volumes(0.7, 0.7, 0.5); s.force(Some(m)); s.mood(m);
    let mut o = vec![0f32; (secs * sr) as usize * 2]; mx.render(&mut o);
    let mut w = Vec::new(); let n = o.len() as u32;
    w.extend_from_slice(b"RIFF"); w.extend_from_slice(&(36 + n * 2).to_le_bytes()); w.extend_from_slice(b"WAVEfmt "); w.extend_from_slice(&16u32.to_le_bytes()); w.extend_from_slice(&1u16.to_le_bytes()); w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&48000u32.to_le_bytes()); w.extend_from_slice(&(48000u32 * 4).to_le_bytes()); w.extend_from_slice(&4u16.to_le_bytes()); w.extend_from_slice(&16u16.to_le_bytes()); w.extend_from_slice(b"data"); w.extend_from_slice(&(n * 2).to_le_bytes());
    let (mut pk, mut rms) = (0f32, 0f64); for x in &o { pk = pk.max(x.abs()); rms += (*x as f64).powi(2); w.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); }
    std::fs::write(&a[3], w).unwrap(); println!("{:?} : crête {pk:.3}, efficace {:.4}", m, (rms / o.len() as f64).sqrt());
}
