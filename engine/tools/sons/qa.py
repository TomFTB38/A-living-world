import sys, glob, subprocess, numpy as np, os, json
def read(f):
    ch=int(subprocess.run(['ffprobe','-v','error','-show_entries','stream=channels','-of','csv=p=0',f],capture_output=True,text=True).stdout.strip())
    x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',f,'-f','f32le','-'],capture_output=True).stdout,np.float32).reshape(-1,ch); return x
bad=[]; rows=[]; hashes={}
for f in sorted(glob.glob(sys.argv[1]+'/**/*.wav',recursive=True)):
    x=read(f); m=x.mean(1); pk=np.abs(x).max(); rms=np.sqrt((m**2).mean()); d=len(m)/48000
    head=np.abs(m[:24]).max()/max(pk,1e-9); tail=np.abs(m[-48:]).max()/max(pk,1e-9)
    clip=(np.abs(x)>0.999).sum(); dc=abs(m.mean())/max(pk,1e-9)
    h=hash(m[::97].round(4).tobytes())
    issues=[]
    if pk<1e-3: issues.append('silencieux')
    if clip: issues.append(f'saturé {clip}')
    boucle=('_loop_' in f) or ('/amb/' in f)
    if boucle:
        jump=np.abs(x[0]-x[-1]).max(); typ=np.percentile(np.abs(np.diff(x,axis=0)),99.9)+1e-6
        if jump>typ: issues.append(f'raccord de boucle {jump/typ:.1f}x')
    else:
        if head>0.3: issues.append(f'attaque brusque {head:.2f}')
        if tail>0.05: issues.append(f'coupure en fin {tail:.2f}')
    if dc>0.05: issues.append(f'continu {dc:.2f}')
    if h in hashes: issues.append('doublon de '+os.path.basename(hashes[h]))
    hashes[h]=f
    rows.append((os.path.basename(f),round(float(d),3),round(float(20*np.log10(pk+1e-12)),1),round(float(20*np.log10(rms+1e-12)),1),issues))
    if issues: bad.append((os.path.basename(f),issues))
print(len(rows),'fichiers ;',len(bad),'avec défaut'); [print(b) for b in bad[:30]]
json.dump(rows,open(sys.argv[1]+'/qa.json','w'))
