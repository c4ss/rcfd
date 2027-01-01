E=$(ls target/release/deps/diag_f1585-* | grep -v '\.d$' | head -1)
export TIE=1 BOUND=1 PHI=1
mkdir -p out
go(){ n=$1; t=$2; shift 2; echo "env $* timeout 1500 $E --nocapture $t > out/$n.txt 2>&1"; }
{ go a_sst g_bench COMP=1 FIRST=6e-3
  go a_lam g_bench COMP=1 FIRST=6e-3 LAM=1
  go a_pup g_bench COMP=1 FIRST=6e-3 PUP=1
  go a_lampup g_bench COMP=1 FIRST=6e-3 LAM=1 PUP=1
  go a_up g_bench COMP=1 FIRST=6e-3 UP=1 RHOUP=1
  go a_uppup g_bench COMP=1 FIRST=6e-3 UP=1 RHOUP=1 PUP=1
  go a_bj g_bench COMP=1 FIRST=6e-3 BJ=1
  go a_au g_bench COMP=1 FIRST=6e-3 AU=0.7
  go a_low g_bench FIRST=6e-3
  go a_top g_bench COMP=1 FIRST=6e-3 WATCH=1 STEPS=4
  go h_50 g_bench FIRST=5e-2
  go h_20 g_bench FIRST=2e-2
  go t_up t1_ RHOUP=1
  go t_uppup t1_ RHOUP=1 PUP=1
  go t_bj t1_ BJ=1
  go t_lamup t1_ LAM=1 RHOUP=1 LAST=159
  go t_lamlu t1_ LAM=1 LAST=159
} > jobs.txt
xargs -P 4 -I{} bash -c '{}' < jobs.txt
for f in out/*.txt; do echo "== $f unsettled $(grep -acE 'resting step|  step:' $f)"; grep -aE "resting step|  step:|^G|T1 |T2 |panick|called|result" $f | cut -c1-260 | awk '/step/{if(k++<4)print;next}{print}'; done
L=$(grep -an "resting step" out/a_top.txt | tail -1 | cut -d: -f1); head -${L:-1} out/a_top.txt | grep -a TOP | tail -6
head -${L:-1} out/a_top.txt | grep -a FLOW | tail -3
