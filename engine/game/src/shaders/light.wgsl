@group(1) @binding(0) var t_a: texture_2d<f32>;
@group(1) @binding(1) var t_n: texture_2d<f32>;
@group(1) @binding(2) var t_l: texture_2d<f32>;
@group(1) @binding(3) var t_d: texture_depth_2d;
@group(1) @binding(4) var t_ao: texture_2d<f32>;
@fragment fn fs_light(i: FOut) -> @location(0) vec4f {
  let px = vec2i(i.pos.xy); let d = textureLoad(t_d, px, 0);
  let wp = world_from(i.uv, max(d, 1e-7)); let vv = normalize(wp - u.cam.xyz);
  if (d <= 0.0) {
    var s = sky_color(vv); let mu = dot(vv, u.sun.xyz); s += u.sun_col.rgb * 22.0 * smoothstep(0.99955, 0.99985, mu) * sat(1.0 - (u.hor.w - 0.35) / 0.5); /* la nuit, c'est la lune de `night_sky`, avec sa phase */
    if (u.hor.w > 0.0 && vv.y > 0.0) { let g = floor(vv * 520.0); s += vec3f(0.8, 0.87, 1.0) * step(0.9985, hash13(g)) * (0.25 + 0.75 * hash13(g + vec3f(2.0))) * 0.8 * u.hor.w * smoothstep(0.0, 0.15, vv.y); }
    return vec4f(s, 1.0);
  }
  let a = textureLoad(t_a, px, 0); let nt = textureLoad(t_n, px, 0); let l = textureLoad(t_l, px, 0);
  let n = normalize(nt.xyz * 2.0 - vec3f(1.0)); let alb = a.rgb; let rough = nt.a; let sky_l = l.x; let blk = l.y; let trans = l.z; let emis = l.w; let vao = a.a;
  if (emis > 0.5) { return vec4f(alb * 5.0 * (emis * 1.6 - 0.6), 1.0); } /* la flamme vacille (emis entre 0,64 et 1) */
  let dist = length(wp - u.cam.xyz); let ss = textureSampleLevel(t_ao, s_clamp, i.uv, 0.0).r;
  let sh = shadow_at(wp, n, dist, i.pos.xy, 8) * cloud_shade(wp);
  let nol = dot(n, u.sun.xyz); let wrp = select(sat(nol), sat((nol + 0.45) / 1.45), trans > 0.0);
  let direct = u.sun_col.rgb * wrp * sh * 1.08;
  let back = pow(sat(dot(vv, u.sun.xyz)), 5.0) * trans;
  var bl = u.sun_col.rgb * alb * vec3f(1.1, 1.3, 0.7) * back * sh * 0.55;
  // Diffusion sous la surface (Haute, Ultra) : le soleil traverse les feuilles, d'autant mieux qu'elles sont minces de ce côté ;
  // vues à contre-jour, elles s'allument d'un vert-jaune chaud au lieu de rester sombres.
  if (trans > 0.0 && tier() >= 3) {
    let thick = light_thickness(wp - n * 0.05, dist); let through = exp(-thick * 0.9);
    let phase = 0.25 + 1.2 * pow(sat(dot(vv, u.sun.xyz)), 4.0);
    bl = u.sun_col.rgb * alb * vec3f(1.1, 1.3, 0.7) * through * phase * cloud_shade(wp) * 0.5 * trans + bl * 0.4;
  }
  let sky2 = sky_l * sky_l * (3.0 - 2.0 * sky_l); let vis = vao * ss * mix(0.85, 1.0, vao);
  let ae = u.cascade.w; var sky_amb = mix(u.ground.rgb * 0.9, mix(u.hor.rgb, u.top.rgb, 0.4) * mix(vec3f(1.0, 0.95, 0.82), vec3f(1.0, 0.97, 0.9), ae) * 0.78, n.y * 0.5 + 0.5) * (1.0 + 0.15 * ae);
  // Le ciel comme environnement (Moyenne et au-delà) : la lumière diffuse vient de tout le ciel tel qu'il est (plus chaude du
  // côté du couchant, bleue du côté opposé), pas d'une moyenne de deux couleurs.
  if (tier() >= 2) { let irr = sky_irradiance(n) * mix(vec3f(1.0, 0.95, 0.82), vec3f(1.0, 0.97, 0.9), ae) * 0.78 * (1.0 + 0.15 * ae); sky_amb = mix(sky_amb, mix(u.ground.rgb * 0.9, irr, sat(n.y * 0.6 + 0.6)), 0.75); } /* Aethéria : le ciel d'Éther éclaire davantage les ombres, d'une lueur moins dorée */
  let canopy = vec3f(0.27, 0.36, 0.13) * mix(1.0, 0.5, n.y * 0.5 + 0.5);
  let amb = mix(canopy * 1.75, sky_amb, sky2 * 0.8 + 0.2) * (0.6 + 0.4 * sky_l) * vis * 0.82; /* moins d'ambiance : les ombres ont du corps */
  // Sous terre : l'ambiance du ciel s'éteint là où il ne parvient pas ; reste une pénombre froide qui garde la roche lisible,
  // et les lumières chaudes (lanternes, torches) ou colorées (champignons) tranchent dessus.
  let cave = u.extra2.z * (1.0 - smoothstep(0.0, 0.45, sky_l));
  let amb_c = mix(amb, vec3f(0.05, 0.062, 0.085) * (0.75 + 0.25 * (n.y * 0.5 + 0.5)) * vis, cave);
  let blkc = vec3f(1.0, 0.62, 0.28) * pow(blk, 2.1) * 2.2 * vao;
  // Champignons lumineux : une lueur fluorescente de leur couleur, sans ombre, qui meurt en quelques blocs.
  var glow = vec3f(0.0);
  for (var k = 0; k < i32(u.extra.y); k++) {
    // Portée : courte par défaut (champignons), plus longue pour la torche tenue (w = rayon).
    let rr = u.lights[k * 2].w; let r2 = select(30.0, rr * rr, rr > 0.0);
    let dv = u.lights[k * 2].xyz - wp; let d2 = dot(dv, dv); if (d2 > r2) { continue; }
    let fade = 1.0 - d2 / r2; let face = select(0.35, 0.15, rr > 0.0) + select(0.65, 0.85, rr > 0.0) * sat(dot(n, dv * inverseSqrt(max(d2, 0.01))));
    glow += u.lights[k * 2 + 1].rgb * face * fade * fade / (1.0 + d2 * 27.0 / r2) * select(0.62, 1.0, rr > 0.0); /* les champignons colorent sans saturer la roche */
  }
  // Lumière renvoyée : le sol au soleil éclaire un peu ce qui le regarde de côté ou d'en dessous (pans de dune, murs à
  // l'ombre, bords de terrasse), teintée par la matière elle-même (le sable renvoie du sable) : des ombres chaudes et
  // lisibles au lieu de rayures presque noires.
  let bounce = u.sun_col.rgb * sat(u.sun.y * 1.6) * (1.0 - sat(n.y)) * 0.3 * vis * (1.0 - cave) * sky2 * (alb * 1.4 + vec3f(0.15));
  var c = alb * (direct + amb_c + bounce + blkc + glow * 3.2 * vao) + bl;
  let hv = normalize(u.sun.xyz - vv); let nh = sat(dot(n, hv));
  let fres = 0.04 + 0.96 * pow(1.0 - sat(dot(n, -vv)), 5.0);
  if (tier() >= 2) {
    // Matière selon sa rugosité : la tache du soleil (GGX) et le reflet flou du ciel, d'autant plus net que la surface est lisse.
    c += u.sun_col.rgb * ggx(n, -vv, u.sun.xyz, max(rough, 0.08), 0.04) * sh * 0.9;
    let fr = 0.04 + 0.96 * pow(1.0 - sat(dot(n, -vv)), 5.0) * (1.0 - rough * 0.7);
    var r = reflect(vv, n); r.y = max(r.y, -0.2);
    c += sky_reflect(r, rough, i.pos.xy) * fr * (1.0 - rough * 0.75) * 0.55 * vis * sky2 * (1.0 - cave);
  } else {
    c += u.sun_col.rgb * pow(nh, mix(140.0, 10.0, rough)) * (1.0 - rough) * (1.0 - rough) * 1.6 * sh * sat(nol) * (0.4 + fres);
    c += sky_amb * fres * (1.0 - rough) * 0.35 * vis * sky2; /* reflet du ciel sur ce qui est lisse, aux angles rasants */
  }
  return vec4f(c, 1.0);
}
