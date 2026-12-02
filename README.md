# ros-photon-sim

Kinetic simulation of ultraweak photon emission (UPE) as a by-product of
reactive oxygen species (ROS) chemistry in cells, tested against open
measurement data.

## Status

No model code yet. This repository currently holds the scope and working rules.
The model will be written in Rust.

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
