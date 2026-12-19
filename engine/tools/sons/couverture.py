import json, collections
R=json.load(open('/tmp/sons/registre.json')); H=R[0]; R=R[1:]; T=json.load(open('/tmp/sons/tables.json')); d=json.load(open('/tmp/sons/blocs.json'))
byref=collections.defaultdict(list)
for r in R: byref[(r[1].split(' (')[0],r[2])].append(r)
C=[['Onglet','Lignes','Associées à une banque','Non applicables','Bloquées (justifiées)','Oubliées','Événements audio au registre','Dont prototype phase 1','Remarque']]
def line(tab,n,assoc,na,bl,ev,proto,rem): C.append([tab,n,assoc,na,bl,n-assoc-na-bl,ev,proto,rem])
mat=[r for r in R if r[1]=='Matières sonores']
line('Matières sonores',83,len({r[2] for r in mat if r[2] in d['M']}),0,0,len(mat),sum('Prototype' in r[23] for r in mat),'83 banques ; couches d\'outils mutualisées (33) en plus.')
line('Blocs',496,sum(1 for b in d['bases'] if b['code'] in d['M']),0,0,0,0,'Chaque bloc de base pointe vers la banque de sa matière.')
line('Tous les blocs',3849,sum(1 for x in d['tous'] if x['proposee'] in d['M']),0,0,0,0,'Formes et essences : variation par paramètres (dalle, colonne, escalier, poutre…).')
cr=[r for r in R if r[1]=='Créatures']; refs=collections.defaultdict(set)
for r in cr: refs[r[2]].add(r[20])
na=sum(1 for k,v in refs.items() if v=={'Non applicable'}); line('Créatures',101,len(refs)-na,na,0,len([r for r in cr if r[20]!='Non applicable']),sum('Prototype' in r[23] for r in cr),'Les colonnes « — » sont marquées non applicables, pas créées. + 6 créatures légendaires bloquées (absentes du jeu).')
ac=[r for r in R if r[1]=='Actions']; line('Actions',89,89,0,0,len(ac),sum('Prototype' in r[23] for r in ac),'Les 8 pouvoirs ont leurs phases (activation, charge, maintien, libération, impact, fin, échec).')
am=[r for r in R if r[1]=='Ambiances']; bl=sum(1 for r in am if r[20]=='Bloqué'); line('Ambiances',86,85,0,1,len(am),sum('Prototype' in r[23] for r in am),'« Donjons » et « quartiers » détaillés (12 + 12). « Au-delà » bloqué : direction non validée.')
ev=[r for r in R if r[1]=='Événements']; line('Événements',38,37,1,0,len(ev),0,'Dirigeables et gondoles : absents du jeu.')
ob=[r for r in R if r[1]=='Objets']; line('Objets',114,len({r[2] for r in ob if r[2] in {x[2] for x in T['Objets'][1:]}}),0,0,len(ob),0,'')
A=[['Domaine','Constat (code du jeu)','Conséquence','Décision']]+[
['Moteur','Rust, moteur maison (wgpu pour l\'image, cpal pour le son) ; mixeur logiciel dans engine/core/src/audio.rs','Pas de moteur audio tiers : tout ce qui est décrit doit être codé','On étend le mixeur existant'],
['Fichiers','26 jeux de sons, 71 fichiers + 4 boucles (vent, pluie, ruisseau, cascade) dans bank.bin (5,7 Mo, PCM 16 bits 32 kHz, mono) ; sources : Kenney CC0, freesound CC0 / CC BY 3.0, sons synthétisés','Très peu de matière : 37 « matières » jouées avec ces 26 jeux','Conserver tout (rien supprimé) ; les nouveaux sons s\'ajoutent à la banque'],
['Blocs','sounds_data.rs : 37 matières à 4 couches (pas, coup, casse, pose) ; repli par famille de nom','1 280 blocs de bois partagent un seul son','Passer aux 83 matières du registre'],
['Créatures','Voix réelles : cerf, oiseaux, mouette, baleine, corbeau, renard ; tous les monstres : choc sourd générique, colère = cri de renard','Les loups, ours, sangliers « aboient » comme le renard','À remplacer espèce par espèce (phase 4)'],
['Interface','Ramasser = bip synthétique (820→1240 Hz)','Contraire à la direction artistique (pas de bip)','À remplacer (phase 3)'],
['Spatialisation','Panoramique gauche/droite + atténuation quadratique jusqu\'à un rayon par son ; pas de hauteur, pas d\'occlusion','Une forge derrière un mur s\'entend comme en face','Occlusion à ajouter (phase 8)'],
['Réverbération','Deux réverbérations fixes (musique, bruitages) ; filtre passe-bas sous l\'eau','Pas de profils grotte / salle / temple','10 profils prévus au registre (phase 8)'],
['Bus et volumes','3 réglages : général, bruitages, musique','Pas de bus ambiances / voix / interface séparés','Ajouter les bus du cahier (phase 8)'],
['Voix simultanées','Plafond 96 voix ; pas de priorité (au-delà, le son est perdu)','Un son important peut sauter en foule','Priorités du registre (phase 8)'],
['Variations','Hauteur ±4 %, volume −10 %, pas deux fois le même fichier de suite','Déjà conforme au cahier','Gardé'],
['Pas','Déclenchés par un minuteur selon la vitesse, seulement au sol ; matière du bloc sous les pieds (neige prioritaire)','Pas de différence marche / course / accroupi','Événements séparés au registre'],
['Infiltration','Les ennemis entendent selon « ouïe » × bruit du joueur (hostile.rs), indépendant du volume réglé','Déjà séparé du volume joueur, comme demandé','Gardé ; brancher les nouveaux événements sur ce bruit'],
['Chargement','Toute la banque est chargée au lancement (5,7 Mo)','Acceptable aujourd\'hui ; à surveiller quand la banque grossira','Chargement par zone si la banque dépasse ~60 Mo'],
['Musique','musique.rs (refaite en décembre) : à auditer, pas à remplacer','—','Inchangée'],
['Absents du jeu','Dirigeables, gondoles, arbalètes, lame rétractable, bracelet à halo, créatures et îles légendaires (seuls des noms de portails), ascenseur (c\'est un bâtiment)','Pas de son à créer pour ces lignes','Marqués Non applicable ou Bloqué'],
['Outils disponibles','Aucun générateur audio IA ; pas d\'accès internet pour des banques de sons ; synthèse et remix des enregistrements existants possibles','Les sons définitifs « réalistes » ne peuvent pas être générés ici','Prompts EN fournis pour un outil externe ; prototypes synthétisés marqués comme tels'],
['Restauration','Branche restauration-avant-sons (commit 11bbbfe) poussée sur GitHub','Retour possible à tout moment','—'],
]
json.dump({'Couverture':C,'Audit audio':A},open('/tmp/sons/couv.json','w'),ensure_ascii=False)
for c in C: print(c[:8])
