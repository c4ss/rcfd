#!/usr/bin/env bash
# O1: restart files at constant density, the program of main (old) against this one (new); each carries on the other's.
cd o1 || exit 9
W='[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
'
M='[mesh]
generator = "box_2d"
nx = 24
ny = 24
lx = 1.0
ly = 1.0
[physics]
nu = 0.01
'
S='[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 1000
tolerance_u = 1e-14
tolerance_p = 1e-14
'
P='[solver]
algorithm = "piso"
time_scheme = "bdf2"
convection = "upwind"
dt = 0.005
end_time = 10.0
'
echo "$M$W$S" > laminar.toml
echo "$M$W$S[energy]
enabled = true" > energy.toml
echo "$M$W$S[turbulence]
model = \"k_omega_sst\"
k_initial = 0.01
omega_initial = 10.0" > sst.toml
echo "$M$W$S[turbulence]
model = \"k_epsilon\"
k_initial = 0.01
epsilon_initial = 0.01" > ke.toml
echo "$M$W$P" > piso.toml
# the moving lid asks the two models for a turbulence length
sed -i "s/^velocity_value.*/&\nturbulence_length = 0.07/" sst.toml ke.toml
bad=0
for c in laminar energy sst ke piso; do
  for p in old new; do ./$p.exe run $c.toml --max-steps 10 --out $c.$p > $c.$p.log 2>&1; echo "$c $p exit $?"; done
  cmp $c.old/restart.rcfd $c.new/restart.rcfd && echo "O1 $c: equal, $(wc -c < $c.new/restart.rcfd) bytes" || bad=1
  ./new.exe run $c.toml --max-steps 10 --continue-from $c.old/restart.rcfd --out $c.a > $c.a.log 2>&1 || { tail -3 $c.a.log; }
  ./old.exe run $c.toml --max-steps 10 --continue-from $c.new/restart.rcfd --out $c.b > $c.b.log 2>&1 || { tail -3 $c.b.log; }
  cmp $c.a/restart.rcfd $c.b/restart.rcfd && echo "O1 $c carried on: equal" || bad=1
done
# the old program and a file of the gas
cat > gas.toml <<X
$(echo "$M" | sed 's/nu = 0.01//; s/\[physics\]//')
[fluid]
density = "ideal_gas"
mode = "low_mach"
viscosity = 1e-2
[energy]
enabled = true
[initial]
temperature = 300.0
$W$S
X
./new.exe run gas.toml --max-steps 5 --out gas.new > gas.log 2>&1; echo "gas new exit $?"; ls gas.new/restart.rcfd || bad=1
./old.exe run gas.toml --max-steps 5 --continue-from gas.new/restart.rcfd --out gas.old; echo "gas old exit $?"
./old.exe run laminar.toml --max-steps 5 --continue-from gas.new/restart.rcfd --out gas.old; echo "laminar old with a gas file exit $?"
exit $bad
