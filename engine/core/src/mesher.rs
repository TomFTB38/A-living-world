//! Maillage : faces fusionnées, occlusion par sommet, lumière voxel (ciel et blocs), géométrie enrichie.
use crate::blocks::*;
use crate::det::{cos, hypot3, round, sin};
use crate::gen::WorldGen;
use crate::noise::{hash_int, Rng};

pub const VSIZE: usize = 20;
/// Couleur d'un champignon lumineux, fixée par sa position : le maillage et sa lumière colorée s'accordent.
/// Les couleurs des lumières colorées : les champignons (0 à 4), les cristaux violet, bleu, rose, blanc (5 à 8),
/// les lianes et la mousse lumineuses (9, 10).
pub const GLOW: [[f64; 3]; 11] = [[0.3, 0.85, 0.3], [0.18, 0.42, 0.95], [0.95, 0.32, 0.7], [0.62, 0.3, 0.95], [0.15, 0.75, 0.78], [0.66, 0.32, 1.0], [0.25, 0.6, 1.0], [1.0, 0.42, 0.78], [0.75, 0.85, 1.0], [0.2, 0.95, 0.85], [0.25, 0.85, 0.7]];
/// La portée d'une lumière colorée (0 : la portée courte des champignons).
pub fn glow_range(k: usize) -> f32 { match k { 5..=8 => 7.5, 9 | 10 => 4.0, _ => 0.0 } }
pub fn glow_color(x: i32, y: i32, z: i32) -> [f64; 3] { GLOW[(crate::noise::hash_int(x, y, z, 93) % 5) as usize] }
pub mod kind { pub const TEX: u8 = 0; pub const LEAF: u8 = 1; pub const FLAT: u8 = 2; pub const FOLIAGE: u8 = 3; pub const EMIT: u8 = 4; /** relief lointain : couleur unie déjà au carré, sans grain ; `rot` 1 pour l'eau */ pub const FAR: u8 = 5; /** la lave : sa matière est peinte et animée par le shader */ pub const LAVA: u8 = 6; }
use kind::*;
const PAD: i32 = 8; const W: i32 = CX as i32 + PAD * 2; const WW: i32 = W * W; const CHI: i32 = CH as i32;
const AO: [f64; 4] = [0.42, 0.62, 0.82, 1.0];
pub const POSK: f64 = 128.0;

// Conversions des tampons binaires du prototype : troncature, puis repli sur la largeur du type.
#[inline] fn u8c(v: f64) -> u8 { v as i64 as u8 }
#[inline] fn i8c(v: f64) -> u8 { v as i64 as u8 }
#[inline] fn i16c(v: f64) -> i16 { v as i64 as i16 }

/// Sommets de 20 octets : position i16 x3 + couche, normale i8 x3 + vent, ao, ciel, bloc, type, teinte rgb, rotation.
pub struct VBuf { pub data: Vec<u8>, pub n: usize, pub scale: f64, pub rot: u8 }
impl VBuf {
    pub fn new(cap: usize) -> Self { VBuf { data: Vec::with_capacity(cap * VSIZE), n: 0, scale: POSK, rot: 0 } }
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn v(&mut self, x: f64, y: f64, z: f64, layer: f64, nx: f64, ny: f64, nz: f64, wind: f64, ao: f64, sky: f64, blk: f64, kind: u8, r: f64, g: f64, b: f64) {
        let s = self.scale; let c = |v: f64| if v < 2.0 { u8c(v * 127.5) } else { 255 };
        let p = [i16c(round(x * s)), i16c(round(y * s)), i16c(round(z * s)), i16c(layer)];
        let d = &mut self.data;
        for q in p { d.extend_from_slice(&q.to_le_bytes()); }
        d.extend_from_slice(&[i8c(nx * 127.0), i8c(ny * 127.0), i8c(nz * 127.0), ((wind as i32) >> 1) as u8, u8c(ao), u8c(sky), u8c(blk), kind, c(r), c(g), c(b), self.rot]);
        self.n += 1;
    }
}

#[derive(Default)]
pub struct Mesh { pub opaque: Vec<u8>, pub deco: Vec<u8>, pub water: Vec<u8>, pub n_o: usize, pub n_d: usize, pub n_w: usize, pub ymin: i32, pub ymax: i32 }

/// Espace de travail réutilisable : un par fil.
/// Teintes des blocs pleins (une couleur de peinture, de laine, de bois teint posée sur une texture partagée) :
/// pour chaque bloc, l'indice de sa teinte dans une petite table sans doublons.
fn tints() -> &'static (Vec<u16>, Vec<[f64; 3]>) {
    static T: std::sync::OnceLock<(Vec<u16>, Vec<[f64; 3]>)> = std::sync::OnceLock::new();
    T.get_or_init(|| { let mut list: Vec<[f64; 3]> = vec![[1.0; 3]]; let idx = BLOCKS.iter().map(|b| { /* les feuillages teintés (sombres, dorés, rouges) gardent leur teinte de loin aussi */ match list.iter().position(|t| *t == b.tint) { Some(i) => i as u16, None => { list.push(b.tint); (list.len() - 1) as u16 } } }).collect(); (idx, list) })
}
#[inline(always)] fn tint_index(b: Id) -> u16 { tints().0[b as usize] }
pub struct Mesher { vol: Vec<Id>, sky: Vec<u8>, blk: Vec<u8>, m1: Vec<i64>, m2: Vec<i32> }
#[inline(always)] fn at(x: i32, y: i32, z: i32) -> i32 { x + PAD + (z + PAD) * W + y * WW }

impl Default for Mesher { fn default() -> Self { Self::new() } }
impl Mesher {
    pub fn new() -> Self { let n = (WW * CHI) as usize; Mesher { vol: vec![0; n], sky: vec![0; n], blk: vec![0; n], m1: vec![0; CX * CH], m2: vec![0; CX * CH] } }
    /// Pose un bloc dans le volume de travail (tests, aperçus) ; coordonnées locales au chunk.
    pub fn set(&mut self, x: i32, y: i32, z: i32, id: Id) { if let Some(v) = self.vol.get_mut(at(x, y, z) as usize) { *v = id; } }
    #[inline(always)] fn vk(&self, k: i32) -> Id { *self.vol.get(k as usize).unwrap_or(&0) }

    fn fill_volume(&mut self, get: &mut dyn FnMut(i32, i32) -> std::sync::Arc<Vec<Id>>, cx: i32, cz: i32) -> (i32, Vec<i32>) {
        let (cxi, pad) = (CX as i32, PAD);
        for dz in -1..=1 { for dx in -1..=1 {
            let c = get(cx + dx, cz + dz);
            let (x0, x1) = (if dx < 0 { cxi - pad } else { 0 }, if dx > 0 { pad } else { cxi });
            let (z0, z1) = (if dz < 0 { cxi - pad } else { 0 }, if dz > 0 { pad } else { cxi });
            for y in 0..CHI { for z in z0..z1 {
                let zz = z + dz * cxi + pad; let s = (x0 + z * cxi + y * cxi * cxi) as usize; let d = (x0 + dx * cxi + pad + zz * W + y * WW) as usize; let n = (x1 - x0) as usize;
                self.vol[d..d + n].copy_from_slice(&c[s..s + n]);
            } }
        } }
        let mut top = vec![0i32; WW as usize]; let mut ymax = 0;
        for i in 0..WW {
            let mut y = CHI - 1;
            while y > 0 && self.vol[(i + y * WW) as usize] == 0 { y -= 1; }
            top[i as usize] = y; if y > ymax { ymax = y; }
        }
        (ymax, top)
    }
    /// Dans les intérieurs listés par `aetheria::interieurs` (le palais de l'Éternité), le jour est relevé à un niveau
    /// minimal dans toutes les cases non opaques : une clarté diffuse, sans source.
    fn interieurs(&mut self, cx: i32, cz: i32) {
        let (x0, z0) = (cx * CX as i32 - PAD, cz * CX as i32 - PAD);
        for &(a, b, l) in crate::aetheria::interieurs() {
            let (xa, xb) = ((a[0] - x0).max(0), (b[0] - x0).min(W - 1)); let (za, zb) = ((a[2] - z0).max(0), (b[2] - z0).min(W - 1)); if xa > xb || za > zb { continue; }
            for y in a[1].max(0)..=b[1].min(CHI - 1) { for z in za..=zb { for x in xa..=xb { let k = (x + z * W + y * WW) as usize; if !is_opaque(self.vol[k]) && self.sky[k] < l { self.sky[k] = l; } } } }
        }
    }
    fn compute_light(&mut self, top: &[i32], ymax: i32) {
        self.sky.fill(0); self.blk.fill(0);
        let mut ylow = CHI;
        for i in 0..WW {
            let mut s = 15u8; let t = top[i as usize]; let mut y = CHI - 1;
            while y >= 0 {
                let k = (i + y * WW) as usize;
                if y > t { self.sky[k] = 15; y -= 1; continue; }
                let b = self.vol[k];
                if is_opaque(b) { if y < ylow { ylow = y; } break; }
                if is_leaf(b) { s = if s > 1 { s - 1 } else { 0 }; } else if is_wet(b) { s = s.saturating_sub(1); }
                self.sky[k] = s;
                y -= 1;
            }
        }
        // Une lanterne éclaire où qu'elle soit, même sous un toit ou dans une grotte : la lumière du ciel s'arrête au premier bloc, pas la sienne.
        for y in 0..=ymax.min(CHI - 1) { for i in 0..WW { let k = (i + y * WW) as usize; let e = emit(self.vol[k]); if e != 0 { self.blk[k] = e; if y - 15 < ylow { ylow = y - 15; } } } }
        let ylow = 1.max(ylow - 2); let yhi = (CHI - 2).min(ymax + 1);
        let vol = &self.vol;
        let relax = |l: &mut Vec<u8>| {
            let g = |l: &[u8], k: i32| l[k as usize] as i32 - 1;
            let mut y = yhi;
            while y >= ylow {
                for z in 1..W { for x in 1..W {
                    let k = x + z * W + y * WW;
                    if is_opaque(vol[k as usize]) { continue; }
                    let v = (l[k as usize] as i32).max(g(l, k - 1)).max(g(l, k - W)).max(g(l, k + WW));
                    l[k as usize] = v as u8;
                } }
                y -= 1;
            }
            for y in ylow..=yhi { for z in (0..=W - 2).rev() { for x in (0..=W - 2).rev() {
                let k = x + z * W + y * WW;
                if is_opaque(vol[k as usize]) { continue; }
                let v = (l[k as usize] as i32).max(g(l, k + 1)).max(g(l, k + W)).max(g(l, k - WW));
                l[k as usize] = v as u8;
            } } }
        };
        relax(&mut self.sky); relax(&mut self.blk);
    }
    fn greedy(&mut self, out: &mut VBuf, ymin: i32, ymax: i32, lod: u8) {
        let solid_leaf = lod == 2;
        let tall = |b: Id| is_opaque(b) || (solid_leaf && is_leaf(b));
        for d in 0..3usize {
            let (u, v) = ((d + 1) % 3, (d + 2) % 3);
            let dims = [CX as i32, ymax - ymin + 1, CX as i32]; let off = [0, ymin, 0];
            for sign in [-1i32, 1] {
                let mut nrm = [0i32; 3]; nrm[d] = sign;
                let n_w = nrm[0] + nrm[2] * W + nrm[1] * WW;
                let u_w = match u { 0 => 1, 1 => WW, _ => W }; let v_w = match v { 0 => 1, 1 => WW, _ => W };
                for s in 0..dims[d] {
                    let mut any = false; let (nu, nv) = (dims[u], dims[v]);
                    self.m1[..(nu * nv) as usize].fill(-1);
                    let mut q = [0i32; 3];
                    for j in 0..nv { for i in 0..nu {
                        q[d] = s + off[d]; q[u] = i + off[u]; q[v] = j + off[v];
                        let k = at(q[0], q[1], q[2]); let b = self.vol[k as usize];
                        if !tall(b) { continue; }
                        let f = k + n_w; let ny = q[1] + nrm[1];
                        if ny < 0 { continue; }
                        let nb = if ny >= CHI { 0 } else { self.vk(f) };
                        if tall(nb) { continue; }
                        let di = if d == 0 { 0 } else if d == 2 { 3 } else if sign > 0 { 1 } else { 2 };
                        let (face, grain) = (BLOCKS[b as usize].dir_faces[di] as i32, BLOCKS[b as usize].grain[di] as i32);
                        let (mut ao, mut skyn, mut blkn) = (0i32, 0i32, 0i32);
                        for c in 0..4 {
                            let su = if c == 1 || c == 2 { 1 } else { -1 }; let sv = if c >= 2 { 1 } else { -1 };
                            let (a, e) = (f + su * u_w, f + sv * v_w); let g = a + sv * v_w;
                            let (va, ve, vg) = (self.vk(a), self.vk(e), self.vk(g));
                            let (s1, s2, s3) = (is_solid(va) as i32, is_solid(ve) as i32, is_solid(vg) as i32);
                            ao |= (if s1 != 0 && s2 != 0 { 0 } else { 3 - s1 - s2 - s3 }) << (c * 2);
                            let lk = |t: &[u8], i: i32| *t.get(i as usize).unwrap_or(&0) as i32;
                            let (mut n, mut ss, mut bb) = (1, lk(&self.sky, f), lk(&self.blk, f));
                            if !is_opaque(va) { ss += lk(&self.sky, a); bb += lk(&self.blk, a); n += 1; }
                            if !is_opaque(ve) { ss += lk(&self.sky, e); bb += lk(&self.blk, e); n += 1; }
                            if !is_opaque(vg) { ss += lk(&self.sky, g); bb += lk(&self.blk, g); n += 1; }
                            skyn |= (round(ss as f64 / n as f64) as i32) << (c * 4); blkn |= (round(bb as f64 / n as f64) as i32) << (c * 4);
                        }
                        let pos = (i + j * nu) as usize;
                        let tn = if di != 2 && snow_level(self.vk(k + WW)) > 0 { 2 } else { tone(b) }; // neige posée dessus : le bloc en reçoit un peu
                        self.m1[pos] = ((face << 8) | ao | (if is_leaf(b) { 1 << 24 } else { 0 }) | (grain << 25) | (tn << 28)) as i64 | (tint_index(b) as i64) << 32;
                        self.m2[pos] = skyn | (blkn << 16); any = true;
                    } }
                    if !any { continue; }
                    for j in 0..nv {
                        let mut i = 0;
                        while i < nu {
                            let c1 = self.m1[(i + j * nu) as usize];
                            if c1 == -1 { i += 1; continue; }
                            let c2 = self.m2[(i + j * nu) as usize];
                            let mut w = 1;
                            while i + w < nu && self.m1[(i + w + j * nu) as usize] == c1 && self.m2[(i + w + j * nu) as usize] == c2 { w += 1; }
                            let mut h = 1;
                            'o: while j + h < nv { for t in 0..w { let p = (i + t + (j + h) * nu) as usize; if self.m1[p] != c1 || self.m2[p] != c2 { break 'o; } } h += 1; }
                            for b in 0..h { for t in 0..w { self.m1[(i + t + (j + b) * nu) as usize] = -1; } }
                            q[d] = s + off[d] + if sign > 0 { 1 } else { 0 }; q[u] = i + off[u]; q[v] = j + off[v];
                            let (mut du, mut dv) = ([0i32; 3], [0i32; 3]); du[u] = w; dv[v] = h;
                            let px = [q[0], q[0] + du[0], q[0] + du[0] + dv[0], q[0] + dv[0]];
                            let py = [q[1], q[1] + du[1], q[1] + du[1] + dv[1], q[1] + dv[1]];
                            let pz = [q[2], q[2] + du[2], q[2] + du[2] + dv[2], q[2] + dv[2]];
                            out.rot = ((c1 >> 25) & 7) as u8; let t0 = TONES[((c1 >> 28) & 7) as usize]; let t1 = tints().1[((c1 >> 32) & 0xffff) as usize]; let tn = [t0[0] * t1[0], t0[1] * t1[1], t0[2] * t1[2]];
                            let (a0, a1, a2, a3) = (c1 & 3, (c1 >> 2) & 3, (c1 >> 4) & 3, (c1 >> 6) & 3);
                            let flip = if a0 + a2 < a1 + a3 { 1 } else { 0 }; let layer = ((c1 >> 8) & 0xffff) as f64; let kd = if c1 & (1 << 24) != 0 { LEAF } else { TEX };
                            for c in 0..4 {
                                let o = (if sign > 0 { (c + flip) & 3 } else { (4 - c + flip) & 3 }) as usize; let os = o as i32;
                                out.v(px[o] as f64, py[o] as f64, pz[o] as f64, layer, nrm[0] as f64, nrm[1] as f64, nrm[2] as f64, 0.0, AO[((c1 >> (os * 2)) & 3) as usize] * 255.0, (((c2 >> (os * 4)) & 15) * 17) as f64, (((c2 >> (16 + os * 4)) & 15) * 17) as f64, kd, tn[0], tn[1], tn[2]);
                            }
                            out.rot = 0;
                            i += w;
                        }
                    }
                }
            }
        }
    }

    /// lod 0 : proche, tout le décor ; 1 : moyen, décor simplifié ; 2 : loin, blocs seuls.
    pub fn mesh_chunk(&mut self, get: &mut dyn FnMut(i32, i32) -> std::sync::Arc<Vec<Id>>, cx: i32, cz: i32, lod: u8) -> Mesh {
        let (ymax, top) = self.fill_volume(get, cx, cz);
        self.compute_light(&top, ymax); self.interieurs(cx, cz);
        let mut ymin = 1;
        'scan: while ymin < ymax { for z in -1..=CX as i32 { for x in -1..=CX as i32 { if !is_opaque(self.vol[at(x, ymin, z) as usize]) { break 'scan; } } } ymin += 1; }
        ymin = 1.max(ymin - 1);
        let mut opaque = VBuf::new(40000); let mut deco = VBuf::new(if lod == 2 { 16 } else { 60000 }); let mut water = VBuf::new(4000);
        self.greedy(&mut opaque, ymin, ymax.min(CHI - 1), lod);
        for y in ymin..=ymax { for z in 0..CX as i32 { for x in 0..CX as i32 {
            let k = at(x, y, z); let b = self.vol[k as usize];
            // Un bloc de cristal à l'air libre : des prismes en sortent, dressés dessus, pendus dessous.
            if lod < 2 && is_crystal_block(b) { for (n, up) in [(k + WW, true), (k - WW, false)] { if n >= 0 && (n as usize) < self.vol.len() && self.vol[n as usize] == 0 { // (pas au-dessus du plafond du monde ni sous le fond)
                let (s, l) = (self.sky[n as usize] as f64 * 17.0, self.blk[n as usize] as f64 * 17.0); crystal_sprouts(&mut deco, BLOCKS[b as usize].faces[0] as f64, x as f64, y as f64 + if up { 1.0 } else { 0.0 }, z as f64, up, hash_int(cx * CX as i32 + x, y * 2 + up as i32, cz * CX as i32 + z, 77), s, l); } } }
            if b == 0 || is_opaque(b) { continue; }
            let (fx, fy, fz) = (x as f64, y as f64, z as f64);
            if is_lava(b) {
                // La lave : un bloc lumineux à la surface plus basse (7/8 pour une source, moins pour une coulée), pleine sous
                // de la lave ; ses flancs suivent la hauteur des voisines. Elle éclaire elle-même (sa lumière est la plus forte).
                let hl = |v: Id, up: Id| if is_lava(up) { 1.0 } else { 0.875 * lava_level(v) as f64 / 8.0 };
                let up = self.vk(k + WW); let h = hl(b, up); let layer = BLOCKS[b as usize].faces[0] as f64; let l = 255.0;
                let s = (self.sky[(k + WW).min(self.sky.len() as i32 - 1) as usize] as i32 * 17) as f64;
                if !is_lava(up) && !is_opaque(up) { for (a, e, c) in [(fx, fy + h, fz + 1.0), (fx + 1.0, fy + h, fz + 1.0), (fx + 1.0, fy + h, fz), (fx, fy + h, fz)] { opaque.v(a, e, c, layer, 0.0, 1.0, 0.0, 0.0, 255.0, s, l, LAVA, 1.0, 1.0, 1.0); } }
                let dn = self.vk(k - WW); if !is_lava(dn) && !is_opaque(dn) { for (a, e, c) in [(fx, fy, fz), (fx + 1.0, fy, fz), (fx + 1.0, fy, fz + 1.0), (fx, fy, fz + 1.0)] { opaque.v(a, e, c, layer, 0.0, -1.0, 0.0, 0.0, 255.0, s, l, LAVA, 1.0, 1.0, 1.0); } }
                let sides = [(k + 1, 1.0, 0.0, fx + 1.0, fz + 1.0, fx + 1.0, fz), (k - 1, -1.0, 0.0, fx, fz, fx, fz + 1.0), (k + W, 0.0, 1.0, fx, fz + 1.0, fx + 1.0, fz + 1.0), (k - W, 0.0, -1.0, fx + 1.0, fz, fx, fz)];
                for (n, nx, nz, ax, az, bx2, bz) in sides {
                    let v = self.vk(n); if is_opaque(v) { continue; } let low = if is_lava(v) { fy + hl(v, self.vk(n + WW)) } else { fy }; if low >= fy + h - 0.01 { continue; }
                    for (a, e, c) in [(ax, low, az), (bx2, low, bz), (bx2, fy + h, bz), (ax, fy + h, az)] { opaque.v(a, e, c, layer, nx, 0.0, nz, 0.0, 255.0, s, l, LAVA, 1.0, 1.0, 1.0); }
                }
            } else if is_wet(b) {
                // Une plante immergée : sa case se dessine comme une eau de source, la plante par-dessus.
                if is_aquatic(b) && lod < 2 { let l = self.blk[k as usize] as f64 * 17.0; self.deco_model(&mut deco, b, x, y, z, cx * CX as i32 + x, cz * CX as i32 + z, self.sky[k as usize] as f64 * 17.0, l, lod); }
                let lvl = |v: Id| -> u8 { if is_aquatic(v) { 8 } else { water_level(v) } };
                let up = self.vk(k + WW); let covered = is_wet(up); let top_y = if covered { fy + 1.0 } else { fy + 0.875 * lvl(b) as f64 / 8.0 };
                let s = (self.sky[(k + WW) as usize] as i32 * 17) as f64; let l = (self.blk[k as usize] as i32 * 17) as f64;
                // Hauteur d'une colonne voisine, et de chaque coin : l'eau qui coule forme une pente continue, pas des marches.
                let flowing = (-1..=1).any(|dz| (-1..=1).any(|dx| { let v = self.vk(k + dx + dz * W); is_water(v) && v != B::WATER }));
                let height = |n: i32| -> Option<f64> { let v = self.vk(n); if is_wet(v) { Some(if is_wet(self.vk(n + WW)) { 1.0 } else { 0.875 * lvl(v) as f64 / 8.0 }) } else if is_opaque(v) { None } else { Some(0.0) } };
                let corner = |cx: i32, cz: i32| -> f64 {
                    if !flowing || covered { return top_y; }
                    let (mut sum, mut n) = (top_y - fy, 1.0); for q in [k + cx, k + cz * W, k + cx + cz * W] { if let Some(h) = height(q) { sum += h; n += 1.0; } } fy + (sum / n).max(0.04)
                };
                let (c00, c10, c11, c01) = (corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1));
                if !covered && !is_opaque(up) {
                    // écume au pied des chutes
                    let mut foam = 0.0;
                    'f: for dz in -2..=2 { for dx in -2..=2 { if is_water(self.vk(k + dx + dz * W + WW * 2)) { foam = 1.6; break 'f; } } }
                    for (a, e, c) in [(fx, c01, fz + 1.0), (fx + 1.0, c11, fz + 1.0), (fx + 1.0, c10, fz), (fx, c00, fz)] { water.v(a, e, c, 0.0, 0.0, 1.0, 0.0, 0.0, 255.0, s, l, 0, foam, 1.0, 1.0); }
                }
                let sides = [(k + 1, 1.0, 0.0, fx + 1.0, fz + 1.0, fx + 1.0, fz, c11, c10), (k - 1, -1.0, 0.0, fx, fz, fx, fz + 1.0, c00, c01), (k + W, 0.0, 1.0, fx, fz + 1.0, fx + 1.0, fz + 1.0, c01, c11), (k - W, 0.0, -1.0, fx + 1.0, fz, fx, fz, c10, c00)];
                for (n, nx, nz, ax, az, bx, bz, ca, cb) in sides {
                    let v = self.vk(n); if is_opaque(v) { continue; }
                    let mut low = fy;
                    if is_wet(v) { if !flowing { continue; } low = fy + height(n).unwrap_or(0.0); if low >= ca.max(cb) - 0.01 { continue; } }
                    let ss = (self.sky[n as usize].max(self.sky[k as usize]) as i32 * 17) as f64;
                    for (a, e, c) in [(ax, low, az), (bx, low, bz), (bx, cb.max(low), bz), (ax, ca.max(low), az)] { water.v(a, e, c, 0.0, nx, 0.0, nz, 0.0, 255.0, ss, l, 0, 1.0, 1.0, 1.0); }
                }
            } else if is_leaf(b) && lod < 2 {
                let exposed = [k + 1, k - 1, k + W, k - W, k + WW, k - WW].iter().any(|n| !is_solid(self.vk(*n)));
                if exposed { leaf_cubes(&mut opaque, b, fx, fy, fz, cx * CX as i32 + x, y, cz * CX as i32 + z, self.sky[k as usize] as f64 * 17.0, self.blk[k as usize] as f64 * 17.0, lod); }
            } else if is_deco(b) && (lod < 2 || emit(b) != 0 || b == B::FENCE || crate::shapes::is_roof(b)) { // les toits restent visibles de loin
                let l = self.blk[k as usize].max(emit(b)) as f64 * 17.0;
                self.deco_model(&mut deco, b, x, y, z, cx * CX as i32 + x, cz * CX as i32 + z, self.sky[k as usize] as f64 * 17.0, l, lod);
                // La verrière : ses carreaux passent avec l'eau, translucides (un voile bleuté, les reflets du ciel et du
                // soleil) ; vert à 0 dans la teinte : le nuanceur de l'eau les traite en verre. Les deux sens, vus du dedans.
                let mdl = BLOCKS[b as usize].model;
                if mdl == Some("verriere") {
                    let ss = self.sky[k as usize] as f64 * 17.0;
                    for (n, nx, ny, nz) in [(k + 1, 1.0, 0.0, 0.0), (k - 1, -1.0, 0.0, 0.0), (k + WW, 0.0, 1.0, 0.0), (k - WW, 0.0, -1.0, 0.0), (k + W, 0.0, 0.0, 1.0), (k - W, 0.0, 0.0, -1.0)] {
                        let v = self.vk(n); let vm = BLOCKS[v as usize].model; if is_opaque(v) || vm == Some("verriere") || (ny > 0.0 && vm == Some("verriere_pente")) { continue; }
                        let q: [[f64; 3]; 4] = if nx != 0.0 { let xx = if nx > 0.0 { fx + 1.0 } else { fx }; [[xx, fy, fz], [xx, fy, fz + 1.0], [xx, fy + 1.0, fz + 1.0], [xx, fy + 1.0, fz]] }
                            else if ny != 0.0 { let yy = if ny > 0.0 { fy + 1.0 } else { fy }; [[fx, yy, fz], [fx + 1.0, yy, fz], [fx + 1.0, yy, fz + 1.0], [fx, yy, fz + 1.0]] }
                            else { let zz = if nz > 0.0 { fz + 1.0 } else { fz }; [[fx, fy, zz], [fx + 1.0, fy, zz], [fx + 1.0, fy + 1.0, zz], [fx, fy + 1.0, zz]] };
                        for o in [[0, 1, 2, 3], [3, 2, 1, 0]] { for i in o { water.v(q[i][0], q[i][1], q[i][2], 0.0, nx, ny, nz, 0.0, 255.0, ss, l, 0, 0.0, 0.0, 1.0); } }
                    }
                } else if mdl == Some("verriere_pente") {
                    // le carreau en pente : le plan incliné (des deux côtés), et les deux demi-faces des bouts quand elles donnent dehors
                    let ss = self.sky[k as usize] as f64 * 17.0; let f = BLOCKS[b as usize].name.chars().last().and_then(|c| c.to_digit(10)).unwrap_or(0);
                    let (x0, x1, y0, y1, z0, z1) = (fx, fx + 1.0, fy, fy + 1.0, fz, fz + 1.0); let r2 = std::f64::consts::FRAC_1_SQRT_2;
                    let (q, nrm): ([[f64; 3]; 4], [f64; 3]) = match f { 0 => ([[x0, y0, z0], [x1, y0, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, r2, -r2]), 2 => ([[x0, y0, z1], [x1, y0, z1], [x1, y1, z0], [x0, y1, z0]], [0.0, r2, r2]),
                        1 => ([[x0, y0, z0], [x0, y0, z1], [x1, y1, z1], [x1, y1, z0]], [-r2, r2, 0.0]), _ => ([[x1, y0, z0], [x1, y0, z1], [x0, y1, z1], [x0, y1, z0]], [r2, r2, 0.0]) };
                    for o in [[0, 1, 2, 3], [3, 2, 1, 0]] { for i in o { water.v(q[i][0], q[i][1], q[i][2], 0.0, nrm[0], nrm[1], nrm[2], 0.0, 255.0, ss, l, 0, 0.0, 0.0, 1.0); } }
                    let bouts: [(i32, [[f64; 3]; 4], [f64; 3]); 2] = if f % 2 == 0 { let (lo, hi) = if f == 0 { (z0, z1) } else { (z1, z0) };
                        [(k - 1, [[x0, y0, lo], [x0, y0, hi], [x0, y1, hi], [x0, y1, hi]], [-1.0, 0.0, 0.0]), (k + 1, [[x1, y0, lo], [x1, y0, hi], [x1, y1, hi], [x1, y1, hi]], [1.0, 0.0, 0.0])] }
                        else { let (lo, hi) = if f == 1 { (x0, x1) } else { (x1, x0) };
                        [(k - W, [[lo, y0, z0], [hi, y0, z0], [hi, y1, z0], [hi, y1, z0]], [0.0, 0.0, -1.0]), (k + W, [[lo, y0, z1], [hi, y0, z1], [hi, y1, z1], [hi, y1, z1]], [0.0, 0.0, 1.0])] };
                    for (n, t, nn) in bouts { let v = self.vk(n); if is_opaque(v) || BLOCKS[v as usize].model == mdl { continue; } for o in [[0, 1, 2, 3], [3, 2, 1, 0]] { for i in o { water.v(t[i][0], t[i][1], t[i][2], 0.0, nn[0], nn[1], nn[2], 0.0, 255.0, ss, l, 0, 0.0, 0.0, 1.0); } } }
                }
            }
        } } }
        Mesh { n_o: opaque.n, n_d: deco.n, n_w: water.n, opaque: opaque.data, deco: deco.data, water: water.data, ymin, ymax: ymax + 2 }
    }

    #[allow(clippy::too_many_arguments)]
    /// Un bloc de décor. Un modèle d'une autre essence que le chêne (porte, coffre, chaise…) est dessiné en chêne, puis
    /// repeint dans son bois (`bois::repeindre`) ; les formes de planches ont déjà leur matière.
    pub fn deco_model(&self, o: &mut VBuf, b: Id, xi: i32, yi: i32, zi: i32, wx: i32, wz: i32, s: f64, l: f64, lod: u8) {
        if crate::battants::cache(wx, yi, wz) { return; } // un battant en mouvement : la pièce mobile le dessine
        let w = crate::bois::de(b);
        if w != 0 && !matches!(BLOCKS[b as usize].model, Some("slab" | "stairs" | "slope")) { let n0 = o.n; self.deco_brut(o, crate::bois::chene(b), xi, yi, zi, wx, wz, s, l, lod); crate::bois::repeindre(o, n0, o.n, w); }
        else { self.deco_brut(o, b, xi, yi, zi, wx, wz, s, l, lod); }
    }
    fn deco_brut(&self, o: &mut VBuf, b: Id, xi: i32, yi: i32, zi: i32, wx: i32, wz: i32, s: f64, l: f64, lod: u8) {
        let (x, y, z) = (xi as f64, yi as f64, zi as f64);
        let mut r = Rng::new(hash_int(wx, yi, wz, 91)); let m = BLOCKS[b as usize].model.unwrap_or("");
        let r_ = &mut r; let picked = BLOCKS[b as usize].name.ends_with("_picked"); // buisson cueilli : même forme, sans les baies
        let voxel = |dx: i32, dy: i32, dz: i32| self.vk(at(xi + dx, yi + dy, zi + dz));
        // Les pointes de cristal : une grappe de vrais prismes hexagonaux, la grande au milieu, deux petites penchées.
        { let n = BLOCKS[b as usize].name; if n.starts_with("crystal_") && n.contains("_point_") {
            let up = n.contains("_up_"); let size = n.chars().last().and_then(|c| c.to_digit(10)).unwrap_or(1) as f64; let layer = BLOCKS[crate::shapes::material(b) as usize].faces[0] as f64;
            let base = if up { y } else { y + 1.0 }; let d = if up { 1.0 } else { -1.0 }; let len = 0.55 + 0.2 * size;
            let j = |k: u32| (hash_int(wx, yi + k as i32 * 7, wz, 31 + k as i32) as f64 / u32::MAX as f64) - 0.5;
            crystal_prism(o, [x + 0.5 + 0.1 * j(1), base, z + 0.5 + 0.1 * j(2)], [0.12 * j(3), d, 0.12 * j(4)], len, 0.11 + 0.025 * size, layer, s, l);
            for (k, a) in [(5u32, 0.0f64), (6, 2.4)] { let ang = a + 3.0 * j(k); let (ox, oz) = (ang.cos() * 0.24, ang.sin() * 0.24);
                crystal_prism(o, [x + 0.5 + ox, base, z + 0.5 + oz], [ox * 1.6, d, oz * 1.6], len * (0.45 + 0.2 * (j(k + 4) + 0.5)), 0.09 + 0.02 * size, layer, s, l); }
            return; } }
        match m {
            // Meubles et objets de décor : meubles.rs, tournés vers celui qui les a posés.
            // Les barrières (balustrades, garde-corps, palissade) se raccordent à leurs voisines : angles, T, croix.
            _ if crate::meubles::is_railing(m) => { let j = |dx: i32, dz: i32| crate::shapes::railing_joins(voxel(dx, 0, dz));
                let f = BLOCKS[b as usize].name.rsplit_once('@').and_then(|(_, d)| d.parse().ok()).unwrap_or(0u8);
                crate::meubles::railing(o, m, x, y, z, s, l, crate::meubles::railing_sides([j(1, 0), j(-1, 0), j(0, 1), j(0, -1)], f)); return; }
            // le coffre se tourne vers l'espace libre si sa serrure donne contre un mur (`mobilier::chest_facing`)
            "chest" | "chest_open" | "legendary_chest" | "legendary_chest_open" | "ether_chest" | "ether_chest_open" => {
                // le sens (vers l'espace libre) et la moitié d'un grand coffre ; le voisin est lu avec son essence d'origine
                let b0 = { let v = voxel(0, 0, 0); if crate::blocks::is_chest(v) { v } else { b } };
                let get = |dx: i32, dz: i32| if dx == 0 && dz == 0 { b0 } else { voxel(dx, 0, dz) }; let (f, cote) = crate::mobilier::chest_side(&get);
                crate::meubles::draw(o, m, &format!("{m}@{f}{}", ["#g", "", "#d"][(cote + 1) as usize]), x, y, z, s, l, r_); return; }
            _ if crate::meubles::has(m) => { crate::meubles::draw(o, m, BLOCKS[b as usize].name, x, y, z, s, l, r_); return; }
            // Construction : la géométrie vient de shapes.rs (la même que les collisions), texturée dans sa matière.
            "slab" | "stairs" | "pillar" | "wall" | "dripstone" => {
                let Some(i) = crate::shapes::info(b) else { return }; let mat = &BLOCKS[crate::shapes::material(b) as usize]; let layer = mat.faces[0] as f64; let t = mat.tint; // la teinte de la matière (l'or ancien : un marbre doré)
                for bb in crate::shapes::geometry(i) { tbox_rgb(o, x, y, z, inset(bb), layer, s, l, t); }
                return;
            }
            // Couverture : pentes, arêtiers, noues, faîtages et épis, en vraies faces inclinées et en triangles, dans la matière du toit.
            "slope" => {
                let Some(i) = crate::shapes::info(b) else { return }; let mat = &BLOCKS[crate::shapes::material(b) as usize]; let layer = mat.faces[0] as f64; let t = mat.tint; let (faces, inner) = crate::shapes::roof_faces(i);
                o.rot = if i.facing % 2 == 0 { 2 } else { 1 }; // les rangs de tuiles courent parallèles au faîte, sans tourner d'un bloc à l'autre
                for q in faces {
                    let (e1, e2) = ([q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]], [q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]]);
                    let mut n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]]; let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9); n = n.map(|v| v / len);
                    let c = [(q[0][0] + q[1][0] + q[2][0]) / 3.0 - inner[0], (q[0][1] + q[1][1] + q[2][1]) / 3.0 - inner[1], (q[0][2] + q[1][2] + q[2][2]) / 3.0 - inner[2]];
                    if n[0] * c[0] + n[1] * c[1] + n[2] * c[2] < 0.0 { n = n.map(|v| -v); }
                    let ao = if n[1] > 0.3 { 255.0 } else if n[1] < -0.5 { 170.0 } else { 220.0 };
                    for p in q { o.v(x + p[0], y + p[1], z + p[2], layer, n[0], n[1], n[2], 0.0, ao, s, l, kind::TEX, t[0], t[1], t[2]); }
                }
                o.rot = 0; return;
            }
            "trapdoor" => {
                // Battant de planches plus sombres.
                let Some(i) = crate::shapes::info(b) else { return }; let layer = BLOCKS[B::PLANKS as usize].faces[0] as f64;
                for bb in crate::shapes::geometry(i) { tbox(o, x, y, z, inset(bb), layer, s, l, 0.72); }
                return;
            }
            "door" => { let Some(i) = crate::shapes::info(b) else { return }; door_leaf(o, x, y, z, i, s, l); return; }
            "ladder" => {
                // Deux montants et des barreaux, plaqués contre le mur.
                let Some(i) = crate::shapes::info(b) else { return }; let bb = crate::shapes::ladder_box(i.facing); let along_x = bb[3] - bb[0] > bb[5] - bb[2];
                let wood = |o: &mut VBuf, a0: f64, a1: f64, y0: f64, y1: f64, k: f64| { if along_x { bx3(o, x + a0, y + y0, z + bb[2], x + a1, y + y1, z + bb[5], 0.5 * k, 0.34 * k, 0.18 * k, 0.0, s, l); } else { bx3(o, x + bb[0], y + y0, z + a0, x + bb[3], y + y1, z + a1, 0.5 * k, 0.34 * k, 0.18 * k, 0.0, s, l); } };
                wood(o, 0.12, 0.22, 0.0, 1.0, 0.85); wood(o, 0.78, 0.88, 0.0, 1.0, 0.85);
                for h in [0.12, 0.37, 0.62, 0.87] { wood(o, 0.22, 0.78, h, h + 0.07, 1.0); }
                return;
            }
            "verriere_pente" => { return; } // le verre seul : ses carreaux passent avec l'eau
            "verriere" => {
                // Du verre (les carreaux eux-mêmes passent avec l'eau, translucides) serti d'or : un montant toutes les trois
                // cases seulement (de grandes vitres) et tout autour du vitrage, sur chaque face qui donne dehors.
                let or = [0.92, 0.72, 0.3]; let t = 0.07; let me = BLOCKS[b as usize].model; let g = [wx, yi, wz];
                let same = |dx: i32, dy: i32, dz: i32| BLOCKS[voxel(dx, dy, dz) as usize].model == me;
                for (dx, dy, dz) in [(-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)] {
                    if same(dx, dy, dz) || is_opaque(voxel(dx, dy, dz)) || (dy > 0 && BLOCKS[voxel(dx, dy, dz) as usize].model == Some("verriere_pente")) { continue; }
                    let n = [dx, dy, dz]; let ax = if dx != 0 { 0 } else if dy != 0 { 1 } else { 2 }; let (p0, p1) = if n[ax] < 0 { (0.0, t) } else { (1.0 - t, 1.0) };
                    // les deux autres axes : un montant le long de chaque bord de la face, s'il tombe sur la grille ou au bord du vitrage
                    for (e, f) in [((ax + 1) % 3, (ax + 2) % 3), ((ax + 2) % 3, (ax + 1) % 3)] { for side in [0, 1] {
                        let mut d = [0, 0, 0]; d[e] = if side == 0 { -1 } else { 1 }; let bord = !same(d[0], d[1], d[2]);
                        if !bord && (g[e] + side).rem_euclid(3) != 0 { continue; }
                        let mut lo = [0.0f64; 3]; let mut hi = [1.0f64; 3]; lo[ax] = p0; hi[ax] = p1;
                        if side == 0 { lo[e] = 0.0; hi[e] = t; } else { lo[e] = 1.0 - t; hi[e] = 1.0; } let _ = f;
                        bx3(o, x + lo[0], y + lo[1], z + lo[2], x + hi[0], y + hi[1], z + hi[2], or[0], or[1], or[2], 0.0, s, l);
                    } }
                }
                return;
            }
            "window" => {
                // Cadre de bois, croisillon, et quatre carreaux de verre bleuté légèrement en retrait.
                let Some(i) = crate::shapes::info(b) else { return }; let g = crate::shapes::geometry(i)[0]; let along_x = g[3] - g[0] > g[5] - g[2];
                let part = |o: &mut VBuf, a0: f64, a1: f64, y0: f64, y1: f64, inset: f64, c: [f64; 3]| { if along_x { bx3(o, x + a0, y + y0, z + g[2] + inset, x + a1, y + y1, z + g[5] - inset, c[0], c[1], c[2], 0.0, s, l); } else { bx3(o, x + g[0] + inset, y + y0, z + a0, x + g[3] - inset, y + y1, z + a1, c[0], c[1], c[2], 0.0, s, l); } };
                // Un cadre fin et une croisée légère : le verre est clair, on voit au travers.
                let wood = [0.46, 0.3, 0.16];
                part(o, 0.0, 1.0, 0.0, 0.07, 0.0, wood); part(o, 0.0, 1.0, 0.93, 1.0, 0.0, wood); part(o, 0.0, 0.07, 0.07, 0.93, 0.0, wood); part(o, 0.93, 1.0, 0.07, 0.93, 0.0, wood);
                part(o, 0.485, 0.515, 0.07, 0.93, 0.03, wood); part(o, 0.07, 0.93, 0.485, 0.515, 0.03, wood);
                // La fenêtre éclairée reste transparente : seule une lueur chaude, très fine, borde l'intérieur du cadre et la
                // croisée (la lumière du bloc fait le reste, dans la pièce et sur la façade).
                if BLOCKS[b as usize].name.starts_with("window_lit") { let k = [1.15, 0.8, 0.4]; let (m0, m1) = if along_x { (g[2], g[5]) } else { (g[0], g[3]) }; let (a, c) = ((m0 + m1) * 0.5 - 0.035, (m0 + m1) * 0.5 + 0.035);
                    let lueur = |o: &mut VBuf, p0: f64, p1: f64, y0: f64, y1: f64| { if along_x { bx(o, x + p0, y + y0, z + a, x + p1, y + y1, z + c, k[0], k[1], k[2], 0.0, s, 255.0, EMIT, false, 0.0, 255.0); } else { bx(o, x + a, y + y0, z + p0, x + c, y + y1, z + p1, k[0], k[1], k[2], 0.0, s, 255.0, EMIT, false, 0.0, 255.0); } };
                    lueur(o, 0.07, 0.93, 0.07, 0.095); lueur(o, 0.07, 0.93, 0.905, 0.93); lueur(o, 0.07, 0.095, 0.07, 0.93); lueur(o, 0.905, 0.93, 0.07, 0.93); lueur(o, 0.47, 0.53, 0.07, 0.93); lueur(o, 0.07, 0.93, 0.47, 0.53); }
                return;
            }
            "barrel" => {
                // Un fût rond et bombé (trois tronçons tournés), deux cercles de fer, un fond de planches en retrait.
                let (cx, cz) = (x + 0.5, z + 0.5); let t = 0.9 + 0.2 * r_.next(); let wood = [0.5 * t, 0.33 * t, 0.18 * t];
                for (y0, y1, ra, rb) in [(0.0, 0.3, 0.35, 0.41), (0.3, 0.7, 0.41, 0.41), (0.7, 1.0, 0.41, 0.35)] { cyl(o, [cx, y + y0, cz], [cx, y + y1, cz], ra, rb, if y0 > 0.0 && y1 < 1.0 { 0.0 } else { 0.0 }, wood, mat_layer("planks") as f64, s, l, 16); }
                for hy in [0.2, 0.8] { cyl(o, [cx, y + hy - 0.035, cz], [cx, y + hy + 0.035, cz], 0.405, 0.405, 0.9, [0.2, 0.2, 0.22], -1.0, s, l, 16); }
                cyl(o, [cx, y + 0.955, cz], [cx, y + 1.0, cz], 0.355, 0.355, 0.86, [wood[0] * 0.8, wood[1] * 0.8, wood[2] * 0.8], mat_layer("planks") as f64, s, l, 16);
                return;
            }
            "lantern" => {
                bx3(o, x + 0.32, y, z + 0.32, x + 0.68, y + 0.08, z + 0.68, 0.16, 0.1, 0.06, 0.0, s, l);
                bx(o, x + 0.36, y + 0.08, z + 0.36, x + 0.64, y + 0.54, z + 0.64, 2.0, 1.3, 0.5, 0.0, s, 255.0, EMIT, false, 0.0, 255.0);
                bx3(o, x + 0.32, y + 0.54, z + 0.32, x + 0.68, y + 0.62, z + 0.68, 0.16, 0.1, 0.06, 0.0, s, l);
                return;
            }
            "cobweb" => {
                // Toile : deux nappes croisées, chacune faite de huit rayons et de trois cercles de fil — de vrais fils, pas un panneau.
                let c = [x + 0.5, y + 0.5, z + 0.5]; let col = [0.86, 0.86, 0.84]; let t = 0.012;
                for (ux, uz) in [(0.7071, 0.7071), (0.7071, -0.7071)] {
                    for k in 0..8 { let a = k as f64 * std::f64::consts::FRAC_PI_4; let (ca, sa) = (cos(a), sin(a)); let h = 0.5 * if k % 2 == 0 { 1.0 } else { 1.3 };
                        obox(o, c, [[ux * ca * h, sa * h, uz * ca * h], [-ux * sa * t, ca * t, -uz * sa * t], [-uz * t, 0.0, ux * t]], col, -1.0, s, l); }
                    for ring in [0.16, 0.3, 0.44] { for k in 0..8 { let a = (k as f64 + 0.5) * std::f64::consts::FRAC_PI_4; let (ca, sa) = (cos(a), sin(a)); let half = ring * 0.4;
                        obox(o, [c[0] + ux * ca * ring * 0.93, c[1] + sa * ring * 0.93, c[2] + uz * ca * ring * 0.93], [[-ux * sa * half, ca * half, -uz * sa * half], [ux * ca * t, sa * t, uz * ca * t], [-uz * t, 0.0, ux * t]], col, -1.0, s, l); } }
                }
                return;
            }
            "glow_jar" => {
                // Bocal à scarabée : un pot de verre trapu et son couvercle de bois ; dedans, la lueur bleu-vert qui va et vient.
                let (cx, cz) = (x + 0.5, z + 0.5); let g = GLOW[9];
                cyl(o, [cx, y, cz], [cx, y + 0.34, cz], 0.17, 0.17, 0.0, [0.62, 0.8, 0.82], -1.0, s, l, 12); cyl(o, [cx, y + 0.34, cz], [cx, y + 0.4, cz], 0.17, 0.11, 0.0, [0.62, 0.8, 0.82], -1.0, s, l, 12);
                cyl(o, [cx, y + 0.4, cz], [cx, y + 0.46, cz], 0.13, 0.13, 0.0, [0.45, 0.3, 0.17], -1.0, s, l, 12);
                bx(o, cx - 0.06, y + 0.1, cz - 0.172, cx + 0.06, y + 0.24, cz + 0.172, g[0], g[1], g[2], 0.0, s, 255.0, EMIT, false, 0.0, 255.0); bx(o, cx - 0.172, y + 0.1, cz - 0.06, cx + 0.172, y + 0.24, cz + 0.06, g[0], g[1], g[2], 0.0, s, 255.0, EMIT, false, 0.0, 255.0);
                return;
            }
            "glow_vine" => {
                // Liane lumineuse : un fil sombre, des perles turquoise qui luisent dans le noir.
                for _ in 0..r_.int(1, 2) {
                    let a = x + r_.range(0.2, 0.8); let c = z + r_.range(0.2, 0.8);
                    bx(o, a - 0.018, y, c - 0.018, a + 0.018, y + 1.0, c + 0.018, 0.08, 0.22, 0.2, 70.0, s, l, FOLIAGE, false, 90.0, 255.0);
                    for k in 0..3 { let yy = y + 0.12 + k as f64 * 0.31 + r_.range(-0.04, 0.04); let q = r_.range(0.03, 0.05); let (dx, dz) = (r_.range(-0.07, 0.07), r_.range(-0.07, 0.07));
                        let c2 = GLOW[9]; bx(o, a + dx - q, yy, c + dz - q, a + dx + q, yy + q * 1.6, c + dz + q, c2[0], c2[1], c2[2], 60.0, s, 255.0, EMIT, true, 60.0, 255.0); }
                }
                return;
            }
            "roots" => {
                // Racines qui percent la voûte : des brins bruns qui se tordent et s'effilent vers le bas.
                for _ in 0..r_.int(2, 3) {
                    let (mut a, mut c) = (x + r_.range(0.25, 0.75), z + r_.range(0.25, 0.75)); let mut w = r_.range(0.04, 0.07); let t = r_.range(0.8, 1.1);
                    for k in 0..4 { let (y0, y1) = (y + 1.0 - (k + 1) as f64 * 0.25, y + 1.0 - k as f64 * 0.25);
                        bx(o, a - w, y0, c - w, a + w, y1, c + w, 0.33 * t, 0.22 * t, 0.13 * t, 0.0, s, l, FLAT, false, 0.0, 255.0); a += r_.range(-0.05, 0.05); c += r_.range(-0.05, 0.05); w *= 0.82; }
                }
                return;
            }
            "rail" => {
                // Rail de mine : des traverses de bois, deux fers sur le dessus ; dans le sens du bloc.
                let along_x = BLOCKS[b as usize].name.ends_with("_x");
                let q = |o: &mut VBuf, a0: f64, b0: f64, y0: f64, a1: f64, b1: f64, y1: f64, cr: f64, cg: f64, cb: f64| if along_x { bx3(o, x + a0, y + y0, z + b0, x + a1, y + y1, z + b1, cr, cg, cb, 0.0, s, l) } else { bx3(o, x + b0, y + y0, z + a0, x + b1, y + y1, z + a1, cr, cg, cb, 0.0, s, l) };
                for k in 0..3 { let a0 = 0.06 + k as f64 * 0.33; q(o, a0, 0.08, 0.0, a0 + 0.2, 0.92, 0.06, 0.36, 0.24, 0.13); }
                for b0 in [0.2, 0.72] { q(o, 0.0, b0, 0.06, 1.0, b0 + 0.08, 0.13, 0.42, 0.4, 0.38); }
                return;
            }
            "vine" => {
                let n = r_.int(1, 2);
                for _ in 0..n {
                    let a = x + r_.range(0.2, 0.8); let c = z + r_.range(0.2, 0.8); let t = r_.range(0.8, 1.1);
                    bx(o, a - 0.02, y, c - 0.02, a + 0.02, y + 1.0, c + 0.02, 0.26 * t, 0.42 * t, 0.15 * t, 70.0, s, l, FOLIAGE, false, 90.0, 255.0);
                    if lod == 0 { for k in 0..3 {
                        let yy = y + 0.14 + k as f64 * 0.3; let q = r_.range(0.03, 0.055); let dx = r_.range(-0.09, 0.09); let dz = r_.range(-0.09, 0.09);
                        bx(o, a + dx - q, yy, c + dz - q, a + dx + q, yy + 0.07, c + dz + q, 0.3 * t, 0.5 * t, 0.17 * t, 80.0, s, l, FOLIAGE, true, 80.0, 255.0);
                    } }
                }
                return;
            }
            "fungus" => {
                let (dx, dz) = if is_opaque(voxel(1, 0, 0)) { (1.0, 0.0) } else if is_opaque(voxel(-1, 0, 0)) { (-1.0, 0.0) } else if is_opaque(voxel(0, 0, 1)) { (0.0, 1.0) } else if is_opaque(voxel(0, 0, -1)) { (0.0, -1.0) } else { return };
                let n = r_.int(2, 3);
                for i in 0..n {
                    let w = r_.range(0.2, 0.34); let yy = y + 0.2 + i as f64 * 0.26;
                    let a = x + 0.5 + dx * (0.5 - w * 0.75) + if dz != 0.0 { r_.range(-0.25, 0.25) } else { 0.0 };
                    let c = z + 0.5 + dz * (0.5 - w * 0.75) + if dx != 0.0 { r_.range(-0.25, 0.25) } else { 0.0 };
                    let t = r_.range(0.9, 1.1);
                    bx(o, a - w, yy, c - w, a + w, yy + 0.07, c + w, 0.82 * t, 0.68 * t, 0.5 * t, 0.0, s, l, FLAT, true, 0.0, 255.0);
                    bx3(o, a - w * 0.72, yy + 0.07, c - w * 0.72, a + w * 0.72, yy + 0.12, c + w * 0.72, 0.9 * t, 0.77 * t, 0.6 * t, 0.0, s, l);
                }
                return;
            }
            "campfire" => {
                // Feu de camp : un cercle de pierres, des bûches croisées, des flammes qui éclairent d'elles-mêmes.
                for k in 0..8 { let a = k as f64 * 0.785 + 0.2; let (cx, cz) = (x + 0.5 + cos(a) * 0.36, z + 0.5 + sin(a) * 0.36); let t = 0.85 + 0.25 * r_.next(); let q = 0.075 + 0.025 * r_.next(); bx3(o, cx - q, y, cz - q, cx + q, y + 0.11 + 0.04 * r_.next(), cz + q, 0.46 * t, 0.45 * t, 0.43 * t, 0.0, s, l); }
                bx3(o, x + 0.2, y, z + 0.44, x + 0.8, y + 0.12, z + 0.56, 0.36, 0.22, 0.12, 0.0, s, l); bx3(o, x + 0.44, y + 0.08, z + 0.2, x + 0.56, y + 0.2, z + 0.8, 0.3, 0.18, 0.1, 0.0, s, l);
                bx3(o, x + 0.38, y + 0.02, z + 0.38, x + 0.62, y + 0.06, z + 0.62, 0.1, 0.07, 0.05, 0.0, s, l); // braises
                if b != B::CAMPFIRE { return; } // feu éteint : cendres froides, sans flammes
                for (dx, dz, h, w, c) in [(0.0, 0.0, 0.52, 0.11, [2.4, 1.2, 0.3]), (0.09, 0.05, 0.36, 0.08, [2.2, 0.9, 0.2]), (-0.08, -0.06, 0.4, 0.08, [2.3, 1.0, 0.25]), (0.03, -0.1, 0.28, 0.06, [2.6, 1.6, 0.5])] {
                    let (cx, cz) = (x + 0.5 + dx, z + 0.5 + dz); bx(o, cx - w, y + 0.1, cz - w, cx + w, y + 0.1 + h, cz + w, c[0], c[1], c[2], 0.0, s, 255.0, EMIT, false, 0.0, 255.0);
                }
                return;
            }
            "furnace" => {
                // Four : un massif de pierres sèches, une gueule rougeoyante, une cheminée courte.
                let st = |o: &mut VBuf, a: f64, e: f64, c: f64, a1: f64, e1: f64, c1: f64, k: f64| bx3(o, x + a, y + e, z + c, x + a1, y + e1, z + c1, 0.5 * k, 0.48 * k, 0.45 * k, 0.0, s, l);
                for (i, (e, e1)) in [(0.0, 0.3), (0.3, 0.6), (0.6, 0.86)].iter().enumerate() { let k = 0.85 + 0.12 * (i as f64 % 2.0); st(o, 0.04, *e, 0.04, 0.96, *e1, 0.96, k); }
                st(o, 0.3, 0.86, 0.3, 0.7, 1.0, 0.7, 0.75); bx3(o, x + 0.36, y + 0.98, z + 0.36, x + 0.64, y + 1.0, z + 0.64, 0.08, 0.07, 0.06, 0.0, s, l);
                bx(o, x + 0.28, y + 0.08, z + 0.955, x + 0.72, y + 0.42, z + 0.97, 2.2, 0.8, 0.25, 0.0, s, 255.0, EMIT, false, 0.0, 255.0); // gueule
                return;
            }
            "anvil" => {
                // Enclume posée sur un billot : pied de bois, table d'acier, bigorne.
                bx3(o, x + 0.22, y, z + 0.22, x + 0.78, y + 0.45, z + 0.78, 0.42, 0.3, 0.18, 0.0, s, l); bx3(o, x + 0.2, y + 0.43, z + 0.2, x + 0.8, y + 0.47, z + 0.8, 0.5, 0.36, 0.22, 0.0, s, l);
                let m = |o: &mut VBuf, a: f64, e: f64, c: f64, a1: f64, e1: f64, c1: f64, k: f64| bx3(o, x + a, y + e, z + c, x + a1, y + e1, z + c1, 0.3 * k, 0.31 * k, 0.33 * k, 0.0, s, l);
                m(o, 0.36, 0.47, 0.32, 0.64, 0.62, 0.68, 0.9); m(o, 0.26, 0.62, 0.22, 0.74, 0.78, 0.78, 1.1); m(o, 0.36, 0.64, 0.78, 0.64, 0.75, 0.92, 1.0); m(o, 0.42, 0.66, 0.92, 0.58, 0.72, 0.99, 1.15);
                return;
            }
            "mason_bench" => {
                // Banc de taille : un établi bas et massif, un bloc dégrossi, un ciseau et une massette.
                let wood = |o: &mut VBuf, a: f64, e: f64, c: f64, a1: f64, e1: f64, c1: f64, k: f64| bx3(o, x + a, y + e, z + c, x + a1, y + e1, z + c1, 0.5 * k, 0.36 * k, 0.22 * k, 0.0, s, l);
                wood(o, 0.02, 0.6, 0.02, 0.98, 0.74, 0.98, 1.0); for (a, c) in [(0.05, 0.05), (0.79, 0.05), (0.05, 0.79), (0.79, 0.79)] { wood(o, a, 0.0, c, a + 0.16, 0.6, c + 0.16, 0.8); }
                bx3(o, x + 0.18, y + 0.74, z + 0.22, x + 0.6, y + 1.0, z + 0.62, 0.62, 0.6, 0.55, 0.0, s, l); bx3(o, x + 0.6, y + 0.74, z + 0.3, x + 0.68, y + 0.92, z + 0.5, 0.7, 0.68, 0.62, 0.0, s, l);
                bx3(o, x + 0.68, y + 0.74, z + 0.66, x + 0.9, y + 0.78, z + 0.7, 0.6, 0.6, 0.62, 0.0, s, l); bx3(o, x + 0.7, y + 0.74, z + 0.2, x + 0.86, y + 0.84, z + 0.3, 0.35, 0.34, 0.33, 0.0, s, l);
                return;
            }
            "bedroll" => {
                // Sac de couchage : une natte de fibres roulée en tête, une couverture de peau.
                bx3(o, x + 0.08, y, z + 0.02, x + 0.92, y + 0.06, z + 0.98, 0.56, 0.5, 0.3, 0.0, s, l); bx3(o, x + 0.1, y + 0.06, z + 0.3, x + 0.9, y + 0.12, z + 0.97, 0.5, 0.36, 0.22, 0.0, s, l);
                bx3(o, x + 0.1, y + 0.06, z + 0.04, x + 0.9, y + 0.2, z + 0.26, 0.64, 0.58, 0.36, 0.0, s, l); return;
            }
            "bed" => {
                // Lit : cadre de bois, matelas de paille, couverture, oreiller.
                let wood = |o: &mut VBuf, a: f64, e: f64, c: f64, a1: f64, e1: f64, c1: f64| bx3(o, x + a, y + e, z + c, x + a1, y + e1, z + c1, 0.5, 0.34, 0.2, 0.0, s, l);
                wood(o, 0.02, 0.12, 0.02, 0.98, 0.3, 0.98); for (a, c) in [(0.02, 0.02), (0.88, 0.02), (0.02, 0.88), (0.88, 0.88)] { wood(o, a, 0.0, c, a + 0.1, 0.12, c + 0.1); } wood(o, 0.02, 0.3, 0.02, 0.98, 0.7, 0.1);
                bx3(o, x + 0.06, y + 0.3, z + 0.1, x + 0.94, y + 0.42, z + 0.96, 0.8, 0.72, 0.48, 0.0, s, l); bx3(o, x + 0.05, y + 0.42, z + 0.36, x + 0.95, y + 0.47, z + 0.97, 0.36, 0.42, 0.56, 0.0, s, l);
                bx3(o, x + 0.18, y + 0.42, z + 0.12, x + 0.82, y + 0.52, z + 0.32, 0.9, 0.88, 0.82, 0.0, s, l); return;
            }
            "torch" => {
                // Torche plantée : un bâton, une tête de fibres enroulées, une flamme vive.
                bx3(o, x + 0.46, y, z + 0.46, x + 0.54, y + 0.62, z + 0.54, 0.42, 0.28, 0.15, 0.0, s, l); bx3(o, x + 0.43, y + 0.58, z + 0.43, x + 0.57, y + 0.72, z + 0.57, 0.3, 0.24, 0.14, 0.0, s, l);
                // La flamme : une enveloppe orangée, une langue qui monte, un cœur clair ; le shader la fait danser.
                bx(o, x + 0.43, y + 0.71, z + 0.43, x + 0.57, y + 0.86, z + 0.57, 2.4, 1.1, 0.3, 0.0, s, 255.0, EMIT, false, 0.0, 255.0); bx(o, x + 0.46, y + 0.8, z + 0.46, x + 0.54, y + 0.99, z + 0.54, 2.6, 1.4, 0.4, 0.0, s, 255.0, EMIT, false, 0.0, 255.0);
                bx(o, x + 0.475, y + 0.74, z + 0.475, x + 0.525, y + 0.88, z + 0.525, 2.9, 2.2, 1.0, 0.0, s, 255.0, EMIT, false, 0.0, 255.0);
                return;
            }
            "carrot" | "potato" => {
                // Carotte : des fanes plumeuses, le collet orange qui affleure au dernier stade.
                // Pomme de terre : une touffe de feuilles larges, des fleurs blanches au dernier stade.
                let st = BLOCKS[b as usize].name.as_bytes().last().map_or(0, |c| (c - b'0') as usize).min(3); let h = [0.12, 0.25, 0.38, 0.48][st]; let carrot = m == "carrot";
                let leaf = if carrot { [0.3, 0.58, 0.18] } else { [0.26, 0.48, 0.2] };
                for _ in 0..if carrot { 7 } else { 5 } { let a = r_.range(0.0, 6.28); let rr = r_.range(0.03, 0.14) * (1.0 + st as f64 * 0.3); let hh = h * r_.range(0.75, 1.1); let k = r_.range(0.85, 1.12);
                    let (cx, cz) = (x + 0.5 + cos(a) * rr, z + 0.5 + sin(a) * rr);
                    if carrot { rod(o, [x + 0.5, y, z + 0.5], [cx, y + hh, cz], 0.012, 0.006, [leaf[0] * k, leaf[1] * k, leaf[2] * k], s, l, FOLIAGE, 0.0, 120.0); bx(o, cx - 0.03, y + hh - 0.05, cz - 0.03, cx + 0.03, y + hh + 0.02, cz + 0.03, leaf[0] * k, leaf[1] * k, leaf[2] * k, 120.0, s, l, FOLIAGE, true, 140.0, 255.0); }
                    else { let w = 0.06 + 0.02 * st as f64; bx(o, cx - w, y + hh * 0.5, cz - w, cx + w, y + hh, cz + w, leaf[0] * k, leaf[1] * k, leaf[2] * k, 120.0, s, l, FOLIAGE, true, 140.0, 255.0); rod(o, [x + 0.5, y, z + 0.5], [cx, y + hh * 0.6, cz], 0.012, 0.008, [0.3, 0.46, 0.2], s, l, FOLIAGE, 0.0, 120.0);
                        if st == 3 && r_.next() < 0.6 { bx(o, cx - 0.025, y + hh, cz - 0.025, cx + 0.025, y + hh + 0.04, cz + 0.025, 0.95, 0.94, 0.88, 0.0, s, l, FOLIAGE, true, 140.0, 255.0); } } }
                if carrot && st == 3 { bx3(o, x + 0.45, y, z + 0.45, x + 0.55, y + 0.05, z + 0.55, 0.9, 0.45, 0.12, 0.0, s, l); }
                return;
            }
            "wheat" => {
                // Blé : de jeunes pousses vertes, puis des tiges qui montent et jaunissent, des épis au dernier stade.
                let st = BLOCKS[b as usize].name.as_bytes().last().map_or(0, |c| (c - b'0') as usize); let h = [0.18, 0.4, 0.7, 0.92][st.min(3)]; let col = [[0.36, 0.6, 0.2], [0.42, 0.62, 0.22], [0.62, 0.66, 0.26], [0.86, 0.72, 0.32]][st.min(3)];
                for _ in 0..r_.int(9, 12) { let (a, c) = (x + r_.range(0.12, 0.88), z + r_.range(0.12, 0.88)); let hh = h * r_.range(0.8, 1.08); let k = r_.range(0.85, 1.1);
                    rod(o, [a, y, c], [a + r_.range(-0.05, 0.05), y + hh, c + r_.range(-0.05, 0.05)], 0.012, 0.007, [col[0] * k, col[1] * k, col[2] * k], s, l, FOLIAGE, 0.0, 120.0);
                    if st == 3 { bx(o, a - 0.025, y + hh - 0.02, c - 0.025, a + 0.025, y + hh + 0.12, c + 0.025, 0.9 * k, 0.76 * k, 0.36 * k, 120.0, s, l, FOLIAGE, true, 140.0, 255.0); } }
                return;
            }
            "twigs" => {
                // Branches tombées : deux ou trois rameaux couchés, écorce grise ou brune, quelques brindilles en épi.
                for _ in 0..r_.int(2, 3) {
                    let (a, c) = (x + r_.range(0.2, 0.8), z + r_.range(0.2, 0.8)); let an = r_.range(0.0, 6.28); let len = r_.range(0.32, 0.5); let t = r_.range(0.8, 1.1); let col = if r_.next() < 0.5 { [0.36 * t, 0.27 * t, 0.18 * t] } else { [0.42 * t, 0.39 * t, 0.34 * t] };
                    let (p0, p1) = ([a - cos(an) * len, y + 0.03, c - sin(an) * len], [a + cos(an) * len, y + 0.025, c + sin(an) * len]); rod(o, p0, p1, 0.028, 0.016, col, s, l, FLAT, 0.0, 0.0);
                    for _ in 0..r_.int(1, 2) { let f = r_.range(0.2, 0.75); let q = [p0[0] + (p1[0] - p0[0]) * f, y + 0.03, p0[2] + (p1[2] - p0[2]) * f]; let b2 = an + r_.range(0.5, 0.9) * if r_.next() < 0.5 { 1.0 } else { -1.0 }; let ln = r_.range(0.1, 0.18);
                        rod(o, q, [q[0] + cos(b2) * ln, y + 0.035, q[2] + sin(b2) * ln], 0.012, 0.007, col, s, l, FLAT, 0.0, 0.0); }
                }
                return;
            }
            "petals" => {
                // Pétales tombés : une jonchée de petits ovales roses et blancs, à plat, en nappe sous les cerisiers.
                for _ in 0..r_.int(16, 24) { let (a, c) = (x + r_.range(0.05, 0.95), z + r_.range(0.05, 0.95)); let (w, d) = (r_.range(0.03, 0.055), r_.range(0.025, 0.045)); let t = r_.range(0.88, 1.04); let wh = r_.next() * 0.6;
                    bx3(o, a - w, y + 0.004, c - d, a + w, y + 0.014, c + d, (0.96 + 0.02 * wh) * t, (0.72 + 0.22 * wh) * t, (0.82 + 0.12 * wh) * t, 0.0, s, l); }
                return;
            }
            "fallen_leaves" => {
                // Feuilles mortes : une litière de feuilles rouges, orangées et brunes, à plat, qui se chevauchent.
                for _ in 0..r_.int(14, 20) { let (a, c) = (x + r_.range(0.06, 0.94), z + r_.range(0.06, 0.94)); let (w, d) = (r_.range(0.06, 0.1), r_.range(0.045, 0.075)); let t = r_.range(0.8, 1.05); let k = r_.next();
                    let col = if k < 0.4 { [0.72, 0.2, 0.1] } else if k < 0.75 { [0.84, 0.46, 0.12] } else if k < 0.9 { [0.86, 0.66, 0.2] } else { [0.45, 0.28, 0.14] };
                    let h = r_.range(0.004, 0.02); bx3(o, a - w, y + h, c - d, a + w, y + h + 0.01, c + d, col[0] * t, col[1] * t, col[2] * t, 0.0, s, l); }
                return;
            }
            "pebbles" => {
                // Cailloux : quatre à six galets plats, gris et beiges, à demi enfoncés.
                for _ in 0..r_.int(4, 6) {
                    let (a, c) = (x + r_.range(0.15, 0.85), z + r_.range(0.15, 0.85)); let (wx, wz) = (r_.range(0.04, 0.09), r_.range(0.035, 0.08)); let h = r_.range(0.03, 0.07); let t = r_.range(0.75, 1.1); let warm = r_.next() * 0.08;
                    bx3(o, a - wx, y, c - wz, a + wx, y + h, c + wz, (0.52 + warm) * t, (0.5 + warm * 0.6) * t, 0.47 * t, 0.0, s, l); bx3(o, a - wx * 0.6, y + h, c - wz * 0.6, a + wx * 0.6, y + h + 0.015, c + wz * 0.6, (0.58 + warm) * t, (0.56 + warm * 0.6) * t, 0.53 * t, 0.0, s, l);
                }
                return;
            }
            "workbench" => {
                // Établi : un plateau épais sur quatre pieds, une planche de rangement, un maillet et une scie posés dessus.
                let wood = |o: &mut VBuf, a: f64, e: f64, c: f64, a1: f64, e1: f64, c1: f64, k: f64| bx3(o, x + a, y + e, z + c, x + a1, y + e1, z + c1, 0.58 * k, 0.4 * k, 0.24 * k, 0.0, s, l);
                wood(o, 0.02, 0.8, 0.02, 0.98, 0.96, 0.98, 1.0); wood(o, 0.04, 0.78, 0.04, 0.96, 0.8, 0.96, 0.7);
                for (a, c) in [(0.06, 0.06), (0.8, 0.06), (0.06, 0.8), (0.8, 0.8)] { wood(o, a, 0.0, c, a + 0.14, 0.8, c + 0.14, 0.78); }
                wood(o, 0.08, 0.26, 0.08, 0.92, 0.32, 0.92, 0.86);
                bx3(o, x + 0.18, y + 0.96, z + 0.2, x + 0.5, y + 1.08, z + 0.32, 0.4, 0.26, 0.14, 0.0, s, l); bx3(o, x + 0.3, y + 0.96, z + 0.32, x + 0.36, y + 1.0, z + 0.6, 0.62, 0.45, 0.26, 0.0, s, l); // maillet
                bx3(o, x + 0.58, y + 0.96, z + 0.5, x + 0.86, y + 0.975, z + 0.66, 0.7, 0.7, 0.72, 0.0, s, l); bx3(o, x + 0.5, y + 0.96, z + 0.54, x + 0.6, y + 1.0, z + 0.62, 0.3, 0.18, 0.1, 0.0, s, l); // scie
                return;
            }
            "post" => {
                // Poutre fine : la géométrie de shapes.rs, dans l'écorce et le bois de bout du rondin de son essence. Chaque bras
                // prend le rondin couché dans son sens, de sorte que l'écorce file le long de la poutre et que le bout montre ses cernes.
                let Some(i) = crate::shapes::info(b) else { return }; let sp = species(b);
                if i.kind == crate::shapes::Kind::Brace && i.top { // à plat : un rondin couché en diagonale dans le plan du sol
                    let lb = BLOCKS[post_log(sp, 0) as usize]; let (h, w) = ((std::f64::consts::SQRT_2 + 2.0 * crate::shapes::BRACE_EXT) * 0.5, crate::shapes::POST); let r2 = std::f64::consts::FRAC_1_SQRT_2; let sg = if i.facing % 2 == 0 { 1.0 } else { -1.0 };
                    let a = [[r2 * h, 0.0, sg * r2 * h], [0.0, w, 0.0], [-sg * r2 * w, 0.0, r2 * w]];
                    let (top, side, end) = ((lb.dir_faces[1] as f64, lb.grain[1]), (lb.dir_faces[3] as f64, lb.grain[3]), (lb.dir_faces[0] as f64, lb.grain[0]));
                    wood_obox(o, [x + 0.5, y + 0.5, z + 0.5], a, [top, top, side, side, end, end], s, l);
                    return;
                }
                if i.kind == crate::shapes::Kind::Brace {
                    let lb = BLOCKS[post_log(sp, 1) as usize]; let (h, w) = ((std::f64::consts::SQRT_2 + 2.0 * crate::shapes::BRACE_EXT) * 0.5, crate::shapes::POST);
                    let (dx, dz) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][i.facing as usize % 4]; let r2 = std::f64::consts::FRAC_1_SQRT_2;
                    let a = [[dx * r2 * h, r2 * h, dz * r2 * h], [-dx * r2 * w, r2 * w, -dz * r2 * w], [dz.abs() * w, 0.0, dx.abs() * w]];
                    let side = (lb.dir_faces[0] as f64, lb.grain[0]); let end = (lb.dir_faces[1] as f64, lb.grain[1]);
                    wood_obox(o, [x + 0.5, y + 0.5, z + 0.5], a, [side, side, side, side, end, end], s, l);
                    return;
                }
                for bb in crate::shapes::geometry(i) {
                    let ext = [bb[3] - bb[0], bb[4] - bb[1], bb[5] - bb[2]]; let ax = if ext[0] > ext[1] + 0.01 && ext[0] > ext[2] { 0 } else if ext[2] > ext[1] + 0.01 { 2 } else { 1 };
                    log_box(o, x, y, z, inset(bb), BLOCKS[post_log(sp, ax) as usize], s, l);
                }
                return;
            }
            "fence" => {
                // Un poteau, et vers chaque côté qui peut le tenir (une autre clôture, un bloc plein, une poutre, un pilier, un mur,
                // un rondin) deux lisses qui vont jusqu'au bord de la case : la voisine fait l'autre moitié, ou le bloc les reçoit.
                let wood =|o: &mut VBuf, a: f64, e: f64, c: f64, a1: f64, e1: f64, c1: f64, k: f64| bx3(o, a, e, c, a1, e1, c1, 0.46 * k, 0.31 * k, 0.18 * k, 0.0, s, l);
                wood(o, x + 0.39, y, z + 0.39, x + 0.61, y + 1.0, z + 0.61, 1.0);
                if BLOCKS[voxel(0, 1, 0) as usize].model != Some("fence") { wood(o, x + 0.35, y + 0.97, z + 0.35, x + 0.65, y + 1.04, z + 0.65, 1.12); }
                let con = crate::shapes::fence_joins;
                let side = [con(voxel(1, 0, 0)), con(voxel(-1, 0, 0)), con(voxel(0, 0, 1)), con(voxel(0, 0, -1))];
                for yy in [0.34, 0.72] {
                    let (y0, y1) = (y + yy, y + yy + 0.13);
                    if side[0] { wood(o, x + 0.61, y0, z + 0.43, x + 1.0, y1, z + 0.57, 0.92); }
                    if side[1] { wood(o, x, y0, z + 0.43, x + 0.39, y1, z + 0.57, 0.92); }
                    if side[2] { wood(o, x + 0.43, y0, z + 0.61, x + 0.57, y1, z + 1.0, 0.92); }
                    if side[3] { wood(o, x + 0.43, y0, z, x + 0.57, y1, z + 0.39, 0.92); }
                    // une clôture en biais (voisine seulement en diagonale) : un coude par la case libre côté +x
                    for dzi in [-1, 1] { if voxel(1, 0, dzi) == B::FENCE && !side[0] && !con(voxel(0, 0, dzi)) && !con(voxel(1, 0, 0)) {
                        let dz = dzi as f64;
                        wood(o, x + 0.61, y0, z + 0.43, x + 1.57, y1, z + 0.57, 0.92);
                        wood(o, x + 1.43, y0, (z + 0.43).min(z + 0.5 + dz), x + 1.57, y1, (z + 0.57).max(z + 0.5 + dz), 0.92);
                    } }
                }
                return;
            }
            "hollow" => {
                // Tronc creux : quatre parois d'écorce autour d'un cœur vide, ouvert dans le sens du fil, cernes visibles sur la tranche.
                let name = BLOCKS[b as usize].name; let ax = if name.ends_with("_x") { 0 } else if name.ends_with("_z") { 2 } else { 1 };
                let log = by_name(&format!("{}_log{}", species(b), ["_x", "", "_z"][ax])).unwrap_or(B::OAK_LOG); let lb = BLOCKS[log as usize];
                let same = |b2: Id| b2 == b; let d = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
                let (fwd, back) = (voxel(d[ax][0], d[ax][1], d[ax][2]), voxel(-d[ax][0], -d[ax][1], -d[ax][2]));
                const T: f64 = 0.22; let (u, v) = ([0, 1, 2].into_iter().filter(|k| *k != ax).collect::<Vec<_>>()[0], [0, 1, 2].into_iter().filter(|k| *k != ax).collect::<Vec<_>>()[1]);
                // (u0, u1, v0, v1) de chaque paroi, dans la section ; la longueur va de 0 à 1 le long du fil.
                for (u0, u1, v0, v1) in [(0.0, 1.0, 0.0, T), (0.0, 1.0, 1.0 - T, 1.0), (0.0, T, T, 1.0 - T), (1.0 - T, 1.0, T, 1.0 - T)] {
                    let mut lo = [0.0; 3]; let mut hi = [1.0; 3]; lo[u] = u0; hi[u] = u1; lo[v] = v0; hi[v] = v1;
                    for f in 0..6 {
                        let k = f / 2; let pos = f % 2 == 1; let mut n = [0.0; 3]; n[k] = if pos { 1.0 } else { -1.0 };
                        if k == ax && ((pos && same(fwd)) || (!pos && same(back))) { continue; } // tronc continu : pas de tranche entre deux blocs
                        let outer = k != ax && ((pos && hi[k] >= 1.0) || (!pos && lo[k] <= 0.0));
                        if outer { let nb = voxel(n[0] as i32, n[1] as i32, n[2] as i32); if is_opaque(nb) { continue; } }
                        let di = if k == 1 { if pos { 1 } else { 2 } } else if k == 0 { 0 } else { 3 }; o.rot = lb.grain[di];
                        // Face intérieure (vers le cœur vide) : du bois nu aux fibres longues, pas de l'écorce, un peu dans l'ombre.
                        let inner = k != ax && !outer; let layer = if inner { mat_layer("wood_inner") as f64 } else { lb.dir_faces[di] as f64 }; let tone = if inner { 0.8 } else { 1.0 };
                        let w = if pos { hi[k] } else { lo[k] }; let (a1, a2) = ((k + 1) % 3, (k + 2) % 3);
                        let corner = |p: f64, q: f64| { let mut c = [0.0; 3]; c[k] = w; c[a1] = p; c[a2] = q; [x + c[0], y + c[1], z + c[2]] };
                        let mut pts = [corner(lo[a1], lo[a2]), corner(hi[a1], lo[a2]), corner(hi[a1], hi[a2]), corner(lo[a1], hi[a2])]; if !pos { pts.swap(1, 3); }
                        for pt in pts { o.v(pt[0], pt[1], pt[2], layer, n[0], n[1], n[2], 0.0, if inner { 170.0 } else { 235.0 }, s, l, kind::TEX, tone, tone, tone); }
                    }
                }
                o.rot = 0; return;
            }
            "branch" => {
                // Branche fine : un nœud central et un bras vers chaque bois ou feuillage voisin, comme une clôture.
                let col = match species(b) { "birch" => [0.86, 0.84, 0.8], "beech" => [0.5, 0.48, 0.44], "spruce" => [0.32, 0.23, 0.16], "dead" => [0.56, 0.53, 0.49], "acacia" => [0.36, 0.3, 0.25], _ => [0.42, 0.29, 0.17] };
                let k = r_.range(0.88, 1.08); let w = r_.range(0.13, 0.18); let (c0, c1) = (0.5 - w, 0.5 + w); let col = [col[0] * k, col[1] * k, col[2] * k];
                let joins = |b2: Id| is_log(b2) || is_branch(b2) || is_leaf(b2);
                let mut any = false; let arm = |o: &mut VBuf, a: [f64; 6]| { bx3(o, x + a[0], y + a[1], z + a[2], x + a[3], y + a[4], z + a[5], col[0], col[1], col[2], 0.0, s, l); };
                arm(o, [c0, c0, c0, c1, c1, c1]);
                if joins(voxel(1, 0, 0)) { arm(o, [c1, c0, c0, 1.0, c1, c1]); any = true; } if joins(voxel(-1, 0, 0)) { arm(o, [0.0, c0, c0, c0, c1, c1]); any = true; }
                if joins(voxel(0, 0, 1)) { arm(o, [c0, c0, c1, c1, c1, 1.0]); any = true; } if joins(voxel(0, 0, -1)) { arm(o, [c0, c0, 0.0, c1, c1, c0]); any = true; }
                if joins(voxel(0, 1, 0)) { arm(o, [c0, c1, c0, c1, 1.0, c1]); any = true; } if joins(voxel(0, -1, 0)) || is_opaque(voxel(0, -1, 0)) { arm(o, [c0, 0.0, c0, c1, c0, c1]); any = true; }
                if !any { arm(o, [c0, 0.0, c0, c1, 1.0, c1]); }
                return;
            }
            "flagstone" => {
                let w = r_.range(0.32, 0.46); let d = r_.range(0.28, 0.44); let g = r_.range(0.42, 0.56); let a = x + 0.5 + r_.range(-0.08, 0.08); let c = z + 0.5 + r_.range(-0.08, 0.08);
                bx3(o, a - w, y, c - d, a + w, y + 0.13, c + d, g * 1.02, g, g * 0.92, 0.0, s, l);
                return;
            }
            "lily" => {
                let n = if lod == 0 { r_.int(1, 2) } else { 1 };
                for _ in 0..n {
                    let a = x + r_.range(0.25, 0.75); let c = z + r_.range(0.25, 0.75); let w = r_.range(0.2, 0.34); let g = r_.range(0.85, 1.1);
                    bx(o, a - w, y - 0.1, c - w, a + w, y - 0.06, c + w, 0.2 * g, 0.5 * g, 0.16 * g, 0.0, s, l, FOLIAGE, false, 0.0, 255.0);
                }
                return;
            }
            _ => {}
        }
        if lod == 1 {
            let (cx, cz) = (x + 0.5, z + 0.5);
            if m == "grass" {
                let t = r_.range(0.75, 1.15); let a = r_.range(0.0, 6.28);
                let h = r_.range(0.55, 0.9); blade(o, cx, y, cz, a, 0.42, h, 0.15, 0.42 * t, 0.56 * t, 0.15 * t, s, l, s);
                let h = r_.range(0.5, 0.8); blade(o, cx, y, cz, a + 1.57, 0.42, h, 0.15, 0.45 * t, 0.58 * t, 0.15 * t, s, l, s);
                return;
            }
            if m == "fern" || m == "fern_dry" {
                let k = if m == "fern" { [0.23, 0.46, 0.13] } else { [0.5, 0.32, 0.17] };
                let a = r_.range(0.0, 3.0); blade(o, cx, y, cz, a, 0.5, 0.6, 0.3, k[0], k[1], k[2], s, l, s);
                let a = r_.range(3.0, 6.0); blade(o, cx, y, cz, a, 0.5, 0.6, 0.3, k[0] * 1.1, k[1] * 1.1, k[2] * 1.1, s, l, s);
                return;
            }
            let col = match m { "seagrass" | "kelp" | "kelp_top" => [0.3, 0.38, 0.14], "coral" => [0.95, 0.5, 0.4], "coral_fan" => [0.7, 0.3, 0.7], "marram" => [0.6, 0.65, 0.45], "shell" => [0.9, 0.8, 0.7], "lupine" => [0.44, 0.26, 0.72], "gentian" => [0.2, 0.32, 0.95], "pink" => [0.9, 0.42, 0.6], "yellow" => [0.95, 0.74, 0.16], "mushroom" => [0.75, 0.6, 0.45], "glowcap" => [0.3, 0.7, 0.8], _ => [0.95, 0.93, 0.85] };
            let hh = if m == "lupine" { 0.8 } else { 0.4 };
            bx(o, x + 0.34, y + hh * 0.4, z + 0.34, x + 0.66, y + hh, z + 0.66, col[0], col[1], col[2], 40.0, s, l, FOLIAGE, false, 70.0, 255.0);
            return;
        }
        let cx = x + r_.range(0.25, 0.75); let cz = z + r_.range(0.25, 0.75);
        match m {
            "grass" => {
                let n = r_.int(12, 16); let base = r_.range(0.82, 1.14); let warm = r_.next();
                for _ in 0..n {
                    let t = base * r_.range(0.86, 1.14);
                    let (a, c, ang, w, h, lean) = (x + r_.next(), z + r_.next(), r_.range(0.0, 6.28), r_.range(0.02, 0.036), r_.range(0.22, 0.66), r_.range(0.04, 0.2));
                    blade(o, a, y, c, ang, w, h, lean, (0.43 + 0.13 * warm) * t, (0.54 + 0.05 * warm) * t, (0.2 + 0.03 * warm) * t, s, l, (s - 25.0).max(0.0));
                }
                for _ in 0..4 {
                    let (a, c, ang, w, h) = (x + r_.next(), z + r_.next(), r_.range(0.0, 6.28), r_.range(0.06, 0.1), r_.range(0.1, 0.2));
                    blade(o, a, y, c, ang, w, h, 0.1, 0.4 * base, 0.5 * base, 0.2 * base, s, l, (s - 40.0).max(0.0));
                }
            }
            "fern" | "fern_dry" => {
                let dry = m == "fern_dry"; let n = r_.int(5, 8); let h0 = r_.range(0.55, 1.0); let t = r_.range(0.85, 1.15); let start = r_.range(0.0, 6.28);
                for i in 0..n {
                    let a = start + (i as f64 / n as f64) * 6.28 + r_.range(-0.25, 0.25); let (ca, sa) = (cos(a), sin(a)); let ll = r_.range(0.55, 0.95);
                    let seg = 8;
                    for k in 1..=seg {
                        let f = k as f64 / seg as f64; let dist = ll * f; let hh = h0 * sin(f * 2.1) * (1.0 - f * 0.25); let lw = 0.15 * (1.0 - f * 0.86);
                        let (ax, az, ay) = (cx + ca * dist, cz + sa * dist, y + hh);
                        let f0 = (k - 1) as f64 / seg as f64; let (bxx, bz, by) = (cx + ca * ll * f0, cz + sa * ll * f0, y + h0 * sin(f0 * 2.1) * (1.0 - f0 * 0.25));
                        let (px2, pz2, w) = (-sa * lw, ca * lw, 40.0 + 170.0 * f);
                        let (g, re, bl) = if dry { (0.33 * t + 0.04 * (k & 1) as f64, 0.58 * t, 0.2 * t) } else { (0.42 * t + 0.05 * (k & 1) as f64, 0.3 * t, 0.17 * t) }; // fougère rousse : brunie par le gel
                        for side in [-1.0, 1.0] {
                            o.v(bxx, by, bz, 0.0, 0.0, 1.0, 0.0, w, 190.0, s, l, FOLIAGE, re * 0.8, g * 0.8, bl);
                            o.v(ax, ay, az, 0.0, 0.0, 1.0, 0.0, w, 190.0, s, l, FOLIAGE, re, g, bl);
                            o.v((ax + bxx) / 2.0 + px2 * side * 1.15, (ay + by) / 2.0 - 0.05, (az + bz) / 2.0 + pz2 * side * 1.15, 0.0, 0.0, 1.0, 0.0, w, 255.0, s, l, FOLIAGE, re * 1.2, g * 1.2, bl);
                            o.v(bxx + px2 * side * 0.8, by - 0.06, bz + pz2 * side * 0.8, 0.0, 0.0, 1.0, 0.0, w, 255.0, s, l, FOLIAGE, re * 1.1, g * 1.1, bl);
                        }
                    }
                }
            }
            "daisy" => {
                let n = r_.int(2, 3);
                for _ in 0..n {
                    let a = x + r_.range(0.2, 0.8); let c = z + r_.range(0.2, 0.8); let h = r_.range(0.32, 0.62); let w = r_.range(0.055, 0.075);
                    stem(o, a, y, c, h, s, l);
                    for p in 0..5 {
                        let t = (p as f64 / 5.0) * 6.28 + 0.4; let (ex, ez) = (cos(t) * w * 1.7, sin(t) * w * 1.7);
                        bx(o, a + ex - w, y + h, c + ez - w, a + ex + w, y + h + 0.03, c + ez + w, 1.25, 1.22, 1.12, 70.0, s, l, FOLIAGE, false, 70.0, 255.0);
                    }
                    bx(o, a - w * 0.8, y + h, c - w * 0.8, a + w * 0.8, y + h + 0.06, c + w * 0.8, 1.3, 0.92, 0.1, 70.0, s, l, FOLIAGE, false, 70.0, 255.0);
                }
            }
            "lupine" => {
                let n = r_.int(1, 3);
                for _ in 0..n {
                    let a = x + r_.range(0.25, 0.75); let c = z + r_.range(0.25, 0.75); let hh = r_.range(0.75, 1.3); let tone = r_.range(0.85, 1.15);
                    stem(o, a, y, c, hh * 0.6, s, l);
                    let seg = 7;
                    for k in 0..seg {
                        let f = k as f64 / seg as f64; let w = 0.095 * (1.0 - f * 0.65); let yy = y + hh * (0.42 + 0.58 * f); let h2 = hh * 0.075;
                        let col = if k > seg - 3 { 1.15 } else { 1.0 }; let wi = 60.0 + 12.0 * k as f64;
                        bx(o, a - w, yy, c - w, a + w, yy + h2, c + w, 0.5 * tone * col, 0.3 * tone * col, 0.82 * tone * col, wi, s, l, FOLIAGE, false, wi, 255.0);
                    }
                    for _ in 0..3 { let t = r_.range(0.0, 6.28); blade(o, a, y, c, t, 0.045, 0.3, 0.2, 0.3, 0.46, 0.17, s, l, s); }
                }
            }
            "pink" | "yellow" => {
                let col = if m == "pink" { [1.05, 0.42, 0.62] } else { [1.35, 0.98, 0.16] }; let n = r_.int(3, 5);
                for _ in 0..n {
                    let a = x + r_.range(0.15, 0.85); let c = z + r_.range(0.15, 0.85); let h = r_.range(0.18, 0.4); let w = r_.range(0.035, 0.055);
                    stem(o, a, y, c, h, s, l);
                    bx(o, a - w, y + h, c - w, a + w, y + h + 0.07, c + w, col[0], col[1], col[2], 80.0, s, l, FOLIAGE, false, 80.0, 255.0);
                }
                let t = r_.range(0.0, 6.3); blade(o, x + 0.5, y, z + 0.5, t, 0.04, 0.34, 0.15, 0.36, 0.5, 0.18, s, l, s);
            }
            "seagrass" => {
                // Zostère : une prairie de longs rubans vert sombre, couchés par le courant.
                let n = r_.int(9, 13); let lean = r_.range(0.1, 0.3); let dir = r_.range(0.0, 6.28);
                for _ in 0..n { let t = r_.range(0.8, 1.2); blade(o, x + r_.next(), y, z + r_.next(), dir + r_.range(-0.5, 0.5), r_.range(0.025, 0.045), r_.range(0.45, 0.95), lean, 0.17 * t, 0.4 * t, 0.2 * t, s, l, s); }
            }
            "kelp" | "kelp_top" => {
                // Varech : une tige olive qui monte d'une case à l'autre, de larges frondes brunes ondulantes ; au sommet, un flotteur et un panache.
                let top = m == "kelp_top"; let (a, c) = (x + 0.5 + (wx % 3) as f64 * 0.04, z + 0.5 + (wz % 3) as f64 * 0.04); let hh = if top { 0.62 } else { 1.0 };
                bx(o, a - 0.035, y, c - 0.035, a + 0.035, y + hh, c + 0.035, 0.42, 0.38, 0.14, 60.0, s, l, FOLIAGE, false, 60.0, 255.0);
                for k in 0..if top { 2 } else { 3 } { let yy = y + 0.12 + k as f64 * 0.3; let t = r_.range(0.85, 1.15); blade(o, a, yy, c, r_.range(0.0, 6.28), r_.range(0.07, 0.1), r_.range(0.35, 0.55), r_.range(0.2, 0.35), 0.4 * t, 0.36 * t, 0.12 * t, s, l, s); }
                if top { bx(o, a - 0.07, y + 0.55, c - 0.07, a + 0.07, y + 0.7, c + 0.07, 0.62, 0.52, 0.18, 60.0, s, l, FOLIAGE, false, 60.0, 255.0); for _ in 0..4 { blade(o, a, y + 0.66, c, r_.range(0.0, 6.28), 0.07, 0.4, 0.3, 0.45, 0.4, 0.14, s, l, s); } }
            }
            "coral" => {
                // Corail : une colonie ramifiée aux couleurs vives, ou une boule de corail-cerveau, posée sur le sable.
                const PAL: [[f64; 3]; 5] = [[0.98, 0.42, 0.36], [0.99, 0.62, 0.2], [0.72, 0.34, 0.86], [0.98, 0.86, 0.32], [0.3, 0.76, 0.86]];
                let col = PAL[(hash_int(wx, 7, wz, 92) % 5) as usize]; let (a, c) = (x + 0.5, z + 0.5); let dk = [col[0] * 0.7, col[1] * 0.7, col[2] * 0.7];
                if hash_int(wx, 3, wz, 93) % 4 == 0 {
                    for (r0, h0) in [(0.34, 0.2), (0.27, 0.34), (0.17, 0.44)] { bx(o, a - r0, y, c - r0, a + r0, y + h0, c + r0, col[0], col[1], col[2], 0.0, s, l, FOLIAGE, false, 0.0, 255.0); }
                    for k in 0..5 { let t = k as f64 * 1.26; let (dx, dz) = (cos(t) * 0.2, sin(t) * 0.2); bx(o, a + dx - 0.03, y + 0.3, c + dz - 0.03, a + dx + 0.03, y + 0.36, c + dz + 0.03, dk[0], dk[1], dk[2], 0.0, s, l, FOLIAGE, false, 0.0, 255.0); }
                } else {
                    let n = r_.int(4, 6);
                    for _ in 0..n { let (t, rr) = (r_.range(0.0, 6.28), r_.range(0.05, 0.25)); let (bx0, bz0) = (a + cos(t) * rr, c + sin(t) * rr); let h1 = r_.range(0.35, 0.8); let w = r_.range(0.035, 0.055);
                        bx(o, bx0 - w, y, bz0 - w, bx0 + w, y + h1, bz0 + w, col[0], col[1], col[2], 0.0, s, l, FOLIAGE, false, 0.0, 255.0);
                        let (ox2, oz2) = (cos(t) * 0.14, sin(t) * 0.14); let h2 = h1 * r_.range(0.4, 0.7);
                        bx(o, bx0 + ox2 - w * 0.8, y + h2, bz0 + oz2 - w * 0.8, bx0 + ox2 + w * 0.8, y + h2 + r_.range(0.18, 0.3), bz0 + oz2 + w * 0.8, col[0] * 1.05, col[1] * 1.05, col[2] * 1.05, 0.0, s, l, FOLIAGE, false, 0.0, 255.0);
                        bx(o, bx0 - w * 0.6, y + h2, bz0 - w * 0.6, bx0 + ox2 + w * 0.6, y + h2 + w * 1.2, bz0 + oz2 + w * 0.6, col[0], col[1], col[2], 0.0, s, l, FOLIAGE, false, 0.0, 255.0);
                        bx(o, bx0 - w * 1.2, y + h1, bz0 - w * 1.2, bx0 + w * 1.2, y + h1 + 0.04, bz0 + w * 1.2, (col[0] * 1.25).min(1.2), (col[1] * 1.25).min(1.2), (col[2] * 1.25).min(1.2), 0.0, s, l, FOLIAGE, false, 0.0, 255.0); }
                }
            }
            "coral_fan" => {
                // Gorgone : un éventail plat de fines mailles violettes ou rouges, dressé face au courant.
                let col = if hash_int(wx, 1, wz, 94) % 2 == 0 { [0.62, 0.22, 0.7] } else { [0.86, 0.24, 0.26] }; let t = r_.range(0.0, 3.14); let (ca, sa) = (cos(t), sin(t)); let (a, c) = (x + 0.5, z + 0.5);
                bx(o, a - 0.03, y, c - 0.03, a + 0.03, y + 0.18, c + 0.03, col[0] * 0.6, col[1] * 0.6, col[2] * 0.6, 0.0, s, l, FOLIAGE, false, 0.0, 255.0);
                for i in -5..=5 { for j in 0..8 { let (u, v) = (i as f64 * 0.07, 0.18 + j as f64 * 0.075); if u * u / 0.16 + (v - 0.18) * (v - 0.18) / 0.36 > 1.0 { continue; }
                    let k = if (i + j) % 3 == 0 { 0.65 } else { 1.0 }; let (px, pz) = (a + ca * u, c + sa * u);
                    bx(o, px - 0.035, y + v, pz - 0.035, px + 0.035, y + v + 0.07, pz + 0.035, col[0] * k, col[1] * k, col[2] * k, 30.0, s, l, FOLIAGE, false, 30.0, 255.0); } }
            }
            "shell" => {
                // Coquillage : une coquille Saint-Jacques côtelée, crème et rose, à demi enfoncée dans le sable.
                let t = r_.range(0.0, 6.28); let (ca, sa) = (cos(t), sin(t)); let (a, c) = (cx, cz); let pink = r_.next() < 0.5;
                for i in -3..=3 { let u = i as f64 * 0.032; let len = 0.13 - (i as f64).abs() * 0.012; let k = if i % 2 == 0 { 1.0 } else { 0.84 };
                    let (p0x, p0z) = (a + ca * u, c + sa * u); let (dx, dz) = (-sa * len, ca * len);
                    bx(o, p0x.min(p0x + dx) - 0.014, y, p0z.min(p0z + dz) - 0.014, p0x.max(p0x + dx) + 0.014, y + 0.03 + 0.012 * (3 - (i as i32).abs()) as f64, p0z.max(p0z + dz) + 0.014, 0.96 * k, if pink { 0.74 } else { 0.86 } * k, if pink { 0.7 } else { 0.7 } * k, 0.0, s, l, FOLIAGE, false, 0.0, 255.0); }
                bx(o, a - 0.03, y, c - 0.03, a + 0.03, y + 0.025, c + 0.03, 0.85, 0.7, 0.6, 0.0, s, l, FOLIAGE, false, 0.0, 255.0);
            }
            "marram" => {
                // Oyat : une touffe raide de longues herbes gris-vert, qui retient le sable des dunes et ploie sous le vent du large.
                let n = r_.int(10, 15); let lean = r_.range(0.15, 0.3); let dir = r_.range(0.0, 6.28);
                for _ in 0..n { let t = r_.range(0.85, 1.15); blade(o, cx + r_.range(-0.15, 0.15), y, cz + r_.range(-0.15, 0.15), dir + r_.range(-0.9, 0.9), r_.range(0.018, 0.03), r_.range(0.55, 1.05), lean, 0.6 * t, 0.65 * t, 0.44 * t, s, l, s); }
            }
            "edelweiss" => {
                // Edelweiss : une rosette de feuilles gris argenté, une à trois tiges laineuses, et l'étoile de bractées blanc feutré autour d'un cœur jaune pâle.
                for k in 0..5 { let t = k as f64 * 1.2566 + r_.range(0.0, 0.4); blade(o, x + 0.5, y, z + 0.5, t, 0.04, 0.12, 0.22, 0.62, 0.66, 0.58, s, l, s); }
                let n = r_.int(1, 3);
                for _ in 0..n {
                    let (a, c, h) = (x + r_.range(0.3, 0.7), z + r_.range(0.3, 0.7), r_.range(0.16, 0.3)); stem(o, a, y, c, h, s, l); let rot = r_.range(0.0, 1.0);
                    for k in 0..6 { let t = k as f64 * 1.0472 + rot; let (dx, dz) = (t.cos(), t.sin()); let (px, pz) = (a + dx * 0.05, c + dz * 0.05);
                        bx(o, px - 0.028, y + h - 0.005, pz - 0.028, px + 0.028, y + h + 0.018, pz + 0.028, 1.2, 1.2, 1.12, 85.0, s, l, FOLIAGE, false, 85.0, 255.0);
                        let (qx, qz) = (a + dx * 0.085, c + dz * 0.085); bx(o, qx - 0.018, y + h - 0.012, qz - 0.018, qx + 0.018, y + h + 0.006, qz + 0.018, 1.12, 1.14, 1.06, 85.0, s, l, FOLIAGE, false, 85.0, 255.0); }
                    bx(o, a - 0.03, y + h + 0.01, c - 0.03, a + 0.03, y + h + 0.04, c + 0.03, 1.2, 1.05, 0.55, 85.0, s, l, FOLIAGE, false, 85.0, 255.0);
                }
            }
            "gentian" => {
                // Gentiane : de grosses trompettes d'un bleu profond, presque posées sur l'herbe, sur une touffe de feuilles luisantes.
                let n = r_.int(2, 4);
                for _ in 0..n {
                    let (a, c, h) = (x + r_.range(0.2, 0.8), z + r_.range(0.2, 0.8), r_.range(0.08, 0.16)); stem(o, a, y, c, h, s, l); let k = r_.range(0.9, 1.1);
                    for (y0, y1, w, lt) in [(0.0, 0.07, 0.03, 0.85), (0.07, 0.14, 0.045, 1.0), (0.14, 0.18, 0.06, 1.15)] { bx(o, a - w, y + h + y0, c - w, a + w, y + h + y1, c + w, 0.16 * k * lt, 0.3 * k * lt, 1.05 * k * lt, 80.0, s, l, FOLIAGE, false, 80.0, 255.0); }
                    bx(o, a - 0.02, y + h + 0.175, c - 0.02, a + 0.02, y + h + 0.185, c + 0.02, 0.9, 0.95, 0.5, 80.0, s, l, FOLIAGE, false, 80.0, 255.0);
                }
                for _ in 0..4 { let t = r_.range(0.0, 6.28); blade(o, x + 0.5, y, z + 0.5, t, 0.05, 0.1, 0.25, 0.22, 0.42, 0.14, s, l, s); }
            }
            "snowlayer" => {
                // Pellicule de neige : une dalle fine, texturée, posée sur le bloc ; ses bords ne se dessinent que vers l'air.
                let h = snow_level(b) as f64 / 10.0; let layer = BLOCKS[B::SNOW as usize].faces[0] as f64; let (a, b, c, d, e) = (x, x + 1.0, z, z + 1.0, y + h);
                let mut q = |p: [[f64; 3]; 4], n: [f64; 3], ao: f64| { for v in p { o.v(v[0], v[1], v[2], layer, n[0], n[1], n[2], 0.0, ao, s, l, TEX, 1.0, 1.0, 1.0); } };
                q([[a, e, d], [b, e, d], [b, e, c], [a, e, c]], [0.0, 1.0, 0.0], 255.0);
                // Le bord se dessine depuis le haut de la pellicule voisine, s'il y en a une plus basse.
                let low = |v: Id| if is_opaque(v) { e } else { y + snow_level(v) as f64 / 10.0 };
                let f = low(voxel(0, 0, 1)); if f < e { q([[a, f, d], [b, f, d], [b, e, d], [a, e, d]], [0.0, 0.0, 1.0], 220.0); }
                let f = low(voxel(0, 0, -1)); if f < e { q([[b, f, c], [a, f, c], [a, e, c], [b, e, c]], [0.0, 0.0, -1.0], 220.0); }
                let f = low(voxel(1, 0, 0)); if f < e { q([[b, f, d], [b, f, c], [b, e, c], [b, e, d]], [1.0, 0.0, 0.0], 220.0); }
                let f = low(voxel(-1, 0, 0)); if f < e { q([[a, f, c], [a, f, d], [a, e, d], [a, e, c]], [-1.0, 0.0, 0.0], 220.0); }
            }
            "pinecone" => {
                // Pomme de pin : pendue sous une branche, ou tombée au sol.
                let hang = is_leaf(voxel(0, 1, 0)); let n = if hang { 1 } else { r_.int(1, 3) };
                for _ in 0..n {
                    let (a, c) = (x + r_.range(0.3, 0.7), z + r_.range(0.3, 0.7)); let k = r_.range(0.85, 1.15);
                    if hang { for (y0, y1, w) in [(0.9, 1.0, 0.035), (0.72, 0.9, 0.075), (0.6, 0.72, 0.05)] { bx3(o, a - w, y + y0, c - w, a + w, y + y1, c + w, 0.4 * k, 0.24 * k, 0.12 * k, 0.0, s, l); } }
                    else { for (x0, x1, w) in [(-0.13, -0.04, 0.05), (-0.04, 0.09, 0.075), (0.09, 0.15, 0.045)] { bx3(o, a + x0, y, c - w, a + x1, y + w * 1.6, c + w, 0.4 * k, 0.24 * k, 0.12 * k, 0.0, s, l); } }
                }
            }
            "frost" => {
                // Herbes givrées : des brins pâles qui percent la neige.
                let n = r_.int(6, 10);
                for _ in 0..n { let t = r_.range(0.85, 1.1); let (a, c, ang, w, h, lean) = (x + r_.next(), z + r_.next(), r_.range(0.0, 6.28), r_.range(0.02, 0.035), r_.range(0.2, 0.55), r_.range(0.05, 0.2)); blade(o, a, y, c, ang, w, h, lean, 0.78 * t, 0.83 * t, 0.86 * t, s, l, (s - 25.0).max(0.0)); }
            }
            "feather" => {
                // Stipe plumeuse : de longues tiges dorées qui s'arquent sous le vent, quelques brins verts au pied.
                let n = r_.int(10, 15); let base = r_.range(0.88, 1.1); let lean0 = r_.range(0.0, 6.28);
                for _ in 0..n {
                    let t = base * r_.range(0.88, 1.12); let ang = lean0 + r_.range(-0.9, 0.9);
                    blade(o, x + r_.range(0.2, 0.8), y, z + r_.range(0.2, 0.8), ang, r_.range(0.012, 0.024), r_.range(0.5, 1.05), r_.range(0.18, 0.42), 0.76 * t, 0.68 * t, 0.44 * t, s, l, (s - 25.0).max(0.0));
                }
                for _ in 0..4 { blade(o, x + r_.range(0.3, 0.7), y, z + r_.range(0.3, 0.7), r_.range(0.0, 6.28), r_.range(0.03, 0.05), r_.range(0.15, 0.3), 0.08, 0.46 * base, 0.5 * base, 0.28 * base, s, l, (s - 40.0).max(0.0)); }
            }
            "sage" => {
                // Armoise : des tiges ligneuses qui s'écartent du collet, couvertes de petites touffes de feuilles gris-vert argenté.
                let (a0, c0) = (x + r_.range(0.42, 0.58), z + r_.range(0.42, 0.58)); let size = r_.range(0.8, 1.15); let base = [0.5, 0.56, 0.47];
                let n = r_.int(5, 7); let spin = r_.range(0.0, 6.28);
                for i in 0..n {
                    let a = spin + i as f64 / n as f64 * 6.28 + r_.range(-0.3, 0.3); let (rr, hh) = (r_.range(0.12, 0.3) * size, r_.range(0.22, 0.44) * size);
                    let tip = [a0 + cos(a) * rr, y + hh, c0 + sin(a) * rr]; rod(o, [a0, y, c0], tip, 0.022, 0.012, [0.36, 0.3, 0.24], s, l, FLAT, 0.0, 40.0);
                    for q in 0..r_.int(9, 13) {
                        let f = 0.35 + 0.65 * q as f64 / 12.0; let (px, py, pz) = (a0 + (tip[0] - a0) * f + r_.range(-0.09, 0.09), y + (tip[1] - y) * f + r_.range(-0.05, 0.07), c0 + (tip[2] - c0) * f + r_.range(-0.09, 0.09));
                        let w = r_.range(0.03, 0.055) * size; let k = r_.range(0.82, 1.15) * (0.75 + 0.35 * f); let silver = r_.range(0.0, 0.12);
                        bx(o, px - w, py - w * 0.7, pz - w, px + w, py + w * 0.7, pz + w, (base[0] + silver) * k, (base[1] + silver) * k, (base[2] + silver) * k, 30.0 * f, s, l, FOLIAGE, true, 40.0 * f, 255.0);
                    }
                }
            }
            "cactus" => {
                // Cactus : un fût côtelé plus fin qu'un bloc, piqué d'aréoles claires ; il se raccorde aux cactus voisins pour former tronc et bras.
                let up = voxel(0, 1, 0) == b; let down = voxel(0, -1, 0) == b; let sides: Vec<(i32, i32)> = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter(|d| voxel(d.0, 0, d.1) == b && (!down || voxel(d.0, -1, d.1) != b)).collect(); // deux fûts côte à côte ne se soudent qu'au pied du bras, pas à chaque étage
                let w = if sides.is_empty() || up || down { 0.21 + 0.03 * ((hash_int(wx, 0, wz, 5) & 3) as f64 / 3.0) } else { 0.17 };
                let (cx, cz) = (x + 0.5, z + 0.5); let g = [0.19, 0.4, 0.2];
                let col = |o: &mut VBuf, y0: f64, y1: f64, r_: &mut Rng| {
                    rod(o, [cx, y + y0, cz], [cx, y + y1, cz], w, w, g, s, l, FLAT, 0.0, 0.0);
                    for k in 0..8 { let a = k as f64 * 0.785 + 0.39; let (rx, rz) = (cx + cos(a) * w * 1.02, cz + sin(a) * w * 1.02); rod(o, [rx, y + y0, rz], [rx, y + y1, rz], 0.035, 0.035, [g[0] * 1.15, g[1] * 1.15, g[2] * 1.1], s, l, FLAT, 0.0, 0.0);
                        let mut t = y0 + 0.08; while t < y1 - 0.04 { if r_.next() < 0.8 { let (sx, sz) = (cx + cos(a) * (w + 0.05), cz + sin(a) * (w + 0.05)); bx3(o, sx - 0.012, y + t, sz - 0.012, sx + 0.012, y + t + 0.024, sz + 0.012, 0.88, 0.85, 0.72, 0.0, s, l); } t += 0.16; } }
                };
                if up || down || sides.is_empty() || sides.len() == 1 && up {
                    let y0 = if down || sides.is_empty() { 0.0 } else { 0.5 - w }; let y1 = if up { 1.0 } else { 0.86 };
                    col(o, y0, y1, r_); if !up { rod(o, [cx, y + y1, cz], [cx, y + y1 + 0.06, cz], w * 0.85, w * 0.55, g, s, l, FLAT, 0.0, 0.0); } // sommet arrondi
                }
                for (dx, dz) in &sides { let e = [cx + *dx as f64 * 0.5, y + 0.5, cz + *dz as f64 * 0.5]; rod(o, [cx, y + 0.5, cz], e, w * 0.9, w * 0.9, g, s, l, FLAT, 0.0, 0.0); }
                if !up && !down && !sides.is_empty() && !(sides.len() == 1 && up) { rod(o, [cx, y + 0.5 - w, cz], [cx, y + 0.5 + w, cz], w, w, g, s, l, FLAT, 0.0, 0.0); } // coude d'un bras horizontal
                return;
            }
            "heather" => {
                // Bruyère : un coussin bas de rameaux ligneux serrés, couverts de minuscules feuilles et d'épis de fleurs mauves.
                let n = r_.int(6, 9); let bloom = r_.range(0.6, 1.0);
                for _ in 0..n {
                    let (a, c) = (x + r_.range(0.12, 0.88), z + r_.range(0.12, 0.88)); let h = r_.range(0.14, 0.32); let top = [a + r_.range(-0.06, 0.06), y + h, c + r_.range(-0.06, 0.06)];
                    rod(o, [a, y, c], top, 0.012, 0.007, [0.3, 0.24, 0.18], s, l, FLAT, 0.0, 30.0);
                    for k in 0..4 { let f = 0.3 + 0.17 * k as f64; let (px, py, pz) = (a + (top[0] - a) * f, y + h * f, c + (top[2] - c) * f); let w = 0.035 - 0.005 * k as f64; let g = r_.range(0.85, 1.1); bx(o, px - w, py, pz - w, px + w, py + 0.04, pz + w, 0.24 * g, 0.34 * g, 0.2 * g, 40.0 * f, s, l, FOLIAGE, true, 50.0 * f, 255.0); }
                    let k = r_.range(0.85, 1.15) * bloom; bx(o, top[0] - 0.022, top[1] - 0.09, top[2] - 0.022, top[0] + 0.022, top[1] + 0.02, top[2] + 0.022, 0.62 * k, 0.32 * k, 0.6 * k, 50.0, s, l, FOLIAGE, true, 60.0, 255.0);
                }
            }
            "cotton" => {
                // Linaigrette : de fines tiges qui portent chacune une houppe de coton blanc.
                for _ in 0..r_.int(5, 8) { let (a, c) = (x + r_.range(0.15, 0.85), z + r_.range(0.15, 0.85)); let h = r_.range(0.3, 0.55); let top = [a + r_.range(-0.05, 0.05), y + h, c + r_.range(-0.05, 0.05)];
                    rod(o, [a, y, c], top, 0.008, 0.006, [0.4, 0.46, 0.28], s, l, FOLIAGE, 0.0, 90.0); let w = r_.range(0.035, 0.05); bx(o, top[0] - w, top[1], top[2] - w, top[0] + w, top[1] + w * 1.6, top[2] + w, 0.95, 0.95, 0.92, 90.0, s, l, FOLIAGE, true, 100.0, 255.0); }
                for _ in 0..3 { blade(o, x + r_.range(0.2, 0.8), y, z + r_.range(0.2, 0.8), r_.range(0.0, 6.28), 0.03, r_.range(0.15, 0.3), 0.1, 0.38, 0.46, 0.22, s, l, (s - 40.0).max(0.0)); }
            }
            "deadbush" => {
                // Buisson mort : des tiges ligneuses en volume, qui se ramifient trois fois et finissent en brindilles grises.
                let (a0, c0) = (x + r_.range(0.42, 0.58), z + r_.range(0.42, 0.58)); let gray = r_.range(0.0, 1.0); let size = r_.range(0.8, 1.2);
                let col = |k: f64| [(0.42 + 0.1 * gray) * k, (0.35 + 0.12 * gray) * k, (0.27 + 0.15 * gray) * k];
                let n = r_.int(5, 8); let spin = r_.range(0.0, 6.28);
                let mut stack: Vec<([f64; 3], f64, f64, f64, f64, u8)> = (0..n).map(|i| ([a0, y, c0], spin + i as f64 / n as f64 * 6.28, r_.range(0.35, 0.95), r_.range(0.3, 0.5) * size, 0.022, 0u8)).collect();
                while let Some((p0, a, up, len, w, depth)) = stack.pop() {
                    let (h, sp) = (up * len, (1.0 - up * up).max(0.05).sqrt() * len); let p1 = [p0[0] + cos(a) * sp, p0[1] + h, p0[2] + sin(a) * sp];
                    rod(o, p0, p1, w, w * 0.6, col(r_.range(0.85, 1.15) * (1.0 + 0.08 * depth as f64)), s, l, FLAT, 0.0, 0.0);
                    if depth < 2 { for _ in 0..r_.int(2, 3) { let f = r_.range(0.45, 1.0); let q = [p0[0] + (p1[0] - p0[0]) * f, p0[1] + (p1[1] - p0[1]) * f, p0[2] + (p1[2] - p0[2]) * f]; stack.push((q, a + r_.range(-0.9, 0.9), (up + r_.range(-0.3, 0.2)).clamp(0.15, 0.95), len * r_.range(0.4, 0.6), w * 0.6, depth + 1)); } }
                }
            }
            "blueberry" => {
                // Myrtillier : des rameaux fins et anguleux, de petites feuilles ovales et quelques baies bleu nuit.
                let n = r_.int(5, 8);
                for _ in 0..n {
                    let (a, c) = (x + r_.range(0.15, 0.85), z + r_.range(0.15, 0.85)); let h = r_.range(0.14, 0.32); let t = r_.range(0.85, 1.15); let lean = (r_.range(-0.06, 0.06), r_.range(-0.06, 0.06));
                    let top = [a + lean.0, y + h, c + lean.1]; rod(o, [a, y, c], top, 0.01, 0.006, [0.3 * t, 0.36 * t, 0.16 * t], s, l, FLAT, 0.0, 30.0);
                    for k in 0..r_.int(5, 8) { let f = r_.range(0.35, 1.0); let (px, py, pz) = (a + lean.0 * f + r_.range(-0.05, 0.05), y + h * f, c + lean.1 * f + r_.range(-0.05, 0.05)); let (wl, wd) = if k % 2 == 0 { (0.035, 0.02) } else { (0.02, 0.035) }; let g = r_.range(0.85, 1.15);
                        bx(o, px - wl, py, pz - wd, px + wl, py + 0.012, pz + wd, 0.26 * t * g, 0.46 * t * g, 0.18 * t * g, 50.0 * f, s, l, FOLIAGE, true, 60.0 * f, 255.0); }
                    if r_.next() < 0.65 { let f = r_.range(0.3, 0.8); let (px, py, pz) = (a + lean.0 * f + r_.range(-0.03, 0.03), y + h * f - 0.03, c + lean.1 * f + r_.range(-0.03, 0.03)); if !picked { bx(o, px - 0.022, py, pz - 0.022, px + 0.022, py + 0.042, pz + 0.022, 0.12, 0.15, 0.38, 40.0, s, l, FLAT, true, 50.0, 255.0); } }
                }
            }
            "rowan" => {
                // Jeune sorbier : deux ou trois tiges fines, des feuilles composées en folioles qui roussissent, des grappes de baies rouges.
                let (a0, c0) = (x + 0.5, z + 0.5); let hh = r_.range(0.85, 1.4); let n = r_.int(2, 3);
                for _ in 0..n {
                    let top = [a0 + r_.range(-0.18, 0.18), y + hh * r_.range(0.75, 1.0), c0 + r_.range(-0.18, 0.18)]; rod(o, [a0 + r_.range(-0.04, 0.04), y, c0 + r_.range(-0.04, 0.04)], top, 0.025, 0.012, [0.4, 0.33, 0.26], s, l, FLAT, 0.0, 60.0);
                    for _ in 0..r_.int(4, 6) {
                        // Feuille composée : une nervure et des paires de folioles allongées de part et d'autre.
                        let f = r_.range(0.45, 1.0); let q = [a0 + (top[0] - a0) * f, y + (top[1] - y) * f, c0 + (top[2] - c0) * f]; let a = r_.range(0.0, 6.28); let len = r_.range(0.2, 0.32); let warm = r_.next();
                        let e = [q[0] + cos(a) * len, q[1] + r_.range(-0.04, 0.06), q[2] + sin(a) * len]; rod(o, q, e, 0.006, 0.004, [0.42, 0.4, 0.2], s, l, FOLIAGE, 60.0, 90.0);
                        let col = [(0.4 + 0.42 * warm), (0.44 - 0.16 * warm), 0.14 + 0.02 * warm];
                        for k in 1..=4 { let g = k as f64 / 4.5; let (mx, my, mz) = (q[0] + (e[0] - q[0]) * g, q[1] + (e[1] - q[1]) * g, q[2] + (e[2] - q[2]) * g); for side in [-1.0, 1.0] { let (px, pz) = (mx - sin(a) * 0.045 * side, mz + cos(a) * 0.045 * side); let kk = r_.range(0.85, 1.15);
                            bx(o, px - 0.028, my, pz - 0.028, px + 0.028, my + 0.01, pz + 0.028, col[0] * kk, col[1] * kk, col[2] * kk, 70.0, s, l, FOLIAGE, true, 90.0, 255.0); } }
                    }
                    for _ in 0..r_.int(1, 2) { let q = [top[0] + r_.range(-0.1, 0.1), top[1] - r_.range(0.05, 0.2), top[2] + r_.range(-0.1, 0.1)];
                        for (ox, oy, oz) in [(0.0, 0.0, 0.0), (0.04, -0.03, 0.02), (-0.035, -0.03, -0.02), (0.01, -0.06, -0.035), (-0.02, -0.07, 0.03), (0.03, -0.09, -0.01)] { if picked { continue; } bx(o, q[0] + ox - 0.022, q[1] + oy, q[2] + oz - 0.022, q[0] + ox + 0.022, q[1] + oy + 0.04, q[2] + oz + 0.022, 0.9, 0.13, 0.08, 60.0, s, l, FLAT, true, 70.0, 255.0); } }
                }
            }
            "icicle" => {
                // Glaçons : des pointes effilées qui pendent du bloc du dessus.
                let n = r_.int(2, 4);
                for _ in 0..n {
                    let a = x + r_.range(0.2, 0.8); let c = z + r_.range(0.2, 0.8); let len = r_.range(0.3, 0.95); let w0 = r_.range(0.05, 0.1);
                    for k in 0..3 { let f = k as f64 / 3.0; let w = w0 * (1.0 - f * 0.7); bx3(o, a - w, y + 1.0 - len * (f + 1.0 / 3.0), c - w, a + w, y + 1.0 - len * f, c + w, 0.78, 0.88, 0.98, 0.0, s, l); }
                }
            }
            "glowcap" => {
                // Champignon lumineux : un pied pâle, un chapeau qui éclaire le sous-bois.
                let n = r_.int(2, 4);
                for _ in 0..n {
                    let a = x + r_.range(0.25, 0.75); let c = z + r_.range(0.25, 0.75); let h = r_.range(0.2, 0.5); let w = r_.range(0.08, 0.17);
                    bx3(o, a - 0.03, y, c - 0.03, a + 0.03, y + h, c + 0.03, 0.82, 0.86, 0.9, 0.0, s, l);
                    let col = GLOW[glow_index(b).unwrap_or(0)]; // vert, bleu, rose, violet ou turquoise : la couleur est celle du bloc
                    bx(o, a - w, y + h, c - w, a + w, y + h + 0.09, c + w, col[0], col[1], col[2], 0.0, s, 255.0, EMIT, true, 0.0, 255.0);
                }
            }
            "mushroom" => {
                let n = r_.int(1, 3);
                for _ in 0..n {
                    let a = x + r_.range(0.3, 0.7); let c = z + r_.range(0.3, 0.7); let h = r_.range(0.14, 0.36); let w = r_.range(0.11, 0.2);
                    bx3(o, a - 0.04, y, c - 0.04, a + 0.04, y + h, c + 0.04, 0.9, 0.82, 0.68, 0.0, s, l);
                    bx3(o, a - w, y + h, c - w, a + w, y + h + 0.1, c + w, 0.78, 0.6, 0.42, 0.0, s, l);
                    bx3(o, a - w * 0.6, y + h + 0.1, c - w * 0.6, a + w * 0.6, y + h + 0.16, c + w * 0.6, 0.85, 0.68, 0.5, 0.0, s, l);
                }
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn face(o: &mut VBuf, p: [f64; 12], n: [f64; 3], wa: f64, wb: f64, ao_l: f64, ao: f64, col: [f64; 3], s: f64, l: f64, kd: u8) {
    let ll = 0.86 + 0.14 * n[1] + 0.05 * n[0]; let (r, g, b) = (col[0] * ll, col[1] * ll, col[2] * ll);
    o.v(p[0], p[1], p[2], 0.0, n[0], n[1], n[2], wa, ao_l, s, l, kd, r, g, b);
    o.v(p[3], p[4], p[5], 0.0, n[0], n[1], n[2], wa, ao_l, s, l, kd, r, g, b);
    o.v(p[6], p[7], p[8], 0.0, n[0], n[1], n[2], wb, ao, s, l, kd, r, g, b);
    o.v(p[9], p[10], p[11], 0.0, n[0], n[1], n[2], wb, ao, s, l, kd, r, g, b);
}
/// Tige en volume : un prisme à section carrée de `a` vers `b`, qui s'affine de `w0` à `w1`, fermé au bout.
#[allow(clippy::too_many_arguments)]
fn rod(o: &mut VBuf, a: [f64; 3], b: [f64; 3], w0: f64, w1: f64, col: [f64; 3], s: f64, l: f64, kd: u8, wa: f64, wb: f64) {
    let d0 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let dl = hypot3(d0[0], d0[1], d0[2]).max(1e-6); let d = [d0[0] / dl, d0[1] / dl, d0[2] / dl];
    let cr = |p: [f64; 3], q: [f64; 3]| [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]; let nz = |p: [f64; 3]| { let m = hypot3(p[0], p[1], p[2]).max(1e-6); [p[0] / m, p[1] / m, p[2] / m] };
    let u = nz(cr(d, if d[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] })); let v = cr(u, d);
    let at = |p: [f64; 3], n: [f64; 3], r: [f64; 3], w: f64, sr: f64| [p[0] + (n[0] + r[0] * sr) * w, p[1] + (n[1] + r[1] * sr) * w, p[2] + (n[2] + r[2] * sr) * w];
    for n in [u, v, [-u[0], -u[1], -u[2]], [-v[0], -v[1], -v[2]]] {
        let r = cr(d, n); let (p0, p1, p2, p3) = (at(a, n, r, w0, -1.0), at(a, n, r, w0, 1.0), at(b, n, r, w1, 1.0), at(b, n, r, w1, -1.0));
        face(o, [p0[0], p0[1], p0[2], p1[0], p1[1], p1[2], p2[0], p2[1], p2[2], p3[0], p3[1], p3[2]], n, wa, wb, 200.0, 255.0, col, s, l, kd);
    }
    let c = |su: f64, sv: f64| [b[0] + (u[0] * su + v[0] * sv) * w1, b[1] + (u[1] * su + v[1] * sv) * w1, b[2] + (u[2] * su + v[2] * sv) * w1];
    let (q0, q1, q2, q3) = (c(-1.0, 1.0), c(1.0, 1.0), c(1.0, -1.0), c(-1.0, -1.0));
    face(o, [q0[0], q0[1], q0[2], q1[0], q1[1], q1[2], q2[0], q2[1], q2[2], q3[0], q3[1], q3[2]], d, wb, wb, 255.0, 255.0, col, s, l, kd);
}
/// Pavé coloré, pour le décor et les petits modèles.
#[allow(clippy::too_many_arguments)]
pub fn bx(o: &mut VBuf, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, r: f64, g: f64, b: f64, wind: f64, s: f64, l: f64, kd: u8, bottom: bool, wt: f64, ao: f64) {
    let c = [r, g, b];
    face(o, [x0, y1, z1, x1, y1, z1, x1, y1, z0, x0, y1, z0], [0.0, 1.0, 0.0], wt, wt, 255.0, ao, c, s, l, kd);
    if bottom { face(o, [x0, y0, z0, x1, y0, z0, x1, y0, z1, x0, y0, z1], [0.0, -1.0, 0.0], wind, wind, 255.0, ao, c, s, l, kd); }
    let sa = ao * 0.8;
    face(o, [x0, y0, z1, x1, y0, z1, x1, y1, z1, x0, y1, z1], [0.0, 0.0, 1.0], wind, wt, sa, ao, c, s, l, kd);
    face(o, [x1, y0, z0, x0, y0, z0, x0, y1, z0, x1, y1, z0], [0.0, 0.0, -1.0], wind, wt, sa, ao, c, s, l, kd);
    face(o, [x1, y0, z1, x1, y0, z0, x1, y1, z0, x1, y1, z1], [1.0, 0.0, 0.0], wind, wt, sa, ao, c, s, l, kd);
    face(o, [x0, y0, z0, x0, y0, z1, x0, y1, z1, x0, y1, z0], [-1.0, 0.0, 0.0], wind, wt, sa, ao, c, s, l, kd);
}
#[allow(clippy::too_many_arguments)]
fn bx3(o: &mut VBuf, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, r: f64, g: f64, b: f64, wind: f64, s: f64, l: f64) { bx(o, x0, y0, z0, x1, y1, z1, r, g, b, wind, s, l, FLAT, false, wind, 255.0) }
#[allow(clippy::too_many_arguments)]
fn blade(o: &mut VBuf, x: f64, y: f64, z: f64, a: f64, w: f64, h: f64, lean: f64, r: f64, g: f64, b: f64, s: f64, l: f64, sky2: f64) {
    let (ca, sa) = (cos(a), sin(a)); let (wx, wz, tx, tz, ty) = (-sa * w, ca * w, x + ca * lean, z + sa * lean, y + h);
    let (nx, nz, ny, mh) = (ca * 0.35, sa * 0.35, 0.93, 0.55);
    let (mx, mz, my) = (x + ca * lean * 0.35, z + sa * lean * 0.35, y + h * mh);
    let d = 0.62; let f = FOLIAGE;
    o.v(x - wx, y, z - wz, 0.0, nx, ny, nz, 0.0, 150.0, sky2, l, f, r * d, g * d, b * d);
    o.v(x + wx, y, z + wz, 0.0, nx, ny, nz, 0.0, 150.0, sky2, l, f, r * d, g * d, b * d);
    o.v(mx + wx * 0.8, my, mz + wz * 0.8, 0.0, nx, ny, nz, 60.0, 225.0, s, l, f, r * 0.9, g * 0.9, b * 0.9);
    o.v(mx - wx * 0.8, my, mz - wz * 0.8, 0.0, nx, ny, nz, 60.0, 225.0, s, l, f, r * 0.9, g * 0.9, b * 0.9);
    o.v(mx - wx * 0.8, my, mz - wz * 0.8, 0.0, nx, ny, nz, 60.0, 225.0, s, l, f, r * 0.9, g * 0.9, b * 0.9);
    o.v(mx + wx * 0.8, my, mz + wz * 0.8, 0.0, nx, ny, nz, 60.0, 225.0, s, l, f, r * 0.9, g * 0.9, b * 0.9);
    o.v(tx + wx * 0.1, ty, tz + wz * 0.1, 0.0, nx, ny, nz, 170.0, 255.0, s, l, f, r * 1.12, g * 1.12, b * 1.12);
    o.v(tx - wx * 0.1, ty, tz - wz * 0.1, 0.0, nx, ny, nz, 170.0, 255.0, s, l, f, r * 1.12, g * 1.12, b * 1.12);
}
fn stem(o: &mut VBuf, x: f64, y: f64, z: f64, h: f64, s: f64, l: f64) { bx(o, x - 0.016, y, z - 0.016, x + 0.016, y + h, z + 0.016, 0.25, 0.42, 0.13, 0.0, s, l, FOLIAGE, false, 90.0, 255.0) }

#[allow(clippy::too_many_arguments)]
fn leaf_cubes(o: &mut VBuf, b: Id, x: f64, y: f64, z: f64, wx: i32, yi: i32, wz: i32, s: f64, l: f64, lod: u8) {
    let layer = BLOCKS[b as usize].faces[0] as f64; let t = BLOCKS[b as usize].tint;
    let mut r = Rng::new(hash_int(wx, yi, wz, 77)); let zone = hash_int(wx >> 3, yi >> 2, wz >> 3, 7) as f64 / 4294967296.0; let lit = 0.74 + 0.4 * (s / 255.0);
    // Épicéa : un étage net d'un bloc, dessus et côtés distincts (neige sur le dessus quand il y en a).
    if b == B::SPRUCE_LEAVES || b == B::SPRUCE_LEAVES_SNOW {
        let bk = BLOCKS[b as usize]; let (top, side, bot) = (bk.dir_faces[1] as f64, bk.dir_faces[0] as f64, bk.dir_faces[2] as f64); let j = |r: &mut Rng| r.range(-0.05, 0.05);
        let (a, e, c) = (x + j(&mut r), y, z + j(&mut r)); let (a1, e1, c1) = (a + 1.0 + j(&mut r).abs(), e + 1.0, c + 1.0 + j(&mut r).abs()); let k = r.range(0.9, 1.08) * lit;
        let mut quad = |p: [f64; 12], ly: f64, nx: f64, ny: f64, nz: f64, ao: f64| { for i in (0..12).step_by(3) { o.v(p[i], p[i + 1], p[i + 2], ly, nx, ny, nz, 60.0, ao, s, l, LEAF, k, k, k); } };
        quad([a, e1, c1, a1, e1, c1, a1, e1, c, a, e1, c], top, 0.0, 1.0, 0.0, 255.0);
        quad([a, e, c1, a1, e, c1, a1, e1, c1, a, e1, c1], side, 0.0, 0.0, 1.0, 215.0); quad([a1, e, c, a, e, c, a, e1, c, a1, e1, c], side, 0.0, 0.0, -1.0, 215.0);
        quad([a1, e, c1, a1, e, c, a1, e1, c, a1, e1, c1], side, 1.0, 0.0, 0.0, 215.0); quad([a, e, c, a, e, c1, a, e1, c1, a, e1, c], side, -1.0, 0.0, 0.0, 215.0);
        quad([a, e, c, a1, e, c, a1, e, c1, a, e, c1], bot, 0.0, -1.0, 0.0, 150.0); return;
    }
    let n = if lod == 0 { 3 } else { 1 };
    for _ in 0..n {
        let size = if lod == 0 { r.range(0.5, 0.86) } else { r.range(1.0, 1.14) };
        let off = |r: &mut Rng| if lod == 0 { r.range(0.0, 1.0 - size * 0.55) } else { r.range(-0.1, 0.02) };
        let a = x + off(&mut r); let e = y + off(&mut r); let c = z + off(&mut r);
        let k = r.range(0.8, 1.22) * lit; let warm = r.range(0.92, 1.1) * (0.92 + 0.34 * zone);
        let (rr, gg, bb) = (t[0] * k * warm, t[1] * k, t[2] * k * 0.92);
        let (a1, e1, c1) = (a + size, e + size, c + size);
        let mut quad = |p: [f64; 12], nx: f64, ny: f64, nz: f64, ao: f64| { for j in (0..12).step_by(3) { o.v(p[j], p[j + 1], p[j + 2], layer, nx, ny, nz, 110.0, ao, s, l, LEAF, rr, gg, bb); } };
        quad([a, e1, c1, a1, e1, c1, a1, e1, c, a, e1, c], 0.0, 1.0, 0.0, 255.0);
        quad([a, e, c1, a1, e, c1, a1, e1, c1, a, e1, c1], 0.0, 0.0, 1.0, 215.0);
        quad([a1, e, c, a, e, c, a, e1, c, a1, e1, c], 0.0, 0.0, -1.0, 215.0);
        quad([a1, e, c1, a1, e, c, a1, e1, c, a1, e1, c1], 1.0, 0.0, 0.0, 215.0);
        quad([a, e, c, a, e, c1, a, e1, c1, a, e1, c], -1.0, 0.0, 0.0, 215.0);
        quad([a, e, c, a1, e, c, a1, e, c1, a, e, c1], 0.0, -1.0, 0.0, 150.0);
    }
}

/// Échelle des positions du relief lointain (quarts de bloc) : assez pour porter à 8 km de son centre.
pub const FAR_SCALE: f64 = 4.0;
/// Côté des tuiles d'arbres lointains, en blocs ; et l'échelle de leurs positions (huitièmes de bloc).
pub const TREE_TILE: i32 = 128; pub const TREE_SCALE: f64 = 8.0;
/// Les anneaux lisses au-delà des colonnes : (maille, demi-côté), le précédent faisant le trou du suivant.
const FAR_RINGS: [(f64, f64); 3] = [(16.0, 1536.0), (64.0, 4096.0), (256.0, 7936.0)];

/// Une face d'une boîte alignée (0 dessus, 1 dessous, 2 +z, 3 -z, 4 +x, 5 -x), dans le repère du relief lointain.
#[allow(clippy::too_many_arguments)]
fn far_face(o: &mut VBuf, f: usize, b: [f64; 6], layer: f64, kd: u8, t: [f64; 3], ao: f64) {
    let (a, bx, y0, y1, c, d) = (b[0], b[3], b[1], b[4], b[2], b[5]);
    let (q, n): ([[f64; 3]; 4], [f64; 3]) = match f {
        0 => ([[a, y1, d], [bx, y1, d], [bx, y1, c], [a, y1, c]], [0.0, 1.0, 0.0]), 1 => ([[a, y0, c], [bx, y0, c], [bx, y0, d], [a, y0, d]], [0.0, -1.0, 0.0]),
        2 => ([[a, y0, d], [bx, y0, d], [bx, y1, d], [a, y1, d]], [0.0, 0.0, 1.0]), 3 => ([[bx, y0, c], [a, y0, c], [a, y1, c], [bx, y1, c]], [0.0, 0.0, -1.0]),
        4 => ([[bx, y0, d], [bx, y0, c], [bx, y1, c], [bx, y1, d]], [1.0, 0.0, 0.0]), _ => ([[a, y0, c], [a, y0, d], [a, y1, d], [a, y1, c]], [-1.0, 0.0, 0.0]) };
    for v in q { o.v(v[0], v[1], v[2], layer, n[0], n[1], n[2], 0.0, ao, 255.0, 0.0, kd, t[0], t[1], t[2]); }
}
/// La teinte que le maillage des chunks donne à une face de ce bloc.
fn block_tint(b: Id) -> [f64; 3] { let t0 = TONES[tone(b) as usize]; let t1 = tints().1[tint_index(b) as usize]; [t0[0] * t1[0], t0[1] * t1[1], t0[2] * t1[2]] }
/// La couleur moyenne d'une face de bloc, telle que le moteur la montre de loin (albédo² × teinte, un peu désaturé comme
/// dans le G-buffer) : le relief lisse la reçoit en teinte unie (sa racine, le moteur l'élève au carré), pour que le lointain
/// et le monde qui le remplace aient les mêmes couleurs.
pub fn far_albedo(b: Id, face: usize) -> [f64; 3] {
    let l = BLOCKS[b as usize].dir_faces[face] as usize; let a = mat_avg2().get(l).copied().unwrap_or([0.25; 3]); let t = block_tint(b);
    let mut c = [a[0] * t[0], a[1] * t[1], a[2] * t[2]]; let lum = 0.3 * c[0] + 0.6 * c[1] + 0.1 * c[2];
    let k = if is_leaf(b) { 0.86 * 0.8 } else { 0.86 }; for v in c.iter_mut() { *v = lum + (*v - lum) * k; }
    if is_leaf(b) { c = [c[0] * 0.74, c[1] * 0.8, c[2] * 0.74]; }
    if (4..16).contains(&l) { let lum = 0.3 * c[0] + 0.6 * c[1] + 0.1 * c[2]; c = [(lum + (c[0] - lum) * 0.74) * 0.84, (lum + (c[1] - lum) * 0.74) * 0.82, (lum + (c[2] - lum) * 0.74) * 0.86]; }
    c
}
fn far_leaf(c: &crate::gen::Column) -> Id {
    use crate::biome::Biome as Bi; let n = |s: &str| by_name(s).unwrap_or(B::OAK_LEAVES);
    if c.mix.strong(Bi::Taiga) > 0.5 { n("spruce_leaves_snow") } else if c.mix.strong(Bi::Mountains) > 0.5 { n("spruce_leaves") } else if c.mix.strong(Bi::DeepForest) > 0.5 { n("oak_leaves_deep") } else { B::OAK_LEAVES }
}
/// L'eau de loin : bleu-vert sur les petits fonds, bleu nuit au large.
fn far_water(c: &crate::gen::Column) -> [f64; 3] {
    let fond = (c.water - c.h).max(0.0); let warm = crate::noise::smooth(0.2, 0.5, c.mix.temp);
    if c.mix.sea > 0.005 && c.water == crate::gen::SEA { let k = crate::noise::smooth(2.0, 22.0, fond); let sh = [0.06 + 0.02 * warm, 0.2 + 0.1 * warm, 0.24 + 0.05 * warm]; let dp = [0.012, 0.05, 0.12]; [0, 1, 2].map(|i| sh[i] + (dp[i] - sh[i]) * k) }
    else { [0.05, 0.12, 0.16] }
}

/// Sous les terres d'Aethéria, ce qui descend plus bas que le fond du monde (y = 0, où les chunks s'arrêtent) : la pointe
/// rocheuse renversée, en colonnes de 4 × 4 blocs qui pendent de y = 2 jusqu'à leur fond (`aetheria::under_tip`), avec
/// leurs tranches en gradins. On ne peut pas l'atteindre (c'est l'abîme), on la voit seulement, comme le relief lointain.
fn aeth_tips(cx0: f64, cz0: f64) -> (Vec<u8>, usize) {
    let mut o = VBuf::new(120_000); o.scale = FAR_SCALE;
    let c = crate::aetheria::DIMS[0].center; const S: i32 = 4; const R: i32 = 1350; let n = 2 * R / S; let m = (n + 2) as usize;
    let (bx0, bz0) = (c[0] as f64 - R as f64, c[1] as f64 - R as f64); // coin de la grille, dans le monde
    let mut tip = vec![f64::NAN; m * m]; // le fond de chaque colonne, NAN là où il n'y a rien à dessiner (pas de terre, ou les chunks y suffisent)
    for j in 0..m { for i in 0..m { let (x, z) = (bx0 + (i as f64 - 1.0) * S as f64 + 2.0, bz0 + (j as f64 - 1.0) * S as f64 + 2.0);
        if let Some(b) = crate::aetheria::under_tip(x, z) { if b < 1.0 { tip[i + j * m] = b.floor(); } } } }
    let id = |s: &str| by_name(s).unwrap_or(B::STONE); let mats = [id("stone"), id("granite"), id("slate"), id("stone"), id("basalt")];
    let x_of = |i: i32| bx0 + i as f64 * S as f64 - cx0; let z_of = |j: i32| bz0 + j as f64 * S as f64 - cz0; const TOP: f64 = 10.0; // jusque dans la roche des chunks : pas de jour entre les deux
    for j in 0..n { for i in 0..n { let k = (i + 1) as usize + (j + 1) as usize * m; let b = tip[k]; if b.is_nan() { continue; }
        // sous les profondeurs du Puits, la colonne s'arrête au fond du monde (les salles y descendent jusqu'à y = 0)
        let (cu, cw) = (bx0 + i as f64 * S as f64 + 2.0 - c[0] as f64, bz0 + j as f64 * S as f64 + 2.0 - c[1] as f64);
        // sous la capitale, la même roche que dans les chunks (des strates, des veines d'Éther) ; ailleurs, des pierres tirées
        let capitale = crate::aetheria::capital_top(cu, cw).is_some(); let (wx, wz) = (bx0 as i32 + i * S + 2, bz0 as i32 + j * S + 2);
        let roche = |y: f64, k: i32| if capitale { crate::aetheria::roche_dessous(wx, y as i32, wz, 40) } else { mats[(crate::noise::hash_float(i * 7 + k, j, (y as i32).div_euclid(24), 5) * mats.len() as f64) as usize % mats.len()] };
        let h = crate::noise::hash_float(i, j, 41, 3); let mat = if capitale { roche(b, 0) } else { mats[(h * mats.len() as f64) as usize % mats.len()] }; let l = BLOCKS[mat as usize].dir_faces[0] as f64;
        let top = if crate::aetheria::sous_les_profondeurs(cu, cw) { 0.0 } else { TOP }; if b >= top { continue; }
        let bx = [x_of(i), b, z_of(j), x_of(i + 1), top, z_of(j + 1)];
        far_face(&mut o, 1, bx, l, TEX, block_tint(mat), 180.0); // le dessous
        for (f, di, dj) in [(2usize, 0i32, 1i32), (3, 0, -1), (4, 1, 0), (5, -1, 0)] { // les tranches, vers chaque voisine moins profonde
            let nb = tip[(i + 1 + di) as usize + (j + 1 + dj) as usize * m]; let lo = if nb.is_nan() { top } else { nb.min(top) }; if lo <= b { continue; }
            let step = if capitale { 7.0 } else { 24.0 }; let mut y = b; while y < lo { let y1 = (y + step).min(lo); let mt = roche((y + y1) / 2.0, f as i32);
                far_face(&mut o, f, [bx[0], y, bx[2], bx[3], y1, bx[5]], BLOCKS[mt as usize].dir_faces[0] as f64, TEX, block_tint(mt), 205.0); y = y1; } }
    } }
    aeth_dessus(&mut o, cx0, cz0);
    let n = o.n; (o.data, n)
}
/// Le dessus d'Aethéria vu de loin, au-delà des chunks chargés (sinon la ville s'arrête net sur la mer de nuages) : le sol
/// de l'île et des territoires en colonnes de 4 × 4 (le volcan de la Forge compris), les bâtiments du plan cadastral en
/// volumes (murs, toit dans la teinte de leur quartier), le palais, et les quatre ponts.
fn aeth_dessus(o: &mut VBuf, cx0: f64, cz0: f64) {
    let c = crate::aetheria::DIMS[0].center; const S: i32 = 4; const R: i32 = 1350; let n = 2 * R / S; let m = (n + 2) as usize;
    let (bx0, bz0) = (c[0] as f64 - R as f64, c[1] as f64 - R as f64); let id = |s: &str| by_name(s).unwrap_or(B::STONE);
    // la hauteur et la matière de chaque colonne
    let mut top = vec![f64::NAN; m * m]; let mut mat = vec![0 as Id; m * m];
    let (marbre, rue, herbe, noir, basalte, roche) = (id("aether_marble"), id("polished_stone"), id("grass"), id("marble_black"), id("basalt"), id("stone"));
    for j in 0..m { for i in 0..m { let (u, w) = (bx0 + (i as f64 - 1.0) * S as f64 + 2.0 - c[0] as f64, bz0 + (j as f64 - 1.0) * S as f64 + 2.0 - c[1] as f64); let k = i + j * m;
        if let Some((t, voie)) = crate::aetheria::capital_top(u, w) { top[k] = t.floor(); mat[k] = if voie { marbre } else if crate::aetheria::street(u as i32, w as i32) > 0 { rue } else if crate::aetheria::jardin(u as i32, w as i32) { herbe } else { marbre }; continue; }
        if let Some((kk, t)) = (0..4).find_map(|kk| crate::aetheria::land_top(kk, u, w).map(|t| (kk, t))) { top[k] = t; mat[k] = match kk { 0 => noir, 1 => if t > 40.0 { basalte } else { roche }, _ => herbe }; } } }
    let x_of = |i: i32| bx0 + i as f64 * S as f64 - cx0; let z_of = |j: i32| bz0 + j as f64 * S as f64 - cz0;
    for j in 0..n { for i in 0..n { let k = (i + 1) as usize + (j + 1) as usize * m; let t = top[k]; if t.is_nan() { continue; } let mt = mat[k]; let l = BLOCKS[mt as usize].dir_faces[1] as f64;
        let y1 = t + 1.0; let bx = [x_of(i), 10.0, z_of(j), x_of(i + 1), y1, z_of(j + 1)];
        // (le dessus, d'un seul tenant sur toute la rangée de même hauteur et même matière : posé par la première case)
        if i == 0 || { let kp = i as usize + (j + 1) as usize * m; top[kp] != t || mat[kp] != mt } { let mut e = i + 1; while e < n { let ke = (e + 1) as usize + (j + 1) as usize * m; if top[ke] != t || mat[ke] != mt { break; } e += 1; } far_face(o, 0, [bx[0], bx[1], bx[2], x_of(e), bx[4], bx[5]], l, TEX, block_tint(mt), 215.0); }
        for (f, di, dj) in [(2usize, 0i32, 1i32), (3, 0, -1), (4, 1, 0), (5, -1, 0)] { let nb = top[(i + 1 + di) as usize + (j + 1 + dj) as usize * m]; let lo = if nb.is_nan() { 10.0 } else { nb + 1.0 }; if lo >= y1 { continue; }
            let side = if mt == herbe || mt == rue { marbre } else { mt }; far_face(o, f, [bx[0], lo, bx[2], bx[3], y1, bx[5]], BLOCKS[side as usize].dir_faces[0] as f64, TEX, block_tint(side), 200.0); } } }
    // les bâtiments : un volume par bâtiment du plan, le toit dans la teinte de son quartier
    let boite = |o: &mut VBuf, r: [f64; 4], y0: f64, y1: f64, mur: Id, toit: Id| { let bx = [r[0] + c[0] as f64 - cx0, y0, r[1] + c[1] as f64 - cz0, r[2] + c[0] as f64 - cx0, y1, r[3] + c[1] as f64 - cz0];
        far_face(o, 0, bx, BLOCKS[toit as usize].dir_faces[1] as f64, TEX, block_tint(toit), 220.0); for f in 2..6 { far_face(o, f, bx, BLOCKS[mur as usize].dir_faces[0] as f64, TEX, block_tint(mur), 205.0); } };
    let (bleu, rouge, enduit, marbre_mur) = (id("roof_tiles_blue"), id("roof_tiles"), id("plaster"), id("marble"));
    for b in crate::aetheria::cadastre() { let noble = matches!(b.quartier, 1 | 2 | 3 | 7 | 9); let (mur, toit) = if noble { (marbre_mur, bleu) } else { (enduit, rouge) };
        boite(o, [b.r[0] as f64, b.r[1] as f64, b.r[2] as f64 + 1.0, b.r[3] as f64 + 1.0], b.y as f64 + 1.0, b.y as f64 + 1.0 + (b.h as f64 * 0.8).max(4.0), mur, toit); }
    if let Some((r, y, h)) = crate::aetheria::placed_near("palais de l'Éternité", crate::aetheria::PALACE) { boite(o, [r[0] as f64, r[1] as f64, r[2] as f64 + 1.0, r[3] as f64 + 1.0], y as f64 + 1.0, (y + h) as f64 * 0.9 + 4.0, marbre_mur, id("gold_patina")); }
    // les ponts : le tablier (dix-sept blocs) et ses balustrades, sur toute leur longueur
    // (par tronçons de huit blocs : le tablier descend de la ville vers le territoire, voir `bridge_y`)
    for k in 0..4 { let (s0, s1) = (crate::aetheria::bridge_begin(k), crate::aetheria::bridge_end(k)); let mut s = s0; while s <= s1 { let t = (s + 7).min(s1);
        let a = crate::aetheria::bridge_pt(k, s, -8); let b = crate::aetheria::bridge_pt(k, t, 8);
        let r = [a[0].min(b[0]) as f64, a[1].min(b[1]) as f64, a[0].max(b[0]) as f64 + 1.0, a[1].max(b[1]) as f64 + 1.0]; let y = crate::aetheria::bridge_y(k, (s + t) / 2) as f64; boite(o, r, y - 3.0, y + 1.0, marbre, marbre); s = t + 1; } }
}

/// Le relief lointain, centré sur un chunk : ce qui se voit au-delà des chunks chargés, et à la place de ceux qui ne le
/// sont pas encore (le moteur l'efface chunk par chunk, là où le vrai terrain est arrivé : il n'y a plus de trou).
/// - Jusqu'à `near` blocs du centre, des colonnes de 4 × 4 blocs à la hauteur du terrain, avec les vraies textures du
///   dessus (herbe, sable, roche, neige) et de la tranche (herbe, terre, puis roche) : le monde lui-même, en plus grossier.
/// - Au-delà, un relief lisse en mailles de 16, 64 puis 256 blocs, jusqu'à près de 8 km, aux couleurs moyennes de ces
///   mêmes blocs ; les forêts y font un moutonnement de feuillage.
/// Chaque anneau pend une jupe à son bord intérieur, pour qu'aucun jour ne s'ouvre entre deux finesses.
pub fn far_mesh(gen: &WorldGen, ccx: i32, ccz: i32, near: i32) -> (Vec<u8>, usize) {
    let mut o = VBuf::new(400_000); o.scale = FAR_SCALE;
    let (cx0, cz0) = (ccx as f64 * CX as f64, ccz as f64 * CX as f64);
    if crate::aetheria::dim_at(cx0, cz0).is_some() { return aeth_tips(cx0, cz0); } // dans une autre dimension, pas de relief lointain : l'abîme, et la pointe sous les îles
    // 1. Les colonnes.
    const S: i32 = 4; let n = 2 * near / S; let m = (n + 2) as usize; // une case de bord tout autour, pour les voisines
    let mut top = vec![0f64; m * m]; let mut blk = vec![(0 as Id, 0 as Id); m * m]; let mut wet = vec![None; m * m]; let mut shade = vec![255u8; m * m];
    for j in 0..m { for i in 0..m {
        let (wx, wz) = (cx0 - near as f64 + (i as f64 - 1.0) * S as f64 + 2.0, cz0 - near as f64 + (j as f64 - 1.0) * S as f64 + 2.0); let c = gen.column(wx, wz); let k = i + j * m;
        if c.water != 0.0 && c.water > c.h { top[k] = c.water.floor() + 0.88; wet[k] = Some(far_water(&c)); blk[k] = (B::SAND, B::SAND); }
        else { top[k] = c.h.ceil(); blk[k] = gen.far_surface(&c, wx, wz); if c.forest > 0.5 { shade[k] = 150; } } // sous les couronnes, le sol est à l'ombre
    } }
    let sf = S as f64; let x_of = |i: i32| -(near as f64) + i as f64 * sf;
    for j in 0..n { let mut i = 0; while i < n {
        let k = (i + 1) as usize + (j + 1) as usize * m; let (h, b) = (top[k], blk[k]);
        // Le dessus : les cases voisines de même hauteur et de même bloc n'en font qu'une.
        let mut w = 1; while i + w < n { let k2 = (i + w + 1) as usize + (j + 1) as usize * m; if top[k2] != h || blk[k2] != b || shade[k2] != shade[k] || wet[k2].is_some() != wet[k].is_some() || wet[k].is_some() { break; } w += 1; }
        let bx = [x_of(i), 0.0, x_of(j), x_of(i + w), h, x_of(j + 1)];
        if let Some(col) = wet[k] { for v in [[0usize, 3], [1, 3], [1, 0], [0, 0]] { let (x, z) = (if v[0] == 0 { bx[0] } else { bx[3] }, if v[1] == 0 { bx[2] } else { bx[5] }); o.rot = 1; o.v(x, h, z, 0.0, 0.0, 1.0, 0.0, 0.0, 255.0, 255.0, 0.0, FAR, col[0].sqrt(), col[1].sqrt(), col[2].sqrt()); } o.rot = 0; }
        else { let kd = if is_leaf(b.0) { LEAF } else { TEX }; far_face(&mut o, 0, bx, BLOCKS[b.0 as usize].dir_faces[1] as f64, kd, block_tint(b.0), shade[k] as f64); }
        i += w;
    } }
    // Les tranches : vers chaque voisine plus basse ; aux bords des chunks et de l'anneau, une jupe un peu plus profonde,
    // qui bouche le jour entre ces colonnes et le vrai terrain, arrivé à côté. Deux pans au plus (le bord du dessus, puis
    // la terre ou la roche), et les pans pareils côte à côte n'en font qu'un.
    let side = |i: i32, j: i32, f: usize| -> Option<(i64, i64, Id, Id, bool)> {
        let (di, dj) = match f { 2 => (0, 1), 3 => (0, -1), 4 => (1, 0), _ => (-1, 0) };
        let k = (i + 1) as usize + (j + 1) as usize * m; let kn = (i + 1 + di) as usize + (j + 1 + dj) as usize * m; let (h, nh) = (top[k], top[kn]);
        let edge = match f { 2 => x_of(j + 1), 3 => x_of(j), 4 => x_of(i + 1), _ => x_of(i) };
        let border = (edge as i64).rem_euclid(CX as i64) == 0; let outer = (i + di) < 0 || (i + di) >= n || (j + dj) < 0 || (j + dj) >= n;
        let lo = if outer { h.min(nh) - 12.0 } else if border { h.min(nh) - 4.0 } else { nh };
        if lo >= h { return None; }
        let wetk = wet[k].is_some(); let lo = if wetk { lo.max(h - 3.0) } else { lo };
        let (tb, ub) = blk[k]; let low = if h - lo > 5.0 { gen_stone(ub) } else { ub };
        Some(((h * 8.0) as i64, (lo * 8.0) as i64, tb, low, wetk))
    };
    let put_side = |o: &mut VBuf, f: usize, a: f64, b: f64, fix: f64, key: (i64, i64, Id, Id, bool)| {
        let (h, lo) = (key.0 as f64 / 8.0, key.1 as f64 / 8.0);
        let plane = |y0: f64, y1: f64| match f { 2 => [a, y0, fix - 1.0, b, y1, fix], 3 => [a, y0, fix, b, y1, fix + 1.0], 4 => [fix - 1.0, y0, a, fix, y1, b], _ => [fix, y0, a, fix + 1.0, y1, b] };
        let segs: [(f64, f64, Id); 2] = if key.4 { [(lo, h, B::SAND), (0.0, 0.0, 0)] } else { [((h - 1.0).max(lo), h, key.2), (lo, h - 1.0, key.3)] };
        for (y0, y1, id) in segs { if y1 <= y0 { continue; } far_face(o, f, plane(y0, y1), BLOCKS[id as usize].dir_faces[0] as f64, if is_leaf(id) { LEAF } else { TEX }, block_tint(id), 215.0); }
    };
    for f in 2..6usize {
        let along_x = f < 4; // les faces ±z se rangent le long de x, les faces ±x le long de z
        for line in 0..n { let mut p = 0; while p < n {
            let (i, j) = if along_x { (p, line) } else { (line, p) };
            let Some(key) = side(i, j, f) else { p += 1; continue };
            let mut w = 1; while p + w < n { let (i2, j2) = if along_x { (p + w, line) } else { (line, p + w) }; if side(i2, j2, f) != Some(key) { break; } w += 1; }
            let fix = match f { 2 => x_of(line + 1), 3 => x_of(line), 4 => x_of(line + 1), _ => x_of(line) };
            put_side(&mut o, f, x_of(p), x_of(p + w), fix, key); p += w;
        } }
    }
    // 2. Les anneaux lisses.
    let mut hole = near as f64;
    for (ri, &(step, ext)) in FAR_RINGS.iter().enumerate() {
        let cells = (2.0 * ext / step) as usize; let n1 = cells + 1; let sink = [0.3, 1.0, 2.5][ri];
        let mut hs = vec![0f32; n1 * n1]; let mut cols = vec![[0f32; 3]; n1 * n1]; let mut water = vec![false; n1 * n1];
        for j in 0..n1 { for i in 0..n1 {
            let (rx, rz) = (-ext + i as f64 * step, -ext + j as f64 * step); let (wx, wz) = (cx0 + rx, cz0 + rz); let c = gen.column(wx, wz); let k = i + j * n1;
            let canopy = if c.water != 0.0 || c.h > 86.0 || c.mix.strong(crate::biome::Biome::Desert) > 0.5 { 0.0 } else if c.forest > 0.35 { 13.0 * (1f64).min((c.forest - 0.35) * 3.0) } else { 0.0 };
            let t = (gen.n_deco.n2(wx / 40.0, wz / 40.0) + 1.0) * 0.5; let v = 0.9 + 0.2 * t;
            let col = if c.water != 0.0 && c.water > c.h { water[k] = true; far_water(&c) }
                // Une forêt vue de loin est plus sombre que ses feuilles : leurs ombres mêlées, le sous-bois entre les couronnes.
                else if canopy > 3.0 { let l = far_albedo(far_leaf(&c), 1); [l[0] * 0.62, l[1] * 0.8, l[2] * 0.5] }
                else { let (b, _) = gen.far_surface(&c, wx, wz); far_albedo(b, 1) };
            // Un peu plus de couleur qu'une simple moyenne : la brume du lointain la reprendra.
            let lum = 0.3 * col[0] + 0.6 * col[1] + 0.1 * col[2]; let col = if water[k] { col } else { col.map(|v| (lum + (v - lum) * 1.25).max(0.0)) };
            hs[k] = ((if water[k] { c.water.floor() + 0.88 } else { c.h.ceil() }) + canopy - sink) as f32;
            cols[k] = [0, 1, 2].map(|q| (col[q] * if water[k] { 1.0 } else { v }).sqrt() as f32);
        } }
        let at = |ii: isize, jj: isize| hs[ii.clamp(0, cells as isize) as usize + jj.clamp(0, cells as isize) as usize * n1] as f64;
        let in_hole = |i: isize, j: isize| { if i < 0 || j < 0 || i >= cells as isize || j >= cells as isize { return false; } let (x, z) = (-ext + (i as f64 + 0.5) * step, -ext + (j as f64 + 0.5) * step); x.abs().max(z.abs()) < hole };
        for j in 0..cells { for i in 0..cells {
            if in_hole(i as isize, j as isize) { continue; }
            let (x0, z0) = (-ext + i as f64 * step, -ext + j as f64 * step); let (x1, z1) = (x0 + step, z0 + step);
            let corners = [(i, j + 1, x0, z1), (i + 1, j + 1, x1, z1), (i + 1, j, x1, z0), (i, j, x0, z0)];
            for (ci, cj, x, z) in corners {
                let (p, q) = (ci as isize, cj as isize); let (mut nx, mut nz, mut ny) = (at(p - 1, q) - at(p + 1, q), at(p, q - 1) - at(p, q + 1), 2.0 * step);
                let l = hypot3(nx, ny, nz); nx /= l; ny /= l; nz /= l; let k = ci + cj * n1; let c = cols[k]; o.rot = water[k] as u8;
                o.v(x, hs[k] as f64, z, 0.0, nx, ny, nz, 0.0, 255.0, 255.0, 0.0, FAR, c[0] as f64, c[1] as f64, c[2] as f64);
            }
            // La jupe : un pan qui descend du bord, face au trou, là où l'anneau plus fin prend le relais.
            for (di, dj) in [(0isize, 1isize), (0, -1), (1, 0), (-1, 0)] {
                if !in_hole(i as isize + di, j as isize + dj) { continue; }
                let (a, b) = match (di, dj) { (0, 1) => ((i, j + 1), (i + 1, j + 1)), (0, _) => ((i + 1, j), (i, j)), (1, _) => ((i + 1, j + 1), (i + 1, j)), _ => ((i, j), (i, j + 1)) };
                let pos = |c: (usize, usize)| (-ext + c.0 as f64 * step, -ext + c.1 as f64 * step); let (pa, pb) = (pos(a), pos(b)); let (ha, hb) = (hs[a.0 + a.1 * n1] as f64, hs[b.0 + b.1 * n1] as f64);
                let nn = [di as f64, 0.0, dj as f64]; let (ka, kb) = (cols[a.0 + a.1 * n1], cols[b.0 + b.1 * n1]);
                for (x, y, z, c) in [(pa.0, ha - 24.0, pa.1, ka), (pb.0, hb - 24.0, pb.1, kb), (pb.0, hb, pb.1, kb), (pa.0, ha, pa.1, ka)] { o.rot = 0; o.v(x, y, z, 0.0, nn[0], 0.0, nn[2], 0.0, 200.0, 255.0, 0.0, FAR, c[0] as f64 * 0.8, c[1] as f64 * 0.8, c[2] as f64 * 0.8); }
            }
        } }
        hole = ext;
    }
    o.rot = 0; let n = o.n; (o.data, n)
}
/// Sous la terre d'une tranche : la roche (le grès sous le sable).
fn gen_stone(under: Id) -> Id { if under == B::SAND { B::SANDSTONE } else if under == B::DIRT { B::STONE } else { under } }
/// Une tuile d'arbres lointains (`TREE_TILE` blocs de côté, coin en `tx`, `tz` tuiles) : chaque arbre en quelques boîtes
/// texturées (le tronc, la couronne par étages), là où il poussera. Le moteur l'efface chunk par chunk comme le relief.
pub fn far_trees_mesh(gen: &WorldGen, tx: i32, tz: i32) -> (Vec<u8>, usize) {
    let (x0, z0) = (tx * TREE_TILE, tz * TREE_TILE); let mut o = VBuf::new(20_000); o.scale = TREE_SCALE;
    if crate::aetheria::dim_at(x0 as f64, z0 as f64).is_some() { return (Vec::new(), 0); }
    for (b, id) in gen.far_trees(x0, z0, x0 + TREE_TILE, z0 + TREE_TILE) {
        let bb = [(b[0] - x0) as f64, b[1] as f64, (b[2] - z0) as f64, (b[3] - x0) as f64, b[4] as f64, (b[5] - z0) as f64];
        let leaf = is_leaf(id); let kd = if leaf { LEAF } else { TEX }; let t = block_tint(id); let bl = &BLOCKS[id as usize];
        for f in 0..6 { if f == 1 && !leaf { continue; } let (di, ao) = match f { 0 => (1, 230.0), 1 => (2, 130.0), 2 | 3 => (3, 180.0), _ => (0, 172.0) }; /* un arbre résumé en boîtes n'a pas les ombres de ses feuilles : on les lui prête */ far_face(&mut o, f, bb, bl.dir_faces[di] as f64, kd, t, ao); }
    }
    let n = o.n; (o.data, n)
}

/// Boîte texturée dans le repère du bloc (x, y, z) : six faces, la texture suit la position (comme un bloc plein).
/// Boîte orientée : centre `c`, trois demi-axes `a` (le repère doit être direct). `layer` < 0 : couleur unie `col` ;
/// sinon la texture de cette couche, teintée par `col`. Pour les toits en pente, les jambes de force, les ailes du moulin.
#[allow(clippy::too_many_arguments)]
/// Moyenne du carré de l'albédo de chaque couche de texture (le moteur éclaire albédo² × teinte).
pub fn mat_avg2() -> &'static Vec<[f64; 3]> {
    static A: std::sync::OnceLock<Vec<[f64; 3]>> = std::sync::OnceLock::new();
    A.get_or_init(|| { let t = crate::textures::build_textures(16); let n = 16 * 16; (0..t.layers as usize).map(|l| { let mut s = [0.0f64; 3]; for i in 0..n { for k in 0..3 { let v = t.albedo[(l * n + i) * 4 + k] as f64 / 255.0; s[k] += v * v; } } s.map(|v| (v / n as f64).max(1e-3)) }).collect() })
}
/// Une pièce ronde : cylindre ou tronc de cône à `n` pans lissés entre deux centres, bouts fermés. `hole` (0 à 1) : la part
/// du rayon évidée (un anneau : jante de roue, cercle de lustre). `layer` < 0 : la matière se devine à la couleur (auto_tex),
/// sinon couleur unie. Remplace les ronds faits de boîtes croisées, qui dessinaient des étoiles.
#[allow(clippy::too_many_arguments)]
pub fn cyl(o: &mut VBuf, p0: [f64; 3], p1: [f64; 3], r0: f64, r1: f64, hole: f64, col: [f64; 3], layer: f64, s: f64, l: f64, n: usize) {
    let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]]; let len = hypot3(d[0], d[1], d[2]).max(1e-9); let d = [d[0] / len, d[1] / len, d[2] / len];
    let u = if d[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { let m = (d[0] * d[0] + d[2] * d[2]).sqrt(); [d[2] / m, 0.0, -d[0] / m] };
    let v = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]];
    let (kd, ly, col) = if layer >= 0.0 { (TEX, layer, col) } else { match auto_tex(col, r0.max(r1) * 2.0) { Some((ly, t)) => (TEX, ly, t), None => (FLAT, 0.0, col) } };
    let n = n.max(6) & !1; let ang = |i: usize| (i % n) as f64 * std::f64::consts::TAU / n as f64;
    let rad = |a: f64| { let (c, sn) = (cos(a), sin(a)); [u[0] * c + v[0] * sn, u[1] * c + v[1] * sn, u[2] * c + v[2] * sn] };
    let pt = |c: [f64; 3], r: f64, a: f64| { let q = rad(a); [c[0] + q[0] * r, c[1] + q[1] * r, c[2] + q[2] * r] };
    let put = |o: &mut VBuf, q: [f64; 3], nn: [f64; 3]| { let ao = if nn[1] > 0.5 { 255.0 } else if nn[1] < -0.5 { 170.0 } else { 220.0 }; let k = if kd == FLAT { 0.86 + 0.14 * nn[1] + 0.05 * nn[0] } else { 1.0 };
        o.v(q[0], q[1], q[2], ly, nn[0], nn[1], nn[2], 0.0, ao, s, l, kd, col[0] * k, col[1] * k, col[2] * k); };
    let slope = (r0 - r1) / len; // un cône : la normale se couche vers le petit bout
    let side = |a: f64, sg: f64| { let q = rad(a); let nn = [q[0] * sg + d[0] * slope, q[1] * sg + d[1] * slope, q[2] * sg + d[2] * slope]; let m = hypot3(nn[0], nn[1], nn[2]).max(1e-9); [nn[0] / m, nn[1] / m, nn[2] / m] };
    let neg = [-d[0], -d[1], -d[2]];
    for i in 0..n { let (a0, a1) = (ang(i), ang(i + 1));
        // le flanc, puis (pour un anneau) la paroi intérieure
        put(o, pt(p0, r0, a0), side(a0, 1.0)); put(o, pt(p0, r0, a1), side(a1, 1.0)); put(o, pt(p1, r1, a1), side(a1, 1.0)); put(o, pt(p1, r1, a0), side(a0, 1.0));
        if hole > 0.0 {
            put(o, pt(p0, r0 * hole, a1), side(a1, -1.0)); put(o, pt(p0, r0 * hole, a0), side(a0, -1.0)); put(o, pt(p1, r1 * hole, a0), side(a0, -1.0)); put(o, pt(p1, r1 * hole, a1), side(a1, -1.0));
            if r1 > 1e-6 { put(o, pt(p1, r1 * hole, a0), d); put(o, pt(p1, r1, a0), d); put(o, pt(p1, r1, a1), d); put(o, pt(p1, r1 * hole, a1), d); }
            if r0 > 1e-6 { put(o, pt(p0, r0 * hole, a1), neg); put(o, pt(p0, r0, a1), neg); put(o, pt(p0, r0, a0), neg); put(o, pt(p0, r0 * hole, a0), neg); }
        } else if i % 2 == 0 { let a2 = ang(i + 2); // les bouts : un éventail de quadrilatères autour du centre
            if r1 > 1e-6 { put(o, p1, d); put(o, pt(p1, r1, a0), d); put(o, pt(p1, r1, a1), d); put(o, pt(p1, r1, a2), d); }
            if r0 > 1e-6 { put(o, p0, neg); put(o, pt(p0, r0, a2), neg); put(o, pt(p0, r0, a1), neg); put(o, pt(p0, r0, a0), neg); }
        }
    }
}
/// Une pièce de décor de couleur unie reçoit la vraie matière qui lui ressemble — bois sombre des poutres, bois clair des
/// meubles, fer, pierre, enduit, étoffe — teintée pour garder sa couleur : grain, veines, joints et relief de la texture,
/// au lieu d'un aplat. Les très petites pièces (yeux, clous, flammes) et les couleurs lumineuses restent unies.
pub fn auto_tex(col: [f64; 3], size: f64) -> Option<(f64, [f64; 3])> {
    let (hi, lo) = (col[0].max(col[1]).max(col[2]), col[0].min(col[1]).min(col[2])); if hi > 1.02 || size < 0.09 || hi < 0.03 { return None; }
    let lum = 0.3 * col[0] + 0.6 * col[1] + 0.1 * col[2]; let sat = (hi - lo) / hi;
    let m = if col[0] >= col[1] && col[1] >= col[2] * 0.95 && sat > 0.22 && sat < 0.8 { if lum < 0.3 { "dark_timber" } else { "wood_inner" } }
        else if col[1] > col[0] && col[1] >= col[2] && sat > 0.2 { "leaf_oak" } // buissons, feuillages : de vraies feuilles
        else if sat < 0.13 { if lum < 0.33 { "iron_plate" } else if lum > 0.72 { "plaster" } else { "polished_stone" } }
        else { "wool" };
    let li = crate::blocks::MATERIALS.iter().position(|x| *x == m)? * crate::blocks::VARIANTS as usize; let a = mat_avg2()[li];
    Some((li as f64, [0, 1, 2].map(|k| (col[k] * col[k] * 1.22 / a[k]).clamp(0.0, 1.99))))
}
pub fn obox(o: &mut VBuf, c: [f64; 3], a: [[f64; 3]; 3], col: [f64; 3], layer: f64, s: f64, l: f64) {
    let p = |i: f64, j: f64, k: f64| [c[0] + a[0][0] * i + a[1][0] * j + a[2][0] * k, c[1] + a[0][1] * i + a[1][1] * j + a[2][1] * k, c[2] + a[0][2] * i + a[1][2] * j + a[2][2] * k];
    let nrm = |v: [f64; 3], sg: f64| { let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9); [v[0] / m * sg, v[1] / m * sg, v[2] / m * sg] };
    let (kd, ly) = if layer < 0.0 { (FLAT, 0.0) } else { (kind::TEX, layer) };
    let faces: [([[f64; 3]; 4], [f64; 3], f64); 6] = [
        ([p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)], nrm(a[1], 1.0), 255.0), ([p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)], nrm(a[1], -1.0), 170.0),
        ([p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)], nrm(a[2], 1.0), 225.0), ([p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)], nrm(a[2], -1.0), 225.0),
        ([p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)], nrm(a[0], 1.0), 215.0), ([p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)], nrm(a[0], -1.0), 215.0),
    ];
    for (q, n, ao) in faces { let k = if layer < 0.0 { 0.86 + 0.14 * n[1] + 0.05 * n[0] } else { 1.0 }; for v in q { o.v(v[0], v[1], v[2], ly, n[0], n[1], n[2], 0.0, ao, s, l, kd, col[0] * k, col[1] * k, col[2] * k); } }
}
/// Le rondin (de préférence écorcé net, sans mousse) d'une essence couché selon l'axe `ax` (0 : x, 1 : debout, 2 : z).
fn post_log(sp: &str, ax: usize) -> Id {
    let a = ["_x", "", "_z"][ax.min(2)]; by_name(&format!("{sp}_log{a}_c")).or_else(|| by_name(&format!("{sp}_log{a}"))).unwrap_or(B::OAK_LOG)
}
/// Une boîte habillée comme un rondin : chaque face prend la texture et le sens du fil du rondin dans sa direction.
fn log_box(o: &mut VBuf, x: f64, y: f64, z: f64, bb: [f64; 6], lb: crate::blocks::Block, s: f64, l: f64) {
    let (a, b, f, e, c, d) = (x + bb[0], x + bb[3], y + bb[1], y + bb[4], z + bb[2], z + bb[5]);
    let faces: [([[f64; 3]; 4], [f64; 3], f64, usize); 6] = [
        ([[a, e, d], [b, e, d], [b, e, c], [a, e, c]], [0.0, 1.0, 0.0], 255.0, 1), ([[a, f, c], [b, f, c], [b, f, d], [a, f, d]], [0.0, -1.0, 0.0], 170.0, 2),
        ([[a, f, d], [b, f, d], [b, e, d], [a, e, d]], [0.0, 0.0, 1.0], 225.0, 3), ([[b, f, c], [a, f, c], [a, e, c], [b, e, c]], [0.0, 0.0, -1.0], 225.0, 3),
        ([[b, f, d], [b, f, c], [b, e, c], [b, e, d]], [1.0, 0.0, 0.0], 215.0, 0), ([[a, f, c], [a, f, d], [a, e, d], [a, e, c]], [-1.0, 0.0, 0.0], 215.0, 0),
    ];
    for (p, n, ao, di) in faces { o.rot = lb.grain[di]; for v in p { o.v(v[0], v[1], v[2], lb.dir_faces[di] as f64, n[0], n[1], n[2], 0.0, ao, s, l, kind::TEX, 1.0, 1.0, 1.0); } }
    o.rot = 0;
}
/// Une boîte orientée texturée face par face (couche, sens du fil) : faces ±a1, ±a2, puis les deux bouts ±a0.
fn wood_obox(o: &mut VBuf, c: [f64; 3], a: [[f64; 3]; 3], tex: [(f64, u8); 6], s: f64, l: f64) {
    let p = |i: f64, j: f64, k: f64| [c[0] + a[0][0] * i + a[1][0] * j + a[2][0] * k, c[1] + a[0][1] * i + a[1][1] * j + a[2][1] * k, c[2] + a[0][2] * i + a[1][2] * j + a[2][2] * k];
    let nrm = |v: [f64; 3], sg: f64| { let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9); [v[0] / m * sg, v[1] / m * sg, v[2] / m * sg] };
    let faces: [[[f64; 3]; 4]; 6] = [
        [p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)], [p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)],
        [p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)], [p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)],
        [p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)], [p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)],
    ];
    let ns = [nrm(a[1], 1.0), nrm(a[1], -1.0), nrm(a[2], 1.0), nrm(a[2], -1.0), nrm(a[0], 1.0), nrm(a[0], -1.0)];
    for k in 0..6 { let n = ns[k]; let ao = if n[1] > 0.5 { 255.0 } else if n[1] < -0.5 { 170.0 } else { 220.0 }; o.rot = tex[k].1;
        for v in faces[k] { o.v(v[0], v[1], v[2], tex[k].0, n[0], n[1], n[2], 0.0, ao, s, l, kind::TEX, 1.0, 1.0, 1.0); } }
    o.rot = 0;
}
/// Une forme de construction contre le bord de sa case : ses faces s'en écartent d'un rien, sans quoi elles se battraient
/// avec celles du bloc voisin (qui reste dessiné, la forme n'étant pas opaque) et la texture scintillerait.
fn inset(bb: [f64; 6]) -> [f64; 6] { let e = 0.0025; let f = |v: f64, lo: bool| if lo && v <= 0.0 { v + e } else if !lo && v >= 1.0 { v - e } else { v }; [f(bb[0], true), f(bb[1], true), f(bb[2], true), f(bb[3], false), f(bb[4], false), f(bb[5], false)] }
/// Un bloc de cristal plein (pas une pointe).
fn is_crystal_block(b: Id) -> bool { matches!(BLOCKS[b as usize].name, "crystal_violet" | "crystal_blue" | "crystal_pink" | "crystal_white") }
/// Un prisme de cristal hexagonal : six pans depuis `base`, le long de `dir`, puis une pointe à six facettes.
#[allow(clippy::too_many_arguments)]
fn crystal_prism(o: &mut VBuf, base: [f64; 3], dir: [f64; 3], len: f64, rad: f64, layer: f64, s: f64, l: f64) {
    let dl = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(1e-9); let d = [dir[0] / dl, dir[1] / dl, dir[2] / dl];
    let a = if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }; let cr = |p: [f64; 3], q: [f64; 3]| [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
    let nz = |v: [f64; 3]| { let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9); [v[0] / n, v[1] / n, v[2] / n] };
    let u = nz(cr(d, a)); let v = cr(d, u); let at = |k: f64, r: f64, ang: f64| { let (c, sn) = (ang.cos(), ang.sin()); [base[0] + d[0] * k + (u[0] * c + v[0] * sn) * r, base[1] + d[1] * k + (u[1] * c + v[1] * sn) * r, base[2] + d[2] * k + (u[2] * c + v[2] * sn) * r] };
    let tau = std::f64::consts::TAU; let sh = len * 0.7; let apex = [base[0] + d[0] * len, base[1] + d[1] * len, base[2] + d[2] * len];
    for i in 0..6 { let (a0, a1, am) = (i as f64 * tau / 6.0, (i + 1) as f64 * tau / 6.0, (i as f64 + 0.5) * tau / 6.0); let side = [u[0] * am.cos() + v[0] * am.sin(), u[1] * am.cos() + v[1] * am.sin(), u[2] * am.cos() + v[2] * am.sin()];
        let ao = 200.0 + 55.0 * (0.5 + 0.5 * side[1].max(-1.0)); // les pans tournés vers le bas un peu plus sombres
        for p in [at(0.0, rad * 1.05, a0), at(0.0, rad * 1.05, a1), at(sh, rad, a1), at(sh, rad, a0)] { o.v(p[0], p[1], p[2], layer, side[0], side[1], side[2], 0.0, ao, s, l, kind::TEX, 1.0, 1.0, 1.0); }
        let tn = nz([side[0] * 0.6 + d[0] * 0.8, side[1] * 0.6 + d[1] * 0.8, side[2] * 0.6 + d[2] * 0.8]);
        for p in [at(sh, rad, a0), at(sh, rad, a1), apex, apex] { o.v(p[0], p[1], p[2], layer, tn[0], tn[1], tn[2], 0.0, 255.0, s, l, kind::TEX, 1.1, 1.1, 1.1); } }
}
/// Les prismes qui sortent d'un bloc de cristal à l'air libre (`y` : la face, dessus ou dessous) : pas sur tous les blocs, un à
/// trois, de tailles et d'inclinaisons tirées au sort.
#[allow(clippy::too_many_arguments)]
fn crystal_sprouts(o: &mut VBuf, layer: f64, x: f64, y: f64, z: f64, up: bool, h: u32, s: f64, l: f64) {
    let r = |k: u32| ((h.wrapping_mul(2654435761).wrapping_add(k.wrapping_mul(40503)) >> 8) & 0xffff) as f64 / 65535.0;
    if r(0) > 0.62 { return; } let n = 1 + (r(1) * 2.99) as u32; let d = if up { 1.0 } else { -1.0 };
    for i in 0..n { let (px, pz) = (0.2 + 0.6 * r(10 + i), 0.2 + 0.6 * r(20 + i)); let tilt = [(px - 0.5) * 0.9 + 0.3 * (r(30 + i) - 0.5), d, (pz - 0.5) * 0.9 + 0.3 * (r(40 + i) - 0.5)];
        crystal_prism(o, [x + px, y - d * 0.05, z + pz], tilt, 0.18 + 0.32 * r(50 + i) * if i == 0 { 1.0 } else { 0.7 }, 0.05 + 0.05 * r(60 + i), layer, s, l); }
}
/// Une moitié de porte (le bas ou le haut), dessinée dans le repère du battant : `a` le long du battant (0 aux gonds,
/// 1 du côté de la poignée), `v` la hauteur dans la case, `t` l'épaisseur (0 à PANEL). Fermé, le battant court selon x
/// contre le bord z = 0 ; ouvert, il a pivoté d'un quart de tour autour de l'axe de ses gonds (x = z = PANEL / 2) et
/// court selon z (le même pivot que l'animation, `battants`) ; puis le tout tourne avec le sens de la porte.
/// Planches verticales dans un cadre de chêne sombre (montants et traverses en saillie sur les deux faces), deux
/// pentures de fer cloutées, en haut un judas grillagé, en bas la poignée, sa platine et le trou de serrure.
pub fn door_leaf(o: &mut VBuf, x: f64, y: f64, z: f64, i: crate::shapes::Info, s: f64, l: f64) {
    let p = crate::shapes::PANEL; let (wood, frame) = (mat_layer("planks") as f64, mat_layer("dark_timber") as f64);
    let place = |a0: f64, a1: f64, v0: f64, v1: f64, t0: f64, t1: f64| -> [f64; 6] {
        let bb = if i.open { [p - t1, v0, a0, p - t0, v1, a1] } else { [a0, v0, t0, a1, v1, t1] }; crate::shapes::turn(bb, i.facing) };
    let wood_box = |o: &mut VBuf, a0: f64, a1: f64, v0: f64, v1: f64| { o.rot = 1; tbox_rgb(o, x, y, z, inset(place(a0, a1, v0, v1, 0.0, p)), wood, s, l, [0.78, 0.66, 0.56]); o.rot = 0; };
    let frame_box = |o: &mut VBuf, a0: f64, a1: f64, v0: f64, v1: f64, rot: u8| { let e = 0.016; o.rot = rot; tbox_rgb(o, x, y, z, place(a0, a1, v0, v1, -e, p + e), frame, s, l, [0.9, 0.82, 0.74]); o.rot = 0; };
    let iron = |o: &mut VBuf, a0: f64, a1: f64, v0: f64, v1: f64, e: f64, c: [f64; 3]| { let b = place(a0, a1, v0, v1, -e, p + e); bx3(o, x + b[0], y + b[1], z + b[2], x + b[3], y + b[4], z + b[5], c[0], c[1], c[2], 0.0, s, l); };
    const FER: [f64; 3] = [0.2, 0.2, 0.22]; const CLOU: [f64; 3] = [0.3, 0.29, 0.28];
    // le cadre : deux montants sur toute la hauteur, une traverse en bas, une au milieu (à cheval sur les deux moitiés), une en haut
    frame_box(o, 0.0, 0.1, 0.0, 1.0, 1); frame_box(o, 0.9, 1.0, 0.0, 1.0, 1);
    if !i.upper { frame_box(o, 0.1, 0.9, 0.0, 0.1, 0); frame_box(o, 0.1, 0.9, 0.93, 1.0, 0); } else { frame_box(o, 0.1, 0.9, 0.0, 0.06, 0); frame_box(o, 0.1, 0.9, 0.9, 1.0, 0); }
    if !i.upper {
        wood_box(o, 0.1, 0.9, 0.1, 0.93);
        // penture basse, deux clous
        iron(o, 0.0, 0.66, 0.2, 0.27, 0.028, FER); iron(o, 0.6, 0.7, 0.18, 0.29, 0.028, FER); for a in [0.22, 0.44] { iron(o, a, a + 0.035, 0.218, 0.252, 0.036, CLOU); }
        // la poignée : platine, trou de serrure, poignée tirée montée sur deux pattes
        iron(o, 0.78, 0.9, 0.66, 0.98, 0.026, FER); iron(o, 0.825, 0.845, 0.71, 0.77, 0.03, [0.03, 0.03, 0.03]);
        iron(o, 0.82, 0.85, 0.82, 0.84, 0.07, FER); iron(o, 0.82, 0.85, 0.94, 0.96, 0.07, FER); iron(o, 0.82, 0.85, 0.82, 0.96, 0.09, [0.26, 0.25, 0.24]);
    } else {
        // le judas : une ouverture dans les planches, trois barreaux de fer
        let (j0, j1, k0, k1) = (0.34, 0.66, 0.4, 0.72);
        wood_box(o, 0.1, 0.9, 0.06, k0); wood_box(o, 0.1, 0.9, k1, 0.9); wood_box(o, 0.1, j0, k0, k1); wood_box(o, j1, 0.9, k0, k1);
        for a in [0.42, 0.5, 0.58] { let b = place(a - 0.012, a + 0.012, k0, k1, p * 0.35, p * 0.65); bx3(o, x + b[0], y + b[1], z + b[2], x + b[3], y + b[4], z + b[5], FER[0], FER[1], FER[2], 0.0, s, l); }
        frame_box(o, j0 - 0.03, j1 + 0.03, k0 - 0.04, k0, 0); frame_box(o, j0 - 0.03, j1 + 0.03, k1, k1 + 0.04, 0);
        // penture haute, deux clous
        iron(o, 0.0, 0.66, 0.8, 0.87, 0.028, FER); iron(o, 0.6, 0.7, 0.78, 0.89, 0.028, FER); for a in [0.22, 0.44] { iron(o, a, a + 0.035, 0.818, 0.852, 0.036, CLOU); }
    }
    // les gonds : deux pentures s'enroulent autour de l'axe
    let gond = |o: &mut VBuf, v0: f64, v1: f64| iron(o, -0.04, 0.03, v0, v1, 0.03, FER); if i.upper { gond(o, 0.76, 0.91); } else { gond(o, 0.16, 0.31); }
}
fn tbox(o: &mut VBuf, x: f64, y: f64, z: f64, bb: [f64; 6], layer: f64, s: f64, l: f64, tone: f64) { tbox_rgb(o, x, y, z, bb, layer, s, l, [tone; 3]) }
fn tbox_rgb(o: &mut VBuf, x: f64, y: f64, z: f64, bb: [f64; 6], layer: f64, s: f64, l: f64, t: [f64; 3]) {
    let (a, b, f, e, c, d) = (x + bb[0], x + bb[3], y + bb[1], y + bb[4], z + bb[2], z + bb[5]);
    let faces: [([[f64; 3]; 4], [f64; 3], f64); 6] = [
        ([[a, e, d], [b, e, d], [b, e, c], [a, e, c]], [0.0, 1.0, 0.0], 255.0), ([[a, f, c], [b, f, c], [b, f, d], [a, f, d]], [0.0, -1.0, 0.0], 170.0),
        ([[a, f, d], [b, f, d], [b, e, d], [a, e, d]], [0.0, 0.0, 1.0], 225.0), ([[b, f, c], [a, f, c], [a, e, c], [b, e, c]], [0.0, 0.0, -1.0], 225.0),
        ([[b, f, d], [b, f, c], [b, e, c], [b, e, d]], [1.0, 0.0, 0.0], 215.0), ([[a, f, c], [a, f, d], [a, e, d], [a, e, c]], [-1.0, 0.0, 0.0], 215.0),
    ];
    for (p, n, ao) in faces { for v in p { o.v(v[0], v[1], v[2], layer, n[0], n[1], n[2], 0.0, ao, s, l, kind::TEX, t[0], t[1], t[2]); } }
}
