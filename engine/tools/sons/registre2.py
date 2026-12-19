# ——— 3. Créatures
EN_NAME={'fox':'red fox','hare':'brown hare','crow':'carrion crow','tumble':'tumbleweed','wolf':'grey wolf','boar':'wild boar','bear':'brown bear','ibex':'alpine ibex','lizard':'small lizard','fish':'school of mackerel','reef':'reef fish','dolphin':'dolphin','crab':'shore crab','gull':'herring gull','shark':'shark','whale':'whale','cow':'cow','sheep':'sheep','pig':'pig','horse':'horse','chicken':'chicken','camel':'dromedary camel','bat':'bat','glowbug':'glowing beetle','deer':'red deer','bird':'songbirds'}
FAM={'meca':('an ancient bronze automaton','gears, articulated joints, old servomechanisms, metallic resonance, ether pulse'),
'roche':('a colossal stone and crystal golem','mineral friction, harmonic crystal vibrations, heavy impacts, crystalline cracking'),
'spectre':('a spectral being','spectral breath, unintelligible whispers, diffuse resonance, gradual fading'),
'noye':('a drowned undead','waterlogged gurgles, dripping, wet heavy movement'),
'araignee':('a giant cave spider','chitin clicks, mandible chatter, eight legs pattering, hiss'),
'ver':('a giant burrowing sand worm','sand pouring, deep subterranean rumble, ground vibration'),
'harpie':('a harpy, half bird half woman','raptor shrieks, heavy wingbeats, talons'),
'magma':('a crawling magma creature','bubbling molten rock, steam hiss, sizzling crust'),
'rampant':('a low crawling cave beast','scraping claws, wet snarls, creeping'),
'sylvain':('a living tree spirit','creaking wood, rustling leaves, bark splitting, roots dragging'),
'bete':('a feral predator beast','growls, snarls, fast padded paws'),
'os':('an armoured skeleton','bone rattle, dry clatter, old armour'),
'aeth':('an aetherian warrior','human voice with resonant ether harmonics, armour, energy'),
'humain':('a human fighter','human vocal efforts, boots, leather and steel')}
def fam(i,nom):
    k=i+' '+nom.lower()
    if i.startswith('brigand') or i in ('partisan','tireur'): return 'humain'
    for keys,f in [(('automate','rouage','prototype','drone','titan','horloger','chronos'),'meca'),(('golem','colosse'),'roche'),(('fantome','fantôme','echo','neant','néant','anomalie'),'spectre'),(('noye','noyé','leviathan'),'noye'),(('araignee',),'araignee'),(('ver des','ver|'),'ver'),(('harpie',),'harpie'),(('magma',),'magma'),(('rampant','fouisseur','abyssale'),'rampant'),(('sylvain','racine'),'sylvain'),(('bete','bête','rodeuse','traqueur'),'bete'),(('squelette','archer','capitaine','rodeur','gardien','geolier','geôlier'),'os'),(('aether','azrael','sentinelle','boss_','vaelkar','canalisateur','chevalier'),'aeth')]:
        if any(x in k+'|' if x.endswith('|') else x in k for x in keys): return f
    if i=='ver': return 'ver'
    return 'humain'
COLS=[('idle','voix au repos',5,'Voix / cri au repos'),('alert','alerte / colère',3,'Alerte / colère'),('attack','attaque',4,'Attaque'),('pain','douleur',4,'Douleur'),('death','mort',2,'Mort'),('move','déplacement',6,'Pas / déplacement'),('special','spécial',3,'Spécial')]
H=T['Créatures'][0]
for r in T['Créatures'][1:]:
    row=dict(zip(H,r)); i=row['Identifiant']; nom=row['Créature']; typ=row['Type']
    if typ in ('sauvage','oiseau','aquatique','ferme','monture','grotte','objet'): base='Wildlife' ; f=None
    else: f=fam(i,nom)
    sub={'sauvage':'Wildlife','oiseau':'Wildlife','aquatique':'Aquatic','ferme':'Farm','monture':'Farm','grotte':'Wildlife','objet':'Wildlife','monstre':'Monsters','boss':'Bosses','humain':'NPC'}[typ]
    pre='boss' if typ=='boss' else 'creature'
    for e,lab,var,col in COLS:
        desc=row[col]; ident=f'{pre}_{i}_{e}'
        if not desc or desc.strip()=='—':
            add(ident,'Créatures',i,sub,lab,'','','',var=0,dur='',statut='Non applicable',obs='Case vide ou tiret dans l\'inventaire : pas de son à créer.'); continue
        srcen= EN_NAME.get(i, None)
        if srcen: who=f'a {srcen}'; tex='realistic animal behaviour, biologically plausible vocalisation'
        else: who,tex=FAM[f]; who=f'{who} named "{nom}"' if typ=='boss' else who
        aqua=' Two versions: heard from above the surface and heard underwater (muffled, low-passed).' if typ=='aquatique' else ''
        evs={'idle':'idle ambient vocalisation','alert':'alert / anger call when it spots the player','attack':'attack sound (wind-up then strike), the wind-up must let the player anticipate','pain':'short pain reaction when hit','death':'death sound, ends in silence','move':'movement and footsteps','special':'signature special sound'}[e]
        size=3 if typ in('sauvage','ferme','monture') else (5 if typ=='boss' else 4)
        fr=fiche(IDENTIFIANT=ident,SOURCE=f'{nom} ({typ}{", niveau "+str(row["Niveau"]) if row["Niveau"]!="—" else ""})',ACTION=lab,**{'DESCRIPTION ACOUSTIQUE':desc,'MASSE ET ÉCHELLE':{'boss':'grande à colossale','monstre':'humaine à grande'}.get(typ,'selon l\'espèce réelle'),'PERSPECTIVE':'à 3–10 m, spatialisé','VARIATIONS':str(var),'EXCLUSIONS':'rugissement animal simplement ralenti, voix reconnaissable, musique'})
        en=f'{evs.capitalize()} of {who}: {desc if srcen else tex}. {tex if srcen else ""} Distinct from every other creature, no slowed-down generic roar.{aqua} Mono, dry, isolated, 0.3 to 3 seconds.'.replace(' .','.').replace('  ',' ')
        existing='aujourd\'hui' in desc or '(fait)' in desc or row["Sons aujourd'hui"] not in ('aucun','')
        add(ident,'Créatures',i,sub,lab,fr,en,var=var,dur={'death':'1–2,5 s','idle':'0,5–3 s','move':'0,2–0,5 s'}.get(e,'0,3–1,2 s'),vol=-14 if typ=='boss' else -18,dist=60 if typ=='boss' else (40 if e in('idle','alert') else 24),prio=2 if (typ=='boss' and e=='attack') else (3 if e=='alert' else 5),
            trig={'idle':'au repos, intervalles irréguliers','alert':'repère le joueur (alerte)','attack':'début de l\'élan (windup) puis coup','pain':'touché','death':'mort','move':'pas de l\'animation','special':'talent ou comportement propre'}[e],
            obs=f'Aujourd\'hui : {row["Sons aujourd\'hui"]}.'+(' Son actuel à remplacer (emprunté au renard ou choc générique).' if 'renard' in row["Sons aujourd'hui"] or 'générique' in row["Sons aujourd'hui"] else ''),statut='À générer')
    if typ=='boss':
        for e,lab in [('presence','ambiance de présence'),('intro','apparition et cri d\'introduction'),('phase','changement de phase'),('stun','étourdissement')]:
            ident=f'boss_{i}_{e}'
            add(ident,'Créatures',i,'Bosses',lab,fiche(IDENTIFIANT=ident,SOURCE=nom,ACTION=lab,**{'DESCRIPTION ACOUSTIQUE':FAM[fam(i,nom)][1],'EXCLUSIONS':'boucle omniprésente révélant sa position, musique'}),f'{lab} for the boss "{nom}", {FAM[fam(i,nom)][0]}: {FAM[fam(i,nom)][1]}. Unique signature, recognisable motif.',var=2,dur='1–6 s',vol=-12,dist=80,prio=2,trig='mécanique réelle du boss (à vérifier dans son fichier)',obs='Ajouté selon le cahier : chaque boss a ces phases si sa mécanique les a.')
# créatures légendaires : complément
for i,nom,d_ in [('asterion','Astérion, Roi du Labyrinthe','respiration bovine, armure lourde, hache massive, sabots, charges'),('aetherion','Aetherion, Dragon céleste','souffle colossal, battements d\'ailes, rugissement profond'),('leviathan_legendaire','Léviathan des Abîmes','masses d\'eau, grondements subaquatiques, vocalisations graves'),('gaiaron','Gaïaron, Titan endormi','mouvements tectoniques, pierres qui frottent, racines'),('nyx','Nyx, Esprit aux neuf queues','vocalisations de renard transformées, résonances spectrales'),('basilic','Basilic mystique','sifflements reptiliens, écailles, signal de pétrification')]:
    add(f'boss_{i}_registre','Créatures (complément)',i,'Bosses','toutes phases','', '', '',var=0,dur='',statut='Bloqué',obs=f'{d_}. Absent du jeu : son nom n\'apparaît que sur un portail de l\'Observatoire des Mondes oubliés (aeth_capitale.rs). Le « leviathan » existant est le boss de l\'épave (ver géant marin, niveau 6), pas le Léviathan des Abîmes : aucune fusion.')
# ——— 4. Actions
AEN=['walking footsteps (material layer from the ground)','running footsteps with breath','jump push-off with cloth rustle','landing after a jump','heavy fall impact on the body','combat roll with cloth and gear','crouched sneaking movement','climbing a wooden ladder or vine','surface swimming strokes','diving in and climbing out of water','underwater muffled ambience with bubbles','sliding on ice','pushing through grass and foliage','mounting and dismounting a horse','horse hooves at walk, trot and gallop','rowing a wooden boat','boat sail canvas in the wind','wooden flying machine take-off, flight and landing with propeller','striking a block (material layer)','breaking a block (material layer)','placing a block (material layer)','felling a tree: creak, crack, fall','tilling soil with a hoe','sowing and planting seeds','harvesting crops','picking berries from a bush','picking up an item (sound of the item itself)','dropping an item on the ground','hand crafting, assembling materials','carpentry bench: saw and hammer','blacksmith anvil, bellows and quench','furnace roaring, metal pouring','loom shuttle and spinning wheel','tanning: scraping hide, vat','grindstone turning and sharpening','cooking: pot simmering, food sizzling','fire drill friction then flame','subtle satisfying craft completion cue (wood and metal, no fanfare)','eating: bite and chew','drinking gulps','filling a waterskin or bucket','tightening a cloth bandage','discreet stomach growl and dry throat','shivering and heat breathing','lying down in bed, waking up, rooster at dawn','sitting down on a seat','drowning: bubbles and struggle','burning: sizzle and pain grunt','death and respawn: low swell and breath','weapon swing light and heavy','weapon hit on flesh, bone, armour, stone, wood, metal, ether','parry and perfect parry: metal ring','guard broken: crash','riposte: heavy committed strike','shield block','bow draw, release, arrow whoosh and impact','player hurt reaction','weapon wearing and breaking','armour equip and movement','milking a cow into a bucket','shearing a sheep','picking up an egg','taming and feeding an animal','saddling a horse: leather and buckles','casting a fishing line','fish bite: float plunges','reeling in and catching a fish','Ether Vision','Ether Lightning','Shockwave','Telekinesis','Impulse','Levitation','Energy Barrier','Ether Veil','door, gate and trapdoor open/close','chest open/close (wood, legendary, ether)','lever, pressure plate, pushed block','traps: darts and spikes','Aetheria portal','minecart on rails','ringing a bell','opening and closing inventory, chest UI, map (leather, paper)','moving an item in the inventory (soft cloth tick)','journal, quest accepted, quest completed (quill, paper)','level up, skill gained (soft crystal chime, no fanfare)','on-screen notification (very discreet)','coins clinking (buy, sell)','menu buttons (soft wooden clicks)']
POW={"Vision d'Éther":('vision','clear crystalline harmonic, widened perception'),'Foudre':('lightning','dry electric discharge, sharp crack and resonance'),'Onde de choc':('shockwave','air compression, low impact, propagation'),'Télékinésie':('telekinesis','progressive vibration, energetic tension, object moving'),'Impulsion':('impulse','brief directional air blast'),'Lévitation':('levitation','rising breath of air, light vibration'),'Barrière énergétique':('barrier','crystalline deployment, absorption and spreading of impacts'),"Voile d'Éther":('veil','progressive fading, reversed breath, spectral resonance')}
PHASES=[('activate','activation'),('charge','charge'),('loop','maintien'),('release','libération'),('impact','impact'),('end','désactivation'),('fail','échec, énergie insuffisante')]
H=T['Actions'][0]
for k,r in enumerate(T['Actions'][1:]):
    dom,lab,att,st=r; en=AEN[k]
    if dom=="Pouvoirs d'Éther":
        code,ten=POW[lab]
        for ph,phfr in PHASES:
            if ph=='loop' and code in ('lightning','impulse','shockwave'): continue
            if ph=='impact' and code in ('vision','levitation','veil'): continue
            ident=f'power_ether_{code}_{ph}'
            add(ident,'Actions','pouvoir:'+slug(lab),'Aetheria/Powers',f'{lab} – {phfr}',fiche(IDENTIFIANT=ident,SOURCE=f'pouvoir {lab}',ACTION=phfr,**{'DESCRIPTION ACOUSTIQUE':att if att!='—' else ten,'EXCLUSIONS':'laser futuriste, bip électronique, musique'}),f'{phfr} phase of the "{lab}" ancient ether power: {ten}. Ancient, mysterious, almost sacred technology: stone, bronze, crystal resonance and natural harmonics, never a futuristic laser.',var=3,dur='boucle' if ph=='loop' else '0,3–1,5 s',canaux='mono',dist=24,prio=4,trig=f'phase « {phfr} » du pouvoir (pouvoirs.rs)',obs=f'Aujourd\'hui : {att}.')
        continue
    ident=('ui_' if dom=='Interface' else 'player_')+slug(lab)[:40]
    exists='fait' in att and 'à ' not in att
    na=''
    if lab=='Voile' : pass
    add(ident,'Actions',slug(lab)[:40],{'Interface':'Interface'}.get(dom,'Player/'+dom),lab,fiche(IDENTIFIANT=ident,SOURCE=lab,ACTION=lab,**{'DESCRIPTION ACOUSTIQUE':att,'PERSPECTIVE':'non spatialisé' if dom=='Interface' else 'proche du joueur','EXCLUSIONS':'bip futuriste, fanfare, musique' if dom=='Interface' else 'musique, cartoon'}),
        f'{en}. Organic, believable, medieval-fantasy world; '+('UI sound built from paper, leather, wood, quill or light crystal, very short and non-fatiguing, no electronic beep.' if dom=='Interface' else 'realistic foley, dry mono, isolated.'),
        var=6 if dom in('Déplacement','Combat') else 4,dur='0,05–0,3 s' if dom=='Interface' else '0,2–2 s',canaux='stéréo' if dom=='Interface' else 'mono',spat='non spatialisé' if dom=='Interface' else 'joueur',dist=0 if dom=='Interface' else 16,prio=4,
        trig='action correspondante du joueur',statut='Intégré' if exists else 'À générer',integ='Intégré (à auditer)' if exists else 'Non intégré',obs=f'Aujourd\'hui : {att}.')
# Lame et bouclier d'Éther
for ident,lab,en,obs in [('weapon_ether_sword_swing','Épée d\'Éther – mouvement','aether sword swing: light singing blade with faint shimmer','ether_sword existe ; la lame rétractable du cahier n\'existe pas dans le jeu.'),('weapon_ether_sword_hit','Épée d\'Éther – impact','aether sword impact: metal plus crystalline energy release',''),('weapon_ether_blade_deploy','Lame rétractable – déploiement / rétraction','','')]:
    add(ident,'Objets','ether_sword','Aetheria/Weapons',lab,fiche(IDENTIFIANT=ident,SOURCE='épée d\'Éther',ACTION=lab) if en else '',en,var=4 if en else 0,dur='0,2–0,6 s' if en else '',statut='À générer' if en else 'Bloqué',obs=obs or ('Bloqué : aucune lame rétractable dans le jeu (seule l\'épée d\'Éther existe). Ne pas ajouter de mécanique pour un son.' if not en else ''))
for ph,phfr in [('block','absorption d\'un impact'),('perfect','parade parfaite'),('reflect','réflexion d\'un projectile'),('break','surcharge')]:
    add(f'shield_ether_{ph}','Objets','ether_shield','Aetheria/Powers',f'Bouclier d\'Éther – {phfr}',fiche(IDENTIFIANT=f'shield_ether_{ph}',SOURCE='bouclier d\'Éther',ACTION=phfr,**{'DESCRIPTION ACOUSTIQUE':'vibration harmonique, texture de cristal et d\'énergie','EXCLUSIONS':'simple bouclier métallique'}),f'Aether shield {phfr}: harmonic vibration with crystal and energy texture, not a plain metal shield. Short and precise.',var=3,dur='0,2–0,8 s',prio=3,obs='ether_shield existe ; le bracelet à halo du cahier n\'existe pas : activation/déploiement/maintien bloqués.')
# ——— 5. Objets
H=T['Objets'][0]
for r in T['Objets'][1:]:
    typ,nom,i,mat,sons,st=r
    for ev in [x.strip() for x in sons.split('·')]:
        ident=f'item_{i}_{slug(ev)[:22]}'
        en={'Outil / arme':f'{i.replace("_"," ")} ({mat}) – {ev}: weight, length and material audible, swing air layer separate from the impact layer.','Habit / armure':f'{i.replace("_"," ")} made of {mat}: {ev}. Fabric, leather, fur, chainmail, plate, chitin or aether alloy texture as fits.','Vivre':f'{nom} – {ev}, close, natural, subtle.'}[typ]
        add(ident,'Objets',i,{'Outil / arme':'Items/Weapons','Habit / armure':'Items/Armor','Vivre':'Items/Consumables'}[typ],ev,fiche(IDENTIFIANT=ident,SOURCE=nom,ACTION=ev,**{'MATIÈRE':mat}),en,var=4,dur='0,1–1 s',spat='joueur',prio=5,obs='Mutualisable avec les objets de même matière et même forme.')
# ——— 6. Ambiances
BIO={'Forêt tempérée':('temperate forest','foret_temperee'),'Prairie':('grassland meadow','prairie'),'Forêt profonde':('deep old forest','foret_profonde'),'Taïga':('taiga conifer forest','taiga'),'Steppe sèche':('dry steppe','steppe'),'Désert':('desert dunes','desert'),'Hautes terres':('highland moor','hautes_terres'),'Hautes montagnes':('high mountains','montagnes'),'Mer':('sea coast open water','mer'),'Océan':('open ocean far from land','ocean')}
LAY={'jour':{'Mer':'waves, wind, gulls','Océan':'open swell, wind, no land birds or insects','Désert':'dry wind, sand hiss, rare insects','Hautes montagnes':'altitude wind, distant raptor, no crickets'},'nuit':{'Mer':'calmer waves, wind','Océan':'swell and wind only, no crickets','Désert':'cold wind, singing sand, rare night insects','Hautes montagnes':'wind, silence, distant rockfall','Taïga':'wind in conifers, distant owl, rare wolf howl','Prairie':'crickets, light wind'}}
for r in T['Ambiances'][1:]:
    typ,lieu,mom,att,auj,st=r
    if typ=='Biome':
        en_b,code=BIO[lieu]; mslug={'jour':'jour','aube':'aube','nuit':'nuit','pluie':'pluie','vent fort':'vent'}[mom]
        lay=LAY.get(mom,{}).get(lieu) or {'jour':'birds, insects, wind in leaves or grass','aube':'dawn chorus','nuit':'night insects, owls','pluie':'rain on the local surfaces','vent fort':'strong gusts, branches'}[mom]
        ident=f'amb_{code}_{mslug}'
        add(ident,'Ambiances',f'{code}:{mslug}','Environment/Biomes',f'{lieu} – {mom}',fiche(IDENTIFIANT=ident,SOURCE=f'{lieu}, {mom}',ACTION='ambiance',**{'DESCRIPTION ACOUSTIQUE':att,'PERSPECTIVE':'environnante, stéréo large','EXCLUSIONS':'animaux visibles (ils ont leurs sons localisés), musique, éléments absents du biome'}),
            f'Seamless ambience bed of a {en_b} at {mom if mom!="vent fort" else "strong wind"}: {lay}. Separate layers: atmosphere, wind, vegetation, insects, birds, distant animals, water, weather; sparse random one-shots on top. No music, no repetitive motif, loop-ready 60 s.',var=1,dur='boucle 60 s + éléments aléatoires',canaux='stéréo',spat='ambiance',dist=0,prio=7,trig='biome + heure + météo',dyn='couches mélangées dynamiquement selon heure, météo, couverture, altitude',statut='À générer',obs=f'Aujourd\'hui : {auj}.')
        continue
    subs=[lieu]
    if lieu=='Donjons (chacun)': subs=['Crypte','Temple solaire','Donjon de glace','Forge','Horloge','Observatoire','Serre','Épave','Arène','Mine','Catacombes','Sanctuaire']
    if lieu=='Aethéria : quartiers': subs=['Quartier royal','Quartier institutionnel','Quartier aristocratique','Quartier résidentiel','Quartier commercial','Quartier artisanal','Quartier scientifique','Quartier militaire','Quartier sacré','Quartier culturel','Quartier agricole','Quartier énergétique']
    for s_ in subs:
        ident='amb_'+slug(s_ if s_!=lieu else lieu)[:36]
        if lieu=='Au-delà (chapitre III)':
            add(ident,'Ambiances',slug(lieu),'Environment','à définir','','','',var=0,dur='',statut='Bloqué',obs='Direction artistique non validée : rien d\'inventé.'); continue
        add(ident,'Ambiances',slug(lieu),'Dungeons' if lieu=='Donjons (chacun)' else ('Aetheria/City' if 'Aethéria' in lieu else 'Environment'),s_,fiche(IDENTIFIANT=ident,SOURCE=s_,ACTION='ambiance',**{'DESCRIPTION ACOUSTIQUE':att,'EXCLUSIONS':'musique, boucle trop répétitive'}),
            f'Layered ambience for "{s_}" ({att}). Loop-ready bed plus sparse random events; silence used as tension where it fits; no music.',var=1,dur='boucle 60 s + événements',canaux='stéréo',spat='ambiance + sources localisées',dist=0,prio=7,trig='entrée dans le lieu',dyn='activité réelle des PNJ, heure, état',statut='À générer',obs=f'Aujourd\'hui : {auj}.')
# Puits d'Éther et factions (existent : crise.rs, politique.rs)
for stt in ['normal','instable','endommage','sabote','corrompu','restaure']:
    add(f'amb_puits_ether_{stt}','Ambiances (complément)','puits','Aetheria/Ether',f'Puits d\'Éther – {stt}',fiche(IDENTIFIANT=f'amb_puits_ether_{stt}',SOURCE='Puits d\'Éther',ACTION=stt,**{'DESCRIPTION ACOUSTIQUE':'vibration fondamentale, résonance cristalline, pulsations, conduits, vent du gouffre, mécanismes, échos'}),f'Ether Well core ambience, state "{stt}": fundamental vibration, crystalline resonance, pulses, energy conduits, chasm wind, underground mechanisms, deep echoes. Same motif across states; corrupted adds dissonance, restored is clearly brighter.',var=1,dur='boucle 60 s',canaux='stéréo',spat='3D étendue',dist=80,prio=6,trig='état du Puits (crise.rs)')
for fct,ten in [('conseil','bronze, noble bells, majestic harmonies'),('heritiers','crystals, precise resonances, intricate motifs'),('gardiens','low percussion, metal, military rhythm'),('libres_penseurs','wood, acoustic instruments, warm'),('transcendants','unstable harmonics, spectral textures')]:
    add(f'faction_{fct}_motif','Ambiances (complément)',fct,'Aetheria/Factions',f'motif {fct}',fiche(IDENTIFIANT=f'faction_{fct}_motif',SOURCE=f'faction {fct}',ACTION='motif discret'),f'Subtle sonic motif for an aetherian faction: {ten}. Complements the city ambience, never replaces it. 2–4 s.',var=3,dur='2–4 s',canaux='stéréo',spat='ambiance',dist=0,prio=8,trig='lieux tenus par la faction')
for isl in ['Terres d\'Astérion','Repaire d\'Aetherion','Abîmes oubliés','Royaume de Gaïaron','Jardins de Nyx','Forêt du Basilic']:
    add('amb_ile_'+slug(isl),'Ambiances (complément)',slug(isl),'Aetheria','île légendaire','','','',var=0,dur='',statut='Bloqué',obs='Île absente du jeu (seul un nom de portail existe).')
# ——— 7. Événements
EEN=['tree falling','leaves falling','water flowing','lava flowing and bubbling','snow sliding off a tree','rockslide and sand pouring','ice cracking','thunder near and far','wind flapping flags, sails and awnings','crystals singing','fire igniting, crackling, dying out','torch, candle, lantern idle','furnace roaring','brazier','church or town-hall bell','windmill and watermill','blacksmith and carpenter at work','villagers opening doors','wall clock ticking','cannon blast','arrow sticking into wood, stone, flesh','shield shattering','boss appearance','boss phase change','boss death and legendary chest appearing','boss skills: charge, leap, whirlwind, volley, summon','cinematic stings (portal, revelations)','change of Age in Aetheria','game endings (five)','portal awakening and crossing','airships, gondolas','fountains and water jets','runes lighting up','machines: automatons, lifts','lever, plate, pushed block, secret door','sun mirrors, receptor lighting','traps','minecart']
for k,r in enumerate(T['Événements'][1:]):
    dom,lab,auj,st=r; ident='event_'+slug(lab)[:36]
    if lab=='Dirigeables, gondoles':
        add(ident,'Événements',slug(lab),'Aetheria/Machines',lab,'','','',var=0,dur='',statut='Non applicable',obs='Aucun dirigeable ni gondole dans le jeu ; la capitale se parcourt à pied et par escaliers.'); continue
    obs=f'Aujourd\'hui : {auj}.'+(' « Ascenseur aethérien » n\'est qu\'un bâtiment (tour) sans mécanisme : pas d\'ascenseur sonore.' if 'ascenseur' in lab else '')+(' Musique existante (musique v2) : à auditer, pas à remplacer.' if 'Fin du jeu' in lab else '')
    add(ident,'Événements',slug(lab),'Events/'+dom,lab,fiche(IDENTIFIANT=ident,SOURCE=lab,ACTION=lab,**{'EXCLUSIONS':'musique systématique, impact artificiellement puissant'}),f'{EEN[k]}: realistic, power scaled to the size of the event, layered (onset, body, tail), mono point source unless stated.',var=3,dur='0,3–4 s',dist=40,prio=5,trig='événement réel du monde (activité des PNJ, mécanisme, combat)',statut='Intégré' if auj.startswith('fait') else 'À générer',integ='Intégré (à auditer)' if auj.startswith('fait') else 'Non intégré',obs=obs)
# ——— 8. Profils de réverbération (moteur)
for prof in ['extérieur','petite maison','grande salle','palais','temple','grotte','crypte','tunnel','forge','sous l\'eau']:
    add('reverb_'+slug(prof),'Intégration','reverb','Data','profil de réverbération','','','',var=0,dur='',canaux='—',spat='moteur',dist=0,statut='À générer',obs='Paramètre du moteur (pas un fichier) : réverbération dynamique, aucune réverb longue dans les fichiers.')
COLSR=['Identifiant audio','Onglet','Référence Excel','Catégorie','Événement','Fiche FR (modèle du cahier)','Prompt de génération (EN)','Prompt négatif','Variations prévues','Durée','Format','Canaux','Volume de référence (dBFS)','Spatialisation','Distance max (blocs)','Priorité (1 = haute)','Déclencheur','Paramètres dynamiques','Fichiers associés','Licence et provenance','Statut de production','Statut d\'intégration','Statut de validation','Observations']
for r in R:
    if r[20] in ('Non applicable','Bloqué'): r[10]=''; r[11]=''; r[13]=''; r[14]=''; r[12]=''; r[15]=''; r[19]=''
json.dump([COLSR]+R,open('/tmp/sons/registre.json','w'),ensure_ascii=False)
import collections
print(len(R), collections.Counter(r[20] for r in R), collections.Counter(r[1] for r in R))
ids=[r[0] for r in R]; print('doublons', [k for k,v in collections.Counter(ids).items() if v>1][:10])
