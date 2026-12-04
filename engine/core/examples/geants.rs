//! Les géants forgerons de la Forge des Titans : leurs places (outil de contrôle).
fn main() { let f = alw_core::aetheria::forge(); println!("{} géants : {:?}", f.geants.len(), f.geants); let n = alw_core::aeth_pnj::population().iter().filter(|w| w.kind as usize == alw_core::aeth_pnj::GEANT).count(); println!("dans la population : {n}"); }
