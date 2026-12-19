import csv, re, json
import sys, os
TSV=sys.argv[1] if len(sys.argv)>1 else '/tmp/blocs.tsv'
r=list(csv.DictReader(open(TSV),delimiter='\t'))
# ——— les matières sonores : code → (famille, nom, ce qui la définit, sons à créer)
M = {}
def m(code, fam, nom, defn, sons): M[code]=(fam,nom,defn,sons)
P4="pas · coup d'outil · casse · pose"
m('herbe','Terrains','Herbe','Souple, étouffée, frottement de tiges ; un peu de terre dessous',P4)
m('terre','Terrains','Terre','Meuble, sourde, grains qui roulent',P4)
m('terre_seche','Terrains','Terre sèche / champ labouré','Sèche, craquelée, poussière ; le champ, plus meuble',P4+" · labour (houe)")
m('chemin','Terrains','Chemin de terre battue','Tassée, granuleuse, un peu de gravillon',P4)
m('humus','Terrains','Humus / mousse','Spongieux, humide, très étouffé (sol de forêt, mycélium, mousse luisante)',P4)
m('argile','Terrains','Argile','Collante, lourde, mate',P4)
m('sable','Terrains','Sable','Crissant, glisse, s\'écoule',P4+" · écoulement (chute)")
m('gravier','Terrains','Gravier / cailloux','Cailloux qui s\'entrechoquent, crissement sec',P4)
m('neige','Terrains','Neige','Crissement froid, compression feutrée',P4)
m('glace','Terrains','Glace','Dure, claquante, résonance aiguë ; craquement à la casse',P4+" · glissade · fissure")
m('pierre','Pierres','Pierre brute','Dure, sèche, résonance moyenne (pierre, moellons, pierre moussue)',P4)
m('roche_dure','Pierres','Roche dure (granite, basalte, obsidienne)','Très dure, dense, sonne grave et court ; l\'obsidienne, vitreuse',P4)
m('roche_tendre','Pierres','Roche tendre (calcaire, grès)','Tendre, poudreuse, s\'effrite ; résonance claire et sèche',P4)
m('ardoise','Pierres','Ardoise','Feuilletée, cassante, claquement mince',P4)
m('marbre','Pierres','Marbre / pierre polie','Lisse, dense, pas qui claquent et résonnent (salles), casse nette',P4)
m('dallage','Pierres','Dallage / pavés / pierre de taille','Dalles posées : pas francs, petit écho, joints',P4)
m('brique','Pierres','Brique','Terre cuite : sèche, creuse, plus claire que la pierre',P4)
m('tuiles','Pierres','Tuiles','Terre cuite mince sur un toit : tintement creux, cliquetis',P4)
m('platre','Pierres','Plâtre / enduit','Mat, poudreux, s\'émiette',P4)
m('minerai','Pierres','Minerai','Pierre + éclats métalliques dans le coup (cuivre, fer, étain, charbon)',P4+" · éclat du minerai")
m('cristal','Pierres','Cristal','Dur et chantant : tintement long, résonance de verre épais',P4+" · bourdonnement ambiant")
m('corail','Pierres','Corail','Poreux, creux, léger, craquant',P4)
m('os','Pierres','Os','Creux, sec, cliquetis',P4)
m('magma','Pierres','Magma','Roche chaude : grésillement, croûte qui craque',P4+" · grésillement")
m('fer','Métaux','Fer','Lourd, sonore, long tintement grave (bloc, canon, enclume, grilles, chaînes)',P4+" · tintement")
m('cuivre','Métaux','Cuivre / bronze / laiton','Plus chaud et plus clair que le fer, résonance longue',P4)
m('or','Métaux','Or','Doux, mat pour un métal, résonance courte et riche',P4)
m('alliage','Métaux','Alliage aethérien','Métal léger et chantant, harmonique haute, un souffle d\'éther',P4+" · bourdonnement")
m('cloche','Métaux','Cloche','Bronze accordé : un vrai coup de cloche',"frapper (sonner) · casse · pose")
m('rondin','Bois','Rondin / tronc','Bois plein, sourd, fibreux ; écorce qui crisse',P4+" · abattage")
m('branche','Bois','Branche / brindilles','Bois mince, sec, qui craque',P4+" · craquement sous le pied")
m('bois_creux','Bois','Bois creux (tonneau, caisse, tronc creux, ruche)','Résonne comme une caisse : grave et creux',P4)
m('plancher','Bois','Planches / parquet','Planches clouées : pas qui résonnent un peu et grincent',P4+" · grincement")
m('charpente','Bois','Charpente / colombage','Grosses poutres, très sourdes ; torchis',P4)
m('bardeaux','Bois','Bardeaux','Petites planchettes sur un toit : claquement sec',P4)
m('meuble','Bois','Meuble de bois','Meuble creux : coup creux, frottement en le posant',P4+" · s'asseoir (chaise, banc)")
m('porte','Bois','Porte','Battant lourd',"ouvrir · fermer · coup · casse · pose (fait)")
m('trappe','Bois','Trappe / volet','Battant léger',"ouvrir · fermer · coup · casse · pose")
m('cloture','Bois','Clôture / portillon / balustrade','Barreaux minces',P4+" · ouvrir/fermer (portillon)")
m('echelle','Bois','Échelle','Barreaux',"monter · descendre · casse · pose")
m('coffre','Bois','Coffre','Caisse cerclée',"ouvrir · fermer (fait) · coup · casse · pose")
m('livres','Bois','Livres / bibliothèque','Papier et carton : frottement, pages',P4+" · feuilleter")
m('paille','Végétaux','Paille / chaume / foin','Sec, bruissant, très léger',P4)
m('feuilles','Végétaux','Feuilles','Froissement',"traverser · coup · casse · pose · bruissement au vent")
m('aiguilles','Végétaux','Aiguilles de résineux','Froissement plus sec et piquant',"traverser · coup · casse · pose")
m('herbes_hautes','Végétaux','Herbes hautes / buissons','Tiges qui frottent',"traverser · casse · pose")
m('fleurs','Végétaux','Fleurs','Tiges tendres, presque rien',"traverser · cueillir · pose")
m('fougere','Végétaux','Fougères','Frondes qui frôlent',"traverser · casse · pose")
m('champignon','Végétaux','Champignon','Spongieux, mou, humide',P4)
m('cactus','Végétaux','Cactus','Charnu, piquant, juteux à la casse',"coup · casse · pose · piqûre")
m('lianes','Végétaux','Lianes / racines','Fibreux, élastique',"grimper · casse · pose")
m('algues','Végétaux','Algues','Sous l\'eau : glissant, mou',"traverser · casse · pose")
m('cultures','Végétaux','Cultures (blé, carottes, pommes de terre)','Tiges, terre qu\'on arrache',"planter · récolter · casse")
m('feuilles_mortes','Végétaux','Feuilles mortes / pétales','Craquant sec sous le pied',"pas · casse · pose")
m('nenuphar','Végétaux','Nénuphar','Sur l\'eau : clapot',"pas · casse · pose")
m('pousse','Végétaux','Jeune pousse','Terre qu\'on tasse',"planter · casse")
m('laine','Tissus','Laine / tissu / tapis / fourrure','Très étouffé, doux',P4+" · lit : se coucher")
m('toile','Tissus','Toile tendue (voile, auvent, bannière, drapeau)','Claque au vent',"coup · casse · pose · claquement au vent")
m('corde','Tissus','Corde / filet','Fibres, frottement',"coup · casse · pose")
m('verre','Verre','Verre / vitrail / verrière','Tintement aigu ; éclats à la casse',"pas (sur verrière) · coup · casse (éclats) · pose")
m('ceramique','Verre','Céramique (amphore, pot, urne)','Terre cuite creuse : tintement mat',"coup · casse (tessons) · pose")
m('eau','Liquides','Eau','',"nager · plonger · éclabousser · remplir le seau · verser · écoulement · source")
m('lave','Liquides','Lave','',"bouillonnement · éclaboussure de feu · grésillement au contact de l'eau · se brûler")
m('feu','Feu et lumière','Feu (feu de camp, brasero, foyer, four allumé)','',"allumer · crépiter (boucle) · éteindre · cuisson")
m('torche','Feu et lumière','Torche','',"poser (souffle de flamme) · crépitement faible · éteindre")
m('lanterne','Feu et lumière','Lanterne','Métal et verre',"coup · casse · pose · grincement de chaîne")
m('bougie','Feu et lumière','Bougie / chandelier','',"allumer · souffler · casse · pose")
m('levier','Mécanismes','Levier','',"basculer · casse · pose")
m('plaque','Mécanismes','Plaque de pression','',"enfoncer · relâcher · casse · pose")
m('bloc_pousse','Mécanismes','Bloc à pousser','Pierre lourde qui frotte',"pousser (raclement) · buter")
m('piege','Mécanismes','Piège (fléchettes, pics)','',"déclenchement · tir · pics qui sortent")
m('rail','Mécanismes','Rail / wagonnet','',"rouler · freiner · pose")
m('miroir','Mécanismes','Miroir solaire / récepteur','Bronze et verre',"tourner · s'allumer (récepteur) · coup · casse")
m('horloge','Mécanismes','Horloge','',"tic-tac (boucle) · sonner l'heure · casse")
m('atelier','Ateliers','Atelier (établi, four, enclume, métier, rouet…)','Chaque atelier a son bruit de travail',"travailler (boucle propre à l'atelier) · coup · casse · pose")
m('aether','Aethéria','Pierre d\'éther (marbre bleu, runes, veines)','Marbre qui chante doucement',P4+" · bourdonnement des runes")
m('lumiere','Aethéria','Rayon de lumière','',"bourdonnement")
m('toile_araignee','Divers','Toile d\'araignée','Collant',"traverser (s'y prendre) · casse")
m('coquillage','Divers','Coquillage','',"ramasser · casse")
m('nourriture','Divers','Nourriture posée (fromage, pain…)','',"casse · pose")
m('statue','Divers','Statue / sculpture / tombe','Grosse pierre travaillée',P4)
m('autel','Divers','Autel / idole','Pierre sacrée',P4+" · activer")
m('meca_bois','Divers','Gros objet de bois (charrette, gouvernail, rames, ancre)','',P4)

def classe(b, x):
    n=b; t=x['matiere']; mo=x['modele']; c=x['cat']
    has=lambda *k: any(re.search(k_, n) for k_ in k)
    if n=='flagstone': return 'dallage'
    if n=='timber_cross' or '_post' in n: return 'charpente'
    if n=='grave_cross': return 'meuble'
    if n=='drainpipe': return 'fer'
    if n.startswith('dripstone'): return 'roche_tendre'
    if x['forme']=='Door' or n=='door': return 'porte'
    if x['forme'] in ('Trapdoor','Shutter') or has(r'^trapdoor',r'^shutter'): return 'trappe'
    if x['forme']=='Ladder' or n=='ladder': return 'echelle'
    if 'chest' in n: return 'coffre'
    if has(r'^water'): return 'eau'
    if has(r'^lava'): return 'lave'
    if n=='magma': return 'magma'
    if has('snow'): return 'neige'
    if has(r'^ice',r'icicle'): return 'glace'
    if has('cobweb'): return 'toile_araignee'
    if has('^shell'): return 'coquillage'
    if has('cheese','bread_basket'): return 'nourriture'
    if has('bell$'): return 'cloche'
    if has('wall_clock','clock_face'): return 'horloge'
    if has('^lever'): return 'levier'
    if has('pressure_plate'): return 'plaque'
    if has('push_block'): return 'bloc_pousse'
    if has('dart_trap','spikes'): return 'piege'
    if has('^rail','minecart'): return 'rail'
    if has('^sun_'): return 'miroir'
    if has('light_beam'): return 'lumiere'
    if has('campfire','brazier','fireplace','long_hearth','furnace'): return 'feu' if 'furnace' not in n else 'atelier'
    if has('^torch'): return 'torche'
    if has('lantern','sconce'): return 'lanterne'
    if has('candle','candelabra','chandelier'): return 'bougie'
    if has('workbench','anvil','loom','spinning_wheel','grindstone','tanning_vat','lime_vat','mason_bench','chopping_block','cauldron'): return 'atelier'
    if has('altar','gold_idol'): return 'autel'
    if has('statue','gravestone','tomb_','cross$','grave_cross','column_','corbel','lintel','stone_arch','wall_relief','cairn','balustrade_stone','chimney_pot','drainpipe','funeral_urn'): return 'statue' if not has('funeral_urn','chimney_pot') else 'ceramique'
    if has('amphora','flower_pot','potted_fern','bottles','glow_jar'): return 'ceramique' if not has('bottles','glow_jar') else 'verre'
    if has('glass','verriere','window'): return 'verre'
    if has('bone','ossuary'): return 'os'
    if has('crystal'): return 'cristal'
    if has('coral'): return 'corail' if 'block' in n else 'algues'
    if has('_ore$','coal_heap'): return 'minerai'
    if has('aether_alloy'): return 'alliage'
    if has('aether_gold','gold_patina'): return 'or'
    if has('aether_marble','aether_blue','aether_rune','aether_vein','aether_carved'): return 'aether'
    if has('bronze','brass','copper'): return 'cuivre'
    if has('iron','cannon','chain','anchor','tray_table'): return 'fer' if n!='anchor' else 'meca_bois'
    if has('wool','carpet','rug','bedroll','^bed','fur_bench','pouf','curtain','hides','sedari'): return 'laine'
    if has('banner','awning','flag','pennant','^sail'): return 'toile'
    if has('rope','net','creel'): return 'corde'
    if has('book'): return 'livres'
    if has('hay','thatch'): return 'paille'
    if has('cactus'): return 'cactus'
    if has('mushroom','glowcap','fungus'): return 'champignon'
    if has('vine','liana','roots'): return 'lianes'
    if has('kelp','seagrass'): return 'algues'
    if has('wheat','carrot','potato'): return 'cultures'
    if has('fallen_leaves','petals'): return 'feuilles_mortes'
    if has('lily'): return 'nenuphar'
    if has('sapling'): return 'pousse'
    if has('spruce_leaves'): return 'aiguilles'
    if has('leaves'): return 'feuilles'
    if has('fern'): return 'fougere'
    if has('daisy','lupine','flower','gentian','edelweiss','heather','cotton'): return 'fleurs'
    if has('tall_grass','frost_grass','feather','sagebrush','dead_bush','blueberry','rowan','marram','twigs'): return 'herbes_hautes' if 'twigs' not in n else 'branche'
    if has('pebbles'): return 'gravier'
    if has('pinecone'): return 'branche'
    if has('branch'): return 'branche'
    if has('hollow','barrel','crate','beehive','bucket','fish_crate','trough','sack'): return 'bois_creux'
    if has('_log','log_pile'): return 'rondin'
    if has('door'): return 'porte'
    if has('fence','gate','balustrade_wood','lattice','mashrabiya','rope_rail','iron_railing'): return 'cloture'
    if has('cart','ship_wheel','oars','boat_bench','buoy','mooring','signpost','hanging_sign','grave_cross','weapon_rack','tool_rack','round_shield','antlers','fish_rack','sawhorse'): return 'meca_bois' if has('cart','ship_wheel','oars','buoy','mooring') else 'meuble'
    if has('shingles'): return 'bardeaux'
    if has('timber','beam','wattle'): return 'charpente'
    if has('planks','parquet','boards','bookshelf'): return 'plancher' if 'bookshelf' not in n else 'livres'
    if mo and c=='wood': return 'meuble'
    if has('^grass','steppe_grass','moor_grass','turf'): return 'herbe'
    if has('dry_earth','farmland'): return 'terre_seche'
    if has('path'): return 'chemin'
    if has('forest_soil','mycelium','glow_moss'): return 'humus'
    if has('clay_bricks','bricks'): return 'brique'
    if has('clay'): return 'argile'
    if has('^dirt'): return 'terre'
    if has('sand') and not has('sandstone'): return 'sable'
    if has('gravel'): return 'gravier'
    if has('roof_tiles','terracotta'): return 'tuiles'
    if has('slate'): return 'ardoise'
    if has('plaster','painted'): return 'platre'
    if has('marble','polished','checker','night_stone','star_','brass_dark','clock'): return 'marbre'
    if has('flagstone','setts','ashlar','masonry','crumbling','chiseled'): return 'dallage'
    if has('granite','basalt','obsidian','abyss'): return 'roche_dure'
    if has('limestone','sandstone','flowstone'): return 'roche_tendre'
    if has('stone','cobble','boulder','rubble','fieldstone','cracked_wall','lichen'): return 'pierre'
    if c=='wood': return 'meuble'
    return 'pierre'

bases={}
for x in r: bases.setdefault(x['base'],[]).append(x)
lignes=[]
for b,v in sorted(bases.items()):
    x=v[0]; k=classe(b,x); x['proposee']=k
    for y in v: y['proposee']=k
    formes=sorted(set(y['forme'] for y in v if y['forme'])); ess=sorted(set(y['essence'] for y in v if y['essence']!='chêne'))
    lib=next((y['libelle'] for y in v if y['libelle']), '')
    lignes.append(dict(base=b, libelle=lib, variantes=len(v), formes=', '.join(formes), essences=', '.join(ess), cat=x['cat'], durete=x['durete'], texture=x['matiere'] or ('modèle '+x['modele']), actuel=x['son_actuel'], code=k, matiere=M[k][1], sons=M[k][3]))
os.makedirs('/tmp/sons',exist_ok=True)
json.dump(dict(M=M, bases=lignes, tous=[{k:y[k] for k in ('id','nom','base','forme','essence','cat','durete','son_actuel','proposee')} for y in r]), open('/tmp/sons/blocs.json','w'), ensure_ascii=False)
import collections; cnt=collections.Counter(l['code'] for l in lignes); print(len(lignes),'bases ;', len(cnt),'matières utilisées ; inutilisées :', [k for k in M if k not in cnt])
print(cnt.most_common(12))

# Table du moteur : chaque bloc → sa matière sonore (recherche dichotomique sur le nom)
if len(sys.argv)>2:
    paires=sorted((x['nom'],x['proposee']) for x in r)
    codes=sorted(M)
    with open(sys.argv[2],'w') as f:
        f.write('//! Généré par engine/tools/sons/matieres.py : la matière sonore de chaque bloc (voir l\'inventaire des sons). Ne pas modifier à la main.\n')
        f.write('pub const MATIERES: [&str; %d] = [%s];\n' % (len(codes), ', '.join('"%s"' % c for c in codes)))
        f.write('pub static BLOCS: [(&str, u8); %d] = [\n' % len(paires))
        for n,c in paires: f.write('    ("%s", %d),\n' % (n, codes.index(c)))
        f.write('];\n')
    print('écrit', sys.argv[2], len(paires))
