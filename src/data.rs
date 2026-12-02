//! Readers, exclusions and binning of docs/model-spec.md Section 9 item 1, for the
//! files of Section 1.1, the exclusions of Section 5.4 and the bins of Section 4.3.

use crate::Series;

/// Reads a delimited text file with no header into rows of numbers. sep is ';'
/// (decimal comma), ',' (decimal point) or a tab. A file with one row per series
/// (Fenton kinetics) is read the same way and its series taken as a row. A line with
/// a field that is not a finite number, or with a field count other than the first
/// line's, is an error naming the line.
pub fn read(text: &str, sep: char) -> Result<Vec<Vec<f64>>, String> {
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let row = line
            .split(sep)
            .map(|f| match f.replace(',', ".").parse::<f64>() {
                Ok(v) if v.is_finite() => Ok(v),
                _ => Err(format!(
                    "line {}: field {f:?} is not a finite number",
                    i + 1
                )),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(r) = rows.first().filter(|r| r.len() != row.len()) {
            return Err(format!(
                "line {}: {} fields, expected {}",
                i + 1,
                row.len(),
                r.len()
            ));
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return Err("no data lines".into());
    }
    Ok(rows)
}

/// Column i of rows.
pub fn col(rows: &[Vec<f64>], i: usize) -> Vec<f64> {
    rows.iter().map(|r| r[i]).collect()
}

/// Seconds removed by each exclusion rule of Section 5.4 (rules may overlap), and
/// windows kept and skipped by the 80 % rule.
#[derive(Default)]
pub struct Tally {
    pub zero: usize,
    pub after: usize,
    pub spike: usize,
    pub settle: usize,
    pub kept: usize,
    pub skipped: usize,
}

/// Applies the exclusions of Section 5.4 to counts y in 1 s bins and bins the rest
/// into windows of step seconds (300 or 3600) aligned to the file start. settle
/// removes the first 0.5 h (files recorded in the bioreactor vessel). A window is kept
/// if at least 80 % of its step seconds survive; seconds past the end of the file do
/// not survive. Returns bin centres (h), mean rate over live seconds (cps), live
/// seconds, and o: the pO2 reading (po2 = probe times in h, values) divided by its
/// mean over samples in 1-2 h, interpolated to the bin centres, or 1 without a probe.
pub fn bin(
    y: &[f64],
    step: usize,
    settle: bool,
    po2: Option<(&[f64], &[f64])>,
) -> Result<(Series, Tally), String> {
    let n = y.len();
    let mut out = vec![false; n];
    let mut tally = Tally::default();
    let mut j = 0;
    while j < n {
        let k = j + y[j..].iter().take_while(|&&c| c == 0.0).count();
        if k - j >= 10 {
            let end = (k + 60).min(n);
            (tally.zero, tally.after) = (tally.zero + k - j, tally.after + end - k);
            out[j..end].fill(true);
        }
        j = k.max(j + 1);
    }
    // Spike: more than 8 sqrt(m) above m, the (upper) median of the 300 s centred on j.
    let mut w = Vec::with_capacity(300);
    for j in 0..n {
        w.clear();
        w.extend_from_slice(&y[j.saturating_sub(150)..(j + 150).min(n)]);
        let mid = w.len() / 2;
        let m = *w.select_nth_unstable_by(mid, f64::total_cmp).1;
        if y[j] > m + 8.0 * m.sqrt() {
            tally.spike += 1;
            out[j] = true;
        }
    }
    if settle {
        tally.settle = n.min(1800);
        out[..tally.settle].fill(true);
    }
    let mut s = Series {
        t: vec![],
        y: vec![],
        live: vec![],
        o: vec![],
    };
    for (i, (w, x)) in y.chunks(step).zip(out.chunks(step)).enumerate() {
        let live: Vec<f64> = w.iter().zip(x).filter(|p| !p.1).map(|p| *p.0).collect();
        if 5 * live.len() >= 4 * step {
            s.t.push((i as f64 + 0.5) * step as f64 / 3600.0);
            s.y.push(live.iter().sum::<f64>() / live.len() as f64);
            s.live.push(live.len() as f64);
            tally.kept += 1;
        } else {
            tally.skipped += 1;
        }
    }
    s.o = match po2 {
        None => vec![1.0; s.t.len()],
        Some((pt, pv)) => {
            let r: Vec<f64> = (0..pt.len())
                .filter(|&k| (1.0..=2.0).contains(&pt[k]))
                .map(|k| pv[k])
                .collect();
            if r.is_empty() {
                return Err("no pO2 sample between 1 h and 2 h".into());
            }
            let mean = r.iter().sum::<f64>() / r.len() as f64;
            on_grid(pt, pv, &s.t)?.iter().map(|v| v / mean).collect()
        }
    };
    Ok((s, tally))
}

/// A probe series (times pt in h, increasing; values pv) linearly interpolated at the
/// grid times (h). A grid time outside the probe span is an error.
pub fn on_grid(pt: &[f64], pv: &[f64], grid: &[f64]) -> Result<Vec<f64>, String> {
    grid.iter()
        .map(|&g| {
            let k = pt.partition_point(|&x| x < g);
            match k {
                _ if k < pt.len() && pt[k] == g => Ok(pv[k]),
                _ if k == 0 || k == pt.len() => Err(format!("{g} h is outside the probe span")),
                _ => Ok(pv[k - 1] + (g - pt[k - 1]) / (pt[k] - pt[k - 1]) * (pv[k] - pv[k - 1])),
            }
        })
        .collect()
}

/// How a dataset file is laid out (Section 1.1).
enum Kind {
    /// 1 s counts in column 2, column 1 the index in s; true if recorded in the bioreactor.
    Counts(bool),
    /// Probe file: time in h, pH, pO2, stirring, temperature.
    Probes,
    /// Row 1 the index in s, row 2 the counts.
    Rows,
}

const FILES: [(&str, char, Kind); 23] = [
    (
        "Fig4/4a/a_bioreactor_yeast-wt-YPD_BAL.csv",
        ';',
        Kind::Counts(true),
    ),
    (
        "Fig4/4a/b_bioreactor_yeast-wt-YPD_BAL.csv",
        ';',
        Kind::Counts(true),
    ),
    (
        "Fig4/4a/c_bioreactor_yeast-wt-YPD_BAL.csv",
        ';',
        Kind::Counts(true),
    ),
    (
        "Fig4/4a/a_bioreactor_yeast-wt-YPD_probes.csv",
        ';',
        Kind::Probes,
    ),
    (
        "Fig4/4a/b_bioreactor_yeast-wt-YPD_probes.csv",
        ';',
        Kind::Probes,
    ),
    (
        "Fig4/4a/c_bioreactor_yeast-wt-YPD_probes.csv",
        ';',
        Kind::Probes,
    ),
    (
        "Fig4/4b/a_bioreactor_yeast-wt-YPD.csv",
        ';',
        Kind::Counts(true),
    ),
    (
        "Fig4/4b/b_bioreactor_yeast-wt-YPD_0p1mM-asorbic-acid.csv",
        ',',
        Kind::Counts(true),
    ),
    (
        "Fig4/4b/c_bioreactor_yeast-wt-YPD_1mM-ascorbic-acid.csv",
        ',',
        Kind::Counts(true),
    ),
    ("Supplementary/S2_BAL-YPD.csv", ',', Kind::Counts(true)),
    (
        "Supplementary/S3_BAL,growth_glucose-injection.xls",
        '\t',
        Kind::Counts(false),
    ),
    (
        "Fig3/Fig3ab_kinetics/a_h2o_0yeast_FeSO4_addH2O2_1.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/b_h2o_0yeast_FeSO4_addH2O2_2.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/c_h2o_0yeast_FeSO4_addH2O2_3.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/d_h2o_yeast_1E7_FeSO4_addH2O2_1.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/e_h2o_yeast_1E7_FeSO4_addH2O2_2.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/f_h2o_yeast_1E7_FeSO4_addH2O2_3.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/g_h2o_yeast_1E8_FeSO4_addH2O2_1.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/h_h2o_yeast_1E8_FeSO4_addH2O2_2.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/i_h2o_yeast_1E8_FeSO4_addH2O2_3.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/j_h2o_yeast_1E9_FeSO4_addH2O2_1.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/k_h2o_yeast_1E9_FeSO4_addH2O2_2.csv",
        ',',
        Kind::Rows,
    ),
    (
        "Fig3/Fig3ab_kinetics/l_h2o_yeast_1E9_FeSO4_addH2O2_3.csv",
        ',',
        Kind::Rows,
    ),
];

/// Structural check: reads every in-scope dataset file under dir and prints one table
/// row per file with structural facts only (no count values or statistics of them).
/// Fails if a file is unreadable, malformed, or has rows read != newline-terminated lines.
pub fn check(dir: &str) -> Result<(), String> {
    println!(
        "| file | lines | rows read | columns | span | index steps != 1 s | zero-block s | after-block s | spike s | settle s | 300 s kept/skipped | 3600 s kept/skipped |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (name, sep, kind) in FILES {
        let text =
            std::fs::read_to_string(format!("{dir}/{name}")).map_err(|e| format!("{name}: {e}"))?;
        let rows = read(&text, sep).map_err(|e| format!("{name}: {e}"))?;
        let lines = text.matches('\n').count() + usize::from(!text.ends_with('\n'));
        if rows.len() != lines {
            return Err(format!(
                "{name}: {} rows read from {lines} lines",
                rows.len()
            ));
        }
        let index = match kind {
            Kind::Rows => rows[0].clone(),
            _ => col(&rows, 0),
        };
        let off = |sec: f64| {
            index
                .windows(2)
                .filter(|p| (p[1] - p[0] - sec).abs() > 1e-9)
                .count()
        };
        let row = match kind {
            Kind::Counts(settle) => {
                let y = col(&rows, 1);
                let (_, a) = bin(&y, 300, settle, None)?;
                let (_, b) = bin(&y, 3600, settle, None)?;
                format!(
                    "{} s | {} | {} | {} | {} | {} | {}/{} | {}/{}",
                    y.len(),
                    off(1.0),
                    a.zero,
                    a.after,
                    a.spike,
                    a.settle,
                    a.kept,
                    a.skipped,
                    b.kept,
                    b.skipped
                )
            }
            Kind::Probes => {
                let steps: Vec<f64> = index.windows(2).map(|p| (p[1] - p[0]) * 3600.0).collect();
                let (lo, hi) = steps
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(l, h), &s| (l.min(s), h.max(s)));
                format!(
                    "{:.6}-{:.6} h, step {lo:.4}-{hi:.4} s | - | - | - | - | - | - | -",
                    index[0],
                    index[index.len() - 1]
                )
            }
            Kind::Rows => format!("{} s | {} | - | - | - | - | - | -", index.len(), off(1.0)),
        };
        println!(
            "| {name} | {lines} | {} | {} | {row} |",
            rows.len(),
            rows[0].len()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_dialect() {
        let semi = read(include_str!("../fixtures/synthetic_semicolon.csv"), ';').unwrap();
        assert_eq!(
            semi,
            [
                vec![0.083333, 7.25, 55.5, 178.0, 30.125],
                vec![0.166667, 7.0, 54.25, 179.5, 30.0]
            ]
        );
        let comma = read(include_str!("../fixtures/synthetic_comma.csv"), ',').unwrap();
        assert_eq!(col(&comma, 0), [0.0, 1.0, 2.0]);
        assert_eq!(col(&comma, 1), [12.0, 0.0, 7.0]);
        let tab = read(include_str!("../fixtures/synthetic_tab.txt"), '\t').unwrap();
        assert_eq!(tab, [vec![0.0, 3.0], vec![1.0, 4.0]]);
        let rows = read(include_str!("../fixtures/synthetic_rows.csv"), ',').unwrap();
        assert_eq!(rows, [vec![0.0, 1.0, 2.0, 3.0], vec![9.0, 8.0, 250.0, 4.0]]);
    }

    #[test]
    fn malformed_row_is_an_error() {
        for (text, sep, line) in [
            ("1;2\n3\n", ';', 2),
            ("1;2\n3;4;5\n", ';', 2),
            ("1;2\n\n3;4\n", ';', 2),
            ("1;x\n", ';', 1),
            ("1;\n", ';', 1),
            ("1,2\n3, 4\n", ',', 2),
            ("1;NaN\n", ';', 1),
            ("1\t2\n3;4\n", '\t', 2),
        ] {
            let e = read(text, sep).unwrap_err();
            assert!(e.starts_with(&format!("line {line}:")), "{text:?}: {e}");
        }
        assert!(read("", ';').is_err());
    }

    /// Indices of the 1 s bins that survive, from a binning with step 1.
    fn kept(y: &[f64], settle: bool) -> (Vec<usize>, Tally) {
        let (s, t) = bin(y, 1, settle, None).unwrap();
        (
            s.t.iter()
                .map(|t| (t * 3600.0 - 0.5).round() as usize)
                .collect(),
            t,
        )
    }

    #[test]
    fn zero_block_of_10_and_the_60_s_after() {
        let mut y = vec![100.0; 3000];
        y[1000..1010].fill(0.0);
        let (k, t) = kept(&y, false);
        let gone: Vec<usize> = (0..3000).filter(|i| !k.contains(i)).collect();
        assert_eq!(gone, (1000..1070).collect::<Vec<_>>());
        assert_eq!((t.zero, t.after, t.spike), (10, 60, 0));
        y[1009] = 100.0; // 9 zeros: not a block
        let (k, t) = kept(&y, false);
        assert_eq!((k.len(), t.zero, t.after, t.spike), (3000, 0, 0, 0));
    }

    #[test]
    fn spike_at_8_poisson_sd_over_the_median() {
        // threshold m + 8 sqrt(m): 180 at median 100, 65 at median 25
        for (m, v, n) in [
            (100.0, 179.9, 0),
            (100.0, 180.0, 0),
            (100.0, 180.1, 1),
            (25.0, 65.0, 0),
            (25.0, 65.1, 1),
        ] {
            let mut y = vec![m; 1000];
            y[500] = v;
            let (k, t) = kept(&y, false);
            assert_eq!((t.spike, k.contains(&500)), (n, n == 0), "{v}");
        }
        // the median is taken over the 300 s centred on the bin, not the whole file
        let mut y = vec![100.0; 1000];
        y[..300].fill(400.0);
        y[700] = 181.0;
        assert_eq!(kept(&y, false).1.spike, 1);
        // bin 500's window is j-150..j+149 = 150 bins of 25 and 150 of 100; its upper
        // median is 100, so no spike. A trailing or shifted window, or the lower
        // median, gives 25 and would flag it.
        let mut y = vec![25.0; 1000];
        y[500..650].fill(100.0);
        assert_eq!(kept(&y, false).1.spike, 0);
    }

    #[test]
    fn first_half_hour_in_the_bioreactor() {
        let y = vec![100.0; 2000];
        let (k, t) = kept(&y, true);
        assert_eq!((k[0], k.len(), t.settle), (1800, 200, 1800));
        assert_eq!(kept(&y, false).0.len(), 2000);
    }

    #[test]
    fn window_with_80_percent_kept_and_one_second_less_skipped() {
        for (spikes, kept) in [(60, 3), (61, 2)] {
            let mut y = vec![100.0; 900];
            y[300..300 + spikes].fill(1000.0);
            let (s, t) = bin(&y, 300, false, None).unwrap();
            assert_eq!((t.spike, t.kept, t.skipped), (spikes, kept, 3 - kept));
            if kept == 3 {
                assert_eq!((s.t[1], s.y[1], s.live[1]), (450.0 / 3600.0, 100.0, 240.0));
            }
        }
        // seconds past the end of the file do not survive
        assert_eq!(bin(&[100.0; 540], 300, false, None).unwrap().1.kept, 2);
        assert_eq!(bin(&[100.0; 539], 300, false, None).unwrap().1.skipped, 1);
    }

    #[test]
    fn probe_series_on_the_bin_grid() {
        let (pt, pv) = ([0.5, 1.0, 1.5, 2.0, 2.5], [10.0, 20.0, 30.0, 40.0, 50.0]);
        let (s, _) = bin(&[100.0; 7200], 3600, false, Some((&pt, &pv))).unwrap();
        assert_eq!((s.t.clone(), s.o), (vec![0.5, 1.5], vec![10.0 / 30.0, 1.0]));
        assert_eq!(on_grid(&pt, &pv, &[0.75, 2.5]).unwrap(), [15.0, 50.0]);
        assert!(on_grid(&pt, &pv, &[0.4]).is_err() && on_grid(&pt, &pv, &[2.6]).is_err());
        assert!(
            bin(
                &[100.0; 7200],
                3600,
                false,
                Some((&[0.5, 2.5], &[1.0, 2.0]))
            )
            .is_err()
        );
    }
}
