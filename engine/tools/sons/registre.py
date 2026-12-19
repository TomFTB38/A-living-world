import json, sys, re
sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__))); from params import P
d=json.load(open('/tmp/sons/blocs.json')); M=d['M']; T=json.load(open('/tmp/sons/tables.json'))
R=[]  # registre
PROTO={'herbe','pierre','plancher','fer','aether','wolf','golem','foret_temperee_jour','telekinesie'}
def slug(s):
    s=s.lower(); 
    for a,b in [('é','e'),('è','e'),('ê','e'),('à','a'),('â','a'),('ô','o'),('î','i'),('ï','i'),('ç','c'),('û','u'),('œ','oe'),("'",'_'),(' ','_'),('-','_'),('/','_'),('(',''),(')',''),(',',''),('…',''),(':','')]: s=s.replace(a,b)
    return re.sub('_+','_',s).strip('_')
NEG='music, melody, voice, speech, 8-bit, chiptune, cartoon, synth beep, laser, heavy reverb, distortion, clipping, background noise, hum'
def add(id_, onglet, ref, cat, ev, fr, en, neg=NEG, var=5, dur='0,3 s', canaux='mono', vol=-18, spat='3D', dist=16, prio=6, trig='', dyn='hauteur ±4 %, volume ±10 %, pas de répétition immédiate', statut='À générer', integ='Non intégré', valid='Non validé', obs='', fichiers='', lic='À produire (synthèse ou génération ; licence à consigner)'):
    if id_ in {r[0] for r in R[-400:]}: return
    if any(p in id_ for p in ('mat_herbe_','mat_pierre_','mat_plancher_','mat_fer_','mat_aether_','creature_wolf_','creature_golem_','amb_foret_temperee_jour','power_ether_telekinesis')) and statut=='À générer': obs=(obs+' ' if obs else '')+'Prototype phase 1.'; prio=min(prio,6)
    R.append([id_, onglet, ref, cat, ev, fr, en, neg, var, dur, 'WAV PCM 48 kHz 24 bits (maître) ; banque 32 kHz 16 bits (jeu)' if canaux=='mono' else 'WAV 48 kHz 24 bits (maître) ; boucle stéréo', canaux, vol, spat, dist, prio, trig, dyn, fichiers, lic, statut, integ, valid, obs])
def fiche(**k):
    o=['IDENTIFIANT','SOURCE','ACTION','MATIÈRE','MASSE ET ÉCHELLE','INTENSITÉ','DESCRIPTION ACOUSTIQUE','ATTAQUE','CORPS DU SON','RÉSONANCE','DÉCROISSANCE','DURÉE','PERSPECTIVE','VARIATIONS','FORMAT','EXCLUSIONS']
    return '\n'.join(f'{x} : {k[x]}' for x in o if x in k)
masse_fr=['','très légère (quelques grammes)','légère (moins d\'un kilo)','moyenne (quelques kilos)','lourde (dizaines de kilos)','massive (bloc d\'un mètre cube)']
mass_en=['','tiny','light','medium','heavy','massive']
dur_fr=['','très tendre','tendre','moyenne','dure','très dure']
# ——— 1. Matières
EVM={'pas':[('step_walk','marche',12,'un pied botté qui se pose en marchant','a single footstep, walking pace, boot on',0.6),('step_run','course',8,'un pied qui frappe en courant','a single running footstep, boot striking',1.0),('step_crouch','déplacement accroupi',6,'un pied qui se pose avec précaution','a careful sneaking footstep, light boot on',0.35),('land','réception de saut',4,'les deux pieds qui retombent après un saut','both feet landing after a jump on',1.2)],
'coup d\'outil':[('hit','coup d\'outil',8,'un outil qui frappe le bloc (la couche de l\'outil est ajoutée à part)','a tool striking (tool layer added separately) the surface of',0.9)],
'coup':[('hit','coup',8,'un coup porté au bloc','a blow struck against',0.9)],
'casse':[('break','casse',5,'le bloc qui cède : impact, rupture, fragments, décroissance','the block giving way: initial impact, main rupture, falling fragments, decay of',1.0)],
'pose':[('place','pose',5,'le bloc posé contre ses voisins, court et satisfaisant','a short satisfying placement of',0.7)]}
for code,(fam,nom,defn,sons) in sorted(M.items()):
    src,ma,du,tfr,ten,rfr,ren,dec=P[code]; n_b=sum(1 for b in d['bases'] if b['code']==code); n_v=sum(1 for x in d['tous'] if x['proposee']==code)
    auj=[r for r in T['Matières sonores'][1:] if r[2]==code][0][7]
    toks=[t.strip() for t in sons.split('·')]
    for t in toks:
        t0=re.sub(r'\s*\(.*\)','',t).strip()
        evs=EVM.get(t0) or [(slug(t0)[:24],t0,4,t0,slug(t0).replace('_',' '),0.8)]
        for (e,lab,var,afr,aen,k) in evs:
            ident=f'mat_{code}_{e}'; durs=max(0.08,round(dec*k*(1.3 if e=='break' else 1),2))
            fr=fiche(IDENTIFIANT=ident,SOURCE=src.replace('a ','',1) if False else f'{nom} ({defn.lower()})',ACTION=afr,**{'MATIÈRE':nom,'MASSE ET ÉCHELLE':masse_fr[ma],'INTENSITÉ':{'step_crouch':'faible','land':'forte','break':'forte','step_run':'moyenne à forte'}.get(e,'moyenne'),'DESCRIPTION ACOUSTIQUE':tfr,'ATTAQUE':'nette' if du>=4 else 'douce','CORPS DU SON':tfr,'RÉSONANCE':rfr,'DÉCROISSANCE':f'{dec:.2f} s'.replace('.',','),'DURÉE':f'{durs} s'.replace('.',','),'PERSPECTIVE':'proche, à hauteur d\'oreille du joueur (1 à 2 m), sèche, sans réverbération' ,'VARIATIONS':f'{var} fichiers indépendants','FORMAT':'WAV 48 kHz 24 bits mono','EXCLUSIONS':'musique, réverbération longue, saturation, son 8-bit ou cartoon'})
            en=f'{aen} {src}. {ten[0].upper()+ten[1:]}. Resonance: {ren}. Mass: {mass_en[ma]}, hardness {du}/5. Close-miked mono, dry, no room reverb, {durs} seconds, one isolated hit per file, natural and realistic.'
            add(ident,'Matières sonores',code,fam,lab,fr,en,var=var,dur=f'{durs} s'.replace('.',','),vol=-24+ma*2+(4 if e in('break','land') else 0)-(6 if e=='step_crouch' else 0),dist=8+ma*4+(8 if e=='break' else 0),prio=4 if e.startswith('step') or e=='land' else 6,
                trig={'step_walk':'contact réel du pied au sol (pas en l\'air), matière du bloc sous le pied','step_run':'contact du pied en course','step_crouch':'pas accroupi','land':'retour au sol après une chute ou un saut','hit':'chaque coup de minage (toutes les 0,3 s)','break':'bloc détruit','place':'bloc posé'}.get(e,'interaction avec le bloc'),
                dyn='forme du bloc : dalle plus légère, colonne plus massive, escalier plus compact ; essence du bois : légère variation de hauteur ; outil : couche de l\'outil (matrice) ; hauteur ±4 %, volume ±10 %' if e in ('hit','break','place') else 'vitesse du joueur, armure portée (couche de frottement), hauteur ±4 %, volume ±10 %',
                obs=f'{n_b} blocs de base, {n_v} variantes. Aujourd\'hui : {auj or "aucun"}.', statut='À générer')
# couches d'outils (matrice mutualisée)
for tool,tfr,ten in [('main','main nue','bare hand'),('pierre','outil en pierre','stone tool head'),('silex','outil en silex','flint tool head'),('cuivre','outil en cuivre','copper tool head'),('bronze','outil en bronze','bronze tool head'),('fer','outil en fer','iron tool head'),('acier','outil en acier','steel tool head'),('maitre','outil de maître','master-forged steel tool'),('ether','outil d\'Éther','aether-forged tool with faint shimmer')]:
    for kind,kfr,ken in [('pioche','pioche','pickaxe'),('hache','hache','axe'),('pelle','pelle','shovel'),('marteau','marteau','hammer')]:
        if tool=='main' and kind!='pioche': continue
        ident=f'tool_{kind}_{tool}_layer' if tool!='main' else 'tool_main_layer'
        add(ident,'Matières sonores','(matrice outil × matière)','Couche d\'outil',f'contact de {kfr if tool!="main" else "la main"}',fiche(IDENTIFIANT=ident,SOURCE=f'{kfr} – {tfr}',ACTION='la tête de l\'outil au contact, sans la matière frappée',**{'INTENSITÉ':'moyenne','DURÉE':'0,08 à 0,15 s','PERSPECTIVE':'proche','VARIATIONS':'4','EXCLUSIONS':'son de la matière frappée (couche séparée)'}),f'Only the tool-side transient of a {ten} {ken if tool!="main" else ""} striking a surface, no surface material sound, very short 0.1 s, dry mono, 4 variations.',var=4,dur='0,1 s',prio=6,trig='superposée au coup sur la matière, selon l\'outil tenu',obs='Mutualisée : une couche par outil, combinée aux 83 matières plutôt que 83 × 30 fichiers.')
# ——— 2. Blocs : association
for b in T['Blocs'][1:]:
    pass
exec(open('/home/claude/sons/registre2.py').read())
