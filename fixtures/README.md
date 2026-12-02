# Synthetic fixtures

Every file here is synthetic: the values were invented for the reader tests in
`src/data.rs` and come from no measurement and no dataset file. Each file copies only
the layout of one dialect of docs/model-spec.md Section 1.1.

| File | Dialect it imitates |
|---|---|
| synthetic_semicolon.csv | ";"-separated, decimal comma, CRLF (bioreactor probe and Fig. 4a photon files) |
| synthetic_comma.csv | ","-separated, decimal point (S2, Fig. 4b ascorbate files) |
| synthetic_tab.txt | tab-separated, CRLF (S3) |
| synthetic_rows.csv | one row per series, ","-separated (Fig. 3a,b kinetics files) |
