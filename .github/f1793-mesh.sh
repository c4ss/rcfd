# One held valve of F-1793 (ADR 1849, amendment 4): `bash f1793-mesh.sh RUN FINE [seconds]`; $E is the test built for RUN.
n=$1_$2
export PASS_LOG=1 F1585_RESULTS=$PWD/results_$1 F1585_RUNS=mesh_4_$2
mkdir -p "results_$1"
case $1 in
flux) export TRIAL_FLUID='pressure_upwind = "flux"' ;;
upwind_rho) export TRIAL_FLUID='density_scheme = "upwind"' ;;
candidate) export TRIAL_FLUID='density_scheme = "upwind"
pressure_upwind = "flux"' ;;
esac
timeout "${3:-20000}" "$E" --ignored --nocapture --exact runs_by_name > "$n.txt" 2>&1
echo "ended with $?" >> "$n.txt"
[ -f "results_$1/mesh_4_$2.txt" ] && sed 's/^/HELD /' "results_$1/mesh_4_$2.txt" >> "$n.txt"
exit 0
