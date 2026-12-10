# Records of the real-data runs

Each directory records one run of the program on the dataset of [Vahalova2021]: of the driver (`run`) in the first two, of `exclusion` in the third. The first two records were first committed locally on 2026-12-02 and 2026-12-03 and are published here as new commits. These files are verbatim: `run.stdout`, `run.stderr`, `run.exit`, `run.walltime`, `check.stdout`, `check.stderr` and `check.exit` in the first two directories, and `comparison-with-first-run.md`. In `README.md`, `commands.txt` and `build.txt` of the first record, and in `README.md`, `commands.txt`, `build.log` and `build-and-machine.txt` of the second, absolute local paths were replaced by placeholders: `<worktree>` for the worktree of the run, `<dataset>` for the dataset directory, and `<scratch>/pr4_table.txt` for a file in a session scratch directory. Nothing else was changed. Statements inside the records that they are local, not pushed or not published were true when the records were written. "The simulator this document specifies is a hypothesis, not evidence." (`docs/model-spec.md`, Status)

- [`2026-12-02-first-run/`](2026-12-02-first-run/): the first real-data run, made on 2026-12-02 from build a9d34e3. Its README states that it was run under `docs/model-spec.md` as amended through Amendment 3. It was written before Amendments 4 to 6 existed, so it does not mention them.
- [`2026-12-03-second-run/`](2026-12-03-second-run/): the second real-data run, made on 2026-12-03 from build dc04f51. Its README states that it was run under `docs/model-spec.md` as amended through Amendment 6. [`comparison-with-first-run.md`](2026-12-03-second-run/comparison-with-first-run.md) in that directory is the comparison of the second run with the first.
- [`2026-12-10-exclusion-run/`](2026-12-10-exclusion-run/): the one run of `exclusion` (Section 7 of `docs/exclusion-tests-spec.md`, with Amendment 1 in force), made on 2026-12-10 from build b26d645, with the pre-check by `run` that preceded it. Its files are kept as the files of the second record were: `exclusion.*`, `precheck.*` and `machine-check.txt` are verbatim; in `README.md`, `commands.txt`, `build.log` and `build-and-machine.txt` absolute local paths are replaced by placeholders, as its README states.

The conditions of the synthetic studies behind Amendments 4 and 5 of the specification are given in [`synthetic-study-conditions.md`](synthetic-study-conditions.md).
The two post hoc steps after the second run, a synthetic check of the oxygen exponent and a measurement of the probe's variation, are in [`posthoc/`](posthoc/README.md).

## Dataset

As given in [data/README.md](../data/README.md); the files are not in this repository.

- **Citation:** Cifra, M., Vahalová, P., Červinková, K. (2020). *Raw data for the paper on biological autoluminescence from yeast cells culture.* Zenodo. doi:10.5281/zenodo.4382342. Paper: Vahalová, P., Červinková, K., Cifra, M. (2021). Biological autoluminescence for assessing oxidative processes in yeast cell cultures. *Scientific Reports* 11, 10852. doi:10.1038/s41598-021-89753-9.
- **Licence:** [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/).

## Standing, in the words of the specification

The specification states the standing of the first run in A4.10 (Amendment 4), changed by A5.12 (Amendment 5), in Section 12 of [docs/model-spec.md](../docs/model-spec.md). A4.10: "The record of the first real-data run is kept unchanged." Of its outputs:

- **Withdrawn** (A4.10): "The verdicts of T9 (iii) and T9 (iv), with their statistics."
- **Superseded by the second run, both values kept on record** (A4.10): "Every output of the ladders": every row of the rung-score table, the row of the fit made for T9 (iv) alone, where present, "the statistics and verdicts of T9 (i) and T9 (ii)", the band of Section 2.4 with its heading, and the line of control breaches in the provenance record. T9 (i) and (ii) are not withdrawn: "They are superseded like the rest of the ladder output."
- **Expected identical** (A4.10, as changed by A5.12): "T1, T2, T4, T6, T8, T12, the rest of T7 and the table of checksums stay expected identical."
- **No longer expected identical** (A5.12): "the S2 calibration line (A5.2); the statistics and verdicts of T3, T5, T10, T11 and T13, which rest on F, T_e and t₀; and those of T7, wherever a file has t̂_s above 10⁴ s (A5.6). Under Amendment 5 they are computed again. A difference is reported with both values and is not a fault."
- **Different by construction** (A4.10): "The build commit and the specification line of the provenance record."

Of the second run, Amendment 4 ("The cost"), on T9 (iii) and (iv): "Their first outcome has been seen, and the search that will decide them again was changed after it was seen. A reader may weigh the T9 (iii) and (iv) of the second run accordingly. The same applies to every statistic of the second run that changes because of this amendment (A4.10)." Amendment 5 ("The cost"): "As with Amendment 4, these rules were written after first results had been seen. A reader may weigh accordingly any result that changes because of them (A5.12)."
