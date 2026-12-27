@group(1) @binding(0) var t_scene: texture_2d<f32>;
@group(1) @binding(1) var t_d: texture_depth_2d;
@group(1) @binding(2) var t_refl: texture_2d<f32>; // vrais reflets (Ultra) : le monde retourné sous la surface
struct VIn { @location(0) pos: vec4i, @location(1) nrm: vec4f, @location(2) lit: vec4f, @location(3) tint: vec4f, @location(4) org: vec4f };
struct VOut { @builtin(position) clip: vec4f, @location(0) w: vec3f, @location(1) n: vec3f, @location(2) lit: vec3f, @location(3) foam: f32, @location(4) glass: f32 };
@vertex fn vs_water(v: VIn) -> VOut {
  var o: VOut; o.w = vec3f(v.pos.xyz) * v.org.w + v.org.xyz; o.n = v.nrm.xyz; o.lit = v.lit.xyz; o.foam = v.tint.r * 2.0; o.glass = select(0.0, 1.0, v.tint.g < 0.25);
  o.clip = u.vp * vec4f(o.w, 1.0); let w = o.clip.w; o.clip = vec4f(o.clip.xy + u.jit.xy * w, o.clip.z, w); return o;
}
fn wave(p: vec2f, t: f32) -> f32 { return noise(vec3f(p * 0.09 + t * vec2f(0.022, 0.015), t * 0.016)) + 0.5 * noise(vec3f(p * 0.27 - t * vec2f(0.03, 0.05), 0.4 + t * 0.02)); }
fn pos(p: vec2f, d: f32) -> vec3f { return world_from(p, max(d, 1e-6)); }
// Le verre des verrières : un voile bleuté un peu opaque sur ce qu'il y a derrière, le reflet du ciel (plus fort en
// incidence rasante), l'éclat du soleil, et de longs reflets obliques qui glissent sur les carreaux.
fn fs_glass(i: VOut) -> vec4f {
  let suv = i.clip.xy / u.jit.zw; let v = normalize(i.w - u.cam.xyz); let dist = length(i.w - u.cam.xyz); var n = normalize(i.n); if (dot(n, v) > 0.0) { n = -n; }
  let scene = textureSampleLevel(t_scene, s_clamp, suv, 0.0).rgb; let tintc = vec3f(0.55, 0.78, 1.15);
  let sh = shadow_at(i.w, n, dist, i.clip.xy, 4); let amb = u.sun_col.rgb * 0.3 * sh + mix(u.hor.rgb, u.top.rgb, 0.5) * 0.6 * max(i.lit.y, 0.25);
  var c = mix(scene * tintc, tintc * amb * 1.15, 0.5);
  var r = reflect(v, n); r.y = abs(r.y);
  let fr = 0.22 + 0.6 * pow(1.0 - sat(dot(-v, n)), 3.0); c = mix(c, sky_color(r) * vec3f(0.85, 0.95, 1.1) * mix(0.45, 1.15, i.lit.y), fr);
  let hv = normalize(u.sun.xyz - v); c += u.sun_col.rgb * (pow(sat(dot(n, hv)), 260.0) * 1.8 + pow(sat(dot(n, hv)), 24.0) * 0.12) * sh;
  let band = fract((i.w.x + i.w.z) * 0.23 + i.w.y * 0.31); c += vec3f(0.9, 0.95, 1.0) * (smoothstep(0.80, 0.86, band) - smoothstep(0.90, 0.96, band)) * 0.28 * (0.4 + 0.6 * i.lit.y);
  return vec4f(c, 1.0);
}
@fragment fn fs_water(i: VOut) -> @location(0) vec4f {
  if (i.glass > 0.5) { return fs_glass(i); }
  let time = u.cam.w; let suv = i.clip.xy / u.jit.zw; let n0 = normalize(i.n); let v = normalize(i.w - u.cam.xyz); let dist = length(i.w - u.cam.xyz); let fall = 1.0 - abs(n0.y);
  let e = 0.12; var n: vec3f;
  if (fall > 0.5) { let q = vec2f(i.w.x + i.w.z, i.w.y * 0.35 + time * 2.6); let t2 = time * 2.0; let a = wave(q, t2); let b = wave(q + vec2f(e, 0.0), t2); let c2 = wave(q + vec2f(0.0, e), t2); n = normalize(n0 + vec3f(a - b, c2 - a, a - b) * 1.2); }
  else { let q = i.w.xz; let a = wave(q, time); let b = wave(q + vec2f(e, 0.0), time); let c2 = wave(q + vec2f(0.0, e), time); n = normalize(vec3f((a - b) * 0.55, 1.0, (a - c2) * 0.55)); }
  let scene_d = depth_at(t_d, suv); let bg = pos(suv, scene_d); let depth = length(bg - i.w);
  let ruv = suv + n.xz * 0.03 * min(1.0, depth * 0.6) / (1.0 + dist * 0.03);
  var scene = textureSampleLevel(t_scene, s_clamp, ruv, 0.0).rgb; let rd = depth_at(t_d, ruv);
  if (length(pos(ruv, rd) - u.cam.xyz) < dist - 0.05) { scene = textureSampleLevel(t_scene, s_clamp, suv, 0.0).rgb; }
  let cave = u.extra2.z; let deep = vec3f(0.015, 0.075, 0.085); let shallow = mix(vec3f(0.19, 0.42, 0.36), vec3f(0.08, 0.5, 0.56), cave); /* sous terre, sur le calcaire : turquoise */
  // Lanternes et lueurs colorées : l'eau des grottes les reçoit et les renvoie.
  var glow = vec3f(1.0, 0.62, 0.28) * pow(i.lit.z, 2.1) * 2.2;
  for (var k = 0; k < i32(u.extra.y); k++) { let rr = u.lights[k * 2].w; let r2 = select(30.0, rr * rr, rr > 0.0); let dv = u.lights[k * 2].xyz - i.w; let d2 = dot(dv, dv); if (d2 > r2 * 1.6) { continue; } let f = 1.0 - d2 / (r2 * 1.6); glow += u.lights[k * 2 + 1].rgb * f * f * 2.5; }
  let absorb = exp(-depth * 0.42); let tint = mix(deep, shallow, exp(-depth * 0.28));
  var sh = shadow_at(i.w, vec3f(0.0, 1.0, 0.0), dist, i.clip.xy, 4); if (fall > 0.5) { sh = 0.5 + 0.2 * sh; }
  let water = mix(tint * (u.sun_col.rgb * 0.35 * sh + mix(u.hor.rgb, u.top.rgb, 0.5) * 0.7 * i.lit.y + glow), scene, absorb * 0.82);
  var r = reflect(v, n); r.y = abs(r.y);
  let fr = 0.07 + 0.93 * pow(1.0 - sat(dot(-v, n)), 4.0); // assez de reflet, même vu d'au-dessus
  var refl = sky_color(r) * mix(0.22 * (1.0 - cave), 1.0, i.lit.y);
  if (fall < 0.5) {
    var q = i.w + r * 0.8; var st = 1.8; var hit = vec2f(-1.0);
    for (var k = 0; k < 30; k++) {
      let c = u.vp * vec4f(q, 1.0); if (c.w <= 0.0) { break; } let s = to_uv(c.xy / c.w);
      if (s.x < 0.0 || s.y < 0.0 || s.x > 1.0 || s.y > 1.0) { break; }
      let dq = depth_at(t_d, s); let pp = pos(s, dq);
      if (dq > 0.0 && length(pp - u.cam.xyz) < length(q - u.cam.xyz) && length(pp - q) < st * 2.5) { hit = s; break; }
      q += r * st; st *= 1.09;
    }
    if (hit.x >= 0.0) { let ed = smoothstep(0.0, 0.08, min(min(hit.x, hit.y), min(1.0 - hit.x, 1.0 - hit.y))); refl = mix(refl, textureSampleLevel(t_scene, s_clamp, hit, 0.0).rgb, ed * 0.95); }
  }
  // Vrais reflets : l'image du monde retournée, lue là où l'on regarde, un peu troublée par les vagues ; ce qu'elle
  // n'a pas (le ciel) garde le reflet calculé plus haut.
  if (u.refl_p.y > 0.5 && fall < 0.5 && abs(i.w.y - u.refl_p.x) < 0.35) {
    let ruv2 = clamp(i.clip.xy / u.jit.zw + n.xz * vec2f(0.03, -0.03) * min(8.0 / max(dist, 1.0), 1.0), vec2f(0.001), vec2f(0.999));
    let pr = textureSampleLevel(t_refl, s_clamp, ruv2, 0.0); refl = mix(refl, pr.rgb, pr.a * 0.97);
  }
  var c = mix(water, refl, fr * select(1.0, 0.3, fall > 0.5)); // une chute ne se comporte pas comme un miroir
  let hv = normalize(u.sun.xyz - v); c += u.sun_col.rgb * pow(sat(dot(n, hv)), 900.0) * sh * 1.6;
  let glint = pow(sat(dot(reflect(v, normalize(n + vec3f(0.0, 0.2, 0.0))), u.sun.xyz)), 1400.0) * 40.0 * sh; c += u.sun_col.rgb * min(glint, 1.5);
  let fnz = noise(vec3f(i.w.xz * 0.42, time * 0.09)); let boil = 0.6 * noise(vec3f(i.w.xz * 0.37 + vec2f(0.13), time * 0.3)) + 0.4 * noise(vec3f(i.w.zx * 0.91, 0.4 - time * 0.45));
  var foam = max((1.0 - smoothstep(0.05, 0.7, depth)) * smoothstep(0.42, 0.7, fnz + 0.25), smoothstep(0.2, 1.5, i.foam) * smoothstep(0.42, 0.56, boil)) * select(0.0, 1.0, fall < 0.5);
  let lit_s = mix(u.hor.rgb, u.top.rgb, 0.5);
  if (fall > 0.5) { let streak = noise(vec3f((i.w.x + i.w.z) * 1.7, i.w.y * 0.09 + time * 0.9, 0.2)); foam = smoothstep(0.56, 0.76, streak) * 0.42; c = mix(c, vec3f(0.34, 0.5, 0.52) * (u.sun_col.rgb * 0.3 * sh + lit_s * 0.9 * max(i.lit.y, 0.4)), 0.3); }
  c = mix(c, vec3f(0.92, 0.97, 0.98) * (u.sun_col.rgb * 0.34 * sh + lit_s * 0.62 * i.lit.y), foam * 0.55);
  return vec4f(c, 1.0);
}
