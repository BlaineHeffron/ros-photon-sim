# Deposit notes for the author (Zenodo)

Nothing has been uploaded and no account has been created. Re-read Zenodo's policy and help pages on the day of deposit; nothing below quotes them.

## Files

- `manuscript.pdf`: built from `../manuscript.md` by `python3 docs/preprint/zenodo/build_pdf.py`, run from the repository root (markdown-it-py and headless Chromium). Rebuild after any change to the manuscript or figures.

## Suggested metadata

- **Resource type:** Publication / Preprint.
- **Title:** A pre-specified effective model of ultraweak photon emission from yeast cultures, tested on open data with held-out runs
- **Creator:** Heffron, Blaine. Affiliation: Independent researcher.
- **Keywords:** ultraweak photon emission; biological autoluminescence; Saccharomyces cerevisiae; reactive oxygen species; effective model; pre-specified analysis; held-out validation; reanalysis of open data.
- **Related identifiers:**
  - https://github.com/BlaineHeffron/ros-photon-sim/tree/v1.0-preprint (is supplemented by; software, records and this manuscript at release tag v1.0-preprint).
  - 10.5281/zenodo.4382342, the dataset (references). It is the concept DOI; the files used are those of version 10.5281/zenodo.4382343, as data/README.md says.
  - 10.1038/s41598-021-89753-9, Vahalová, Červinková and Cifra (2021), *Scientific Reports* 11, 10852 (references).
- **Licence:** the author's choice on Zenodo's form. CC BY 4.0 is the usual licence for a preprint and matches the dataset's licence.

## Description (about 150 words)

A reanalysis of the open dataset of Vahalová, Červinková and Cifra (2021) on ultraweak photon emission from yeast cultures. An effective model of the count rate and thirteen tests with thresholds were written in a public specification before any fit to the dataset (pre-specified; no external registry). Shape parameters were fitted on one bioreactor run and scored on two held-out runs. In the governing run, growth coupling transferred to the held-out runs, the oxygen term did not, and the fitted oxygen exponent fell outside its pre-specified range. Two post hoc steps, labelled as such, examine that exponent; neither says anything about its true value. The model is a hypothesis, not evidence. Use of AI: the specification, code, analyses, post hoc steps and manuscript were written and reviewed by AI agents (Claude models from Anthropic, and a Codex agent from OpenAI that reviewed a later correction pass, outside GitHub; the author states that pull requests were also reviewed by a Gemini model from Google, outside GitHub). The author directed the work, made the recorded decisions, approved merges and runs, and takes responsibility for the content.

## Checklist before depositing

1. Deposit only after the tag v1.0-preprint exists, on the commit the author chooses after their own edit; that commit must contain the files the manuscript names.
2. Every link resolves: the tag URL above, results/posthoc/ at the tag, both DOIs.
3. The manuscript.pdf at the tag is built from the manuscript.md at the tag (rebuild and compare if in doubt).
4. Choose the licence on Zenodo's form.
5. Re-read Zenodo's current policies, including any on AI use, and adjust the description if they ask for more.
