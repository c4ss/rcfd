# duct with a sharp kink (no rounding) and wall layers: cross lines turn to the bisector of the kink; layers on y walls only (w1, w2),
# z sides periodic (kinds per_*). prisms in the layers, split bricks inside, inner points shifted.
import math,sys,numpy as np
from itertools import permutations
def axis(n,hs,length,both):
    D=sum(hs)*(2 if both else 1); m=max(2,round((length-D)*n)); y=[0.]
    for a in hs: y.append(y[-1]+a)
    y+=[sum(hs)+(length-D)*(j+1)/m for j in range(m)]
    if both:
        for a in hs[::-1]: y.append(y[-1]+a)
    y[-1]=length; return np.array(y)
def make(n,deg,path,hs,L1=1.,L2=2.,lz=None,shift=.12,wall=0.,hexa=False):
    if hexa: shift=wall=0.
    t=math.radians(deg); Y=axis(n,hs,1.,True); q0=len(hs); nz=max(2,n//4); h=1/n; n1,n2=round(L1*n),round(L2*n); nx=n1+n2; ny=len(Y)-1; I=lambda i,j,k:i+(nx+1)*(j+(ny+1)*k)
    k,j,i=np.meshgrid(np.arange(nz+1),np.arange(ny+1),np.arange(nx+1),indexing='ij'); q=np.arange(i.size); i,j,k=(a.ravel() for a in(i,j,k))
    s=np.where(i<=n1,(i-n1)*L1/n1,(i-n1)*L2/n2); e=Y[j]-.5; X=np.stack([s,e,k*h],1)
    inn=(i>0)&(i<nx)&(i!=n1)&(j>q0)&(j<ny-q0)&(k>0)&(k<nz)
    for d in range(3): X[:,d]+=np.where(inn,shift*h*np.sin(7*(q+1)+13*d),0)
    col=(i>0)&(i<nx)&(i!=n1)&((j<=q0)|(j>=ny-q0)); w=i+(nx+1)*(k%nz)+7919*(j>q0)   # whole columns of the layers move along the wall
    X[:,0]+=np.where(col,wall*h*np.sin(5*(w+1)),0); X[:,2]+=np.where(col&(k>0)&(k<nz),wall*h*np.sin(5*(w+1)+2),0)
    s,e=X[:,0],X[:,1]; b=np.where(s<0,np.clip(1+s/L1,0,1),np.clip(1-s/L1,0,1)); T=math.tan(t/2)
    x1=s-e*T*b; x2=s+e*T*b       # along each leg; at the kink the cross line is the bisector, turning towards +y
    P=np.where((s<=0)[:,None],np.stack([x1,e,X[:,2]],1),np.stack([x2*math.cos(t)-e*math.sin(t),x2*math.sin(t)+e*math.cos(t),X[:,2]],1))
    a,b_,c=(v.ravel() for v in np.meshgrid(np.arange(nx),np.arange(ny),np.arange(nz),indexing='ij')); ly=(b_<q0)|(b_>=ny-q0); out=[]
    def add(ty,v,nt):
        Q=P[v]; neg=np.einsum('ij,ij->i',np.cross(Q[:,1]-Q[:,0],Q[:,2]-Q[:,0]),Q[:,3]-Q[:,0])<0; v[neg]=v[neg][:,nt]; out.append((ty,v))
    if hexa:
        ly=ly|True; add(5,np.stack([I(a+u,b_+v,c+w) for u,v,w in((0,0,0),(1,0,0),(1,1,0),(0,1,0),(0,0,1),(1,0,1),(1,1,1),(0,1,1))],1),list(range(8)))
    A_,B_,C_=a[ly],b_[ly],c[ly]
    if hexa: A_=A_[:0]; B_=B_[:0]; C_=C_[:0]
    for mid in((1,0),(0,1)): add(6,np.stack([I(A_+u,B_+r,C_+w) for r in(0,1) for (u,w) in((0,0),mid,(1,1))],1),[0,2,1,3,5,4])
    m=~ly
    for o in permutations(range(3)):
        p=[a[m].copy(),b_[m].copy(),c[m].copy()]; v=[I(*p)]
        for d in o: p[d]=p[d]+1; v.append(I(*p))
        add(4,np.stack(v,1),[0,2,1,3])
    loc={4:[(0,2,1),(0,1,3),(1,2,3),(0,3,2)],6:[(0,2,1),(3,4,5),(0,1,4,3),(1,2,5,4),(2,0,3,5)],5:[(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]}; B=[]
    for ty,C in out:
        for f in loc[ty]:
            w=C[:,f]
            for p,(g,val) in enumerate(((i,0),(i,nx),(j,0),(j,ny),(k,0),(k,nz))):
                for row in w[(g[w]==val).all(1)]: B.append((p+1,row+1))
    nc=sum(len(C) for _,C in out)
    with open(path,'w',newline='\n') as o:
        o.write('$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n'+''.join(f'2 {u+1} "{z}"\n' for u,z in enumerate(['inlet','outlet','w1','w2','zmin','zmax']))+'3 9 "fluid"\n$EndPhysicalNames\n$Nodes\n%d\n'%len(P))
        o.writelines('%d %.15g %.15g %.15g\n'%(u+1,*p) for u,p in enumerate(P)); o.write('$EndNodes\n$Elements\n%d\n'%(len(B)+nc)); z=0
        for ty,v in B: z+=1; o.write(f'{z} {2 if len(v)==3 else 3} 2 {ty} {ty} '+' '.join(map(str,v))+'\n')
        for ty,C in out:
            for v in C+1: z+=1; o.write(f'{z} {ty} 2 9 1 '+' '.join(map(str,v))+'\n')
        o.write('$EndElements\n')
    return P,out,loc
U='linear_upwind_gradient = "point_neighbours"\nlinear_upwind_limiter = "barth_jespersen"\nvelocity_correction = "face_flux"\nalpha_u = 0.8\n'
def case(mesh,nu,turb,solver,it=400):
    c=f'[mesh]\nsource = "file"\nfile = "{mesh}"\n[physics]\nnu = {nu}\nrho = 1.0\n[initial]\nvelocity = [0.5, 0.0, 0.0]\n'
    if turb: c+='[turbulence]\nmodel = "k_omega_sst"\nperiodic_seam = { diffusivity = "pair" }\n'
    c+=f'[solver]\nalgorithm = "simplec"\nmax_iterations = {it}\ntolerance_u = 1e-7\ntolerance_p = 1e-7\n{solver}[boundaries.inlet]\nvelocity = "fixed"\nvelocity_value = [1.0, 0.0, 0.0]\n'
    if turb: c+='turbulence_spec = "intensity_length"\nturbulence_intensity = 0.05\nturbulence_length = 0.07\n'
    c+='[boundaries.outlet]\nvelocity = "zero_gradient"\npressure = "fixed"\n'
    c+=f'[mesh.periodic_pairs.z]\na = "zmin"\nb = "zmax"\ntype = "translational"\noffset = [0.0, 0.0, 0.25]\n'
    for w in('w1','w2'): c+=f'[boundaries.{w}]\nvelocity = "fixed"\n'
    return c+'[reports.p]\ntype = "area_average"\nfield = "p"\npatch = "inlet"\n[reports.m]\ntype = "maximum"\nfield = "speed"\n'

if __name__=='__main__':
    import json,subprocess,os,shutil
    kind=sys.argv[1]; hs=[2e-4]
    while sum(hs)+hs[-1]*1.25<.12: hs.append(hs[-1]*1.25)
    for n in (8,16,32):
        g=make(n,60.,'kink.msh',hs,wall=.25 if kind=='irregular' else 0.,hexa=kind=='hex'); cells=sum(len(C) for _,C in g[1]); d=f'out_{n}'; os.makedirs(d,exist_ok=True)
        open('case.toml','w').write(case('kink.msh',1e-5,1,U,4000)); shutil.copy('case.toml',d+'/case.toml')
        r=subprocess.run(['./rcfd','run','case.toml','--out',d,'--quiet','--threads','4','--checkpoint',d+'/restart.rcfd','--checkpoint-every','100','--max-elapsed','9000'],capture_output=True,text=True)
        open(d+'/run.log','w').write(r.stdout+r.stderr)
        try:
            s=json.load(open(d+'/monitors.json'))['series']; y=[2*v for v in s['p']['y']]; l=y[-300:]
            print('RESULT',kind,n,'cells',cells,'exit',r.returncode,'loss %.5f, last 300 from %.5f to %.5f, iterations %d, largest speed %.4f'%(sum(l)/len(l),min(l),max(l),len(y),s['m']['y'][-1]),{q:'%.1e'%s[q]['y'][-1] for q in s if q.startswith('res')},flush=True)
        except Exception as e: print('FAILED',kind,n,repr(e),(r.stdout+r.stderr)[-800:],flush=True)
