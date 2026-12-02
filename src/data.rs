//! Readers, exclusions and binning of docs/model-spec.md Section 9 item 1, for the
//! files of Section 1.1, the exclusions of Section 5.4 and the bins of Section 4.3.

use crate::Series;

/// Reads a delimited text file with no header into rows of numbers. sep is ';'
/// (decimal comma, the only dialect in which ',' is read as '.'), ',' (decimal point)
/// or a tab. A file with one row per series
/// (Fenton kinetics) is read the same way and its series taken as a row. A line with
/// a field that is not a finite number, or with a field count other than the first
/// line's, is an error naming the line.
pub fn read(text: &str, sep: char) -> Result<Vec<Vec<f64>>, String> {
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let row = line
            .split(sep)
            .map(|f| {
                match (if sep == ';' {
                    f.replace(',', ".")
                } else {
                    f.into()
                })
                .parse::<f64>()
                {
                    Ok(v) if v.is_finite() => Ok(v),
                    _ => Err(format!(
                        "line {}: field {f:?} is not a finite number",
                        i + 1
                    )),
                }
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

/// Seconds removed by each exclusion rule of Section 5.4 (different rules may overlap;
/// `after` counts each second once and not the seconds of a block), and windows kept
/// and skipped by the 80 % rule.
#[derive(Default)]
pub struct Tally {
    pub zero: usize,
    pub after: usize,
    pub spike: usize,
    pub settle: usize,
    pub kept: usize,
    pub skipped: usize,
}

/// The exclusions of Section 5.4 on counts y in 1 s bins: true for each removed second.
/// The zero-block and spike rules always apply; settle also removes the first 0.5 h
/// (files recorded in the bioreactor vessel). Rules are evaluated independently on the
/// raw series (A1.16).
pub fn mask(y: &[f64], settle: bool) -> (Vec<bool>, Tally) {
    let n = y.len();
    let mut out = vec![false; n];
    let mut tally = Tally::default();
    let mut j = 0;
    while j < n {
        let k = j + y[j..].iter().take_while(|&&c| c == 0.0).count();
        if k - j >= 10 {
            tally.zero += k - j;
            out[j..(k + 60).min(n)].fill(true);
        }
        j = k.max(j + 1);
    }
    tally.after = out.iter().filter(|&&o| o).count() - tally.zero;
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
    (out, tally)
}

/// Applies the exclusions of Section 5.4 (`mask`) and bins the rest by `grid`.
pub fn bin(
    y: &[f64],
    step: usize,
    settle: bool,
    po2: Option<(&[f64], &[f64])>,
) -> Result<(Series, Tally), String> {
    let (out, mut tally) = mask(y, settle);
    let s = grid(y, &out, step, po2)?;
    tally.kept = s.t.len();
    tally.skipped = y.len().div_ceil(step) - tally.kept;
    Ok((s, tally))
}

/// Bins counts y, with out the removed seconds, into windows of step seconds (300 or
/// 3600) aligned to the file start. A window is kept if at least 80 % of its step
/// seconds survive; seconds past the end of the file do not survive. Returns per kept
/// window its nominal centre (h), the mean rate over its surviving seconds (cps) and
/// those seconds, each with ln o (Section 5.5): o is the pO2 reading at its centre by
/// `oxygen` (po2 = probe times in h, values), or 1 without a probe.
pub fn grid(
    y: &[f64],
    out: &[bool],
    step: usize,
    po2: Option<(&[f64], &[f64])>,
) -> Result<Series, String> {
    let n = y.len();
    let mut s = Series {
        t: vec![],
        y: vec![],
        sec: vec![],
        approx: false,
    };
    for i in 0..n.div_ceil(step) {
        let rows: Vec<usize> = (i * step..((i + 1) * step).min(n))
            .filter(|&j| !out[j])
            .collect();
        if 5 * rows.len() >= 4 * step {
            let t: Vec<f64> = rows.iter().map(|&j| (j as f64 + 0.5) / 3600.0).collect();
            let o = match po2 {
                None => vec![1.0; t.len()],
                Some((pt, pv)) => oxygen(pt, pv, &t)?,
            };
            s.t.push((i as f64 + 0.5) * step as f64 / 3600.0);
            s.y.push(rows.iter().map(|&j| y[j]).sum::<f64>() / rows.len() as f64);
            s.sec
                .push(rows.into_iter().zip(o.iter().map(|o| o.ln())).collect());
        }
    }
    Ok(s)
}

/// Mean rate over the surviving rows that lie in [lo, hi) seconds (row k covers k s to
/// k + 1 s), if at least 80 % of the nominal hi - lo seconds survive (Section 5.4, A1.15);
/// rows outside the file do not survive. Otherwise an error naming the interval.
pub fn mean(y: &[f64], out: &[bool], lo: f64, hi: f64) -> Result<f64, String> {
    let rows = (lo.ceil().max(0.0) as usize..(hi.floor().max(0.0) as usize).min(y.len()))
        .filter(|&j| !out[j]);
    let (sum, k) = rows.fold((0.0, 0usize), |(s, k), j| (s + y[j], k + 1));
    match k > 0 && 5.0 * k as f64 >= 4.0 * (hi - lo) {
        true => Ok(sum / k as f64),
        false => Err(format!(
            "{k} of the {} s from {:.4} h to {:.4} h survive (80 % rule)",
            hi - lo,
            lo / 3600.0,
            hi / 3600.0
        )),
    }
}

/// Bins of the logarithmic fits of Section 4.5 (A1.18): bin m holds the rows k whose time
/// time(k) satisfies e_m <= t < e_(m+1), e_m = lo (hi/lo)^(m/bins), the last bin also t =
/// hi. A bin is kept if at least 80 % of the rows that fall in it survive; a bin in which
/// no row falls is dropped. The rows kept are stored as given, with ln o = 0.
pub fn log_bins(
    y: &[f64],
    out: &[bool],
    rows: std::ops::Range<usize>,
    time: impl Fn(usize) -> f64,
    (lo, hi, bins): (f64, f64, usize),
) -> Series {
    let e = |m: usize| lo * (hi / lo).powf(m as f64 / bins as f64);
    let mut all = vec![vec![]; bins];
    for k in rows.filter(|&k| k < y.len()) {
        let t = time(k);
        if let Some(m) =
            (0..bins).find(|&m| e(m) <= t && (t < e(m + 1) || (m + 1 == bins && t == hi)))
        {
            all[m].push(k);
        }
    }
    let mut s = Series {
        t: vec![],
        y: vec![],
        sec: vec![],
        approx: false,
    };
    for (m, r) in all.into_iter().enumerate() {
        let kept: Vec<usize> = r.iter().copied().filter(|&k| !out[k]).collect();
        if !kept.is_empty() && 5 * kept.len() >= 4 * r.len() {
            s.t.push(e(m));
            s.y.push(kept.iter().map(|&k| y[k]).sum::<f64>() / kept.len() as f64);
            s.sec.push(kept.into_iter().map(|k| (k, 0.0)).collect());
        }
    }
    s
}

/// o_r of Section 2.3 at the times (h): the probe reading (times pt in h, values pv)
/// interpolated by `on_grid`, divided by the mean of the raw samples with 1 h <= t <= 2 h.
/// That mean must exist and be finite and positive.
pub fn oxygen(pt: &[f64], pv: &[f64], times: &[f64]) -> Result<Vec<f64>, String> {
    let v = on_grid(pt, pv, times)?;
    let r: Vec<f64> = (0..pt.len())
        .filter(|&k| (1.0..=2.0).contains(&pt[k]))
        .map(|k| pv[k])
        .collect();
    let mean = r.iter().sum::<f64>() / r.len() as f64;
    if !(mean.is_finite() && mean > 0.0) {
        return Err(format!(
            "pO2 reference over 1-2 h is {mean}, not finite and positive"
        ));
    }
    Ok(v.iter().map(|v| v / mean).collect())
}

/// A probe series (times pt in h, strictly increasing; values pv, as many) linearly
/// interpolated at the grid times (h). A grid time outside the probe span is an error.
pub fn on_grid(pt: &[f64], pv: &[f64], grid: &[f64]) -> Result<Vec<f64>, String> {
    if pt.len() != pv.len() {
        return Err(format!("{} probe times, {} values", pt.len(), pv.len()));
    }
    if let Some(k) = pt
        .windows(2)
        .position(|p| p[0].partial_cmp(&p[1]) != Some(std::cmp::Ordering::Less))
    {
        return Err(format!("probe times not increasing at sample {}", k + 2));
    }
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
pub(crate) enum Kind {
    /// 1 s counts in column 2, column 1 the index in s; true if recorded in the bioreactor.
    Counts(bool),
    /// Probe file: time in h, pH, pO2, stirring, temperature.
    Probes,
    /// Row 1 the index in s, row 2 the counts.
    Rows,
}

/// The dataset files in scope of the readers, with delimiter and layout. The driver
/// names them by index: 0-2 runs a, b, c; 3-5 their probes; 6 the copy of run c (read by
/// `check` only); 7, 8 the 0.1 mM and 1 mM ascorbate runs; 9 S2; 10 S3; 11-22 the
/// Fenton files a-l.
pub(crate) const FILES: [(&str, char, Kind); 23] = [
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

/// Reads dataset file i of FILES under dir in its dialect, with the SHA-256 of its bytes.
pub fn load(dir: &str, i: usize) -> Result<(Vec<Vec<f64>>, String), String> {
    let (name, sep, _) = &FILES[i];
    let bytes = std::fs::read(format!("{dir}/{name}")).map_err(|e| format!("{name}: {e}"))?;
    let text = std::str::from_utf8(&bytes).map_err(|e| format!("{name}: {e}"))?;
    let rows = read(text, *sep).map_err(|e| format!("{name}: {e}"))?;
    Ok((rows, sha256(&bytes)))
}

/// SHA-256 of bytes (FIPS 180-4), in lower-case hex.
pub fn sha256(bytes: &[u8]) -> String {
    let mut k = [0u32; 64];
    let mut h = [0u32; 8];
    // the constants are the first 32 bits of the fractional parts of the cube roots of
    // the first 64 primes (k) and of the square roots of the first 8 (h)
    let primes: Vec<u64> = (2u64..)
        .filter(|n| (2..*n).all(|d| n % d != 0))
        .take(64)
        .collect();
    let frac = |x: f64| ((x - x.floor()) * 4294967296.0) as u32;
    for (i, &p) in primes.iter().enumerate() {
        k[i] = frac((p as f64).cbrt());
        if i < 8 {
            h[i] = frac((p as f64).sqrt());
        }
    }
    let mut m = bytes.to_vec();
    m.push(0x80);
    m.resize((m.len() + 8).div_ceil(64) * 64, 0);
    let n = m.len();
    m[n - 8..].copy_from_slice(&(8 * bytes.len() as u64).to_be_bytes());
    for c in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..64 {
            w[i] = if i < 16 {
                u32::from_be_bytes(c[4 * i..4 * i + 4].try_into().unwrap())
            } else {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1)
            };
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[0] = t1.wrapping_add(s0).wrapping_add(maj);
            v[4] = v[4].wrapping_add(t1);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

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
            ("1,5\t2\n", '\t', 1), // ',' is a decimal mark only after ';'
            ("1,5\n", '\t', 1),
        ] {
            let e = read(text, sep).unwrap_err();
            assert!(e.starts_with(&format!("line {line}:")), "{text:?}: {e}");
        }
        assert!(read("", ';').is_err());
    }

    /// Indices of the 1 s bins that survive, from a binning with step 1.
    fn kept(y: &[f64], settle: bool) -> (Vec<usize>, Tally) {
        let (s, t) = bin(y, 1, settle, None).unwrap();
        (s.sec.iter().flatten().map(|r| r.0).collect(), t)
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
        // a second block 20 s after the first: seconds 1000-1099 go, 20 of them zeros
        y[1009] = 0.0;
        y[1030..1040].fill(0.0);
        let (k, t) = kept(&y, false);
        assert_eq!((k.len(), t.zero, t.after), (2900, 20, 80));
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
                assert_eq!(
                    (s.t[1], s.y[1], s.sec[1].len()),
                    (450.0 / 3600.0, 100.0, 240)
                );
            }
        }
        // seconds past the end of the file do not survive
        assert_eq!(bin(&[100.0; 540], 300, false, None).unwrap().1.kept, 2);
        assert_eq!(bin(&[100.0; 539], 300, false, None).unwrap().1.skipped, 1);
    }

    #[test]
    fn probe_series_at_every_surviving_second() {
        let (pt, pv) = ([0.0, 1.0, 1.5, 2.0, 2.5], [10.0, 20.0, 30.0, 40.0, 50.0]);
        let (s, _) = bin(&[100.0; 7200], 3600, false, Some((&pt, &pv))).unwrap();
        // reference 30 (samples at 1, 1.5, 2 h); row j at (j + 0.5) s
        assert_eq!(
            (s.t.clone(), s.sec[0][0].0, s.sec[1].len()),
            (vec![0.5, 1.5], 0, 3600)
        );
        for (j, o) in [&s.sec[0][0], &s.sec[1][1800]] {
            let t = (*j as f64 + 0.5) / 3600.0;
            let p = if t < 1.0 {
                10.0 + 10.0 * t
            } else {
                20.0 + 20.0 * (t - 1.0)
            };
            assert!((o.exp() - p / 30.0).abs() < 1e-12, "{j} {o}");
        }
        // off the midpoint, so swapped weights fail (they give 26, 47 and 12.5)
        assert_eq!(
            on_grid(&pt, &pv, &[1.2, 2.2, 0.75, 0.0]).unwrap(),
            [24.0, 44.0, 17.5, 10.0]
        );
        assert!(on_grid(&pt, &pv, &[-0.1]).is_err() && on_grid(&pt, &pv, &[2.6]).is_err());
        for (pt, pv) in [
            (&[0.0, 2.5][..], &[1.0, 2.0][..]),    // no sample in 1-2 h
            (&[0.0, 1.0, 2.5], &[1.0, 0.0, 2.0]),  // reference 0
            (&[0.0, 1.0, 2.5], &[1.0, -3.0, 2.0]), // reference negative
            (&[0.0, 1.0, 2.0, 2.5], &[1.0, 1e308, 1e308, 2.0]), // reference overflows
            (&[0.0, 1.0, 2.5], &[1.0, 2.0]),       // lengths differ
            (&[0.0, 1.5, 1.0, 2.5], &[1.0, 2.0, 3.0, 4.0]), // not sorted
            (&[0.0, 1.0, 1.0, 2.5], &[1.0, 2.0, 3.0, 4.0]), // repeated time
        ] {
            assert!(
                bin(&[100.0; 7200], 3600, true, Some((pt, pv))).is_err(),
                "{pt:?} {pv:?}"
            );
        }
        assert!(on_grid(&[0.0, 1.0], &[1.0], &[0.5]).is_err());
        assert!(on_grid(&[1.0, 0.0], &[1.0, 2.0], &[0.5]).is_err());
    }
}
