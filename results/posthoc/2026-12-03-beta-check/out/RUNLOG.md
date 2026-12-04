# Run log, beta-check (post hoc: chosen after the second run's output was seen)

Recorded before the first study replicate (2026-12-04T03:11:29.179Z):
PLAN.md: 2026-12-03 22:09:55.499797842 -0500 17873
c43f9078a580c8cd5d97eb70123031521bcb995fd9ad2b7eabede5e8c11724c2  <scratch>/beta-check/PLAN.md

## prepare.sh, build, record_sd test
1271a1272
>         [cmd, rest @ ..] if cmd == "beta" => return driver::study::main(rest),
3178a3179,3181
> 
> #[path = "../study.rs"]
> pub mod study;
    Finished `release` profile [optimized] target(s) in 2.66s
12dc52febe306ae4784865f7fac07403bfb419b9416cb72e0d15e88128bd1800  target/release/beta-check
29efa2ce87b383b01cc46a315be23add8f9f2c08f9171be0c3975f2d3d35267e  study.rs
run 0: record_sd == record: true
run 1: record_sd == record: true
run 2: record_sd == record: true
[stderr]

Shell cwd was reset to <worktree>

## Smoke replicate (arm 3, replicate 0; reproduced in the full run)
Command: ./target/release/beta-check beta run 3 0 1 1. Wall 15.5 s, CPU 42.8 s.

## Full run
Command (from <scratch>/beta-check/code): sh run.sh  (started 2026-12-04T03:12:13.181Z)
Arms 1-2 run 4 replicates at once, arms 3-9 run 12 at once; the order of the lines does not depend on this.
Outputs: out/arm{1..9}.tsv (header + one line per replicate), out/arm{k}.stderr (wall time per batch), out/start, out/end,
out/rerun/arm{k}.tsv (replicates 0-19 again), out/rerun/compare.txt.

## PLAN.md after Change 1 (appended by the theorist during the run; text above "## Changes" unchanged)
Previous: sha256 c43f9078a580c8cd5d97eb70123031521bcb995fd9ad2b7eabede5e8c11724c2 (mtime 2026-12-03 22:09:55.4998 -0500)
Now: 2026-12-03 22:12:58.765626960 -0500
23bd08fea4d4afab1b267955d25b4e04a464f067b7bcbaf408fe160ade223aef  <scratch>/beta-check/PLAN.md

## Run finished
Main run: 2026-12-03T22:11:52-05:00 to 2026-12-04T00:42:41-05:00; rerun (replicates 0-19 of every arm) ended 2026-12-04T01:00:26-05:00.
rerun/compare.txt: all 9 arms byte-identical.
Tables: python3 -I tables.py ../out > ../out/TABLES.md

## sha256 after the run
29efa2ce87b383b01cc46a315be23add8f9f2c08f9171be0c3975f2d3d35267e  code/study.rs
9b75346690587a0f164e00b6c5b04593bdb67ed6c101d1f2d304ad77b29f909a  code/tables.py
6d711acdb1be3d7fa27be9dc6a5ffed6aad77e15e274eefb652641943cca9892  code/prepare.sh
90438de9606395da3fbcd05836d02e60a33cd44481d09e3fb9dc4d094bb3a136  code/run.sh
12dc52febe306ae4784865f7fac07403bfb419b9416cb72e0d15e88128bd1800  code/target/release/beta-check
ebf391209bec0c7624934679da0f7e88220f837e0e11e3905f47e842cadc1b76  out/arm1.tsv
8787b8942075786fe6281aa2f3a1a00375577ab607ae3504f873ab8bd0665edd  out/arm2.tsv
29eb3b83dd8d7c976bbdcb68493c8c60feca8a34527f243843fc51371d6cb437  out/arm3.tsv
b818b8641838e5be543ab34560e75770018579d1f9579e6231f301d92b129966  out/arm4.tsv
1efbc00ac2d6e4b2bf8185de88e5204ff7c0ee1df46d82757b0ff89dc0077818  out/arm5.tsv
f89d506b74a25f893c996391370c04361b07a4ee071edea711522a3c4477b628  out/arm6.tsv
176e12085d2eb7fc619fb1d1337b29cae847494651b9795fa47b5647372883d0  out/arm7.tsv
a6eb58651bcb82bbc61237ced8513130b599d1d7cecfa675ee64c6d5639d1361  out/arm8.tsv
517d5e5b44c4bd9c0749c4cf0c60596763ca96c9888f01abb2be0739a3e82fdb  out/arm9.tsv
8086c08315fbd046569409e80f6df715e9fe3d1349ace583e548e495d8580c9c  out/TABLES.md
23bd08fea4d4afab1b267955d25b4e04a464f067b7bcbaf408fe160ade223aef  PLAN.md
