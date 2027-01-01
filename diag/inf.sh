cargo build --release -p rcfd-cli
for i in 0 1 2 3; do echo "== inf$i"; timeout 600 target/release/rcfd run diag/inf$i.toml > o.txt 2>&1; echo "exit code $?"; tail -5 o.txt | cut -c1-900; done
