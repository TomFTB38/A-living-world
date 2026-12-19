import sys, glob, subprocess, numpy as np, os
sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__))); from synth import SR
P='/home/claude/sons/proto'; O='/home/claude/sons/ecoute'; os.makedirs(O,exist_ok=True)
def rd(f):
    ch=2 if '/amb/' in f else 1
    x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',f,'-ac','2','-f','f32le','-'],capture_output=True).stdout,np.float32).reshape(-1,2).T.astype(np.float64); return x
def seq(items,total=None):
    """items : (fichier, instant en s, gain)"""
    end=max(t+rd(f).shape[1]/SR for f,t,g in items)+0.3; n=int((total or end)*SR); o=np.zeros((2,n))
    for f,t,g in items:
        x=rd(f); i=int(t*SR); m=min(x.shape[1],n-i)
        if m>0: o[:,i:i+m]+=x[:,:m]*g
    return o
def mp3(name,x):
    x=x/np.abs(x).max()*10**(-3/20)  # écoute : chaque extrait monté à −3 dB crête, les niveaux entre sons restent ceux des fiches
    x=np.clip(x,-1,1).T.astype(np.float32); subprocess.run(['ffmpeg','-v','error','-y','-f','f32le','-ar',str(SR),'-ac','2','-i','-','-c:a','libmp3lame','-b:a','192k',f'{O}/{name}.mp3'],input=x.tobytes(),check=True)
F=lambda pat: sorted(glob.glob(f'{P}/**/{pat}',recursive=True))
# 1. matières : marche, course, accroupi, saut, coups, casse, pose
it=[]; t=0.5
for mat in ['herbe','pierre','plancher','fer','aether']:
    for k,f in enumerate(F(f'mat_{mat}_step_walk_*')[:8]): it.append((f,t+k*0.52,1))
    t+=8*0.52+0.3
    for k,f in enumerate(F(f'mat_{mat}_step_run_*')[:6]): it.append((f,t+k*0.32,1))
    t+=6*0.32+0.4
    for k,f in enumerate(F(f'mat_{mat}_step_crouch_*')[:4]): it.append((f,t+k*0.8,1))
    t+=4*0.8+0.2; it.append((F(f'mat_{mat}_land_*')[0],t,1)); t+=1.0
    for k,f in enumerate(F(f'mat_{mat}_hit_*')[:4]): it.append((f,t+k*0.3,1))
    t+=4*0.3+0.3; it.append((F(f'mat_{mat}_break_*')[0],t,1)); t+=1.6
    for k,f in enumerate(F(f'mat_{mat}_place_*')[:3]): it.append((f,t+k*0.6,1))
    t+=3*0.6+1.5
mp3('1_matieres_herbe_pierre_plancher_fer_ether',seq(it))
# 2. loup ; 3. golem
for name in ['wolf','golem']:
    it=[]; t=0.3
    for ev in ['idle','alert','attack','attack_impact','pain','death','move','special']:
        for f in F(f'creature_{name}_{ev}_*')[:3]:
            it.append((f,t,1)); t+=rd(f).shape[1]/SR+0.5
        t+=0.8
    mp3({'wolf':'2_loup','golem':'3_golem_de_cristal'}[name],seq(it))
# 4. forêt : la boucle jouée deux fois de suite (le raccord est au milieu), avec quelqu'un qui marche dans l'herbe
amb=F('amb_foret_temperee_jour_01.wav')[0]; L=rd(amb).shape[1]/SR
it=[(amb,0,1),(amb,L,1)]
for k in range(30): it.append((F('mat_herbe_step_walk_*')[k%12],L-8+k*0.55,0.8))
mp3('4_foret_temperee_jour_boucle_x2_avec_pas',seq(it,2*L))
# 5. télékinésie : activation, charge, maintien, lancer, impact ; puis fin ; puis échec
tk=lambda e,i=1: F(f'power_ether_telekinesis_{e}_{i:02d}.wav')[0]
it=[(tk('activate'),0.3,1),(tk('charge'),1.2,1),(tk('loop'),2.7,1),(tk('loop'),6.7,1),(tk('release'),10.6,1),(tk('impact'),11.2,1),(tk('activate',2),13.5,1),(tk('loop'),14.4,1),(tk('end'),18.2,1),(tk('fail'),20.0,1),(tk('fail',2),21.2,1)]
mp3('5_telekinesie',seq(it))
print(os.listdir(O))
