//! Le Laboratoire des Origines : ses salles, ses blocs, la place qu'il prend sous l'île (outil de contrôle).
fn main() {
    let b = alw_core::origines::plan(); let c = alw_core::aetheria::DIMS[0].center;
    println!("origine {:?} (local {:?}) ; {} blocs", b.o, [b.o[0] - c[0], b.o[1], b.o[2] - c[1]], b.cells.len());
    for (k, r) in b.layout.rooms.iter().enumerate() { let (lo, hi) = alw_core::origines::room_box(k).unwrap();
        // le relief au-dessus de la salle : le plus bas
        let mut low = 999; for x in lo[0]..=hi[0] { for z in lo[2]..=hi[2] { let g = alw_core::aetheria::land_height(0, (x - c[0]) as f64 + 0.5, (z - c[1]) as f64 + 0.5).unwrap_or(-99); low = low.min(g); } }
        println!("salle {k} {:<14} plafond {} ; relief le plus bas au-dessus {low}", r.kind.name(), hi[1] + 1); }
    let mut names = std::collections::BTreeMap::new(); for (_, id) in &b.cells { *names.entry(alw_core::blocks::BLOCKS[*id as usize].name.split('@').next().unwrap()).or_insert(0) += 1; }
    println!("{names:?}"); println!("escalier : {:?} ; mécanismes : {} fils, {} gardiens", alw_core::origines::porch(), b.mech.wires.len(), b.mech.guards.len());
}
