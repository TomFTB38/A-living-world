//! Construction : formes orientées, collisions fidèles à la géométrie, marches sans saut, portes, échelles, dalles.
use alw_core::{blocks::*, player::*, session::*, shapes::{self, Kind}, stream::*, survival::recipes};
const DT: f64 = 1.0 / 60.0;
fn none() -> Input { Input::default() }
fn ready(s: &mut Session) { for _ in 0..4000 { let p = s.player.p; s.world.update(p[0], p[2]); if s.world.waiting() == 0 && s.world.loaded() > 0 { return; } std::thread::sleep(std::time::Duration::from_millis(3)); } panic!("trop long"); }
fn idle(s: &mut Session, sec: f64) { for _ in 0..(sec / DT) as usize { s.tick(DT, none(), Actions::default()); } }
fn look_at(s: &mut Session, q: [f64; 3]) { let e = s.player.eye(); let d = [q[0] - e[0], q[1] - e[1], q[2] - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); s.tick(0.0, none(), Actions::default()); }
fn walk(s: &mut Session, sec: f64, i: Input) { for _ in 0..(sec / DT) as usize { s.tick(DT, i, Actions::default()); } }
/// Un chantier : une dalle de pierre plate de 9 × 13, dégagée sur six blocs de haut ; le joueur au milieu, regard vers +z.
fn site() -> (Session, [i32; 3]) {
    let mut s = Session::new(20261104, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 120.0, 0.5]); ready(&mut s); s.third = false;
    let g = alw_core::gen::WorldGen::new(20261104); let y = g.column(0.5, 0.5).h.floor() as i32 + 3; let mut e = Vec::new();
    for x in -4..=4 { for z in -6..=6 { e.push((x, y - 1, z, B::STONE)); for h in 0..7 { e.push((x, y + h, z, 0)); } } } s.world.edit_many(&e);
    s.player.p = [0.5, y as f64, -3.5]; s.player.yaw = 0.0; s.player.pitch = 0.0; idle(&mut s, 0.5); assert!(s.player.ground); (s, [0, y, 0])
}

#[test]
fn formes_et_orientations() {
    for b in BLOCKS.iter() { let Some(i) = shapes::info(b.id) else { continue };
        assert_eq!(shapes::variant(i.base, i.facing, i.top, i.open, i.upper), b.id, "{} se retrouve depuis sa base", b.name);
        for bb in shapes::geometry(i) { for k in 0..3 { assert!(bb[k] >= 0.0 && bb[k + 3] <= 1.0 && bb[k] < bb[k + 3], "{} : boîte {bb:?}", b.name); } }
        let base = &BLOCKS[i.base as usize]; assert!(item(base.drop.unwrap_or(base.name)).is_some(), "{} : l'objet de base existe", b.name); }
    // un quart de tour : la marche haute passe de +z à +x
    let up = |id: u16| shapes::geometry(shapes::info(id).unwrap())[1]; let st = by_name("planks_stairs").unwrap();
    assert_eq!(up(st), [0.0, 0.5, 0.5, 1.0, 1.0, 1.0]); assert_eq!(up(shapes::variant(st, 1, false, false, false)), [0.5, 0.5, 0.0, 1.0, 1.0, 1.0]); assert_eq!(up(shapes::variant(st, 2, false, false, false)), [0.0, 0.5, 0.0, 1.0, 1.0, 0.5]);
    assert_eq!(shapes::facing_of(0.1, 0.9), 0); assert_eq!(shapes::facing_of(0.9, 0.1), 1); assert_eq!(shapes::facing_of(-0.1, -0.9), 2); assert_eq!(shapes::facing_of(-0.9, 0.2), 3);
    assert!(recipes().iter().any(|r| r.out == "door") && recipes().iter().any(|r| r.out == "planks_stairs") && recipes().iter().any(|r| r.out == "window"));
}

#[test]
fn escalier_sans_sauter_et_dalle() {
    let (mut s, [_, y, _]) = site();
    // un escalier de bois qui monte vers +z, puis un palier d'un bloc : on avance sans jamais sauter
    s.world.edit_many(&[(0, y, -1, by_name("planks_stairs").unwrap()), (0, y, 0, B::PLANKS), (0, y, 1, B::PLANKS), (-1, y, -1, B::STONE), (1, y, -1, B::STONE), (-1, y, 0, B::STONE), (1, y, 0, B::STONE)]);
    let mut k = 0; while s.player.p[2] < 0.3 && k < 240 { s.tick(DT, Input { z: 1.0, ..none() }, Actions::default()); k += 1; } assert!(s.player.p[2] > 0.0, "on a franchi l'escalier : z = {:.2}", s.player.p[2]); assert!((s.player.p[1] - (y + 1) as f64).abs() < 0.01, "sur le palier : y = {:.3}", s.player.p[1]);
    // une dalle basse se monte aussi sans sauter, et on se tient à sa surface, à mi-hauteur
    let (mut s, [_, y, _]) = site(); s.world.edit(0, y, -2, by_name("planks_slab").unwrap()); walk(&mut s, 0.5, Input { z: 1.0, ..none() }); idle(&mut s, 0.3);
    assert!((s.player.p[1] - (y as f64 + 0.5)).abs() < 0.01 && s.player.p[2] > -2.6, "posé sur la dalle : y = {:.3}, z = {:.2}", s.player.p[1], s.player.p[2]);
    // tomber sur une dalle : on s'arrête sur sa surface, pas au bloc entier
    let (mut s, [_, y, _]) = site(); s.world.edit(0, y, -4, by_name("stone_bricks_slab").unwrap()); s.player.p = [0.5, y as f64 + 3.0, -3.5]; idle(&mut s, 1.5); assert!((s.player.p[1] - (y as f64 + 0.5)).abs() < 0.01, "chute sur la dalle : {:.3}", s.player.p[1]);
    // une dalle haute laisse passer en dessous ? non : 1,8 m ne tient pas sous 0,5 m… mais on bute dessus en avançant, sans monter
    let (mut s, [_, y, _]) = site(); s.world.edit_many(&[(0, y + 1, -2, by_name("planks_slab_top").unwrap())]); walk(&mut s, 1.0, Input { z: 1.0, ..none() }); assert!(s.player.p[2] < -2.2 && (s.player.p[1] - y as f64).abs() < 0.01, "la dalle haute arrête la tête");
}

#[test]
fn porte_echelle_et_mur_fin() {
    let (mut s, [_, y, _]) = site();
    // porte posée en regardant vers +z, dans une rangée de murs : fermée elle arrête, ouverte on passe
    let mut wall = Vec::new(); for x in -4..=4 { if x != 0 { for h in 0..3 { wall.push((x, y + h, 0, B::STONE)); } } } s.world.edit_many(&wall);
    s.inv[0] = Some(Stack::new("door", Some(1))); s.sel = 0; s.player.p = [0.5, y as f64, -2.5]; idle(&mut s, 0.2);
    look_at(&mut s, [0.5, y as f64, 0.5]); assert_eq!(s.target.map(|t| (t.x, t.y, t.z)), Some((0, y - 1, 0)), "on vise le sol au pied du mur"); s.tick(DT, none(), Actions { mine: false, place: true, ..Default::default() }); idle(&mut s, 0.4);
    let lo = s.world.get(0, y, 0).unwrap(); let hi = s.world.get(0, y + 1, 0).unwrap();
    let (li, ui) = (shapes::info(lo).unwrap_or_else(|| panic!("bas de porte : {}", BLOCKS[lo as usize].name)), shapes::info(hi).expect("haut de porte")); assert!(li.kind == Kind::Door && !li.upper && ui.upper && li.facing == 0 && !li.open);
    s.player.yaw = 0.0; s.player.pitch = 0.0; walk(&mut s, 1.5, Input { z: 1.0, ..none() }); assert!(s.player.p[2] < 0.0, "porte fermée : on bute, z = {:.2}", s.player.p[2]);
    look_at(&mut s, [0.5, y as f64 + 1.0, 0.1]); assert!(s.target.is_some_and(|t| t.x == 0 && t.z == 0), "on vise la porte : {:?}", s.target.map(|t| (t.x, t.y, t.z))); idle(&mut s, 0.5); s.tick(DT, none(), Actions { mine: false, place: true, ..Default::default() });
    assert!(shapes::info(s.world.get(0, y, 0).unwrap()).unwrap().open && shapes::info(s.world.get(0, y + 1, 0).unwrap()).unwrap().open, "les deux moitiés s'ouvrent");
    s.player.yaw = 0.0; s.player.pitch = 0.0; walk(&mut s, 1.5, Input { z: 1.0, ..none() }); assert!(s.player.p[2] > 1.0, "porte ouverte : on passe, z = {:.2}", s.player.p[2]);
    // casser le haut : toute la porte part, une seule porte revient
    s.inv = [None; INV_SIZE]; s.player.p = [0.5, y as f64, -2.5]; s.inv[0] = Some(Stack::new("axe", None)); s.sel = 0; idle(&mut s, 0.3);
    look_at(&mut s, [0.09, y as f64 + 1.5, 0.5]); /* la porte ouverte : on vise son battant, contre le côté */ let mut k = 0; while s.world.get(0, y + 1, 0).is_some_and(|b| b != 0) && k < 2000 { s.stamina = 100.0; s.tick(DT, none(), Actions { mine: true, place: false, ..Default::default() }); k += 1; }
    assert_eq!((s.world.get(0, y, 0), s.world.get(0, y + 1, 0)), (Some(0), Some(0)), "la porte part en entier"); assert_eq!(s.count("door"), 1, "une porte rendue");
    // échelle contre un mur : avancer fait grimper, sans sauter
    let (mut s, [_, y, _]) = site(); let mut e = Vec::new(); for h in 0..5 { e.push((0, y + h, -1, B::STONE)); e.push((0, y + h, -2, by_name("ladder").unwrap())); } s.world.edit_many(&e);
    s.player.p = [0.5, y as f64, -2.5]; walk(&mut s, 1.2, Input { z: 1.0, ..none() }); assert!(s.player.p[1] > y as f64 + 2.5, "on grimpe : y = {:.2}", s.player.p[1] - y as f64);
    let top = s.player.p[1]; walk(&mut s, 1.0, Input { crouch: true, ..none() }); assert!(s.player.p[1] < top - 1.0, "accroupi, on redescend");
    // en haut de l'échelle, on passe le rebord et on se retrouve sur le mur (on ne reste pas coincé juste dessous)
    let mut e = Vec::new(); for h in 0..5 { for z in 0..4 { e.push((0, y + h, z, B::STONE)); } } s.world.edit_many(&e);
    s.player.p = [0.5, y as f64, -2.5]; walk(&mut s, 2.5, Input { z: 1.0, ..none() }); assert!(s.player.p[1] >= y as f64 + 4.99 && s.player.p[2] > -1.0, "sur le mur : y = {:.2}, z = {:.2}", s.player.p[1] - y as f64, s.player.p[2]);
    // une échelle qui s'arrête un bloc sous le haut du mur (comme sur les murailles) : on se hisse quand même dessus
    let (mut s, [_, y, _]) = site(); let mut e = Vec::new(); for h in 0..5 { for z in -1..4 { e.push((0, y + h, z, B::STONE)); } } for h in 0..4 { e.push((0, y + h, -2, by_name("ladder").unwrap())); } s.world.edit_many(&e);
    s.player.p = [0.5, y as f64, -2.5]; walk(&mut s, 3.0, Input { z: 1.0, ..none() }); assert!(s.player.p[1] >= y as f64 + 4.99 && s.player.p[2] > -1.0, "hissé sur le mur : y = {:.2}, z = {:.2}", s.player.p[1] - y as f64, s.player.p[2]);
    // mur fin et pilier : on s'en approche plus près qu'un bloc plein
    let (mut s, [_, y, _]) = site(); s.world.edit_many(&[(0, y, -1, by_name("stone_wall").unwrap()), (0, y + 1, -1, by_name("stone_wall").unwrap())]); walk(&mut s, 1.0, Input { z: 1.0, ..none() });
    assert!(s.player.p[2] > -1.0 + 0.0 && s.player.p[2] < -0.6, "arrêté par le mur fin, plus près qu'un bloc : z = {:.3}", s.player.p[2]);
}

#[test]
fn pose_rotation_dalles_et_sauvegarde() {
    let (mut s, [_, y, _]) = site(); s.player.p = [0.5, y as f64, -2.5];
    let aim_floor = |s: &mut Session, z: f64| { let e = s.player.eye(); s.player.pitch = -((e[1] - y as f64 - 0.01) / (z - e[2])).atan(); s.tick(0.0, none(), Actions::default()); };
    let put = |s: &mut Session| { s.tick(DT, none(), Actions { mine: false, place: true, ..Default::default() }); idle(s, 0.3); };
    // escalier : dans le sens du regard, puis R tourne d'un quart de tour
    s.inv[0] = Some(Stack::new("planks_stairs", Some(8))); s.sel = 0; aim_floor(&mut s, 0.5); assert_eq!(s.ghost_boxes().len(), 2, "l'aperçu montre les deux marches"); put(&mut s);
    assert_eq!(shapes::info(s.world.get(0, y, 0).unwrap()).unwrap().facing, 0);
    assert_eq!(s.rotate(), "Rotation : 90 °"); look_at(&mut s, [1.5, y as f64, 0.5]); put(&mut s); assert_eq!(shapes::info(s.world.get(1, y, 0).unwrap()).map(|i| i.facing), Some(1), "R : un quart de tour");
    s.inv[0] = Some(Stack::new("planks", Some(8))); let m = s.rotate(); assert!(m.starts_with("Orientation"), "sans bloc de forme, R garde son rôle : {m}"); s.turn = 0;
    // dalle : visée en haut d'une face, dalle haute ; sur le dessus d'une dalle basse de même matière, un bloc plein
    let (mut s, [_, y, _]) = site(); s.player.p = [0.5, y as f64, -2.5]; s.world.edit(0, y, 0, B::STONE); s.inv[0] = Some(Stack::new("planks_slab", Some(8))); s.sel = 0;
    let e = s.player.eye(); s.player.pitch = ((y as f64 + 0.8 - e[1]) / (0.0 - e[2])).atan(); s.tick(0.0, none(), Actions::default()); put(&mut s); assert_eq!(s.world.get(0, y, -1), by_name("planks_slab_top"), "visée haute : dalle haute");
    s.world.edit(0, y, -1, 0); s.player.pitch = ((y as f64 + 0.2 - e[1]) / (0.0 - e[2])).atan(); s.tick(0.0, none(), Actions::default()); put(&mut s); assert_eq!(s.world.get(0, y, -1), by_name("planks_slab"), "visée basse : dalle basse");
    s.player.p = [0.5, y as f64, -1.6]; idle(&mut s, 0.1); let e = s.player.eye(); s.player.pitch = ((y as f64 + 0.5 - e[1]) / (-0.3 - e[2])).atan(); s.tick(0.0, none(), Actions::default()); assert_eq!(s.target.map(|t| (t.x, t.y, t.z)), Some((0, y, -1)), "on vise le dessus de la dalle"); put(&mut s);
    assert_eq!(s.world.get(0, y, -1), Some(B::PLANKS), "deux dalles font un bloc"); assert_eq!(s.count("planks_slab"), 5);
    // tout reste après rechargement
    let txt = s.save_text(); let mut o = Session::new(20261104, &Preset { radius: 2, lod1: 1.5, lod2: 2.5 }, 4, [0.5, 120.0, 0.5]); o.load_text(&txt).unwrap(); ready(&mut o);
    assert_eq!(o.world.get(0, y, -1), Some(B::PLANKS)); assert_eq!(o.world.get(0, y, 0), Some(B::STONE));
    // les modèles se dessinent
    let m = alw_core::mesher::Mesher::new(); for b in BLOCKS.iter().filter(|b| shapes::info(b.id).is_some()) { let mut v = alw_core::mesher::VBuf::new(400); m.deco_model(&mut v, b.id, 0, 0, 0, 3, 5, 255.0, 0.0, 0); assert!(v.n >= if shapes::is_roof(b.id) { 20 } else { 24 }, "{} se dessine", b.name); } // une pente : fond, dos, pente, deux triangles
}

#[test]
fn escalier_renverse_dalle_verticale_et_volet() {
    let (mut s, [_, y, _]) = site(); let put = |s: &mut Session| { s.tick(DT, none(), Actions { place: true, ..Default::default() }); idle(s, 0.3); };
    // Sous un plafond, l'escalier se pose renversé.
    s.world.edit(0, y + 2, 1, B::STONE); idle(&mut s, 0.1); s.inv[0] = Some(Stack::new("planks_stairs", Some(4))); s.sel = 0;
    look_at(&mut s, [0.5, y as f64 + 1.98, 1.02]); assert_eq!(s.target.map(|t| (t.x, t.y, t.z)), Some((0, y + 2, 1)));
    put(&mut s); let b = s.world.get(0, y + 1, 1).unwrap(); assert!(BLOCKS[b as usize].name.starts_with("planks_stairs_top"), "posé : {}", BLOCKS[b as usize].name);
    let i = shapes::info(b).unwrap(); assert!(i.top && i.kind == Kind::Stairs); assert_eq!(shapes::geometry(i)[0][1], 0.5, "la marche pleine est en haut");
    // Dalle verticale : debout, du côté opposé à soi.
    s.inv[1] = Some(Stack::new("planks_vslab", Some(4))); s.sel = 1; look_at(&mut s, [-1.5, y as f64 - 0.02, 0.5]); put(&mut s);
    let v = s.world.get(-2, y, 0).or(s.world.get(-1, y, 0)).unwrap(); let vi = shapes::info(v).expect("une dalle verticale"); assert_eq!(vi.kind, Kind::VSlab, "{}", BLOCKS[v as usize].name);
    assert!(recipes().iter().any(|r| r.out == "planks_vslab") && recipes().iter().any(|r| r.out == "shutter"));
    // Volet : il s'ouvre et se ferme d'un clic droit, sans changer de sens.
    s.inv[2] = Some(Stack::new("shutter", Some(2))); s.sel = 2; look_at(&mut s, [2.5, y as f64 - 0.02, 1.5]); put(&mut s);
    let at = [[2, y, 1], [2, y, 2], [1, y, 1]].into_iter().find(|p| s.world.get(p[0], p[1], p[2]).and_then(shapes::info).is_some_and(|i| i.kind == Kind::Shutter)).expect("volet posé");
    let f0 = shapes::info(s.world.get(at[0], at[1], at[2]).unwrap()).unwrap(); assert!(!f0.open);
    let bb = shapes::geometry(f0)[0]; s.sel = 3; s.player.p = [0.5, y as f64, -1.0]; idle(&mut s, 0.2); look_at(&mut s, [at[0] as f64 + (bb[0] + bb[3]) * 0.5, at[1] as f64 + 0.5, at[2] as f64 + (bb[2] + bb[5]) * 0.5]); put(&mut s);
    let f1 = shapes::info(s.world.get(at[0], at[1], at[2]).unwrap()).unwrap(); assert!(f1.open, "le volet s'ouvre"); assert_eq!(f1.facing, f0.facing);
}

#[test]
fn meubles_orientables() {
    use alw_core::shapes::{info, variant, Kind};
    let chair = by_name("chair").unwrap();
    for f in 0..4u8 { let v = variant(chair, f, false, false, false); let i = info(v).expect("forme"); assert_eq!((i.kind, i.facing, i.base), (Kind::Turn, f, chair)); }
    assert_eq!(BLOCKS[variant(chair, 3, false, false, false) as usize].name, "chair@3");
    // Les nouveaux blocs dépassent 255 : les identifiants tiennent sur 16 bits.
    assert!(BLOCKS.len() > 256 && by_name("bread_basket").unwrap() as usize > 255);
    // Les formes des nouvelles matières se texturent dans leur matière.
    assert_eq!(alw_core::shapes::material(by_name("marble_stairs_top_2").unwrap()), by_name("marble").unwrap());
}

#[test]
fn pieces_fines_du_batisseur() {
    // chaque pièce fine a sa géométrie, se retrouve depuis sa base dans tous les sens, et se taille dans sa matière
    let g = |n: &str| shapes::geometry(shapes::info(by_name(n).unwrap_or_else(|| panic!("{n} manque"))).unwrap());
    assert_eq!(g("marble_sill"), vec![[0.0, 0.0, 0.0, 1.0, 0.25, 1.0]]); assert_eq!(g("marble_sill_top"), vec![[0.0, 0.75, 0.0, 1.0, 1.0, 1.0]]);
    assert_eq!(g("marble_moulding"), vec![[0.0, 0.0, 0.5, 1.0, 0.5, 1.0]]); assert_eq!(g("marble_moulding_top"), vec![[0.0, 0.5, 0.5, 1.0, 1.0, 1.0]]);
    assert_eq!(g("marble_moulding_1"), vec![[0.5, 0.0, 0.0, 1.0, 0.5, 1.0]], "un quart de tour : contre +x");
    assert_eq!(g("planks_fillet_top_2"), vec![[0.0, 0.75, 0.0, 1.0, 1.0, 0.25]]); assert_eq!(g("sandstone_cladding_3"), vec![[0.0, 0.0, 0.0, 0.25, 1.0, 1.0]]);
    assert_eq!(g("ashlar_nub_top"), vec![[0.5, 0.5, 0.5, 1.0, 1.0, 1.0]]); assert_eq!(g("limestone_column"), vec![[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]]);
    let base = by_name("plaster_moulding").unwrap(); assert_eq!(shapes::variant(base, 3, true, false, false), by_name("plaster_moulding_top_3").unwrap());
    assert_eq!(BLOCKS[shapes::material(by_name("planks_dark_pilaster_2").unwrap()) as usize].name, "planks_dark");
    assert!(item("limestone_masonry_quoin").is_some() && item("aether_marble_nub").is_some());
}

/// Les battants : la porte et le couvercle prennent tout de suite leur état d'arrivée, leurs cases quittent le maillage le
/// temps du mouvement (la pièce mobile, à mi-course, est entre les deux), puis y reviennent ; le coffre se pose face à
/// soi, et celui dont la serrure donne contre un mur se montre tourné vers la pièce.
#[test]
fn battants_qui_bougent_et_coffres_face_a_soi() {
    use alw_core::battants::{DOOR_T, LID_T};
    let (mut s, [_, y, _]) = site();
    let mut wall = Vec::new(); for x in -4..=4 { if x != 0 { for h in 0..3 { wall.push((x, y + h, 0, B::STONE)); } } } s.world.edit_many(&wall);
    s.world.edit_many(&[(0, y, 0, by_name("door").unwrap()), (0, y + 1, 0, by_name("door_001").unwrap())]);
    s.player.p = [0.5, y as f64, -2.0]; idle(&mut s, 0.2); look_at(&mut s, [0.5, y as f64 + 1.0, 0.1]);
    s.tick(DT, none(), Actions { place: true, ..Default::default() });
    assert!(shapes::info(s.world.get(0, y, 0).unwrap()).unwrap().open, "l'état du monde change tout de suite (on peut passer)");
    assert!(s.en_mouvement([0, y, 0]) && s.en_mouvement([0, y + 1, 0]), "les deux moitiés quittent le maillage");
    let b = s.battants[0]; assert!(b.porte && b.haut && b.de == 0.0 && b.a == 1.0);
    idle(&mut s, DOOR_T * 0.5); let o = s.battants[0].ouverture(); assert!(o > 0.3 && o < 0.99, "à mi-course : {o:.2}");
    let draws = s.battants[0].pieces(); assert_eq!(draws.len(), 1);
    idle(&mut s, DOOR_T); assert!(!s.en_mouvement([0, y, 0]) && !s.en_mouvement([0, y + 1, 0]), "arrivée : la porte revient au maillage");
    idle(&mut s, 0.5); assert!(s.battants.is_empty(), "le mouvement est oublié");
    // refermée à mi-course : elle repart d'où elle en est, sans à-coup
    look_at(&mut s, [0.09, y as f64 + 1.5, 0.5]); s.tick(DT, none(), Actions { place: true, ..Default::default() }); assert!(!shapes::info(s.world.get(0, y, 0).unwrap()).unwrap().open, "refermée");
    idle(&mut s, 0.27); s.tick(DT, none(), Actions { place: true, ..Default::default() });
    let b = s.battants.last().unwrap(); assert!(b.a == 1.0 && b.de > 0.0 && b.de < 1.0, "repart de {:.2}", b.de); idle(&mut s, 1.0);
    // un coffre posé en regardant vers -x : sa serrure regarde le joueur (+x), donc le sens 3
    let (mut s, [_, y, _]) = site(); s.inv[0] = Some(Stack::new("chest", Some(2))); s.sel = 0; s.player.p = [2.5, y as f64, 0.5]; idle(&mut s, 0.2);
    look_at(&mut s, [0.5, y as f64 - 0.5, 0.5]); s.tick(DT, none(), Actions { place: true, ..Default::default() }); idle(&mut s, 0.2);
    let c = s.world.get(0, y, 0).unwrap(); assert_eq!(BLOCKS[c as usize].name, "chest@3", "face au joueur");
    // ouvert : le couvercle se lève (case cachée), la caisse reste ; refermé : il retombe
    look_at(&mut s, [0.5, y as f64 + 0.4, 0.5]); s.tick(DT, none(), Actions { place: true, ..Default::default() });
    assert!(s.inv_open && s.en_mouvement([0, y, 0]) && BLOCKS[s.world.get(0, y, 0).unwrap() as usize].name == "chest_open@3");
    let b = s.battants[0]; assert!(!b.porte && b.facing == 3); idle(&mut s, LID_T + 0.4); assert!(!s.en_mouvement([0, y, 0]) && s.battants.is_empty());
    s.close_chest(); s.inv_open = false; idle(&mut s, DT * 2.0); assert_eq!(BLOCKS[s.world.get(0, y, 0).unwrap() as usize].name, "chest@3", "refermé"); assert!(s.en_mouvement([0, y, 0])); idle(&mut s, LID_T + 0.4); assert!(!s.en_mouvement([0, y, 0]));
    // un coffre de bâtisseur, serrure contre un mur (sens 1 : la serrure vers -x, un mur en x - 1) : il se montre en sens 3
    s.world.edit_many(&[(-2, y, 2, B::STONE), (-1, y, 2, by_name("chest@1").unwrap())]); assert_eq!(s.chest_facing(-1, y, 2), 3);
    s.world.edit(-2, y, 2, 0); assert_eq!(s.chest_facing(-1, y, 2), 1, "rien devant : il garde son sens");
}

/// Les essences : une porte, une clôture, un coffre, des marches… de chaque bois, fabriqués selon les planches qu'on
/// emploie ; la porte de bouleau s'ouvre et bouge comme celle de chêne, en restant de bouleau. Le coffre légendaire ne
/// se fabrique pas : un boss qui tombe le laisse, son butin dedans.
#[test]
fn les_essences_et_le_coffre_legendaire() {
    use alw_core::data::db; use alw_core::bois::{BOIS, MODELES, nom_en};
    let d = db(); assert!(d.errors.is_empty(), "{:?}", &d.errors[..d.errors.len().min(5)]);
    let need = |out: &str| d.recipes.iter().find(|r| r.out == out).map(|r| r.need.iter().map(|n| n.id).collect::<Vec<_>>());
    assert_eq!(need("door").unwrap(), vec!["planks", "stick"], "la porte de chêne ne prend que du chêne");
    assert_eq!(need("birch_door").unwrap(), vec!["birch_planks", "stick"]); assert_eq!(need("acacia_chest").unwrap(), vec!["acacia_planks", "rope"]);
    assert_eq!(need("dead_planks_vslab").unwrap(), vec!["dead_planks_slab"]); assert_eq!(need("palm_planks_slope").unwrap(), vec!["palm_planks"]);
    assert_eq!(need("beech_planks").unwrap(), vec!["beech_log"], "le hêtre donne ses planches");
    for w in 1..BOIS.len() { for m in MODELES { let id = nom_en(m, w); let it = d.get(&id).unwrap_or_else(|| panic!("objet {id}")); assert!(it.label.contains(BOIS[w].nom), "{}", it.label); assert!(it.block.is_some()); } }
    assert!(need("legendary_chest").is_none(), "le coffre légendaire ne se fabrique pas"); assert!(d.get("legendary_chest").is_some());
    let n = d.recipes.iter().filter(|r| r.out.starts_with("spruce_")).count(); println!("{n} recettes d'épicéa ; {} objets", d.items.len());
    // une porte de bouleau posée, ouverte : de bouleau, ouverte, son battant de bouleau en mouvement
    let (mut s, [_, y, _]) = site(); s.inv[0] = Some(Stack::new("birch_door", Some(1))); s.sel = 0; s.player.p = [0.5, y as f64, -1.5]; idle(&mut s, 0.2);
    look_at(&mut s, [0.5, y as f64 - 0.5, 0.5]); s.tick(DT, none(), Actions { place: true, ..Default::default() }); idle(&mut s, 0.3);
    let b = s.world.get(0, y, 0).unwrap(); assert!(BLOCKS[b as usize].name.starts_with("birch_door"), "{} ; visée {:?} ; notes {:?} ; main {:?}", BLOCKS[b as usize].name, s.target.map(|t| (t.x, t.y, t.z, t.id)), s.notes, s.inv[0]); assert!(BLOCKS[s.world.get(0, y + 1, 0).unwrap() as usize].name.starts_with("birch_door"));
    look_at(&mut s, [0.5, y as f64 + 1.0, 0.1]); s.tick(DT, none(), Actions { place: true, ..Default::default() });
    let o = s.world.get(0, y, 0).unwrap(); assert!(shapes::info(o).unwrap().open && BLOCKS[o as usize].name.starts_with("birch_door_"), "{}", BLOCKS[o as usize].name);
    assert_eq!(s.battants.last().map(|b| (b.porte, b.bois)), Some((true, 1)), "le battant est de bouleau");
    // un boss tombe : un coffre légendaire apparaît près de lui, son butin dedans, serrure vers le joueur
    let (mut s, [_, y, _]) = site(); let p = s.player.p; s.horde.foes.clear();
    let i = s.horde.put(alw_core::hostile::species("gardien_soleil").unwrap(), [p[0], p[1], p[2] + 4.0], 0.0, false); let me = s.player.p;
    let mut mort = false; for _ in 0..60 { if s.horde.strike(i, 30.0, me, "epee", false) { mort = true; break; } } assert!(mort); idle(&mut s, 2.5);
    let c = s.chests.iter().find(|(k, _)| s.world.get(k[0], k[1], k[2]).is_some_and(is_legendary_chest)).map(|(k, v)| (*k, v.clone())); let Some((c, v)) = c else { panic!("pas de coffre légendaire ; notes {:?}", s.notes) };
    let n = v.iter().flatten().count(); assert!(n > 0, "le butin est dedans"); assert!(v.iter().flatten().any(|st| st.item == "worn_coin"), "{v:?}");
    assert!(s.loose.iter().all(|l| l.item != "worn_coin"), "rien n'est tombé au sol"); assert!(((c[0] as f64 + 0.5 - p[0]).hypot(c[2] as f64 + 0.5 - p[2] - 4.0)) < 4.5, "près du boss");
    assert_eq!(s.chest_facing(c[0], c[1], c[2]), 0, "la serrure vers le joueur (au sud)"); let _ = y;
    // on l'ouvre : le couvercle se lève, c'est un battant légendaire ; le butin est là
    assert!(s.basculer(c)); assert!(s.battants.last().is_some_and(|b| b.leg && !b.porte)); assert!(BLOCKS[s.world.get(c[0], c[1], c[2]).unwrap() as usize].name.starts_with("legendary_chest_open"));
}

/// Le grand coffre : deux coffres de même sorte côte à côte, tournés du même côté, font un seul long coffre (une serrure
/// au milieu) qu'on ouvre d'un coup ; dans une rangée, ils s'apparient deux par deux. Un chêne et un bouleau, ou deux
/// coffres dos à dos, ne s'apparient pas. Le coffre d'Éther : tous ouvrent sur la même réserve, où qu'ils soient.
#[test]
fn grand_coffre_et_coffre_d_ether() {
    let (mut s, [_, y, _]) = site(); let c = |n: &str| by_name(n).unwrap();
    s.world.edit_many(&[(0, y, 0, c("chest")), (1, y, 0, c("chest")), (2, y, 0, c("chest")), (3, y, 0, c("chest"))]);
    // sens 0 (serrure vers -z) : le +x du dessin est le +x du monde ; (0,1) et (2,3)
    assert_eq!(s.chest_side_at([0, y, 0]), (0, -1)); assert_eq!(s.chest_side_at([1, y, 0]), (0, 1)); assert_eq!(s.chest_side_at([2, y, 0]), (0, -1)); assert_eq!(s.chest_pair([3, y, 0]), Some([2, y, 0]));
    s.world.edit(3, y, 0, 0); assert_eq!(s.chest_side_at([2, y, 0]), (0, 0), "seul au bout de la rangée");
    s.world.edit(1, y, 0, c("birch_chest")); assert_eq!(s.chest_pair([0, y, 0]), None, "chêne et bouleau : deux coffres");
    s.world.edit_many(&[(0, y, 3, c("chest@1")), (0, y, 4, c("chest@1"))]); // sens 1 : le +x du dessin est le -z du monde
    assert_eq!(s.chest_side_at([0, y, 4]), (1, -1)); assert_eq!(s.chest_pair([0, y, 4]), Some([0, y, 3]));
    s.world.edit_many(&[(5, y, 0, c("chest")), (5, y, 1, c("chest@2"))]); assert_eq!(s.chest_pair([5, y, 0]), None, "dos à dos : deux coffres");
    // ouvert : les deux moitiés s'ouvrent ensemble, chacune son battant de moitié
    s.world.edit_many(&[(0, y, 0, c("chest")), (1, y, 0, c("chest"))]); s.open_chest([1, y, 0]);
    assert_eq!(s.chest_cells(), 54); let m: Vec<i8> = s.battants.iter().map(|b| b.cote).collect(); assert!(m.contains(&-1) && m.contains(&1), "{m:?}"); s.close_chest(); s.inv_open = false; idle(&mut s, 1.0);
    // le coffre d'Éther : deux, posés loin l'un de l'autre ; ce qu'on range dans l'un se retrouve dans l'autre (la réserve
    // ne dépend pas de la case : en Aethéria, c'est la même)
    let a = [8, y, 0]; let b = [-10, y, 12];
    s.world.edit(a[0], a[1], a[2], c("ether_chest")); s.on_placed(a, c("ether_chest")); s.world.edit(b[0], b[1], b[2], c("ether_chest")); s.on_placed(b, c("ether_chest"));
    s.open_chest(a); assert_eq!(s.chest_cells(), 27); s.chests.get_mut(&s.cle_coffre(a)).unwrap()[4] = Some(Stack::new("pearl", Some(5))); s.close_chest(); s.inv_open = false; idle(&mut s, 1.0);
    s.open_chest(b); let v = s.chests.get(&s.cle_coffre(b)).unwrap(); assert_eq!(v[4].map(|x| (x.item, x.n)), Some(("pearl", Some(5))), "le contenu est partagé"); s.close_chest(); s.inv_open = false; idle(&mut s, 1.0);
    assert!(!s.chests.contains_key(&a) && !s.chests.contains_key(&b), "rien n'est rangé chez eux");
    // on en casse un : la réserve reste
    s.world.edit(a[0], a[1], a[2], 0); s.on_broken(a, c("ether_chest")); assert!(s.reserve_ether().unwrap()[4].is_some(), "la réserve reste");
    let d = alw_core::data::db(); assert!(d.recipes.iter().any(|r| r.out == "ether_chest"), "il se fabrique");
}
