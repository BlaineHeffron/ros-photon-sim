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
  - https://github.com/BlaineHeffron/ros-photon-sim/tree/5825c36b8c7be55d86fc5f1580961934920f50e2 (is supplemented by; software and records, at the merge of PR #19). See the checklist.
  - 10.5281/zenodo.4382342, the dataset (references). It is the concept DOI; the files used are those of version 10.5281/zenodo.4382343, as data/README.md says.
  - 10.1038/s41598-021-89753-9, Vahalová, Červinková and Cifra (2021), *Scientific Reports* 11, 10852 (references).
- **Licence:** the author's choice. CC BY 4.0 is the usual licence for a preprint and matches the dataset's licence.

## Description (about 150 words)

A reanalysis of the open dataset of Vahalová, Červinková and Cifra (2021) on ultraweak photon emission from yeast cultures. An effective model of the count rate and thirteen tests with thresholds were written in a public specification before any fit (pre-specified; no external registry). Shape parameters were fitted on one bioreactor run and scored on two held-out runs. In the governing run, growth coupling transferred to the held-out runs, the oxygen term did not, and the fitted oxygen exponent fell outside its pre-specified range. Two post hoc steps, labelled as such, examine that exponent; neither says anything about its true value. The model is a hypothesis, not evidence. Use of AI: the specification, code, analyses, post hoc steps and manuscript were written and reviewed by AI agents (Claude models from Anthropic; the author states that pull requests were also reviewed by a Gemini model from Google, outside GitHub). The author directed the work, made the recorded decisions, approved merges and runs, and takes responsibility for the content.

## Checklist before depositing

1. Done: PR #19, merged as 5825c36, put results/posthoc/2026-12-03-beta-check/ and results/posthoc/2026-12-04-probe-w/ on main, cleaned of local paths (results/posthoc/README.md). Sections 4 and 8 cite that location.
2. Every link resolves: the repository, results/posthoc/ on main, both DOIs.
3. Repository version to cite: commit 5825c36b8c7be55d86fc5f1580961934920f50e2 (5825c36, the merge of PR #19), or a later commit on main that includes this manuscript if it is merged; Section 8 names 5825c36. Optionally tag it, and add it to the related identifier.
4. Confirm the statements of Section 9 that rest on your word alone: that a Gemini model reviewed the pull requests, and that those reviews were made outside GitHub; that you did not write the specification, code or text; that you did not check every number personally. Correct Section 9 and the description if any is wrong.
5. Confirm that the repository was public when the specification was merged. Section 1 and the description say "public specification … before any fit", and GitHub shows only today's visibility.
6. Decide the licence.
7. Rebuild manuscript.pdf from the final manuscript.md and check it page by page.
8. Re-read Zenodo's current policies, including any on AI use, and adjust the description if they ask for more.
