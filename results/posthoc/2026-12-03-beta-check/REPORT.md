# REPORT: synthetic check of the negative oxygen exponent

**post hoc: chosen after the second run's output was seen.** This study changes no registered verdict. It runs on synthetic series only. The simulator is a hypothesis, not evidence. Each number below is a frequency under a stated synthetic truth and this repository's generator. None of them says what the real exponent is.

Every number in the tables is copied from `out/TABLES.md`, which `code/tables.py` makes from `out/arm*.tsv`. Plan: `PLAN.md` (predictions written 2026-12-03T22:09:55−05:00, before any study replicate; Change 1 appended at 22:12:58). Written by beta-coder. Checked by beta-theorist against out/TABLES.md and against an independent tabulation (theorist/tab.js, theorist/tab.txt).

## 1. Conditions

- **Code.** The merged code at dc04f51a20ed9fffd57748ec3640d1221e2eec6a. `code/prepare.sh` copies src/main.rs, data.rs and driver.rs byte for byte and adds three lines. In main.rs that is a dispatch line. In driver.rs it is `#[path = "../study.rs"] pub mod study;` after a blank line. The diff is in `out/RUNLOG.md`, and the theorist checked it independently. `code/study.rs` calls the driver's own `calibrate_s2`, `Rec::new` + `data::grid`, `f_band`, `ladders` / `ladder`, `Ladder::check` and `t9`, and re-implements none of them. Every fit is exact (Series.approx false).
- **Generator.** `record_sd` is `record` of main.rs with the SD of ε and of w as arguments. At (0.05, 0.1), seed 1, it returns exactly what `record` returns for all three runs (`beta test`: true, true, true). Run lengths are a 85,043, b 71,170 and c 62,142 rows. ε is AR(1) per 1 h bin, w is the probe fluctuation per 1 h bin, and the probe depths are d = 0.3 / 0.7 / 0.4.
- **S2.** 63,408 rows: Poisson[(F + A_S2·ℓ(t))·(1 + ε)], with ε at SD 0.0057 (a study choice; PLAN §2), F = 76.87937116815307, A_S2 = 76.48772084640001, T_e = 9.637668169384948 and t₀ = 0. S2 is re-calibrated in every replicate; F̂, T̂_e, t̂₀, s, R and the band of F come from that fit.
- **Truths** (PLAN §3; shapes and nuisances to four decimals as printed in the record):
  - T0 is the primary L1 row with β = 0.
  - T2 is the primary L2 row with β = −0.4576264673839577 (PLAN Change 1: the full recorded value, not −0.4576).
  - T0β is T0 with β = −0.4576264673839577.
- **Arms and seeds.** PLAN §4. Replicate r of arm k uses seed k·1,000,000 + r, with draws in the order a, b, c, S2. Arms 1–2 have N = 300 and fit the three ladders at F̂; replicates 0–99 also fit the primary ladder at F− and F+. Arms 3–9 have N = 100 and fit the primary ladder at F̂ only.
- **Conditions of the run** (out/TABLES.md):
  - S2 not converged, so no ladder was made: 1 replicate in each of arms 1, 3, 6, 8 and 9, and 0 in arms 2, 4, 5 and 7.
  - Every replicate of arms 1 and 2 with a converged S2 had a band of F; replicates 0–99 had 100 of 100.
  - No `check` failed in any ladder.
  - Fits not converged (open > 0): arm 1, ladder b: 1. Arm 2: ladder b 1, ladder c 5. Arm 7, primary: 1. Arm 9, primary: 1. 0 elsewhere.
  - Rung L0+β occurred 0 times.
  - L1 not computable: arm 2, ladder c, 2.
  - Third rung not computable: arm 1, ladder b, 1; arm 2, ladder b 1 and ladder c 5.
  - T9 (iv) was not computable in 0 replicates in every arm.
- **Monte Carlo error.**
  - A frequency k/N is given with SE √(p̂(1−p̂)/N). At k = 0 or N it is given with the one-sided 95 % bound 1 − 0.05^(1/N) instead.
  - A mean is given with SD/√n.
  - Denominators are all N of the arm. A replicate with no value does not meet the condition.
- **Commands** (from `code/`): `sh prepare.sh && cargo build --release`, then `sh run.sh`, then `python3 -I tables.py ../out > ../out/TABLES.md`. `run.sh` calls `beta-check beta run <arm> 0 300 <4|12>` for arms 1..9 in order, then reruns replicates 0–19 of every arm.
- **Wall time.** Main run: 2026-12-03T22:11:52−05:00 to 2026-12-04T00:42:41−05:00, i.e. 2 h 30 min 49 s, on a 24-CPU machine shared with another room. The batch walls per arm are 3430.2 s, 3266.5 s, 347.7 s, 342.7 s, 349.1 s, 336.5 s, 341.8 s, 319.2 s and 315.8 s. The rerun of replicates 0–19 took 17 min 45 s.
- **Reproducibility.** Replicates 0–19 of all nine arms, rerun from the same command and binary (sha256 12dc52fe…1800, the same as before the run), are byte-identical to the first run (`out/rerun/compare.txt`, 9 of 9 arms). As PLAN §4 set out, the second run covered 180 of the 1,300 replicates (0–19 of each arm). The full output was not run twice.
- **File hashes (sha256).**
  - study.rs: 29efa2ce…267e.
  - tables.py: 9b753466…909a.
  - TABLES.md: 8086c083…c9c.
  - arm1.tsv … arm9.tsv: ebf39120…1b76, 8787b894…edd, 29eb3b83…b437, b818b864…9966, 1efbc00a…7818, f89d506b…b628, 176e1208…83d0, a6eb5865…1361, 517d5e5b…2fdb.
  - The full hashes are in out/RUNLOG.md and can be recomputed.

OBS = −0.4576264673839577.

## 2. Question 1: β = 0 (arm 1, A0, N = 300)

β̂_a is the β that T9 (iv) reads on the primary ladder at F̂, taken at the reported end. It is absent in 1 replicate (the one with S2 not converged).

β̂_a: n = 299; mean 0.0086 ± 0.0152; SD 0.2635; min −0.7892; max 0.8723. Percentiles:

| 1 % | 5 % | 25 % | 50 % | 75 % | 95 % | 99 % |
|---|---|---|---|---|---|---|
| −0.6589 | −0.4884 | −0.1491 | 0.0128 | 0.1464 | 0.4763 | 0.6383 |

| Statistic | Arm 1 (β = 0) |
|---|---|
| S2 β̂_a ≤ OBS | 17/300 = 5.7 ± 1.3 % |
| S3 abs(β̂_a) ≥ abs(OBS) | 34/300 = 11.3 ± 1.8 % |
| S4 β̂_a < 0 | 144/300 = 48.0 ± 2.9 % |
| S5 (iv) pass / fail / not computable / no ladder | 155/300 = 51.7 ± 2.9 % / 144/300 = 48.0 ± 2.9 % / 0/300 (≤ 1.0 %) / 1/300 = 0.3 ± 0.3 % |
| S6 fall of χ² on run a, L1→L2, ≥ 5.0951 | 4/300 = 1.3 ± 0.7 % |

## 3. Question 2: β = 0, the rungs (arm 1)

| Statistic | Arm 1 (β = 0) |
|---|---|
| S7 L1 earns: primary; cal. b; cal. c | 299/300 = 99.7 ± 0.3 %; 299/300 = 99.7 ± 0.3 %; 299/300 = 99.7 ± 0.3 % |
| S8 L2 earns: primary | 2/300 = 0.7 ± 0.5 % |
| S8 L2 earns: cal. b; cal. c | 2/300 = 0.7 ± 0.5 %; 6/300 = 2.0 ± 0.8 % |
| S9 L2 earns in exactly one secondary | 8/300 = 2.7 ± 0.9 % |
| S9 L2 earns in both secondary | 0/300 = 0.0 % (≤ 1.0 %, one-sided 95 %) |
| S10 β̂_a, β̂_b, β̂_c all < 0 | 31/300 = 10.3 ± 1.8 % |
| S11 whole observed pattern | 0/300 = 0.0 % (≤ 1.0 %, one-sided 95 %) |
| S12 S11 and β̂_a ≤ OBS | 0/300 = 0.0 % (≤ 1.0 %, one-sided 95 %) |

S11 is the conjunction of five conditions: L1 earns in all three ladders, L2 has outcome "no" in the primary ladder, L2 earns in both secondary ladders, and β̂_a, β̂_b and β̂_c are all < 0.

## 4. Question 3: β = OBS (arm 2, B0, N = 300), beside arm 1

β̂_a in arm 2: n = 300; mean −0.4625 ± 0.0179; SD 0.3095; min −1.8297; max 0.4930. Percentiles:

| 1 % | 5 % | 25 % | 50 % | 75 % | 95 % | 99 % |
|---|---|---|---|---|---|---|
| −1.1515 | −0.9669 | −0.6395 | −0.4430 | −0.2963 | 0.0373 | 0.2546 |

| Statistic | Arm 1 (β = 0) | Arm 2 (β = OBS) |
|---|---|---|
| S2 β̂_a ≤ OBS | 17/300 = 5.7 ± 1.3 % | 141/300 = 47.0 ± 2.9 % |
| S3 abs(β̂_a) ≥ abs(OBS) | 34/300 = 11.3 ± 1.8 % | 142/300 = 47.3 ± 2.9 % |
| S4 β̂_a < 0 | 144/300 = 48.0 ± 2.9 % | 279/300 = 93.0 ± 1.5 % |
| S5 (iv) pass | 155/300 = 51.7 ± 2.9 % | 21/300 = 7.0 ± 1.5 % |
| S5 (iv) fail | 144/300 = 48.0 ± 2.9 % | 279/300 = 93.0 ± 1.5 % |
| S5 (iv) not computable | 0/300 (≤ 1.0 %) | 0/300 (≤ 1.0 %) |
| S6 fall on run a ≥ 5.0951 | 4/300 = 1.3 ± 0.7 % | 71/300 = 23.7 ± 2.5 % |
| S7 L1 earns: primary; b; c | 99.7; 99.7; 99.7 % (299/300 each) | 300/300; 300/300; 298/300 = 99.3 ± 0.5 % |
| S8 L2 earns: primary | 2/300 = 0.7 ± 0.5 % | 108/300 = 36.0 ± 2.8 % |
| S8 L2 earns: cal. b | 2/300 = 0.7 ± 0.5 % | 128/300 = 42.7 ± 2.9 % |
| S8 L2 earns: cal. c | 6/300 = 2.0 ± 0.8 % | 112/300 = 37.3 ± 2.8 % |
| S9 exactly one secondary | 8/300 = 2.7 ± 0.9 % | 102/300 = 34.0 ± 2.7 % |
| S9 both secondary | 0/300 (≤ 1.0 %) | 69/300 = 23.0 ± 2.4 % |
| S10 all three β̂ < 0 | 31/300 = 10.3 ± 1.8 % | 238/300 = 79.3 ± 2.3 % |
| S11 whole observed pattern | 0/300 (≤ 1.0 %) | 22/300 = 7.3 ± 1.5 % |
| S12 S11 and β̂_a ≤ OBS | 0/300 (≤ 1.0 %) | 15/300 = 5.0 ± 1.3 % |

Ratios of arm 2 to arm 1:

| Statistic | Ratio | Arm 2 | Arm 1 |
|---|---|---|---|
| S2 | 8.29 | 141/300 | 17/300 |
| S6 | 17.75 | 71/300 | 4/300 |
| S11 | not formed: arm 1 count is 0 (≤ 1.0 %, one-sided 95 %) | 22/300 | 0/300 |

A ratio of two frequencies is not a probability that either truth holds.

## 5. Question 4: sensitivity

Primary ladder at F̂. Arms 3–9 have N = 100. Every arm has a cell-run ε SD of 0.05 and a w SD of 0.1 unless the row says otherwise. Each frequency is k/N with its SE, or with the one-sided 95 % bound at k = 0, copied from out/TABLES.md.

| Arm | Truth, change | SD β̂_a | median β̂_a | S2 ≤ OBS | S3 abs ≥ abs(OBS) | S4 < 0 | S5 (iv) fail | S6 | S8 primary |
|---|---|---|---|---|---|---|---|---|---|
| 1 A0 | T0 | 0.2635 | 0.0128 | 17/300 = 5.7 ± 1.3 % | 34/300 = 11.3 ± 1.8 % | 144/300 = 48.0 ± 2.9 % | 144/300 = 48.0 ± 2.9 % | 4/300 = 1.3 ± 0.7 % | 2/300 = 0.7 ± 0.5 % |
| 2 B0 | T2 | 0.3095 | −0.4430 | 141/300 = 47.0 ± 2.9 % | 142/300 = 47.3 ± 2.9 % | 279/300 = 93.0 ± 1.5 % | 279/300 = 93.0 ± 1.5 % | 71/300 = 23.7 ± 2.5 % | 108/300 = 36.0 ± 2.8 % |
| 3 B1 | T0β | 0.2424 | −0.4517 | 48/100 = 48.0 ± 5.0 % | 48/100 = 48.0 ± 5.0 % | 93/100 = 93.0 ± 2.6 % | 93/100 = 93.0 ± 2.6 % | 31/100 = 31.0 ± 4.6 % | 40/100 = 40.0 ± 4.9 % |
| 4 A-s02 | T0, ε SD 0.02 | 0.0994 | 0.0034 | 0/100 (≤ 3.0 %) | 0/100 (≤ 3.0 %) | 48/100 = 48.0 ± 5.0 % | 48/100 = 48.0 ± 5.0 % | 0/100 (≤ 3.0 %) | 0/100 (≤ 3.0 %) |
| 5 A-s08 | T0, ε SD 0.08 | 0.3786 | 0.0156 | 9/100 = 9.0 ± 2.9 % | 21/100 = 21.0 ± 4.1 % | 47/100 = 47.0 ± 5.0 % | 47/100 = 47.0 ± 5.0 % | 9/100 = 9.0 ± 2.9 % | 1/100 = 1.0 ± 1.0 % |
| 6 A-o03 | T0, w SD 0.03 | 0.8810 | −0.0811 | 28/100 = 28.0 ± 4.5 % | 52/100 = 52.0 ± 5.0 % | 54/100 = 54.0 ± 5.0 % | 56/100 = 56.0 ± 5.0 % | 2/100 = 2.0 ± 1.4 % | 1/100 = 1.0 ± 1.0 % |
| 7 A-o00 | T0, w SD 0 | 1.6997 | 0.1751 | 34/100 = 34.0 ± 4.7 % | 79/100 = 79.0 ± 4.1 % | 45/100 = 45.0 ± 5.0 % | 61/100 = 61.0 ± 4.9 % | 3/100 = 3.0 ± 1.7 % | 2/100 = 2.0 ± 1.4 % |
| 8 B-o03 | T2, w SD 0.03 | 1.1592 | −0.6573 | 55/100 = 55.0 ± 5.0 % | 69/100 = 69.0 ± 4.6 % | 73/100 = 73.0 ± 4.4 % | 77/100 = 77.0 ± 4.2 % | 7/100 = 7.0 ± 2.6 % | 20/100 = 20.0 ± 4.0 % |
| 9 B-o00 | T2, w SD 0 | 2.0329 | −0.5404 | 50/100 = 50.0 ± 5.0 % | 82/100 = 82.0 ± 3.8 % | 59/100 = 59.0 ± 4.9 % | 73/100 = 73.0 ± 4.4 % | 3/100 = 3.0 ± 1.7 % | 6/100 = 6.0 ± 2.4 % |

**Band of F** (arms 1 and 2):

- SD of F̂ over 300: 1.7945 cps (arm 1) and 1.6113 cps (arm 2).
- Band row taken: arm 1, row 0.005 187/300 and row 0.01 113/300. Arm 2, row 0.005 186/300, row 0.01 113/300 and row 0.02 1/300.
- All 100 of replicates 0–99 had a band, in both arms.

| Replicates 0–99 | Arm 1 | Arm 2 |
|---|---|---|
| S13 β̂ < 0 at F̂ | 39/100 = 39.0 ± 4.9 % | 88/100 = 88.0 ± 3.2 % |
| S13 β̂ < 0 at F− | 41/100 = 41.0 ± 4.9 % | 92/100 = 92.0 ± 2.7 % |
| S13 β̂ < 0 at F+ | 33/100 = 33.0 ± 4.7 % | 89/100 = 89.0 ± 3.1 % |
| S13 β̂ < 0 at all three (as in the record) | 25/100 = 25.0 ± 4.3 % | 81/100 = 81.0 ± 3.9 % |
| S14 β̂(F+) − β̂(F−), all: mean ± SE; SD | 0.0737 ± 0.0239; 0.2391 | −0.0627 ± 0.0266; 0.2659 |
| S14 ≤ −0.7474, all | 0/100 (≤ 3.0 %) | 0/100 (≤ 3.0 %) |
| S14, row 0.01 alone: n; mean ± SE; SD | 35; 0.1876 ± 0.0561; 0.3318 | 35; −0.1178 ± 0.0451; 0.2669 |
| S14 ≤ −0.7474, row 0.01 | 0/35 (≤ 8.2 %) | 0/35 (≤ 8.2 %) |

The record's difference is −0.7474 (row 0.01). No replicate under either truth reached it. In row 0.01 the synthetic means are 0.1876 (β = 0) and −0.1178 (β = OBS). As PLAN §7 asked, this is said plainly: under either truth, the generator does not reproduce how far the real β̂ moved between F− and F+.

**Collinearity of the synthetic probe.** This is corr(u_i, u_i·z_i) over the kept 1 h bins, shown as median (10–90 %). It is the theorist's reading of "correlation of N with N·z". The spec does not record a definition, so these numbers may not be comparable with the spec's 0.5 / 0.9 / 0 for the real runs a / b / c.

| Arm | a | b | c |
|---|---|---|---|
| 1 | 0.229 (−0.041 to 0.421) | 0.241 (0.026 to 0.396) | 0.110 (−0.268 to 0.450) |
| 2 | 0.196 (−0.089 to 0.383) | 0.223 (0.005 to 0.380) | 0.073 (−0.335 to 0.393) |
| 3 | 0.199 (−0.090 to 0.422) | 0.210 (0.019 to 0.363) | 0.123 (−0.344 to 0.443) |
| 4 | 0.210 (−0.055 to 0.399) | 0.233 (0.064 to 0.373) | 0.143 (−0.301 to 0.371) |
| 5 | 0.199 (−0.090 to 0.414) | 0.265 (0.050 to 0.392) | 0.109 (−0.214 to 0.433) |
| 6 | 0.326 (0.213 to 0.405) | 0.258 (0.200 to 0.311) | 0.089 (−0.032 to 0.226) |
| 7 | 0.343 (constant) | 0.257 (constant) | 0.125 (constant) |
| 8 | 0.321 (0.203 to 0.426) | 0.251 (0.189 to 0.294) | 0.111 (−0.065 to 0.246) |
| 9 | 0.334 (constant) | 0.247 (constant) | 0.116 (constant) |

With w at SD 0 the probe is a function of the truth alone, so the number is the same in every replicate. Under this definition the synthetic run b stays near 0.25 even at w = 0, against 0.9 quoted for the real run b. Either the definitions differ or the synthetic probe shape (depth 0.7) is not the real one; the study cannot tell which.

## 6. Predictions beside outcomes (PLAN §7; the range is the planned one)

| # | Statistic | Planned range | Outcome | |
|---|---|---|---|---|
| P1 | Arm 1 SD; median β̂_a | 0.22–0.36; −0.06–0.06 | 0.2635; 0.0128 | in range |
| P2 | Arm 1 S2 | 2–9 % | 5.7 % | in range |
| P3 | Arm 1 S3 | 4–16 % | 11.3 % | in range |
| P4 | Arm 1 S4 | 42–58 % | 48.0 % | in range |
| P5 | Arm 1 (iv) fail; not computable | 35–58 %; 0–15 % | 48.0 %; 0.0 % | in range |
| P6 | Arm 1 S6 | 0.5–6 % | 1.3 % | in range |
| P7 | Arm 1 S7, each ladder | ≥ 98 % | 99.7 %, 99.7 %, 99.7 % | in range |
| P8 | Arm 1 S8 primary; b; c | 0–3; 0–4; 0–5 % | 0.7; 0.7; 2.0 % | in range |
| P9 | Arm 1 S9 one; both | 1–7 %; 0–1 % | 2.7 %; 0.0 % | in range |
| P10 | Arm 1 S10 | 8–18 % | 10.3 % | in range |
| P11 | Arm 1 S11; S12 | 0–2 of 300; 0 of 300 | 0; 0 | in range |
| P12 | Arm 2 SD; median | 0.24–0.40; −0.53 to −0.39 | 0.3095; −0.4430 | in range |
| P13 | Arm 2 S2 | 42–58 % | 47.0 % | in range |
| P14 | Arm 2 S3 | 43–60 % | 47.3 % | in range |
| P15 | Arm 2 S4 | 88–98 % | 93.0 % | in range |
| P16 | Arm 2 (iv) fail; not computable | 75–98 %; 0–15 % | 93.0 %; 0.0 % | in range |
| P17 | Arm 2 S6 | 16–36 % | 23.7 % | in range |
| P18 | Arm 2 S8 primary; b; c | 28–55; 30–58; 22–50 % | 36.0; 42.7; 37.3 % | in range |
| P19 | Arm 2 S9 one; both | 26–48 %; 12–33 % | 34.0 %; 23.0 % | in range |
| P20 | Arm 2 S10 | 74–91 % | 79.3 % | in range |
| P21 | Arm 2 S11; S12 | 3–11 %; 1–7 % | 7.3 %; 5.0 % | in range |
| P22 | Ratio S2 | 5–25 | 8.29 | in range |
| P23 | S11 counts arm 1; arm 2 | 0–2; 9–33 of 300 | 0; 22 | in range |
| P24 | Arm 3: SD; S2; S3; S8 | 0.21–0.36; 37–61; 37–62; 30–62 % | 0.2424; 48; 48; 40 % | in range |
| P25 | Arm 4: SD; S2; S3; S8 | 0.08–0.15; 0–2; 0–2; 0–2 of 100 | 0.0994; 0; 0; 0 | in range |
| P26 | Arm 5: SD; S2; S3; S8 | 0.33–0.58; 5–22; 14–38; 0–10 % | 0.3786; 9; 21; 1 % | in range |
| P27 | Arm 6: SD; S2; S3; S8 | 0.6–1.3; 16–40; 38–68; 0–5 % | 0.8810; 28; 52; 1 % | in range |
| P28 | Arm 7: SD; S2; S3; S8 | 1.0–3.5; 26–53; 60–92; 0–5 % | 1.6997; 34; 79; 2 % | in range |
| P29 | Arm 8: SD; S2; S3; S8 | 0.6–1.4; 36–63; 48–80; 3–24 % | 1.1592; 55; 69; 20 % | in range |
| P30 | Arm 9: SD; S2; S3; S8 | 1.0–3.5; 36–65; 62–93; 0–16 % | 2.0329; 50; 82; 6 % | in range |
| P31 | SD of F̂ | 1.5–6 cps | 1.7945 (arm 1); 1.6113 (arm 2) | in range |
| P32 | Row 0.01; row ≥ 0.02 | 25–75 %; 0–2 % | 37.7 % and 37.7 %; 0.0 % (arm 1), 0.3 % (arm 2) | in range |
| P33 | S13 arm 1; arm 2 | 30–55 %; 75–97 % | all three negative: 25.0 %; 81.0 % | **arm 1 outside** (below the range); arm 2 in range |
| P34 | S14 arm 1 mean; ≤ −0.7474 | −0.20–0.20; 0–6 % | 0.0737; 0.0 % | in range |
| P35 | S14 arm 2 mean; ≤ −0.7474 | −0.45 to −0.05; 0–25 % | −0.0627; 0.0 % | in range |

On P33: S13 in PLAN §6 is the joint event, β̂ negative at F̂, at F− and at F+ in the same replicate. That is the reading used here, and the theorist confirms it is the plan's. On it the prediction failed for arm 1: 25/100 against a planned 30–55 %.

Prediction outcomes: 34 of 35 in range; P33 failed in its arm-1 part.

## 7. What the study cannot say

- Nothing about the real exponent. Each frequency describes one synthetic truth under this generator. S11 (the whole observed pattern) occurred in 0 of 300 replicates at β = 0 and 22 of 300 at β = OBS. That is a statement about these two generators, not about which truth holds. A ratio of frequencies is not a probability.
- Nothing about the real probe. Its columns were not available. The scatter of β̂_a is set mostly by one synthetic choice, the SD of w: arms 1, 6 and 7 give SD 0.2635, 0.8810 and 1.6997 at w = 0.1, 0.03 and 0. At w = 0.03 and 0, a β̂_a at or below OBS occurs under β = 0 in 28/100 and 34/100 replicates, against 17/300 at w = 0.1. Where the real probe lies in this bracket is not known. The collinearity number of this study does not reproduce the spec's 0.9 for run b under any arm, and the definitions may differ.
- The three ladders (S7–S12) and the band of F were run only with w at SD 0.1; arms 6–9 fit the primary ladder alone. With w at 0.03 and at 0 the two truths come closer on every statistic the study has there. S2 is 28/100 against 55/100 at w = 0.03, and 34/100 against 50/100 at w = 0. S8 primary under β = OBS is 20/100 and 6/100, against 108/300 at w = 0.1. The contrast between the truths in §4 is therefore a statement at w = 0.1, and it is not known for a less independent probe.
- The generator has the model exactly true. The real held-out χ² values are several times what noise at s = 0.05 gives, so the real misfit is structured, and the frequencies of "earns its place" do not carry over to the real runs, in either direction.
- The generator does not reproduce how the real β̂ moved with F: −0.7474 between F− and F+ in the record, against means of 0.1876 (β = 0) and −0.1178 (β = OBS) in row 0.01, with no replicate reaching −0.7474.
- The truths are fitted values of the same run whose outcome is compared, read to four decimals (β to full precision, Change 1). This is a post hoc self-consistency check, not a test. It changes no registered verdict.
- S2 is generated with a 0.57 % systematic, a study choice. The registered 5 % does not reproduce the real S2's residual scatter (PLAN §2).
