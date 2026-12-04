# A pre-registered effective model of ultraweak photon emission from yeast cultures, tested on open data with held-out runs

[Authors: to be decided by the repository owner]

[Affiliations: to be decided]

Draft of 2026-12-04. Not peer reviewed. Not posted.

## Abstract

Yeast cultures emit ultraweak light, and an open dataset [Vahalova2021; Vahalova2020data] records it through three bioreactor growth runs and a set of perturbation experiments. Before fitting any model to the data we wrote down an effective model of the count rate and thirteen tests (sixteen verdicts) with pass and fail thresholds. Its per-cell emission can follow cell number or growth rate, with an oxygen exponent as a further rung; shape parameters were fitted on one run and scored on two others. Amendments 4 to 6, made before the second real-data run, were written after the first run's output existed, and we say which results they can move. In the second run, which governs, ten verdicts were pass, three fail (one expected), two inconclusive and one not computable. Growth coupling earned its place on the held-out runs (growth-coupled share 0.977); the oxygen rung did not; and the fitted oxygen exponent, −0.4576, fell outside the registered range [0, 2]. A post hoc synthetic check describes how often such an exponent arises under one generator; it says nothing about the real exponent. The model is a hypothesis, not evidence.

## 1. Introduction

The accepted sources of ultraweak light from cells are triplet excited carbonyls and singlet oxygen formed by the recombination of peroxyl radicals and the decomposition of dioxetanes (review-level consensus; [Pospisil2019; Fedorova2006; Romodin2021]).

Vahalová, Červinková and Cifra recorded the emission of *Saccharomyces cerevisiae* in a bioreactor with pH, oxygen and temperature probes, with ascorbate and Fenton experiments, and published the raw files under CC BY 4.0 [Vahalova2021; Vahalova2020data]. They report that the emission rises with cell number, drops sharply at about 12 h while oxygen is still present, falls steeply after 1 mM ascorbate and transiently after 0.1 mM, and rises when Fenton reagent is added. They propose, without testing it, that emission is proportional to metabolically active biomass times a per-biomass rate of reactive-oxygen generation, with activity indicated by the growth rate [Vahalova2021].

We asked whether a small effective law, with the fast chemistry eliminated, describes these files, and which of its ingredients transfer to held-out runs under a rule fixed in advance. Because the answer is easily shaped by the person fitting, we wrote the law, the ladder, the scoring rule and the tests with their thresholds into a specification before any model was fitted to the dataset, listed what had already been seen, and kept every later change as a dated amendment. That specification, docs/model-spec.md in the repository, is the registration: the first run's build (a9d34e3) carries it through Amendment 3, the second's (dc04f51) through Amendment 6, as their provenance lines state. It is the source of every statement of method below; the run records (results/) are the source of every result number.

The simulator is a hypothesis, not evidence. A pass does not establish the model, and a fail does not establish an alternative.

## 2. Methods

### 2.1 Data

The analysis uses version 10.5281/zenodo.4382343 of the dataset, tied to a SHA-256 checksum per file; the driver read 22 files and reported each checksum as matching (second-run record, Part A). They comprise bioreactor runs a, b and c, two ascorbate runs (0.1 and 1 mM), a medium file (S2), a flask file with glucose re-supply (S3) and twelve Fenton files at 0 to 10⁹ cells mL⁻¹ (spec, Section 1.1). The detector is a photon-counting module covering 300–650 nm (spec, Section 1.2; ledger C50). Cell density was not measured during any photon run; the only bioreactor growth data are from a separate, unpaired run (spec, Section 1.1; ledger C67). The probe columns are not labelled by the authors, and oxygen is in arbitrary units whose scale differs between runs (spec, Section 1.1; ledger C67).

### 2.2 The effective law

The expected count rate of run r is (spec, Section 2.3, Eqs. 1–4)

    C_r(t) = F + A_r·ℓ(t) + σ_r(t)
    σ_r(t) = G_r · u_r(t) · [ (1 − c_μ) + c_μ·φ_r(t) ] · o_r(t)^β
    du_r/dt = μ₀ · u_r · φ_r,   φ_r = (1 + κ)(1 − u_r) / (1 + κ − u_r),   u_r(t_½,r) = 1/2

F is a floor (dark rate plus steady medium emission). A_r·ℓ(t) is the decaying transient of the medium after light exposure, ℓ(t) = ln[1 + T_e/(t + t₀)] / ln[1 + T_e/(t_ref + t₀)], t_ref = 0.5 h (spec, Eq. 6). u_r is a latent relative cell density growing at rate μ₀ and stopping with a sharpness set by κ; φ_r is its relative growth rate. c_μ is the growth-coupled share of per-cell emission: at 0 emission follows cell number, at 1 the growth rate. o_r is the oxygen reading relative to its mean over 1–2 h, with exponent β. G_r, A_r and t_½,r are per-run nuisances.

The fast chemistry is eliminated by a quasi-steady-state reduction whose validity is assumed, not derived [Feliu2019]. An illustrative scheme gives a mechanistic range 0 ≤ β ≤ 2; that range, c_μ and β are labelled speculative (spec, Sections 2.1 and 2.3). The first omitted term of each small parameter gives a band U, following [Furnstahl2015], reported for the best accepted rung of the primary ladder on its fits to runs a, b and c (A3.9); the natural size of an omitted coefficient is assumed, and U decides no test (spec, Section 2.4).

### 2.3 Ladder, calibration, held-out scoring and detector rules

The rungs are nested (spec, Section 4.1): L0, cell density only (μ₀, κ free); L1, growth coupling added (c_μ free); L2, the oxygen exponent added on top of L1 (β free). Growth coupling is tested first: with no oxygen effect in the truth, an oxygen term on top of L0 was accepted in 16 of 16 synthetic replicates, on top of L1 in 0 of 16 (Section 4.1).

F, T_e and t₀ are fitted on S2 and then fixed. Shape parameters are fitted on run a, whose oxygen reading is least collinear with growth among runs with a normal probe scale; on runs b and c only the nuisances are fitted (spec, Section 4.2). Data are averaged in 1 h bins from 1 h, the model is averaged over the same surviving seconds, and a bin's variance is C_i/Δ_i + (s·C_i)² with Δ_i its live seconds and s = 0.05 fixed in advance (spec, Sections 4.3 and 5.5).

The rule (spec, Section 4.3): "A rung earns its place if χ²_b + χ²_c falls by at least 9 relative to the best rung already accepted, and falls in each of the two runs." It "cannot give a significance level". The same procedure with run b and then run c as the calibration run is reported as secondary, "reported but not decisive". Counts in a 1 s bin are Poisson (spec, Section 5.1). Fixed in advance (Section 5.4): blocks of 10 or more zero-count seconds and the 60 s after each, single seconds more than 8 Poisson standard deviations above the local 300 s median, and the first 0.5 h of every bioreactor file are removed; a window is used only if 80 % of its seconds survive. No exclusion applies to the Fenton files.

### 2.4 The registered tests

Section 6.2 of the specification states thirteen tests, T1 to T13, T9 in four parts, each with a statistic and pass and fail conditions; between them lies "inconclusive". Table 1 lists them. Each carries a blindness tag: blind, figure-level (the published figure suggests the outcome) or seen (numbers bearing on it were listed in advance). The specification expected T5 to fail and T12 likely to (Section 10).

### 2.5 Amendment history

Amendments 1 to 3, of 2026-12-02, precede any real-data result: they fix open readings, require exact binning of the model and record the driver's readings. In the first real-data run (2026-12-02) an upper rung had a higher calibration χ² than a rung it contains, which nesting forbids, so the search had stopped short (Amendment 4, "What was seen"). Three amendments followed, all written after that run's output existed:

- Amendment 4 "was written AFTER the first real-data results had been seen". It adds nested starts, a Gauss–Newton polish and a convergence standard to the ladder fits, and withdraws the first run's T9 (iii) and (iv).
- Amendment 5 "was also written after the first real-data results had been seen". It polishes the S2 calibration, bounds T_e and κ away from 0, and reports every statistic that depends on F also at F̂ ± 2 SD (the "band of F"). Its constants were fixed from synthetic series by someone who had read the first run's output.
- Amendment 6 "was written after the first real-data run and before the second". It records the readings of the code of Amendments 4 and 5; one entry (A6.6), an owner's decision, changes an order of execution and "can move no statistic, verdict or table".

None of them changes a threshold, window, statistic definition or file assignment of Section 6, or the text of Sections 6 to 8. By A4.10 and A5.12 they can move every ladder output (rung table, T9 (i)–(iv), band of Section 2.4), the S2 calibration, T3, T5, T10, T11 and T13, and T7 where t̂_s exceeds 10⁴ s; A4.7, A5.3, A5.6 and A5.7 add cases in which a result is not computable. The cost, in the specification's words: T9 (iii) and (iv) were tagged blind, and "That no longer holds for any rerun … A reader may weigh the T9 (iii) and (iv) of the second run accordingly" (Amendment 4); Amendment 5 says the same of its rules. Part of the synthetic conditions behind Amendments 4 and 5 was chosen after the first run's output had been read; they are given in results/synthetic-study-conditions.md (A7.3), and the study code stays unpublished.

The second run was made on 2026-12-03 under Amendment 6. Amendment 7, written after it, corrects stale sentences and publishes those conditions; it "changes no rule, reading, threshold, statistic or output" (A7.6). The driver draws no random numbers; a rerun by a reviewer with the same binary gave byte-identical output (second-run record, file list, step 4).

## 3. Results

Numbers in this section are copied from results/2026-12-03-second-run/run.stdout unless another record is named. They are rounded for display to three significant figures, except χ² values, fitted shape parameters and the band-table values, given to the four decimals the record prints, and t_d, given to two decimals as in record Part D; the full values are in the record.

### 3.1 Standing of the two runs

The second run governs. Under A4.10 and A5.12 (results/README.md), the first run's T9 (iii) and (iv) are withdrawn and its other ladder output superseded. T1, T2, T4, T6, T7, T8, T12 and the checksums were expected identical and were, character for character; the statistics of S2, T3, T5, T10, T11, T13 and T9 (i)–(iii), no longer expected identical (A5.12: "A difference is reported with both values and is not a fault"), differ with the verdict unchanged (comparison-with-first-run.md). Every verdict agrees between the runs except T9 (iv), pass in the first (β̂ = 0.316, withdrawn) and fail in the second, and L2 in the ladder calibrated on run c, "no" then "yes".

### 3.2 Calibration on the medium file

The S2 fit gives F = 76.9 cps, T_e = 9.64 h and t₀ = 0 (on its bound), with χ² = 0.2077 on 16 bins of 1 h and a fractional RMS of the residuals of 0.0057, so s stays at 0.05. R = 0.0057 lies in the row 0.01 of the band of F, with SD 21 cps: F− = 34.9 cps and F+ = 119 cps. The SD is a look-up from synthetic series ("This table is fixed", A5.8), not a measured uncertainty of F on these data: "It describes the scatter of F̂ under this generator, not under a misfit" (Amendment 5, Limits).

### 3.3 Registered outcomes

| Test | What it asks | Statistic (second run) | Verdict | Tag (Section 6.2) |
|---|---|---|---|---|
| T1 | Medium transient is not a single exponential | χ²/dof (i) = 1.34; (ii) = 0.0994 | fail | seen |
| T2 | Same transient shape at eightfold amplitude | R_c/R_S2 = 1.18 | pass | blind |
| T3 | Density and first-order oxygen cannot produce the drop | D_b = 0.872, Ω_b = 0.105; D_c = 0.845, Ω_c = 0.0662 | inconclusive | figure-level |
| T4 | Growth arrest (pH) marks the drop | \|t_pH − t_d\| = 0.208 h (b), 0.125 h (c) | pass | figure-level / blind per run |
| T5 | Cell-number scaling of spontaneous emission | Λ = 0.120, 0.155, 0.524 (a, b, c) | fail (expected) | figure-level |
| T6 | Cell-number scaling of Fenton emission | q = 0.595 | inconclusive | blind as to q |
| T7 | Power-law decay after Fenton reagent | median p = 0.821 | pass | seen for the first 30 s of file a; blind otherwise |
| T8 | Amplitude scaling of the late Fenton level | – | not computable | blind |
| T9 (i) | L1 earns its place | fall of χ²_b + χ²_c = 2556.3094 | pass | figure-level |
| T9 (ii) | ĉ_μ > 0.8 | ĉ_μ = 0.977 | pass | figure-level |
| T9 (iii) | L2 does not earn its place | fall of χ²_b + χ²_c = −5.2148 | pass | blind when registered; see 2.5 |
| T9 (iv) | β̂ in [0, 2] | β̂ = −0.4576 | fail | blind when registered; see 2.5 |
| T10 | No large store after 1 mM ascorbate | ρ = 0.0387 | pass | figure-level |
| T11 | No overshoot after 0.1 mM ascorbate | E/D = 0.0166 | pass | figure-level |
| T12 | Glucose re-supply restores emission | ratio 1.89 (t_g = 16 h), 2.30 (t_g = 17 h) | pass | fail or inconclusive called likely |
| T13 | One floor for all bioreactor files | last-hour means 94.4–131 cps against F = 76.9 cps | pass (flagged at F+) | seen |

Table 1. Registered outcomes of the second run. Pass and fail thresholds are those of Section 6.2 of the specification, printed beside each row in the record.

Of the sixteen verdicts, ten are pass, three fail, two inconclusive and one not computable. The specification's readings:

- **T1** fails by clause (i): a single exponential fits S2 with χ²/dof below 2. A5.11: "A fail of T1 by clause (i) at a scatter of 1 % or below carries no information about the kernel" (the output gives a fractional RMS, 0.0057, not a scatter level).
- **T3** is inconclusive: Ω_b = 0.105 is not below 0.1, and the fail condition holds in neither run. Ω assumes the probe zero is right.
- **T4** and **T10** pass with stated conditions: T4 assumes the probe and photon clocks share a zero ("unsupported assumption … An offset would enter test T4 one for one", A1.3); T10 holds "if 1 mM ascorbate removes the source and not the store" (Section 6.2) and "gives a bound, not an estimate" (Section 7).
- **T5** fails as expected; it cannot tell falling per-cell emission from growth slowing before arrest (as L1 with c_μ near 1 predicts) or a final cell number far below that of the unpaired growth run (note T5).
- **T7** passes: p ≤ 1.3 in ten of twelve files (p_d = 1.75 and p_e = 1.40 exceed it), and the exponential has χ²/dof above 2 in all twelve. "A power law here does not establish a barrier distribution" (Section 3.4). Four fits (files g, h, k, l) report unmarked t_s from 6.4204×10⁻⁷ to 7.9458×10⁻⁶ s.
- **T8** is not computable: in file d, ȳ(200–400 s) − B = −212 is not positive (A1.21).
- **T12** passes, against the stated expectation; its time axis may be spliced (Section 6.2).
- **T13** fails at F+, the only flag of the band of F; "Nothing formed at F− or F+ is a verdict" (A5.8).

### 3.4 Rung decisions

| Calibration run | L0 | L1 | L2 | L1 earns | L2 earns |
|---|---|---|---|---|---|
| a (primary), held out b and c | 2687.4680 | 131.1586 | 136.3735 | yes | no |
| b (secondary), held out a and c | 3802.1964 | 167.5860 | 150.7405 | yes | yes |
| c (secondary), held out a and b | 4494.8518 | 280.0067 | 269.5605 | yes | yes |

Table 2. Sum of the held-out χ² over the two held-out runs, per rung and ladder (record, rung-score table).

In the primary ladder (Table 2, Fig. 2), L1 lowers the held-out χ² in each run (b: 1696.4917 to 27.5163; c: 990.9764 to 103.6423) and earns its place. The fitted shape on run a is μ₀ = 0.2996 h⁻¹, κ = 0.0687 and c_μ = 0.9771. L2 raises the sum to 136.3735 (b: 41.2619; c: 95.1116) and does not. In both secondary ladders, which are not decisive, L1 and L2 both earn their place; calibrated on run c, c_μ sits on its bound of 1. At F− and F+ the primary decisions are the same.

The misfit is visible in Fig. 1. Runs b and c bring 18 and 16 bins to scoring. Several residuals exceed U: run c, 1.5 h bin, 117.0600 cps against U = 1.2642 cps; run c, 16.5 h, −63.3662 against 39.4582; run a, 11.5 h, −128.3461 against 88.9209.

### 3.5 The oxygen exponent

T9 (iv) reads β̂ from the L2 calibration fit on run a: β̂ = −0.4576, outside [0, 2], so the test fails. At F− and F+ the fit gives −0.1389 and −0.8863; the secondary L2 fits give −0.4308 (run b) and −0.0973 (run c) (Fig. 3). The specification's readings: β is constrained "only if about 1 or more", and "Oxygen is consumed by the cells, so the reading is partly an effect of the state the model is trying to explain" (Section 7); "A true β of 0 lies on an end of [0, 2], so β̂ falls on either side about equally … A pass or fail of (iv) at a β̂ near 0 says little" (A5.11; it does not say how near). T9 (iii) "has low power: it can fail only if β is about 1 or more (Section 4.3), so a pass says little" (Section 6.2); its pass means "β is below about 1", not "oxygen has no effect" (Section 4.3). The specification makes no claim that oxygen modulates emission in these runs (Section 10).

## 4. Post hoc: chosen after the second run's output was seen

**This synthetic check was designed after the second run's output had been read. It changes no registered verdict and says nothing about the real oxygen exponent. Its code and outputs are not yet public**; the numbers below are copied from its local report.

The question: under the repository's own generator, how often does the registered pipeline give an exponent as far from zero as the recorded one (OBS, −0.4576264673839577) when the true exponent is zero? It used the driver's code at build dc04f51. Synthetic runs had a cell-run systematic of SD 0.05 per 1 h bin and a probe fluctuation w of SD 0.1 per bin; S2 had a systematic of SD 0.0057 (a study choice) and was recalibrated in each replicate. Truths were the fitted primary L1 row with β = 0 (arm 1) and the fitted L2 row with β = OBS (arm 2), 300 replicates each, plus seven sensitivity arms of 100. That β is the full recorded value by "Change 1", appended to the plan at 22:12:58, after the run had started at 22:11:52 (report header and §1). Of 35 predictions written before any replicate, 34 fell in their planned range; the one outside (P33, arm 1) was the joint event of β̂ negative at F̂, F− and F+, in 25 of 100 replicates against a planned 30–55 %.

Under β = 0 at w SD 0.1, β̂ from run a had median 0.0128 and SD 0.2635; β̂ was at or below OBS in 17 of 300 replicates (5.7 ± 1.3 %) and |β̂| was at least |OBS| in 34 of 300 (11.3 ± 1.8 %); T9 (iv) failed in 144 of 300, and L2 earned its place in the primary ladder in 2 of 300. The whole observed pattern of rung decisions and β̂ signs occurred in 0 of 300 replicates under β = 0 (≤ 1.0 %, one-sided 95 %) and 22 of 300 under β = OBS. The report states: "That is a statement about these two generators, not about which truth holds. A ratio of frequencies is not a probability."

Limits, as the report states them:

- The scatter of β̂ is set mostly by the probe fluctuation w, a synthetic choice: at w SD 0.03 and 0, β̂ ≤ OBS occurs under β = 0 in 28 and 34 of 100 replicates. Where the real probe lies is not known. The secondary ladders and the band of F were run only at w SD 0.1, so the 0-of-300 against 22-of-300 contrast "is therefore a statement at w = 0.1"; at lower w the truths come closer (L2 earning under β = OBS: 20 and 6 of 100, against 108 of 300).
- The synthetic probe does not reproduce the specification's collinearity of 0.9 for run b under any arm, and the definitions may differ.
- The generator has the model exactly true. In the report's words, "The real held-out χ² values are several times what noise at s = 0.05 gives, so the real misfit is structured", and "the frequencies of 'earns its place' do not carry over to the real runs, in either direction".
- The generator does not reproduce how the real β̂ moved with F: the report gives −0.7474 for β̂(F+) − β̂(F−), reached by no replicate.
- The truths are fitted values of the same run whose outcome is compared: "This is a post hoc self-consistency check, not a test."

## 5. Discussion

This section goes beyond the specification's readings, within what the records show.

**What agrees with the original authors' findings.** The outputs agree with observations of [Vahalova2021]: a sharp drop in each run (t_d = 12.92, 13.25 and 13.33 h of file time, about 1 h later than the published axis; spec, "How to read"); a steep fall after 1 mM ascorbate, with net emission 0.5–1 h later at 0.0387 of its level before (T10); and Fenton net counts over 60 s rising from 0 to 10⁷ to 10⁸ cells mL⁻¹ (T6). These are the authors' findings measured again on their files, not independent confirmations. T11, no overshoot above the extrapolated trend after 0.1 mM, is this work's test, not their finding.

**What this work adds.** Registered tests of one effective law, all outcomes reported. A term letting per-cell emission follow the latent growth rate transfers to held-out runs, lowering their χ² sum from 2687.4680 to 131.1586. L0 can only "rise and plateau" (Section 4.1), so this fall records first of all a drop that a monotonic density curve cannot make. ĉ_μ is 0.977 at F̂, 0.954 at F− and 1 (on bound) at F+; c_μ is labelled speculative and "trades against any error in F" (Section 7). The result is consistent with the authors' untested proposal that emission follows activity indicated by growth rate; it does not establish it, since any emission component that tracks the growth rate would fit the same way (Limitations). The oxygen term does not transfer in the primary ladder, and its exponent has the sign the illustrative scheme excludes. The dataset constrains β only if it is about 1 or more (spec, Section 7), and Section 4 cannot say which truth holds. The sign of β̂ is an open point, not a finding.

The dataset cannot test proton-motive force or ATP demand; the specification's Section 8 lists that extension as untestable with these data.

## 6. Limitations

- **One dataset, one laboratory, three bioreactor runs** [Vahalova2020data], with one ascorbate run per dose. Held-out scoring uses two runs, and the rule gives no significance level.
- **No measured cell density** alongside the photons (ledger C67). The growth curve is latent, inferred from the photons; the only growth data come from an unpaired run (spec, Sections 1.1 and 7).
- **The oxygen probe is not an independent input.** Its zero is assumed, its gain differs between runs, and oxygen is consumed by the cells (spec, Sections 2.3 and 7). The dataset has no oxygen manipulation.
- **No dark file; a wide band of F.** Dark rate and medium emission cannot be separated (spec, Section 5.2). The band of F runs from 34.9 to 119 cps around F̂ = 76.9 cps, and β̂ moves from −0.1389 to −0.8863 across it.
- **Tests that were not blind.** T1, T7 and T13 were tagged seen, and T3, T4, T5, T10, T11 and T9 (i), (ii) wholly or partly figure-level (Table 1). Amendments 4, 5 and 6 came after the first run's output existed, and 4 and 5 were written or reviewed by authors or reviewers who had read it; the blind tags of T9 (iii) and (iv) no longer hold, and any statistic these amendments changed may be weighed accordingly (Section 2.5).
- **Misfit on held-out runs.** The best accepted model leaves residuals outside its own band U in several bins (Section 3.4, Fig. 1); the rule compares rungs and does not show any rung adequate. The synthetic studies behind the amendments had the model exactly true (spec, Section 11).
- **Growth coupling is not specific to reactive-oxygen chemistry.** c_μ measures how far emission follows the latent growth rate rather than density; nothing ties it to a radical pathway, and no coefficient has a mechanistic meaning beyond its definition (spec, Section 10). A change of emitter mix or spectral overlap at the metabolic switch also enters 1 − c_μ (Section 5.3).
- **Searches.** Convergence marks are a standard, not a proof of a global minimum (spec, Amendment 4).

## 7. What data would decide the open points

- A dark recording of the same detector and vessel, to separate dark rate from medium emission.
- Cell density measured in the photon runs, to replace the latent curve.
- Graded oxygen at fixed growth state with a calibrated probe zero, to measure β; no source read reports emission against graded oxygen partial pressure in cells [Prasad2011; Oros2018; Vahalova2021; Bereta2021] (ledger C09).
- More runs, from more than one laboratory.
- Several ascorbate doses with replicates (spec, Section 6.2, dose scaling).
- Glucose re-supply with a marked addition time, and spectrally resolved detection.

## 8. Data and code availability

The dataset is [Vahalova2020data], doi:10.5281/zenodo.4382342 (files of version 10.5281/zenodo.4382343), CC BY 4.0. The specification, driver, claim ledger and both run records (results/, published at commit d2d5cff) are in the repository [repository URL to be added by the owner]. Figures 1–3 are drawn by docs/preprint/make_figures.py from the second run's record only. The code and outputs of the post hoc synthetic check of Section 4 are not yet public.

## 9. Use of AI agents

[Statement to be worded by the owner.]

## Figures

![Figure 1](figures/fig1_band.png)

**Figure 1.** Best accepted rung of the primary ladder (L1, shape fitted on run a) against the 1 h-bin means of runs a, b and c. Points: ȳ; line: C̄, the model's bin means; shaded: C̄ ± U, the band of the neglected order (Section 2.4 of the specification), not a statistical error band; it decides no test. Source: the table "Band of Section 2.4", lines 48–103 of results/2026-12-03-second-run/run.stdout.

![Figure 2](figures/fig2_rungs.png)

**Figure 2.** Sum of the held-out χ² over the two held-out runs of each ladder (b and c for the primary; a and c, a and b for the secondary), per rung, log scale. "earns" marks a rung that earned its place under the rule of Section 4.3. Only the ladder calibrated on run a is decisive. Source: column "Sum held out" and "Earns its place" of the rung-score table, lines 32–40 of run.stdout.

![Figure 3](figures/fig3_beta.png)

**Figure 3.** Fitted oxygen exponent β of rung L2 against the registered range of T9 (iv). Primary ladder at F̂ (the verdict, line 22 of run.stdout), F− (line 118) and F+ (line 138); L2 rows of the ladders calibrated on runs b (line 37) and c (line 40), which are not decisive. Labels are rounded to four decimals. The five values come from the same data (one run's fit at three values of F, and two secondary calibrations) and are not independent; the record prints no uncertainty for any β̂. Nothing at F− or F+ is a verdict.

## References

Keys resolve in docs/preprint/references.bib.

- [Bereta2021], [Fedorova2006], [Feliu2019], [Furnstahl2015], [Oros2018], [Pospisil2019], [Prasad2011], [Romodin2021], [Vahalova2020data], [Vahalova2021].
