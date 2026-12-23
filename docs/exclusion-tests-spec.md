# Second specification: exclusion tests on the oxygen exponent

Status: specification written 2026-12-04, after both real-data runs and after two post hoc studies. It is **exploratory**. Everything in it is done on files that have been seen (Section A). It registers five exclusion tests of the oxygen exponent of the registered model, the procedure that sets their thresholds, and the one run that follows. An exclusion test can remove a candidate explanation; it cannot confirm a model. The work may end with the statement that the registered exponent is not interpretable in these files (Section 7.3), or, with no run on the real files, with the statement that these files cannot decide the question by these tests (Section 7.1). No threshold is fixed yet (Section 5). No test of this document has been computed, and no code for it exists. [docs/model-spec.md](model-spec.md) stays as it is and its verdicts stand; T9 (iv) failed and is not scored again. The registered model, and every candidate named here, is a hypothesis, not evidence. This document makes no claim about signalling, coherence or diagnostic use, and no statement that the real exponent is or is not zero. Amendment 2 (Section 10), dated 2026-12-22, corrects two sentences above as statements of fact, and one sentence of Section 8; each stays as written, and each was true when written. The cuts and the demotions are fixed by Amendment 1 (2026-12-09). The program of Section 7 was merged by pull request 26. The one run of Section 7 was made on 2026-12-10; its record is [results/2026-12-10-exclusion-run/](../results/2026-12-10-exclusion-run/), merged by pull request 28. Amendment 2 changes no definition, cut or rule.

How to read this document:

- "The spec" is [docs/model-spec.md](model-spec.md) as amended through Amendment 7. "The note" is [docs/model-v2-design.md](model-v2-design.md). "The record" is the second real-data run, [results/2026-12-03-second-run/](../results/2026-12-03-second-run/); line numbers refer to its `run.stdout`. Sections, equations and amendment tags of the spec are cited as "spec Section 4.3", "spec Eq. 10", "A4.7". Equations 11 to 18 and candidates (a) to (g) are the note's. Equations of this document are numbered E1 onward.
- Claim tags such as (C71) point to rows of [evidence/claim-ledger.csv](../evidence/claim-ledger.csv). Citation keys in square brackets resolve in [references/references.bib](../references/references.bib).
- Every assumption and every setting carries one of the five labels of the spec: established, supported, contested, speculative, unsupported. A number that this document chooses, and that no source gives, is called a **setting** and is labelled unsupported. Section 9 lists them all.
- All times are file time, as in the spec. The published Fig. 4 uses an axis that lies about 1 h earlier (spec, "How to read").
- The two post hoc studies are published under [results/posthoc/](../results/posthoc/), in the directories `2026-12-03-beta-check` and `2026-12-04-probe-w`, and are cited at that location; a file of a study is named by its path inside its directory. They reached main after this document was drafted. Its writer and its checker read them in their local form, which differs from the published copies, in the files the writer read, only by placeholders for local paths and by one removed message identifier. The note and the ledger rows C167 and C171 call the two studies unpublished and held in local scratch, which they were when the note was written; the published copies are those two directories.
- The decision rules are named A-1, B-1, G-1, G-2, C-1, C-2 and D-1 after their tests; their cuts are c_A, c_B, c_G1, c_G2, c_C and c_D. They are neither amendment tags (A1.6) nor ledger rows (C71).
- "Not computable", and how a rule is decided when a statistic is missing, are those of the spec (A1.21, A3.2).

## A. What has been seen (prior exposure)

No test below is blind in the sense of the spec. This section lists what was known when the tests were written, and by whom, as far as the records show.

**From the spec, Section A, before any fit.** The coordinator: per run, the range of 5-minute mean counts and the raw correlation of counts with the third probe column (0.48, 0.74, 0.43). The spec-theorist: the full text of [Vahalova2021] with the published Fig. 4, in which "pH shows a kink and pO₂ a small bump at the drop"; the first 12 and last 3 rows of every Fig. 4 file, the probe files among them. The spec-coder: the pO₂ range of each run (30–103, 13–57, 34–101), the time of the steepest 5-min drop of each run (12.92, 13.25, 13.33 h) and the reading there (91.8, 39.8, 64.7), and three collinearity figures (0.5, 0.9, 0; spec Section 4.2). In run a the readings lie between 67 and 103 before the drop (spec Section 2.2; C168). From the structural check (spec Section A): the probe files of runs a, b and c have 284, 238 and 208 rows, from 0.083333 h to 23.666667, 19.833333 and 17.333333 h, in steps of about 300 s. The bin sets of P-A and the sampling of the generator rest on these.

**Both run records** (2026-12-02 and 2026-12-03), published under [results/](../results/). The lines cited here are those of the second. The first was made under Amendment 3 (its README), before the band of F (A5.8) and the convergence marks (A4.7) existed. They hold every number of the registered tests: the mean of every 1 h bin of runs a, b and c with the L1 curve beside it (lines 48–103); every fitted parameter of three ladders; β̂ in each ladder and at both ends of the band of F (C150, C151, C162); the fall of χ² from L1 to L2 on each calibration run (C153); t_d of each run (line 15); D_b, D_c, Ω_b and Ω_c of T3 (C158); and the two pH kink times of T4 (C172). Anyone who writes or reads this document can have read them.

**The authors' description of the mean pO₂ curve**, as the note relays it (its Section 2.0): it falls, rises from about 6–7 h and falls again from about 10 h (C71), and rises slightly at the drop (C109, C28). These hours are on the figure's axis.

**The post hoc synthetic check** ("beta-check"; C167). By its report: the predictions of its plan were written at 2026-12-03T22:09:55−05:00, before any study replicate; a Change 1 was appended to the plan at 22:12:58, after the main run had begun at 22:11:52, and gives two truths (T2 and T0β) the full recorded exponent in place of its rounding −0.4576; the main run ended at 2026-12-04T00:42:41−05:00; and a rerun of replicates 0–19, which took 17 min 45 s, followed it. Its heading reads "post hoc: chosen after the second run's output was seen". It used synthetic series only and opened no dataset file. Its participants (beta-coder, beta-theorist) and the authors of the note have read its report.

**The post hoc probe statistics** ("probe-w"; C171), dated 2026-12-04. By its report, a program opened the three probe files of Fig. 4a once, at 2026-12-04T01:31:43−05:00, and printed three statistics per run: Ŵ (0.0204, 0.0346, 0.0289), K (−0.471, −0.361, −0.606) and σ_lin (0.194, 0.264, 0.355) for runs a, b and c, with their placements among the synthetic arms. The report states: "No pO₂ value, time, hourly mean, second difference, bin value or Jacobian column of the real series was printed, plotted or looked at." No photon file was opened. Its participants (probe-coder, probe-theorist), the authors of the note and both writers of this document have read the report.

**The note**, with its candidates. Candidate (g) was written after the exponent had been seen.

**The writer of this document** (x-theorist) read: the note in full; the spec (Status, Sections A, 1, 2.2 to 2.5, 3.2, 4.1 to 4.3, 4.5, 5.4, 5.5, 6, 7, 9, 10, 11, rules R1 to R4 and Amendment 7); `run.stdout` of the record in full and parts A, D, E and F of its README; `results/README.md`; of probe-w the report, the plan, the run log, `out/real.txt` and `out/summary.md`; of beta-check the report; the ledger rows cited here; and the functions of `src/` named in Section 2. Of the record of the first run, the writer read only the lines of its README that give the amendment it was made under. The writer did not read the comparison of the two runs, the code or the other outputs of either post hoc study. **The checker** (x-checker) read Sections 1, 3.0 and 3.6 to 3.9 and 6 to 8 of the note; of the spec, the How-to-read item on time, Section A, Section 2.2, T3 and the oxygen note of Section 6.2, Section 4.2 on collinearity, A2.10, A2.11, A3.5 and R1 to R4; the README of the second run in full and lines 5, 11, 13 to 15, 23 to 25, 33, 38 to 40, 59, 60, 107, 126 and 146 of its `run.stdout`, and the test label alone of lines 12, 113, 114, 119, 120, 133, 134, 139 and 140; the probe-w report in full, Sections 4 and 5 of its plan and the constants of its `probe.rs`; Section 1 of the beta-check report and its lines on the band of F; the ledger rows cited here; and `src/data.rs`, `src/driver.rs` and `src/main.rs` where they handle the probe, t_d, T3, T4 and the ladder fits. It did not read the record of the first run. Neither opened a dataset file, ran `run` or `check`, computed a statistic or made a plot.

**Not seen by any person or agent, as far as the spec and the records show:** the probe series themselves, beyond the items above; and the photon files at a resolution finer than 1 h, beyond what spec Section A lists and what the records print. Spec Section A lists: the 5-min ranges and peak means, the times of the steepest 5-min drop, the start level of run c, the last-hour levels, the Fano factors of the 1 s counts, the window means of S2, the base level of S3 and its scan of 60 s means, the ascorbate means and gaps, the Fenton injection indices, peak positions and pre-injection means, and the rows that the spec-theorist read. The records print, below 1 h: the two fits of T1 on S2, whose bins are logarithmic from 0.5 h, with their fitted parameters and χ²/dof (line 11); R_r of T2, and R on S2 (line 12); D_b and D_c of T3 (300 s means; line 13); t_d,a, t_d,b and t_d,c, Λ_r, Â_r and λ_r of T5 (line 15); ρ of T10 on the 1 mM ascorbate file (line 23); t_inj, E/D and t_d of T11 on the 0.1 mM file (line 24); the two ratios of T12 on S3 (line 25); and the statistics of T6 to T8 on the Fenton files. T3, T5, T10 and T11 are printed again in the band of F, at F− (lines 113, 114, 119, 120) and at F+ (lines 133, 134, 139, 140). The code has read all of these files.

**What each test has against it.** The table says what was known that bears on each statistic. "Figure-level" and "seen" are the tags of spec Section 6.1.

| Test | Known beforehand |
|---|---|
| P-A | The fall of χ² with the run's own probe on all bins: 5.0951, 1.6375, 0.0535 (C153). β̂ with the own probe on all bins (C150, C151). In runs a and b the bins of P-A are fewer (15 of 22, 16 of 18; Section 3.1), so the values with the own reading are new there. In run c they are not: the bins of P-A are all 16 bins of the run, and its fits with the own reading are those of the ladder calibrated on run c (lines 38–40): χ²_c(L1) = 34.6639, χ²_c(own) = 34.6103, β̂_c(own) = −0.0973. So A_c ≤ 0.0535 is seen, up to the tolerances of A4.7 and A5.5 (10⁻⁶; 10⁻⁵ for a fit certified at κ = 10⁶). No placebo fit has been made. |
| P-B, P-G | The whole-run β̂ and every 1 h residual of L1 (lines 48–103). The tail of run a rises after the drop (C169). The split fits have not been made. |
| P-C | Figure-level for the mean curve (spec Section A: "a small bump at the drop"; C168). The pH kink lies 0.208 h and 0.125 h before t_d in runs b and c (line 14). Not known per run for the reading. |
| P-D | D_b and D_c are seen (0.8722, 0.8447). D_a has not been computed; the 1 h bins of run a fall from 854.3 to 189.2 cps across the drop (lines 59–60). Ω⁺ is figure-level: the authors call the rise of pO₂ at the drop slight (C109, C28; note, Section 3.7). Ω_b and Ω_c, the largest falls, are seen. |

Choices of this document that were made with this knowledge are named where they are made: the window of P-C (Section 3.4), the order of the smooth placebo (Section 3.1), the windows of P-B and P-G (Sections 3.2, 3.3).

## 1. The question, and the candidates

The registered rung L2 multiplies the cell source by o_r^β (spec Eq. 2). In the record β̂ is negative in all three ladders and at both ends of the band of F, its size moves sixfold with F, and T9 (iv) failed (C150, C151, C162). The note names seven candidate explanations and labels each for this culture (note, Sections 2 and 3.8). They are used here under the note's letters and with the note's labels:

| Candidate | Label for this culture (note, Section 3.8) |
|---|---|
| (a) the reading is an effect of the cells' oxygen uptake; emission follows uptake | supported for the reading; speculative for the emission |
| (b) a respiratory source after the shift | speculative |
| (c) optics | speculative |
| (d) probe offset, gain, drift | unsupported |
| (e) emitter mix at the shift | speculative |
| (f) misfit only, no oxygen effect | supported (the null) |
| (g) oxygen quenches the emitter | speculative; post hoc |

By Eq. 14 of the note, a negative exponent on the level and a positive coupling to uptake are one equation at first order in the deficit. No test here separates (a-i) from (g) in that respect, and none can show that oxygen acts on emission. "The dataset has no oxygen manipulation." (spec Section 6.2)

## 2. What is reused from the spec and the code

Nothing in this section is new. Each item names the rule of the spec and the function of `src/` that implements it. Where this document says "as registered", it means these.

| # | Item | Rule | Function |
|---|---|---|---|
| R-1 | Files and columns: photon files of runs a, b, c (column 2); probe files (column 1 time in h, column 3 the reading p); S2. Checksums of [data/README.md](../data/README.md). | spec Section 1.1 | `data::load`, `data::col` |
| R-2 | Exclusions, 1 h bins and 300 s windows aligned to the file start, the 80 % rule. The kept 1 h bins are i = 1 … H_r with H = 22, 18, 16; bin i covers i h to (i + 1) h. | spec Sections 4.3, 5.4 | `data::mask`, `data::grid`, `driver::Rec` |
| R-3 | The S2 calibration: F̂, T̂_e, t̂₀ and s, with its convergence standard. | spec Section 4.3 (A1.12, A5.2, A5.3) | `driver::calibrate_s2` |
| R-4 | The reading relative to its reference, o_r(t): linear interpolation between samples, divided by the mean of the raw samples with 1 h ≤ t ≤ 2 h. A time outside the span of the probe file is an error. | spec Section 2.3 (A1.6, A2.4) | `data::oxygen`, `data::on_grid` |
| R-5 | The model, spec Eqs. 1 to 3, and its value in a bin, spec Eq. 10: the mean over the surviving seconds, each with the o of that second. The run on the real files uses exact values throughout. Synthetic series of the study may use the approximate search of A2.13 to A2.16, with its control. | spec Sections 2.3, 5.5 | `bins` |
| R-6 | χ² with var_i = C̄_i/Δ_i + (s·C̄_i)². | spec Section 4.3 | `chi2`, `resid` |
| R-7 | The search of a fit of the ladders: fixed starts, nested starts, one simplex run and the polish from each start, the pick, the domain with κ ≥ 10⁻³, the certificate at κ = 10⁶, and the convergence standard. A statistic formed from a fit that is not converged is not computable. | spec Section 9, item 4, and Section 4.3 (A1.13, A3.24, A4.2, A4.3, A4.5, A4.6, A4.7, A5.4, A5.5) | `calibrate`, `held_out`, `fit`, `polish`, `Fit::converged` |
| R-8 | t_d,r, the edge between the two neighbouring kept 300 s windows with the most negative difference, both centres after 6 h. | spec Section 6.1 (A1.23) | `Rec::t_d` |
| R-9 | D_r = 1 − [ȳ_r(t_d + 0.5 h) − F̂] / [ȳ_r(t_d − 0.25 h) − F̂], each ȳ the mean over the 300 s centred on the named time. | spec Section 6.2, T3 | in `driver::t3` |
| R-10 | Probe samples in an interval: the raw samples whose time lies inside it or within 10⁻⁵ h of an end. | spec Section 4.5 (A1.23) | `driver::samples` |
| R-11 | The 15-min running mean of a probe column at sample k, m_k = (x_(k−1) + x_k + x_(k+1))/3, and its slope s_k = (m_(k+3) − m_(k−3)) / 0.5 h. | spec Section 4.5 (A1.23, A3.5), there for pH | in `driver::t_ph` |
| R-12 | The band of F: F− and F+ from the fractional RMS of the S2 fit. | spec Section 4.3 (A5.8) | `driver::f_band` |
| R-13 | A statistic that is not computable, and the three-valued rule for "all", "at least k of n" and the like. | spec Section 4.5 (A1.21, A3.2) | `is`, `all`, `least` |

Three conventions are added. The **middle value** of three numbers is the second of them in ascending order. A **calibration fit on a set of bins** is the calibration fit of R-7 on a series that holds only those bins of the run; its fixed starts are formed from those bins as A1.13 forms them. No listed end (A5.7) is formed anywhere in this document. The assumption that the probe clock shares its zero with the photon file is carried over as it stands (unsupported; A1.3); an offset would enter P-C one for one and would shift the regressors of P-A, P-B and P-G.

**The base fits.** They are the fits of the primary ladder as registered: L0 and L1 calibrated on run a, with their held-out fits on runs b and c, all at F̂. From the L1 step come the frozen shape (μ̂₀, κ̂, ĉ_μ), which is the shape the ladder passes to its held-out fits, and, for each run r, Â_r, Ĝ_r and t̂_½,r: from the calibration fit for run a and from the held-out fits for runs b and c. In the record these are line 33.

## 3. The tests

Each test gives the statistic, what each candidate predicts, the rule, and the statement that an outcome leads to. Each rule is an event on per-run conditions, evaluated by the three-valued rule of R-13 (A3.2): "in at least two runs" is `least` with k = 2, and "in all three runs" is `all`. A-1 alone is an event on a sum, for the reason given there. Each rule also reports a value Z (a middle value, a smallest value, a largest value or the sum); except for A-1, Z decides nothing by itself. The cuts are not in this document yet; Section 5 says how they are set. All fits are made at F̂.

### 3.1 P-A: a placebo in place of the run's own reading

**Regressors.** For run r, rung L2 is fitted four times, with four series in the place of o_r:

- **own:** o_r(t), as registered (R-4).
- **donor r′**, for each of the two other runs r′: the registered relative reading of run r′, read on its own clock at the time that lies as far from its drop as t lies from the drop of run r,

```
X_(r←r′)(t) = o_r′( t + t_d,r′ − t_d,r )                                           (E1)
```

  The reference of o_r′ is that of run r′ on its own clock (R-4). A reference only rescales G_r (spec Section 2.3) and changes neither χ² nor β̂.
- **cubic:** a smooth curve with the low-order shape of the run's own reading. Let q_r(t) be the polynomial of degree 3 in t that fits ln p_r(t_k) by unweighted least squares over the raw samples of run r with 1 h ≤ t_k ≤ T_r (R-10), where T_r is the end of the last bin of the set B_r below. Then

```
X_(r,cub)(t) = exp[ q_r(t) − q̄_r ] ,     q̄_r = mean of q_r(t_k) over the samples of R-10 in [1 h, 2 h]      (E2)
```

  The least-squares polynomial is unique. It is computed in the variable x = (t − 1 h)/(T_r − 1 h) by a QR factorisation; any other method is acceptable if its ln X_(r,cub) agrees with that one to 10⁻⁹ at every second. If a sample of the fit has p ≤ 0, or there are fewer than 4 samples in [1 h, T_r], or T_r ≤ 1 h, the cubic is not computable. The cubic is formed by the program inside the one run of Section 7, as every other statistic is. It needs no look at the probe files before that run.

**Bins.** A donor's probe file can end before the photon file of run r does, and R-4 does not extrapolate. B_r is the set of kept 1 h bins of run r in which, for both donors, the time t_j + t_d,r′ − t_d,r of every surviving second j lies between the first and the last sample time of the donor's probe file. All fits of P-A on run r use the bins of B_r and no others. If B_r has fewer than 8 bins, no fit of P-A is made on run r and A_r is not computable: L2 has seven free parameters there. With the spans of spec Section A and the t_d of the record, B_a is bins 1 to 15, and B_b and B_c are bins 1 to 16; so T_a = 16 h and T_b = T_c = 17 h. The rule governs, not these numbers.

**Fits.** On the bins of B_r, each run being its own calibration run: the calibration fit of L0; that of L1, nested from L0; and four calibration fits of L2, one for each regressor, each nested from the L1 fit with β = 0 (R-7). No held-out fit is made. L0 and L1 do not contain the reading and are fitted once per run.

**Statistics.** χ²_r(X) is the χ² of the L2 fit of run r with regressor X, and β̂_r(X) its exponent.

```
A_r(X) = χ²_r(X) − χ²_r(own)          for each of the three placebos X                     (E3)
A_r    = the smallest of the three A_r(X)
S_A    = A_a + A_b + A_c
```

A_r is the advantage of the own reading over the best placebo, as a difference of χ² on the same bins. A_r(X) is not computable if X is not computable, or if the L0 fit, the L1 fit, the L2 fit with the own reading or the L2 fit with X is not converged (R-7). A_r is not computable if any of its three A_r(X) is, and S_A is not computable if any A_r is (A3.2 (c)). Also reported, and deciding nothing: χ²_r(L1), every χ²_r(X) and β̂_r(X), and every A_r(X).

**What the candidates predict** (note, Sections 3.6, 3.8, 3.9, 6.2). (f), (c), (d) as a drift, and (e): no advantage. (a), (b): nearly none, as far as the slow course is shared between runs. (g): the own reading does better where the runs differ. In the note's words: "A clear advantage of the own probe counts against (f); no advantage decides nothing."

**Rule A-1.** The event: S_A > c_A, with Z = S_A. It is the one rule on a sum and not on per-run conditions: A_c ≤ 0.0535 is seen (Section A), so a rule that needs every run could never fire through run c, and the sum pools the evidence of runs a and b without letting run c veto it. If the event holds, candidate (f) is removed as a sufficient explanation, and with it (c), (d) as a drift, and (e) as origins of the exponent.

**Statements.** A-1 fires: "Summed over the three runs, the run's own reading lowers χ² of rung L2, on the bins of P-A, by more than the best placebo of each run. A misfit absorbed by any slow curve does not account for the registered exponent. This does not show that oxygen acts on emission, and it gives no sign: by Eq. 14 of the note a negative exponent on the level and a positive coupling to uptake are one equation." A-1 does not fire: "The run's own reading does no better than a placebo. No candidate is removed. In these files the registered exponent cannot be told from the effect of a slow course that the runs share, or that a cubic in time has."

**Limits known now.** In run c the fits with the own reading are in the record (Section A): whatever the placebos give, A_c is at most 0.0535, up to the tolerances of A4.7 and A5.5, because a placebo fit is nested in L1 and cannot lie above it. S_A can exceed a cut only through runs a and b. The alignment at t_d treats the time since the drop as the clock of the latent state (speculative). The order 3 is a setting: it is the lowest order that can fall, rise and fall again, which are the turns the authors describe before the drop (C71), and it has no feature at t_d. Alternatives not taken: order 2 or 5; a spline, which needs knots; a curve not fitted to the reading, which would have no claim to its shape. Alternative not taken for the bins: all bins of run r for the own reading and the cubic, under which the four fits of a run would not share their bins.

### 3.2 P-B: the exponent before and after the drop

**The window fit.** It is used by P-B and P-G. On run r and a set S of its kept 1 h bins, the model is spec Eqs. 1 to 3 with the run's own o_r. Frozen: μ̂₀, κ̂, ĉ_μ, Â_r and t̂_½,r of the base fits, and F̂, T̂_e, t̂₀, s. Free: β, with no bound, and G ≥ 0. The objective is χ² (R-6) on the bins of S. The search is that of a fit of the ladders (R-7) in the two coordinates β and G, with the polish settings the spec gives those coordinates, from three fixed starts in this order: (β, G) = (0.5, Ĝ_r), (0, Ĝ_r), (−0.5, Ĝ_r). If S has fewer than 3 bins, no fit is made and the exponent is not computable. There is no nested start. κ is frozen, so the certificate fit of A5.5 does not arise. The fit is converged under A4.7 with its three ends. The second start is the base point, so the reported χ² cannot exceed that of the base fit on S; a breach is a fault of the program and stops the run, as in A4.3.

G is free so that the level of the window is taken up by G and β rests on how emission and reading move together inside the window. With G frozen, β would also carry the level, through the distance of the reading from its 1–2 h reference, and after the drop that trades against 1 − c_μ and F (spec Section 7). Â_r and t̂_½,r are frozen because the bins after the drop do not constrain them. Alternatives not taken: A_r and t_½,r free, as in a held-out fit; one fit over both windows with two exponents and one G.

**Windows.** Before the drop: the bins i with (i + 1) h ≤ t_d,r − 0.25 h. After the drop: the bins i with i h ≥ t_d,r + 0.5 h. The two offsets are those of D_r (R-9). The bin that holds t_d, and any bin that neither condition admits, is in neither window. With the t_d of the record the windows are bins 1–11 and 14–22 in run a, 1–12 and 14–18 in run b, 1–12 and 14–16 in run c.

**Statistics.** β̂_pre,r and β̂_post,r, the exponents of the two window fits of run r, and d_r = β̂_post,r − β̂_pre,r, for r = a, b, c. Also reported: Ĝ and χ² of every window fit.

**What the candidates predict** (note, Sections 3.2, 3.8, 6.2). (b): zero before, negative after. (a-i), (g): negative in both, and equal within error. (f): no constraint; a change of sign counts for (f).

**Rule B-1.** The event: β̂_pre,r < −c_B in at least two runs. Z is the middle value of −β̂_pre,r. If the event holds, (b) is removed as the origin of the registered exponent.

**No rule on d_r.** The note's prediction for (a-i) and (g), equal exponents in the two windows, gets no rule here. In every arm of the generator that Section 6 requires, the exponent has one true value for the whole run. Where the reading follows the latent state, the course after the drop (Section 6.1) can make the two fitted exponents differ whether or not the level acts on the emission. No pair of arms then makes d_r count against a single elasticity, and a cut on it could not meet both limits of Section 5. d_r is reported and decides nothing. A rule on it needs an amendment that adds an arm with two true exponents, before the study.

**Statements.** B-1 fires: "The exponent is negative on the bins before the drop in at least two runs. A respiratory source after the shift does not account for the registered exponent." B-1 does not fire: no candidate is removed. The signs of the six exponents and the three d_r are reported; they decide nothing.

**Limits known now.** The window after the drop has 9, 5 and 3 bins, with two free parameters. The base shape comes from run a alone, as in the primary ladder.

### 3.3 P-G: the exponent on the first ten hours

**Window.** The bins i with (i + 1) h ≤ 10 h: bins 1 to 9 in every run. Ten hours of file time are about nine on the axis of the published figure, so the window ends about an hour before the fall that the authors put at about 10 h on their axis and attribute, as likely, to the onset of respiration (C71).

**Statistic.** β̂_early,r, the exponent of the window fit of Section 3.2 on that window, for r = a, b, c.

**What the candidates predict** (note, Sections 3.9, 6.2). (g), or any direct action of the level: the same exponent as later. (a), (b): zero, if the reading moves there for reasons other than the cells. (f): no constraint. That the early course is not caused by the cells is the authors' supposition (C71; speculative).

**Rule G-1.** The event: β̂_early,r > c_G1 in at least two runs. Z is the middle value of β̂_early,r. If the event holds, a direct action of the level with the recorded exponent is removed. c_G1 may be negative.

**Rule G-2.** The event: β̂_early,r < −c_G2 in at least two runs. Z is the middle value of −β̂_early,r. If the event holds, (a) and (b) are removed as the sole origin of the registered exponent.

**Statements.** G-1 fires: "On the first ten hours the exponent is not as negative as a direct action of the level with the recorded exponent requires, in at least two runs." G-2 fires: "On the first ten hours the exponent is negative in at least two runs. If the reading moves there for reasons other than the cells, as the authors suppose, (a) and (b) do not account for it." Both may fire; then neither a direct action of the recorded size nor (a) and (b) alone describe the first ten hours.

**Limits known now.** "P-G is weak by construction: the emission is low in the first ten hours and the transient and the floor are large there." (note, Section 6.2) The residuals of L1 in these bins are seen.

### 3.4 P-C: when the reading rises, against t_d

**Statistic.** With R-11 applied to the reading (column 3), t_up,r is the time of the sample with the largest slope s_k, among the samples k of run r whose time lies in [t_d,r − 1 h, t_d,r + 1 h] (R-10) and for which samples k − 4 to k + 4 all exist. Of equal slopes the earliest counts. If no slope is positive the largest is still taken. If no sample qualifies, t_up,r is not computable. δ_r = t_up,r − t_d,r, in hours, and n_r = round(12·δ_r), the same distance in whole steps of 5 min. t_d is an edge of the 300 s grid and falls on a sample time. In the real files 12·δ_r differs from a whole number by less than 0.01, which is our arithmetic on the steps of spec Section A (299.9988 to 300.0024 s, at most 284 of them), so the rounding absorbs the rounding of the probe times and no tie can arise from it. The rule uses n_r.

This definition replaces the wording of the note, which has "Time at which the reading turns upward" and predicts it "within 0.25 h + τ_O after t_d, never before". The replacement was needed for the statistic to be computable. The phrase "turns upward" names no rule that picks one sample of a 5-min series: the slope can change sign several times in a window, or not at all. And the note's bound holds τ_O, which is not known. t_up is the steepest rise of the smoothed reading, not the first moment at which it turns. If the reading follows uptake (Eq. 13 of the note) and uptake stops with growth, its steepest rise lies at the steepest fall of the counts, later by τ_O. τ_O is not known for this vessel (speculative; note, Section 3.0) and no value of it enters the statistic or the rule: the cut is set over arms that bracket it (Section 6.2).

**What the candidates predict** (note, Sections 3.1, 3.9, 6.2). (a-ii), and (b) through Eq. 15: a rise close to t_d (the note places it after t_d by about τ_O, within 0.25 h + τ_O; the rule takes the distance on either side, see Limits below). (d) as a drift: no feature at t_d, so a rise anywhere in the window. (f): no fixed order.

**Rule C-1.** The event: |n_r| > c_C in at least two runs, with c_C a whole number of steps. Z is the middle value of |n_r|. If the event holds, the reading has no rise tied to the drop in at least two runs, and (a-ii) is removed as the description of the reading at the shift, with (b) as far as it rests on Eq. 15.

**Rule C-2.** The event: |n_r| ≤ c_C in all three runs. Z is the largest |n_r|. If it holds, (d) as a drift alone is removed as the description of the slow course of the reading. C-2 takes its cut from C-1.

**Statements.** C-1 fires: "The steepest rise of the reading within 1 h of the drop is not tied to t_d in at least two runs. The reading at the shift is not described as an effect of uptake that stops with growth." C-2 fires: "The steepest rise of the reading within 1 h of the drop lies within c_C steps of 5 min of t_d in all three runs. A drift unrelated to the cells does not describe the slow course of the reading alone." The signed n_r and δ_r are reported; whether the rise comes before or after t_d decides nothing.

**Limits known now.** The window is ±1 h, not the ±2 h of T4. It was chosen with the authors' description in mind (C71): on file time the reading rises until about 11 h, and a window from t_d − 2 h could take that rise for the one at the drop. The absolute value drops the note's "never before": t_d is the steepest fall of the counts, not its start, and the pH kink of T4 lies before t_d in both runs (line 14). Alternative not taken: the largest increase of the slope, which is the pattern of t_pH in T4. It marks the start of the rise, which under (a-ii) comes before t_d by part of the duration of the drop, and no rule here fixes that duration.

### 3.5 P-D: the rise of the reading at the drop, against the size of the drop

**Statistics.** D_r as registered (R-9), now for r = a, b, c. Ω⁺_r is the largest value of p(t₂)/p(t₁) − 1 over all pairs of samples t₁ < t₂ of run r in [t_d,r − 0.25 h, t_d,r + 0.5 h] (R-10), or 0 if none is positive; with fewer than two samples in the interval, or a p(t₁) of zero, it is not computable. It is Ω_r of T3 with the rise in place of the fall.

```
T_D,r = D_r − Ω⁺_r / (1 + Ω⁺_r)                                                  (E4)
```

**What the candidates predict.** With no growth coupling, a density that does not fall, and a local exponent of the level no lower than −1, which is what β_f ≥ 0 and f_q < 1 give in Eq. 2g of the note (the local exponent is β_f − f_q), a rise of the reading by the fraction Ω⁺ allows a fall of net emission of at most D ≤ Ω⁺/(1 + Ω⁺) (note, Section 3.7). So (g) as the cause of the drop needs T_D,r ≤ 0. The other candidates do not constrain it.

**Rule D-1.** The event: T_D,r > c_D in all three runs. Z is the smallest of the three T_D,r. If the event holds, (g) is removed as the cause of the drop.

**Statement.** D-1 fires: "In all three runs the drop of net emission exceeds what a quench by oxygen allows for the rise of the reading at the drop, with the probe zero as the spec assumes it. Quenching can only modulate a signal whose drop has another cause."

**Limits known now.** "Ω assumes the probe zero is right; in run b (reading 13–57) an offset of a few units changes Ω materially." (spec Section 6.2, T3) The same holds for Ω⁺. The interval of Ω⁺ is 150 s shorter at each end than the two windows of D_r (A2.11). D_b and D_c are seen, and the outcome is expected: the note expects the bound "to fail by a wide margin".

### 3.6 P-E and P-F are not in this specification

P-E predicts the reading after the drop from the photon tail through Eqs. 2b, 15 and 16 of the note. It needs τ_ρ, χ and Γ_r to be fitted. That is rung V2 of the note's second model, not a test of the registered exponent. It is left to the specification of that model.

P-F compares the rise of the reading at the shift with the deficit just before it. It is left out for three reasons. It needs the saturation reading p*_r, which no file gives, so a failure could not be assigned: to (a-ii), to the rule for p*_r, to a change of k_La at the shift (C188) or to the probe zero. It tests the output equation of a model that this document does not register. And computing it would spend the blind tag on the size of the step, which the two-output design of the note (its Section 7.1) has to predict. P-C already spends the tag on its timing; that is accepted because P-C needs no constant of Eq. 15.

## 4. The owner's defaults

Decided by the repository owner on 2026-12-04 and written in as decided:

1. **No second look at the real probe files before the cuts are fixed.** The slow course of the reading is generated from the oxygen balance and bracketed (Section 6); it is not measured. The default forbids a look at the probe files before the cuts are fixed. It does not forbid the use of the reading by a specified procedure in the run of Section 7, and the cubic of P-A is such a use: the program fits it inside that run, after the cuts are fixed, and prints none of its values. This reading of the default is the coordinator's (2026-12-04), for the owner to confirm.
2. **The saturation reading, where a test needs it, is fixed by rule and not fitted.** The rule is the note's: p*_r is the largest reading of the run, which assumes that uptake is negligible at some time (unsupported). No test of this document uses p*_r. The default binds any amendment that adds one.
3. **pH is not used in this specification.** No statistic reads column 2 of a probe file.

## 5. Thresholds

No cut of Section 3 is chosen here by judgement. This section fixes the procedure. The cuts are produced by the synthetic study of Section 6 and enter this document by a dated amendment.

**Error rates.** An **arm** is one setting of the generator (Section 6). Each rule, when it fires, asserts something about what generated the series; the table below gives the assertion of each rule in terms of the generating truth. For a rule, a **null arm** is an arm in whose generating truth the assertion is false. A **designated alternative arm** is an arm in which it is true and which the table names; the assertion can be true in further arms, which are neither. Each arm has N = 300 replicates. A replicate **fires** at a cut c if the event of the rule is true at c under A3.2; a replicate in which that is false or undetermined does not fire.

- The **false-positive rate** of a rule in a null arm is the fraction of its replicates that fire. Limit: **0.05** in every null arm.
- The **false-negative rate** of a rule in a designated alternative arm is the fraction of its replicates that do not fire. Limit: **0.20** in every designated alternative arm.

**What a fit that is not converged takes away.** In the run of Section 7 the program stops if the S2 fit or a base fit is not converged (Section 7.1). In the study the replicate goes on: a per-run statistic is not computable where a fit it rests on is not converged (R-7), and A3.2 carries that on to the events. What each statistic rests on:

- **P-A:** A_r(X) rests on the S2 fit and on the L0, L1 and L2 fits of P-A on run r (Section 3.1). It does not rest on the base fits.
- **P-B and P-G:** an exponent of run r rests on the S2 fit; on the L1 calibration fit on run a, which gives the frozen shape, and on the L0 fit on run a from which that L1 fit is nested, as in P-A; on the base L1 fit of run r, which gives Â_r and t̂_½,r (for run a the calibration fit, for runs b and c their held-out fits); and on its own window fit (Section 3.2).
- **P-C:** n_r rests on t_d,r and the reading of run r alone. It rests on no fit.
- **P-D:** D_r rests on the S2 fit, through F̂, and on t_d,r; Ω⁺_r on t_d,r and the reading of run r. T_D,r is not computable if either is.

A statistic that is not computable in one run leaves those of the other runs as they are. A rule on at least two runs can then still fire on the other two; D-1, C-2 and A-1, which need every run, cannot fire.

**Fireability, before any cut.** A replicate can fire for a rule if its event can be true at some value of c under A3.2: for A-1, C-2 and D-1, whose events need every run, if the per-run statistics of all three runs are computable (for A-1, all three A_r); for B-1, G-1, G-2 and C-1, if those of at least two runs are. Before any cut is formed, the replicates that can fire are counted in every admissible null arm of each rule. If any such arm has fewer than 16, the rule is demoted and no cut is formed for it: that arm cannot show the false positives of the rule at any cut.

**The cut.** For each rule but C-2, the 15-of-300 value is the smallest c at which at most 15 of the 300 replicates fire in every admissible null arm, a replicate firing when the event of the rule holds at c. Where every statistic of every replicate is computable, it is the largest, over the admissible null arms, of the sixteenth-largest Z of the arm; otherwise the event decides. For A-1, B-1, G-2 and D-1, whose statements assert a sign, the cut is the larger of 0 and the 15-of-300 value. For C-1, c_C is the smallest whole number of steps, 0 or more, at which at most 15 replicates fire. For G-1 the cut is the 15-of-300 value and may be negative. C-2 takes c_C; if no c_C is formed, C-2 is demoted with no cut.

**Demotion.** A rule is demoted to "reported, decides nothing" if it fails the count of fireability above, and then has no cut; or if no admissible arm remains among its null arms, or among its designated alternative arms, and then has no cut either; or if at its cut the false-negative rate exceeds 0.20 in any admissible designated alternative arm, or the false-positive rate exceeds 0.05 in any admissible null arm, which can happen to C-2 alone. An arm is **probe-admissible** if it meets the condition of Section 6.3, which rests on probes alone. It is **admissible** if it is probe-admissible and passes the check of Section 6.1; an arm Q (Section 6.4) is exempt from that check and is admissible if it is probe-admissible. A demoted rule is still computed in the run of Section 7 and its statistics are printed. It removes no candidate and yields no statement. The false-negative limit holds in every admissible designated alternative arm, so over every setting of the bracket of Section 6.2: one admissible setting in which the effect is too small to detect demotes the rule. This is intended. No setting of the bracket can be preferred without a look at the real probe, and a rule that decides must do so wherever the truth may lie in the bracket. No allowance is made for sampling error: at N = 300 the standard error of a rate of 0.05 is 0.013 and that of 0.20 is 0.023, and the rates are applied as observed.

**Arms of each rule.** U, D and M are the kinds of slow course of Section 6.2; 0 and β are the two true values of the exponent; Q stands for the arms Q of Section 6.4.

| Rule | What its firing asserts about the generating truth | False in (null arms) | True in, and designated |
|---|---|---|---|
| A-1 | the level of the reading acts on the emission | U0, D0, M0 | Dβ |
| B-1 | the level acts on the emission before the drop | U0, D0, M0 | Uβ, Dβ, Mβ |
| G-1 | the level does not act on the emission of the first ten hours with the recorded exponent | Uβ, Dβ, Mβ | U0, D0, M0 |
| G-2 | the level acts on the emission of the first ten hours | U0, D0, M0 | Uβ, Dβ, Mβ |
| C-1 | the rise of the reading at the shift is not an effect of uptake | U0, Uβ, M0, Mβ | D0, Dβ |
| C-2 | the slow course of the reading is not a drift alone | D0, Dβ | U0, Uβ |
| D-1 | a quench with no growth coupling is not what makes the drop | Q | U0, Uβ, D0, Dβ, M0, Mβ |

The rates of every rule are reported in every arm, also in arms that are neither null nor designated for it. In the arms marked β the level acts through spec Eq. 2 over the whole run, so before the drop and in the first ten hours as well; in the arms marked 0 it acts nowhere. The assertion of A-1 is also true in Uβ and Mβ. A-1 has only Dβ as its designated alternative because, where the slow course is shared between runs, a donor's reading is nearly as good a regressor as the run's own, whatever acts on the emission (note, Section 3.9).

**Order, and what is fixed when.**

1. This document is merged.
2. The plan of the synthetic study is written and committed before any run of the study. It holds the generator in full, every arm with its settings and their labels, the seeds, the commands, the tabulation, and a prediction for every cut and every rate.
3. The study is run. Its report gives every cut, every rate, every demotion, and the predictions beside the outcomes.
4. The cuts and the demotions enter Section 10 of this document by a dated amendment. **Until that amendment is merged, no real file is read in a new way**: no program that computes a statistic of Section 3 is run on a file of the dataset, and no summary of a probe file is formed.
5. The code is merged, with a recovery check on synthetic series. It is not run on a file of the dataset before step 6.
6. The one run of Section 7, if at least one rule is left to decide (Section 7.1).

If the study shows that a definition of Section 3 cannot be computed as written, the definition is changed by an amendment under the rules of Section 10, before step 4, and the study is repeated for that test.

## 6. The synthetic generator

The generator of the repository (`record` in `src/main.rs`) is not used as it stands. Under it the model is exactly true, and its probe is "a smooth part that returns to 1, times an hourly fluctuation", which by the probe-w report "does not describe the real probe" (C171). The study's generator must meet the requirements below (note, Section 6.4, item 3). What they leave open, the plan fixes before any run.

### 6.1 Photon series

- Made as a file is recorded and read as a file is read (spec Section 4.3, A2.10): 1 s rows of the real lengths (85,043, 71,170 and 62,142 rows), Poisson counts, a systematic ε per 1 h bin with SD 0.05 and neighbour correlation e⁻¹, then the registered exclusions and binning.
- **Base truth (post hoc):** the L1 row of the primary ladder of the record (line 33) for the shape and the nuisances, and line 5 for F, T_e and t₀, as the beta-check study took them. These are fitted values of the same runs whose outcome prompted this document. The choice is post hoc, and the study says so wherever it reports a rate.
- **Exponent:** β = 0 in the arms marked 0, and β = −0.4576264673839577, the recorded value, in the arms marked β, acting through spec Eq. 2 on the synthetic reading of the same replicate.
- **S2** is generated and calibrated again in every replicate, with a systematic of SD 0.0057, the recorded fractional RMS (line 5), as the beta-check study did (a choice of that study; unsupported).
- **Floor (post hoc).** The floor of the three cell runs of a replicate is the true floor of its S2 plus one draw b from a normal distribution with SD 21 cps, drawn again while the floor would be negative. 21 cps is the SD of the row of the band of F that the record took (A5.8; line 107). It is taken from the record after the record was read: post hoc. That the error of the floor has this distribution is unsupported. The beta-check generator, whose floor error came only from its S2 refit (SD of F̂ 1.7945 and 1.6113 cps in its arms 1 and 2; its report, Section 5), did not reproduce how β̂ moved with F (C167).
- **Structured misfit.** The generating truth departs from the registered model in the three ways the note reads from the record (its Section 3.6): a sharpness per run (κ_r), a transient shape per run (T_e,r), and a level after the drop that is not flat (Eqs. 2b and 16 of the note, with a finite τ_ρ). All three are present in every arm, at sizes that the plan fixes. **Check:** in every arm, the median, over the replicates whose L1 fits are converged, of each of the three χ² of the L1 step of the primary ladder (calibration on run a, held out on runs b and c) lies within a factor 2 of its recorded value: 31.9972, 27.5163 and 103.6423 (line 33). An arm that fails is not admissible (Section 5). The factor 2 is a setting. The arms Q (Section 6.4) are exempt from this check.

### 6.2 The reading

- **From the oxygen balance.** The reading is made from the latent state of the same replicate through Eq. 15 of the note, sampled as a real probe file is (one sample every 300 s from 300 s; 284, 238 and 208 samples). It is not a dip that returns to 1.
- **Three kinds of slow course**, each with β at 0 and at the recorded value:
  - **U:** the slow course is caused by uptake, through Eq. 15 alone.
  - **D:** the slow course is a drift unrelated to the cells: drawn independently of the latent state, per run and replicate, with no feature at t_d.
  - **M:** a mixture of the two, in proportions the plan fixes.
- **The first ten hours.** In every arm the reading also has an early course of the kind the authors describe, a fall and then a rise, that is not made from the latent state (C71: established as their description; its cause is speculative). The kinds U, D and M differ in the course after it.
- **Bracket.** The constants of Eq. 15 (Γ_r, χ, τ_ρ, τ_O, p*_r), the size and time scale of the drift, the size of the early course, the hour-scale fluctuation and the noise of a single 5-min sample are unsupported for this vessel (C70, C145, C189). The plan gives each a finite list of settings and its label. The sample noise is bracketed from 0 upward: no statistic that has been formed from the real probes measures the noise of a single sample, and P-C and P-D depend on it. The arms of a kind are its settings. A cut is taken over all admissible null arms (Section 5), so it holds for the least favourable admissible setting.

### 6.3 Admissibility of a synthetic probe

An arm is used only if it is probe-admissible: the real probes are not unusual among its probes in the three statistics of the probe-w report, in all three runs at once. Ŵ, K and σ_lin are computed on the synthetic probe of each run exactly as Appendix B defines them, in each of the 300 replicates of the arm. **Near** means: the measured value m of Appendix B lies inside the central 90 % of the arm's values. The arm is **probe-admissible** if, for each of the three statistics T and each run r = a, b, c,

```
at least 15 of the 300 replicates have T_r ≤ m_T,r   and   at least 15 have T_r ≥ m_T,r            (E5)
```

All nine conditions must hold. A replicate in which the statistic is not computable counts on neither side. The 90 % is a setting (unsupported); it is the range in which the probe-w report gives the scatter of its statistics. Alternative not taken: a fixed tolerance on the arm's median. A measured value is one draw, and a fixed tolerance narrower than the scatter of the statistic would reject the generating process of the real probe itself. The probe-admissibility of every setting on the plan's list is computed from probes alone, with no photon fit. The tests are run in the probe-admissible arms; the check of Section 6.1 is made there, and the rates of Section 5 are taken in the arms that are admissible. A setting added afterwards is a dated change to the plan, with its reason, made before the tests are run in it. If a kind has no admissible arm, the report says so, and Section 5 demotes the rules that are left without a null arm or without a designated alternative arm.

### 6.4 Arms Q, for P-D alone

There is one arm Q for each probe-admissible setting of kind U. An arm Q has c_μ = 0 and β = −1, so it is neither U0 nor Uβ, and whether these pass the check of Section 6.1 does not bear on it; it is admissible if it is itself probe-admissible (Section 5). In each, the cell source has no growth coupling and the quench is at its upper end: spec Eq. 2 with c_μ = 0 and β = −1, the reading of kind U, and everything else as in Section 6.1. Under them the bound of Section 3.5 is met with equality once the density is flat. They are the null arms of D-1 and enter no other rule.

## 7. The run on the real files

### 7.1 What is run

**Whether the run is made.** The run is made if at least one rule survives the study, that is, is not demoted (Section 5). Every statistic of Section 3 is computed and printed in it, whether its rule survived, was demoted or is not computable; the statistics of a demoted rule are printed as "reported, decides nothing". Selective reporting would be worse than the loss of the blind tags that printing them spends. This is the coordinator's ruling of 2026-12-04, for the owner to confirm. If every rule is demoted, no run is made on the real files, and the dated amendment of Section 5, step 4, states that these files cannot decide the question by these tests. That outcome is a result and is recorded as one, in that amendment.

One run of the five tests on the existing files, after the amendment of Section 5, step 4, from a build of main whose commit is recorded. It is made once. It is recorded and published as the two runs were (`results/README.md`): standard output, standard error, exit status and wall time verbatim, the commands, the build and machine record, and a README, with absolute local paths replaced by placeholders and nothing else changed.

Before any statistic of Section 3 is formed, the program forms the S2 calibration, t_d of the three runs and the base fits, and compares them with the record: line 5 for F, T_e and t₀; line 15 for the three t_d; line 33 for the shape, the three χ² and the nine nuisances, each to the digits the record prints. The base fits are also formed at F− and at F+ (R-12), as A5.8 forms the primary ladder there: T̂_e, t̂₀ and s stay, and every fit has its starts formed with that F. Their L1 step is compared in the same way with lines 126 and 146. If a value differs, or the S2 fit or a base fit at any of the three floors is not converged, the program stops and writes no statistic of Section 3.

With the recorded t_d, B_c holds every kept bin of run c, and the fits of P-A on run c that use no placebo are the L0, L1 and L2 fits of the ladder calibrated on run c. The program forms these first of the statistics of Section 3 and compares their χ², and β̂ of L2, with lines 38 to 40, to the digits printed. A difference stops the run in the same way.

### 7.2 What the record must contain

- The build commit; this document with the amendments in force; the SHA-256 of every file read, against [data/README.md](../data/README.md).
- The comparison of Section 7.1.
- For every fit: its bins, its point, its χ², the start reported, the number of ends within 10⁻⁶, P and the mark, as A4.8 lists them.
- For every test: each statistic of Section 3 in full precision, including those that decide nothing; B_r and the windows as bin lists; t_up,r and t_d,r.
- For every rule: its cut, or "none" where no cut was formed (Section 5); whether it is demoted; its Z; and its outcome: fired, not fired, not computable with the reason, or, for a demoted rule, "demoted (reported, decides nothing)".
- The band of F. At F− and at F+, with the base fits formed there (Section 7.1), P-A, P-B, P-G and P-D are each formed again in full by the rules of Section 3: every fit of P-A and every window fit with that F and its own starts, and D_r with that F. t_d, B_r, the windows, the cubic, Ω⁺_r and all of P-C do not depend on F and are not formed again. Every statistic so formed is printed, whatever the outcome of its rule. Of A-1, B-1, G-1, G-2 and D-1, each rule that is not demoted is evaluated there at its cut, and its line carries a flag where the outcome differs from that at F̂, "not computable" counting as an outcome of its own. A demoted rule is not evaluated there and carries no flag. A flag is not an outcome and changes none. The cuts are set at F̂: the study forms nothing at F− or F+.
- The statements of Section 7.3, word for word.
- A list of everything about the probe files that the program printed. It prints no reading, no sample time other than t_up,r, and no series.
- An exposure section, as in part D of the earlier records. It states that every statistic of Section 3 was computed and printed in this record, whatever the outcome of its rule, and is seen from the date of the run, so that any later specification declares it.

**No fitted value from this run is reported as a finding.** The exponents of P-A, P-B and P-G are statistics of tests. None is an estimate of an effect of oxygen, and none is quoted as one in the record, in a README or elsewhere.

### 7.3 Which outcome leads to which statement

- A rule that is not demoted and fires yields its statement of Section 3, and the candidate it names is dropped from the list of Section 1 in the form the rule names.
- A rule that does not fire, is demoted or is not computable removes nothing. Its line in the record says which of the three it was. The statistic of a demoted rule decides nothing, even where it would have fired at its cut.
- If A-1 does not fire, is demoted or is not computable, the record carries this sentence: "The oxygen exponent of the registered model is not interpretable in these files: nothing computed here separates it from the regression of a structured misfit on a slow course of the reading."
- If A-1 is not demoted and fires, that sentence is not written, and the statement of A-1 stands in its place, with its own limits.
- No outcome yields a statement that a candidate is the explanation, that oxygen acts on the emission, or that the real exponent is or is not zero.

## 8. What this specification does not claim

- It reports no fit, no estimate and no result. No statistic of Section 3 has been computed. Amendment 2 (Section 10) corrects this sentence as a statement of fact.
- It does not claim that any candidate of Section 1 is the explanation of the recorded exponent. Removing a candidate does not establish another.
- It does not claim that oxygen acts on the emission of these cultures, with either sign, or that it does not. It makes no statement that the real exponent is or is not zero.
- It does not claim that a cut set by the synthetic study gives a significance level on the real files. The rates are frequencies under a generator that is itself a hypothesis, with three real runs.
- It does not claim that the synthetic reading is the real one. An admissible arm matches three statistics; the slow course of the real reading has not been looked at.
- It changes no verdict of the spec, and scores no registered test again.
- Candidate (g) was written after the exponent was seen. Nothing here supports it.
- It makes no claim about absolute photon yields, emitter identity or spectra, and none about signalling, coherence or diagnostic use.

## 9. Assumptions and settings, with their labels

| Item | Value | Label | Source or reason |
|---|---|---|---|
| The probe clock shares its zero with the photon file | – | unsupported | spec, "How to read" (A1.3) |
| The probe zero is correct | z_r = 0 | unsupported | spec Section 2.3; (C70) |
| The time since the drop is the clock of the latent state (P-A, E1) | – | speculative | note, Section 3.9 |
| The early course of the reading is not caused by the cells (P-G) | – | speculative | the authors' supposition (C71) |
| The reading follows uptake within τ_O (P-C) | – | supported for the balance (C137); τ_O speculative for this vessel | note, Sections 2.1, 3.0 |
| Bound of P-D | D ≤ Ω⁺/(1 + Ω⁺) | follows from Eq. 2g of the note with β_f ≥ 0 and f_q < 1; the quench itself is speculative | note, Section 3.7 |
| Order of the smooth placebo | 3 | setting, unsupported | Section 3.1 |
| Offsets of the windows of P-B | −0.25 h, +0.5 h | setting, unsupported | those of D_r in T3 |
| End of the window of P-G | 10 h | setting, unsupported | note, Section 6.2; (C71) |
| Window of P-C | ±1 h | setting, unsupported | Section 3.4 |
| Smoothing of P-C | 15-min mean, slope over ±15 min | setting, unsupported | that of T4 (A1.23) |
| Starts of the window fit | β = 0.5, 0, −0.5 at Ĝ_r | setting of the search, not an estimate | 0.5 is the registered shape start (A1.13) |
| Limits of the error rates | 0.05 and 0.20 | setting, unsupported: conventional values | Section 5 |
| Replicates per arm | 300 | setting, unsupported | as arms 1 and 2 of the beta-check study |
| "Near" | inside the central 90 % of the arm | setting, unsupported | Section 6.3; the 5 % to 95 % range of the probe-w report |
| Size check of the misfit | factor 2 | setting, unsupported | Section 6.1 |
| Base truth of the generator | the primary L1 row and the S2 line of the record | post hoc: fitted values of the same runs; a setting, not an estimate | Section 6.1 |
| SD of the floor error in the generator | 21 cps | post hoc: the row of A5.8 that the record took; its use as an error distribution is unsupported | Section 6.1 |
| "Away" value of the exponent | −0.4576264673839577 | the recorded value (C150); not an estimate of an effect | Section 6.1 |
| Saturation reading | largest reading of the run | unsupported; used by no test | Section 4 |

## 10. Amendment log

The rules of the spec for choosing a reading (Section 12, Amendment 1) are adopted. They are quoted as written there:

- "R1. Where the text of the specification settles the point, the text stands. A number that the text relays as a description does not override a rule that the text states."
- "R2. Where the text leaves the point open and the merged code took a reading without having seen any count value or statistic from the dataset, that reading stands. PR #3 read no dataset file; the only output of PR #4 from the dataset is the structural table. Such a reading was fixed blind, and the synthetic recovery results are known only for it."
- "R3. Otherwise, the reading that needs no further convention or parameter."
- "R4. No reading was chosen for its expected effect on a prediction of Section 6. Where the direction of an effect on a test is known, the body text states it (A1.6, A1.19, A1.23)."

How they read here. In R1, "the specification" is this document; where it is silent and reuses a rule of the spec, the spec's text stands. In R2, the merged code is the code of Section 5, step 5, and the reading must have been taken before the run of Section 7; its second and third sentences describe the first specification and have no counterpart here. In R4, "a prediction of Section 6" is a rule of Section 3. Every amendment is dated, says what was known when it was written, and names the alternative not taken. After the run of Section 7 no amendment changes a definition, a cut or a rule of Sections 3 and 5; a later amendment can only correct a statement of fact.

### Amendment 1, 2026-12-09: the cuts and the demotions of the synthetic study

**What it does.** It records what Section 5, step 4, names: the cut of each rule and whether the rule is demoted, with the reason. It changes no definition, rule, prediction or procedure of this document, and no text outside this section. The Status line describes the document as written on 2026-12-04; the cuts it says are not yet fixed are those below.

**Source.** The synthetic study of Section 6, planned in [exclusion-study/PLAN.md](exclusion-study/PLAN.md) and reported in [exclusion-study/REPORT.md](exclusion-study/REPORT.md). The report draws on [exclusion-study/out/TABLES.md](exclusion-study/out/TABLES.md), made by `study tab`. Every cut, count and rate below is taken from TABLES.md, except D-1's false-negative rate of 0.190, which is from REPORT.md §1 and labelled so; the limits 0.05 and 0.20, the count 16 and the standard error 0.023 are those of Section 5. "Part" names a part of TABLES.md. The report gives rates to three digits, TABLES.md to four; the four are used here. The outputs and the report were committed at 901a79e22c57d4f4b54da348310d01c53a060a74 on the branch study/exclusion-join and are brought here unchanged. By REPORT.md §8.1, every session of the run and the join (J in the report, made on the owner's machine) built from commit 43e5a951459a6cda4314e0b7aad0d9d2e7b44829 (branch study/exclusion-synthetic) with `cargo build --release --locked`. J's binary has SHA-256 591e7ce1b0a6e556b6351b54e53c02089932e13ae10025b360d7cb9c3bbf7d8d; every cloud session built one with SHA-256 c92e5fd077e1b4975d4dc4e962f5b9b8d3b55fe74282780aa0f277d7593838e1. The two are builds on different machines; the identity checks of REPORT.md §8.2 are on their outputs. That code is not on main; it is step 5 of Section 5.

**What the values are.** Every value is from synthetic series made by the generator of plan §2; no real file was read for the study. The generator is a hypothesis, not evidence, and each cut is the output of the procedure of Section 5 on it: it rests on the settings of plan §2 and §3 and of plan Changes 3 and 4, with their labels, and is no better supported than they are. Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1). The settings of kinds U and M in the test pass were chosen post hoc, after the record was read and after the probe pass of the 13 first settings was seen (plan Changes 3 and 4). The values say what the rules do on the simulator's arms. They say nothing about any measurement, and none is an estimate of an effect.

**Arms.** The test pass had 60 arms (TABLES.md, opening): 43 admissible arms, D1-0, D1-b, D3-0, D3-b and 39 of kinds U and M, and 17 probe-admissible arms Q. U23-b, U24-b and M8-b are probe-admissible, failed the check of Section 6.1 in the base pass (REPORT.md §2.3; part 1) and are not in the test pass. Every rule has at least one admissible null arm and one admissible designated arm.

**Fireability** (part 2). No rule is demoted for fireability. The fewest replicates that can fire in an admissible null arm, against the 16 of Section 5: A-1 254 (M7-0); B-1 296 (U14-0); G-1 296 (U14-b); G-2 296 (U14-0); C-1 300; C-2 300; D-1 222 (Q27).

**Cuts and demotions.** Cuts from part 3; demotions and their reasons from part 5, which follow from the counts of part 4 under the demotion rule of Section 5 and plan §7.5.

| Rule | 15-of-300 value | Cut | Demoted | Reason |
|---|---|---|---|---|
| A-1 | 1.406654293807824 | 1.406654293807824 | yes | false-negative rate 0.8667 in D1-b and 0.8633 in D3-b, its two admissible designated arms |
| B-1 | 0.352129449558022 | 0.352129449558022 | yes | false-negative rate above 0.20 in all 20 admissible designated arms, from 0.6533 (U28-b) to 0.8233 (U21-b) |
| G-1 | 0.3119651051998407 | 0.3119651051998407 | yes | false-negative rate above 0.20 in all 23 admissible designated arms, from 0.8467 (U28-0) to 0.9533 (U25-0) |
| G-2 | 0.31359825941422603 | 0.31359825941422603 | yes | false-negative rate above 0.20 in all 20 admissible designated arms, from 0.6367 (U28-b) to 0.8333 (U20-b and U21-b) |
| C-1 | 9 | 9 steps | yes | false-negative rate 0.6533 in D1-0, 0.6500 in D1-b, 0.7467 in D3-0 and 0.7833 in D3-b, its four designated arms |
| C-2 | 9 (c_C) | 9 steps | yes | false-positive rate 0.2167 in D1-0, 0.2400 in D1-b, 0.3300 in D3-0 and 0.3300 in D3-b, its four null arms; false-negative rate above 0.20 in 29 of its 32 admissible designated arms, from 0.2033 (U17-0) to 0.3600 (U26-b) |
| D-1 | -0.0069980423222649624 | 0 | no | see below |

At its cut, no rule but C-2 has a null arm with more than 15 of 300 firing (part 4). Each demotion is by the rates; none is by fireability or by a missing arm.

**D-1.** Its 15-of-300 value is -0.0069980423222649624; the cut is the larger of 0 and that value, so 0 (Section 5; part 3). At the cut its null arms, the 17 arms Q, fire in 0 to 11 of 300, the most being Q28 at 11/300 = 0.0367 (part 4). Its 43 admissible designated arms fire in 243 to 272 of 300; the fewest, U16-b at 243/300 = 0.8100, gives the largest false-negative rate, 0.190 (REPORT.md §1), against the limit 0.20. The rates "are applied as observed" with no allowance for sampling error (Section 5; plan §7.5), so D-1 is not demoted.

**What follows.** D-1 is the one rule not demoted. Section 7.1: "The run is made if at least one rule survives the study, that is, is not demoted (Section 5)." For the other six, Section 5: "A demoted rule is still computed in the run of Section 7 and its statistics are printed. It removes no candidate and yields no statement."

**State of knowledge.** This amendment was written after the study was run and reported, with all its outputs known. Its writer read this document, PLAN.md, REPORT.md and the opening and parts 1 to 5 of TABLES.md, and checked each demotion against the counts of part 4. The writer opened no file of the dataset, ran no command of the study, and ran no program on a file of the dataset; the outputs are taken as committed, not made again.

**Alternative not taken.** No cut or demotion here is a choice: each follows from Section 5 and the counts of TABLES.md. The one point where another course could be argued is D-1, whose largest false-negative rate, 0.190, is within one standard error (0.023 at 0.20, Section 5) of the limit. Reading it with an allowance for sampling error, which would leave D-1's standing open, was not taken: Section 5 and plan §7.5 exclude it.

### Amendment 2, 2026-12-22: the Status paragraph corrected as a statement of fact

**What it does.** It corrects, as statements of fact, three sentences, two of the Status paragraph and one of Section 8, that were true when written on 2026-12-04 and are not true now. It changes no definition, cut, rule, prediction or procedure of this document, and no statement of Section 7.3. Outside this section it changes only the Status paragraph and the first item of Section 8, to the end of each of which it appends the text quoted below; the stale sentences stay as written. This follows the spec, where "a stale sentence stays as written, and the entry below names it and says what now holds" and "the tagged text is appended to the paragraph that holds the stale sentence" (spec, Amendment 7, "What is unchanged"). No tag is used here, since tags such as A1.6 name entries of the spec (How to read).

| Sentence (Status paragraph unless named) | What now holds | Pointer |
|---|---|---|
| "No threshold is fixed yet (Section 5)." | The cut of each rule and whether it is demoted are fixed, as Section 5, step 4, requires. | Amendment 1, 2026-12-09 (pull request 25) |
| "No test of this document has been computed, and no code for it exists." | The program of Section 7, with its recovery check on synthetic series (Section 5, step 5), is on main. The one run of Section 7 was made on 2026-12-10. Its record states: "Every statistic of Section 3 was computed and printed in `exclusion.stdout`, whatever the outcome of its rule, and is seen from 2026-12-10, so that any later specification declares it." It gives the build: "Build commit: b26d645eaded1e197476d7ad144dca4f22a54735 (main)", and the specification the run was made under: "docs/exclusion-tests-spec.md with Amendment 1 (2026-12-09) in force". | pull request 26; [results/2026-12-10-exclusion-run/](../results/2026-12-10-exclusion-run/), README, "Exposure" and "Provenance" (pull request 28) |
| Section 8, first item: "No statistic of Section 3 has been computed." | The one run of Section 7 was made on 2026-12-10. Its record states: "Every statistic of Section 3 was computed and printed in `exclusion.stdout`, whatever the outcome of its rule, and is seen from 2026-12-10, so that any later specification declares it." | [results/2026-12-10-exclusion-run/](../results/2026-12-10-exclusion-run/), README, "Exposure" (pull request 28) |

The other sentences of the Status paragraph are not corrected. The run was made, so the end "with no run on the real files" (Section 7.1) did not arise. Which statements of Section 7.3 the record carries is given in its README, "Statements of Section 7.3", in the program's words; this amendment does not restate them.

**Text appended to the Status paragraph.** "Amendment 2 (Section 10), dated 2026-12-22, corrects two sentences above as statements of fact, and one sentence of Section 8; each stays as written, and each was true when written. The cuts and the demotions are fixed by Amendment 1 (2026-12-09). The program of Section 7 was merged by pull request 26. The one run of Section 7 was made on 2026-12-10; its record is [results/2026-12-10-exclusion-run/](../results/2026-12-10-exclusion-run/), merged by pull request 28. Amendment 2 changes no definition, cut or rule."

**Text appended to the first item of Section 8.** "Amendment 2 (Section 10) corrects this sentence as a statement of fact."

**State of knowledge.** This amendment was written after the record of the run had been published on main by pull request 28. Its writer read this document in full, the Status line and Amendment 7 of the spec, and the README of the record; of the other files of the record it saw the names alone. It opened no file of the dataset and ran no program. The README of the record, written before that merge, says: "This record is local; it has not been pushed or published." The merge published it; this amendment does not change that file.

**Alternatives not taken.** Leaving the Status paragraph as written and correcting it in this log alone, as Amendment 1 did ("The Status line describes the document as written on 2026-12-04"): not taken, because the paragraph is read first and its two sentences would still read as the present state. Editing the three sentences in place: not taken, because it would remove what was true when this document was written, on which Section A and this log rest. Neither could change a statistic or an outcome.

## Appendix B. The three statistics of the probe-w report

Restated from the plan and the report of that study (`results/posthoc/2026-12-04-probe-w/`; C171), so that Section 6.3 can be computed. Nothing is changed. They are computed per run from a probe series of samples k = 1, 2, … at t_k = k/12 h with readings p_k.

**Constants.** H_r = 22, 18, 16. Photon rows 85,043, 71,170, 62,142. Truth T0: μ₀ = 0.2996 h⁻¹, κ = 0.0687, c_μ = 0.9771, β = 0; (A, G, t_½) = (18.6933, 1545.0255, 9.9968) for run a, (57.2064, 2030.5179, 10.3512) for run b, (504.0382, 1919.5976, 10.5894) for run c; F = 76.87937116815307 cps, T_e = 9.637668169384948 h, t₀ = 0, s = 0.05. These are the L1 row and the S2 line of the record (lines 33 and 5).

**Ŵ_r.** m_i is the mean of ln p_k over k = 12i + 1 … 12i + 12, for i = 1 … H_r. D_i = m_(i−1) − 2·m_i + m_(i+1), for i = 2 … H_r − 1. Ŵ_r = median of |D_i| divided by 1.2303911496863134; the median of an even number of values is the mean of the two middle ones.

**K_r.** The correlation, over the kept 1 h bins i = 1 … H_r of the series below, of u_i with u_i·z_i. u_i is u of spec Eq. 3 at the bin centre with μ₀, κ and t_½,r of T0. z_i is the mean of o_r over the seconds of bin i, minus its mean over the bins, divided by its population SD over the bins.

**σ_lin,r.** The series is `data::grid` on a count vector of the run's row count, whose values are not used, with rows 0 to 1799 removed and no other exclusion, in 1 h bins, with the probe as its oxygen series. C_i(θ) is the exact bin value of spec Eq. 10 with θ = (μ₀, κ, c_μ, β, A, G, t_½) and the constants above. J_ij = ∂C_i/∂θ_j at T0 of run r, by central differences with step 10⁻⁶·max(|θ_j|, 0.1), all seven columns. W_i = 1/(C_i/3600 + (0.05·C_i)²). Σ_ij = δ_ij·C_i/3600 + 0.05²·C_i·C_j·e^(−|i−j|). M = (JᵀWJ)⁻¹JᵀW. σ_lin,r = √[(MΣMᵀ)_ββ].

**Measured values** (`out/real.txt` of that study; C171):

| Run | Ŵ_r | K_r | σ_lin,r |
|---|---|---|---|
| a | 0.020419481981526395 | −0.4711016109778703 | 0.19375329196470498 |
| b | 0.03463453819479337 | −0.36101763559115013 | 0.2638685267417447 |
| c | 0.028907625465885035 | −0.6062348387135365 | 0.3551481481910997 |

By that report these are statistics of the probe files and not statements about the exponent, and σ_lin "is not an error bar for −0.4576".
