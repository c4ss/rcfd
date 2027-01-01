# a full bend with four walls: the last 300 iterations in 15 pieces, and how far the flow is from its mirror image across z = 0.5.
# usage: swing.py <hex|tet> <n> <first> <exe> ; for tet with first = 4000 the state out/restart.rcfd must be there
import sys,os,re,json,math,subprocess,shutil,numpy as np
from scipy.spatial import cKDTree
import bend
R=1.0; kind,n,first,exe=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),sys.argv[4]; step=20; pieces=15
def go(upto,out,frm=None):
    a=[exe,'run','case.toml','--out',out,'--threads',os.environ.get('T','4'),'--max-iterations',str(upto),'--checkpoint-every','200','--max-elapsed','15000','--quiet']+(['--continue-from',frm] if frm else [])
    r=subprocess.run(a,capture_output=True,text=True); open(out+'.log','w').write(r.stdout+r.stderr); print('exit',r.returncode,'to',upto,flush=True); return r.returncode
def arr(t,name):
    m=re.search(r'<DataArray[^>]*Name="%s"[^>]*>(.*?)</DataArray>'%name,t,re.S); return np.array(m.group(1).split(),float)
def load(p):
    t=open(p).read(); u=arr(t,'U' if 'Name="U"' in t else 'velocity').reshape(-1,3); P=arr(t,'Points').reshape(-1,3); c=arr(t,'connectivity').astype(int); o=arr(t,'offsets').astype(int)
    return np.add.reduceat(P[c],np.r_[0,o[:-1]])/np.diff(np.r_[0,o])[:,None],u
# points: along the duct every 0.1, 15 x 15 over the section outside the wall layers, in mirrored pairs
L1,A,L2=1.,R*math.pi/2,3.; S=np.arange(.5,L1+A+L2-.3,.1); E=np.linspace(-.35,.35,15); s,e,z=(a.ravel() for a in np.meshgrid(S,E,E,indexing='ij')); th=np.clip((s-L1)/R,0,math.pi/2); r=R-e
x=np.where(s<L1,s,L1+r*np.sin(th)); y=np.where(s<L1,e,R-r*np.cos(th))+np.maximum(s-L1-A,0); Q=np.stack([x,y,z+.5],1); M=Q*[1,1,-1]+[0,0,1]
def at(tree,X,U,q,skip=0):   # a straight line fitted to the nearest 16 cells
    d,i=tree.query(q,16+skip); i=i[:,skip:]; d=d[:,skip:]; w=1/(d+1e-9); B=np.concatenate([np.ones(i.shape+(1,)),X[i]-q[:,None]],2)*w[...,None]; Y=U[i]*w[...,None]
    return np.stack([np.linalg.lstsq(b,v,rcond=None)[0][0] for b,v in zip(B,Y)])
def apart(a,b): d=np.linalg.norm(a-b*[1,1,-1],axis=1); k=d.argmax(); return (d**2).mean()**.5,d[k],s[k]-L1
def loss(d): return [2*v for v in json.load(open(d+'/monitors.json'))['series']['p']['y']]
os.makedirs('out',exist_ok=True); print(bend.make(n,R,kind,'duct.msh',bend.heights(2e-4,1.25,.12)),flush=True); open('case.toml','w').write(bend.CASE.format(key='',turb=''))
if not os.path.exists('out/restart.rcfd'):
    rc=go(first,'out')
    l=loss('out'); print('every 200:',[round(v,4) for v in l[::200]],'iterations',len(l))
    if rc not in(0,5,8): sys.exit(rc)
    at0=len(l)
else: at0=first; rc=5
sa=sb=None; L=[]; shots=0; frm='out/restart.rcfd'
for q in range(1 if rc==0 else pieces):
    if rc==0: d='out'
    else:
        d='piece'; go(at0+step*(q+1),d,frm); shutil.copy(d+'/restart.rcfd','last.rcfd'); frm='last.rcfd'
    L+=loss(d)[-step:]; X,U=load(d+'/solution.vtu'); tree=cKDTree(X); a,b=at(tree,X,U,Q),at(tree,X,U,M); sa=a if sa is None else sa+a; sb=b if sb is None else sb+b; shots+=1
    if q==0: k=np.random.default_rng(1).choice(len(X),4000,False); k=k[(abs(X[k,2]-.5)<.35)]; f=at(tree,X,U,X[k],1); print('RESULT',kind,n,'noise of the reading: rms %.4f'%((((f-U[k])**2).sum(1)).mean()**.5),flush=True)
    print('RESULT',kind,n,'state',q+1,'loss %.5f, from the mirror image rms %.4f largest %.4f at %.1f after the start of the bend'%(L[-1],*apart(a,b)),flush=True)
print('RESULT',kind,n,'mean of',shots,'states: loss %.5f (%.5f to %.5f), from the mirror image rms %.4f largest %.4f at %.1f'%(sum(L)/len(L),min(L),max(L),*apart(sa/shots,sb/shots)))
