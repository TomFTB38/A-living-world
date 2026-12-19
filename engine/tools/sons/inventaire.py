import json
d=json.load(open('/tmp/sons/blocs.json')); M=d['M']
T={}
# ——— Matières
import collections
nb_b=collections.Counter(l['code'] for l in d['bases']); nb_v=collections.Counter(x['proposee'] for x in d['tous'])
act=collections.defaultdict(collections.Counter)
for x in d['tous']: act[x['proposee']][x['son_actuel']]+=1
T['Matières sonores']=[['Famille','Matière sonore','Code','Ce qui la définit (dureté, résonance, usage)','Sons à créer','Blocs (bases)','Blocs (avec variantes)','Son utilisé aujourd\'hui','Statut']]+\
  [[v[0],v[1],k,v[2],v[3],nb_b[k],nb_v[k],', '.join(f"{a} ({n})" for a,n in act[k].most_common(3)),'À faire'] for k,v in sorted(M.items(), key=lambda kv:(kv[1][0],kv[1][1]))]
T['Blocs']=[['Bloc (nom en jeu)','Identifiant','Variantes','Formes','Essences','Catégorie','Dureté','Texture / modèle','Son aujourd\'hui','Matière sonore proposée','Sons à créer','Statut']]+\
  [[l['libelle'] or '—', l['base'], l['variantes'], l['formes'], l['essences'], l['cat'], float(l['durete']), l['texture'], l['actuel'], l['matiere'], l['sons'], 'À faire'] for l in sorted(d['bases'], key=lambda l:(M[l['code']][0], l['matiere'], l['base']))]
T['Tous les blocs']=[['N°','Nom technique','Bloc de base','Forme','Essence','Dureté','Son aujourd\'hui','Matière sonore proposée']]+\
  [[int(x['id']), x['nom'], x['base'], x['forme'], x['essence'], float(x['durete']), x['son_actuel'], M[x['proposee']][1]] for x in d['tous']]
# ——— Créatures
H=['Créature','Identifiant','Type','Niveau','Sons aujourd\'hui','Voix / cri au repos','Alerte / colère','Attaque','Douleur','Mort','Pas / déplacement','Spécial','Statut']
rows=[]
def c(nom, ident, typ, niv, auj, voix, alerte, att, doul, mort, pas, spe=''): rows.append([nom, ident, typ, niv, auj, voix, alerte, att, doul, mort, pas, spe, 'À faire'])
W=[('Renard','fox','sauvage','aboiement, cri (fait)','glapissement court','cri perçant','morsure','jappement','gémissement','pattes légères','fuite dans les fourrés'),
('Lièvre','hare','sauvage','aucun','—','tambourinement de pattes','—','couinement','couinement','bonds légers','fuite'),
('Corbeau','crow','oiseau','croassement (fait)','croassement','croassement double','—','—','—','battements d\'ailes',''),
('Virevoltant','tumble','objet','aucun','—','—','—','—','—','roule, branches sèches qui crissent','au vent'),
('Loup','wolf','sauvage','aboiement de renard','hurlement (la nuit)','grognement','morsure, claquement de mâchoire','glapissement','râle','pattes, souffle','hurlement de meute au loin'),
('Sanglier','boar','sauvage','aboiement de renard','grognements, fouissage','grognement grave','charge, coup de boutoir','couinement aigu','couinement','sabots lourds','fouille le sol'),
('Ours','bear','sauvage','aboiement de renard','souffle, grognement sourd','rugissement','coup de patte, morsure','rugissement de douleur','râle grave','pas lourds, souffle',''),
('Bouquetin','ibex','sauvage','aucun','bêlement rauque','sifflement d\'alarme','coup de cornes','bêlement','bêlement','sabots sur la roche, cailloux qui roulent','cornes qui s\'entrechoquent'),
('Lézard','lizard','sauvage','aucun','—','sifflement','—','—','—','grattement sur la pierre',''),
('Maquereau (banc)','fish','aquatique','aucun','—','—','—','—','—','frétillement, bulles','saut hors de l\'eau'),
('Poissons des récifs','reef','aquatique','aucun','—','—','—','—','—','bulles',''),
('Dauphin','dolphin','aquatique','aucun','sifflements, clics','—','—','—','—','souffle en surface, éclaboussure','saut'),
('Crabe','crab','sauvage','aucun','cliquetis de pinces','claquement de pinces','pincement','—','craquement','pattes sur le sable',''),
('Mouette','gull','oiseau','cri (fait)','cri','cri insistant','—','—','—','ailes',''),
('Requin','shark','aquatique','aucun','—','—','morsure sous l\'eau','—','—','sillage','approche (tension sourde)'),
('Baleine','whale','aquatique','chant, souffle (fait)','chant','—','—','—','—','souffle',''),
('Vache','cow','ferme','aucun','meuglement','meuglement','—','meuglement aigu','râle','pas lourds','traite (jet de lait dans le seau)'),
('Mouton','sheep','ferme','aucun','bêlement','bêlement','—','bêlement','bêlement','pas légers','tonte (cisailles)'),
('Cochon','pig','ferme','aucun','grognements','—','—','couinement','couinement','pas, fouille',''),
('Cheval','horse','monture','sabots (fait)','hennissement doux, ébrouement','hennissement','ruade','hennissement','—','sabots : pas, trot, galop, selon le sol','selle, monter, descendre'),
('Poule','chicken','ferme','aucun','caquètement','caquètement affolé','—','—','—','grattement','ponte (caquet)'),
('Dromadaire','camel','monture','aucun','blatèrement, grognement','—','—','—','—','pas lourds et feutrés dans le sable','monter, descendre'),
('Chauve-souris','bat','grotte','aucun','petits cris aigus','—','—','—','—','battements d\'ailes rapides','envol en nuée'),
('Scarabée lumineux','glowbug','grotte','aucun','bourdonnement léger','—','—','—','—','—',''),
('Cerf','deer','sauvage','brame, alarme, sabots (fait)','brame','alarme (fait)','—','cri','râle','sabots (fait)',''),
('Oiseaux chanteurs (plusieurs voix)','bird','oiseau','chants (fait), ailes (fait)','chants selon l\'espèce et l\'heure','—','—','—','—','ailes (fait)','chœur de l\'aube'),
]
for nom,ident,typ,auj,voix,al,att,dl,mt,pas,spe in W: c(nom,ident,typ,'—',auj,voix,al,att,dl,mt,pas,spe)
cre=[l.strip().split('|') for l in open('/tmp/sons/creatures.txt')]
def voix_de(i,nom,body):
    k=i+' '+nom.lower()
    if i.startswith('brigand') or i in ('partisan','tireur'): return ('voix humaine (marmonnements)','cri de guerre','coup d\'arme','cri de douleur','dernier souffle','pas (bottes)' if 'cavalier' not in i else 'sabots du cheval, harnais','tir à l\'arc' if 'archer' in i or i=='tireur' else '')
    if 'automate' in k or 'rouage' in k or 'prototype' in k or 'drone' in k or 'titan' in k or 'horloger' in k or 'chronos' in k: return ('mécanique : engrenages, vapeur','sirène, déclic d\'armement','choc métallique','grincement, étincelles','effondrement métallique, ressort qui se détend','pas métalliques lourds','tic-tac, vapeur')
    if 'golem' in k or 'colosse' in k: return ('grondement de roche','fracas','coup de roche','éclats','éboulement','pas qui font trembler','cristaux qui tintent' if 'cristal' in k or 'minerai' in k else '')
    if 'fantome' in k or 'fantôme' in k or 'echo' in k or 'neant' in k or 'anomalie' in k: return ('murmures, souffle spectral','cri déchirant','vague glacée','distorsion','dissipation','glissement, aucun pas','présence (bourdonnement)')
    if 'noye' in k or 'roi_noye' in k or 'leviathan' in k: return ('gargouillis','râle noyé','coup mouillé','éclaboussure','chute dans l\'eau','pas mouillés','eau qui ruisselle')
    if 'araignee' in k: return ('cliquetis de mandibules','sifflement','morsure','cri aigu','pattes qui se replient','huit pattes qui trottinent','toile' if 'cristal' not in k else 'cristaux qui tintent')
    if 'ver' == i or 'ver des' in k: return ('grondement sous le sable','surgissement','engloutissement','cri','effondrement','sable qui s\'écoule','vibration du sol')
    if 'harpie' in k: return ('cri d\'oiseau de proie','cri strident','serres','cri','chute','battements d\'ailes lourds','')
    if 'magma' in k: return ('bouillonnement','sifflement de vapeur','brûlure','grésillement','refroidissement (craquement)','glissement de lave','')
    if 'rampant' in k or 'fouisseur' in k or 'abyssale' in k: return ('grattement, souffle','grognement visqueux','morsure','couinement','râle','reptation','')
    if 'sylvain' in k or 'racine' in k: return ('bois qui craque, feuilles','craquement','coup de branche','écorce qui éclate','arbre qui tombe','racines qui traînent','bruissement')
    if 'bete' in k or 'rodeuse' in k or 'traqueur' in k: return ('grognement','rugissement (aujourd\'hui : cri de renard)','morsure','glapissement','râle','pattes rapides','')
    if 'squelette' in k or 'archer' in k or 'capitaine' in k or 'rodeur' in k or 'gardien' in k or 'geolier' in k: return ('os qui craquent','râle sec','coup d\'arme','os qui claquent','effondrement d\'os','pas d\'os et d\'armure','')
    if 'aether' in k or 'azrael' in k or 'sentinelle' in k or 'boss_' in i or 'vaelkar' in k or 'canalisateur' in k or 'chevalier' in k: return ('voix humaine ou résonnante, éther qui bourdonne','cri de guerre','arme + éther','souffle coupé','dernier cri, éther qui se dissipe','pas en armure','pouvoirs (éclairs, ondes)')
    if 'brigand' in k or 'partisan' in k or 'tireur' in k or 'champion' in k or 'archimage' in k or 'maitre' in k or 'reine' in k or 'astronome' in k or 'roi' in k: return ('voix humaine (marmonnements)','cri de guerre','coup d\'arme','cri de douleur','dernier souffle','pas (bottes)','tir à l\'arc' if 'archer' in k or 'tireur' in k else '')
    return ('voix','cri','attaque','douleur','mort','pas','')
for i,nom,body,niv,tal in cre:
    v=voix_de(i,nom,body)
    typ='boss' if int(niv)>=5 or 'boss' in tal else 'monstre'
    auj='coups : choc sourd générique ; colère : cri de renard' if body in ('bete','rodeur','brigand') else 'coups : choc sourd générique'
    c(nom,i,typ,int(niv),auj,*v)
for nom,ident,auj,voix in [('Villageois','villageois','aucun','voix (murmures, salutations), métier (marteau, scie…)'),('Habitants d\'Aethéria','aeth_pnj','aucun','voix, pas sur le marbre, portes'),('Marchands','marchand','pièces ?','appel, pièces qui tintent'),('Personnages de l\'histoire','personnages','aucun','une voix par personnage (murmure stylisé)'),('Gardes de la cité','gardes','aucun','pas en armure, interpellation')]:
    c(nom,ident,'humain','—',auj,voix,'interpellation','—','—','—','pas selon le sol')
T['Créatures']=[H]+rows
# ——— Actions
A=[('Déplacement','Marcher','selon la matière du sol (fait, à refaire par matière)'),('Déplacement','Courir','pas plus appuyés, souffle'),('Déplacement','Sauter','impulsion, frottement'),('Déplacement','Retomber','selon la hauteur et le sol (fait : simple)'),('Déplacement','Chute lourde / dégâts de chute','choc, os'),('Déplacement','Roulade','fait (souffle) — à enrichir'),('Déplacement','S\'accroupir / se faufiler','pas étouffés'),('Déplacement','Grimper à une échelle / une liane','barreaux, fibres'),('Déplacement','Nager en surface','brasses'),('Déplacement','Plonger / sortir de l\'eau','fait (plouf) — à enrichir'),('Déplacement','Sous l\'eau','ambiance étouffée, bulles'),('Déplacement','Glisser sur la glace','glissade'),('Déplacement','Traverser herbes et feuillages','frôlement (en partie)'),('Monture','Monter / descendre','cuir de la selle, cheval'),('Monture','Pas, trot, galop','sabots selon le sol (fait : un seul)'),('Bateau','Ramer','rames, clapot'),('Bateau','Voile','toile, vent'),('Machine volante','Décoller, voler, atterrir','hélice, vent'),
('Récolte','Frapper un bloc','selon matière et outil (fait : 37 matières)'),('Récolte','Casser un bloc','selon matière (fait : 37 matières)'),('Récolte','Poser un bloc','selon matière (fait)'),('Récolte','Abattre un arbre','fait (craquement, chute)'),('Récolte','Labourer','houe dans la terre'),('Récolte','Semer, planter','terre tassée'),('Récolte','Récolter','tiges arrachées'),('Récolte','Cueillir des baies','froissement'),('Récolte','Ramasser un objet','aujourd\'hui : bip (à remplacer par un bruit de l\'objet)'),('Récolte','Lâcher un objet','chute selon l\'objet'),
('Artisanat','Fabriquer à la main','assemblage selon les matières'),('Artisanat','Établi','scie, marteau (fait : générique)'),('Artisanat','Forge / enclume','marteau sur fer, soufflet, trempe'),('Artisanat','Four, fonte','feu ronfle, métal qui coule'),('Artisanat','Métier à tisser, rouet','claquement de navette, rouet'),('Artisanat','Tannerie','raclage, cuve'),('Artisanat','Meule','pierre qui tourne, affûtage'),('Artisanat','Cuisine (marmite, feu)','frémissement, grésillement'),('Artisanat','Allumer un feu (archet à feu)','frottement, flamme'),('Artisanat','Fabrication réussie','petit son satisfaisant (non « jeu vidéo »)'),
('Survie','Manger','selon l\'aliment : croquer, mâcher, soupe'),('Survie','Boire','gorgées (gourde, seau)'),('Survie','Remplir la gourde / le seau','eau qui entre'),('Survie','Se soigner (bandage)','tissu qu\'on serre'),('Survie','Faim, soif','ventre, souffle (discret)'),('Survie','Froid, chaud','grelottement, souffle'),('Survie','Dormir, se réveiller','drap, bâillement, chant du coq au matin'),('Survie','S\'asseoir','selon le siège'),('Survie','Se noyer','bulles, étouffement'),('Survie','Se brûler','grésillement, cri'),('Survie','Mourir, revenir','grand son grave, souffle'),
('Combat','Coup léger, coup lourd','fait (souffle de l\'arme) — selon l\'arme'),('Combat','Toucher : chair, os, armure, pierre, bois, métal, éther','selon la cible (aujourd\'hui : un seul choc sourd)'),('Combat','Parade, parade parfaite','métal contre métal, tintement long'),('Combat','Garde brisée','fracas'),('Combat','Riposte','coup appuyé'),('Combat','Bouclier qui bloque','selon le bouclier (bois, fer, acier, éther)'),('Combat','Arc : tendre, tirer, flèche qui touche','corde, sifflement, impact selon la cible'),('Combat','Être touché','fait (un seul son) — selon la cause'),('Combat','Arme qui s\'use, qui casse','craquement'),('Combat','Armure : s\'équiper, bouger','cuir, mailles, plaques, chitine'),
('Élevage','Traire','jet de lait'),('Élevage','Tondre','cisailles, laine'),('Élevage','Ramasser un œuf','—'),('Élevage','Apprivoiser, nourrir','bête contente'),('Élevage','Seller','cuir, boucles'),('Pêche','Lancer la ligne','sifflement du fil, plouf'),('Pêche','Ça mord','bouchon qui plonge'),('Pêche','Ramener, attraper','moulinet, poisson qui frétille'),
('Pouvoirs d\'Éther','Vision d\'Éther','résonance claire'),('Pouvoirs d\'Éther','Foudre','éclair, tonnerre proche'),('Pouvoirs d\'Éther','Onde de choc','souffle grave (fait : choc sourd)'),('Pouvoirs d\'Éther','Télékinésie','bourdonnement, objet qui flotte'),('Pouvoirs d\'Éther','Impulsion','poussée'),('Pouvoirs d\'Éther','Lévitation','souffle ascendant'),('Pouvoirs d\'Éther','Barrière énergétique','bouclier qui vibre, impacts absorbés'),('Pouvoirs d\'Éther','Voile d\'Éther','effacement, silence'),
('Mécanismes','Porte, portillon, trappe','fait pour la porte ; à faire pour les autres'),('Mécanismes','Coffre, coffre légendaire, coffre d\'Éther','fait'),('Mécanismes','Levier, plaque, bloc poussé','déclic, raclement'),('Mécanismes','Pièges (fléchettes, pics)','déclenchement, sifflement'),('Mécanismes','Portail d\'Aethéria','entrée, sortie, colonnes de lumière'),('Mécanismes','Wagonnet','roulement sur rails'),('Mécanismes','Cloche','sonner'),
('Interface','Ouvrir / fermer l\'inventaire, un coffre, une carte','cuir, papier'),('Interface','Déplacer un objet dans l\'inventaire','petit froissement selon l\'objet'),('Interface','Journal, quête acceptée, quête terminée','plume, son doux'),('Interface','Niveau gagné, compétence','son discret, pas de fanfare'),('Interface','Notes à l\'écran','très discret'),('Interface','Pièces (achat, vente)','pièces qui tintent'),('Interface','Menu, boutons','clics doux'),
]
T['Actions']=[['Domaine','Action','Son attendu / aujourd\'hui','Statut']]+[[a,b,c_,'À faire' if 'fait' not in c_ or 'à ' in c_ else 'Fait'] for a,b,c_ in A]
# ——— Objets
import re
O=[]
for l in open('/home/claude/a-living-world/engine/core/data/objets.txt'):
    f=[x.strip() for x in l.split('|')]
    if len(f)>3 and f[2] in ('outils','habits','vivres'):
        i,nom,cat=f[0],f[1],f[2]
        if cat=='outils':
            mat='pierre' if 'stone' in i or 'flint' in i else 'cuivre' if 'copper' in i else 'bronze' if 'bronze' in i else 'acier' if 'steel' in i else 'éther' if 'ether' in i else 'fer'
            s='mouvement (souffle selon le poids) · impact selon la cible · usure · casse' if any(k in i for k in ('axe','pickaxe','shovel','knife','sickle','hoe','hammer','sword','spear')) else {'bow':'tendre · tirer · corde','arrow':'sifflement · impact','fishing_rod':'lancer · moulinet','fire_drill':'frottement · flamme','shears':'coupe','saddle':'cuir','boat':'mise à l\'eau · rames','flying_machine':'moteur · hélice'}.get(i,'utiliser')
            O.append(['Outil / arme',nom,i,mat,s,'À faire'])
        elif cat=='habits':
            mat='fibre' if 'fiber' in i or 'straw' in i else 'cuir' if 'leather' in i or 'backpack' in i else 'fourrure' if 'fur' in i or 'cape' in i or 'voile' in i else 'chitine' if 'chitin' in i else 'bois' if 'wooden' in i else 'éther' if 'ether' in i else 'métal'
            O.append(['Habit / armure',nom,i,mat,'s\'équiper · se déséquiper · bouger (froissement, cliquetis selon la matière) · encaisser un coup' + (' · parer' if 'shield' in i else ''),'À faire'])
        else:
            s='boire (gorgées)' if 'water' in i or 'milk' in i else 'soupe (lapées)' if 'stew' in i else 'se soigner' if 'bandage' in i else 'croquer, mâcher (selon la texture)'
            O.append(['Vivre',nom,i,'—',s,'À faire'])
T['Objets']=[['Type','Objet','Identifiant','Matière','Sons à créer','Statut']]+O
# ——— Ambiances
B=['Forêt tempérée','Prairie','Forêt profonde','Taïga','Steppe sèche','Désert','Hautes terres','Hautes montagnes','Mer','Océan']
Am=[]
for b in B:
    for moment,detail in [('jour','oiseaux, insectes, vent dans les arbres ou l\'herbe'),('aube','chœur des oiseaux'),('nuit','grillons, chouettes, loups selon le biome'),('pluie','pluie sur les feuilles / le sable / l\'eau'),('vent fort','rafales, branches')]:
        Am.append(['Biome',b,moment,detail,'en partie (vent, pluie, oiseaux)' if moment in ('jour','pluie') else 'non','À faire'])
for lieu,det in [('Grottes','gouttes, écho, souffle des galeries'),('Grottes profondes / lave','grondement, bulles de lave (fait : en partie)'),('Mines','étais qui grincent, gravier'),('Sous l\'eau','étouffé, bulles (fait : en partie)'),('Rivière, ruisseau','eau qui court (fait)'),('Cascade','grondement (fait : en partie)'),('Bord de mer','vagues, ressac, mouettes'),('Plage','vagues douces'),('Marais / tourbières','grenouilles, bulles'),('Neige, blizzard','vent glacé, crissement'),('Village (jour)','voix, forge, animaux, cloche'),('Village (nuit)','calme, chiens, portes'),('Auberge, taverne','murmures, vaisselle, feu'),('Forge du village','marteau, soufflet'),('Ferme','bêtes, poules'),('Marché','foule, marchands'),('Ruines','vent dans les pierres, gravats'),('Camp de brigands','feu, voix rudes'),('Donjons (chacun)','selon le donjon : crypte, temple solaire, glace, forge, horloge, observatoire, serre, épave, arène, mine, catacombes, sanctuaire'),('Cryptes, catacombes','silence, gouttes, os'),('Épave engloutie','bois qui craque sous l\'eau'),('Désert de nuit','vent, sable qui chante'),('Capitale aethérienne (ruine du chapitre VI)','vent, échos, pierre'),('Sanctuaire originel','résonance d\'éther'),('Aethéria : cité','foule, pas sur le marbre, fontaines, cloches, vent d\'altitude'),('Aethéria : quartiers','marché, forge, temple (chœurs), académie, port de dirigeables…'),('Aethéria : jardins, serre','eau, oiseaux exotiques'),('Aethéria : palais','grandes salles, écho, gardes'),('Aethéria : sous l\'île','vent, gouffre'),('Terres corrompues','vent mauvais, cristaux qui chantent, grondements'),('Au-delà (chapitre III)','à définir'),('Intérieur d\'une maison','extérieur étouffé, feu, horloge'),('Pluie entendue d\'un toit','gouttes sur le toit selon le matériau'),('Orage','tonnerre (proche, lointain), éclairs'),('Brouillard','étouffé, rares sons'),('Haute altitude','vent, souffle')]:
    Am.append(['Lieu',lieu,'',det,'fait' if 'fait' in det else 'non','À faire'])
T['Ambiances']=[['Type','Biome / lieu','Moment / météo','Ce qu\'on doit entendre','Aujourd\'hui','Statut']]+Am
# ——— Événements du monde
E=[('Nature','Arbre qui tombe','fait'),('Nature','Feuilles qui tombent','—'),('Nature','Eau qui coule (source, écoulement)','en partie'),('Nature','Lave qui coule, bulles','en partie'),('Nature','Neige qui tombe d\'un arbre','—'),('Nature','Éboulement, sable qui s\'écoule','—'),('Nature','Glace qui craque','—'),('Nature','Tonnerre, éclair','—'),('Nature','Vent dans les drapeaux, voiles, auvents','—'),('Nature','Cristaux qui chantent (grottes, Terres corrompues)','—'),
('Feu','Feu qui prend, crépite, s\'éteint','—'),('Feu','Torche, bougie, lanterne','—'),('Feu','Four, fourneau qui ronfle','—'),('Feu','Brasero','—'),
('Village','Cloche de l\'église, de la mairie','—'),('Village','Moulin à vent, à eau','—'),('Village','Forgeron, menuisier au travail','—'),('Village','Portes ouvertes par les villageois','fait'),('Village','Horloge murale','—'),
('Combat','Explosion, canon','—'),('Combat','Flèche qui se plante (bois, pierre, chair)','—'),('Combat','Bouclier qui éclate','—'),
('Boss','Apparition d\'un boss','—'),('Boss','Changement de phase','—'),('Boss','Mort d\'un boss, coffre légendaire qui apparaît','fait (coffre)'),('Boss','Talents (charge, bond, tourbillon, flèches, invocation…)','—'),
('Histoire','Cinématiques (portail, révélations)','—'),('Histoire','Changement d\'Âge (Aethéria)','—'),('Histoire','Fin du jeu (cinq fins)','musique'),
('Aethéria','Portail qui s\'éveille, qu\'on traverse','—'),('Aethéria','Dirigeables, gondoles','—'),('Aethéria','Fontaines, jets d\'eau','—'),('Aethéria','Runes qui s\'allument','—'),('Aethéria','Machines (automates, ascenseurs)','—'),
('Mécanismes','Levier, plaque, bloc poussé, porte secrète','—'),('Mécanismes','Miroirs solaires, récepteur qui s\'allume','—'),('Mécanismes','Pièges','—'),('Mécanismes','Wagonnet','—')]
T['Événements']=[['Domaine','Événement','Aujourd\'hui','Statut']]+[[a,b,c_,'À faire' if c_ in ('—','en partie') else 'Fait'] for a,b,c_ in E]
json.dump(T, open('/tmp/sons/tables.json','w'), ensure_ascii=False)
for k,v in T.items(): print(k, len(v)-1)
