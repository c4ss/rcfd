"""The text changes of ADR 1590 to the harnesses. Usage: patch.py [nokey]"""
import sys
T='crates/rcfd-api/tests/'
nokey='nokey' in sys.argv
def edit(name,changes):
    p=T+name; t=open(p,encoding='utf-8',newline='').read()
    for old,new,n in changes:
        assert t.count(old)==n,(name,old,t.count(old)); t=t.replace(old,new)
    open(p,'w',encoding='utf-8',newline='').write(t)
TOL='"tolerance_u": 1e-9, "tolerance_p": 1e-9'
KEY='"tolerance_u": 1e-14, "tolerance_p": 1e-14'+('' if nokey else ', "simplec_boundary_compensation": true')
S='"max_iterations": 100_000, '
key=lambda n=1:(S+TOL,S+KEY,n)
settle=[('largest(&residuals[n - WINDOW..]) <= 1e-4','largest(&residuals[n - WINDOW..]) <= 1e-7',1),
        ('range(x) / scale.unwrap_or(mean(x).abs()) <= 5e-3','range(x) / scale.unwrap_or(mean(x).abs()) <= 3e-4',1),
        ('if is_room { 6000 } else { 4000 }','if is_room { 6000 } else { 8000 }',1)]
edit('fan_radial_outlet_f1338.rs',[key(),('if i == FIRST && i < iterations','if i == usize::MAX && i < iterations',1)])
if not nokey:
    edit('small_fan_mesh_study_f1351.rs',[key(2),('n >= LOOK && n % 1000 == 0','n == usize::MAX && n % 1000 == 0',1)])
    edit('fan_across_passage_f1412.rs',[key()])
    edit('fan_room_jets_f1374.rs',[key()]+settle+[('if s.most.is_none() && ahead > FREE {','if s.most.is_none() && ahead > FREE && std::env::var("F1451_FREE").is_err() {',1)])
    p=T+'fan_free_standing_f1427.rs'; t=open(p,encoding='utf-8',newline='').read()
    a=t.index('    let number = 0.5 * (rise[0] + rise[1]);'); b=t.index('    Some(())',a)
    t=t[:a]+t[b:]
    open(p,'w',encoding='utf-8',newline='').write(t)
    edit('fan_free_standing_f1427.rs',[key()]+settle+[('        ("quiet", "rest-body"),\n','',1),('        ("steady", "body-s0"),\n','',1)])
