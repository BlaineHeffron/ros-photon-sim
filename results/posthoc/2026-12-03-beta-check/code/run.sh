#!/bin/sh
# Full study run (PLAN Section 4), then the reproducibility rerun of replicates 0-19.
set -e
cd "$(dirname "$0")"
X=./target/release/beta-check
O=../out
mkdir -p $O/rerun
date -Is > $O/start
for k in 1 2 3 4 5 6 7 8 9; do
  w=12; [ $k -le 2 ] && w=4
  { $X beta header; $X beta run $k 0 300 $w; } > $O/arm$k.tsv 2> $O/arm$k.stderr
done
date -Is > $O/end
for k in 1 2 3 4 5 6 7 8 9; do
  { $X beta header; $X beta run $k 0 20 12; } > $O/rerun/arm$k.tsv 2> $O/rerun/arm$k.stderr
  head -n 21 $O/arm$k.tsv | cmp - $O/rerun/arm$k.tsv && echo "arm $k: replicates 0-19 byte-identical" >> $O/rerun/compare.txt || echo "arm $k: DIFFER" >> $O/rerun/compare.txt
done
date -Is > $O/rerun/end
