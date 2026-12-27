@group(1) @binding(0) var t_t: texture_2d<f32>;
@group(1) @binding(1) var t_b: texture_2d<f32>;
@group(1) @binding(2) var t_d: texture_depth_2d;
/// Flou de mouvement (Haute, Ultra) : chaque point est étiré le long du chemin qu'il a fait à l'écran depuis l'image
/// précédente (le mouvement de la caméra, retrouvé par la profondeur). Discret, et jamais sur la main ni sur l'interface.
fn motion_blur(uv: vec2f, c0: vec3f) -> vec3f {
  let d = depth_at(t_d, uv); let wp = world_from(uv, max(d, 1e-6)); if (d > 0.0 && length(wp - u.cam.xyz) < 1.6) { return c0; }
  let pc = u.prev_vp * vec4f(wp, 1.0); if (pc.w <= 0.0) { return c0; }
  var vel = (uv - to_uv(pc.xy / pc.w)) * 0.5; let l = length(vel); if (l < 0.0015) { return c0; }
  vel *= min(l, 0.035) / l; var acc = c0; let j = ign(uv * u.jit.zw) - 0.5;
  for (var k = 1; k <= 6; k++) { let t = (f32(k) + j) / 6.0 - 0.5; acc += textureSampleLevel(t_t, s_clamp, uv + vel * t, 0.0).rgb; }
  return acc / 7.0;
}
fn aces(x: vec3f) -> vec3f { return clamp(x * (2.51 * x + vec3f(0.03)) / (x * (2.43 * x + vec3f(0.59)) + vec3f(0.14)), vec3f(0.0), vec3f(1.0)); }
@fragment fn fs_final(i: FOut) -> @location(0) vec4f {
  // L'image rendue peut être plus petite que la fenêtre (qualité Basse, Moyenne) : on la lit au point de l'écran, filtrée,
  // puis on l'affine d'autant plus qu'elle a été agrandie. À pleine résolution, c'est exactement la lecture d'un texel.
  let dimf = vec2f(textureDimensions(t_t)); let tx = 1.0 / dimf; let up = clamp(i.pos.x / max(i.uv.x * dimf.x, 1.0) - 1.0, 0.0, 1.0);
  var c = textureSampleLevel(t_t, s_clamp, i.uv, 0.0).rgb;
  let nb = (textureSampleLevel(t_t, s_clamp, i.uv + vec2f(tx.x, 0.0), 0.0).rgb + textureSampleLevel(t_t, s_clamp, i.uv - vec2f(tx.x, 0.0), 0.0).rgb + textureSampleLevel(t_t, s_clamp, i.uv + vec2f(0.0, tx.y), 0.0).rgb + textureSampleLevel(t_t, s_clamp, i.uv - vec2f(0.0, tx.y), 0.0).rgb) * 0.25;
  c = max(c + (c - nb) * (0.32 + 0.4 * up), vec3f(0.0));
  if (u.weather.w > 0.5) { // sous l'eau : image brouillée qui ondule doucement
    let t = u.cam.w; var acc = vec3f(0.0); let wob = vec2f(sin(i.uv.y * 24.0 + t * 2.0), cos(i.uv.x * 20.0 + t * 1.7)) * 3.0;
    for (var k = 0; k < 8; k++) { let a = f32(k) * 0.7854; let r = 3.0 + 3.0 * f32(k % 2); let o = (vec2f(cos(a), sin(a)) * r + wob) * tx; acc += textureSampleLevel(t_t, s_clamp, i.uv + o, 0.0).rgb; }
    c = acc / 8.0;
  }
  if (tier() >= 3 && u.weather.w < 0.5) { c = motion_blur(i.uv, c); }
  c += textureSampleLevel(t_b, s_clamp, i.uv, 0.0).rgb * 0.04;
  c = pow(aces(c * u.sun.w * u.weather.z * 0.97 * (1.0 + 1.5 * u.extra2.z) /* l'œil s'habitue à l'obscurité des grottes */), vec3f(1.0 / 2.2));
  let l = dot(c, vec3f(0.3, 0.59, 0.11));
  /* Étalonnage film : les verts-jaunes criards se calment, le reste garde sa couleur. */
  let yg = sat((c.g - max(c.r * 0.9, c.b) ) * 4.0) * sat((c.r - c.b) * 3.0);
  c = mix(vec3f(l), c, 1.14 - 0.08 * yg);
  /* Lumières chaudes, ombres à peine fraîches : une image plus dorée, qui garde du relief. */
  c *= mix(vec3f(0.97, 0.99, 1.03), mix(vec3f(1.07, 1.0, 0.88), vec3f(1.0, 1.0, 1.02), u.cascade.w), smoothstep(0.06, 0.8, l)); /* sauf dans Aethéria : le marbre reste blanc */
  c *= 1.0 - 0.14 * u.cascade.w * smoothstep(0.55, 1.0, l); /* Aethéria : les blancs se tiennent un cran sous l'éblouissement */
  c = clamp(c, vec3f(0.0), vec3f(1.0));
  if (tier() >= 2) {
    // Étalonnage selon l'heure : l'heure dorée réchauffe, la nuit bleuit, le plein jour reste neutre ; les ombres prennent une
    // pointe de bleu-vert, les hautes lumières une pointe d'ambre (moins dans Aethéria, où le marbre reste blanc).
    let el = u.sun.y; let gold = (1.0 - smoothstep(0.05, 0.4, el)) * smoothstep(-0.1, 0.02, el) * (1.0 - u.hor.w); let night = sat(u.hor.w);
    c *= mix(vec3f(1.0), vec3f(1.06, 0.99, 0.9), gold * 0.7) * mix(vec3f(1.0), vec3f(0.9, 0.96, 1.08), night * 0.6);
    let lum = dot(c, vec3f(0.2126, 0.7152, 0.0722)); let sp = (1.0 - u.cascade.w * 0.6) * 0.06;
    c += (vec3f(-0.4, 0.05, 0.35) * (1.0 - smoothstep(0.0, 0.45, lum)) + vec3f(0.35, 0.08, -0.4) * smoothstep(0.55, 1.0, lum)) * sp * 0.25;
    c = clamp(c, vec3f(0.0), vec3f(1.0));
  }
  c = mix(c, c * c * (vec3f(3.0) - 2.0 * c), 0.2);
  let e = i.uv - vec2f(0.5); c *= 1.0 - 0.2 * smoothstep(0.2, 0.8, dot(e, e) * 1.6); /* vignetage d'objectif */
  c += vec3f((ign(i.pos.xy) - 0.5) / 255.0);
  return vec4f(c, 1.0);
}
