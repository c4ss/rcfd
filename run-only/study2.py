# F-1794 (ADR 1850) amendment 2, R11 and R12. usage: study2.py <exe>
import sys; src=open('study.py').read(); i=src.index("full.make(4,"); exec(src[:i]); pul=open('puls.py').read(); ex=os.path.abspath(sys.argv[3] if len(sys.argv)>3 else 'rcfd')
half.make(20,R,'hex','duct.msh',[]); M={}
for w,k,t in(('exact','' or EX,''),('scaled','',''),('scaled_tight','','1e-12')):
    os.environ.pop('R94TOL',None)
    if t: os.environ['R94TOL']=t
    o='W2_'+w; run(o,fine(half.CASE).format(key='',turb=k),2000); l=[2*v for v in series(o,'p')][-500:]; M[w]=sum(l)/len(l)
os.environ.pop('R94TOL',None)
d=M['scaled_tight']/M['exact']-1; say('R11 mean loss exact %.6f scaled %.6f scaled tight %.6f: %.1e'%(M['exact'],M['scaled'],M['scaled_tight'],d),'held' if abs(d)<=3e-4 else 'MISSED')
ns={'__name__':'x'}; sv=sys.argv; sys.argv=['puls.py',sv[-1]]; exec(pul[:pul.index("for n in(40,):")],ns); sys.argv=sv
V={}
for w,k in(('scaled',''),('exact',EX)):
    c=ns['case'](40,0,1,k).replace('velocity_expression_x = "1 [m/s] * (1 + 0.5*sin(2*pi*t/2.0 [s]))"','velocity_value = [1.0, 0.0, 0.0]')
    a,b=c.index('algorithm = '),c.index('[turbulence]'); c=c[:a]+'algorithm = "simplec"\nconvection = "linear_upwind"\nalpha_u = 0.8\nmax_iterations = 8000\ntolerance_u = 1e-6\ntolerance_p = 1e-6\n'+c[b:]
    o='C_'+w; open(o+'.toml','w').write(c); go(o+'.toml',o); tell(o,o); V[w]=[series(o,q)[-1] for q in('p','nut')]; say('R12',w,'iterations',len(series(o,'p')),'res_u %.1e'%series(o,'res_u')[-1],'loss %.8e mean nut %.8e'%tuple(V[w]))
d=[abs(a/b-1) for a,b in zip(V['scaled'],V['exact'])]; say('R12 apart %.1e %.1e'%tuple(d),'held' if max(d)<=1e-4 else 'MISSED')
