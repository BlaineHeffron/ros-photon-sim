# Plan of the synthetic study for the exclusion tests

**Post hoc: chosen after the second run's output was seen.** This plan carries out step 2 of Section 5 ("Order, and what is fixed when") of [docs/exclusion-tests-spec.md](../exclusion-tests-spec.md), called "the document" below. It fixes the generator, the arms, the seeds, the commands, the tabulation and a numeric prediction for every cut, every rate, every demotion and every fireability count, before any replicate of the study is made. The simulator is a hypothesis, not evidence. Every number the study produces is a frequency under a stated synthetic truth; none says what the real exponent is, and none is a significance level on the real files (the document, Section 8).

Status: plan written 2026-12-04, before any study code exists. No replicate, no probe of the generator and no pilot has been computed. No file of the dataset was opened, listed or summarised for it. The base truth is taken from the published record under [results/](../../results/) (the document, Section 6.1), nothing else. The plan changes nothing in the document; where it reads a passage, it says so (Section 10).

How to read: "Section n" without a qualifier is a section of the document; "plan §n" is a section of this plan. "The record" is [results/2026-12-03-second-run/](../../results/2026-12-03-second-run/), with line numbers of its run.stdout. Labels are the five of the spec: established, supported, contested, speculative, unsupported. A number this plan chooses and no source gives is a **setting**, labelled unsupported; one taken from the record after the record was read is also labelled post hoc.

What the writer of this plan read: the document in full; of the note ([docs/model-v2-design.md](../model-v2-design.md)) Sections 1, 3 and 6; lines 5, 11 to 15, 23 to 25, 33, 38 to 40, 48 to 50, 59, 60, 103, 107, 126 and 146 of the record's run.stdout; of beta-check its code (study.rs, sources.patch, prepare.sh, run.sh), its run log and Sections 1 to 5 of its report; of probe-w its code (probe.rs, reuse.rs); and src/main.rs (lines 1 to 1340), the functions of src/data.rs from bin to on_grid, and the parts of src/driver.rs named in plan §8.

## 1. What the study does, in order

1. **Code** (after GO STUDY): the study code of plan §8 is written and committed, with its unit tests; `cargo test` passes. No replicate is made before that commit.
2. **Probe pass.** For each of the 40 settings of plan §3 (the 13 of its table and the 27 of the grid of Change 3), 300 replicates of the three synthetic probes, and Ŵ, K and σ_lin of each (Appendix B). From these alone, probe-admissibility (Section 6.3). No photon series is made.
3. **Base pass.** In each arm of a probe-admissible setting other than Q: the S2 calibration and the base fits only (L0 and L1 calibrated on run a, held out on b and c), and from them the check of Section 6.1. No statistic of Section 3 is formed in this pass.
4. **Stop point.** If a kind (U, D or M) is left with no admissible arm after steps 2 and 3, the study stops before step 5 and the writer posts the admissibility table to the coordinator. A setting is then added only by a dated change to this plan, with its reason, made before any statistic of Section 3 is formed in it (Section 6.3). Otherwise the study goes on without a stop.
5. **Test pass.** In every admissible arm and in the arms Q of the probe-admissible U settings: every statistic of Section 3, per replicate, as the code of step 5 will form it on the real files (plan §8).
6. **Tabulation** (plan §7): fireability, the cuts, the rates, the demotions; then a rerun of replicates 0 to 9 of every arm of the test pass, compared byte for byte.
7. **Report**: docs/exclusion-study/REPORT.md, every number of plan §9 beside its outcome.

The base pass repeats work that the test pass does again from the same seeds; the test pass also prints the base χ², and the tabulation checks that they are equal to those of the base pass. It exists so that a failed check of Section 6.1 can be answered without any statistic of Section 3 having been formed.

## 2. The generator

Every replicate of every arm is made by the one generator below. Rows of a cell run are j = 0, 1, …, L_r − 1 with centre t_j = (j + 0.5)/3600 h, L = 85,043, 71,170, 62,142 for runs a, b, c (Section 6.1). Probe samples are k = 1, …, K_r at t_k = k/12 h, K = 284, 238, 208 (Section 6.2). Runs are a, b, c in that order, indexed r = 0, 1, 2.

### 2.1 Latent state

Per run r, from Eq. 3 of the spec (`growth` of src/main.rs), with:

| Constant | Run a | Run b | Run c | Label, source |
|---|---|---|---|---|
| μ₀ (h⁻¹) | 0.2996 | 0.2996 | 0.2996 | post hoc: the L1 row of the record (line 33) |
| κ_r | 0.0687 | 0.10305 | 0.02748 | 0.0687 is the L1 row (post hoc). The factors 1, 1.5, 0.4 are the misfit "sharpness per run" of Section 6.1: setting, unsupported; post hoc |
| t_½,r (h) | 9.9968 | 10.3512 | 10.5894 | post hoc: line 33 |

u_r(t) and φ_r(t) are those of Eq. 3. ρ_r(t) follows Eq. 16 of the note, τ_ρ·dρ/dt = [1 − φ_r(t)] − ρ, ρ(0) = 0, integrated on the 1 s grid by the exact update for φ constant over the second: ρ ← ρ·e^(−Δ/τ_ρ) + [1 − φ_r(t_j)]·(1 − e^(−Δ/τ_ρ)), Δ = 1 s, with ρ_r(t_j) the value at the start of row j. The 1 s grid of ρ (and of P, plan §2.3) runs over j = 0 … 300·K_r − 1, past the last row of the photon file, so that it reaches the last probe sample. τ_ρ = 5 h in every setting but U7, where it is 10 h (speculative as a quantity, note Section 3.2; the values are settings, unsupported; 5 h was chosen so that the rise of the tail over 16.5 to 21.5 h, ρ from 0.51 to 0.82, is of the order of the rise of the run-a bin means over those hours, lines 63 to 68 as the note relays them: post hoc).

### 2.2 Photon series (Section 6.1)

Expected rate of row j of run r:

```
C_r(t) = F_c + A_r·ℓ_r(t) + G_r·u_r(t)·[ c_μ·φ_r(t) + (1 − c_μ)·ρ_r(t) ]·o_r(t)^β          (P1)
```

- ℓ_r is Eq. 6 of the spec with t₀ = 0 and T_e,r = 9.637668169384948 h × (1, 1, 0.2) (T_e and t₀: post hoc, line 5). The factor 0.2 in run c is the misfit "transient shape per run" of Section 6.1: setting, unsupported; post hoc. Run c is the run with the large transient (A_c = 504.0382) and the transient outside the band (note, Section 1.1, items 6 and 15).
- (A_r, G_r) = (18.6933, 1545.0255), (57.2064, 2030.5179), (504.0382, 1919.5976) and c_μ = 0.9771: post hoc, line 33.
- The bracket [c_μ·φ + (1 − c_μ)·ρ] is Eq. 2b of the note: the misfit "a level after the drop that is not flat" of Section 6.1, with τ_ρ of plan §2.1.
- o_r(t) is the synthetic reading of the same replicate (plan §2.4), sampled values with all their parts including the sample noise, made relative by R-4 (`data::oxygen`); rows before the first sample take its value, as `record` of src/main.rs does. That is "the synthetic reading of the same replicate" of Section 6.1, read as written (plan §10, item 2).
- β = 0 in the arms marked 0; β = −0.4576264673839577 in the arms marked β (Section 6.1; the recorded value, C150: post hoc; not an estimate).
- **Arms Q** (Section 6.4): C_r(t) = F_c + A_r·ℓ_r(t) + G_r·u_r(t)·o_r(t)^(−1), spec Eq. 2 with c_μ = 0 and β = −1. The sharpness and transient misfits stay; ρ enters only the reading (plan §10, item 1).
- **Floor** F_c = 76.87937116815307 (post hoc, line 5) + b, with b drawn once per replicate from N(0, 21²) and drawn again while F_c < 0 (Section 6.1; the SD post hoc, line 107; that b has this distribution is unsupported, Section 6.1). The same b serves the three cell runs.
- **Counts** y_j ~ Poisson(C_r(t_j)·(1 + ε_r,i)), i = ⌊j/3600⌋, ε_r = `ar1` of src/main.rs with SD 0.05 and lag-1 correlation e⁻¹ (Section 6.1; spec Section 4.3).
- **S2**, made first in every replicate as beta-check made it: 63,408 rows, y_j ~ Poisson((F + A_S2·ℓ(t_j))·(1 + ε_i)), F = 76.87937116815307, A_S2 = 76.48772084640001, T_e = 9.637668169384948, t₀ = 0 (post hoc, line 5), ε = `ar1` with SD 0.0057 (post hoc, line 5, the recorded fractional RMS; its use as a systematic SD is a choice of beta-check: unsupported).
- Every file is then read as a file is read: `Rec::new(y, true)` (exclusions of spec Section 5.4) and `data::grid` with the probe, 1 h bins. Synthetic series permit the approximate search of A2.13 to A2.16 with its control (R-5), and the study uses it (plan §8).

### 2.3 The reading: slow course by kind (Section 6.2)

Every reading is

```
p_r,k = p* · exp[ L_r(t_k) + E_r(t_k) + W_r(t_k) + n_r,k ]                                   (P2)
```

with p* = 100 in every arm. No statistic of Section 3 or Appendix B depends on p*, since each is formed from ratios or logarithms of the reading with the probe zero at 0 (setting, unsupported; it stands for p*_r of Eq. 15 and is not an estimate).

**Kind U**: L_r = ln P_r, with P_r from Eq. 15 of the note, p* = 1:

```
τ_O·dP/dt = 1 − Γ_r·q_r(t) − P ,   q_r(t) = u_r(t)·[ φ_r(t) + χ·ρ_r(t) ] ,   P(0) = 1 − Γ_r·q_r(0)        (P3)
```

integrated on the 1 s grid by the exact update for q constant over the second, P ← P·e^(−Δ/τ_O) + [1 − Γ_r·q_r(t_j)]·(1 − e^(−Δ/τ_O)), and read at the sample times: P_r(t_k) is the value after 300·k updates from P(0) = 1 − Γ_r·u_r(0)·φ_r(0) (ρ(0) = 0). P is held at 0.02 or above, a guard that no listed setting reaches (max Γ_r·χ·ρ is 0.316 × 2.5 × 0.90 = 0.71 in run a of the settings of Change 3, and 0.75 × 0.73 = 0.55 in run b of the others).

**Kind D**: L_r = δ_r, a drift drawn per run and replicate, independent of the latent state:

```
δ_r(t) = s_D · √(2/50) · Σ_(m=1..50) cos(ω_m·t + θ_m) ,   ω_m ~ N(0, 1/ℓ_D²) h⁻²,   θ_m ~ U[0, 2π)     (P4)
```

a stationary curve of SD s_D whose covariance tends to s_D²·exp(−Δt²/2ℓ_D²). It has no feature at t_d because nothing in it knows t_d.

**Kind M**: L_r = ½·ln P_r + ½·δ_r, with the U and D constants of the setting (the proportions ½, ½ are a setting, unsupported).

**Early course**, in every arm (Section 6.2; C71: the authors' description, established as a description; its cause speculative):

```
E_r(t) = −a_r·(1 − cos(π t/t_m,r))/2            for 0 ≤ t ≤ t_m,r
E_r(t) = −a_r·(1 + cos(π (t − t_m,r)/3.5 h))/2  for t_m,r < t ≤ t_m,r + 3.5 h
E_r(t) = 0                                        after                                            (P5)
```

a fall to a minimum and a rise back, ended 3.5 h after the minimum. Per run and replicate a_r = a_E·v with v ~ U[1 − h, 1 + h], h = 0.5 (0.75 or 0.9 in the U settings of Change 3, 0.5 or 0.75 in its M settings), and t_m,r ~ U[6.5 h, 8.5 h]. The minimum near 7.5 h of file time and the end near 11 h place the authors' turns (rise from about 6 to 7 h, fall again from about 10 h, on the figure's axis, which lies about 1 h earlier: C71; spec "How to read") on file time. Shape, jitter and a_E: settings, unsupported.

**Hour-scale fluctuation** W_r(t): values w_0, w_1, … at whole hours, `ar1` with SD w_H and lag-1 correlation e⁻¹, linearly interpolated between whole hours. Setting, unsupported; its size is set near the Ŵ that probe-w measured (0.020 to 0.035; C171): post hoc.

**Sample noise** n_r,k ~ N(0, σ_n²), independent. Bracketed from 0 upward (Section 6.2). Setting, unsupported.

### 2.4 The draws, in order, and the seeds

A probe stream per run and one photon stream per replicate, each a `StdRng::seed_from_u64` of the merged code.

- **Probe stream** of setting s (s = 1 … 40: the 13 in the order of plan §3, then the settings of Change 3 with their s), run r, replicate j: seed 70,000,000 + 1,000,000·s + 100,000·r + j. Draws in this order: v and t_m,r of the early course (two uniforms); the 50 pairs (ω_m, θ_m) of P4; the whole-hour values of W (`ar1`, ⌈L_r/3600⌉ + 1 values); the K_r sample noises. All are drawn in every kind, used or not, so that the streams do not depend on the kind.
- **Photon stream** of setting s, replicate j: seed 200,000,000 + 1,000,000·s + j (Change 1: with 80,000,000 the probe stream of settings 11 to 13, run a, shared its seed with the photon stream of settings 1 to 3). Draws in this order: S2 (ε, then the counts), b (with its redraws), then for runs a, b, c in turn ε and the counts.

The arms s-0, s-β and Q-s share both seeds. Their probes are identical (q_r and the reading do not depend on β or c_μ); their counts are not, because the Poisson sampler draws by the rate. The base truth's L1 step and every arm's probe-admissibility therefore rest on the same probes in s-0, s-β and Q-s. Replicates are j = 0 … 299.

## 3. The settings and the arms

Constants common to every setting unless a row changes them: a_E = 0.3, w_H = 0.03, σ_n = 0.01, τ_O = 0.05 h (3 min); for U and M, Γ = (0.11, 0.30, 0.36) for runs a, b, c and χ = 2.5; for D and M, s_D = 0.25 and ℓ_D = 4 h.

| s | Setting | Change from the common constants | Why it is on the list |
|---|---|---|---|
| 1 | U1 | none | central |
| 2 | U2 | σ_n = 0 | the lower end of the sample noise (Section 6.2) |
| 3 | U3 | σ_n = 0.03 | sample noise large against the rise at the shift in run a |
| 4 | U4 | τ_O = 0.25 h | a slow probe or a small k_La: the rise lags the drop |
| 5 | U5 | Γ = (0.055, 0.15, 0.18), χ = 5 | half the deficit before the drop, the same after it |
| 6 | U6 | a_E = 0.15, w_H = 0.015 | little movement of the reading independent of the cells |
| 7 | D1 | none | central drift |
| 8 | D2 | ℓ_D = 8 h | a slow drift, close to a low-order curve |
| 9 | D3 | σ_n = 0.03 | noisy samples with a drift |
| 10 | M1 | none | central mixture |
| 11 | M2 | σ_n = 0.03 | noisy samples with a mixture |
| 12 | U7 | τ_ρ = 10 h | slow respiration after the shift: the reading falls, and the emission tail rises, more slowly |
| 13 | D4 | s_D = 0.1 | a small drift: the least favourable end for A-1 in its designated kind |

Labels and sources of the constants:

| Constant | Values | Label | Source or reason |
|---|---|---|---|
| Γ_r | (0.11, 0.30, 0.36); half in U5; Γ_a 0.20 and 0.316 in the grid of Change 3 | post hoc; unsupported as a value; the grid values post hoc twice over: 0.20 meets the seen figure at the steepest drop and 0.316 the lowest reading of run a, as the generator makes them, and 0.11 meets neither (Changes 3 and 4) | 1 − (reading at the steepest drop)/(largest reading of the run): 1 − 91.8/103, 1 − 39.8/57, 1 − 64.7/101, from the figures of spec Section A (seen); Γ_r itself speculative (note, Section 3.1) |
| χ | 2.5; 5 in U5 | post hoc; unsupported as a value | of the order that takes the reading of runs b and c towards the lowest readings of spec Section A (13 and 34) within the run; capped by Γ_b·χ < 1; χ speculative (note, Section 3.1) |
| τ_O | 0.05 h; 0.25 h in U4 and U28 | speculative for this vessel (note, Section 3.0); values settings, unsupported | 1/k_La of 0.7 to 3.3 min in other vessels (note, our arithmetic on C138); 15 min as the slow end |
| τ_ρ | 5 h; 10 h in U7 | speculative; values settings, unsupported; 5 h post hoc | plan §2.1; it enters the emission tail and, through χ·ρ, the reading after the drop |
| p* | 100 | setting, unsupported; no statistic depends on it | plan §2.3 |
| a_E, v, t_m | 0.3 (0.15 in U6; 0.35, 0.40, 0.45 in the U grid of Change 3); U[1 − h, 1 + h], h 0.5 (0.75, 0.9 in the U grid; 0.5, 0.75 in M3 to M8); U[6.5, 8.5] h | settings, unsupported; a_E and h of Change 3 post hoc twice over, chosen so that E5 can hold; the depth a_E·v exceeds the seen 0.43 in 35 to 53 % of replicates of the U grid | the turns of C71 on file time; a_E of the order of ln(103/67) = 0.43, the range of run a before the drop (spec Section A; seen) |
| w_H | 0.03; 0.015 in U6 | setting, unsupported; post hoc | near the measured Ŵ (C171) |
| σ_n | 0, 0.01, 0.03 | settings, unsupported | bracketed from 0 (Section 6.2) |
| s_D, ℓ_D | 0.25, 0.1 in D4, 0.375 and 0.5 in M5 to M8 of Change 3 (post hoc twice over); 4 h, 8 h in D2 | settings, unsupported; 0.25 post hoc | a drift alone that makes a slow course of the size of the real one: a curve of SD 0.25 spans about 1 in ln p over a run, against ln(103/30) = 1.2, ln(57/13) = 1.5, ln(101/34) = 1.1 (spec Section A; seen). 0.1 is the smaller end, which probe-admissibility accepts or rejects |
| 50 components of P4 | 50 | setting, unsupported | enough for the covariance of P4 to be close to its limit |
| Guard of P3 | P ≥ 0.02 | setting, unsupported | never reached by a listed setting |
| M proportions | ½, ½ | setting, unsupported | – |
| κ factors | 1, 1.5, 0.4 | setting, unsupported; post hoc | Section 6.1 asks for a sharpness per run; run c approaches the drop unlike a and b (T5 slopes, line 15) |
| T_e factors | 1, 1, 0.2 | setting, unsupported; post hoc | Section 6.1 asks for a transient shape per run |

**Arms.** For each setting s of kind X: the arm X·s-0 (β = 0) and the arm X·s-β (β = −0.4576264673839577). For each probe-admissible U setting, the arm Q·s (plan §2.2). That is 80 arms and up to 28 arms Q (Change 4). Each has N = 300 replicates (Section 5; setting, unsupported, as beta-check's arms 1 and 2).

**Probe-admissibility** (Section 6.3): per setting, from the probe pass, for each statistic T ∈ {Ŵ, K, σ_lin} and run r: at least 15 of 300 with T_r ≤ m_T,r and at least 15 with T_r ≥ m_T,r, all nine at once, with m of Appendix B. A replicate whose statistic is not computable counts on neither side. A setting's probe-admissibility is that of its arms 0, β and Q (they share the probes).

**Admissibility** (Section 6.1): in each arm of a probe-admissible setting other than Q, the median over the replicates whose three L1 fits are converged of χ²_a (calibration), χ²_b and χ²_c (held out) lies in [31.9972/2, 2 × 31.9972], [27.5163/2, 2 × 27.5163], [103.6423/2, 2 × 103.6423]. The median of an even count is the mean of the two middle values (Appendix B); an arm with no replicate whose three L1 fits are converged is not admissible. Q arms are exempt.

## 4. Per replicate: what is computed

Exactly the statistics of Section 3, by the functions of plan §8, which the step-5 code calls in the same way on the real files:

- S2: `calibrate_s2`; F̂, T̂_e, t̂₀, s; converged by A5.3. Not converged: P-A, P-B, P-G and P-D are not computable in all runs (they rest on the S2 fit; Section 5), P-C is still formed. The fits that rest on S2 are then not made.
- t_d,r: `Rec::t_d` after 6 h (R-8), on each run.
- Base fits: `score` of L0, then of L1 nested from it, on [a, b, c] at the S2 quantities (the primary ladder's L0 and L1 steps; no listed end is formed). If the L0 or the L1 calibration fit on run a is not converged, β̂_pre, β̂_post and β̂_early are not computable in any run; if the held-out L1 fit of run b or c is not converged, they are not computable in that run only (Section 5). P-A, P-C and P-D rest on no base fit.
- P-A (Section 3.1): B_r; the donor regressors E1 with the donors' own references; the cubic E2; on the bins of B_r, `calibrate` of L0, of L1 nested from L0, and of L2 four times nested from L1, each L2 on the series with that regressor's ln X in place of ln o; χ² and β̂ of each; A_r(X), A_r, S_A.
- P-B and P-G (Sections 3.2, 3.3): the windows from t_d,r; the window fit on each window and on bins 1 to 9; β̂_pre,r, β̂_post,r, d_r, β̂_early,r, with Ĝ and χ² of each fit.
- P-C (Section 3.4): t_up,r, δ_r, n_r.
- P-D (Section 3.5): D_r, Ω⁺_r, T_D,r.
- Every value that is not computable is written as "nc" with its reason (A1.21).

One line per replicate of a TSV, columns named in its header, numbers in full precision (Rust's shortest round-trip form), with the probe seed of run a (runs b and c add 100,000 and 200,000) and the photon seed, the number of fits not converged by kind, and the q control record of the approximate search (fits voided and redone exactly, largest q). Every column is a function of the seeds alone. The wall time of each batch goes to standard error, not to the TSV, so the rerun can be compared byte for byte.

The arms Q are computed in full, every rule included: Section 5 reports the rates of every rule in every arm.

## 5. Commands

From the root of the worktree, after the code commit (plan §1, step 1):

```
cargo test
cargo build --release
B=./target/release/ros-photon-sim
O=docs/exclusion-study/out
mkdir -p $O
for s in $($B study arms $O settings); do $B study probe $s > $O/probe-$s.tsv; done
$B study admit $O > $O/admit.md                      # probe-admissibility, nine conditions per setting
for a in $($B study arms $O base); do $B study base $a > $O/base-$a.tsv 2> $O/base-$a.stderr; done
$B study check $O > $O/check.md                      # the check of Section 6.1 per arm
for a in $($B study arms $O test); do $B study run $a > $O/run-$a.tsv 2> $O/run-$a.stderr; done
$B study tab $O > $O/TABLES.md                      # plan §7
mkdir -p $O/rerun
for a in $($B study arms $O test); do $B study run $a 0 10 > $O/rerun/run-$a.tsv 2> /dev/null; head -n 11 $O/run-$a.tsv | cmp - $O/rerun/run-$a.tsv && echo "$a identical" >> $O/rerun/compare.txt || echo "$a DIFFER" >> $O/rerun/compare.txt; done
```

`study arms <dir> settings|base|test` prints names, one per line: `settings` the 40 settings of plan §3 and Change 3 in the order of s; `base` the arms 0 and β of the settings that admit.md shows probe-admissible; `test` those of them that check.md shows admissible, then Q of each probe-admissible U setting. It reads only admit.md and check.md and prints only the names to standard output. `study run <arm> [from to]` makes replicates from (default 0) to to (default 300), in parallel batches of 12; the lines come out in replicate order, so the output does not depend on the batch size. Arm names: the setting's name with -0 or -b, for the 40 settings (U1-0, U1-b, …, U28-b), and Q1 … Q28, for the probe-admissible U settings (Q·s takes the number of its U setting). The loop of the test pass is started only if check.md leaves every kind an admissible arm (plan §1, step 4). `study arms`, `admit`, `check` and `tab` each append one line to $O/RUNLOG.md: the time, the command, the binary's SHA-256 and the commit. These lines mark the start and the end of the probe, base and test passes; the rerun, part of the tabulation, has a line at its start only. The output files are committed with the report.

**Cost.** By beta-check, one exact primary ladder took about 43 CPU-s (its smoke replicate: 42.8 CPU-s, run log). A replicate here makes 18 calibration fits for P-A on 15 or 16 bins, the base fits, and nine fits in two coordinates. With the approximate search the estimate is 40 to 120 CPU-s per replicate, so about 9,000 replicates take about 4 to 13 h on 24 cores. No outcome stops the run early; only a program fault does. Under the approximate search a window fit whose χ² lies above that of its base point is void, is repeated exactly from the same starts and is recorded (A4.3, A4.4); only such a breach in an exact fit is the fault that stops the run (Section 3.2).

## 6. What the rules are evaluated on

Each rule of Section 3 is an event on per-run statistics, three-valued by `least` and `all` (R-13, A3.2), with the cut as its argument. The tabulation evaluates the events with the same functions the step-5 code uses, so a cut found here is the cut that code applies.

| Rule | Per-run condition at cut c | Event | Z |
|---|---|---|---|
| A-1 | – | S_A > c (not computable if S_A is) | S_A |
| B-1 | β̂_pre,r < −c | `least`(2) | middle of −β̂_pre,r |
| G-1 | β̂_early,r > c | `least`(2) | middle of β̂_early,r |
| G-2 | β̂_early,r < −c | `least`(2) | middle of −β̂_early,r |
| C-1 | \|n_r\| > c | `least`(2) | middle of \|n_r\| |
| C-2 | \|n_r\| ≤ c | `all` | largest \|n_r\| |
| D-1 | T_D,r > c | `all` | smallest T_D,r |

## 7. Tabulation

All of it by `study tab`, from the run-*.tsv and base-*.tsv files, admit.md and check.md, the run-*.stderr files (for the wall times only), and the probe-*.tsv files (for the joint counts of item 6 only), in this order. Every count is out of N = 300.

1. **Admissibility**: per setting the nine counts of E5 on each side; per arm the three medians of the check and the number of replicates they rest on; the admissible arms.
2. **Fireability** (Section 5): per rule and admissible null arm, the replicates whose per-run statistics are computable in all three runs (A-1: all three A_r; C-2, D-1: all three) or in at least two (B-1, G-1, G-2, C-1). A rule with fewer than 16 in any admissible null arm is demoted with no cut. Also per designated arm, for the report.
3. **Cut**: for each rule that is not yet demoted and has at least one admissible null arm and one admissible designated arm, the 15-of-300 value: the smallest c among the values at which the count can change (the per-run statistics of the null arms as they enter the event: −β̂_pre,r for B-1, β̂_early,r for G-1, −β̂_early,r for G-2, T_D,r for D-1; S_A for A-1; the whole numbers 0 … 24 for C-1) such that at most 15 replicates fire in every admissible null arm. Then the cut: max(0, ·) for A-1, B-1, G-2, D-1; the value itself for G-1; c_C for C-1; c_C for C-2, and if no c_C is formed, C-2 is demoted with no cut (Section 5).
4. **Rates** at the cut: per rule and every arm of the test pass, the number and fraction of replicates that fire, with SE √(p̂(1 − p̂)/300), or the one-sided 95 % bound 1 − 0.05^(1/300) = 0.0099 at 0 of 300 and its mirror at 300 of 300. The false-positive rate in each admissible null arm and the false-negative rate in each admissible designated arm are marked.
Every table of cuts or rates in TABLES.md, and so in REPORT.md, opens with the line "Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1)."

5. **Demotion** (Section 5): fireability below 16; no admissible null or designated arm; a false-negative rate above 0.20 in an admissible designated arm; a false-positive rate above 0.05 in an admissible null arm (C-2 alone can reach it). Applied as observed, with no allowance for sampling error.
6. **Reported, deciding nothing**: per arm, the 5 %, 25 %, 50 %, 75 % and 95 % points of every per-run statistic and of every Z; the not-computable counts with their reasons; the medians of A_r(X) per placebo; the number of fits not converged per fit kind; the control record of the approximate search; the wall times, from the .stderr files; the comparison of the columns that the base and test passes share, the control record apart; and, for every probe-admissible U and M setting and each run, the four joint counts of K_r and σ_lin,r against their measured values (Change 5).

## 8. The code, and how it relates to the code of step 5

The statistics are written once. Two new files, both child modules of src/driver.rs so that they call the merged private functions unchanged:

- **src/driver/exclusion.rs**: everything Section 3 computes from a run's counts, its probe series and the quantities of the S2 fit and the base fits: B_r and the donor regressor (E1), the cubic (E2, Householder QR in x = (t − 1 h)/(T_r − 1 h)), the four fits of P-A and A_r(X), A_r, S_A; the window fit (Section 3.2, `fit_with` with the coordinates β and G of POLISH, starts (0.5, Ĝ_r), (0, Ĝ_r), (−0.5, Ĝ_r), the breach check of A4.3: under the approximate search a breach voids the fit, which is repeated exactly from the same starts and recorded (A4.4); a breach in an exact fit is a fault) and the windows of P-B and P-G; t_up,r, δ_r, n_r; D_r, Ω⁺_r, T_D,r; and the seven events of plan §6 with the cut as an argument. The step-5 code calls these functions on the real files and adds only what Section 7 adds: reading the files, the comparisons with the record, the band of F, the printing. So the real run uses the code the study validated, with one difference: the real files take exact bin values throughout (R-5), the study the approximate search with its control. Every χ² the study reports is exact at the point reported (A2.15), so the statistics of the two differ only by where the searches end.
- **src/driver/study.rs**: the generator of plan §2, the settings and arms of plan §3, Ŵ, K and σ_lin of Appendix B (from probe-w's probe.rs and reuse.rs, unchanged in what they compute), the passes and the tabulation of plan §7. Step 5 may reuse the generator for its recovery check; nothing else of it.
- src/main.rs gains one dispatch line (`study …`), src/driver.rs the two module declarations. Two computations that the merged code makes inline are moved, unchanged, into functions that their old callers and the new code share: D_r of R-9 (from `t3`) and the slope s_k of R-11 (from `t_ph`, which applies it to pH; P-C applies it to column 3). No output of `run` or `check` changes; the end-to-end tests of src/driver.rs check that.
- Unit tests, each by hand on a few numbers: the cubic on samples of an exact cubic (recovered to 10⁻⁹); E1 and B_r on two short probe files; t_up and n_r on a series with one known steepest rise; Ω⁺ and T_D on a three-sample interval; the window fit on a noise-free series made with a known β; the events and the cut search on a small table of statistics, including a not-computable run; and the generator's U reading against the closed form of P3 for constant q.

## 9. Predictions

Made before any study code exists, by reasoning from the generator and from the published beta-check and probe-w reports; nothing was simulated for them. Rates are fractions of 300. Where an outcome hangs on a number this plan cannot work out in advance, the prediction says which way it leans and why. These predictions decide nothing; the cuts and demotions are what the tabulation gives.

### 9.1 Admissibility

| Setting | Probe-admissible? | Why |
|---|---|---|
| U1, U2, U3, U4, U5, U7 | yes | Ŵ: w_H = 0.03 gives Ŵ near 0.025 to 0.03, with the early course adding curvature; the measured 0.020 to 0.035 lie inside the central 90 %. K: the reading is low where u is high (the deficit and the fall after the drop), so K is negative as measured (−0.36 to −0.61). σ_lin: the early course and the fall after the drop are not shaped like growth, so σ_lin should be of the measured order. The jitter of the early course spreads K and σ_lin. Low confidence for σ_lin: if the deterministic part of U puts σ_lin outside 0.19 to 0.36 in some run, U fails as a whole kind. |
| U6 | no | w_H = 0.015 and the smaller early course put Ŵ near 0.015 to 0.02; fewer than 15 of 300 reach 0.0346 in run b. |
| D1, D3, M1, M2 | yes | Ŵ as for U (the drift adds curvature at ℓ_D = 4 h); K and σ_lin spread widely under an independent drift, so both sides of each measured value are reached. |
| D2 | yes | as D1; Ŵ is lower at ℓ_D = 8 h, but w_H carries it. |
| D4 | yes, low confidence | Ŵ is carried by w_H. With a small drift the reading is mostly the early course and the hourly fluctuation, so K and σ_lin spread less; the measured K, all three negative, may fall outside in one run. |

Check of Section 6.1, medians of the L1 χ² (calibration a; held-out b; held-out c), against the windows [16.0, 64.0], [13.8, 55.0], [51.8, 207.3]:

| Arms | a | b | c | Admissible? |
|---|---|---|---|---|
| all X·s-0 | 24 | 22 | 80 | yes |
| all X·s-β | 30 | 28 | 90 | yes |

The arms marked β carry o^β, which L1 does not have, so their χ² is higher. Low confidence for run c, whose misfit rests on the transient and sharpness factors of plan §3; if its median falls below 51.8 in every arm, the stop of plan §1, step 4 applies.

Predicted admissible arms: U1 to U5, U7, D1 to D4, M1, M2, each with 0 and β (24 arms), and Q1 to Q5, Q7. In U7 the slower tail lowers the misfit after the drop: medians about 20, 21, 76 (0) and 27, 27, 86 (β), still inside the windows.

### 9.2 Fireability

Fits not converged, from beta-check (at most 5 of 300 per ladder there), are expected to be rare: about 1 % per P-A L2 fit and fewer for the others. Predicted replicates that can fire, in every admissible null arm: A-1 about 270 (all 18 fits of P-A and S2 converged); B-1, G-1, G-2 about 297; C-1, C-2 300; D-1 about 298. No rule is demoted for fireability.

### 9.3 Cuts, rates and demotions

| Rule | Predicted cut | Predicted false-positive rate per admissible null arm | Predicted false-negative rate per admissible designated arm | Demoted? |
|---|---|---|---|---|
| A-1 | c_A = 5 (χ² units) | U1-0 0.05; U2-0, U3-0, U4-0, U5-0, U7-0 0.03; D1-0, D2-0, D3-0, D4-0 0.02; M1-0, M2-0 0.03 | D1-β 0.05; D2-β 0.70; D3-β 0.08; D4-β 0.35 | **yes**, by D2-β and D4-β |
| B-1 | c_B = 0.5 | U5-0 0.05; other U·s-0 0.04; D·s-0 0.03; M·s-0 0.04 | U·s-β 0.50 (U5-β 0.65); D·s-β 0.60; M·s-β 0.55 | **yes** |
| G-1 | c_G1 = 0.2 | M1-β 0.05; every other β arm 0.04 (D·s-β 0.03) | every 0 arm 0.60 | **yes** |
| G-2 | c_G2 = 0.6 | U1-0 0.05; every other 0 arm 0.03 | every β arm 0.80 (U5-β 0.85) | **yes** |
| C-1 | c_C = 3 steps | U4-0 0.03; U4-β 0.01; U1, U2, U5, U7 (0 and β) 0.00; U3 (0 and β) 0.01; M1 (0 and β) 0.00; M2 (0 and β) 0.01 | D1 0.04; D2 0.02; D3 0.10; D4 0.16 (0 and β alike) | no |
| C-2 | c_C = 3 steps | D1 0.003; D2 0.001; D3 0.01; D4 0.016 (0 and β alike) | U4-0 0.25; U4-β 0.12; U3 0.05; U1, U7 0.01; U2 0.00; U5 0.02 (0 and β alike) | **yes**, by U4-0 |
| D-1 | c_D = 0.01 | Q2 0.05; Q1, Q4, Q5, Q7 0.04; Q3 0.02 | 0.00 in every U, D and M arm | no |

Predicted demotions: **A-1, B-1, G-1, G-2, C-2**. Predicted to survive: **C-1, D-1**. So at least one rule survives and the run of Section 7 would be made (Section 7.1); A-1 being demoted, its record would carry the sentence of Section 7.3 that the exponent is not interpretable in these files.

Why, rule by rule:

- **A-1.** In the arms marked 0 the own reading has no causal part. A_r = (gain of the own reading) − (largest gain of three placebos), so A_r is negative in about three replicates of four and S_A rarely exceeds a few units; the structured misfit of plan §2.2 enlarges the gains of every regressor alike. In U·s-0 the own reading and the donors share the shape after the drop (ρ with one τ_ρ) and the early course, so the own reading has no systematic edge either. In D·s-β the emission follows the run's own drift, and the donors' drifts are independent of it, so the cubic is the placebo to beat. At ℓ_D = 4 h a cubic over 15 to 16 h misses about half of the variance of the drift: β times the missed part is about 0.07 per bin against a bin SD of about 0.05, which gives the own reading a χ² advantage of about 15 per run. At ℓ_D = 8 h the drift is close to a cubic over the window: the missed part is about 0.025, the effect about 0.01 per bin, and S_A stays near the null. That one arm demotes A-1. The failure is the test's: a drift as smooth as a cubic cannot be told from it by P-A. The small drift of D4 fails it too: β times the missed half of a drift of SD 0.1 is about 0.02 per bin, about 3 per run, and S_A passes c_A in about 0.65 of the replicates.
- **B-1, G-1, G-2.** The window fits frees G, so β rests on how the reading moves inside the window, and in the first hours the cell source is small against the floor and the transient. The floor error b (SD 21 cps) is shared by the three runs, so it moves the three exponents together and the "two of three" rule does not average it away; in the record, F− to F+ (±42 cps) moved the whole-run β̂ from −0.14 to −0.89 (C162; note, Section 1.1, item 14). A per-run SD of β̂_pre of about 0.25 from noise and misfit, plus a common part of about 0.2 from b, against a true value of −0.46, gives a middle value whose 5 % and 80 % points cannot both be met. Bins 1 to 9 carry less signal than the window before the drop, so G-1 and G-2 fail by more.
- **C-1, C-2.** Under U the reading rises when uptake by fermenting cells stops, which is also when the counts fall; t_up lags t_d by about τ_O, plus a part of the width of the shift. With τ_O = 0.05 h, n_r is 0 or 1; with τ_O = 0.25 h (U4) it is 2 or 3, now and then 4. C-1 needs two runs above the cut, so U4-0 sets c_C at 3 with about 9 of 300 firing (0.03; the cut of C-1 is a whole number, so no arm need sit at 0.05). Under D the steepest rise of a smooth drift in a 2 h window lies near an end of the window in most replicates (|n_r| of 9 to 12), and noise (D3) spreads it, so at most about 0.2 of the runs have |n_r| ≤ 3 and C-1 fails to fire in about 0.04 to 0.10 of the replicates. C-2 needs all three runs within the cut: in U4-0 one run in ten or so exceeds 3 steps, so about 0.25 do not fire. Low confidence: c_C one step higher or lower changes both outcomes.
- **D-1.** In the arms marked 0 or β the net emission falls by about 0.85 to 0.95 over the 0.75 h of D_r, while the reading rises at the shift by at most about 0.4 (Ω⁺/(1 + Ω⁺) ≤ 0.3), so T_D,r ≥ 0.5 in every run. In Q the bound holds with equality up to the hour-scale ε of the counts (SD 0.05 per bin, which differs between the two windows of D_r in three cases of four), the transient and b, and Ω⁺, a largest value over pairs of noisy samples, is biased up; T_D,r scatters about −0.02 with SD about 0.04, and the smallest of three exceeds 0.01 in about 5 % of replicates.

- **Arms that share a probe.** s-0, s-β and Q·s have the same reading, so t_up,r and the samples are the same; t_d,r is not, because it is a time of the counts. In s-β the factor o^β deepens the fall of the counts while the reading rises, which moves the steepest fall of the counts towards the steepest rise of the reading, and |n_r| is smaller by about one step where the rise lags (U4). In Q·s the whole fall of the counts is the rise of the reading through o^(−1), so t_d,r sits at the rise and n_r is 0 or ±1 in every setting. Hence C-1 and C-2 differ between U4-0, U4-β and Q4, and hardly at all elsewhere. Ω⁺ differs with t_d,r in the same way.
- **The arm that sets each cut**, at 15 of 300 firing (0.05) by construction: A-1, U1-0 (the own reading shares the run's own ρ and Γ_r, the most of any null arm); B-1, U5-0 (the smallest deficit, so the most of β̂_pre rests on the early course and the floor); G-1, M1-β; G-2, U1-0; D-1, Q2 (no sample noise, so Ω⁺ is least inflated and T_D,r highest). Which arm it is is a guess among arms of nearly equal rates; the number 0.05 in that arm is not.

### 9.4 Every rule in every arm

Predicted fraction of the 300 replicates that fire at the predicted cuts, including arms that are neither null nor designated for a rule (Section 5). n = null arm, d = designated arm. The numbers agree with plan §9.3 entry for entry.

| Arm | A-1 | B-1 | G-1 | G-2 | C-1 | C-2 | D-1 |
|---|---|---|---|---|---|---|---|
| U1-0 | 0.05 n | 0.04 n | 0.40 d | 0.05 n | 0.00 n | 0.99 d | 1.00 d |
| U1-β | 0.30 | 0.50 d | 0.04 n | 0.20 d | 0.00 n | 0.99 d | 1.00 d |
| U2-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 1.00 d | 1.00 d |
| U2-β | 0.30 | 0.50 d | 0.04 n | 0.20 d | 0.00 n | 1.00 d | 1.00 d |
| U3-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.01 n | 0.95 d | 1.00 d |
| U3-β | 0.30 | 0.50 d | 0.04 n | 0.20 d | 0.01 n | 0.95 d | 1.00 d |
| U4-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.03 n | 0.75 d | 1.00 d |
| U4-β | 0.30 | 0.50 d | 0.04 n | 0.20 d | 0.01 n | 0.88 d | 1.00 d |
| U5-0 | 0.03 n | 0.05 n | 0.40 d | 0.03 n | 0.00 n | 0.98 d | 1.00 d |
| U5-β | 0.20 | 0.35 d | 0.04 n | 0.15 d | 0.00 n | 0.98 d | 1.00 d |
| U7-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U7-β | 0.30 | 0.50 d | 0.04 n | 0.20 d | 0.00 n | 0.99 d | 1.00 d |
| D1-0 | 0.02 n | 0.03 n | 0.40 d | 0.03 n | 0.96 d | 0.003 n | 1.00 d |
| D1-β | 0.95 d | 0.40 d | 0.03 n | 0.20 d | 0.96 d | 0.003 n | 1.00 d |
| D2-0 | 0.02 n | 0.03 n | 0.40 d | 0.03 n | 0.98 d | 0.001 n | 1.00 d |
| D2-β | 0.30 d | 0.40 d | 0.03 n | 0.20 d | 0.98 d | 0.001 n | 1.00 d |
| D3-0 | 0.02 n | 0.03 n | 0.40 d | 0.03 n | 0.90 d | 0.01 n | 1.00 d |
| D3-β | 0.92 d | 0.40 d | 0.03 n | 0.20 d | 0.90 d | 0.01 n | 1.00 d |
| D4-0 | 0.02 n | 0.03 n | 0.40 d | 0.03 n | 0.84 d | 0.016 n | 1.00 d |
| D4-β | 0.65 d | 0.40 d | 0.03 n | 0.20 d | 0.84 d | 0.016 n | 1.00 d |
| M1-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.95 | 1.00 d |
| M1-β | 0.60 | 0.45 d | 0.05 n | 0.20 d | 0.00 n | 0.95 | 1.00 d |
| M2-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.01 n | 0.85 | 1.00 d |
| M2-β | 0.60 | 0.45 d | 0.04 n | 0.20 d | 0.01 n | 0.85 | 1.00 d |
| Q1 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q2 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 1.00 | 0.05 n |
| Q3 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.96 | 0.02 n |
| Q4 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.97 | 0.04 n |
| Q5 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.98 | 0.04 n |
| Q7 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |

U6, predicted not probe-admissible, has no tests run and no arm Q; if it is admissible after all, its predictions and those of Q6 are those of U1 and Q1.

## 10. Where the document is read, and where it could not be followed as written

1. **Emission in the arms Q.** Section 6.4 sets spec Eq. 2 with c_μ = 0 and β = −1 and "everything else as in Section 6.1". Section 6.1 puts the post-drop misfit of Eq. 2b in every arm, and Eq. 2b with c_μ = 0 is G·u·ρ, which has no emission before the shift: not a cell source "with no growth coupling" and not Eq. 2. The plan follows the explicit text of 6.4 (R1): Eq. 2 with c_μ = 0, β = −1, the sharpness and transient misfits kept, ρ in the reading only. **This needs confirmation, or a dated amendment under Section 10, before the study.**
2. **What β acts on.** Section 6.1 has β act "on the synthetic reading of the same replicate". The plan takes the sampled reading, sample noise included, as R-4 turns it into o (R3: no further convention). The alternative, the reading before its sample noise, would treat that noise as measurement error; it was not taken. Confirmation asked, no amendment needed if confirmed.
3. **The base pass and the stop point** (plan §1, steps 3 and 4) are additions of the plan that the document neither asks nor forbids; they serve its rule that a setting added afterwards is added before the tests are run in it (Section 6.3).
4. **"The rates of every rule are reported in every arm"** (Section 5) is read to include the arms Q, though they enter only D-1: every statistic is computed there too.

No other passage was found that cannot be computed as written. Whether a definition of Section 3 can be computed on the synthetic series is shown by the study; if it cannot, Section 5 asks for an amendment before step 4 and a repeat for that test.

## 11. Changes

**Change 1 (2026-12-08).** Made after the outside review of this plan's pull request and before any replicate, probe pass or pilot. The study code existed then in a local commit and had run only its unit tests on hand-made numbers. The photon seeds are the one change to what is computed. No prediction of plan §9 is changed. The edits:

1. Plan §2.4: the photon seed is 200,000,000 + 1,000,000·s + j, not 80,000,000 + 1,000,000·s + j. With the old base, the probe stream of settings 11 to 13 in run a shared its seed with the photon stream of settings 1 to 3.
2. Plan §2.1 and §2.3, a clarification that changes nothing computed. The 1 s grid of ρ and P runs over j = 0 … 300·K_r − 1. P_r(t_k) is the value after 300·k updates from P(0) = 1 − Γ_r·u_r(0)·φ_r(0).
3. Plan §7 item 3, wording. The candidates of the cut search are the per-run statistics as they enter the event.
4. Labels:
   - 0.0057: post hoc, line 5, with its use as a systematic SD unsupported.
   - The κ factors and the T_e factors: post hoc (§2.1, §2.2, §3 table).
   - T_e and t₀ in the ℓ_r bullet: post hoc, line 5.
   - The recorded β: post hoc.
5. Labels:
   - p*: setting, unsupported (§2.3, §3 table).
   - The floor: 76.87937116815307 cites line 5, and the distribution of b is labelled unsupported.
6. Plan §5 (Cost) and §8. Under the approximate search, a window fit above its base point is void, is repeated exactly and is recorded (A4.3, A4.4). Only a breach in an exact fit stops the run.
7. Plan §7 item 3: if no c_C is formed, C-2 is demoted with no cut (Section 5).
8. Plan §7: the base-*.tsv files are among its inputs, and item 6 lists the comparison of the columns the two passes share, the control record apart.
9. Plan §2.4 and §4: there is a probe stream per run and one photon stream per replicate. The TSV carries the probe seed of run a and the photon seed.
10. Plan §5: the arms are named "Q1 … Q7, for the probe-admissible U settings".
11. Plan §3:
    - The median of an even count is the mean of the two middle values (Appendix B).
    - An arm with no replicate whose three L1 fits are converged is not admissible.
12. Plan §5:
    - The loop of the test pass is started only if check.md leaves every kind an admissible arm (plan §1, step 4).
    - The RUNLOG lines are appended by the commands that take $O.

**Change 2 (2026-12-08).** Made after round 2 of the outside review of this plan's pull request and before any replicate, probe pass or pilot. The study code existed then in local commits and had run only its unit tests on hand-made numbers. Nothing computed changes: no edit touches the generator, a statistic, a seed, or plan §9. The edits:

1. Plan §5 names the commands that write RUNLOG.md:
   - `study arms`, `admit`, `check` and `tab` each append one line.
   - These lines mark the start and the end of the probe, base and test passes.
   - The rerun, part of the tabulation, has a line at its start only.
   - `study arms` reads only admit.md and check.md and prints only the names to standard output.
2. Plan §7 lists the run-*.stderr files among the inputs of `study tab`, for the wall times only.
3. A record; plan §9 is left as written. In plan §9.3, the reasons for C-1 and C-2 say that C-1 fails to fire under D "in about 0.04 to 0.10 of the replicates".
   - That range is the range of D1 (0.04) and D3 (0.10) in the tables of plan §9.3 and §9.4.
   - D2 (0.02) and D4 (0.16) lie outside it.
   - The tables govern.

**Change 3 (2026-12-08): the stop of plan §1 step 4, and a bounded probe-only search.** This change is made after the probe pass of the 13 settings, their admissibility, and the base pass and check of the four admissible arms. It is made before any probe of a new setting and before any statistic of Section 3 is formed in any arm. The study code is in local commits; it has run its unit tests and the steps of plan §5 up to `study check`. Plan §9 and the 13 rows of the settings table of plan §3 are left as written. The owner chose this course over going on with D1 and D3 alone. No D setting is added.

*The stop.* The block of plan §5 ran once, from the commit of this plan's Change 2. It stopped before the test loop at the stop point of plan §1 step 4: kind U and kind M had no probe-admissible setting. Probe-admissibility (admit.md; each cell gives the replicates at or below and at or above the measured value, out of 300; 15 are needed on each side):

| Setting | W_a: ≤ m, ≥ m | W_b: ≤ m, ≥ m | W_c: ≤ m, ≥ m | K_a: ≤ m, ≥ m | K_b: ≤ m, ≥ m | K_c: ≤ m, ≥ m | sigma_lin_a: ≤ m, ≥ m | sigma_lin_b: ≤ m, ≥ m | sigma_lin_c: ≤ m, ≥ m | Probe-admissible |
|---|---|---|---|---|---|---|---|---|---|---|
| U1 | 154, 146 | 254, 46 | 114, 186 | 2, 298 | 227, 73 | 26, 274 | 0, 300 | 48, 252 | 31, 269 | no |
| U2 | 182, 118 | 251, 49 | 136, 164 | 0, 300 | 229, 71 | 19, 281 | 0, 300 | 48, 252 | 40, 260 | no |
| U3 | 101, 199 | 204, 96 | 69, 231 | 1, 299 | 234, 66 | 18, 282 | 0, 300 | 47, 253 | 46, 254 | no |
| U4 | 154, 146 | 265, 35 | 87, 213 | 1, 299 | 219, 81 | 35, 265 | 0, 300 | 47, 253 | 40, 260 | no |
| U5 | 178, 122 | 279, 21 | 160, 140 | 0, 300 | 203, 97 | 6, 294 | 0, 300 | 64, 236 | 26, 274 | no |
| U6 | 299, 1 | 299, 1 | 294, 6 | 29, 271 | 300, 0 | 169, 131 | 0, 300 | 0, 300 | 0, 300 | no |
| D1 | 91, 209 | 263, 37 | 165, 135 | 21, 279 | 45, 255 | 49, 251 | 43, 257 | 97, 203 | 87, 213 | yes |
| D2 | 183, 117 | 298, 2 | 256, 44 | 38, 262 | 56, 244 | 37, 263 | 5, 295 | 43, 257 | 36, 264 | no |
| D3 | 48, 252 | 228, 72 | 131, 169 | 32, 268 | 63, 237 | 41, 259 | 40, 260 | 96, 204 | 88, 212 | yes |
| M1 | 143, 157 | 272, 28 | 115, 185 | 28, 272 | 98, 202 | 52, 248 | 7, 293 | 52, 248 | 46, 254 | no |
| M2 | 78, 222 | 232, 68 | 92, 208 | 26, 274 | 99, 201 | 53, 247 | 6, 294 | 62, 238 | 46, 254 | no |
| U7 | 160, 140 | 245, 55 | 107, 193 | 0, 300 | 53, 247 | 0, 300 | 0, 300 | 19, 281 | 38, 262 | no |
| D4 | 145, 155 | 295, 5 | 242, 58 | 3, 297 | 14, 286 | 7, 293 | 5, 295 | 54, 246 | 36, 264 | no |

The check of Section 6.1 in the four admissible arms (check.md):

| Arm | Replicates | median chi2_a (calibration) | median chi2_b (held out) | median chi2_c (held out) | Admissible |
|---|---|---|---|---|---|
| D1-0 | 300 | 24.82390042012615 | 35.128329905852524 | 78.76333016573491 | yes |
| D1-b | 300 | 28.188171040897956 | 53.931016651664144 | 82.36538422878198 | yes |
| D3-0 | 300 | 25.263205275224117 | 35.600391035847416 | 78.53599621591431 | yes |
| D3-b | 300 | 31.22272031311391 | 51.50739018248272 | 85.80652960639699 | yes |

*Diagnosis.* It uses the 13 probe files and our arithmetic on Eq. 3, Eq. 16 and P3; no draw was made for it.

- **What fails.** U1 to U4 fail K_a and σ_lin_a and nothing else. M1 and M2 fail σ_lin_a alone. U5 and U7 also fail K_c. U6 fails Ŵ in runs a, b and c, K_b, and σ_lin in runs b and c.
- **The deficit after the drop.** At Γ_a = 0.11 the deterministic reading of run a falls after the drop only to 0.75 of its start, against the seen lowest 30/103 = 0.29 (spec Section A). Max u·φ is 0.636 and ρ at the last sample 0.896.
  - The run-a value of Γ_a meets the seen figure at the steepest drop (0.89) at 0.20, the lowest reading at 0.316, and neither at 0.38.
  - With one χ (Section 6.2 gives χ no run index), no Γ_a meets both.
  - Established, as arithmetic on the plan's equations.
- **The depth of the early course.** Inside U1 and U6, matched quantile for quantile, σ_lin and K follow the depth d = a_E·v of the early course alone, in all three runs; Ŵ scales with w_H alone.
  - Quantile p of U1 equals quantile 2p − 1.5 of U6 for σ_lin, to 0.03 or better from 0.80 to 0.95 (mirrored for K; K_a within 0.05).
  - Supported: an inference from two files, which assumes each statistic is monotone in d. It is not a pair that differs in one constant.
- **What the measured values ask of d.** On that reading:
  - σ_lin_a ≤ 0.194 needs d ≳ 0.57 in run a (σ_lin_a·d ≈ 0.11 in U1, extrapolated beyond U1's largest d of 0.45).
  - K_c ≤ −0.606 needs d ≲ 0.17 in run c.
  - K_a ≤ −0.471 needs d ≲ 0.09 at Γ_a 0.11 (from U6).
  - With v ~ U[0.5, 1.5] no single a_E serves runs a and c at once; a wider draw of v can. Speculative.
- **What does not help, by the files.** σ_n (U1, U2, U3), τ_O (U1, U4) and τ_ρ (U1, U7) do not move K_a or σ_lin_a. w_H moves Ŵ, not σ_lin or K. Raising Γ_c would move K_c by a few thousandths (U1 against U5). Supported, as file pairs; the reading of w_H rests on the inference above.

*Search space.* Each constant that varies has its place in spec Section 6.2. Only Γ carries a run index. Every value below is a setting, unsupported, chosen post hoc twice over: after the record was read, and after the probe pass of the 13 settings was seen. The half-width h is chosen so that the nine conditions of E5 can hold.

| Constant | Values | Place in spec Section 6.2 | Seen figure, or reason |
|---|---|---|---|
| Γ_a (U and M) | 0.11, 0.20, 0.316 | "the constants of Eq. 15 (Γ_r, …)" | 0.11: the plan's own value; meets the seen figure at the steepest drop. 0.20: meets that figure. 0.316: meets the lowest reading of run a (30 of 103), misses the drop (0.82 against 0.89) |
| a_E (U) | 0.35, 0.40, 0.45 | "the size of the early course" | above the plan's 0.30; 0.43 is ln(103/67), the seen range of run a before the drop |
| h, the half-width of v ~ U[1 − h, 1 + h] | 0.75, 0.9 (U); 0.5, 0.75 (M) | the same; plan §2.3 already labels the draw a setting | v stays above 0, so every arm keeps an early course |
| s_D (M) | 0.25, 0.375, 0.5 | "the size … of the drift" | at the ½ weight, 0.5 gives the drift of D1 |
| σ_n, τ_O (the counterparts only) | 0, 0.03; 0.25 h | "the noise of a single 5-min sample"; "the constants of Eq. 15 (… τ_O …)" | the bracket from 0 that P-C and P-D need |

**Fixed in every candidate:** Γ_b 0.30, Γ_c 0.36, χ 2.5, τ_ρ 5 h, w_H 0.03, ℓ_D 4 h, p* 100, the M proportions ½, ½, and the κ and T_e factors. σ_n is 0.01 and τ_O 0.05 h except in the counterparts.

**Against the seen range.** The depth exceeds the 0.43 span of run a before the drop (spec Section A) in 35 to 53 % of replicates of the U grid, before the deficit of P3 is added. At a_E 0.43 with h 0.9 this would be 50 %.

**The grid.** The names and s are fixed now and never renumbered or removed. Seeds follow plan §2.4: probe stream 84,000,000 to 110,200,299, photon stream 214,000,000 to 240,000,299. The arms Q take the number of their U setting.
- **U, s = 14 to 31,** nested Γ_a, a_E, h: see the predictions table.
- **M, s = 32 to 37:** the U part has Γ_a 0.316 and a_E 0.30. M3 is s_D 0.25 with h 0.5, M4 s_D 0.25 with h 0.75, M5 s_D 0.375 with h 0.5, M6 s_D 0.375 with h 0.75, M7 s_D 0.5 with h 0.5, M8 s_D 0.5 with h 0.75.
- **Counterparts, s = 38 to 40:** U26 (σ_n 0), U27 (σ_n 0.03) and U28 (τ_O 0.25 h). Each takes every other constant of the first probe-admissible U grid point in order of s, by step 1 of the search. If no U grid point is admissible they are not made, and s = 38 to 40 stay unused.

**Code.** The search needs one field of a setting, h, used in the one line that draws v. That line becomes U[1 − h, 1 + h], with the same number of random words. The 13 old settings keep h = 0.5, so their probe files come out byte for byte. Beyond that the search adds only rows to the table of settings. No statistic and no equation of the generator changes.

*The rule for the final list.*
- Every setting of the grid is probed once with 300 replicates, and its nine counts are reported, passed or not.
- The final list is every probe-admissible setting of the grid, with no selection among them. Every setting keeps its s and name, and the list has gaps in s.
- There is no second grid. A further list would be a new dated change, made only by the owner.
- In no candidate is a photon series, base fit or test statistic made before Change 4 (the final list, the table of every probed setting, and the probe files of the search beside this plan) is committed and pushed. After that the block of plan §5 runs again from the top. Every probe file of the search, and the 17 files and the old rows of admit.md and check.md of the stop, must come out byte for byte; a difference stops the run.

*Commands of the search,* from the code commit of this change, with the search's files in their own directory:

```
cargo build --release
B=./target/release/ros-photon-sim
S=docs/exclusion-study/search
mkdir -p $S
for s in $($B study arms $S settings); do $B study probe $s > $S/probe-$s.tsv; done
$B study admit $S > $S/admit.md
```

- **Step 1** is these commands with the 13 old settings and the 24 grid settings in the table. The 13 old probe files and the 13 old rows of admit.md must equal those of the stop, or the search stops.
- **Step 2,** only if a U grid point is admissible in step 1:
  1. A code commit adds the three counterpart rows by the rule above, and nothing else; the checker checks it against the admit.md of step 1.
  2. The same commands are rerun from that commit.
  3. The 37 probe files of step 1, and their rows of admit.md, must come out byte for byte.
- **Logs.** `study arms` and `study admit` append their lines to $S/RUNLOG.md, with each binary's SHA-256 and commit.
- **Not run before Change 4:** `study arms … base`, `base`, `check`, `run` and `tab`.

*If a kind still has no admissible setting.* That is a result, written into Change 4 (spec Section 6.3). The study goes on with what is admissible, and Section 5 demotes every rule left without a null arm or without a designated arm.
- **No U setting:** C-2 has no designated arm and D-1 no null arm, and both are demoted. C-1 keeps null arms only through M.
- **No M setting:** nothing is lost that U does not supply.
- **Neither:** C-1, C-2 and D-1 are all demoted, as in going on with D1 and D3 alone.

*What the report says of kind U and kind M, whatever E5 gives.*
- The U and M settings were fitted to the three probe statistics of the real probes.
- E5 is nine separate conditions, each on one statistic in one run. A wide draw of v passes it because some replicates are deep in run a and others shallow in run c.
- Under one set of constants, the measured values of run a and run c pull the early course in opposite directions, so the three real probes are not typical of one replicate.
- For every admissible U and M setting, the report gives the replicates at or beyond the measured value in both K_r and σ_lin,r of the same run, as a description and not a criterion.

*Predictions for the grid, written before its first probe.*
- **Basis.** The depth reading above, with d uniform on [a_E(1 − h), a_E(1 + h)].
- **Columns.** The expected count out of 300 for σ_lin_a ≤ m (d ≥ 0.57) and K_c ≤ m (d ≤ 0.17). For K_a ≤ m the column uses d ≤ 0.09 at Γ_a 0.11, d ≤ 0.17 at 0.20 and d ≤ 0.30 at 0.316; the last two are a guess from run b of U1 to U4 (Γ_b 0.30), with no file pair. The last count column is the share of replicates beyond the seen span.
- **Verdict.** "yes" if every binding count is 24 or more, "coin flip" if one lies between 12 and 24, "no" below 12.
- **Not binding.** Ŵ, K_b, σ_lin_b and σ_lin_c are not binding. "Ŵ does not move with d" is shown only for d up to 0.45 and is extrapolated beyond.
- **Confidence.** Low throughout. The predictions hang together on one inference, so they tend to pass or fail as a block.

| s | Name | Γ_a | a_E | h | σ_lin_a ≤ m | K_c ≤ m | K_a ≤ m | d > 0.43 | Probe-admissible |
|---|---|---|---|---|---|---|---|---|---|
| 14 | U8 | 0.11 | 0.35 | 0.75 | 24 | 47 | 1 | 35% | no |
| 15 | U9 | 0.11 | 0.35 | 0.9 | 45 | 64 | 26 | 37% | yes |
| 16 | U10 | 0.11 | 0.40 | 0.75 | 65 | 35 | 0 | 45% | no |
| 17 | U11 | 0.11 | 0.40 | 0.9 | 79 | 54 | 21 | 46% | coin flip |
| 18 | U12 | 0.11 | 0.45 | 0.75 | 97 | 26 | 0 | 53% | no |
| 19 | U13 | 0.11 | 0.45 | 0.9 | 106 | 46 | 17 | 52% | coin flip |
| 20 | U14 | 0.2 | 0.35 | 0.75 | 24 | 47 | 47 | 35% | yes |
| 21 | U15 | 0.2 | 0.35 | 0.9 | 45 | 64 | 64 | 37% | yes |
| 22 | U16 | 0.2 | 0.40 | 0.75 | 65 | 35 | 35 | 45% | yes |
| 23 | U17 | 0.2 | 0.40 | 0.9 | 79 | 54 | 54 | 46% | yes |
| 24 | U18 | 0.2 | 0.45 | 0.75 | 97 | 26 | 26 | 53% | yes |
| 25 | U19 | 0.2 | 0.45 | 0.9 | 106 | 46 | 46 | 52% | yes |
| 26 | U20 | 0.316 | 0.35 | 0.75 | 24 | 47 | 121 | 35% | yes |
| 27 | U21 | 0.316 | 0.35 | 0.9 | 45 | 64 | 126 | 37% | yes |
| 28 | U22 | 0.316 | 0.40 | 0.75 | 65 | 35 | 100 | 45% | yes |
| 29 | U23 | 0.316 | 0.40 | 0.9 | 79 | 54 | 108 | 46% | yes |
| 30 | U24 | 0.316 | 0.45 | 0.75 | 97 | 26 | 83 | 53% | yes |
| 31 | U25 | 0.316 | 0.45 | 0.9 | 106 | 46 | 94 | 52% | yes |

- **The M settings:** M3 no (σ_lin_a near 10, as M1 at 7); M4 coin flip; M5, M6, M7 and M8 yes. In M, σ_lin_a rests on the drift part (D1, s_D 0.25 alone, 43 of 300), and the wider draw adds a little.
- **The counterparts** are predicted as the grid point they copy.
- **Probabilities.** At least one U grid point admissible: about 0.7. At least one M setting: about 0.9.
- **Rules, if U settings are admissible.** The predicted case of the review is unchanged in form:
  - A-1, C-1, C-2 and D-1 survive; B-1, G-1 and G-2 are demoted.
  - The U·β and M·β arms at Γ_a ≥ 0.20 fail the check of Section 6.1 on run b: the factor o^β lifts the end of run a by 1.75 at Γ_a 0.316 and 1.31 at 0.20.
  - At Γ_a 0.11 the β arms are a coin flip.
- **Rules, if only M settings are admissible:** A-1 and C-1 survive; C-2 and D-1 are demoted for lack of arms.
- **Labels.** These predictions of rules are post hoc to admit.md, check.md and the base files of the stop. Change 4 gives them arm by arm, in the form of plan §9.4. Plan §9.3 stays beside them as written.

**Change 4 (2026-12-08): the final list of the search of Change 3.** This change is made after the two steps of the search and before any photon series, base fit or test statistic in any setting of the search. Plan §9 and the 13 rows of the settings table of plan §3 are left as written. The probe files, admit.md and RUNLOG.md of the search are in [search/](search/) beside this plan. RUNLOG.md names the two binaries and their commits.

*The search.*
- **Step 1** probed the 13 old settings and the 24 grid settings from the code of the grid. The 13 old probe files and their rows of admit.md equal those of the stop byte for byte.
- **The counterparts.** By the rule of Change 3 they are at U9 (s = 15; Γ_a 0.11, a_E 0.35, h 0.9), the first probe-admissible U grid point in order of s; U8 (s = 14) fails K_a.
- **Step 2** probed all 40 settings from the code with the counterparts. The 37 probe files of step 1 and their rows of admit.md came out byte for byte.

*Every probed setting of the search, passed or not* (admit.md; ≤ m, ≥ m out of 300; 15 are needed on each side):

| Setting | W_a: ≤ m, ≥ m | W_b: ≤ m, ≥ m | W_c: ≤ m, ≥ m | K_a: ≤ m, ≥ m | K_b: ≤ m, ≥ m | K_c: ≤ m, ≥ m | sigma_lin_a: ≤ m, ≥ m | sigma_lin_b: ≤ m, ≥ m | sigma_lin_c: ≤ m, ≥ m | Probe-admissible |
|---|---|---|---|---|---|---|---|---|---|---|
| U8 | 156, 144 | 225, 75 | 95, 205 | 5, 295 | 160, 140 | 44, 256 | 26, 274 | 130, 170 | 112, 188 | no |
| U9 | 159, 141 | 229, 71 | 93, 207 | 23, 277 | 179, 121 | 57, 243 | 36, 264 | 123, 177 | 111, 189 | yes |
| U10 | 138, 162 | 205, 95 | 87, 213 | 4, 296 | 135, 165 | 35, 265 | 60, 240 | 149, 151 | 139, 161 | no |
| U11 | 156, 144 | 202, 98 | 83, 217 | 16, 284 | 147, 153 | 53, 247 | 68, 232 | 137, 163 | 161, 139 | yes |
| U12 | 123, 177 | 186, 114 | 61, 239 | 3, 297 | 130, 170 | 24, 276 | 94, 206 | 162, 138 | 164, 136 | no |
| U13 | 134, 166 | 183, 117 | 81, 219 | 15, 285 | 118, 182 | 41, 259 | 99, 201 | 163, 137 | 146, 154 | yes |
| U14 | 134, 166 | 208, 92 | 91, 209 | 36, 264 | 162, 138 | 37, 263 | 24, 276 | 121, 179 | 127, 173 | yes |
| U15 | 135, 165 | 212, 88 | 99, 201 | 57, 243 | 176, 124 | 51, 249 | 30, 270 | 109, 191 | 117, 183 | yes |
| U16 | 127, 173 | 197, 103 | 79, 221 | 27, 273 | 140, 160 | 24, 276 | 50, 250 | 142, 158 | 116, 184 | yes |
| U17 | 123, 177 | 198, 102 | 84, 216 | 48, 252 | 159, 141 | 41, 259 | 69, 231 | 130, 170 | 149, 151 | yes |
| U18 | 106, 194 | 182, 118 | 56, 244 | 24, 276 | 117, 183 | 14, 286 | 95, 205 | 164, 136 | 177, 123 | no |
| U19 | 117, 183 | 187, 113 | 86, 214 | 32, 268 | 127, 173 | 50, 250 | 96, 204 | 158, 142 | 142, 158 | yes |
| U20 | 103, 197 | 233, 67 | 93, 207 | 112, 188 | 172, 128 | 32, 268 | 56, 244 | 111, 189 | 116, 184 | yes |
| U21 | 117, 183 | 228, 72 | 107, 193 | 112, 188 | 176, 124 | 52, 248 | 80, 220 | 114, 186 | 115, 185 | yes |
| U22 | 100, 200 | 206, 94 | 76, 224 | 92, 208 | 145, 155 | 26, 274 | 105, 195 | 145, 155 | 147, 153 | yes |
| U23 | 111, 189 | 204, 96 | 85, 215 | 104, 196 | 150, 150 | 42, 258 | 96, 204 | 139, 161 | 150, 150 | yes |
| U24 | 93, 207 | 187, 113 | 58, 242 | 71, 229 | 112, 188 | 15, 285 | 133, 167 | 178, 122 | 153, 147 | yes |
| U25 | 86, 214 | 183, 117 | 78, 222 | 76, 224 | 124, 176 | 40, 260 | 159, 141 | 167, 133 | 170, 130 | yes |
| M3 | 101, 199 | 270, 30 | 128, 172 | 67, 233 | 96, 204 | 47, 253 | 2, 298 | 64, 236 | 52, 248 | no |
| M4 | 129, 171 | 274, 26 | 130, 170 | 76, 224 | 105, 195 | 51, 249 | 14, 286 | 76, 224 | 74, 226 | no |
| M5 | 98, 202 | 260, 40 | 92, 208 | 83, 217 | 100, 200 | 71, 229 | 23, 277 | 76, 224 | 60, 240 | yes |
| M6 | 85, 215 | 264, 36 | 121, 179 | 80, 220 | 103, 197 | 77, 223 | 32, 268 | 78, 222 | 78, 222 | yes |
| M7 | 59, 241 | 231, 69 | 89, 211 | 91, 209 | 123, 177 | 74, 226 | 45, 255 | 103, 197 | 92, 208 | yes |
| M8 | 84, 216 | 244, 56 | 103, 197 | 97, 203 | 110, 190 | 72, 228 | 63, 237 | 96, 204 | 100, 200 | yes |
| U26 | 172, 128 | 223, 77 | 102, 198 | 26, 274 | 159, 141 | 55, 245 | 33, 267 | 124, 176 | 124, 176 | yes |
| U27 | 81, 219 | 189, 111 | 80, 220 | 20, 280 | 165, 135 | 70, 230 | 50, 250 | 125, 175 | 115, 185 | yes |
| U28 | 156, 144 | 251, 49 | 72, 228 | 29, 271 | 167, 133 | 63, 237 | 34, 266 | 111, 189 | 119, 181 | yes |

*The final list.* It is every probe-admissible setting of the search, with no selection, each keeping its s and name:
- **U:** U9 (s 15), U11 (17), U13 (19), U14 (20), U15 (21), U16 (22), U17 (23), U19 (25), U20 (26), U21 (27), U22 (28), U23 (29), U24 (30), U25 (31), U26 (38), U27 (39), U28 (40).
- **M:** M5 (34), M6 (35), M7 (36), M8 (37).
- **Not probe-admissible:** U8 (K_a, 5 of 300 at or below m), U10 (K_a 4), U12 (K_a 3), U18 (K_c 14), M3 (σ_lin_a 2) and M4 (σ_lin_a 14). They stay rows of the code and of admit.md; `study arms … base` passes over them.
- **Settings in all:** 40, with 23 probe-admissible: D1, D3, 17 U and 4 M. That gives 80 arms, of which 46 go to the base pass, and up to 28 arms Q, of which 17 are probe-admissible (Q9 … Q28 for the U settings above).

**Against the predictions of Change 3**, for the 18 U grid points:
| Change 3 verdict | Settings | Outcome |
|---|---|---|
| yes (13) | U9, U14, U15, U16, U17, U18, U19, U20, U21, U22, U23, U24, U25 | 12 admissible; U18 not (K_c 14, predicted 26) |
| coin flip (2) | U11, U13 | both admissible |
| no (3) | U8, U10, U12 | none admissible |

The M settings had M3 no, M4 a coin flip and M5 to M8 yes; the outcome is M3 and M4 not admissible, M5 to M8 admissible. The counterparts were predicted as U9 and all three are admissible.

*Corrections to the wording of Change 3*, recorded before the first probe of a candidate (they touch no grid point, seed, rule, command or prediction):
1. U6 also fails σ_lin in run a (0, 300).
2. Γ_a 0.11 has the seen figure at the steepest drop as its source. As the generator makes it, the reading there is 0.94 against the seen 0.89, and 0.75 at the end against 0.29. It is 0.20 that meets the figure at the drop.
3. "Raising Γ_c would move K_c by a few thousandths (U1 against U5)" rests on a confounded pair (Γ and χ change together) and is an extrapolation from it.
4. The counts 13, 26 and 7 and "v ~ U[0.5, 1.5]" in plan §1, §2.3, §2.4, §3 and §5 were governed by Change 3 until this change. This change edits them in place: §1 step 2, the guard sentence and the draw of v in §2.3, the stream of §2.4, the rows Γ_r, a_E, v, t_m and s_D, ℓ_D of the label table and the count of arms in §3, and the `study arms` paragraph of §5.

*What the report says of kind U and kind M, whatever the tests give* (Change 3):
- These settings were fitted to the three probe statistics of the real probes.
- E5 is nine separate conditions. A wide draw of v passes it because some replicates are deep in run a and others shallow in run c; the measured values of run a and run c pull the early course in opposite directions under one set of constants.
- For every admissible U and M setting, the report gives, as a description, the replicates at or beyond the measured value in both K_r and σ_lin,r of the same run.

*Predictions, arm by arm, written before the base pass.* They are post hoc to admit.md, check.md and the base files of the stop and to the search; low confidence throughout. Plan §9 as written stays beside them in the report.

**Check of Section 6.1.**
- Every 0 arm of the list passes, with medians about 25, 35 and 79 (L1 has no o; seen in D1-0 and D3-0).
- The β arms of U settings at Γ_a 0.20 and 0.316 fail it on run b: the factor o^β lifts the end of run a by 1.31 and 1.75, and the wider early course adds variance of ln o in every run. Low confidence.
- The β arms at Γ_a 0.11 (U9, U11, U13, U26, U27, U28) are a coin flip, also on run b.
- The β arms of M5 to M8 fail on run b.

**Fireability**, as plan §9.2 in every admissible null arm: A-1 about 270; B-1, G-1 and G-2 about 297; C-1 and C-2 300; D-1 about 298. No rule is demoted for fireability.

**Cuts and the arms that set them**, at 15 of 300 firing (0.05):
- A-1: c_A 5, set by U25-0 (largest Γ_a and early course, shared by the own reading).
- B-1: c_B 0.5, by U9-0 (smallest deficit, as U5-0 was).
- G-1: c_G1 0.2, by D1-β; by a U·β arm of Γ_a 0.11 if one passes the check.
- G-2: c_G2 0.6, by U9-0.
- C-1: c_C 4 steps, by M8-0. A drift of D1's size in M7 and M8 gives a rise away from t_d; at 3 steps about 0.15 of M8-0 would fire.
- D-1: c_D 0.01, by Q26 (σ_n 0, as Q2).

**Fraction of the 300 replicates that fire at those cuts.** Every row is conditional on the arm being admissible (probe-admissible, and for arms other than Q passing the check of Section 6.1). n = null arm, d = designated arm. The rows of D1 and D3 replace those of plan §9.4 only for C-1 and C-2, which move with the cut of 4 steps.

| Arm | A-1 | B-1 | G-1 | G-2 | C-1 | C-2 | D-1 |
|---|---|---|---|---|---|---|---|
| U9-0 | 0.03 n | 0.05 n | 0.40 d | 0.05 n | 0.00 n | 0.99 d | 1.00 d |
| U9-β | 0.40 | 0.50 d | 0.04 n | 0.24 d | 0.00 n | 0.99 d | 1.00 d |
| U11-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U11-β | 0.45 | 0.51 d | 0.04 n | 0.27 d | 0.00 n | 0.99 d | 1.00 d |
| U13-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U13-β | 0.50 | 0.52 d | 0.04 n | 0.30 d | 0.00 n | 0.99 d | 1.00 d |
| U14-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U14-β | 0.40 | 0.51 d | 0.04 n | 0.24 d | 0.00 n | 0.99 d | 1.00 d |
| U15-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U15-β | 0.40 | 0.51 d | 0.04 n | 0.24 d | 0.00 n | 0.99 d | 1.00 d |
| U16-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U16-β | 0.45 | 0.52 d | 0.04 n | 0.27 d | 0.00 n | 0.99 d | 1.00 d |
| U17-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U17-β | 0.45 | 0.52 d | 0.04 n | 0.27 d | 0.00 n | 0.99 d | 1.00 d |
| U19-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U19-β | 0.50 | 0.53 d | 0.04 n | 0.30 d | 0.00 n | 0.99 d | 1.00 d |
| U20-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U20-β | 0.40 | 0.52 d | 0.04 n | 0.24 d | 0.00 n | 0.99 d | 1.00 d |
| U21-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U21-β | 0.40 | 0.52 d | 0.04 n | 0.24 d | 0.00 n | 0.99 d | 1.00 d |
| U22-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U22-β | 0.45 | 0.53 d | 0.04 n | 0.27 d | 0.00 n | 0.99 d | 1.00 d |
| U23-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U23-β | 0.45 | 0.53 d | 0.04 n | 0.27 d | 0.00 n | 0.99 d | 1.00 d |
| U24-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U24-β | 0.50 | 0.54 d | 0.04 n | 0.30 d | 0.00 n | 0.99 d | 1.00 d |
| U25-0 | 0.05 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 0.99 d | 1.00 d |
| U25-β | 0.50 | 0.54 d | 0.04 n | 0.30 d | 0.00 n | 0.99 d | 1.00 d |
| U26-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.00 n | 1.00 d | 1.00 d |
| U26-β | 0.40 | 0.50 d | 0.04 n | 0.24 d | 0.00 n | 1.00 d | 1.00 d |
| U27-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.01 n | 0.97 d | 1.00 d |
| U27-β | 0.40 | 0.50 d | 0.04 n | 0.24 d | 0.01 n | 0.97 d | 1.00 d |
| U28-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.01 n | 0.88 d | 1.00 d |
| U28-β | 0.40 | 0.50 d | 0.04 n | 0.24 d | 0.00 n | 0.95 d | 1.00 d |
| M5-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.02 n | 0.85 | 1.00 d |
| M5-β | 0.70 | 0.50 d | 0.04 n | 0.22 d | 0.02 n | 0.85 | 1.00 d |
| M6-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.02 n | 0.85 | 1.00 d |
| M6-β | 0.70 | 0.50 d | 0.04 n | 0.22 d | 0.02 n | 0.85 | 1.00 d |
| M7-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.04 n | 0.75 | 1.00 d |
| M7-β | 0.80 | 0.50 d | 0.04 n | 0.22 d | 0.04 n | 0.75 | 1.00 d |
| M8-0 | 0.03 n | 0.04 n | 0.40 d | 0.03 n | 0.05 n | 0.75 | 1.00 d |
| M8-β | 0.80 | 0.50 d | 0.04 n | 0.22 d | 0.05 n | 0.75 | 1.00 d |
| Q9 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q11 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q13 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q14 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q15 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q16 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q17 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q19 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q20 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q21 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q22 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q23 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q24 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q25 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 n |
| Q26 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 1.00 | 0.05 n |
| Q27 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.96 | 0.02 n |
| Q28 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.97 | 0.04 n |
| D1-0 | 0.02 n | 0.03 n | 0.40 d | 0.03 n | 0.93 d | 0.01 n | 1.00 d |
| D1-β | 0.95 d | 0.40 d | 0.03 n | 0.20 d | 0.93 d | 0.01 n | 1.00 d |
| D3-0 | 0.02 n | 0.03 n | 0.40 d | 0.03 n | 0.85 d | 0.02 n | 1.00 d |
| D3-β | 0.92 d | 0.40 d | 0.03 n | 0.20 d | 0.85 d | 0.02 n | 1.00 d |

**Why they move from plan §9.4.**
- **A-1 in U·β** rises with a_E: the early course is drawn per run and replicate, so it is variance the donors do not share.
- **G-2 in U·β** rises with a_E: bins 1 to 9 hold the early course.
- **B-1** rises a little with Γ_a. Before the drop, run a's ln o spans 0.085, 0.16 and 0.27 at Γ_a 0.11, 0.20 and 0.316, against 0.25 in run b and 0.34 in run c; the common floor error b is not reduced.
- **C-1 and C-2** follow the cut of 4 steps set by M8-0. C-2 in U28-0 (τ_O 0.25 h) fires in about 0.88 at 4 steps, against 0.75 at 3.
- **Null rates of A-1, B-1 and G-2 in the 0 arms** move by 0.01 at most, apart from the arm that sets each cut.

**Predicted demotions.**
- **Demoted: B-1, G-1 and G-2.** B-1's designated arms fire in at most 0.54; G-1's 0 arms fire in 0.40; G-2's designated arms in at most 0.30.
- **Surviving: A-1, C-1, C-2 and D-1.**
  - A-1's designated arms D1-β and D3-β fire in 0.95 and 0.92, now that D2 and D4 are not admissible.
  - C-1's D arms fire in 0.93 and 0.85 at 4 steps.
  - C-2's least U arm, U28-0, fires in 0.88.
  - D-1's designated arms fire in 1.00.
- Plan §9.3 predicted A-1, B-1, G-1, G-2 and C-2 demoted. The difference for A-1 comes from D2 and D4 failing E5, and for C-2 from the cut of 4 steps.

**Change 5 (2026-12-08): after the outside review of Changes 3 and 4.** This change is made before any base or test pass of a setting of the search. It changes no number of plan §9, of the tables of predictions of Changes 3 and 4, of the grid, a seed, the rule or the final list. The text of Changes 1 to 4 above is left as written.

1. **G-1 (Change 4).** The cut is given as "c_G1 0.2, set by D1-β", while the row of D1-β gives 0.03 at that cut and no null arm of G-1 has 0.05. The line given among the authors before any base or test pass, recorded here as given: "the tables govern. c_G1 = 0.2 and D1-β at 0.03 there. 'Set by D1-β' names the G-1 null arm with the largest rate, so the cut comes out somewhat below 0.2, where D1-β fires in 0.05 by construction; a U·β arm at Γ_a 0.11 that passes the check may set it instead."
2. **The joint count of K_r and σ_lin,r.** The wording "the replicates at or beyond the measured value in both K_r and σ_lin,r of the same run", in Changes 3 and 4, named no direction. It is fixed now as all four cells:
   - For every probe-admissible U and M setting and each run r, from the setting's probe file in the output directory, `study tab` prints four counts: the replicates with K_r ≤ m or K_r ≥ m, crossed with σ_lin,r ≤ m or σ_lin,r ≥ m. m is the measured value of Appendix B.
   - Each side is counted as E5 counts it: a replicate equal to m counts on both sides, and one whose statistic is not computable on neither.
   - It is a description and decides nothing.
   - The table is in part 6 of `study tab`. Plan §7 is edited in place: its first line adds the probe files to the inputs, and item 6 adds the table.
   - The code adds this one table to `tab` and touches no other function. `probe`, `admit`, `arms`, `base`, `check` and `run` are unchanged.
3. **Names of settings that stopped at s = 13.** Two in-place edits: the arm names of plan §5 are now the setting's name with -0 or -b for the 40 settings (U1-0, U1-b, …, U28-b), and Q1 … Q28. The τ_O row of the label table of plan §3 reads "0.25 h in U4 and U28". The σ_n row names no setting and is unchanged.
4. **The history.** The four corrections of wording in Change 4 were recorded among the authors, in the working record of the study, before the first probe of a candidate. That record is not public. In the public history they appear only with Change 4, which precedes every base and test pass of a new setting, and that is all the public history can show. The same holds for the line on G-1 in item 1: it was given among the authors before any base or test pass and is public from this change on.

**Change 6 (2026-12-08): the run on cloud machines.** This change is made before any base or test pass of the run it describes. It replaces the run of the block of plan §5 as one sequence of commands in one worktree, which the coordinator's instruction made one job on one machine. Everything else stays: the settings, the seeds and the list of Change 4; the byte-for-byte conditions of Changes 3 to 5 and the stop point of plan §1 step 4; plan §7, plan §9 and the predictions of Changes 3 and 4. The text of Changes 1 to 5 above is left as written.

*1. Why, and the stopped job.* The owner stopped the local run because it slowed the machine and the work is low priority, and moved the run to cloud sessions. No outcome played a part.

The record of the stopped job:
- **Start and stop.** It started at 18:33:12 UTC from 5bef9ef. At 19:24:58 UTC a SIGSTOP was sent to its process group, meant as a pause; 20 s later none of its processes existed. What removed them is not known.
- **What it made.** The probe pass of the 40 settings and admit.md, both equal to search/ byte for byte. 45 of the 46 base arms, at 300 replicates each; base-U28-b.tsv is partial at 204.
- **What it did not make.** No check.md: the check.md in out/ is the committed one of the first stop. No run-* file and no tabulation.
- **RUNLOG.md** holds the 4 committed lines of the first stop and 3 uncommitted lines of this job.
- **Digests** (the SHA-256 of the output of `sha256sum *` in out/):
  - 1323e298…bb6df8 for out/ at the first stop (24 files, committed as 28db08c);
  - b4686586…7138fc for out/ as the stopped job left it (135 files).
- **Its files** enter no result and are not committed. The SHA-256 of its 45 complete base TSVs, as computed from those files:

```
358f6507fe9bf059d27ba19f88421b0f21e5e577a5a03bbda43427ba242a680b  base-D1-0.tsv
d87ba7ebf22c05220da99fb4dff9033a0ba0d0d2d8ea5514d5427c93d563f949  base-D1-b.tsv
2e7bb5454554f2190560e80670e87cc518425c0b456c7a20886ee8a31a39f14e  base-D3-0.tsv
442af0bbce9030be3daacb421ad81124e654fea1f2353514fccbde1efd91b1df  base-D3-b.tsv
b957846a21f260bb4ae20275fffb275ac8b42bad053b5e580cbdf458535bb53e  base-M5-0.tsv
cf480a70a8c17fd4a3ea635097baaf19c1cc215e13933ad6c6633deb2b2283f3  base-M5-b.tsv
d3d46206f999bc546e430cf0c7f0b4b2c273b5a3e2708a43d63215ff91843abd  base-M6-0.tsv
870526486328d3b122ed7e60000ea744de31fd7e5081710614cde72a3e4c31d6  base-M6-b.tsv
c73b9834834dadb52a5bedc868eec50cff9bdd15e8b7af8e79b064080d4a0f99  base-M7-0.tsv
05713a3c60cf2b860f1a42787ca38099601c1fb920f959258e49f029e53499c3  base-M7-b.tsv
3a393979c98b29a82c27a108a91e22f55df4f39d06a3502b6cad833b1139f986  base-M8-0.tsv
5b677f3749043c27ef274bf2e4a3eb34506cd11772a7cf55f5dcdbe8aa30f255  base-M8-b.tsv
af32237a8495b35255b67c40c1f359853c6b262b876877678774b945f9797ecb  base-U11-0.tsv
5cc1e866d408c3e617d967aed82c9fa0f0d947548bb7db67b69fc86a87d3712d  base-U11-b.tsv
0395f2feaa22b9bf829033a9cb59bbc9383c60c941f4f24e6bf6389131a44663  base-U13-0.tsv
388aefcc15cc943685b853de931a8f5bdb47893e92a63ac02758da8536cb7f87  base-U13-b.tsv
52b1b02c66a49b52afb625d23624675995559a37e0a7ac212e105d38b9c48f34  base-U14-0.tsv
1e76b2b2f1719a848f3c3cad8afb8eaf7b2c0cfab7ee150e8bdf93e692bdf5d9  base-U14-b.tsv
813b9a2f99e0415ebb5c773cd77ba8f5816e912ab50181b50a3b65f5a475fd8a  base-U15-0.tsv
ea98c0afb95aaf7d3f3922d42b0d3095866d17dc026c2dffd8f3c9a6bc3ca2c7  base-U15-b.tsv
4b7967b7e2da8209f8fe7d12a6d4d70973273d59f45a819da6f15eae644d4184  base-U16-0.tsv
520ba97732ef364e3da5f94c2808b0330a8f10a609759dc0799a2c35738e9806  base-U16-b.tsv
fe61253d4239398a24b16832efeafcfc87ea139ba7e4acd588d653c236bad55a  base-U17-0.tsv
ad5b1e17dac735f858e8b5213fb5b0792eaaccb74578ff5c1e0131108ed259b4  base-U17-b.tsv
45b46e5de24236b8b5c87068e293d1b65d452646876ccbc097a7d7b0ec598b44  base-U19-0.tsv
6cb73b139fc80beb4ec56095722f9eae6de5340eb4619746a10adda2bb611012  base-U19-b.tsv
5f3bb97ffb137f67bf9db8e1b80676ead8888f9a44f7fec1dcc347afb53078a9  base-U20-0.tsv
59fa3aaed183a26479204a5ff0bd08a29cc8e35749300f679d1d24cc45406b32  base-U20-b.tsv
b005d9a57ebfc32b18c9bb3b74a2fd55d35c67fae7ef15127d3c26a4995c288c  base-U21-0.tsv
ede34ac18e8c8da6f27b6bebf5d9e43cb5b82e453e4eaedeb392998bff330ee0  base-U21-b.tsv
4fd72134fcd23deb0c38f67795c837cecfa5bc235fc5b276a08cf1eb25df8034  base-U22-0.tsv
b8be05b9cc9714116c92e02b844c156053b18758f7badc0e70d9ee417e2da7c7  base-U22-b.tsv
71d10adc3f3dc104afd1076af53656ecf1117038a268a68d9d575c77aa45a901  base-U23-0.tsv
fb4fc92c9aaa1edcd104b59875cbc057a33713a410a32ccd468177b3337f3e5f  base-U23-b.tsv
9d8a1315d194d0ffe20cbba4d7a264dede434d167c8e0760ae90db4c4968bec4  base-U24-0.tsv
97cd24ce4bd86049ef8dcfeeccc588c3cfca177b05bca13cf9a13fa91fefdb0f  base-U24-b.tsv
07fc1c0b89b5b22c2b0eb2cf6de41830cde8c79a4966dfa1709e03e2b4d1bd70  base-U25-0.tsv
d61fd5772ef266191ec481a8cfc48609e35bb0846993b9e9a3cef1eb52cfa2a8  base-U25-b.tsv
dd61bef187fd908a2682ea2746eed3d1d65fd6c8f1924a2be5ef5a5dd4cc604a  base-U26-0.tsv
670af57f22a489233ee0a75e532f86f356b86565c2426ebefe5e1cd892c72db4  base-U26-b.tsv
11704bf85891dd8496b7183ed555309e36c74910bb337eac51426804d382a2cd  base-U27-0.tsv
62a9d424a0843bb934ab07c56d33a86876583f73eaa0c725bbf1be8cffc68dea  base-U27-b.tsv
8f621f46933d0cadc6f3a6f310385b8ed2fe4fb8eb4246c2a6afbc4eeb1ec5ea  base-U28-0.tsv
601db293cb06335757206efacfb27b8ec3da6f7e93b78d28de06552193813cad  base-U9-0.tsv
ea79c0c93db43587f37ec260ccb27b568c54e3b42fb8a38e953b6f75c7329c43  base-U9-b.tsv
```

  At join A, J compares these hashes with the base files the cloud run makes. A difference stops the run and is reported: this change claims identity, and these files are the widest evidence of it beyond the four D files. base-U28-b.tsv is partial and is not compared.
- **Before J starts,** the files of the stopped job are moved unchanged out of the worktree to a directory outside the repository, and their digest b4686586…7138fc is confirmed after the move. The committed out/ of 28db08c is restored, and its digest 1323e298…bb6df8 confirmed. So J's out/ starts from the committed state, and its RUNLOG.md from the 4 committed lines; the 3 uncommitted lines are not used.

*2. Replicates of `study run` made before this change,* all before any check.md of the new settings, for timing and output hashes only:
- **The speed audit:** replicate 0 of D1-0, D1-b, U9-b, U20-0, Q9, M5-0 and M5-b, and replicates 1 to 3 of D1-b and of Q9. Its output files are outside the repository. The audit states that they were hashed and timed and not read.
- **The cloud pilot**, by its own report: one session at 5bef9ef, plain `cargo build --release`, 4 cores.
  - `study run U9-0 0 24` and `study run D1-b 0 24`, with standard output to /dev/null and the timing lines read: 123.9 and 129.8 s per batch of 12 for U9-0, 140.2 and 133.1 s for D1-b.
  - Then `study run U9-0 0 12` three times, the third with RAYON_NUM_THREADS=2, standard output piped to sha256sum only; the three hashes were equal. The code has no rayon (Cargo.lock) and spawns its threads with std::thread::scope, so that variable changed nothing: the three equal hashes show that the command repeats, not that the output is independent of the number of threads.
  - The session states that it read no output of `study run`. No file of that output exists: nothing was written to disk, and the session's container is gone.
- **Files outside the repository.** The audit's files, and those the speed-fix work made for its identity checks, are outside the repository, in the scratch directory of that work. None of them enters the result. They are not read, printed or summarised by anyone; they are used only by hash or `cmp`; and they are removed after `study tab`. This rests on the statements of the audit and of the authors of that work.
- **The hashes of §3(d) and (e)** were made the same way: `study run <arm> 100 102`, standard output piped to sha256sum only.

*3. The code.* The run is made from commit a43ac3110efd083c800c685420c45e7b9198e15a of the study branch, the merge of the speed fix: a merge of 9ecfd35 (the fixes F0, F1 and F2 in src/main.rs) and 4805846 (tests and one debug_assert; the release binary's .text is byte for byte that of 9ecfd35). By its reviewers, it runs 1.51 and 1.58 times as fast as 5bef9ef on D1-b and Q9; an arm Q takes about 0.4 GB for 4 replicates, about 1.2 GB for a batch of 12 by extrapolation. It must change no output byte (plan §8). The evidence:
- (a) The acceptance of the speed fix, as its reviewer and an outside reviewer report it, each with binaries they built themselves: six probe files, base-D1-0 and base-D1-b equal to the committed files; equal SHA-256 of `study run` between the binary of 5bef9ef and the new one for U9-0, U9-b, D1-b, M5-0 and Q9 (replicates 0 to 3), and for Q9 and D1-b (replicates 0 and 1).
- (b) The check of every machine (§5).
- (c) At join A: every probe file equal to search/; base-D1-0, D1-b, D3-0 and D3-b equal to 28db08c; the other 41 complete base files equal to the hashes of §1.
- (d) For `study run`, of which no committed file exists. On the owner's machine, `study run <arm> 100 102 | sha256sum` from the binary of a43ac31 gives the hashes of (e). The arms are D1-0, D1-b, U9-0, U9-b, U20-b, M5-0, M5-b and Q9: arms 0 and β of each kind and one arm Q. It was made by the checker, with a binary of a43ac31 built apart, from a clean clone (`cargo build --release --locked`, rustc 1.98.0, SHA-256 3c97409d…bf89c81), under `nice -n 19` on 4 cores: all eight hashes equal those of (e), every command with exit status 0, and the output went to sha256sum only and was not kept. On the same clone `cargo test` gave 67 passed, 0 failed, 3 ignored. The fix's two reviewers made the comparison of (a) on other arms and replicates.
- (e) The eight hashes of `study run <arm> 100 102 | sha256sum`, from the binary of 5bef9ef on the owner's machine (SHA-256 b1c74cdc…41ccb8), each command with exit status 0. A hash shows nothing of an outcome, and no output of these commands is kept.

```
5cf81baf796106177999b5d83dcecd89ad055ef9a1395448a3023fad3ac125ad  D1-0
3c7f66e8ba7dcf257baf072333e71c268b06e8ac7811d657a7167e3f3a80af4a  D1-b
c5debf58417f5a8bdc3df7956e0cbeb3a0d8fc0bf58485fc809eac1ea3d163aa  U9-0
9bb57c01721432d1471487a92305a3a255128661bd1bfc99f0c8dc068893e060  U9-b
85b3253cb0622f36f205019bdecd2579f4474e64a6010b897ed76033519df1f6  U20-b
8c9a36e80d72f66a57e2e144bf4dac60d6ce083225ed1843a6f3c8529ce0dbca  M5-0
994530648c0646c481cd2bd49737ed73fbb36c0c44151cc442356de8e42e76a5  M5-b
74390ada1919f6f5190e8fb293530b4807e0cc0c66cde2ff3082f9b02df95332  Q9
```

The checker reviews the fix commit, and (d), before any session starts. A failure of (c) or (d) stops the run and is reported.

The code of the run is that of a43ac31. Every session and J build, with a clean tree, from the commit of the study branch that holds this change. It differs from a43ac31 in PLAN.md only; J shows this with `git diff --stat` between the two before it builds:

```
cargo test
cargo build --release --locked
```

A failure of `cargo test` means the session does nothing and is reported. Binaries may differ by machine: each record gives the binary's SHA-256 and `rustc -V`, and what must agree is the output, which §5 checks. No binary is linked statically.

*4. The order.* $B and $O are those of plan §5.
- **Names.** The coordinator names and starts the sessions: J, A1 …, B1 …. Arms are dealt in the order in which `study arms` prints them, round robin, and each piece of work is one command under the two-hour cap of a session.
- **J** is the owner's machine. Every command of J runs under `nice -n 19` on at most 4 cores (`taskset -c 0-3`), and J runs only the commands this change gives it.
- **J, the probe pass and admit** (plan §1 step 2), about 9 minutes:
  1. `cargo test`, the build, then the check of §5.
  2. `for s in $($B study arms $O settings); do $B study probe $s > $O/probe-$s.tsv; done`.
  3. `cmp` every probe file with search/.
  4. `$B study admit $O > $O/admit.md`, then `cmp` with search/admit.md.
  5. `$B study arms $O base`, whose list the coordinator deals.
- **Phase A, the base pass** (plan §1 step 3), about 4 sessions. Each session A_k makes `$B study base <arm> > base-<arm>.tsv 2> base-<arm>.stderr` for its arms.
- **Join A, on J:**
  1. `sha256sum -c` and copy into $O.
  2. `cmp` the four D base files with 28db08c, and compare the other 41 with the hashes of §1.
  3. `$B study check $O > $O/check.md`, whose four old rows must equal 28db08c.
  4. The stop point of plan §1 step 4.
  5. `$B study arms $O test`.

  Then J pushes the joined probe and base files, admit.md, check.md and RUNLOG.md (the base files hold no statistic of Section 3). The coordinator deals the names of `study arms $O test` to the B sessions.
- **Phase B, the test pass** (plan §1 step 5), about 30 sessions in waves, each with 2 arms and the rerun of 2 others:
  - Each session B_k makes `$B study run <arm> > run-<arm>.tsv 2> run-<arm>.stderr` for its arms.
  - It also makes `$B study run <arm> 0 10 > rerun-<arm>.tsv 2> /dev/null` for the arms dealt to B_(k+1 mod N), with N ≥ 2.
  - A "different machine" in plan §1 step 6 is a different session, with its CPU model in its record; it may be the same type of hardware. The rerun of an arm is never made by the session whose copy of that arm is joined, and J shows this from the records.
- **Join B, on J** (plan §1 step 6):
  1. `sha256sum -c` and copy into $O, the reruns as $O/rerun/run-<arm>.tsv.
  2. `$B study tab $O > $O/TABLES.md`, once. A `tab` that ends with an error has written no table; it is reported before anything else is done.
  3. Then the rerun comparison, over `$B study arms $O test`, which keeps the RUNLOG line at its start: `head -n 11 $O/run-$a.tsv | cmp - $O/rerun/run-$a.tsv`, written to rerun/compare.txt as in plan §5.
  4. The acceptance needs "identical" for every arm. A DIFFER is reported, and nothing is replaced or made again without the owner.
  5. REPORT.md.
  6. One commit with out/, every session's MACHINE.md and SHA256SUMS (failed sessions included) and the report, checked by the checker.

*5. The check of a machine, before any work.* After `cargo test` and the build:
- the CPU flags include fma and avx2;
- `$B study probe D1` and `$B study probe U9` are `cmp`-equal to probe-D1.tsv and probe-U9.tsv of search/;
- `$B study base D1-0` and `$B study base D1-b` (standard error discarded) are `cmp`-equal to the files of out/ at 28db08c;
- for J and every B session, after the stop point of join A: the eight commands of §3(e) give the eight hashes recorded there, with the output going to sha256sum only. The hash of an arm of the eight is checked even if that arm is not a test arm after check.md, since this is a check of the machine; no file of it is kept.

A session that fails any part does nothing else. It pushes its record, with the part that failed, and its share goes to another session.

*6. How pieces come back.*
- **Public before the tabulation.** A session can only push to a branch of the public repository. Each session pushes one branch, the one the cloud service gives it. Its name is in the session's report and in MACHINE.md, and the final commit lists every session's branch and head commit. The branch holds docs/exclusion-study/pieces/<name>/ with the session's output files, SHA256SUMS and MACHINE.md. So the raw output files, the run-* files with every per-replicate statistic included, are public before the tabulation. The rule of §7 binds the authors and the sessions, not readers of the repository.
- **MACHINE.md** holds: instance type, CPU model and flags, kernel, `rustc -V`, glibc, the binary's SHA-256, the result of §5, and each command with its start, end and exit status. It holds no host name, user name, address, session identifier or path outside the worktree.
- **A file is taken as complete** when:
  - its command exited with status 0 (recorded in MACHINE.md);
  - SHA256SUMS was made after that exit, and `sha256sum -c` passes on J;
  - `wc -l` gives 301;
  - `Table::read` accepts it in `check` or `tab`. It counts 300 lines after the header and checks nothing else.
- **A non-zero exit** of `probe`, `base` or `run`, with its status in MACHINE.md either way:
  - **Status 1 or 101** is a program fault. The binary returns 1 when a command ends with an error and 101 on a panic. It stops the whole run and is reported, and the last line of its standard error is left unread in its file.
  - **Any other non-zero status** (a signal, the two-hour cap, the end of the session) is a lost piece of §8, run again whole from the same seeds.
- **RUNLOG.md** is written only on J, by `arms`, `admit`, `check` and `tab`, as before. Its lines no longer mark the start and end of the passes; MACHINE.md does.
- The pieces branches stay on the remote, and the final commit carries every record so that nothing rests on them.

*7. Nobody reads a run file before `study tab`.* No session and no person reads, prints, views, greps or summarises a run-*.tsv, run-*.stderr or rerun file, or computes on one, before `$B study tab` has run on J.
- **Allowed before then:** writing them by redirection; sha256sum and sha256sum -c; `wc -l`; `ls -l`; `cmp` between two complete copies of one arm; cp; git add, commit and push; and `tab`.
- The rerun comparison comes after `tab`.
- Every session's instructions say this in these words.
- The wall times that `tab` sums from the .stderr files come from several machines. They decide nothing (plan §7 item 6), and REPORT.md says so.

*8. A failed or lost session.*
- A session that fails §5, ends, is lost, ends a piece with a status other than 0, 1 or 101, or pushes a file that fails the checks of §6 has its arms run again whole, from the same seeds, by another session that passed §5.
- Its partial files are not used and not read.
- No arm is dropped or chosen by outcome: every arm of the list is run until a complete copy exists.
- If two complete copies of one arm exist, they are compared with `cmp`. A difference stops the run and is reported.
- Every failed session is reported with its record.

*9. What this change overrides.*
- **Plan §1 step 6.** The rerun is made in phase B by another session, and compared after `tab` on J.
- **The command block of plan §5.** The same commands, made by J and the sessions as in §4, with `cargo build --release --locked` in place of `cargo build --release` and with the check of §5.
- **Plan §5: "These lines mark the start and the end of the probe, base and test passes".** They no longer do; MACHINE.md records them.
- **Plan §5: "The output files are committed with the report".** They are still committed with the report, but the pieces are public on their branches before it.
- **Plan §5, Cost.** Replaced by: about 60 session-hours on 4-core sessions, from the pilot's figures at 5bef9ef (about 13 s per probe file, 5 min per base arm and 55 min per test arm) and the speed fix; the owner approved an estimate of up to about 50 US dollars, from the pilot's 0.40 dollars for 30 minutes. The cost of sessions that wait is not measured.
- **Plan §7 item 6.** The wall times are sums over machines.
- **Change 3: "After that the block of plan §5 runs again from the top".** It runs as in §4 here, with its byte-for-byte conditions checked on J.
- Nothing in plan §9 and no number of Changes 3 to 5.

**Change 7 (2026-12-09): after the outside review of Change 6.** This change is made after the outside review of Change 6 and before any step of J and any session. The text of Changes 1 to 6 above is left as written. Sections 3 to 9 of Change 6 are corrected; so that J and the sessions follow one text per step, they are given below in full as they now read, and they replace §3 to §9 of Change 6. Sections 1 and 2 of Change 6, with the 45 hashes of §1 and the eight hashes of §3(e), stand as written. No number of plan §9 or of Changes 3 to 5 changes.

The corrections, by finding of the review:
1. **The eight hashes on J.** Change 6 §5 asked them of J after the stop point of join A, but §4 gave J the check of §5 once, before the probe pass, and neither join had a step for them. J's step 1 now makes parts 1 to 3 of §5; join A makes part 4 after the stop point, if the study goes on. A failure of any part on J stops the run (§5).
2. **When a file is complete.** `Table::read` needs exactly 300 rows, a rerun file has 11 lines and a .stderr file 25 (one line per batch of 12; the four committed ones have 25), and `tab` appends its RUNLOG line before it reads any file. §6 now gives the conditions by kind of file, and the first step of each join names every check, all before `study check` or `study tab`.
3. **Who makes which rerun.** With B1 … BN, "B_(k+1 mod N)" named a B_0 that does not exist and left the arms of B_N with no rerun. Now B_k makes the reruns of B_((k mod N) + 1), with N fixed at join A; §8 makes lost reruns again as well as lost arms.
4. **What §9 overrides.**
   - The estimate of plan §5 Cost only is replaced; its last two sentences stay in force. A failed identity check also stops the run.
   - Plan §8 on src/main.rs is listed.
   - The whole sentence of plan §5 on the RUNLOG lines is quoted.
   - The replicates of Change 6 §2 and §3(d), (e) depart from the order of plan §1, and §9 says so.
5. **The commit and the branches.** The commit that J and the sessions build from is given by its SHA. J builds once. J's join-A commit and the final commit go to a branch of their own, study/exclusion-join.
6. **The list of what is allowed before `tab`** gains what join B needs to collect the pieces, and the rule names who it binds.
7. **What the evidence covers.** §3 adds the two bit-for-bit tests of the fix and says what the evidence does not cover; it corrects the parents of a43ac31, the reach of plan §8, and when the probe files are compared; and it records that the checker's review and run ((e) below) are done.
8. **Faults and a cap.** A crash of the program (statuses 132, 134, 135, 136, 139) is a program fault, as 1 and 101 are. An arm or rerun lost in three sessions stops the run.
9. **Wording.** The rerun is made by a session other than the one whose copy is joined, said directly. MACHINE.md also records the session's name and the branch.

*3. The code.* The code of the run is that of a43ac3110efd083c800c685420c45e7b9198e15a, the merge of the speed fix into the study branch. a43ac31 merges 4805846 into 5bef9ef. 4805846 is the child of 9ecfd35, which holds the fixes F0, F1 and F2 in src/main.rs; 4805846 adds tests and one debug_assert, and the release binary's .text is byte for byte that of 9ecfd35. By its reviewers, it runs 1.51 and 1.58 times as fast as 5bef9ef on D1-b and Q9; an arm Q takes about 0.4 GB for 4 replicates, about 1.2 GB for a batch of 12 by extrapolation.

It must change no output byte. Plan §8 says this of `run` and `check`; that no output of the study changes is this change's own claim and the condition of Changes 3 to 5. The evidence:
- (a) The acceptance of the speed fix, as its reviewer and an outside reviewer report it, each with binaries they built themselves: six probe files, base-D1-0 and base-D1-b equal to the committed files; equal SHA-256 of `study run` between the binary of 5bef9ef and the new one for U9-0, U9-b, D1-b, M5-0 and Q9 (replicates 0 to 3), and for Q9 and D1-b (replicates 0 and 1).
- (b) The two unit tests of 4805846 that pin the new code to the old to the bit: tabulated_bins_equal_the_plain_solve_to_the_bit and certify_equals_the_uncached_polish_to_the_bit.
- (c) The check of every machine (§5).
- (d) At step 3 of J's probe pass, every probe file equal to search/. At join A, base-D1-0, D1-b, D3-0 and D3-b equal to 28db08c, and the other 41 complete base files equal to the hashes of Change 6 §1.
- (e) For `study run`, of which no committed file exists. The checker made `study run <arm> 100 102 | sha256sum` on the owner's machine with a binary of a43ac31 built apart, from a clean clone (`cargo build --release --locked`, rustc 1.98.0, SHA-256 3c97409d…bf89c81), under `nice -n 19` on 4 cores. The arms were D1-0, D1-b, U9-0, U9-b, U20-b, M5-0, M5-b and Q9: arms 0 and β of each kind and one arm Q. All eight hashes equal those of Change 6 §3(e), made by the binary of 5bef9ef; every command exited with status 0, and the output went to sha256sum only and was not kept. On the same clone `cargo test` gave 67 passed, 0 failed, 3 ignored.
- The checker reviewed the fix commit and made (e) before Change 6 was committed. Both are done.

A failure of (d), or a `cmp` difference of §8, stops the run and is reported. A failure of §5 is treated as §5 says.

**What the evidence does not cover.**
- `study run` was compared between the two codes on 36 arm-replicates of 8 arms: 20 in (a) and 16 in (e). It was not compared on the other test arms.
- Since no output is read, it is not known whether any of the 36 entered `certify` or an exact repeat under A4.4.
- §5 on a cloud machine is a spot check (2 probe files, 2 base files, 16 replicates), not a proof for every replicate.
- The rerun of join B compares two sessions on the same code, not against 5bef9ef.
- The widest comparison with 5bef9ef is that of the 45 base files at join A.

**The commit and the build.** The tip of study/exclusion-synthetic is the commit that holds Change 7, from the first session to the last. J and every session build from that commit, with a clean tree. The session instructions give its SHA, and a session's first recorded line tests HEAD against it. It differs from a43ac31 in PLAN.md only; J and every session show this with `git diff --stat` between the two before they build:

```
cargo test
cargo build --release --locked
```

A failure of `cargo test` means the session does nothing and is reported. J builds once, at step 1, and uses that binary to the end. The binary embeds the commit it was built from (build.rs), and RUNLOG.md prints it. Binaries may differ by machine: each record gives the binary's SHA-256 and `rustc -V`, and what must agree is the output, which §5 checks. No binary is linked statically.

*4. The order.* $B and $O are those of plan §5.
- **Names.** The coordinator names and starts the sessions: J, A1 …, B1 …. Arms are dealt in the order in which `study arms` prints them, round robin, and each piece of work is one command under the two-hour cap of a session.
- **J** is the owner's machine. Every command of J runs under `nice -n 19` on at most 4 cores (`taskset -c 0-3`), and J runs only the commands this change gives it.
- **J, the probe pass and admit** (plan §1 step 2), about 9 minutes:
  1. `git diff --stat a43ac31 HEAD`, `cargo test`, the build, then parts 1 to 3 of the check of §5.
  2. `for s in $($B study arms $O settings); do $B study probe $s > $O/probe-$s.tsv; done`.
  3. `cmp` every probe file with search/.
  4. `$B study admit $O > $O/admit.md`, then `cmp` with search/admit.md.
  5. `$B study arms $O base`, whose list the coordinator deals.
- **Phase A, the base pass** (plan §1 step 3), about 4 sessions. Each session A_k makes `$B study base <arm> > base-<arm>.tsv 2> base-<arm>.stderr` for its arms.
- **Join A, on J:**
  1. The checks, all before `study check`:
     - each A session's MACHINE.md: §5 passed and every command's exit status, where a fault status stops the run (§6);
     - `sha256sum -c` of its SHA256SUMS;
     - `wc -l` of each file by its kind (§6);
     - `cmp` of any two complete copies of one arm (§8);
     - one complete base file and its .stderr for every name of `study arms $O base`.

     Then copy into $O.
  2. `cmp` the four D base files with 28db08c, and compare the other 41 with the hashes of Change 6 §1.
  3. `$B study check $O > $O/check.md`, whose four old rows must equal 28db08c.
  4. The stop point of plan §1 step 4.
  5. If the study goes on: part 4 of §5, the eight commands of Change 6 §3(e).
  6. `$B study arms $O test`.

  Then J commits the joined probe and base files, admit.md, check.md and RUNLOG.md (the base files hold no statistic of Section 3) on a branch of its own, study/exclusion-join, made from the commit of Change 7. J pushes that branch; these files are committed and public from then on. study/exclusion-synthetic does not move. The coordinator deals the names of `study arms $O test` to the B sessions; a B session needs nothing of join A, since its arms are in its instructions.
- **Phase B, the test pass** (plan §1 step 5), about 30 sessions in waves, each with 2 arms and the rerun of 2 others. N is the number of B sessions to which the coordinator deals the list of `study arms $O test`. N is fixed at join A, before any B session starts, and N ≥ 2.
  - Each session B_k makes `$B study run <arm> > run-<arm>.tsv 2> run-<arm>.stderr` for its arms.
  - It also makes `$B study run <arm> 0 10 > rerun-<arm>.tsv 2> /dev/null` for the arms dealt to B_((k mod N) + 1). So B_N makes the reruns of the arms of B_1.
  - The rerun of an arm is made by a session other than the one whose copy of that arm is joined, and J shows this from the records. The two sessions may run on the same type of hardware; each records its CPU model.
- **Join B, on J** (plan §1 step 6):
  1. The checks, all before `study tab`:
     - each B session's MACHINE.md: §5 passed and every command's exit status, where a fault status stops the run (§6);
     - `sha256sum -c` of its SHA256SUMS;
     - `wc -l` of each file by its kind (§6);
     - `cmp` of any two complete copies of one arm (§8);
     - one complete run file, its .stderr and one complete rerun file for every name of `study arms $O test`, the rerun from a session other than the one whose copy is joined.

     Then copy into $O, the reruns as $O/rerun/run-<arm>.tsv.
  2. `$B study tab $O > $O/TABLES.md`, once. A `tab` that ends with an error has written no table; it is reported before anything else is done.
  3. Then the rerun comparison, over `$B study arms $O test`, which keeps the RUNLOG line at its start: `head -n 11 $O/run-$a.tsv | cmp - $O/rerun/run-$a.tsv`, written to rerun/compare.txt as in plan §5.
  4. The acceptance needs "identical" for every arm. A DIFFER is reported, and nothing is replaced or made again without the owner.
  5. REPORT.md.
  6. One commit on study/exclusion-join, after the commit of join A, checked by the checker. It holds:
     - out/;
     - every session's MACHINE.md and SHA256SUMS, failed sessions included, with a list of every session's branch and head commit;
     - the report.

     Only study/exclusion-join moves. Whether and how it reaches study/exclusion-synthetic is decided with the pull request of the report.

*5. The check of a machine, before any work.* After `cargo test` and the build:
1. the CPU flags include fma and avx2;
2. `$B study probe D1` and `$B study probe U9` are `cmp`-equal to probe-D1.tsv and probe-U9.tsv of search/;
3. `$B study base D1-0` and `$B study base D1-b` (standard error discarded) are `cmp`-equal to the files of out/ at 28db08c;
4. for J and every B session: the eight commands of Change 6 §3(e) give the eight hashes recorded there, with the output going to sha256sum only. J makes this part at join A after the stop point (§4); a B session makes it before its work. The hash of an arm of the eight is checked even if that arm is not a test arm after check.md, since this is a check of the machine; no file of it is kept.

A session that fails any part does nothing else. It pushes its record, with the part that failed, and its share goes to another session. A failure of any part on J stops the run and is reported: J has no other session to take its share.

*6. How pieces come back.*
- **Public before the tabulation.** A session can only push to a branch of the public repository. Each session pushes one branch, the one the cloud service gives it. Its name is in the session's report and in MACHINE.md, and the final commit lists every session's branch and head commit. The branch holds docs/exclusion-study/pieces/<name>/ with the session's output files, SHA256SUMS and MACHINE.md. So the raw output files, the run-* files with every per-replicate statistic included, are public before the tabulation. The rule of §7 binds those it names, not readers of the repository.
- **MACHINE.md** holds:
  - the session's name (A1, B1, …) and the branch name, recorded as the git ref it is, which is public on the remote in any case;
  - the commit, the instance type, the CPU model and flags, the kernel, `rustc -V`, glibc, the binary's SHA-256;
  - the output of `git diff --stat a43ac31 HEAD` and the result of §5;
  - each command with its start, end and exit status.

  It holds no session identifier of the cloud service, no host or user name, no address, and no path outside the worktree.
- **A file is taken as complete**, by its kind, when:
  - **base-*.tsv and run-*.tsv:** its command exited with status 0 (recorded in MACHINE.md); SHA256SUMS was made after that exit, and `sha256sum -c` passes on J; `wc -l` gives 301; and `Table::read` accepts it in `check` or `tab`, which needs exactly 300 rows after the header and checks nothing else;
  - **rerun-*.tsv:** its command exited with status 0; `sha256sum -c` passes on J; `wc -l` gives 11;
  - **base-*.stderr and run-*.stderr:** the command that wrote it exited with status 0; `sha256sum -c` passes on J; `wc -l` gives 25, one line per batch of 12.
- **A non-zero exit** of `probe`, `base` or `run`, with its status in MACHINE.md either way:
  - **Status 1, 101, 132, 134, 135, 136 or 139** is a program fault: 1 when a command ends with an error, 101 on a panic, and the others when the program is killed by SIGILL, SIGABRT, SIGBUS, SIGFPE or SIGSEGV. It stops the whole run and is reported, and the last line of its standard error is left unread in its file.
  - **Any other non-zero status** (another signal, the two-hour cap, the end of the session) is a lost piece of §8, run again whole from the same seeds.
  - The fault statuses are those of `base` or `run` as a command of the work. In a line of the check of §5, or of the two tests before the build, the recorded status is that of `cmp` or `test`; a non-zero status there is a failure of §5 (or of the set-up), not a program fault.
- **RUNLOG.md** is written only on J, by `arms`, `admit`, `check` and `tab`, as before. Its lines no longer mark the start and end of the passes; MACHINE.md does. `tab` appends its line before it reads any file, so the checks of join B come before it.
- The pieces branches stay on the remote, and the final commit carries every record so that nothing rests on them.

*7. Nobody reads a run file before `study tab`.* No session and no one who takes part in the study (the owner, the coordinator, the writer, the checker) reads, prints, views, greps or summarises a run-*.tsv, run-*.stderr or rerun file, or computes on one, before `$B study tab` has run on J.
- **Allowed before then:**
  - writing them by redirection;
  - sha256sum and sha256sum -c;
  - `wc -l` and `ls -l`;
  - `cmp` between two complete copies of one arm;
  - cp and `mkdir -p`;
  - `git fetch`, `git checkout <ref> -- docs/exclusion-study/pieces/<name>/`, git add, commit and push;
  - `tab`.

  `git show` and `git diff` on those files are not allowed.
- The rerun comparison comes after `tab`.
- Every session's instructions say this in these words.
- The wall times that `tab` sums from the .stderr files come from several machines. They decide nothing (plan §7 item 6), and REPORT.md says so.

*8. A failed or lost session.*
- A session that fails §5, ends, is lost, ends a piece with a status that is neither 0 nor a fault status of §6, or pushes a file that fails the checks of §6 has its arms, and its reruns, made again whole from the same seeds. Each is made by a session that passed §5; a rerun is not made by the session whose copy of that arm is joined.
- Its partial files are not used and not read.
- No arm is dropped or chosen by outcome: every arm and every rerun of the list is made until a complete copy exists.
- If an arm or a rerun has its piece lost in three sessions, the run stops and this is reported to the owner. A session that fails §5 counts as a loss of each of its arms and reruns. No arm is dropped. Such a stop is a stop of procedure, since the length of life of a session is not measured. The owner decides how the run goes on (for example with fewer arms per session), and nothing already made is discarded.
- If two complete copies of one arm exist, they are compared with `cmp`. A difference stops the run and is reported.
- Every failed session is reported with its record.

*9. What Changes 6 and 7 override.*
- **Plan §1 step 6.** The rerun is made in phase B by a session other than the one whose copy is joined, and compared after `tab` on J.
- **The order of plan §1.** The replicates of Change 6 §2 and §3(e), and those of §3(e) above, depart from it. Statistics of Section 3 were formed, unread, outside the test pass and before the check.md of the new settings (steps 3 to 5). Those of the audit, the pilot and Change 6 §3(e) were made by the binary of 5bef9ef, before the code of the run (a43ac31) was committed (step 1).
- **The command block of plan §5.** The same commands, made by J and the sessions as in §4, with `cargo build --release --locked` in place of `cargo build --release` and with the check of §5.
- **Plan §5: "These lines mark the start and the end of the probe, base and test passes; the rerun, part of the tabulation, has a line at its start only."** They no longer mark the passes; MACHINE.md records them. The reruns are made in phase B and recorded in MACHINE.md; the RUNLOG line of `arms $O test` marks the start of the comparison only.
- **Plan §5: "The output files are committed with the report".** The probe and base files, admit.md, check.md and RUNLOG.md are committed and public after join A, on study/exclusion-join. The rest are committed with the report, on the same branch. The pieces are public on the sessions' branches before either.
- **Plan §5, Cost: the estimate** (the sentences up to "on 24 cores"). It is replaced by:
  - about 60 session-hours on 4-core sessions, from the pilot's figures at 5bef9ef (about 13 s per probe file, 5 min per base arm and 55 min per test arm) and the speed fix;
  - the owner approved an estimate of up to about 50 US dollars, from the pilot's 0.40 dollars for 30 minutes;
  - the cost of sessions that wait is not measured.

  The last two sentences of plan §5 Cost stay in force: no outcome stops the run early, only a program fault does, and the rule for a window fit under the approximate search stands. The run also stops on a failed identity check (§3(d); a `cmp` difference of §8; a DIFFER), on a failure of §5 on J, and on the cap of §8. None of these is an outcome of the study.
- **Plan §8: "src/main.rs gains one dispatch line", and the new files "call the merged private functions unchanged".**
  - The speed fix changes the bodies of merged functions in src/main.rs (+337, −54: growth, bins, polish, certify), and no output byte (§3).
  - "No output of `run` or `check` changes; the end-to-end tests of src/driver.rs check that" holds: `cargo test` at a43ac31 gave 67 passed, 0 failed, 3 ignored.
  - The step-5 code is built on the code of this run, the speed fix included, as plan §8 says: "So the real run uses the code the study validated".
- **Plan §7 item 6.** The wall times are sums over machines.
- **Change 3: "After that the block of plan §5 runs again from the top".** It runs as in §4 here, with its byte-for-byte conditions checked on J.
- Nothing in plan §9 and no number of Changes 3 to 5.

**Change 8 (2026-12-09): after the outside review of Change 7.** That review found no blocking issue, and made three non-blocking findings, all accepted here. This change is made before any step of J and any session. The text of Changes 1 to 7 above is left as written. Each corrected passage of Change 7 is quoted below with its replacement in full, and J and the sessions follow the replacement. No number of plan §9 or of Changes 3 to 5 changes.

1. **The replicates that depart from the order of plan §1.** The 20 arm-replicates of Change 7 §3(a) (U9-0, U9-b, D1-b, M5-0 and Q9, replicates 0 to 3) are also `study run` replicates made outside the test pass and before the check.md of the new settings. The fix's reviewers made them, with the binary of 5bef9ef and with binaries of the fix. By the statements of that work they were hashed and not read (Change 6 §2, "Files outside the repository").
   - In the list of corrections of Change 7, item 4, "The replicates of Change 6 §2 and §3(d), (e) depart from the order of plan §1, and §9 says so." now reads: "The replicates of Change 6 §2 and §3(e), and those of Change 7 §3(a) and (e), depart from the order of plan §1, and §9 says so."
   - In Change 7 §9, the bullet "The order of plan §1" now reads: "**The order of plan §1.** The replicates of Change 6 §2 and §3(e), and those of §3(a) and (e) above, depart from it. Statistics of Section 3 were formed, unread, outside the test pass and before the check.md of the new settings (steps 3 to 5). Those of the audit, the pilot and Change 6 §3(e) were made by the binary of 5bef9ef, before the code of the run (a43ac31) was committed (step 1). Those of §3(a) above were made by the fix's reviewers, with the binary of 5bef9ef and with binaries of the fix."
2. **Two complete copies of one rerun.** Since Change 7 §8 makes a lost rerun again, two complete copies of one rerun can exist, for example when a B session pushes a rerun and fails later. Three passages of Change 7 change:
   - In join B step 1, "`cmp` of any two complete copies of one arm (§8);" now reads "`cmp` of any two complete copies of one arm or one rerun (§8); the comparison of run-<arm>.tsv with its rerun stays after `tab`;". Join A step 1 keeps "one arm", since no rerun exists then.
   - In the allowed list of §7, "`cmp` between two complete copies of one arm;" now reads "`cmp` between two complete copies of one arm or one rerun;". The comparison of run-<arm>.tsv with its rerun still comes after `tab`.
   - In §8, "If two complete copies of one arm exist, they are compared with `cmp`. A difference stops the run and is reported." now reads "If two complete copies of one arm or one rerun exist, they are compared with `cmp`. A difference stops the run and is reported. The comparison of run-<arm>.tsv with its rerun stays after `tab`."
3. **The functions the speed fix changes.** In Change 7 §9, under plan §8, "(+337, −54: growth, bins, polish, certify)" now reads "(+337, −54: growth, bins, fit, polish, certify)". `fit` changes in two places: one line is added (`let l = Ell::new(d, x);`), and its call of `bins` is replaced by `bins_with`.
4. **The commit of the run.** With this change on the study branch, the commit that holds Change 7 is no longer its tip.
   - In Change 7 §3, "The tip of study/exclusion-synthetic is the commit that holds Change 7, from the first session to the last." now reads "The tip of study/exclusion-synthetic is the commit that holds Change 8, from the first session to the last."
   - In Change 7 §4, after join A, "on a branch of its own, study/exclusion-join, made from the commit of Change 7." now reads "on a branch of its own, study/exclusion-join, made from the commit that holds Change 8."

   That commit differs from a43ac31 in PLAN.md only.
