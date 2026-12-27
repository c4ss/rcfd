"""The text changes of ADR 1590, amendment 2, on top of patch.py"""
p='crates/rcfd-api/tests/fan_free_standing_f1427.rs'
t=open(p,encoding='utf-8',newline='').read()
for a,b in [('if is_room { 6000 } else { 8000 }','if is_room { 4500 } else { 2000 }'),('            if rest {','            if rest && round == rounds {'),('const ROUNDS: usize = 8;','const ROUNDS: usize = 7;')]:
    assert t.count(a)==1,a; t=t.replace(a,b)
open(p,'w',encoding='utf-8',newline='').write(t)
