export E=$(ls target/release/deps/diag_f1585-* | grep -v '\.d$' | head -1)
export TIE=1 BOUND=1 PHI=1
mkdir -p out
go(){ n=$1; t=$2; shift 2; u=""; case "$*" in *BOUND=0*) u="-u BOUND"; set -- "${@/BOUND=0/}";; esac; echo "env $u $* timeout 5000 $E --nocapture $t > out/$n.txt 2>&1"; }
{ go a_keep g_bench COMP=1 FIRST=6e-3 KEEP=1
  go b_keep g_bench COMP=1 FIRST=1e-5 KEEP=1
  go c_keep g_bench FIRST=5e-2 KEEP=1
  go h_keep g_bench FIRST=2e-2 KEEP=1
  go d_keep g_bench FIRST=6e-3 KEEP=1
  go v_keep g_bench FIRST=6e-3 VORTEX=20 KEEP=1
  go vc_keep g_bench COMP=1 FIRST=6e-3 VORTEX=20 KEEP=1
  go vc g_bench COMP=1 FIRST=6e-3 VORTEX=20
  go v2 g_bench FIRST=2e-2 VORTEX=20
  go v5 g_bench FIRST=5e-2 VORTEX=20
  go t_up t1_ RHOUP=1 KEEP=1 ONLY=80,40
  go t_bj t1_ BJ=1 KEEP=1 ONLY=80,40
  go t_un t1_ KEEP=1 ONLY=80,40
  go k_bj keep_ COMP=1 FIRST=6e-3 BJ=1
  go k_up keep_ COMP=1 FIRST=6e-3 UP=1
  go k_lo keep_ FIRST=6e-3 BJ=1
  for m in 84,42 78,42 80,44; do go only_$m t1_ RHOUP=1 ONLY=$m; done
} > jobs.txt
xargs -P 4 -I{} bash -c '{}' < jobs.txt
for f in out/*.txt; do echo "== $f unsettled $(grep -acE 'resting step|  step:' $f)"; grep -aE "resting step|  step:|^G|^KEEP|passes|y\+ tenth|T1 |panick" $f | cut -c1-220 | awk '/step/{if(k++<5)print;next}{print}'; done
