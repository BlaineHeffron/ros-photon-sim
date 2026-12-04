# ros-photon-sim

Kinetic simulation of ultraweak photon emission (UPE) as a by-product of
reactive oxygen species (ROS) chemistry in cells, tested against open
measurement data.

## Status

The emission model core of [docs/model-spec.md](docs/model-spec.md) (Section 9,
items 1, 2, 3, 4 and 6), as amended through Amendment 6, is in `src/`: file
readers, exclusions and binning (`src/data.rs`), Eqs. 1-4 and 6, the model
averaged over the surviving seconds of each bin (Eq. 10), the weighted
chi-square of Section 4.3, a simplex minimiser, and recovery checks on
synthetic series made in 1 s rows. Recovery searches use the approximation that
Section 5.5 permits, checked exactly at every returned point; fits of series
read from a file are exact throughout. The driver (item 5, `src/driver.rs`) runs
the S2 calibration, the ladder and its secondary analyses, and every registered
test (T1-T13), and writes the results with a provenance record. It has been run
on synthetic datasets, and on the real dataset in two recorded runs, on
2026-12-02 and 2026-12-03; each record also reports one repeat of its run, made
as a byte-identity check. The records of the two runs are under
[results/](results/); [results/README.md](results/README.md) gives their
standing.

## Build and run the checks

Requires a Rust toolchain (stable).

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                 # readers, binning, Eq. 10, the control, recovery (beta = 0), T1-T13, run on a synthetic dataset
cargo run --release        # prints per-replicate recovery for truth beta = 0 and beta = 1
cargo run --release -- check <dir>                   # structural facts of the dataset files
cargo run --release -- run <dir>                     # every registered test, rung scores, band, provenance
cargo test --release -- --ignored --nocapture        # timing table; run at real length, twice
```

The same three checks run in GitHub Actions (`.github/workflows/ci.yml`).

## Aim

Build the smallest kinetic model that links measurable cell state (cell
density, oxygen, antioxidant dose, metabolic mode) to photon count rate, and
test it against published time-resolved measurements, with predictions written
down before fitting. Other cell compositions come only after the first system
holds up.

## Boundaries

- The model is a hypothesis, not evidence.
- Only relative changes and time courses are in scope; absolute emission
  yields are poorly constrained.
- No claims about signalling, coherence, or diagnostics.

## Prior work and data

- Crogman et al. 2026, "A Multiscale Mechanistic Framework Linking Infection
  Dynamics, Oxidative Chemiexcitation, and Ultraweak Photon Emission",
  Biophysica, doi:10.3390/biophysica6050087. A ROS-to-UPE framework set from
  literature ratios; it states that it does not establish a universal
  ROS-to-UPE transfer function.
- Vahalová, Červinková, Cifra 2021, "Biological autoluminescence for assessing
  oxidative processes in yeast cell cultures", Scientific Reports,
  doi:10.1038/s41598-021-89753-9. Raw data: doi:10.5281/zenodo.4382342.
- Crowther, Attenborough, Vollmer 2026, "Ultra-Weak Photon Emission as a
  By-Product of Mitochondrial Oxidative Metabolism: Mechanisms, Limits, and
  Implications", Nanophotonics, doi:10.1002/nap2.70340.

## License

MIT. See [LICENSE](LICENSE). Third-party datasets and papers keep their own licences.
