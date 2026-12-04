#!/bin/sh
# Copies the merged sources at commit C byte for byte, then adds two hook lines:
# driver.rs gains the child module study (so it sees every private item of the merged
# code), and main() dispatches "beta ..." to it. Nothing else differs; check.sh shows it.
set -e
C=dc04f51a20ed9fffd57748ec3640d1221e2eec6a
W=<worktree>
cd "$(dirname "$0")"
mkdir -p src data
for f in src/main.rs src/data.rs src/driver.rs data/README.md Cargo.lock; do git -C $W show $C:$f > $f; done
printf '\n#[path = "../study.rs"]\npub mod study;\n' >> src/driver.rs
sed -i 's|^        \[\] => {}$|        [cmd, rest @ ..] if cmd == "beta" => return driver::study::main(rest),\n&|' src/main.rs
for f in src/main.rs src/data.rs src/driver.rs; do git -C $W show $C:$f | diff - $f || true; done
