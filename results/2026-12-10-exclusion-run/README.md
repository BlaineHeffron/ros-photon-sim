# The exclusion run of Section 7 on the real files (Vahalová 2021)

Record of the one execution of `ros-photon-sim exclusion <dataset>` on the dataset doi:10.5281/zenodo.4382342, under `docs/exclusion-tests-spec.md` with Amendment 1 (2026-12-09) in force, as step 6 of Section 5 of that specification. In this directory, "step 1" to "step 7" are the steps of this run's procedure (preconditions, build, machine check, pre-check, run, reading of the three places, record), not the steps of Section 5 of the specification. Before it, the old command `run` was executed once on the dataset from the same build as a pre-check. The simulator and the model it fits are a hypothesis, not evidence. No fitted value of this run is a finding: the exponents of P-A, P-B and P-G are statistics of tests, and none is an estimate of an effect of oxygen. This record is local; it has not been pushed or published.

Files in this directory:

- `exclusion.stdout`, `exclusion.stderr`, `exclusion.exit`, `exclusion.walltime`: the one execution of `exclusion`, verbatim (exit status 0, wall time 176.408 s, standard error empty).
- `precheck.stdout`, `precheck.stderr`, `precheck.exit`, `precheck.walltime`: the one execution of `run`, verbatim (exit status 0, wall time 51.830 s, standard error empty); `precheck.diff`: the output of `diff` of `results/2026-12-03-second-run/run.stdout` against `precheck.stdout`, verbatim.
- `machine-check.txt`: the machine check of step 3.
- `commands.txt`: every command as run, the pre-check and the machine check included.
- `build.log`, `build-and-machine.txt`: the build and machine record.

Every output went first to a scratch directory outside the repository and was copied here after the run. In `README.md`, `commands.txt`, `build.log` and `build-and-machine.txt`, absolute local paths are replaced by placeholders: `<worktree>` for the worktree of the run, `<dataset>` for the dataset directory and `<scratch>` for the scratch directory. Of the verbatim outputs, only `build.log` held an absolute path (the worktree, in the line "Compiling ros-photon-sim v0.1.0 (…)"); in the committed copy it is replaced by `<worktree>` and nothing else is changed; the untouched file stays in the scratch directory. `exclusion.*`, `precheck.*` and `machine-check.txt` held no absolute path and are byte for byte the captured outputs.

## Provenance

- Build commit: b26d645eaded1e197476d7ad144dca4f22a54735 (main), with no -dirty mark. `git status --short` was empty and HEAD was this commit, equal to origin/main after a fetch, before anything was written. CI on main at this commit (workflow "ci", run 48551434600) was in progress at the first look, was waited for, and concluded success.
- Binary: `target/release/ros-photon-sim`, SHA-256 c10071d125de1fe0eff6b73bce33c4da20ed0d046edadd471bf9ccdaaeb2e258, built once by `cargo build --release --locked` (exit status 0, no warnings). rustc 1.98.0 (88d9e12ae 2026-08-18); cargo 1.98.0 (797e8a9bc 2026-08-05).
- Machine: 13th Gen Intel(R) Core(TM) i7-13700KF, 24 / 24 logical CPUs (nproc / nproc --all). Every build and program command ran as `nice -n 19 taskset -c 0-3 …`: capped at four cores, at lowest priority, one at a time.
- Date: 2026-12-10 (local time, EST). The pre-check was launched at 08:18:43, the run at 08:20:06.
- Specification: "docs/exclusion-tests-spec.md with Amendment 1 (2026-12-09) in force", as the provenance record of the run states.
- Approval: the owner approved this step on 2026-12-10 with the answer "Pre-check with the old program, then run".

## Machine check (step 3)

With the run's binary, from the worktree root, and reading no file of the dataset: `nice -n 19 taskset -c 0-3 ./target/release/ros-photon-sim study run <arm> 0 2 2>/dev/null | cmp - <(head -n 3 docs/exclusion-study/out/run-<arm>.tsv)` for D1-b, U14-0 and Q14. Each gave exit status 0 and no output: identical. Passing it did not prove that the comparisons of Section 7.1 would agree.

## The pre-check (step 4)

What was executed: `nice -n 19 taskset -c 0-3 ./target/release/ros-photon-sim run <dataset>`, the old command, from the same build, once. It was executed before the run, with the owner's word given beforehand, and after the checker had confirmed the command line in the room. Its standard output was compared by `diff` with `results/2026-12-03-second-run/run.stdout`, the record the program of Section 7 compares with.

Result: exit status 0, standard error empty, wall time 51.830 s. The only line that differs is line 155, the build line of the provenance record (`precheck.diff`, whole):

```
155c155
< - Build: git commit dc04f51a20ed9fffd57748ec3640d1221e2eec6a
---
> - Build: git commit b26d645eaded1e197476d7ad144dca4f22a54735
```

The rule of the pre-check was fixed before it was executed: it passes if the exit status is 0, standard error is empty, and the only line that differs is the build line of the provenance record (line 155). By that rule it passed. It was not repeated.

What it could and could not tell: it told beforehand whether the comparisons with lines 5, 15, 33, 126 and 146 of the record would agree, since the program forms those values through the same calls and prints them with the same formatting. It told less for lines 38 to 40, which the program reaches through a different call path (P-A on run c). It told nothing for the check of B_c.

## The run (step 5)

`nice -n 19 taskset -c 0-3 ./target/release/ros-photon-sim exclusion <dataset>` was executed on the dataset once, after the checker's separate confirmation in the room, and no second time. Exit status 0; wall time 176.408 s; standard error empty; standard output 39254 bytes.

The three places of the output read after the run:

- "- Build: git commit b26d645eaded1e197476d7ad144dca4f22a54735": the 40 digits of the build commit, with no "-dirty" and not "unknown".
- The table of files under "Provenance": seven rows, each "matches".
- The table "Comparison with the record (Section 7.1)": 22 rows, each "yes" in the column "Same". So the run did not stop at Section 7.1.

## Outcome of each rule, in the program's words

The section "Rules" of `exclusion.stdout`, with its heading moved down one level and nothing else changed:

### Rules

Cuts and demotions of Amendment 1 (2026-12-09). The outcome at F− and F+ decides nothing; a flag is not an outcome.

| Rule | Cut | Demoted | Z at F̂ | Outcome at F̂ | At F− | At F+ |
|---|---|---|---|---|---|---|
| A-1 | 1.406654293807824 | yes | -30.195671343793247 | demoted (reported, decides nothing) | – | – |
| B-1 | 0.352129449558022 | yes | 0.04078453144439722 | demoted (reported, decides nothing) | – | – |
| G-1 | 0.3119651051998407 | yes | 0.10584050384351226 | demoted (reported, decides nothing) | – | – |
| G-2 | 0.31359825941422603 | yes | -0.10584050384351226 | demoted (reported, decides nothing) | – | – |
| C-1 | 9 | yes | 1 | demoted (reported, decides nothing) | – | – |
| C-2 | 9 | yes | 2 | demoted (reported, decides nothing) | – | – |
| D-1 | 0 | no | 0.8086788724229931 | fired | fired, Z = 0.7853800805132092 | fired, Z = 0.8333378934577884 |

A-1, B-1, G-1, G-2, C-1 and C-2 are demoted under Amendment 1; their statistics are printed and decide nothing. D-1 is not demoted and fired at F̂.

## Statements of Section 7.3

The section "Statements (Section 7.3)" of `exclusion.stdout`, with its heading moved down one level and nothing else changed:

### Statements (Section 7.3)

- The oxygen exponent of the registered model is not interpretable in these files: nothing computed here separates it from the regression of a structured misfit on a slow course of the reading.
- D-1 fires: "In all three runs the drop of net emission exceeds what a quench by oxygen allows for the rise of the reading at the drop, with the probe zero as the spec assumes it. Quenching can only modulate a signal whose drop has another cause." Candidate (g) is removed as the cause of the drop.

The first sentence is the one Section 7.3 requires when A-1 does not fire, is demoted or is not computable; here A-1 is demoted. The statement of D-1 is the one Section 3 of the specification gives for D-1, word for word. The specification lists, for D-1 ("Limits known now"): "Ω assumes the probe zero is right; in run b (reading 13–57) an offset of a few units changes Ω materially." (spec Section 6.2, T3) "The same holds for Ω⁺." Removing candidate (g) as the cause of the drop does not establish another candidate (Section 8). Section 7.3: "No outcome yields a statement that a candidate is the explanation, that oxygen acts on the emission, or that the real exponent is or is not zero."

## Exposure

Every statistic of Section 3 was computed and printed in `exclusion.stdout`, whatever the outcome of its rule, and is seen from 2026-12-10, so that any later specification declares it. The section "Exposure" of `exclusion.stdout` says so in the program's words.
