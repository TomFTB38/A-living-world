"""Bibliothèque de synthèse du prototype : modèles modaux, granulaire sur enregistrements réels, voix à formants."""
import numpy as np, subprocess, os, functools
from scipy.signal import butter, sosfilt, lfilter
SR=48000; ASSETS=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','..','assets','sounds')
rng=np.random.default_rng(20261219)
def T(d): return np.arange(int(d*SR))/SR
@functools.lru_cache(None)
def rec(name):
    b=subprocess.run(['ffmpeg','-v','error','-i',f'{ASSETS}/{name}.mp3','-ac','1','-ar',str(SR),'-f','f32le','-'],capture_output=True,check=True).stdout
    x=np.frombuffer(b,np.float32).astype(np.float64); return x/ (np.abs(x).max()+1e-9)
def recs(prefix): return [rec(f[:-4]) for f in sorted(os.listdir(ASSETS)) if f.startswith(prefix+'_') and f.endswith('.mp3')]
def filt(x,kind,f,order=2):
    f=np.atleast_1d(f); f=np.clip(f,10,SR/2-100)
    return sosfilt(butter(order,f if len(f)>1 else f[0],btype=kind,fs=SR,output='sos'),x)
lp=lambda x,f,o=2: filt(x,'lowpass',f,o); hp=lambda x,f,o=2: filt(x,'highpass',f,o); bp=lambda x,a,b,o=2: filt(x,'bandpass',[a,b],o)
def pad(x,n): return x[:n] if len(x)>=n else np.concatenate([x,np.zeros(n-len(x))])
def mix(n,*parts):
    """parts : (signal, départ en s, gain)"""
    o=np.zeros(n)
    for s,t,g in parts:
        i=int(t*SR); 
        if i>=n: continue
        s=s[:n-i]; o[i:i+len(s)]+=g*s
    return o
def resample(x,r):
    """change la hauteur (r>1 plus aigu) par interpolation"""
    if abs(r-1)<1e-3: return x
    idx=np.arange(0,len(x)-1,r); return np.interp(idx,np.arange(len(x)),x)
def env_ad(n,a,d,curve=1.0):
    t=np.arange(n)/SR; e=np.where(t<a,t/max(a,1e-4),np.exp(-(t-a)/max(d,1e-4)*curve)); return e
def burst(d,color_lp,color_hp=20):
    """excitation de contact : une impulsion de bruit très brève dont la couleur dit la dureté de ce qui frappe"""
    n=int(d*SR); x=rng.standard_normal(n)*np.exp(-np.arange(n)/(n/4+1)); return hp(lp(x,color_lp),color_hp)
def modal(freqs,t60,amps,dur,exc=None,spread=0.0):
    """synthèse modale : chaque mode est une sinusoïde amortie ; t60 = temps pour perdre 60 dB"""
    t=T(dur); o=np.zeros(len(t))
    for f,d,a in zip(freqs,t60,amps):
        f=f*(1+spread*rng.uniform(-1,1)); o+=a*np.sin(2*np.pi*f*t+rng.uniform(0,6.28))*np.exp(-6.91*t/d)
    o*=np.minimum(1,t/0.0008)
    if exc is not None: o=np.convolve(o,exc)[:len(t)]*0.2+o*0.0 if False else o
    return o
def grains(src,n_out,count,glen,amp,t0=0.0,spread=1.0,pitch=(0.9,1.1),win='hann'):
    """granulaire : de petits morceaux d'un enregistrement réel, dispersés dans le temps"""
    o=np.zeros(n_out)
    for _ in range(count):
        g=int(rng.uniform(glen[0],glen[1])*SR); s=int(rng.uniform(0,max(1,len(src)-g)))
        seg=resample(src[s:s+g],rng.uniform(*pitch)); w=np.hanning(len(seg)) if win=='hann' else np.exp(-np.linspace(0,5,len(seg)))
        p=int((t0+rng.uniform(0,spread))*SR)
        if p+len(seg)<n_out: o[p:p+len(seg)]+=seg*w*amp*rng.uniform(0.5,1)
    return o
def fade(x,a=0.002,b=0.01):
    x=x.copy(); na=int(a*SR); nb=int(b*SR)
    if na: x[:na]*=np.linspace(0,1,na)
    if nb: x[-nb:]*=np.cos(np.linspace(0,np.pi/2,nb))**2
    return x
def trim(x,th=0.001):
    nz=np.nonzero(np.abs(x)>th*np.abs(x).max())[0]
    return x[max(0,nz[0]-24):nz[-1]+1] if len(nz) else x
def level(x,dbfs):
    """crête au niveau de référence de la fiche (pas de normalisation identique pour tous)"""
    return x/(np.abs(x).max()+1e-12)*10**(dbfs/20)
OUT=os.environ.get('SONS_OUT','/tmp/sons/proto')
def save(name,x,dbfs=-6.0,stereo=False,raw=False):
    if not raw: x=level(fade(trim(x) if not stereo else x),dbfs) if not stereo else x
    ch=2 if stereo else 1; y=np.clip(x.T if stereo else x,-1,1).astype(np.float32)
    sub=os.path.join(OUT,name.split('_')[0]); os.makedirs(sub,exist_ok=True)
    subprocess.run(['ffmpeg','-v','error','-y','-f','f32le','-ar',str(SR),'-ac',str(ch),'-i','-','-c:a','pcm_s24le',f'{sub}/{name}.wav'],input=y.tobytes(),check=True)
    return f'{sub}/{name}.wav'
# ——— voix : source glottique + formants
def glottal(f0,shimmer=0.0,jitter=0.0,open_q=0.6):
    """train d'impulsions glottiques (Rosenberg) dont la hauteur suit f0 (tableau)"""
    f=f0*(1+jitter*rng.standard_normal(len(f0)))
    ph=np.cumsum(f/SR)%1.0; o=np.where(ph<open_q,0.5*(1-np.cos(np.pi*ph/open_q)),np.cos(np.pi*(ph-open_q)/(2*(1-open_q))))
    o=np.diff(o,prepend=0)*SR/ np.maximum(f,1)/8
    return o*(1+shimmer*rng.standard_normal(len(f0)))
def formant(x,fs,bws,gains):
    o=np.zeros(len(x))
    for f,b,g in zip(fs,bws,gains):
        f=np.atleast_1d(f)
        if len(f)==1:
            r=np.exp(-np.pi*b/SR); a=[1,-2*r*np.cos(2*np.pi*f[0]/SR),r*r]; o+=g*lfilter([1-r],a,x)
        else:  # formant qui glisse : par blocs
            blk=256; z=np.zeros(2); y=np.zeros(len(x))
            for i in range(0,len(x),blk):
                fc=f[min(i,len(f)-1)]; r=np.exp(-np.pi*b/SR); a=[1,-2*r*np.cos(2*np.pi*fc/SR),r*r]
                y[i:i+blk],z=lfilter([1-r],a,x[i:i+blk],zi=z) if True else None
            o+=g*y
    return o
def interp_curve(points,n):
    ts=np.array([p[0] for p in points]); vs=np.array([p[1] for p in points]); return np.interp(np.linspace(0,ts[-1],n),ts,vs)
