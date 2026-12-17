//! Les commandes du chat (touche T ou « / » en jeu) et les œufs d'apparition.
//!
//! Commandes : /aide, /jour, /midi, /soir, /nuit, /heure <h>, /avance [h], /vitesse <x>, /figer, /survie, /creatif,
//! /vol. Les accents, la barre oblique et la casse sont facultatifs.
//! Œufs : un œuf par créature, hostile ou non ; en main, un clic droit sur un bloc fait naître la créature dessus
//! (dans l'eau pour les bêtes de mer). En survie, l'œuf est consommé.
use crate::session::Session;
use crate::wild::Kind;

/// Les œufs d'apparition : identifiant de l'objet, nom de la créature.
pub const EGGS: [(&str, &str); 93] = [
    ("egg_rodeur", "rôdeur décharné"), ("egg_brigand", "brigand errant"), ("egg_rodeuse", "bête rôdeuse"), ("egg_rampant", "rampant nocturne"),
    ("egg_colosse", "colosse englouti"), ("egg_roi_noye", "Roi noyé"), ("egg_gardien_soleil", "Gardien du Soleil"), ("egg_premier_roi", "Premier Roi"), ("egg_maitre_forge", "Maître de forge"), ("egg_reine_glaces", "Reine des glaces"), ("egg_automate", "Automate de l'horloger"), ("egg_astronome", "Astronome"), ("egg_mere_racine", "Mère-Racine"), ("egg_capitaine_fantome", "Capitaine fantôme"), ("egg_golem_minerai", "Golem de minerai"), ("egg_champion", "Champion de l'arène"), ("egg_gardien_chacal", "Gardien chacal"), ("egg_archimage", "Archimage"), ("egg_echo_neant", "l'Écho du Néant"), ("egg_colosse_gres", "le Colosse de grès"), ("egg_gardien_givre", "le Gardien du givre"), ("egg_leviathan", "le Léviathan"), ("egg_sylvain_ancestral", "le Sylvain ancestral"), ("egg_sentinelle", "la Sentinelle aethérienne"), ("egg_vaelkar", "Vaelkar"), ("egg_neant", "la manifestation du Néant"), ("egg_bete_corrompue", "bête corrompue"), ("egg_prototype_zero", "Prototype Zéro"), ("egg_automate_forge", "automate de la Forge"), ("egg_titan_bronze", "Titan de Bronze"), ("egg_geolier", "Geôlier éternel"), ("egg_garde_cachots", "garde des cachots"), ("egg_chronos", "Chronos"), ("egg_rouage_gardien", "rouage gardien"), ("egg_automate_corrompu", "automate corrompu"), ("egg_sentinelle_aion", "sentinelle d'AION"), ("egg_azrael", "Azrael, l'Aethérien"), ("egg_azrael_transcendant", "Azrael, le Transcendant"), ("egg_azrael_abomination", "Azrael, l'Abomination"), ("egg_partisan", "partisan"), ("egg_tireur", "tireur de faction"), ("egg_boss_seraphis", "Seraphis"), ("egg_boss_elara", "Elara"), ("egg_boss_kaelos", "Kaelos"), ("egg_boss_lysandra", "Lysandra"), ("egg_automate_ancien", "automate antique"), ("egg_brigand_archer", "archer brigand"), ("egg_brigand_epeiste", "épéiste brigand"), ("egg_brigand_cavalier", "cavalier brigand"), ("egg_brigand_chef", "chef de guerre brigand"), ("egg_capitaine", "capitaine squelette"), ("egg_gardien", "gardien de la crypte"),
    ("egg_deer", "cerf"), ("egg_fox", "renard"), ("egg_hare", "lièvre"), ("egg_crow", "corbeau"), ("egg_wolf", "loup"), ("egg_boar", "sanglier"), ("egg_bear", "ours"),
    ("egg_ibex", "bouquetin"), ("egg_lizard", "lézard"), ("egg_mackerel", "maquereau"), ("egg_reef", "poisson de récif"), ("egg_dolphin", "dauphin"), ("egg_crab", "crabe"),
    ("egg_gull", "goéland"), ("egg_shark", "requin"), ("egg_whale", "baleine"),
    ("egg_cow", "vache"), ("egg_sheep", "mouton"), ("egg_pig", "cochon"), ("egg_horse", "cheval"), ("egg_chicken", "poule"),
    ("egg_fouisseur", "rampant des cavernes"), ("egg_abyssale", "bête des profondeurs"), ("egg_araignee", "araignée des cavernes"), ("egg_golem", "golem de cristal"), ("egg_magma", "rampant de magma"), ("egg_sylvain", "sylvain"), ("egg_noye", "noyé"), ("egg_archer", "archer squelette"), ("egg_fantome", "fantôme"), ("egg_ver", "ver des sables"), ("egg_harpie", "harpie"), ("egg_bat", "chauve-souris"), ("egg_glowbug", "scarabée luisant"),
    ("egg_canalisateur", "Canalisateur"), ("egg_traqueur", "Traqueur"), ("egg_araignee_cristalline", "Araignée cristalline"), ("egg_chevalier_neant", "Chevalier du Néant"), ("egg_anomalie", "Anomalie dimensionnelle"), ("egg_aetherien_corrompu", "Aethérien corrompu"), ("egg_drone_sentinelle", "Drone sentinelle"),
];
fn kind_of(mob: &str) -> Option<Kind> {
    Some(match mob { "fox" => Kind::Fox, "hare" => Kind::Hare, "crow" => Kind::Crow, "wolf" => Kind::Wolf, "boar" => Kind::Boar, "bear" => Kind::Bear, "ibex" => Kind::Ibex, "lizard" => Kind::Lizard, "bat" => Kind::Bat, "glowbug" => Kind::Glowbug,
        "mackerel" => Kind::Fish, "reef" => Kind::Reef, "dolphin" => Kind::Dolphin, "crab" => Kind::Crab, "gull" => Kind::Gull, "shark" => Kind::Shark, "whale" => Kind::Whale, "cow" => Kind::Cow, "sheep" => Kind::Sheep, "pig" => Kind::Pig, "horse" => Kind::Horse, "camel" | "dromadaire" => Kind::Camel, "chicken" => Kind::Chicken, _ => return None })
}
/// Retire accents et majuscules.
fn plain(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'é' | 'è' | 'ê' | 'ë' => 'e', 'à' | 'â' => 'a', 'î' | 'ï' => 'i', 'ô' => 'o', 'ù' | 'û' => 'u', 'ç' => 'c', c => c }).collect() }

impl Session {
    /// Exécute une ligne du chat ; rend la réponse à afficher.
    pub fn command(&mut self, line: &str) -> String {
        let l = plain(line.trim()); let l = l.trim_start_matches('/'); let mut w = l.split_whitespace(); let cmd = w.next().unwrap_or(""); let arg = w.next();
        let num = |a: Option<&str>| a.and_then(|x| x.replace(',', ".").trim_end_matches('h').parse::<f64>().ok());
        let at = |s: &mut Session, h: f64, what: &str| { let d = (h - s.hour).rem_euclid(24.0); s.pass_hours(d); format!("Il est {}h : {what}", h as i32) };
        match cmd {
            "" => String::new(),
            "grotte" => self.goto_hall(arg),
            "village" => self.village_report(),
            "brigands" => if self.raid_now() { "Une bande de brigands marche sur le village pilote.".into() } else { "Pas de bande possible ici (approchez du village pilote).".into() },
            "lieu" | "lieux" => self.goto_place(arg),
            // Aethéria (outils de développement) : y aller, en revenir, ouvrir la porte d'un pont
            "aetheria" => { if self.in_aetheria() { return "Vous êtes déjà à Aethéria.".into(); } self.camp.flags.insert("aeth_portail".into()); let back = self.player.p; self.aeth_enter(back); "Le portail s'ouvre : Aethéria.".into() }
            "retour" => if self.in_aetheria() { self.aeth_leave(); "Retour au monde principal.".into() } else { "Vous êtes dans le monde principal.".into() },
            "pont" => match arg.and_then(|a| a.parse::<usize>().ok()).filter(|k| (1..=4).contains(k)) { Some(k) => { self.camp.flags.insert(format!("aeth_pont{k}")); format!("La porte du pont {k} ({}) s'ouvrira à votre approche.", crate::aetheria::LANDS[k - 1].0) } None => "/pont 1 à 4 : ouvre la porte d'un pont d'Aethéria".into() },
            "fils" | "mecanismes" => self.wires_report(48.0).join("\n"),
            "coin1" => self.set_corner(0), "coin2" => self.set_corner(1),
            "annuler" | "undo" => self.undo_last(), "retablir" | "refaire" | "redo" => self.redo_last(),
            "remplir" | "fill" => self.fill_box("remplir", arg), "vider" => self.fill_box("vider", None), "murs" => self.fill_box("murs", arg), "sol" => self.fill_box("sol", arg),
            "copier" | "copy" => self.copy_box(), "coller" | "paste" => self.paste(), "miroir" => self.mirror_clip(), "oublier" | "deselectionner" => self.clear_corners(),
            "exporter" | "export" => self.export(arg),
            "structures" => { let v = crate::structures::names(); if v.is_empty() { "Aucune structure exportée pour l'instant : /coin1, /coin2 puis /exporter nom".into() } else { format!("Structures : {}", v.join(", ")) } }
            "aide" | "help" | "?" => "Commandes : /jour /midi /soir /nuit /heure <h> /avance [h] /vitesse <x> /figer /survie /creatif /vol ; construction : /coin1 /coin2 puis /remplir [bloc] /vider /murs /sol /copier /coller /miroir /oublier, /annuler /retablir, /exporter [nom] /structures ; village pilote : /village, /brigands ; exploration : /lieu [tour|cimetiere|brigands|sanctuaire|ruines|grotte|soleil], /grotte [biome], /grotte mine, /grotte bouche, /grotte camp, /grotte autel, /grotte caveau".into(),
            "jour" | "matin" => at(self, 7.0, "le jour se lève"), "midi" => at(self, 12.0, "plein jour"), "soir" => at(self, 19.0, "le soir tombe"), "nuit" => at(self, 22.0, "la nuit"),
            "heure" | "temps" => match num(arg) { Some(h) => at(self, h.rem_euclid(24.0), "c'est fait"), None => format!("Il est {}h{:02}. Exemple : /heure 18", self.hour as i32, ((self.hour.fract()) * 60.0) as i32) },
            "avance" | "passer" => { let h = num(arg).unwrap_or(1.0).clamp(0.0, 240.0); self.pass_hours(h); format!("{h} heure(s) passent : il est {}h{:02}", self.hour as i32, (self.hour.fract() * 60.0) as i32) }
            "vitesse" => match num(arg) { Some(x) if x > 0.0 => { self.time_speed = x.min(200.0); self.time_frozen = false; format!("Le temps passe {} fois plus vite (une journée en {:.0} min)", self.time_speed, 25.0 / self.time_speed) } _ => format!("Vitesse du temps : {} (exemple : /vitesse 20, /vitesse 1 pour revenir)", self.time_speed) },
            "figer" | "pause" => { self.time_frozen = !self.time_frozen; if self.time_frozen { "Le temps est figé".into() } else { "Le temps reprend".into() } }
            "survie" => { self.set_creative(false); "Mode survie".into() }
            "creatif" | "creative" => { self.set_creative(true); "Mode créatif : casse instantanée, blocs illimités, œufs d'apparition, /vol pour voler".into() }
            "vol" | "voler" | "fly" => { if !self.creative { return "Le vol demande le mode créatif (/creatif)".into(); } self.player.fly = !self.player.fly; if self.player.fly { "Vol activé".into() } else { "Vol désactivé".into() } }
            _ => format!("Commande inconnue : « {} ». Tapez /aide", line.trim()),
        }
    }
    /// Fait naître la créature d'un œuf en ce point ; rend son nom, ou rien si l'œuf n'en est pas un.
    pub fn hatch(&mut self, egg: &str, p: [f64; 3]) -> Option<&'static str> {
        let (_, name) = EGGS.iter().find(|e| e.0 == egg)?; let mob = &egg[4..]; let yaw = self.player.yaw + std::f64::consts::PI;
        if let Some(sp) = crate::hostile::species(mob) { self.horde.put(sp, p, yaw, false); return Some(name); }
        if mob == "deer" { self.fauna.put(p, yaw); return Some(name); }
        let k = kind_of(mob)?;
        let wet = crate::player::Voxels::get(&self.world, p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32).is_some_and(crate::blocks::is_water);
        match k { Kind::Fish | Kind::Reef | Kind::Dolphin | Kind::Shark | Kind::Whale if wet => self.wild.put_swim(k, p, yaw, 0, 0),
            Kind::Crow | Kind::Gull | Kind::Bat => self.wild.put(k, [p[0], p[1] + 2.0, p[2]], yaw, true), _ => self.wild.put(k, p, yaw, false) }
        Some(name)
    }
}
