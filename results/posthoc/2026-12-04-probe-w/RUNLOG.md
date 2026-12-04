# RUNLOG, probe-w study (coder)

post hoc: chosen after the second run's output was seen. No dataset file has been opened by the coder up to the last entry below.

## File times and hashes (stat %y; sha256sum), at the end of the synthetic validation

```
2026-12-04 01:24:57.394492977 -0500 PLAN.md
2026-12-04 01:21:59.106044767 -0500 theorist/design.js
2026-12-04 01:27:41.215536384 -0500 code/probe.rs
2026-12-04 01:27:41.197535610 -0500 code/prepare.sh
2026-12-04 01:28:43.998235696 -0500 code/place.py
2026-12-04 01:27:46.001742165 -0500 code/target/release/probe-w
2026-12-04 01:29:34.003385644 -0500 out/validate.tsv
2026-12-04 01:29:40.051645686 -0500 out/summary.md
2026-12-04 01:29:39.749632701 -0500 synthfile/real1.txt
2026-12-04 01:29:39.859637431 -0500 synthfile/real2.txt
2026-12-04 01:29:39.978642547 -0500 synthfile/place-synthetic.txt
5832af19ebff9e60d0f798d63950af6ca01abd682423450b939612edfdb26763  code/target/release/probe-w
0a9e198dd74dca28ab172d80e64d3182cb1fb3eb4bfa0455320981ce3a754ffa  out/validate.tsv
ee1e1bb0f2d36ad3267b797fd4037436899a41b24e340f652e18b7da7598b636  PLAN.md
a4e99d42a0bad1ebfd895bb776b117cac42b52fcc6961c025627d76c81c8e27c  code/probe.rs
5555733d9d28a02362469d3a126e419e9e433751c6a9d6b2e337cdcfa2547ab6  code/reuse.rs
0e065bc3b24a205eb9cc2caf22267a5f6f4a403ed327e4dbf56833090db6fb2e  code/place.py```

## Entries (2026-12-04, local time -05:00)

- 01:13 Read the generator (src/main.rs record, ar1, growth), src/data.rs (load, grid, oxygen, on_grid) and beta-check/code (study.rs, prepare.sh, run.sh). No dataset file read.
- 01:24:57 PLAN.md last written by the theorist (sha256 ee1e1bb0…b636), announced in the room afterwards.
- 01:27 code/prepare.sh: copies src/main.rs, src/data.rs, src/driver.rs, data/README.md, Cargo.lock at commit 9c153acfebc2fc6bf1fc3d1eaaa34fdc3d0ad78b (HEAD of study/probe-w; src identical to dc04f51 used by beta-check: `git diff --stat dc04f51 HEAD -- src Cargo.lock data/README.md` is empty), adds two hook lines, cuts reuse.rs (record_sd, collinearity) unchanged from beta-check/code/study.rs. Built: `cargo build --release --offline` in code/.
- 01:27 `probe-w probe hand` (check 1): W 0.007639846891288851, 2|c|/CW 0.00763984689128861.
- 01:27–01:29 `probe-w probe validate > out/validate.tsv` (30,003 series), exit 0.
- 01:29 `python3 -I code/place.py out/validate.tsv > out/summary.md` (summary, checks 4 and 5: all pass).
- 01:29 Check 6 on synthetic files: `probe-w probe write synthfile/data` (level 0.03, replicate 0, real relative names, real dialect); synthfile/hashes.md made by sha256sum; `probe-w probe real synthfile/data synthfile/hashes.md` run twice → synthfile/real1.txt, real2.txt, byte-identical; W equal to out/validate.tsv exactly. `place.py out/validate.tsv synthfile/real1.txt > synthfile/place-synthetic.txt` (exercise of the placement code on synthetic values only).
- 01:31 place.py corrected as forwarded by the theorist: `bs = band(s05, s95, Sr)`. New sha256 of place.py 1d0ca4fe64942afcc0933f68add1d42a03c4d5e1d29e81f8dbe5baee73137391. `python3 -I code/place.py out/validate.tsv synthfile/real1.txt > synthfile/place-synthetic-2.txt`: byte-identical to synthfile/place-synthetic.txt. Binary unchanged (sha256 5832af19ebff9e60d0f798d63950af6ca01abd682423450b939612edfdb26763).
- 2026-12-04T01:31:43-05:00 (before) REAL MEASUREMENT, once, after the theorist's acceptance:
  `code/target/release/probe-w probe real <dataset> <worktree>/data/README.md > out/real.txt 2>&1` exit 0
  `python3 -I code/place.py out/validate.tsv out/real.txt > out/place.txt` exit 0
  2026-12-04T01:31:43-05:00 (after; both commands took under 1 s).
  sha256 out/real.txt d568ce57ec6c44f50615dd9361ee503aeaad95902fe114cf46a5361a7a93a5be, out/place.txt a69f12d98b59006d309f58a93e0aebae07594634593f9d8fed2088460403fdb0.
  Nothing else has been run on the dataset. The optional-arm condition in out/place.txt is False: no arm.
