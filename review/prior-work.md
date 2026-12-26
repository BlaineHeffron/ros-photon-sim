# Prior work on kinetic models of ROS-driven ultraweak photon emission

Status: initial review, written 2026-12-01/02 for ros-photon-sim. It covers quantitative and kinetic prior work only; the broader field (function, coherence, diagnostics) is outside scope.

How to read this document:

- Claim tags such as (C07) point to rows in [evidence/claim-ledger.csv](../evidence/claim-ledger.csv). Each row gives the claim's label (established, supported, contested, speculative or unsupported), the source key, where in the source it was found, and how much of that source was read.
- Citation keys in square brackets resolve in [references/references.bib](../references/references.bib). Local copies, and the reasons for any that are missing, are listed in [papers/index.csv](../papers/index.csv).
- Where a statement rests only on an abstract, the sentence says "(abstract only)". Sources were read through text extracted from PDF, JATS XML or HTML. Numbers were copied from that extracted text, so a few table values could carry extraction errors; the ledger marks where this matters.
- Labels used for claims about what a paper says or does: "established" means confirmed in that paper's full text or named sections; "supported" means the paper reports it but it rests on one study, one review or the authors' own inference.
- Search method, queries, counts and limits are in [evidence/search-log.md](../evidence/search-log.md).

## 1. From ROS to photons: chemistry and what is known quantitatively

### 1.1 Reactions and emitters

The accepted route from oxidative chemistry to visible and near-infrared photons runs through two families of high-energy intermediates. When two peroxyl radicals (ROO•) recombine, they form a linear tetroxide that can decompose by the Russell mechanism. Cyclic 1,2-dioxetanes are the second family. Both decompose to an electronically excited triplet carbonyl (³R=O*) or to singlet oxygen (¹O₂). In the presence of O₂, triplet carbonyls can also hand their energy to oxygen and so form ¹O₂ [Pospisil2019; Fedorova2006; Romodin2021] (C01). Enzymatic routes exist as well. In a cell-free system, horseradish peroxidase oxidation of isobutyraldehyde made triplet acetone, which transferred its energy to O₂. The ¹O₂ product was identified by its 1270 nm emission and by ¹⁸O-labelled trapping [Mano2014] (C06).

The emission bands assigned to these species are well separated (C02):

| Emitter | Band | Sources |
|---|---|---|
| Triplet carbonyls | near UVA to blue-green, 350–550 nm | [Pospisil2019; Mould2024] |
| Carbonyl emission (in vitro) | 400–500 nm, flat maxima at 420–450 nm | [Fedorova2006] |
| ¹O₂ dimol (two-molecule) | 634 and 703 nm | [Romodin2021; Sasak2024; Mould2024] |
| ¹O₂ monomol | 1270 nm | [Pospisil2019; Mano2014; Fedorova2006] |

Brash and Gonçalves' review gives slightly different ranges: 375–455 nm for carbonyl triplets and 500–560 nm for products of radical–radical reactions [Brash2023].

Emitter assignment in intact cells and tissue is mostly indirect: it comes from edge filters and quenchers, not from resolved spectra (C10).

- **Human myeloma cells.** In U266 cells treated with H₂O₂, most of the emission fell in the blue-green region, and the red part was almost fully suppressed by the ¹O₂ scavenger histidine [Rac2015].
- **Porcine skin.** With topical Fenton reagent, emission through a 340–540 nm filter indicated a substantial triplet-carbonyl contribution, and a ¹O₂ scavenger suppressed the emission [Prasad2018].
- **Chlamydomonas.** Linoleic-acid-induced emission peaked at 680 nm, which the authors assigned to chlorophyll [Prasad2011].
- **Plants, conflicting result.** Havaux and Ksas report that spontaneous chemiluminescence from leaves and roots occurs only in the red/far-red, and that its spectrum is independent of chlorophyll [Havaux2022].

The identity of the terminal emitter in pigmented tissue is therefore contested.

The older organ and organelle work also assigned emission bands, but these papers were read as abstracts only:

- **Oxygenated hepatocytes.** Emission came after a 20–40 min lag, with bands at 460, 560 and 640 nm, attributed mainly to ¹O₂ [Cadenas1981hep] (abstract only) (C11).
- **Brain and liver homogenates.** Oxygenation gave five bands between 420 and 640 nm [Cadenas1981brain] (abstract only).

### 1.2 Yields and rate constants

The numbers available are few, come from cell-free chemistry, and span many orders of magnitude (C03, C04, C05):

- **Peroxyl radical recombination.** It is reported to give 3–14 % ¹O₂, with triplet carbonyl formation lower by 3–4 orders of magnitude [Pospisil2019, §3.3, citing its ref. 120]. Fedorova et al. give a ¹O₂ yield that "averages about 0.1" for disproportionation of primary and secondary peroxy radicals. For primary peroxy radicals, which also react by the Russell mechanism, they give about 0.1 for ¹O₂ and 10⁻³ for carbonyls, "similar to those exhibited by a self reaction of the secondary peroxy radicals". For dioxetane thermolysis they give T₁ and S₁ excitation yields of 0.1–0.2 and 10⁻⁴–10⁻³ [Fedorova2006, §3.1].
- **Overall chemiluminescence quantum yield.** The Russian-school review gives it as "only 10⁻⁸" for free-radical reactions [Romodin2021, citing its ref. 80]. In perfused rat liver the emitted light was about 10⁻¹⁴ of the peroxide consumed [Boveris1980] (abstract only). For methylbenzene oxidation the overall chemiluminescence yield was measured as 10⁻¹⁰ [Fedorova2006, §3.1]. These figures use different denominators and should not be compared directly.
- **Rate constants.** A rate constant used for peroxyl-radical recombination in chemiluminescence assays is k₆ = 4.0×10⁴ M⁻¹ s⁻¹ for cumene at 60 °C [Fedorova2006, §4]. It is substrate- and temperature-specific.
- **What is missing.** No rate constant for any of these steps measured inside cells was found in the sources read.

### 1.3 Fenton chemistry

Fenton reagent (Fe²⁺ + H₂O₂) produces light with or without cells. In yeast suspensions, emission rose with reagent concentration over 50 nM–0.5 mM FeSO₄ and 25 µM–25 mM H₂O₂ [Vahalova2021]. The same reaction in water also emits [Bereta2021; Vahalova2021] (C07).

Whether ¹O₂ is the emitter in Fenton systems is contested:

- **For ¹O₂.** Shimizu et al. infer ¹O₂ formation, even under anaerobic conditions, from a uric-acid oxidation product (parabanic acid) whose formation is suppressed by ¹O₂ quenchers [Shimizu2025]. Ivanova et al.'s kinetic scheme makes ¹O₂ (as a dimer in the red) the final emitter [Ivanova2012].
- **Against.** Sasak et al., in an Fe²⁺-EGTA-H₂O₂ system read by a luminometer at 380–630 nm, found that ¹O₂ decay "did not significantly affect the UPE". They also could not exclude a 634 nm contribution [Sasak2024].

### 1.4 Oxygen dependence

Every study read that removed oxygen saw emission fall (C08):

- **Chlamydomonas.** Enzymatic O₂ removal suppressed linoleic-acid-induced emission [Prasad2011].
- **Wounded leaves.** Wounded *Spathiphyllum* leaves under N₂ rose by about 8 cps (in 2 of 3 trials), against 79–126 cps above basal in air [Oros2018].
- **Perfused liver.** Emission was described as oxygen dependent [Boveris1980] (abstract only).
- **Yeast.** Vahalová et al. cite Quickenden et al. as finding *S. cerevisiae* emission "close to background" under nitrogen instead of air [Vahalova2021, citing its ref. 24]. This is a secondary citation; the primary paper was not read.

None of the sources read reports emission as a function of graded O₂ partial pressure in cells. The shape of the oxygen dependence (first order, saturating, or with a threshold) is therefore not constrained by the literature found here (C09).

### 1.5 Mitochondrial preparations

Bovine-heart submitochondrial particles supplemented with organic hydroperoxides emitted up to about 1500 counts/s. In that preparation [Cadenas1980smp] (abstract only) (C12):

- antimycin and rotenone increased emission by 50–60 %;
- cyanide inhibited it;
- superoxide dismutase inhibited it by 50–60 %;
- ¹O₂ quenchers changed it.

This is a hydroperoxide-driven system, not spontaneous emission from respiring mitochondria. A later yeast study, also abstract only, reported more intense visible emission from a respiratory-deficient mutant than from normal yeast, which the authors attributed to higher superoxide [Quickenden1991] (C37). That attribution is their interpretation, not a measurement.

## 2. Existing quantitative models

### 2.1 Crogman et al. 2026: the closest prior model

Source: Crogman et al., *Biophysica* 6:87 [Crogman2026], and its code archive v1.0.0 [CrogmanCode2026]. The paper was read in full, except the long parameter table in Appendix A.3 (skimmed) and the reference list. In the archive, the README, METHODS_NOTE, DATA_DICTIONARY, input CSV and run metadata were read, and the main script was inspected.

**What the model is.** A chain of coupled equations: pathogen burden → immune activation → signalling ROS (Rs) → emission-relevant oxidative pool (Re) → chemiexcitation-capable intermediate (Cⱼ) → excited-state population (density matrix ρⱼ) → intrinsic photon rate I(t). A detector-forward model, Eq. 43, adds collection efficiency, transmission, quantum efficiency and background [Crogman2026, §2.1.1, §2.1.12–2.1.13] (C13). Chemiexcitation is treated as incoherent Lindblad pumping. The authors state that the quantum description "refers to the discrete electronic states of the emitters, not to long-lived macroscopic coherence" (§2.1.14).

**What it takes as input.** Oxidative fold changes from published clinical assays:

- Leukocyte ImmunoTest scores (PMA-stimulated, luminol-enhanced chemiluminescence of neutrophils) from Veenith et al.: medians 153, 1378 and 2120 for healthy, severe COVID-19 and sepsis. These give folds of 1.00, 9.01 and 13.86.
- Further scenario folds of 1.58, 5.29 and 0.384 (§2.2.4, §3.1, Table 1).

The authors state these "constrained only the upstream infection–immune–ROS subsystem". They were not treated as measurements of chemiexcitation yield, excited-state lifetime, radiative yield, quenching, absolute photon flux or detector efficiency (§2.2.4). Downstream parameters were given "physically admissible ranges" and sampled by Latin hypercube (5000 realisations per mapping) and by Sobol analysis (§2.2.3, §2.2.6).

**What it was compared against.** One measurement: the residual PMA-induced emission after the NADPH-oxidase inhibitor DPI in differentiated HL-60 cells [Burgos2017], represented as a ratio interval of 0.40–0.50 (C14). The residual oxidative drive under DPI was not measured. It was inferred within the model from that same emission ratio. Inverting the ratio gives a residual drive of 0.502 under the high-gain mapping and 0.019 under the saturating mapping (§3.7). The authors call the agreement "pathway-level consistency rather than model confirmation or independent validation" (§2.2.8, §3.7, Appendix A.6).

No time-resolved photon-count series was fitted. The spectral predictions were not calibrated, because "wavelength-resolved UPE measurements were not available for direct calibration" (§3.9) (C16).

**What the authors say it does not establish** (C15):

- It "does not establish a universal ROS-to-UPE transfer function or a clinically validated diagnostic relationship" (§2.1.14).
- Two admissible mappings turn the same inputs into 42.21- and 89.02-fold rises in peak emission (high-gain), or 1.445- and 1.450-fold rises (saturating) (§3.3).
- With ROS held fixed, the 95 % interval of peak emission from downstream uncertainty alone spans a factor of 221 under the high-gain mapping and about 10 (10.4) under the saturating mapping (§3.6, Table 6).
- Disease ordering is "inherited from the oxidative inputs" (§3.2).
- Individual microscopic rate constants "should not be interpreted as experimentally identified values" (§2.2.9).
- Spectral centroids are "hypothesis-generating model outputs" (§3.9).
- Validation would need ROS, emission-relevant intermediates, time-resolved UPE and spectra measured in the same preparation (§4).

**What the archive contains** (C17, C18):

- *Files.* One analysis script (639 lines) and a legacy MCMC script (206 lines) "retained for provenance only", for 845 lines in total. Also an input table of literature constraints, archived results and figures.
- *Licence.* The LICENSE file is MIT, while the Zenodo record lists CC-BY-4.0.
- *How the archived script differs from the paper.*
  - Signalling ROS is a prescribed pulse, fold × (1 − e^(−t/rise))·e^(−t/decay), in the functions disease_ros and pma_ros.
  - Re and Cⱼ are stepped with a fixed-step predictor–corrector (Heun) scheme.
  - The excited-state occupancy is the algebraic form ξ/(1+ξ), the quasi-steady state of the excited-state population equation in §2.1.9 and §2.1.13.
  - The adaptive solver (solve_ivp) is used only for the separate microscopic two-state sensitivity case.
- *Not found by text search.* A search of the script for pathogen, immune, logistic or Hill terms found no implementation of the pathogen and immune equations of §2.1.13. Appendix A.2, by contrast, describes the "complete model" solved with adaptive integration. We did not run the code, so this rests on reading and searching it, not on execution.
- *Detector model.* The archived detector response is a piecewise-linear curve through 300–650 nm and zero above 650 nm.
- *Data inputs.* No function in the script reads measured photon counts.

**The follow-up archive** [CrogmanCode2026b] (doi:10.5281/zenodo.23138979, v1.0.0) holds a manuscript (.docx) and README scaffolds. Its src/README states that the "manuscript does not itself contain a complete executable source-code archive" (C19). The manuscript itself was not read for this review.

**How ros-photon-sim must differ to be new.** It would need to do things Crogman et al. did not:

1. take inputs that are measured in the same preparation as the photons (O₂, cell density, antioxidant dose, metabolic state);
2. fit or test against time-resolved photon-count series;
3. state predictions before fitting, and keep held-out data separate.

Crogman et al. concern infection and leukocyte ROS. The planned model concerns cell-culture metabolism.

### 2.2 Chemiluminescence and lipid-peroxidation kinetics

**Cell-free kinetic models with a light output exist** (C20):

- Naumov et al. built a 12-reaction model (COPASI) of chemiluminescence from AIBN-initiated ethylbenzene oxidation with antioxidants. The authors report that the shape of the computed kinetic curves "corresponds to the shape of the experimental curves" in two figures; this is a qualitative shape comparison, and no quantitative fit is reported. Its rate constants were varied "up to two orders of magnitude" during modelling [Naumov2023].
- Ivanova et al. give a Fenton-reaction scheme with literature rate constants in which ¹O₂ is the final emitter [Ivanova2012].
- Watanabe and Inaba wrote simultaneous rate equations for oscillatory low-level chemiluminescence from NADH oxidation by peroxidase [Watanabe1993] (abstract only).

**Lipid-peroxidation kinetic models without a stated light output also exist**, both read as abstracts only:

- Salvador et al. simulated in-vitro lipid peroxidation with α-tocopherol and ascorbate in heterogeneous systems [Salvador1995].
- Antunes et al. built an integrative model of lipid hydroperoxide metabolism in the mitochondrial inner membrane. It identifies the perhydroxyl radical as the main initiator (flux about 10⁻⁷ M s⁻¹) and gives a kinetic chain length of about 10 under vitamin E [Antunes1996].

Neither abstract mentions a chemiluminescence output.

**The Russian-language chemiluminescence-kinetics literature** could be reached here only through English-language secondary sources and abstracts (C21):

- Fe²⁺-induced lipid peroxidation in liposomes shows a fast flash, a latent period, a slow flash and a later stationary emission. The stationary phase has a red spectrum (λ > 590 nm), against a 540 nm maximum for the slow flash, and is "not directly related to LPO" [Sharov1996] (abstract only).
- Romodin's review describes Fe²⁺-induced chemiluminescence in "model systems containing lipids (liposomes and mitochondria)". It cites a 1973 study (Vladimirov, Gutenev and Kuznecov, *Biofizika* 18(6)) that combined such chemiluminescence with O₂ consumption, Fe²⁺ oxidation and mathematical modelling to identify rate constants of the lipid-oxidation cascade [Romodin2021, citing its refs. 108–110]. The same review describes Vladimirov's chemiluminescence measurements in mitochondrial suspensions [Romodin2021, citing its refs. 7–9]. Whether the 1973 model was built for liposomes or for mitochondria is unknown here, because that paper was not obtained or read.
- Vladimirov et al. describe comparing chemiluminescence kinetic curves, enhanced by the coumarin C-525, with simulated kinetic functions, and applying the method to lipid peroxidation "in biological and phospholipid membranes" [Vladimirov2011] (abstract only). C-525 is reported to raise intensity more than 2000-fold at 4 µM "without affecting the reaction kinetics" [Romodin2022, citing its ref. 62]. The same review warns that C-525 can act as an antioxidant [Romodin2022].

This body of work is the strongest precedent for matching kinetic schemes to light-emission time courses. In the sources reached here, the emission is induced by Fe²⁺ (not spontaneous), the preparations are liposomes, isolated membranes and mitochondrial suspensions, and the later work enhances the signal with an activator. None of these sources describes the approach applied to intact cells with state variables measured alongside the light.

### 2.3 Kinetic models of probe-enhanced chemiluminescence from phagocytes

Tikhonova et al. measured luminol-dependent chemiluminescence from whole blood (stimulated with opsonised zymosan) and isolated granulocytes (stimulated with phorbol ester), varying glucose and ionomycin. They calculated kinetic parameters from the chemiluminescence curves and used "mathematical modeling" to interpret NADPH-oxidase activation [Tikhonova2020] (abstract only) (C55). This is a model set against time-resolved light from living cells under interventions. It differs from the target of this project in two ways: the light is luminol-amplified, not intrinsic emission, and the abstract does not say whether the model outputs light intensity. The same group's 2018, 2024 and 2025 abstracts describe kinetic parameters and statistical analysis, with no mathematical model mentioned; no earlier model paper by the group was found (search log §3).

This class of work matters here because Crogman et al.'s inputs are also luminol-enhanced neutrophil chemiluminescence scores (§2.1).

### 2.4 Mitochondrial and whole-cell ROS models (possible upstream modules)

**Mitochondrial ROS models** are well developed (C22, C23, C24):

| Model | System | Sites and inputs | Data |
|---|---|---|---|
| [Gauthier2013] | cardiac | complexes I and III, plus scavenging | guinea-pig and rat cardiac mitochondria |
| [Kembro2013] | two-compartment energetic–redox model | complexes I and II; FCCP, auranofin | six guinea-pig heart mitochondria data sets |
| [Bazil2016] | updated Beard oxidative phosphorylation model | complexes I and III; ATP demand (apyrase), FCCP | rat heart mitochondria |
| [Selivanov2011] | respiratory chain | forward and reverse flux at complexes I and III; rotenone | rat brain mitochondria |
| [Markevich2015] | whole chain | complexes I and III; Qi, Qo and cytochrome oxidase inhibitors | literature data |
| [Duong2021] | thermodynamically consistent model | complexes I–III; substrates, rotenone, O₂ | guinea-pig heart mitochondria |

The reviews by Mazat et al. and Chenna et al. compare these models [Mazat2019; Chenna2022]. Chenna et al. list code locations for several of them [Chenna2022]. None of the models read has a photon or chemiluminescence output.

**Whole-cell H₂O₂ models** also exist, and neither has a light output (C25):

- Adimora et al. model a three-compartment Jurkat-cell network (24 species, 28 parameters) fitted to H₂O₂ consumption [Adimora2010].
- Lim et al. reduce a HeLa redox model to a single analytic equation for H₂O₂, with diffusion length and time scales of about 1 µm and 1 ms [Lim2015] (abstract only).

### 2.5 Phenomenological descriptions of emission time courses

These fit curves to emission without any ROS chemistry (C26):

- Pónya and Somfalvi-Tóth describe sunflower-leaf emission as Y(n) = I₀·e^(m(n−1)) with m = 0.5298 − 0.102·ln I₀. They also note one group in which the slope "cannot be described as an exponential decay" [Ponya2022].
- Oros and Alves fit double-exponential and hyperbolic decay functions to leaf emission; AIC, BIC and F-tests preferred the double exponential for the initial decay data [Oros2018].
- Alvermann et al. discuss hyperbolic, logistic and Lamb-type rate laws for biophoton and delayed-luminescence data. The stored copy is the arXiv preprint (v1, 2014), not the journal version [Alvermann2015].

A recent review of mitochondrial UPE builds a thermodynamic energy budget for the yeast respiratory chain. Its largest single-step transition is cytochrome c→O₂ at 0.57 eV, about 2180 nm, which bounds photon energy, not yield. A text search of that review found no rate constants and no kinetic model [Crowther2026] (C27).

## 3. Time-resolved measurements a model could be tested against

### 3.1 Studies with interventions

| Study | System | Intervention | Time resolution and length | Open data |
|---|---|---|---|---|
| [Vahalova2021] (C28) | *S. cerevisiae* BY4741; bioreactor with pH, pO₂, temperature probes | Fenton; ascorbate 0.1 and 1 mM; glucose; diauxic shift | 15–20 h runs; 60 s induced windows | Yes: [Vahalova2020data], CC BY 4.0 |
| [Bereta2021] (C29) | *S. cerevisiae* | Fenton (0.5 mM Fe²⁺; 2.5–250 mM H₂O₂); 800 Hz magnetic field | 300 s runs; 12 h | On request only |
| [Burgos2017] (C30) | HL-60, ATRA 7 d | PMA 54 nM; DPI 0.9 µM | 9000 s | No statement found |
| [Burgos2017onco] (C31) | HL-60 | NOX inhibitors, scavengers, MPO inhibitor 4-ABAH | 9000 s; n = 1 traces | Supplementary .xlsx listed; not inspected |
| [Burgos2017gsh] (C32) | HL-60 | PMA; glutathione measured | 9000 s | No statement found |
| [Prasad2011] (C34) | *Chlamydomonas* | linoleic acid; mannitol, catechol, histidine, anoxia | short traces | No statement found |
| [Oros2018] (C33) | *Spathiphyllum* leaf | wounding in air vs N₂ | 1 s gate; hours | Yes: [Oros2018data], CC BY 4.0 |
| [Mould2026] (C35) | MCF7, A549, MCF10A | doxorubicin | — | Yes: [Mould2026data], CC BY 4.0; abstract only, data not opened |

Notes on these studies:

- **Vahalová et al.** report that ascorbate at 0.1 mM caused a rapid drop followed by recovery, while 1 mM gave a steep drop. Emission fell sharply at about 12 h, at the diauxic shift, while "pH and pO₂ slightly increased". The authors offer a verbal hypothesis (emission ∝ active biomass × per-biomass ROS rate) and fit no model.
- **Burgos et al. 2017.** DPI reduced emission by 50–60 %.
- **Burgos et al., Oncotarget.** Emission was suppressed dose-dependently. The authors note that the xanthine-oxidase and mitochondrial pathways would need their own reporters.
- **Burgos et al., glutathione study.** UPE and glutathione levels showed no significant correlation (n = 3).
- **Prasad and Pospíšil.** Mannitol, catechol and anoxia suppressed emission; histidine had no effect.
- **Oros and Alves.** DataCite lists the deposit as "Embargoed Access", but the Zenodo API lists the files.
- **Mould et al.** report higher counts from cultures than from media.

### 3.2 Respiratory-chain inhibitors, uncouplers and ATP-synthase inhibitors

No study found here measured spontaneous UPE from intact cells under rotenone, antimycin A, cyanide, an uncoupler (FCCP, CCCP, DNP) or oligomycin (C36).

- Crowther et al. write that electron-transport-chain inhibitors imply "predictable (but still to be directly mapped) UPE shifts" [Crowther2026].
- Van Wijk et al.'s review of UPE in mitochondrial research names none of these agents [VanWijk2020].
- The only inhibitor data found are from hydroperoxide-supplemented submitochondrial particles [Cadenas1980smp] (abstract only).
- In the mitochondrial-model literature these inhibitors are routine inputs (Section 2.4).

This mismatch is a central part of the gap.

### 3.3 Open data

The deposits found with time-resolved emission and an intervention are (C38):

- **Yeast:** Fenton, ascorbate and glucose [Vahalova2020data].
- **Leaf:** wounding under air or N₂ [Oros2018data].
- **Mammalian cell lines:** doxorubicin, per the abstract [Mould2026]; data deposit [Mould2026data].

Dlask et al. deposit mung-bean counts together with matching detector-noise runs, without an intervention [Dlask2019].

Only the yeast deposit logs oxygen alongside the photon counts. Of the three, only the yeast deposit has been opened and inspected so far, in the earlier dataset search. No open dataset was found that pairs photon counts with respiratory-chain inhibitors, uncouplers or ATP-synthase inhibitors (C54).

## 4. What differs between cell types

**Lipid substrate.** *S. cerevisiae* membranes are described as lacking polyunsaturated fatty acids (PUFA). Yeast can incorporate PUFA from the medium, and PUFA "hypersensitize yeast to oxidative stress" [OlmosOrizaba2022, Introduction, citing its ref. 2] (C39). Mammals lack Δ12 and Δ15 desaturases and must obtain PUFA from their diet [Ali2023, §3.1.2] (C40).

A model should therefore treat the peroxidisable lipid pool as a property of cell type and culture medium, not a constant. One consequence would be that lipid-peroxidation-derived emission from yeast grown without PUFA is small next to that from PUFA-rich cells. This is our inference; no direct comparison was found, and it sits awkwardly with the clear Fenton-induced emission from yeast [Vahalova2021] (C41, speculative).

**Antioxidant capacity.** The rate constant for removal of extracellular H₂O₂ (kcell) varies widely across cell types (C42):

- From 0.46 to 10.4 ×10⁻¹² s⁻¹ cell⁻¹ L across 12 cell types and states [Wagner2013, Table 1].
- An 11-fold range across 25 lines, with normal cells averaging about twice the value of tumour lines [Doskey2016].
- Active catalase varies 5-fold across cancer lines [Doskey2016].

Brain homogenate showed 20-fold higher oxygenation-induced emission and malondialdehyde than liver [Cadenas1981brain] (abstract only) (C43).

**Pigments.** Pigments can act as final emitters or as sinks (C44):

- Chlorophyll is proposed as the emitter in *Chlamydomonas* [Prasad2011] but disputed for plant tissue [Havaux2022].
- Melanin is discussed as a host of chemiexcitation in mammals [Brash2023].

**Mitochondrial content and metabolic mode.** No quantitative cross-cell-type source on mitochondrial content was read for this review (C45). The yeast diauxic shift shows that a change in metabolic mode changes emission [Vahalova2021]. Cancer-derived lines gave higher average counts than non-transformed MCF10A cells [Mould2026] (abstract only) (C46). Neither result isolates mitochondrial content.

## 5. Measurement limits a model must respect

**Dark counts are comparable to the signal** (C47):

| Detector | Dark count | Source |
|---|---|---|
| Hamamatsu H7360-01 | about 13–15 cps | [Burgos2017; Bereta2021] |
| Cooled R2256-02 | 17.2 cps | [Dlask2019] |
| GaAsP H7422P-40 at 0 °C | 5 cps | [Oros2018] |
| R2257P at −30 °C | about 190 cps | [Kobayashi2014] |
| Cooled PMTs generally | 10–100 cps | [Crowther2026, Table 3] |

Signals sit close to background (C48):

- Pure medium gave 2 counts/s, comparable to dark, and intact *Chlamydomonas* gave about 2 counts/s net [Prasad2011].
- Basal leaf emission was 32 cps against 5 cps dark [Oros2018].
- Mammalian cultures exceeded media by about 1–4 % in total counts, our arithmetic from the abstract's means [Mould2026] (abstract only).

**The medium itself emits** (C49):

- YPD medium alone gave a decaying signal [Vahalova2021, Fig. S2].
- Fenton reagent in water emits [Bereta2021].
- Background plus medium was 77.67 counts per 5 min against 139.7 for neural stem cells [Esmaeilpour2020].

A model of cell emission therefore needs an explicit medium term, and the cell-free Fenton signal needs its own term.

**Spectral window** (C50, C52):

- The common H7360-01 module covers 300–650 nm, so it misses the 703 nm dimol band and the 1270 nm monomol band [Vahalova2021; Burgos2017].
- A GaAsP tube covers 300–720 nm [Oros2018].
- PMT quantum efficiency "falls sharply > 650 nm"; bialkali tubes cover about 300–650 nm and multialkali or GaAs tubes reach 850 nm [Crowther2026, Table 3].
- Filter-based spectra reach about 50 nm resolution [Mould2024].

A predicted count rate must be weighted by the detector's spectral response before comparison. Ratios taken within one setup cancel the detector factors only if the spectral composition does not change between conditions, which Crogman et al. themselves predict it does [Crogman2026, §2.1.12, §3.9].

## 6. Gap statement

**Claim (C53).** No published model was found that does all of the following:

- (i) computes an intrinsic (probe-free) photon count rate from ROS kinetics in living cells, driven by state variables measured in the same preparation (oxygen, cell density, antioxidant dose, metabolic mode);
- (ii) is fitted to, or tested against, time-resolved UPE series that include interventions;
- (iii) separates fitted from held-out data.

**Closest prior work, and how each differs:**

- Crogman et al. 2026: inputs are literature fold changes from a different assay; the only comparison is one DPI/PMA ratio used to infer its own input; no time series [Crogman2026].
- The Russian-school chemiluminescence kinetics: Fe²⁺-induced (not spontaneous) emission from liposomes, isolated membranes and mitochondrial suspensions, activator-enhanced in the later work, with no co-measured cell state; reached only through reviews and abstracts [Romodin2021; Romodin2022; Sharov1996; Vladimirov2011].
- Kinetic modelling of luminol-dependent chemiluminescence from blood and isolated granulocytes under stimulation [Tikhonova2020] (abstract only): living cells and interventions, but probe-amplified light, and the abstract does not say whether the model outputs light intensity.
- Cell-free chemiluminescence models [Naumov2023; Ivanova2012; Watanabe1993] (Watanabe1993 abstract only).
- Mitochondrial ROS models with no photon output [Gauthier2013; Kembro2013; Bazil2016; Selivanov2011; Markevich2015; Duong2021].
- Phenomenological decay fits [Ponya2022; Alvermann2015].

A second, narrower claim (C36, C54): no study or open dataset was found pairing intact-cell UPE time series with respiratory-chain inhibitors, uncouplers or ATP-synthase inhibitors.

**What would show the gap claim wrong:**

- a paper or thesis that fits a cellular ROS kinetic scheme to cellular chemiluminescence or UPE time courses;
- for example, a Vladimirov-school kinetic model applied to the emission of intact cells or tissue, not isolated membranes or organelle suspensions;
- a phagocyte chemiluminescence model that is run, or tested, without a probe;
- or work from the 1970s–1990s Soviet "superweak luminescence" literature that modelled tissue or cell emission kinetics.

**Searches that would find it, and were not possible here:**

- eLibrary.ru and the Russian-language *Biofizika* and *Biokhimiya* archives. These need login or are not indexed by the tools used.
- Scopus and Web of Science, which were not available.
- CNKI, the Chinese literature.
- Google Scholar, which has no API available.
- Citation chasing forward from Vladimirov, Gutenev and Kuznecov 1973, Sharov et al. 1996, Antunes et al. 1996 and Tikhonova et al. 2020; and the full text of Tikhonova et al. 2020.
- Conference proceedings, especially SPIE and URSI, and dissertations.
- The full text of the Crogman follow-up manuscript.

**Weaker searches that were run:**

- Federated keyword searches.
- Europe PMC Boolean searches for intervention terms (E01–E12) and for chemiluminescence kinetic models in cells (E13–E16). The intervention searches returned mostly off-target records and are weak evidence of absence.

## 7. What this review does not cover

- Eight paywalled sources were cited from abstracts only: Salvador 1995, Antunes 1996, Sharov 1996, Vladimirov 2011, Watanabe 1993, Lim 2015, Quickenden 1991 and Tikhonova 2020.
- Five free-to-read sources were also cited from abstracts only, because scripted requests to them were blocked by a reCAPTCHA or HTTP 403: Boveris 1980, Cadenas et al. 1980, Cadenas et al. 1981 (two papers) and Mould 2026. These can be fetched by hand in a browser. Cadenas et al. 1980 (the only inhibitor data in this review) and Mould 2026 (one of three open datasets) are the most worth fetching.
- Classic primary chemistry papers were not read: Russell 1957; Khan and Kasha; the NIST/JPCRD rate compilations for HO₂/O₂•⁻ and ¹O₂. Rate statements here come from secondary sources.
- Delayed luminescence, coherence and photocount-statistics literature is out of scope.
