E=$(ls target/release/deps/diag_f1585-* | grep -v '\.d$' | head -1)
export TIE=1 BOUND=1 PHI=1
mkdir -p out
go(){ n=$1; t=$2; shift 2; u=""; case "$*" in *BOUND=0*) u="-u BOUND"; set -- "${@/BOUND=0/}";; esac; echo "env $u $* timeout 1500 $E --nocapture $t > out/$n.txt 2>&1"; }
{ go a1 g_bench COMP=1 FIRST=6e-3 RMT=1
  go b1 g_bench COMP=1 FIRST=1e-5 RMT=1
  go c1 g_bench FIRST=5e-2 RMT=1
  go v1 g_bench FIRST=6e-3 VORTEX=20 RMT=1
  go u1 t1_ RHOUP=1 RMT=1
  go w1 t1_ BJ=1 RMT=1
  go a08 g_bench COMP=1 FIRST=6e-3 RMT=0.8
  go b08 g_bench COMP=1 FIRST=1e-5 RMT=0.8
  go c08 g_bench FIRST=5e-2 RMT=0.8
  go v08 g_bench FIRST=6e-3 VORTEX=20 RMT=0.8
  go u08 t1_ RHOUP=1 RMT=0.8
  go w08 t1_ BJ=1 RMT=0.8
  go a06 g_bench COMP=1 FIRST=6e-3 RMT=0.6
  go b06 g_bench COMP=1 FIRST=1e-5 RMT=0.6
  go c06 g_bench FIRST=5e-2 RMT=0.6
  go v06 g_bench FIRST=6e-3 VORTEX=20 RMT=0.6
  go u06 t1_ RHOUP=1 RMT=0.6
  go w06 t1_ BJ=1 RMT=0.6
  go a04 g_bench COMP=1 FIRST=6e-3 RMT=0.4
  go b04 g_bench COMP=1 FIRST=1e-5 RMT=0.4
  go c04 g_bench FIRST=5e-2 RMT=0.4
  go v04 g_bench FIRST=6e-3 VORTEX=20 RMT=0.4
  go u04 t1_ RHOUP=1 RMT=0.4
  go w04 t1_ BJ=1 RMT=0.4
  go z_nobound g_bench COMP=1 FIRST=1e-5 RMT=0.6 BOUND=0
  go v2 g_bench FIRST=2e-2 VORTEX=20
} > jobs.txt
xargs -P 4 -I{} bash -c '{}' < jobs.txt
for f in out/*.txt; do echo "== $f unsettled $(grep -acE 'resting step|  step:' $f)"; grep -aE "resting step|  step:|^G|passes|y\+ tenth|T1 |T2 |panick|called|result" $f | cut -c1-260 | awk '/step/{if(k++<4)print;next}{print}'; done
