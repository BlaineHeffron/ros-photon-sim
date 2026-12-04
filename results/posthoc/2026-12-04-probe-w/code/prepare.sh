#!/bin/sh
# Copies the merged sources at commit C byte for byte (as beta-check/code/prepare.sh does),
# then adds two hook lines: driver.rs gains the child module probe (../probe.rs), and main()
# dispatches "probe ..." to it. reuse.rs is cut, unchanged, from beta-check/code/study.rs:
# record_sd and collinearity. The diffs against the commit are printed at the end.
set -e
C=9c153acfebc2fc6bf1fc3d1eaaa34fdc3d0ad78b
W=<worktree>
B=<scratch>/beta-check/code/study.rs
cd "$(dirname "$0")"
mkdir -p src data
for f in src/main.rs src/data.rs src/driver.rs data/README.md Cargo.lock; do git -C $W show $C:$f > $f; done
printf '\n#[path = "../probe.rs"]\npub mod probe;\n' >> src/driver.rs
sed -i 's|^        \[\] => {}$|        [cmd, rest @ ..] if cmd == "probe" => return driver::probe::main(rest),\n&|' src/main.rs
{ awk '/^\/\/\/ `record` of main.rs/,/^}/' $B; echo; awk '/^\/\/\/ Correlation of u_i/,/^}/' $B; } > reuse.rs
for f in src/main.rs src/data.rs src/driver.rs; do git -C $W show $C:$f | diff - $f || true; done
