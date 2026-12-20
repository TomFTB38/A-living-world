"""Phase 3, suite : armures, couches d'outils, survie (manger, boire, se soigner, dormir, s'asseoir, être touché selon la cause),
élevage, pêche, interface (papier, cuir, bois, petits tintements ; plus de bip). Un tirage par jeu de sons."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from synth import *
import proto_materiaux as P
from proto_materiaux import SOFT, STONE, ROCK, GRAV, SAND, WOOD, WOODL, KNOCK, METAL, CRACK, CHOP, LEAF, PLANK
from proto_combat import add, pick, air, slap, thud, plate, cristal, BLADE, WHOOSH, PUFF
SPLASH=recs('splash'); HURT=recs('hurt'); CLUNK=recs('clunk'); LATCH=recs('latch')
def tissu(d=0.25,amp=1.0,pitch=(0.45,0.6),cnt=8): n=int(d*SR)+int(0.1*SR); return lp(grains(LEAF,n,cnt,(0.02,0.06),0.3*amp,spread=d,pitch=pitch),3500)
def cuir(d=0.3,amp=1.0):   # le cuir qui se plie : de petits craquements serrés, sourds
    n=int(d*SR); return lp(P.creak(d,rng.uniform(250,400)),2500)*0.4*amp+pad(tissu(d,0.5),n)[:n]
def mailles(d=0.3,amp=1.0,cnt=14): n=int(d*SR)+int(0.1*SR); return lp(grains(hp(pick(METAL),2500),n,cnt,(0.004,0.015),0.25*amp,spread=d,pitch=(1.6,2.2)),9000)
def plaques(d=0.3,amp=1.0):
    n=int(d*SR)+int(0.3*SR); o=np.zeros(n)
    for _ in range(rng.integers(2,4)): o=mix(n,(o,0,1),(plate(rng.uniform(500,700),0.12,0.4),rng.uniform(0,d),amp),(lp(resample(pick(METAL),rng.uniform(1.1,1.3)),5000)*0.2,rng.uniform(0,d),amp))
    return o
def chitine(d=0.3,amp=1.0): n=int(d*SR)+int(0.1*SR); return lp(grains(hp(pick(KNOCK),800),n,6,(0.008,0.02),0.3*amp,spread=d,pitch=(1.4,1.8)),7000)
def ether_arm(d=0.3,amp=1.0): return add(tissu(d,0.6),cristal(rng.choice([987.8,1174.7]),0.4)*0.08*amp)
ARM={'tissu':lambda d,a: tissu(d,a),'cuir':cuir,'fourrure':lambda d,a: lp(tissu(d,a*1.2,(0.35,0.45),10),2000),'mailles':mailles,'plaques':lambda d,a: add(plaques(d,a),mailles(d,a*0.5,6)),'chitine':chitine,'ether':ether_arm}
def equiper(m):
    n=int(0.8*SR); return mix(n,(ARM[m](0.35,1.0),0,1),(tissu(0.3,0.6),0.05,1),(lp(pick(SOFT),600)*0.3,0.25,1) if m in ('plaques','mailles') else (np.zeros(10),0,0))
def bouge(m): return ARM[m](rng.uniform(0.18,0.26),0.7)
# ——— couches d'outils : la tête de l'outil au contact, sans la matière frappée
def outil(kind,mat):
    n=int(0.4*SR)
    if mat=='pierre': base=hp(resample(pick(STONE),rng.uniform(1.3,1.5)),900)*0.5; ring=np.zeros(10)
    elif mat=='bronze': base=hp(resample(pick(METAL),rng.uniform(0.9,1.0)),1200)*0.35; ring=plate(rng.uniform(900,1100),0.12,0.15)
    elif mat=='fer': base=hp(resample(pick(METAL),rng.uniform(1.0,1.1)),1500)*0.35; ring=plate(rng.uniform(1300,1600),0.1,0.12)
    else: base=hp(resample(pick(METAL),rng.uniform(1.05,1.15)),1500)*0.3; ring=cristal(rng.choice([1568.0,1760.0]),0.3)*0.1
    manche=lp(resample(pick(WOOD),rng.uniform(1.2,1.4)),2500)*(0.35 if kind in ('pioche','hache','marteau') else 0.2)   # le manche de bois qui encaisse
    if kind=='pelle': base=lp(base,4000)*0.8
    return mix(n,(base,0,1),(ring,0,1),(manche,0.002,1))
# ——— survie
def croquer():
    n=int(1.1*SR); o=mix(n,(hp(resample(pick(CHOP),rng.uniform(1.8,2.1)),1500),0,0.35),(lp(grains(pick(CRACK),n,5,(0.01,0.03),0.2,spread=0.05,pitch=(1.5,2.0)),6000),0,1))
    for t in [0.32,0.58,0.82][:rng.integers(2,4)]: o=mix(n,(o,0,1),(lp(grains(pick(CRACK),n,3,(0.01,0.025),0.12,spread=0.06,pitch=(1.3,1.7)),3500),t,1),(lp(pick(SOFT),500)*0.15,t,1))
    return o
def mastiquer():
    n=int(1.1*SR); o=np.zeros(n)
    for t in [0.05,0.3,0.55,0.8][:rng.integers(3,5)]:
        m=int(0.12*SR); x=formant(rng.standard_normal(m),[rng.uniform(400,700)],[300],[1])*np.sin(np.pi*np.linspace(0,1,m))**2*0.3
        o=mix(n,(o,0,1),(x,t,1),(lp(pick(SOFT),400)*0.12,t,1))
    return o
def gorgees():
    n=int(1.3*SR); o=np.zeros(n)
    for i,t in enumerate([0.05,0.42,0.8][:rng.integers(2,4)]):
        m=int(0.16*SR); f=interp_curve([(0,rng.uniform(380,450)),(0.16,rng.uniform(250,300))],m); g=np.sin(2*np.pi*np.cumsum(f)/SR)*np.sin(np.pi*np.linspace(0,1,m))**3   # le « glou » : une bulle qui descend
        o=mix(n,(o,0,1),(lp(g,1500)*0.4,t,1),(lp(formant(rng.standard_normal(m),[600],[400],[1]),2000)*np.sin(np.pi*np.linspace(0,1,m))*0.2,t,1))
    return o
def remplir():
    n=int(1.4*SR); o=lp(resample(pick(SPLASH),0.8),3000)*0.4
    for _ in range(9):
        m=int(0.07*SR); f=interp_curve([(0,rng.uniform(300,600)),(0.07,rng.uniform(700,1100))],m); o=mix(n,(o,0,1),(np.sin(2*np.pi*np.cumsum(f)/SR)*np.sin(np.pi*np.linspace(0,1,m))**2*0.25,rng.uniform(0.1,1.1),1))
    return o
def bandage():
    n=int(1.2*SR); o=mix(n,(tissu(0.5,1.0,(0.6,0.8),10),0,1),(lp(bp(rng.standard_normal(int(0.25*SR)),800,4000),5000)*np.sin(np.pi*np.linspace(0,1,int(0.25*SR)))*0.15,0.55,1))   # le tissu qu'on enroule, puis qu'on serre
    return mix(n,(o,0,1),(tissu(0.2,0.8,(0.7,0.9),6),0.85,1))
def coucher(): n=int(1.6*SR); return mix(n,(tissu(0.7,1.2,(0.4,0.55),14),0,1),(lp(pick(SOFT),400)*0.5,0.4,1),(P.creak(0.3,rng.uniform(140,220))*0.12,0.5,1))
def asseoir(): n=int(1.0*SR); return mix(n,(lp(pick(SOFT),500)*0.6,0.08,1),(tissu(0.3,0.7),0,1),(P.creak(rng.uniform(0.15,0.25),rng.uniform(200,320))*0.18,0.12,1))
def touche(cause):
    n=int(1.0*SR); grunt=lp(resample(pick(HURT),rng.uniform(0.92,1.05)),5000)*0.55
    if cause=='coup': hit=mix(n,(lp(pick(SOFT),380),0,0.9),(thud(150),0,0.7))
    elif cause=='lame': hit=mix(n,(hp(slap(0.04,(2500,7000)),2000),0,0.5),(lp(pick(SOFT),400),0,0.6),(slap(0.03),0,0.5))
    elif cause=='morsure': hit=mix(n,(hp(burst(0.006,8000),2000),0,0.6),(lp(pick(SOFT),400),0.01,0.7),(slap(0.04,(400,1800)),0.01,0.6),(tissu(0.15,0.8),0.0,1))
    elif cause=='chute': hit=mix(n,(thud(120,0.08),0,1.0),(lp(pick(SOFT),300),0,0.9),(grains(pick(GRAV),n,6,(0.01,0.04),0.15,spread=0.1),0,1),(tissu(0.2,0.8),0,1))
    elif cause=='brulure': m=int(0.6*SR); hit=hp(rng.standard_normal(m),2500)*np.exp(-np.linspace(0,4,m))*(1+0.6*(rng.random(m)>0.97))*0.25   # le grésillement
    else: m=int(0.7*SR); hit=sum(mix(m,(np.sin(2*np.pi*np.cumsum(interp_curve([(0,f),(0.08,f*1.6)],int(0.08*SR)))/SR)*np.sin(np.pi*np.linspace(0,1,int(0.08*SR)))*0.3,t,1)) for f,t in zip(rng.uniform(250,600,6),rng.uniform(0,0.5,6)))   # bulles : on se noie
    return mix(n,(hit,0,1),(grunt,0.03,1 if cause!='noyade' else 0.35))
# ——— élevage et pêche
def traire():
    n=int(1.4*SR); o=np.zeros(n)
    for t in [0.05,0.42,0.8,1.12]:   # deux jets alternés dans le seau de métal
        m=int(0.22*SR); x=lp(bp(rng.standard_normal(m),1500,5000),4500,4)*np.sin(np.pi*np.linspace(0,1,m))**0.7*0.25; ring=plate(rng.uniform(650,800),0.25,0.05)
        o=mix(n,(o,0,1),(x,t,1),(ring,t+0.02,1))
    return o
def tondre():
    n=int(1.2*SR); o=np.zeros(n)
    for t in [0.05,0.35,0.65,0.92]:
        o=mix(n,(o,0,1),(hp(resample(pick(METAL),rng.uniform(2.0,2.4)),3000)*0.3,t,1),(hp(burst(0.012,9000),3000)*0.4,t+0.02,1),(tissu(0.2,0.9,(0.35,0.5),8),t+0.03,1))   # les cisailles qui claquent, la laine qui tombe
    return o
def apprivoiser(): n=int(0.9*SR); return mix(n,(tissu(0.3,0.8,(0.5,0.7)),0,1),(lp(formant(rng.standard_normal(int(0.5*SR)),[500,1100],[250,350],[1,0.5]),2500)*np.sin(np.pi*np.linspace(0,1,int(0.5*SR)))*0.12,0.15,1))   # la main qui flatte, l'animal qui souffle
def seller(): n=int(1.4*SR); return mix(n,(cuir(0.5,1.2),0,1),(lp(pick(SOFT),500)*0.5,0.1,1),(hp(resample(pick(LATCH),rng.uniform(1.6,1.9)),1500)*0.4,0.75,1),(hp(resample(pick(METAL),2.2),3000)*0.15,0.9,1))   # la selle posée, la sangle, la boucle
def lancer(): n=int(1.4*SR); return mix(n,(air(0.45,1800,3800,3.0,0.6),0,1),(lp(resample(pick(SPLASH),rng.uniform(1.4,1.6)),3500)*0.35,0.75,1))
def ca_mord():
    n=int(0.8*SR); m=int(0.18*SR); f=interp_curve([(0,rng.uniform(500,700)),(0.18,rng.uniform(180,240))],m)
    bloop=np.sin(2*np.pi*np.cumsum(f)/SR)*np.sin(np.pi*np.linspace(0,1,m))**2*0.5   # le bouchon qui plonge
    return mix(n,(bloop,0,1),(lp(resample(pick(SPLASH),1.7),3000)*0.25,0.02,1))
def prise():
    n=int(1.6*SR); o=np.zeros(n)
    for i in range(10): o=mix(n,(o,0,1),(hp(burst(0.004,7000),2000)*0.12,0.02+i*0.045,1))   # le moulinet
    o=mix(n,(o,0,1),(lp(resample(pick(SPLASH),rng.uniform(1.0,1.2)),4000)*0.6,0.5,1))
    for t in [0.85,1.0,1.12,1.3]: o=mix(n,(o,0,1),(lp(slap(0.03,(300,1500)),3000)*0.35,t,1))   # le poisson qui frétille
    return o
def rate(): n=int(0.8*SR); return mix(n,(air(0.3,2200,1200,3.0,0.4),0,1),(lp(resample(pick(SPLASH),1.9),3000)*0.15,0.2,1))
# ——— interface : papier, cuir, bois, petits tintements ; court, peu fatigant
def ui_ramasser(): n=int(0.35*SR); return lp(mix(n,(tissu(0.12,0.8,(0.6,0.8),5),0,1),(lp(pick(SOFT),700)*0.3,0.02,1),(hp(resample(pick(KNOCK),2.0),1500)*0.12,0.03,1)),4500,4)   # l'objet glissé dans la besace
def tinte(notes,t60=0.5,gap=0.09,amp=0.3):
    n=int((gap*len(notes)+t60*1.5)*SR); o=np.zeros(n)
    for i,f in enumerate(notes): o=mix(n,(o,0,1),(cristal(f*rng.uniform(0.997,1.003),t60)*amp,i*gap,1))
    return o
def ui_notification(): return tinte([rng.choice([1318.5,1396.9]),rng.choice([1760.0,1975.5])],0.35,0.08,0.25)
def ui_niveau(): return mix(int(1.6*SR),(tinte([784.0,987.8,1174.7,1568.0],0.7,0.11,0.25),0,1),(tissu(0.2,0.4,(0.8,1.0),4),0,1))
def ui_competence(): return tinte([1046.5,1318.5,1568.0],0.55,0.09,0.25)
def ui_quete():   # une plume qui gratte le journal, puis deux notes douces
    n=int(1.4*SR); plume=lp(hp(grains(LEAF,n,10,(0.01,0.03),0.18,spread=0.35,pitch=(1.6,2.0)),3000),9000)
    return mix(n,(plume,0,1),(tinte([880.0,1318.5],0.6,0.13,0.22),0.4,1))
def ui_pieces():
    n=int(1.0*SR); o=np.zeros(n)
    for _ in range(rng.integers(4,7)): f=rng.uniform(2800,4200); o=mix(n,(o,0,1),(modal([f,f*1.47,f*2.1],[0.25,0.18,0.1],[1,0.5,0.3],0.4)*0.12,rng.uniform(0,0.4),1))
    return mix(n,(o,0,1),(lp(pick(SOFT),600)*0.25,0.05,1))
def ui_sac(ouvre=True): n=int(0.6*SR); return mix(n,(cuir(0.25,0.8),0,1),(tissu(0.2,0.6,(0.6,0.8),6),0.05 if ouvre else 0,1),(hp(resample(pick(LATCH),2.0),1500)*0.12,0.2 if ouvre else 0.0,1))
def ui_page(): n=int(0.5*SR); return lp(hp(grains(LEAF,n,8,(0.02,0.05),0.3,spread=0.15,pitch=(0.9,1.2)),1200),8000)
JEUX={}
for m in ARM: JEUX[f'arm_equiper_{m}']=(3,lambda m=m: equiper(m),-14)
for m in ['cuir','fourrure','mailles','plaques','chitine']: JEUX[f'arm_bouge_{m}']=(6,lambda m=m: bouge(m),-20)
for k in ['pioche','hache','pelle','marteau']:
    for m in ['pierre','bronze','fer','ether']: JEUX[f'outil_{k}_{m}']=(4,lambda k=k,m=m: outil(k,m),-16)
JEUX.update({'surv_manger_croquant':(4,croquer,-16),'surv_manger_mou':(4,mastiquer,-17),'surv_boire':(4,gorgees,-15),'surv_remplir':(3,remplir,-15),'surv_bandage':(3,bandage,-15),
 'surv_coucher':(3,coucher,-15),'surv_asseoir':(4,asseoir,-15)})
for c in ['coup','lame','morsure','chute','brulure','noyade']: JEUX[f'joueur_touche_{c}']=(4,lambda c=c: touche(c),-10)
JEUX.update({'elv_traire':(3,traire,-15),'elv_tondre':(3,tondre,-15),'elv_apprivoiser':(3,apprivoiser,-17),'elv_seller':(3,seller,-15),
 'peche_lancer':(4,lancer,-15),'peche_ca_mord':(4,ca_mord,-13),'peche_prise':(3,prise,-14),'peche_rate':(3,rate,-17),
 'ui_ramasser':(5,ui_ramasser,-18),'ui_notification':(4,ui_notification,-20),'ui_niveau':(2,ui_niveau,-16),'ui_competence':(2,ui_competence,-17),'ui_quete':(2,ui_quete,-17),
 'ui_pieces':(4,ui_pieces,-17),'ui_sac_ouvrir':(3,lambda: ui_sac(True),-20),'ui_sac_fermer':(3,lambda: ui_sac(False),-20),'ui_page':(4,ui_page,-21)})
def main(seulement=None):
    files=[]
    for name,(cnt,f,lvl) in JEUX.items():
        if seulement and name not in seulement: continue
        rng.bit_generator.state=np.random.default_rng(11000+sum(map(ord,name))).bit_generator.state
        for i in range(cnt): files.append(save(f'{name}_{i+1:02d}',f(),lvl))
    print(len(files),'fichiers,',len(JEUX),'jeux')
if __name__=='__main__': main()
