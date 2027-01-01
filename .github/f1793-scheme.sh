# Builds the valve test with the convection of the run $1 in place of LIMITED and prints the path of the program.
f=crates/rcfd-api/tests/vd_sst_valve_f1585.rs
git checkout -q -- $f
case $1 in
upwind_rho) s='convection = \\"upwind\\"\\n' ;;
candidate) s='convection = \\"tvd_van_albada\\"\\n' ;;
*) s= ;;
esac
if [ -n "$s" ]; then
  sed -i "s/^const LIMITED: &str = .*/const LIMITED: \&str = \"$s\";/" $f
  [ "$(git diff --numstat -- $f | cut -f1,2 | tr '\t' ' ')" = "1 1" ] || exit 1
  git diff -U0 -- $f >&2
fi
cargo test --release -p rcfd-api --test vd_sst_valve_f1585 --no-run >&2 || exit 1
cp "$(ls -t target/release/deps/vd_sst_valve_f1585-* | grep -v '\.d$' | head -1)" "valve-$1"
echo "$PWD/valve-$1"
