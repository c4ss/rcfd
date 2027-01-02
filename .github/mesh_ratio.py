import struct,json,sys,math
from array import array
def load(p):
    b=open(p,'rb').read();o=12;n,=struct.unpack_from('<I',b,o);o+=4
    for _ in range(n):
        l,=struct.unpack_from('<I',b,o);o+=4;name=b[o:o+l].decode();o+=l;L,_c=struct.unpack_from('<QQ',b,o);o+=16
        if name=='fv/mesh':d=b[o:o+L]
        o+=L
    j,=struct.unpack_from('<Q',d,0);m=json.loads(d[8:8+j]);o=8+j
    def g(t,k):
        nonlocal o;a=array(t);a.frombytes(d[o:o+8*k]);o+=8*k;return a
    P=g('d',3*m['n_points']);pts=[tuple(P[3*i:3*i+3]) for i in range(m['n_points'])]
    off=g('Q',m['n_faces']+1);fp=g('Q',m['n_face_points']);ow=g('Q',m['n_faces']);ne=g('Q',m['n_neighbour'])
    return m,pts,off,fp,ow,ne
sub=lambda a,b:(a[0]-b[0],a[1]-b[1],a[2]-b[2]);cr=lambda a,b:(a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]);dot=lambda a,b:a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
m,pts,off,fp,ow,ne=load(sys.argv[1]);N=max(max(ow),max(ne))+1
S=[];C=[]
for f in range(len(ow)):
    q=[pts[i] for i in fp[off[f]:off[f+1]]];c=tuple(sum(x[k] for x in q)/len(q) for k in range(3));s=[0,0,0];cc=[0,0,0];A=0
    for i in range(len(q)):
        t=cr(sub(q[i],c),sub(q[(i+1)%len(q)],c));a=math.sqrt(dot(t,t))/2;A+=a
        for k in range(3):s[k]+=t[k]/2;cc[k]+=a*(c[k]+q[i][k]+q[(i+1)%len(q)][k])/3
    S.append(tuple(s));C.append(tuple(x/A for x in cc))
cf=[[] for _ in range(N)]
for f,c in enumerate(ow):cf[c].append((f,1))
for f,c in enumerate(ne):cf[c].append((f,-1))
V=[];X=[]
for c in range(N):
    r=tuple(sum(C[f][k] for f,_ in cf[c])/len(cf[c]) for k in range(3));v=0;x=[0,0,0]
    for f,s in cf[c]:
        w=s*dot(S[f],sub(C[f],r))/3;v+=w
        for k in range(3):x[k]+=w*(.75*C[f][k]+.25*r[k])
    V.append(v);X.append(tuple(t/v for t in x))
def face(f):
    a,b=ow[f],ne[f];d=sub(X[b],X[a]);return math.degrees(math.acos(min(1,dot(d,S[f])/math.sqrt(dot(d,d)*dot(S[f],S[f]))))),max(V[a],V[b])/min(V[a],V[b])
F=[face(f) for f in range(len(ne))]
def kind(c):return {4:'tet',5:'prism/pyramid',6:'hex'}.get(len(cf[c]),len(cf[c]))
if len(sys.argv)>2:
    for c in map(int,sys.argv[2:]):
        fs=[f for f,_ in cf[c] if f<len(ne)]
        print(f'cell {c} {kind(c)} x {X[c][0]*1e3:.3f} r {math.hypot(*X[c][1:])*1e3:.3f} mm, V^1/3 {V[c]**(1/3)*1e3:.4f} mm, angles',[round(F[f][0]) for f in fs],'volume ratios',[round(F[f][1],1) for f in fs],'neighbours',[kind(ow[f] if ne[f]==c else ne[f]) for f in fs])
r=sorted(x[1] for x in F);a=sorted(x[0] for x in F);print(N,'cells, largest angle %.2f, largest volume ratio %.1f, faces with ratio >10 %d >30 %d >100 %d, angle>70 %d'%(a[-1],r[-1],*(sum(x>t for x in r) for t in(10,30,100)),sum(x>70 for x in a)))
big=[f for f in range(len(ne)) if F[f][1]>30]
from collections import Counter
print('ratio>30 between',Counter(tuple(sorted((str(kind(ow[f])),str(kind(ne[f]))))) for f in big))
for f in sorted(range(len(ne)),key=lambda f:-F[f][1])[:12]:print('  ratio %.0f angle %.0f at x %.2f r %.2f'%(F[f][1],F[f][0],C[f][0]*1e3,math.hypot(*C[f][1:])*1e3),kind(ow[f]),kind(ne[f]))
