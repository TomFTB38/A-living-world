//! Le plan d'eau des vrais reflets : la surface d'un lac devant soi ; rien sur la terre ferme ni la tête sous l'eau.
use alw_core::blocks::{by_name, Id, B};
use alw_core::player::Voxels;
use alw_core::reflet::plan_d_eau;
/// Un sol à y = 0 ; un lac (eau jusqu'à y = 2, surface à 2,875) au-delà de z = 6.
struct Lac(bool);
impl Voxels for Lac { fn get(&self, _x: i32, y: i32, z: i32) -> Option<Id> { Some(if y < 0 { by_name("stone").unwrap() } else if self.0 && z >= 6 && y <= 2 { B::WATER } else if y < 3 && z < 6 { by_name("dirt").unwrap() } else { 0 }) } }
#[test]
fn le_miroir_suit_la_surface_du_lac() {
    assert_eq!(plan_d_eau(&Lac(true), [0.5, 5.0, 0.5], [0.0, -0.2, 1.0]), Some(2.875));
    assert_eq!(plan_d_eau(&Lac(false), [0.5, 5.0, 0.5], [0.0, -0.2, 1.0]), None, "pas d'eau, pas de miroir");
    assert_eq!(plan_d_eau(&Lac(true), [0.5, 2.0, 10.5], [0.0, 0.0, 1.0]), None, "la tête sous l'eau");
}
