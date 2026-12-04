# Post hoc steps

Two studies made after the second real-data run, published here as cleaned copies of their local working directories:

- [`2026-12-03-beta-check/`](2026-12-03-beta-check/): "REPORT: synthetic check of the negative oxygen exponent" (`REPORT.md`, plan `PLAN.md`).
- [`2026-12-04-probe-w/`](2026-12-04-probe-w/): "REPORT: the independent variation of the real oxygen probe" (`REPORT.md`, plan `PLAN.md`).

Both carry the label **post hoc: chosen after the second run's output was seen.**

## Standing, in the words of the reports

- Synthetic check: "This study changes no registered verdict. It runs on synthetic series only. The simulator is a hypothesis, not evidence. Each number below is a frequency under a stated synthetic truth and this repository's generator. None of them says what the real exponent is." (`REPORT.md`, opening). "This is a post hoc self-consistency check, not a test. It changes no registered verdict." (Section 7)
- Probe measurement: "This study changes no registered verdict and is not a test. The simulator is a hypothesis, not evidence. Nothing here says whether the real oxygen exponent is zero, and nothing here claims a mechanism." (`REPORT.md`, opening). "Nothing about the real exponent, and nothing about why the probe varies as it does." (Section 7)

## State of knowledge (probe measurement)

Quoted from the "State of knowledge" section of `2026-12-04-probe-w/REPORT.md`, with the dataset path as a placeholder:

> On 2026-12-04 at 01:31:43 −05:00, the program `code/target/release/probe-w` (sha256 5832af19…6763) opened three dataset files, once, through the repository's reader `data::load`. No participant opened them in any other way. The files, under &lt;dataset&gt;/, were:
> - `Fig4/4a/a_bioreactor_yeast-wt-YPD_probes.csv`
> - `Fig4/4a/b_bioreactor_yeast-wt-YPD_probes.csv`
> - `Fig4/4a/c_bioreactor_yeast-wt-YPD_probes.csv`
>
> The reader parses all five columns of each file. Only column 1 (time) and column 3 (pO₂) enter any statistic or output. No photon file was opened, and `run` and `check` were not run on the dataset.
>
> The numbers that were looked at are:
> - per file, its SHA-256 (matching data/README.md), its row count (284, 238, 208) and "layout ok";
> - per run, Ŵ, K and σ_lin as in Section 3;
> - the quantities `place.py` derived from these and the synthetic validation, as in Section 4: fractions at or below, ŵ*, [w_lo, w_hi], ŵ^I, [w^I_lo, w^I_hi], the placements, the agreement and the optional-arm condition.
>
> No pO₂ value, time, hourly mean, second difference, bin value or Jacobian column of the real series was printed, plotted or looked at. Before the files were opened, the theorist's knowledge of the probes was limited to what PLAN §9 lists, all of it from the repository.

## Placeholders and cleaning

Absolute local paths were replaced by placeholders: `<worktree>` for the repository worktree the study used, `<dataset>` for the dataset directory, `<scratch>` for the local scratch directory that held both studies; the part of each path inside the repository, the dataset or the scratch directory is kept. One room-message identifier was dropped, in two places: `, room message <id>` in `2026-12-04-probe-w/REPORT.md` and ` (<id>)` in `2026-12-04-probe-w/RUNLOG.md`. Nothing else was changed. At five places a bare placeholder stands outside a code span: `2026-12-04-probe-w/REPORT.md` line 160 and `2026-12-03-beta-check/out/RUNLOG.md` lines 5, 22, 28 and 36; a rendered Markdown view does not show the placeholder there, and the raw file does. In `2026-12-04-probe-w/RUNLOG.md` the closing code fence stands at the end of line 24, as in the local original, and not on a line of its own; a rendered Markdown view therefore shows lines 25 to 41 inside the code block, and the raw file shows them as written.

The reports and run logs state SHA-256 values of plans, code and outputs as evidence of the order of work. Those values refer to the local originals. A cleaned file no longer has the hash of its original; both are given below. Every file not listed as cleaned is byte-identical to its local original.

Four stated values refer to files that are not published here:

- the two binaries, `code/target/release/beta-check` (`12dc52febe306ae4784865f7fac07403bfb419b9416cb72e0d15e88128bd1800`) and `code/target/release/probe-w` (`5832af19ebff9e60d0f798d63950af6ca01abd682423450b939612edfdb26763`): no build product is published;
- `PLAN.md` of the synthetic check before Change 1 (`c43f9078a580c8cd5d97eb70123031521bcb995fd9ad2b7eabede5e8c11724c2`, "Previous" in `out/RUNLOG.md`): the published `PLAN.md` is the one after Change 1 (`23bd08fea4d4afab1b267955d25b4e04a464f067b7bcbaf408fe160ade223aef`);
- `code/place.py` of the probe measurement before the correction logged at 01:31 in `RUNLOG.md` (`0e065bc3b24a205eb9cc2caf22267a5f6f4a403ed327e4dbf56833090db6fb2e`): the published file is the corrected one (`1d0ca4fe64942afcc0933f68add1d42a03c4d5e1d29e81f8dbe5baee73137391`).

### Cleaned

| File | SHA-256 of the local original | SHA-256 of the published copy | Lines changed |
|---|---|---|---|
| `2026-12-03-beta-check/code/prepare.sh` | `6d711acdb1be3d7fa27be9dc6a5ffed6aad77e15e274eefb652641943cca9892` | `cc66494b67ee34b9c7d75e1290db0000e5e6d67288547521dda10261ae743d33` | 1 |
| `2026-12-03-beta-check/out/RUNLOG.md` | `a33c00dd3b3187eb3759373a702d304c2abcdf459920f049815ff4075686438f` | `5f0d3d1fb085169c93c13d61518163355bd797477a190763990ef1d4c2853114` | 4 |
| `2026-12-04-probe-w/code/prepare.sh` | `13fa1a3ecf67997121ef11f0ef84fab09f197b83d2995e61cc9f620394139b92` | `9b208952dcb5aa603619a3545347834403b2538b85e52f58f966af25b641ef77` | 2 |
| `2026-12-04-probe-w/REPORT.md` | `fac70b87e6aaf1ff87fc589d86228c71c805a528f697d457f0004b9e2de73fbc` | `c22cb9b0b6786b97c1538b0aaec8285eb306130ee378bbc12bdd56a2434beb42` | 3 |
| `2026-12-04-probe-w/RUNLOG.md` | `10ca7ee4b629f5e8a991102ad87d292212618a91155eaa144c35a39802d8e0ff` | `3c6e96038be3555a456dad2ea0dcef0ae6b95e5ccadb20ae4b4546ce9a9a9295` | 2 |

### Verbatim

- `2026-12-03-beta-check/`: `code/build.rs`, `code/Cargo.toml`, `code/run.sh`, `code/study.rs`, `code/tables.py`, `out/arm1.stderr`, `out/arm1.tsv`, `out/arm2.stderr`, `out/arm2.tsv`, `out/arm3.stderr`, `out/arm3.tsv`, `out/arm4.stderr`, `out/arm4.tsv`, `out/arm5.stderr`, `out/arm5.tsv`, `out/arm6.stderr`, `out/arm6.tsv`, `out/arm7.stderr`, `out/arm7.tsv`, `out/arm8.stderr`, `out/arm8.tsv`, `out/arm9.stderr`, `out/arm9.tsv`, `out/end`, `out/rerun/arm1.stderr`, `out/rerun/arm1.tsv`, `out/rerun/arm2.stderr`, `out/rerun/arm2.tsv`, `out/rerun/arm3.stderr`, `out/rerun/arm3.tsv`, `out/rerun/arm4.stderr`, `out/rerun/arm4.tsv`, `out/rerun/arm5.stderr`, `out/rerun/arm5.tsv`, `out/rerun/arm6.stderr`, `out/rerun/arm6.tsv`, `out/rerun/arm7.stderr`, `out/rerun/arm7.tsv`, `out/rerun/arm8.stderr`, `out/rerun/arm8.tsv`, `out/rerun/arm9.stderr`, `out/rerun/arm9.tsv`, `out/rerun/compare.txt`, `out/rerun/end`, `out/start`, `out/TABLES.md`, `PLAN.md`, `REPORT.md`, `theorist/lin2.js`, `theorist/lin2.txt`, `theorist/lin.js`, `theorist/lin.txt`, `theorist/tab.js`, `theorist/tab.txt`.
- `2026-12-04-probe-w/`: `code/build.rs`, `code/Cargo.toml`, `code/place.py`, `code/probe.rs`, `code/reuse.rs`, `out/place.txt`, `out/real.txt`, `out/summary.md`, `out/validate.stderr`, `out/validate.tsv`, `PLAN.md`, `synthfile/data/Fig4/4a/a_bioreactor_yeast-wt-YPD_probes.csv`, `synthfile/data/Fig4/4a/b_bioreactor_yeast-wt-YPD_probes.csv`, `synthfile/data/Fig4/4a/c_bioreactor_yeast-wt-YPD_probes.csv`, `synthfile/hashes.md`, `synthfile/place-synthetic-2.txt`, `synthfile/place-synthetic.txt`, `synthfile/real1.txt`, `synthfile/real2.txt`, `theorist/design.js`, `theorist/design.txt`.

### Added for publication

- `2026-12-03-beta-check/code/sources.patch` and `2026-12-04-probe-w/code/sources.patch` (see below), and this README.

## Synthetic probe files

`2026-12-04-probe-w/synthfile/data/` is **synthetic**. Its files carry the names of the real probe files. Check 6 of the report: "The real reading path was run on synthetic files: level 0.03, replicate 0, written in the real dialect under `synthfile/data` and read by `probe real`." Their SHA-256 values differ from those `data/README.md` lists for the real files of the same names:

| File | SHA-256 here (synthetic) | SHA-256 in `data/README.md` (real) |
|---|---|---|
| `Fig4/4a/a_bioreactor_yeast-wt-YPD_probes.csv` | `b4aa4541cfbfaa97e1accf49dec634d8d569ff7a954097d3be65f2ab8f98ea28` | `86cf21b55e4e162905a25d66e9c4516ff23043ea74ea90ad4605fd9432b2bf57` |
| `Fig4/4a/b_bioreactor_yeast-wt-YPD_probes.csv` | `ce11b5212151443fa8eef92da4d890ceb42efef3bb8a4c145fafb1e541f4bd36` | `6c69f18ec6e81ad233151a62eb094cef311f98f7eae551a7fb5e8bf8e6883723` |
| `Fig4/4a/c_bioreactor_yeast-wt-YPD_probes.csv` | `e663314c8824b759ff20a794ea8e9a2497a027391f86db1e552ac3edb0ca6a8d` | `b3c4b220ba73c6e5a03727c02e89415395762fcd72c6507378cb1e61508f808c` |

## Rebuilding the harnesses

Each `code/` directory held a copy of `src/main.rs`, `src/data.rs`, `src/driver.rs`, `data/README.md` and `Cargo.lock` from a repository commit, with study hooks, beside the study's own files. That copy is not published; `code/sources.patch` is its difference from the commit:

- `2026-12-03-beta-check/code/`: commit `dc04f51a20ed9fffd57748ec3640d1221e2eec6a`. The patch adds the dispatch line `beta` to `src/main.rs`, the module `study` (`../study.rs`) to `src/driver.rs`, and replaces the package entry `ros-photon-sim` by `beta-check` in `Cargo.lock`.
- `2026-12-04-probe-w/code/`: commit `9c153acfebc2fc6bf1fc3d1eaaa34fdc3d0ad78b`. The patch adds the dispatch line `probe` to `src/main.rs`, the module `probe` (`../probe.rs`) to `src/driver.rs`, and replaces the package entry `ros-photon-sim` by `probe-w` in `Cargo.lock`. `reuse.rs` is published as made by `prepare.sh` from the beta-check `study.rs`.

`src/data.rs` and `data/README.md` are unchanged from the commit. To rebuild, from a copy of the published `code/` directory, with `<commit>` as above:

```
git -C <worktree> archive <commit> src/main.rs src/data.rs src/driver.rs data/README.md Cargo.lock | tar -x
git apply sources.patch
cargo build --release
```

This gives byte for byte the sources the study was built from. `prepare.sh` is the script that made them originally; it reads from a local worktree and the scratch directory, so its paths are placeholders here. The commands of each run are in its `REPORT.md` and run log.

## Not published

The earlier synthetic studies behind Amendments 4 and 5 of the specification remain unpublished, apart from their conditions in [`../synthetic-study-conditions.md`](../synthetic-study-conditions.md).
