//! Le jeu de survie : inventaire et équipement, craft, récolte et outils, chasse, interactions du clic droit,
//! besoins du corps (faim, soif, endurance, souffle, chaleur, fatigue), sommeil, coffres, feux, cultures,
//! mort et dépouille, sauvegarde. Tout ce qui est contenu (objets, recettes) vient de data.rs.
use crate::blocks::*;
use crate::data::{def, Station, SLOTS};
use crate::felling::{find_tree, Fall};
use crate::noise::hash_float;
use crate::player::{Input, Player, Voxels};
use crate::session::*;
use crate::survival::*;
use std::collections::HashMap;

impl Session {
    // ------------------------------------------------------------------ inventaire
    /// Range des objets dans le sac ; renvoie ce qui n'a pas trouvé de place.
    pub fn add_item(&mut self, id: &str, n: u32) -> u32 {
        let Some(it) = item(id) else { return n }; let mut left = n; let max = max_stack(it.id); self.seen.insert(it.id);
        if max <= 1 { for s in self.inv.iter_mut() { if left == 0 { break; } if s.is_none() { *s = Some(Stack::new(it.id, None)); left -= 1; } } return left; }
        for s in self.inv.iter_mut().flatten() { if left > 0 && s.item == it.id { if let Some(c) = s.n { if c < max { let m = left.min(max - c); s.n = Some(c + m); left -= m; } } } }
        for s in self.inv.iter_mut() { if left == 0 { break; } if s.is_none() { let m = left.min(max); *s = Some(Stack::new(it.id, Some(m))); left -= m; } }
        left
    }
    /// Une pile entière (avec son usure) dans le sac ; ce qui reste.
    pub(crate) fn add_stack(&mut self, st: Stack) -> Option<Stack> {
        if st.n.is_none() { if let Some(s) = self.inv.iter_mut().find(|s| s.is_none()) { *s = Some(st); self.seen.insert(st.item); return None; } return Some(st); }
        let left = self.add_item(st.item, st.n.unwrap_or(1)); if left > 0 { Some(Stack { n: Some(left), ..st }) } else { None }
    }
    /// Case de l'écran : sac, coffre ouvert ou équipement.
    pub fn slot(&self, i: usize) -> Option<Stack> {
        if i == CUT0 { return self.cut_in; } if i == COOK0 { return self.cook_in; } if i == FUEL0 { return self.cook_fuel; }
        if i < INV_SIZE { self.inv[i] } else if i < EQUIP0 { self.chest_cell(i).and_then(|(c, k)| self.chests.get(&c).and_then(|v| v.get(k).copied().flatten())) } else { self.equip.get(i - EQUIP0).copied().flatten() }
    }
    /// Une case du coffre à l'écran : quel coffre (le premier, ou son voisin pour la seconde moitié), et quelle case.
    fn chest_cell(&self, i: usize) -> Option<([i32; 3], usize)> { let k = i.checked_sub(CHEST0)?; if k < CHEST_SIZE { self.chest.map(|c| (self.cle_coffre(c), k)) } else if k < CHEST_VIEW { self.chest2.map(|c| (self.cle_coffre(c), k - CHEST_SIZE)) } else { None } }
    /// Où est rangé le contenu du coffre de cette case : chez lui, ou, pour un coffre d'Éther, dans la réserve commune à
    /// tous les coffres d'Éther (le monde d'en bas comme Aethéria).
    pub fn cle_coffre(&self, c: [i32; 3]) -> [i32; 3] { if self.world.get(c[0], c[1], c[2]).is_some_and(is_ether_chest) { RESERVE_ETHER } else { c } }
    /// Le contenu de la réserve d'Éther.
    pub fn reserve_ether(&self) -> Option<&Vec<Option<Stack>>> { self.chests.get(&RESERVE_ETHER) }
    /// Combien de cases de coffre sont ouvertes : aucune, un coffre, ou deux côte à côte.
    pub fn chest_cells(&self) -> usize { if self.chest.is_none() { 0 } else if self.chest2.is_some() { CHEST_VIEW } else { CHEST_SIZE } }
    fn set_slot(&mut self, i: usize, v: Option<Stack>) {
        if i >= EQUIP0 && i - EQUIP0 < self.equip.len() && self.equip[i - EQUIP0].map(|x| x.item) != v.map(|x| x.item) { if let Some(st) = v.or(self.equip[i - EQUIP0]) { self.sound.action(&format!("arm_equiper_{}", crate::audio::armure_classe(st.item))); } }
        if i == CUT0 { self.cut_in = v; self.dirty = true; return; } if i == COOK0 { if v.map(|x| x.item) != self.cook_in.map(|x| x.item) { self.cook_t = 0.0; self.cook_sel = None; } self.cook_in = v; self.dirty = true; return; } if i == FUEL0 { self.cook_fuel = v; self.dirty = true; return; }
        if i < INV_SIZE { self.inv[i] = v; } else if i < EQUIP0 { if let Some((c, k)) = self.chest_cell(i) { if let Some(s) = self.chests.get_mut(&c).and_then(|x| x.get_mut(k)) { *s = v; } } } else if let Some(s) = self.equip.get_mut(i - EQUIP0) { *s = v; }
        if let Some(s) = v { self.seen.insert(s.item); } self.dirty = true;
    }
    /// Une case d'équipement n'accepte que ce qui se porte à cet endroit.
    pub fn accepts(&self, i: usize, st: Stack) -> bool { if i == CUT0 { return self.cutting() && !cut_variants(st.item).is_empty(); } if i == COOK0 { return self.cooking().is_some_and(|at| !cook_variants(at, st.item).is_empty()); } if i == FUEL0 { return self.cooking().is_some_and(|at| burns(at, st.item)); } if i < EQUIP0 { return i < INV_SIZE || self.chest_cell(i).is_some(); } def(st.item).and_then(|d| d.wear).is_some_and(|w| w.slot == SLOTS[i - EQUIP0].0) }
    /// Inventaire : prend ce qu'il y a dans une case. En créatif, le catalogue donne un tas plein.
    pub fn grab_slot(&mut self, i: usize) { if self.cursor.is_none() { if let Some(s) = self.slot(i) { self.set_slot(i, None); self.cursor = Some(s); self.from = Some(i); } } }
    pub fn grab_catalog(&mut self, id: &'static str) { if let Some(it) = item(id) { self.cursor = Some(Stack::new(it.id, if stackable(it.id) { Some(max_stack(it.id)) } else { None })); self.from = None; } }
    /// Dépose : réunit deux tas du même objet, sinon échange les cases ; hors de toute case, l'objet retourne d'où il vient.
    pub fn drop_slot(&mut self, i: Option<usize>) {
        let Some(c) = self.cursor.take() else { return };
        let back = |s: &mut Self, c: Stack| { match s.from.take() { Some(f) if s.slot(f).is_none() && s.accepts(f, c) => s.set_slot(f, Some(c)), _ => { if let Some(r) = s.add_stack(c) { s.cursor = Some(r); } } } };
        let Some(i) = i else { back(self, c); return };
        if !self.accepts(i, c) { back(self, c); self.dirty = true; return; }
        let max = max_stack(c.item);
        match self.slot(i) {
            Some(o) if o.item == c.item && o.n.is_some() && c.n.is_some() => { let t = o.n.unwrap() + c.n.unwrap(); self.set_slot(i, Some(Stack { n: Some(t.min(max)), ..o })); if t > max { back(self, Stack { n: Some(t - max), ..o }); } }
            Some(o) => { self.set_slot(i, Some(c)); match self.from { Some(f) if self.slot(f).is_none() && self.accepts(f, o) => self.set_slot(f, Some(o)), _ => { self.cursor = Some(o); self.dirty = true; return; } } }
            None => self.set_slot(i, Some(c)),
        }
        self.from = None; self.dirty = true;
    }
    /// Clic droit : prend la moitié du tas, le reste reste dans la case.
    pub fn take_half(&mut self, i: usize) {
        let (None, Some(s)) = (self.cursor, self.slot(i)) else { return }; let Some(n) = s.n else { return self.grab_slot(i) };
        let k = n.div_ceil(2); self.cursor = Some(Stack { n: Some(k), ..s }); self.from = Some(i); self.set_slot(i, if n == k { None } else { Some(Stack { n: Some(n - k), ..s }) });
    }
    /// Clic droit, objet en main : dépose une seule unité.
    pub fn put_one(&mut self, i: usize) {
        let Some(c) = self.cursor else { return }; let Some(n) = c.n else { return }; if !self.accepts(i, c) { return; }
        match self.slot(i) { None => self.set_slot(i, Some(Stack { n: Some(1), ..c })), Some(o) if o.item == c.item && o.n.is_some_and(|k| k < max_stack(c.item)) => self.set_slot(i, Some(Stack { n: o.n.map(|k| k + 1), ..o })), _ => return }
        self.cursor = if n > 1 { Some(Stack { n: Some(n - 1), ..c }) } else { self.from = None; None }; self.dirty = true;
    }
    /// Maj+clic dans le catalogue : l'objet arrive directement dans la barre et il est sélectionné.
    pub fn quick_catalog(&mut self, id: &'static str) {
        let Some(it) = item(id) else { return }; let stack = Stack::new(it.id, if stackable(it.id) { Some(max_stack(it.id)) } else { None });
        let i = self.inv[..9].iter().position(|s| s.is_some_and(|v| v.item == it.id)).or(self.inv[..9].iter().position(|s| s.is_none())).unwrap_or(self.sel);
        self.inv[i] = Some(stack); self.sel = i; self.seen.insert(it.id); self.dirty = true;
    }
    /// Maj+clic sur une case : du coffre vers le sac et inversement ; un vêtement va se porter ; sinon de la barre au sac.
    pub fn quick_slot(&mut self, i: usize) {
        let Some(s) = self.slot(i) else { return };
        let mut range: Vec<usize> = if i >= EQUIP0 { (9..INV_SIZE).chain(0..9).collect() } else if i >= CHEST0 { (0..INV_SIZE).collect() } else if self.chest.is_some() { (CHEST0..CHEST0 + self.chest_cells()).collect() } else if i < 9 { (9..INV_SIZE).collect() } else { (0..9).collect() };
        if i < CHEST0 && self.chest.is_none() { if let Some(w) = def(s.item).and_then(|d| d.wear) { let e = EQUIP0 + SLOTS.iter().position(|x| x.0 == w.slot).unwrap_or(0); if self.slot(e).is_none() { range = vec![e]; } } }
        if i < INV_SIZE && self.chest.is_none() && self.accepts(CUT0, s) && self.cut_in.is_none_or(|c| c.item == s.item) { range = vec![CUT0]; } // à l'atelier de taille : Maj+clic pose le bloc
        /* au four, au feu : le combustible va dans sa case, le reste dans celle du matériau */ if i < INV_SIZE && self.chest.is_none() && self.cooking().is_some() { if self.accepts(FUEL0, s) && self.cook_fuel.is_none_or(|c| c.item == s.item) { range = vec![FUEL0]; } else if self.accepts(COOK0, s) && self.cook_in.is_none_or(|c| c.item == s.item) { range = vec![COOK0]; } }
        let mut s = s; let max = max_stack(s.item);
        for k in range.clone() { if let (Some(o), Some(n)) = (self.slot(k), s.n) { if o.item == s.item { if let Some(c) = o.n { let m = n.min(max.saturating_sub(c)); self.set_slot(k, Some(Stack { n: Some(c + m), ..o })); s.n = Some(n - m); } } } }
        if s.n == Some(0) { self.set_slot(i, None); return; }
        if let Some(k) = range.into_iter().find(|k| self.slot(*k).is_none() && self.accepts(*k, s)) { self.set_slot(k, Some(s)); self.set_slot(i, None); } else { self.set_slot(i, Some(s)); }
    }
    /// Combien d'un ingrédient (ou d'un groupe : bois, pierre…) dans le sac.
    pub fn count(&self, need: &str) -> u32 { let m = members(need); self.inv.iter().flatten().filter(|s| m.contains(&s.item)).map(|s| s.n.unwrap_or(1)).sum() }
    pub(crate) fn take(&mut self, need: &str, mut k: u32) {
        let m = members(need);
        for s in self.inv.iter_mut() { if k == 0 { break; } let Some(st) = *s else { continue }; if !m.contains(&st.item) { continue; }
            let n = st.n.unwrap_or(1); let used = n.min(k); k -= used; *s = if n == used { None } else { Some(Stack { n: Some(n - used), ..st }) }; }
    }
    /// Masse portée (sac et équipement) et charge supportable.
    pub fn carried(&self) -> f64 { self.inv.iter().chain(self.equip.iter()).flatten().map(|s| def(s.item).map_or(1.0, |d| d.mass) * s.n.unwrap_or(1) as f64).sum::<f64>() + self.cursor.map_or(0.0, |s| def(s.item).map_or(1.0, |d| d.mass) * s.n.unwrap_or(1) as f64) }
    pub fn capacity(&self) -> f64 { CARRY * self.prog.carry() + self.worn().4 }
    /// Le temps de charge d'un coup lourd (la compétence Coup puissant le raccourcit).
    /// Discrétion : accroupi, est-on caché (aucune créature hostile ne vous traque à moins de 32 pas) ou repéré ? Debout : rien à dire.
    pub fn stealth(&self) -> Option<bool> { if !self.player.crouch || self.creative { return None; } Some(!self.horde.hunted(self.player.p, 32.0)) }
    pub fn heavy_t(&self) -> f64 { HEAVY_T * self.prog.charge_time() }
    /// Le délai pour parer au bon moment (la compétence Parade l'allonge).
    pub fn parry_t(&self) -> f64 { PARRY_T + self.prog.parry() }
    /// Ce que l'équipement apporte : chaleur, fraîcheur, armure, (rien), charge en plus.
    pub fn worn(&self) -> (f64, f64, f64, f64, f64) { let mut w = (0.0, 0.0, 0.0, 0.0, 0.0); for s in self.equip.iter().flatten() { if let Some(x) = def(s.item).and_then(|d| d.wear) { w.0 += x.warm; w.1 += x.cool; w.2 += x.armor; w.4 += x.bag; } } w }

    // ------------------------------------------------------------------ fabrication
    /// Les ateliers à portée de main (quatre blocs), dans l'ordre de Station::ALL ; un feu éteint ne cuit rien.
    pub fn stations(&self) -> [bool; 6] {
        let p = self.player.p; let (bx, by, bz) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32); let mut o = [true, false, false, false, false, false];
        for y in by - 2..=by + 3 { for z in bz - 4..=bz + 4 { for x in bx - 4..=bx + 4 { match self.world.get(x, y, z) { Some(B::WORKBENCH) => o[1] = true, Some(B::CAMPFIRE) => o[2] = true, Some(B::FURNACE) | Some(B::FURNACE_LIT) => o[3] = true, Some(B::ANVIL) => o[4] = true, Some(B::MASON_BENCH) => o[5] = true, _ => {} } } } }
        o
    }
    pub fn station_ok(st: &[bool; 6], at: Station) -> bool { st[Station::ALL.iter().position(|s| *s == at).unwrap_or(0)] }
    /// Une recette est connue dès qu'on a eu en main l'un de ses ingrédients ou ce qu'elle produit.
    /// Est-on devant l'atelier de taille, en train de tailler (et non dans ses recettes) ?
    pub fn cutting(&self) -> bool { self.inv_open && self.cut_mode && self.at_station.is_some_and(|a| a.0 == Station::Mason) }
    /// Est-on devant un four ou un feu de camp, sur ses deux cases (et non dans ses recettes) ?
    pub fn cooking(&self) -> Option<Station> { if !self.inv_open || !self.cut_mode { return None; } self.at_station.map(|a| a.0).filter(|s| matches!(s, Station::Furnace | Station::Fire)) }
    /// Ce que le matériau posé va donner : le choix du joueur s'il tient encore, sinon la première possibilité.
    pub fn cook_now(&self) -> Option<Cook> { let at = self.cooking()?; let v = cook_variants(at, self.cook_in?.item); v.iter().find(|c| Some(c.out) == self.cook_sel).or(v.first()).copied() }
    /// Pourquoi rien ne cuit : rien à dire si tout va bien.
    pub fn cook_block(&self) -> Option<&'static str> {
        let at = self.cooking()?; let Some(src) = self.cook_in else { return Some("Posez un matériau") }; let Some(c) = self.cook_now() else { return Some("Rien à en tirer ici") };
        if src.n.unwrap_or(1) < c.need { return Some("Pas assez de matériau") }
        if at == Station::Fire { let lit = self.at_station.is_some_and(|(_, p)| self.world.get(p[0], p[1], p[2]) == Some(B::CAMPFIRE)); if !lit { return Some("Le feu est éteint") } }
        else if self.cook_fuel.and_then(|f| f.n).unwrap_or(0) < c.fuel { return Some("Il manque du combustible") }
        None
    }
    /// La cuisson avance toute seule tant que matériau et combustible sont là ; le feu de camp se nourrit de sa case.
    fn cook_tick(&mut self, dt: f64) {
        let Some(at) = self.cooking() else {
            for st in [self.cook_in.take(), self.cook_fuel.take()].into_iter().flatten() { if let Some(left) = self.add_stack(st) { let p = self.player.p; self.spill(left.item, left.n.unwrap_or(1), [p[0], p[1] + 1.0, p[2]]); } }
            self.cook_t = 0.0; self.cook_sel = None; return; };
        // le feu de camp : une bûche de la case part au foyer quand il faiblit
        if at == Station::Fire { if let (Some((_, p)), Some(f)) = (self.at_station, self.cook_fuel) { if self.world.get(p[0], p[1], p[2]) == Some(B::CAMPFIRE) && self.fires.get(&p).copied().unwrap_or(0.0) < 30.0 {
            let add = def(f.item).map_or(0.0, |d| d.fuel) * FUEL_SCALE; *self.fires.entry(p).or_insert(0.0) += add; let n = f.n.unwrap_or(1).saturating_sub(1); self.cook_fuel = if n == 0 { None } else { Some(Stack { n: Some(n), ..f }) }; self.dirty = true; } } }
        if self.cook_block().is_some() { self.cook_t = 0.0; return; } let (Some(c), Some(src)) = (self.cook_now(), self.cook_in) else { return };
        if at == Station::Furnace { self.light_furnace(); }
        self.cook_t += dt; if self.cook_t < Job::time(at) { return; } self.cook_t = 0.0;
        let left = src.n.unwrap_or(1) - c.need; self.cook_in = if left > 0 { Some(Stack { n: Some(left), ..src }) } else { None };
        if c.fuel > 0 { if let Some(f) = self.cook_fuel { let n = f.n.unwrap_or(1).saturating_sub(c.fuel); self.cook_fuel = if n == 0 { None } else { Some(Stack { n: Some(n), ..f }) }; } }
        let rest = self.add_item(c.out, c.n); if rest > 0 { let p = self.player.p; self.spill(c.out, rest, [p[0], p[1] + 1.0, p[2]]); }
        self.sound.place(if at == Station::Fire { "campfire" } else { "furnace" }); self.dirty = true;
    }
    /// Taille le bloc posé à l'atelier dans la variante choisie : une fois, ou tout le tas. Rend le nombre d'objets obtenus.
    pub fn cut(&mut self, out: &str, all: bool) -> Result<u32, &'static str> {
        if !self.cutting() { return Err("Il faut être à l'atelier de taille"); } let Some(src) = self.cut_in else { return Err("Posez d'abord un bloc dans l'atelier") };
        let Some(v) = cut_variants(src.item).into_iter().find(|v| v.out == out) else { return Err("Ce bloc ne se taille pas ainsi") };
        let have = src.n.unwrap_or(1); if have < v.need { return Err("Il n'y en a pas assez pour cette taille") };
        let times = if all { have / v.need } else { 1 }; let made = times * v.n; let left = have - times * v.need;
        self.cut_in = if left > 0 { Some(Stack { n: Some(left), ..src }) } else { None };
        let rest = self.add_item(v.out, made); if rest > 0 { let p = self.player.p; self.spill(v.out, rest, [p[0], p[1] + 1.0, p[2]]); }
        self.sound.place(src.item); self.dirty = true; Ok(made)
    }
    pub fn known(&self, r: &Recipe) -> bool { self.creative || self.seen.contains(r.out) || r.need.iter().any(|n| members(n.id).iter().any(|m| self.seen.contains(m))) }
    pub fn can_craft(&self, r: &Recipe, st: &[bool; 6]) -> bool { r.artisan.is_none_or(|a| self.creative || self.taught.contains(a)) && Self::station_ok(st, r.at) && r.need.iter().all(|n| self.count(n.id) >= n.n) }
    /// Ce qui empêche de fabriquer la recette `r` maintenant, s'il y a quelque chose.
    pub fn craft_check(&self, r: &Recipe) -> Result<(), &'static str> {
        let st = self.stations();
        if !Self::station_ok(&st, r.at) { return Err(match r.at { Station::Bench => "Il faut un établi à portée", Station::Fire => "Il faut un feu de camp allumé à portée", Station::Furnace => "Il faut un four à portée", Station::Anvil => "Il faut une enclume à portée", Station::Mason => "Il faut un établi de tailleur de pierre à portée", Station::Hand => "" }); }
        if let Some(a) = r.artisan { if !self.creative && !self.taught.contains(a) { return Err("Demande un artisan de village"); } }
        if !r.need.iter().all(|n| self.count(n.id) >= n.n) { return Err("Il manque des ingrédients"); } Ok(())
    }
    /// « Fabriquer » (ou « Tout ») : à la main, tout de suite ; à un atelier, l'ouvrage prend le temps de son geste
    /// (scier et clouer à l'établi, battre le métal à l'enclume, souffler le four, tailler la pierre, surveiller la cuisson).
    pub fn order_craft(&mut self, i: usize, all: bool) -> Result<u32, &'static str> {
        let r = recipes().get(i).ok_or("Recette inconnue")?.clone(); self.craft_check(&r)?;
        if self.creative || r.at == Station::Hand {
            let mut made = 0; loop { match self.craft(i) { Ok(()) => { made += 1; if !all || made >= 64 { break; } } Err(e) => { if made == 0 { return Err(e); } break; } } } return Ok(made);
        }
        if self.job.is_some() { return Err("Un ouvrage est déjà en cours"); }
        self.job = Some(Job { r: i, all, t: 0.0, dur: Job::time(r.at), beats: Job::beats(r.at), at: r.at, made: 0 }); Ok(0)
    }
    /// L'ouvrage avance : un coup, un trait de scie, un souffle de soufflet à chaque temps ; au bout, l'objet.
    pub(crate) fn job_tick(&mut self, dt: f64) {
        if !self.inv_open { self.at_station = None; }
        self.cook_tick(dt);
        // on quitte l'atelier de taille : le bloc posé revient au sac (ou tombe aux pieds s'il est plein)
        if !self.cutting() { if let Some(st) = self.cut_in.take() { if let Some(left) = self.add_stack(st) { let p = self.player.p; self.spill(left.item, left.n.unwrap_or(1), [p[0], p[1] + 1.0, p[2]]); } } }
        let Some(mut j) = self.job else { return };
        if !self.inv_open || self.dead.is_some() { self.job = None; self.notes.push("Ouvrage interrompu".into()); return; }
        let beat = j.dur / j.beats as f64; let (a, b) = ((j.t / beat).floor() as i64, ((j.t + dt) / beat).floor() as i64);
        if j.t == 0.0 || b > a { self.sound.work(j.at as u8, b.max(0) as u32); self.anim.trigger(); if j.at == Station::Furnace { self.light_furnace(); } }
        j.t += dt; self.anim.work = Some((j.at as u8, (j.t / beat).fract()));
        if j.t < j.dur { self.job = Some(j); return; }
        self.anim.work = None;
        match self.craft(j.r) {
            Ok(()) => { j.made += 1; let r = &recipes()[j.r]; self.notes.push(format!("+{} {}", r.n, item(r.out).map_or(r.out, |i| i.label)));
                if j.all && j.made < 64 && self.craft_check(r).is_ok() { j.t = 0.0; self.job = Some(j); } else { self.job = None; } }
            Err(e) => { self.notes.push(e.into()); self.job = None; }
        }
    }
    /// Le four le plus proche s'embrase pendant la fonte, puis refroidit.
    fn light_furnace(&mut self) {
        let p = self.player.p; let (bx, by, bz) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32); let mut best: Option<([i32; 3], i32)> = None;
        for y in by - 2..=by + 3 { for z in bz - 4..=bz + 4 { for x in bx - 4..=bx + 4 { if matches!(self.world.get(x, y, z), Some(B::FURNACE) | Some(B::FURNACE_LIT)) { let d = (x - bx).abs() + (y - by).abs() + (z - bz).abs(); if best.is_none_or(|b| d < b.1) { best = Some(([x, y, z], d)); } } } } }
        let Some((c, _)) = best else { return }; if self.world.get(c[0], c[1], c[2]) == Some(B::FURNACE) { self.world.edit(c[0], c[1], c[2], B::FURNACE_LIT); }
        if let Some(l) = self.lit.iter_mut().find(|l| l.0 == c) { l.1 = 8.0; } else { self.lit.push((c, 8.0)); }
    }
    pub(crate) fn cool_furnaces(&mut self, dt: f64) {
        for l in self.lit.iter_mut() { l.1 -= dt; } let done: Vec<[i32; 3]> = self.lit.iter().filter(|l| l.1 <= 0.0).map(|l| l.0).collect();
        for c in &done { if self.world.get(c[0], c[1], c[2]) == Some(B::FURNACE_LIT) { self.world.edit(c[0], c[1], c[2], B::FURNACE); } } self.lit.retain(|l| l.1 > 0.0);
    }
    /// Fabrique la recette `i` une fois. L'erreur dit ce qui manque.
    pub fn craft(&mut self, i: usize) -> Result<(), &'static str> {
        let r = recipes().get(i).ok_or("Recette inconnue")?.clone(); let st = self.stations();
        if !Self::station_ok(&st, r.at) { return Err(match r.at { Station::Bench => "Il faut un établi à portée", Station::Fire => "Il faut un feu de camp allumé à portée", Station::Furnace => "Il faut un four à portée", Station::Anvil => "Il faut une enclume à portée", Station::Mason => "Il faut un banc de taille à portée", Station::Hand => "" }); }
        // Au-delà du fer : un artisan de village doit avoir enseigné la technique.
        if let Some(a) = r.artisan { if !self.creative && !self.taught.contains(a) { return Err("Demande un artisan de village"); } }
        if !r.need.iter().all(|n| self.count(n.id) >= n.n) { return Err("Il manque des ingrédients"); }
        let before = self.inv; for n in r.need.iter().filter(|n| !n.keep) { self.take(n.id, n.n); }
        if self.add_item(r.out, r.n) > 0 { self.inv = before; return Err("L'inventaire est plein"); }
        // Les outils qu'on garde (marteau, couteau, aiguille…) s'usent à chaque ouvrage.
        for n in r.need.iter().filter(|n| n.keep) { let m = members(n.id); if let Some(i) = self.inv.iter().position(|s| s.is_some_and(|s| m.contains(&s.item))) { self.wear_slot(i, 1); } }
        let sk = if r.at == Station::Fire { 4 } else { 3 }; self.skills[sk] += 1.0;
        self.sound.place(item(r.out).and_then(|i| i.block).map_or("planks", |b| BLOCKS[b as usize].name)); self.dirty = true; Ok(())
    }

    // ------------------------------------------------------------------ outils et récolte
    /// L'objet tenu s'il ne se pose pas : c'est lui qui donne sa voix au coup.
    pub(crate) fn tool_id(&self) -> Option<&'static str> { self.held().filter(|i| i.block.is_none()).map(|i| i.id) }
    pub(crate) fn tool(&self) -> Option<crate::data::Tool> { self.tool_id().and_then(def).and_then(|d| d.tool) }
    /// L'outil tenu s'use ; à bout, il se brise.
    fn wear_tool(&mut self, n: u32) { self.wear_slot(self.sel, n); }
    /// Combien d'usages tient un objet : un outil selon sa matière, un arc, une aiguille ou une gourde selon « usages ».
    fn max_uses(&self, item: &str) -> Option<u32> {
        let d = def(item)?; if let Some(t) = d.tool { return Some((t.mat.dur as f64 / PROFILES[self.profile].wear).round().max(1.0) as u32); }
        (d.uses > 0).then(|| if d.drink.is_some() { d.uses } else { (d.uses as f64 / PROFILES[self.profile].wear).round().max(1.0) as u32 })
    }
    /// L'objet de la case `i` s'use de `n` ; à bout, il se brise (une gourde, elle, se vide).
    pub(crate) fn wear_slot(&mut self, i: usize, n: u32) {
        if self.creative { return; } let Some(st) = self.inv[i] else { return }; let Some(max) = self.max_uses(st.item) else { return }; let w = st.wear + n;
        if w >= max {
            if def(st.item).is_some_and(|d| d.drink.is_some()) { self.inv[i] = Some(Stack::new("waterskin", None)); self.notes.push("La gourde est vide".into()); }
            else { self.inv[i] = None; self.notes.push(format!("{} s'est brisé", item(st.item).map_or(st.item, |i| i.label))); self.sound.cbt("cbt_arme_casse"); }
        } else { self.inv[i] = Some(Stack { wear: w, ..st }); }
        self.dirty = true;
    }
    /// Usure d'un outil ou d'un bouclier, de 0 (neuf) à 1 (brisé), pour l'affichage.
    pub fn wear_of(&self, st: &Stack) -> Option<f64> {
        let d = def(st.item)?; if d.tool.is_some() || d.uses > 0 { return self.max_uses(st.item).map(|m| st.wear as f64 / m as f64); }
        d.wear.filter(|w| w.slot == crate::data::Slot::Hand).map(|w| st.wear as f64 / shield_life(w.armor, self.profile) as f64)
    }
    /// Un coup encaissé use le bouclier ; à bout, il se fend.
    fn wear_equip(&mut self, i: usize, n: u32) {
        if self.creative { return; } let Some(st) = self.equip[i] else { return }; let Some(w) = def(st.item).and_then(|d| d.wear) else { return };
        let left = st.wear + n; if left >= shield_life(w.armor, self.profile) { self.equip[i] = None; self.notes.push(format!("{} s'est fendu", item(st.item).map_or(st.item, |x| x.label))); self.sound.break_block("wood", Some("axe")); } else { self.equip[i] = Some(Stack { wear: left, ..st }); }
        self.dirty = true;
    }
    pub(crate) fn mine_step(&mut self, dt: f64, go: bool) {
        let tool = self.tool(); let v = voice(self.tool_id()); self.swing_t -= dt;
        // Dans le vide, on frappe quand même, avec n'importe quoi ; chaque coup coûte un peu d'endurance.
        if go && self.target.is_none() && self.swing_t <= 0.0 { self.swing_t = 0.3; self.sound.swing(v, 1.0); if !self.creative { self.spend(STAMINA_SWING); } }
        let Some(t) = self.target.filter(|_| go) else { self.mine_key = None; self.mine_t = 0.0; return };
        let key = (t.x, t.y, t.z);
        // la pierre ancienne d'un donjon scellé : rien n'y mord tant que son mécanisme n'est pas résolu
        if self.sealed([t.x, t.y, t.z], t.id) { if self.mine_key != Some(key) { self.mine_key = Some(key); self.notes.push(if self.aeth_chez_autrui([t.x, t.y, t.z]) { "Ce bâtiment n'est pas à vous : achetez une habitation pour l'aménager" } else { "Pierre ancienne, scellée : la pioche n'y mord pas" }.into()); } self.mine_t = 0.0; return; }
        if self.mine_key != Some(key) { self.mine_key = Some(key); self.mine_t = 0.0; self.felling = if tool.is_some_and(|t| t.kind == "hache") { find_tree(&self.world, t.x, t.y, t.z) } else { None };
            // Un arbre immense exige du métal : la hache de pierre ou de silex le travaille bloc à bloc.
            if let (Some(tr), Some(tl)) = (&self.felling, tool) { if tr.logs.len() > 60 && tl.mat.tier < 2 { self.felling = None; self.notes.push("Trop gros pour une hache de pierre : il faut du métal, ou le couper bloc à bloc".into()); } } }
        let tired = if self.winded && !self.creative { 0.5 } else { 1.0 }; // essoufflé, les coups portent moitié moins
        let skill = |s: &Self, k: usize| skill_bonus(s.skills[k]) * PROFILES[s.profile].harvest;
        // La hache sur un arbre : on entaille jusqu'à ce que tout l'arbre tombe ; plus il est grand et plus la hache est faible, plus c'est long.
        if let (Some(tr), Some(tl)) = (&self.felling, tool) {
            self.mine_need = (3.0 + tr.logs.len() as f64 * 0.12) * 3.2 / tl.mat.speed;
            self.mine_t += dt * tired * skill(self, 0); self.dig_t -= dt; let mut struck = false; if self.dig_t <= 0.0 { self.dig_t = 0.3; self.sound.dig(BLOCKS[t.id as usize].name, v); let e = self.eye; self.particules.copeaux([t.x, t.y, t.z], t.id, e); struck = true; }
            if struck && !self.creative { self.spend(STAMINA_SWING); }
            if self.mine_t >= self.mine_need { let n = self.felling.as_ref().map_or(0, |f| f.logs.len()); self.fell(t); self.mine_key = None; self.mine_t = 0.0; self.wear_tool(1 + n as u32 / 8); self.skills[0] += 3.0; }
            return;
        }
        let b = BLOCKS[t.id as usize]; let fit = tool.filter(|tl| tl.works(b.cat));
        let rate = fit.map_or(bare_rate(b.cat), |k| k.mat.speed) * tired * skill(self, if b.cat == "wood" { 0 } else { 1 }); self.mine_need = b.hardness * HARD;
        if self.creative { self.cool -= dt; if self.cool > 0.0 { return; } self.cool = 0.2; self.mine_t = 1e9; }
        self.mine_t += dt * rate; self.dig_t -= dt;
        if self.dig_t <= 0.0 && !self.creative { self.dig_t = 0.3; self.sound.dig(b.name, v); if self.mine_need > 0.25 { self.spend(STAMINA_SWING); } }
        if self.mine_t >= self.mine_need {
            if self.world.edit(t.x, t.y, t.z, 0) { self.flow.touch(t.x, t.y, t.z); self.sound.break_block(b.name, v); self.particules.eclats([t.x, t.y, t.z], t.id, if crate::blocks::is_deco(t.id) { 6 } else { 16 }); self.drop_attached(t.x, t.y, t.z); self.on_broken([t.x, t.y, t.z], t.id); self.record(vec![([t.x, t.y, t.z], t.id, self.world.get(t.x, t.y, t.z).unwrap_or(0))]); if !self.creative { self.drops(b, t, fit); } self.dirty = true;
                if tool.is_some() && self.mine_need > 0.25 { self.wear_tool(1); } if b.cat == "rock" || b.cat == "wood" { self.skills[if b.cat == "wood" { 0 } else { 1 }] += 1.0; } }
            self.mine_key = None; self.mine_t = 0.0;
        }
    }
    /// Ce que rend un bloc cassé : son objet (la roche, seulement à la bonne pioche), les baies du buisson, parfois fibre, graines ou silex.
    fn drops(&mut self, b: Block, t: Target, fit: Option<crate::data::Tool>) {
        if needs_tool(b.cat) && fit.is_none() { self.notes.push("Sans pioche, la pierre s'effrite sans rien donner".into()); return; }
        if b.name.ends_with("_ore") { if let Some(tl) = fit { if tl.mat.tier < ore_tier(b.name) { self.notes.push(format!("Cette pioche est trop tendre pour ce minerai : il faut au moins du cuivre")); return; } } }
        // Le gravier rend son silex à la place de lui-même, pas en plus.
        // Ce que rend le bloc tombe au sol, au milieu de sa case : on le ramasse en passant dessus.
        let at = [t.x as f64 + 0.5, t.y as f64 + 0.35, t.z as f64 + 0.5];
        if b.name == "gravel" { let flint = hash_float(t.x * 7, t.y, t.z * 13 + (self.elapsed * 61.0) as i32, 77) < 0.2; self.spill(if flint { "flint" } else { "gravel" }, 1, at); return; }
        if let Some(d) = b.drop { if d != "air" { self.spill(d, 1, at); } } if let Some((d, n)) = bonus_drop(b.name) { self.spill(d, n, at); }
        let kind = fit.map(|t| t.kind).or(self.tool().map(|t| t.kind));
        for (k, (d, p)) in grass_drops(b.name).iter().enumerate() {
            let p = if *d == "fiber" && matches!(kind, Some("couteau") | Some("faucille")) { 1.0 } else if *d == "seeds" && kind == Some("faucille") { 0.6 } else { *p }; // au couteau, l'herbe donne toujours sa fibre
            if hash_float(t.x * 7 + k as i32, t.y, t.z * 13 + (self.elapsed * 61.0) as i32, 77) < p { self.spill(d, 1, at); }
        }
        if b.name == "wheat_3" && kind == Some("faucille") { self.spill("wheat", 1, at); }
    }
    /// Le tronc au-dessus de l'entaille tombe, le feuillage disparaît, le pied de l'arbre reste en place ; des branches tombent avec.
    pub(crate) fn fell(&mut self, t: Target) {
        let Some(tree) = self.felling.take() else { return }; let at = |s: &Self, p: (i32, i32, i32)| s.world.get(p.0, p.1, p.2).unwrap_or(0);
        let logs: Vec<((i32, i32, i32), crate::blocks::Id)> = tree.logs.iter().filter(|p| p.1 >= t.y).map(|p| (*p, log_of(at(self, *p)))).collect();
        let leaf_id = tree.leaves.first().map_or(0, |p| at(self, *p)); let drop = BLOCKS[t.id as usize].drop.unwrap_or("oak_log");
        let edits: Vec<_> = logs.iter().map(|(p, _)| (p.0, p.1, p.2, 0)).chain(tree.leaves.iter().map(|p| (p.0, p.1, p.2, 0))).collect(); self.world.edit_many(&edits);
        self.falling = Some(Fall::new(&logs, &tree.leaves, leaf_id, (t.x, t.y, t.z), self.player.p, (t.x * 31 + t.z) as u32)); self.fall_serial += 1;
        for p in logs.iter().map(|l| l.0).chain(tree.leaves.iter().copied()) { self.drop_attached(p.0, p.1, p.2); self.flow.touch(p.0, p.1, p.2); }
        if !self.creative { self.add_item(drop, logs.len().min(99) as u32); self.add_item("stick", (tree.leaves.len() / 40).clamp(1, 8) as u32); }
        self.sound.tree_crack(); self.dirty = true;
    }

    // ------------------------------------------------------------------ chasse
    /// L'animal sous le réticule, s'il est plus près que le bloc visé et à portée de l'arme.
    pub(crate) fn aim_prey(&self, o: [f64; 3], d: [f64; 3], block_t: f64) -> Option<crate::session::Prey> {
        use crate::session::Prey;
        let head = self.player.eye(); let reach = self.tool().map_or(REACH, |t| t.reach()); let mut best: Option<(f64, Prey)> = None;
        let mut consider = |t: Option<f64>, p: Prey| { if let Some(t) = t { let q = [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t]; let r = ((q[0] - head[0]).powi(2) + (q[1] - head[1]).powi(2) + (q[2] - head[2]).powi(2)).sqrt();
            if t < block_t && r <= reach && best.is_none_or(|b| t < b.0) { best = Some((t, p)); } } };
        for (k, dr) in self.fauna.deer.iter().enumerate() { consider(ray_box(o, d, dr.p, 0.55, 1.6), Prey::Deer(k)); }
        for (k, c) in self.wild.all.iter().enumerate() { let Some((hw, h)) = crate::outdoors::wild_box(c.kind) else { continue }; consider(ray_box(o, d, c.p, hw, h), Prey::Wild(k)); }
        for (k, f) in self.horde.foes.iter().enumerate() { if f.dead > 0.0 { continue; } let s = &crate::hostile::bestiary().species[f.sp]; let (hw, h) = crate::hostile::foe_box(s.body, s.size); consider(ray_box(o, d, f.p, hw, h), Prey::Foe(k)); }
        best.map(|b| b.1)
    }
    /// Un coup porté à l'animal visé, selon l'arme ; épuisé, on frappe moitié moins fort. Au couteau, le dépeçage rend davantage.
    /// Le bouclier porté au bras, s'il y en a un.
    pub fn shield(&self) -> Option<Stack> { self.equip[SLOTS.iter().position(|s| s.0 == crate::data::Slot::Hand).unwrap_or(5)] }
    /// L'objet en main se pose-t-il (un bloc) ? Alors le clic droit pose au lieu de lever la garde.
    pub fn held_places(&self) -> bool { self.inv[self.sel].is_some_and(|st| crate::blocks::by_name(st.item).is_some()) }
    /// Une attaque venue de `from` contre la garde : parée (rien), bloquée en partie, ou entière. Rend les dégâts qui passent.
    pub(crate) fn block(&mut self, from: [f64; 3], n: f64) -> f64 {
        let Some(sh) = self.shield() else { return n }; if self.guard_t < 0.0 { return n; }
        let (dx, dz) = (from[0] - self.player.p[0], from[2] - self.player.p[2]); let d = dx.hypot(dz).max(0.01);
        if (dx * self.look[0] + dz * self.look[2]) / d / self.look[0].hypot(self.look[2]).max(0.01) < 0.05 { return n; } // de côté ou de dos : la garde ne couvre pas
        if sh.item == "ether_shield" { return self.ether_block(from, n); }
        let armor = def(sh.item).and_then(|d| d.wear).map_or(0.0, |w| w.armor); self.wear_equip(SLOTS.iter().position(|s| s.0 == crate::data::Slot::Hand).unwrap_or(5), 1);
        if self.guard_t <= self.parry_t() { if let Some(k) = self.wild.nearest(from) { self.wild.stagger(k, self.player.p, 2.0); } if let Some(k) = self.horde.nearest(from) { self.horde.stagger(k, self.player.p, 2.2); } self.notes.push("Parade parfaite ! Ripostez !".into()); self.sound.cbt("cbt_parade_parfaite"); self.combat.parade_parfaite(); self.skills[2] += 0.5; return 0.0; }
        let stop = block_share(armor); let cost = n * stop * 0.8; let ok = self.creative || self.stamina >= cost; if !self.creative { self.spend(cost); }
        self.sound.cbt(match sh.item { "wooden_shield" => "cbt_bloc_bois", "steel_shield" => "cbt_bloc_acier", _ => "cbt_bloc_fer" }); n * (1.0 - if ok { stop } else { stop * 0.4 })
    }
    /// Le Bouclier d'Éther : sa parade parfaite est plus courte (un quart de seconde) mais fait chanceler l'assaillant,
    /// rend de l'Éther et ouvre une contre-attaque (le coup suivant, dans la seconde et demie, porte moitié plus) ; il ne
    /// s'use pas : il bloque presque tout en buvant l'Éther ; s'il n'en reste pas assez, il se rompt (surcharge) et ne protège
    /// plus pendant cinq secondes.
    fn ether_block(&mut self, from: [f64; 3], n: f64) -> f64 {
        if self.elapsed < self.aeth.ether_rompu { return n; }
        if self.guard_t <= 0.25 + self.prog.parry() {
            if let Some(k) = self.wild.nearest(from) { self.wild.stagger(k, self.player.p, 3.0); } if let Some(k) = self.horde.nearest(from) { self.horde.stagger(k, self.player.p, 3.0); }
            self.aeth.ether = (self.aeth.ether + 6.0).min(crate::infiltration::ETHER_MAX); self.aeth.riposte = self.elapsed + 1.5; self.camp.flags.insert("aeth_parade".into());
            self.notes.push("Parade parfaite ! Le halo renvoie le coup ; l'Éther vous revient. Contre-attaquez !".into()); self.combat.parade_parfaite(); self.sound.cbt("cbt_parade_ether"); self.skills[2] += 0.6; return 0.0; }
        let cost = n * 0.9; self.sound.cbt("cbt_bloc_ether");
        if self.creative || self.aeth.ether >= cost { if !self.creative { self.aeth.ether -= cost; } return n * 0.1; }
        self.aeth.ether = 0.0; self.aeth.ether_rompu = self.elapsed + 5.0; self.sound.cbt("cbt_surcharge_ether"); self.notes.push("Surcharge ! Le Bouclier d'Éther se rompt : cinq secondes sans protection.".into()); n
    }
    /// Le coup `coup` arrive sur `prey` (au moment où l'arme la traverse, voir `combat`) : dégâts selon l'arme, le coup, la
    /// compétence, la riposte ouverte ; le coup de grâce sur une créature sonnée ; son, butin, usure.
    pub(crate) fn attack_on(&mut self, prey: crate::session::Prey, coup: &crate::combat::Coup) {
        use crate::session::Prey; let heavy = self.combat.lourd;
        let tool = self.tool_id(); let (mut dmg, _) = weapon(tool);
        dmg *= skill_bonus(self.skills[2]) * self.prog.melee() * coup.degats * if heavy { self.prog.heavy() } else { 1.0 };
        // la riposte : après une esquive ou une parade parfaite (ou la parade du Bouclier d'Éther), le premier coup porte moitié plus
        let riposte = self.elapsed < self.aeth.riposte || self.combat.riposte > 0.0;
        if riposte { dmg *= 1.5; self.aeth.riposte = 0.0; self.combat.riposte = 0.0; self.notes.push("Contre-attaque !".into()); self.sound.cbt("cbt_riposte"); }
        if self.combat.faible { dmg *= 0.5; }
        let k_arme = self.tool().map_or("", |t| t.kind); let tranche = crate::audio::tranchant(k_arme);
        let me = self.player.p; let knife = self.tool().is_some_and(|t| t.kind == "couteau");
        let spot = match prey { Prey::Deer(k) => self.fauna.deer[k].p, Prey::Wild(k) => self.wild.all[k].p, Prey::Foe(k) => self.horde.foes[k].p };
        // Une créature hostile : son butin tombe par la session quand elle meurt.
        if let Prey::Foe(k) = prey { self.sound.impact(spot, crate::hostile::cible_sonore(&crate::hostile::bestiary().species[self.horde.foes[k].sp]), tranche); let kind = self.tool().map_or("", |t| t.kind);
            // Frapper par surprise une créature qui ne vous a pas repéré : le coup porte triple (double sur un boss) ; accroupi, on
            // l'abat net si ce n'est pas un boss (l'assassinat, après s'être approché à pas de loup).
            let mut dmg = dmg; if let Some(boss) = self.horde.unaware(k).or(self.combat.surprise.iter().find(|x| x.0 == k).map(|x| x.1)) { if self.player.crouch && !boss { dmg = 1.0e4; self.notes.push("Assassinat !".into()); } else { dmg *= if boss { SNEAK_BOSS } else { SNEAK_MUL }; self.notes.push(format!("Coup en traître ! ×{}", if boss { SNEAK_BOSS } else { SNEAK_MUL })); } }
            // le coup de grâce : une créature sonnée (son équilibre rompu, ou la garde d'un boss brisée) reçoit un coup terrible
            let grace = self.horde.sonnee(k) && dmg < 1.0e4; if grace { dmg *= if crate::hostile::bestiary().species[self.horde.foes[k].sp].boss { 1.6 } else { 3.0 }; self.horde.grace(k); self.notes.push("Coup de grâce !".into()); self.combat.grace(spot); self.sound.cbt("cbt_riposte"); }
            if heavy { self.horde.stagger(k, me, 1.0); } let mort = self.horde.strike(k, dmg, me, kind, heavy);
            if !mort && (self.horde.ebranler(k, coup.equilibre * if riposte { 1.8 } else { 1.0 }, me) || riposte) { if riposte { self.horde.stagger(k, me, 1.2); } self.notes.push("Il vacille !".into()); }
            self.wear_tool(1); self.skills[2] += 0.5; return; }
        let (loot, extra): (&[(&str, u32)], &[(&str, u32)]) = match prey {
            Prey::Deer(k) => { let at = self.fauna.deer[k].p; self.sound.impact(at, "chair", tranche); let close = (at[0] - me[0]).hypot(at[2] - me[2]) < 2.4;
                if self.fauna.strike(k, dmg, me) { (DEER_LOOT, DEER_KNIFE) } else { if close && hash_float((self.elapsed * 977.0) as i32, k as i32, self.seed, 13) < 0.3 { self.harm(6.0, "La ruade d'un cerf", true); } (&[], &[]) } }
            Prey::Wild(k) => { let at = self.wild.all[k].p; if self.wild.all[k].kind != crate::wild::Kind::Wolf { self.sound.impact(at, "chair", tranche); } /* le loup a son propre son de coup */ if heavy || riposte { self.wild.stagger(k, me, 1.2); } match self.wild.strike(k, dmg, me) { Some(crate::wild::Kind::Fox) => (FOX_LOOT, FOX_KNIFE), Some(crate::wild::Kind::Hare) => (HARE_LOOT, HARE_KNIFE), Some(crate::wild::Kind::Wolf) => (WOLF_LOOT, &[("fur", 1)]), Some(crate::wild::Kind::Boar) => (BOAR_LOOT, &[("raw_meat", 1), ("leather", 1)]), Some(crate::wild::Kind::Bear) => (BEAR_LOOT, &[("raw_hide", 1)]), Some(crate::wild::Kind::Ibex) => (IBEX_LOOT, &[("raw_meat", 1)]), Some(crate::wild::Kind::Lizard) => (LIZARD_LOOT, &[]), Some(crate::wild::Kind::Fish) => (&[("mackerel", 1)], &[]), Some(crate::wild::Kind::Reef) => (&[("sea_bream", 1)], &[]), Some(crate::wild::Kind::Crab) => (&[("raw_meat", 1), ("shell", 1)], &[]), Some(crate::wild::Kind::Shark) => (&[("raw_meat", 3), ("shark_tooth", 2)], &[("raw_hide", 1)]), Some(k @ (crate::wild::Kind::Cow | crate::wild::Kind::Sheep | crate::wild::Kind::Pig | crate::wild::Kind::Horse | crate::wild::Kind::Chicken)) => (crate::outdoors::wild_loot(k), &[("raw_meat", 1)]), _ => (&[], &[]) } }
            Prey::Foe(_) => (&[], &[]),
        };
        self.wear_tool(1);
        if !loot.is_empty() && !self.creative {
            let mut got: Vec<(&str, u32)> = loot.to_vec(); if knife { for (id, n) in extra { if let Some(g) = got.iter_mut().find(|g| g.0 == *id) { g.1 += n; } else { got.push((id, *n)); } } }
            // La dépouille tombe au sol, là où la bête est tombée.
            for (id, n) in got { self.spill(id, n, [spot[0], spot[1] + 0.5, spot[2]]); } self.skills[2] += 2.0; self.dirty = true;
        }
    }

    // ------------------------------------------------------------------ clic droit
    /// Tout ce que fait le clic droit avant de poser un bloc : ramasser, cueillir, ouvrir un coffre, dormir, nourrir un feu,
    /// labourer, semer, remplir une gourde, manger, boire, se soigner. Vrai si le clic a servi.
    pub(crate) fn interact(&mut self) -> bool {
        if self.camp_interact() { return true; } // Eldran, le prisme de mémoire
        if self.outdoor_use() { return true; } // l'arc tire, la canne lance ou ferre
        if self.tend() { return true; } // traire, tondre, apprivoiser, seller, monter
        if self.greet() { return true; } // on parle aux villageois
        let held = self.inv[self.sel]; let hd = held.and_then(|s| def(s.item));
        if let Some(r) = self.boat_click() { return r; } if let Some(r) = self.flyer_click() { return r; } // la machine volante // une barque : la poser, y monter, la ranger
        if held.is_some_and(|s| s.item == "treasure_map") { return self.read_treasure_map(); } // la carte au trésor se lit
        // Un œuf d'apparition : la créature naît sur le bloc visé (dans l'eau pour les bêtes de mer).
        if let (Some(st), Some(t)) = (held, self.target) { if st.item.starts_with("egg_") {
            if self.use_t > 0.0 { return true; } let wet = crate::blocks::is_water(t.id); let p = [t.x as f64 + 0.5, (t.y + if wet { 0 } else { 1 }) as f64, t.z as f64 + 0.5];
            if let Some(name) = self.hatch(st.item, p) { self.consume_held(); self.notes.push(format!("Apparition : {name}")); self.anim.trigger(); self.use_t = 0.3; } return true; } }
        if let Some(t) = self.target {
            let h = self.player.eye(); let near = ((t.x as f64 + 0.5 - h[0]).powi(2) + (t.y as f64 + 0.5 - h[1]).powi(2) + (t.z as f64 + 0.5 - h[2]).powi(2)).sqrt() <= 4.5;
            let name = BLOCKS[t.id as usize].name; let p = [t.x, t.y, t.z];
            if near {
                if self.use_t > 0.0 && (pickup(name).is_some() || harvest(name).is_some()) { return true; }
                if let Some((id, n)) = pickup(name) { if self.world.edit(t.x, t.y, t.z, 0) { self.add_item(id, n); self.sound.place(name); self.anim.trigger(); self.use_t = 0.3; self.dirty = true; } return true; }
                if let Some((id, n, bare)) = harvest(name) { if let Some(b) = by_name(bare) { if self.world.edit(t.x, t.y, t.z, b) { self.add_item(id, n); self.regrow.push((p, self.hours)); self.sound.place(name); self.anim.trigger(); self.use_t = 0.4; self.dirty = true; } } return true; }
                // Mécanismes : le levier bascule, le bloc à pousser glisse d'une case (accroupi, on pose contre eux).
                if !self.player.crouch && self.use_t <= 0.0 && (self.lever_at(p) || self.push_at(p) || self.turn_statue_at(p) || self.idol_at(p)) { self.use_t = 0.3; self.anim.trigger(); return true; }
                // Porte et trappe : clic droit pour ouvrir ou fermer (accroupi, on pose contre elles).
                if let Some(si) = crate::shapes::info(t.id).filter(|i| matches!(i.kind, crate::shapes::Kind::Door | crate::shapes::Kind::Trapdoor | crate::shapes::Kind::Shutter)) { if !self.player.crouch {
                    if self.use_t > 0.0 { return true; } self.toggle(p, si); self.use_t = 0.25; return true; } }
                // la grille d'une porte fortifiée : la herse se baisse ou se lève
                if name.starts_with("iron_bars") && !self.player.crouch && self.use_t <= 0.0 && self.portcullis_at(p) { self.use_t = 0.5; return true; }
                // Le mobilier : s'asseoir, ranger, poser un objet sur une étagère ou une table (accroupi, on pose un bloc contre lui).
                // le panneau d'une habitation à vendre, dans la capitale d'Aethéria : son prix, l'achat
                if name.starts_with("signpost") && !self.player.crouch && self.use_t <= 0.0 && self.aeth_panneau(p) { self.use_t = 0.3; return true; }
                if !self.player.crouch && crate::mobilier::furniture_like(t.id) { if self.use_t > 0.0 { return true; } if self.furniture_at(p, t.id) { self.use_t = 0.25; self.anim.trigger(); return true; } }
                if is_chest(t.id) && !self.player.crouch { self.open_chest(p); return true; }
                // Un atelier : son interface, ses recettes, son geste.
                if let Some(st) = station_of(t.id) { if !self.player.crouch && (st != Station::Fire || !held.is_some_and(|s| matches!(s.item, "torch" | "flint" | "fire_drill") || hd.is_some_and(|d| d.fuel > 0.0))) {
                    self.at_station = Some((st, p)); self.inv_open = true; self.chest = None; self.chest2 = None; self.book.page = 0; self.book.cat = 0; self.sound.place(BLOCKS[t.id as usize].name); return true; } }
                if (crate::shapes::is_bed(t.id) || t.id == B::BEDROLL) && !self.player.crouch { self.sleep(p, t.id); return true; }
                // Nourrir un feu : bois, bâtons, charbon ; un feu éteint se rallume.
                // Allumer : la torche prend à coup sûr, le silex et l'archet à feu au bout de quelques essais ; sans bois, rien ne prend.
                if t.id == B::CAMPFIRE_OUT && held.is_some_and(|s| matches!(s.item, "torch" | "flint" | "fire_drill")) {
                    if self.use_t > 0.0 { return true; } let it = held.unwrap().item; self.use_t = if it == "torch" { 0.3 } else { 0.55 }; self.anim.trigger();
                    if self.fires.get(&p).is_none_or(|f| *f <= 0.0) { self.notes.push("Il n'y a plus de bois : ajoutez-en avant d'allumer".into()); return true; }
                    let chance = match it { "torch" => 1.0, "flint" => 0.4, _ => 0.3 } * (1.0 - 0.5 * self.weather.state.rain.min(1.0));
                    self.sound.place("flint"); if it == "fire_drill" { self.wear_slot(self.sel, 1); } if !self.creative && hash_float((self.elapsed * 397.0) as i32, p[0] ^ p[2], self.seed, 23) >= chance { self.notes.push(if it == "torch" { "Le feu ne prend pas sous cette pluie" } else { "Des étincelles... encore" }.into()); return true; }
                    self.world.edit(t.x, t.y, t.z, B::CAMPFIRE); self.sound.place("campfire"); self.notes.push("Le feu prend".into()); self.dirty = true; return true;
                }
                if (t.id == B::CAMPFIRE || t.id == B::CAMPFIRE_OUT) && hd.is_some_and(|d| d.fuel > 0.0 && d.block.is_none_or(|b| !is_deco(b))) {
                    if self.use_t > 0.0 { return true; } let d = hd.unwrap(); let add = d.fuel * FUEL_SCALE; *self.fires.entry(p).or_insert(0.0) += add;
                    if t.id == B::CAMPFIRE_OUT { self.notes.push("Bois ajouté : allumez le feu (silex, torche ou archet à feu)".into()); }
                    self.consume_held(); self.use_t = 0.3; self.sound.place("campfire"); return true;
                }
                // La houe laboure l'herbe et la terre ; les graines se sèment sur la terre labourée.
                if hd.and_then(|d| d.tool).is_some_and(|tl| tl.kind == "houe") && matches!(t.id, B::GRASS | B::GRASS_DEEP | B::DIRT | B::FOREST_SOIL | B::MOOR_GRASS | B::STEPPE_GRASS) && self.world.get(t.x, t.y + 1, t.z).is_some_and(|b| b == 0 || (is_deco(b) && !is_solid(b))) {
                    if self.use_t > 0.0 { return true; } self.world.edit(t.x, t.y + 1, t.z, 0); self.world.edit(t.x, t.y, t.z, B::FARMLAND); self.wear_tool(1); self.use_t = 0.3; self.sound.dig("dirt", Some("pickaxe")); self.anim.trigger(); self.dirty = true; return true;
                }
                // Semer : graines de blé, carotte ou pomme de terre, sur une terre labourée.
                if let Some(first) = held.and_then(|s| sow(s.item)).filter(|_| t.id == B::FARMLAND && self.world.get(t.x, t.y + 1, t.z) == Some(0)) {
                    if self.use_t > 0.0 { return true; } self.world.edit(t.x, t.y + 1, t.z, first); self.crops.push(([t.x, t.y + 1, t.z], self.hours)); self.consume_held(); self.use_t = 0.25; self.sound.place("tall_grass"); self.anim.trigger(); return true;
                }
            }
        }
        if self.use_t > 0.0 { return hd.is_some_and(|d| d.food.is_some() || d.drink.is_some() || d.heal > 0.0 || d.id == "waterskin"); }
        // Manger ce qu'on tient. Accroupi, le champignon se pose au lieu d'être mangé.
        if let (Some(st), Some(f)) = (held, hd.and_then(|d| d.food)) {
            let block = hd.is_some_and(|d| d.block.is_some()); if block && self.player.crouch { return false; }
            if self.vit[1] >= 99.0 && f.health >= 0.0 { if block { return false; } self.use_t = 1.5; self.notes.push("Vous n'avez plus faim".into()); return true; }
            let k = skill_bonus(self.skills[4]); self.vit[1] = (self.vit[1] + f.hunger * k).min(100.0); self.vit[2] = (self.vit[2] + f.thirst).clamp(0.0, 100.0);
            let risk = hd.map_or(0.0, |d| d.risk); if f.health < 0.0 || (risk > 0.0 && hash_float((self.elapsed * 331.0) as i32, 5, self.seed, 17) < risk) { self.harm(f.health.abs().max(3.0), "Une nourriture avariée", false); self.notes.push(format!("{} ne vous réussit pas", item(st.item).map_or("Ce repas", |i| i.label))); } else { self.vit[0] = (self.vit[0] + f.health).min(100.0); }
            self.consume_held(); if st.item == "milk_bucket" { self.add_item("bucket", 1); } // le seau vidé revient
            self.use_t = 0.7; self.anim.trigger(); self.sound.action(if st.item == "milk_bucket" { "surv_boire" } else if ["stew", "soup", "cooked", "meat", "fish", "cheese", "mushroom", "honey", "porridge", "egg"].iter().any(|k| st.item.contains(k)) { "surv_manger_mou" } else { "surv_manger_croquant" }); self.gain(1); return true;
        }
        // Boire à la gourde : l'eau brute peut rendre malade ; la gourde se vide.
        if let (Some(_), Some((q, safe))) = (held, hd.and_then(|d| d.drink)) {
            self.vit[2] = (self.vit[2] + q).min(100.0); if !safe && hash_float((self.elapsed * 211.0) as i32, 9, self.seed, 19) < 0.3 { self.harm(5.0, "Une eau non bouillie", false); self.notes.push("Cette eau n'était pas saine : faites-la bouillir au feu".into()); }
            self.wear_slot(self.sel, 1); self.use_t = 0.7; self.sound.action("surv_boire"); self.anim.trigger(); self.gain(2); self.dirty = true; return true;
        }
        if let Some(d) = hd.filter(|d| d.heal > 0.0) { if self.vit[0] >= 100.0 { return true; } self.vit[0] = (self.vit[0] + d.heal).min(100.0); self.consume_held(); self.sound.action("surv_bandage"); self.use_t = 1.0; self.gain(0); self.notes.push("Blessure pansée".into()); return true; }
        if hd.is_some_and(|d| d.block.is_some()) || self.creative { return false; }
        // Les mains libres ou un outil : on boit dans la mare ou le ruisseau visés ; la gourde vide s'y remplit.
        let (e, f) = (self.player.eye(), self.look); let mut t = 0.0;
        while t < 3.5 { let q = [e[0] + f[0] * t, e[1] + f[1] * t, e[2] + f[2] * t]; match self.world.get(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32) {
            Some(b) if is_water(b) => {
                if held.is_some_and(|s| s.item == "waterskin") { self.inv[self.sel] = Some(Stack::new("waterskin_raw", None)); self.sound.action("surv_remplir"); self.use_t = 0.6; self.notes.push("Gourde remplie : faites-la bouillir au feu de camp pour boire sans risque".into()); self.dirty = true; return true; }
                // Une eau dormante peut rendre malade ; celle qui court est sûre.
                let still = b == B::WATER && self.gen.column(q[0], q[2]).still;
                self.vit[2] = (self.vit[2] + 15.0).min(100.0); self.use_t = 0.6; self.sound.splash(0.12); self.sound.action("surv_boire"); self.anim.trigger(); self.gain(2);
                if still && hash_float((self.elapsed * 97.0) as i32, 3, self.seed, 23) < 0.12 { self.harm(4.0, "Une eau stagnante", false); self.notes.push("Cette eau dormante n'était pas saine".into()); }
                return true; }
            Some(b) if is_solid(b) => return false, None => return false, _ => {} } t += 0.1; }
        false
    }
    pub(crate) fn consume_held(&mut self) { if self.creative { return; } if let Some(st) = self.inv[self.sel] { let n = st.n.unwrap_or(1).saturating_sub(1); self.inv[self.sel] = if n == 0 { None } else { Some(Stack { n: Some(n), ..st }) }; self.dirty = true; } }
    /// Un besoin vient de changer : son icône se montre un moment (0 vie, 1 faim, 2 soif, 3 endurance, 4 chaleur, 5 fatigue).
    pub fn gain(&mut self, k: usize) { self.last_gain[k] = self.elapsed; }
    /// Ce qui se passe quand un bloc est posé : un feu commence à brûler, un coffre s'ouvre à vide.
    pub fn on_placed(&mut self, p: [i32; 3], id: Id) {
        // Un feu de camp se pose éteint, avec sa première brassée de bois : il faut l'allumer.
        if id == B::CAMPFIRE { self.world.edit(p[0], p[1], p[2], B::CAMPFIRE_OUT); self.fires.insert(p, FIRE_START); self.notes.push("Feu de camp posé : allumez-le d'un clic droit avec un silex, une torche ou un archet à feu".into()); }
        if is_chest_shut(id) && !is_ether_chest(id) { self.chests.insert(p, vec![None; CHEST_SIZE]); }
        if is_ether_chest(id) { self.chests.entry(RESERVE_ETHER).or_insert_with(|| vec![None; CHEST_SIZE]); }
        if is_chest_shut(id) && self.chest_pair(p).is_some() { self.notes.push("Deux coffres côte à côte : un grand coffre".into()); }
    }
    /// Un bloc vient d'être cassé : un coffre rend son contenu, un feu s'éteint pour de bon, une culture est arrachée.
    /// Ouvre ou ferme une porte (ses deux moitiés) ou une trappe (qui se relève du côté opposé à celui d'où on l'a posée).
    fn toggle(&mut self, p: [i32; 3], si: crate::shapes::Info) {
        use crate::shapes::{variant, Kind};
        let open = !si.open; let mut edits = Vec::new();
        if si.kind == Kind::Door {
            let low = if si.upper { [p[0], p[1] - 1, p[2]] } else { p }; edits.push((low[0], low[1], low[2], variant(si.base, si.facing, false, open, false)));
            if self.world.get(low[0], low[1] + 1, low[2]).and_then(crate::shapes::info).is_some_and(|i| i.kind == Kind::Door) { edits.push((low[0], low[1] + 1, low[2], variant(si.base, si.facing, false, open, true))); }
        } else if si.kind == Kind::Shutter { edits.push((p[0], p[1], p[2], variant(si.base, si.facing, false, open, false))); } else { /* la trappe garde le sens dans lequel on l'a posée : elle se relève toujours du même côté, d'où qu'on clique */ edits.push((p[0], p[1], p[2], variant(si.base, (si.facing + 2) % 4, false, open, false))); }
        if si.kind == Kind::Door { let low = [edits[0].0, edits[0].1, edits[0].2]; self.battant(low, true, edits.len() > 1, si.facing, si.open, &edits); self.sound.door([low[0] as f64 + 0.5, low[1] as f64 + 1.0, low[2] as f64 + 0.5], open); }
        else { self.world.edit_many(&edits); self.sound.place("planks"); }
        self.anim.trigger(); self.dirty = true;
    }
    /// Un battant change d'état : le monde prend tout de suite l'état d'arrivée, la case quitte le maillage, la pièce mobile
    /// fait le mouvement (`battants`). Un battant déjà en route repart d'où il en est.
    pub(crate) fn battant(&mut self, p: [i32; 3], porte: bool, haut: bool, facing: u8, etait_ouvert: bool, edits: &[(i32, i32, i32, Id)]) {
        let avant = self.world.get(p[0], p[1], p[2]).unwrap_or(0); let (bois, leg) = (crate::bois::de(avant) as u8, crate::blocks::is_legendary_chest(avant)); let cote = if porte { 0 } else { self.chest_side_at(p).1 }; let eth = crate::blocks::is_ether_chest(avant);
        let mut de = if etait_ouvert { 1.0 } else { 0.0 };
        if let Some(k) = self.battants.iter().position(|b| b.p == p) { let b = self.battants.remove(k); if b.t < b.duree() { de = b.ouverture(); } if !b.rendu { for c in b.cases() { crate::battants::montrer(c); } } }
        let b = crate::battants::Battant { p, porte, haut, facing, de, a: 1.0 - if etait_ouvert { 1.0 } else { 0.0 }, t: 0.0, rendu: false, bois, leg, eth, cote };
        for c in b.cases() { crate::battants::cacher(c); } self.world.edit_many(edits); self.battants.push(b);
    }
    /// Le mouvement avance ; arrivé, la case revient au maillage (on la remaille), la pièce tient encore un instant.
    pub(crate) fn battants_tick(&mut self, dt: f64) {
        if self.battants.is_empty() { return; }
        let mut remailler = Vec::new();
        for b in self.battants.iter_mut() { b.t += dt; if !b.rendu && b.t >= b.duree() { b.rendu = true; for c in b.cases() { crate::battants::montrer(c); if let Some(id) = self.world.get(c[0], c[1], c[2]) { remailler.push((c[0], c[1], c[2], id)); } } } }
        if !remailler.is_empty() { self.world.edit_many(&remailler); }
        self.battants.retain(|b| !b.fini());
    }
    /// Cette case est-elle retirée du maillage par un battant de cette partie (en mouvement, pas encore remaillé) ?
    pub fn en_mouvement(&self, p: [i32; 3]) -> bool { self.battants.iter().any(|b| !b.rendu && b.cases().contains(&p)) }
    pub(crate) fn battants_draws(&self, md: &crate::actors::Models) -> Vec<crate::actors::Draw> {
        self.battants.iter().flat_map(|b| b.pieces()).map(|(n, m)| crate::actors::Draw { m, r: md.part(n), view: false, local: true, hero: false, dynamic: false, hurt: 0.0 }).collect()
    }
    /// Le sens où un coffre se montre : celui de son nom, ou tourné vers l'espace libre (même règle que le mailleur).
    /// Ouvre ou ferme, avec son mouvement, la porte ou le coffre de cette case, sans rien d'autre (ni sac ni inventaire) :
    /// pour les scènes et les essais.
    pub fn basculer(&mut self, p: [i32; 3]) -> bool {
        let Some(id) = self.world.get(p[0], p[1], p[2]) else { return false };
        if let Some(si) = crate::shapes::info(id).filter(|i| i.kind == crate::shapes::Kind::Door) { self.toggle(p, si); return true; }
        if is_chest(id) { let f = self.chest_facing_at(p, id); self.battant(p, false, false, f, !is_chest_shut(id), &[(p[0], p[1], p[2], chest_flip(id))]); self.sound.chest([p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5], is_chest_shut(id)); return true; }
        false
    }
    /// Le butin d'un boss tombé : un coffre légendaire apparaît là où il est tombé (la première case libre posée sur du
    /// plein, au plus près), sa serrure tournée vers le joueur, le butin rangé dedans. `false` s'il n'y a pas de place
    /// (le butin tombe alors au sol).
    pub(crate) fn coffre_legendaire(&mut self, p: [f64; 3], butin: &[(&'static str, u32)]) -> Option<[i32; 3]> {
        let (x0, y0, z0) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
        // une case vide posée sur du plein, deux de haut pour qu'on la voie ; jamais dans un passage d'une case (il ne doit
        // barrer aucun chemin) ni sous les pieds du joueur ; de préférence contre une paroi
        let plein = |s: &Self, x: i32, y: i32, z: i32| s.world.get(x, y, z).is_none_or(is_solid);
        let libre = |s: &Self, x: i32, y: i32, z: i32, contre: bool| {
            if s.world.get(x, y, z) != Some(0) || !s.world.get(x, y - 1, z).is_some_and(is_solid) { return false; }
            let me = s.player.p; if me[0].floor() as i32 == x && me[2].floor() as i32 == z && (me[1].floor() as i32 - y).abs() <= 1 { return false; }
            let (a, b, c, d) = (plein(s, x + 1, y, z), plein(s, x - 1, y, z), plein(s, x, y, z + 1), plein(s, x, y, z - 1));
            !((a && b) || (c && d)) && (!contre || a || b || c || d) };
        let mut c = None;
        'r: for contre in [true, false] { for r in 0..=5i32 { for dy in [0, 1, -1, 2, -2] { for dx in -r..=r { for dz in -r..=r { if dx.abs().max(dz.abs()) != r { continue; } if libre(self, x0 + dx, y0 + dy, z0 + dz, contre) { c = Some([x0 + dx, y0 + dy, z0 + dz]); break 'r; } } } } } }
        let c = c?; let me = self.player.p; let (dx, dz) = (me[0] - (c[0] as f64 + 0.5), me[2] - (c[2] as f64 + 0.5));
        // la serrure regarde le joueur : sens 0 vers -z, 1 vers -x, 2 vers +z, 3 vers +x
        let f = if dx.abs() > dz.abs() { if dx < 0.0 { 1 } else { 3 } } else if dz < 0.0 { 0 } else { 2 };
        let id = by_name(&if f == 0 { "legendary_chest".to_string() } else { format!("legendary_chest@{f}") })?;
        let mut v: Vec<Option<Stack>> = vec![None; CHEST_SIZE];
        for (k, (item, n)) in butin.iter().enumerate().take(CHEST_SIZE) { let stack = crate::data::def(item).map_or(64, |d| d.stack.max(1)); v[k] = Some(Stack::new(item, if stack > 1 || *n > 1 { Some(*n) } else { None })); }
        self.world.edit(c[0], c[1], c[2], id); self.chests.insert(c, v); self.dirty = true;
        self.sound.legendaire([c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5], true); self.notes.push("Un coffre légendaire est apparu : le butin est dedans.".into());
        Some(c)
    }
    /// Le sens où se montre le coffre de cette case (pour les essais).
    pub fn chest_facing(&self, x: i32, y: i32, z: i32) -> u8 { self.world.get(x, y, z).map_or(0, |id| self.chest_facing_at([x, y, z], id)) }
    pub(crate) fn chest_facing_at(&self, c: [i32; 3], id: Id) -> u8 {
        crate::mobilier::chest_facing(crate::mobilier::facing(id), |dx, dz| self.world.get(c[0] + dx, c[1], c[2] + dz).is_some_and(|v| is_solid(v) && !is_chest(v)))
    }
    pub fn on_broken(&mut self, p: [i32; 3], id: Id) {
        // Un pan de toit retiré : les arêtiers et les noues qu'il justifiait redeviennent des pentes.
        if crate::shapes::is_roof(id) { for (dx, dz) in crate::shapes::DIRS { let q = [p[0] + dx, p[1], p[2] + dz]; let Some(b) = self.world.get(q[0], q[1], q[2]) else { continue }; let w = &self.world;
            let nb = |a: i32, c: i32| w.get(q[0] + a, q[1], q[2] + c).unwrap_or(0); let was = |a: i32, c: i32| if (q[0] + a, q[2] + c) == (p[0], p[2]) { id } else { nb(a, c) };
            let j = crate::shapes::roof_unjoin(b, nb, was); if j != b { self.world.edit(q[0], q[1], q[2], j); } } }
        // Une plante marine arrachée laisse sa case à la mer.
        if is_aquatic(id) { self.world.edit(p[0], p[1], p[2], B::WATER); }
        // Un lit se casse en entier : l'autre moitié part avec, sans rendre un second lit.
        if let Some(q) = crate::shapes::bed_partner(p, id) { if self.world.get(q[0], q[1], q[2]).is_some_and(crate::shapes::is_bed) { self.world.edit(q[0], q[1], q[2], 0); if self.bed == Some(q) { self.bed = Some(p); } } }
        // Une porte se casse en entier : l'autre moitié part avec, et la porte revient une seule fois dans le sac.
        if let Some(si) = crate::shapes::info(id).filter(|i| i.kind == crate::shapes::Kind::Door) {
            let other = if si.upper { [p[0], p[1] - 1, p[2]] } else { [p[0], p[1] + 1, p[2]] };
            if self.world.get(other[0], other[1], other[2]).and_then(crate::shapes::info).is_some_and(|i| i.kind == crate::shapes::Kind::Door) { self.world.edit(other[0], other[1], other[2], 0); }
            if si.upper && !self.creative { self.add_item(BLOCKS[si.base as usize].name, 1); }
        }
        if self.chest == Some(p) || self.chest2 == Some(p) { self.close_chest(); }
        if self.seated == Some(p) { self.seated = None; }
        if let Some(row) = self.shelves.remove(&p) { for st in row.into_iter().flatten() { if let Some(r) = self.add_stack(st) { self.spill_worn(r.item, r.n.unwrap_or(1), r.wear, [p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5]); } } }
        if is_chest(id) || crate::mobilier::storage(id) { if let Some(items) = self.chests.remove(&p) { let mut rest = Vec::new(); for st in items.into_iter().flatten() { if let Some(r) = self.add_stack(st) { rest.push(r); } } if !rest.is_empty() { self.stashes.push(Stash { p: [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5], items: rest, born: self.hours }); self.notes.push("Le sac est plein : le reste du coffre attend dans un sac posé là".into()); } } if self.chest == Some(p) { self.chest = None; } }
        if id == B::CAMPFIRE || id == B::CAMPFIRE_OUT { self.fires.remove(&p); }
        self.crops.retain(|c| c.0 != p);
        if self.bed == Some(p) { self.bed = None; self.notes.push("Votre lit est détruit : vous réapparaîtrez au point de départ".into()); }
    }
    /// Fermer le coffre (ou l'inventaire).
    pub fn close_chest(&mut self) { self.chest = None; self.chest2 = None; self.at_station = None; }
    /// Le coffre voisin (sur les côtés, même hauteur), s'il y en a un.
    /// L'autre moitié du grand coffre de cette case, s'il en fait un (`mobilier::chest_side`).
    pub fn chest_pair(&self, p: [i32; 3]) -> Option<[i32; 3]> { let (f, side) = self.chest_side_at(p); crate::mobilier::chest_other(p, f, side) }
    /// Le sens et la moitié du coffre de cette case.
    pub fn chest_side_at(&self, p: [i32; 3]) -> (u8, i8) { if !self.world.get(p[0], p[1], p[2]).is_some_and(is_chest) { return (0, 0); } crate::mobilier::chest_side(&|dx, dz| self.world.get(p[0] + dx, p[1], p[2] + dz).unwrap_or(0)) }
    /// Ouvre un coffre (et son voisin : un grand coffre) ; les couvercles se lèvent.
    pub fn open_chest(&mut self, p: [i32; 3]) {
        let pair = self.chest_pair(p); let (a, b) = match pair { Some(q) if q < p => (q, Some(p)), Some(q) => (p, Some(q)), None => (p, None) };
        for c in [Some(a), b].into_iter().flatten() {
            if self.cle_coffre(c) == RESERVE_ETHER { self.chests.entry(RESERVE_ETHER).or_insert_with(|| vec![None; CHEST_SIZE]); }
            else { self.treasure_found(c); if !self.chests.contains_key(&c) { let l = self.village_loot(c); self.chests.insert(c, l); } }
            if let Some(b) = self.world.get(c[0], c[1], c[2]).filter(|b| is_chest_shut(*b)) { let f = self.chest_facing_at(c, b); self.battant(c, false, false, f, false, &[(c[0], c[1], c[2], chest_flip(b))]); self.lids.push(c); let at = [c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5]; self.sound.chest(at, true); if is_legendary_chest(b) || is_ether_chest(b) { self.sound.legendaire(at, false); } } }
        self.econ_fill(a); /* la réserve du village pilote montre ses vrais stocks */
        self.chest = Some(a); self.chest2 = b; self.at_station = None; self.inv_open = true;
    }
    /// Les couvercles retombent quand on referme.
    pub(crate) fn lids_tick(&mut self, _dt: f64) {
        if self.lids.is_empty() { return; } let open: Vec<[i32; 3]> = if self.inv_open { [self.chest, self.chest2].into_iter().flatten().collect() } else { Vec::new() };
        let shut: Vec<[i32; 3]> = self.lids.iter().copied().filter(|c| !open.contains(c)).collect(); if shut.is_empty() { return; }
        for c in &shut { if let Some(b) = self.world.get(c[0], c[1], c[2]).filter(|b| is_chest(*b) && !is_chest_shut(*b)) { let f = self.chest_facing_at(*c, b); self.battant(*c, false, false, f, true, &[(c[0], c[1], c[2], chest_flip(b))]); self.sound.chest([c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5], false); } }
        self.lids.retain(|c| !shut.contains(c)); if !self.inv_open { self.chest = None; self.chest2 = None; }
    }
    /// Un artisan transmet sa technique : ses recettes deviennent faisables (aux ateliers voulus). Pour les villages.
    pub fn learn(&mut self, craftsman: &str) -> bool { match crate::data::db().craftsmen.iter().find(|c| c.id == craftsman) { Some(c) if c.services.contains(&"transmission") => { self.taught.insert(c.id); self.dirty = true; true } _ => false } }

    // ------------------------------------------------------------------ sommeil
    /// Dormir jusqu'au matin : la fatigue tombe selon la qualité du lieu (lit, abri, chaleur), on guérit, le temps passe ; on réapparaîtra ici.
    pub fn sleep(&mut self, p: [i32; 3], id: Id) {
        if self.creative { return; }
        if self.vit[1] < 10.0 || self.vit[2] < 10.0 { self.notes.push("Trop faim ou trop soif pour dormir".into()); return; }
        if self.sun_height() > 0.0 && self.fatigue < 25.0 { self.notes.push("Vous n'avez pas sommeil".into()); self.bed = Some(p); self.spawn = [p[0] as f64 + 0.5, p[1] as f64 + 0.6, p[2] as f64 + 0.5]; return; }
        if self.exposure.abs() > 12.0 { self.notes.push(if self.exposure < 0.0 { "Il fait trop froid pour dormir : un feu, un abri ou des vêtements" } else { "Il fait trop chaud pour dormir" }.into()); return; }
        let wake = 7.0; let h = (wake - self.hour).rem_euclid(24.0).clamp(1.0, 10.0); let mut q = if crate::shapes::is_bed(id) { 1.0 } else { 0.7 };
        if self.covered(self.player.eye()) { q += 0.15; } if self.exposure.abs() > 4.0 { q -= 0.25; }
        self.sound.action("surv_coucher"); self.pass_hours(h); self.fatigue = (self.fatigue - h * 14.0 * q).max(0.0); self.vit[0] = (self.vit[0] + h * 4.0 * q).min(100.0);
        self.vit[1] = (self.vit[1] - h * 1.2 * PROFILES[self.profile].needs).max(0.0); self.vit[2] = (self.vit[2] - h * 1.6 * PROFILES[self.profile].needs).max(0.0); self.stamina = 100.0;
        self.bed = Some(p); self.spawn = [p[0] as f64 + 0.5, p[1] as f64 + 0.6, p[2] as f64 + 0.5]; self.gain(5);
        self.notes.push(format!("Vous avez dormi {} h{}", h.round(), if q >= 1.0 { " : bien reposé" } else if q < 0.6 { ", mal" } else { "" })); self.dirty = true;
    }

    // ------------------------------------------------------------------ le corps
    /// Un coup : la roulade l'esquive.
    pub fn hurt(&mut self, n: f64) { self.harm(n, "Un coup", true); }
    /// Tout ce qui blesse passe par ici : la musique de danger en dépend. `dodge` : un coup qu'une roulade évite et que l'armure amortit.
    pub fn harm(&mut self, n: f64, cause: &'static str, dodge: bool) {
        if self.creative || self.dead.is_some() { return; }
        // esquivé d'une roulade ; prise au tout début (le coup arrivait), c'est une esquive parfaite : ralenti, riposte ouverte
        if dodge && self.player.rolling() { if self.player.roll_t < 0.32 && self.combat.esquive_parfaite() { self.notes.push("Esquive parfaite ! Ripostez !".into()); self.sound.cbt("cbt_swing_moyen_fort"); } return; }
        if dodge && self.combat.interrompre() { self.notes.push("Coup interrompu".into()); } // touché en pleine préparation : le geste s'arrête
        // la Barrière énergétique arrête les coups (pas la faim, le froid ni la chute)
        if dodge && self.aeth.pouvoirs.barriere > 0.0 { self.sound.thump(self.player.p); return; }
        let n = n * PROFILES[self.profile].harm * if dodge { armor_cut(self.worn().2) * self.prog.hide() } else { 1.0 };
        self.vit[0] = (self.vit[0] - n).max(0.0); self.hurt_at = self.elapsed; self.gain(0); self.sound.touche(cause); self.cause = cause;
        if self.vit[0] <= 0.0 { self.die(cause); }
    }
    /// Rougeur de l'écran juste après une blessure, de 1 à 0.
    pub fn flash(&self) -> f64 { (1.0 - (self.elapsed - self.hurt_at) / 0.6).clamp(0.0, 1.0) }
    /// La mort : tout ce que l'on portait, équipement compris, reste dans un sac, là où l'on est tombé.
    pub(crate) fn die(&mut self, cause: &'static str) {
        let p = self.player.p; let mut items: Vec<Stack> = self.inv.iter_mut().chain(self.equip.iter_mut()).filter_map(|s| s.take()).collect(); if let Some(c) = self.cursor.take() { items.push(c); }
        if !items.is_empty() { self.stashes.push(Stash { p, items, born: self.hours }); }
        self.dead = Some(Death { cause, at: p }); self.inv_open = false; self.chest = None; self.from = None; self.mine_key = None; self.mine_t = 0.0; self.felling = None; self.prey = None; self.dirty = true;
    }
    /// Retour au lit, s'il existe encore, sinon au point de départ, en pleine forme ; le sac attend là où l'on est mort.
    pub fn respawn(&mut self) {
        if self.dead.take().is_none() { return; }
        if let Some(b) = self.bed { if !self.world.get(b[0], b[1], b[2]).is_none_or(|x| crate::shapes::is_bed(x) || x == B::BEDROLL) { self.bed = None; } }
        let s = self.spawn; let (yaw, pitch) = (self.player.yaw, self.player.pitch); self.player = Player::new(s[0], s[1], s[2]); self.player.yaw = yaw; self.player.pitch = pitch;
        self.vit = [100.0, 80.0, 80.0]; self.stamina = 100.0; self.air = 100.0; self.body = 37.0; self.fatigue = self.fatigue.min(30.0); self.winded = false; self.low_v = 0.0; self.pain_t = 1.0; self.hurt_at = -99.0; self.dirty = true;
        if !self.stashes.is_empty() { self.notes.push("Vos affaires vous attendent là où vous êtes tombé".into()); }
    }
    pub(crate) fn gate(&self, mut i: Input) -> Input {
        if self.creative || self.ride.is_some() { return i; } // en selle, c'est la monture qui court et qui porte
        if self.winded || self.stamina <= 0.0 { i.sprint = false; } if self.winded || self.stamina < STAMINA_ROLL { i.roll = false; }
        // Trop chargé, on avance plus lentement ; bien trop chargé, on ne court ni ne saute plus.
        let over = self.carried() / self.capacity(); if over > 1.0 { let k = if over > 1.5 { 0.45 } else { 0.75 }; i.x *= k; i.z *= k; if over > 1.5 { i.sprint = false; i.jump = false; } }
        i
    }
    pub(crate) fn spend(&mut self, n: f64) { let k = if self.carried() > self.capacity() { 1.5 } else { 1.0 } * self.prog.stamina(); self.stamina = (self.stamina - n * k).max(0.0); self.spent_t = 0.0; if n > 2.0 { self.gain(3); } }
    /// Ce qui pique ou brûle au contact : un cactus frôlé, un feu de camp sous les pieds.
    /// Le corps est-il pris dans une toile d'araignée ?
    pub(crate) fn in_web(&self) -> bool {
        let p = self.player.p; let fl = |v: f64| v.floor() as i32;
        (fl(p[1] + 0.1)..=fl(p[1] + 1.6)).any(|y| (fl(p[2] - 0.25)..=fl(p[2] + 0.25)).any(|z| (fl(p[0] - 0.25)..=fl(p[0] + 0.25)).any(|x| self.world.get(x, y, z) == Some(B::COBWEB))))
    }
    fn touching(&self) -> Option<Id> {
        let p = self.player.p; let fl = |v: f64| v.floor() as i32; let get = |x, y, z| self.world.get(x, y, z).unwrap_or(0);
        for y in fl(p[1] + 0.05)..=fl(p[1] + 0.5) { for z in fl(p[2] - 0.22)..=fl(p[2] + 0.22) { for x in fl(p[0] - 0.22)..=fl(p[0] + 0.22) { if get(x, y, z) == B::CAMPFIRE { return Some(B::CAMPFIRE); } } } }
        // la lave où l'on entre, le magma sous les pieds
        for y in fl(p[1] - 0.05)..=fl(p[1] + 1.2) { for z in fl(p[2] - 0.3)..=fl(p[2] + 0.3) { for x in fl(p[0] - 0.3)..=fl(p[0] + 0.3) { if crate::blocks::is_lava(get(x, y, z)) { return Some(B::LAVA); } } } }
        if get(fl(p[0]), fl(p[1] - 0.05), fl(p[2])) == B::MAGMA && !self.player.crouch { return Some(B::MAGMA); }
        for y in fl(p[1] + 0.05)..=fl(p[1] + 1.7) { for z in fl(p[2] - 0.38)..=fl(p[2] + 0.38) { for x in fl(p[0] - 0.38)..=fl(p[0] + 0.38) { if get(x, y, z) == B::CACTUS { return Some(B::CACTUS); } } } }
        None
    }
    /// Chaleur d'un feu proche : un feu de camp, un four ou une torche, plus forte de près.
    fn fire_heat(&self) -> f64 {
        let p = self.player.p; let (bx, by, bz) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32); let mut best = 0.0f64;
        for y in by - 2..=by + 2 { for z in bz - 5..=bz + 5 { for x in bx - 5..=bx + 5 { let b = self.world.get(x, y, z).unwrap_or(0);
            let k = if crate::blocks::is_lava(b) { 26.0 } else if b == B::MAGMA { 10.0 } else if b == B::CAMPFIRE { 20.0 } else if b == B::FURNACE || b == B::FURNACE_LIT { 14.0 } else if b == B::TORCH { 4.0 } else { continue };
            let d = ((x as f64 + 0.5 - p[0]).powi(2) + (z as f64 + 0.5 - p[2]).powi(2)).sqrt(); best = best.max(k * (1.0 - d / 6.0).max(0.0)); } } }
        best
    }
    /// Température ressentie là où l'on se tient (avant vêtements).
    pub fn air_here(&self) -> f64 {
        let m = self.mix(); const BASE: [f64; 7] = [15.0, 18.0, 13.0, -4.0, 20.0, 30.0, 6.0]; const AMP: [f64; 7] = [6.0, 7.0, 4.0, 5.0, 9.0, 15.0, 6.0];
        let (mut b, mut a) = (0.0, 0.0); for i in 0..7 { b += m.w[i] * BASE[i]; a += m.w[i] * AMP[i]; } let w = self.weather.state;
        air_temp(Climate { biome: b, day_amp: a, altitude: self.player.p[1], sun: self.sun_height(), cloud: w.cloud, rain: w.rain, covered: self.covered(self.player.eye()), in_water: self.player.in_water, fire: self.fire_heat() }) - self.chill_here()
    }
    /// Le froid d'un lieu (un sanctuaire gelé) : un feu tout proche le tient à distance.
    pub fn chill_here(&self) -> f64 { let c = self.mech_chill(self.player.p); if c <= 0.0 || self.flag("fin_heritier") { return 0.0; } c * (1.0 - self.fire_heat() / 12.0).clamp(0.0, 1.0) }
    /// Le corps : faim, soif, fatigue, endurance, souffle, chaleur, chutes, blessures qui reviennent, guérison, sacs à reprendre.
    pub(crate) fn survive(&mut self, dt: f64, i: Input, jumped: bool, roll_start: bool, working: bool, was_ground: bool) {
        let pr = PROFILES[self.profile]; let swim = self.player.in_water && self.player.speed > 0.8;
        let sprint = i.sprint && self.player.speed > 5.0 && !self.player.fly; let effort = if sprint { 2.5 } else if working || swim { 1.5 } else { 1.0 };
        // Chaleur : le corps suit lentement l'inconfort ; le froid creuse la faim, la chaleur la soif.
        self.climate_t -= dt; if self.climate_t <= 0.0 { self.climate_t = 0.5; let (warm, cool, ..) = self.worn(); let was = self.exposure; self.exposure = exposure(self.air_here(), warm, cool) * pr.climate; if (self.exposure.abs() > 3.0) != (was.abs() > 3.0) { self.gain(4); } }
        let target = 37.0 + (self.exposure * 0.25).clamp(-6.0, 4.0); self.body += (target - self.body) * (dt / 40.0).min(1.0);
        let cold = (37.0 - self.body).max(0.0); let hot = (self.body - 37.0).max(0.0);
        self.vit[1] = (self.vit[1] - dt * HUNGER_RATE * effort * pr.needs * (1.0 + 0.3 * cold)).max(0.0);
        self.vit[2] = (self.vit[2] - dt * THIRST_RATE * effort * pr.needs * (1.0 + self.desert * 0.5 + 0.5 * hot)).max(0.0);
        if self.player.in_water && !swim { self.vit[2] = (self.vit[2] + dt * 8.0).min(100.0); }
        self.fatigue = (self.fatigue + dt * FATIGUE_RATE * pr.fatigue * if sprint || working { 1.5 } else { 1.0 }).min(100.0);
        self.spent_t += dt; if sprint { self.spend(STAMINA_SPRINT * dt); } if swim { self.spend(STAMINA_SWIM * dt); } if jumped { self.spend(STAMINA_JUMP); } if roll_start { self.spend(STAMINA_ROLL); }
        // Affamé ou épuisé, on s'épuise vite ; fatigué ou transi, l'endurance revient lentement.
        let cap = if self.vit[1] < 15.0 || self.fatigue > 90.0 { 50.0 } else { 100.0 };
        if self.spent_t > STAMINA_WAIT { let k = if self.vit[2] < 15.0 { 0.5 } else { 1.0 } * if self.fatigue > 70.0 { 0.6 } else { 1.0 } * if cold > 1.5 { 0.7 } else { 1.0 }; self.stamina += dt * STAMINA_REGEN * k; } self.stamina = self.stamina.min(cap);
        if self.stamina <= 0.0 { self.winded = true; } if self.winded && self.stamina >= WINDED_UNTIL { self.winded = false; }
        let h = self.player.eye(); let sub = self.world.get(h[0].floor() as i32, h[1].floor() as i32, h[2].floor() as i32).is_some_and(is_water);
        self.air = if sub { (self.air - dt * 100.0 / (AIR_TIME * self.prog.lungs() * if self.flag("fin_heritier") { 2.0 } else { 1.0 })).max(0.0) } else { (self.air + dt * 60.0).min(100.0) };
        // Chute : la vitesse la plus forte de la descente, lue au moment de toucher le sol ; l'eau amortit tout.
        if self.player.ground && !was_ground && !self.player.in_water && !self.player.fly { let v = -self.low_v; if v > SAFE_FALL { self.harm(((v - SAFE_FALL) * 4.0).round(), "Une chute", false); } }
        if self.player.ground || self.player.in_water || self.player.fly { self.low_v = 0.0; } else { self.low_v = self.low_v.min(self.player.v[1]); }
        self.pain_t -= dt;
        if self.pain_t <= 0.0 {
            let pain = if sub && self.air <= 0.0 { Some((8.0, "La noyade", 1.0)) } else if let Some(b) = self.touching() { if b == B::CACTUS { Some((3.0, "Les épines d'un cactus", 0.7)) } else if b == B::LAVA { Some((14.0, "La lave", 0.35)) } else if b == B::MAGMA { Some((2.0, "Le magma brûlant", 0.9)) } else { Some((5.0, "Les flammes", 0.7)) } }
                else if self.body < 33.5 { Some((2.0, "Le froid", 2.0)) } else if self.body > 40.0 { Some((2.0, "La chaleur", 2.0)) }
                else if self.vit[2] <= 0.0 { Some((2.0, "La soif", 3.0)) } else if self.vit[1] <= 0.0 { Some((2.0, "La faim", 4.0)) } else if self.fatigue >= 100.0 { Some((1.0, "L'épuisement", 6.0)) } else { None };
            if let Some((n, c, every)) = pain { self.pain_t = every; self.harm(n, c, false); }
        }
        if self.dead.is_some() { return; }
        // Bien nourri, désaltéré et pas transi, on guérit ; c'est le ventre qui paie.
        if self.vit[0] < 100.0 && self.vit[1] >= 60.0 && self.vit[2] >= 50.0 && cold < 2.0 { let r = if self.vit[1] >= 90.0 && self.vit[2] >= 80.0 { 1.5 } else { 0.6 }; self.vit[0] = (self.vit[0] + dt * r).min(100.0); self.vit[1] = (self.vit[1] - dt * 0.15 * r).max(0.0); }
        let p = self.player.p; let mut back = false;
        for k in (0..self.stashes.len()).rev() {
            let q = self.stashes[k].p; if (q[0] - p[0]).hypot(q[2] - p[2]) > 1.8 || (q[1] - p[1]).abs() > 2.5 { continue; }
            let items = std::mem::take(&mut self.stashes[k].items); let mut rest = Vec::new();
            for st in items { if let Some(w) = def(st.item).and_then(|d| d.wear) { let e = SLOTS.iter().position(|s| s.0 == w.slot).unwrap_or(0); if self.equip[e].is_none() { self.equip[e] = Some(st); continue; } } if let Some(r) = self.add_stack(st) { rest.push(r); } }
            back = true; if rest.is_empty() { self.stashes.remove(k); } else { self.stashes[k].items = rest; }
        }
        if back { self.notes.push(if self.stashes.iter().any(|s| (s.p[0] - p[0]).hypot(s.p[2] - p[2]) <= 1.8) { "Affaires récupérées, mais le sac n'est pas vide : l'inventaire est plein".into() } else { "Affaires récupérées".into() }); self.sound.place("leather"); self.dirty = true; }
    }
    /// Le monde qui vit sans nous : baies et blé qui repoussent, feux qui se consument, dépouilles qui finissent par disparaître.
    pub(crate) fn world_step(&mut self, dt: f64) {
        // Les feux brûlent leur combustible ; à court, ils s'éteignent.
        if !self.fires.is_empty() { let mut out = Vec::new(); let lit: Vec<[i32; 3]> = self.fires.keys().filter(|p| self.world.get(p[0], p[1], p[2]) == Some(B::CAMPFIRE)).copied().collect(); for p in lit { let t = self.fires.get_mut(&p).unwrap(); *t -= dt; if *t <= 0.0 { out.push(p); } }
            for p in out { self.fires.remove(&p); if self.world.get(p[0], p[1], p[2]) == Some(B::CAMPFIRE) { self.world.edit(p[0], p[1], p[2], B::CAMPFIRE_OUT); self.dirty = true; } } }
        self.grow_t -= dt; if self.grow_t > 0.0 { return; } self.grow_t = 2.0; let now = self.hours;
        if !self.regrow.is_empty() { let mut keep = Vec::new();
            for (p, at) in std::mem::take(&mut self.regrow) { let cur = self.world.get(p[0], p[1], p[2]); let full = cur.and_then(|b| BLOCKS[b as usize].name.strip_suffix("_picked")).and_then(by_name);
                match (cur, full) { (None, _) => keep.push((p, at)), (Some(_), Some(f)) => { if now - at >= REGROW_HOURS { self.world.edit(p[0], p[1], p[2], f); self.dirty = true; } else { keep.push((p, at)); } } _ => {} } }
            self.regrow = keep; }
        // Le blé passe d'un stade au suivant ; sur une terre près de l'eau, il pousse plus vite.
        if !self.crops.is_empty() { let mut keep = Vec::new();
            for (p, at) in std::mem::take(&mut self.crops) { let Some(cur) = self.world.get(p[0], p[1], p[2]) else { keep.push((p, at)); continue }; let Some(first) = crop_first(cur) else { continue };
                let wet = (-4..=4).any(|dz: i32| (-4..=4).any(|dx: i32| self.world.get(p[0] + dx, p[1] - 1, p[2] + dz).is_some_and(is_water)));
                let stage = (((now - at) / CROP_STAGE_HOURS) * if wet { 1.5 } else { 1.0 }).floor().min(3.0) as Id; let want = first + stage;
                if want != cur { self.world.edit(p[0], p[1], p[2], want); self.dirty = true; } if stage < 3 { keep.push((p, at)); } }
            self.crops = keep; }
        let days = PROFILES[self.profile].stash_days; let before = self.stashes.len(); self.stashes.retain(|s| now - s.born < days * 24.0); if self.stashes.len() < before { self.notes.push("Une dépouille oubliée a disparu".into()); }
    }

    /// Valeurs des six besoins, de 0 (danger) à 1 (bien) ; la chaleur vaut 0,5 quand on est à l'aise.
    pub fn needs(&self) -> [f64; 6] { [self.vit[0] / 100.0, self.vit[1] / 100.0, self.vit[2] / 100.0, self.stamina / 100.0, (0.5 + self.exposure / 24.0).clamp(0.0, 1.0), 1.0 - self.fatigue / 100.0] }
    pub(crate) fn smooth_gauges(&mut self, dt: f64) { let n = self.needs(); for k in 0..6 { self.gauge[k] += (n[k] - self.gauge[k]) * (dt * 5.0).min(1.0); } }

    // ------------------------------------------------------------------ sauvegarde
    /// Sauvegarde lisible : l'état du joueur, puis seulement ce qui diffère du monde généré.
    pub fn save_text(&self) -> String {
        let hm = self.home(); let st = |v: &Stack| format!("{} {} {}", v.item, v.n.map_or(-1, |n| n as i64), v.wear);
        let mut s = format!("A Living World 2\ngen {}\npalette {}\nseed {}\nplayer {} {} {} {} {}\nhour {}\ncreative {}\nsel {}\nvit {} {} {}\nweather {}\n", crate::gen::places_version(), BLOCKS.iter().map(|b| b.name).collect::<Vec<_>>().join(" "), self.seed, hm.p[0], hm.p[1], hm.p[2], hm.yaw, hm.pitch, self.hour, hm.creative as u8, self.sel, self.vit[0], self.vit[1], self.vit[2], self.weather.t);
        s += &format!("body {} {} {} {}\nprofile {}\nskills {}\n", self.stamina, self.fatigue, self.body, self.air, self.profile, self.skills.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")); s += &self.prog.save(); s += &self.mech_save();
        for (i, it) in self.inv.iter().enumerate() { if let Some(v) = it { s += &format!("inv {} {}\n", i, st(v)); } }
        for (i, it) in self.equip.iter().enumerate() { if let Some(v) = it { s += &format!("equip {} {}\n", i, st(v)); } }
        s += &format!("spawn {} {} {}\nhours {}\n", self.spawn[0], self.spawn[1], self.spawn[2], self.hours);
        if let Some(b) = self.bed { s += &format!("bed {} {} {}\n", b[0], b[1], b[2]); }
        let mut seen: Vec<&str> = self.seen.iter().copied().collect(); seen.sort(); s += &format!("seen {}\n", seen.join(" "));
        let mut taught: Vec<&str> = self.taught.iter().copied().collect(); taught.sort(); if !taught.is_empty() { s += &format!("taught {}\n", taught.join(" ")); }
        s += &self.town_save(); s += &self.map.save(); s += &format!("guide {}\n", self.guide);
        let mut fav: Vec<&str> = self.fav.iter().copied().collect(); fav.sort(); if !fav.is_empty() { s += &format!("fav {}\n", fav.join(" ")); }
        for (p, at) in &self.regrow { s += &format!("regrow {} {} {} {}\n", p[0], p[1], p[2], at); }
        for (p, at) in &self.crops { s += &format!("crop {} {} {} {}\n", p[0], p[1], p[2], at); }
        let mut fires: Vec<_> = self.fires.iter().collect(); fires.sort_by_key(|f| *f.0); for (p, t) in fires { s += &format!("fire {} {} {} {}\n", p[0], p[1], p[2], t); }
        let mut chests: Vec<_> = self.chests.iter().collect(); chests.sort_by_key(|c| *c.0);
        for (p, items) in chests { s += &format!("chest {} {} {}", p[0], p[1], p[2]); for (i, v) in items.iter().enumerate() { if let Some(v) = v { s += &format!(" {i}:{}:{}:{}", v.item, v.n.map_or(-1, |n| n as i64), v.wear); } } s.push('\n'); }
        s += &self.boats_save(); s += &self.flyers_save();
        for v in &self.views { s += &format!("view {} {}\n", v.0, v.1); }
        for p in &self.treasure_marks { s += &format!("treasure {} {} {}\n", p[0], p[1], p[2]); }
        let mut shelves: Vec<_> = self.shelves.iter().collect(); shelves.sort_by_key(|c| *c.0);
        for (p, items) in shelves { s += &format!("shelf {} {} {}", p[0], p[1], p[2]); for (i, v) in items.iter().enumerate() { if let Some(v) = v { s += &format!(" {i}:{}:{}:{}", v.item, v.n.map_or(-1, |n| n as i64), v.wear); } } s.push('\n'); }
        s += &self.loose_save(); s += &self.regions_save(); s += &self.pets_save(); s += &self.econ_save(); s += &self.camps_save();
        for stv in &self.stashes { s += &format!("stash {} {} {} {}", stv.p[0], stv.p[1], stv.p[2], stv.born); for v in &stv.items { s += &format!(" {}:{}:{}", v.item, v.n.map_or(-1, |n| n as i64), v.wear); } s.push('\n'); }
        for (k, e) in self.world.edits() { s += &format!("chunk {} {}", k.0, k.1); let mut l: Vec<_> = e.into_iter().collect(); l.sort(); for (i, id) in l { s += &format!(" {i}:{id}"); } s.push('\n'); }
        // la dernière ligne : une sauvegarde qui ne la porte pas a été coupée en cours d'écriture
        s += &self.aeth_save();
        s += "fin\n"; s
    }
    pub fn load_text(&mut self, t: &str) -> Result<(), String> {
        let mut lines = t.lines(); let v2 = match lines.next() { Some("A Living World 1") => false, Some("A Living World 2") => true, _ => return Err("format inconnu".into()) };
        // depuis la version 2, la sauvegarde finit par « fin » : sans elle, elle a été coupée (coupure de courant, plantage) et on ne la
        // relit pas, plutôt que d'ouvrir une partie à moitié vide
        if v2 && !t.lines().any(|l| l.trim() == "fin") { return Err("sauvegarde incomplète".into()); }
        let mut edits: HashMap<(i32, i32), HashMap<u32, Id>> = HashMap::new(); let mut remap: Option<Vec<Id>> = None; let mut inv = [None; INV_SIZE]; let mut stashes = Vec::new(); let mut stash_v1 = false;
        let num = |v: Option<&str>| v.and_then(|x| x.parse::<f64>().ok()).ok_or("nombre illisible");
        let stack = |id: &str, n: f64, w: f64| item(id).map(|it| Stack { item: it.id, n: if n < 0.0 { None } else { Some(n as u32) }, wear: w.max(0.0) as u32 });
        for l in lines {
            let mut a = l.split(' ');
            match a.next() {
                Some("aetheria") => { let v: Vec<&str> = a.collect(); self.aeth_load(&v); }
                Some("player") => { for k in 0..3 { self.player.p[k] = num(a.next())?; } self.player.yaw = num(a.next())?; self.player.pitch = num(a.next())?; }
                Some("hour") => self.hour = num(a.next())?, Some("creative") => self.creative = num(a.next())? != 0.0, Some("sel") => self.sel = (num(a.next())? as usize).min(INV_SIZE - 1),
                Some("weather") => self.weather.t = num(a.next())?,
                Some("vit") => { for k in 0..3 { self.vit[k] = num(a.next())?; } }
                Some("body") => { self.stamina = num(a.next())?; self.fatigue = num(a.next())?; self.body = num(a.next())?; self.air = num(a.next())?; }
                Some("profile") => self.profile = (num(a.next())? as usize).min(PROFILES.len() - 1),
                Some("prog") => self.prog.load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("wire") => self.mech_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("pulse") => self.pulse_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("seal") => self.seal_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("home") => self.home_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("hint") => self.hint_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("guard") => self.guard_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("beam") => self.beam_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("pool") => self.pool_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("lift") => self.lift_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("dial") => self.dial_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("miasma") => self.miasma_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("chill") => self.chill_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("thaw") => self.thaw_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("flow") => self.flow_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("mkey") => self.key_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("tide") => self.tide_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("portal") => self.portal_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("boulder") => self.boulder_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("arena") => self.arena_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("cart") => self.cart_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("mvault") => self.mvault_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("msecret") => self.msecret_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("mchest") => self.mchest_load(&a.by_ref().collect::<Vec<_>>().join(" ")),
                Some("skills") => { for k in 0..5 { self.skills[k] = num(a.next()).unwrap_or(0.0); } }
                Some("inv") => { let i = num(a.next())? as usize; let id = a.next().unwrap_or(""); let n = num(a.next())?; let w = num(a.next()).unwrap_or(0.0); if let (Some(s), true) = (stack(id, n, w), i < INV_SIZE) { inv[i] = Some(s); } }
                Some("equip") => { let i = num(a.next())? as usize; let id = a.next().unwrap_or(""); let n = num(a.next())?; let w = num(a.next()).unwrap_or(0.0); if let (Some(s), true) = (stack(id, n, w), i < 5) { self.equip[i] = Some(s); } }
                Some("hours") => self.hours = num(a.next())?,
                Some("bed") => self.bed = Some([num(a.next())? as i32, num(a.next())? as i32, num(a.next())? as i32]),
                Some("seen") => { for id in a { if let Some(d) = def(id) { self.seen.insert(d.id); } } }
                Some("taught") => { for id in a.by_ref() { if let Some(c) = crate::data::db().craftsmen.iter().find(|c| c.id == id) { self.taught.insert(c.id); } } }
                Some("guide") => { self.guide = a.next().and_then(|v| v.parse().ok()).unwrap_or(0); }
                Some("carte") => { let v: Vec<&str> = a.collect(); self.map.load(&v); }
                Some(k @ ("rep" | "known" | "met" | "marked" | "fortune" | "empty" | "walled")) => { let v: Vec<&str> = a.collect(); self.town_load(k, &v); }
                Some("factions") => { let v: Vec<&str> = a.collect(); self.factions_load(&v); }
                Some("histoire") => {} // l'ancienne histoire (Aldric, les reliques), remplacée par la campagne : on l'ignore
                Some(k) if k.starts_with("campagne") => { let v: Vec<&str> = a.collect(); self.camp_load(k, &v); }
                Some("politique") => { let v: Vec<&str> = a.collect(); self.politics.load(&v); }
                Some(k @ ("quete" | "quete_faite")) => { let v: Vec<&str> = a.collect(); self.quests_load(k, &v); }
                Some("camp") => { let v: Vec<&str> = a.collect(); self.camps_load(&v); }
                Some(k) if k.starts_with("econ") => { let v: Vec<&str> = a.collect(); self.econ_load(k, &v); }
                Some("fav") => { for id in a { if let Some(d) = def(id) { self.fav.insert(d.id); } } }
                Some("regrow") => { let p = [num(a.next())? as i32, num(a.next())? as i32, num(a.next())? as i32]; self.regrow.push((p, num(a.next())?)); }
                Some("crop") => { let p = [num(a.next())? as i32, num(a.next())? as i32, num(a.next())? as i32]; self.crops.push((p, num(a.next())?)); }
                Some("fire") => { let p = [num(a.next())? as i32, num(a.next())? as i32, num(a.next())? as i32]; self.fires.insert(p, num(a.next())?); }
                Some("chest") => { let p = [num(a.next())? as i32, num(a.next())? as i32, num(a.next())? as i32]; let mut v = vec![None; CHEST_SIZE];
                    for c in a { let f: Vec<&str> = c.split(':').collect(); if f.len() == 4 { if let (Ok(i), Ok(n), Ok(w)) = (f[0].parse::<usize>(), f[2].parse::<f64>(), f[3].parse::<f64>()) { if i < CHEST_SIZE { v[i] = stack(f[1], n, w); } } } }
                    self.chests.insert(p, v); }
                Some("flyer") => { let (x, y, z, w) = (num(a.next())?, num(a.next())?, num(a.next())?, num(a.next())?); self.flyers.push(crate::machine::Flyer::new([x, y, z], w)); }
                Some("boat") => { let (x, y, z, w) = (num(a.next())?, num(a.next())?, num(a.next())?, num(a.next())?); self.boats.push(crate::bateaux::Boat::new([x, y, z], w)); }
                Some("view") => { let c = (num(a.next())? as i32, num(a.next())? as i32); self.views.insert(c); }
                Some("treasure") => { let p = [num(a.next())? as i32, num(a.next())? as i32, num(a.next())? as i32]; if !self.treasure_marks.contains(&p) { self.treasure_marks.push(p); } }
                Some("shelf") => { let p = [num(a.next())? as i32, num(a.next())? as i32, num(a.next())? as i32]; let mut v = vec![None; 6];
                    for c in a { let f: Vec<&str> = c.split(':').collect(); if f.len() == 4 { if let (Ok(i), Ok(n), Ok(w)) = (f[0].parse::<usize>(), f[2].parse::<f64>(), f[3].parse::<f64>()) { if i < 6 { v[i] = stack(f[1], n, w); } } } }
                    self.shelves.insert(p, v); }
                Some("spawn") => { for k in 0..3 { self.spawn[k] = num(a.next())?; } }
                Some("sol") => { let v: Vec<&str> = a.collect(); self.loose_load(&v); }
                Some("pet") => { let v: Vec<&str> = a.collect(); self.pet_load(&v); }
                Some("region") => { let v: Vec<&str> = a.collect(); self.region_load(&v); }
                Some("stash") => { let p = [num(a.next())?, num(a.next())?, num(a.next())?]; let rest: Vec<&str> = a.collect();
                    // Ancien format (sans heure de la mort) : la dépouille repart de maintenant.
                    let (born, list) = match rest.first().and_then(|x| x.parse::<f64>().ok()) { Some(b) if !rest[0].contains(':') => (b, &rest[1..]), _ => { stash_v1 = true; (f64::NAN, &rest[..]) } };
                    let items: Vec<Stack> = list.iter().filter_map(|c| { let f: Vec<&str> = c.split(':').collect(); let n: f64 = f.get(1)?.parse().ok()?; let w: f64 = f.get(2).and_then(|x| x.parse().ok()).unwrap_or(0.0); stack(f[0], n, w) }).collect(); if !items.is_empty() { stashes.push(Stash { p, items, born }); } }
                // Les blocs sont sauvegardés par numéro ; la palette les retrouve par leur nom si la liste a changé.
                Some("palette") => remap = Some(a.map(|n| by_name(n).unwrap_or(0)).collect()),
                Some("chunk") => { let k = (num(a.next())? as i32, num(a.next())? as i32); let e = edits.entry(k).or_default(); for c in a { if let Some((i, id)) = c.split_once(':') { if let (Ok(i), Ok(id)) = (i.parse::<u32>(), id.parse::<Id>()) { e.insert(i, remap.as_ref().map_or(id, |r| r.get(id as usize).copied().unwrap_or(0))); } } } }
                _ => {}
            }
        }
        if stash_v1 { for s in &mut stashes { if s.born.is_nan() { s.born = self.hours; } } }
        for s in inv.iter().chain(self.equip.iter()).flatten() { self.seen.insert(s.item); }
        self.inv = inv; self.stashes = stashes; let mut edits = edits; /* Aethéria : les coulées que son eau bâtie avait faites en débordant (avant qu'elle ne coule plus d'elle-même) sont ôtées */
        for (k, e) in edits.iter_mut() { if crate::aetheria::inside(k.0 as f64 * CX as f64 + 16.0, k.1 as f64 * CX as f64 + 16.0) { e.retain(|_, b| !(crate::blocks::is_water(*b) && *b != crate::blocks::B::WATER)); } }
        self.world.set_edits(edits);
        // Une partie sauvée au moment de la mort reprend vivante, au point de départ.
        if self.vit[0] <= 0.0 { self.dead = Some(Death { cause: "", at: self.player.p }); self.respawn(); }
        Ok(())
    }
}
/// État du livre de recettes : catégorie (0 = tout), page, recette choisie, recherche en cours de saisie.
#[derive(Default, Clone, Debug)] pub struct Book { pub cat: usize, pub page: usize, pub sel: Option<usize>, pub search: String, pub typing: bool }
/// Liste des recettes du livre, dans l'ordre : favorites d'abord, puis faisables, puis le reste ; seulement celles qu'on connaît.
pub fn book(s: &Session, cat: Option<&str>, search: &str) -> Vec<usize> {
    let st = s.stations(); let q = search.to_lowercase();
    let mut v: Vec<usize> = recipes().iter().enumerate().filter(|(_, r)| s.known(r) && s.at_station.is_none_or(|(st, _)| r.at == st) && cat.is_none_or(|c| r.cat == c) && (q.is_empty() || item(r.out).is_some_and(|i| i.label.to_lowercase().contains(&q)))).map(|(i, _)| i).collect();
    v.sort_by_key(|i| { let r = &recipes()[*i]; (!s.fav.contains(r.out), !s.can_craft(r, &st), *i) }); v
}
/// Toutes les recettes, connues ou non (pour le compte « à découvrir »).
pub fn unknown(s: &Session) -> usize { recipes().iter().filter(|r| !s.known(r)).count() }
pub const BOOK_CATS: [(&str, &str); 8] = [("outils", "Outils"), ("matieres", "Matières"), ("batir", "Bâtir"), ("mobilier", "Mobilier"), ("decor", "Décor"), ("ateliers", "Ateliers"), ("vivres", "Vivres"), ("habits", "Habits")];

/// Ce qu'on sème : le premier stade de la culture.
pub fn sow(item: &str) -> Option<Id> { match item { "seeds" => Some(B::WHEAT_0), "carrot" => Some(B::CARROT_0), "potato" => Some(B::POTATO_0), _ => None } }
/// Le premier stade de la culture dont `b` est un stade (les quatre stades se suivent dans le registre).
pub fn crop_first(b: Id) -> Option<Id> { [B::WHEAT_0, B::CARROT_0, B::POTATO_0].into_iter().find(|f| (*f..=*f + 3).contains(&b)) }

/// Un ouvrage à l'atelier : la recette, « tout » ou une fois, le temps passé et sa durée, ses temps (coups, traits de scie…).
#[derive(Clone, Copy, Debug)]
pub struct Job { pub r: usize, pub all: bool, pub t: f64, pub dur: f64, pub beats: u32, pub at: Station, pub made: u32 }
impl Job {
    pub fn time(at: Station) -> f64 { match at { Station::Bench => 1.4, Station::Anvil => 2.2, Station::Furnace => 3.0, Station::Mason => 1.8, Station::Fire => 2.4, Station::Hand => 0.0 } }
    pub fn beats(at: Station) -> u32 { match at { Station::Bench => 4, Station::Anvil => 5, Station::Furnace => 3, Station::Mason => 6, Station::Fire => 3, Station::Hand => 1 } }
    /// L'avancement, de 0 à 1.
    pub fn progress(&self) -> f64 { (self.t / self.dur.max(0.01)).clamp(0.0, 1.0) }
    /// Le geste fait balancer le bras en troisième personne (marteau, ciseau, scie).
    pub fn swings(&self) -> bool { matches!(self.at, Station::Anvil | Station::Mason | Station::Bench) }
}
/// L'atelier qu'est ce bloc, s'il en est un (le feu de camp seulement allumé).
pub fn station_of(b: Id) -> Option<Station> { match b { B::WORKBENCH => Some(Station::Bench), B::FURNACE | B::FURNACE_LIT => Some(Station::Furnace), B::ANVIL => Some(Station::Anvil), B::MASON_BENCH => Some(Station::Mason), B::CAMPFIRE => Some(Station::Fire), _ => None } }

/// Une taille possible : `need` blocs posés donnent `n` exemplaires de `out`.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Cut { pub out: &'static str, pub n: u32, pub need: u32 }
/// Tout ce qu'on peut tirer d'un bloc à l'atelier de taille : ses formes (dalle, escalier, pilier, muret, pans de toit, poutres…)
/// et ses déclinaisons décoratives. Deux sources : les recettes qui ne consomment que ce bloc (l'atelier tient lieu d'outil),
/// et les formes de construction taillées dans cette matière. Rien pour un objet qui n'est pas un bloc.
/// Une cuisson : ce qui sort, combien, pour combien de matériau et de combustible.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Cook { pub out: &'static str, pub n: u32, pub need: u32, pub fuel: u32 }
/// Ce qu'un four ou un feu de camp tire d'un seul matériau (les recettes à plusieurs ingrédients restent au livre).
pub fn cook_variants(at: Station, src: &str) -> Vec<Cook> {
    if !matches!(at, Station::Furnace | Station::Fire) { return Vec::new(); }
    recipes().iter().filter(|r| r.at == at && r.artisan.is_none()).filter_map(|r| { let mats: Vec<&crate::data::Need> = r.need.iter().filter(|n| n.id != "fuel").collect(); if mats.len() != 1 || mats[0].keep || !members(mats[0].id).contains(&src) { return None; }
        Some(Cook { out: r.out, n: r.n, need: mats[0].n, fuel: r.need.iter().filter(|n| n.id == "fuel").map(|n| n.n).sum() }) }).collect()
}
/// Ce qui brûle : au four le charbon, au feu de camp tout ce qui nourrit un feu.
pub fn burns(at: Station, id: &str) -> bool { match at { Station::Furnace => members("fuel").contains(&id), Station::Fire => def(id).is_some_and(|d| d.fuel > 0.0 && d.block.is_none_or(|b| !is_deco(b))), _ => false } }
pub fn cut_variants(src: &str) -> Vec<Cut> {
    // l'écran les redemande à chaque image : on garde la réponse
    static CACHE: std::sync::Mutex<Option<HashMap<String, Vec<Cut>>>> = std::sync::Mutex::new(None);
    if let Ok(mut g) = CACHE.lock() { let m = g.get_or_insert_with(HashMap::new); if let Some(v) = m.get(src) { return v.clone(); } let v = cut_compute(src); m.insert(src.to_string(), v.clone()); return v; }
    cut_compute(src)
}
fn cut_compute(src: &str) -> Vec<Cut> {
    use crate::shapes::{self, Kind};
    let Some(block) = by_name(src) else { return Vec::new() }; let mut out: Vec<Cut> = Vec::new();
    let is_block = |id: &str| by_name(id).is_some() && item(id).is_some();
    for r in recipes() { if r.artisan.is_some() || r.cat != "batir" || !is_block(r.out) || r.out == src { continue; } // les ouvrages de construction seulement : pas les meubles
        let used: Vec<&crate::data::Need> = r.need.iter().filter(|n| !n.keep).collect(); if used.len() != 1 || !members(used[0].id).contains(&src) { continue; }
        if !out.iter().any(|c| c.out == r.out) { out.push(Cut { out: r.out, n: r.n, need: used[0].n }); } }
    for b in BLOCKS.iter() { let Some(i) = shapes::info(b.id) else { continue }; if i.base != b.id || shapes::material(b.id) != block || b.id == block { continue; }
        let Some(it) = item(b.name) else { continue }; if out.iter().any(|c| c.out == it.id) { continue; }
        let n = match i.kind { Kind::Slab | Kind::VSlab => 2, Kind::Post => 3, Kind::Stairs | Kind::Pillar | Kind::Wall | Kind::Slope | Kind::Corner | Kind::Valley | Kind::Ridge | Kind::Peak | Kind::Brace | Kind::Elbow => 1,
            Kind::Sill | Kind::Cladding | Kind::Moulding | Kind::Pilaster | Kind::Quoin => 4, Kind::Fillet | Kind::Nub => 8, Kind::Column => 2, _ => continue }; // les formes taillées ; portes, échelles et fenêtres restent des recettes
        out.push(Cut { out: it.id, n, need: 1 }); }
    out
}
