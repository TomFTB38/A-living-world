//! Le combat au corps à corps : chaque coup a sa préparation, sa phase active (l'arme balaie un arc réel, et ce qu'elle
//! traverse est touché à ce moment-là, pas au clic), son prolongement et sa récupération. Les commandes sont mémorisées un
//! court instant (on peut enchaîner sans viser l'image exacte) ; la fin d'un coup s'annule en roulade ou en garde ; les
//! coups légers s'enchaînent en combo, et un coup lourd en fin de combo devient un coup de finition. Chaque famille d'armes
//! a son rythme, sa portée, son poids et ses gestes.
//!
//! Tout ce qui règle le combat est ici, dans les tables `FAMILLES` : durées, arcs, portées, dégâts, déséquilibre infligé,
//! recul, micro-arrêt, secousse. Le reste du jeu lit l'état (`Combat`) et les effets demandés (`Fx`).
//!
//! Le rendu et la caméra lisent `Combat` : la phase et son avancée (le bras suit le coup), la secousse, le champ de vision,
//! le temps ralenti ; les impacts arrivent comme événements (`Fx`).

/// Un coup. Les angles sont en degrés, autour de la direction visée : positif à droite. Les durées en secondes, pour une arme
/// de vitesse 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coup {
    pub nom: &'static str,
    /// préparation (l'arme recule : on voit venir le coup), phase active (l'arme balaie, elle touche), prolongement (le geste
    /// continue sur sa lancée), récupération (on se remet en garde)
    pub prep: f64, pub actif: f64, pub suite: f64, pub recup: f64,
    /// portée (blocs), début et fin de l'arc balayé ; un estoc (`estoc`) pique droit devant et s'allonge pendant sa phase active
    pub portee: f64, pub de: f64, pub a: f64, pub estoc: bool,
    /// de haut en bas (le marteau, la hache levée) : le geste du bras, et un choc au sol
    pub haut: bool,
    /// dégâts (multiplie ceux de l'arme), déséquilibre infligé, recul, cibles touchées au plus
    pub degats: f64, pub equilibre: f64, pub recul: f64, pub cibles: u8,
    /// micro-arrêt à l'impact (s), secousse de la caméra (0 à 1), endurance (multiplie le coût d'un coup)
    pub arret: f64, pub secousse: f64, pub endurance: f64,
    /// élan vers la cible pendant la préparation (blocs au plus) : on ne frappe pas l'air devant un ennemi à un pas
    pub elan: f64,
}
/// Une famille d'armes : ses coups légers enchaînés, son coup lourd (bouton tenu), son coup de finition (lourd en fin de
/// combo), sa vitesse.
#[derive(Clone, Copy, Debug)]
pub struct Famille { pub id: &'static str, pub vitesse: f64, pub legers: &'static [Coup], pub lourd: Coup, pub finition: Coup }

const fn c(nom: &'static str, t: [f64; 4], portee: f64, de: f64, a: f64, estoc: bool, haut: bool, degats: f64, equilibre: f64, recul: f64, cibles: u8, arret: f64, secousse: f64, endurance: f64, elan: f64) -> Coup {
    Coup { nom, prep: t[0], actif: t[1], suite: t[2], recup: t[3], portee, de, a, estoc, haut, degats, equilibre, recul, cibles, arret, secousse, endurance, elan }
}
/// Les familles. Une épée équilibrée et vive ; une hache lourde qui fend ; un marteau lent qui écrase et déséquilibre tout ;
/// une lance qui tient à distance et pique ; un couteau très vif, court ; une faucille qui fauche large ; la pioche qui
/// s'abat ; les poings.
pub const FAMILLES: &[Famille] = &[
    Famille { id: "epee", vitesse: 1.0,
        legers: &[c("taille de droite", [0.10, 0.10, 0.08, 0.17], 3.4, 60.0, -55.0, false, false, 1.0, 14.0, 3.2, 3, 0.045, 0.18, 1.0, 1.0),
                  c("revers", [0.09, 0.10, 0.08, 0.17], 3.4, -60.0, 55.0, false, false, 1.0, 14.0, 3.2, 3, 0.045, 0.18, 1.0, 1.0),
                  c("estoc", [0.11, 0.09, 0.07, 0.24], 3.9, 0.0, 0.0, true, false, 1.35, 22.0, 4.5, 1, 0.07, 0.25, 1.1, 1.3)],
        lourd: c("coup de taille appuyé", [0.14, 0.12, 0.10, 0.30], 3.6, 30.0, -30.0, false, true, 2.2, 40.0, 6.5, 2, 0.09, 0.45, 2.5, 1.2),
        finition: c("taille circulaire", [0.10, 0.22, 0.12, 0.34], 3.5, -170.0, 170.0, false, false, 1.9, 34.0, 6.0, 5, 0.08, 0.42, 2.5, 0.6) },
    Famille { id: "hache", vitesse: 0.85,
        legers: &[c("coup de hache", [0.15, 0.12, 0.10, 0.24], 3.4, 50.0, -40.0, false, false, 1.15, 22.0, 4.0, 2, 0.065, 0.28, 1.2, 0.9),
                  c("revers de hache", [0.14, 0.12, 0.10, 0.26], 3.4, -50.0, 40.0, false, false, 1.15, 22.0, 4.0, 2, 0.065, 0.28, 1.2, 0.9)],
        lourd: c("hache levée", [0.18, 0.12, 0.12, 0.34], 3.5, 18.0, -18.0, false, true, 2.4, 55.0, 7.0, 1, 0.11, 0.55, 2.5, 1.1),
        finition: c("fente en deux temps", [0.12, 0.18, 0.12, 0.36], 3.6, 60.0, -60.0, false, true, 2.3, 50.0, 7.0, 3, 0.11, 0.55, 2.5, 1.0) },
    Famille { id: "marteau", vitesse: 0.75,
        legers: &[c("coup de masse", [0.20, 0.12, 0.12, 0.30], 3.3, 20.0, -20.0, false, true, 1.3, 40.0, 5.0, 2, 0.09, 0.4, 1.4, 0.8),
                  c("balayage de masse", [0.18, 0.14, 0.12, 0.30], 3.3, -55.0, 55.0, false, false, 1.2, 35.0, 6.0, 3, 0.08, 0.35, 1.4, 0.8)],
        lourd: c("écrasement", [0.24, 0.12, 0.14, 0.40], 3.4, 15.0, -15.0, false, true, 2.6, 80.0, 8.0, 4, 0.13, 0.7, 2.6, 1.0),
        finition: c("onde de choc", [0.16, 0.12, 0.16, 0.42], 3.8, -180.0, 180.0, false, true, 2.2, 90.0, 9.0, 6, 0.13, 0.75, 2.6, 0.6) },
    Famille { id: "lance", vitesse: 1.0,
        legers: &[c("estoc de lance", [0.09, 0.10, 0.08, 0.16], 5.0, 0.0, 0.0, true, false, 1.0, 12.0, 4.0, 2, 0.045, 0.16, 1.0, 0.4),
                  c("second estoc", [0.08, 0.10, 0.08, 0.16], 5.0, 0.0, 0.0, true, false, 1.0, 12.0, 4.0, 2, 0.045, 0.16, 1.0, 0.4),
                  c("fauchage de hampe", [0.12, 0.14, 0.10, 0.24], 4.4, 70.0, -70.0, false, false, 1.1, 26.0, 6.5, 4, 0.06, 0.25, 1.2, 0.0)],
        lourd: c("estoc chargé", [0.12, 0.12, 0.10, 0.30], 5.6, 0.0, 0.0, true, false, 2.2, 38.0, 7.5, 3, 0.09, 0.45, 2.5, 1.8),
        finition: c("percée", [0.10, 0.14, 0.10, 0.34], 6.0, 0.0, 0.0, true, false, 2.4, 44.0, 8.0, 4, 0.1, 0.5, 2.5, 2.2) },
    Famille { id: "couteau", vitesse: 1.25,
        legers: &[c("entaille", [0.06, 0.07, 0.05, 0.12], 2.7, 35.0, -30.0, false, false, 1.0, 8.0, 2.0, 1, 0.03, 0.1, 0.8, 1.0),
                  c("contre-entaille", [0.06, 0.07, 0.05, 0.12], 2.7, -35.0, 30.0, false, false, 1.0, 8.0, 2.0, 1, 0.03, 0.1, 0.8, 1.0),
                  c("coup de pointe", [0.07, 0.07, 0.05, 0.18], 2.9, 0.0, 0.0, true, false, 1.3, 12.0, 2.5, 1, 0.05, 0.16, 0.9, 1.2)],
        lourd: c("plantée", [0.10, 0.08, 0.08, 0.26], 2.9, 0.0, 0.0, true, false, 2.5, 20.0, 3.0, 1, 0.08, 0.32, 2.0, 1.3),
        finition: c("rafale", [0.06, 0.16, 0.06, 0.28], 2.9, 40.0, -40.0, false, false, 2.2, 22.0, 3.0, 2, 0.07, 0.3, 2.0, 1.2) },
    Famille { id: "faucille", vitesse: 1.15,
        legers: &[c("fauche", [0.07, 0.10, 0.07, 0.14], 3.2, 70.0, -70.0, false, false, 1.0, 9.0, 2.6, 4, 0.035, 0.12, 0.9, 0.8),
                  c("contre-fauche", [0.07, 0.10, 0.07, 0.14], 3.2, -70.0, 70.0, false, false, 1.0, 9.0, 2.6, 4, 0.035, 0.12, 0.9, 0.8)],
        lourd: c("moisson", [0.12, 0.16, 0.10, 0.28], 3.3, -150.0, 150.0, false, false, 2.0, 22.0, 4.5, 6, 0.07, 0.35, 2.2, 0.6),
        finition: c("grande moisson", [0.10, 0.22, 0.10, 0.32], 3.4, -180.0, 180.0, false, false, 2.0, 26.0, 5.0, 6, 0.07, 0.38, 2.2, 0.6) },
    Famille { id: "pioche", vitesse: 0.85,
        legers: &[c("coup de pioche", [0.16, 0.11, 0.10, 0.26], 3.3, 15.0, -15.0, false, true, 1.1, 20.0, 3.5, 1, 0.065, 0.26, 1.2, 0.8),
                  c("revers de pioche", [0.15, 0.12, 0.10, 0.26], 3.3, -45.0, 35.0, false, false, 1.05, 18.0, 3.5, 2, 0.06, 0.24, 1.2, 0.8)],
        lourd: c("pioche abattue", [0.20, 0.12, 0.12, 0.36], 3.4, 12.0, -12.0, false, true, 2.3, 45.0, 6.0, 1, 0.11, 0.5, 2.5, 1.0),
        finition: c("pioche abattue", [0.16, 0.12, 0.12, 0.36], 3.4, 12.0, -12.0, false, true, 2.4, 50.0, 6.0, 1, 0.11, 0.5, 2.5, 1.0) },
    Famille { id: "mains", vitesse: 1.2,
        legers: &[c("direct", [0.06, 0.07, 0.05, 0.13], 2.5, 8.0, -8.0, false, false, 1.0, 6.0, 1.6, 1, 0.03, 0.08, 0.7, 0.8),
                  c("second direct", [0.06, 0.07, 0.05, 0.13], 2.5, -8.0, 8.0, false, false, 1.0, 6.0, 1.6, 1, 0.03, 0.08, 0.7, 0.8),
                  c("crochet", [0.09, 0.09, 0.07, 0.2], 2.5, 50.0, -30.0, false, false, 1.4, 14.0, 3.0, 1, 0.05, 0.16, 0.9, 1.0)],
        lourd: c("coup de poing appuyé", [0.12, 0.09, 0.08, 0.28], 2.6, 10.0, -10.0, false, false, 2.2, 24.0, 4.5, 1, 0.08, 0.3, 2.0, 1.2),
        finition: c("uppercut", [0.10, 0.09, 0.08, 0.30], 2.6, 0.0, 0.0, false, true, 2.4, 30.0, 5.0, 1, 0.09, 0.35, 2.0, 1.2) },
];
/// La famille d'un outil (par son genre dans les données) ; une pelle, une houe : comme la pioche.
pub fn famille(kind: &str) -> &'static Famille {
    let id = match kind { "epee" => "epee", "hache" => "hache", "marteau" | "masse" => "marteau", "lance" => "lance", "couteau" => "couteau", "faucille" => "faucille", "" => "mains", _ => "pioche" };
    FAMILLES.iter().find(|f| f.id == id).unwrap_or(&FAMILLES[0])
}

#[derive(Clone, Copy, Debug, PartialEq)] pub enum Phase { Repos, Prep, Charge, Actif, Suite, Recup }
/// Ce que le reste du jeu doit faire paraître : un impact (là où, d'où, sur quelle matière, avec quelle force), l'arme qui
/// fend l'air (sa traînée), un choc au sol, une esquive ou une parade parfaite, un coup de grâce.
#[derive(Clone, Debug, PartialEq)]
pub enum Fx { Impact { p: [f64; 3], dir: [f64; 3], matiere: &'static str, force: f64 }, Trainee { de: [f64; 3], a: [f64; 3], lourd: bool }, Choc { p: [f64; 3], force: f64 }, EsquiveParfaite, ParadeParfaite, Grace { p: [f64; 3] } }

/// L'état du combat du joueur.
#[derive(Clone, Debug)]
pub struct Combat {
    pub phase: Phase, pub t: f64, pub coup: Coup, pub fam: &'static str, pub vitesse: f64,
    /// rang dans le combo (0 : premier coup), coup lourd en cours, coup de finition
    pub rang: usize, pub lourd: bool, pub finition: bool,
    /// direction de l'attaque (cap, rad) : celle du regard, tournée vers l'ennemi le plus proche s'il est dans l'axe
    pub cap: f64, /** l'angle déjà balayé (deg) */ pub balaye: f64, /** combien de cibles déjà touchées par ce coup, et lesquelles (codes) */ pub touches: Vec<u64>,
    /// commande gardée en mémoire (coup léger demandé), depuis (s) ; roulade demandée pendant la phase active
    pub tampon: f64, pub roulade: f64, pub prec: bool,
    /// micro-arrêt restant, ralenti restant et sa vitesse, secousse (0 à 1), coup de champ de vision (0 à 1)
    pub arret: f64, pub ralenti: f64, pub lent: f64, pub trauma: f64, pub fov: f64,
    /// fenêtre de riposte (s) après une esquive ou une parade parfaite ; délai avant la prochaine esquive parfaite
    pub riposte: f64, pub esquive_cd: f64,
    /// combien de coups lancés (la phase active commencée) ; le coup en cours part épuisé (moitié moins fort)
    pub coups: u32, pub faible: bool,
    /// les créatures qui ne vous avaient pas repéré quand le geste a commencé (le coup en traître se juge à ce moment-là)
    pub surprise: Vec<(usize, bool)>,
    /// les éclairs d'un impact (position, couleur, secondes restantes) : une lumière brève là où le coup a porté
    pub eclairs: Vec<([f64; 3], [f32; 3], f64)>,
    /// la cible verrouillée (touche Tab) : son code (voir `Session::corps`)
    pub verrou: Option<u64>,
    /// effets demandés depuis la dernière lecture
    pub fx: Vec<Fx>,
    /// pour le débogage : le dernier arc balayé (de, à, portée) et les coups portés
    pub trace: Vec<String>,
}
impl Default for Combat { fn default() -> Self { Self::new() } }
pub const TAMPON: f64 = 0.3;
impl Combat {
    pub fn new() -> Self { Combat { phase: Phase::Repos, t: 0.0, coup: FAMILLES[0].legers[0], fam: "epee", vitesse: 1.0, rang: 0, lourd: false, finition: false, cap: 0.0, balaye: 0.0, touches: Vec::new(), tampon: -1.0, roulade: -1.0, prec: false, arret: 0.0, ralenti: 0.0, lent: 1.0, trauma: 0.0, fov: 0.0, riposte: 0.0, esquive_cd: 0.0, coups: 0, faible: false, surprise: Vec::new(), eclairs: Vec::new(), verrou: None, fx: Vec::new(), trace: Vec::new() } }
    /// Le temps de la phase en cours (à la vitesse de l'arme).
    pub fn duree(&self) -> f64 { let c = &self.coup; (match self.phase { Phase::Prep => c.prep, Phase::Actif => c.actif, Phase::Suite => c.suite, Phase::Recup => c.recup, _ => 0.0 }) / self.vitesse }
    /// L'avancée du geste de 0 à 1 sur tout le coup (pour l'animation) : préparation 0 → 0,25, phase active → 0,6,
    /// prolongement → 0,75, récupération → 1.
    pub fn geste(&self) -> f64 { let k = (self.t / self.duree().max(1e-6)).clamp(0.0, 1.0); match self.phase { Phase::Repos => 0.0, Phase::Charge => 0.25, Phase::Prep => 0.25 * k, Phase::Actif => 0.25 + 0.35 * k, Phase::Suite => 0.6 + 0.15 * k, Phase::Recup => 0.75 + 0.25 * k } }
    pub fn occupe(&self) -> bool { self.phase != Phase::Repos }
    /// Le coup engage le corps : pendant la phase active, ni roulade ni garde (elles attendent la fin du geste).
    pub fn engage(&self) -> bool { matches!(self.phase, Phase::Actif) }
    /// Le temps du monde pour cette image : figé un instant à l'impact, ralenti après une esquive parfaite ou un coup de grâce.
    /// Les minuteries du combat avancent, elles, en temps réel.
    pub fn temps(&mut self, dt: f64) -> f64 {
        self.trauma = (self.trauma - dt * 1.6).max(0.0); self.fov = (self.fov - dt * 3.0).max(0.0); self.riposte = (self.riposte - dt).max(0.0); self.esquive_cd = (self.esquive_cd - dt).max(0.0);
        for e in self.eclairs.iter_mut() { e.2 -= dt; } self.eclairs.retain(|e| e.2 > 0.0); if self.fx.len() > 24 { let n = self.fx.len() - 24; self.fx.drain(..n); }
        if self.arret > 0.0 { self.arret -= dt; return dt * 0.05; }
        if self.ralenti > 0.0 { self.ralenti -= dt; return dt * self.lent; }
        dt
    }
    pub fn secouer(&mut self, k: f64) { self.trauma = (self.trauma + k).min(1.0); }
    /// La secousse de la caméra (lacet, tangage en radians), à l'instant `t` : faible, brève, jamais au point de gêner la visée.
    pub fn secousse(&self, t: f64, reduit: bool) -> (f64, f64) { if reduit { return (0.0, 0.0); } let a = self.trauma * self.trauma * 0.03; (a * ((t * 47.0).sin() + 0.5 * (t * 83.0).sin()), a * ((t * 53.0 + 1.3).sin() + 0.5 * (t * 71.0).cos())) }
    /// Le champ de vision : il s'ouvre un peu sur un coup lourd, se resserre un peu au ralenti (les instants forts).
    pub fn champ(&self, reduit: bool) -> f64 { if reduit { return 1.0; } 1.0 + 0.045 * self.fov - if self.ralenti > 0.0 { 0.06 } else { 0.0 } }
    fn ralentir(&mut self, secs: f64, lent: f64) { self.ralenti = self.ralenti.max(secs); self.lent = lent; }
    /// Une esquive parfaite (la roulade a pris le coup de vitesse) : un ralenti, et la riposte est ouverte.
    pub fn esquive_parfaite(&mut self) -> bool { if self.esquive_cd > 0.0 { return false; } self.esquive_cd = 2.0; self.riposte = 1.4; self.ralentir(0.55, 0.35); self.fx.push(Fx::EsquiveParfaite); true }
    /// Le coup de grâce : un bref ralenti, une forte secousse.
    pub fn grace(&mut self, p: [f64; 3]) { self.ralentir(0.5, 0.3); self.secouer(0.6); self.arret = self.arret.max(0.12); self.fx.push(Fx::Grace { p }); }
    pub fn parade_parfaite(&mut self) { self.riposte = 1.2; self.ralentir(0.35, 0.4); self.secouer(0.25); self.fx.push(Fx::ParadeParfaite); }
    /// Un coup encaissé : une préparation ou une charge s'interrompt (pas un coup déjà lancé, ni une finition).
    pub fn interrompre(&mut self) -> bool { if matches!(self.phase, Phase::Prep | Phase::Charge) && !self.finition { self.phase = Phase::Repos; self.t = 0.0; self.rang = 0; self.tampon = -1.0; return true; } false }
    /// Fin du geste (annulé en roulade ou en garde pendant la préparation, le prolongement ou la récupération).
    pub fn annuler(&mut self) -> bool { if matches!(self.phase, Phase::Prep | Phase::Charge | Phase::Suite | Phase::Recup) { self.phase = Phase::Repos; self.t = 0.0; self.rang = 0; self.tampon = -1.0; return true; } false }
    /// Lance un coup : léger (rang suivant du combo), lourd (ou de finition après au moins un coup léger).
    pub fn lancer(&mut self, f: &'static Famille, lourd: bool, cap: f64) {
        let suite = matches!(self.phase, Phase::Actif | Phase::Suite | Phase::Recup);
        let rang = if suite { self.rang + 1 } else { 0 };
        self.finition = lourd && rang >= 1; self.lourd = lourd;
        self.coup = if self.finition { f.finition } else if lourd { f.lourd } else { f.legers[rang % f.legers.len()] };
        self.rang = if lourd { 0 } else { rang % f.legers.len() }; self.fam = f.id; self.vitesse = f.vitesse;
        self.phase = if lourd { Phase::Actif } else { Phase::Prep }; if lourd { self.coups += 1; } self.t = 0.0; self.cap = cap; self.balaye = self.coup.de; self.touches.clear(); self.tampon = -1.0;
        if lourd { self.fov = 1.0; }
    }
    /// L'angle de l'arc atteint à l'instant (deg) ; un estoc pique droit.
    pub fn angle(&self) -> f64 { if self.phase != Phase::Actif { return self.coup.de; } let k = (self.t / self.duree().max(1e-6)).clamp(0.0, 1.0); let e = k * k * (3.0 - 2.0 * k); self.coup.de + (self.coup.a - self.coup.de) * e }
    /// La portée à l'instant : l'estoc s'allonge pendant sa phase active.
    pub fn portee(&self) -> f64 { if !self.coup.estoc || self.phase != Phase::Actif { return self.coup.portee; } let k = (self.t / self.duree().max(1e-6)).clamp(0.0, 1.0); self.coup.portee * (0.45 + 0.55 * k) }
    /// Avance d'une image : renvoie l'arc balayé pendant celle-ci (de, à, en degrés) si la phase est active.
    /// `tenu` : le bouton est-il tenu ; `presse` : vient-il d'être pressé ; `charge` : temps d'un coup lourd ;
    /// `cible` : peut-on attaquer (il y a quelqu'un devant) ; `cap` : direction d'attaque proposée.
    pub fn avancer(&mut self, dt: f64, tenu: bool, presse: bool, charge: f64, cible: bool, f: &'static Famille, cap: f64) -> Option<(f64, f64)> {
        if presse { self.tampon = 0.0; } else if self.tampon >= 0.0 { self.tampon += dt; if self.tampon > TAMPON { self.tampon = -1.0; } }
        if self.roulade >= 0.0 { self.roulade += dt; if self.roulade > TAMPON { self.roulade = -1.0; } }
        let mut arc = None;
        match self.phase {
            Phase::Repos => { if self.tampon >= 0.0 && cible { self.lancer(f, false, cap); } }
            // la préparation finie : bouton tenu, le premier coup devient une charge (coup lourd) ; en plein combo, la finition part
            Phase::Prep => { self.t += dt; if self.t >= self.duree() { if tenu && self.rang == 0 { self.phase = Phase::Charge; self.t = 0.0; }
                else if tenu { self.coup = f.finition; self.finition = true; self.lourd = true; self.phase = Phase::Actif; self.coups += 1; self.t = 0.0; self.balaye = self.coup.de; self.touches.clear(); self.fov = 1.0; }
                else { self.phase = Phase::Actif; self.coups += 1; self.t = 0.0; } } }
            Phase::Charge => { self.t += dt; if self.t >= charge { let r = self.rang; self.lancer(f, true, cap); self.rang = r; }
                else if !tenu { self.phase = Phase::Actif; self.coups += 1; self.t = 0.0; } } // relâché tôt : le coup léger part quand même
            Phase::Actif => { let a0 = self.angle(); self.t += dt; let a1 = self.angle(); arc = Some((a0, a1)); if self.t >= self.duree() { arc = Some((a0, self.coup.a)); self.phase = Phase::Suite; self.t = 0.0; } }
            Phase::Suite | Phase::Recup => { self.t += dt;
                // le combo : la commande gardée en mémoire lance le coup suivant dès la fin du prolongement ; tenue, c'est la finition
                if self.tampon >= 0.0 && (self.phase == Phase::Recup || self.t >= self.duree() * 0.6) && !self.lourd { self.lancer(f, false, cap); self.prec = tenu; return None; }
                if self.t >= self.duree() { if self.phase == Phase::Suite { self.phase = Phase::Recup; self.t = 0.0; } else { self.phase = Phase::Repos; self.t = 0.0; self.rang = 0; } } }
        }
        self.prec = tenu; arc
    }
}
/// Une cible est-elle dans l'arc balayé cette image ? `rel` : son angle par rapport au cap (deg, positif à droite),
/// `dist` : sa distance, `rayon` : sa demi-largeur. Un estoc touche ce qui est droit devant, dans sa portée du moment.
pub fn dans_arc(coup: &Coup, de: f64, a: f64, portee: f64, rel: f64, dist: f64, rayon: f64) -> bool {
    if dist > portee + rayon { return false; }
    let large = (rayon / dist.max(0.3)).atan().to_degrees() + 6.0; // la cible a une largeur ; un peu de marge pour l'image
    if coup.estoc { return rel.abs() <= large + 8.0; }
    if dist < 0.9 { return rel.abs() < 100.0; } // collée à soi : touchée si elle est devant
    let (lo, hi) = if de <= a { (de, a) } else { (a, de) };
    rel >= lo - large && rel <= hi + large
}
/// Écart d'angle signé (deg), ramené entre −180 et 180.
pub fn ecart(a: f64, b: f64) -> f64 { let d = (a - b).to_degrees(); (d + 180.0).rem_euclid(360.0) - 180.0 }

// ------------------------------------------------------------------------------------------------------------ dans la session
use crate::session::{Prey, Session};
use crate::player::{Input, Voxels};
use crate::blocks::is_solid;
/// Ce qu'une cible offre au balayage : où elle est (pieds), sa demi-largeur, sa hauteur.
struct Corps { prey: Prey, code: u64, p: [f64; 3], rayon: f64, h: f64 }
impl Session {
    /// Les corps qu'une arme peut toucher : créatures hostiles, bêtes, cerfs.
    fn corps(&self) -> Vec<Corps> {
        let mut o = Vec::new();
        for (k, f) in self.horde.foes.iter().enumerate() { if f.dead > 0.0 { continue; } let s = &crate::hostile::bestiary().species[f.sp]; let (hw, h) = crate::hostile::foe_box(s.body, s.size); o.push(Corps { prey: Prey::Foe(k), code: (1 << 32) | k as u64, p: f.p, rayon: hw, h }); }
        for (k, c) in self.wild.all.iter().enumerate() { let Some((hw, h)) = crate::outdoors::wild_box(c.kind) else { continue }; if c.hp <= 0.0 { continue; } o.push(Corps { prey: Prey::Wild(k), code: (2 << 32) | k as u64, p: c.p, rayon: hw, h }); }
        for (k, d) in self.fauna.deer.iter().enumerate() { o.push(Corps { prey: Prey::Deer(k), code: (3 << 32) | k as u64, p: d.p, rayon: 0.55, h: 1.6 }); }
        o
    }
    /// Rien de solide entre l'œil et ce point ?
    fn a_vue(&self, de: [f64; 3], a: [f64; 3]) -> bool {
        let d = [a[0] - de[0], a[1] - de[1], a[2] - de[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); if l < 0.5 { return true; }
        let u = [d[0] / l, d[1] / l, d[2] / l]; crate::session::raycast(&self.world, de, u, l, &|_, _, _, b| !is_solid(b)).is_none_or(|t| t.1 > l - 0.45)
    }
    /// La cible du verrouillage doux : la créature hostile (ou bête qui attaque) la plus proche dans l'axe du regard, à
    /// portée de l'arme et un peu au-delà : le coup se tourne vers elle (le regard, lui, ne bouge pas). Rend sa position et
    /// son cap.
    pub fn cible_douce(&self) -> Option<([f64; 3], f64)> {
        if let Some((p, _)) = self.combat.verrou.and_then(|c| self.corps_de(c)) { let me = self.player.p; let (dx, dz) = (p[0] - me[0], p[2] - me[2]); if dx.hypot(dz) < famille(self.tool().map_or("", |t| t.kind)).legers[0].portee + 1.8 { return Some((p, dx.atan2(dz))); } }
        let me = self.player.p; let yaw = self.player.yaw; let portee = famille(self.tool().map_or("", |t| t.kind)).legers[0].portee + 1.8; let eye = self.player.eye();
        let mut best: Option<(f64, [f64; 3], f64)> = None;
        let mut voir = |p: [f64; 3], h: f64| { let (dx, dz) = (p[0] - me[0], p[2] - me[2]); let d = dx.hypot(dz); if d > portee || (p[1] - me[1]).abs() > 2.5 { return; }
            let cap = dx.atan2(dz); let e = ecart(cap, yaw).abs(); if e > 45.0 { return; } let score = d + e * 0.05;
            if best.is_none_or(|b| score < b.0) && self.a_vue(eye, [p[0], p[1] + h * 0.6, p[2]]) { best = Some((score, p, cap)); } };
        for f in self.horde.foes.iter().filter(|f| f.dead == 0.0) { let s = &crate::hostile::bestiary().species[f.sp]; voir(f.p, crate::hostile::foe_box(s.body, s.size).1); }
        for c in self.wild.all.iter().filter(|c| c.hp > 0.0 && matches!(c.kind, crate::wild::Kind::Wolf | crate::wild::Kind::Bear) ) { voir(c.p, 1.0); }
        best.map(|b| (b.1, b.2))
    }
    /// La roulade demandée pendant la phase active attend la fin du geste (gardée en mémoire), puis part.
    pub(crate) fn combat_gate(&mut self, mut i: Input) -> Input {
        if i.roll && self.combat.engage() { self.combat.roulade = 0.0; i.roll = false; }
        else if self.combat.roulade >= 0.0 && !self.combat.engage() { i.roll = true; self.combat.roulade = -1.0; }
        i
    }
    /// Une image de combat : le bouton gauche `tenu` (rien d'ouvert), la cible de l'arme. Rend vrai si le combat occupe
    /// le bouton (on ne creuse pas).
    pub(crate) fn combat_tick(&mut self, dt: f64, tenu: bool) -> bool {
        self.verrou_tick(dt); let kind = self.tool().map_or("", |t| t.kind); let fam = famille(kind); let douce = self.cible_douce();
        let presse = tenu && !self.combat.prec; let cible = self.prey.is_some() || douce.is_some();
        let cap = douce.map_or(self.player.yaw, |d| d.1); let avant = self.combat.coups; let repos = self.combat.phase == Phase::Repos;
        let arc = self.combat.avancer(dt, tenu, presse, self.heavy_t(), cible, fam, cap);
        if repos && self.combat.occupe() { self.combat.surprise = (0..self.horde.foes.len()).filter_map(|k| self.horde.unaware(k).map(|b| (k, b))).collect(); }
        if self.combat.coups != avant { // l'arme part : l'endurance, le souffle de l'arme (au moment où elle fend l'air), sa traînée
            let c = self.combat.coup; let cost = crate::survival::STAMINA_HIT * c.endurance; self.combat.faible = !self.creative && self.stamina < cost; if !self.creative { self.spend(cost); }
            let ether = self.tool().is_some_and(|t| t.mat.name == "ether"); self.sound.souffle_arme(kind, self.combat.lourd, ether); self.anim.trigger();
            self.combat.trace.push(format!("{} ({}) : arc {:.0}° → {:.0}°, portée {:.1}", c.nom, fam.id, c.de, c.a, c.portee)); if self.combat.trace.len() > 8 { self.combat.trace.remove(0); }
        }
        // l'élan : pendant la préparation et le début du coup, on gagne un peu de terrain vers l'ennemi visé (jamais plus que
        // l'élan du coup), pour ne pas frapper l'air à un pas de lui
        if matches!(self.combat.phase, Phase::Prep | Phase::Actif) && self.player.ground { if let Some((p, _)) = douce { let me = self.player.p; let (dx, dz) = (p[0] - me[0], p[2] - me[2]); let d = dx.hypot(dz);
            let c = self.combat.coup; let tot = (c.prep + c.actif) / self.combat.vitesse; if d > 1.6 && d < c.portee + c.elan { let v = (c.elan / tot.max(0.05)).min(6.0); self.player.v[0] += (dx / d * v - self.player.v[0]) * (dt * 12.0).min(1.0); self.player.v[2] += (dz / d * v - self.player.v[2]) * (dt * 12.0).min(1.0); } } }
        if let Some((a0, a1)) = arc { self.trainee(a0, a1); self.balayer(a0, a1); }
        // le bras suit le geste (vue subjective et troisième personne)
        self.anim.coup = if self.combat.occupe() { let c = self.combat.coup; Some([self.combat.geste(), c.de, c.a, if c.haut { 1.0 } else { 0.0 }, if c.estoc { 1.0 } else { 0.0 }, if self.combat.phase == Phase::Charge { (self.combat.t / self.heavy_t().max(0.1)).min(1.0) } else { 0.0 }, if self.combat.lourd { 1.0 } else { 0.0 }]) } else { None };
        self.charge = if self.combat.phase == Phase::Charge { self.combat.t + self.combat.coup.prep } else if tenu { 0.0 } else { -1.0 };
        self.combat.occupe() || (tenu && cible)
    }
    /// Où passe la lame à l'angle `ang` (deg autour du cap) et à l'avancée `k` du coup : un arc devant soi, un peu sous les
    /// yeux et en biais pour une taille ; de haut en bas pour un coup abattu ; droit devant pour un estoc.
    pub fn point_lame(&self, ang: f64, k: f64) -> [f64; 3] {
        let c = self.combat.coup; let e = self.player.eye(); let r = (c.portee * 0.5).clamp(1.0, 1.9); let cap = self.combat.cap + ang.to_radians();
        if c.estoc { let d = 0.7 + (c.portee * 0.8 - 0.7) * k; let a = self.combat.cap; return [e[0] + a.sin() * d, e[1] - 0.28, e[2] + a.cos() * d]; }
        if c.haut && (c.de - c.a).abs() < 70.0 { let el = (55.0 - 95.0 * k).to_radians(); return [e[0] + cap.sin() * r * el.cos(), e[1] - 0.25 + r * el.sin(), e[2] + cap.cos() * r * el.cos()]; }
        let pente = if c.de > c.a { 1.0 } else { -1.0 } * 0.0035; let h = e[1] - 0.32 + ang * pente; [e[0] + cap.sin() * r, h, e[2] + cap.cos() * r]
    }
    /// La traînée de l'arme pendant la phase active : une suite de points lumineux le long de l'arc balayé cette image.
    fn trainee(&mut self, a0: f64, a1: f64) {
        let c = self.combat.coup; let ether = self.tool().is_some_and(|t| t.mat.name == "ether"); let lourd = self.combat.lourd;
        let col = if ether { [0.45, 0.9, 1.0] } else if lourd { [1.0, 0.86, 0.62] } else { [0.88, 0.92, 1.0] };
        let d = self.combat.duree().max(1e-6); let k1 = (self.combat.t / d).clamp(0.0, 1.0); let k0 = (k1 - 1.0 / 60.0 / d).max(0.0);
        // une bande, pas un chapelet : des points serrés, sur la longueur de la lame (trois rayons)
        let n = if c.estoc || c.haut { 6 } else { (((a1 - a0).abs() / 1.4).ceil() as usize).clamp(2, 40) }; let e = self.player.eye();
        for j in 0..=n { let f = j as f64 / n as f64; let p = self.point_lame(a0 + (a1 - a0) * f, k0 + (k1 - k0) * f);
            for (r, t) in [(1.0, 1.0), (0.85, 0.8), (0.7, 0.6)] { let q = [e[0] + (p[0] - e[0]) * r, p[1] + (1.0 - r) * 0.05, e[2] + (p[2] - e[2]) * r]; self.particules.trainee(q, [col[0] * t, col[1] * t, col[2] * t], lourd); } }
    }
    /// L'arc balayé pendant cette image (de `a0` à `a1`, degrés autour du cap du coup) : ce qu'il traverse est touché, une fois
    /// par coup, jusqu'au nombre de cibles du coup ; un mur entre l'arme et la cible l'arrête.
    fn balayer(&mut self, a0: f64, a1: f64) {
        let c = self.combat.coup; let me = self.player.p; let eye = self.player.eye(); let portee = self.combat.portee(); let cap = self.combat.cap;
        let mut cibles: Vec<(f64, Corps)> = Vec::new();
        for b in self.corps() {
            if self.combat.touches.contains(&b.code) { continue; }
            if b.p[1] + b.h < me[1] - 0.4 || b.p[1] > eye[1] + 0.7 { continue; } // trop bas, trop haut
            let (dx, dz) = (b.p[0] - me[0], b.p[2] - me[2]); let d = dx.hypot(dz); let rel = ecart(dx.atan2(dz), cap);
            if !dans_arc(&c, a0, a1, portee, rel, d, b.rayon) { continue; }
            let centre = [b.p[0], b.p[1] + b.h * 0.55, b.p[2]]; if !self.a_vue(eye, centre) { continue; }
            cibles.push((d, b));
        }
        cibles.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, b) in cibles { if self.combat.touches.len() >= c.cibles as usize { break; } self.combat.touches.push(b.code);
            let centre = [b.p[0], b.p[1] + b.h * 0.55, b.p[2]]; let (dx, dz) = (b.p[0] - me[0], b.p[2] - me[2]); let d = dx.hypot(dz).max(0.1);
            let matiere = match b.prey { Prey::Foe(k) => crate::hostile::cible_sonore(&crate::hostile::bestiary().species[self.horde.foes[k].sp]), _ => "chair" };
            self.attack_on(b.prey, &c);
            // le poids du coup : un micro-arrêt (plus long sur un coup lourd et sur ce qui résiste), une secousse, l'impact
            let dur = matches!(matiere, "metal" | "pierre" | "armure" | "os"); self.combat.arret = self.combat.arret.max(c.arret * if dur { 1.3 } else { 1.0 }); self.combat.secouer(c.secousse);
            self.combat.fx.push(Fx::Impact { p: centre, dir: [dx / d, 0.0, dz / d], matiere, force: c.degats });
            // ce que le coup fait voir : des étincelles sur ce qui est dur (dans le sens du coup), une bouffée sur le reste ; un
            // éclair bref, plus vif sur le métal et pour un coup lourd
            let dir = [dx / d, 0.0, dz / d]; let p = [centre[0] - dir[0] * b.rayon, centre[1], centre[2] - dir[2] * b.rayon];
            if dur { self.particules.etincelles(p, dir, (6.0 + 5.0 * c.degats) as usize); self.combat.eclairs.push((p, [1.0, 0.75, 0.4], 0.09 + 0.04 * c.degats)); }
            else { self.particules.bouffee(p, dir, [0.55, 0.5, 0.45], (3.0 + 2.0 * c.degats) as usize); if self.combat.lourd { self.combat.eclairs.push((p, [0.9, 0.85, 0.8], 0.07)); } }
            self.combat.trace.push(format!("  touché à {:.1} m ({matiere})", d));
        }
        if c.haut && self.combat.phase == Phase::Suite && (c.equilibre >= 40.0) { let a = self.combat.cap; let p = [me[0] + a.sin() * 1.6, me[1], me[2] + a.cos() * 1.6];
            let sol = self.world.get(p[0].floor() as i32, p[1].floor() as i32 - 1, p[2].floor() as i32).unwrap_or(0); if sol != 0 && is_solid(sol) { self.particules.onde(p, sol, c.degats); self.combat.secouer(0.25); self.combat.fx.push(Fx::Choc { p, force: c.degats }); } }
    }
}

impl Session {
    /// Le corps d'un code de cible (position des pieds, hauteur), s'il vit encore.
    fn corps_de(&self, code: u64) -> Option<([f64; 3], f64)> {
        let k = (code & 0xffff_ffff) as usize; match code >> 32 {
            1 => self.horde.foes.get(k).filter(|f| f.dead == 0.0).map(|f| { let s = &crate::hostile::bestiary().species[f.sp]; (f.p, crate::hostile::foe_box(s.body, s.size).1) }),
            2 => self.wild.all.get(k).filter(|c| c.hp > 0.0).map(|c| (c.p, crate::outdoors::wild_box(c.kind).map_or(1.0, |b| b.1))),
            _ => None }
    }
    /// La meilleure cible à verrouiller : créature hostile ou bête qui attaque, dans un large cône devant soi, à vue.
    fn cible_a_verrouiller(&self, sauf: Option<u64>, portee: f64) -> Option<u64> {
        let me = self.player.p; let yaw = self.player.yaw; let eye = self.player.eye(); let mut best: Option<(f64, u64)> = None;
        for b in self.corps() { if Some(b.code) == sauf || b.code >> 32 == 3 { continue; } if b.code >> 32 == 2 { let k = (b.code & 0xffff_ffff) as usize; if !matches!(self.wild.all[k].kind, crate::wild::Kind::Wolf | crate::wild::Kind::Bear | crate::wild::Kind::Boar) { continue; } }
            let (dx, dz) = (b.p[0] - me[0], b.p[2] - me[2]); let d = dx.hypot(dz); if d > portee { continue; } let e = ecart(dx.atan2(dz), yaw).abs(); if e > 70.0 { continue; }
            let score = d + e * 0.08; if best.is_none_or(|x| score < x.0) && self.a_vue(eye, [b.p[0], b.p[1] + b.h * 0.6, b.p[2]]) { best = Some((score, b.code)); } }
        best.map(|b| b.1)
    }
    /// Touche Tab : verrouille la cible devant soi (la vue la suit, les coups se tournent vers elle), ou libère.
    pub fn verrouiller(&mut self) -> &'static str {
        if self.combat.verrou.take().is_some() { return "Cible libérée"; }
        match self.cible_a_verrouiller(None, 22.0) { Some(c) => { self.combat.verrou = Some(c); "Cible verrouillée" } None => "Aucune cible" }
    }
    /// Où dessiner le repère de la cible verrouillée (au niveau de sa poitrine).
    pub fn verrou_pos(&self) -> Option<[f64; 3]> { let (p, h) = self.corps_de(self.combat.verrou?)?; Some([p[0], p[1] + h * 0.65, p[2]]) }
    /// Une image de verrouillage : la vue suit la cible en douceur (sans à-coup, et sans jamais bloquer la souris longtemps) ;
    /// la cible tombe : on passe à la suivante toute proche, sinon on libère ; trop loin ou hors de vue, on libère.
    pub(crate) fn verrou_tick(&mut self, dt: f64) {
        let Some(code) = self.combat.verrou else { return };
        let me = self.player.p; let ok = self.corps_de(code).filter(|(p, h)| (p[0] - me[0]).hypot(p[2] - me[2]) < 26.0 && self.a_vue(self.player.eye(), [p[0], p[1] + h * 0.6, p[2]]));
        let Some((p, h)) = ok else { self.combat.verrou = self.cible_a_verrouiller(Some(code), 10.0); return };
        let e = self.player.eye(); let (dx, dy, dz) = (p[0] - e[0], p[1] + h * 0.55 - e[1], p[2] - e[2]); let cap = dx.atan2(dz); let tang = (dy / dx.hypot(dz).max(0.5)).atan().clamp(-0.9, 0.6);
        let k = (dt * 7.0).min(1.0); let d = ecart(cap, self.player.yaw).to_radians(); self.player.yaw += d * k; self.player.pitch += (tang - self.player.pitch) * k * 0.6;
    }
}
