# F-1813 (ADR 1869) amendment 5: reads what the twin hierarchies wrote
import sys,collections,re
def say(*a): print('RESULT',*a,flush=True)
for p in sys.argv[1:]:
    try: L=[l.split() for l in open(p,encoding='utf8')]
    except OSError as x: say(p,x); continue
    B=[l for l in L if l[1]=='BUILD']; C=[l for l in L if l[1]=='CYCLES']
    say('==',p,'hierarchies',len(B),'DIFFER',sum(l[2]!='same' for l in B),'| cycles compared',sum(int(l[3]) for l in C),'DIFFER',sum(int(l[4]) for l in C),'| tests',len({l[0] for l in B}))
    for l in L:
        if 'DIFFER' in l[1:3]: say('  DIFFER',' '.join(l)[:300])
    who=collections.defaultdict(lambda:[0,set(),[]])
    for l in B:
        lev=[tuple(map(int,q.split(':'))) for q in l[4].split(',')]; e=sum(q[1] for q in lev[1:]); z=sum(q[2] for q in lev[1:]); w=who[l[3]]; w[0]+=1; w[1].add(l[0])
        if lev[0][0]>2000 and e: w[2].append((z/e,sum(q[1] for q in lev)/lev[0][1],lev[0][0],l[0]))
    for k,(n,t,q) in sorted(who.items()):
        q.sort(); say('caller',k,'built',n,'in tests',len(t),('| above 2000 cells %d: share of zeros least %.3f median %.3f most %.3f (%s, %d cells, complexity %.2f)'%(len(q),q[0][0],q[len(q)//2][0],q[-1][0],q[-1][3],q[-1][2],q[-1][1])) if q else '| none above 2000 cells')
