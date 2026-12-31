// Particules : éclats d'un bloc qui cède, copeaux, poussière, gouttes, feuilles qui tombent, fumée, braises. Chacune est un
// petit carré tourné vers la caméra (une feuille tournoie : le carré s'aplatit et se retourne), éclairé comme la scène :
// soleil et ombres, ciel, lumières colorées des torches. La fumée et la poussière s'effacent doucement contre ce qu'elles
// touchent (pas d'arête nette là où elles traversent un mur).
@group(1) @binding(0) var t_scene: texture_2d<f32>;
@group(1) @binding(1) var t_d: texture_depth_2d;
struct PIn { @location(0) ps: vec4f, @location(1) col: vec4f, @location(2) k: vec4f };
struct POut { @builtin(position) clip: vec4f, @location(0) w: vec3f, @location(1) col: vec4f, @location(2) uv: vec2f, @location(3) @interpolate(flat) sorte: f32, @location(4) age: f32 };
const Q = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
@vertex fn vs_part(@builtin(vertex_index) i: u32, v: PIn) -> POut {
  var q = Q; var o: POut; let c = q[i]; let sorte = v.k.x; let a = v.k.y;
  let right = vec3f(u.view[0].x, u.view[1].x, u.view[2].x); let up = vec3f(u.view[0].y, u.view[1].y, u.view[2].y);
  var r = vec2f(c.x * cos(a) - c.y * sin(a), c.x * sin(a) + c.y * cos(a));
  if (sorte > 2.5 && sorte < 3.5) { r.x *= 0.25 + 0.75 * abs(cos(a * 1.7)); } // feuille : elle tourne sur elle-même
  let w = v.ps.xyz + (right * r.x + up * r.y) * v.ps.w * 0.5;
  let p = u.vp * vec4f(w, 1.0); o.clip = vec4f(p.xy + u.jit.xy * p.w, p.z, p.w);
  o.w = w; o.col = v.col; o.uv = c; o.sorte = sorte; o.age = v.k.z;
  return o;
}
@fragment fn fs_part(i: POut) -> @location(0) vec4f {
  let s = i32(i.sorte + 0.5); let rr = dot(i.uv, i.uv); var a = i.col.a;
  let vv = i.w - u.cam.xyz; let dist = length(vv);
  if (s == 0 || s == 3) { // éclats et feuilles : un petit morceau plein, aux bords un peu rongés
    let g = hash13(floor(vec3f(i.uv * 2.5 + 3.0, i.sorte * 7.0 + i.col.r * 31.0))); if (rr > 0.55 + 0.4 * g) { discard; }
  } else if (s == 1 || s == 4) { // poussière, fumée : une boule douce, grumeleuse
    let nz = noise(vec3f(i.uv * 0.35, i.age * 0.6) + i.w * 0.08); a *= sat(1.0 - rr) * (0.55 + 0.9 * nz);
    let uv = i.clip.xy / u.jit.zw; let behind = length(world_from(uv, max(depth_at(t_d, uv), 1e-5)) - u.cam.xyz);
    a *= sat((behind - dist) * 1.5); // s'efface contre le décor
  } else { a *= sat(1.0 - rr * rr); } // gouttes, braises : rondes
  if (a < 0.01) { discard; }
  if (s == 5) { return vec4f(vec3f(1.0, 0.42, 0.1) * (5.0 + 4.0 * (1.0 - i.age)), a); } // une braise brille d'elle-même
  if (s == 6) { return vec4f(i.col.rgb * 2.0, a * 0.7 * sat(1.0 - rr)); } // (doux sur les bords : les points se fondent en une bande) // la traînée d'une arme : un trait de lumière bref
  if (s == 7) { return vec4f(i.col.rgb * (7.0 * (1.0 - i.age) + 1.0), a); } // une étincelle
  // Éclairage : le soleil (avec ses ombres), le ciel (moins sous terre), les lumières colorées à portée.
  let n = normalize(-vv); let sh = shadow_at(i.w, vec3f(0.0, 1.0, 0.0), dist, i.clip.xy, 4);
  let cave = u.extra2.z; let sun = u.sun_col.rgb * sh * (0.55 + 0.45 * sat(dot(n, u.sun.xyz) * 0.5 + 0.5)) * (1.0 - cave);
  let amb = mix(u.ground.rgb * 0.9, mix(u.hor.rgb, u.top.rgb, 0.4), 0.7) * 0.8 * (1.0 - cave * 0.9) + vec3f(0.02);
  var glow = vec3f(0.0);
  for (var k = 0; k < i32(u.extra.y); k++) { let lr = u.lights[k * 2].w; let r2 = select(30.0, lr * lr, lr > 0.0); let dv = u.lights[k * 2].xyz - i.w; let d2 = dot(dv, dv); if (d2 > r2) { continue; } let f = 1.0 - d2 / r2; glow += u.lights[k * 2 + 1].rgb * f * f * 1.6; }
  var lit = sun + amb + glow; if (s == 4 || s == 1) { lit = lit * 0.85 + u.sun_col.rgb * sh * pow(sat(dot(normalize(vv), u.sun.xyz)), 6.0) * 0.6 * (1.0 - cave); } // la fumée s'éclaire à contre-jour
  if (s == 3) { lit += u.sun_col.rgb * sh * pow(sat(dot(normalize(vv), u.sun.xyz)), 4.0) * vec3f(0.5, 0.7, 0.2) * (1.0 - cave); } // une feuille à contre-jour laisse passer le soleil
  if (s == 2) { lit = lit * 0.7 + sky_color(reflect(normalize(vv), vec3f(0.0, 1.0, 0.0))) * 0.35; } // une goutte reflète le ciel
  return vec4f(i.col.rgb * lit, a);
}
