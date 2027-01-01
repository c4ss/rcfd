# F-1794 (ADR 1850): the omega solve with scaled and with exact rows. usage: study.py <exe>
import sys; src=open('run.py').read(); i=src.index("TIGHT="); exe_=sys.argv[1]; sys.argv=['x','search','4',exe_]; exec(src[:i])
os.environ['R94LOG']='1'; EX='wall_omega_rows = "exact"\n'
TI='momentum_rel_tol = 1e-10\nmomentum_max_iter = 5000\npressure_rel_tol = 1e-10\npressure_abs_tol = 1e-20\npressure_max_iter = 5000\n'
def rows(o):
    L=[l.split()[1:] for l in open(o+'.log') if l.startswith('R94 ')]; return [(int(a),*map(float,b)) for a,*b in L]
def tell(name,o):
    L=rows(o); f=lambda q:'%d held, free rows %.0e to %.0e = %.1e'%(q[0],q[2],q[4],q[4]/max(q[2],1e-300))
    say('R6',name,'solves',len(L),'first 10:',' | '.join(f(q) for q in L[:10])); say('R6',name,'last 3:',' | '.join(f(q) for q in L[-3:]),'most held %d, at the end %d'%(max(q[0] for q in L),L[-1][0]))
def run(name,text,its):
    open(name+'.toml','w').write(text); go(name+'.toml',name,'--max-iterations',its); tell(name,name); r=series(name,'res_u'); l=[2*v for v in series(name,'p')]
    first=lambda t:next((k+1 for k in range(len(r)) if max(r[k:k+20])<t),None); e=l[-500:]; say('R7',name,'iterations',len(l),'res_u below 1e-3, 1e-4, 1e-5, 1e-6 for 20 in a row:',[first(t) for t in(1e-3,1e-4,1e-5,1e-6)],'last res_u %.1e median of 500 %.1e'%(r[-1],float(np.median(r[-500:]))),'loss %.6f, last 500 %.5f to %.5f mean %.5f'%(l[-1],min(e),max(e),sum(e)/len(e))); return l[-1]
fine=lambda c:c.replace('tolerance_u = 1e-5','tolerance_u = 1e-6').replace('tolerance_p = 1e-5','tolerance_p = 1e-6').replace('max_iterations = 4000','max_iterations = 8000')
full.make(4,R,'hex','duct.msh',hs); U4={}
for w,k in(('scaled',''),('exact',EX)):
    open('t.toml','w').write(full.CASE.format(key=TI,turb=k)); o='t4_'+w; go('t.toml',o,'--max-iterations',1); t=open(o+'/solution.vtu').read(); X,U=load(o); j=mirror(X); v=arr(t,'omega'); d=abs(v-v[j])/(abs(v)+abs(v[j])); U4[w]=float((d**2).mean()**.5); say('R5',w,'omega uneven rms %.2e largest %.2e velocity rms %.2e'%(U4[w],d.max(),rms((U-U[j]*[1,1,-1])/2))); tell(o,o)
say('R5 exact over scaled %.2e'%(U4['exact']/U4['scaled']),'held' if U4['exact']<=.1*U4['scaled'] else 'MISSED')
half.make(20,R,'hex','duct.msh',[]); L=[run('W_'+w,fine(half.CASE).format(key='',turb=k),8000) for w,k in(('scaled',''),('exact',EX))]; say('R4 bend W: %.6f against %.6f, %.1e'%(*L,L[1]/L[0]-1),'held' if abs(L[1]/L[0]-1)<=1e-4 else 'MISSED')
full.make(10,R,'hex','duct.msh',hs); L=[run('B10_'+w,fine(full.CASE).format(key='',turb=k),8000) for w,k in(('scaled',''),('exact',EX))]; say('R4 bend 10: %.6f against %.6f, %.1e'%(*L,L[1]/L[0]-1),'held' if abs(L[1]/L[0]-1)<=1e-4 else 'MISSED')
full.make(20,R,'hex','duct.msh',hs); run('B20_exact',full.CASE.format(key='',turb=EX),2500); run('B20_scaled_start',full.CASE.format(key='',turb=''),20)
