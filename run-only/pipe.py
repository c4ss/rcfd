# F-1781 (ADR 1837): a round pipe with a 90 degree bend in bricks; the bend coefficient K = offset of the two straight lines of the pressure.
# usage: pipe.py make <R/D> <scheme> <f: 1 or 1.4> | pipe.py show <label>
import sys,re,json,math,numpy as np
RE=2e5; NU=1/RE; LU,LD=40.,80.; H1=2.2e-4   # diameter and mean speed are 1
def layers(h,g,hmax,L):   # sizes that grow from h by g up to hmax and fill L
    s=[h]
    while sum(s)<L: s.append(min(s[-1]*g,hmax))
    return np.array(s)*L/sum(s)
def section(f):           # a square core with bulged edges and rings around it
    m=2*round(5*f); n=4*m; t=np.linspace(-1,1,m+1); X,Y=np.meshgrid(t,t,indexing='ij'); b=.16; a=.204
    cx,cy=a*X*(1+b*(1-Y**2)),a*Y*(1+b*(1-X**2))
    ix=[(i,0) for i in range(m)]+[(m,j) for j in range(m)]+[(m-i,m) for i in range(m)]+[(0,m-j) for j in range(m)]
    e=np.array([(cx[i,j],cy[i,j]) for i,j in ix]); ang=-3*math.pi/4+2*math.pi*np.arange(n)/n; w=.5*np.stack([np.cos(ang),np.sin(ang)],1)
    L=np.hypot(*(w-e).T); Lm=L.mean(); y=np.cumsum(layers(H1/f,1+.2/f,.045/f,Lm))[::-1]; y=np.r_[y[1:],0]   # distance from the wall
    rings=[w+(e-w)*((v+(L-Lm)*(v/Lm)**3)/L)[:,None] for v in y]   # the same thin layers all around; the last one is the wall
    P=np.concatenate([np.stack([cx.ravel(),cy.ravel()],1)]+rings); core=lambda i,j:i*(m+1)+j; k0=(m+1)**2; lo=np.array([core(i,j) for i,j in ix]); nx=np.roll(np.arange(n),-1)
    Q=[(core(i,j),core(i+1,j),core(i+1,j+1),core(i,j+1)) for i in range(m) for j in range(m)]
    for r in range(len(rings)): hi=k0+r*n+np.arange(n); Q+=[(lo[q],hi[q],hi[nx[q]],lo[nx[q]]) for q in range(n)]; lo=hi
    Q=np.array(Q); area=.5*((P[Q[:,2],0]-P[Q[:,0],0])*(P[Q[:,3],1]-P[Q[:,1],1])-(P[Q[:,3],0]-P[Q[:,1],0])*(P[Q[:,2],1]-P[Q[:,0],1]))
    assert (area>0).all(),area.min(); return P,Q,lo,len(rings),area
def axis(R,f):
    h=.05/f; A=R*math.pi/2; nb=round(A/h); s=layers(h,1+.08/f,.6/f,LD)
    return np.cumsum(np.r_[0,layers(h,1+.08/f,.6/f,LU)[::-1],[A/nb]*nb,s])-LU
def make(R,f,path):
    P,Q,wall,nr,_=section(f); S=axis(R,f); A=R*math.pi/2; n0,nq,nz,nw=len(P),len(Q),len(S)-1,len(wall); e,z=P.T; k=0
    with open(path,'w') as o:
        o.write('$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n2 1 "inlet"\n2 2 "outlet"\n2 3 "wall"\n3 9 "fluid"\n$EndPhysicalNames\n$Nodes\n%d\n'%(n0*(nz+1)))
        for s in S:        # from +x into +y, the centre of the bend at (0, R); e is the offset away from that centre
            th=min(max(s/R,0),math.pi/2); r=R+e; x,y=r*math.sin(th)+min(s,0),R-r*math.cos(th)+max(s-A,0)
            for a,b,c in zip(x,y,z): k+=1; o.write('%d %.15g %.15g %.15g\n'%(k,a,b,c))
        o.write('$EndNodes\n$Elements\n%d\n'%(2*nq+nw*nz+nq*nz)); k=0
        for t,l in((1,0),(2,nz)):
            for q in Q+l*n0+1: k+=1; o.write('%d 3 2 %d %d %d %d %d %d\n'%(k,t,t,*q))
        for l in range(nz):
            for a,b in zip(wall+1+l*n0,np.roll(wall,-1)+1+l*n0): k+=1; o.write('%d 3 2 3 3 %d %d %d %d\n'%(k,a,b,b+n0,a+n0))
        for l in range(nz):
            for q in Q+1+l*n0: k+=1; o.write('%d 5 2 9 1 %s\n'%(k,' '.join(map(str,np.r_[q,q+n0]))))
        o.write('$EndElements\n')
    json.dump(dict(R=R,f=f,S=list(S)),open('pipe.json','w')); print('cells',nq*nz,'section',nq,'around',nw,'rings',nr,'along',nz)
CASE="""[mesh]
source = "file"
file = "pipe.msh"
[physics]
nu = %r
rho = 1.0
[initial]
velocity = [0.5, 0.5, 0.0]
[turbulence]
model = "k_omega_sst"
convection = "%s"
[solver]
algorithm = "simplec"
convection = "linear_upwind"
alpha_u = 0.8
max_iterations = 4000
tolerance_u = 1e-6
tolerance_p = 1e-6
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence_spec = "intensity_length"
turbulence_intensity = 0.05
turbulence_length = 0.07
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.wall]
velocity = "fixed"
[reports.p]
type = "area_average"
field = "p"
patch = "inlet"
"""
def show(label):
    j=json.load(open('pipe.json')); S=np.array(j['S']); A=j['R']*math.pi/2; _,Q,_,_,a=section(j['f']); t=open('out/solution.vtu').read()
    p=np.array(re.search(r'<DataArray[^>]*Name="p"[^>]*>(.*?)</DataArray>',t,re.S).group(1).split(),float).reshape(len(S)-1,len(Q)); s=.5*(S[1:]+S[:-1]); pm=2*(p*a).sum(1)/a.sum(); fc=.02
    for _ in range(60): fc=1/(2*math.log10(RE*math.sqrt(fc)/2.51))**2
    line=lambda lo,hi:np.polyfit(s[(s>lo)&(s<hi)],pm[(s>lo)&(s<hi)],1)
    b,c=line(-12,-2),line(A+LD-12,A+LD-2); f0=-(b[0]+c[0])/2; K=np.polyval(b,0)-np.polyval(c,A)-f0*A   # less the friction of the bend's own length
    y=[2*v for v in json.load(open('out/monitors.json'))['series']['p']['y']]
    print('RESULT',label,'K %.4f'%K,'friction factor before %.5f behind %.5f, smooth Colebrook %.5f'%(-b[0],-c[0],fc),'section over circle %.5f'%(a.sum()/(math.pi/4)),'loss at the inlet, last 300: %.5f to %.5f'%(min(y[-300:]),max(y[-300:])),'iterations',len(y))
    print('friction factor in pieces of 5 D, before:',[round(-line(-x-5,-x)[0],5) for x in(30,25,20,15,10,5,2)],'behind:',[round(-line(A+x,A+x+5)[0],5) for x in(2,5,10,15,20,25,30,33)])
    b=line(-12,-2); f=-b[0]; ex=lambda x:np.polyval(b,0)-np.interp(A+x,s,pm)-f*(A+x)
    print('RESULT exact: K two lines %.5f, slope before %.6f'%(K,f),'before in windows of 10:',['%.6f'%-line(-k-10,-k)[0] for k in(10,5,2)])
    for x in range(10,79,2): print('RESULT behind %d D: one slope %.5f, slope over 10 D around it %.6f = %.3f percent off'%(x,ex(x),-line(A+x-5,A+x+5)[0],100*(-line(A+x-5,A+x+5)[0]/f-1)))
if __name__=='__main__':
    if sys.argv[1]=='make': make(float(sys.argv[2]),float(sys.argv[4]),'pipe.msh'); open('case.toml','w').write(CASE%(NU,sys.argv[3]))
    else: show(' '.join(sys.argv[2:]))
