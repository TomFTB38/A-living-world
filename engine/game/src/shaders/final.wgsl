@group(1) @binding(0) var t_t: texture_2d<f32>;
@group(1) @binding(1) var t_b: texture_2d<f32>;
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
  c = mix(c, c * c * (vec3f(3.0) - 2.0 * c), 0.2);
  let e = i.uv - vec2f(0.5); c *= 1.0 - 0.2 * smoothstep(0.2, 0.8, dot(e, e) * 1.6); /* vignetage d'objectif */
  c += vec3f((ign(i.pos.xy) - 0.5) / 255.0);
  return vec4f(c, 1.0);
}
