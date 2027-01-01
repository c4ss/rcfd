# F-1807 (ADR 1863) part A: bend W, one change per run. usage: parta.py <exe>
import sys; src=open('study.py').read(); i=src.index("full.make(4,"); exec(src[:i])
from collections import Counter
half.make(20,R,'hex','duct.msh',[]); med=lambda v:float(np.median(v)); M={}
text=fine(half.CASE).format(key='',turb=EX)
for name,mode in(('A0',''),('A1','A1:500'),('A2','A2:0'),('A3','A3:500'),('A4','A1:1000')):
    os.environ['F07']=mode; open(name+'.toml','w').write(text); rc,dt=go(name+'.toml',name,'--max-iterations',int(os.environ.get('ITS','3000')))
    if rc not in(0,5,8): say(name,'exit',rc,open(name+'.log').read()[-300:]); continue
    ru,rp,l=series(name,'res_u'),series(name,'res_p'),[2*v for v in series(name,'p')]; H,U=[],[]
    for q in open(name+'.log'):
        if q.startswith('R07H'): H.append([int(v) for v in q.split()[1:]])
        if q.startswith('R07U'): U.append([float(v) for v in q.split()[1:]])
    e=l[-500:]; M[name]=sum(e)/len(e); rest=rc==0 or (med(ru[-500:])<=1e-6 and med(rp[-500:])<=1e-6)
    say(name,mode or 'nothing changed','exit',rc,'iterations',len(l),'%.0f s'%dt,'AT REST' if rest else 'NOT at rest','median of the last 500: res_u %.1e res_p %.1e, last %.1e %.1e'%(med(ru[-500:]),med(rp[-500:]),ru[-1],rp[-1]),'loss %.6f, %.6f to %.6f'%(M[name],min(e),max(e)))
    h=H[-500:]; say(name,'held %d to %d, iterations with a cell changing sides %d of %d, cells changing in one: median %d largest %d'%(min(x[1] for x in h),max(x[1] for x in h),sum(x[2]>0 for x in h),len(h),med([x[2] for x in h]),max(x[2] for x in h)))
    u=U[-500:]; top=Counter(int(x[1]) for x in u).most_common(3); say(name,'largest change of velocity in an iteration, median %.1e; cells most often:'%med([x[2] for x in u]),' | '.join('cell %d, %d times, at %.3f %.3f %.3f, y+ %s'%(c,k,*next(x[3:6] for x in u if x[1]==c),'%.2f to %.2f'%(min(x[6] for x in u if x[1]==c),max(x[6] for x in u if x[1]==c)) if any(x[6]>=0 for x in u if x[1]==c) else 'not a wall cell') for c,k in top))
if 'A1' in M and 'A4' in M: say('A4 against A1: loss %.1e apart'%(M['A4']/M['A1']-1))
for k in('A1','A2','A3'):
    if k in M and 'A0' in M: say(k,'against A0: loss %.1e'%(M[k]/M['A0']-1))
