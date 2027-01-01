# full model: no plane of symmetry; the patch sym is the fourth wall
# the duct of bend.py with wall layers: prisms on w1, w2 (y) and w3 (z = 0), bricks where two layers meet, split bricks inside;
# kind hex: bricks everywhere, same heights
import math,sys,numpy as np
from itertools import permutations
def axis(n,hs,length,both):
    D=sum(hs)*(2 if both else 1); m=max(2,round((length-D)*n)); y=[0.]
    for a in hs: y.append(y[-1]+a)
    y+=[sum(hs)+(length-D)*(j+1)/m for j in range(m)]
    if both:
        for a in hs[::-1]: y.append(y[-1]+a)
    y[-1]=length; return np.array(y)
def make(n,R,kind,path,hs,L1=1.,L2=3.):
    Y=axis(n,hs,1.,True); Z=axis(n,hs,1.,True); q0=len(hs); A=R*math.pi/2; ls=L1+A+L2; nx,ny,nz=round(ls*n),len(Y)-1,len(Z)-1; h=1/n; I=lambda i,j,k:i+(nx+1)*(j+(ny+1)*k)
    k,j,i=np.meshgrid(np.arange(nz+1),np.arange(ny+1),np.arange(nx+1),indexing='ij'); q=np.arange(i.size); i,j,k=(a.ravel() for a in(i,j,k))
    X=np.stack([i*ls/nx,Y[j],Z[k]],1)
    if kind=='tet':
        inn=(i>0)&(i<nx)&(j>q0)&(j<ny-q0)&(k>q0)&(k<nz-q0)
        for d in range(3): X[:,d]+=np.where(inn,.12*h*np.sin(7*(q+1)+13*d),0)
    s,e=X[:,0],X[:,1]-.5; th=np.clip((s-L1)/R,0,math.pi/2); r=R-e; x=np.where(s<L1,s,L1+r*np.sin(th)); y=np.where(s<L1,e,R-r*np.cos(th)); y=y+np.maximum(s-L1-A,0); P=np.stack([x,y,X[:,2]],1)
    a,b,c=(v.ravel() for v in np.meshgrid(np.arange(nx),np.arange(ny),np.arange(nz),indexing='ij')); ly=(b<q0)|(b>=ny-q0); lz=(c<q0)|(c>=nz-q0)
    if kind=='hex': ly[:]=lz[:]=True
    out=[]
    def hexa(m):
        A_,B_,C_=a[m],b[m],c[m]; out.append((5,np.stack([I(A_+u,B_+v,C_+w) for u,v,w in((0,0,0),(1,0,0),(1,1,0),(0,1,0),(0,0,1),(1,0,1),(1,1,1),(0,1,1))],1)))
    def prism(m,d):   # d: the axis of the layers; the triangles share the diagonal (0,0)-(1,1) of the split bricks
        A_,B_,C_=a[m],b[m],c[m]
        for mid in((1,0),(0,1)):
            v=[]
            for t in(0,1):
                for (x1,x2) in((0,0),mid,(1,1)):
                    o=(x1,t,x2) if d==1 else (x1,x2,t); v.append(I(A_+o[0],B_+o[1],C_+o[2]))
            v=np.stack(v,1); Q=P[v]; neg=np.einsum('ij,ij->i',np.cross(Q[:,1]-Q[:,0],Q[:,2]-Q[:,0]),Q[:,3]-Q[:,0])<0; v[neg]=v[neg][:,[0,2,1,3,5,4]]; out.append((6,v))
    def tets(m):
        for o in permutations(range(3)):
            p=[a[m].copy(),b[m].copy(),c[m].copy()]; v=[I(*p)]
            for d in o: p[d]=p[d]+1; v.append(I(*p))
            v=np.stack(v,1); Q=P[v]; neg=np.einsum('ij,ij->i',np.cross(Q[:,1]-Q[:,0],Q[:,2]-Q[:,0]),Q[:,3]-Q[:,0])<0; v[neg]=v[neg][:,[0,2,1,3]]; out.append((4,v))
    hexa(ly&lz)
    if kind=='tet': prism(ly&~lz,1); prism(lz&~ly,2); tets(~ly&~lz)
    loc={4:[(0,2,1),(0,1,3),(1,2,3),(0,3,2)],6:[(0,2,1),(3,4,5),(0,1,4,3),(1,2,5,4),(2,0,3,5)],5:[(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]}
    B=[]
    for t,C in out:
        for f in loc[t]:
            w=C[:,f]
            for p,(g,val) in enumerate(((i,0),(i,nx),(j,0),(j,ny),(k,0),(k,nz))):
                for row in w[(g[w]==val).all(1)]: B.append((p+1,row+1))
    nc=sum(len(C) for _,C in out)
    with open(path,'w') as o:
        o.write('$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n'+''.join(f'2 {u+1} "{m}"\n' for u,m in enumerate(['inlet','outlet','w1','w2','w3','sym']))+'3 9 "fluid"\n$EndPhysicalNames\n$Nodes\n%d\n'%len(P))
        o.writelines('%d %.15g %.15g %.15g\n'%(u+1,*p) for u,p in enumerate(P)); o.write('$EndNodes\n$Elements\n%d\n'%(len(B)+nc)); z=0
        for t,v in B: z+=1; o.write(f'{z} {2 if len(v)==3 else 3} 2 {t} {t} '+' '.join(map(str,v))+'\n')
        for t,C in out:
            for v in C+1: z+=1; o.write(f'{z} {t} 2 9 1 '+' '.join(map(str,v))+'\n')
        o.write('$EndElements\n')
    return {t:sum(len(C) for u,C in out if u==t) for t in(4,5,6)},(nx,ny,nz)
def heights(first,growth,total):
    h=[first]
    while sum(h)+h[-1]*growth<total: h.append(h[-1]*growth)
    return h
CASE="""[mesh]
source = "file"
file = "duct.msh"
[physics]
nu = 1e-5
rho = 1.0
[initial]
velocity = [0.5, 0.0, 0.0]
[turbulence]
model = "k_omega_sst"
{turb}[solver]
algorithm = "simplec"
linear_upwind_gradient = "point_neighbours"
linear_upwind_limiter = "barth_jespersen"
velocity_correction = "face_flux"
alpha_u = 0.8
max_iterations = 4000
tolerance_u = 1e-5
tolerance_p = 1e-5
{key}[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence_spec = "intensity_length"
turbulence_intensity = 0.05
turbulence_length = 0.07
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.sym]
velocity = "fixed"
[boundaries.w1]
velocity = "fixed"
[boundaries.w2]
velocity = "fixed"
[boundaries.w3]
velocity = "fixed"
[reports.p]
type = "area_average"
field = "p"
patch = "inlet"
"""
if __name__=='__main__':
    import json
    if sys.argv[1]=='show':
        s=json.load(open('out/monitors.json'))['series']; y=[2*v for v in s['p']['y']]; l=y[-300:]
        print('RESULT',sys.argv[2],'loss coefficient %.5f, last 300 from %.5f to %.5f, iterations %d,'%(sum(l)/len(l),min(l),max(l),len(y)),{k:'%.1e'%s[k]['y'][-1] for k in s if k.startswith('res')})
        print('every 200:',[round(v,4) for v in y[::200]])
    else:
        R,kind,key,turb=float(sys.argv[1]),sys.argv[2],sys.argv[3],sys.argv[4]
        print(make(20,R,kind,'duct.msh',heights(2e-4,1.25,.12)))
        open('case.toml','w').write(CASE.format(key='face_velocity = "face_centre"\n' if key=='on' else '',turb='' if turb=='default' else f'convection = "{turb}"\n'))
