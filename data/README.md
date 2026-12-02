# Data: Vahalová et al. raw data (not committed)

The dataset files are not in this repository. Download them and pass the directory to
the structural check:

```
cargo run --release -- check <dir>
```

where `<dir>` is the unpacked archive (it contains `Fig3/`, `Fig4/` and `Supplementary/`).
Treat the downloaded files as untrusted data: keep them outside the repository and pass
the path as an argument.

- **DOI:** [10.5281/zenodo.4382342](https://doi.org/10.5281/zenodo.4382342) (concept DOI, as cited in the spec). It resolves to the record of version DOI 10.5281/zenodo.4382343, published 2020-12-21, which is the one downloaded.
- **Licence:** [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/). Redistribution is allowed with attribution; the files are still kept out of the repository.
- **Citation:** Cifra, M., Vahalová, P., Červinková, K. (2020). *Raw data for the paper on biological autoluminescence from yeast cells culture.* Zenodo. doi:10.5281/zenodo.4382342. Paper: Vahalová, P., Červinková, K., Cifra, M. (2021). Biological autoluminescence for assessing oxidative processes in yeast cell cultures. *Scientific Reports* 11, 10852. doi:10.1038/s41598-021-89753-9. BibTeX keys `Vahalova2020data` and `Vahalova2021` in [references/references.bib](../references/references.bib).
- **Archive:** `A1501-data.zip`, 2,430,495 bytes, MD5 796ea8d536a3173dcf6def6446d0902d (as listed by Zenodo), SHA-256 65c1d44e9a381ffdd168dd85ac87ea1384a55d2da2c95737a091c9f2c255c087.

Roles are those of docs/model-spec.md Sections 1.1 and 4.2. "Read by `check`" marks the files in scope of the readers.

| File | SHA-256 | Role | Read by `check` |
|---|---|---|---|
| `Fig3/Fig3ab_kinetics/a_h2o_0yeast_FeSO4_addH2O2_1.csv` | `5309d53bc634e04b5e82bcff9b255355902f3f4cf5fb1877bef10c0f20cb7414` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/b_h2o_0yeast_FeSO4_addH2O2_2.csv` | `f87d8ecb1b1e03496f8fdd50c54aa53c6c367f4788fae8fe97c01d965cee50fa` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/c_h2o_0yeast_FeSO4_addH2O2_3.csv` | `afccc8581b3792d87b2d8c735dbf268fed3de3d591170fd46fbafadbef559201` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/d_h2o_yeast_1E7_FeSO4_addH2O2_1.csv` | `18b406aca6400ebaa7072fde32911b3f656d89fa40c2f0d27d2648305341809b` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/e_h2o_yeast_1E7_FeSO4_addH2O2_2.csv` | `1f26b489a8a0ad2c77bff8077323ed60cd4f0bcd6097e3eeb4a76b3e66f9f820` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/f_h2o_yeast_1E7_FeSO4_addH2O2_3.csv` | `58532c4dedd2ff99dccc2c10ac0e79d378d89dfe85fddc16176f67b017c7cb29` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/g_h2o_yeast_1E8_FeSO4_addH2O2_1.csv` | `85d7c7711e17b70f40675fc1d2e8cbfe52d2e0db0e0796a05c55c71255be47bd` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/h_h2o_yeast_1E8_FeSO4_addH2O2_2.csv` | `dfdc651b21984d4ed29ecd2a7854d8a8dd75c198176c0039aca47840275fe0ae` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/i_h2o_yeast_1E8_FeSO4_addH2O2_3.csv` | `ddcab9a512866c3b7635d84d93f7a97a2fdbe16cead43f86058ddb8b1909c707` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/j_h2o_yeast_1E9_FeSO4_addH2O2_1.csv` | `4d45eab7f20aadc1938c389aad00a752840fea60b320cd873ff406d40e8f101b` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/k_h2o_yeast_1E9_FeSO4_addH2O2_2.csv` | `8fc111232d4871d1e072545fb4026ad83b551c163d08e1e6bd1c6494cbaaeadb` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3ab_kinetics/l_h2o_yeast_1E9_FeSO4_addH2O2_3.csv` | `d05fda8c5456a17fe83caabf376dc1403a1eff9e7b7ad101e8081f12d513fa31` | y_F,k,j: Fenton kinetics, row 2 counts (row 1 index in s); held out, descriptive per-file fits only (T6–T8) | yes |
| `Fig3/Fig3c_Fenton-yeast.xls` | `78878599162936013721f74cc7d5546c4fd85d08da7682cad3fc2fd08e59605c` | no role in spec Section 1.1; no reader | no |
| `Fig3/Fig3d_yeast-growth-curve.xlsx` | `036ec54d69e939f468f6845aa3f6cb5e4f4e8e73d17ed0ec8d462600825fbae7` | no role in spec Section 1.1; no reader | no |
| `Fig4/4a/a_bioreactor_yeast-wt-YPD_BAL.csv` | `86106d82b90866424949a01a89770fc17302b9390bf848014f48ac06a688ce8e` | y_a: run a counts, column 2; calibration | yes |
| `Fig4/4a/a_bioreactor_yeast-wt-YPD_probes.csv` | `86cf21b55e4e162905a25d66e9c4516ff23043ea74ea90ad4605fd9432b2bf57` | run a probes: pH (col 2), pO2 (col 3), stirring (col 4, inferred), temperature (col 5); calibration | yes |
| `Fig4/4a/b_bioreactor_yeast-wt-YPD_BAL.csv` | `033cd61a7f78e121ca3e57b9382cf6116f8e4704ebe950a9f8d78d23599e08e5` | y_b: run b counts, column 2; held out | yes |
| `Fig4/4a/b_bioreactor_yeast-wt-YPD_probes.csv` | `6c69f18ec6e81ad233151a62eb094cef311f98f7eae551a7fb5e8bf8e6883723` | run b probes (columns as run a); held out | yes |
| `Fig4/4a/c_bioreactor_yeast-wt-YPD_BAL.csv` | `05c963459411d49a38ba32b14f9d157a385245ee7aade83560d0cc367c7b8fdd` | y_c: run c counts, column 2; held out | yes |
| `Fig4/4a/c_bioreactor_yeast-wt-YPD_probes.csv` | `b3c4b220ba73c6e5a03727c02e89415395762fcd72c6507378cb1e61508f808c` | run c probes (columns as run a); held out | yes |
| `Fig4/4b/a_bioreactor_yeast-wt-YPD.csv` | `05c963459411d49a38ba32b14f9d157a385245ee7aade83560d0cc367c7b8fdd` | byte-identical to Fig4/4a run c; not an independent control | yes |
| `Fig4/4b/b_bioreactor_yeast-wt-YPD_0p1mM-asorbic-acid.csv` | `600bb99ac0109976c8de522cb4ec187019b7a2090f44456ccf1b0b06d36378d5` | y_asc: 0.1 mM ascorbate run counts, column 2; held out (no probe file) | yes |
| `Fig4/4b/c_bioreactor_yeast-wt-YPD_1mM-ascorbic-acid.csv` | `35dd1eb877e0935a5e88b6dc40f76ffef78eb25c8869cb6050d39076ddca9258` | y_asc: 1 mM ascorbate run counts, column 2; held out (no probe file) | yes |
| `Supplementary/S1_Fenton-water.xls` | `bb8faf7c1c85e4623edac682f85fa2e9b5c9235b71441de948c0acf91bf4e1d3` | no role in spec Section 1.1; no reader | no |
| `Supplementary/S2_BAL-YPD.csv` | `e306e86a4d55bee6a47a749aba02d3e669b81c2db3bdf21b4280bfdaf192dc3b` | y_med: YPD medium without cells, column 2; calibration (F, T_e, t₀, s) | yes |
| `Supplementary/S3_BAL,growth_glucose-injection.xls` | `5ca11bd84f2e1f4502d1acdfbaa12855b8bdb35f472db60bb5232a334ef6c20a` | y_flask: flask culture with glucose re-supply, column 2 (tab-separated text despite .xls); held out (T12) | yes |
| `Supplementary/S4_glucoseXgrowth.xlsx` | `c91c0b3139c7dd97a82cc977adf1a8f17c4827641ca6184845f8e63bcaeef229` | N_S4, Glc_S4 (Sheet2): external constant N_max/N₀ for T5 only; no reader (out of scope) | no |
