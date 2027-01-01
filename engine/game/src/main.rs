//! A Living World, moteur final. La partie vit dans alw-core ; ici, la fenêtre, les entrées et l'affichage.
//! Si quelque chose échoue, le détail est écrit dans alw-erreur.txt à côté du programme.
mod font_data;
mod gpu;
mod hud;
mod needs;
mod sound;
use alw_core::{actors::Models, audio::{Mood, SoundScape}, gen::WorldGen, player::Input, session::{Actions, Session}, stream::{Preset, HIGH, LOW, MEDIUM, MINIMAL, ULTRA}, view, weather::{self, Kind, KINDS}};
use std::collections::HashSet;
use winit::keyboard::{Key, NamedKey};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use std::sync::Arc;
use std::time::Instant;
use winit::{application::ApplicationHandler, event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent}, event_loop::{ActiveEventLoop, ControlFlow, EventLoop}, keyboard::{KeyCode, PhysicalKey}, window::{CursorGrabMode, Window, WindowId}};

const SEED: i32 = 20261104;
fn beside_exe(name: &str) -> std::path::PathBuf {
    // Sur Mac, un programme téléchargé tourne depuis un dossier en lecture seule : les mondes et réglages vont dans
    // « ~/Library/Application Support/A Living World ».
    #[cfg(target_os = "macos")] if let Some(h) = std::env::var_os("HOME") { let d = std::path::PathBuf::from(h).join("Library/Application Support/A Living World"); let _ = std::fs::create_dir_all(&d); return d.join(name); }
    std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(name))).unwrap_or_else(|| name.into())
}
/// Une fenêtre d'erreur du système (une seule fois) : Windows et Mac. Ailleurs, le message reste dans le terminal.
fn alert(msg: &str) {
    static SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); if SHOWN.swap(true, std::sync::atomic::Ordering::SeqCst) { return; }
    #[cfg(windows)] { #[link(name = "user32")] extern "system" { fn MessageBoxW(h: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32; }
        let w = |t: &str| t.encode_utf16().chain(Some(0)).collect::<Vec<u16>>(); let (t, c) = (w(msg), w("A Living World")); unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10); } }
    #[cfg(target_os = "macos")] { let q = msg.replace('\\', "/").replace('"', "'"); let _ = std::process::Command::new("osascript").arg("-e").arg(format!("display alert \"A Living World\" message \"{q}\" as critical")).status(); }
    #[cfg(not(any(windows, target_os = "macos")))] { let _ = msg; }
}
pub fn report(msg: &str) { eprintln!("{msg}"); let _ = std::fs::write(beside_exe("alw-erreur.txt"), msg); }
/// Un point de départ au sec : sur un chemin si possible, en spirale autour de l'origine.
fn spawn_point(seed: i32) -> [f64; 3] {
    let g = WorldGen::new(seed); let mut best = [0.5, 80.0, 0.5];
    if g.flat { return [6.5, alw_core::gen::FLAT_Y as f64 + 1.0, 2.5]; } // monde plat : devant la galerie des bâtiments
    for r in 0..40 { for k in 0..16 {
        let a = k as f64 / 16.0 * std::f64::consts::TAU; let (x, z) = ((a.cos() * r as f64 * 6.0).floor() + 0.5, (a.sin() * r as f64 * 6.0).floor() + 0.5);
        let c = g.column(x, z);
        if c.water == 0.0 { best = [x, c.h + 3.0, z]; if c.path > 0.5 { return best; } }
    } }
    best
}
fn draw(gpu: &mut gpu::Gpu, md: &Models, s: &Session, time: f64, w: f32, h: f32, msg: Option<&str>, mouse: [f32; 2], menu: &hud::Menu, info: &[String]) -> usize {
    // le combat : le champ de vision s'ouvre un peu sur un coup lourd, se resserre au ralenti ; la caméra tremble brièvement à
    // l'impact (rien de tout cela avec « Animations réduites »)
    let (sy, sp) = s.combat.secousse(s.elapsed, menu.reduce); let look = { let l = s.look; let (yw, pt) = (l[0].atan2(l[2]) + sy, l[1].clamp(-1.0, 1.0).asin() + sp); [yw.sin() * pt.cos(), pt.sin(), yw.cos() * pt.cos()] };
    let (proj, vm) = (view::perspective(menu.fov() * (1.0 - 0.12 * s.anim.bow) * s.combat.champ(menu.reduce), w as f64 / h as f64, 0.08), view::look_dir(s.eye, look)); let vp = view::mul(&proj, &vm);
    let ui = hud::Ui::build(s, w, h, msg, mouse, menu, info); let mut draws = s.draws(md, &vm); if menu.title.is_some() { draws.retain(|d| !d.view); } /* pas de main tendue derrière l'écran titre */ let mut sky = view::sky_at(s.hour); if let Some(f) = &s.falling { gpu.set_fall(s.fall_serial, &f.data); }
    gpu.lights = s.lights(s.eye, gpu.light_cap);
    let moon = view::moon_phase(s.hours + s.hour); if sky.night > 0.5 { let k = 0.35 + 0.65 * view::moon_lit(moon); for c in &mut sky.col { *c *= k; } } /* la clarté de la nuit suit la lune */ let mut env = weather::apply(&mut sky, s.weather.state, s.covered(s.eye)); env.mirror = alw_core::reflet::plan_d_eau(&s.world, s.eye, s.look).map_or(-1e6, |y| y as f32); /* le plan d'eau des vrais reflets (Ultra) */ env.moon = moon; env.bright = hud::bright(menu.vol[3]); env.under = s.under(); env.cave = s.cave as f32; let night = sky.night.clamp(0.0, 1.0); env.flies = s.deep as f32 * (0.55 + 0.9 * night); /* des lucioles aussi dans les grottes vertes, lumineuses et à champignons */ if matches!(s.under_kind, Some(alw_core::karst::Under::Glow | alw_core::karst::Under::Verdant | alw_core::karst::Under::Fungal)) { env.flies = env.flies.max(0.9 * s.cave as f32); } // la nuit, la direction est celle de la lune : elle ne dit pas l'heure
    // Taïga : ciel froid, soleil pâle, neige qui tombe à la place de la pluie.
    let tg = s.taiga as f32; if tg > 0.01 { for k in 0..3 { sky.top[k] += ([0.5, 0.64, 0.82][k] * (0.3 + 0.7 * (1.0 - night)) - sky.top[k]) * 0.35 * tg; sky.hor[k] += ([0.82, 0.88, 0.95][k] * (0.3 + 0.7 * (1.0 - night)) - sky.hor[k]) * 0.4 * tg; sky.col[k] *= 1.0 + ([0.12, 0.02, -0.16][k]) * tg * (1.0 - night); }
        // Soleil d'hiver : bas sur l'horizon, doré, aux ombres longues ; brume au fond des vallées le matin ; aurores la nuit.
        if sky.dir[1] > 0.05 { sky.dir[1] = 0.05 + (sky.dir[1] - 0.05) * (1.0 - 0.5 * tg); let l = (sky.dir[0] * sky.dir[0] + sky.dir[1] * sky.dir[1] + sky.dir[2] * sky.dir[2]).sqrt(); for v in &mut sky.dir { *v /= l; } }
        let h = s.hour as f32; env.valley = tg * ((h - 4.5) / 2.0).clamp(0.0, 1.0) * (1.0 - ((h - 9.0) / 2.5).clamp(0.0, 1.0)) * 0.6; env.aurora = tg * night * (1.0 - env.cloud).clamp(0.3, 1.0); env.snow = tg * (0.3 * env.cloud + 0.7 * s.weather.state.rain as f32); /* ciel dégagé : pas de neige qui tombe */ env.rain *= 1.0 - tg; } // Steppe : lumière chaude et dorée, horizon voilé de poussière.
    let st = s.steppe as f32 * (1.0 - night); if st > 0.01 { for k in 0..3 { sky.hor[k] += ([0.96, 0.86, 0.68][k] - sky.hor[k]) * 0.3 * st; sky.col[k] *= 1.0 + ([0.07, 0.02, -0.08][k]) * st; } env.mist += 0.0012 * st; }
    // Désert : ciel pâle et brûlant, horizon blanchi par la chaleur, lumière crue.
    let de = s.desert as f32 * (1.0 - night); if de > 0.01 { for k in 0..3 { sky.hor[k] += ([1.0, 0.92, 0.78][k] * 1.15 - sky.hor[k]) * 0.35 * de; sky.top[k] += ([0.42, 0.56, 0.78][k] - sky.top[k]) * 0.25 * de; sky.col[k] *= 1.0 + ([0.1, 0.05, -0.04][k]) * de; } env.mist += 0.0016 * de; env.rain *= 1.0 - s.desert as f32; }
    // Hautes terres : ciel bas et gris-bleu, lumière froide, brume qui traîne sur la lande.
    let hl = s.highlands as f32; if hl > 0.01 { for k in 0..3 { sky.top[k] += ([0.4, 0.5, 0.62][k] * (0.3 + 0.7 * (1.0 - night)) - sky.top[k]) * 0.3 * hl; sky.hor[k] += ([0.72, 0.76, 0.8][k] * (0.3 + 0.7 * (1.0 - night)) - sky.hor[k]) * 0.35 * hl; sky.col[k] *= 1.0 + ([-0.05, -0.02, 0.03][k]) * hl; } env.mist += 0.003 * hl; env.fog_k += 1.2 * hl; }
    // Hautes montagnes : ciel d'altitude d'un bleu profond, air limpide, neige à la place de la pluie, brume au fond des vallons le matin.
    let mtn = s.mountains as f32; if mtn > 0.01 { for k in 0..3 { sky.top[k] += ([0.24, 0.4, 0.74][k] * (0.3 + 0.7 * (1.0 - night)) - sky.top[k]) * 0.4 * mtn; sky.hor[k] += ([0.76, 0.84, 0.94][k] * (0.3 + 0.7 * (1.0 - night)) - sky.hor[k]) * 0.3 * mtn; sky.col[k] *= 1.0 + ([0.04, 0.03, 0.06][k]) * mtn * (1.0 - night); }
        let h = s.hour as f32; env.valley = env.valley.max(mtn * ((h - 4.5) / 2.0).clamp(0.0, 1.0) * (1.0 - ((h - 9.5) / 2.5).clamp(0.0, 1.0)) * 0.5); env.snow = env.snow.max(mtn * (0.25 * env.cloud + 0.75 * s.weather.state.rain as f32)); env.rain *= 1.0 - mtn; env.fog_k *= 1.0 - 0.3 * mtn; }
    // Bois : une brume légère s'attarde entre les arbres, surtout quand le soleil est bas ; les rayons s'y dessinent.
    let wd = s.woods as f32 * (1.0 - night) * (1.0 - 0.55 * ((sky.dir[1] - 0.3) / 0.4).clamp(0.0, 1.0)); env.mist += 0.0024 * wd;
    env.bright *= 1.0 - 0.42 * s.deep as f32; env.fog_k += 2.6 * s.deep as f32; env.mist += 0.0035 * s.deep as f32; for v in &mut sky.top { *v *= 1.0 - 0.3 * s.deep as f32; }
    // La corruption du Néant (près des sceaux brisés, selon la phase du récit) : le ciel se voile de violet, la lumière baisse, la brume s'épaissit.
    let vo = s.camp.void as f32; if vo > 0.01 { for k in 0..3 { sky.top[k] += ([0.3, 0.18, 0.38][k] * (0.3 + 0.7 * (1.0 - night)) - sky.top[k]) * 0.45 * vo; sky.hor[k] += ([0.5, 0.36, 0.55][k] * (0.3 + 0.7 * (1.0 - night)) - sky.hor[k]) * 0.45 * vo; sky.col[k] *= 1.0 - 0.25 * vo * [0.6, 1.0, 0.3][k]; } env.mist += 0.003 * vo; env.bright *= 1.0 - 0.25 * vo; }
    // Aethéria : ni pluie ni neige ; un ciel d'or pâle et de turquoise, une lumière chaude, un air limpide.
    let ae = s.aeth.here as f32; if ae > 0.01 { for k in 0..3 { sky.top[k] += ([0.2, 0.42, 0.95][k] * (0.25 + 0.75 * (1.0 - night)) - sky.top[k]) * 0.6 * ae; sky.hor[k] += ([0.84, 0.9, 1.0][k] * (0.25 + 0.75 * (1.0 - night)) - sky.hor[k]) * 0.5 * ae;  sky.ground[k] += ([0.66, 0.74, 0.9][k] * (0.06 + 0.94 * (1.0 - night)) - sky.ground[k]) * 0.9 * ae; } // sous l'horizon, une mer de nuages bleutée, pas une terre
        env.rain *= 1.0 - ae; env.snow *= 1.0 - ae; env.aurora *= 1.0 - ae; env.valley *= 1.0 - ae; env.rainbow *= 1.0 - ae; env.cloud *= 1.0 - 0.6 * ae; env.mist *= 1.0 - 0.95 * ae; env.fog_k *= 1.0 - 0.9 * ae; env.bright *= 1.0 - 0.56 * ae; /* moins éblouissant : le marbre blanc partout renvoyait trop de lumière */ env.aeth = ae;
        // La lumière de l'Éther : un soleil blanc (même force, sans l'or du monde d'en bas), pour que le marbre reste blanc
        // et que l'or garde sa couleur à lui ; l'air presque sans brume (la brume du monde d'en bas, réglée pour les vallées,
        // remplissait toute la ville d'un voile beige) ; l'exposition baissée pour que le marbre au soleil ne brûle plus, les
        // ombres relevées par la lueur du ciel (voir `light.wgsl`) et un étalonnage neutre (`final.wgsl`).
        let lum = sky.col[0] * 0.3 + sky.col[1] * 0.59 + sky.col[2] * 0.11; for k in 0..3 { sky.col[k] += (lum * [1.03, 1.0, 0.94][k] - sky.col[k]) * ae * (1.0 - night); } } // un ciel clair, peu de nuages : on voit loin
    // La Forge des Titans : un air de volcan. Le ciel s'assombrit de fumée et rougeoie, le soleil passe orange à travers les
    // cendres, une brume chaude noie le lointain, et des braises montent dans l'air (les lucioles du monde d'en bas, ici des
    // escarbilles) ; on y entre et on en sort en douceur (sur 70 blocs autour du territoire).
    let fw = alw_core::aetheria::forge_weight(s.player.p) as f32 * ae; if fw > 0.01 {
        for k in 0..3 { sky.top[k] += ([0.24, 0.13, 0.1][k] * (0.3 + 0.7 * (1.0 - night)) - sky.top[k]) * 0.85 * fw; sky.hor[k] += ([0.62, 0.34, 0.2][k] * (0.25 + 0.75 * (1.0 - night)) - sky.hor[k]) * 0.8 * fw; sky.ground[k] += ([0.4, 0.2, 0.12][k] - sky.ground[k]) * 0.7 * fw; }
        let lum = sky.col[0] * 0.3 + sky.col[1] * 0.59 + sky.col[2] * 0.11; for k in 0..3 { sky.col[k] += (lum * [1.25, 0.82, 0.55][k] - sky.col[k]) * fw; }
        env.fog_k = env.fog_k * (1.0 - fw) + 0.55 * fw; env.cloud = env.cloud * (1.0 - fw) + 0.5 * fw; env.flies = 1.0 + fw; /* des braises (voir `fireflies`) */ env.bright *= 1.0 - 0.12 * fw; }
    gpu.render(&vp, &vm, &proj, s.eye, time, &sky, env, s.target.map(|t| ([t.x, t.y, t.z], if alw_core::blocks::is_deco(t.id) { 0.0 } else { s.progress() as f32 })) /* fissures sur les blocs pleins seulement */, s.ghost(), &s.ghost_boxes(), s.target.map_or([0.0, 0.0, 0.0, 1.0, 1.0, 1.0], |t| t.bx), &draws, &s.particules.donnees(s.eye, 64.0), &ui)
}
/// Le nom d'une touche telle qu'elle est écrite dessus (disposition du clavier respectée, sans Maj) : c'est ce qu'on attribue aux actions.
fn key_name(e: &winit::event::KeyEvent) -> String {
    match e.key_without_modifiers() {
        Key::Character(c) => c.to_uppercase(),
        Key::Named(n) => match n { NamedKey::Space => "Espace", NamedKey::Shift => "Maj", NamedKey::Control => "Ctrl", NamedKey::Tab => "Tab", NamedKey::Alt => "Alt", NamedKey::CapsLock => "Verr.Maj",
            NamedKey::ArrowUp => "Haut", NamedKey::ArrowDown => "Bas", NamedKey::ArrowLeft => "Gauche", NamedKey::ArrowRight => "Droite", NamedKey::Enter => "Entrée", _ => "" }.to_string(),
        _ => String::new(),
    }
}
/// Les mondes vivent dans le dossier « mondes », un fichier par monde, nommé comme lui.
fn worlds_dir() -> std::path::PathBuf { beside_exe("mondes") }
fn world_path(name: &str) -> std::path::PathBuf { worlds_dir().join(format!("{name}.alw")) }
/// La copie de secours : la sauvegarde d'avant, gardée à chaque enregistrement.
fn backup_path(name: &str) -> std::path::PathBuf { worlds_dir().join(format!("{name}.alw.bak")) }
fn saved_seed(t: &str) -> Option<i32> { t.lines().find_map(|l| l.strip_prefix("seed ").and_then(|v| v.trim().parse().ok())) }
/// Les règles de lieux d'une sauvegarde : écrites depuis la version 2 ; avant, les premières.
fn places_of(t: &str) -> u8 { t.lines().take(3).find_map(|l| l.strip_prefix("gen ").and_then(|v| v.trim().parse().ok())).unwrap_or(1) }
/// Ouvre un monde : sa sauvegarde, sinon sa copie de secours. Rend la session, si on peut la réenregistrer, un message
/// pour l'écran, et si le monde existait. Une sauvegarde illisible n'est jamais réécrite : le fichier reste tel quel.
fn open_world(name: &str, seed: Option<i32>, preset: &Preset, threads: usize) -> (Session, bool, Option<String>, bool) {
    let read = |p: std::path::PathBuf| if name.is_empty() { None } else { std::fs::read_to_string(p).ok() };
    let fresh = |t: Option<&str>| { alw_core::gen::set_places_version(t.map_or(alw_core::gen::PLACES_V, places_of)); let seed = t.and_then(saved_seed).or(seed).unwrap_or(SEED); Session::new(seed, preset, threads, spawn_point(seed)) };
    let Some(t) = read(world_path(name)) else { return (fresh(None), true, None, false) };
    let mut s = fresh(Some(&t)); let Err(e) = s.load_text(&t) else { return (s, true, None, true) };
    report(&format!("Sauvegarde illisible ({name}) : {e}"));
    if let Some(b) = read(backup_path(name)) { let mut s2 = fresh(Some(&b)); if s2.load_text(&b).is_ok() { return (s2, true, Some(format!("La sauvegarde de « {name} » était abîmée ({e}) : la copie de secours, un peu plus ancienne, a été chargée.")), true); } }
    (s, false, Some(format!("La sauvegarde de « {name} » est illisible ({e}) : ce monde ne sera pas réenregistré, le fichier est gardé tel quel.")), true)
}
/// L'ancien monde unique (monde.alw) devient « Premier monde » au premier lancement de cette version.
fn migrate_worlds() {
    let _ = std::fs::create_dir_all(worlds_dir()); let old = beside_exe("monde.alw");
    if old.exists() && !world_path("Premier monde").exists() { let _ = std::fs::rename(&old, world_path("Premier monde")); let _ = std::fs::write(worlds_dir().join("dernier.txt"), "Premier monde"); }
}
fn ago(t: std::time::SystemTime) -> String {
    let s = std::time::SystemTime::now().duration_since(t).map_or(0, |d| d.as_secs());
    if s < 3600 { format!("il y a {} min", (s / 60).max(1)) } else if s < 86400 { format!("il y a {} h", s / 3600) } else { let d = s / 86400; format!("il y a {d} jour{}", if d > 1 { "s" } else { "" }) }
}
/// Les mondes enregistrés, le plus récemment joué en tête.
fn list_worlds() -> Vec<hud::WorldInfo> {
    let mut o: Vec<(std::time::SystemTime, hud::WorldInfo)> = Vec::new();
    for e in std::fs::read_dir(worlds_dir()).into_iter().flatten().flatten() {
        let p = e.path(); if p.extension().and_then(|x| x.to_str()) != Some("alw") { continue; }
        let Some(name) = p.file_stem().and_then(|x| x.to_str()).map(str::to_string) else { continue }; let Ok(t) = std::fs::read_to_string(&p) else { continue };
        let field = |k: &str| t.lines().find_map(|l| l.strip_prefix(k).map(|v| v.trim().to_string()));
        let when = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        o.push((when, hud::WorldInfo { name, seed: field("seed ").and_then(|v| v.parse().ok()).unwrap_or(SEED), profile: field("profile ").and_then(|v| v.parse().ok()).unwrap_or(1), hours: field("hours ").and_then(|v| v.parse().ok()).unwrap_or(0.0), age: ago(when) }));
    }
    o.sort_by(|a, b| b.0.cmp(&a.0)); o.into_iter().map(|x| x.1).collect()
}
/// Un nom de fichier sûr, et libre : « Mon monde », « Mon monde 2 »…
fn fresh_name(want: &str) -> String {
    let base: String = want.chars().filter(|c| !"/\\:*?\"<>|".contains(*c) && !c.is_control()).collect::<String>().trim().chars().take(32).collect();
    let base = if base.is_empty() || base == "dernier" { "Mon monde".to_string() } else { base };
    let mut n = base.clone(); let mut i = 2; while world_path(&n).exists() { n = format!("{base} {i}"); i += 1; } n
}
/// La graine d'un nouveau monde : le nombre tapé, sinon le mot tapé haché, sinon le hasard.
fn seed_of(t: &str) -> i32 {
    let t = t.trim(); if let Ok(v) = t.parse::<i32>() { return v; }
    if !t.is_empty() { let mut h: u32 = 2166136261; for b in t.bytes() { h = (h ^ b as u32).wrapping_mul(16777619); } return h as i32; }
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() as i32 ^ d.as_secs() as i32)
}
/// Réglages enregistrés ; un fichier plus ancien garde ses valeurs et prend les nouvelles par défaut.
/// Les quatre qualités graphiques : la distance de vue, la définition des ombres, la résolution de rendu, les effets
/// coûteux. Basse et Moyenne font tourner le jeu sur un portable ordinaire ; Haute et Ultra sont l'image complète.
fn quality(q: usize) -> (Preset, u32, gpu::Quality, [f64; 3]) {
    match q {
        0 => (MINIMAL, 1024, gpu::Quality { scale: 0.6, max_h: 600, ssao: false, volume: false, deco_shadow: false, steps: [1, 6, 12], tex: 128, tier: 0 }, gpu::CASCADES),
        1 => (LOW, 1536, gpu::Quality { scale: 0.67, max_h: 720, ssao: false, volume: false, deco_shadow: false, steps: [1, 4, 8], tex: 128, tier: 1 }, gpu::CASCADES),
        2 => (MEDIUM, 2048, gpu::Quality { scale: 0.85, max_h: 1080, ssao: true, volume: false, deco_shadow: true, steps: [1, 3, 6], tex: 256, tier: 2 }, gpu::CASCADES),
        3 => (HIGH, 4096, gpu::FULL, gpu::CASCADES),
        _ => (ULTRA, 6144, gpu::Quality { tier: 4, ..gpu::FULL }, gpu::CASCADES_ULTRA),
    }
}
/// Au tout premier lancement (pas encore de réglages) : la qualité selon la carte graphique. Une carte dédiée a la
/// Haute ; une carte intégrée récente (Iris Xe, Radeon, Arc, Apple), la Moyenne ; les autres intégrées et le rendu
/// logiciel, la Basse.
fn first_quality() -> usize {
    match pollster::block_on(gpu::probe()) {
        Some((wgpu::DeviceType::DiscreteGpu, _)) => 3,
        Some((wgpu::DeviceType::IntegratedGpu, n)) => { let n = n.to_lowercase(); if ["iris xe", "radeon", "arc", "apple"].iter().any(|k| n.contains(k)) { 2 } else { 1 } }
        _ => 0,
    }
}
fn read_settings() -> hud::Menu {
    let mut m = hud::Menu::new();
    let Ok(t) = std::fs::read_to_string(beside_exe("reglages.alw")) else { m.quality = first_quality(); return m }; let first = t.lines().next().unwrap_or(""); let v: Vec<f32> = first.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    // Seconde ligne : les touches, deux par action, « - » pour une case vide.
    if let Some(l) = t.lines().nth(1) { let k: Vec<&str> = l.split_whitespace().collect(); if k.len() % 2 == 0 && k.len() <= hud::ACTIONS.len() * 2 { for (i, b) in m.binds.iter_mut().enumerate().take(k.len() / 2) { for sl in 0..2 { b[sl] = if k[i * 2 + sl] == "-" { String::new() } else { k[i * 2 + sl].to_string() }; } } } }
    if v.len() >= 5 { m.vol[0] = v[0].clamp(0.0, 1.0); m.vol[1] = v[1].clamp(0.0, 1.0); m.vol[2] = v[2].clamp(0.0, 1.0); m.vol[3] = v.get(5).copied().unwrap_or(0.5).clamp(0.0, 1.0); m.weather = (v[3] as usize).min(hud::WEATHERS.len() - 1); m.mood = (v[4] as usize).min(hud::MOODS.len() - 1); m.quality = v.get(6).map_or(2, |q| { let q = *q as usize; if q >= 20 { (q - 20).min(hud::QUALITIES.len() - 1) } else if q >= 10 { (q - 9).min(4) } else if q == 1 { 4 } else { 3 } }); // anciens réglages : 0 Haute, 1 Ultra ; puis 10 à 13 (sans la Minimale)
        // Indicateurs de survie : mode d'affichage, animations réduites, marqueur de la dépouille.
        if let Some(x) = v.get(7) { m.hud = (*x as usize).min(needs::MODES.len() - 1); } if let Some(x) = v.get(8) { m.reduce = *x > 0.5; } if let Some(x) = v.get(9) { m.marker = *x > 0.5; } if let Some(x) = v.get(10) { m.tips = *x > 0.5; } if let Some(x) = v.get(11) { m.vol[4] = x.clamp(0.0, 1.0); } if let Some(x) = v.get(12) { m.vol[5] = x.clamp(0.0, 1.0); } if let Some(x) = v.get(13) { m.autostep = *x > 0.5; } }
    m
}
/// Panneau F3 : ce qu'il faut pour comprendre où l'on est et comment tourne le jeu.
fn debug_lines(s: &Session, fps: f64, tris: usize, quality: &str) -> Vec<String> {
    let (p, m) = (s.player.p, s.mix()); let mut order: Vec<usize> = (0..alw_core::biome::COUNT).collect(); order.sort_by(|a, b| m.w[*b].total_cmp(&m.w[*a]));
    let t = s.target.map_or("rien".to_string(), |t| format!("{} ({}, {}, {})", alw_core::blocks::BLOCKS[t.id as usize].name, t.x, t.y, t.z));
    vec![format!("{fps:.0} FPS  ·  {:.1} M triangles  ·  qualité {quality}", tris as f64 / 1e6), format!("Graine {}", s.seed), format!("Position {:.1}  {:.1}  {:.1}", p[0], p[1], p[2]), format!("Chunk {} {}  ·  {} chargés  ·  {} en attente", (p[0] / 32.0).floor(), (p[2] / 32.0).floor(), s.world.loaded(), s.world.waiting()),
        format!("Biome {}", alw_core::biome::NAMES[order[0]]), format!("Mélange {} {:.0} %, {} {:.0} %", alw_core::biome::NAMES[order[0]], m.w[order[0]] * 100.0, alw_core::biome::NAMES[order[1]], m.w[order[1]] * 100.0), format!("Climat : température {:.2}, humidité {:.2}", m.temp, m.wet),
        format!("Heure {:02}:{:02}  ·  météo {}", s.hour as u32, (s.hour.fract() * 60.0) as u32, s.weather.kind.name()), format!("Visé : {t}"), format!("Animaux : {} cerfs, {} oiseaux", s.fauna.deer.len(), s.fauna.birds.len()),
        format!("Vie {:.0}  ·  faim {:.0}  ·  soif {:.0}  ·  endurance {:.0}  ·  souffle {:.0}", s.vit[0], s.vit[1], s.vit[2], s.stamina, s.air)]
}
struct Game { /** la sauvegarde de ce monde a été bien relue : on peut la réécrire */ writable: bool, /** secondes de jeu trop lent, d'affilée ou presque ; le conseil a-t-il été donné */ slow: f64, slow_told: bool, /** la grande carte qu'on fait glisser : dernière position de la souris */ map_drag: Option<[f32; 2]>, held: HashSet<String>, preset: Preset, threads: usize, world: String, debug: bool, fps: f64, menu: hud::Menu, drag: Option<usize>, half: Option<usize>, window: Arc<Window>, gpu: gpu::Gpu, md: Models, mouse: [f32; 2], s: Session, keys: HashSet<KeyCode>, grabbed: bool, time: f64, run_time: bool, lmb: bool, rmb: bool, place_t: f64, msg: Option<(String, f64)>, save_t: f64, last: Instant, frames: u32, fps_t: f64, tris: usize }
#[derive(Default)]
struct App { game: Option<Game> }
impl Game {
    fn grab(&mut self, on: bool) {
        self.grabbed = on; if !on { self.lmb = false; self.rmb = false; }
        if on { if self.window.set_cursor_grab(CursorGrabMode::Confined).is_err() { let _ = self.window.set_cursor_grab(CursorGrabMode::Locked); } } else { let _ = self.window.set_cursor_grab(CursorGrabMode::None); }
        self.window.set_cursor_visible(!on);
    }
    fn say(&mut self, m: String) { self.msg = Some((m, 2.5)); }
    /// Réglages du menu : ils s'appliquent tout de suite et survivent à la fermeture.
    fn apply(&mut self) {
        let m = &self.menu; self.s.sound.volumes(m.vol[0], m.vol[1], m.vol[2]);
        self.s.weather.forced = if m.weather == 0 { None } else { Some(KINDS[m.weather - 1]) };
        self.s.sound.force(if m.mood == 0 { None } else { Some([Mood::Calme, Mood::Nuit, Mood::Construction, Mood::Suspense, Mood::Danger][m.mood - 1]) });
    }
    fn write_settings(&self) {
        let m = &self.menu; let keys: Vec<&str> = m.binds.iter().flat_map(|b| b.iter().map(|x| if x.is_empty() { "-" } else { x.as_str() })).collect();
        let _ = std::fs::write(beside_exe("reglages.alw"), format!("{} {} {} {} {} {} {} {} {} {} {} {} {} {}\n{}\n", m.vol[0], m.vol[1], m.vol[2], m.weather, m.mood, m.vol[3], 20 + m.quality, m.hud, m.reduce as u8, m.marker as u8, m.tips as u8, m.vol[4], m.vol[5], m.autostep as u8, keys.join(" ")));
    }
    fn slide(&mut self, i: usize) {
        let sz = self.window.inner_size(); let r = hud::menu_layout(sz.width as f32, sz.height as f32, &self.menu).into_iter().find(|x| x.0 == hud::M::Vol(i)).map(|x| x.1);
        if let Some(r) = r { self.menu.vol[i] = ((self.mouse[0] - r[0]) / r[2]).clamp(0.0, 1.0); self.apply(); }
    }
    fn close_menu(&mut self) { self.menu.open = false; self.menu.credits = false; self.menu.controls = false; self.menu.listen = None; self.drag = None; self.write_settings(); if self.menu.title.is_none() { self.grab(true); } }
    /// Enregistrer sans jamais laisser un fichier à moitié écrit : on écrit à côté, on garde l'ancienne sauvegarde en copie de
    /// secours, puis on remplace d'un coup. Un monde à la sauvegarde illisible n'est pas réécrit.
    fn save(&mut self) { if self.world.is_empty() || !self.writable { return; } let _ = std::fs::create_dir_all(worlds_dir()); let p = world_path(&self.world); let tmp = p.with_extension("alw.tmp");
        let ok = std::fs::write(&tmp, self.s.save_text()).is_ok() && { if p.exists() { let _ = std::fs::copy(&p, backup_path(&self.world)); } std::fs::rename(&tmp, &p).is_ok() };
        if !ok { self.say("Sauvegarde impossible".into()); } self.s.dirty = false; }
    /// L'écran titre, avec la liste des mondes à jour.
    fn open_title(&mut self) { self.save(); self.menu.open = false; self.menu.title = Some(hud::Title::new(list_worlds(), &self.world)); self.grab(false); }
    /// Quitter le monde en cours pour un autre (existant, ou neuf avec sa graine et son profil).
    fn switch_world(&mut self, name: &str, seed: Option<i32>, profile: Option<usize>) {
        self.save(); let (mut s, writable, note, existed) = open_world(name, seed, &self.preset, self.threads);
        if !existed { if let Some(p) = profile { s.profile = p; } if alw_core::gen::is_flat(s.seed) { s.set_creative(true); s.hour = 10.0; } } // un monde plat commence en créatif, en plein jour
        std::mem::swap(&mut s.sound, &mut self.s.sound); self.gpu.forget_all(); self.s = s; self.world = name.to_string(); self.writable = writable; self.menu.profile = self.s.profile; self.apply();
        if let Some(m) = note { self.msg = Some((m, 12.0)); }
        if !existed { self.s.camp_intro(); self.save(); } let _ = std::fs::write(worlds_dir().join("dernier.txt"), name); // une partie neuve s'ouvre sur la cinématique
        self.menu.title = None; self.held.clear(); self.keys.clear(); self.grab(true);
    }
    fn title_click(&mut self, a: hud::T) {
        let Some(t) = self.menu.title.as_mut() else { return }; if a != hud::T::Delete { t.confirm = false; }
        match a {
            hud::T::Continue => { if self.world.is_empty() { return; } self.menu.title = None; self.s.tour_end(); self.grab(true); }
            hud::T::New => { t.page = hud::TPage::New; t.name.clear(); t.seed.clear(); t.field = 0; t.profile = 1; t.flat = false; }
            hud::T::Worlds => { t.page = hud::TPage::Worlds; t.sel = t.worlds.iter().position(|w| w.name == t.current).unwrap_or(0); }
            hud::T::Settings => { self.menu.open = true; }
            hud::T::Quit => { self.save(); self.write_settings(); std::process::exit(0); }
            hud::T::Row(i) => { if t.sel == i { let n = t.worlds[i].name.clone(); if n == self.world { self.menu.title = None; self.s.tour_end(); self.grab(true); } else { self.switch_world(&n, None, None); } } else { t.sel = i; } }
            hud::T::Play => { if let Some(w) = t.worlds.get(t.sel) { let n = w.name.clone(); if n == self.world { self.menu.title = None; self.s.tour_end(); self.grab(true); } else { self.switch_world(&n, None, None); } } }
            hud::T::Delete => {
                if t.worlds.is_empty() { return; }
                if !t.confirm { t.confirm = true; return; }
                // Rien ne s'efface vraiment : le fichier part dans « mondes/corbeille ».
                let n = t.worlds[t.sel].name.clone(); let bin = worlds_dir().join("corbeille"); let _ = std::fs::create_dir_all(&bin);
                let _ = std::fs::rename(world_path(&n), bin.join(format!("{n}.alw"))); let _ = std::fs::rename(backup_path(&n), bin.join(format!("{n}.alw.bak"))); if n == self.world { self.world.clear(); }
                let cur = self.world.clone(); let page = t.page; *t = hud::Title::new(list_worlds(), &cur); t.page = page;
            }
            hud::T::Back => { t.page = hud::TPage::Main; }
            hud::T::Field(f) => { t.field = f; }
            hud::T::Profile(i) => { t.profile = i; }
            hud::T::Flat => { t.flat = !t.flat; }
            hud::T::Create => { let (name, mut seed, p) = (fresh_name(&t.name), seed_of(&t.seed), t.profile);
                // un monde plat porte sa marque dans la graine ; un monde naturel ne doit jamais la porter par hasard
                if t.flat { seed = (seed & 0xFFF) | alw_core::gen::FLAT; } else if alw_core::gen::is_flat(seed) { seed ^= 0x1000; }
                self.switch_world(&name, Some(seed), Some(p)); }
        }
    }
    fn frame(&mut self) {
        let now = Instant::now(); let real = (now - self.last).as_secs_f64(); let dt = if self.menu.open { 0.0 } else { real.min(0.05) }; self.last = now; self.time += dt;
        if self.run_time && !self.s.time_frozen { self.s.pass_hours(dt * 24.0 / 1500.0 * self.s.time_speed); }
        let k = |c: KeyCode| self.keys.contains(&c);
        // Regarder vers +z place +x à gauche de l'écran : la droite vaut -x.
        let ax = |a: bool, b: bool| (a as i32 - b as i32) as f64;
        let _ = k; let b = |a: usize| self.menu.binds[a].iter().any(|n| !n.is_empty() && self.held.contains(n));
        let titled = self.menu.title.is_some(); if titled { self.s.tour_step(real); } // derrière l'écran titre, un survol du monde : villages, biomes
        let talking = self.s.town.talk.is_some() || self.s.map.open || titled; let open = self.s.inv_open || self.menu.open || talking; let input = if open { Input::default() } else { Input { x: ax(b(hud::A_LEFT), b(hud::A_RIGHT)), z: ax(b(hud::A_FWD), b(hud::A_BACK)), jump: b(hud::A_JUMP), sprint: b(hud::A_SPRINT), crouch: b(hud::A_CROUCH), roll: b(hud::A_ROLL) } };
        self.place_t -= dt; let place = self.rmb && self.place_t <= 0.0; if place { self.place_t = 0.22; }
        self.s.player.autostep = self.menu.autostep; self.s.tick(dt, input, if talking { Actions::default() } else { Actions { mine: self.lmb, place, guard: self.rmb } });
        for n in std::mem::take(&mut self.s.notes) { self.say(n); }
        // les structures relevées par /exporter : un fichier par structure, dans « structures » à côté du jeu
        for (name, text) in std::mem::take(&mut self.s.exports) { let dir = beside_exe("structures"); let _ = std::fs::create_dir_all(&dir); let p = dir.join(&name);
            if let Err(e) = std::fs::write(&p, text) { self.say(format!("Impossible d'écrire {} : {e}", p.display())); } }
        if (self.s.dead.is_some() || self.s.inv_open || self.s.town.talk.is_some() || self.s.map.open || self.s.prog.open || self.s.camp_talking()) && self.grabbed && !self.menu.open { self.grab(false); }
        if talking && !titled && self.s.town.talk.is_none() && !self.s.map.open && !self.s.inv_open && !self.menu.open && self.s.dead.is_none() { self.grab(true); } // le villageois s'est éloigné // écran de mort, coffre ouvert d'un clic droit : il faut le pointeur
        let (built, gone) = self.s.sync();
        for b in built { self.gpu.upload(b); }
        for g in gone { self.gpu.forget(g); }
        self.save_t += real; if self.save_t > 30.0 { self.save_t = 0.0; self.save(); }
        if let Some(m) = &mut self.msg { m.1 -= real; if m.1 <= 0.0 { self.msg = None; } }
        let size = self.window.inner_size(); let info = if self.debug { let mut v = debug_lines(&self.s, self.fps, self.tris, hud::QUALITIES[self.menu.quality.min(4)]); v.extend(self.s.hostile_report()); v.push("F6 : faire naître une créature · F7 : passer à la nuit".into()); v } else { Vec::new() };
        self.tris = draw(&mut self.gpu, &self.md, &self.s, self.time, size.width.max(1) as f32, size.height.max(1) as f32, self.msg.as_ref().map(|m| m.0.as_str()), self.mouse, &self.menu, &info);
        self.frames += 1; self.fps_t += real;
        if self.fps_t >= 0.5 {
            let fps = self.frames as f64 / self.fps_t; self.fps = fps; self.frames = 0; self.fps_t = 0.0;
            // trop lent, longtemps (hors menu et hors chargement) : un conseil, une fois par partie
            if !self.menu.open && self.menu.title.is_none() && self.s.world.waiting() == 0 && self.menu.quality > 0 { self.slow = if fps < 24.0 { self.slow + 0.5 } else { (self.slow - 0.5).max(0.0) }; }
            if self.slow >= 12.0 && !self.slow_told { self.slow_told = true; self.msg = Some(("Le jeu manque de fluidité : baisse la qualité graphique dans les options (Échap), puis relance le jeu.".into(), 9.0)); }
            self.window.set_title(&format!("A Living World  |  {fps:.0} FPS  |  {:.1} M triangles  |  {} chunks  |  {} en attente", self.tris as f64 / 1e6, self.s.world.loaded(), self.s.world.waiting()));
        }
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.game.is_some() { return; }
        let window = Arc::new(el.create_window(Window::default_attributes().with_title("A Living World").with_inner_size(winit::dpi::LogicalSize::new(1600.0, 900.0)).with_window_icon(winit::window::Icon::from_rgba(include_bytes!("../assets/icone64.rgba").to_vec(), 64, 64).ok())).expect("création de la fenêtre"));
        let size = window.inner_size(); let md = Models::build(); let menu = read_settings(); let (preset, shadow, q, cascades) = quality(menu.quality);
        let gpu = pollster::block_on(gpu::Gpu::new(Some(window.clone()), size.width, size.height, gpu::Options { shadow, fallback: false, hole: (preset.radius as f32 - 0.6) * 32.0, cascades, q }, &md));
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).saturating_sub(2).clamp(2, 12);
        // Le dernier monde joué tourne derrière l'écran titre ; sans monde, celui de départ, qui ne s'enregistre pas.
        migrate_worlds(); let worlds = list_worlds();
        let last = std::fs::read_to_string(worlds_dir().join("dernier.txt")).ok().map(|t| t.trim().to_string()).filter(|n| worlds.iter().any(|w| &w.name == n)).or(worlds.first().map(|w| w.name.clone())).unwrap_or_default();
        let (mut s, writable, note, _) = open_world(&last, None, &preset, threads);
        s.sound = SoundScape::new(sound::start());
        let mut menu = menu; menu.title = Some(hud::Title::new(worlds, &last));
        let mut g = Game { map_drag: None, held: HashSet::new(), preset, threads, world: last, debug: false, fps: 0.0, slow: 0.0, slow_told: false, writable, menu, drag: None, half: None, window, gpu, md, mouse: [0.0; 2], s, keys: HashSet::new(), grabbed: false, time: 0.0, run_time: true, lmb: false, rmb: false, place_t: 0.0, msg: None, save_t: 0.0, last: Instant::now(), frames: 0, fps_t: 0.0, tris: 0 };
        g.menu.profile = g.s.profile; g.apply(); g.grab(false); if let Some(m) = note { g.msg = Some((m, 12.0)); } self.game = Some(g);
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(g) = self.game.as_mut() else { return };
        match e {
            WindowEvent::CloseRequested => { g.save(); g.write_settings(); std::process::exit(0); }
            WindowEvent::Resized(s) => g.gpu.resize(s.width, s.height),
            WindowEvent::Focused(false) => { g.keys.clear(); g.held.clear(); g.grab(false); }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                let sz = g.window.inner_size(); let (w, h) = (sz.width as f32, sz.height as f32);
                if g.menu.open {
                    if button != MouseButton::Left { return; }
                    if !down { g.drag = None; g.write_settings(); return; }
                    let hit = hud::menu_at(w, h, &g.menu, g.mouse);
                    match hit {
                        Some(hud::M::NewWorld) => { g.write_settings(); g.open_title(); if let Some(t) = g.menu.title.as_mut() { t.page = hud::TPage::Worlds; t.sel = t.worlds.iter().position(|x| x.name == t.current).unwrap_or(0); } }
                        Some(hud::M::Controls) => { g.menu.controls = true; g.menu.listen = None; }
                        Some(hud::M::Bind(a, sl)) => g.menu.listen = Some((a, sl)),
                        Some(hud::M::AutoStep) => { g.menu.autostep = !g.menu.autostep; g.write_settings(); }
                        Some(hud::M::ResetKeys) => { g.menu.binds = hud::default_binds(); g.menu.listen = None; g.write_settings(); }
                        Some(hud::M::Tips) => g.menu.tips = !g.menu.tips,
                        Some(hud::M::Resume) => g.close_menu(),
                        Some(hud::M::Weather(i)) => { g.menu.weather = i; g.apply(); }
                        Some(hud::M::Mood(i)) => { g.menu.mood = i; g.apply(); }
                        Some(hud::M::Quality(i)) => { g.menu.quality = i; g.say("Qualité appliquée au prochain lancement".into()); }
                        Some(hud::M::Vol(i)) => { g.drag = Some(i); g.slide(i); }
                        Some(hud::M::Profile(i)) => { g.s.profile = i; g.menu.profile = i; g.say(format!("Profil de survie : {}", alw_core::survival::PROFILES[i].name)); }
                        Some(hud::M::Hud(i)) => g.menu.hud = i,
                        Some(hud::M::Reduce) => g.menu.reduce = !g.menu.reduce,
                        Some(hud::M::Marker) => g.menu.marker = !g.menu.marker,
                        Some(hud::M::Credits) => g.menu.credits = true,
                        Some(hud::M::Back) => { g.menu.credits = false; g.menu.controls = false; g.menu.listen = None; }
                        Some(hud::M::Quit) => { g.save(); g.write_settings(); std::process::exit(0); }
                        None => {}
                    }
                    return;
                }
                if g.menu.title.is_some() { if button == MouseButton::Left && down { if let Some(a) = g.menu.title.as_ref().and_then(|t| hud::title_at(t, w, h, g.mouse)) { g.title_click(a); } } return; }
                if g.s.dead.is_some() { if button == MouseButton::Left && down && hud::death_at(w, h, g.mouse) { g.s.respawn(); g.grab(true); } return; }
                // La campagne : le clic choisit la réponse sous la souris, sinon continue.
                if g.s.camp.play.is_some() && !g.menu.open { if button == MouseButton::Left && down { match hud::camp_choice_at(&g.s, w, h, g.mouse) { Some(i) => g.s.camp_choose(i), None => g.s.camp_next() } if !g.s.camp_talking() && g.s.camp.play.is_none() { g.grab(true); } } return; }
                // La grande carte : on la fait glisser au clic gauche, le clic droit la recentre ; elle se ferme au clavier.
                if g.s.map.open { if button == MouseButton::Left { g.map_drag = if down { Some(g.mouse) } else { None }; } else if button == MouseButton::Right && down { g.s.center_map(); } return; }
                // L'arbre de compétences : un clic sur une compétence prend son rang suivant, si on a les points.
                if g.s.prog.open { if button == MouseButton::Left && down { if let Some(i) = hud::skill_at(w, h, g.mouse) { match g.s.buy_skill(i) { Ok(m) | Err(m) => g.say(m) } } } return; }
                // Conversation : un clic sur une réponse.
                if g.s.town.talk.is_some() { if button == MouseButton::Left && down { if let Some(i) = hud::dialog_at(&g.s, w, h, g.mouse) { g.s.choose(i); if g.s.town.talk.is_none() { g.grab(true); } } } return; }
                if g.s.inv_open {
                    let at = hud::hit_at(&g.s, w, h, g.mouse); let shift = g.keys.contains(&KeyCode::ShiftLeft) || g.keys.contains(&KeyCode::ShiftRight); let slot = if let Some(hud::Hit::Slot(i)) = at { Some(i) } else { None };
                    if down && at != Some(hud::Hit::Search) { g.s.book.typing = false; }
                    match (button, down) {
                        (MouseButton::Left, true) => match at {
                            Some(hud::Hit::Tab(i)) => { g.s.tab = i; g.s.cat_row = 0; }
                            Some(hud::Hit::Scroll(d)) => { let max = hud::cat_rows(&g.s).saturating_sub(hud::CAT_ROWS); g.s.cat_row = (g.s.cat_row as i32 + d).clamp(0, max as i32) as usize; }
                            Some(hud::Hit::Slot(i)) => if shift { g.s.quick_slot(i) } else { g.s.grab_slot(i) },
                            Some(hud::Hit::Catalog(id)) => if shift { g.s.quick_catalog(id) } else if g.s.cursor.is_none() { g.s.grab_catalog(id) },
                            Some(hud::Hit::BookCat(i)) => { g.s.book.cat = i; g.s.book.page = 0; }
                            Some(hud::Hit::Book(r)) => g.s.book.sel = Some(r),
                            Some(hud::Hit::Page(d)) => g.s.book.page = (g.s.book.page as i32 + d).max(0) as usize,
                            Some(hud::Hit::Search) => g.s.book.typing = true,
                            // L'atelier de taille : choisir son mode ; tailler le bloc posé dans la variante cliquée (Maj : tout le tas).
                            Some(hud::Hit::Mode(m)) => g.s.cut_mode = m,
                            Some(hud::Hit::Cook(out)) => { g.s.cook_sel = Some(out); g.s.cook_t = 0.0; }
                            Some(hud::Hit::Cut(out)) => if let Err(e) = g.s.cut(out, shift) { g.say(e.into()); },
                            // « Fabriquer » une fois, ou « Tout » : autant que les ingrédients le permettent.
                            // À la main, tout de suite ; à un atelier, l'ouvrage prend le temps de son geste.
                            Some(hud::Hit::Craft(all)) => if let Some(r) = g.s.book.sel { if let Err(e) = g.s.order_craft(r, all || shift) { g.say(e.into()); } },
                            None => {}
                        },
                        (MouseButton::Left, false) => if slot.is_none() && g.s.cursor.is_some() && hud::outside_panel(&g.s, w, h, g.mouse) { g.s.throw_cursor() } else { g.s.drop_slot(slot) },
                        // Clic droit sur une recette : favorite ou non (les favorites passent en tête du livre).
                        (MouseButton::Right, true) if matches!(at, Some(hud::Hit::Book(_))) => if let Some(hud::Hit::Book(r)) = at { let out = alw_core::survival::recipes()[r].out; if !g.s.fav.remove(out) { g.s.fav.insert(out); } },
                        (MouseButton::Right, true) => if let Some(i) = slot { if g.s.cursor.is_some() { g.s.put_one(i) } else { g.s.take_half(i); g.half = Some(i); } },
                        // Un clic droit laisse la moitié en main ; un glisser la dépose là où on relâche.
                        (MouseButton::Right, false) => if let (Some(f), Some(i)) = (g.half.take(), slot) { if f != i { g.s.drop_slot(Some(i)); } },
                        _ => {}
                    }
                    return;
                }
                if !g.grabbed { if down { g.grab(true); } return; }
                match button { MouseButton::Left => g.lmb = down, MouseButton::Right => { g.rmb = down; if down { g.place_t = 0.0; } } MouseButton::Middle => if down { let m = g.s.pick_block(); if !m.is_empty() { g.say(m); } }, _ => {} } // molette : la pipette
            }
            WindowEvent::CursorMoved { position, .. } => { let m0 = g.mouse; g.mouse = [position.x as f32, position.y as f32]; if let Some(i) = g.drag { g.slide(i); }
                if g.map_drag.is_some() { if g.s.map.open { let hh = g.window.inner_size().height.max(1) as f32; g.s.pan_map([(g.mouse[0] - m0[0]) as f64, (g.mouse[1] - m0[1]) as f64], hud::map_px(hh) as f64); } else { g.map_drag = None; } } }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(p) => p.y as f32 };
                if let Some(t) = g.menu.title.as_mut() { if d != 0.0 && t.page == hud::TPage::Worlds { let max = t.worlds.len().saturating_sub(7); t.scroll = (t.scroll as i32 + if d > 0.0 { -1 } else { 1 }).clamp(0, max as i32) as usize; } } else if d != 0.0 && g.s.inv_open && g.s.creative { let max = hud::cat_rows(&g.s).saturating_sub(hud::CAT_ROWS); g.s.cat_row = (g.s.cat_row as i32 + if d > 0.0 { -1 } else { 1 }).clamp(0, max as i32) as usize; } else if d != 0.0 && g.s.map.open { g.s.zoom_map(if d > 0.0 { -1 } else { 1 }); } else if d != 0.0 { g.s.sel = (g.s.sel as i32 + if d > 0.0 { -1 } else { 1 }).rem_euclid(9) as usize; }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(c) = event.physical_key else { return };
                // Alt tenu : tous les besoins s'affichent.
                if matches!(c, KeyCode::AltLeft | KeyCode::AltRight) { g.menu.alt = event.state == ElementState::Pressed; }
                let name = key_name(&event);
                if event.state != ElementState::Pressed { g.keys.remove(&c); g.held.remove(&name); return; }
                // Une touche attendue pour une action : on l'attribue (Échap annule, Retour arrière vide la case).
                if let Some((a, sl)) = g.menu.listen {
                    if !event.repeat { match c { KeyCode::Escape => {}, KeyCode::Backspace => g.menu.binds[a][sl].clear(), _ if !name.is_empty() => { for b in g.menu.binds.iter_mut() { for x in b.iter_mut() { if *x == name { x.clear(); } } } g.menu.binds[a][sl] = name.clone(); } _ => { g.say("Cette touche ne peut pas servir".into()); return; } } g.menu.listen = None; g.write_settings(); }
                    return;
                }
                // Écran titre : les champs du nouveau monde, Échap pour revenir.
                if g.menu.title.is_some() && !g.menu.open {
                    let t = g.menu.title.as_mut().unwrap();
                    match c {
                        KeyCode::Escape => { t.page = hud::TPage::Main; t.confirm = false; }
                        KeyCode::Tab if t.page == hud::TPage::New => t.field = 1 - t.field,
                        KeyCode::Enter | KeyCode::NumpadEnter => { let a = match t.page { hud::TPage::New => hud::T::Create, hud::TPage::Worlds => hud::T::Play, hud::TPage::Main => hud::T::Continue }; g.title_click(a); }
                        KeyCode::Backspace if t.page == hud::TPage::New => { if t.field == 0 { t.name.pop(); } else { t.seed.pop(); } }
                        _ if t.page == hud::TPage::New => if let Some(txt) = &event.text { for ch in txt.chars().filter(|ch| !ch.is_control()) { let f = if t.field == 0 { &mut t.name } else { &mut t.seed }; if f.chars().count() < 32 { f.push(ch); } } },
                        _ => {}
                    }
                    return;
                }
                // Le chat : les touches écrivent la commande ; Entrée l'exécute, Échap la ferme.
                if g.s.chat.is_some() {
                    match c {
                        KeyCode::Escape => g.s.chat = None,
                        KeyCode::Enter | KeyCode::NumpadEnter => { let line = g.s.chat.take().unwrap_or_default(); let r = g.s.command(&line); if !r.is_empty() { g.say(r); } }
                        KeyCode::Backspace => { if let Some(l) = &mut g.s.chat { l.pop(); } }
                        _ => if let Some(t) = &event.text { for ch in t.chars().filter(|ch| !ch.is_control()) { if let Some(l) = &mut g.s.chat { if l.chars().count() < 60 { l.push(ch); } } } }
                    }
                    return;
                }
                if !name.is_empty() { g.held.insert(name.clone()); }
                // Recherche dans le livre de recettes : les touches écrivent au lieu de commander.
                if g.s.inv_open && g.s.book.typing {
                    match c { KeyCode::Backspace => { g.s.book.search.pop(); } KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Escape => g.s.book.typing = false,
                        _ => if let Some(t) = &event.text { for ch in t.chars().filter(|ch| !ch.is_control()) { if g.s.book.search.chars().count() < 24 { g.s.book.search.push(ch); } } } }
                    g.s.book.page = 0; return;
                }
                // Une conversation ou une cinématique de la campagne : Espace, Entrée continuent (ou répondent) ; 1 à 4 répondent ;
                // les flèches choisissent ; Échap quitte la conversation ou passe la cinématique ; le reste attend.
                if g.s.camp.play.is_some() && !g.menu.open { if !event.repeat { let talk = g.s.camp_talking(); match c {
                    KeyCode::Space | KeyCode::Enter | KeyCode::NumpadEnter => g.s.camp_next(), KeyCode::Escape => g.s.camp_skip(),
                    KeyCode::ArrowUp | KeyCode::KeyW => g.s.camp_sel(-1), KeyCode::ArrowDown | KeyCode::KeyS => g.s.camp_sel(1),
                    KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4 => g.s.camp_choose(c as usize - KeyCode::Digit1 as usize), _ => {} }
                    if talk && g.s.camp.play.is_none() { g.grab(true); } } return; }
                // Le journal ouvert : Tab ou les flèches changent d'onglet.
                if g.s.camp.book && !g.menu.open && !event.repeat && matches!(c, KeyCode::Tab | KeyCode::ArrowLeft | KeyCode::ArrowRight) { g.s.camp.tab = 1 - g.s.camp.tab.min(1); return; }
                if !event.repeat { match c {
                    KeyCode::Enter | KeyCode::NumpadEnter if g.s.dead.is_some() && !g.menu.open => { g.s.respawn(); g.grab(true); }
                    KeyCode::Escape => { if g.s.map.open { g.s.toggle_map(); g.grab(true); } else if g.s.prog.open { g.s.prog.open = false; g.grab(true); } else if g.s.town.talk.is_some() { g.s.close_talk(); g.grab(true); } else if g.s.town.journal { g.s.town.journal = false; } else if g.s.camp.book { g.s.camp.book = false; } else if g.s.inv_open { g.s.inv_open = false; g.s.drop_slot(None); g.s.close_chest(); g.grab(true); } else if g.menu.open { if g.menu.controls || g.menu.credits { g.menu.controls = false; g.menu.credits = false; } else { g.close_menu(); } } else { g.menu.open = true; g.grab(false); } }
                    _ if g.menu.open || g.s.dead.is_some() => {}
                    KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4 | KeyCode::Digit5 | KeyCode::Digit6 | KeyCode::Digit7 | KeyCode::Digit8 | KeyCode::Digit9 if g.s.town.talk.is_some() => { g.s.choose(c as usize - KeyCode::Digit1 as usize); if g.s.town.talk.is_none() { g.grab(true); } }
                    _ if g.s.town.talk.is_some() => {}
                    _ if g.menu.is(hud::A_MAP, &name) => { g.s.toggle_map(); g.grab(!g.s.map.open); }
                    _ if g.s.map.open => {}
                    _ if g.menu.is(hud::A_JOURNAL, &name) => { g.s.town.journal = !g.s.town.journal; }
                    _ if g.menu.is(hud::A_QUEST, &name) => { g.s.toggle_book(); }
                    _ if g.menu.is(hud::A_BLADE, &name) && !g.s.inv_open => { let m = g.s.blade_strike(); g.say(m); }
                    _ if g.menu.is(hud::A_POWER, &name) && !g.s.inv_open => { let m = g.s.pouvoir(); g.say(m); }
                    _ if g.menu.is(hud::A_POWER_NEXT, &name) && !g.s.inv_open => { let m = g.s.pouvoir_suivant(); g.say(m); }
                    _ if g.menu.is(hud::A_DROP, &name) && !g.s.inv_open => { let all = g.keys.contains(&KeyCode::ShiftLeft) || g.keys.contains(&KeyCode::ShiftRight); g.s.throw_held(all); }
                    _ if g.menu.is(hud::A_INV, &name) => { let on = !g.s.inv_open; g.s.inv_open = on; if !on { g.s.drop_slot(None); g.s.close_chest(); } g.grab(!on); }
                    _ if g.menu.is(hud::A_LOCK, &name) && !g.s.inv_open => { let m = g.s.verrouiller(); g.say(m.into()); }
                    _ if g.menu.is(hud::A_VIEW, &name) => { g.s.third = !g.s.third; let m = if g.s.third { "Troisième personne" } else { "Première personne" }; g.say(m.into()); }
                    _ if g.menu.is(hud::A_TURN, &name) => { let m = g.s.rotate(); g.say(m); }
                    // T (ou /) ouvre le chat des commandes : /jour, /nuit, /vitesse, /survie, /creatif, /vol… (/aide)
                    // K : l'arbre de compétences de l'explorateur (niveau, points, compétences)
                    KeyCode::KeyK if !g.s.inv_open => { g.s.prog.open = !g.s.prog.open; g.grab(!g.s.prog.open); }
                    KeyCode::KeyT | KeyCode::Slash | KeyCode::NumpadDivide if !g.s.inv_open => { g.s.chat = Some("/".into()); g.keys.clear(); g.held.clear(); }
                    KeyCode::F3 => g.debug = !g.debug,
                    // Outils de développement, seulement avec le panneau F3 ouvert : une créature devant soi, la nuit tout de suite.
                    KeyCode::F6 if g.debug => { let k = g.s.horde.spawned as usize; let n = g.s.debug_spawn(k); g.say(format!("Apparition : {n}")); }
                    KeyCode::F7 if g.debug => { g.s.hour = 22.0; g.say("Nuit".into()); }
                    KeyCode::F5 => { g.save(); g.say("Monde sauvegardé".into()); }
                    KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4 | KeyCode::Digit5 | KeyCode::Digit6 | KeyCode::Digit7 | KeyCode::Digit8 | KeyCode::Digit9 => { let n = c as usize - KeyCode::Digit1 as usize; if g.s.town.journal { g.s.mark_nth(n); } else { g.s.sel = n; } }
                    _ => {}
                } }
                g.keys.insert(c);
            }
            WindowEvent::RedrawRequested => g.frame(),
            _ => {}
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        let Some(g) = self.game.as_mut() else { return };
        if let (true, DeviceEvent::MouseMotion { delta }) = (g.grabbed && !g.s.inv_open && !g.menu.open && g.s.town.talk.is_none() && !g.s.map.open && g.menu.title.is_none(), e) { let k = g.menu.sens(); g.s.player.yaw -= delta.0 * k; g.s.player.pitch = (g.s.player.pitch - delta.1 * k).clamp(-1.5, 1.5); }
    }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) { if let Some(g) = &self.game { g.window.request_redraw(); } }
}
/// Banc d'essai sans fenêtre : charge une scène, joue un scénario, rend quelques images, écrit un BMP.
/// a-living-world --capture sortie.bmp x y z vx vy vz [heure] [rayon] [largeur] [hauteur] [ombre] [scenario]
fn capture(a: &[String]) {
    let n = |i: usize, d: f64| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (eye, look) = ([n(1, -38.5), n(2, 51.4), n(3, 0.5)], [n(4, -20.0), n(5, 52.0), n(6, -30.0)]);
    let (radius, w, h, shadow) = (n(8, 6.0) as i32, n(9, 1280.0) as u32, n(10, 720.0) as u32, n(11, 2048.0) as u32);
    let md = Models::build(); let scene = a.get(12).cloned().unwrap_or_default();
    let mut g = pollster::block_on(gpu::Gpu::new(None, w, h, gpu::Options { shadow, fallback: true, hole: (radius as f32 - 0.6) * 32.0, cascades: if scene == "ultra" || scene.starts_with("aeth_") { gpu::CASCADES_ULTRA } else { gpu::CASCADES }, q: match scene.as_str() { "minimale" => quality(0).2, "basse" => quality(1).2, "eau_ultra" | "plat_reflet" => quality(4).2, _ => gpu::FULL } }, &md));
    let seed = if scene.starts_with("plat") { alw_core::gen::FLAT | 1 } else { SEED }; let mut s = Session::new(seed, &(if scene == "ultra" || scene.starts_with("aeth_") { Preset { radius, ..ULTRA } } else { Preset { radius, lod1: 2.3, lod2: 4.6 } }), 4, [eye[0], eye[1] - 1.62, eye[2]]); s.hour = n(7, 16.4); s.player.fly = true; s.give_kit(); // les captures gardent l'ancien équipement
    let pump = |s: &mut Session, g: &mut gpu::Gpu| loop { let (b, f) = s.sync(); for c in b { g.upload(c); } for k in f { g.forget(k); } if s.world.waiting() == 0 { break; } std::thread::sleep(std::time::Duration::from_millis(5)); };
    let t0 = Instant::now(); pump(&mut s, &mut g); println!("{} chunks chargés en {:.1} s", s.world.loaded(), t0.elapsed().as_secs_f64());
    let f = view::norm([look[0] - eye[0], look[1] - eye[1], look[2] - eye[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
    let none = Input::default(); s.third = scene == "tiers"; s.tick(0.0, none, Actions::default());
    if scene == "tiers" { s.sel = 1; s.tick(0.0, none, Actions::default()); }
    if scene == "bras" { s.sel = 0; for _ in 0..6 { s.tick(1.0 / 60.0, none, Actions { mine: true, place: false, ..Default::default() }); } }
    // Les écrans d'atelier : chacun son décor ; l'atelier de taille avec un tas de pierre posé dans sa case.
    if let Some(a) = scene.strip_prefix("atelier_") { use alw_core::data::Station as St; let st = match a { "etabli" => St::Bench, "enclume" => St::Anvil, "four" | "four_livre" => St::Furnace, "feu" => St::Fire, _ => St::Mason };
        for (id, n) in [("oak_log", 12), ("planks", 24), ("stick", 12), ("stone", 24), ("cobblestone", 24), ("iron_ingot", 8), ("iron_ore", 6), ("coal", 8), ("raw_meat", 4), ("clay", 8), ("sand", 8), ("leather", 4)] { s.add_item(id, n); }
        s.inv_open = true; s.at_station = Some((st, [0, 0, 0])); s.cut_mode = !a.ends_with("_livre"); if a.starts_with("four") { s.cook_in = Some(alw_core::session::Stack::new("iron_ore", Some(6))); s.cook_fuel = Some(alw_core::session::Stack::new("coal", Some(8))); s.cook_t = 1.9; } if a.starts_with("feu") { s.cook_in = Some(alw_core::session::Stack::new("raw_meat", Some(4))); s.cook_fuel = Some(alw_core::session::Stack::new("oak_log", Some(6))); } if st == St::Mason { s.cut_in = Some(alw_core::session::Stack::new(if a == "taille_bois" { "planks" } else { "stone" }, Some(16))); } }
    if scene == "inv" { s.inv_open = true; s.grab_slot(5); s.tick(0.0, none, Actions::default()); }
    // Un onglet du catalogue créatif, par son numéro : « onglet8 » pour les outils.
    if let Some(k) = scene.strip_prefix("onglet").and_then(|k| k.parse::<usize>().ok()) { s.set_creative(true); s.inv_open = true; s.tab = k; s.tick(0.0, none, Actions::default()); }
    // L'arc en main, une flèche encochée : vu par l'archer, ou de l'extérieur.
    // le héros vu de dos et de trois quarts (troisième personne), en armure d'acier : la nouvelle tête et ses casques
    if scene.starts_with("heros_") { s.third = true; if scene == "heros_armure" { for (k, id) in [(0usize, "steel_helmet"), (1, "steel_chestplate"), (2, "steel_leggings"), (3, "steel_boots")] { s.equip[k] = Some(alw_core::session::Stack::new(id, None)); } } s.hour = 10.0; s.tick(0.0, none, Actions::default()); }
    if scene == "arc" || scene == "arc_tiers" { s.inv[0] = Some(alw_core::session::Stack::new("bow", None)); s.sel = 0; s.add_item("arrow", 12); s.third = scene == "arc_tiers"; s.tick(0.0, none, Actions::default()); }
    // La ferme : une bête de chaque, un cheval sellé, un loup apprivoisé assis ; puis le joueur en selle (3e personne).
    if scene == "plat_ferme" || scene == "plat_monte" {
        use alw_core::wild::Kind as K; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear();
        let herd: [(K, f64, f64, f64); 7] = [(K::Cow, -43.5, -22.0, 0.6), (K::Sheep, -41.0, -21.0, -0.4), (K::Sheep, -39.4, -22.6, 2.2), (K::Pig, -37.0, -23.5, -0.9), (K::Chicken, -38.6, -25.0, 1.4), (K::Horse, -45.5, -24.5, 1.2), (K::Wolf, -36.0, -26.0, -1.6)];
        for (k, (kind, x, z, yaw)) in herd.into_iter().enumerate() { s.wild.put(kind, [x, y, z], yaw, false); let c = s.wild.all.last_mut().unwrap(); c.color = k as u8 % 3;
            if k == 2 { c.farm.shorn = 400.0; } if kind == K::Horse { c.farm.tame = true; c.farm.saddle = true; } if kind == K::Wolf { c.farm.tame = true; c.farm.sit = true; } }
        if scene == "plat_monte" { let h = s.wild.all.iter().position(|c| c.kind == K::Horse).unwrap(); s.wild.all[h].p = [s.player.p[0], y, s.player.p[2]]; s.wild.all[h].yaw = s.player.yaw; s.ride = Some(s.wild.all[h].farm.id); s.third = true; }
        s.tick(0.0, none, Actions::default());
    }
    // Les trois robes du cheval, de profil, à l'arrêt.
    // Les cristaux : les quatre blocs en muret, une grappe de pointes devant, vus de près sous un ciel du matin.
    if scene == "plat_cristaux" {
        let y = alw_core::gen::FLAT_Y; let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); let mut e = Vec::new();
        for (k, n) in ["crystal_violet", "crystal_blue", "crystal_pink", "crystal_white"].iter().enumerate() { let x0 = -44 + k as i32 * 2; for dx in 0..2 { for dy in 1..=3 { e.push((x0 + dx, y + dy, -27, id(n))); } } }
        for (x, n) in [(-44, "crystal_violet_point_up_2"), (-42, "crystal_blue_point_up_1"), (-40, "crystal_pink_point_up_2"), (-38, "crystal_white_point_up_0")] { e.push((x, y + 1, -25, id(n))); }
        s.world.edit_many(&e); pump(&mut s, &mut g); let t = Instant::now(); while t.elapsed().as_secs_f64() < 2.0 { pump(&mut s, &mut g); std::thread::sleep(std::time::Duration::from_millis(40)); }
        s.sel = 8; s.third = false; s.player.p = [-40.0, y as f64 + 1.0, -20.5]; let e0 = s.player.eye(); let d = view::norm([-40.0 - e0[0], y as f64 + 2.2 - e0[1], -27.0 - e0[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.tick(0.0, none, Actions::default());
    }
    if scene == "plat_chevaux" {
        use alw_core::wild::Kind as K; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); s.sel = 8;
        for v in 0..3u8 { s.wild.put(K::Horse, [-44.0 + v as f64 * 3.2, y, -24.0 + (v as f64 - 1.0).abs() * 1.2], std::f64::consts::FRAC_PI_2 * if v == 1 { -1.0 } else { 1.0 }, false); let c = s.wild.all.last_mut().unwrap(); c.color = v; c.farm.tame = true; c.farm.sit = true; }
        s.tick(0.0, none, Actions::default()); let e = [-40.8, y + 1.7, -32.0]; s.eye = e; s.look = view::norm([-40.8 - e[0], y + 0.9 - e[1], -24.0 - e[2]]);
    }
    // Au galop : le cheval (ou le grand loup sellé) lancé à fond, vu de côté, en pleine foulée.
    if scene == "plat_galop" || scene == "plat_loup" {
        use alw_core::wild::Kind as K; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); let kind = if scene == "plat_galop" { K::Horse } else { K::Wolf };
        s.wild.put(kind, [s.player.p[0], y, s.player.p[2]], 0.0, false); { let c = s.wild.all.last_mut().unwrap(); c.farm.tame = true; c.farm.saddle = true; c.color = 1; }
        s.player.yaw = 0.0; s.ride = Some(s.wild.all[0].farm.id); s.third = true; s.sel = 8;
        for _ in 0..47 { s.tick(1.0 / 30.0, Input { z: 1.0, sprint: true, ..none }, Actions::default()); } pump(&mut s, &mut g);
        let p = s.wild.all[0].p; let e = [p[0] + 6.5, p[1] + 1.6, p[2] - 1.0]; s.eye = e; s.look = view::norm([p[0] - e[0], p[1] + 1.0 - e[1], p[2] + 0.4 - e[2]]);
    }
    // En selle, en plein saut : le cavalier regarde de côté, son corps reste dans l'axe de la monture.
    if scene == "plat_saut" || scene == "plat_saut_loup" {
        use alw_core::wild::Kind as K; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); let kind = if scene == "plat_saut" { K::Horse } else { K::Wolf };
        s.wild.put(kind, [s.player.p[0], y, s.player.p[2]], 0.0, false); { let c = s.wild.all.last_mut().unwrap(); c.farm.tame = true; c.farm.saddle = true; c.color = 1; }
        s.player.yaw = 0.0; s.ride = Some(s.wild.all[0].farm.id); s.third = true; s.sel = 8;
        for _ in 0..40 { s.tick(1.0 / 30.0, Input { z: 1.0, sprint: true, ..none }, Actions::default()); }
        for _ in 0..9 { s.tick(1.0 / 30.0, Input { z: 1.0, sprint: true, jump: true, ..none }, Actions::default()); }
        s.player.yaw = 1.3; s.tick(0.0, none, Actions::default()); pump(&mut s, &mut g);
        let p = s.wild.all[0].p; println!("{scene} : monture à {:.2} au-dessus du sol, cap {:.2}", p[1] - y, s.wild.all[0].yaw);
        let e = [p[0] + 6.0, y + 1.6, p[2] + 2.5]; s.eye = e; s.look = view::norm([p[0] - e[0], p[1] + 1.0 - e[1], p[2] - e[2]]);
    }
    // La faune et les créatures d'une grotte, rangées devant soi dans une salle karstique, éclairées par deux lanternes.
    if scene == "faune_grotte" || scene == "creatures_grotte" {
        use alw_core::wild::Kind as K; use alw_core::player::Voxels; use alw_core::blocks::{is_solid, B};
        pump(&mut s, &mut g); let m = s.goto_hall(Some("karst")); println!("{scene} : {m}"); s.third = false; s.sel = 8; pump(&mut s, &mut g);
        for _ in 0..30 { s.tick(0.1, none, Actions::default()); } s.wild.all.clear(); s.horde.foes.clear();
        // on se tourne vers le cœur de la salle
        let p = s.player.p; let hl = alw_core::gen::WorldGen::new(SEED).nearest_hall_of(p[0], p[2], 2, Some(alw_core::karst::Under::Karst)).expect("la salle");
        let yaw = (hl.x - p[0]).atan2(hl.z - p[2]); s.player.yaw = yaw; s.player.pitch = -0.12; let (fx, fz) = (yaw.sin(), yaw.cos()); let e = s.player.eye();
        let at = |d: f64, side: f64| [p[0] + fx * d + fz * side, p[2] + fz * d - fx * side];
        let floor = |s: &Session, q: [f64; 2]| { let mut y = p[1].floor() as i32 + 4; while y > 2 && !s.world.get(q[0].floor() as i32, y - 1, q[1].floor() as i32).is_some_and(is_solid) { y -= 1; } y as f64 };
        for side in [-2.0, 2.0] { let q = at(3.0, side); let y = floor(&s, q); s.world.edit(q[0].floor() as i32, y as i32, q[1].floor() as i32, B::LANTERN); }
        if scene == "faune_grotte" {
            for (d, side, up, turn) in [(3.0, -0.8, 0.3, 0.6), (4.0, 0.9, 0.8, -1.2), (5.5, -1.8, 1.2, 2.2), (6.5, 1.6, 0.2, 1.4), (8.0, 0.0, 1.6, -0.4)] { let q = at(d, side);
                s.wild.put(K::Bat, [q[0], e[1] + up, q[1]], yaw + turn, true); let c = s.wild.all.last_mut().unwrap(); c.phase = d * 1.7; }
            let q = at(2.5, 0.6); let y = floor(&s, q); s.wild.put(K::Lizard, [q[0], y, q[1]], yaw + 1.2, false);
            let q = at(2.2, -0.5); let y = floor(&s, q); s.wild.put(K::Glowbug, [q[0], y, q[1]], yaw + 2.0, false);
        } else {
            use alw_core::hostile as h;
            for (id, d, side, turn) in [("araignee", 3.2, -1.6, 2.6), ("golem", 5.5, 0.0, 3.14), ("magma", 3.6, 1.7, -2.6), ("golem", 6.0, 2.6, 2.8)] { let q = at(d, side); let y = floor(&s, q);
                let k = s.horde.put(h::species(id).unwrap(), [q[0], y, q[1]], yaw + turn, false); if d < 5.8 { s.horde.foes[k].state = h::Ai::Repos; } }
            let q = at(2.4, 0.3); let y = floor(&s, q); s.wild.put(K::Glowbug, [q[0], y, q[1]], yaw + 2.0, false);
            let q = at(4.0, -3.0); let y = floor(&s, q); s.world.edit(q[0].floor() as i32, y as i32, q[1].floor() as i32, B::COBWEB);
            let q = at(4.4, 1.2); let y = floor(&s, q); s.horde.embers.push(([q[0], y, q[1]], 4.0));
        }
        pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); println!("{scene} : {} bêtes, {} créatures", s.wild.all.len(), s.horde.foes.len());
    }
    // Les créatures des profondeurs alignées en plein jour sur le monde plat : pour les voir de près, sans relief qui les cache.
    if scene == "plat_creatures" {
        use alw_core::wild::Kind as K; use alw_core::hostile as h; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.yaw = 0.0; s.player.pitch = -0.2;
        let p = s.player.p;
        for (id, dx, dz, turn, awake) in [("araignee", -3.2, 5.0, 2.7, true), ("golem", -1.0, 6.5, 3.0, true), ("golem", 1.6, 7.0, 3.3, false), ("magma", 3.4, 5.0, -2.7, true)] {
            let k = s.horde.put(h::species(id).unwrap(), [p[0] + dx, y, p[2] + dz], turn, false); if awake { s.horde.foes[k].state = h::Ai::Repos; } }
        s.horde.embers.push(([p[0] + 2.6, y, p[2] + 3.6], 4.0)); s.wild.put(K::Glowbug, [p[0] - 0.7, y, p[2] + 2.6], 2.2, false); s.wild.put(K::Glowbug, [p[0] + 0.8, y, p[2] + 3.0], -2.0, false);
        for (dx, up, dz, turn, ph) in [(-1.8, 2.4, 4.0, 1.0, 0.6), (0.6, 2.9, 5.0, -1.4, 2.0), (2.2, 2.2, 4.2, 2.4, 3.4)] { s.wild.put(K::Bat, [p[0] + dx, y + up, p[2] + dz], turn, true); s.wild.all.last_mut().unwrap().phase = ph; }
        let cell = [(p[0] - 2.0).floor() as i32, y as i32, (p[2] + 3.4).floor() as i32]; s.world.edit(cell[0], cell[1], cell[2], alw_core::blocks::B::COBWEB);
        pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Les monstres de surface alignés en plein jour sur le monde plat : sylvain (à l'affût et éveillé), noyé, archer qui vise, fantôme, ver dressé, harpies.
    if scene == "plat_surface" {
        use alw_core::hostile as h; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.yaw = 0.0; s.player.pitch = -0.05; s.set_creative(true);
        let p = s.player.p;
        for (id, dx, up, dz, turn, pose) in [("sylvain", -5.0, 0.0, 7.5, 2.9, 0), ("sylvain", -3.0, 0.0, 8.0, 3.1, 1), ("noye", -1.3, 0.0, 5.5, 3.0, 2), ("archer", 0.4, 0.0, 6.5, 3.1, 3), ("fantome", 2.0, 0.5, 5.5, -2.9, 2), ("ver", 4.2, 0.0, 7.5, 3.1, 4), ("harpie", -1.5, 4.0, 8.0, 2.6, 2), ("harpie", 2.5, 3.2, 7.0, -2.6, 5)] {
            let k = s.horde.put(h::species(id).unwrap(), [p[0] + dx, y + up, p[2] + dz], turn, false); let f = &mut s.horde.foes[k];
            match pose { 0 => {} 1 | 2 => f.state = h::Ai::Repos, 3 => { f.state = h::Ai::Combat; f.wind = 0.4; } 4 => f.up = 1.5, _ => f.air = true } f.phase = dx; }
        s.horde.shots.push(([p[0] + 0.6, y + 1.3, p[2] + 4.0], [0.0, 0.5, -18.0], 0.0, 0.0, ""));
        pump(&mut s, &mut g);
    }
    // Le bestiaire des brigands aligné sur le monde plat, de nuit tombante : un rôdeur, l'errant au repos, l'archer qui vise, l'épéiste bouclier levé,
    // le chef de guerre qui lève sa grande hache, et le cavalier au galop, vu de profil.
    if scene == "plat_brigands" {
        use alw_core::hostile as h; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.yaw = 0.0; s.player.pitch = -0.08; s.set_creative(true);
        let p = s.player.p;
        for (id, dx, dz, turn, pose) in [("rodeur", -5.2, 7.2, 2.7, 0), ("brigand", -3.4, 6.0, 2.8, 0), ("brigand_archer", -1.7, 7.0, 3.0, 1), ("brigand_epeiste", 0.0, 5.6, 3.1, 2), ("brigand_chef", 1.9, 6.6, -3.0, 3), ("brigand_cavalier", 0.6, 10.5, 1.57, 4)] {
            let k = s.horde.put(h::species(id).unwrap(), [p[0] + dx, y, p[2] + dz], turn, false); let f = &mut s.horde.foes[k]; f.kept = true;
            match pose { 0 => f.state = h::Ai::Repos, 1 => { f.state = h::Ai::Combat; f.wind = 0.5; } 2 => { f.state = h::Ai::Combat; f.guard = 1.0; } 3 => { f.state = h::Ai::Combat; f.wind = 0.45; } _ => { f.state = h::Ai::Patrouille; f.speed = 9.0; f.phase = 1.2; } } }
        pump(&mut s, &mut g);
    }
    // Le combat de boss : le chef de guerre face à soi, sa hache levée très haut pour la frappe écrasante (il rougeoie : il faut
    // rouler), sa garde déjà entamée par deux parades ; la barre du boss en haut de l'écran.
    if scene == "plat_boss" {
        use alw_core::hostile as h; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 2; s.player.yaw = 0.0; s.player.pitch = 0.12; s.player.fly = false;
        s.equip[5] = Some(alw_core::session::Stack::new("iron_shield", None)); let p = s.player.p;
        let k = s.horde.put(h::species("brigand_chef").unwrap(), [p[0] + 0.3, y, p[2] + 3.2], 3.05, false); let f = &mut s.horde.foes[k];
        f.kept = true; f.alert = 1.0; f.seen = Some(p); f.state = h::Ai::Combat; f.mv = h::MV_ECRASE; f.wind = h::WIND_ECRASE; f.posture = 60.0; f.hp = f.max * 0.8;
        pump(&mut s, &mut g);
    }
    // Le cavalier d'élite qui se cabre, de trois quarts : le cheval dressé, les antérieurs battant l'air (il rougeoie : il faut rouler).
    if scene == "plat_cavalier" {
        use alw_core::hostile as h; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 2; s.player.yaw = 0.0; s.player.pitch = 0.18; s.player.fly = false;
        s.equip[5] = Some(alw_core::session::Stack::new("iron_shield", None)); let p = s.player.p;
        let k = s.horde.put(h::species("brigand_cavalier").unwrap(), [p[0] + 1.2, y, p[2] + 5.5], -2.3, false); let f = &mut s.horde.foes[k];
        f.kept = true; f.alert = 1.0; f.seen = Some(p); f.state = h::Ai::Poursuite; f.mv = h::MV_CABRE; f.wind = 0.75; f.posture = 30.0;
        pump(&mut s, &mut g);
    }
    // Les gardiens des lieux : le capitaine squelette qui bande son arc pour le tir chargé, et le gardien de la crypte qui lève le poing.
    if scene == "plat_gardiens" {
        use alw_core::hostile as h; let y = alw_core::gen::FLAT_Y as f64 + 1.0; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 2; s.player.yaw = 0.0; s.player.pitch = 0.1; s.player.fly = false;
        let p = s.player.p;
        for (id, dx, dz, turn, mv, wind) in [("capitaine", -1.8, 6.5, 2.9, h::MV_TIR, h::WIND_TIR + 0.5), ("gardien", 1.6, 4.8, -2.9, h::MV_ECRASE, h::WIND_ECRASE)] {
            let k = s.horde.put(h::species(id).unwrap(), [p[0] + dx, y, p[2] + dz], turn, false); let f = &mut s.horde.foes[k]; f.kept = true; f.alert = 1.0; f.seen = Some(p); f.state = h::Ai::Combat; f.mv = mv; f.wind = wind; }
        pump(&mut s, &mut g);
    }
    // L'arbre de compétences ouvert : un explorateur de niveau 14, qui a déjà pris quelques rangs et a des points à dépenser.
    if scene == "plat_competences" {
        s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.set_creative(false); s.prog.xp = (1..=13).map(alw_core::niveaux::need).sum::<f64>() + 70.0;
        for (id, r) in [("foulee", 2), ("nage", 1), ("frappe", 3), ("souffle", 1)] { if let Some(i) = alw_core::niveaux::SKILLS.iter().position(|k| k.id == id) { s.prog.ranks[i] = r; } }
        s.prog.open = true; pump(&mut s, &mut g);
    }
    // Les mécanismes des donjons, en vitrine sur le monde plat : un mur de pierre avec son levier et sa grille, une dalle à
    // pression et son bloc à pousser, des pics sortis et rentrés, un lance-fléchettes, une bande de sol friable.
    // Le lance-fléchettes de près : deux blocs dans un mur, à hauteur d'yeux, l'un de face, l'autre en coin.
    if scene == "plat_flechettes" {
        let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); let p = s.player.p; let (x, y, z) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32 + 3);
        s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.player.yaw = 0.25; s.player.pitch = 0.05; s.sel = 8;
        let mut e = Vec::new(); for dx in -3..=3 { for dy in 0..3 { e.push((x + dx, y + dy, z, id("stone_bricks"))); } } e.push((x, y + 1, z, id("dart_trap"))); e.push((x + 2, y + 1, z - 1, id("dart_trap"))); e.push((x + 2, y, z - 1, id("stone_bricks")));
        s.world.edit_many(&e); pump(&mut s, &mut g);
    }
    // Le Sanctuaire englouti, bâti sur le monde plat : la ruine de l'entrée, la salle de l'eau noire, les trois leviers, le
    // couloir des pièges, la nef, la chambre de l'idole.
    if let Some(vw) = scene.strip_prefix("plat_sanctuaire") {
        use alw_core::sanctuaire::DEPTH; let o = [-41, alw_core::gen::FLAT_Y, -24]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = false; s.set_creative(false);
        s.build_sanctuary(o); pump(&mut s, &mut g); let f = (o[1] - DEPTH) as f64;
        let (u, v, w, look) = match vw { "_entree" => (1.5, DEPTH as f64 + 1.0, -25.5, [0.0, -3.0, 10.0]), "_eau" => (0.5, 1.0, 2.6, [0.0, -1.2, 10.0]), "_hall" => (0.5, 1.0, 11.4, [0.0, 1.0, -10.0]), "_leviers" => (-13.5, 1.0, 7.5, [-10.0, 0.4, 0.0]),
            "_pieges" => (-9.5, 1.0, 21.5, [10.0, -0.9, 0.0]), "_nef" => (21.5, 6.0, 17.5, [-8.0, -4.2, 8.5]), "_secrete" => (12.5, 6.0, 17.5, [-10.0, -1.0, 0.3]), _ => (17.5, 1.0, -2.2, [0.0, -0.9, -6.0]) };
        s.player.p = [o[0] as f64 + u, f + v, o[2] as f64 + w]; let d = view::norm(look); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p[0] = p[0]; s.player.p[2] = p[2]; s.player.yaw = y; s.player.pitch = pi; }
        // le pan de mur a pivoté sous la dalle : on fait un pas dans l'ouverture, et l'on regarde la salle secrète
        if vw == "_secrete" { s.player.p = [o[0] as f64 + 11.7, f + 6.0, o[2] as f64 + 17.0]; let d = view::norm([-5.0, -1.3, 0.4]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin();
            for _ in 0..10 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p[0] = p[0]; s.player.p[2] = p[2]; s.player.yaw = y; s.player.pitch = pi; } println!("salle secrète : {:?}", s.notes); }
        // les pics de la première rangée, sortis
        if vw == "_pieges" { let up = |s: &Session| alw_core::player::Voxels::get(&s.world, o[0] - 7, o[1] - DEPTH + 1, o[2] + 21) == alw_core::blocks::by_name("spikes"); for _ in 0..400 { if up(&s) { break; } let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; } }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Les ruines englouties, un donjon assemblé : la ruine du puits en surface, puis une salle de chaque sorte (la première graine
    // dont le plan la contient).
    if let Some(vw) = scene.strip_prefix("plat_ruines_") {
        use alw_core::{donjons::{layout, Kind}, sanctuaire::DEPTH}; let o = [-41, alw_core::gen::FLAT_Y, -24]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = false; s.set_creative(false);
        let kind = match vw { "leviers" => Kind::Leviers, "dalles" => Kind::Dalles, "pics" => Kind::Pics, "nef" => Kind::Nef, "epreuve" => Kind::Epreuve, "tresor" => Kind::Tresor, "gardien" => Kind::Gardien, "labyrinthe" => Kind::Labyrinthe, "inondee" => Kind::Inondee, "fleches" => Kind::Fleches, "secrete" => Kind::Secrete, "descente" => Kind::Descente, _ => Kind::Entree };
        let seed = (0..500u32).find(|&k| layout(k).rooms.iter().any(|r| r.kind == kind)).unwrap_or(0); let (l, _) = s.build_dungeon(o, seed); pump(&mut s, &mut g);
        let r = *l.rooms.iter().find(|r| r.kind == kind).unwrap(); let f = (o[1] - DEPTH) as f64;
        let (eye, look) = if vw == "entree" { (r.at([-4, DEPTH + 2, 18]), r.at([-4, DEPTH + 4, 7])) } else if vw == "hall" { (r.at([4, 1, -4]), r.at([-4, 10, 4])) } else if kind == Kind::Nef { (r.at([0, 1, -4]), r.at([1, 7, 5])) } else if kind == Kind::Descente { (r.at([3, 1, 2]), r.at([-5, 8, 1])) } else if kind == Kind::Inondee { (r.at([-4, 2, -5]), r.at([2, -2, 2])) } else if kind == Kind::Labyrinthe { (r.at([0, 1, -5]), r.at([0, 1, -1])) } else { (r.at([0, 1, -5]), r.at([0, 1, 3])) };
        s.player.p = [o[0] as f64 + eye[0] as f64 + 0.5, f + eye[1] as f64, o[2] as f64 + eye[2] as f64 + 0.5]; let d = view::norm([(look[0] - eye[0]) as f64, (look[1] - eye[1]) as f64 - 1.2, (look[2] - eye[2]) as f64]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin();
        for _ in 0..30 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p[0] = p[0]; s.player.p[2] = p[2]; s.player.yaw = y; s.player.pitch = pi; }
        println!("ruines {vw} : graine {seed}, {:?}", l.rooms.iter().map(|r| r.kind.name()).collect::<Vec<_>>()); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // L'architecture ancestrale, pièce par pièce, au jour : colonne, statue, sarcophage, bas-reliefs, linteau, urne, autel, brasier.
    if scene == "plat_ancestral" {
        let y = alw_core::gen::FLAT_Y + 1; let (x0, z0) = (-46, -31); let id = |n: &str| alw_core::blocks::by_name(n).unwrap(); let mut e = Vec::new();
        e.push((x0, y, z0, id("column_base"))); for k in 1..4 { e.push((x0, y + k, z0, id("column_shaft"))); } e.push((x0, y + 4, z0, id("column_capital")));
        e.push((x0 + 2, y, z0, id("statue_base"))); e.push((x0 + 2, y + 1, z0, id("statue_top"))); e.push((x0 + 4, y, z0, id("tomb_head"))); e.push((x0 + 5, y, z0, id("tomb_foot")));
        for k in 0..3 { e.push((x0 + 7 + k, y + 1, z0 + 1, id("wall_relief"))); e.push((x0 + 7 + k, y, z0 + 1, id("stone_bricks"))); e.push((x0 + 7 + k, y + 2, z0 + 1, id("lintel"))); }
        e.push((x0 + 11, y, z0, id("funeral_urn"))); e.push((x0 + 12, y, z0, id("altar"))); e.push((x0 + 13, y, z0, id("brazier_stand")));
        s.world.edit_many(&e); s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.player.fly = true;
        s.player.p = [x0 as f64 + 6.5, y as f64 + 0.6, z0 as f64 - 6.5]; s.player.yaw = 0.0; s.player.pitch = -0.12; pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La Grotte du Roi noyé : l'esplanade, le puits et son escalier, la caverne et son lac, le temple et ses chaînes, la
    // citerne, la paroi, un roi de pierre.
    if let Some(vw) = scene.strip_prefix("plat_grotte_") {
        use alw_core::grotte::DEPTH; let o = [-41, alw_core::gen::FLAT_Y, -24]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false);
        s.build_grotto(o); pump(&mut s, &mut g); let f = o[1] - DEPTH;
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "esplanade" => ([0.5, DEPTH as f64 + 2.0, -19.5], [0.5, DEPTH as f64 + 2.0, 8.5]), "puits" => ([0.5, DEPTH as f64 + 2.0, -4.5], [0.5, 1.0, 3.0]),
            "caverne" => ([5.5, 13.0, 0.5], [0.5, 3.0, 18.5]), "temple" => ([0.5, 1.0, 5.5], [0.5, 4.5, 13.5]), "citerne" => ([-25.5, 1.0, -0.5], [-25.0, -6.0, 3.5]),
            "paroi" => ([17.5, 2.0, 5.5], [26.5, 9.0, 11.5]), _ => ([-15.5, 1.0, 15.5], [-20.0, 3.0, 18.5]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let d = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin();
        for _ in 0..30 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le Temple du Soleil : la pyramide, son portail, la salle et le rayon, un sceau embrasé, le sommet et l'oculus.
    if let Some(vw) = scene.strip_prefix("plat_soleil_") {
        let o = [-41, alw_core::gen::FLAT_Y, -10]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 12.0;
        s.build_sun_temple(o); pump(&mut s, &mut g);
        if vw == "sceau" { for k in [0usize, 1] { let q = alw_core::soleil::MIRRORS[k].0; s.turn_statue_at([o[0] + q[0], o[1] + q[1], o[2] + q[2]]); } }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "pyramide" => ([-30.5, 22.0, -40.5], [0.5, 6.0, 0.5]), "portail" => ([0.5, 1.0, -30.5], [0.5, 5.0, -17.5]),
            "salle" => ([-8.5, 2.0, -9.5], [3.5, 1.0, 2.5]), "sceau" => ([-2.5, 2.0, -9.5], [10.5, 1.0, -4.5]), _ => ([6.5, 16.0, -6.5], [0.5, 10.0, 0.5]) };
        s.player.p = [o[0] as f64 + eye[0], o[1] as f64 + eye[1], o[2] as f64 + eye[2]]; let d = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Les Catacombes des Rois : l'allée et le mausolée, l'ossuaire, la crypte et ses rois, la porte des morts, le tombeau.
    if let Some(vw) = scene.strip_prefix("plat_catacombes_") {
        use alw_core::catacombes::DEPTH; let o = [-41, alw_core::gen::FLAT_Y, -10]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 12.0;
        s.build_catacombs(o); pump(&mut s, &mut g); let f = o[1] - DEPTH; let d = DEPTH as f64;
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "allee" => ([0.5, d + 3.0, -40.5], [0.5, d + 4.0, -6.0]), "mausolee" => ([8.5, d + 1.0, -15.5], [0.5, d + 4.0, -6.5]),
            "ossuaire" => ([-3.5, 1.0, 13.5], [-14.0, 2.0, 14.0]), "crypte" => ([0.5, 3.0, -24.5], [0.5, 2.0, -33.0]), "porte" => ([0.5, 1.0, 13.5], [0.5, 2.5, 19.5]), _ => ([0.5, 1.0, 22.5], [0.5, 2.0, 36.5]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La Forge sous la lave : l'atelier et sa cheminée, la grande forge et son fleuve de lave, le pont levé, le monte-charge, la coulée.
    if let Some(vw) = scene.strip_prefix("plat_forge_") {
        use alw_core::forge::DEPTH; let o = [-41, alw_core::gen::FLAT_Y, -10]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 12.0;
        s.build_forge(o); pump(&mut s, &mut g); let f = o[1] - DEPTH; let d = DEPTH as f64;
        if vw == "pont" { s.player.p = [o[0] as f64 + 6.5, f as f64 + 2.0, o[2] as f64 + 3.5]; let q = alw_core::forge::BLOCK; let (a, b) = ([o[0] + q[0], f + q[1], o[2] + q[2]], [o[0] + 3, f + 1, o[2] + 8]); s.world.edit(a[0], a[1], a[2], 0); s.world.edit(b[0], b[1], b[2], alw_core::blocks::by_name("push_block").unwrap_or(0)); for _ in 0..240 { s.tick(1.0 / 60.0, none, Actions::default()); } }
        if vw == "monte" { s.player.p = [o[0] as f64 + 2.5, f as f64 + 3.0, o[2] as f64 + 16.5]; let q = alw_core::forge::BLOCK; s.world.edit(o[0] + q[0], f + q[1], o[2] + q[2], 0); let t = alw_core::forge::TRAY; s.world.edit(o[0] + t[0], f + 1, o[2] + t[2], alw_core::blocks::by_name("push_block").unwrap_or(0)); for _ in 0..300 { s.tick(1.0 / 60.0, none, Actions::default()); } }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "atelier" => ([-14.5, d + 3.0, -37.5], [1.0, d + 6.0, -18.0]), "salle" => ([0.5, 9.0, 1.5], [0.5, 3.0, 22.0]), "fournaise" => ([0.5, 1.5, 30.5], [0.5, 2.5, 37.5]), "pont" => ([6.5, 2.0, 3.5], [0.5, 0.0, 14.0]),
            "monte" => ([1.5, 3.0, 15.5], [12.0, 6.0, 21.0]), _ => ([-6.5, 3.0, 26.5], [-11.5, -2.0, 21.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le Temple de glace : la façade et ses tours, la nef et ses bassins gelés, un bassin, l'estrade, le Cœur de l'Hiver.
    if let Some(vw) = scene.strip_prefix("plat_glace_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_ice_temple(o); pump(&mut s, &mut g); let f = o[1] + 1;
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "facade" => ([-16.5, 4.0, -34.5], [0.0, 8.0, -7.0]), "nef" => ([0.5, 6.0, -5.5], [0.5, 1.0, 14.0]), "bassin" => ([-12.5, 4.0, -2.5], [-12.5, -1.0, 5.0]),
            "estrade" => ([3.5, 2.0, 1.5], [0.5, 2.0, 11.0]), "reine" => ([2.5, 1.0, 22.5], [0.5, 3.0, 27.0]), _ => ([0.5, 2.0, 22.5], [0.5, 2.0, 32.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La Tour de l'Horloge : la tour dans sa cour, la façade et son horloge arrêtée, les rouages, le cadran, le balancier, le beffroi.
    if let Some(vw) = scene.strip_prefix("plat_horloge_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_clock_tower(o); pump(&mut s, &mut g); let f = o[1] + 1;
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "tour" => ([-26.5, 8.0, -44.5], [0.5, 26.0, 0.5]), "facade" => ([5.5, 3.0, -31.5], [0.5, 15.0, -9.0]), "rouages" => ([0.5, 1.5, -8.0], [0.5, 4.0, -3.0]),
            "cadran" => ([2.5, 10.0, 3.5], [0.5, 15.0, -8.0]), "balancier" => ([-5.5, 26.5, 7.5], [0.5, 27.0, 1.0]), _ => ([5.5, 37.5, -6.5], [0.5, 41.5, 3.0]) }; // le beffroi : on voit la cloche, haut au-dessus du plancher
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // L'Observatoire céleste : le palais dans sa cour, la rotonde des étoiles, le planétaire, la coupole et l'Astronome.
    if let Some(vw) = scene.strip_prefix("plat_observatoire_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_observatory(o); pump(&mut s, &mut g); let f = o[1] + 1;
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "cour" => ([-19.5, 6.0, -38.5], [0.5, 7.0, -4.0]), "rotonde" => ([5.5, 1.5, -14.0], [0.5, 4.5, -8.0]),
            "planetaire" => ([-5.5, 2.0, -1.5], [0.5, 0.5, 6.0]), _ => ([4.5, 9.5, -4.5], [0.0, 12.0, -11.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La Serre empoisonnée : la serre dans son jardin, la salle des spores, la nef et sa liane, la canopée et le pont de ronces, la Mère-Racine.
    if let Some(vw) = scene.strip_prefix("plat_serre_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_greenhouse(o); pump(&mut s, &mut g); let f = o[1] + 1;
        // la liane et le pont, tout poussés, pour qu'on les voie
        if vw == "nef" || vw == "canopee" { let k = s.mech.dials.iter().position(|d| d.name.ends_with("liane")).unwrap(); let n = s.mech.dials[k].n - 1; s.dial_set(k, n, false); s.mech.dials[k].auto = 0.0; }
        if vw == "canopee" { let k = s.mech.dials.iter().position(|d| d.name.ends_with("pont")).unwrap(); let n = s.mech.dials[k].n - 1; s.dial_set(k, n, false); s.mech.dials[k].auto = 0.0; }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "jardin" => ([-21.5, 7.0, -36.5], [0.5, 9.0, 0.0]), "spores" => ([0.5, 1.5, -14.5], [1.0, 4.0, -8.0]),
            "nef" => ([6.5, 3.0, -3.5], [0.0, 6.0, 7.0]), "canopee" => ([-3.5, 15.0, 14.5], [-6.0, 12.0, -3.0]), _ => ([5.5, 13.5, -5.5], [0.5, 14.0, -11.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // L'Épave du navire-fantôme : le galion sur la grève, la cale à marée haute, l'entrepont des canons, la grand-voile déployée, le Capitaine.
    if let Some(vw) = scene.strip_prefix("plat_epave_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        // une mer autour du banc de sable (le monde plat des captures n'en a pas)
        { let w = alw_core::blocks::B::WATER; let mut e = Vec::new(); for x in -60..=60 { for z in -75..=75 { for y in o[1] - 4..=o[1] { e.push((o[0] + x, y, o[2] + z, if y == o[1] { 0 } else { w })); } } } s.world.edit_many(&e); }
        s.build_wreck(o); pump(&mut s, &mut g); let f = o[1] + 1;
        // la marée haute pour la cale ; la voile déployée pour le pont
        if vw == "cale" { if let Some(t) = s.mech.tides.last_mut() { t.high = 1.0; } for _ in 0..120 { s.tick(1.0 / 60.0, none, Actions::default()); } }
        if vw == "voile" { let k = s.mech.dials.iter().position(|d| d.name.ends_with("voile")).unwrap(); s.dial_set(k, 1, false); }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "greve" => ([-36.5, 9.0, -14.5], [0.5, 12.0, 0.0]), "poupe" => ([24.5, 12.0, 40.5], [0.5, 13.0, 10.0]), "cale" => ([-5.5, 4.6, -12.5], [1.0, 3.0, 2.0]),
            "canons" => ([0.5, 6.5, 9.5], [0.5, 6.5, -8.0]), "voile" => ([-9.5, 15.0, -11.5], [0.5, 15.0, 2.0]), _ => ([4.5, 10.5, 13.5], [0.5, 10.5, 18.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La Mine des nains : la porte et son chevalement, la gare et son gouffre, le wagonnet sur le pont, les marteaux-pilons, la porte runique, le Golem.
    if let Some(vw) = scene.strip_prefix("plat_mine_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_dwarf_mine(o); pump(&mut s, &mut g); let f = o[1] + 1; let d = -(alw_core::mine::DEPTH as f64);
        // les marteaux arrêtés à trois hauteurs ; le wagonnet au milieu du pont ; le Golem debout devant son trône
        for k in 0..3 { if let Some(i) = s.mech.dials.iter().position(|dl| dl.name.ends_with(&format!("marteau{k}"))) { s.mech.dials[i].auto = 0.0; s.dial_set(i, [0u8, 1, 2][k], false); } }
        if vw == "pont" { let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); let (st, c) = (alw_core::mine::STATION, [10, 1, -2]); s.world.edit_many(&[(o[0] + st[0], o[1] - alw_core::mine::DEPTH + st[1], o[2] + st[2], id("rail_z")), (o[0] + c[0], o[1] - alw_core::mine::DEPTH + c[1], o[2] + c[2], id("minecart"))]); }
        if vw == "trone" { let sp = alw_core::hostile::species("golem_minerai").unwrap_or(0); let b = alw_core::mine::BOSS_AT; let i = s.horde.put(sp, [o[0] as f64 + b[0], o[1] as f64 - alw_core::mine::DEPTH as f64 + b[1], o[2] as f64 + b[2]], std::f64::consts::PI, true); s.horde.foes[i].kept = true; }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "porte" => ([-15.5, 5.0, -47.5], [3.0, 6.0, -29.0]), "gare" => ([16.5, d + 5.0, -16.5], [-3.0, d + 0.5, 3.0]), "pont" => ([12.5, d + 2.5, -10.5], [9.0, d + 1.0, 8.0]),
            "marteaux" => ([0.5, d + 1.0, 9.5], [0.0, d + 2.5, 20.0]), "runes" => ([6.0, d + 1.0, 20.5], [-2.0, d + 3.5, 24.5]), _ => ([-1.5, d + 2.0, 26.5], [0.5, d + 3.0, 31.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le mobilier des civilisations : une pièce du désert, une du port, une longue maison du Nord, une chambre médiévale, meublées
    // chacune des pièces de sa civilisation. Le toit est ouvert, la lumière vient d'en haut et des lampes.
    if let Some(vw) = scene.strip_prefix("plat_civ_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.sel = 8; s.set_creative(true); s.hour = 11.0; s.third = false; s.player.fly = true;
        let y0 = o[1] + 1; let mut e: Vec<(i32, i32, i32, u16)> = Vec::new();
        let mut put = |u: i32, v: i32, w: i32, n: &str| { if let Some(b) = alw_core::blocks::by_name(n) { e.push((o[0] + u, y0 + v, o[2] + w, b)); } };
        let (floor, wall) = match vw { "desert" => ("sandstone", "plaster_ochre"), "port" => ("spruce_planks", "fieldstone"), "nord" => ("spruce_planks", "spruce_log"), _ => ("parquet", "plaster") };
        for u in -4..=4i32 { for w in -4..=4i32 { put(u, -1, w, floor); if u.abs() == 4 || w == 4 { for v in 0..=3 { put(u, v, w, wall); } } } }
        match vw {
            "desert" => { for u in -3..=3 { put(u, 0, 3, "sedari"); } put(-3, 0, 2, "sedari@3"); put(3, 0, 2, "sedari@1"); put(0, 0, 1, "tray_table"); put(-1, 0, 0, "pouf"); put(1, 0, 0, "pouf");
                for u in -2..=2i32 { for w in -1..=2i32 { if !(u == 0 && w == 1) && !(w == 0 && u.abs() == 1) { put(u, 0, w, "berber_rug"); } } } put(-3, 0, -2, "moroccan_lantern"); put(3, 0, -2, "moroccan_lantern"); for u in [-2, 2] { put(u, 1, 4, "mashrabiya@2"); } }
            "port" => { put(-3, 0, 3, "sea_chest"); put(0, 2, 3, "ship_wheel"); put(2, 0, 3, "rope_coil"); put(3, 0, 3, "barrel"); put(0, 0, 1, "table"); put(-1, 0, 1, "stool"); put(1, 0, 1, "stool"); put(0, 1, 1, "storm_lantern"); put(-3, 0, -1, "fishing_net@3"); put(3, 0, 0, "sea_chest@1"); }
            "nord" => { put(0, 0, 0, "long_hearth"); put(0, 0, 1, "long_hearth"); for w in -2..=2 { put(-3, 0, w, "fur_bench@3"); put(3, 0, w, "fur_bench@1"); } for u in [-2, 0, 2] { put(u, 2, 3, "round_shield"); } put(0, 3, 3, "antlers"); put(-3, 0, 3, "rune_chest"); put(3, 0, 3, "rune_chest"); }
            _ => { put(-3, 0, 3, "wardrobe"); put(-1, 0, 3, "dresser"); put(2, 0, 3, "writing_desk"); put(2, 0, 2, "chair@2"); put(3, 0, 0, "wine_rack@1"); put(0, 0, 0, "carpet_red"); put(-3, 2, 3, "wall_lantern"); }
        }
        s.world.edit_many(&e); pump(&mut s, &mut g); let f = y0;
        let (eye, look): ([f64; 3], [f64; 3]) = ([0.5, 3.2, -5.5], [0.5, 0.0, 2.0]);
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Les outils du bâtisseur : une cabane montée à la commande (/sol, /murs, /remplir, /vider pour la porte et les fenêtres),
    // copiée puis collée trois fois, chaque fois d'un quart de tour de plus ; à droite, une boîte marquée, la main vide.
    if let Some(vw) = scene.strip_prefix("plat_outils_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(true); s.hour = 10.5; s.third = false; s.player.fly = true;
        let y0 = o[1] + 1; let c = |u: i32, v: i32, w: i32| [o[0] + u, y0 + v, o[2] + w];
        pump(&mut s, &mut g); let cmd = |s: &mut Session, a: [i32; 3], b: [i32; 3], line: &str| { s.coins = [Some(a), Some(b)]; let _ = s.command(line); };
        // la cabane : 5 × 5, un sol de planches, des murs de pierre, une porte et deux fenêtres, un toit de planches de sapin
        cmd(&mut s, c(-9, -1, 2), c(-5, -1, 6), "/sol planks"); cmd(&mut s, c(-9, 0, 2), c(-5, 2, 6), "/murs stone_bricks"); cmd(&mut s, c(-9, 3, 1), c(-5, 3, 7), "/remplir spruce_planks");
        cmd(&mut s, c(-9, 4, 2), c(-5, 4, 6), "/remplir spruce_planks"); cmd(&mut s, c(-8, 5, 3), c(-6, 5, 5), "/remplir spruce_planks");
        cmd(&mut s, c(-7, 0, 2), c(-7, 1, 2), "/vider"); cmd(&mut s, c(-9, 1, 4), c(-9, 1, 4), "/remplir stained_glass_blue"); cmd(&mut s, c(-5, 1, 4), c(-5, 1, 4), "/remplir stained_glass_blue");
        cmd(&mut s, c(-6, 0, 3), c(-6, 0, 3), "/remplir barrel");
        // copiée, puis collée trois fois, d'un quart de tour de plus à chaque fois
        s.coins = [Some(c(-9, -1, 1)), Some(c(-5, 5, 7))]; let _ = s.copy_box();
        for (k, (u, w)) in [(-1, 1), (7, 1), (-1, 10)].iter().enumerate() { let q = c(*u, -1, *w); s.turn = k as u8 + 1;
            s.target = Some(alw_core::session::Target { x: q[0], y: q[1] - 1, z: q[2], px: q[0], py: q[1], pz: q[2], id: 1, bx: [0.0, 0.0, 0.0, 1.0, 1.0, 1.0] }); let _ = s.paste(); }
        s.turn = 0; s.inv[s.sel] = if vw == "boite" { None } else { Some(alw_core::session::Stack::new("stone_bricks", Some(64))) }; // un bloc en main, à sa nouvelle taille
        // une boîte marquée, vide : son aperçu translucide et sa taille sous le réticule
        if vw == "boite" { s.coins = [Some(c(-9, 0, 11)), Some(c(-5, 3, 15))]; } else { s.coins = [None; 2]; }
        pump(&mut s, &mut g); let f = y0;
        let (eye, look): ([f64; 3], [f64; 3]) = if vw == "boite" { ([-3.0, 6.0, 3.0], [-7.0, 1.0, 13.0]) } else { ([-1.5, 10.0, -9.0], [0.0, 1.0, 6.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Les barques : un lac, une barque vide amarrée près de la berge, et le joueur qui rame dans l'autre (vu de dos).
    if scene == "plat_barque" || scene == "plat_barque_cote" {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(false); s.skip_guide(); s.hour = 16.5; s.third = true; s.sel = 8;
        let mut e: Vec<(i32, i32, i32, u16)> = Vec::new();
        for x in -14..=14i32 { for z in -6..=30i32 { let r = ((x * x) as f64 / 196.0 + ((z - 12) * (z - 12)) as f64 / 324.0).sqrt(); if r < 1.0 { for dy in -2..=0 { e.push((o[0] + x, o[1] + dy, o[2] + z, alw_core::blocks::B::WATER)); } for dy in 1..=3 { e.push((o[0] + x, o[1] + dy, o[2] + z, 0)); } } } }
        s.world.edit_many(&e); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
        let y = o[1] as f64 + 0.9; s.boats = vec![alw_core::bateaux::Boat::new([o[0] as f64 + 0.5, y, o[2] as f64 + 6.0], 0.25), alw_core::bateaux::Boat::new([o[0] as f64 - 7.5, y, o[2] as f64 + 3.0], 1.2)];
        // on rame : la scène de dos s'arrête en fin de poussée, celle de côté au milieu, pales dans l'eau
        let side = scene == "plat_barque_cote"; s.boat = Some(0); s.player.p = [o[0] as f64 + 0.5, y - 0.2, o[2] as f64 + 6.0]; s.player.yaw = if side { 0.25 - 1.45 } else { 0.25 }; s.player.pitch = if side { -0.2 } else { -0.12 };
        let rowing = Input { z: 1.0, ..none }; let n = if side { 15 } else { 27 };
        for k in 0..(40 + n) { let (y0, pi) = (s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, if k >= 40 { rowing } else { none }, Actions::default()); s.player.yaw = y0; s.player.pitch = pi; s.vit = [100.0; 3]; }
        s.boats[0].pull = [1.0; 2];
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La machine volante : en vol au-dessus de la plaine, ailes battantes (vue de dos) ; puis posée au sol, vue de côté.
    if scene == "plat_machine" || scene == "plat_machine_sol" {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(true); s.skip_guide(); s.hour = 10.5; s.sel = 8;
        let y = o[1] as f64 + 1.0; pump(&mut s, &mut g);
        if scene == "plat_machine" {
            let mut f = alw_core::machine::Flyer::new([o[0] as f64 + 0.5, y + 14.0, o[2] as f64 - 10.0], 0.35); f.ground = false; f.v = 10.0; s.flyers = vec![f]; s.flyer = Some(0); s.third = true;
            s.player.p = [f.p[0], f.p[1] + 0.42, f.p[2]]; s.player.yaw = 0.35; s.player.pitch = -0.28;
            let flap = Input { z: 1.0, jump: true, ..none }; for _ in 0..52 { let (y0, pi) = (s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, flap, Actions::default()); s.player.yaw = y0; s.player.pitch = pi; s.vit = [100.0; 3]; }
        } else {
            s.flyers = vec![alw_core::machine::Flyer::new([o[0] as f64 + 0.5, y, o[2] as f64 + 4.0], 1.2)]; s.third = false; s.player.fly = true;
            let (eye, look) = ([o[0] as f64 - 2.6, y + 2.4, o[2] as f64 + 0.2], [o[0] as f64 + 0.5, y + 0.8, o[2] as f64 + 4.0]); s.player.p = [eye[0], eye[1] - 1.6, eye[2]];
            let d = view::norm([look[0] - eye[0], look[1] - eye[1], look[2] - eye[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin();
            for _ in 0..30 { let (q, y0, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y0; s.player.pitch = pi; }
        }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le dromadaire : sur un sol de sable, une petite harde et un dromadaire sellé ; vu de côté, puis monté (de dos).
    if scene == "plat_dromadaire" || scene == "plat_dromadaire_monte" {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(true); s.skip_guide(); s.hour = 16.0; s.sel = 8;
        let sand = alw_core::blocks::B::SAND; let mut e: Vec<(i32, i32, i32, u16)> = Vec::new(); for x in -30..=30i32 { for z in -12..=40i32 { e.push((o[0] + x, o[1], o[2] + z, sand)); e.push((o[0] + x, o[1] + 1, o[2] + z, 0)); } }
        s.world.edit_many(&e); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); let y = o[1] as f64 + 1.0;
        use alw_core::wild::Kind;
        for (dx, dz, yaw, col) in [(6.0, 14.0, 2.4, 0u8), (9.5, 17.0, 2.0, 1), (4.0, 19.0, 2.9, 2)] { s.wild.put(Kind::Camel, [o[0] as f64 + dx, y, o[2] as f64 + dz], yaw, false); if let Some(c) = s.wild.all.last_mut() { c.color = col; } }
        s.wild.put(Kind::Camel, [o[0] as f64 + 0.5, y, o[2] as f64 + 6.0], 1.4, false); let id = { let c = s.wild.all.last_mut().unwrap(); c.farm.tame = true; c.farm.saddle = true; c.color = 0; c.farm.id };
        if scene == "plat_dromadaire_monte" { s.ride = Some(id); s.third = true; s.player.yaw = 1.4; s.player.pitch = -0.15; }
        else { s.third = false; s.player.fly = true; let (eye, look) = ([o[0] as f64 + 2.0, y + 2.0, o[2] as f64 - 0.5], [o[0] as f64 + 1.5, y + 1.2, o[2] as f64 + 7.5]); s.player.p = [eye[0], eye[1] - 1.6, eye[2]];
            let d = view::norm([look[0] - eye[0], look[1] - eye[1], look[2] - eye[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); }
        let walk = Input { z: 1.0, ..none };
        for _ in 0..40 { let (q, y0, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, if s.ride.is_some() { walk } else { none }, Actions::default()); if s.ride.is_none() { s.player.p = q; } s.player.yaw = y0; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Les feuilles qui tombent : sur un tapis de feuilles mortes (ou de pétales), des érables rouges et orangés (ou des
    // cerisiers en fleur) plantés à la main ; on attend qu'elles tombent, on regarde à hauteur d'homme.
    if scene == "plat_feuilles" || scene == "plat_petales" {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(true); s.skip_guide(); s.hour = 15.5; s.sel = 8; s.third = false; s.player.fly = true;
        let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); let cherry = scene == "plat_petales"; let y0 = o[1] + 1; let mut e: Vec<(i32, i32, i32, u16)> = Vec::new();
        for x in -16..=16i32 { for z in -4..=26i32 { if (x * 7 + z * 13).rem_euclid(5) != 0 { e.push((o[0] + x, y0, o[2] + z, id(if cherry { "petals" } else { "fallen_leaves" }))); } } }
        let trees: [(i32, i32, u8); 9] = [(-7, 6, 0), (6, 8, 1), (-2, 13, 2), (9, 16, 0), (-10, 15, 1), (2, 20, 0), (-6, 22, 2), (12, 22, 1), (-13, 9, 0)];
        for (tx, tz, k) in trees { let leaf = if cherry { "cherry_leaves" } else { ["maple_leaves_red", "maple_leaves_orange", "birch_leaves_gold"][k as usize] }; let hgt = 4 + (k as i32);
            for dy in 0..hgt { e.push((o[0] + tx, y0 + dy, o[2] + tz, id("oak_log"))); }
            for dx in -2..=2i32 { for dz in -2..=2i32 { for dy in 0..3i32 { if dx * dx + dz * dz + (dy - 1) * (dy - 1) * 2 <= 6 && !(dx == 0 && dz == 0 && dy == 0) { e.push((o[0] + tx + dx, y0 + hgt - 1 + dy, o[2] + tz + dz, id(leaf))); } } } } }
        s.world.edit_many(&e); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
        s.player.p = [o[0] as f64 + 0.5, y0 as f64 + 0.2, o[2] as f64 - 1.5]; s.player.yaw = 0.0; s.player.pitch = 0.05;
        for _ in 0..360 { let (q, y1, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y1; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le mobilier dont on se sert : une pièce avec une étagère et une table garnies d'objets posés, une armoire, des chaises ; le
    // joueur assis (vu de dehors).
    if let Some(vw) = scene.strip_prefix("plat_mobilier_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.sel = 8; s.set_creative(false); s.hour = 11.0;
        let y0 = o[1] + 1; let mut e: Vec<(i32, i32, i32, u16)> = Vec::new();
        let mut put = |u: i32, v: i32, w: i32, n: &str| { if let Some(b) = alw_core::blocks::by_name(n) { e.push((o[0] + u, y0 + v, o[2] + w, b)); } };
        for u in -4..=4i32 { for w in -4..=4i32 { put(u, -1, w, "parquet"); if u.abs() == 4 || w == 4 { for v in 0..=3 { put(u, v, w, "plaster"); } } } }
        put(0, 0, 3, "shelf"); put(-2, 0, 3, "cupboard"); put(2, 0, 0, "table"); put(2, 0, -1, "chair@2"); put(1, 0, 0, "chair@3"); put(-3, 2, 3, "wall_lantern"); put(3, 2, 3, "wall_lantern");
        s.world.edit_many(&e); pump(&mut s, &mut g);
        let at = |u: i32, v: i32, w: i32| [o[0] + u, y0 + v, o[2] + w];
        let st = |item: &'static str| Some(alw_core::session::Stack { item, n: Some(1), wear: 0 });
        s.shelves.insert(at(0, 0, 3), vec![st("bread"), st("berries"), st("candle"), st("iron_hammer"), st("glass"), st("books_pile")]);
        s.shelves.insert(at(2, 0, 0), vec![st("bread"), st("cooked_meat"), st("bottles"), None]);
        let f = y0; let third = vw == "assis"; s.third = third; s.player.fly = !third;
        if third { use alw_core::player::Voxels as _; let c = at(2, 0, -1); let id = s.world.get(c[0], c[1], c[2]).unwrap_or(0); s.sit(c, id); }
        let (eye, look): ([f64; 3], [f64; 3]) = if third { ([2.5, 0.0, -1.5], [0.0, 0.0, 0.0]) } else { ([0.5, 0.2, -1.5], [0.5, 0.3, 3.0]) };
        if !third { s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin(); }
        else { s.player.yaw = 2.4; s.player.pitch = -0.25; }
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); if !third { s.player.p = p; } s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le catalogue des bâtisseurs : une maison de ville bâtie avec les nouvelles pièces (fenêtres cintrées et jardinières, auvent,
    // lanternes, enseigne, balcon sur consoles, vitraux, terrasse à garde-corps, souche de cheminée, treillis, descente d'eau) et son
    // jardin clos d'une palissade et d'un portillon.
    if let Some(vw) = scene.strip_prefix("plat_catalogue_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(true); s.hour = 10.5;
        let y0 = o[1] + 1; let mut e: Vec<(i32, i32, i32, u16)> = Vec::new();
        let mut put = |u: i32, v: i32, w: i32, n: &str| { if let Some(b) = alw_core::blocks::by_name(n) { e.push((o[0] + u, y0 + v, o[2] + w, b)); } };
        // le corps de la maison : un rez-de-chaussée de pierre, un étage enduit, un toit-terrasse
        for u in -6..=6i32 { for w in 0..=6 { for v in 0..=8 { let edge = u.abs() == 6 || w == 0 || w == 6; if edge || v == 8 { put(u, v, w, if v < 4 { "stone_bricks" } else if v == 4 { "stone_bricks_dark" } else { "plaster" }); } } } }
        for u in -6..=6 { put(u, -1, -1, "setts"); }
        // la porte sous son arc et son auvent, deux lanternes, l'enseigne
        put(0, 0, 0, "air"); put(0, 1, 0, "air"); put(0, 2, 0, "stone_arch"); put(0, 2, -1, "awning_red"); put(-1, 1, -1, "wall_lantern"); put(1, 1, -1, "wall_lantern"); put(2, 2, -1, "hanging_sign");
        // deux fenêtres cintrées et leurs jardinières
        for u in [-3, 3] { put(u, 1, 0, "window_arched"); put(u, 1, -1, "flower_box"); }
        // le balcon de l'étage : une dalle sur cinq consoles, une balustrade de pierre, la porte-fenêtre et ses vitraux
        for u in -2..=2 { put(u, 3, -1, "corbel"); put(u, 4, -1, "polished_stone"); put(u, 5, -1, "balustrade_stone"); }
        put(0, 5, 0, "air"); put(0, 6, 0, "air"); for (u, c) in [(-1, "stained_glass_blue"), (1, "stained_glass_red"), (0, "stained_glass_amber")] { put(u, 7, 0, c); } put(-1, 6, 0, "stained_glass_green"); put(1, 6, 0, "stained_glass_green");
        for u in [-4, 4] { put(u, 5, 0, "window_arched"); put(u, 5, -1, "flower_box"); }
        // le toit-terrasse : un garde-corps de fer forgé, la souche de cheminée
        for u in -6..=6 { put(u, 9, 0, "iron_railing"); } put(4, 9, 4, "chimney_pot"); put(-3, 9, 5, "chimney_pot");
        // le treillis fleuri et la descente d'eau
        for v in 0..=2 { put(-5, v, -1, "lattice_roses"); } for v in 0..=8 { put(6, v, -1, "drainpipe"); }
        // le jardin : une palissade blanche, le portillon, deux balustrades de bois autour d'un banc
        for u in -6..=6 { put(u, 0, -7, if u == 0 { "garden_gate" } else { "picket_fence" }); } for w in -6..=-2 { put(-6, 0, w, "picket_fence@1"); put(6, 0, w, "picket_fence@1"); }
        for u in -5..=5 { for w in -6..=-2 { put(u, -1, w, if u == 0 { "setts" } else { "grass" }); } }
        for u in [-4, -3, 3, 4] { put(u, 0, -4, "balustrade_wood"); } put(-4, 0, -3, "bench"); put(4, 0, -3, "bench"); for u in [-2, 2] { put(u, 0, -5, "flower_pot"); }
        put(3, 2, -1, "awning_blue"); put(-3, 2, -1, "awning_blue");
        s.world.edit_many(&e); pump(&mut s, &mut g); let f = y0;
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "facade" => ([-7.5, 3.5, -16.5], [0.0, 3.5, 0.0]), "balcon" => ([3.5, 5.0, -5.5], [-1.0, 4.0, 0.0]), _ => ([8.5, 3.0, -11.5], [0.0, 0.5, -3.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La Tour de l'Archimage : la tour en ruine et sa dalle, le hall des portails, la bibliothèque, le cachot, le Sanctuaire et l'Archimage.
    if let Some(vw) = scene.strip_prefix("plat_archimage_") {
        use alw_core::archimage as am; let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_mage_tower(o); pump(&mut s, &mut g); let f = o[1] + 1; let d = -(am::DEPTH as f64); let fl = o[1] - am::DEPTH;
        if vw == "sanctuaire" { let sp = alw_core::hostile::species(am::BOSS).unwrap_or(0); let b = am::BOSS_AT; let i = s.horde.put(sp, [o[0] as f64 + b[0], fl as f64 + b[1], o[2] as f64 + b[2]], std::f64::consts::PI, true); s.horde.foes[i].kept = true; }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "tour" => ([-11.5, 4.0, -15.5], [0.0, 2.0, 0.0]), "hall" => ([4.5, d + 3.5, 5.5], [-1.0, d + 0.5, -2.0]), "bibliotheque" => ([-19.5, d + 3.0, 5.5], [-28.0, d + 2.0, -2.0]),
            "cachot" => ([20.5, d + 1.5, -4.5], [28.0, d + 1.0, 3.0]), _ => ([-1.5, d + 2.0, 20.5], [0.5, d + 2.5, 27.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le Tombeau du Pharaon : le pylône et ses obélisques, la salle hypostyle, l'idole, le rocher qui dévale le couloir, la chambre funéraire et son Gardien.
    if let Some(vw) = scene.strip_prefix("plat_tombeau_") {
        use alw_core::tombeau as tb; let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_tomb(o); pump(&mut s, &mut g); let f = o[1] + 1; let d = -(tb::DEPTH as f64); let fl = o[1] - tb::DEPTH;
        let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0);
        // le rocher, en pleine course dans le couloir ; la chambre funéraire, son mur déjà effondré, et le Gardien debout
        if vw == "rocher" { let e: Vec<(i32, i32, i32, u16)> = alw_core::mecanismes::boulder_cells([17, 2, tb::LANE]).into_iter().map(|q| (o[0] + q[0], fl + q[1], o[2] + q[2], id("boulder"))).collect(); s.world.edit_many(&e);
            let door: Vec<(i32, i32, i32, u16)> = (tb::LANE - 1..=tb::LANE + 1).flat_map(|w| (1..=3).map(move |v| (o[0] + tb::DOOR_U, fl + v, o[2] + w, 0))).collect(); s.world.edit_many(&door); }
        if vw == "crypte" { let e: Vec<(i32, i32, i32, u16)> = tb::weak_wall().into_iter().map(|q| (o[0] + q[0], fl + q[1], o[2] + q[2], 0)).collect(); s.world.edit_many(&e);
            let sp = alw_core::hostile::species(tb::BOSS).unwrap_or(0); let b = tb::BOSS_AT; let i = s.horde.put(sp, [o[0] as f64 + b[0], fl as f64 + b[1], o[2] as f64 + b[2]], std::f64::consts::FRAC_PI_2, true); s.horde.foes[i].kept = true; }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "pylone" => ([-13.5, 3.0, -46.5], [0.0, 5.0, -29.0]), "hypostyle" => ([8.5, d + 4.0, -15.5], [-6.0, d + 1.5, -6.0]), "idole" => ([25.5, d + 1.5, -12.5], [28.5, d + 1.5, -9.0]),
            "rocher" => ([12.5, d + 1.0, -9.5], [18.0, d + 1.5, -9.0]), _ => ([-12.5, d + 1.0, -12.5], [-16.0, d + 2.0, -8.5]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // Le Colisée oublié : l'amphithéâtre dans sa plaine, l'arène vue des gradins, une vague qui sort des cages, la loge, l'hypogée et le Champion.
    if let Some(vw) = scene.strip_prefix("plat_arene_") {
        let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(false); s.hour = 11.0;
        s.build_colosseum(o); pump(&mut s, &mut g); let f = o[1] + 1; let sand = 1.0 - alw_core::arene::DROP as f64;
        // la deuxième vague, au sortir des cages ; le Champion debout dans l'hypogée
        if vw == "vague" { for (id, (u, w)) in &alw_core::arene::waves()[1] { let sp = alw_core::hostile::species(id).unwrap_or(0); let i = s.horde.put(sp, [o[0] as f64 + *u as f64 + 0.5, f as f64 + sand, o[2] as f64 + *w as f64 + 0.5], (-*u as f64).atan2(-*w as f64), false); s.horde.foes[i].kept = true; } }
        if vw == "hypogee" { let sp = alw_core::hostile::species("champion").unwrap_or(0); let b = alw_core::arene::BOSS_AT; let i = s.horde.put(sp, [o[0] as f64 + b[0], f as f64 + b[1], o[2] as f64 + b[2]], std::f64::consts::PI, true); s.horde.foes[i].kept = true; }
        let (eye, look): ([f64; 3], [f64; 3]) = match vw { "plaine" => ([-30.5, 14.0, -40.5], [0.0, 3.0, 0.0]), "gradins" => ([-14.5, 9.0, -12.5], [4.0, -1.0, 6.0]), "vague" => ([0.5, sand + 0.5, -13.5], [0.0, sand + 1.0, 6.0]),
            "loge" => ([4.5, 3.0, 9.5], [16.5, 5.0, 0.0]), _ => ([0.5, -8.0, 25.0], [0.5, -7.5, 30.0]) };
        s.player.p = [o[0] as f64 + eye[0], f as f64 + eye[1], o[2] as f64 + eye[2]]; let dd = view::norm([look[0] - eye[0], look[1] - eye[1] - 1.6, look[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..40 { let (p, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = y; s.player.pitch = pi; s.vit = [100.0; 3]; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    // La galerie des boss : chacun posé devant l'objectif, de trois quarts, sur une herbe rase, en plein jour.
    if let Some(id) = scene.strip_prefix("plat_boss_") {
        let y = alw_core::gen::FLAT_Y as f64 + 1.0; let (x, z) = (-41.5, -40.5); s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.player.fly = true; s.set_creative(true); s.hour = 11.0;
        pump(&mut s, &mut g); let sp = alw_core::hostile::species(id).unwrap_or(0); let at = [x + 2.2, y, z + 5.0]; let i = s.horde.put(sp, at, (-2.2f64).atan2(-5.0), true); s.horde.foes[i].kept = true;
        let eye = [x, y + 0.6, z]; s.player.p = eye; let dd = view::norm([at[0] - eye[0], at[1] + 1.5 - eye[1] - 1.6, at[2] - eye[2]]); s.player.yaw = dd[0].atan2(dd[2]); s.player.pitch = dd[1].asin();
        for _ in 0..30 { let (p, yw, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = p; s.player.yaw = yw; s.player.pitch = pi; if let Some(f) = s.horde.foes.get_mut(i) { f.p = at; } }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    if scene == "plat_mecanismes" {
        let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); let p = s.player.p; let (x, y, z) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32 + 5);
        s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.player.yaw = 0.0; s.player.pitch = -0.32;
        let mut e = Vec::new(); for dx in -4..=4 { for dy in 0..3 { e.push((x + dx, y + dy, z + 2, id("stone_bricks"))); } }
        e.push((x - 3, y + 1, z + 1, id("lever"))); e.push((x - 2, y + 1, z + 1, id("lever_on"))); for dy in 0..2 { e.push((x, y + dy, z + 2, id("iron_bars"))); }
        e.push((x + 2, y - 1, z, id("pressure_plate"))); e.push((x + 3, y - 1, z, id("pressure_plate_on"))); e.push((x + 3, y, z, id("push_block")));
        e.push((x - 3, y, z - 1, id("spikes"))); e.push((x - 2, y, z - 1, id("spikes_down"))); e.push((x + 1, y + 1, z + 2, id("dart_trap")));
        for dx in -1..=1 { e.push((x + dx, y - 1, z - 2, id("crumbling_floor"))); } s.world.edit_many(&e); pump(&mut s, &mut g);
    }
    if scene == "creatif" || scene == "roches" { s.set_creative(true); s.inv_open = true; s.tab = if scene == "roches" { 2 } else { 5 } /* Mobilier */; s.tick(0.0, none, Actions::default()); }
    if scene == "pluie" { s.weather.snap(Kind::Pluie); s.sel = 8; println!("pluie : couvert {}", s.covered(s.eye)); } if scene == "brume" { s.weather.snap(Kind::Brouillard); s.sel = 8; }
    if scene == "plat_reflet" {
        // Un bassin et, de l'autre côté, un mur de briques à bandeau rouge et des piliers de chêne : ils doivent se
        // refléter dans l'eau (vrais reflets, Ultra).
        let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.hour = 10.0; s.player.fly = true;
        let fy = alw_core::gen::FLAT_Y; let (x0, z0) = (-48, -36); let mut e = Vec::new();
        for x in x0..x0 + 16 { for z in z0..z0 + 14 { for y in fy - 1..=fy { e.push((x, y, z, alw_core::blocks::B::WATER)); } } }
        for x in x0..x0 + 16 { for y in fy + 1..fy + 4 { e.push((x, y, z0 + 14, id(if y == fy + 2 { "wool_red" } else { "stone_bricks" }))); } }
        for x in [x0 + 2, x0 + 7, x0 + 12] { for y in fy + 1..fy + 7 { e.push((x, y, z0 + 13, id("oak_log"))); } }
        s.world.edit_many(&e); pump(&mut s, &mut g);
        let ey = fy as f64 + 3.2; let e = [x0 as f64 + 8.0, ey, z0 as f64 - 1.5]; let d = view::norm([0.0, -0.32, 1.0]);
        for _ in 0..30 { s.player.p = [e[0], e[1] - 1.62, e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.tick(1.0 / 60.0, none, Actions::default()); }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.player.p = [e[0], e[1] - 1.62, e[2]]; s.tick(0.0, none, Actions::default());
        println!("plat_reflet : plan d'eau {:?}", alw_core::reflet::plan_d_eau(&s.world, s.eye, s.look));
    }
    if scene == "particules" {
        // Un feu de camp qui fume et crache ses braises, et un bloc de pierre qui vient de céder : ses éclats en l'air.
        let id = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); s.wild.all.clear(); s.horde.foes.clear(); s.third = false; s.sel = 8; s.hour = 17.5; s.player.fly = true;
        let (x, z) = (eye[0].floor() as i32 + 3, eye[2].floor() as i32 + 4); let wg = WorldGen::new(SEED); let y = wg.column(x as f64, z as f64).h as i32 + 1; let y2 = wg.column(x as f64 - 2.0, z as f64).h as i32 + 1;
        s.world.edit_many(&[(x, y, z, id("campfire")), (x - 2, y2, z, id("stone"))]); pump(&mut s, &mut g);
        let e = [x as f64 - 1.0, y as f64 + 1.7, z as f64 - 3.6]; s.player.p = [e[0], e[1] - 1.62, e[2]]; let d = view::norm([x as f64 - 0.5 - e[0], y as f64 + 1.2 - e[1], z as f64 + 0.5 - e[2]]);
        for _ in 0..240 { s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.player.p = [e[0], e[1] - 1.62, e[2]]; s.tick(1.0 / 60.0, none, Actions::default()); }
        s.world.edit(x - 2, y2, z, 0); s.particules.eclats([x - 2, y2, z], id("stone"), 16); s.particules.poussiere([x as f64 - 1.5, y2 as f64, z as f64 + 0.5], id("dirt"), 10);
        for _ in 0..9 { s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = [e[0], e[1] - 1.62, e[2]]; } pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        println!("particules : {}", s.particules.toutes.len());
    }
    if scene == "abattage" {
        // Un vrai arbre près de la caméra : la hache pendant dix secondes, puis on regarde tomber le tronc.
        let (bx, by, bz) = (eye[0].floor() as i32, eye[1].floor() as i32, eye[2].floor() as i32); let mut spot = None; let n = 34i32;
        'c: for r in 4..n { for dz in -r..=r { for dx in -r..=r { if i32::abs(dx).max(i32::abs(dz)) != r { continue; } for y in (by - 12)..(by + 6) { let (x, z) = (bx + dx, bz + dz); if alw_core::player::Voxels::get(&s.world, x, y, z).is_some_and(alw_core::blocks::is_log) && alw_core::felling::find_tree(&s.world, x, y, z).is_some_and(|t| t.logs.len() > 30) { spot = Some((x, y + 1, z)); break 'c; } } } } }
        let (x, y, z) = spot.expect("un arbre"); let e = [x as f64 + 6.5, y as f64 + 3.0, z as f64 + 0.5]; let mut clear = Vec::new(); for k in 1..8 { for h in 0..5 { for w in -1..=1 { if alw_core::player::Voxels::get(&s.world, x + k, y + h, z + w).is_some_and(|b| !alw_core::blocks::is_log(b)) { clear.push((x + k, y + h, z + w, 0)); } } } } s.world.edit_many(&clear); pump(&mut s, &mut g);
        s.player.p = [e[0], e[1] - 1.62, e[2]]; let d = view::norm([x as f64 + 0.5 - e[0], y as f64 + 0.5 - e[1], z as f64 + 0.5 - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.sel = 1; s.third = false;
        for _ in 0..640 { s.tick(1.0 / 60.0, none, Actions { mine: true, place: false, ..Default::default() }); if s.falling.is_some() { break; } }
        println!("abattage : chute {}, cible {:?}", s.falling.is_some(), s.target.map(|t| alw_core::blocks::BLOCKS[t.id as usize].name)); for _ in 0..55 { s.tick(1.0 / 60.0, none, Actions::default()); } pump(&mut s, &mut g); s.player.pitch += 0.35; s.tick(0.0, none, Actions::default());
    }
    if scene == "coule" {
        // De l'eau posée sur le relief : elle s'étale, descend et se met à niveau.
        let (x, z) = (eye[0].floor() as i32 + 5, eye[2].floor() as i32 - 4); let c = WorldGen::new(SEED).column(x as f64, z as f64); let y = c.h as i32 + 2; s.world.edit(x, y, z, alw_core::blocks::B::WATER); s.flow.touch(x, y, z); pump(&mut s, &mut g);
        for _ in 0..240 { s.tick(1.0 / 60.0, none, Actions::default()); } pump(&mut s, &mut g); g.settle(); s.sel = 8;
        let e = [x as f64 - 5.0, y as f64 + 3.5, z as f64 - 5.0]; s.player.p = [e[0], e[1] - 1.62, e[2]]; let d = view::norm([x as f64 - e[0], y as f64 - 1.0 - e[1], z as f64 - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    if ["visage", "course", "accroupi", "saut", "roulade"].contains(&scene.as_str()) {
        // Le personnage vu de près : les vrais modèles et la vraie animation, caméra posée à côté de lui.
        s.player.fly = false; s.third = true; s.sel = 8; for _ in 0..240 { s.tick(1.0 / 60.0, none, Actions::default()); }
        let an = |s: &mut Session, i: alw_core::actors::AnimIn, n: usize| for _ in 0..n { s.anim.update(1.0 / 60.0, i); };
        match scene.as_str() { "course" => an(&mut s, alw_core::actors::AnimIn { speed: 7.2, ground: true, ..Default::default() }, 26), "accroupi" => { s.player.crouch = true; an(&mut s, alw_core::actors::AnimIn { speed: 0.0, ground: true, crouch: true, ..Default::default() }, 40); } "saut" => an(&mut s, alw_core::actors::AnimIn { speed: 4.0, ground: false, vy: 4.0, ..Default::default() }, 30),
            "roulade" => { s.tick(1.0 / 60.0, Input { roll: true, ..none }, Actions::default()); for _ in 0..15 { s.tick(1.0 / 60.0, none, Actions::default()); } } _ => {} }
        let (p, y) = (s.player.p, s.player.yaw); let (a, r, h) = if scene == "visage" { (0.22, 1.25, 1.55) } else { (1.57, 3.3, 1.0) }; let e = [p[0] + (y + a).sin() * r, p[1] + h, p[2] + (y + a).cos() * r]; s.eye = e; s.look = view::norm([p[0] - e[0], p[1] + h - 0.08 - e[1], p[2] - e[2]]);
    }
    if scene == "horizon" || scene == "montagne" {
        // La montagne la plus proche, cherchée en spirale ; on la regarde depuis une crête ou d'assez loin pour lire le relief.
        let w = WorldGen::new(SEED); let mut best = None; 'm: for r in 1..120 { for k in 0..64 { let a = k as f64 / 64.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 40.0, a.sin() * r as f64 * 40.0); if w.column(x, z).h > 100.0 { best = Some((x, z, r as f64 * 40.0)); break 'm; } } }
        println!("{scene} : montagne {:?}", best); let (x, z, _) = best.unwrap_or((2000.0, 0.0, 2000.0)); s.sel = 8; s.third = false;
        if scene == "horizon" { s.player.p[1] = 96.0; let f = view::norm([x - s.player.p[0], -8.0, z - s.player.p[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); }
        else { let l = (x * x + z * z).sqrt(); let (ex, ez) = (x - x / l * 170.0, z - z / l * 170.0); let h = w.column(ex, ez).h.max(w.column(ex, ez).water); s.player.p = [ex, h + 12.0, ez]; let f = view::norm([x - ex, 20.0, z - ez]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); }
    }
    // Le monde qui se charge : on file à 700 blocs de là et on photographie dès que l'horizon s'est recentré, avec les seuls
    // chunks arrivés entre-temps ; le relief lointain doit tenir la place de tous les autres.
    // La campagne : l'ouverture (le titre), le présage (l'éclair dans le ciel de nuit), Eldran sur la place de son village, la
    // première conversation et l'offre (les réponses), le journal et le codex, la ruine, la salle des trois flammes, le cœur et
    // l'Écho du Néant, la vision du prisme.
    if let Some(k) = scene.strip_prefix("campagne_") {
        let dt = 1.0 / 30.0; s.set_creative(false); s.skip_guide(); s.third = false; s.sel = 8; s.notes.clear();
        let wait = |s: &mut Session, n: usize| for _ in 0..n { s.vit = [100.0; 3]; s.tick(dt, none, Actions::default()); };
        let look_at = |s: &mut Session, t: [f64; 3]| { let e = s.player.eye(); let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d; }; // la caméra suit tout de suite (rien ne la recalcule après)
        if k == "intro" { s.camp_intro(); for _ in 0..40 { if s.camp.play.as_ref().is_some_and(|p| p.shot >= 2) { break; } s.camp_next(); } wait(&mut s, 75); }
        else if k == "presage" { s.hour = 22.6; s.camp_begin(); wait(&mut s, 70); }
        else {
            s.hour = 10.5; s.camp_begin(); s.camp_skip(); s.horde.foes.clear();
            let t = Instant::now(); while t.elapsed().as_secs_f64() < 40.0 && s.npc("eldran").is_none() { s.tick(0.1, none, Actions::default()); std::thread::sleep(std::time::Duration::from_millis(50)); }
            let e0 = s.npc("eldran").unwrap_or(s.player.p); s.player.fly = true; s.player.p = [e0[0] + 3.0, e0[1] + 2.0, e0[2] + 1.5]; pump(&mut s, &mut g); wait(&mut s, 30); s.player.fly = false;
            let e = s.npc("eldran").unwrap_or(e0); let spot = [(3.2, 1.2), (-3.2, 1.2), (1.2, 3.2), (1.2, -3.2)].into_iter().find_map(|(dx, dz)| s.ground_at(e[0] + dx, e[2] + dz, e[1]).filter(|y| (y - e[1]).abs() <= 1.0).map(|y| [e[0] + dx, y, e[2] + dz])).unwrap_or([e[0] + 3.2, e[1], e[2] + 1.2]);
            s.player.p = spot; look_at(&mut s, [e[0], e[1] + 1.3, e[2]]); wait(&mut s, 10); s.horde.foes.clear();
            let read = |s: &mut Session| for _ in 0..40 { let Some(v) = s.camp_view() else { break }; if !v.complete { s.camp_next(); continue; } if !v.choices.is_empty() { break; } s.camp_next(); };
            let pick = |s: &mut Session, start: &str| { if let Some(i) = s.camp_view().and_then(|v| v.choices.iter().position(|c| c.starts_with(start))) { s.camp_choose(i); } };
            if k == "dialogue" || k == "offre" { s.talk_camp(alw_core::campagne::ELDRAN); wait(&mut s, 25); if k == "offre" { read(&mut s); pick(&mut s, "Qui êtes-vous"); read(&mut s); pick(&mut s, "Et que me voulez-vous"); } read(&mut s); s.camp.sel = 0; wait(&mut s, 30); }
            else if k != "eldran" {
                s.talk_camp(alw_core::campagne::ELDRAN); read(&mut s); pick(&mut s, "Oui. Que signifie"); read(&mut s); pick(&mut s, "Je vais explorer"); read(&mut s); s.camp_next(); wait(&mut s, 2);
                let o = s.site("ruine").unwrap_or([0, 60, 0]); let at = |q: [i32; 3]| alw_core::ruine::at(o, q); let cell = |q: [i32; 3]| { let c = at(q); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
                if k == "journal" || k == "codex" { s.toggle_book(); s.camp.book_at = s.elapsed - 3.0; s.camp.tab = if k == "codex" { 1 } else { 0 }; if k == "codex" { for c in ["presage", "aetheriens", "ether", "seuil", "neant"] { if !s.camp.codex.iter().any(|x| x == c) { s.camp.codex.push(c.into()); } } } }
                else {
                    s.player.fly = true; s.player.p = [o[0] as f64 + 0.5, o[1] as f64 + 6.0, o[2] as f64 - 24.0]; pump(&mut s, &mut g); let t = Instant::now(); while t.elapsed().as_secs_f64() < 30.0 && !s.site_built("ruine") { wait(&mut s, 3); pump(&mut s, &mut g); }
                    // les chunks retouchés se remaillent à part : on leur laisse le temps d'arriver
                    let t = Instant::now(); while t.elapsed().as_secs_f64() < 4.0 { pump(&mut s, &mut g); std::thread::sleep(std::time::Duration::from_millis(40)); } s.horde.foes.clear();
                    if k == "ruine" { s.player.p = [o[0] as f64 + 8.5, o[1] as f64 + 4.5, o[2] as f64 - 25.5]; look_at(&mut s, [o[0] as f64 + 0.5, o[1] as f64 + 3.0, o[2] as f64 - 10.0]); }
                    if k == "flammes" { s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1))); s.player.p = cell([6, 1, 5]); look_at(&mut s, { let c = cell([15, 2, 5]); [c[0], c[1] + 0.6, c[2]] }); }
                    if k == "coeur" { s.player.fly = false; s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1))); s.player.p = cell([-1, 1, 25]); wait(&mut s, 40);
                        if let Some(f) = s.horde.foes.iter_mut().find(|f| alw_core::hostile::bestiary().species[f.sp].id == alw_core::ruine::BOSS) { f.p = cell([-1, 1, 28]); f.yaw = std::f64::consts::PI; }
                        s.player.fly = true; s.player.p = cell([-1, 1, 22]); look_at(&mut s, { let c = cell([-1, 1, 29]); [c[0], c[1] + 1.2, c[2]] }); }
                    if k == "vision" { s.player.fly = false; s.player.p = [o[0] as f64 + 0.5, o[1] as f64 + 1.0, o[2] as f64 - 6.0]; wait(&mut s, 10); s.add_item("prisme_memoire", 1); s.camp_scene("vision"); wait(&mut s, 100); }
                }
            }
        }
        println!("{scene} : {:?} ; boussole {:?} ; lieux {:?} ; vue {:?}", s.camp_line(), s.camp_pin().map(|p| p.1), s.camp.sites, s.camp_view().map(|v| (v.title, v.who, v.choices.len()))); s.notes.clear();
    }
    // Le chapitre II : Nayra dans son village du désert, la cité ensevelie en surface, la salle des miroirs et son rayon, la
    // salle ensevelie, le Colosse de grès, le premier sceau.
    if let Some(k) = scene.strip_prefix("sables_") {
        let dt = 1.0 / 30.0; s.set_creative(false); s.skip_guide(); s.third = false; s.sel = 8; s.notes.clear(); s.hour = 10.5;
        let wait = |s: &mut Session, n: usize| for _ in 0..n { s.vit = [100.0; 3]; s.tick(dt, none, Actions::default()); };
        let look_at = |s: &mut Session, t: [f64; 3]| { let e = s.player.eye(); let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d; };
        let settle = |s: &mut Session, g: &mut gpu::Gpu, secs: f64| { let t = Instant::now(); while t.elapsed().as_secs_f64() < secs { pump(s, g); std::thread::sleep(std::time::Duration::from_millis(40)); } };
        s.camp_begin(); s.camp_skip(); s.horde.foes.clear();
        let t = Instant::now(); while t.elapsed().as_secs_f64() < 40.0 && s.npc("eldran").is_none() { s.tick(0.1, none, Actions::default()); std::thread::sleep(std::time::Duration::from_millis(50)); }
        let _ = s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour ; quete ch2 acceptee"); s.add_item("prisme_memoire", 1);
        let t = Instant::now(); while t.elapsed().as_secs_f64() < 60.0 && s.npc("nayra").is_none() { s.tick(0.1, none, Actions::default()); std::thread::sleep(std::time::Duration::from_millis(50)); }
        let n0 = s.npc("nayra").unwrap_or(s.player.p); s.player.fly = true; s.player.p = [n0[0] + 3.0, n0[1] + 3.0, n0[2] + 1.5]; pump(&mut s, &mut g); wait(&mut s, 30); settle(&mut s, &mut g, 1.0); s.horde.foes.clear();
        if k == "nayra" { let n = s.npc("nayra").unwrap_or(n0); s.player.fly = false;
            // un coin d'où l'on voit son visage : du sol sous les pieds, et rien entre les yeux et elle
            let seen = |s: &Session, e: [f64; 3]| { let (dx, dz) = (n[0] - e[0], n[2] - e[2]); let l = dx.hypot(dz).max(0.1); let (sx, sz) = (-dz / l, dx / l); [-0.45, 0.0, 0.45].iter().all(|&o| (1..40).all(|i| { let t = i as f64 / 40.0; let q = [e[0] + dx * t + sx * o * (1.0 - t), e[1] + (n[1] + 1.5 - e[1]) * t, e[2] + dz * t + sz * o * (1.0 - t)]; alw_core::player::Voxels::get(&s.world, q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32).is_none_or(|b| !alw_core::blocks::is_solid(b)) })) };
            let spot = [(3.0, 1.0), (-3.0, 1.0), (1.0, 3.0), (1.0, -3.0), (2.5, 2.5), (-2.5, 2.5), (2.5, -2.5), (-2.5, -2.5), (4.0, 0.0), (0.0, 4.0), (-4.0, 0.0), (0.0, -4.0)].into_iter().find_map(|(dx, dz)| s.ground_at(n[0] + dx, n[2] + dz, n[1]).filter(|y| (y - n[1]).abs() <= 1.0).map(|y| [n[0] + dx, y, n[2] + dz]).filter(|p| seen(&s, [p[0], p[1] + 1.62, p[2]]))).unwrap_or([n[0] + 3.0, n[1], n[2] + 1.0]);
            s.player.p = spot; look_at(&mut s, [n[0], n[1] + 1.3, n[2]]); wait(&mut s, 5); s.talk_camp("nayra"); wait(&mut s, 25); s.camp_next(); s.camp.sel = 0; wait(&mut s, 30); }
        else {
            let _ = s.camp_do("objectif ch2.nayra ; scene memoire"); s.camp_skip();
            let o = s.site("temple").unwrap_or([0, 60, 0]); let cell = |q: [i32; 3]| { let c = alw_core::sables::at(o, q); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
            s.player.fly = true; s.player.p = [o[0] as f64 - 4.0, o[1] as f64 + 8.0, o[2] as f64 - 9.0]; pump(&mut s, &mut g);
            let t = Instant::now(); while t.elapsed().as_secs_f64() < 30.0 && !s.site_built("temple") { wait(&mut s, 3); pump(&mut s, &mut g); } settle(&mut s, &mut g, 4.0); s.horde.foes.clear();
            s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1)));
            if k == "temple" { s.player.p = [o[0] as f64 + 12.5, o[1] as f64 + 5.0, o[2] as f64 - 25.5]; look_at(&mut s, [o[0] as f64 + 0.5, o[1] as f64 + 2.5, o[2] as f64 - 11.0]); }
            if k == "miroirs" { for q in [alw_core::sables::MIRRORS[0].0, alw_core::sables::MIRRORS[1].0] { s.turn_statue_at(alw_core::sables::at(o, q)); } wait(&mut s, 20); settle(&mut s, &mut g, 1.5); s.player.p = cell([9, 2, 9]); look_at(&mut s, { let c = cell([16, 1, 4]); [c[0], c[1], c[2]] }); }
            if k == "ensevelie" { s.player.p = cell([14, 3, -4]); look_at(&mut s, { let c = cell([14, 2, -11]); [c[0], c[1], c[2]] }); }
            if k == "colosse" { s.player.fly = false; s.player.p = cell([-17, 1, -9]); wait(&mut s, 40);
                if let Some(f) = s.horde.foes.iter_mut().find(|f| alw_core::hostile::bestiary().species[f.sp].id == alw_core::sables::BOSS) { f.p = cell([-22, 1, -9]); f.yaw = std::f64::consts::FRAC_PI_2; }
                s.player.fly = true; s.player.p = cell([-15, 1, -9]); look_at(&mut s, { let c = cell([-22, 2, -9]); [c[0], c[1] + 1.6, c[2]] }); }
            if k == "sceau" { s.player.fly = false; s.player.p = cell([-21, 1, -21]); wait(&mut s, 2); s.mech.guards.iter_mut().for_each(|g| g.state = 2); let _ = s.camp_do("scene sceau"); wait(&mut s, 120); }
        }
        println!("{scene} : {:?} ; boussole {:?} ; personnages {:?} ; lieux {:?} ; vue {:?}", s.camp_line(), s.camp_pin().map(|p| p.1), s.camp.npcs, s.camp.sites, s.camp_view().map(|v| (v.title, v.who, v.choices.len()))); s.notes.clear();
    }
    // Le chapitre III : Thoren dans son village de montagne, le col et son arche, la salle de glace, la forge gelée et ses
    // braseros, le puits des terrasses, le Gardien du givre, le deuxième sceau.
    if let Some(k) = scene.strip_prefix("givre_") {
        let dt = 1.0 / 30.0; s.set_creative(false); s.skip_guide(); s.third = false; s.sel = 8; s.notes.clear(); s.hour = 10.5;
        let wait = |s: &mut Session, n: usize| for _ in 0..n { s.vit = [100.0; 3]; s.tick(dt, none, Actions::default()); };
        let look_at = |s: &mut Session, t: [f64; 3]| { let e = s.player.eye(); let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d; };
        let settle = |s: &mut Session, g: &mut gpu::Gpu, secs: f64| { let t = Instant::now(); while t.elapsed().as_secs_f64() < secs { pump(s, g); std::thread::sleep(std::time::Duration::from_millis(40)); } };
        let until = |s: &mut Session, who: &str, secs: f64| { let t = Instant::now(); while t.elapsed().as_secs_f64() < secs && s.npc(who).is_none() { s.tick(0.1, none, Actions::default()); std::thread::sleep(std::time::Duration::from_millis(50)); } };
        s.camp_begin(); s.camp_skip(); s.horde.foes.clear(); until(&mut s, "eldran", 40.0);
        let _ = s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour"); until(&mut s, "nayra", 60.0);
        let _ = s.camp_do("quete ch2 acceptee ; codex sceau1 ; objectif ch2.retour"); for _ in 0..6 { s.camp_skip(); wait(&mut s, 2); }
        let _ = s.camp_do("quete ch3 acceptee ; place thoren"); until(&mut s, "thoren", 60.0);
        let n0 = s.npc("thoren").unwrap_or(s.player.p); s.player.fly = true; s.player.p = [n0[0] + 3.0, n0[1] + 3.0, n0[2] + 1.5]; pump(&mut s, &mut g); wait(&mut s, 30); settle(&mut s, &mut g, 1.0); s.horde.foes.clear();
        if k == "thoren" { let n = s.npc("thoren").unwrap_or(n0); s.player.fly = false;
            let seen = |s: &Session, e: [f64; 3]| { let (dx, dz) = (n[0] - e[0], n[2] - e[2]); let l = dx.hypot(dz).max(0.1); let (sx, sz) = (-dz / l, dx / l); [-0.45, 0.0, 0.45].iter().all(|&o| (1..40).all(|i| { let t = i as f64 / 40.0; let q = [e[0] + dx * t + sx * o * (1.0 - t), e[1] + (n[1] + 1.5 - e[1]) * t, e[2] + dz * t + sz * o * (1.0 - t)]; alw_core::player::Voxels::get(&s.world, q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32).is_none_or(|b| !alw_core::blocks::is_solid(b)) })) };
            let spot = [(3.0, 1.0), (-3.0, 1.0), (1.0, 3.0), (1.0, -3.0), (2.5, 2.5), (-2.5, 2.5), (2.5, -2.5), (-2.5, -2.5), (4.0, 0.0), (0.0, 4.0), (-4.0, 0.0), (0.0, -4.0)].into_iter().find_map(|(dx, dz)| s.ground_at(n[0] + dx, n[2] + dz, n[1]).filter(|y| (y - n[1]).abs() <= 1.0).map(|y| [n[0] + dx, y, n[2] + dz]).filter(|p| seen(&s, [p[0], p[1] + 1.62, p[2]]))).unwrap_or([n[0] + 3.0, n[1], n[2] + 1.0]);
            s.player.p = spot; look_at(&mut s, [n[0], n[1] + 1.3, n[2]]); wait(&mut s, 5); s.talk_camp("thoren"); wait(&mut s, 25); s.camp_next(); wait(&mut s, 60); }
        else {
            let _ = s.camp_do("relation thoren +5 ; objectif ch3.serment ; site givre"); for _ in 0..4 { s.camp_skip(); wait(&mut s, 2); }
            let o = s.site("givre").unwrap_or([0, 60, 0]); let cell = |q: [i32; 3]| { let c = alw_core::givre::at(o, q); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
            s.player.fly = true; s.player.p = [o[0] as f64 - 4.0, o[1] as f64 + 8.0, o[2] as f64 - 18.0]; pump(&mut s, &mut g);
            let t = Instant::now(); while t.elapsed().as_secs_f64() < 30.0 && !s.site_built("givre") { wait(&mut s, 3); pump(&mut s, &mut g); } for _ in 0..4 { s.camp_skip(); wait(&mut s, 2); } settle(&mut s, &mut g, 4.0); s.horde.foes.clear();
            s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1)));
            let fire = |s: &mut Session, q: [i32; 3]| { let c = alw_core::givre::at(o, q); s.world.edit(c[0], c[1], c[2], alw_core::blocks::B::CAMPFIRE); };
            if k == "col" { s.player.p = [o[0] as f64 + 9.5, o[1] as f64 + 5.0, o[2] as f64 - 25.5]; look_at(&mut s, [o[0] as f64 + 0.5, o[1] as f64 + 3.0, o[2] as f64 - 13.0]); }
            if k == "glace" { fire(&mut s, alw_core::givre::BRAZIERS[1]); s.player.p = cell([17, 3, 10]); look_at(&mut s, { let c = cell([11, 0, 2]); [c[0], c[1], c[2]] }); }
            if k == "forge" { fire(&mut s, alw_core::givre::R2_FIRES[0]); wait(&mut s, 60); for _ in 0..8 { wait(&mut s, 30); } settle(&mut s, &mut g, 1.5); s.player.p = cell([13, 3, -5]); look_at(&mut s, { let c = cell([13, 1, -11]); [c[0], c[1], c[2]] }); }
            if k == "puits" { s.player.p = cell([-3, 2, -3]); look_at(&mut s, { let c = cell([-12, -5, -9]); [c[0], c[1], c[2]] }); }
            if k == "gardien" { for b in [alw_core::givre::BRAZIERS[2], alw_core::givre::BRAZIERS[3]] { fire(&mut s, b); } s.player.fly = false; s.player.p = cell([-22, -5, -6]); wait(&mut s, 40);
                if let Some(f) = s.horde.foes.iter_mut().find(|f| alw_core::hostile::bestiary().species[f.sp].id == alw_core::givre::BOSS) { f.p = cell([-28, -5, -6]); f.yaw = std::f64::consts::FRAC_PI_2; }
                s.player.fly = true; s.player.p = cell([-21, -5, -6]); look_at(&mut s, { let c = cell([-28, -4, -6]); [c[0], c[1] + 1.8, c[2]] }); }
            if k == "sceau" { s.player.fly = false; s.player.p = cell([-26, -5, -19]); wait(&mut s, 2); s.mech.guards.iter_mut().for_each(|g| g.state = 2); let _ = s.camp_do("scene sceau2"); wait(&mut s, 120); }
        }
        println!("{scene} : {:?} ; boussole {:?} ; personnages {:?} ; lieux {:?} ; vue {:?} ; froid {:.1} ; air {:.1}", s.camp_line(), s.camp_pin().map(|p| p.1), s.camp.npcs, s.camp.sites, s.camp_view().map(|v| (v.title, v.who, v.choices.len())), s.chill_here(), s.air_here()); s.notes.clear();
    }
    // Le chapitre IV : Lyra sur son port, le phare englouti au large, la salle des vannes, le canal des courants, le
    // Léviathan, le troisième sceau.
    if let Some(k) = scene.strip_prefix("mer_") {
        let dt = 1.0 / 30.0; s.set_creative(false); s.skip_guide(); s.third = false; s.sel = 8; s.notes.clear(); s.hour = 10.5;
        let wait = |s: &mut Session, n: usize| for _ in 0..n { s.vit = [100.0; 3]; s.air = 100.0; s.tick(dt, none, Actions::default()); };
        let look_at = |s: &mut Session, t: [f64; 3]| { let e = s.player.eye(); let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d; };
        let settle = |s: &mut Session, g: &mut gpu::Gpu, secs: f64| { let t = Instant::now(); while t.elapsed().as_secs_f64() < secs { pump(s, g); std::thread::sleep(std::time::Duration::from_millis(40)); } };
        let until = |s: &mut Session, who: &str, secs: f64| { let t = Instant::now(); while t.elapsed().as_secs_f64() < secs && s.npc(who).is_none() { s.tick(0.1, none, Actions::default()); std::thread::sleep(std::time::Duration::from_millis(50)); } };
        s.camp_begin(); s.camp_skip(); s.horde.foes.clear(); until(&mut s, "eldran", 40.0);
        let _ = s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour"); until(&mut s, "nayra", 60.0);
        let _ = s.camp_do("quete ch2 acceptee ; codex sceau1 ; objectif ch2.retour ; quete ch3 acceptee ; place thoren"); for _ in 0..6 { s.camp_skip(); wait(&mut s, 2); } until(&mut s, "thoren", 60.0);
        let _ = s.camp_do("objectif ch3.retour ; quete ch4 acceptee ; place lyra"); for _ in 0..6 { s.camp_skip(); wait(&mut s, 2); } until(&mut s, "lyra", 60.0);
        let n0 = s.npc("lyra").unwrap_or(s.player.p); s.player.fly = true; s.player.p = [n0[0] + 3.0, n0[1] + 3.0, n0[2] + 1.5]; pump(&mut s, &mut g); wait(&mut s, 30); settle(&mut s, &mut g, 1.0); s.horde.foes.clear();
        if k == "lyra" { let n = s.npc("lyra").unwrap_or(n0); s.player.fly = false;
            let seen = |s: &Session, e: [f64; 3]| { let (dx, dz) = (n[0] - e[0], n[2] - e[2]); let l = dx.hypot(dz).max(0.1); let (sx, sz) = (-dz / l, dx / l); [-0.45, 0.0, 0.45].iter().all(|&o| (1..40).all(|i| { let t = i as f64 / 40.0; let q = [e[0] + dx * t + sx * o * (1.0 - t), e[1] + (n[1] + 1.5 - e[1]) * t, e[2] + dz * t + sz * o * (1.0 - t)]; alw_core::player::Voxels::get(&s.world, q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32).is_none_or(|b| !alw_core::blocks::is_solid(b)) })) };
            let spot = [(3.0, 1.0), (-3.0, 1.0), (1.0, 3.0), (1.0, -3.0), (2.5, 2.5), (-2.5, 2.5), (2.5, -2.5), (-2.5, -2.5), (4.0, 0.0), (0.0, 4.0), (-4.0, 0.0), (0.0, -4.0)].into_iter().find_map(|(dx, dz)| s.ground_at(n[0] + dx, n[2] + dz, n[1]).filter(|y| (y - n[1]).abs() <= 1.0).map(|y| [n[0] + dx, y, n[2] + dz]).filter(|p| seen(&s, [p[0], p[1] + 1.62, p[2]]))).unwrap_or([n[0] + 3.0, n[1], n[2] + 1.0]);
            s.player.p = spot; look_at(&mut s, [n[0], n[1] + 1.3, n[2]]); wait(&mut s, 5); s.talk_camp("lyra"); wait(&mut s, 25); s.camp_next(); s.camp_next(); wait(&mut s, 60); }
        else {
            let _ = s.camp_do("objectif ch4.lyra ; site cite"); for _ in 0..4 { s.camp_skip(); wait(&mut s, 2); }
            let o = s.site("cite").unwrap_or([0, 40, 0]); let cell = |q: [i32; 3]| { let c = alw_core::engloutie::at(o, q); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
            s.player.fly = true; s.player.p = [o[0] as f64 + 10.0, alw_core::gen::SEA + 6.0, o[2] as f64 + 10.0]; pump(&mut s, &mut g);
            let t = Instant::now(); while t.elapsed().as_secs_f64() < 30.0 && !s.site_built("cite") { wait(&mut s, 3); pump(&mut s, &mut g); }
            if k != "phare" { let _ = s.camp_do("objectif ch4.hall"); } for _ in 0..6 { s.camp_skip(); wait(&mut s, 2); } settle(&mut s, &mut g, 4.0); s.horde.foes.clear();
            s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1)));
            if k == "phare" { s.player.p = [o[0] as f64 + 13.5, alw_core::gen::SEA + 4.0, o[2] as f64 + 11.5]; look_at(&mut s, [o[0] as f64 + 0.5, alw_core::gen::SEA + 1.0, o[2] as f64 + 0.5]); }
            if k == "vannes" { s.player.p = cell([10, 4, 6]); look_at(&mut s, { let c = cell([17, 1, 12]); [c[0], c[1], c[2]] }); }
            if k == "canal" { s.player.p = cell([14, 3, 1]); look_at(&mut s, { let c = cell([15, 4, -10]); [c[0], c[1], c[2]] }); }
            if k == "leviathan" { s.player.fly = false; s.player.p = cell([-7, 3, -27]); wait(&mut s, 40);
                let found = s.horde.foes.iter_mut().find(|f| alw_core::hostile::bestiary().species[f.sp].id == alw_core::engloutie::BOSS).map(|f| { f.p = cell([-12, 1, -27]); f.up = 4.0; f.yaw = std::f64::consts::FRAC_PI_2; }).is_some(); println!("Léviathan trouvé : {found}");
                wait(&mut s, 2); s.player.fly = true; s.player.p = cell([-7, 3, -27]); look_at(&mut s, { let c = cell([-12, 4, -27]); [c[0], c[1] + 1.0, c[2]] }); }
            if k == "sceau" { s.player.fly = false; s.player.p = cell([-17, 3, -10]); wait(&mut s, 2); s.mech.guards.iter_mut().for_each(|g| g.state = 2); let _ = s.camp_do("scene sceau3"); wait(&mut s, 120); }
        }
        println!("{scene} : {:?} ; boussole {:?} ; personnages {:?} ; lieux {:?} ; vue {:?}", s.camp_line(), s.camp_pin().map(|p| p.1), s.camp.npcs, s.camp.sites, s.camp_view().map(|v| (v.title, v.who, v.choices.len()))); s.notes.clear();
    }
    // Les chapitres V à VII : Aren, la forêt sans vie, le gouffre et son pont de ronces, le Sylvain ancestral ; la dernière
    // capitale, Vaelkar dans la salle du trône, la manifestation du Néant, la fin.
    if let Some(k) = scene.strip_prefix("aube_") {
        let dt = 1.0 / 30.0; s.set_creative(false); s.skip_guide(); s.third = false; s.sel = 8; s.notes.clear(); s.hour = 10.5;
        let wait = |s: &mut Session, n: usize| for _ in 0..n { s.vit = [100.0; 3]; s.air = 100.0; s.tick(dt, none, Actions::default()); };
        let look_at = |s: &mut Session, t: [f64; 3]| { let e = s.player.eye(); let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d; };
        let settle = |s: &mut Session, g: &mut gpu::Gpu, secs: f64| { let t = Instant::now(); while t.elapsed().as_secs_f64() < secs { pump(s, g); std::thread::sleep(std::time::Duration::from_millis(40)); } };
        let until = |s: &mut Session, who: &str, secs: f64| { let t = Instant::now(); while t.elapsed().as_secs_f64() < secs && s.npc(who).is_none() { s.tick(0.1, none, Actions::default()); std::thread::sleep(std::time::Duration::from_millis(50)); } };
        let skip = |s: &mut Session| for _ in 0..8 { s.camp_skip(); for _ in 0..2 { s.tick(dt, none, Actions::default()); } };
        s.camp_begin(); s.camp_skip(); s.horde.foes.clear(); until(&mut s, "eldran", 40.0);
        let _ = s.camp_do("objectif prologue.eldran ; quete ch1 acceptee ; objectif ch1.retour"); until(&mut s, "nayra", 60.0);
        let _ = s.camp_do("quete ch2 acceptee ; codex sceau1 ; objectif ch2.retour ; quete ch3 acceptee ; place thoren"); skip(&mut s); until(&mut s, "thoren", 60.0);
        let _ = s.camp_do("relation thoren +5 ; objectif ch3.retour ; quete ch4 acceptee ; place lyra"); skip(&mut s); until(&mut s, "lyra", 60.0);
        let _ = s.camp_do("objectif ch4.retour ; quete ch5 acceptee ; place aren"); skip(&mut s); until(&mut s, "aren", 60.0);
        let near = |s: &mut Session, g: &mut gpu::Gpu, p: [f64; 3]| { s.player.fly = true; s.player.p = [p[0] + 3.0, p[1] + 3.0, p[2] + 1.5]; pump(s, g); for _ in 0..30 { s.tick(dt, none, Actions::default()); } let t = Instant::now(); while t.elapsed().as_secs_f64() < 1.0 { pump(s, g); std::thread::sleep(std::time::Duration::from_millis(40)); } s.horde.foes.clear(); };
        let face = |s: &mut Session, who: &str| { let n = s.npc(who).unwrap_or(s.player.p); s.player.fly = false; let spot = [(3.0, 1.0), (-3.0, 1.0), (1.0, 3.0), (1.0, -3.0), (2.5, 2.5), (-2.5, -2.5)].into_iter().find_map(|(dx, dz)| s.ground_at(n[0] + dx, n[2] + dz, n[1]).filter(|y| (y - n[1]).abs() <= 1.0).map(|y| [n[0] + dx, y, n[2] + dz])).unwrap_or([n[0] + 3.0, n[1], n[2] + 1.0]);
            s.player.p = spot; let e = s.player.eye(); let d = view::norm([n[0] - e[0], n[1] + 1.3 - e[1], n[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d; };
        if k == "aren" { let a = s.npc("aren").unwrap_or(s.player.p); near(&mut s, &mut g, a); face(&mut s, "aren"); wait(&mut s, 5); s.talk_camp("aren"); wait(&mut s, 25); s.camp_next(); s.camp_next(); wait(&mut s, 60); }
        else if ["clairiere", "gouffre", "sylvain"].contains(&k) {
            let _ = s.camp_do("objectif ch5.aren ; site foret"); skip(&mut s); let o = s.site("foret").unwrap_or([0, 60, 0]); let cell = |q: [i32; 3]| { let c = alw_core::foret::at(o, q); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
            s.player.fly = true; s.player.p = [o[0] as f64, o[1] as f64 + 10.0, o[2] as f64 - 10.0]; pump(&mut s, &mut g); let t = Instant::now(); while t.elapsed().as_secs_f64() < 30.0 && !s.site_built("foret") { wait(&mut s, 3); pump(&mut s, &mut g); }
            let _ = s.camp_do("objectif ch5.foret"); skip(&mut s); settle(&mut s, &mut g, 4.0); s.horde.foes.clear(); s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1)));
            if k == "clairiere" { s.player.p = [o[0] as f64 + 11.5, o[1] as f64 + 6.0, o[2] as f64 - 24.5]; look_at(&mut s, [o[0] as f64 + 0.5, o[1] as f64 + 5.0, o[2] as f64 - 12.0]); }
            if k == "gouffre" { let b = alw_core::foret::R1_BLOCK; let pl = alw_core::foret::R1_PLATE; let (bc, pc) = (alw_core::foret::at(o, b), alw_core::foret::at(o, [pl[0], 1, pl[2]])); s.world.edit(bc[0], bc[1], bc[2], 0); s.world.edit(pc[0], pc[1], pc[2], alw_core::blocks::by_name("push_block").unwrap_or(1)); wait(&mut s, 40); for _ in 0..4 { wait(&mut s, 30); } settle(&mut s, &mut g, 1.5);
                s.player.p = cell([10, 4, 8]); look_at(&mut s, { let c = cell([14, 0, 1]); [c[0], c[1], c[2]] }); }
            if k == "sylvain" { s.player.fly = false; s.player.p = cell([-17, 1, -9]); wait(&mut s, 40); if let Some(f) = s.horde.foes.iter_mut().find(|f| alw_core::hostile::bestiary().species[f.sp].id == alw_core::foret::BOSS) { f.p = cell([-22, 1, -9]); f.yaw = std::f64::consts::FRAC_PI_2; }
                s.player.fly = true; s.player.p = cell([-15, 2, -9]); look_at(&mut s, { let c = cell([-22, 3, -9]); [c[0], c[1] + 1.6, c[2]] }); }
        } else {
            let _ = s.camp_do("objectif ch5.retour ; quete ch6 acceptee ; site capitale"); skip(&mut s); until(&mut s, "vaelkar", 60.0); let o = s.site("capitale").unwrap_or([0, 60, 0]); let cell = |q: [i32; 3]| { let c = alw_core::capitale::at(o, q); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
            s.player.fly = true; s.player.p = [o[0] as f64 + 0.5, o[1] as f64 + 12.0, o[2] as f64 + 0.5]; pump(&mut s, &mut g); let t = Instant::now(); while t.elapsed().as_secs_f64() < 40.0 && !s.site_built("capitale") { wait(&mut s, 3); pump(&mut s, &mut g); }
            let _ = s.camp_do("objectif ch6.capitale"); skip(&mut s); settle(&mut s, &mut g, 4.0); s.horde.foes.clear(); s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1)));
            if k == "ville" { s.player.p = [o[0] as f64 + 0.5, o[1] as f64 + 16.0, o[2] as f64 - 36.0]; look_at(&mut s, [o[0] as f64 + 0.5, o[1] as f64 + 4.0, o[2] as f64 + 4.0]); }
            if k == "vaelkar" { let _ = s.camp_do("objectif ch6.sentinelle"); skip(&mut s); s.mech.guards.iter_mut().for_each(|g| g.state = 2); face(&mut s, "vaelkar"); wait(&mut s, 5); s.talk_camp("vaelkar"); wait(&mut s, 25); s.camp_next(); s.camp_next(); s.camp_next(); wait(&mut s, 60); }
            if k == "neant" { s.mech.guards.iter_mut().filter(|g| g.species != alw_core::capitale::NEANT).for_each(|g| g.state = 2); s.player.fly = false; s.player.p = cell([3, -29, 25]); wait(&mut s, 40);
                if let Some(f) = s.horde.foes.iter_mut().find(|f| alw_core::hostile::bestiary().species[f.sp].id == alw_core::capitale::NEANT) { f.p = cell([13, -29, 14]); }
                s.player.fly = true; s.player.p = cell([4, -27, 26]); look_at(&mut s, { let c = cell([13, -27, 14]); [c[0], c[1] + 1.0, c[2]] }); }
            if k == "fin" { s.player.fly = false; s.player.p = cell([0, alw_core::capitale::DEPTH + 1, -4]); let _ = s.camp_do("fin renaissance ; scene fin_renaissance"); wait(&mut s, 200); }
        }
        println!("{scene} : {:?} ; boussole {:?} ; lieux {:?} ; vue {:?} ; corruption {} (voile {:.2})", s.camp_line(), s.camp_pin().map(|p| p.1), s.camp.sites, s.camp_view().map(|v| (v.title, v.who, v.choices.len())), s.corruption_phase(), s.camp.void); s.notes.clear();
    }
    // Aethéria : la vue depuis la plate-forme d'arrivée, la cité vue du ciel, une porte de pont, un territoire.
    if let Some(k) = scene.strip_prefix("aeth_") {
        let dt = 1.0 / 30.0; s.set_creative(false); s.skip_guide(); s.third = false; s.sel = 8; s.notes.clear(); s.hour = 13.5; s.weather.snap(Kind::Clair);
        let look_at = |s: &mut Session, t: [f64; 3]| { let e = s.player.eye(); let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d; };
        let w = |q: [i32; 3]| { let c = alw_core::aetheria::world(q); [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5] };
        let _ = s.command("/aetheria"); for _ in 0..12 { s.camp_skip(); s.tick(dt, none, Actions::default()); }
        let palace = { let p = alw_core::aetheria::PALACE; w([p[0], alw_core::aetheria::L5 + 14, p[1]]) };
        match k {
            "cour" => { let y = alw_core::aetheria::walk_level(-129, 294) as i32; s.player.fly = true; s.player.p = w([-112, y + 22, 312]); /* au-dessus d'un cœur d'îlot du quartier résidentiel : les maisons de derrière et leur passage pavé vers la rue */ }
            "ponts" => { s.player.fly = true; s.player.p = w([470, 190, 430]); /* au-dessus du bord est de la capitale : les deux ponts de l'est (Forge des Titans, Citadelle) et leurs territoires */ }
            "haut" => { s.player.fly = true; s.player.p = w([60, 130, 330]); /* au-dessus du quartier culturel : le gouffre du Puits, les institutions, le palais au fond */ }
            "pont" => { let g = &alw_core::aetheria::gates()[2]; let b = g.barrier[g.barrier.len() / 2]; let d = alw_core::aetheria::BRIDGE_DIR[2]; s.player.fly = true;
                s.player.p = [b[0] as f64 + 0.5 + d[0] as f64 * 42.0 + d[1] as f64 * 22.0, alw_core::aetheria::L0 as f64 + 16.0, b[2] as f64 + 0.5 + d[1] as f64 * 42.0 - d[0] as f64 * 22.0]; } // sur le pont, côté territoire : la porte et la ville derrière
            "nuit" => { s.player.fly = true; s.hour = 23.0; let (e, _) = alw_core::aetheria::street_view(); s.player.p = [e[0] as f64 + 0.5, e[1] as f64, e[2] as f64 + 0.5]; } // la même rue, à 23 heures : presque personne
            "soir" => { s.player.fly = true; s.hour = 21.7; let (e, _) = alw_core::aetheria::street_view(); s.player.p = [e[0] as f64 + 0.5, e[1] as f64, e[2] as f64 + 0.5]; } // la même rue, à la tombée de la nuit : on rentre chez soi
            "jour" => { s.player.fly = true; s.hour = 12.0; let (e, _) = alw_core::aetheria::street_view(); s.player.p = [e[0] as f64 + 0.5, e[1] as f64, e[2] as f64 + 0.5]; } // la même rue, à midi
            "rue" => { s.player.fly = true; let (e, _) = alw_core::aetheria::street_view(); s.player.p = [e[0] as f64 + 0.5, e[1] as f64, e[2] as f64 + 0.5]; } // dans une grande rue de la ville basse, vers le palais
            "ruelle" => { s.player.fly = true; let (e, _) = alw_core::aetheria::street_view_of(1, 1); s.player.p = [e[0] as f64 + 0.5, e[1] as f64, e[2] as f64 + 0.5]; } // dans une ruelle de la ville basse, entre les échoppes
            "palais" => { s.player.fly = true; let p = alw_core::aetheria::PALACE; s.player.p = w([p[0] + 18, alw_core::aetheria::L4 + 10, p[1] + 175]); } // au bord de l'axe monumental (hors de l'allée, où AION vous repère), dans le quartier des institutions, face au palais
            "puits" => { s.player.fly = true; s.player.p = w([0, alw_core::aetheria::L0 + 24, alw_core::aetheria::PLAZA[1] + 44]); } // le Puits d'Éther, au milieu de la place : de haut, dans l'axe de l'avenue (rien ne cache la fosse)
            "pnj" => { s.player.fly = true; s.player.p = w([174, 30, 0]); let c = w([187, 0, 0]); s.aeth.folk = alw_core::aeth_pnj::lineup(c[0], c[2]); } // les douze archétypes d'habitants, côte à côte sur l'avenue de l'est
            "naelia" => { s.player.fly = true; let _ = s.camp_do("place naelia"); let r = alw_core::aetheria::refuge(); s.player.p = w([r[0] + 3, r[1], r[2] + 3]); } // Naelia, dans son refuge de la ville basse
            "bouclier" => { // l'épée d'Éther en main, le Bouclier d'Éther au bras, la garde levée (son halo déployé), devant le maître des forges
                let f = alw_core::aetheria::forge(); let (g, _) = f.geants[0]; let c = alw_core::aetheria::world([0, 0, 0]); s.player.fly = true; s.third = false;
                s.player.p = [g[0] + c[0] as f64 + 7.0, g[1] + 2.0, g[2] + c[2] as f64 + 6.0]; let _ = s.camp_do("place maitre"); s.inv[s.sel] = Some(alw_core::session::Stack::new("ether_sword", None)); s.equip[5] = Some(alw_core::session::Stack::new("ether_shield", None)); s.anim.guard = 1.0; }
            "fosse" => { // la Fosse, sous la Prison des Sans-Noms : le Geôlier éternel éveillé
                for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11", "a2_12", "a2_13", "a2_14", "a2_15"] { let _ = s.camp_do(&format!("quete {q} terminee")); }
                let c = alw_core::aetheria::world(alw_core::aetheria::citadelle().cachots.fosse_c); s.player.fly = true; s.player.p = [c[0] as f64 + 7.5, c[1] as f64 + 1.0, c[2] as f64 + 7.5]; }
            "cachots" => { // la Prison des Sans-Noms : le couloir sécurisé, ses cellules, les yeux de cristal qui le balaient
                for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11", "a2_12", "a2_13"] { let _ = s.camp_do(&format!("quete {q} terminee")); }
                let p = &alw_core::aetheria::citadelle().cachots; let (lo, hi) = (alw_core::aetheria::world(p.cellules.0), alw_core::aetheria::world(p.cellules.1)); s.player.fly = true; s.creative = true;
                s.player.p = [lo[0] as f64 - 2.5, lo[1] as f64 + 2.4, (lo[2] + hi[2]) as f64 * 0.5 + 0.5]; } // depuis la porte de la salle de surveillance
            "chronos" | "originel" => { // Chronos éveillé sur le toit du Temple de l'Infini ; les archives du Sanctuaire originel et leurs projections
                let n = if k == "chronos" { 18 } else { 19 }; for q in 1..=n { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } let z = alw_core::aetheria::infini(); s.player.fly = true;
                let a = |q: [i32; 3]| alw_core::aetheria::depuis_ancien(3, q); s.player.p = if k == "chronos" { w(a([9, z.toit + 3, 674])) } else { w(a([9, 10, 547])) }; }
            "crise" => { // la nuit sans Éther : la place du Puits, la gemme violette, la nuit
                for q in 1..=20 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } s.player.fly = true; s.player.p = w([alw_core::aetheria::PLAZA[0] + 22, alw_core::aetheria::L0 + 9, alw_core::aetheria::PLAZA[1] - 30]); }
            "profondeurs" => { // le niveau −64 : l'anneau du récepteur, les fenêtres sur la chambre, la sentinelle
                for q in 1..=21 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } let _ = s.camp_do("quete a2_22 acceptee"); s.player.fly = true;
                let (pu, pw) = (alw_core::aetheria::PLAZA[0], alw_core::aetheria::PLAZA[1]); s.player.p = w([pu - 17, 4, pw + 6]); }
            "decor" => { // le mobilier d'une rue de la ville moyenne : un banc entre deux pots, des réverbères, des fougères
                s.player.fly = true; s.creative = true; s.player.p = w([57, 55, 186]); }
            k if alw_core::aeth_patrons::palais::vue(k).is_some() => { // le palais de l'Éternité : ses salles (aeth_palais.rs, VUES)
                let (c, _) = alw_core::aeth_patrons::palais::vue(k).unwrap(); s.player.fly = true; s.creative = true; s.player.p = w(c); }
            "maison" => { // l'intérieur d'une maison de la ville basse : le salon, ses meubles, son tapis, son lustre
                s.player.fly = true; s.creative = true; let (r, y, _) = alw_core::aetheria::placed_near("maison résidentielle", alw_core::aetheria::PLAZA).unwrap_or(([0, 0, 4, 4], 22, 0));
                s.player.p = w([(r[0] + r[2]) / 2 + 1, y + 2, (r[1] + r[3]) / 2 + 1]); }
            "siege" => { // le siège du palais : la grande porte et sa herse, la garde sur les marches
                for q in 1..=28 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } for f in ["aeth_faction_libres", "aeth_faction_choisie"] { s.camp.flags.insert(f.into()); }
                s.creative = true; s.player.fly = true; let m = alw_core::siege::marches(); s.player.p = w([m[0] + 14, m[1] + 6, m[2] + 22]); }
            "duel" => { // le dernier adversaire : Seraphis devant le trône, entre ses deux piliers d'or
                for q in 1..=29 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } for f in ["aeth_faction_libres", "aeth_faction_choisie"] { s.camp.flags.insert(f.into()); }
                s.creative = true; s.player.fly = true; s.player.p = w(alw_core::aetheria::palais(7, 6, 19)); }
            "age_ordre" | "age_libres" => { // les cinq âges : la cité après la victoire (le monument du parvis, la garde aux couleurs du vainqueur)
                let f = &k[4..]; for q in 1..=30 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); }
                for x in [format!("aeth_faction_{f}"), "aeth_faction_choisie".into(), "aeth_victoire".into(), format!("aeth_vainqueur_{f}"), "aeth_ceremonie_vue".into()] { s.camp.flags.insert(x); }
                s.creative = true; s.player.fly = true; s.player.p = w([9, alw_core::aetheria::L5 + 5, 55]); }
            "gouvernement" | "passage" => { // l'acte VIII : le nouveau gouvernement (les Libres Penseurs) dans la salle du Conseil ; le passage ouvert derrière le trône
                for q in 1..=30 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); }
                for f in ["aeth_faction_libres", "aeth_faction_choisie", "aeth_dernier_vaincu", "aeth_vaincu_seraphis", "aeth_sort_prison", "aeth_sort_decide", "aeth_victoire", "aeth_vainqueur_libres", "aeth_ceremonie_vue"] { s.camp.flags.insert(f.into()); }
                if k == "passage" { let _ = s.camp_do("quete a2_31 terminee"); s.camp.flags.insert("aeth_prisme_ouvert".into()); }
                s.creative = true; s.player.fly = true; s.player.p = w(if k == "passage" { alw_core::aetheria::palais(3, 9, 10) } else { alw_core::aetheria::palais(0, 19, 29) }); }
            "reunion" => { // la réunion des cinq dirigeants, sur le parvis du palais, autour de la table du Conseil
                for q in 1..=24 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } for c in ["seraphis", "elara", "kaelos", "orvann", "lysandra"] { let _ = s.camp_do(&format!("place {c}")); }
                s.player.fly = true; s.player.p = w([alw_core::aetheria::PALACE[0] + 3, alw_core::aetheria::L5 + 3, alw_core::aetheria::PALACE[1] + 47]); }
            "quartier" => { // la guerre des quartiers : l'étendard du Conseil devant le quartier commerçant, ses défenseurs
                for q in 1..=26 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } for f in ["aeth_faction_ordre", "aeth_faction_choisie"] { s.camp.flags.insert(f.into()); }
                s.creative = true; s.player.fly = true; let e = alw_core::guerre::etendards()[1].unwrap(); s.player.p = w([e.pied[0] + 9, e.pied[1] + 3, e.pied[2] + 6]); }
            "azrael" => { // le récepteur : Azrael, l'Aethérien, dans l'anneau ; un socle de stabilisateur ; les fenêtres sur la chambre
                for q in 1..=23 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } for f in ["aeth_systemes", "aeth_crise_finie", "aeth_sentinelle", "aeth_tourelles_coupees"] { s.camp.flags.insert(f.into()); }
                s.creative = true; s.player.fly = true; let (pu, pw) = (alw_core::aetheria::PLAZA[0], alw_core::aetheria::PLAZA[1]); s.player.p = w([pu - 17, 3, pw + 6]); }
            "noyau" => { // le noyau d'AION : la colonne de cristal violette, les pupitres, Naelia
                for q in 1..=22 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } s.camp.flags.insert("aeth_tourelles_coupees".into()); s.player.fly = true;
                let (pu, pw) = (alw_core::aetheria::PLAZA[0], alw_core::aetheria::PLAZA[1]); s.player.p = w([pu - 26, 6, pw + 4]); }
            "temple" => { // le Temple de l'Infini, de face, depuis le parvis : le portique, le fronton doré, les tours
                for q in 1..=16 { let _ = s.camp_do(&format!("quete a2_{q:02} terminee")); } let z = alw_core::aetheria::infini(); s.player.fly = true; s.player.p = w(alw_core::aetheria::depuis_ancien(3, [-10, z.gp + 7, 609])); }
            "sanctuaire" | "infini" => { // le Sanctuaire interdit (l'avenue des colonnes, les rochers flottants, le temple) ; la salle des plateformes suspendues
                for k in 1..=17 { let _ = s.camp_do(&format!("quete a2_{k:02} terminee")); } let z = alw_core::aetheria::infini(); s.player.fly = true;
                let a = |q: [i32; 3]| alw_core::aetheria::depuis_ancien(3, q); s.player.p = if k == "sanctuaire" { w(a([26, z.gp + 16, 540])) } else { w(a([2, z.f + 5, 655])) }; }
            "vision" => { // la Vision d'Éther au-dessus du poste des Gardiens : les gardes marqués d'une lueur rouge
                for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11", "a2_12", "a2_13"] { let _ = s.camp_do(&format!("quete {q} terminee")); }
                let f = alw_core::aetheria::world(alw_core::aetheria::citadelle().poste); s.player.fly = true; s.player.p = [f[0] as f64 + 30.0, f[1] as f64 + 14.0, f[2] as f64 + 26.0]; }
            "citadelle" | "poste" => { // la Citadelle rebelle : la forteresse et ses camps, vus de haut ; le poste des Gardiens
                for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11", "a2_12"] { let _ = s.camp_do(&format!("quete {q} terminee")); }
                let ci = alw_core::aetheria::citadelle(); let f = alw_core::aetheria::world(if k == "citadelle" { ci.fort } else { ci.poste }); s.player.fly = true;
                s.player.p = if k == "citadelle" { [f[0] as f64 - 62.0, f[1] as f64 + 34.0, f[2] as f64 - 44.0] } else { [f[0] as f64 + 46.0, f[1] as f64 + 20.0, f[2] as f64 + 40.0] }; }
            "lave" => { // la lave de près : le fleuve de la halle d'Héphaïstos, ses étincelles
                let f = alw_core::aetheria::forge(); let (g, _) = f.geants[0]; let c = alw_core::aetheria::world([0, 0, 0]); s.player.fly = true; s.player.p = [g[0] + c[0] as f64 + 4.5, g[1] + 0.6, g[2] + c[2] as f64 + 5.0]; }
            "primordiale" => { // la Forge primordiale, au cœur du volcan : le moule, la douve, le Titan de Bronze éveillé
                for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09", "a2_10", "a2_11"] { let _ = s.camp_do(&format!("quete {q} terminee")); }
                let c = alw_core::session::Session::primo_centre(); s.player.fly = true; s.player.p = [c[0] + 14.0, c[1] + 7.0, c[2] + 10.0]; }
            "antre" => { // la forge d'Héphaïstos, au cœur du volcan : la halle, le maître des forges à son enclume
                let f = alw_core::aetheria::forge(); let (g, _) = f.geants[0]; let c = alw_core::aetheria::world([0, 0, 0]); s.player.fly = true; s.player.p = [g[0] + c[0] as f64 + 9.0, g[1] + 9.0, g[2] + c[2] as f64 + 21.0]; }
            "temple" => { // un temple d'Héphaïstos et une maison de géant, dans la Forge
                let f = alw_core::aetheria::forge(); let t = f.lieux.get(3).copied().unwrap_or((0, -500)); s.player.fly = true; s.player.p = w([t.0 + 26, 40, t.1 + 26]); }
            "volcan" => { // le grand volcan de la Forge des Titans, vu depuis l'arrivée du deuxième pont
                let c = alw_core::aetheria::LANDS[1].1; s.player.fly = true; s.player.p = w([c[0] - 40, 75, c[1] + 25]); /* (au cœur de la Forge, côté pont : le volcan à moins de deux cents blocs, dans les morceaux chargés) */ }
            "forge" => { // l'acte III : la Forge des Titans, devant l'atelier, ses dalles de détection, NEXUS réparé à vos côtés
                for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07", "a2_08", "a2_09"] { let _ = s.camp_do(&format!("quete {q} terminee")); } let _ = s.camp_do("quete a2_10 acceptee"); let _ = s.camp_do("place nexus"); let _ = s.camp_do("drapeau aeth_nexus");
                // un géant forgeron à son enclume, vu de trois quarts ; NEXUS à vos côtés
                let f = alw_core::aetheria::forge(); let (g, yaw) = f.geants.get(1).copied().unwrap_or(([0.0, 30.0, -580.0], 0.0)); let c = alw_core::aetheria::world([0, 0, 0]);
                let (fx, fz) = (yaw.sin(), yaw.cos()); let (lx, lz) = (-fz, fx); s.player.fly = true;
                s.player.p = [g[0] + c[0] as f64 + fx * 9.0 + lx * 7.0, g[1] + 3.5, g[2] + c[2] as f64 + fz * 9.0 + lz * 7.0];
                if let Some(n) = s.camp.npcs.get_mut("nexus") { n.at = [g[0] + c[0] as f64 + fx * 6.0 + lx * 3.0, g[1], g[2] + c[2] as f64 + fz * 6.0 + lz * 3.0]; } s.forge_tick(0.1); }
            "origines" => { // le Laboratoire des Origines : la chambre de confinement du sujet zéro, ses cuves brisées
                for q in ["a2_01", "a2_02", "a2_03", "a2_04", "a2_05", "a2_06", "a2_07"] { let _ = s.camp_do(&format!("quete {q} terminee")); } let _ = s.camp_do("quete a2_08 acceptee");
                let p = alw_core::origines::spot(5); s.player.fly = true; s.player.p = [p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5]; s.origines_wake(); }
            "labo" => { // l'acte II : devant le perron du laboratoire des Terres corrompues, les cages, les créatures ; la quête en cours
                for q in ["a2_01", "a2_02", "a2_03", "a2_04"] { let _ = s.camp_do(&format!("quete {q} terminee")); } let _ = s.camp_do("quete a2_05 terminee"); let _ = s.camp_do("quete a2_06 acceptee"); let _ = s.camp_do("place ilyan");
                let (r, y, _) = alw_core::aetheria::labo().unwrap_or(([0, 0, 0, 0], 22, 20)); s.player.fly = true; s.player.p = w([r[2] + 22, y + 5, (r[1] + r[3]) / 2 + 9]); s.terres_tick(1.0); }
            "conseil" => { s.player.fly = true; s.player.p = w([alw_core::aetheria::HALL_CONSEIL[0] + 45, alw_core::aetheria::L5 + 12, alw_core::aetheria::HALL_CONSEIL[1] + 40]); } // l'hôtel du Conseil
            "piquenique" => { s.player.fly = true; s.player.p = w([28, alw_core::aetheria::L0 + 4, alw_core::aetheria::PLAZA[1] + 12]); } // un pique-nique dans les jardins de la couronne du Puits
            "dessous" => { s.player.fly = true; s.player.p = w([260, 12, 640]); } // loin de l'île, en dessous de son bord : la pointe renversée et la mer de nuages
            "chute" => { s.player.fly = true; s.player.p = w([48, alw_core::aetheria::L0 - 4, alw_core::aetheria::capital_r(std::f64::consts::FRAC_PI_2) as i32 + 50]); } // hors de l'île, au sud : les canaux qui tombent dans le vide
            "dessous_ile" => { s.player.fly = true; s.player.p = w([150, 10, 690]); }
            "secret" => { s.player.fly = true; let (c, d) = alw_core::aetheria::secrets()[0]; s.player.p = w([c[0] - 4 * d[0], c[1] + 1, c[2] - 4 * d[1]]); s.hour = 12.0; } // dans la cache d'un passage secret, face au coffre
            "amas" => { s.player.fly = true; let am = alw_core::aetheria::amas(); let (c, a) = am.iter().copied().filter(|x| x.0[2] > 150).next().unwrap_or(am[0]); s.player.p = w([c[0] + (a.cos() * 13.0) as i32 + (-a.sin() * 5.0) as i32, c[1] + 2, c[2] + (a.sin() * 13.0) as i32 + (a.cos() * 5.0) as i32]); } // un amas de roche au bord de l'île, vu du vide
            "dessous_veines" => { s.player.fly = true; s.player.p = w([240, 5, 494]); } // tout contre le dessous, sous le bord sud : la roche, la terre, les veines d'Éther
            "dessous_pres" => { s.player.fly = true; s.player.p = w([260, 4, 600]); } // sous le bord sud-est, tout près : les pointes, la roche, les veines // l'île légèrement par en dessous, depuis le sud : la falaise, sa pointe renversée, la ville au-dessus
            "escalier" => { s.player.fly = true; let e = alw_core::aetheria::escaliers(); let (h, d) = e[e.len() / 3]; s.player.p = w([h[0] + 15 * d[0] + 2 * d[1], h[1] - alw_core::aetheria::STEP + 3, h[2] + 15 * d[1] + 2 * d[0]]); } // au pied d'un escalier de terrasse
            "galerie" => { s.player.fly = true; s.player.p = w([-88, alw_core::aetheria::GAL_Y + 2, -110]); } // dans l'anneau des galeries, vers une salle de distribution
            "logement" => { s.player.fly = true; let l = &alw_core::aetheria::a_vendre()[0]; let i = &alw_core::aetheria::cadastre()[l.inst]; let (du, dw): (i32, i32) = match i.rot { 0 => (0, 1), 1 => (1, 0), 2 => (0, -1), _ => (-1, 0) };
                s.player.p = w([i.acces[0] + 2 * du + 3 * dw.abs(), i.y + 4, i.acces[1] + 2 * dw + 3 * du.abs()]); } // une habitation à vendre, son panneau
            "colline" => { s.player.fly = true; s.player.p = w([330, alw_core::aetheria::L0 + 40, 560]); } // au sud-est, au-dessus du vide : la falaise, le quartier résidentiel
            // la galerie des patrons de la capitale (aetheria::GALERIE) : « gal_<k>_face » (trois quarts avant, depuis le
            // sud-ouest, comme la vue isométrique des planches), « gal_<k>_dos » (trois quarts arrière), « gal_<k>_int »
            g if g.starts_with("gal_") => { let (k, vue) = gal_vue(g); let (cam, _) = gal_cam(k, vue); s.player.fly = true; s.creative = true; s.player.p = cam; }
            // le catalogue des patrons (ALW_CATALOGUE) : de trois quarts face, assez loin pour tout voir
            c if c.starts_with("cat_") => { let i: usize = c[4..].parse().unwrap_or(0); let m = &alw_core::aeth_patrons::MODELS[i]; let (wd, d, ht) = m.size; let o = alw_core::aetheria::catalogue_spot(i);
                let dd = wd.max(d).max(ht) as f64 * 1.15 + 10.0; s.player.fly = true; let b = w(o); s.player.p = [b[0] - dd * 0.55, b[1] + ht as f64 * 0.35 + dd * 0.3, b[2] + dd * 0.9]; } // de loin, à hauteur du rempart : falaises, murs et terrasses jusqu'au palais
            "terres" => { let l = alw_core::aetheria::LANDS[0].1; s.player.fly = true; s.player.p = w([l[0] + 150, alw_core::aetheria::L0 + 40, l[1] - 90]); }
            _ => {}
        }
        let t = Instant::now(); while t.elapsed().as_secs_f64() < 12.0 { pump(&mut s, &mut g); for _ in 0..3 { s.vit = [100.0; 3]; s.tick(dt, none, Actions::default()); } if s.world.waiting() == 0 && t.elapsed().as_secs_f64() > 3.0 { break; } }
        match k { "pont" => { let b = alw_core::aetheria::gates()[2].barrier[alw_core::aetheria::gates()[2].barrier.len() / 2]; look_at(&mut s, [b[0] as f64 + 0.5, b[1] as f64, b[2] as f64 + 0.5]); }
            "terres" => { let l = alw_core::aetheria::LANDS[0].1; look_at(&mut s, w([l[0], alw_core::aetheria::L0 + 6, l[1]])); }
            "nuit" | "jour" | "soir" => { let (_, f) = alw_core::aetheria::street_view(); look_at(&mut s, [f[0] as f64 + 0.5, f[1] as f64, f[2] as f64 + 0.5]); }
            "rue" => { let (_, f) = alw_core::aetheria::street_view(); look_at(&mut s, [f[0] as f64 + 0.5, f[1] as f64, f[2] as f64 + 0.5]); }
            "ruelle" => { let (_, f) = alw_core::aetheria::street_view_of(1, 1); look_at(&mut s, [f[0] as f64 + 0.5, f[1] as f64 + 1.0, f[2] as f64 + 0.5]); }
            "palais" => { let p = alw_core::aetheria::PALACE; look_at(&mut s, w([p[0], alw_core::aetheria::L5 + 30, p[1]])) }
            g if g.starts_with("gal_") => { let (k, vue) = gal_vue(g); let (_, t) = gal_cam(k, vue); look_at(&mut s, t); }
            c if c.starts_with("cat_") => { let i: usize = c[4..].parse().unwrap_or(0); let ht = alw_core::aeth_patrons::MODELS[i].size.2; let o = alw_core::aetheria::catalogue_spot(i); look_at(&mut s, w([o[0], o[1] + ht * 2 / 5, o[2]])); }
            "puits" => look_at(&mut s, w([0, alw_core::aetheria::L0 - 8, alw_core::aetheria::PLAZA[1] - 4])),
            "pnj" => { let gr = |r: f64| alw_core::aetheria::ground(alw_core::aetheria::DIMS[0].center[0] as f64 + r, alw_core::aetheria::DIMS[0].center[1] as f64 + 0.5).unwrap_or(30.0); let g = gr(187.5); s.player.p[1] = (174..187).map(|r: i32| gr(r as f64)).fold(g, f64::max).ceil() + 1.5; /* au-dessus des marches entre l'œil et eux */ let t = [s.player.p[0] + 13.0, g + 1.6, s.player.p[2]]; look_at(&mut s, t) }
            "naelia" => { let r = alw_core::aetheria::refuge(); look_at(&mut s, w([r[0], r[1] + 1, r[2]])) }
            "bouclier" => { let f = alw_core::aetheria::forge(); let (g, _) = f.geants[0]; let c = alw_core::aetheria::world([0, 0, 0]); look_at(&mut s, [g[0] + c[0] as f64, g[1] + 3.0, g[2] + c[2] as f64]); }
            "antre" => { let f = alw_core::aetheria::forge(); let (g, _) = f.geants[0]; let c = alw_core::aetheria::world([0, 0, 0]); look_at(&mut s, [g[0] + c[0] as f64, g[1] + 4.0, g[2] + c[2] as f64]); }
            "fosse" => { let c = alw_core::aetheria::world(alw_core::aetheria::citadelle().cachots.fosse_c); let c = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]; let sp = alw_core::hostile::species("geolier");
                if let Some(i) = s.horde.foes.iter().position(|f| Some(f.sp) == sp && f.dead == 0.0) { s.horde.foes[i].p = c; s.horde.foes[i].yaw = 0.8; s.horde.foes[i].speed = 0.0; }
                s.player.p = [c[0] + 4.5, c[1] + 0.6, c[2] + 5.5]; look_at(&mut s, [c[0], c[1] + 2.0, c[2]]); }
            "cachots" => { let p = &alw_core::aetheria::citadelle().cachots; let (lo, hi) = (alw_core::aetheria::world(p.cellules.0), alw_core::aetheria::world(p.cellules.1)); look_at(&mut s, [hi[0] as f64, lo[1] as f64 + 1.6, (lo[2] + hi[2]) as f64 * 0.5 + 0.5]); }
            "ponts" => { look_at(&mut s, w([900, 20, 40])); }
            "cour" => { let y = alw_core::aetheria::walk_level(-129, 294) as i32; look_at(&mut s, w([-129, y, 294])); }
            "sanctuaire" => { let z = alw_core::aetheria::infini(); look_at(&mut s, w(alw_core::aetheria::depuis_ancien(3, [0, z.f + 10, 650]))); }
            "temple" => { let z = alw_core::aetheria::infini(); look_at(&mut s, w(alw_core::aetheria::depuis_ancien(3, [0, z.f + 14, 640]))); }
            "crise" => { look_at(&mut s, w([alw_core::aetheria::PLAZA[0], alw_core::aetheria::L0 + 6, alw_core::aetheria::PLAZA[1]])); }
            "decor" => { look_at(&mut s, w([51, 50, 179])); }
            k if alw_core::aeth_patrons::palais::vue(k).is_some() => { let (_, t) = alw_core::aeth_patrons::palais::vue(k).unwrap(); look_at(&mut s, w(t)); }
            "maison" => { let (r, y, _) = alw_core::aetheria::placed_near("maison résidentielle", alw_core::aetheria::PLAZA).unwrap_or(([0, 0, 4, 4], 22, 0)); look_at(&mut s, w([r[0] + 1, y + 2, r[1] + 1])); }
            "siege" => { let m = alw_core::siege::marches(); look_at(&mut s, w([m[0], m[1] + 4, m[2] - 5])); }
            "duel" => { look_at(&mut s, w(alw_core::aetheria::palais(0, 5, 8))); }
            "gouvernement" => { look_at(&mut s, w(alw_core::aetheria::palais(0, 15, 41))); }
            "age_ordre" | "age_libres" => { let p = alw_core::aetheria::PALACE; look_at(&mut s, w([p[0], alw_core::aetheria::L5 + 3, p[1] + 44])); }
            "passage" => { look_at(&mut s, w(alw_core::aetheria::palais(0, 5, 3))); }
            "reunion" => { look_at(&mut s, w([alw_core::aetheria::PALACE[0], alw_core::aetheria::L5 + 2, alw_core::aetheria::PALACE[1] + 36])); }
            "quartier" => { let e = alw_core::guerre::etendards()[1].unwrap(); look_at(&mut s, w([e.pied[0], e.pied[1] + 2, e.pied[2]])); }
            "azrael" => { let (pu, pw) = (alw_core::aetheria::PLAZA[0], alw_core::aetheria::PLAZA[1]); let t = s.azrael_ici().map(|i| s.horde.foes[i].p).unwrap_or(w([pu, 1, pw + 15])); look_at(&mut s, [t[0], t[1] + 1.5, t[2]]); }
            "noyau" => { look_at(&mut s, w([alw_core::aetheria::PLAZA[0] - 26, 6, alw_core::aetheria::PLAZA[1] - 6])); }
            "profondeurs" => { look_at(&mut s, w([alw_core::aetheria::PLAZA[0] - 12, 3, alw_core::aetheria::PLAZA[1] - 14])); }
            "chronos" => { let c = alw_core::session::Session::chronos_centre(); let sp = alw_core::hostile::species("chronos");
                if let Some(i) = s.horde.foes.iter().position(|f| Some(f.sp) == sp && f.dead == 0.0) { s.horde.foes[i].p = c; s.horde.foes[i].yaw = 0.7; s.horde.foes[i].speed = 0.0; }
                look_at(&mut s, [c[0], c[1] + 2.5, c[2]]); }
            "originel" => { look_at(&mut s, w(alw_core::aetheria::depuis_ancien(3, [-2, 8, 528]))); }
            "infini" => { let z = alw_core::aetheria::infini(); look_at(&mut s, w(alw_core::aetheria::depuis_ancien(3, [18, z.f - 1, 665]))); }
            "vision" => { let f = alw_core::aetheria::world(alw_core::aetheria::citadelle().poste); look_at(&mut s, [f[0] as f64, f[1] as f64, f[2] as f64]); s.aeth.ether = 100.0; s.aeth.pouvoirs.sel = 0; let _ = s.pouvoir(); }
            "citadelle" | "poste" => { let ci = alw_core::aetheria::citadelle(); let f = alw_core::aetheria::world(if k == "citadelle" { ci.fort } else { ci.poste }); look_at(&mut s, [f[0] as f64, f[1] as f64 + 2.0, f[2] as f64]); }
            "lave" => { let f = alw_core::aetheria::forge(); let (g, _) = f.geants[0]; let c = alw_core::aetheria::world([0, 0, 0]); look_at(&mut s, [g[0] + c[0] as f64, g[1] - 1.0, g[2] + c[2] as f64 + 11.0]); }
            "primordiale" => { // le Titan éveillé, vu de trois quarts à bonne distance (sinon il vient se coller à la caméra)
                let c = alw_core::session::Session::primo_centre(); let sp = alw_core::hostile::species("titan_bronze");
                let t = s.horde.foes.iter().position(|f| Some(f.sp) == sp && f.dead == 0.0);
                if let Some(i) = t { s.horde.foes[i].p = [c[0], c[1], c[2]]; s.horde.foes[i].yaw = 0.6; s.horde.foes[i].speed = 0.0; s.player.p = [c[0] + 6.5, c[1] + 3.0, c[2] + 9.0]; look_at(&mut s, [c[0], c[1] + 4.5, c[2]]); }
                else { look_at(&mut s, [c[0], c[1] + 3.0, c[2]]); } }
            "temple" => { let f = alw_core::aetheria::forge(); let t = f.lieux.get(3).copied().unwrap_or((0, -500)); look_at(&mut s, w([t.0, 30, t.1])); }
            "volcan" => { let v = alw_core::aetheria::volcan_centre(); look_at(&mut s, w([v[0], 105, v[1]])); }
            "forge" => { let f = alw_core::aetheria::forge(); let (g, _) = f.geants.get(1).copied().unwrap_or(([0.0, 30.0, -580.0], 0.0)); let c = alw_core::aetheria::world([0, 0, 0]); look_at(&mut s, [g[0] + c[0] as f64, g[1] + 2.5, g[2] + c[2] as f64]); }
            "origines" => { let (lo, hi) = alw_core::origines::room_box(5).unwrap_or(([0; 3], [0; 3])); look_at(&mut s, [(lo[0] + hi[0]) as f64 / 2.0 + 0.5, lo[1] as f64 + 1.5, (lo[2] + hi[2]) as f64 / 2.0 + 0.5]); }
            "labo" => { let (r, y, _) = alw_core::aetheria::labo().unwrap_or(([0, 0, 0, 0], 22, 20)); look_at(&mut s, w([(r[0] + r[2]) / 2, y + 7, (r[1] + r[3]) / 2])); }
            "conseil" => look_at(&mut s, w([alw_core::aetheria::HALL_CONSEIL[0], alw_core::aetheria::L5 + 8, alw_core::aetheria::HALL_CONSEIL[1]])),
            "piquenique" => look_at(&mut s, w([20, alw_core::aetheria::L0 + 1, alw_core::aetheria::PLAZA[1] + 4])),
            "dessous" => look_at(&mut s, w([0, -170, 0])),
            "dessous_ile" => look_at(&mut s, w([0, 38, 380])),
            "secret" => { let (c, _) = alw_core::aetheria::secrets()[0]; look_at(&mut s, w([c[0], c[1], c[2]])); }
            "amas" => { let am = alw_core::aetheria::amas(); let (c, _) = am.iter().copied().filter(|x| x.0[2] > 150).next().unwrap_or(am[0]); look_at(&mut s, w([c[0], c[1] - 1, c[2]])); }
            "dessous_veines" => look_at(&mut s, w([236, 15, 462])),
            "dessous_pres" => look_at(&mut s, w([190, -20, 420])),
            "escalier" => { let e = alw_core::aetheria::escaliers(); let (h, _) = e[e.len() / 3]; look_at(&mut s, w([h[0], h[1] + 1, h[2]])); }
            "galerie" => look_at(&mut s, w([-110, alw_core::aetheria::GAL_Y + 2, -110])),
            "logement" => { let l = &alw_core::aetheria::a_vendre()[0]; let i = &alw_core::aetheria::cadastre()[l.inst]; look_at(&mut s, w([(i.r[0] + i.r[2]) / 2, i.y + 4, (i.r[1] + i.r[3]) / 2])); }
            "chute" => look_at(&mut s, w([8, alw_core::aetheria::L0 - 14, alw_core::aetheria::capital_r(std::f64::consts::FRAC_PI_2) as i32 - 6])),
            _ => look_at(&mut s, palace) }
        let fondu = s.aeth.here; if s.in_aetheria() { s.aeth.here = 1.0; s.tick(0.0, none, Actions::default()); } // la lumière d'Aethéria telle qu'on la voit passé les deux premières secondes (elle s'installe en fondu)
        println!("{scene} : Aethéria {} (fondu {fondu:.2}) ; joueur {:?} ; chunks {} ; en attente {}", s.in_aetheria(), s.player.p, s.world.loaded(), s.world.waiting()); s.notes.clear();
    }
    if scene == "chargement" {
        let w = WorldGen::new(SEED); let (x, z) = (s.player.p[0] + 700.0, s.player.p[2]); let h = w.column(x, z).h.max(w.column(x, z).water);
        s.player.p = [x, h + 30.0, z]; let f = view::norm([1.0, -0.2, 0.35]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
        let t = Instant::now(); let mut far = false;
        while t.elapsed().as_secs_f64() < 10.0 { let (b, gone) = s.sync(); for c in b { if c.lod == alw_core::stream::FAR { far = true; } g.upload(c); } for k in gone { g.forget(k); } if far && t.elapsed().as_secs_f64() > 0.4 { break; } std::thread::sleep(std::time::Duration::from_millis(5)); }
        println!("chargement : {} chunks prêts, horizon {far}, en attente {}", s.world.loaded(), s.world.waiting()); s.tick(0.0, none, Actions::default());
    }
    if scene == "taiga" {
        if s.hour > 20.0 { s.weather.snap(Kind::Clair); } // les aurores ne se voient que par ciel dégagé
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..500 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(alw_core::biome::Biome::Taiga) > 0.97 && c.water == 0.0 && c.path == 0.0 { found = Some((x, z, a, c.h)); break 'p; } } }
        println!("taïga : {found:?}"); if let Some((x, z, a, h)) = found { s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [x, h + 4.0, z]; let f = view::norm([a.cos(), -0.12, a.sin()]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); g.settle(); pump(&mut s, &mut g); g.settle(); s.taiga = 1.0; s.tick(0.0, none, Actions::default()); }
    }
    if scene == "foret" {
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..500 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(alw_core::biome::Biome::DeepForest) > 0.97 && c.water == 0.0 && c.path == 0.0 { found = Some((x, z, a, c.h)); break 'p; } } }
        println!("forêt : {found:?}"); if let Some((x, z, a, h)) = found { s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [x, h + 1.0, z]; let f = view::norm([a.cos(), 0.1, a.sin()]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); g.settle(); pump(&mut s, &mut g); g.settle(); s.tick(0.0, none, Actions::default()); s.deep = 1.0; s.tick(0.0, none, Actions::default()); }
    }
    if scene == "taiga_faune" || scene == "virevoltant" {
        // Le cœur du biome, au sol ; on y pose la faune et une piste de pas dans la neige devant la caméra.
        let b = if scene == "virevoltant" { alw_core::biome::Biome::Steppe } else { alw_core::biome::Biome::Taiga };
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..500 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(b) > 0.97 && c.water == 0.0 && c.path == 0.0 && c.forest < 0.5 { found = Some((x, z, a)); break 'p; } } }
        println!("{scene} : {found:?}");
        if let Some((x, z, a)) = found {
            s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [x, 100.0, z]; g.settle(); pump(&mut s, &mut g); g.settle();
            let gy = |s: &Session, x: f64, z: f64| { let mut y = 120; while y > 2 && !s.world.get(x.floor() as i32, y, z.floor() as i32).is_some_and(alw_core::blocks::is_solid) { y -= 1; } y as f64 + 1.0 };
            let (dx, dz) = (a.cos(), a.sin()); let (sx, sz) = (-dz, dx); let at = |k: f64, l: f64| (x + dx * k + sx * l, z + dz * k + sz * l);
            s.player.p = [x, gy(&s, x, z) + 1.4, z]; let f = view::norm([dx, -0.22, dz]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
            use alw_core::wild::{snow_at, Kind, Print}; use alw_core::player::Voxels;
            if scene == "taiga_faune" {
                let (fx, fz) = at(9.0, 2.0); s.wild.put(Kind::Fox, [fx, gy(&s, fx, fz), fz], s.player.yaw + 1.2, false);
                let (hx, hz) = at(6.5, -2.2); s.wild.put(Kind::Hare, [hx, gy(&s, hx, hz), hz], s.player.yaw - 0.9, false);
                let (cx, cz) = at(11.0, -1.0); s.wild.put(Kind::Crow, [cx, gy(&s, cx, cz) + 3.5, cz], s.player.yaw + 1.6, true);
                let (cx, cz) = at(8.0, 0.5); s.wild.put(Kind::Crow, [cx, gy(&s, cx, cz), cz], s.player.yaw + 2.6, false);
                for i in 0..14 { let k = 1.5 + i as f64 * 0.62; let side = if i % 2 == 0 { 0.13 } else { -0.13 }; let (px, pz) = at(k, side + 0.6 * (k * 0.3).sin()); let y = gy(&s, px, pz); if let Some(top) = snow_at(&s.world, px, y, pz) { s.wild.prints.push(Print { p: [px, top + 0.004, pz], yaw: s.player.yaw, age: 0.0, small: false }); } }
            } else { for (k, l) in [(4.5, -0.8), (7.5, 1.4), (11.0, -0.4)] { let (tx, tz) = at(k, l); s.wild.put(Kind::Tumble, [tx, gy(&s, tx, tz), tz], 0.0, false); } s.steppe = 1.0; }
            s.taiga = if scene == "taiga_faune" { 1.0 } else { 0.0 }; s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "tronc_creux" {
        // Le bout du tronc creux couché le plus proche, vu dans l'axe : on doit voir à travers.
        use alw_core::blocks::{idx, BLOCKS, CH, CX}; let w = WorldGen::new(SEED); let mut found = None;
        'g: for r in 1..60i32 { for dz in -r..=r { for dx in -r..=r { if dx.abs().max(dz.abs()) != r { continue; } let v = w.gen_chunk(dx, dz);
            for y in 2..CH - 2 { for z in 2..CX - 2 { for x in 2..CX - 2 { let n = BLOCKS[v[idx(x, y, z)] as usize].name; if !n.contains("_hollow_") { continue; }
                let ax = if n.ends_with("_x") { (1i32, 0i32) } else { (0, 1) }; let back = v[idx((x as i32 - ax.0) as usize, y, (z as i32 - ax.1) as usize)];
                if back == 0 { found = Some((dx * 32 + x as i32, y as i32, dz * 32 + z as i32, ax)); break 'g; } } } } } } }
        println!("tronc creux : {found:?}");
        if let Some((x, y, z, ax)) = found { let (cx, cy, cz) = (x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5); let e = [cx - ax.0 as f64 * 3.2 + ax.1 as f64 * 0.9, cy + 0.9, cz - ax.1 as f64 * 3.2 + ax.0 as f64 * 0.9]; s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [e[0], e[1] - 1.62, e[2]]; pump(&mut s, &mut g); let f = view::norm([cx - e[0], cy - e[1], cz - e[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); s.tick(0.0, none, Actions::default()); }
    }
    if scene == "materiaux" {
        // Une rangée posée devant la caméra : roches et gravier retravaillés, buissons, champignons de chaque couleur.
        use alw_core::blocks::{is_solid, B}; use alw_core::player::Voxels; pump(&mut s, &mut g);
        let (fx, fz) = (s.player.yaw.sin(), s.player.yaw.cos()); let (sx, sz) = (-fz, fx); let gy = |s: &Session, x: f64, z: f64| { let mut y = 120; while y > 2 && !s.world.get(x.floor() as i32, y, z.floor() as i32).is_some_and(is_solid) { y -= 1; } y };
        let mut edits = vec![]; let p = s.player.p;
        for (i, b) in [B::GRANITE, B::LIMESTONE, B::GRAVEL, B::STONE].iter().enumerate() { let (x, z) = (p[0] + fx * 4.0 + sx * (i as f64 * 1.0 - 1.5), p[2] + fz * 4.0 + sz * (i as f64 * 1.0 - 1.5)); let y = gy(&s, x, z); edits.push((x.floor() as i32, y + 1, z.floor() as i32, *b)); }
        for (i, b) in [B::SAGEBRUSH, B::DEAD_BUSH, B::ROWAN, B::BLUEBERRY, B::GLOWCAP, B::GLOWCAP_BLUE, B::GLOWCAP_PINK, B::GLOWCAP_VIOLET, B::GLOWCAP_CYAN].iter().enumerate() { let (x, z) = (p[0] + fx * 2.6 + sx * (i as f64 * 0.9 - 3.6), p[2] + fz * 2.6 + sz * (i as f64 * 0.9 - 3.6)); let y = gy(&s, x, z); edits.push((x.floor() as i32, y + 1, z.floor() as i32, *b)); }
        s.world.edit_many(&edits); pump(&mut s, &mut g); s.player.pitch = -0.32; s.tick(0.0, none, Actions::default());
    }
    if scene == "poutres" {
        // Deux cadres de poutres fines (chêne, épicéa) : montants, traverse, coudes, jambes de force, une longrine de l'un à l'autre ;
        // devant, une clôture qui part d'un bloc de pierre, tourne et vient finir contre un montant.
        use alw_core::blocks::{by_name, is_solid, B}; use alw_core::player::Voxels; use alw_core::shapes::{facing_of, variant}; pump(&mut s, &mut g);
        let (fx, fz) = (s.player.yaw.sin(), s.player.yaw.cos()); let (dx, dz) = if fx.abs() > fz.abs() { (fx.signum() as i32, 0) } else { (0, fz.signum() as i32) }; let (lx, lz) = (-dz, dx);
        let p = s.player.p; let (px, pz) = (p[0].floor() as i32, p[2].floor() as i32); let mut y0 = 120; while y0 > 2 && !s.world.get(px, y0, pz).is_some_and(is_solid) { y0 -= 1; } y0 += 1;
        let at = |d: i32, k: i32| (px + dx * d + lx * k, pz + dz * d + lz * k); let mut e = Vec::new();
        for d in -2..=11 { for k in -6..=6 { let (x, z) = at(d, k); e.push((x, y0 - 1, z, B::STONE)); for h in 0..7 { e.push((x, y0 + h, z, 0)); } } }
        let id = |n: &str| by_name(n).unwrap();
        for (d, sp) in [(5, "oak"), (9, "spruce")] {
            let post = id(&format!("{sp}_post")); let cross = id(&format!("{sp}_post{}", if lx != 0 { "_x" } else { "_z" }));
            for (k, sg) in [(-2, 1), (2, -1)] { let (x, z) = at(d, k); let inward = facing_of((lx * sg) as f64, (lz * sg) as f64);
                for h in 0..3 { e.push((x, y0 + h, z, post)); } e.push((x, y0 + 3, z, variant(id(&format!("{sp}_post_angle")), inward, true, false, false)));
                let (bx, bz) = at(d, k + sg); e.push((bx, y0 + 2, bz, variant(id(&format!("{sp}_post_diag")), inward, false, false, false))); }
            for k in -1..=1 { let (x, z) = at(d, k); e.push((x, y0 + 3, z, cross)); }
        }
        let along = id(if dx != 0 { "oak_post_x" } else { "oak_post_z" }); for d in 6..=8 { let (x, z) = at(d, 0); e.push((x, y0 + 4, z, along)); }
        // la clôture : pierre, quatre clôtures, un coude, et un montant au bout
        let (x, z) = at(2, -5); e.push((x, y0, z, B::STONE)); for k in -4..=-1 { let (x, z) = at(2, k); e.push((x, y0, z, B::FENCE)); }
        for d in [3, 4] { let (x, z) = at(d, -1); e.push((x, y0, z, B::FENCE)); }
        let (x, z) = at(2, 0); e.push((x, y0, z, B::OAK_POST));
        s.world.edit_many(&e); s.third = false; s.sel = 8; let (x, z) = at(-1, 3); s.player.p = [x as f64 + 0.5, y0 as f64, z as f64 + 0.5]; pump(&mut s, &mut g);
        for _ in 0..10 { s.tick(0.05, none, Actions::default()); }
        let (tx, tz) = at(6, -1); let e = s.player.eye(); s.eye = e; s.look = view::norm([tx as f64 + 0.5 - e[0], y0 as f64 + 1.6 - e[1], tz as f64 + 0.5 - e[2]]);
    }
    // Les vestiges souterrains : on arrive devant, comme avec /grotte camp, autel ou caveau.
    // Un lieu de surface (tour, cimetiere, brigands) : on s'y rend, on le regarde de quelques pas, ses gardiens sortis.
    if let Some(k) = scene.strip_prefix("lieu_") { pump(&mut s, &mut g); s.set_creative(true);
        // « _fort » : un mois a passé sans que personne ne s'en prenne au camp — il est au plus fort
        let (k, strong) = match k.strip_suffix("_fort") { Some(b) => (b, true), None => (k, false) }; if strong { let h = s.hour; s.pass_hours(24.0 * 30.0); s.hour = h; }
        let arg = match k.strip_suffix("_dedans") { Some(b) => format!("{b}!"), None => k.to_string() }; let m = s.goto_place(Some(&arg)); println!("{scene} : {m}"); s.third = false; s.sel = 8; pump(&mut s, &mut g);
        for _ in 0..4 { s.tick(0.05, none, Actions::default()); } pump(&mut s, &mut g); let (p, yaw, pitch) = (s.player.p, s.player.yaw, s.player.pitch);
        for _ in 0..30 { s.tick(0.1, none, Actions::default()); } s.player.p = [p[0], s.player.p[1], p[2]]; s.player.yaw = yaw; s.player.pitch = pitch; s.tick(0.0, none, Actions::default()); }
    // Le village pilote : on s'y rend ; « village_maison » lui donne de quoi bâtir et regarde la maison neuve, « village_reserve » ouvre un coffre de sa réserve.
    if scene.starts_with("village_") { pump(&mut s, &mut g); s.set_creative(true); for _ in 0..3 { s.tick(0.1, none, Actions::default()); }
        if let Some(c) = s.pilot_center() { s.player.p = [c[0] as f64 + 0.5, c[1] as f64 + 2.0, c[2] as f64 + 0.5]; s.third = false; pump(&mut s, &mut g); for _ in 0..20 { s.tick(0.1, none, Actions::default()); }
            if scene == "village_maison" { if let Some(e) = s.econ.as_mut() { for (k, n) in alw_core::economie::HOUSE_COST { e.stock.insert(k, n + 10.0); } e.stock.insert("bread", 200.0); e.fed = 1.0; } s.hour = 7.2; s.pass_hours(1.0); for _ in 0..5 { s.tick(0.1, none, Actions::default()); } pump(&mut s, &mut g);
                if let Some(x) = s.econ.as_ref().and_then(|e| e.extra.last().copied()) { let h = x.lot.cell(3, x.y + 3, 3); let t = x.lot.cell(3, x.y + 2, -11); s.player.p = [t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5]; for _ in 0..10 { s.tick(0.1, none, Actions::default()); } let e = s.player.eye(); let d = [h[0] as f64 + 0.5 - e[0], h[1] as f64 - e[1], h[2] as f64 + 0.5 - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); }
                println!("{scene} : {}", s.village_report().replace('\n', " | ")); s.hour = 10.0; s.tick(0.0, none, Actions::default()); }
            // l'entrepôt, posé dès l'arrivée : on le regarde de trois quarts depuis la rue (« _dedans » : du passage, vers le fond)
            if scene.starts_with("village_entrepot") {
                s.hour = 10.0; for _ in 0..10 { s.tick(0.1, none, Actions::default()); } pump(&mut s, &mut g);
                if let Some(x) = s.econ.as_ref().and_then(|e| e.extra.iter().find(|x| x.kind == alw_core::patrons::Kind::Entrepot).copied()) {
                    let inside = scene.ends_with("_dedans"); let (t, h) = if inside { (x.lot.cell(5, x.y + 1, 1), x.lot.cell(5, x.y + 3, 7)) } else { (x.lot.cell(-5, x.y + 4, -9), x.lot.cell(5, x.y + 5, 4)) };
                    s.player.fly = true; s.player.p = [t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5]; for _ in 0..10 { s.tick(0.1, none, Actions::default()); } s.player.p = [t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5];
                    let e = s.player.eye(); let d = [h[0] as f64 + 0.5 - e[0], h[1] as f64 - e[1], h[2] as f64 + 0.5 - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); }
                println!("{scene} : {}", s.village_report().replace('\n', " | ")); s.tick(0.0, none, Actions::default()); }
            // les remparts : la muraille et deux tours, payées ; vus de haut depuis le dehors (« village_tour » : une tour de près)
            // diagnostic de la carte logicielle : « _nolum » retire appliques et lanternes des remparts, « _noclot » leurs barrières
            // « _sans-a+b » : retire les blocs a et b des remparts une fois bâtis (« _sans-rien » : la retouche seule)
            let (scene, strip): (String, Vec<String>) = match scene.split_once("_sans-") { Some((a, b)) => (a.to_string(), b.split('+').map(|x| x.to_string()).collect()), None => (scene.clone(), Vec::new()) };
            // « village_assaut » : la même bande, mais d'un camp laissé trente jours à grandir (archers, épéistes, cavaliers, chef de guerre)
            let strong = scene == "village_assaut"; let scene = if strong { s.pass_hours(24.0 * 30.0); "village_brigands".to_string() } else { scene };
            if scene == "village_muraille" || scene == "village_tour" || scene == "village_porte" || scene == "village_chemin" || scene == "village_garde" || scene == "village_herse" || scene == "village_guet" || scene == "village_brigands" { s.hour = 10.0;
                for k in [alw_core::patrons::Kind::Muraille, alw_core::patrons::Kind::TourDefense, alw_core::patrons::Kind::TourDefense] { if let Some(e) = s.econ.as_mut() { e.project = Some((k, true)); for (id, n) in [("cobblestone", 380.0), ("planks", 120.0), ("oak_log", 60.0), ("iron_ingot", 10.0), ("worn_coin", 60.0), ("bread", 200.0)] { e.stock.insert(id, n); } } for _ in 0..10 { s.tick(0.1, none, Actions::default()); } }
                if let Some((c, r)) = s.econ.as_ref().and_then(alw_core::remparts::ring) { if !strip.is_empty() { use alw_core::player::Voxels; let k = r as i32 + 10; let mut off = Vec::new();
                    for x in c[0] - k..=c[0] + k { for z in c[1] - k..=c[1] + k { let d = ((x - c[0]) as f64).hypot((z - c[1]) as f64); if (d - r).abs() > 9.0 { continue; } for y in 30..110 { if let Some(b) = s.world.get(x, y, z) { let n = alw_core::blocks::BLOCKS[b as usize].name; if strip.iter().any(|p| n.split('@').next() == Some(p.as_str())) { off.push((x, y, z, 0)); } } } } }
                    println!("diagnostic : {} blocs retirés ({strip:?})", off.len()); s.world.edit_many(&off); } }
                pump(&mut s, &mut g);
                // les gardes montent sur les remparts ; la nuit, la herse se baisse
                // un garde en pleine ronde, loin des tours et des portes (on le voit sur le chemin, pas dans un toit)
                let guard = |s: &alw_core::session::Session| { let w = s.econ.as_ref().map(|e| e.watch.entries.clone()).unwrap_or_default();
                    s.town.folk.iter().position(|f| f.job == 8 && f.post.is_some_and(|p| p != alw_core::remparts::AT_LOOKOUT) && f.moving && w.iter().all(|(d, _)| (d[0] - f.p[0]).hypot(d[2] - f.p[2]) > 14.0)) };
                if scene == "village_garde" { for _ in 0..900 { s.hour = 9.0; s.tick(0.1, none, Actions::default()); if guard(&s).is_some() { break; } } println!("garde : {:?}", guard(&s).map(|k| (s.town.folk[k].name.clone(), s.town.folk[k].p))); }
                if scene == "village_herse" { for _ in 0..10 { s.hour = 22.0; s.tick(0.1, none, Actions::default()); } }
                // une bande de brigands au pied de la muraille, à la tombée du soir ; les gardes tirent du chemin de ronde
                if scene == "village_brigands" { for _ in 0..40 { s.hour = 21.1; s.tick(0.25, none, Actions::default()); } let ok = s.raid_now(); for _ in 0..1000 { s.hour = 21.2; s.tick(0.1, none, Actions::default()); }
                    println!("brigands : bande {ok}, {} en vie, {} flèches", s.horde.foes.iter().filter(|f| f.dead == 0.0 && !f.raid.is_empty()).count(), s.arrows.iter().filter(|a| a.npc).count()); }
                // le garde de nuit : il gagne la tour par le chemin de ronde et monte au guet
                let watching = |s: &alw_core::session::Session| s.town.folk.iter().any(|f| f.post == Some(alw_core::remparts::AT_LOOKOUT));
                if scene == "village_guet" { for _ in 0..30 { s.hour = 9.0; s.tick(0.5, none, Actions::default()); } for _ in 0..1200 { s.hour = 22.5; s.tick(0.5, none, Actions::default()); if watching(&s) { break; } } println!("guet : {}", watching(&s));
                    // la capture n'a pas le temps de le laisser faire tout le tour à pied (l'essai du moteur, lui, le suit jusqu'au bout) : on l'y pose
                    if !watching(&s) { let post = s.econ.as_ref().and_then(|e| e.watch.lookout).map(|l| l.1); if let (Some(post), Some(k)) = (post, s.town.folk.iter().position(|f| f.job == 8)) { let f = &mut s.town.folk[k]; f.p = post; f.post = Some(alw_core::remparts::AT_LOOKOUT); } for _ in 0..5 { s.hour = 22.5; s.tick(0.1, none, Actions::default()); } println!("guet (posé) : {}", watching(&s)); } }
                if let Some(e) = s.econ.clone() { if let Some((c, r)) = alw_core::remparts::ring(&e) { let t = e.extra.iter().find(|x| x.kind == alw_core::patrons::Kind::TourDefense).map(|x| [x.lot.o.0 as f64, x.y as f64, x.lot.o.1 as f64]).unwrap_or([c[0] as f64 + r, 64.0, c[1] as f64]);
                    let (dx, dz) = (t[0] - c[0] as f64, t[2] - c[1] as f64); let l = dx.hypot(dz).max(1.0); let (ux, uz) = (dx / l, dz / l); let (sx, sz) = (-uz, ux);
                    let (eye, aim) = if scene == "village_muraille" { ([c[0] as f64 + ux * (r + 30.0) + sx * 30.0, t[1] + 42.0, c[1] as f64 + uz * (r + 30.0) + sz * 30.0], [c[0] as f64, t[1], c[1] as f64]) }
                        else if let Some(f) = guard(&s).filter(|_| scene == "village_garde").map(|k| s.town.folk[k].clone()) { // depuis le village, un peu en avant de lui et au-dessus : le garde sur le chemin de ronde, les merlons derrière
                            let (dx, dz) = (c[0] as f64 - f.p[0], c[1] as f64 - f.p[2]); let l = dx.hypot(dz).max(1.0); let (ix, iz) = (dx / l, dz / l); let (fx, fz) = (f.yaw.sin(), f.yaw.cos());
                            ([f.p[0] + ix * 6.0 + fx * 3.0, f.p[1] + 3.0, f.p[2] + iz * 6.0 + fz * 3.0], [f.p[0], f.p[1] + 1.1, f.p[2]]) }
                        else if let Some(b) = s.horde.foes.iter().find(|f| f.dead == 0.0 && !f.raid.is_empty()).map(|f| f.p).filter(|_| scene == "village_brigands") {
                            // derrière un garde sur le chemin de ronde, la bande en contrebas
                            let g = s.town.folk.iter().filter(|f| f.job == 8 && f.post.is_some()).min_by(|x, y| (x.p[0] - b[0]).hypot(x.p[2] - b[2]).total_cmp(&(y.p[0] - b[0]).hypot(y.p[2] - b[2]))).map(|f| f.p).unwrap_or([b[0], b[1] + 8.0, b[2]]);
                            let (dx, dz) = (b[0] - g[0], b[2] - g[2]); let l = dx.hypot(dz).max(1.0); ([g[0] - dx / l * 4.0, g[1] + 3.2, g[2] - dz / l * 4.0], [b[0], b[1] + 1.0, b[2]]) }
                        else if let Some((_, post)) = e.watch.lookout.filter(|_| scene == "village_guet") { // la galerie de guet vue du dehors, à sa hauteur
                            let (dx, dz) = (post[0] - c[0] as f64, post[2] - c[1] as f64); let l = dx.hypot(dz).max(1.0); let (ox, oz) = (dx / l, dz / l);
                            ([post[0] + ox * 7.0 - oz * 2.0, post[1] + 1.8, post[2] + oz * 7.0 + ox * 2.0], [post[0], post[1] + 1.0, post[2]]) }
                        else if scene == "village_porte" || scene == "village_chemin" || scene == "village_herse" { let p = s.rampart_gates(c, r).first().map(|g| [g.0 as f64 + 0.5, g.1 as f64, g.2 as f64 + 0.5]).unwrap_or(t);
                            // la porte est d'équerre : on la regarde de face, depuis le dehors, dans l'axe de son passage
                            let (dx, dz) = (c[0] as f64 - p[0], c[1] as f64 - p[2]); let (ix, iz) = if dx.abs() > dz.abs() { (dx.signum(), 0.0) } else { (0.0, dz.signum()) };
                            if scene == "village_porte" { ([p[0] - ix * 17.0, p[1] + 6.0, p[2] - iz * 17.0], [p[0], p[1] + 5.0, p[2]]) }
                            else if scene == "village_herse" { ([p[0] - ix * 10.0, p[1] + 3.0, p[2] - iz * 10.0], [p[0], p[1] + 3.0, p[2]]) }
                            else { // sur le chemin de ronde, à une vingtaine de pas de la porte, regardant vers elle
                                let a = (p[2] - c[1] as f64).atan2(p[0] - c[0] as f64) + 22.0 / r; let (wx, wz) = ((c[0] as f64 + a.cos() * r).floor() as i32, (c[1] as f64 + a.sin() * r).floor() as i32);
                                let y = alw_core::remparts::walk_top(&s.world, wx, wz, p[1] as i32 + 5).unwrap_or(p[1] as i32 + 5) as f64 + 1.0;
                                ([wx as f64 + 0.5, y + 1.7, wz as f64 + 0.5], [p[0], y + 1.2, p[2]]) } }
                        else { ([t[0] - ux * 14.0 + sx * 9.0, t[1] + 6.0, t[2] - uz * 14.0 + sz * 9.0], [t[0], t[1] + 6.0, t[2]]) };
                    s.player.fly = true; s.player.p = [eye[0], eye[1] - 1.62, eye[2]]; for _ in 0..20 { s.tick(0.1, none, Actions::default()); } s.player.p = [eye[0], eye[1] - 1.62, eye[2]]; pump(&mut s, &mut g);
                    // le garde a marché pendant ce temps : on le regarde là où il est
                    let aim = match guard(&s).filter(|_| scene == "village_garde") { Some(k) => { let f = &s.town.folk[k]; [f.p[0], f.p[1] + 1.1, f.p[2]] } None => aim };
                    let e2 = s.player.eye(); let d = [aim[0] - e2[0], aim[1] - e2[1], aim[2] - e2[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); } }
                println!("{scene} : {}", s.village_report().replace('\n', " | ")); s.tick(0.0, none, Actions::default()); }
            // un homme de métier au travail : on attend qu'il soit à l'ouvrage, puis on le regarde de quelques pas
            if let Some(job) = match scene.as_str() { "village_bucheron" => Some(2u8), "village_fermier" => Some(1), "village_mineur" => Some(3), _ => None } { s.hour = 8.2; s.player.fly = true;
                for i in 0..2400 { s.tick(0.05, none, Actions::default()); if i % 40 == 0 { s.hour = s.hour.min(11.0); pump(&mut s, &mut g); } if s.town.folk.iter().any(|f| f.job == job && f.working && f.task.is_some() && f.work_t > 4.0) { break; } }
                if let Some(f) = s.town.folk.iter().find(|f| f.job == job && f.working).cloned() { let (dx, dz) = (f.p[0] - f.aim[0], f.p[2] - f.aim[2]); let l = dx.hypot(dz).max(0.1); let side = (-dz / l, dx / l);
                    s.player.p = [f.p[0] + dx / l * 2.4 + side.0 * 2.6, f.p[1] + 0.6, f.p[2] + dz / l * 2.4 + side.1 * 2.6]; let e = s.player.eye(); let d = [f.p[0] - e[0], f.p[1] + 1.0 - e[1], f.p[2] - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan();
                    println!("{scene} : {} au travail en {:?}", f.name, f.p); }
                s.tick(0.0, none, Actions::default()); }
            // chez le maire : l'écran des bâtiments que le village peut entreprendre
            // la place du village : le maire au milieu de quatre villageois, face à nous, pour juger les nouveaux personnages (on doit
            // reconnaître le maire au premier coup d'œil)
            if scene == "village_place" { s.set_creative(false); s.hour = 10.0; for _ in 0..10 { s.tick(0.1, none, Actions::default()); }
                if let (Some(k), Some(c)) = (s.town.folk.iter().position(|f| f.job == 9), s.pilot_center()) { let (mx, mz) = (c[0] as f64 + 0.5, c[2] as f64 + 4.5); /* devant le puits de la place, pas dessus */ let m = [mx, s.ground_at(mx, mz, c[1] as f64).unwrap_or(c[1] as f64 + 1.0), mz]; let cam = [m[0], m[1] + 0.1, m[2] + 5.5]; // dehors, au centre du village
                    let autres: Vec<usize> = (0..s.town.folk.len()).filter(|&i| i != k && s.town.folk[i].v == s.town.folk[k].v).take(4).collect();
                    let s_ground: Vec<f64> = (0..5).map(|n| { let dx = [0.0, -1.2, 1.2, -2.4, 2.4][n]; s.ground_at(m[0] + dx, m[2] + if n == 0 { 0.0 } else { 0.5 }, m[1]).unwrap_or(m[1]) }).collect();
                    for (n, i) in std::iter::once(k).chain(autres).enumerate() { let dx = [0.0, -1.2, 1.2, -2.4, 2.4][n]; let f = &mut s.town.folk[i]; f.p = [m[0] + dx, m[1], m[2] + if n == 0 { 0.0 } else { 0.5 }]; let y = s_ground[n]; f.p[1] = y; f.yaw = (cam[0] - f.p[0]).atan2(cam[2] - f.p[2]); f.moving = false; f.working = false; }
                    s.player.p = cam; let e = s.player.eye(); let d = [m[0] - e[0], m[1] + 1.0 - e[1], m[2] - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan(); s.tick(0.0, none, Actions::default()); } }
            if scene == "village_maire" { s.hour = 10.0; for _ in 0..10 { s.tick(0.1, none, Actions::default()); }
                if let Some(k) = s.town.folk.iter().position(|f| f.job == 9) { let f = s.town.folk[k].clone(); s.player.p = [f.p[0] + 1.8, f.p[1] + 0.1, f.p[2] + 1.0]; let e = s.player.eye(); let d = [f.p[0] - e[0], f.p[1] + 1.5 - e[1], f.p[2] - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan();
                    s.talk_to(k); if let Some(i) = s.dialog().and_then(|d| d.options.iter().position(|o| o.0.starts_with("Les projets"))) { s.choose(i); } println!("{scene} : {:?}", s.dialog().map(|d| d.options.len())); } }
            // au marché du village : un villageois sans atelier, ce que le village a de trop et ce qui lui manque, d'après ses réserves
            if scene == "village_marche" { s.set_creative(false); s.hour = 10.0; for _ in 0..10 { s.tick(0.1, none, Actions::default()); }
                if let Some(k) = s.town.folk.iter().position(|f| f.job != 9 && f.craft.is_none() && s.econ.as_ref().is_some_and(|e| e.id == f.v)) { let f = s.town.folk[k].clone(); s.player.p = [f.p[0] + 1.8, f.p[1] + 0.1, f.p[2] + 1.0]; let e = s.player.eye(); let d = [f.p[0] - e[0], f.p[1] + 1.5 - e[1], f.p[2] - e[2]]; s.player.yaw = d[0].atan2(d[2]); s.player.pitch = (d[1] / d[0].hypot(d[2])).atan();
                    for (id, n) in [("worn_coin", 12), ("planks", 40), ("cobblestone", 20), ("wheat", 16)] { s.add_item(id, n); }
                    s.talk_to(k); if let Some(i) = s.dialog().and_then(|d| d.options.iter().position(|o| o.0.starts_with("Échanger"))) { s.choose(i); } s.tick(0.0, none, Actions::default());
                    println!("{scene} : {}", s.dialog().map(|d| d.options.iter().map(|o| format!("{}{}", o.0, if o.1 { "" } else { " [non]" })).collect::<Vec<_>>().join(" | ")).unwrap_or_default()); } }
            if scene == "village_reserve" { s.set_creative(false); /* en créatif, l'écran montre le catalogue et non le coffre */ if let Some(c) = s.econ.as_ref().and_then(|e| e.store.first().copied()) { s.player.p = [c[0] as f64 + 0.5, c[1] as f64 + 0.2, c[2] as f64 + 1.5]; s.tick(0.0, none, Actions::default()); s.open_chest(c); } println!("{scene} : {}", s.village_report().replace('\n', " | ")); } } }
    if let Some(k) = scene.strip_prefix("vestige_") { pump(&mut s, &mut g); let m = s.goto_hall(Some(k)); println!("{scene} : {m}"); s.third = false; s.sel = 8; pump(&mut s, &mut g); let (yaw, pitch) = (s.player.yaw, s.player.pitch);
        for _ in 0..40 { s.tick(0.1, none, Actions::default()); } s.player.yaw = yaw; s.player.pitch = pitch; s.tick(0.0, none, Actions::default()); }
    if scene == "ronds" {
        // Les meubles ronds en rang devant la caméra, sur une dalle : table, tabouret, tonneau, chaudron, seau, amphore, pot, fromage, ruche, billot.
        use alw_core::blocks::{by_name, is_solid, B}; use alw_core::player::Voxels; pump(&mut s, &mut g);
        let (fx, fz) = (s.player.yaw.sin(), s.player.yaw.cos()); let (dx, dz) = if fx.abs() > fz.abs() { (fx.signum() as i32, 0) } else { (0, fz.signum() as i32) }; let (lx, lz) = (-dz, dx);
        let p = s.player.p; let (px, pz) = (p[0].floor() as i32, p[2].floor() as i32); let mut y0 = 120; while y0 > 2 && !s.world.get(px, y0, pz).is_some_and(is_solid) { y0 -= 1; } y0 += 1;
        let at = |d: i32, k: i32| (px + dx * d + lx * k, pz + dz * d + lz * k); let mut e = Vec::new();
        for d in -2..=8 { for k in -6..=6 { let (x, z) = at(d, k); e.push((x, y0 - 1, z, B::STONE)); for h in 0..6 { e.push((x, y0 + h, z, 0)); } } }
        for (i, n) in ["round_table", "stool", "barrel", "cauldron", "bucket", "amphora", "flower_pot", "cheese", "beehive", "chopping_block"].iter().enumerate() { let (x, z) = at(3 + (i as i32 % 2), i as i32 - 5 + 1); e.push((x, y0, z, by_name(n).unwrap())); }
        s.world.edit_many(&e); s.third = false; s.sel = 8; let (x, z) = at(-1, 0); s.player.p = [x as f64 + 0.5, y0 as f64, z as f64 + 0.5]; pump(&mut s, &mut g); for _ in 0..10 { s.tick(0.05, none, Actions::default()); }
        let (tx, tz) = at(4, 0); let ey = s.player.eye(); s.eye = ey; s.look = view::norm([tx as f64 + 0.5 - ey[0], y0 as f64 + 0.3 - ey[1], tz as f64 + 0.5 - ey[2]]);
    }
    if scene == "desert" || scene == "oasis" {
        // Le cœur du désert, vu d'un peu haut ; pour l'oasis, le premier point d'eau du désert.
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..700 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(alw_core::biome::Biome::Desert) > 0.97 && (if scene == "oasis" { c.water != 0.0 } else { c.water == 0.0 && c.path == 0.0 }) { found = Some((x, z, a, c.h.max(c.water))); break 'p; } } }
        println!("{scene} : {found:?}"); if let Some((x, z, a, h)) = found { s.sel = 8; s.third = false; s.player.fly = true; let back = if scene == "oasis" { 12.0 } else { 6.0 }; s.player.p = [x - a.cos() * back, h + 9.0, z - a.sin() * back]; let f = view::norm([a.cos(), -0.2, a.sin()]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); g.settle(); pump(&mut s, &mut g); g.settle(); s.desert = 1.0; s.tick(0.0, none, Actions::default()); }
    }
    if scene == "hautes_terres" {
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..700 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(alw_core::biome::Biome::Highlands) > 0.97 && c.water == 0.0 && c.path == 0.0 { found = Some((x, z, a, c.h)); break 'p; } } }
        println!("hautes terres : {found:?}"); if let Some((x, z, a, h)) = found { s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [x, h + 4.0, z]; let f = view::norm([a.cos(), -0.12, a.sin()]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); g.settle(); pump(&mut s, &mut g); g.settle(); s.highlands = 1.0; s.tick(0.0, none, Actions::default()); }
    }
    if scene == "hautes_montagnes" {
        // Un lac d'altitude des hautes montagnes, vu depuis sa rive, avec les crêtes enneigées derrière.
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..900 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(alw_core::biome::Biome::Mountains) > 0.9 && c.still && c.water > 0.0 { found = Some((x - a.cos() * 34.0, z - a.sin() * 34.0, a, c.water)); break 'p; } } }
        println!("hautes montagnes : {found:?}"); if let Some((x, z, a, h)) = found { s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [x, h + 16.0, z]; let f = view::norm([a.cos(), -0.3, a.sin()]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); g.settle(); pump(&mut s, &mut g); g.settle(); s.mountains = 1.0; s.tick(0.0, none, Actions::default()); }
    }
    if scene == "recif" || scene == "plage" {
        // Mer chaude : sous l'eau, un récif de corail et ses bancs de poissons ; ou la plage, ses crabes et ses goélands, des dauphins au large.
        let w = WorldGen::new(SEED); let reef = scene == "recif"; let mut found = None;
        'p: for r in 20..800 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z);
            let ok = if reef { c.mix.sea > 0.6 && c.mix.temp > 0.45 && c.water == alw_core::gen::SEA && c.water - c.h >= 4.0 && c.water - c.h <= 8.0 } else { c.mix.sea > 0.03 && c.mix.sea < 0.3 && c.water == 0.0 && c.h < alw_core::gen::SEA + 2.0 && c.mix.temp > 0.3 };
            if ok { found = Some((x, z, c.h)); break 'p; } } }
        println!("{scene} : {found:?}");
        if let Some((x, z, h)) = found {
            // Le regard vers le large : la direction où la mer s'étend le plus.
            let a = (0..16).map(|k| k as f64 / 16.0 * std::f64::consts::TAU).max_by(|p, q| { let f = |t: f64| w.column(x + t.cos() * 30.0, z + t.sin() * 30.0).mix.sea; f(*p).total_cmp(&f(*q)) }).unwrap_or(0.0);
            let (dx, dz) = (a.cos(), a.sin()); let (sx, sz) = (-dz, dx); let at = |k: f64, l: f64| (x + dx * k + sx * l, z + dz * k + sz * l);
            s.sel = 8; s.third = false; s.player.fly = true; s.player.p = if reef { [x, h + 1.4, z] } else { [x - dx * 4.0, h + 2.2, z - dz * 4.0] };
            let f = view::norm([dx, if reef { -0.12 } else { -0.08 }, dz]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); s.hour = 11.0;
            g.settle(); pump(&mut s, &mut g); g.settle(); s.sea = 1.0; s.sea_warm = 1.0;
            use alw_core::wild::Kind as K;
            if reef { for (i, (k, l, y)) in [(4.0, -1.2, 1.6), (6.5, 1.5, 2.2), (9.0, -0.5, 1.2)].iter().enumerate() { for n in 0..6 { let (fx, fz) = at(*k + (n % 3) as f64 * 0.45, *l + (n / 3) as f64 * 0.5); s.wild.put_swim(K::Reef, [fx, h + y + (n % 2) as f64 * 0.3, fz], s.player.yaw + 1.2, 10 + i as u32, i as u8); } }
                let (fx, fz) = at(11.0, 2.5); s.wild.put_swim(K::Dolphin, [fx, h + 2.6, fz], s.player.yaw + 1.4, 30, 0); }
            else { for (k, l) in [(2.0, -1.5), (3.2, 1.2)] { let (cx, cz) = at(k, l); s.wild.put(K::Crab, [cx, h + 1.0, cz], s.player.yaw + 1.0, false); }
                for (k, l, y) in [(8.0, -3.0, 6.0), (12.0, 2.0, 8.0)] { let (gx, gz) = at(k, l); s.wild.put(K::Gull, [gx, h + y, gz], s.player.yaw + 1.3, true); }
                for (k, l) in [(26.0, -2.0), (28.0, 0.5)] { let (dx2, dz2) = at(k, l); let c = w.column(dx2, dz2); if c.water > 0.0 { s.wild.put_swim(K::Dolphin, [dx2, c.water - 0.6, dz2], s.player.yaw + 1.5, 31, 0); } } }
            s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "port" || scene == "epave" || scene == "large" {
        // Le port de pêche le plus proche, son ponton et ses barques ; une épave au fond de l'océan ; le grand large, ses baleines et ses requins.
        let w = WorldGen::new(SEED); use alw_core::wild::Kind as K; let sea = alw_core::gen::SEA;
        let look = |s: &mut Session, from: [f64; 3], to: [f64; 3]| { s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); };
        s.sel = 8; s.third = false; s.player.fly = true; s.hour = 11.0;
        if scene == "port" { if let Some(v) = w.villages_near(0.0, 0.0, 6000.0).into_iter().find(|v| v.kind == "port") {
            let (x, z) = (v.c[0] as f64, v.c[2] as f64); let a = (0..24).map(|k| k as f64 * std::f64::consts::TAU / 24.0).find(|a| (20..=50).step_by(3).any(|r| w.column(x + a.cos() * r as f64, z + a.sin() * r as f64).water == sea)).unwrap_or(0.0);
            println!("port : {} {:?}", v.name, v.c); let (sx, sz) = (-a.sin(), a.cos()); look(&mut s, [x + a.cos() * 18.0 + sx * 22.0, v.c[1] as f64 + 9.0, z + a.sin() * 18.0 + sz * 22.0], [x + a.cos() * 38.0 - sx * 2.0, sea, z + a.sin() * 38.0 - sz * 2.0]); } }
        if scene == "epave" { if let Some(p) = w.wrecks_near(0.0, 0.0, 9000.0).into_iter().find(|p| w.climate.at(p[0] as f64, p[2] as f64).temp > 0.0) {
            println!("épave : {p:?}"); let c = [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5]; look(&mut s, [c[0] + 9.0, c[1] + 7.5, c[2] + 7.0], [c[0] - 2.0, c[1] + 1.0, c[2] - 1.0]); } }
        let mut deep = None; if scene == "large" { 'p: for r in 20..800 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.sea > 0.8 && c.mix.deep > 0.6 && c.mix.temp > 0.3 && c.water == sea && sea - c.h > 14.0 { deep = Some((x, z, c.h)); break 'p; } } }
            println!("large : {deep:?}"); if let Some((x, z, h)) = deep { look(&mut s, [x, (h + sea) * 0.5, z], [x + 20.0, (h + sea) * 0.5 + 1.0, z]); } }
        g.settle(); pump(&mut s, &mut g); g.settle(); s.sea = 1.0;
        let (fx, fz) = (s.player.yaw.sin(), s.player.yaw.cos()); let (sx, sz) = (-fz, fx); let e = s.player.p; let at = |k: f64, l: f64, y: f64| [e[0] + fx * k + sx * l, e[1] + y, e[2] + fz * k + sz * l];
        if scene == "large" && deep.is_some() { s.wild.put_swim(K::Whale, at(24.0, -4.0, 1.0), s.player.yaw + 1.2, 40, 0); s.wild.put_swim(K::Shark, at(9.0, 3.0, -0.5), s.player.yaw - 1.4, 41, 0); for (k, l) in [(13.0, -2.0), (14.0, -0.5), (12.5, 1.0)] { s.wild.put_swim(K::Dolphin, at(k, l, 1.5), s.player.yaw + 1.5, 42, 0); } s.ocean = 1.0; }
        if scene == "epave" { s.wild.put_swim(K::Shark, at(6.0, 2.5, 1.0), s.player.yaw + 1.3, 43, 0); }
        s.tick(0.0, none, Actions::default());
    }
    if scene == "rare_cerisiers" || scene == "rare_automne" || scene == "rare_automne_sol" || scene == "rare_cerisiers_sol" {
        // Les biomes rares : au cœur d'un bois de cerisiers en fleur, ou d'une forêt d'automne, à hauteur d'homme puis un peu au-dessus.
        let w = WorldGen::new(SEED); let want = if scene.starts_with("rare_cerisiers") { alw_core::gen::Rare::Cerisiers } else { alw_core::gen::Rare::Automne }; s.sel = 8; s.third = false; s.hour = 10.0; s.skip_guide(); s.set_creative(true); s.player.fly = true;
        let mut at = None; 'f: for i in -90..=90 { for j in -90..=90 { let (x, z) = (i as f64 * 48.0, j as f64 * 48.0); if let Some((k, st)) = w.rare_at(x, z) { let c = w.column(x, z); if k == want && st > 0.99 && c.water == 0.0 && c.h > alw_core::gen::SEA + 3.0 && w.places_near(x, z, 90.0).is_empty() { at = Some((x, z)); break 'f; } } } }
        if let Some((x, z)) = at { println!("{scene} : {x} {z}"); let h = w.column(x, z).h.floor();
            let sol = scene.ends_with("_sol"); s.player.p = [x + 0.5, h + 26.0, z + 0.5]; s.player.yaw = 0.7; s.player.pitch = -0.42; // au-dessus des cimes, ou sous les arbres, les feuilles qui tombent
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
            if sol {
                // au sol, dans le monde chargé : le premier endroit dégagé près du cœur, et la direction où la vue porte (de l'air à hauteur d'yeux sur dix pas)
                use alw_core::player::Voxels as _; let ground = |s: &Session, xi: i32, zi: i32| (0..200).rev().find(|y| s.world.get(xi, *y, zi).is_some_and(|b| alw_core::blocks::is_solid(b) && !alw_core::blocks::is_leaf(b)));
                let mut best = (0, [x, h, z], 0.0);
                for dx in (-12..=12i32).step_by(3) { for dz in (-12..=12i32).step_by(3) { let (xi, zi) = (x as i32 + dx, z as i32 + dz); let Some(gy) = ground(&s, xi, zi) else { continue };
                    for k in 0..8 { let a = k as f64 * 0.785; let free = (1..=10).take_while(|d| { let (qx, qz) = ((xi as f64 + 0.5 + a.sin() * *d as f64).floor() as i32, (zi as f64 + 0.5 + a.cos() * *d as f64).floor() as i32); [2, 3].iter().all(|e| s.world.get(qx, gy + e, qz) == Some(0)) }).count();
                        if free > best.0 { best = (free, [xi as f64 + 0.5, gy as f64 + 1.0, zi as f64 + 0.5], a); } } } }
                s.player.p = [best.1[0], best.1[1] + 0.6, best.1[2]]; s.player.yaw = best.2; s.player.pitch = 0.06;
            }
            for _ in 0..(if sol { 300 } else { 30 }) { let (q, y0, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y0; s.player.pitch = pi; }
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "panorama" || scene == "panorama_carte" {
        // Un point de vue : debout sur le belvédère, le pays à perte de vue ; puis la carte, dessinée à 250 m à la ronde.
        let w = WorldGen::new(SEED); s.sel = 8; s.third = false; s.hour = 9.5; s.set_creative(false); s.skip_guide();
        if let Some((cell, top)) = w.viewpoints_near(0.0, 0.0, 5000.0).into_iter().next() {
            println!("point de vue : {cell:?} {top:?}"); s.player.p = [top[0] as f64 + 0.5, top[1] as f64 + 1.0, top[2] as f64 + 0.5];
            // regarder vers le plus bas des alentours : là où la vue porte le plus loin
            let mut best = (f64::MAX, 0.0); for k in 0..24 { let a = k as f64 / 24.0 * std::f64::consts::TAU; let h: f64 = [25.0, 50.0, 100.0, 180.0].iter().map(|d| w.column(top[0] as f64 + d * a.sin(), top[2] as f64 + d * a.cos()).h).sum(); if h < best.0 { best = (h, a); } }
            s.player.yaw = best.1; s.player.pitch = -0.22;
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
            for _ in 0..30 { let (y0, pi) = (s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.yaw = y0; s.player.pitch = pi; }
            if scene == "panorama_carte" { s.map.open = true; s.map.anim = 1.0; s.map.zoom = 1; }
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "ciel_couchant" || scene == "ciel_nuit" || scene == "arc_en_ciel" {
        // Le ciel : depuis un point de vue, le soleil couchant (l'horizon embrasé) ; la nuit, les étoiles, la Voie lactée et la
        // lune ; l'après-midi d'une averse, l'arc-en-ciel à l'opposé du soleil.
        let w = WorldGen::new(SEED); s.sel = 8; s.third = false; s.set_creative(true); s.player.fly = true; s.skip_guide();
        s.hour = match scene.as_str() { "ciel_couchant" => 17.6, "ciel_nuit" => 23.0, _ => 16.6 }; if scene == "ciel_nuit" { s.hours = 130.6; } // un premier quartier passé : on voit la phase
        if let Some((_, top)) = w.viewpoints_near(0.0, 0.0, 5000.0).into_iter().next() {
            let d = view::sky_at(s.hour).dir; let (dx, dy, dz) = (d[0] as f64, d[1] as f64, d[2] as f64);
            let (yaw, pitch) = match scene.as_str() { "ciel_couchant" => (dx.atan2(dz), 0.06), "ciel_nuit" => (dx.atan2(dz), dy.asin() - 0.32), _ => ((-dx).atan2(-dz), 0.2) };
            println!("{scene} : soleil/lune {d:?}, phase {:.2}", view::moon_phase(s.hours + s.hour));
            s.player.p = [top[0] as f64 + 0.5, top[1] as f64 + 3.0, top[2] as f64 + 0.5]; s.player.yaw = yaw; s.player.pitch = pitch;
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
            for _ in 0..30 { let (q, y0, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y0; s.player.pitch = pi; }
            s.weather.snap(Kind::Clair); if scene == "arc_en_ciel" { s.weather.state = weather::State { cloud: 0.62, rain: 0.28, fog: 0.0 }; } // la fin d'une averse
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "desert_vue" || scene == "desert_oasis" || scene == "desert_soir" {
        // Un village du désert : vu d'en haut (l'oasis, le souk, les toits plats, la palmeraie) ; de plus près, l'oasis et ses
        // étals ; le soir, ses lanternes.
        let w = WorldGen::new(SEED); s.sel = 8; s.third = false; s.player.fly = true; s.set_creative(true); s.skip_guide(); s.hour = if scene == "desert_soir" { 19.3 } else { 10.5 };
        if let Some(v) = w.villages_near(0.0, 0.0, 8000.0).into_iter().find(|v| v.kind == "desert") {
            let c = [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5]; println!("{scene} : {} {:?}", v.name, v.c);
            let (from, to) = if scene == "desert_oasis" { ([c[0] - 6.0, c[1] + 17.0, c[2] - 13.0], [c[0], c[1], c[2] + 1.0]) } else { ([c[0] - 30.0, c[1] + 26.0, c[2] - 30.0], [c[0], c[1], c[2]]) };
            s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
            for _ in 0..240 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "cote_vue" || scene == "cote_port" || scene == "cote_soir" {
        // Un village côtier : vu de la terre vers la mer (les maisons de pêcheurs, le port, le phare) ; de plus près, le port ;
        // le soir, le phare et les lanternes.
        let w = WorldGen::new(SEED); s.sel = 8; s.third = false; s.player.fly = true; s.set_creative(true); s.skip_guide(); s.hour = if scene == "cote_soir" { 19.4 } else { 10.0 };
        if let Some(v) = w.villages_near(0.0, 0.0, 8000.0).into_iter().find(|v| v.kind == "port") {
            let sa = w.sea_dir(v.c[0], v.c[2]).map_or(0.0, |s| s.0); let (dx, dz) = (sa.cos(), sa.sin()); let c = [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5]; println!("{scene} : {} {:?} mer {sa:.2}", v.name, v.c);
            let (back, up, ahead) = if scene == "cote_port" { (-2.0, 16.0, 26.0) } else { (30.0, 30.0, 14.0) };
            let from = [c[0] - dx * back, c[1] + up, c[2] - dz * back]; let to = [c[0] + dx * ahead, c[1] - 2.0, c[2] + dz * ahead];
            s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
            for _ in 0..240 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "nord_vue" || scene == "nord_place" || scene == "nord_soir" {
        // Un village viking : vu d'en haut (les toits de gazon, la palissade), de plus près (le cercle de pierres, la halle),
        // et le soir.
        let w = WorldGen::new(SEED); s.sel = 8; s.third = false; s.player.fly = true; s.set_creative(true); s.skip_guide(); s.hour = if scene == "nord_soir" { 19.2 } else { 10.5 };
        if let Some(v) = w.villages_near(0.0, 0.0, 8000.0).into_iter().find(|v| matches!(v.kind, "taiga" | "montagne") && v.works.iter().any(|w| matches!(w.0, alw_core::edifice::Arch::Hall | alw_core::edifice::Arch::TownHall))) {
            let c = [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5]; println!("{scene} : {} {:?}", v.name, v.c);
            let (from, to) = if scene == "nord_place" { ([c[0] - 8.0, c[1] + 9.0, c[2] - 11.0], [c[0], c[1], c[2] + 1.0]) } else { ([c[0] - 38.0, c[1] + 34.0, c[2] - 38.0], [c[0], c[1], c[2]]) };
            s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
            for _ in 0..240 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "plat_nord" {
        // Les bâtiments du Nord alignés dans le monde plat.
        use alw_core::nord::{build, plan, NKind}; let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(true); s.skip_guide(); s.hour = 10.0; s.sel = 8; s.third = false; s.player.fly = true;
        let list: Vec<(NKind, u8)> = vec![(NKind::GrandeHalle, 0), (NKind::Hydromel, 0), (NKind::Atelier, 0), (NKind::Longue, 1), (NKind::Ferme, 0)];
        let total: i32 = list.iter().map(|(k, v)| { let e = plan(*k, *v).ext; e[2] - e[0] + 1 + 1 }).sum(); let mut cursor = o[0] - total / 2; let z0 = o[2] + 8; let mut k = alw_core::batisse::Work::default();
        for (i, (kind, var)) in list.iter().enumerate() { let e = plan(*kind, *var).ext; let lot = alw_core::batisse::Lot { o: (cursor - e[0], z0 - e[1]), u: (1, 0), w: (0, 1) };
            let _ = build(&mut k, lot, o[1], *kind, *var, 0.2 + 0.15 * i as f64, 0.6, if *kind == NKind::Atelier { Some("forgeron") } else { None }); cursor += e[2] - e[0] + 1 + 1; }
        let e: Vec<(i32, i32, i32, u16)> = k.blocks.iter().map(|b| (b.0, b.1, b.2, b.3)).collect(); s.world.edit_many(&e); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
        let from = [o[0] as f64 + 0.5, o[1] as f64 + 15.0, z0 as f64 - 36.0]; let to = [o[0] as f64 + 0.5, o[1] as f64 + 4.0, z0 as f64 + 5.0];
        s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
        for _ in 0..30 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    if scene == "destin_declin" || scene == "destin_ville" {
        // Le destin des villages : un village en déclin (maisons vides, portes arrachées), ou devenu ville (son rempart).
        let w = WorldGen::new(SEED); s.sel = 8; s.third = false; s.player.fly = true; s.set_creative(true); s.skip_guide(); s.hour = 10.5;
        let pick = |v: &alw_core::village::Village| if scene == "destin_ville" { v.ident.is_some_and(|i| i.size != alw_core::bourg::Size::Hamlet) && v.kind != "port" } else { true };
        if let Some(v) = w.villages_near(0.0, 0.0, 2000.0).into_iter().find(|v| pick(v)) {
            let c = [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5]; println!("{scene} : {} {:?}", v.name, v.c);
            let gone = Session::empty_houses(&v, alw_core::destin::Stage::Declin); let target = if scene == "destin_declin" { gone.first().map(|&i| v.houses[i].door).unwrap_or([c[0], c[1], c[2]]) } else { c };
            let (from, to) = if scene == "destin_declin" { let h = &v.houses[gone.first().copied().unwrap_or(0)]; let m = [(h.area[0] + h.area[2]) as f64 * 0.5 + 0.5, (h.area[1] + h.area[3]) as f64 * 0.5 + 0.5]; let d = [target[0] - m[0], target[2] - m[1]]; let l = d[0].hypot(d[1]).max(0.1); ([target[0] + d[0] / l * 7.5 + d[1] / l * 2.5, target[1] + 2.2, target[2] + d[1] / l * 7.5 - d[0] / l * 2.5], [m[0], target[1] + 1.8, m[1]]) } else { ([c[0] - 52.0, c[1] + 40.0, c[2] - 52.0], c) };
            s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); for _ in 0..60 { s.tick(1.0 / 60.0, none, Actions::default()); }
            s.town.fortune.insert(v.id, if scene == "destin_ville" { 90.0 } else { -40.0 }); s.set_creative(false);
            for _ in 0..120 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
            println!("{scene} : étape {} ; vides {:?} ; rempart {}", s.stage(&v).label(), s.town.empty.get(&v.id), s.town.walled.contains(&v.id)); s.notes.clear();
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "plat_cote" {
        // Les bâtiments de la côte alignés dans le monde plat.
        use alw_core::cote::{build, plan, CKind}; let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(true); s.skip_guide(); s.hour = 10.0; s.sel = 8; s.third = false; s.player.fly = true;
        let list: Vec<(CKind, u8)> = vec![(CKind::GrandeCapitainerie, 0), (CKind::Auberge, 0), (CKind::Atelier, 0), (CKind::Maison, 2 | 8), (CKind::Maison, 1)];
        let total: i32 = list.iter().map(|(k, v)| { let e = plan(*k, *v).ext; e[2] - e[0] + 1 + 3 }).sum(); let mut cursor = o[0] - total / 2; let z0 = o[2] + 8; let mut k = alw_core::batisse::Work::default();
        for (i, (kind, var)) in list.iter().enumerate() { let e = plan(*kind, *var).ext; let lot = alw_core::batisse::Lot { o: (cursor - e[0], z0 - e[1]), u: (1, 0), w: (0, 1) };
            let _ = build(&mut k, lot, o[1], *kind, *var, 0.2 + 0.15 * i as f64, 0.6, if *kind == CKind::Atelier { Some("forgeron") } else { None }); cursor += e[2] - e[0] + 1 + 3; }
        let e: Vec<(i32, i32, i32, u16)> = k.blocks.iter().map(|b| (b.0, b.1, b.2, b.3)).collect(); s.world.edit_many(&e); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
        let from = [o[0] as f64 + 0.5, o[1] as f64 + 16.0, z0 as f64 - 34.0]; let to = [o[0] as f64 + 0.5, o[1] as f64 + 4.0, z0 as f64 + 5.0];
        s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
        for _ in 0..30 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    if scene == "plat_desert_maisons" || scene == "plat_desert_grands" {
        // Les bâtiments du désert alignés dans le monde plat, vus de devant et d'un peu haut.
        use alw_core::desert::{build, plan, DKind}; let o = [-41, alw_core::gen::FLAT_Y, -20]; s.wild.all.clear(); s.horde.foes.clear(); s.set_creative(true); s.skip_guide(); s.hour = 10.0; s.sel = 8; s.third = false; s.player.fly = true;
        let list: Vec<(DKind, u8, f64)> = if scene == "plat_desert_maisons" { vec![(DKind::Maison, 0, 0.3), (DKind::Maison, 3, 0.8), (DKind::Atelier, 0, 0.5), (DKind::Ferme, 0, 0.4), (DKind::Enclos, 0, 0.4)] } else { vec![(DKind::Caravanserail, 0, 0.5), (DKind::Conseil, 0, 0.5), (DKind::GrandConseil, 0, 0.6)] };
        let total: i32 = list.iter().map(|(k, v, _)| { let e = plan(*k, *v).ext; e[2] - e[0] + 1 + 3 }).sum(); let mut cursor = o[0] - total / 2; let z0 = o[2] + 8; let mut k = alw_core::batisse::Work::default();
        for (i, (kind, var, rich)) in list.iter().enumerate() { let e = plan(*kind, *var).ext; let lot = alw_core::batisse::Lot { o: (cursor - e[0], z0 - e[1]), u: (1, 0), w: (0, 1) };
            let _ = build(&mut k, lot, o[1], *kind, *var, 0.2 + 0.15 * i as f64, *rich, if *kind == DKind::Atelier { Some("forgeron") } else { None }); cursor += e[2] - e[0] + 1 + 3; }
        let sand = alw_core::blocks::by_name("sand").unwrap_or(0); let mut e: Vec<(i32, i32, i32, u16)> = Vec::new();
        for x in o[0] - total / 2 - 8..o[0] + total / 2 + 8 { for z in o[2] - 24..o[2] + 30 { e.push((x, o[1], z, sand)); } }
        e.extend(k.blocks.iter().map(|b| (b.0, b.1, b.2, b.3))); s.world.edit_many(&e); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
        let (dist, up) = if scene == "plat_desert_maisons" { (34.0, 15.0) } else { (36.0, 19.0) };
        let from = [o[0] as f64 + 0.5, o[1] as f64 + up, z0 as f64 - dist]; let to = [o[0] as f64 + 0.5, o[1] as f64 + 3.0, z0 as f64 + 6.0];
        s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
        for _ in 0..30 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
        pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
    }
    if scene == "tresor" || scene == "tresor_coffre" || scene == "tresor_loin" {
        // Une cachette révélée par une carte au trésor : le cairn dans le paysage, la croix sur la mini-carte et la boussole ;
        // puis le trou creusé sous le cairn et le coffre ouvert, son butin.
        let w = WorldGen::new(SEED); s.sel = 8; s.third = false; s.player.fly = true; s.hour = 12.5; s.set_creative(false); s.skip_guide();
        if let Some(p) = w.caches_near(0.0, 0.0, 4000.0).into_iter().next() {
            println!("cachette : {p:?}"); let c = [p[0] as f64 + 0.5, p[1] as f64 + 3.0, p[2] as f64 + 0.5]; s.treasure_marks = vec![p];
            let (from, to) = if scene == "tresor" { ([c[0] + 2.6, c[1] + 0.9, c[2] + 3.4], [c[0], c[1] + 0.2, c[2]]) } else if scene == "tresor_loin" { ([c[0] - 24.0, c[1] + 2.0, c[2] + 18.0], [c[0] - 4.0, c[1] + 1.0, c[2] + 40.0]) } else { ([c[0] + 2.4, c[1] + 0.2, c[2] + 2.6], [c[0], c[1] - 3.0, c[2]]) };
            s.player.p = from; let f = view::norm([to[0] - from[0], to[1] - from[1] - 1.6, to[2] - from[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
            g.settle(); pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g);
            if scene == "tresor_coffre" { let mut e: Vec<(i32, i32, i32, u16)> = Vec::new(); for dx in -1..=1i32 { for dz in -1..=1i32 { for dy in 0..=5 { if (dx, dz, dy) != (0, 0, 0) && (dy > 0 || dx.abs() + dz.abs() < 2) { e.push((p[0] + dx, p[1] + dy, p[2] + dz, 0)); } } } } s.world.edit_many(&e); pump(&mut s, &mut g); }
            for _ in 0..30 { let (q, y, pi) = (s.player.p, s.player.yaw, s.player.pitch); s.tick(1.0 / 60.0, none, Actions::default()); s.player.p = q; s.player.yaw = y; s.player.pitch = pi; }
            pump(&mut s, &mut g); g.settle(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default());
        }
    }
    if scene == "cactus" {
        // Le grand cactus le plus proche du cœur du désert, vu de près.
        use alw_core::blocks::{idx, B, CH, CX}; let w = WorldGen::new(SEED); let mut core = None; 'p: for r in 8..700 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); if w.column(x, z).mix.strong(alw_core::biome::Biome::Desert) > 0.97 { core = Some(((x / 32.0).floor() as i32, (z / 32.0).floor() as i32)); break 'p; } } }
        let mut found = None; if let Some((cx, cz)) = core { 'g: for r in 0..6i32 { for dz in -r..=r { for dx in -r..=r { if dx.abs().max(dz.abs()) != r { continue; } let v = w.gen_chunk(cx + dx, cz + dz); for y in 2..CH - 4 { for z in 0..CX { for x in 0..CX { if v[idx(x, y, z)] == B::CACTUS && v[idx(x, y + 3, z)] == B::CACTUS && v[idx(x, y - 1, z)] != B::CACTUS { found = Some(((cx + dx) * 32 + x as i32, y as i32, (cz + dz) * 32 + z as i32)); break 'g; } } } } } } } }
        println!("cactus : {found:?}"); if let Some((x, y, z)) = found { let (cx, cy, cz) = (x as f64 + 0.5, y as f64 + 2.0, z as f64 + 0.5); let e = [cx - 3.6, cy + 0.8, cz - 2.2]; s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [e[0], e[1] - 1.62, e[2]]; pump(&mut s, &mut g); let f = view::norm([cx - e[0], cy - e[1], cz - e[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); s.desert = 1.0; s.tick(0.0, none, Actions::default()); }
    }
    // La porte et le coffre : une pièce de pierre bâtie devant soi (un mur percé d'une porte, des coffres dans plusieurs
    // sens, un grand coffre dont la serrure donne contre le mur et qui se tourne vers la pièce). « ferme », « ouvert », ou
    // « mi » : la porte et deux coffres saisis au milieu de leur mouvement.
    if let Some(k) = scene.strip_prefix("battants_") {
        let (x0, z0) = (s.player.p[0].floor() as i32, s.player.p[2].floor() as i32); let y = WorldGen::new(SEED).column(x0 as f64 + 0.5, z0 as f64 + 0.5).h.floor() as i32 + 1;
        let b = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); let mut e = Vec::new();
        for x in x0 - 6..=x0 + 6 { for z in z0 - 2..=z0 + 9 { e.push((x, y - 1, z, b("flagstone"))); for h in 0..6 { e.push((x, y + h, z, 0)); } } }
        for x in x0 - 6..=x0 + 6 { for h in 0..4 { if !(x == x0 && h < 2) { e.push((x, y + h, z0 + 8, b("stone_bricks"))); } } }
        for z in z0 - 2..z0 + 8 { for h in 0..4 { e.push((x0 - 6, y + h, z, b("stone_bricks"))); } }
        e.push((x0, y, z0 + 8, b("door_200"))); e.push((x0, y + 1, z0 + 8, b("door_201")));
        let coffres = [([x0 - 3, y, z0 + 4], "chest"), ([x0 - 1, y, z0 + 5], "chest@1"), ([x0 + 2, y, z0 + 4], "chest@3"), ([x0 + 3, y, z0 + 7], "chest@2"), ([x0 + 4, y, z0 + 7], "chest@2"), ([x0 - 5, y, z0 + 2], "chest@1")];
        for (c, n) in coffres { e.push((c[0], c[1], c[2], b(n))); } s.world.edit_many(&e); pump(&mut s, &mut g);
        s.set_creative(true); s.third = false; s.sel = 8; s.player.fly = true; s.player.p = [x0 as f64 + 2.2, y as f64 + 0.6, z0 as f64 + 0.3];
        if k != "ferme" { for c in [[x0, y, z0 + 8], [x0 - 3, y, z0 + 4], [x0 - 1, y, z0 + 5], [x0 + 2, y, z0 + 4]] { s.basculer(c); } }
        if k == "mi" { s.tick(alw_core::battants::DOOR_T * 0.45, none, Actions::default()); } else { for _ in 0..3 { s.tick(0.5, none, Actions::default()); } }
        pump(&mut s, &mut g); std::thread::sleep(std::time::Duration::from_millis(300)); pump(&mut s, &mut g);
        let e = s.player.eye(); let t = [x0 as f64 - 0.3, y as f64 + 0.7, z0 as f64 + 6.0]; let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d;
        println!("{scene} : battants en mouvement {:?}", s.battants.iter().map(|b| (b.p, b.porte, (b.ouverture() * 100.0).round())).collect::<Vec<_>>());
    }
    // Les essences (une colonne par bois : porte, coffre, chaise, clôture, marches) et le coffre légendaire, fermé et ouvert.
    if scene == "essences" || scene == "legendaire" {
        let (x0, z0) = (s.player.p[0].floor() as i32, s.player.p[2].floor() as i32); let y = WorldGen::new(SEED).column(x0 as f64 + 0.5, z0 as f64 + 0.5).h.floor() as i32 + 1;
        let b = |n: &str| alw_core::blocks::by_name(n).unwrap_or(0); let mut e = Vec::new();
        for x in x0 - 7..=x0 + 7 { for z in z0 - 2..=z0 + 9 { e.push((x, y - 1, z, b("flagstone"))); for h in 0..6 { e.push((x, y + h, z, 0)); } } }
        if scene == "essences" {
            for x in x0 - 7..=x0 + 7 { for h in 0..4 { e.push((x, y + h, z0 + 8, b("stone_bricks"))); } }
            for w in 0..alw_core::bois::BOIS.len() { let x = x0 + 3 - w as i32; let n = |m: &str| b(&alw_core::bois::nom_en(m, w));
                e.push((x, y, z0 + 8, n("door_200"))); e.push((x, y + 1, z0 + 8, n("door_201"))); e.push((x, y, z0 + 6, n("chest"))); e.push((x, y, z0 + 5, n("chair")));
                e.push((x, y, z0 + 4, n("fence"))); e.push((x, y, z0 + 3, n("planks_stairs_2"))); }
            s.world.edit_many(&e); pump(&mut s, &mut g);
            s.player.p = [x0 as f64 + 0.5, y as f64 + 2.6, z0 as f64 + 0.4];
        } else {
            // un grand coffre de bouleau fermé, deux coffres d'Éther (fermé, ouvert), un grand coffre de chêne ouvert
            for (dx, n) in [(-4, "birch_chest"), (-3, "birch_chest"), (-1, "ether_chest"), (1, "ether_chest_open"), (3, "chest_open"), (4, "chest_open")] { e.push((x0 + dx, y, z0 + 3, b(n))); }
            s.world.edit_many(&e); pump(&mut s, &mut g); s.player.p = [x0 as f64 + 0.5, y as f64 + 0.4, z0 as f64 + 0.6];
        }
        s.set_creative(true); s.third = false; s.sel = 8; s.player.fly = true; s.tick(0.0, none, Actions::default()); pump(&mut s, &mut g);
        let t = if scene == "essences" { [x0 as f64 + 0.5, y as f64 + 0.6, z0 as f64 + 5.5] } else { [x0 as f64 + 0.5, y as f64 + 0.35, z0 as f64 + 3.5] };
        if scene == "legendaire" { s.player.p = [x0 as f64 + 0.5, y as f64 + 1.2, z0 as f64 - 1.4]; }
        let e = s.player.eye();
        let d = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); s.player.yaw = d[0].atan2(d[2]); s.player.pitch = d[1].asin(); s.eye = e; s.look = d;
    }
    if scene == "steppe" {
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..500 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(alw_core::biome::Biome::Steppe) > 0.97 && c.water == 0.0 && c.path == 0.0 { found = Some((x, z, a, c.h)); break 'p; } } }
        println!("steppe : {found:?}"); if let Some((x, z, a, h)) = found { s.sel = 8; s.third = false; s.player.fly = true; s.player.p = [x - a.cos() * 14.0, h + 16.0, z - a.sin() * 14.0]; let f = view::norm([a.cos(), -0.22, a.sin()]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); g.settle(); pump(&mut s, &mut g); g.settle(); s.steppe = 1.0; s.tick(0.0, none, Actions::default()); }
    }
    if scene == "prairie" {
        // Le point le plus proche franchement en prairie, vu à hauteur d'homme vers le centre du biome.
        let w = WorldGen::new(SEED); let mut found = None; 'p: for r in 8..500 { for k in 0..96 { let a = k as f64 / 96.0 * std::f64::consts::TAU; let (x, z) = (a.cos() * r as f64 * 16.0, a.sin() * r as f64 * 16.0); let c = w.column(x, z); if c.mix.strong(alw_core::biome::Biome::Meadow) > 0.95 && c.water == 0.0 { found = Some((x, z, a, c.h)); break 'p; } } }
        println!("prairie : {found:?}"); if let Some((x, z, a, h)) = found { s.sel = 8; s.third = false; s.player.p = [x, h + 3.0, z]; let f = view::norm([a.cos(), -0.08, a.sin()]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); }
    }
    if scene == "chute" {
        // La plus proche chute de rivière : un palier où le niveau change entre deux colonnes voisines.
        let w = WorldGen::new(SEED); let mut found = None; 'f: for r in 2..500i32 { for k in 0..(r * 6) { let a = k as f64 / (r * 6) as f64 * std::f64::consts::TAU; let (x, z) = ((a.cos() * r as f64 * 3.0).floor(), (a.sin() * r as f64 * 3.0).floor()); let c = w.column(x, z); if c.water == 0.0 || c.still { continue; } for (dx, dz) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] { let n = w.column(x + dx, z + dz); if n.water - c.water >= 4.0 { found = Some((x, z, dx, dz, c.water)); break 'f; } } } }
        println!("chute : {found:?}"); if let Some((x, z, dx, dz, l)) = found { s.sel = 8; s.third = false; let e = [x - dx * 8.0 + dz * 5.0, l + 5.0, z - dz * 8.0 + dx * 5.0]; s.player.p = [e[0], e[1] - 1.62, e[2]]; pump(&mut s, &mut g); let f = view::norm([x - e[0], l + 1.5 - e[1], z - e[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); }
    }
    // Les biomes souterrains : la salle la plus proche de chaque biome, vue depuis l'autre bout vers sa cascade, son aven ou son centre.
    if let Some(key) = scene.strip_prefix("sous_") {
        let w = WorldGen::new(SEED);
        if let Some(kind) = alw_core::karst::UNDERS.iter().find(|k| k.key() == key) { if let Some(h) = w.nearest_hall_of(0.0, 0.0, 14, Some(*kind)) {
            let target = match (h.fall, h.shaft) { (Some((f, _)), _) => [f[0] as f64 + 0.5, f[1] as f64 - 3.0, f[2] as f64 + 0.5], (None, Some(sh)) => [sh[0], h.floor as f64 + h.h * 0.55, sh[1]], _ => [h.x + h.rx * 0.4, h.floor as f64 + h.h * 0.3, h.z] };
            let (dx, dz) = (target[0] - h.x, target[2] - h.z); let l = dx.hypot(dz).max(1.0); let from = [h.x - dx / l * h.rx * 0.45, h.z - dz / l * h.rz * 0.45];
            println!("{scene} : salle {:.0} {:.0}", h.x, h.z);
            if let Some(sp) = w.hall_spot(&h, from) { s.third = false; s.sel = 8; s.player.p = sp; pump(&mut s, &mut g); for _ in 0..50 { s.tick(0.1, none, Actions::default()); }
                let e = s.player.eye(); s.eye = e; s.look = view::norm([target[0] - e[0], target[1] - e[1], target[2] - e[2]]); println!("sous terre : {:.2}", s.cave); }
        } }
    }
    // Les accès : l'entrée d'une vieille mine vue de dehors, sa galerie vue de dedans, une bouche de grotte.
    if scene == "mine_entree" || scene == "mine_galerie" || scene == "bouche" {
        let w = WorldGen::new(SEED); let want_mine = scene != "bouche"; let mut best: Option<(f64, [f64; 3], [f64; 3])> = None;
        for i in -12..=12 { for j in -12..=12 { if let Some(h) = w.hall(i, j) { if let Some(alw_core::karst::Way::Path { from, to, mine }) = h.way { if mine == want_mine { let d = from[0].hypot(from[2]); if best.is_none_or(|b| d < b.0) { best = Some((d, from, to)); } } } } } }
        if let Some((_, from, to)) = best { let (ux, uz) = (to[0] - from[0], to[2] - from[2]); let l = ux.hypot(uz); let (ux, uz) = (ux / l, uz / l);
            // dans la galerie : entre deux étais, dans l'axe, le regard qui suit la pente ; dehors : dans l'axe, quelques pas avant l'entrée
            let fy = |a: f64| (from[1] - 1.0 + (to[1] - from[1] + 1.0) * a).round(); let a = ((l * 0.3 / 4.0).floor() * 4.0 + 2.0) / l;
            let (p, t) = if scene == "mine_galerie" { ([from[0] + ux * l * a, fy(a), from[2] + uz * l * a], [from[0] + ux * l * (a + 0.25), fy(a + 0.25) + 1.4, from[2] + uz * l * (a + 0.25)]) }
                else { let (x, z) = (from[0] - ux * 2.5, from[2] - uz * 2.5); ([x, w.column(x, z).h + 1.0, z], [from[0] + ux * 5.0, fy(5.0 / l) + 1.6, from[2] + uz * 5.0]) }; // tout près du premier cadre, le regard dans la descente
            println!("{scene} : {from:?} → {to:?}"); s.third = false; s.sel = 8; s.player.p = p; pump(&mut s, &mut g); for _ in 0..30 { s.tick(0.1, none, Actions::default()); }
            let e = s.player.eye(); s.eye = e; s.look = view::norm([t[0] - e[0], t[1] - e[1], t[2] - e[2]]); }
    }
    // Grotte karstique : la salle la plus proche qui a ce qu'il faut montrer (aven, cascade), vue depuis l'autre bout.
    if scene.starts_with("karst") {
        let w = WorldGen::new(SEED); let want_shaft = scene == "karst_aven"; let mut best: Option<(f64, alw_core::karst::Hall)> = None;
        for i in -8..=8 { for j in -8..=8 { if let Some(h) = w.hall(i, j) { if want_shaft && h.shaft.is_none() || h.fall.is_none() { continue; } let d = h.x.hypot(h.z); if best.is_none_or(|b| d < b.0) { best = Some((d, h)); } } } }
        if let Some((_, h)) = best {
            let (fall, _) = h.fall.unwrap(); let target = match (scene.as_str(), h.shaft) { ("karst_aven", Some(sh)) => [sh[0], h.floor as f64 + h.h * 0.55, sh[1]], _ => [fall[0] as f64 + 0.5, fall[1] as f64 - 3.0, fall[2] as f64 + 0.5] };
            let (dx, dz) = (target[0] - h.x, target[2] - h.z); let l = dx.hypot(dz).max(1.0); let from = [h.x - dx / l * h.rx * 0.5, h.z - dz / l * h.rz * 0.5];
            println!("{scene} : salle {:.0} {:.0}, cible {target:?}", h.x, h.z);
            if let Some(sp) = w.hall_spot(&h, from) {
                s.third = false; s.sel = 8; s.player.p = sp; pump(&mut s, &mut g);
                if scene == "karst_lanterne" { s.inv[8] = Some(alw_core::session::Stack::new("lantern", Some(1))); }
                for _ in 0..50 { s.tick(0.1, none, Actions::default()); }
                let e = s.player.eye(); s.eye = e; s.look = view::norm([target[0] - e[0], target[1] - e[1], target[2] - e[2]]); println!("sous terre : {:.2}", s.cave);
            }
        }
    }
    if scene == "grotte" {
        // Une vraie entrée : la colonne creusée la plus proche, on descend dedans.
        let w = WorldGen::new(SEED); let mut found = None; 'g: for r in 2..100i32 { for dz in -r..=r { for dx in -r..=r { if i32::abs(dx).max(i32::abs(dz)) != r { continue; } let (cx, cz) = (dx, dz); let v = w.gen_chunk(cx, cz); for x in (0..32).step_by(4) { for z in (0..32).step_by(4) { let (wx, wz) = (cx * 32 + x as i32, cz * 32 + z as i32); let h = w.column(wx as f64, wz as f64).h as i32; if h > 40 && h < 100 && (0..7).all(|k| v[alw_core::blocks::idx(x, (h - 1 - k) as usize, z)] == 0) { found = Some((wx, h, wz)); break 'g; } } } } } }
        println!("grotte : entrée {found:?}"); if let Some((x, h, z)) = found { s.sel = 3; s.third = false; s.player.p = [x as f64 + 0.5, h as f64 - 3.0, z as f64 + 0.5]; pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); s.player.pitch = 0.9; s.tick(0.0, none, Actions::default()); }
    }
    if scene == "sous_eau" { let (x, z) = (look[0].floor() + 0.5, look[2].floor() + 0.5); let w = WorldGen::new(SEED).column(x, z).water; println!("niveau d'eau {w}"); s.third = false; s.sel = 8; s.player.p = [x, w - 2.6, z]; s.tick(0.0, none, Actions::default()); println!("sous l'eau : {}", s.under()); }
    if scene == "faune" {
        // La faune vit quarante secondes, puis la caméra va voir le premier cerf (ou le premier oiseau posé).
        for _ in 0..2400 { s.tick(1.0 / 60.0, none, Actions::default()); }
        println!("faune : {} cerfs, {} oiseaux", s.fauna.deer.len(), s.fauna.birds.len());
        let spot = s.fauna.deer.first().map(|d| d.p).or(s.fauna.birds.first().map(|b| b.p));
        if let Some(q) = spot { let (a, r) = ((q[2] - s.player.p[2]).atan2(q[0] - s.player.p[0]), 8.2); let e = [q[0] - a.cos() * r, q[1] + 4.5, q[2] - a.sin() * r]; s.sel = 8; s.player.p = [e[0], e[1] - 1.62, e[2]]; let f = view::norm([q[0] - e[0], q[1] + 0.8 - e[1], q[2] - e[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); }
    }
    if scene == "carte" {
        // La grande carte dépliée sur ce qu'on a vu du départ.
        s.player.fly = true; for _ in 0..60 { s.tick(1.0 / 60.0, none, Actions::default()); }
        s.toggle_map(); for _ in 0..60 { s.tick(1.0 / 60.0, none, Actions::default()); }
        println!("{scene} : {} pixels explorés, anim {:.2}", s.map.explored(), s.map.anim);
    }
    if scene == "village_desert" || scene == "village_nord" {
        // Le village du désert (grès, terrasses, coupoles) ou de la montagne (rondins, têtes de dragon), et ses habitants.
        let want = if scene == "village_desert" { "desert" } else { "montagne" };
        if let Some(v) = WorldGen::new(SEED).villages_near(0.0, 0.0, 9000.0).into_iter().find(|v| v.kind == want) {
            let c = [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5]; s.hour = 10.5; s.sel = 8; s.third = false; s.player.fly = true;
            let e = [c[0] - 13.0, c[1] + 6.0, c[2] - 13.0]; s.player.p = [e[0], e[1] - 1.62, e[2]]; let f = view::norm([c[0] - e[0], c[1] - e[1], c[2] - e[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin();
            g.settle(); pump(&mut s, &mut g); for _ in 0..900 { s.tick(1.0 / 60.0, none, Actions::default()); } pump(&mut s, &mut g); g.settle();
            println!("{scene} : {} ({}) {:?}, {} habitants", v.name, v.kind, v.c, s.town.folk.len());
        }
    }
    if scene == "village" || scene.starts_with("artisan") || scene == "villageois_echange" || scene == "bourg" || scene == "interieur" || scene.starts_with("reputation") || scene.starts_with("quete") {
        // Le village le plus proche du départ, en milieu de matinée : la place vue d'en haut, ou le forgeron à son poste et la conversation.
        if let Some(v) = s.nearest_village(0.0, 0.0) {
            let c = [v.c[0] as f64 + 0.5, v.c[1] as f64 + 1.0, v.c[2] as f64 + 0.5]; s.hour = 10.5; s.sel = 8; s.third = false; s.player.fly = true;
            let look = |s: &mut Session, e: [f64; 3], q: [f64; 3]| { s.player.p = [e[0], e[1] - 1.62, e[2]]; let f = view::norm([q[0] - e[0], q[1] - e[1], q[2] - e[2]]); s.player.yaw = f[0].atan2(f[2]); s.player.pitch = f[1].asin(); };
            look(&mut s, [c[0] - 22.0, c[1] + 14.0, c[2] - 22.0], c); pump(&mut s, &mut g);
            for _ in 0..1500 { s.tick(1.0 / 60.0, none, Actions::default()); } pump(&mut s, &mut g);
            println!("village : {} ({}), {} habitants, ateliers {:?}", v.name, v.kind, s.town.folk.len(), v.crafts);
            if scene.starts_with("artisan") { if let Some(k) = s.town.folk.iter().position(|f| f.craft == Some("forgeron")) {
                let f = s.town.folk[k].clone(); let h = &v.houses[f.house]; let e = [h.inside[0] + (h.inside[0] - f.p[0]) * 0.2, c[1] + 1.62, h.inside[2] + (h.inside[2] - f.p[2]) * 0.2];
                look(&mut s, e, [f.p[0], f.p[1] + 1.2, f.p[2]]); s.player.fly = false; s.tick(0.0, none, Actions::default()); s.talk_to(k); s.add_item("iron_ingot", 2); s.add_item("coal", 8); s.add_item("stick", 6); s.add_item("planks", 10); s.tick(0.0, none, Actions::default());
                if scene == "artisan_commande" { if let Some(i) = s.dialog().and_then(|d| d.options.iter().position(|o| o.0.starts_with("Passer commande"))) { s.choose(i); } }
            } } else if scene.starts_with("quete") { let givers: Vec<usize> = (0..s.town.folk.len()).filter(|&k| s.town.folk[k].v == v.id && Session::gives_quests(&v, &s.town.folk[k])).collect(); if let Some(&k) = givers.first() {
                // Les tâches : un villageois en propose une ; ou, à l'écran, les tâches en cours et la boussole vers la lettre à porter.
                s.set_creative(false); let f = s.town.folk[k].clone(); let e = [f.p[0] + 2.0, f.p[1] + 1.62, f.p[2] + 1.2]; look(&mut s, e, [f.p[0], f.p[1] + 1.2, f.p[2]]); s.player.fly = false; s.tick(0.0, none, Actions::default());
                if scene == "quete_offre" { s.talk_to(k); if let Some(i) = s.dialog().and_then(|d| d.options.iter().position(|o| o.0.starts_with("Une tâche"))) { s.choose(i); } }
                else { let h0 = s.hours; for w in 0..6 { s.hours = h0 + w as f64 * 168.0; for &g in &givers { if s.quests.len() < 3 && !s.quests.iter().any(|q| q.house == s.town.folk[g].house) { s.talk_to(g);
                        if let Some(i) = s.dialog().and_then(|d| d.options.iter().position(|o| o.0.starts_with("Une tâche"))) { s.choose(i); if let Some(i) = s.dialog().and_then(|d| d.options.iter().position(|o| o.0 == "Accepter")) { s.choose(i); } } s.town.talk = None; } } }
                    s.hours = h0; s.add_item("planks", 16); s.notes.clear(); look(&mut s, [c[0] - 12.0, c[1] + 7.0, c[2] - 12.0], c); s.player.fly = true; pump(&mut s, &mut g); }
                s.tick(0.0, none, Actions::default()); println!("{scene} : {:?}", s.quest_lines());
            } } else if scene.starts_with("reputation") { if let Some(k) = s.town.folk.iter().position(|f| f.craft.is_none()) {
                // La réputation : le journal avec les peuples (ami du Royaume, apprécié des ports, mal vu des Clans), ou un village hostile qui vous chasse.
                use alw_core::factions::Faction; s.set_creative(false); s.sway(Faction::Ports, 12.0); s.sway(Faction::Clans, -14.0);
                for w in alw_core::gen::WorldGen::new(SEED).villages_near(c[0], c[2], 2500.0).into_iter().take(8) { s.discover(&w); }
                if scene == "reputation_journal" || scene == "reputation_politique" || scene == "reputation_carte" { s.sway(Faction::Royaume, 45.0); s.town.rep.insert(v.id, 12);
                    if scene != "reputation_journal" { for w in alw_core::gen::WorldGen::new(SEED).villages_near(c[0], c[2], 3000.0) { s.discover(&w); } // les peuples : le Royaume et les Clans en guerre, les ports alliés
                        for (a, b, r, war) in [(Faction::Royaume, Faction::Clans, -70.0, true), (Faction::Royaume, Faction::Ports, 55.0, false)] { let (i, j) = (a as usize, b as usize); s.politics.rel[i][j] = r; s.politics.rel[j][i] = r; s.politics.war[i][j] = war; s.politics.war[j][i] = war; }
                        s.politics.news.push((0, "La guerre ! Le Royaume et les Clans du Nord prennent les armes".into())); s.notes.clear(); }
                    if scene == "reputation_carte" { s.map.zoom = 3; s.toggle_map(); for _ in 0..60 { s.tick(1.0 / 60.0, none, Actions::default()); } } else { s.town.journal = true; } s.tick(0.0, none, Actions::default()); }
                else { s.sway(Faction::Royaume, -60.0); s.town.rep.insert(v.id, -12); s.notes.clear(); let f = s.town.folk[k].clone(); let e = [f.p[0] + 2.0, f.p[1] + 1.62, f.p[2] + 1.2]; look(&mut s, e, [f.p[0], f.p[1] + 1.2, f.p[2]]); s.player.fly = false; s.tick(0.0, none, Actions::default()); s.talk_to(k); s.tick(0.0, none, Actions::default()); }
                println!("{scene} : {:?} ; {:?}", s.faction_lines(), s.dialog().map(|d| d.said));
            } } else if scene == "villageois_echange" { if let Some(k) = s.town.folk.iter().position(|f| f.craft.is_none()) {
                let f = s.town.folk[k].clone(); let e = [f.p[0] + 2.0, f.p[1] + 1.62, f.p[2] + 1.2]; look(&mut s, e, [f.p[0], f.p[1] + 1.2, f.p[2]]); s.player.fly = false; s.tick(0.0, none, Actions::default()); for (id, n) in [("berries", 12), ("wheat", 20), ("leather", 3), ("planks", 16)] { s.add_item(id, n); } s.talk_to(k);
                if let Some(i) = s.dialog().and_then(|d| d.options.iter().position(|o| o.0.starts_with("Échanger"))) { s.choose(i); } s.tick(0.0, none, Actions::default());
            } } else if scene == "interieur" { if let Some(h) = v.houses.iter().find(|h| h.craft.is_none()) {
                // Dans l'auberge, du seuil vers le fond : tables rondes, lustre, cheminée.
                let (dx, dz) = (h.spot[0] - h.inside[0], h.spot[2] - h.inside[2]); let e = [h.inside[0] - dx * 0.15, h.inside[1] + 1.75, h.inside[2] - dz * 0.15];
                look(&mut s, e, [h.spot[0], h.spot[1] + 0.7, h.spot[2]]); s.player.fly = true; s.tick(0.0, none, Actions::default());
            } } else if scene == "bourg" { if let Some(h) = v.houses.iter().find(|h| h.craft.is_none()) {
                // À hauteur d'homme sur la place, face à l'auberge.
                let (dx, dz) = (h.ring[0] - c[0], h.ring[2] - c[2]); let l = dx.hypot(dz).max(0.01); let e = [c[0] + dx / l * 2.5 - dz / l * 2.0, c[1] + 1.7, c[2] + dz / l * 2.5 + dx / l * 2.0];
                look(&mut s, e, [h.door[0], h.door[1] + 3.2, h.door[2]]); s.player.fly = true; s.tick(0.0, none, Actions::default());
            } } else { s.tick(0.0, none, Actions::default()); }
        }
    }
    if scene == "jeu" {
        // Scénario : casser le bloc visé, puis poser de la pierre, avec les vrais chemins du jeu.
        s.sel = 0; if s.target.is_none() { s.player.pitch = -0.9; s.tick(0.0, none, Actions::default()); } let t = s.target.expect("un bloc visé"); let before = s.inv.iter().flatten().count();
        for _ in 0..240 { s.tick(1.0 / 60.0, none, Actions { mine: true, place: false, ..Default::default() }); if alw_core::player::Voxels::get(&s.world, t.x, t.y, t.z) == Some(0) { break; } }
        println!("casse : {} -> {:?}, objets {} -> {}", alw_core::blocks::BLOCKS[t.id as usize].name, alw_core::player::Voxels::get(&s.world, t.x, t.y, t.z), before, s.inv.iter().flatten().count());
        s.sel = 5; s.tick(0.0, none, Actions::default()); s.tick(0.0, none, Actions { mine: false, place: true, ..Default::default() }); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); println!("pose : cible {:?}", s.target.map(|t| alw_core::blocks::BLOCKS[t.id as usize].name));
    }
    if ["survie", "craft", "campement", "mort", "ramassage", "fissure", "construction", "faune", "combat", "tenue", "creatures", "titre", "menagerie", "chat", "oeufs"].contains(&scene.as_str()) || scene.starts_with("combat_") || scene.ends_with("video_combat") {
        // Survie : on retombe au sol, un établi et un feu de camp devant soi, des jauges entamées.
        use alw_core::blocks::{is_solid, B}; use alw_core::player::Voxels;
        s.player.fly = false; s.third = false; s.sel = 2; for _ in 0..240 { s.tick(1.0 / 60.0, none, Actions::default()); } if s.dead.is_some() { s.respawn(); } s.vit = [100.0; 3];
        let gy = |s: &Session, x: f64, z: f64| { let mut y = s.player.p[1] as i32 + 4; while y > 2 && !s.world.get(x.floor() as i32, y, z.floor() as i32).is_some_and(is_solid) { y -= 1; } y + 1 };
        let (p, fx, fz) = (s.player.p, s.player.yaw.sin(), s.player.yaw.cos()); let (sx, sz) = (-fz, fx); let at = |k: f64, l: f64| (p[0] + fx * k + sx * l, p[2] + fz * k + sz * l);
        let (wx, wz) = at(3.6, 1.4); let y2 = gy(&s, wx, wz);
        // Le feu sur la terre ferme la plus proche de la vue : jamais dans l'eau ni sous l'établi.
        let dry = |s: &Session, x: f64, z: f64| { let y = gy(s, x, z); (y as f64 - s.player.p[1]).abs() <= 1.5 && s.world.get(x.floor() as i32, y, z.floor() as i32).is_some_and(|b| !alw_core::blocks::is_water(b)) && !s.world.get(x.floor() as i32, y - 1, z.floor() as i32).is_some_and(alw_core::blocks::is_water) };
        let (cx, cz) = (0..40).map(|i| (2.4 + (i / 8) as f64 * 0.5, (i % 8) as f64 * 0.3 * if i % 2 == 0 { 1.0 } else { -1.0 } - 0.6)).map(|(k, l)| at(k, l)).find(|q| dry(&s, q.0, q.1) && (q.0.floor() != wx.floor() || q.1.floor() != wz.floor())).unwrap_or(at(2.6, 0.0)); let y1 = gy(&s, cx, cz);
        s.world.edit_many(&[(cx.floor() as i32, y1, cz.floor() as i32, B::CAMPFIRE), (wx.floor() as i32, y2, wz.floor() as i32, B::WORKBENCH)]); pump(&mut s, &mut g);
        s.player.pitch = -0.32; s.vit = [62.0, 34.0, 17.0]; s.stamina = 41.0;
        if scene == "survie" { let (dx, dz) = at(5.5, -2.6); s.fauna.put([dx, gy(&s, dx, dz) as f64, dz], s.player.yaw + 2.0); s.air = 55.0; s.tick(0.0, none, Actions::default()); s.hurt_at = s.elapsed - 0.25; }
        if scene == "craft" { s.inv = [None; alw_core::session::INV_SIZE]; for (id, n) in [("oak_log", 3), ("planks", 6), ("stick", 5), ("stone", 4), ("raw_meat", 2), ("berries", 7), ("leather", 1), ("glowcap", 2), ("pickaxe", 1)] { s.add_item(id, n); } s.inv_open = true; }
        if scene == "mort" { s.harm(500.0, "Une chute", false); }
        if scene == "ramassage" {
            // Ce qui se ramasse : branches, cailloux, un myrtillier chargé et un autre déjà cueilli, posés sur le sol sec devant soi.
            let mut used = vec![(cx.floor(), cz.floor()), (wx.floor(), wz.floor())]; let mut edits = Vec::new();
            for (b, k, l) in [(B::TWIGS, 2.0, -0.8), (B::PEBBLES, 2.2, 0.3), (B::BLUEBERRY, 2.6, -1.6), (B::BLUEBERRY_PICKED, 2.8, 1.2), (B::TWIGS, 3.0, -0.2)] {
                let spot = (0..30).map(|i| (k + (i / 6) as f64 * 0.4, l + ((i % 6) as f64 - 2.5) * 0.35)).map(|(a, c)| at(a, c)).find(|q| dry(&s, q.0, q.1) && !used.contains(&(q.0.floor(), q.1.floor())));
                if let Some((x, z)) = spot { used.push((x.floor(), z.floor())); edits.push((x.floor() as i32, gy(&s, x, z), z.floor() as i32, b)); }
            }
            s.world.edit_many(&edits); pump(&mut s, &mut g); s.player.pitch = -0.55; s.inv = [None; alw_core::session::INV_SIZE]; for (id, n) in [("stick", 4), ("pebble", 6), ("fiber", 3), ("seeds", 2), ("stone_knife", 1), ("stone_axe", 1), ("stone_pickaxe", 1)] { s.add_item(id, n); } s.sel = 4;
        }
        if scene == "construction" {
            // Une cabane devant la caméra : plancher de dalles, murs de planches, porte entrouverte, deux fenêtres, poteaux d'angle,
            // toit de chaume en pente, escalier de pierre au seuil, échelle contre le pignon. Tout en blocs du jeu.
            use alw_core::blocks::by_name; let b = |n: &str| by_name(n).expect(n); let p = s.player.p; let yaw = s.player.yaw;
            let f = alw_core::shapes::facing_of(yaw.sin(), yaw.cos()); let (fx, fz) = [(0, 1), (1, 0), (0, -1), (-1, 0)][f as usize]; let (sx, sz) = (-fz, fx);
            let (bx, bz) = (p[0].floor() as i32 + fx * 6, p[2].floor() as i32 + fz * 6); let y0 = gy(&s, bx as f64 + 0.5, bz as f64 + 0.5); let mut e = Vec::new();
            let at = |k: i32, l: i32| (bx + fx * k + sx * l, bz + fz * k + sz * l); let turn = |n: &str, t: u8| alw_core::shapes::variant(b(n), (f + t) % 4, false, false, false);
            for k in -1..6 { for l in -4..5 { let (x, z) = at(k, l); e.push((x, y0 - 1, z, B::STONE)); for h in 0..7 { e.push((x, y0 + h, z, 0)); } } }
            for k in 0..5 { for l in -3..4 { let (x, z) = at(k, l); e.push((x, y0, z, b("planks_slab_top"))); } }
            for k in 0..5 { for l in -3..4 { let edge = k == 0 || k == 4 || l == -3 || l == 3; if !edge { continue; } let (x, z) = at(k, l); let corner = (k == 0 || k == 4) && (l == -3 || l == 3);
                for h in 1..4 { let id = if corner { b("wood_pillar") } else if k == 0 && l == 0 && h < 3 { if h == 1 { alw_core::shapes::variant(b("door"), f, false, true, false) } else { alw_core::shapes::variant(b("door"), f, false, true, true) } }
                    else if h == 2 && k == 0 && (l == -2 || l == 2) { alw_core::shapes::variant(b("window"), f, false, false, false) } else if h == 2 && (l == -3 || l == 3) && k == 2 { alw_core::shapes::variant(b("window"), f + 1, false, false, false) } else { B::PLANKS }; e.push((x, y0 + h, z, id)); } } }
            // toit : deux pans de chaume qui montent vers le faîte, une rangée de chaume plein au sommet
            for k in -1..6 { for l in -4..5 { let (x, z) = at(k, l); let side = if l < 0 { 3 } else { 1 }; let h = if l.abs() >= 3 { 4 } else { 5 }; e.push((x, y0 + h, z, if l == 0 { B::THATCH } else { turn("thatch_stairs", side) })); } }
            for k in [0, 4] { for l in -2..3 { let (x, z) = at(k, l); e.push((x, y0 + 4, z, B::PLANKS)); } } // pignons
            let (x, z) = at(-1, 0); e.push((x, y0, z, turn("stone_bricks_stairs", 0)));
            // volets ouverts à côté des fenêtres de façade, avant-toit en escaliers renversés sous le bord du toit
            for l in [-2, 2] { let (x, z) = at(-1, l); let _ = (x, z); } for l in [-3, 3] { let (x, z) = at(-1, l); e.push((x, y0 + 3, z, turn("planks_stairs_top", 2))); }
            for h in 1..4 { let (x, z) = at(2, 4); e.push((x, y0 + h, z, turn("ladder", 3))); }
            s.world.edit_many(&e); pump(&mut s, &mut g); s.player.pitch = -0.12; s.sel = 4;
        }
        if scene == "tenue" {
            // Le personnage vu de dos, en troisième personne : casque, plastron, jambières, bottes et bouclier de fer, le sac au dos.
            for (i, id) in [(0, "iron_helmet"), (1, "iron_chestplate"), (2, "leather_pants"), (3, "leather_boots"), (4, "backpack"), (5, "iron_shield")] { if alw_core::data::def(id).is_some() { s.equip[i] = Some(alw_core::session::Stack::new(id, None)); } }
            s.third = true; s.player.yaw += 2.6; s.player.pitch = -0.2; s.tick(0.0, none, Actions::default());
        }
        if scene.starts_with("combat_") || scene.ends_with("video_combat") {
            // La refonte du combat, figée à un instant du geste : brigands devant soi, de jour. « combat_prep » : la préparation
            // (le bras recule et se lève) ; « combat_coup » : en pleine phase active (la traînée de l'épée, un brigand touché) ;
            // « combat_lourd » : la masse qui vient de s'abattre (l'onde de poussière) ; « combat_groupe » : cinq brigands qui
            // tournent autour du joueur, vu de dos, la cible verrouillée.
            s.hour = 15.0; s.wild.all.clear(); s.horde.foes.clear(); s.guide = 99; s.player.pitch = -0.1; s.stamina = 100.0;
            let arme = if scene == "combat_lourd" { "iron_hammer" } else { "sword" }; s.inv[0] = Some(alw_core::session::Stack::new(arme, None)); s.sel = 0;
            let sp = alw_core::hostile::species("brigand").unwrap_or(0); let mut ids = Vec::new();
            let places: &[(f64, f64)] = if scene == "combat_groupe" { &[(2.6, 0.0), (1.8, 1.9), (1.8, -1.9), (-0.4, 2.6), (-0.4, -2.6)] } else { &[(2.3, 0.5), (2.9, -1.3), (3.4, 1.6)] };
            for &(k, l) in places { let (x, z) = at(k, l); let i = s.horde.put(sp, [x, gy(&s, x, z) as f64, z], (s.player.p[0] - x).atan2(s.player.p[2] - z), false); s.horde.foes[i].state = alw_core::hostile::Ai::Combat; s.horde.foes[i].alert = 1.0; s.horde.foes[i].seen = Some(s.player.p); s.horde.foes[i].cd = 2.0; ids.push(i); }
            let tenir = |s: &mut Session, ids: &[usize]| for &i in ids { if s.horde.foes[i].dead == 0.0 { s.horde.foes[i].cd = s.horde.foes[i].cd.max(1.0); s.horde.foes[i].wind = 0.0; } };
            let dt = 1.0 / 60.0; let clic = Actions { mine: true, ..Default::default() };
            match scene.as_str() {
                "video_combat" | "plat_video_combat" => { let p = s.player.p; s.player.p[1] = gy(&s, p[0], p[2]) as f64; s.player.fly = false; s.player.pitch = -0.08; for _ in 0..30 { s.tick(1.0 / 60.0, none, Actions::default()); } /* sur le sol plat, d'aplomb */ for &i in &ids { s.horde.foes[i].hp = 30.0; s.horde.foes[i].cd = 1.5 + i as f64 * 0.7; } }
                "combat_groupe" => { s.third = true; for k in 0..240 { s.vit[0] = 100.0; s.tick(dt, none, Actions::default()); if k == 10 { s.verrouiller(); } } }
                "combat_prep" => { tenir(&mut s, &ids); s.tick(dt, none, clic); while s.combat.phase == alw_core::combat::Phase::Prep && s.combat.t < s.combat.duree() * 0.85 { tenir(&mut s, &ids); s.tick(dt * 0.25, none, Actions::default()); } }
                "combat_coup" => { tenir(&mut s, &ids); s.tick(dt, none, clic); for _ in 0..200 { tenir(&mut s, &ids); s.tick(dt * 0.25, none, Actions::default()); if s.combat.phase == alw_core::combat::Phase::Actif && s.combat.t >= s.combat.duree() * 0.55 { break; } } }
                _ => { tenir(&mut s, &ids); for _ in 0..400 { tenir(&mut s, &ids); s.tick(dt * 0.5, none, clic); if s.combat.phase == alw_core::combat::Phase::Suite { break; } } for _ in 0..4 { s.tick(dt * 0.5, none, Actions::default()); } }
            }
            println!("{scene} : phase {:?} ({:.2}), coup « {} », geste {:.2}, {} particules, verrou {:?}, trace {:?}", s.combat.phase, s.combat.t, s.combat.coup.nom, s.combat.geste(), s.particules.toutes.len(), s.combat.verrou, s.combat.trace);
        }
        if scene == "combat" {
            // Un loup qui arrive de face, bouclier de fer au bras et garde levée, épée en main et coup lourd en charge.
            s.equip[5] = Some(alw_core::session::Stack::new("iron_shield", None)); s.inv[0] = Some(alw_core::session::Stack::new("sword", None)); s.sel = 0; s.player.pitch = -0.08;
            s.tick(0.0, none, Actions::default());
        }
        if scene == "faune" {
            // Une meute de loups qui approche, un sanglier qui fouille le sol, l'arc en main et une flèche plantée devant soi.
            use alw_core::wild::Kind as K; s.inv[0] = Some(alw_core::session::Stack::new("bow", None)); s.sel = 0; s.add_item("arrow", 12); s.player.pitch = -0.05;
            for (k, l, kind) in [(7.0, -1.0, K::Wolf), (8.5, 0.6, K::Wolf), (9.5, -2.2, K::Wolf), (6.0, 3.2, K::Boar)] { let (x, z) = at(k, l); s.wild.put(kind, [x, gy(&s, x, z) as f64, z], s.player.yaw + 3.0 + l * 0.1, false); }
            let (ax, az) = at(3.0, 0.4); s.arrows.push(alw_core::outdoors::Arrow { p: [ax, gy(&s, ax, az) as f64 + 0.25, az], v: [s.player.yaw.sin() * 20.0, -14.0, s.player.yaw.cos() * 20.0], stuck: true, life: 0.0, pow: 1.0, npc: false });
        }
        if scene == "chat" { s.chat = Some("/vitesse 20".into()); }
        if scene == "oeufs" { s.set_creative(true); s.inv_open = true; s.tab = alw_core::session::tabs().iter().position(|t| t.0 == "Œufs").unwrap_or(0); }
        if scene == "menagerie" {
            // Toutes les bêtes sculptées en rang devant soi, en plein jour : ours, sanglier, loup, renard, bouquetin, lièvre, lézard, un cerf derrière.
            use alw_core::wild::Kind as K; s.hour = 14.5; s.player.pitch = -0.2; s.sel = 8; s.player.p[1] += 3.0;
            for (kind, l, k) in [(K::Bear, -5.5, 12.0), (K::Boar, -2.8, 11.0), (K::Wolf, -0.6, 11.0), (K::Fox, 1.4, 10.5), (K::Ibex, 3.4, 11.0), (K::Hare, 5.0, 10.0), (K::Lizard, 1.0, 9.0), (K::Crow, -1.8, 9.5)] { let (x, z) = at(k, l); s.wild.put(kind, [x, gy(&s, x, z) as f64, z], s.player.yaw + 1.5, false); }
            let (x, z) = at(14.0, -1.0); s.fauna.put([x, gy(&s, x, z) as f64, z], s.player.yaw + 1.9);
        }
        if scene == "fissure" {
            // Un bloc à moitié cassé à la pioche de pierre : les fissures doivent se voir.
            s.inv[0] = Some(alw_core::session::Stack::new("stone_pickaxe", None)); s.sel = 0; s.player.pitch = -0.75; s.tick(0.0, none, Actions::default());
            for _ in 0..8 { match s.target { Some(t) if alw_core::blocks::is_deco(t.id) => { s.world.edit(t.x, t.y, t.z, 0); pump(&mut s, &mut g); s.tick(0.0, none, Actions::default()); } _ => break } } // les herbes d'abord : c'est le bloc dessous qu'on veut voir se fendre
            for _ in 0..600 { s.stamina = 100.0; s.tick(1.0 / 60.0, none, Actions { mine: true, place: false, ..Default::default() }); if s.progress() > 0.62 { break; } }
            println!("fissure : progression {:.2}, cible {:?}", s.progress(), s.target.map(|t| alw_core::blocks::BLOCKS[t.id as usize].name));
        }
        // L'écran titre : dix secondes de survol, le temps de quitter le départ et d'approcher le premier village.
        if scene == "titre" { for i in 0..300 { s.tour_step(1.0 / 30.0); s.tick(1.0 / 30.0, none, Actions::default()); if i % 30 == 29 { pump(&mut s, &mut g); } } pump(&mut s, &mut g); println!("titre : survol en {:?}", s.player.p); }
        if scene != "fissure" { s.tick(0.0, none, Actions::default()); }
        // Les quatre créatures communes, au crépuscule, à quelques pas : pour juger des modèles en jeu.
        if scene == "creatures" { s.hour = 19.4; for (k, id) in ["rodeur", "brigand", "rodeuse", "rampant"].iter().enumerate() { let (fy, p0) = (s.player.yaw, s.player.p); let (fx, fz) = (fy.sin(), fy.cos()); let side = -2.4 + k as f64 * 1.6;
            // Sur la terre ferme (pas au fond de l'eau) : la première colonne sèche en avançant.
            let (x, z) = (3..12).map(|d| (p0[0] + fx * d as f64 + fz * side, p0[2] + fz * d as f64 - fx * side)).find(|(x, z)| { let y = gy(&s, *x, *z) as i32; !s.world.get(x.floor() as i32, y, z.floor() as i32).is_some_and(alw_core::blocks::is_water) }).unwrap_or((p0[0] + fx * 4.5, p0[2] + fz * 4.5)); let sp = alw_core::hostile::species(id).unwrap(); let i = s.horde.put(sp, [x, gy(&s, x, z) as f64, z], s.player.yaw + 3.14, false); s.horde.foes[i].state = alw_core::hostile::Ai::Detection; } s.tick(0.0, none, Actions::default()); println!("créatures : {} {:?}", s.horde.foes.len(), s.horde.foes.iter().map(|f| f.p).collect::<Vec<_>>()); }
        if scene == "combat" { let (x, z) = at(3.2, 0.3); s.wild.put(alw_core::wild::Kind::Wolf, [x, gy(&s, x, z) as f64, z], s.player.yaw + 3.14, false); s.guard_t = 0.12; s.anim.guard = 1.0; s.charge = 0.5; s.guide = 99; println!("combat : {} bêtes", s.wild.all.len()); } println!("{scene} : établi et feu {:?}, prey {:?}, mort {:?}", s.stations(), s.prey, s.dead);
    }
    let mut menu = hud::Menu { open: scene == "menu" || scene == "commandes" || scene == "credits", controls: scene == "commandes", credits: scene == "credits", weather: 3, quality: 4, hud: 2, ..hud::Menu::new() };
    if scene == "titre" { menu.title = Some(hud::Title::new(vec![hud::WorldInfo { name: "Premier monde".into(), seed: SEED, profile: 1, hours: 130.0, age: "il y a 2 h".into() }], "Premier monde")); }
    let info = if scene == "f3" || scene == "foret" { debug_lines(&s, 240.0, 5_200_000, "Ultra") } else { Vec::new() };
    let t1 = Instant::now(); let mut tris = 0;
    if scene == "arc" || scene == "arc_tiers" { s.anim.bow = 1.0; }
    // dix images ; quatre seulement si la carte est si lente que la première a pris plus de trois secondes, deux au-delà de
    // quinze (la carte logicielle de test met jusqu'à une minute par image dans la ville dense d'Aethéria)
    s.woods_settle(); // la brume des bois, sans attendre qu'elle s'installe
    // Vidéo d'essai (ALW_VIDEO = nombre d'images) : le jeu avance d'un trentième de seconde par image, la scène jouée par
    // `video_pas` ; chaque image est ajoutée, brute (BGR, de bas en haut), au fichier .rgb à côté de la capture, que le
    // CI assemble en MP4. Ce n'est pas du temps réel : la carte logicielle est lente, mais la vidéo est fluide.
    if let Some(nb) = std::env::var("ALW_VIDEO").ok().and_then(|v| v.parse::<usize>().ok()) {
        let out = a[0].replace(".bmp", ".rgb"); let mut fich = std::fs::File::create(&out).expect("fichier vidéo"); let t = Instant::now();
        for f in 0..nb { for k in 0..2 { let (i, act) = video_pas(&mut s, &scene, f * 2 + k); s.tick(1.0 / 60.0, i, act); }
            let (b, fo) = s.sync(); for c in b { g.upload(c); } for k in fo { g.forget(k); }
            draw(&mut g, &md, &s, 3.0 + f as f64 / 30.0, w as f32, h as f32, None, [w as f32 * 0.62, h as f32 * 0.4], &menu, &info); g.settle();
            let (_, _, px) = g.read_bgr(); use std::io::Write; fich.write_all(&px).expect("écriture vidéo");
            if f % 30 == 0 { println!("vidéo : image {f}/{nb} ({:.1} s), {} notes, phase {:?}", t.elapsed().as_secs_f64(), s.notes.len(), s.combat.phase); } }
        println!("VIDEO {w} {h} {nb} images en {:.0} s", t.elapsed().as_secs_f64()); std::process::exit(0);
    }
    let mut n = 10; let mut k = 0; while k < n { tris = draw(&mut g, &md, &s, 3.0 + k as f64 / 60.0, w as f32, h as f32, None, [w as f32 * 0.62, h as f32 * 0.4], &menu, &info); g.settle(); if k == 0 && t1.elapsed().as_secs_f64() > 3.0 { n = if t1.elapsed().as_secs_f64() > 15.0 { 2 } else { 4 }; } k += 1; }
    println!("{n} images, {:.1} M triangles, {:.0} ms par image sur cette carte", tris as f64 / 1e6, t1.elapsed().as_secs_f64() * 1000.0 / n as f64);
    let (w, h, px) = g.read_bgr();
    if px.iter().all(|v| *v == 0) { eprintln!("image noire"); std::process::exit(3); }
    let mut b = Vec::with_capacity(px.len() + 54); let size = (px.len() + 54) as u32;
    b.extend_from_slice(b"BM"); b.extend_from_slice(&size.to_le_bytes()); b.extend_from_slice(&[0; 4]); b.extend_from_slice(&54u32.to_le_bytes()); b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&w.to_le_bytes()); b.extend_from_slice(&h.to_le_bytes()); b.extend_from_slice(&1u16.to_le_bytes()); b.extend_from_slice(&24u16.to_le_bytes()); b.extend_from_slice(&[0; 24]); b.extend_from_slice(&px);
    std::fs::write(&a[0], b).expect("écriture de la capture");
    std::process::exit(0); // la carte logicielle peut caler en se fermant : rien à attendre, l'image est écrite
}
/// Ce que fait le joueur dans une vidéo d'essai, à la demi-image `t` (60 par seconde) : la scène « video_combat » enchaîne
/// un combo et sa finition, attend l'attaque d'un brigand pour l'esquiver au dernier moment, riposte, puis frappe un
/// brigand qui vacille (coup de grâce). Les brigands agissent d'eux-mêmes (le directeur de combat les fait tourner).
fn video_pas(s: &mut Session, scene: &str, t: usize) -> (Input, Actions) {
    let clic = Actions { mine: true, ..Default::default() }; let rien = Actions::default(); s.vit[0] = s.vit[0].max(60.0); s.stamina = s.stamina.max(60.0);
    if !scene.ends_with("video_combat") { return (Input::default(), rien); }
    if t == 10 { s.verrouiller(); }
    let me = s.player.p; let menace = s.horde.foes.iter().any(|f| f.dead == 0.0 && f.wind > 0.0 && f.wind < 0.12 && (f.p[0] - me[0]).hypot(f.p[2] - me[2]) < 3.2);
    let presse = |a: usize| t == a; // un clic (une demi-image)
    match t {
        // un combo : taille, revers, puis le bouton tenu : la finition circulaire
        _ if presse(40) || presse(66) => (Input::default(), clic),
        92..=150 => (Input::default(), clic),
        // l'esquive au dernier moment, quand un brigand frappe (entre 3 et 7 s), puis la riposte
        180..=420 if menace && s.combat.esquive_cd <= 0.0 && !s.player.rolling() => (Input { roll: true, x: 1.0, ..Default::default() }, rien),
        _ if t > 180 && t < 440 && s.combat.riposte > 0.0 && !s.player.rolling() && !s.combat.occupe() => (Input::default(), clic),
        // la suite : des coups réguliers, et le coup de grâce sur celui qui vacille
        440..=600 if t % 24 == 0 => (Input::default(), clic),
        _ => (Input::default(), rien),
    }
}
/// Les structures exportées des parties précédentes (dossier « structures » à côté du jeu) remplacent leurs patrons.
fn load_structures() {
    let mut bad = Vec::new();
    for e in std::fs::read_dir(beside_exe("structures")).into_iter().flatten().flatten() {
        let p = e.path(); if p.extension().and_then(|x| x.to_str()) != Some("txt") { continue; }
        if let Err(err) = std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| alw_core::structures::register(&t)) { bad.push(format!("{} : {err}", p.display())); }
    }
    if !bad.is_empty() { report(&format!("Structures illisibles (ignorées) :\n{}", bad.join("\n"))); }
}
fn main() {
    std::panic::set_hook(Box::new(|i| report(&format!("Erreur : {i}"))));
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--capture") { capture(&args[2..]); return; }
    // en jeu (pas pendant les captures, où personne ne cliquerait) : un plantage s'affiche dans une fenêtre, au lieu de fermer en silence
    std::panic::set_hook(Box::new(|i| { let m = format!("Erreur : {i}"); report(&m); alert(&format!("Le jeu a rencontré une erreur et doit s'arrêter.\n\n{m}\n\nLe détail est enregistré dans {}", beside_exe("alw-erreur.txt").display())); }));
    load_structures();
    let el = EventLoop::new().expect("boucle d'évènements"); el.set_control_flow(ControlFlow::Poll);
    let mut app = App::default();
    el.run_app(&mut app).expect("boucle principale");
}

/// « gal_3_face » → (3, "face").
fn gal_vue(g: &str) -> (usize, &str) { let mut it = g[4..].splitn(2, '_'); (it.next().and_then(|x| x.parse().ok()).unwrap_or(0), it.next().unwrap_or("face")) }
/// La caméra et le point regardé (coordonnées du monde) d'une vue de la galerie des patrons.
fn gal_cam(k: usize, vue: &str) -> ([f64; 3], [f64; 3]) {
    let (id, _) = alw_core::aetheria::GALERIE[k]; let (l, d, h) = alw_core::aeth_patrons::capitale::patron(id).unwrap().dims; let sp = alw_core::aetheria::galerie_spot(k);
    let o = alw_core::aetheria::world([sp[0], sp[1] + 1, sp[2]]); let o = [o[0] as f64, o[1] as f64, o[2] as f64]; let at = |u: f64, v: f64, w: f64| [o[0] + u, o[1] + v, o[2] + w];
    let (cu, cv, cw) = (l as f64 / 2.0, h as f64 * 0.42, d as f64 / 2.0); let dd = (l.max(d).max(h) as f64) * 0.8 + 4.0;
    match vue {
        "dos" => (at(cu - dd * 0.7, cv + dd * 0.5, cw - dd * 0.95), at(cu, cv, cw)),
        "int" => match id { "B46" => (at(8.5, 1.6, 10.0), at(8.5, 3.0, 2.0)), "B47" => (at(9.5, 1.6, 12.0), at(9.5, 3.0, 2.0)), "B48" => (at(12.5, 2.6, 16.5), at(12.5, 5.0, 3.0)), "B50" => (at(7.5, 1.6, 9.0), at(7.5, 3.0, 1.0)), "B44" => (at(14.5, 2.6, 18.5), at(14.5, 3.5, 3.0)), "B45" => (at(17.5, 2.6, 21.0), at(17.5, 4.0, 5.0)), "B41" => (at(19.5, 8.6, 20.5), at(19.5, 11.0, 4.0)), "B42" => (at(6.5, 3.6, 8.0), at(6.5, 4.0, 1.0)), "B43" => (at(10.5, 4.6, 11.0), at(10.5, 5.0, 1.0)), "B38" => (at(14.5, 2.6, 17.5), at(14.5, 3.5, 3.0)), "B39" => (at(5.5, 1.6, 7.5), at(5.5, 2.0, 2.0)), "B40" => (at(12.5, 2.6, 18.5), at(12.5, 3.5, 6.0)), "B34" => (at(10.5, 2.6, 11.5), at(10.5, 3.5, 3.0)), "B35" => (at(17.5, 3.6, 19.5), at(17.5, 5.0, 8.0)), "B36" => (at(24.5, 4.6, 31.5), at(24.5, 6.0, 10.0)), "B37" => (at(11.5, 2.6, 13.5), at(11.5, 3.5, 3.0)), "B02" => (at(11.5, 2.6, 14.5), at(11.5, 3.5, 3.0)), "B03" => (at(14.5, 2.6, 18.5), at(14.5, 3.5, 3.0)), "B04" => (at(19.5, 3.6, 21.5), at(19.5, 4.5, 3.0)), "B05" => (at(12.5, 2.6, 13.5), at(12.5, 3.5, 3.0)), "B06" => (at(15.5, 3.6, 17.5), at(15.5, 4.5, 3.0)), "B07" => (at(17.5, 3.6, 21.5), at(17.5, 4.5, 3.0)), "B08" => (at(9.5, 2.6, 10.5), at(9.5, 4.0, 3.0)), "B09" => (at(12.5, 4.6, 12.5), at(12.5, 6.0, 4.0)), "B10" => (at(3.5, 2.6, 3.0), at(24.0, 3.5, 3.0)), "B11" => (at(13.5, 6.6, 12.5), at(13.5, 8.0, 4.0)), "B12" => (at(5.5, 1.1, 6.5), at(1.5, 1.6, 1.5)), "B13" => (at(6.5, 1.1, 7.5), at(1.5, 1.6, 1.5)), "B14" => (at(7.5, 1.1, 8.4), at(1.5, 1.6, 1.5)), "B15" => (at(3.5, 1.1, 9.5), at(2.5, 1.6, 1.5)), "B16" => (at(5.5, 1.1, 7.5), at(1.5, 1.6, 1.5)), "B17" => (at(6.5, 1.1, 9.5), at(1.5, 1.8, 7.5)), "B18" => (at(7.5, 1.1, 11.5), at(7.5, 2.8, 4.0)), "B19" => (at(8.5, 1.1, 11.5), at(8.5, 3.0, 1.5)), "B20" => (at(4.5, 1.1, 5.5), at(7.5, 1.6, 2.5)), "B21" => (at(9.5, 1.1, 8.0), at(10.5, 1.6, 2.5)), "B23" => (at(6.5, 1.1, 7.5), at(6.5, 2.8, 1.5)), "B24" => (at(8.5, 1.1, 9.8), at(8.5, 4.5, 2.0)), "B25" => (at(7.5, 1.1, 11.5), at(2.5, 2.0, 4.0)), "B26" => (at(10.5, 1.1, 13.5), at(4.0, 2.2, 4.0)), "B27" => (at(14.5, 1.1, 19.5), at(14.5, 6.0, 4.0)), "B28" => (at(9.5, 1.1, 11.5), at(9.5, 3.5, 2.0)), "B29" => (at(9.5, 1.1, 9.5), at(11.0, 2.0, 1.5)), "B30" => (at(5.5, 1.1, 9.5), at(5.5, 1.8, 2.0)), "B31" => (at(8.5, 1.1, 7.5), at(2.5, 2.0, 2.0)), "B32" => (at(11.5, 1.1, 15.5), at(11.5, 2.5, 2.0)), "B33" => (at(12.5, 1.1, 13.5), at(9.0, 3.0, 8.0)), _ => (at(4.5, 1.1, 6.5), at(4.5, 1.8, 1.5)) },
        // de face : depuis le sud-est, comme les planches (la façade et le flanc est)
        _ => (at(cu + dd * 0.7, cv + dd * 0.5, cw + dd * 0.95), at(cu, cv, cw)),
    }
}
