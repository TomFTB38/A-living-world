// G-buffer : matériaux du monde. Comme le prototype, couche par couche.
@group(1) @binding(0) var t_alb: texture_2d_array<f32>;
@group(1) @binding(1) var t_nrm: texture_2d_array<f32>;
const STONE0: i32 = 16; const MOSSY0: i32 = 20; const GRAVEL0: i32 = 32; const BARK0: i32 = 40; const BEECH0: i32 = 48; const LEAF0: i32 = 52;

struct VIn { @location(0) pos: vec4i, @location(1) nrm: vec4f, @location(2) lit: vec4f, @location(3) tint: vec4f, @location(4) org: vec4f };
struct VOut { @builtin(position) clip: vec4f, @location(0) w: vec3f, @location(1) n: vec3f, @location(2) lit: vec3f, @location(3) tint: vec3f, @location(4) @interpolate(flat) data: vec3i, @location(5) local: vec3f, @location(6) nl: vec3f, @location(7) @interpolate(flat) flags: vec3f, @location(8) @interpolate(flat) far: f32 };
fn wind(p: vec3f, w: f32) -> vec3f {
  if (w <= 0.0) { return vec3f(0.0); }
  let time = u.cam.w; let g = sin(time * 0.7 + p.x * 0.05 + p.z * 0.07) * 0.5 + 0.5; let t = time * 1.8;
  let d = vec3f(sin(t + p.x * 0.45 + p.z * 0.2 + p.y * 0.3), sin(t * 1.3 + p.x * 0.3) * 0.3, cos(t * 0.9 + p.z * 0.4 + p.y * 0.2));
  return d * w * (0.035 + 0.085 * g);
}
fn geom_v(v: VIn) -> VOut {
  var o: VOut;
  var world = vec3f(v.pos.xyz) * v.org.w + v.org.xyz;
  world += wind(world, v.nrm.w * 2.0);
  // Flammes (torches, feux, bougies) : le haut de la flamme danse et s'étire, le pied reste sur la mèche.
  if (i32(v.lit.w * 255.0 + 0.5) == 4) {
    let t = u.cam.w; let up = clamp(fract(world.y + 0.001) - 0.4, 0.0, 0.6) * 2.0; let s = floor(world.xz * 3.0);
    world += vec3f(sin(t * 9.0 + s.x * 1.7 + s.y * 0.9) * 0.05, (sin(t * 13.0 + s.y * 2.3) * 0.5 + 0.5) * 0.06, cos(t * 11.0 + s.x * 0.7 + s.y * 1.3) * 0.05) * up;
  }
  o.w = world; o.n = v.nrm.xyz; o.lit = v.lit.xyz; o.tint = v.tint.rgb * 2.0; o.local = world; o.nl = o.n; o.flags = vec3f(0.0);
  o.far = select(0.0, 1.0, v.org.w > 0.1); // relief lointain et ses arbres (les chunks sont au 1/128)
  o.data = vec3i(v.pos.w, i32(v.lit.w * 255.0 + 0.5), i32(v.tint.a * 255.0 + 0.5));
  o.clip = u.vp * vec4f(world, 1.0); let w = o.clip.w; o.clip = vec4f(o.clip.xy + u.jit.xy * w, o.clip.z, w);
  return o;
}
@vertex fn vs_geom(v: VIn) -> VOut { return geom_v(v); }
// Vrais reflets (Ultra) : le monde retourné sous le plan d'eau (u.refl = vp × miroir), sans gigue.
@vertex fn vs_reflet(v: VIn) -> VOut { var o = geom_v(v); o.clip = u.refl * vec4f(o.w, 1.0); return o; }
// Personnage et objets : une matrice par morceau. flags : première personne, texture liée à l'objet, héros.
struct AIn { @location(0) pos: vec4i, @location(1) nrm: vec4f, @location(2) lit: vec4f, @location(3) tint: vec4f, @location(5) m0: vec4f, @location(6) m1: vec4f, @location(7) m2: vec4f, @location(8) m3: vec4f, @location(9) flags: vec4f };
@vertex fn vs_actor(v: AIn) -> VOut {
  var o: VOut; let lp = vec3f(v.pos.xyz) / 128.0; let m = mat4x4f(v.m0, v.m1, v.m2, v.m3); let world = (m * vec4f(lp, 1.0)).xyz;
  o.w = world; o.n = (mat3x3f(m[0].xyz, m[1].xyz, m[2].xyz) * v.nrm.xyz); let lamp = floor(v.flags.w * 0.5); let hurt = v.flags.w - lamp * 2.0; o.lit = vec3f(v.lit.x, v.lit.y, max(v.lit.z, lamp / 15.0)) /* lumière des torches et feux proches */; o.tint = mix(v.tint.rgb * 2.0, vec3f(1.5, 0.22, 0.18), hurt * 0.65) /* touchée : la bête rougit un instant */; o.local = lp; o.nl = v.nrm.xyz; o.flags = v.flags.xyz;
  o.data = vec3i(v.pos.w, i32(v.lit.w * 255.0 + 0.5), i32(v.tint.a * 255.0 + 0.5));
  var c = u.vp * vec4f(world, 1.0); let w = c.w;
  if (v.flags.x > 0.5) { c.z = (1.0 - (1.0 - c.z / w) * 0.05) * w; } // en première personne, la main passe devant le monde
  o.clip = vec4f(c.xy + u.jit.xy * w, c.z, w); return o;
}
struct GOut { @location(0) a: vec4f, @location(1) n: vec4f, @location(2) l: vec4f };
// Le relief lointain s'efface sur les chunks chargés : un bit par chunk. Le point est pris un peu en retrait de sa face,
// pour qu'une tranche posée sur la limite de deux chunks appartienne à celui qu'elle borde.
fn loaded_at(p: vec3f) -> bool {
  let c = vec2i(floor(p.xz / 32.0)) - vec2i(u.mask[0].xy); if (u.mask[0].z < 0.5 || c.x < 0 || c.y < 0 || c.x >= 40 || c.y >= 40) { return false; }
  let b = c.x + c.y * 40; let w = b / 20; let f = u.mask[1 + w / 4][w % 4];
  return ((u32(f) >> u32(b % 20)) & 1u) == 1u;
}
fn material(i: VOut, ff: bool) -> GOut {
  // Le relief lointain s'efface là où le vrai terrain est chargé. Dans Aethéria aussi, sauf la pointe sous les îles (sous le
  // fond du monde, que les vrais chunks n'ont pas) : son lointain a aussi le sol, les bâtiments, les ponts, et ses volumes
  // restaient par-dessus les vrais (les mêmes murs, les mêmes sols, au même endroit : deux textures qui se disputaient la
  // surface et scintillaient, des volumes « flottants » là où le vrai bâtiment n'a pas leur forme).
  let hide = i.far > 0.5 && (u.cascade.w < 0.01 || i.w.y > 2.5) && loaded_at(i.w - normalize(i.n) * 0.05); // (écarté à la fin : les dérivées veulent tout le monde)
  var n = normalize(i.n); let kind = i.data.y; let layer0 = i.data.x; let rot = i.data.z;
  if (!ff && kind >= 2) { n = vec3f(n.x, abs(n.y), n.z); }
  let held = i.flags.y > 0.5; let pp = select(i.w, i.local, held); let ln = select(n, normalize(i.nl), held); let ax = abs(ln);
  var uv0: vec2f; var tt: vec3f; var bb: vec3f;
  if (ax.y > 0.5) { uv0 = pp.xz; tt = vec3f(1.0, 0.0, 0.0); bb = vec3f(0.0, 0.0, 1.0); }
  else if (ax.x > 0.5) { uv0 = vec2f(pp.z, -pp.y); tt = vec3f(0.0, 0.0, 1.0); bb = vec3f(0.0, -1.0, 0.0); }
  else { uv0 = vec2f(pp.x, -pp.y); tt = vec3f(1.0, 0.0, 0.0); bb = vec3f(0.0, -1.0, 0.0); }
  var dx = dpdx(uv0); var dy = dpdy(uv0); let fine = length(dpdx(i.w));
  var alb = i.tint; var rough = 0.9; var trans = 0.0; var emis = 0.0; var nn = n;
  if (kind <= 1) {
    let cell = floor(pp - ln * 0.02); let h = hash13(cell + vec3f(0.5)); let h2 = hash13(cell.zxy + vec3f(7.5));
    var f = fract(uv0);
    let grain = rot & 3; if (grain == 1 || (grain == 0 && ax.y > 0.5 && h2 > 0.5)) { f = f.yx; dx = dx.yx; dy = dy.yx; let q = tt; tt = bb; bb = q; }
    let l = layer0 + (i32(h * 4.0) & 3);
    let a = textureSampleGrad(t_alb, s_rep, f, l, dx, dy); let m = textureSampleGrad(t_nrm, s_rep, f, l, dx, dy);
    let snowy = i.tint.b > 1.98 && i.tint.r < 1.02; let tn = select(i.tint, vec3f(1.0), snowy);
    alb = a.rgb * a.rgb * tn;
    // Les matières qui luisent d'elles-mêmes (lave, fissures du magma, cristaux, mousse lumineuse) : l'alpha de l'albédo.
    let em = 1.0 - a.a; if (em > 0.03) { let q = floor(i.w * 0.5); emis = 0.505 + 0.27 * em * (0.9 + 0.1 * sin(u.cam.w * 1.3 + q.x * 0.7 + q.z * 1.1)); }
    alb = mix(vec3f(dot(alb, vec3f(0.3, 0.6, 0.1))), alb, 0.86);
    if (layer0 >= 4 && layer0 < 16) { alb = mix(vec3f(dot(alb, vec3f(0.3, 0.6, 0.1))), alb, 0.74) * vec3f(0.84, 0.82, 0.86); } // terre : brune, pas orange
    let bark = layer0 >= BARK0 && layer0 < LEAF0;
    alb *= select(0.9 + 0.2 * h2, 0.95 + 0.1 * h2, bark);
    if (layer0 >= STONE0 && layer0 < GRAVEL0) { let e = min(f, vec2f(1.0) - f); alb *= 0.8 + 0.2 * smoothstep(0.0, 0.04, min(e.x, e.y)); }
    if (snowy) { // neige posée dessus : saupoudrée sur le dessus, un liseré en haut des côtés
      let g = floor(i.w * 8.0) / 8.0; var m2 = 0.0;
      if (n.y > 0.5) { m2 = step(0.5, hash13(g * 3.1) * 0.55 + noise(g * 0.4) * 0.6); }
      else { m2 = step(0.86 - 0.14 * hash13(vec3f(g.x, 0.0, g.z) * 5.3), fract(i.w.y - 0.001)); }
      alb = mix(alb, vec3f(0.82, 0.86, 0.92), m2);
    }
    let d = m.xy * 2.0 - 1.0; if (!held) { nn = normalize(n + (tt * d.x + bb * d.y) * 0.9); } rough = m.b;
    if (!held && tier() >= 2) {
      // Bruit procédural à grande échelle : chaque pan de terrain a sa nuance (la répétition des textures ne se voit plus de
      // loin), et la rugosité varie d'un endroit à l'autre (pierre polie par endroits, plus râpeuse ailleurs).
      let big = noise(i.w * 0.021) * 0.65 + noise(i.w * 0.083 + vec3f(2.7)) * 0.35;
      alb *= 0.9 + 0.2 * big; rough = clamp(rough * (0.9 + 0.2 * noise(i.w * 0.05 + vec3f(9.1))), 0.05, 1.0); /* à grande échelle et doucement : plus fin, le marbre poli d'Aethéria prenait des taches de reflets qui changeaient au moindre mouvement */
      // Sous la pluie, ce qui est à ciel ouvert se mouille : plus sombre et plus lisse (il prend les reflets du ciel).
      let wet = u.weather.y * smoothstep(0.75, 0.95, i.lit.y) * select(0.55, 1.0, n.y > 0.5) * (0.7 + 0.3 * big);
      alb *= 1.0 - 0.28 * wet; rough = mix(rough, 0.12, wet * 0.85);
    }
    if (kind == 1) { trans = 1.0; rough = 0.5; alb = mix(vec3f(dot(alb, vec3f(0.3, 0.6, 0.1))), alb, 0.8) * vec3f(0.74, 0.8, 0.74); } // feuillage au soleil : vert profond, pas jaune fluo
    if ((layer0 < 4 || kind == 1 || (layer0 < 8 && n.y < 0.5)) && !held) { /* herbe et feuillage : grandes taches de teinte, comme une vraie prairie, et un vert olive plutôt que citron */
      let mv = noise(i.w * 0.043) * 0.62 + noise(i.w * 0.16 + vec3f(5.3)) * 0.38;
      let gl = dot(alb, vec3f(0.3, 0.6, 0.1)); let olive = vec3f(gl * 1.02, gl, gl * 0.62);
      alb = mix(alb, olive, 0.06 + 0.14 * mv) * (0.9 + 0.2 * mv);
    }
    // mousse en petits pixels sur les pierres et l'écorce
    let mossy_rock = layer0 >= MOSSY0 && layer0 < MOSSY0 + 4;
    let mossable = mossy_rock || (layer0 >= BARK0 && layer0 < BARK0 + 4) || (layer0 >= BEECH0 && layer0 < BEECH0 + 4);
    if (mossable && !held && fine < 0.07 && rot < 4) {
      let g = floor(i.w * 9.0) / 9.0; let mn = noise(g * 0.031) * 0.78 + hash13(g) * 0.22 + select(0.0, 0.14, n.y > 0.5);
      let mm = step(select(0.5, 0.7, bark), mn);
      alb = mix(alb, vec3f(0.13, 0.22, 0.045) * (0.75 + 0.7 * hash13(g + vec3f(3.0))), mm); rough = mix(rough, 0.95, mm);
    }
  } else if (kind == 6) {
    /* La lave : une pâte qui coule, peinte ici et animée. Sur le dessus elle tourne lentement et charrie des plaques de
       croûte sombre fendues de rouge ; sur les flancs elle descend vite, en longues traînées plus chaudes. Le cœur luit de
       lui-même (rouge sombre, orange, jaune presque blanc là où elle est la plus chaude) ; la croûte prend la lumière. */
    let t = u.cam.w; let side = ax.y < 0.5;
    var p = uv0 * vec2f(1.0, select(1.0, 0.4, side));
    if (side) { p.y -= 0.55 * t; } else { p += vec2f(0.045, 0.03) * t; }
    let wq = vec2f(noise(vec3f(p * 0.13, t * 0.018)), noise(vec3f(p * 0.13 + vec2f(5.2, 1.3), t * 0.018 + 0.5))) - vec2f(0.5);
    let p2 = p + wq * 2.6;
    let f = noise(vec3f(p2 * 0.22, t * 0.035)) * 0.55 + noise(vec3f(p2 * 0.55 + vec2f(3.1), t * 0.06 + 0.3)) * 0.3 + noise(vec3f(p2 * 1.3 + vec2f(7.7), t * 0.1 + 0.7)) * 0.15;
    let rr = 1.0 - abs(noise(vec3f(p2 * 0.7 + vec2f(1.9), t * 0.025)) * 2.0 - 1.0);
    let crust = smoothstep(0.54, 0.6, f) * select(1.0, 0.3, side);
    let crack = smoothstep(0.86, 0.97, rr);
    let flick = 0.9 + 0.1 * sin(t * 1.7 + f * 9.0) ;
    var heat = (1.0 - crust) * (0.35 + 0.65 * (1.0 - smoothstep(0.2, 0.58, f))) + crust * crack * 0.75;
    if (side) { heat = min(1.0, heat * 1.12 + 0.12 * smoothstep(0.6, 0.95, noise(vec3f(p2 * vec2f(2.4, 0.5), t * 0.2)))); }
    heat = clamp(heat * flick, 0.0, 1.0);
    let r1 = mix(vec3f(0.22, 0.015, 0.0), vec3f(1.5, 0.22, 0.02), smoothstep(0.05, 0.5, heat));
    let r2 = mix(r1, vec3f(2.9, 0.95, 0.12), smoothstep(0.45, 0.8, heat));
    let rad = mix(r2, vec3f(4.3, 2.4, 0.75), smoothstep(0.82, 1.0, heat));
    let bump = vec3f(noise(vec3f(p2 * 2.1, 0.3)), 0.0, noise(vec3f(p2 * 2.1 + vec2f(4.0), 0.6))) - vec3f(0.5, 0.0, 0.5);
    if (heat > 0.1) { alb = min(rad / 5.0, vec3f(1.0)); emis = 1.0; rough = 0.35; }
    else { alb = vec3f(0.045, 0.026, 0.022) * (0.8 + 0.4 * noise(vec3f(p2 * 3.0, 1.0))) + vec3f(0.05, 0.006, 0.0) * heat * 10.0; rough = 0.82; nn = normalize(n + (tt * bump.x + bb * bump.z) * 1.2); }
  } else if (kind == 5) {
    /* Relief lointain : la couleur moyenne des blocs qu'il remplace, déjà au carré ; pas de grain, qui fourmillerait au loin.
       L'eau (rot 1) est lisse et prend le reflet du soleil. */
    alb = i.tint * i.tint; rough = select(0.95, 0.12, rot == 1);
  } else {
    /* Personnages, bêtes, outils : un grain fin attaché au modèle (toile, cuir, fourrure, métal), pas aux cases du monde. */
    let q = i.local * select(9.0, 34.0, i.flags.z > 0.5 || i.flags.x > 0.5);
    let gr = noise(q) * 0.55 + noise(q * 2.9 + vec3f(1.7)) * 0.3 + noise(q * 8.3 + vec3f(4.1)) * 0.15;
    alb *= alb * (0.93 + 0.14 * gr) * 1.22;
    let hi = max(alb.r, max(alb.g, alb.b)); let lo = min(alb.r, min(alb.g, alb.b));
    rough = 0.82 - 0.18 * gr;
    if (hi - lo < 0.05 * hi + 0.01 && hi > 0.12) { rough = 0.22 + 0.2 * gr; } /* acier : gris et lisse, il prend le soleil */
    else if (alb.r > alb.g * 1.25 && alb.g > alb.b * 1.9 && hi > 0.3) { rough = 0.3 + 0.15 * gr; } /* laiton, or */
    if (kind != 3) { nn = normalize(n + (vec3f(noise(q * 1.9), noise(q * 1.9 + vec3f(3.1)), noise(q * 1.9 + vec3f(7.7))) - vec3f(0.5)) * 0.22); }
    if (kind == 3) { trans = 0.45; alb = mix(vec3f(dot(alb, vec3f(0.3, 0.6, 0.1))), alb, 0.72); }
    if (kind == 4) { let t = u.cam.w; let q = floor(i.w * 2.0); emis = 0.82 + 0.1 * sin(t * 17.0 + q.x * 3.1 + q.z * 1.7) + 0.08 * sin(t * 29.0 + q.y * 5.3); }
  }
  if (hide) { discard; }
  var o: GOut; o.a = vec4f(alb, i.lit.x); o.n = vec4f(nn * 0.5 + vec3f(0.5), rough); o.l = vec4f(i.lit.y, i.lit.z, trans, max(emis, i.flags.z * 0.4)); return o;
}
@fragment fn fs_geom(i: VOut, @builtin(front_facing) ff: bool) -> GOut { return material(i, ff); }
// Le reflet est éclairé directement (pas de G-buffer) : soleil et ombres, ciel selon la lumière du ciel reçue, torches,
// matières lumineuses ; puis la brume de la distance. Ce qui est sous l'eau n'a pas de reflet. Alpha 1 : l'eau sait où le
// miroir a quelque chose (ailleurs, le ciel qu'elle calcule déjà).
@fragment fn fs_reflet(i: VOut, @builtin(front_facing) ff: bool) -> @location(0) vec4f {
  let g = material(i, !ff); if (i.w.y < u.refl_p.x - 0.02) { discard; } let alb = g.a.rgb; let n = normalize(g.n.xyz * 2.0 - vec3f(1.0)); let sky_l = g.l.x; let blk = g.l.y; let emis = g.l.w;
  let vv = i.w - u.cam.xyz; let dist = length(vv); let dir = vv / max(dist, 1e-4);
  if (emis > 0.5) { return vec4f(alb * 5.0 * (emis * 1.6 - 0.6), 1.0); }
  let sh = shadow_at(i.w, n, dist, i.clip.xy, 4) * cloud_shade(i.w);
  let sun = u.sun_col.rgb * sat(dot(n, u.sun.xyz)) * sh * 1.08;
  let amb = mix(u.ground.rgb * 0.9, mix(u.hor.rgb, u.top.rgb, 0.4) * 0.78, n.y * 0.5 + 0.5) * sky_l * sky_l * (1.0 - u.extra2.z * 0.8);
  let torch = vec3f(1.0, 0.62, 0.28) * pow(blk, 2.1) * 1.6;
  var c = alb * (sun + amb * g.a.a + torch + vec3f(0.012));
  let fog = (1.0 - exp(-max(dist - 70.0, 0.0) * 0.00044)) * (1.0 - u.extra2.z); c = mix(c, sky_color(vec3f(dir.x, abs(dir.y) * 0.3, dir.z)), sat(fog));
  return vec4f(c, 1.0);
}
