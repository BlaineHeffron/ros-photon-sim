//! Driver of docs/model-spec.md Section 9 item 5, as amended through Amendment 6: the S2
//! calibration, the ladder and its secondary analyses (Section 4.3), the statistics and
//! verdicts of T1-T13 (Sections 4.5 and 6), the band of Section 2.4, the band of F (A5.8),
//! and the provenance record. Every fit is exact: a series read from a file never takes
//! approximate bin values (`bins`, A2.16).

use super::*;

/// Seconds in h hours; every time that Section 6 names is a whole second.
fn sec(h: f64) -> f64 {
    (h * 3600.0).round()
}

/// Centre of row j in h (A1.3).
fn mid(j: usize) -> f64 {
    (j as f64 + 0.5) / 3600.0
}

/// A file of 1 s counts: the counts, the seconds that Section 5.4 removes, and its kept
/// 300 s grid windows (A1.15).
struct Rec {
    y: Vec<f64>,
    out: Vec<bool>,
    w: Series,
}

impl Rec {
    fn new(y: Vec<f64>, settle: bool) -> Rec {
        let (out, _) = data::mask(&y, settle);
        let w = data::grid(&y, &out, 300, None).expect("no probe, no error");
        Rec { y, out, w }
    }

    /// ȳ over [lo, hi) s, under the 80 % rule on the nominal length.
    fn ybar(&self, lo: f64, hi: f64) -> Stat {
        data::mean(&self.y, &self.out, lo, hi)
    }

    /// ȳ(t): the 300 s centred on t s, not moved onto the grid (Section 5.4).
    fn at(&self, t: f64) -> Stat {
        self.ybar(t - 150.0, t + 150.0)
    }

    /// Grid index of kept window k.
    fn idx(&self, k: usize) -> f64 {
        (self.w.t[k] * 12.0).floor()
    }

    /// Kept grid windows whose centres lie in [lo, hi] s.
    fn inside(&self, lo: f64, hi: f64) -> Vec<usize> {
        let c = |k| (self.idx(k) + 0.5) * 300.0;
        (0..self.w.t.len())
            .filter(|&k| (lo..=hi).contains(&c(k)))
            .collect()
    }

    /// Time of kept window k where a line is fitted or carried forward (A2.9): the mean
    /// time of its surviving seconds, h.
    fn time(&self, k: usize) -> f64 {
        let r = &self.w.sec[k];
        r.iter().map(|&(j, _)| mid(j)).sum::<f64>() / r.len() as f64
    }

    /// t_d (Section 6.1, A1.23) in s: the edge shared by the two neighbouring kept
    /// windows with the most negative difference, both centres after `after` s; of
    /// equal differences the earlier. If no difference is negative, the smallest.
    fn t_d(&self, after: f64) -> Stat {
        let mut best: Option<(f64, f64)> = None;
        for k in 1..self.w.t.len() {
            let (i, d) = (self.idx(k - 1), self.w.y[k] - self.w.y[k - 1]);
            if self.idx(k) == i + 1.0 && (i + 0.5) * 300.0 > after && best.is_none_or(|b| d < b.0) {
                best = Some((d, (i + 1.0) * 300.0));
            }
        }
        best.map(|b| b.1).ok_or(format!(
            "t_d: no two neighbouring kept windows after {} h",
            num(after / 3600.0)
        ))
    }

    /// t_inj (Section 6.1) in s: the start of the first block of 10 or more zero counts.
    fn t_inj(&self) -> Stat {
        let k = self.y.windows(10).position(|w| w.iter().all(|&c| c == 0.0));
        k.map(|k| k as f64)
            .ok_or("t_inj: no zero-count block".into())
    }
}

/// A probe file: times (h), pH and pO2 (Section 1.1).
struct Probe {
    t: Vec<f64>,
    ph: Vec<f64>,
    po2: Vec<f64>,
}

/// Probe samples whose times lie in [lo, hi] h or within 1e-5 h of an end (A1.23).
fn samples(p: &Probe, lo: f64, hi: f64) -> Vec<usize> {
    (0..p.t.len())
        .filter(|&k| p.t[k] >= lo - 1e-5 && p.t[k] <= hi + 1e-5)
        .collect()
}

fn div(n: f64, d: f64, what: &str) -> Stat {
    match d == 0.0 {
        true => Err(format!("{what} is 0")),
        false => Ok(n / d),
    }
}

fn ln(x: f64, what: &str) -> Stat {
    match x > 0.0 {
        true => Ok(x.ln()),
        false => Err(format!("{what} = {} is not positive", num(x))),
    }
}

/// Unweighted least-squares line through the points (x, y): (intercept, slope).
fn line(p: &[(f64, f64)]) -> Result<(f64, f64), String> {
    let n = p.len() as f64;
    let mx = p.iter().map(|q| q.0).sum::<f64>() / n;
    let my = p.iter().map(|q| q.1).sum::<f64>() / n;
    let sxx: f64 = p.iter().map(|q| (q.0 - mx).powi(2)).sum();
    let sxy: f64 = p.iter().map(|q| (q.0 - mx) * (q.1 - my)).sum();
    match sxx > 0.0 {
        true => Ok((my - sxy / sxx * mx, sxy / sxx)),
        false => Err(format!(
            "a line through {} points: division by zero",
            p.len()
        )),
    }
}

fn any(v: &[Option<bool>]) -> Option<bool> {
    least(1, v)
}

fn num(v: f64) -> String {
    match v != 0.0 && !(1e-3..1e6).contains(&v.abs()) {
        true => format!("{v:.4e}"),
        false => format!("{v:.4}"),
    }
}

/// A fitted value, marked if it lies on a bound of its domain (Sections 2.3, 4.5).
fn on(v: f64, bounds: &[f64]) -> String {
    match bounds.contains(&v) {
        true => format!("{} (on bound)", num(v)),
        false => num(v),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Verdict {
    Pass,
    Fail,
    Inconclusive,
    NotComputable,
}

/// A row of the table of test outcomes.
struct Row {
    id: &'static str,
    stats: Vec<(String, Stat)>,
    pass: &'static str,
    fail: &'static str,
    v: Verdict,
    /// Fitted values and other context, reported beside the statistics.
    note: String,
}

/// The verdict from the pass and fail conditions, each None where a statistic it needs
/// is not computable and the condition could go either way (A1.21).
fn row(
    id: &'static str,
    (pass, fail): (&'static str, &'static str),
    stats: Vec<(String, Stat)>,
    p: Option<bool>,
    f: Option<bool>,
) -> Row {
    let v = match (p, f) {
        (Some(true), _) => Verdict::Pass,
        (_, Some(true)) => Verdict::Fail,
        (Some(false), Some(false)) => Verdict::Inconclusive,
        _ => Verdict::NotComputable,
    };
    Row {
        id,
        stats,
        pass,
        fail,
        v,
        note: String::new(),
    }
}

/// Eq. 1 with S = 0 on the bins of d, v = [F, A, T_e, t0]; None outside the domain of
/// Section 2.3 (F, A, t0 >= 0, T_e > 0), and below te_min of T_e (A5.2).
fn medium(d: &Series, v: &[f64], te_min: f64) -> Option<Vec<f64>> {
    let x = Fixed {
        f: v[0],
        t_e: v[2],
        t0: v[3],
        s: 0.0,
    };
    let ok = v[0] >= 0.0 && v[1] >= 0.0 && v[2] > 0.0 && v[2] >= te_min && v[3] >= 0.0;
    ok.then(|| means(d, |j, _| x.f + v[1] * ell(mid(j), &x)))
}

/// Fit of Eq. 1 with S = 0 at level s (S2 calibration; T1 (ii)), exact, from three
/// starting points committed before any dataset file was fitted (A1.13): F half the last
/// bin, A the first bin minus F (0 if negative), t0 = 0.25 h, and T_e = 0.5, 2 and 8 h.
/// polish: the S2 calibration, with the polish and T_e >= 1e-3 h (A5.2); T1 (ii) keeps the
/// search as registered.
fn fit_medium(d: &Series, s: f64, polish: bool) -> Fit {
    let f = 0.5 * d.y[d.y.len() - 1];
    let a = (d.y[0] - f).max(0.0);
    let starts = [0.5, 2.0, 8.0].map(|t_e| vec![f, a, t_e, 0.25]);
    let (k, te_min): (&[usize], f64) = if polish {
        (&[7, 8, 9, 10], TE_MIN)
    } else {
        (&[], 0.0)
    };
    fit_with(d, s, &starts, k, |v, _| medium(d, v, te_min))
}

/// F, A, T_e and t0 in full precision, so that every statistic can be recomputed from the
/// record; a value on a bound (T_e: te_min) is marked.
fn medium_params(f: &Fit, te_min: f64) -> String {
    let b = |v: f64, lo: f64| match v == lo {
        true => format!("{v} (on bound)"),
        false => format!("{v}"),
    };
    let v = &f.v;
    format!(
        "F = {}, A = {}, T_e = {} h, t0 = {} h",
        b(v[0], 0.0),
        b(v[1], 0.0),
        b(v[2], te_min),
        b(v[3], 0.0)
    )
}

/// The S2 calibration (Section 4.3, A1.12, A2.7, A5.2): Eq. 1 with S = 0 on the 1 h bins
/// of S2 at s = 0.05, with the polish. The fractional RMS of its residuals raises s if
/// above 0.05 (A1.24).
/// Returns the fit, the RMS and the quantities fixed for every later fit; an error if
/// fewer than 5 bins of 1 h survive, since a fit on dof <= 0 is not used.
fn calibrate_s2(s2: &Rec) -> Result<(Fit, f64, Fixed, usize), String> {
    let d = data::grid(&s2.y, &s2.out, 3600, None).expect("no probe, no error");
    if d.y.len() <= 4 {
        return Err(format!(
            "S2 calibration: {} bins of 1 h survive, no positive dof for F, A, T_e and t0",
            d.y.len()
        ));
    }
    let f = fit_medium(&d, S_SYS, true);
    let c = medium(&d, &f.v, TE_MIN).expect("a fit lies in its domain");
    let rms = c
        .iter()
        .zip(&d.y)
        .map(|(c, y)| ((y - c) / c).powi(2))
        .sum::<f64>();
    let rms = (rms / c.len() as f64).sqrt();
    let x = Fixed {
        f: f.v[0],
        t_e: f.v[2],
        t0: f.v[3],
        s: S_SYS.max(rms),
    };
    Ok((f, rms, x, d.y.len()))
}

/// chi2/dof of a fit with k free parameters on d (A1.18); not computable if dof <= 0.
fn per_dof(f: &Fit, d: &Series, k: usize) -> Stat {
    let dof = d.y.len() as f64 - k as f64;
    match dof > 0.0 {
        true => Ok(f.chi2 / dof),
        false => Err(format!("dof = {dof}, not positive")),
    }
}

/// T1: fits (i) F + A e^(-t/tau) and (ii) Eq. 1 with S = 0 to S2 on 30 logarithmic bins
/// from 0.5 h to the end of the file, s = 0.02 (Section 4.5, A1.18). Starts of (i), like
/// those of (ii): F half the last bin, A the first bin minus F carried back to t = 0,
/// tau = 0.5, 2 and 8 h.
fn t1(s2: &Rec) -> Row {
    let n = s2.y.len();
    let d = data::log_bins(
        &s2.y,
        &s2.out,
        0..n,
        |k| k as f64 + 0.5,
        (1800.0, n as f64, 30),
    );
    let text = (
        "chi2/dof > 2 for (i) and <= 2 for (ii)",
        "chi2/dof <= 2 for (i), or > 2 for (ii)",
    );
    if d.y.is_empty() {
        let e: Stat = Err("no logarithmic bin keeps 80 % of its rows".into());
        let stats = vec![
            ("chi2/dof (i)".into(), e.clone()),
            ("chi2/dof (ii)".into(), e),
        ];
        return row("T1", text, stats, None, None);
    }
    let f = 0.5 * d.y[d.y.len() - 1];
    let starts = [0.5, 2.0, 8.0].map(|tau| {
        let a = (d.y[0] - f).max(0.0) * (d.t[0] / 3600.0 / tau).exp();
        vec![f, a, tau]
    });
    let i = fit_with(&d, 0.02, &starts, &[], |v, _| {
        let ok = v[0] >= 0.0 && v[1] >= 0.0 && v[2] > 0.0;
        ok.then(|| means(&d, |j, _| v[0] + v[1] * (-mid(j) / v[2]).exp()))
    });
    let ii = fit_medium(&d, 0.02, false);
    let (ri, rii) = (per_dof(&i, &d, 3), per_dof(&ii, &d, 4));
    let pi = format!(
        "(i) F = {}, A = {}, tau = {} h",
        on(i.v[0], &[0.0]),
        on(i.v[1], &[0.0]),
        num(i.v[2])
    );
    let stats = vec![
        ("chi2/dof (i)".into(), ri.clone()),
        ("chi2/dof (ii)".into(), rii.clone()),
    ];
    let mut r = row(
        "T1",
        text,
        stats,
        all(&[is(&ri, |v| v > 2.0), is(&rii, |v| v <= 2.0)]),
        any(&[is(&ri, |v| v <= 2.0), is(&rii, |v| v > 2.0)]),
    );
    r.note = format!(
        "{} bins with data; {pi}; (ii) {}",
        d.y.len(),
        medium_params(&ii, 0.0)
    );
    r
}

/// R_r of T2: [ȳ(0.55 h) − ȳ(2.5 h)] / [ȳ(1.25 h) − ȳ(2.5 h)].
fn r_t2(f: &Rec) -> Stat {
    let (a, b, c) = (f.at(sec(0.55))?, f.at(sec(1.25))?, f.at(sec(2.5))?);
    div(a - c, b - c, "ȳ(1.25 h) − ȳ(2.5 h)")
}

/// T2 on S2 and run c; R_a and R_b are reported only.
fn t2(s2: &Rec, runs: [&Rec; 3]) -> Row {
    let (rs, rc) = (r_t2(s2), r_t2(runs[2]));
    let ratio = match (&rs, &rc) {
        (Ok(s), Ok(c)) => div(*c, *s, "R_S2"),
        _ => Err("R_S2 or R_c is not computable".into()),
    };
    let (p, f) = (
        is(&ratio, |v| (0.67..=1.5).contains(&v)),
        is(&ratio, |v| !(0.5..=2.0).contains(&v)),
    );
    let stats = vec![
        ("R_c/R_S2".into(), ratio),
        ("R_S2".into(), rs),
        ("R_c".into(), rc),
        ("R_a (reported only)".into(), r_t2(runs[0])),
        ("R_b (reported only)".into(), r_t2(runs[1])),
    ];
    row(
        "T2",
        ("0.67 <= R_c/R_S2 <= 1.5", "R_c/R_S2 < 0.5 or > 2"),
        stats,
        p,
        f,
    )
}

/// T3 on runs b and c (Section 6.2, A1.23): D_r from two centred windows, Omega_r the
/// largest fractional fall of pO2 over the pairs of raw samples in [t_d − 0.25 h,
/// t_d + 0.5 h], or 0 if none is positive.
fn t3(runs: [(&Rec, &Probe, &Stat); 2], f: &Stat) -> Row {
    let (mut stats, mut p, mut fl) = (vec![], vec![], vec![]);
    for ((r, pr, td), name) in runs.into_iter().zip(["b", "c"]) {
        let d = td.clone().and_then(|td| d_r(r, td, f.clone()?));
        let om = td.clone().and_then(|td| {
            let k = samples(pr, (td - sec(0.25)) / 3600.0, (td + sec(0.5)) / 3600.0);
            if k.len() < 2 {
                return Err(
                    "Omega: fewer than two pO2 samples in [t_d − 0.25 h, t_d + 0.5 h]".into(),
                );
            }
            let mut om = 0.0f64;
            for (a, &i) in k.iter().enumerate() {
                for &j in &k[a + 1..] {
                    om = om.max(1.0 - div(pr.po2[j], pr.po2[i], "pO2 at a sample")?);
                }
            }
            Ok(om)
        });
        p.extend([is(&d, |v| v > 0.5), is(&om, |v| v < 0.1)]);
        fl.push(match (&d, &om) {
            (Ok(d), Ok(o)) => Some(*d <= 2.0 * o + 0.1),
            _ => None,
        });
        stats.extend([(format!("D_{name}"), d), (format!("Omega_{name}"), om)]);
    }
    let text = (
        "D_r > 0.5 and Omega_r < 0.1 in both runs",
        "D_r <= 2 Omega_r + 0.1 in either run",
    );
    row("T3", text, stats, all(&p), any(&fl))
}

/// D_r of T3 (R-9): 1 − [ȳ(t_d + 0.5 h) − F] / [ȳ(t_d − 0.25 h) − F], t_d in s.
fn d_r(r: &Rec, td: f64, f: f64) -> Stat {
    let after = r.at(td + sec(0.5))? - f;
    let before = r.at(td - sec(0.25))? - f;
    div(after, before, "ȳ(t_d − 0.25 h) − F").map(|q| 1.0 - q)
}

/// The slope s_k of R-11 at sample k of the series x: the difference of the 3-sample
/// running means 3 samples (15 min) later and earlier, divided by 0.5 h (A1.23, A3.5).
fn slope(x: &[f64], k: usize) -> f64 {
    let rm = |k: usize| (x[k - 1] + x[k] + x[k + 1]) / 3.0;
    (rm(k + 3) - rm(k - 3)) / 0.5
}

/// t_pH of T4 in h (A1.23): the midpoint of the consecutive samples, both within 2 h of
/// t_d (s), with the largest increase of the pH slope; the slope at a sample is the
/// difference of the 3-sample running means 3 samples (15 min) later and earlier,
/// divided by 0.5 h. Of equal increases the earlier.
fn t_ph(p: &Probe, td: f64) -> Stat {
    let n = p.t.len();
    let mut best: Option<(f64, usize)> = None;
    for w in samples(p, td / 3600.0 - 2.0, td / 3600.0 + 2.0).windows(2) {
        let k = w[0];
        if w[1] == k + 1 && k >= 4 && k + 6 <= n {
            let inc = slope(&p.ph, k + 1) - slope(&p.ph, k);
            if best.is_none_or(|b| inc > b.0) {
                best = Some((inc, k));
            }
        }
    }
    let k = best.ok_or("t_pH: no pair of samples with both slopes")?.1;
    Ok((p.t[k] + p.t[k + 1]) / 2.0)
}

/// T4 on runs b and c: abs(t_pH − t_d) in h.
fn t4(runs: [(&Probe, &Stat); 2]) -> Row {
    let dt = runs.map(|(p, td)| {
        td.clone()
            .and_then(|td| Ok((t_ph(p, td)? - td / 3600.0).abs()))
    });
    let p = all(&dt.each_ref().map(|d| is(d, |v| v <= 0.25)));
    let f = any(&dt.each_ref().map(|d| is(d, |v| v > 0.5)));
    let note: Vec<String> = runs
        .iter()
        .zip(["b", "c"])
        .map(
            |((p, td), r)| match (*td).clone().and_then(|td| t_ph(p, td)) {
                Ok(t) => format!("t_pH,{r} = {t} h"),
                Err(e) => format!("t_pH,{r}: {e}"),
            },
        )
        .collect();
    let [b, c] = dt;
    let stats = vec![
        ("abs(t_pH − t_d), b".into(), b),
        ("abs(t_pH − t_d), c".into(), c),
    ];
    let text = ("abs(t_pH − t_d) <= 0.25 h in both", "> 0.5 h in either");
    let mut r = row("T4", text, stats, p, f);
    r.note = note.join("; ");
    r
}

/// λ_r (h⁻¹) and Â_r of T5 (Section 4.5, A1.19, A2.8, A2.9): Â by unweighted least
/// squares of F + A l̄ on the grid windows with centres in 0.5-2 h, 0 if negative; λ the
/// unweighted slope of ln(ȳ − F − Â l̄) against window time over centres in [t_d − 3 h,
/// t_d − 0.5 h].
fn lambda(r: &Rec, td: &Stat, x: &Fixed) -> (Stat, Stat) {
    let lb = |k: usize| {
        let s = &r.w.sec[k];
        s.iter().map(|&(j, _)| ell(mid(j), x)).sum::<f64>() / s.len() as f64
    };
    let ab = r
        .inside(sec(0.5), sec(2.0))
        .into_iter()
        .fold((0.0, 0.0), |(n, d), k| {
            (n + lb(k) * (r.w.y[k] - x.f), d + lb(k).powi(2))
        });
    let a = div(ab.0, ab.1, "the sum of l̄² over 0.5-2 h").map(|a| a.max(0.0));
    let big = a.clone().and_then(|a| {
        let td = td.clone()?;
        let net = |k: usize| ln(r.w.y[k] - x.f - a * lb(k), "ȳ − F − Â l̄ in a window");
        let pts = r.inside(td - sec(3.0), td - sec(0.5)).into_iter();
        let pts = pts
            .map(|k| Ok((r.time(k), net(k)?)))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(line(&pts)?.1)
    });
    (big, a)
}

/// T5 on runs a, b and c: Λ = λ t_d / ln 240. The note gives t_d, λ and Â of each run.
fn t5(runs: [&Rec; 3], tds: &[Stat; 3], x: &Result<Fixed, String>) -> Row {
    let (mut stats, mut note) = (vec![], vec![]);
    for (k, name) in ["a", "b", "c"].into_iter().enumerate() {
        let (l, a) = match x {
            Ok(x) => lambda(runs[k], &tds[k], x),
            Err(e) => (Err(e.clone()), Err(e.clone())),
        };
        let big = l
            .clone()
            .and_then(|l| Ok(l * tds[k].clone()? / 3600.0 / 240f64.ln()));
        stats.push((format!("Lambda_{name}"), big));
        let text = |s: Stat, f: &dyn Fn(f64) -> String| {
            s.map_or_else(|e| format!(": {e}"), |v| format!(" = {}", f(v)))
        };
        note.push(format!(
            "t_d,{name}{}; λ_{name}{}; Â_{name}{}",
            text(tds[k].clone(), &|v| format!("{} h", v / 3600.0)),
            text(l, &|v| format!("{v} h⁻¹")),
            text(a, &|v| format!("{} cps", on(v, &[0.0])))
        ));
    }
    let v: Vec<Option<bool>> = stats.iter().map(|s| is(&s.1, |v| v >= 0.85)).collect();
    let low: Vec<Option<bool>> = v.iter().map(|b| b.map(|b| !b)).collect();
    let text = (
        "Lambda_r >= 0.85 in all three",
        "Lambda_r < 0.85 in two or more",
    );
    let mut r = row("T5", text, stats, all(&v), least(2, &low));
    r.note = note.join("; ");
    r
}

/// Jump bin j, peak bin k_p and baseline B of a Fenton file (Section 6.1, A1.23).
fn jump(y: &[f64]) -> Result<(usize, usize, f64), String> {
    let mut first = y.get(..20).ok_or("fewer than 20 bins")?.to_vec();
    let m = *first.select_nth_unstable_by(10, f64::total_cmp).1;
    let j = y
        .iter()
        .position(|&c| c > 3.0 * m + 20.0)
        .ok_or("no injection jump")?;
    if j < 10 {
        return Err(format!("jump at bin {j}, fewer than 10 bins before it"));
    }
    let kp = (j..=(j + 15).min(y.len() - 1)).fold(j, |b, k| if y[k] > y[b] { k } else { b });
    Ok((j, kp, y[j - 10..j].iter().sum::<f64>() / 10.0))
}

const LETTERS: [&str; 12] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];

/// T6 on Fenton files a-i.
fn t6(fenton: &[Vec<f64>]) -> Row {
    let sum = |i: usize| -> Stat {
        let y = &fenton[i];
        let (j, _, b) = jump(y).map_err(|e| format!("file {}: {e}", LETTERS[i]))?;
        let r = y.get(j..j + 60).ok_or(format!(
            "file {}: fewer than 60 bins after the jump",
            LETTERS[i]
        ))?;
        Ok(r.iter().sum::<f64>() - 60.0 * b)
    };
    let g = |k: usize| (3 * k..3 * k + 3).map(sum).sum::<Stat>().map(|s| s / 3.0);
    let (g0, g7, g8) = (g(0), g(1), g(2));
    let q = (|| {
        let (g0, g7, g8) = (g0.clone()?, g7.clone()?, g8.clone()?);
        let ratio = div(g8 - g0, g7 - g0, "Σ(10⁷) − Σ(0)")?;
        ln(ratio, "[Σ(10⁸) − Σ(0)] / [Σ(10⁷) − Σ(0)]").map(|_| ratio.log10())
    })();
    let (p, f) = (
        is(&q, |v| (0.7..=1.3).contains(&v)),
        is(&q, |v| !(0.5..=1.5).contains(&v)),
    );
    let stats = vec![
        ("q".into(), q),
        ("Σ(0)".into(), g0),
        ("Σ(10⁷)".into(), g7),
        ("Σ(10⁸)".into(), g8),
    ];
    row("T6", ("0.7 <= q <= 1.3", "q < 0.5 or q > 1.5"), stats, p, f)
}

/// The 25 logarithmic bins of one Fenton file (T7, Section 4.5, A1.18), B, and the fits of
/// the power law [A, t_s, p] and of the exponential [A, tau], both at s = 0.05. Starts
/// committed before any dataset file was fitted (A1.13): A the first bin minus B (0 if
/// negative); power law t_s = 1, 10 and 100 s with p = 1; exponential tau = 10, 50 and
/// 200 s.
fn t7_file(y: &[f64]) -> Result<(Series, f64, Fit, Fit), String> {
    let (_, kp, b) = jump(y)?;
    let none = vec![false; y.len()];
    let d = data::log_bins(
        y,
        &none,
        kp + 1..kp + 401,
        |k| (k - kp) as f64,
        (1.0, 400.0, 25),
    );
    let a0 = (d.y.first().ok_or("no row after the peak")? - b).max(0.0);
    let t = |k: usize| (k - kp) as f64;
    let pl = fit_with(
        &d,
        S_SYS,
        &[1.0, 10.0, 100.0].map(|ts| vec![a0, ts, 1.0]),
        &[],
        |v, _| {
            let f = |k, _| b + v[0] * (1.0 + t(k) / v[1]).powf(-v[2]);
            (v[0] >= 0.0 && v[1] > 0.0).then(|| means(&d, f))
        },
    );
    let ex = fit_with(
        &d,
        S_SYS,
        &[10.0, 50.0, 200.0].map(|tau| vec![a0, tau]),
        &[],
        |v, _| {
            let f = |k, _| b + v[0] * (-t(k) / v[1]).exp();
            (v[0] >= 0.0 && v[1] > 0.0).then(|| means(&d, f))
        },
    );
    Ok((d, b, pl, ex))
}

/// T7 on Fenton files a-l.
fn t7(fenton: &[Vec<f64>]) -> Row {
    let fits = par(fenton.iter().map(|y| move || t7_file(y)));
    let (mut ps, mut rs, mut note) = (vec![], vec![], vec![]);
    for (f, l) in fits.into_iter().zip(LETTERS) {
        let (p, r) = match f {
            Ok((d, _, pl, ex)) => {
                note.push(format!(
                    "{l}: A = {}, t_s = {} s, power-law chi2/dof = {}, exponential A = {}, tau = {} s",
                    on(pl.v[0], &[0.0]),
                    num(pl.v[1]),
                    per_dof(&pl, &d, 3).map_or_else(|e| e, num),
                    on(ex.v[0], &[0.0]),
                    num(ex.v[1])
                ));
                let p = per_dof(&pl, &d, 3)
                    .map(|_| pl.v[2])
                    .and_then(|p| match pl.v[1] > 1e4 {
                        true => Err(format!(
                            "t̂_s = {} s is above 1e4 s; the fit returned p = {p} (A5.6)",
                            pl.v[1]
                        )),
                        false => Ok(p),
                    });
                let p = p.map_err(|e| format!("file {l}: power law, {e}"));
                let r = per_dof(&ex, &d, 2).map_err(|e| format!("file {l}: exponential, {e}"));
                (p, r)
            }
            Err(e) => (Err(format!("file {l}: {e}")), Err(format!("file {l}: {e}"))),
        };
        ps.push((format!("p_{l}"), p));
        rs.push((format!("exponential chi2/dof_{l}"), r));
    }
    let c = |v: &[(String, Stat)], f: fn(f64) -> bool| {
        v.iter().map(|s| is(&s.1, f)).collect::<Vec<_>>()
    };
    // median p (the seventh smallest of 12, Section 5.4) >= 1.7, with each p that is not
    // computable taken at -inf and at +inf (A1.21)
    let mut known: Vec<f64> = ps.iter().filter_map(|p| p.1.clone().ok()).collect();
    known.sort_by(f64::total_cmp);
    let u = 12 - known.len();
    let lo = if u > 6 {
        f64::NEG_INFINITY
    } else {
        known[6 - u]
    };
    let hi = known.get(6).copied().unwrap_or(f64::INFINITY);
    let med = if lo >= 1.7 {
        Some(true)
    } else if hi < 1.7 {
        Some(false)
    } else {
        None
    };
    let p = all(&[
        least(10, &c(&ps, |v| v <= 1.3)),
        least(10, &c(&rs, |v| v > 2.0)),
    ]);
    let f = any(&[med, least(3, &c(&rs, |v| v <= 2.0))]);
    let median = match u {
        0 => Ok(known[6]),
        _ => Err("a p is not computable".into()),
    };
    let stats = [vec![("median p".into(), median)], ps, rs].concat();
    let text = (
        "p <= 1.3 in at least 10 of 12 files, and the exponential has chi2/dof > 2 in at least 10",
        "median p >= 1.7, or the exponential is acceptable (chi2/dof <= 2) in more than 2 files",
    );
    let mut r = row("T7", text, stats, p, f);
    r.note = note.join("; ");
    r
}

/// T8 on Fenton files a-l: slope b of ln[ȳ(200-400 s after peak) − B] against
/// ln[peak − B].
fn t8(fenton: &[Vec<f64>]) -> Row {
    let pt = |(y, l): (&Vec<f64>, &str)| -> Result<(f64, f64), String> {
        let (_, kp, b) = jump(y).map_err(|e| format!("file {l}: {e}"))?;
        let late = y
            .get(kp + 200..=kp + 400)
            .ok_or(format!("file {l}: fewer than 400 bins after the peak"))?;
        let m = late.iter().sum::<f64>() / late.len() as f64;
        Ok((
            ln(y[kp] - b, &format!("file {l}: peak − B"))?,
            ln(m - b, &format!("file {l}: ȳ(200-400 s) − B"))?,
        ))
    };
    let pts = fenton
        .iter()
        .zip(LETTERS)
        .map(pt)
        .collect::<Result<Vec<_>, _>>();
    let b = pts.and_then(|p| line(&p)).map(|l| l.1);
    let (p, f) = (is(&b, |v| (0.6..=1.4).contains(&v)), is(&b, |v| v < 0.4));
    row(
        "T8",
        ("0.6 <= b <= 1.4", "b < 0.4"),
        vec![("b".into(), b)],
        p,
        f,
    )
}

/// The parts of T9: id, and the pass and fail conditions.
const T9: [(&str, (&str, &str)); 4] = [
    ("T9 (i)", ("L1 earns its place", "L1 does not")),
    (
        "T9 (ii)",
        ("ĉ_μ from the L1 fit on run a > 0.8", "ĉ_μ <= 0.8"),
    ),
    (
        "T9 (iii)",
        (
            "L2 (or L0+β if L1 fails) does not earn its place",
            "it earns its place",
        ),
    ),
    (
        "T9 (iv)",
        (
            "β̂ from run a, c_mu and β free, in [0, 2]",
            "β̂ outside [0, 2]",
        ),
    ),
];

/// T9 (i)-(iv) from the primary ladder, or why there is none (A5.3); each part not
/// computable where a fit it rests on is not converged (A4.7), or where its listed ends
/// disagree (A5.7). (iv) reads beta from the L2 fit, or, when L1 fails, from the run-a fit
/// with c_mu and beta free made for (iv) alone (A1.7).
fn t9(l: Result<&Ladder, &str>) -> Vec<Row> {
    let l = match l {
        Ok(l) => l,
        Err(e) => {
            let no =
                |&(id, text)| row(id, text, vec![("ladder".into(), Err(e.into()))], None, None);
            return T9.iter().map(no).collect();
        }
    };
    let s = &l.steps;
    let fall = |new: usize, old: usize| {
        let names = [
            "fall of chi2_b + chi2_c",
            "fall of chi2_b",
            "fall of chi2_c",
        ];
        names
            .map(String::from)
            .into_iter()
            .zip(falls(&s[new], &s[old], l.runs))
            .collect()
    };
    let not = |b: Option<bool>| b.map(|b| !b);
    // A5.7: the part is not computable, for the reason given
    let a57 = |mut r: Row, why: Option<String>| {
        if let Some(w) = why {
            r.stats.push(("listed ends (A5.7)".into(), Err(w)));
            r.v = Verdict::NotComputable;
        }
        r
    };
    // the listed ends of fit f, of rung r, at which cond differs from the reported end
    let differ = |f: &Fit, r: Rung, cond: &dyn Fn(Shape) -> bool| {
        let at: Vec<String> = (f.listed().iter().enumerate())
            .filter(|(_, e)| cond(split(e.0, r).0) != cond(split(&f.v, r).0))
            .map(|(j, e)| format!("listed end {} ({})", j + 1, point(e.0)))
            .collect();
        (!at.is_empty()).then(|| {
            format!(
                "the condition differs from the reported end at {}",
                at.join(", ")
            )
        })
    };
    let stop = format!(
        "whether L1 earns its place is not computable ({}), so the ladder stops (A4.7)",
        l.best().err().unwrap_or_default()
    );
    let c_mu = s[1].chi2(0, l.runs).map(|_| s[1].shape.c_mu);
    let beta: Stat = match (&l.iv, l.l1_earns) {
        (Some(f), _) if f.converged() => Ok(split(&f.v, L2).0.beta),
        (Some(_), _) => Err(format!(
            "the fit for T9 (iv) to run {} is not converged",
            l.runs[0]
        )),
        (None, Some(true)) => s[2].chi2(0, l.runs).map(|_| s[2].shape.beta),
        _ => Err(stop.clone()),
    };
    let iv_fit = match l.l1_earns {
        Some(true) => Some(&s[2].fits[0]),
        _ => l.iv.as_ref(),
    };
    let iii_stats = match l.l1_earns {
        Some(l1) => fall(2, usize::from(l1)),
        None => vec![("fall of chi2_b + chi2_c".into(), Err(stop))],
    };
    let mut iii = row(T9[2].0, T9[2].1, iii_stats, not(l.l2_earns), l.l2_earns);
    iii.note = match (l.l1_earns, l.l2_earns) {
        (Some(true), _) => "rung L2 on top of L1".into(),
        (Some(false), Some(true)) => "L1 failed: L0+β earned its place. That combination accepted a spurious oxygen term in 16 of 16 synthetic replicates (Section 4.1); not by itself evidence of an oxygen effect".into(),
        (Some(false), _) => "L1 failed: beta freed on top of L0 (L0+β, A1.7)".into(),
        (None, _) => String::new(),
    };
    let mut iv = row(
        T9[3].0,
        T9[3].1,
        vec![("β̂".into(), beta.clone())],
        is(&beta, |v| (0.0..=2.0).contains(&v)),
        is(&beta, |v| !(0.0..=2.0).contains(&v)),
    );
    if l.iv.is_some() {
        iv.note = "fit made for (iv) alone, not scored (A1.7)".into();
    }
    let in_range = |s: Shape| (0.0..=2.0).contains(&s.beta);
    vec![
        a57(
            row(T9[0].0, T9[0].1, fall(1, 0), l.l1_earns, not(l.l1_earns)),
            l.split[0].clone(),
        ),
        a57(
            row(
                T9[1].0,
                T9[1].1,
                vec![("ĉ_μ".into(), c_mu.clone())],
                is(&c_mu, |v| v > 0.8),
                is(&c_mu, |v| v <= 0.8),
            ),
            differ(&s[1].fits[0], L1, &|s| s.c_mu > 0.8),
        ),
        a57(iii, l.split[1].clone()),
        a57(iv, iv_fit.and_then(|f| differ(f, L2, &in_range))),
    ]
}

/// T10 on the 1 mM ascorbate file.
fn t10(r: &Rec, f: &Stat) -> Row {
    let rho = r.t_inj().and_then(|t| {
        let f = f.clone()?;
        let after = r.ybar(t + sec(0.5), t + sec(1.0))? - f;
        div(
            after,
            r.ybar(t - sec(0.5), t)? - f,
            "ȳ(t_inj − 0.5 h to t_inj) − F",
        )
    });
    let (p, fl) = (is(&rho, |v| v <= 0.1), is(&rho, |v| v > 0.2));
    row(
        "T10",
        ("rho <= 0.10", "rho > 0.20"),
        vec![("rho".into(), rho)],
        p,
        fl,
    )
}

/// T11 on the 0.1 mM ascorbate file (A1.23, A2.9): the line through ln(ȳ − F) against
/// window time over centres in [t_inj − 2 h, t_inj], carried forward as F plus its
/// exponential; E and D over the kept windows with centres after t_inj up to t_d. t_d is
/// taken among windows after both 6 h and t_inj + 0.5 h (Section 6.1).
fn t11(r: &Rec, f: &Stat) -> Row {
    let ti = r.t_inj();
    let td = ti.clone().and_then(|t| r.t_d((t + sec(0.5)).max(sec(6.0))));
    let ed = (|| {
        let (ti, td, f) = (ti.clone()?, td.clone()?, f.clone()?);
        let net = |k: usize| ln(r.w.y[k] - f, "ȳ − F in a reference window");
        let pts = r.inside(ti - sec(2.0), ti).into_iter();
        let pts = pts
            .map(|k| Ok((r.time(k), net(k)?)))
            .collect::<Result<Vec<_>, String>>()?;
        let (a, b) = line(&pts)?;
        let (mut e, mut d) = (0.0, 0.0);
        for k in r
            .inside(ti, td)
            .into_iter()
            .filter(|&k| (r.idx(k) + 0.5) * 300.0 > ti)
        {
            let x = r.w.y[k] - f - (a + b * r.time(k)).exp();
            (e, d) = (e + x.max(0.0) * 300.0, d + (-x).max(0.0) * 300.0);
        }
        div(e, d, "D")
    })();
    let (p, fl) = (is(&ed, |v| v <= 0.1), is(&ed, |v| v > 0.3));
    let h = |s: Stat| s.map(|s| s / 3600.0);
    let stats = vec![
        ("E/D".into(), ed),
        ("t_inj (h)".into(), h(ti)),
        ("t_d (h)".into(), h(td)),
    ];
    row("T11", ("E/D <= 0.1", "E/D > 0.3"), stats, p, fl)
}

/// T12 on S3 for t_g = 16 h and 17 h: the largest ȳ of the grid windows with centres in
/// [t_g, t_g + 3 h] over ȳ(t_g − 1 h to t_g).
fn t12(r: &Rec) -> Row {
    let ratio = |tg: f64| -> Stat {
        let tg = sec(tg);
        let w = r.inside(tg, tg + sec(3.0)).into_iter().map(|k| r.w.y[k]);
        let max = w
            .reduce(f64::max)
            .ok_or("no kept window in [t_g, t_g + 3 h]")?;
        div(max, r.ybar(tg - sec(1.0), tg)?, "ȳ(t_g − 1 h to t_g)")
    };
    let v = [ratio(16.0), ratio(17.0)];
    let p = all(&v.each_ref().map(|s| is(s, |v| v >= 1.5)));
    let f = all(&v.each_ref().map(|s| is(s, |v| v < 1.2)));
    let [a, b] = v;
    let stats = vec![
        ("ratio, t_g = 16 h".into(), a),
        ("ratio, t_g = 17 h".into(), b),
    ];
    row(
        "T12",
        ("ratio >= 1.5 for both t_g", "ratio < 1.2 for both"),
        stats,
        p,
        f,
    )
}

/// T13: the mean over the last 3600 rows of runs a, b, c and both ascorbate files (cps),
/// compared with 0.9 F and 0.8 F as Section 6.2 writes them, with no division.
fn t13(recs: [&Rec; 5], f: &Stat) -> Row {
    let names = ["a", "b", "c", "0.1 mM", "1 mM"];
    let m = recs.map(|r| {
        let n = r.y.len() as f64;
        r.ybar(n - 3600.0, n)
    });
    let at = |s: &Stat, c: fn(f64, f64) -> bool| f.as_ref().ok().and_then(|&f| is(s, |v| c(v, f)));
    let p = all(&m.each_ref().map(|s| at(s, |v, f| v >= 0.9 * f)));
    let fl = any(&m.each_ref().map(|s| at(s, |v, f| v < 0.8 * f)));
    let mut stats: Vec<(String, Stat)> = m
        .into_iter()
        .zip(names)
        .map(|(s, n)| (format!("ȳ(last hour) (cps), {n}"), s))
        .collect();
    if f.is_err() {
        stats.push(("F".into(), f.clone()));
    }
    let mut r = row(
        "T13",
        ("ȳ(last hour) >= 0.9 F in every file", "< 0.8 F in any file"),
        stats,
        p,
        fl,
    );
    if let Ok(f) = f {
        r.note = format!("F = {f} cps");
    }
    r
}

/// The band of Section 2.4 (A1.25, A2.6) in each 1 h bin of run d, for the rung and fit
/// of st on run k, with p the run's probe: U_i² = (τ_p ⟨dσ/dt⟩_i)² + (c̄ ⟨δ_O^(n_O+1)
/// σ⟩_i)², τ_p = 10 s, c̄ = max(1, abs(β̂)). dσ/dt of a second is σ at its end minus σ at
/// its start, over 1 s, with o interpolated at those times; δ_O = abs(ln o) at its centre.
fn band(d: &Series, p: &Probe, st: &Step, k: usize) -> Result<Vec<f64>, String> {
    let (s, n) = (st.shape, nuisance(&st.fits[k]));
    let n_o = 1 + i32::from(st.rung.beta);
    let cbar = s.beta.abs().max(1.0);
    let mut w = COLD;
    let mut sig = |t: f64, lo: f64| sigma(lo, growth(t, &s, n.t_half, &mut w), &s, &n);
    d.sec
        .iter()
        .map(|r| {
            let edges: Vec<f64> = r
                .iter()
                .flat_map(|&(j, _)| [j, j + 1].map(|e| e as f64 / 3600.0))
                .collect();
            let o = data::oxygen(&p.t, &p.po2, &edges)?;
            let (mut slope, mut dev) = (0.0, 0.0);
            for (i, &(j, lo)) in r.iter().enumerate() {
                slope +=
                    sig(edges[2 * i + 1], o[2 * i + 1].ln()) - sig(edges[2 * i], o[2 * i].ln());
                dev += lo.abs().powi(n_o) * sig(mid(j), lo);
            }
            let m = r.len() as f64;
            Ok((10.0 * slope / m).hypot(cbar * dev / m))
        })
        .collect()
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

/// Shape of a fit with its free parameters, marked on a bound where they lie on one.
fn shape_text(r: Rung, s: &Shape) -> String {
    let mut t = format!("μ₀ = {} h⁻¹, κ = {}", num(s.mu0), on(s.kappa, &[KAPPA_MIN]));
    if r.c_mu {
        t += &format!(", c_μ = {}", on(s.c_mu, &[0.0, 1.0]));
    }
    if r.beta {
        t += &format!(", β = {}", num(s.beta));
    }
    t
}

fn nuisance_text(f: &Fit) -> String {
    let n = nuisance(f);
    format!(
        "{}, {}, {}",
        on(n.a, &[0.0]),
        on(n.g, &[0.0]),
        num(n.t_half)
    )
}

/// A rung score, or "not computable" with the reason (A4.8).
fn stat_text(s: &Stat) -> String {
    match s {
        Ok(v) => num(*v),
        Err(e) => format!("not computable: {e}"),
    }
}

/// The rung of the band (A3.9), or why none is reported (A4.7): the best accepted rung
/// must be known and its fits on runs a, b and c converged.
fn band_rung(l: &Ladder) -> Result<&Step, String> {
    let b = l
        .best()
        .map_err(|e| format!("which rung is the best accepted is not computable: {e}"))?;
    (1..3).try_for_each(|k| b.chi2(k, l.runs).map(drop))?;
    Ok(b)
}

/// A point in full precision.
fn point(v: &[f64]) -> String {
    format!(
        "[{}]",
        v.iter().map(f64::to_string).collect::<Vec<_>>().join(", ")
    )
}

/// A certificate P (A4.5), NaN undefined.
fn p_text(p: f64) -> String {
    if p.is_nan() {
        "undefined".into()
    } else {
        num(p)
    }
}

/// The mark of a fit of the ladders (A4.7, A5.5).
fn mark(f: &Fit) -> &'static str {
    match (f.certified, f.converged()) {
        (true, _) => "converged at κ = 10⁶",
        (_, true) => "converged",
        _ => "not converged",
    }
}

/// How a fit of the ladders was searched (A4.8): the start reported, the ends within
/// 1e-6 of its chi2, the certificate P and the mark (A4.7); nested names the fits its
/// nested starts came from, in order. For a fit with kappa above 1000, the searched fit
/// and the certificate fit, and which is reported (A5.5).
fn search_text(f: &Fit, nested: &[&str]) -> String {
    let start = match f.start {
        i @ 0..3 => format!("fixed start {}", i + 1),
        i => format!("nested start from {}", nested[i - 3]),
    };
    let p_of = |g: &Fit| {
        p_text(g.p)
            + if !g.checks.is_empty() && !g.void {
                " (approximate)"
            } else {
                ""
            }
    };
    let p = p_of(f);
    let mut t = format!(
        "{start}, {} ends within 1e-6, P = {p}, {}",
        f.agree(),
        mark(f)
    );
    if let Some(a) = &f.alt {
        let (s, c) = if f.certified { (&**a, f) } else { (f, &**a) };
        let fit = |g: &Fit| {
            let m = if g.converged() {
                "converged"
            } else {
                "not converged"
            };
            let (v, c2, n) = (point(&g.v), g.chi2, g.agree());
            format!(
                "{v}, chi2 = {c2}, P = {}, {n} ends within 1e-6, {m}",
                p_of(g)
            )
        };
        let rep = if f.certified {
            "certificate"
        } else {
            "searched"
        };
        t += &format!(
            "; κ̂ above 1000 (A5.5): searched fit {}; certificate fit at κ = 10⁶ {}; the {rep} fit is reported",
            fit(s),
            fit(c)
        );
    }
    t
}

/// The listed ends of a calibration fit (A5.7), each with its point, chi2 and P, and the
/// held-out fits made for it, if any, on the runs named.
fn listed_text(f: &Fit, held: Option<&Vec<[Fit; 2]>>, runs: [&str; 3]) -> String {
    let e: Vec<String> = (f.listed().iter().enumerate())
        .map(|(j, (v, c, p))| {
            let h = held.map_or(String::new(), |h| {
                let g = |k: usize| {
                    format!(
                        "run {} chi2 = {}, {}",
                        runs[k + 1],
                        h[j][k].chi2,
                        search_text(&h[j][k], &[])
                    )
                };
                format!(", held out: {}; {}", g(0), g(1))
            });
            format!(
                "listed end {}: {}, chi2 = {c}, P = {}{h}",
                j + 1,
                point(v),
                p_text(*p)
            )
        })
        .collect();
    match e.is_empty() {
        true => "no listed end (A5.7)".into(),
        false => format!("listed ends (A5.7): {}", e.join("; ")),
    }
}

/// The table of rung scores: the primary ladder (run a calibrates) and the two secondary
/// ones (A1.24), with the fall of chi2 on the calibration run from the rung below (the
/// in-sample likelihood ratio), and the run-a fit made for T9 (iv) alone if L1 fails.
fn rungs(ls: &[Ladder]) -> String {
    let mut out = String::from(
        "| Calibration run | Rung | Shape, fitted on the calibration run | chi2, calibration | chi2, held out | Sum held out | Earns its place | Fall of chi2 on the calibration run | A, G (cps), t_half (h): calibration; held out | Search (A4.8, A5.5) and listed ends (A5.7): calibration; held out |\n|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for l in ls {
        let o = format!("{}, held out {} and {}", l.runs[0], l.runs[1], l.runs[2]);
        for (i, st) in l.steps.iter().enumerate() {
            let below = [None, Some(0), Some(usize::from(l.l1_earns == Some(true)))][i];
            let earn = below.map_or("–".into(), |_| match l.earns(i) {
                Ok(e) => yes(e).into(),
                Err(e) => format!("not computable: {e}"),
            });
            let fall = below.map_or("–".into(), |b| {
                let f = || -> Stat { Ok(l.steps[b].chi2(0, l.runs)? - st.chi2(0, l.runs)?) };
                stat_text(&f())
            });
            let sum = || -> Stat { Ok(st.chi2(1, l.runs)? + st.chi2(2, l.runs)?) };
            let f = &st.fits;
            out += &format!(
                "| {o} | {} | {} | {} | {}; {} | {} | {earn} | {fall} | {}; {}; {} | {}; {}; {}; {} |\n",
                rung_name(st.rung),
                shape_text(st.rung, &st.shape),
                num(f[0].chi2),
                num(f[1].chi2),
                num(f[2].chi2),
                stat_text(&sum()),
                nuisance_text(&f[0]),
                nuisance_text(&f[1]),
                nuisance_text(&f[2]),
                search_text(&f[0], below.map(|b| rung_name(l.steps[b].rung)).as_slice()),
                listed_text(&f[0], l.held[i].as_ref(), l.runs),
                search_text(&f[1], &[]),
                search_text(&f[2], &[]),
            );
        }
    }
    if let Some(f) = &ls[0].iv {
        out += &format!(
            "| a | c_μ and β free, for T9 (iv) only | {} | {} | – | – | not scored | – | {} | {}; {} |\n",
            shape_text(L2, &split(&f.v, L2).0),
            num(f.chi2),
            nuisance_text(f),
            search_text(f, &["L1", "L0+β"]),
            listed_text(f, None, ls[0].runs)
        );
    }
    out
}

fn verdict_text(v: Verdict) -> &'static str {
    match v {
        Verdict::Pass => "pass",
        Verdict::Fail => "fail",
        Verdict::Inconclusive => "inconclusive",
        Verdict::NotComputable => "not computable",
    }
}

/// The table of test outcomes.
fn outcomes(rows: &[Row]) -> String {
    let mut out = String::from(
        "| Test | Statistic | Pass | Fail | Verdict | Not computable |\n|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let mut stat: Vec<String> = r
            .stats
            .iter()
            .map(|(n, s)| match s {
                Ok(v) => format!("{n} = {v}"),
                Err(_) => format!("{n}: not computable"),
            })
            .collect();
        if !r.note.is_empty() {
            stat.push(format!("({})", r.note));
        }
        let why: Vec<String> = r
            .stats
            .iter()
            .filter_map(|(n, s)| s.as_ref().err().map(|e| format!("{n}: {e}")))
            .collect();
        out += &format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            r.id,
            stat.join("; "),
            r.pass,
            r.fail,
            verdict_text(r.v),
            why.join("; ")
        );
    }
    out
}

/// The provenance record: build, specification, seeds, control breaches (voided fits,
/// checked points with no q, largest q), and the SHA-256 of every file read, against the
/// value that readme (data/README.md) lists for it.
fn provenance(
    sums: &[(&str, String)],
    readme: &str,
    spec: &str,
    (voids, _, no_q, q): (usize, usize, usize, f64),
) -> String {
    let listed = |name: &str| {
        readme.lines().find_map(|l| {
            let f: Vec<&str> = l.split('\x60').collect();
            (f.len() >= 4 && f[1] == name).then(|| f[3].to_string())
        })
    };
    let mut out = format!(
        "## Provenance\n\n- Build: git commit {}\n- Specification: {spec}\n- Seeds: none (the driver draws no random numbers)\n- Control breaches (A2.15): {voids} voided fits, {no_q} checked points with no q, largest q {}. Every fit searched with exact bin values (Eq. 10).\n\n| File read | SHA-256 | Against data/README.md |\n|---|---|---|\n",
        env!("GIT_COMMIT"),
        num(q)
    );
    for (name, sha) in sums {
        let status = match listed(name) {
            Some(l) if &l == sha => "matches".into(),
            Some(l) => format!("DIFFERS: data/README.md lists {l}"),
            None => "not listed".into(),
        };
        out += &format!("| {name} | {sha} | {status} |\n");
    }
    out
}

/// The primary ladder (run a calibrates), with the run-a fit with c_mu and beta free
/// made for T9 (iv) only if L1 fails (A1.7), and the secondary ones (b, then c), at xs[0];
/// then the primary ladder at each further xs (A5.8); all in parallel.
fn ladders(series: &[Series], xs: &[Fixed]) -> Vec<Ladder> {
    let orders = [[0, 1, 2], [1, 0, 2], [2, 0, 1]];
    let jobs = xs.iter().enumerate().flat_map(|(i, x)| {
        let o = &orders[..if i == 0 { 3 } else { 1 }];
        o.iter().map(move |o| (*o, x))
    });
    par(jobs.map(|(o, x)| {
        let s = o.map(|k| series[k].clone());
        move || ladder(&s, x, o.map(|k| ["a", "b", "c"][k]), o[0] == 0)
    }))
}

/// Why F, T_e, t0 and s are not computable (A5.3).
const S2_OPEN: &str = "the S2 fit is not converged (A5.3)";

/// The band of F (A5.8): the row of the table for the fractional RMS r of the S2 fit, its
/// SD (cps) and [F−, F+]; or why no band is formed.
fn f_band(r: f64, x: &Result<Fixed, String>) -> Result<(f64, f64, [f64; 2]), String> {
    let x = x.as_ref().map_err(String::clone)?;
    let rows = [(0.005, 9.3), (0.01, 21.0), (0.02, 24.0), (0.05, 29.0)];
    let (row, sd) =
        (rows.into_iter().find(|w| w.0 >= r)).ok_or(format!("R = {} is above 0.05", num(r)))?;
    Ok((row, sd, [(x.f - 2.0 * sd).max(0.0), x.f + 2.0 * sd]))
}

/// The command `run <dir>`: reads the dataset under dir (laid out as data/README.md
/// describes; the copy of run c is not read), runs the S2 calibration, the three ladders
/// and every test, and returns the results and the provenance record.
pub fn run(dir: &str) -> Result<String, String> {
    let read: Vec<usize> = (0..23).filter(|&i| i != 6).collect();
    let files = read
        .iter()
        .map(|&i| data::load(dir, i))
        .collect::<Result<Vec<_>, _>>()?;
    let rows = |i: usize| &files[read.iter().position(|&r| r == i).expect("read")].0;
    let rec = |i: usize, settle| Rec::new(data::col(rows(i), 1), settle);
    let probe = |i: usize| {
        let r = rows(i);
        Probe {
            t: data::col(r, 0),
            ph: data::col(r, 1),
            po2: data::col(r, 2),
        }
    };
    let runs = [0, 1, 2].map(|i| rec(i, true));
    let probes = [3, 4, 5].map(probe);
    let asc = [7, 8].map(|i| rec(i, true));
    let (s2, s3) = (rec(9, true), rec(10, false));
    let fenton = (11..23)
        .map(|i| {
            rows(i)
                .get(1)
                .cloned()
                .ok_or(format!("{}: no second row", data::FILES[i].0))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let (cal, rms, x, cal_bins) = calibrate_s2(&s2)?;
    let fx = match cal.s2_converged() {
        true => Ok(x),
        false => Err(S2_OPEN.to_string()),
    };
    let fband = f_band(rms, &fx);
    let mut series = vec![];
    for (r, p) in runs.iter().zip(&probes) {
        series.push(data::grid(&r.y, &r.out, 3600, Some((&p.t, &p.po2)))?);
    }
    // the three ladders at F̂, then the primary ladder at F− and at F+ (A5.8)
    let fs = fband.iter().flat_map(|b| b.2.map(|f| Fixed { f, ..x }));
    let xs: Vec<Fixed> = fx.iter().copied().chain(fs).collect();
    let ls = ladders(&series, &xs);
    for (i, l) in ls.iter().enumerate() {
        l.check().map_err(|e| match i {
            3 | 4 => format!(
                "{e}, at {} = {} cps (A5.8)",
                ["F−", "F+"][i - 3],
                xs[i - 2].f
            ),
            _ => e,
        })?;
    }
    let tds = runs.each_ref().map(|r| r.t_d(sec(6.0)));
    // the tests that rest on F, T_e and t0, in their order: T3, T5, T9, T10, T11, T13
    let on_f = |x: &Result<Fixed, String>, l: Option<&Ladder>| {
        let f = x.as_ref().map(|x| x.f).map_err(String::clone);
        let b = (&runs[1], &probes[1], &tds[1]);
        let mut v = vec![
            t3([b, (&runs[2], &probes[2], &tds[2])], &f),
            t5(runs.each_ref(), &tds, x),
        ];
        v.extend(t9(l.ok_or(S2_OPEN)));
        v.extend([
            t10(&asc[1], &f),
            t11(&asc[0], &f),
            t13([&runs[0], &runs[1], &runs[2], &asc[0], &asc[1]], &f),
        ]);
        v
    };
    let mut f_rows = on_f(&fx, ls.first()).into_iter();
    let mut f_row = || f_rows.next().expect("a row");
    let mut tests = vec![
        t1(&s2),
        t2(&s2, runs.each_ref()),
        f_row(),
        t4([(&probes[1], &tds[1]), (&probes[2], &tds[2])]),
        f_row(),
        t6(&fenton),
        t7(&fenton),
        t8(&fenton),
    ];
    tests.extend((0..6).map(|_| f_row()));
    tests.extend([t12(&s3), f_row()]);

    // the band rests on the fits of the best accepted rung and the outcomes that made it
    // the best; if any is not converged or not computable, it is not reported (A4.7)
    let band = match fx.as_ref().map(|_| band_rung(&ls[0])) {
        Err(why) => format!("Not reported: {why}.\n"),
        Ok(Err(why)) => format!("Not reported (A4.7): {why}.\n"),
        Ok(Ok(best)) => {
            let mut bands = String::from(
                "| Run | Bin centre (h) | ȳ (cps) | C̄ (cps) | ȳ − C̄ (cps) | U (cps) |\n|---|---|---|---|---|---|\n",
            );
            for (k, name) in ["a", "b", "c"].into_iter().enumerate() {
                let (d, n) = (&series[k], nuisance(&best.fits[k]));
                let c =
                    bins(d, &best.shape, &n, &x, false).ok_or("band: fit outside its domain")?;
                for (i, u) in band(d, &probes[k], best, k)?.into_iter().enumerate() {
                    bands += &format!(
                        "| {name} | {} | {} | {} | {} | {} |\n",
                        num(d.t[i]),
                        num(d.y[i]),
                        num(c[i]),
                        num(d.y[i] - c[i]),
                        num(u)
                    );
                }
            }
            let rung = shape_text(best.rung, &best.shape);
            format!(
                "Best accepted rung of the primary ladder ({rung}), its fits on runs a, b and c.\n\n{bands}"
            )
        }
    };
    // the band of F (A5.8): the tests at F− and F+, and the verdicts that differ from F̂
    let f_sec = match &fband {
        Err(why) => format!("Not formed: {why}.\n"),
        Ok((row, sd, fs)) => {
            let mut t = format!(
                "R = {} lies in the row {row}: SD = {sd} cps, F− = {} cps, F+ = {} cps. T_e, t0 and s are those of the S2 calibration. The band adds output and decides nothing.\n\n",
                num(rms),
                fs[0],
                fs[1]
            );
            let mut flags = String::new();
            for (k, name) in ["F−", "F+"].into_iter().enumerate() {
                let rows = on_f(&Ok(xs[k + 1]), Some(&ls[k + 3]));
                for r in &rows {
                    let at = tests.iter().find(|t| t.id == r.id).expect("a row at F̂").v;
                    if at != r.v {
                        flags += &format!(
                            "- {} at {name}: {} (at F̂: {})\n",
                            r.id,
                            verdict_text(r.v),
                            verdict_text(at)
                        );
                    }
                }
                t += &format!(
                    "### At {name} = {} cps\n\n{}\n{}\n",
                    fs[k],
                    outcomes(&rows),
                    rungs(&ls[k + 3..k + 4])
                );
            }
            if flags.is_empty() {
                flags = "No verdict differs from its verdict at F̂.\n".into();
            }
            t + "### Flags\n\n" + &flags
        }
    };
    let sums: Vec<(&str, String)> = read
        .iter()
        .zip(&files)
        .map(|(&i, f)| (data::FILES[i].0, f.1.clone()))
        .collect();
    let ends: Vec<String> = (0..cal.ends.len())
        .map(|j| format!("({}, {})", cal.ends[j], p_text(cal.ps[j])))
        .collect();
    let s = match &fx {
        Ok(x) => format!(" = {}", num(x.s)),
        Err(e) => format!(": not computable, {e}"),
    };
    Ok(format!(
        "# Results\n\n## S2 calibration (Section 4.3)\n\n{}; chi2 = {} on {} bins of 1 h; fractional RMS of the residuals = {}; s for every cell-run fit{s}; search (A5.2): fixed start {} reported, ends (chi2, P) {}, {} (A5.3); band of F (A5.8): {}\n\n## Test outcomes\n\n{}\n## Rung scores\n\n{}\n## Band of Section 2.4\n\n{band}\n## Band of F (A5.8)\n\n{f_sec}\n{}",
        medium_params(&cal, TE_MIN),
        num(cal.chi2),
        cal_bins,
        num(rms),
        cal.start + 1,
        ends.join(", "),
        if cal.s2_converged() {
            "converged"
        } else {
            "not converged"
        },
        fband
            .as_ref()
            .map_or_else(|e| format!("none, {e}"), |b| format!("row {}", b.0)),
        outcomes(&tests),
        match ls.is_empty() {
            true => format!("Not computable: {S2_OPEN}.\n"),
            false => rungs(&ls[..3]),
        },
        provenance(
            &sums,
            include_str!("../data/README.md"),
            "docs/model-spec.md as amended through Amendment 6 (A6.1–A6.16)",
            breaches(ls.iter().flat_map(Ladder::fits))
        )
    ))
}

mod exclusion;
pub use exclusion::{RECORD, program};
pub mod study;

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of n 1 s counts y(j), no row removed by the 0.5 h rule.
    fn rec(n: usize, y: impl Fn(usize) -> f64) -> Rec {
        Rec::new((0..n).map(y).collect(), false)
    }

    /// The value of statistic i of r, which must be computable.
    fn val(r: &Row, i: usize) -> f64 {
        r.stats[i].1.clone().unwrap()
    }

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    use Verdict::*;

    #[test]
    fn t1_cases() {
        // Eq. 6 exactly, off the starting points of fit_medium (F = 100, A = 300, T_e = 1.3 h,
        // t0 = 0.4 h): (ii) fits to chi2 ~ 0, a single exponential cannot follow it. A zero
        // block takes 2060 of the about 7100 rows of bin 29 (with the 60 s after it): under
        // 80 % of the rows, so the bin is skipped and 29 remain.
        let n = 63_408;
        let x = Fixed {
            f: 100.0,
            t_e: 1.3,
            t0: 0.4,
            s: 0.0,
        };
        let e = |m: usize| 1800.0 * (n as f64 / 1800.0).powf(m as f64 / 30.0);
        let gap = e(29).ceil() as usize + 100;
        let medium = rec(n, |j| match j {
            _ if (gap..gap + 2000).contains(&j) => 0.0,
            _ => 100.0 + 300.0 * ell(mid(j), &x),
        });
        let r = t1(&medium);
        assert!(r.note.starts_with("29 bins with data"), "{}", r.note);
        assert!(
            val(&r, 0) > 2.0 && val(&r, 1) < 1e-3 && r.v == Pass,
            "{} {}",
            val(&r, 0),
            val(&r, 1)
        );
        // Eq. 6 times 1.06 and 0.94 in alternate bins: (ii) cannot follow the steps. At
        // s = 0.02 a residual of about 6 % weighs about (6/2)² per bin, so chi2/dof > 2; at
        // s = 0.05 it would weigh about (6/5)², and chi2/dof would be below 2
        let bin = |j: usize| (0..30).rev().find(|&m| j as f64 + 0.5 >= e(m)).unwrap_or(0);
        let wavy = rec(n, |j| {
            (100.0 + 300.0 * ell(mid(j), &x)) * if bin(j) % 2 == 0 { 1.06 } else { 0.94 }
        });
        let r = t1(&wavy);
        assert!(val(&r, 1) > 2.0 && r.v == Fail, "{}", val(&r, 1));
        let exp = rec(n, |j| 100.0 + 300.0 * (-mid(j) / 1.5).exp());
        let r = t1(&exp);
        assert!(val(&r, 0) < 1e-3 && r.v == Fail, "{}", val(&r, 0));
        // only the last four of the 30 bins keep rows: dof 0 for (ii), and 1 for (i), which
        // cannot follow values that alternate 1000, 100, 1000, 100. The zero block ends
        // 60 s before bin 26, so the 60 s after it fall in bin 25.
        let first = |m: f64| (1800.0 * 4f64.powf(m / 30.0) - 0.5).ceil() as usize; // first row of bin m
        let few = rec(7200, |j| {
            match (0..30).rev().find(|&m| j >= first(m as f64)) {
                _ if j < first(26.0) - 60 => 0.0,
                Some(m) if m % 2 == 0 => 1000.0,
                _ => 100.0,
            }
        });
        let r = t1(&few);
        assert!(r.note.starts_with("4 bins with data"), "{}", r.note);
        assert!(
            val(&r, 0) > 2.0
                && r.stats[1].1 == Err("dof = 0, not positive".into())
                && r.v == NotComputable
        );
        // three bins: dof −1 for (ii), not computable either (a negative chi2/dof is not
        // compared with 2)
        let mut y = few.y.clone();
        y[..first(27.0) - 60].fill(0.0);
        let r = t1(&Rec::new(y, false));
        assert!(r.note.starts_with("3 bins with data"), "{}", r.note);
        assert_eq!(r.stats[1].1, Err("dof = -1, not positive".into()));
        // every row removed (one zero block): no bin, so neither statistic is computable,
        // and the S2 calibration has no positive dof
        let none = Rec::new(vec![0.0; n], true);
        let r = t1(&none);
        assert!(r.v == NotComputable && r.stats.iter().all(|s| s.1.is_err()));
        assert!(calibrate_s2(&none).unwrap_err().contains("0 bins of 1 h"));
    }

    #[test]
    fn s2_calibration_raises_s_to_the_rms() {
        let x = Fixed {
            f: 100.0,
            t_e: 1.3,
            t0: 0.4,
            s: 0.0,
        };
        let model = |j: usize| 100.0 + 300.0 * ell(mid(j), &x);
        // exact: the RMS is ~ 0 and s stays 0.05; 16 bins of 1 h (the first and the last
        // fail the 80 % rule)
        let (f, rms, fx, bins) =
            calibrate_s2(&Rec::new((0..63_408).map(model).collect(), true)).unwrap();
        assert!(rms < 1e-4 && fx.s == S_SYS && bins == 16, "{rms} {bins}");
        assert!(
            near(f.v[0], 100.0, 1e-4) && near(f.v[2], 1.3, 1e-4),
            "{:?}",
            f.v
        );
        // 1.1 and 0.9 times Eq. 6 in alternate hours. The RMS is the plain root mean square
        // of the fractional residuals over the bins, (ȳ − C̄)/C̄ with C̄ from the fitted
        // values (A1.24, A2.7), and s takes it
        let y = (0..63_408).map(|j| model(j) * if j / 3600 % 2 == 0 { 1.1 } else { 0.9 });
        let s2 = Rec::new(y.collect(), true);
        let (f, rms, fx, _) = calibrate_s2(&s2).unwrap();
        let d = data::grid(&s2.y, &s2.out, 3600, None).unwrap();
        let fit = Fixed {
            f: f.v[0],
            t_e: f.v[2],
            t0: f.v[3],
            s: 0.0,
        };
        let c = means(&d, |j, _| f.v[0] + f.v[1] * ell(mid(j), &fit));
        // the calibration is weighted at s = 0.05, not at the raised s nor at T1's 0.02
        assert!(near(f.chi2, chi2(&d, Some(&c), S_SYS), 1e-12));
        let r: Vec<f64> = c.iter().zip(&d.y).map(|(c, y)| (y - c) / c).collect();
        let want = (r.iter().map(|r| r * r).sum::<f64>() / r.len() as f64).sqrt();
        assert!(
            rms > 0.05 && near(rms, want, 1e-12) && fx.s == rms,
            "{rms} {want}"
        );
        assert_eq!((fx.f, fx.t_e, fx.t0), (f.v[0], f.v[2], f.v[3]));
        // A3.15: 4 surviving bins of 1 h give the error, 5 a fit
        let hours = |h: usize| Rec::new((0..h * 3600).map(model).collect(), false);
        assert!(
            calibrate_s2(&hours(4))
                .unwrap_err()
                .contains("4 bins of 1 h")
        );
        assert_eq!(calibrate_s2(&hours(5)).unwrap().3, 5);
    }

    #[test]
    fn t_d_and_t_inj() {
        // 300 s windows at 2000 cps, then: a fall of 500 from window 71 (centre 5.96 h) to
        // window 72 (6.04 h), not both after 6 h; equal falls of 200 at 8 h and at 9 h, of
        // which the earlier is taken; a fall of 300 from window 115 to window 117 across
        // window 116, which a zero block in its first 10 s and the 60 s after leave with
        // 230 s, so it is skipped and 115 and 117 are not neighbours.
        let r = rec(40_000, |j| match (j, j / 300) {
            (34_800..34_810, _) => 0.0,
            (_, ..72) => 2000.0,
            (_, ..96) => 1500.0,
            (_, ..108) => 1300.0,
            (_, ..117) => 1100.0,
            _ => 800.0,
        });
        assert_eq!(r.t_d(sec(6.0)), Ok(sec(8.0)));
        // t_inj: five zeros at 1 h are not a block; the ten at 2 h are
        let mut y = vec![50.0; 10_000];
        y[3600..3605].fill(0.0);
        y[7200..7210].fill(0.0);
        assert_eq!(Rec::new(y, false).t_inj(), Ok(7200.0));
    }

    /// A file whose 300 s windows centred on 0.55, 1.25 and 2.5 h hold v[0], v[1], v[2],
    /// with 100 cps elsewhere.
    fn t2_file(v: [f64; 3]) -> Rec {
        let c = [1980, 4500, 9000];
        rec(10_000, |j| {
            (0..3)
                .find(|&i| j + 150 >= c[i] && j < c[i] + 150)
                .map_or(100.0, |i| v[i])
        })
    }

    #[test]
    fn t2_cases() {
        let s2 = t2_file([400.0, 200.0, 100.0]); // R_S2 = 300/100 = 3
        let other = t2_file([300.0, 200.0, 100.0]); // R = 2, reported only
        for (c, ratio, v) in [
            ([400.0, 200.0, 100.0], 1.0, Pass),               // R_c = 3
            ([800.0, 200.0, 100.0], 7.0 / 3.0, Fail),         // R_c = 7
            ([640.0, 200.0, 100.0], 1.8, Inconclusive),       // R_c = 5.4
            ([250.0, 100.0, 100.0], f64::NAN, NotComputable), // ȳ(1.25) = ȳ(2.5)
        ] {
            let c = t2_file(c);
            let r = t2(&s2, [&other, &other, &c]);
            assert_eq!(r.v, v);
            assert!(
                v == NotComputable || near(val(&r, 0), ratio, 1e-12),
                "{}",
                val(&r, 0)
            );
            assert!(near(val(&r, 3), 2.0, 1e-12) && near(val(&r, 1), 3.0, 1e-12));
        }
        // the window at 0.55 h loses 70 s to a zero block and the 60 s after: 230 of 300 s
        let mut y = t2_file([400.0, 200.0, 100.0]).y;
        y[1830..1840].fill(0.0);
        let r = t2(&s2, [&other, &other, &Rec::new(y, false)]);
        assert!(
            r.v == NotComputable
                && r.stats[2]
                    .1
                    .as_ref()
                    .unwrap_err()
                    .contains("230 of the 300 s")
        );
    }

    /// Run with t_d = 10 h: net (over F = 100) 1000 cps in the window centred on 9.75 h,
    /// net `after` in the one centred on 10.5 h; pO2 sampled every 300 s, 50 except that
    /// it falls by the fraction `fall` at 10.25 h.
    fn t3_run(after: f64, fall: f64) -> (Rec, Probe) {
        let r = rec(40_000, |j| match j {
            34_950..35_250 => 1100.0,
            37_650..37_950 => 100.0 + after,
            _ => 500.0,
        });
        let t: Vec<f64> = (0..200).map(|i| i as f64 / 12.0).collect();
        let po2 = t
            .iter()
            .map(|&t| {
                if t >= 10.25 {
                    50.0 * (1.0 - fall)
                } else {
                    50.0
                }
            })
            .collect();
        (
            r,
            Probe {
                ph: vec![7.0; 200],
                t,
                po2,
            },
        )
    }

    #[test]
    fn t3_cases() {
        let td: Stat = Ok(36_000.0);
        for (b, c, d_b, om_b, v) in [
            ((200.0, 0.0), (200.0, 0.0), 0.8, 0.0, Pass),
            ((600.0, 0.2), (200.0, 0.0), 0.4, 0.2, Fail), // 0.4 <= 2 (0.2) + 0.1
            ((200.0, 0.2), (200.0, 0.0), 0.8, 0.2, Inconclusive),
        ] {
            let (rb, pb) = t3_run(b.0, b.1);
            let (rc, pc) = t3_run(c.0, c.1);
            let r = t3([(&rb, &pb, &td), (&rc, &pc, &td)], &Ok(100.0));
            assert_eq!(r.v, v);
            assert!(
                near(val(&r, 0), d_b, 1e-12) && near(val(&r, 1), om_b, 1e-12),
                "{} {}",
                val(&r, 0),
                val(&r, 1)
            );
        }
        // Ω over every pair of raw samples in [t_d − 0.25 h, t_d + 0.5 h], samples within
        // 1e-5 h of an end included: those at 9.75 h and 10.5 h are moved 5e-6 h outwards.
        // pO2 100 at 9.58 h (before the interval), 80 at its start, 60 at 10 h, 40 at
        // 10.25 h, 70 at its end, 50 elsewhere. The largest fall is 80 to 40, 0.5. (The first
        // and last samples alone give 0.125; without the ends, 0.333; from t_d − 0.5 h, 0.6.)
        let (rb, mut pb) = t3_run(200.0, 0.0);
        let (rc, pc) = t3_run(200.0, 0.0);
        pb.t[117] -= 5e-6;
        pb.t[126] += 5e-6;
        for (k, v) in [
            (115, 100.0),
            (117, 80.0),
            (120, 60.0),
            (123, 40.0),
            (126, 70.0),
        ] {
            pb.po2[k] = v;
        }
        let r = t3([(&rb, &pb, &td), (&rc, &pc, &td)], &Ok(100.0));
        assert!(
            near(val(&r, 1), 0.5, 1e-12) && r.v == Fail,
            "{}",
            val(&r, 1)
        );
        // pO2 sampled every 2 h: no pair in [t_d − 0.25 h, t_d + 0.5 h], so Ω is not computable
        let (rb, _) = t3_run(200.0, 0.0);
        let sparse = Probe {
            t: (0..10).map(|i| 2.0 * i as f64 + 1.0).collect(),
            ph: vec![7.0; 10],
            po2: vec![50.0; 10],
        };
        let r = t3([(&rb, &sparse, &td), (&rc, &pc, &td)], &Ok(100.0));
        assert!(
            r.v == NotComputable
                && r.stats[1]
                    .1
                    .as_ref()
                    .unwrap_err()
                    .contains("fewer than two")
        );
        // ȳ(t_d − 0.25 h) = F in run c: D_c needs a division by zero
        let (rb, pb) = t3_run(200.0, 0.0);
        let (mut rc, pc) = t3_run(200.0, 0.0);
        rc.y[34_950..35_250].fill(100.0);
        let r = t3(
            [(&rb, &pb, &td), (&Rec::new(rc.y, false), &pc, &td)],
            &Ok(100.0),
        );
        assert!(r.v == NotComputable && r.stats[2].1.as_ref().unwrap_err().contains("is 0"));
    }

    #[test]
    fn t4_cases() {
        // pH 0 except 3 at 10 h (sample 120): running means 1 at samples 119-121, slopes
        // +2 at 116-118 and -2 at 122-124, increases of +2 from 115 to 116 and from 124 to
        // 125. The earlier wins: t_pH is midway between samples 115 and 116, 9.625 h.
        let t: Vec<f64> = (0..300).map(|i| i as f64 / 12.0).collect();
        let ph = (0..300).map(|i| if i == 120 { 3.0 } else { 0.0 }).collect();
        let p = Probe {
            po2: vec![50.0; 300],
            ph,
            t,
        };
        assert!(near(t_ph(&p, 36_000.0).unwrap(), 9.625, 1e-12));
        // a second spike, of 6 at 11.5 h (sample 138), gives increases of +4 from sample 133
        // to 134 and from 142 to 143, both within 2 h of t_d = 10 h: t_pH is midway between
        // 133 and 134, 11.125 h
        let ph2 = (0..300)
            .map(|i| match i {
                120 => 3.0,
                138 => 6.0,
                _ => 0.0,
            })
            .collect();
        let p2 = Probe {
            t: p.t.clone(),
            ph: ph2,
            po2: p.po2.clone(),
        };
        assert!(near(t_ph(&p2, 36_000.0).unwrap(), 11.125, 1e-12));
        let s = |h: f64| -> Stat { Ok(sec(h)) };
        for (b, c, v) in [
            (s(9.75), s(9.5), Pass),          // 0.125 h, 0.125 h
            (s(9.75), s(10.25), Fail),        // 0.125 h, 0.625 h
            (s(10.0), s(9.25), Inconclusive), // 0.375 h, 0.375 h
            (s(9.75), Err("t_d: none".into()), NotComputable),
        ] {
            assert_eq!(t4([(&p, &b), (&p, &c)]).v, v);
        }
        let r = t4([(&p, &s(10.25)), (&p, &s(9.25))]);
        assert!(near(val(&r, 0), 0.625, 1e-12) && near(val(&r, 1), 0.375, 1e-12));
    }

    /// A run with ȳ = F in 0.5-2 h (so Â = 0) and ȳ = F + e^(λ t) from 2 h on: every
    /// window is complete, so the slope of ln(ȳ − F) against window time is λ.
    fn t5_run(lambda: f64) -> Rec {
        rec(40_000, |j| {
            if j < 7200 {
                100.0
            } else {
                100.0 + (lambda * mid(j)).exp()
            }
        })
    }

    #[test]
    fn t5_cases() {
        let td: [Stat; 3] = [Ok(36_000.0), Ok(36_000.0), Ok(36_000.0)];
        let big = |l: f64| l * 10.0 / 240f64.ln();
        let (hi, lo) = (t5_run(0.6), t5_run(0.3)); // Λ = 1.0948 and 0.5474
        let mut flat = t5_run(0.6);
        flat.y[25_200..36_000].fill(100.0); // ȳ − F = 0 in the slope interval
        let flat = Rec::new(flat.y, false);
        for (runs, v) in [
            ([&hi, &hi, &hi], Pass),
            ([&lo, &hi, &lo], Fail),
            ([&hi, &lo, &hi], Inconclusive),
            ([&hi, &hi, &flat], NotComputable),
            ([&lo, &lo, &flat], Fail), // two below 0.85 whatever the third
        ] {
            let r = t5(runs, &td, &Ok(TRUTH_FIXED));
            assert_eq!(r.v, v);
            assert!(near(
                val(&r, 0),
                big(if std::ptr::eq(runs[0], &hi) { 0.6 } else { 0.3 }),
                1e-9
            ));
            assert!(r.note.contains("Â_a = 0.0000 (on bound) cps"), "{}", r.note);
        }
    }

    /// A run for T5 with Â = a and t_d = 10 h: every row is F + a l(t) plus, from 2 h, the
    /// value e^(g_k) of its window k, g_k = λ τ_k + d_k. τ_k is the mean time of the
    /// surviving seconds of window k: a zero block in the last 10 s of window 100 removes
    /// those 10 s and the first 60 s of window 101, so τ_100 is its centre − 5 s and τ_101
    /// its centre + 30 s; both windows are kept. d_k = 0.3 in windows 84 and 85, the first
    /// two of the slope interval (centres 7.04 h and 7.13 h), and 0 elsewhere. Returns the
    /// run and the points (τ_k, g_k) of the slope interval, windows 84-113.
    fn t5_rich(lambda: f64, a: f64) -> (Rec, Vec<(f64, f64)>) {
        let tau = |k: usize| {
            let shift = match k {
                100 => -5.0,
                101 => 30.0,
                _ => 0.0,
            };
            ((k as f64 + 0.5) * 300.0 + shift) / 3600.0
        };
        let g = |k: usize| lambda * tau(k) + if k == 84 || k == 85 { 0.3 } else { 0.0 };
        let r = rec(40_000, |j| match j {
            30_290..30_300 => 0.0,
            ..7200 => 100.0 + a * ell(mid(j), &TRUTH_FIXED),
            _ => 100.0 + a * ell(mid(j), &TRUTH_FIXED) + g(j / 300).exp(),
        });
        (r, (84..114).map(|k| (tau(k), g(k))).collect())
    }

    #[test]
    fn t5_slope_and_amplitude() {
        // Â = 300 from l̄; λ the least-squares slope through the points (τ_k, g_k)
        let (r, pts) = t5_rich(0.6, 300.0);
        let n = pts.len() as f64;
        let mx = pts.iter().map(|p| p.0).sum::<f64>() / n;
        let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
        let sxy: f64 = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
        let slope = sxy / pts.iter().map(|p| (p.0 - mx).powi(2)).sum::<f64>();
        let td: [Stat; 3] = [Ok(36_000.0), Ok(36_000.0), Ok(36_000.0)];
        let (l, a) = lambda(&r, &td[0], &TRUTH_FIXED);
        assert!(near(l.unwrap(), slope, 1e-9) && near(a.unwrap(), 300.0, 1e-9));
        let row = t5([&r, &r, &r], &td, &Ok(TRUTH_FIXED));
        assert!(near(val(&row, 0), slope * 10.0 / 240f64.ln(), 1e-9));
        assert!(row.note.starts_with("t_d,a = 10 h; λ_a = "), "{}", row.note);
        // a negative amplitude: Â = 0, on its bound
        let (r, _) = t5_rich(0.6, -20.0);
        assert_eq!(lambda(&r, &td[0], &TRUTH_FIXED).1, Ok(0.0));
    }

    /// A Fenton file: 100 counts for 40 s, then 100 + a for 60 s (the jump at bin 40),
    /// then 100 + late for the rest of 600 s.
    fn fenton_file(a: f64, late: f64) -> Vec<f64> {
        (0..600)
            .map(|k| match k {
                0..40 => 100.0,
                40..100 => 100.0 + a,
                _ => 100.0 + late,
            })
            .collect()
    }

    #[test]
    fn fenton_jump_peak_and_baseline() {
        // first 20 bins 100, 102, ..., 138: median 120 (the upper of the middle two),
        // threshold 3 × 120 + 20 = 380 (the lower median would give 374, 3 × (120 + 20)
        // 420). Bin 25 holds 377 and bin 30 400, so the jump is bin 30. After it 390, with
        // 5000 at bin 42 (12 s after the jump) and 9000 at bin 46 (16 s after). B is the
        // mean of bins 20-29, (9 × 100 + 377)/10.
        let mut y: Vec<f64> = (0..600)
            .map(|k| match k {
                0..20 => 100.0 + 2.0 * k as f64,
                20..30 => 100.0,
                _ => 390.0,
            })
            .collect();
        for (k, v) in [(25, 377.0), (30, 400.0), (42, 5000.0), (46, 9000.0)] {
            y[k] = v;
        }
        assert_eq!(jump(&y), Ok((30, 42, 127.7)));
        // equal peaks at 2 s and 9 s after the jump: the earlier
        for (k, v) in [(42, 390.0), (32, 5000.0), (39, 5000.0)] {
            y[k] = v;
        }
        assert_eq!(jump(&y).unwrap().1, 32);
    }

    #[test]
    fn t6_cases() {
        // Σ = 60 a per file; q = log10[(a8 − a0)/(a7 − a0)]
        let files = |a: [f64; 3]| {
            (0..12)
                .map(|i| fenton_file(a[(i / 3).min(2)], 1.0))
                .collect::<Vec<_>>()
        };
        for (a, q, v) in [
            ([1000.0, 2000.0, 11_000.0], 1.0, Pass),
            ([1000.0, 2000.0, 2500.0], 1.5f64.log10(), Fail),
            ([1000.0, 2000.0, 5000.0], 4f64.log10(), Inconclusive),
            ([1000.0, 1000.0, 5000.0], f64::NAN, NotComputable), // denominator 0
            ([1000.0, 2000.0, 500.0], f64::NAN, NotComputable),  // ratio negative
        ] {
            let r = t6(&files(a));
            assert_eq!(r.v, v, "{a:?}");
            assert!(
                v == NotComputable || near(val(&r, 0), q, 1e-12),
                "{}",
                val(&r, 0)
            );
            assert!(near(val(&r, 1), 60.0 * a[0], 1e-12));
        }
        let mut f = files([1000.0, 2000.0, 11_000.0]);
        f[4] = vec![100.0; 600]; // no jump in file e
        let r = t6(&f);
        assert!(
            r.v == NotComputable
                && r.stats[2]
                    .1
                    .as_ref()
                    .unwrap_err()
                    .contains("file e: no injection jump")
        );
    }

    /// A Fenton file with the jump and the peak at bin 40 and a power law after it,
    /// 100 + a (1 + t/2)^(-p), t the time since the peak.
    fn power_file(a: f64, p: f64) -> Vec<f64> {
        (0..600)
            .map(|k| {
                if k < 40 {
                    100.0
                } else {
                    100.0 + a * (1.0 + (k - 40) as f64 / 2.0).powf(-p)
                }
            })
            .collect()
    }

    /// 100 + 5000 e^(-t/100 s), t the time since the peak, the signal of every other row
    /// 15 % high and of the others 15 % low: the power law runs to t_s above 1e4 s, and the
    /// exponential is not acceptable (chi2/dof about 2.3).
    fn wiggly_exponential() -> Vec<f64> {
        let w = |k: usize| if k.is_multiple_of(2) { 1.15 } else { 0.85 };
        let e = |k: usize| 5000.0 * (-((k - 40) as f64) / 100.0).exp() * w(k);
        (0..600)
            .map(|k| 100.0 + if k < 40 { 0.0 } else { e(k) })
            .collect()
    }

    #[test]
    fn t7_scale_rule() {
        // A5.6: p of a file with t_s above 1e4 s is not computable; t_s and p are reported
        let mut f = vec![power_file(5000.0, 2.0); 5];
        f.extend(vec![wiggly_exponential(); 7]);
        let r = t7(&f);
        let why = r.stats[12].1.as_ref().unwrap_err();
        assert!(
            why.contains("file l: power law, t̂_s = 14153.")
                && why.contains("the fit returned p = 143.")
                && why.contains("(A5.6)"),
            "{why}"
        );
        assert!(r.stats[13..].iter().all(|s| s.1.clone().unwrap() > 2.0));
        // seven p not computable and five p = 2: the median lies anywhere (A3.2 (c)), no
        // exponential is acceptable, and no file can pass p <= 1.3, so T7 is not computable
        // where the fitted p (above 1.7) would have failed it
        assert_eq!(r.v, NotComputable);
        // six and six: the median is at least the smallest known p, 2, whatever the six
        // missing p are, so T7 fails by its bounds
        f[5] = power_file(5000.0, 2.0);
        assert_eq!(t7(&f).v, Fail);
    }

    #[test]
    fn t7_cases() {
        for (p, v) in [(0.8, Pass), (2.0, Fail), (1.5, Inconclusive)] {
            let r = t7(&vec![power_file(5000.0, p); 12]);
            assert_eq!(r.v, v, "{p}");
            assert!(near(val(&r, 0), p, 1e-4), "{}", val(&r, 0)); // the median p
            assert!(
                r.stats[13..].iter().all(|s| s.1.clone().unwrap() > 2.0),
                "{:?}",
                r.stats
            );
        }
        // three files without a jump: 9 of 12 p <= 1.3 known, the rest could be anything
        let mut f = vec![power_file(5000.0, 0.8); 12];
        f[9..].fill(vec![100.0; 600]);
        let r = t7(&f);
        assert!(r.v == NotComputable && r.stats[0].1.is_err());
        // six files with p = 1, five with p = 2, one without a jump: the median is 1 or 2
        // depending on the missing p, so whether it is >= 1.7 is unknown (A1.21)
        let mut f: Vec<_> = (0..11)
            .map(|i| power_file(5000.0, if i < 6 { 1.0 } else { 2.0 }))
            .collect();
        f.push(vec![100.0; 600]);
        assert_eq!(t7(&f).v, NotComputable);
        // six at p = 1 and six at p = 2: the median (seventh smallest) is 2, a fail
        let f: Vec<_> = (0..12)
            .map(|i| power_file(5000.0, if i < 6 { 1.0 } else { 2.0 }))
            .collect();
        assert_eq!(t7(&f).v, Fail);
        // file l ends 2 s after its peak: two bins, the power law has dof −1, so p_l and the
        // median are not computable
        let mut f = vec![power_file(5000.0, 0.8); 12];
        f[11].truncate(43);
        let r = t7(&f);
        assert!(
            r.stats[12]
                .1
                .as_ref()
                .unwrap_err()
                .contains("file l: power law, dof = -1")
        );
        assert!(r.stats[0].1.is_err());
        // an exponential decay is acceptable to the exponential fit: a fail
        let e: Vec<f64> = (0..600)
            .map(|k| {
                if k < 40 {
                    100.0
                } else {
                    100.0 + 5000.0 * (-((k - 40) as f64) / 30.0).exp()
                }
            })
            .collect();
        let r = t7(&vec![e; 12]);
        assert!(
            r.v == Fail && r.stats[13].1.clone().unwrap() < 1e-3,
            "{:?}",
            r.stats[13]
        );
    }

    #[test]
    fn t7_bins_and_fits() {
        // a power law with every other row 5 % high, so that neither fit is exact
        let y: Vec<f64> = power_file(5000.0, 0.8)
            .into_iter()
            .enumerate()
            .map(|(k, v)| if k > 40 && k % 2 == 0 { 1.05 * v } else { v })
            .collect();
        let (d, b, pl, ex) = t7_file(&y).unwrap();
        // 25 bins on t = 1-400 s after the peak (A1.18): the second and fourth hold no row,
        // so 23 remain; every row from t = 1 to t = 400 lies in one, t = 400 in the last
        let e = |m: f64| 400f64.powf(m / 25.0);
        assert!(
            d.t.len() == 23 && d.t[1] == e(2.0) && d.t[2] == e(4.0),
            "{:?}",
            d.t
        );
        let rows: Vec<usize> = d.sec.iter().flatten().map(|r| r.0).collect();
        assert_eq!(rows, (41..=440).collect::<Vec<_>>());
        assert_eq!(d.sec[22].last().unwrap().0, 440);
        // chi2 of each fit at s = 0.05 from its fitted values; chi2/dof of the exponential
        // on 23 − 2 dof
        let t = |k: usize| (k - 40) as f64;
        let c = means(&d, |k, _| {
            b + pl.v[0] * (1.0 + t(k) / pl.v[1]).powf(-pl.v[2])
        });
        assert!(pl.chi2 > 1.0 && near(pl.chi2, chi2(&d, Some(&c), 0.05), 1e-12));
        let c = means(&d, |k, _| b + ex.v[0] * (-t(k) / ex.v[1]).exp());
        assert!(near(ex.chi2, chi2(&d, Some(&c), 0.05), 1e-12));
        let r = t7(&vec![y; 12]);
        assert!(near(val(&r, 13), ex.chi2 / 21.0, 1e-12) && val(&r, 1) == pl.v[2]);
        // p = 0.5, 0.6, ..., 1.6 in files a-l: the median is the seventh smallest, 1.1
        let f: Vec<_> = (0..12)
            .map(|i| power_file(5000.0, 0.5 + 0.1 * i as f64))
            .collect();
        let r = t7(&f);
        assert!(
            near(val(&r, 0), 1.1, 1e-4) && r.v == Inconclusive,
            "{}",
            val(&r, 0)
        );
    }

    #[test]
    fn t8_cases() {
        // peak − B = a; ȳ(200-400 s after peak) − B = late = a^b, so the slope is b
        let a = [
            1000.0, 2000.0, 3000.0, 5000.0, 7000.0, 11_000.0, 13_000.0, 17_000.0, 19_000.0,
            23_000.0, 29_000.0, 31_000.0,
        ];
        for (b, v) in [
            (1.0, Pass),
            (0.0, Fail),
            (0.5, Inconclusive),
            (1.5, Inconclusive),
        ] {
            // the late level a^b at 300 s after the peak, on a ramp whose slope differs from
            // file to file: its mean over 200-400 s is a^b, over any other part it is not
            let f: Vec<Vec<f64>> = a
                .iter()
                .enumerate()
                .map(|(i, &a)| {
                    let c = if i % 2 == 0 { 0.4 } else { 0.0 };
                    let mut y = fenton_file(a, 0.0);
                    for (k, y) in y.iter_mut().enumerate().skip(100) {
                        *y = 100.0 + a.powf(b) * (1.0 + c * ((k - 40) as f64 - 300.0) / 100.0);
                    }
                    y
                })
                .collect();
            let r = t8(&f);
            assert!(r.v == v && near(val(&r, 0), b, 1e-9), "{b}: {:?}", r.stats);
        }
        let mut f: Vec<Vec<f64>> = a.iter().map(|&a| fenton_file(a, a)).collect();
        f[11] = fenton_file(1000.0, 0.0); // late level = B in file l
        let r = t8(&f);
        assert!(r.v == NotComputable && r.stats[0].1.as_ref().unwrap_err().contains("file l"));
    }

    /// A converged fit: three ends at its chi2, P = 0.
    fn fake(chi2: f64, v: Vec<f64>) -> Fit {
        Fit {
            v,
            chi2,
            ends: vec![chi2; 3],
            p: 0.0,
            ..Fit::default()
        }
    }

    /// A ladder with held-out chi2 (b, c) per step and the given shapes.
    fn fake_ladder(held: [(f64, f64); 3], c_mu: f64, beta: f64, l1: bool) -> Ladder {
        let step = |i: usize, rung: Rung| Step {
            rung,
            shape: Shape {
                mu0: 0.4,
                kappa: 0.5,
                // half in step 2, so that T9 (ii) must read step 1
                c_mu: [0.0, c_mu, 0.5 * c_mu][i],
                beta: if i == 2 { beta } else { 0.0 },
            },
            fits: [
                fake(10.0, vec![1.0, 2.0, 3.0]),
                fake(held[i].0, vec![1.0, 2.0, 3.0]),
                fake(held[i].1, vec![1.0, 2.0, 3.0]),
            ],
        };
        let base = if l1 { L1 } else { L0 };
        let steps = vec![
            step(0, L0),
            step(1, L1),
            step(2, Rung { beta: true, ..base }),
        ];
        let runs = ["a", "b", "c"];
        let l1_earns = earns(&falls(&steps[1], &steps[0], runs));
        assert_eq!(l1_earns, Some(l1));
        let l2_earns = earns(&falls(&steps[2], &steps[usize::from(l1)], runs));
        Ladder {
            runs,
            steps,
            l1_earns,
            l2_earns,
            ..Ladder::default()
        }
    }

    #[test]
    fn t9_cases() {
        // pass: L1 falls by 20 (10 in each run), L2 by 1; c_mu 0.9, β 0.5
        let l = fake_ladder([(50.0, 50.0), (40.0, 40.0), (39.5, 39.5)], 0.9, 0.5, true);
        let r = t9(Ok(&l));
        assert_eq!(r.iter().map(|r| r.v).collect::<Vec<_>>(), [Pass; 4]);
        assert_eq!(
            (val(&r[0], 0), val(&r[0], 1), val(&r[2], 0)),
            (20.0, 10.0, 1.0)
        );
        assert_eq!((val(&r[1], 0), val(&r[3], 0)), (0.9, 0.5));
        // fail: L1 falls by 8.9 only; c_mu 0.8; L0+β falls by 9 (9 included) and in
        // each run; β̂ from the extra fit, 2.5
        let mut l = fake_ladder(
            [(50.0, 50.0), (45.55, 45.55), (45.5, 45.5)],
            0.8,
            0.0,
            false,
        );
        l.iv = Some(fake(10.0, vec![0.4, 0.5, 0.9, 2.5, 1.0, 2.0, 3.0]));
        let r = t9(Ok(&l));
        assert_eq!(r.iter().map(|r| r.v).collect::<Vec<_>>(), [Fail; 4]);
        assert!(r[2].note.contains("16 of 16") && r[3].note.contains("alone"));
        assert_eq!(val(&r[3], 0), 2.5);
        // L1 falls in sum but not in run c: no
        let l = fake_ladder([(50.0, 50.0), (30.0, 50.0), (29.0, 49.0)], 0.9, 0.5, false);
        assert_eq!(t9(Ok(&l))[0].v, Fail);
        // the fit for (iv) not converged: (iv) is not computable and names it (A4.7)
        let mut l = l;
        l.iv = Some(Fit {
            p: f64::NAN,
            ..fake(10.0, vec![0.4, 0.5, 0.9, 2.5, 1.0, 2.0, 3.0])
        });
        let r = &t9(Ok(&l))[3];
        assert!(r.v == NotComputable && r.stats[0].1.as_ref().unwrap_err().contains("T9 (iv)"));
        // held-out fit of L1 on run c not converged (one end only): (i) is still decided
        // where the other fall decides it (A3.2), here L1 rises in run b
        let mut l = fake_ladder([(50.0, 50.0), (51.0, 30.0), (29.0, 29.0)], 0.9, 0.5, false);
        l.steps[1].fits[2].ends.truncate(1);
        l.l1_earns = earns(&falls(&l.steps[1], &l.steps[0], l.runs));
        assert_eq!(t9(Ok(&l))[0].v, Fail);
        // in the passing ladder: (i) is not computable and the ladder stops, so (iii) and
        // (iv) are too; (ii) rests on the calibration fit only and stands
        let mut l = fake_ladder([(50.0, 50.0), (40.0, 40.0), (39.5, 39.5)], 0.9, 0.5, true);
        l.steps[1].fits[2].ends.truncate(1);
        l.l1_earns = earns(&falls(&l.steps[1], &l.steps[0], l.runs));
        l.steps.truncate(2);
        l.l2_earns = None;
        let r = t9(Ok(&l));
        let v: Vec<_> = r.iter().map(|r| r.v).collect();
        assert_eq!(v, [NotComputable, Pass, NotComputable, NotComputable]);
        let why = |i: usize| r[i].stats[0].1.as_ref().unwrap_err().clone();
        assert!(
            why(0).contains("the L1 fit to run c is not converged"),
            "{}",
            why(0)
        );
        assert!(why(2).contains("ladder stops") && why(3).contains("ladder stops"));
        // A4.8: the table of the stopped ladder has two rows and names the fit
        let table = rungs(std::slice::from_ref(&l));
        assert_eq!(table.lines().count(), 4, "{table}");
        assert!(table.contains("not computable: the L1 fit to run c is not converged"));
        // the stopped ladder names the fit in (iii), (iv) and the band (A4.7, A4.8)
        let fit = "the L1 fit to run c is not converged";
        assert!(why(2).contains(fit) && why(3).contains(fit), "{}", why(2));
        assert!(band_rung(&l).unwrap_err().contains(fit));
        // the calibration fit of L1 not converged: every statistic formed from it is not
        // computable, (ii) included
        l.steps[1].fits[0].p = 2e-6;
        let r = t9(Ok(&l));
        assert!(
            r[1].v == NotComputable
                && r[1].stats[0]
                    .1
                    .as_ref()
                    .unwrap_err()
                    .contains("L1 fit to run a")
        );
        // the check of Section 4.3 (A4.3): an upper fit above the fit it started from
        let mut l = fake_ladder([(50.0, 50.0), (40.0, 40.0), (39.5, 39.5)], 0.9, 0.5, true);
        assert!(l.check().is_ok());
        // the band: reported for the best rung (L1) only while its three fits are converged
        assert!(band_rung(&l).is_ok_and(|b| b.rung.c_mu && !b.rung.beta));
        // P of an approximate search is named so (A4.5)
        let mut f = fake(1.0, vec![1.0, 2.0, 3.0]);
        (f.checks, f.p) = (vec![(0.0, 0.0)], 1e-9);
        assert!(search_text(&f, &[]).contains("P = 1.0000e-9 (approximate)"));
        f.p = f64::NAN;
        assert!(search_text(&f, &[]).contains("P = undefined (approximate)"));
        l.steps[1].fits[1].p = f64::NAN;
        assert!(
            band_rung(&l)
                .unwrap_err()
                .contains("the L1 fit to run b is not converged")
        );
        l.steps[1].fits[1].p = 0.0;
        l.steps[2].fits[0].chi2 = 10.5;
        let e = l.check().unwrap_err();
        assert!(
            e.contains("run a")
                && e.contains("L2 fit has chi2 10.5")
                && e.contains("10 of the L1 fit"),
            "{e}"
        );
    }

    #[test]
    fn t9_listed_ends() {
        let pass = || fake_ladder([(50.0, 50.0), (40.0, 40.0), (39.5, 39.5)], 0.9, 0.5, true);
        // (ii): a listed end of the L1 fit (0.5 above, P 0) with ĉ_μ = 0.7 (A5.7)
        let mut l = pass();
        let f = &mut l.steps[1].fits[0];
        let end = |c_mu: f64| vec![0.4, 0.5, c_mu, 1.0, 2.0, 3.0];
        (f.v, f.ends, f.ps) = (end(0.9), vec![10.0, 10.0, 10.5], vec![0.0; 3]);
        f.xs = vec![end(0.9), end(0.9), end(0.7)];
        let r = t9(Ok(&l));
        let why = r[1].stats[1].1.as_ref().unwrap_err();
        assert!(
            r[1].v == NotComputable && why.contains("listed end 1 ([0.4, 0.5, 0.7, 1, 2, 3])"),
            "{why}"
        );
        assert_eq!(val(&r[1], 0), 0.9);
        // at ĉ_μ = 0.85 the condition holds at the listed end too
        l.steps[1].fits[0].xs[2][2] = 0.85;
        assert_eq!(t9(Ok(&l))[1].v, Pass);
        // (i): a listed end of the L0 fit whose held-out fits make L1 rise in sum; its
        // held-out fits are given, so none is made
        let none = || Series {
            t: vec![],
            y: vec![],
            sec: vec![],
            approx: false,
        };
        let runs = [none(), none(), none()];
        let with_l0_end = |b: Fit, c: Fit| {
            let mut l = pass();
            let f = &mut l.steps[0].fits[0];
            (f.ends, f.ps) = (vec![10.0, 10.0, 10.5], vec![0.0; 3]);
            f.xs = vec![vec![0.4, 0.5, 1.0, 2.0, 3.0]; 3];
            l.held = [Some(vec![[b, c]]), Some(vec![]), None];
            l.combine(&runs, &TRUTH_FIXED, 0, 1);
            l
        };
        let l = with_l0_end(
            fake(35.0, vec![1.0, 2.0, 3.0]),
            fake(35.0, vec![1.0, 2.0, 3.0]),
        );
        let why = l.split[0].clone().unwrap();
        assert!(
            l.l1_earns.is_none()
                && why.contains("listed end 1 of L0 with the reported end of L1: earns false"),
            "{why}"
        );
        let r = t9(Ok(&l));
        assert!(r[0].v == NotComputable && r[0].stats[3].1.as_ref().unwrap_err() == &why);
        assert!(
            band_rung(&l).unwrap_err().contains(&why)
                && rungs(std::slice::from_ref(&l)).contains(&why)
        );
        // a held-out fit of a listed end not converged: the combination is undetermined,
        // which counts as differing, and the fit is named
        let open = Fit {
            p: f64::NAN,
            ..fake(55.0, vec![1.0, 2.0, 3.0])
        };
        let l = with_l0_end(open, fake(55.0, vec![1.0, 2.0, 3.0]));
        let why = l.split[0].clone().unwrap();
        assert!(
            why.contains("undetermined")
                && why.contains(
                    "the held-out fit to run b of listed end 1 of the L0 fit is not converged"
                ),
            "{why}"
        );
        // a held-out fit not converged where every combination is decided and agrees: (i)
        // stands (A5.7); here L1 rises in run b at the reported pair and at the listed end
        let mut l = fake_ladder([(50.0, 50.0), (51.0, 30.0), (29.0, 29.0)], 0.9, 0.5, false);
        let f = &mut l.steps[0].fits[0];
        (f.ends, f.ps) = (vec![10.0, 10.0, 10.5], vec![0.0; 3]);
        f.xs = vec![vec![0.4, 0.5, 1.0, 2.0, 3.0]; 3];
        let open = Fit {
            p: f64::NAN,
            ..fake(55.0, vec![1.0, 2.0, 3.0])
        };
        l.held = [
            Some(vec![[fake(40.0, vec![1.0, 2.0, 3.0]), open]]),
            Some(vec![]),
            None,
        ];
        l.combine(&runs, &TRUTH_FIXED, 0, 1);
        assert!(l.split[0].is_none() && l.l1_earns == Some(false));
        // held-out fits on which the listed end agrees: (i) stands
        let l = with_l0_end(
            fake(55.0, vec![1.0, 2.0, 3.0]),
            fake(55.0, vec![1.0, 2.0, 3.0]),
        );
        assert!(l.split[0].is_none() && l.l1_earns == Some(true));
    }

    #[test]
    fn run_with_the_s2_fit_not_converged() {
        // the S2 file a flat series at F = 100 with Poisson noise (A = 0), where T_e and t0
        // are not identified: not converged under A5.3 at this seed; the driver goes on
        let dir = temp("s2-open");
        write_dataset(
            &dir,
            [72_000, 72_000, 72_000, REAL[3], REAL[4], REAL[5], REAL[6]],
            7,
        );
        let rng = &mut StdRng::seed_from_u64(16);
        let flat =
            (0..REAL[5]).map(|j| format!("{j},{}\n", Poisson::new(100.0).unwrap().sample(rng)));
        std::fs::write(
            format!("{dir}/{}", data::FILES[9].0),
            flat.collect::<String>(),
        )
        .unwrap();
        let out = run(&dir).unwrap();
        // the run of Section 7 stops there, before any statistic of Section 3 (Section 7.1)
        let stop = program(&dir, RECORD).unwrap_err();
        assert_eq!(stop, format!("{}: {S2_OPEN}", exclusion::STOP));
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(
            out.lines()
                .any(|l| l.starts_with("F = ") && l.contains("not converged (A5.3)")),
            "{out}"
        );
        for t in [
            "T3", "T5", "T9 (i)", "T9 (ii)", "T9 (iii)", "T9 (iv)", "T10", "T11", "T13",
        ] {
            assert_eq!(cell(&out, t, 4), "not computable", "{t}");
        }
        for t in ["T1", "T2", "T4", "T6", "T7", "T8", "T12"] {
            assert_ne!(cell(&out, t, 4), "not computable", "{t}");
        }
        for s in [
            "## Rung scores",
            "## Band of Section 2.4",
            "## Band of F (A5.8)",
        ] {
            let body = out.split(s).nth(1).unwrap().split("\n## ").next().unwrap();
            assert!(body.contains(S2_OPEN), "{s}: {body}");
        }
    }

    #[test]
    fn s2_gate_and_band_of_f() {
        // T_e >= 1e-3 h in the S2 calibration (A5.2); T1 (ii) keeps T_e > 0
        let r = rec(4 * 3600, |_| 100.0);
        let d = data::grid(&r.y, &r.out, 3600, None).unwrap();
        let v = |t_e: f64| [100.0, 50.0, t_e, 0.25];
        assert!(
            medium(&d, &v(0.999e-3), TE_MIN).is_none() && medium(&d, &v(1e-3), TE_MIN).is_some()
        );
        assert!(medium(&d, &v(0.999e-3), 0.0).is_some() && POLISH[9].0 == TE_MIN);
        let f = Fit {
            v: v(1e-3).to_vec(),
            ..Fit::default()
        };
        assert!(medium_params(&f, TE_MIN).contains("T_e = 0.001 (on bound) h"));
        // the row of the band of F (A5.8): the smallest level at least R, no interpolation
        let x = Ok(TRUTH_FIXED);
        for (r, row, sd) in [
            (0.0, 0.005, 9.3),
            (0.005, 0.005, 9.3),
            (0.0051, 0.01, 21.0),
            (0.01, 0.01, 21.0),
            (0.015, 0.02, 24.0),
            (0.02, 0.02, 24.0),
            (0.03, 0.05, 29.0),
            (0.05, 0.05, 29.0),
        ] {
            assert_eq!(
                f_band(r, &x),
                Ok((row, sd, [100.0 - 2.0 * sd, 100.0 + 2.0 * sd])),
                "{r}"
            );
        }
        let low = Ok(Fixed {
            f: 50.0,
            ..TRUTH_FIXED
        });
        assert_eq!(f_band(0.03, &low).unwrap().2, [0.0, 108.0]); // F− = max(0, F̂ − 2 SD)
        // no band above 0.05, or with the S2 fit not converged (A5.3)
        assert!(
            f_band(0.0501, &x)
                .unwrap_err()
                .contains("R = 0.0501 is above 0.05")
        );
        assert_eq!(f_band(0.001, &Err(S2_OPEN.into())), Err(S2_OPEN.into()));
        // with the S2 fit not converged, what rests on F, T_e and t0 is not computable, with
        // the reason, and the statistics that do not rest on it stay (A5.3)
        let no: Stat = Err(S2_OPEN.into());
        let td: Stat = Ok(36_000.0);
        let (rb, pb) = t3_run(200.0, 0.0);
        let r = t3([(&rb, &pb, &td), (&rb, &pb, &td)], &no);
        assert!(r.v == NotComputable && r.stats[0].1 == no && r.stats[1].1.is_ok());
        let tds: [Stat; 3] = [td.clone(), td.clone(), td.clone()];
        let hi = t5_run(0.6);
        let r = t5([&hi, &hi, &hi], &tds, &Err(S2_OPEN.into()));
        assert!(r.v == NotComputable && r.stats.iter().all(|s| s.1 == no));
        assert!(r.note.contains("t_d,a = 10 h") && r.note.contains(S2_OPEN));
        assert!(t10(&asc_file(1100.0, 150.0), &no).stats[0].1 == no);
        assert!(t11(&t11_file(-50.0), &no).stats[0].1 == no);
        let ok = rec(10_000, |_| 95.0);
        let r = t13([&ok, &ok, &ok, &ok, &ok], &no);
        assert!(
            r.v == NotComputable
                && r.stats[4].1 == Ok(95.0)
                && r.stats[5].1 == no
                && r.note.is_empty()
        );
        for r in t9(Err(S2_OPEN)) {
            assert!(r.v == NotComputable && r.stats[0].1 == no, "{}", r.id);
        }
        for (r, v) in [
            (&t10(&asc_file(1100.0, 150.0), &no), NotComputable),
            (&t11(&t11_file(-50.0), &no), NotComputable),
        ] {
            assert_eq!(r.v, v);
        }
    }

    /// An ascorbate file with t_inj = 10 h: 600 cps up to 9.5 h, `before` cps from 9.5 h to
    /// 10 h, a zero block of 200 s, 1000 cps up to 10.5 h, `after` cps up to 11 h, then
    /// `after` + 500. Five zeros at 2 h are not a block.
    fn asc_file(before: f64, after: f64) -> Rec {
        rec(50_000, |j| match j {
            7200..7205 | 36_000..36_200 => 0.0,
            ..7200 | 7205..34_200 => 600.0,
            34_200..36_000 => before,
            36_200..37_800 => 1000.0,
            37_800..39_600 => after,
            _ => after + 500.0,
        })
    }

    #[test]
    fn t10_cases() {
        // rho = (after − F)/(before − F), F = 100
        for (after, rho, v) in [
            (150.0, 0.05, Pass),
            (400.0, 0.3, Fail),
            (250.0, 0.15, Inconclusive),
        ] {
            let r = t10(&asc_file(1100.0, after), &Ok(100.0));
            assert!(r.v == v && near(val(&r, 0), rho, 1e-12), "{after}");
        }
        assert_eq!(t10(&asc_file(100.0, 150.0), &Ok(100.0)).v, NotComputable);
        assert_eq!(t10(&rec(50_000, |_| 500.0), &Ok(100.0)).v, NotComputable); // no zero block
    }

    /// A 0.1 mM file, F = 100. A zero block from 35,990 s to 36,290 s (t_inj = 35,990 s)
    /// removes the last 10 s of window 119 and, with the 60 s after it, the first 50 s of
    /// window 121; both are kept. Each window k is constant: F + e^(g_k) up to the
    /// injection, g_k = ln 1000 − 0.5 (τ_k − 10 h) with τ_k the mean time of its surviving
    /// seconds, offset in ln by +0.2, −0.2, −0.2, +0.2 in windows 106-109: these leave the
    /// least-squares line through windows 96-119 on g, not the line through 108-119 alone.
    /// After it, the line carried forward less 100 cps in windows 121-131 and plus `up` in
    /// 132-143, then F + 10 from 12 h, so t_d = 12 h. Five zeros at 2 h are not a block.
    fn t11_file(up: f64) -> Rec {
        let tau = |k: usize| {
            let shift = match k {
                119 => -5.0,
                121 => 25.0,
                _ => 0.0,
            };
            ((k as f64 + 0.5) * 300.0 + shift) / 3600.0
        };
        let g = |k: usize| 1000f64.ln() - 0.5 * (tau(k) - 10.0);
        rec(50_400, |j| {
            let k = j / 300;
            let w = match k {
                106 | 109 => 0.2,
                107 | 108 => -0.2,
                _ => 0.0,
            };
            match (j, k) {
                (7200..7205 | 35_990..36_290, _) => 0.0,
                (_, ..121) => 100.0 + (g(k) + w).exp(),
                (_, ..132) => (g(k)).exp(),
                (_, ..144) => 100.0 + g(k).exp() + up,
                _ => 110.0,
            }
        })
    }

    #[test]
    fn t11_cases() {
        // D = 11 windows x 100 cps x 300 s; E = 12 x up x 300 s
        for (up, ed, v) in [
            (-50.0, 0.0, Pass),
            (50.0, 600.0 / 1100.0, Fail),
            (20.0, 240.0 / 1100.0, Inconclusive),
        ] {
            let r = t11(&t11_file(up), &Ok(100.0));
            assert!(
                r.v == v && near(val(&r, 0), ed, 1e-9),
                "{up}: {:?}",
                r.stats
            );
            assert!(near(val(&r, 1), 35_990.0 / 3600.0, 1e-12) && val(&r, 2) == 12.0);
        }
        // a fall of 2000 from window 123 to 124 (centre of 123 10.29 h), before t_inj + 0.5 h:
        // not t_d
        let mut y = t11_file(50.0).y;
        y[36_900..37_200].iter_mut().for_each(|c| *c += 2000.0);
        assert_eq!(val(&t11(&Rec::new(y, false), &Ok(100.0)), 2), 12.0);
        // t_inj = 3 h: a fall of 800 at 5 h lies after t_inj + 0.5 h but not after 6 h, so
        // t_d is the fall of 50 at 8 h
        let early = rec(36_000, |j| match j {
            10_800..11_000 => 0.0,
            ..10_800 | 11_000..18_000 => 1000.0,
            18_000..28_800 => 200.0,
            _ => 150.0,
        });
        assert_eq!(val(&t11(&early, &Ok(100.0)), 2), 8.0);
        let mut y = t11_file(50.0).y;
        y[36_350..39_600].fill(1500.0); // every window above the reference: D = 0
        assert_eq!(t11(&Rec::new(y, false), &Ok(100.0)).v, NotComputable);
        let mut y = t11_file(50.0).y;
        y[30_000..33_000].fill(100.0); // ȳ − F = 0 in reference windows
        assert_eq!(t11(&Rec::new(y, false), &Ok(100.0)).v, NotComputable);
    }

    #[test]
    fn t12_cases() {
        // 45 cps, and `up` cps from 17 to 19 h: both ratios up/45
        let s3 = |up: f64| {
            rec(133_769, move |j| {
                if (61_200..68_400).contains(&j) {
                    up
                } else {
                    45.0
                }
            })
        };
        for (up, v) in [(90.0, Pass), (50.0, Fail), (60.0, Inconclusive)] {
            let r = t12(&s3(up));
            assert!(
                r.v == v
                    && near(val(&r, 0), up / 45.0, 1e-12)
                    && near(val(&r, 1), up / 45.0, 1e-12)
            );
        }
        // 45 cps, 180 in 15.5-15.75 h and 90 in 18.5-18.75 h. For t_g = 16 h the largest
        // window in [16 h, 19 h] is 90 ([16 h, 18 h] holds none above 45, [15 h, 19 h] would
        // take 180), over ȳ(15-16 h) = (2700 × 45 + 900 × 180)/3600 = 78.75; for 17 h, 90/45
        let y = (0..133_769).map(|j| match j {
            55_800..56_700 => 180.0,
            66_600..67_500 => 90.0,
            _ => 45.0,
        });
        let r = t12(&Rec::new(y.collect(), false));
        assert!(near(val(&r, 0), 90.0 / 78.75, 1e-12) && near(val(&r, 1), 2.0, 1e-12));
        let mut y = s3(90.0).y;
        y[54_000..55_000].fill(0.0); // ȳ(15-16 h) keeps 2540 of 3600 s
        let r = t12(&Rec::new(y, false));
        assert!(r.v == NotComputable && r.stats[0].1.as_ref().unwrap_err().contains("80 % rule"));
    }

    #[test]
    fn t13_cases() {
        let f = |m: f64| rec(10_000, move |_| m);
        let (ok, low, mid_) = (f(95.0), f(70.0), f(85.0));
        for (one, v) in [(&ok, Pass), (&low, Fail), (&mid_, Inconclusive)] {
            let r = t13([&ok, &ok, one, &ok, &ok], &Ok(100.0));
            assert!(r.v == v && val(&r, 2) == one.y[0]);
        }
        let mut y = vec![95.0; 10_000];
        y[7000..8000].fill(0.0);
        let gap = Rec::new(y, false);
        assert_eq!(t13([&ok, &ok, &ok, &gap, &ok], &Ok(100.0)).v, NotComputable);
        assert_eq!(t13([&low, &ok, &ok, &gap, &ok], &Ok(100.0)).v, Fail);
        // either side of each threshold: < 0.8 F fails, >= 0.9 F passes
        for (m, v) in [
            (79.99, Fail),
            (80.0, Inconclusive),
            (89.99, Inconclusive),
            (90.0, Pass),
        ] {
            assert_eq!(t13([&ok, &ok, &f(m), &ok, &ok], &Ok(100.0)).v, v, "{m}");
        }
        // F = 0 (inside the domain of A1.5): ȳ >= 0.9 F holds, nothing is divided and every
        // statistic is finite
        let r = t13([&ok, &ok, &ok, &ok, &ok], &Ok(0.0));
        assert!(r.v == Pass && r.stats.iter().all(|s| s.1 == Ok(95.0)));
    }

    #[test]
    fn band_by_hand() {
        // one bin of three seconds at 10.5 h. pO2 is sampled every 300 s, 60 − 0.2 t, so
        // o = (60 − 0.2 t)/59.7, 59.7 being the mean of the samples in 1-2 h
        let p = Probe {
            t: (0..=240).map(|i| i as f64 / 12.0).collect(),
            ph: vec![7.0; 241],
            po2: (0..=240).map(|i| 60.0 - 0.2 * i as f64 / 12.0).collect(),
        };
        let o = |t: f64| (60.0 - 0.2 * t) / 59.7;
        let rows = [37_800, 37_801, 37_802];
        let d = Series {
            t: vec![10.5],
            y: vec![0.0],
            sec: vec![rows.iter().map(|&j| (j, o(mid(j)).ln())).collect()],
            approx: false,
        };
        let n = vec![100.0, 1000.0, 12.0];
        // U² = (τ_p ⟨dσ/dt⟩)² + (c̄ ⟨δ_O^(n_O + 1) σ⟩)², τ_p = 10 s: n_O = 0 and c̄ = 1 without
        // β; n_O = 1 and c̄ = max(1, abs β) = 1.5 with β = −1.5
        for (rung, beta, power, cbar) in
            [(L1, 0.0, 1, 1.0), (Rung { beta: true, ..L1 }, -1.5, 2, 1.5)]
        {
            let s = Shape {
                mu0: 0.4,
                kappa: 0.5,
                c_mu: 0.9,
                beta,
            };
            let nu = Nuisance {
                a: n[0],
                g: n[1],
                t_half: n[2],
            };
            let sig = |t: f64| {
                sigma(
                    o(t).ln(),
                    growth(t, &s, nu.t_half, &mut COLD.clone()),
                    &s,
                    &nu,
                )
            };
            let h = |j: usize| j as f64 / 3600.0;
            let slope = rows.iter().map(|&j| sig(h(j + 1)) - sig(h(j))).sum::<f64>() / 3.0;
            let dev = rows
                .iter()
                .map(|&j| o(mid(j)).ln().abs().powi(power) * sig(mid(j)));
            let dev = dev.sum::<f64>() / 3.0;
            let fit = || fake(0.0, n.clone());
            let st = Step {
                rung,
                shape: s,
                fits: [fit(), fit(), fit()],
            };
            let u = band(&d, &p, &st, 0).unwrap();
            assert!(
                near(u[0], (10.0 * slope).hypot(cbar * dev), 1e-9),
                "{} {slope} {dev}",
                u[0]
            );
        }
    }

    #[test]
    fn ladders_calibrate_on_each_run_and_fit_beta_when_l1_fails() {
        // truth c_mu = 0, so L1 has nothing to find; synthetic, so the search may approximate
        let s = Shape {
            mu0: 0.4,
            kappa: 0.5,
            c_mu: 0.0,
            beta: 0.0,
        };
        // seed 5: every fit converged, so whether L1 earns is computable (A4.7); at seeds
        // 1-4, L1 runs to kappa above 1e7 on some calibration run, where c_mu is not
        // identified, and is marked not converged
        let mut rng = StdRng::seed_from_u64(5);
        let series =
            TRUTH_RUNS.map(|(n, d)| synth(&s, &n, &TRUTH_FIXED, d, 72_000, &mut rng, true));
        let ls = ladders(&series, &[TRUTH_FIXED]);
        assert!(ls.iter().flat_map(Ladder::fits).all(Fit::converged));
        assert_eq!(ls[0].l1_earns, Some(false));
        // the run-a fit with c_mu and beta free: shape of four, three nuisances; in the
        // primary ladder only
        assert_eq!(ls[0].iv.as_ref().expect("the fit of T9 (iv)").v.len(), 7);
        assert!(ls[1].iv.is_none() && ls[2].iv.is_none());
        // ladder k calibrates on run k and holds out the other two in order: its L0 step is
        // the L0 step scored on [k, then the others in file order]
        for (l, o) in ls.iter().zip([[0, 1, 2], [1, 0, 2], [2, 0, 1]]) {
            let s = score(&o.map(|k| series[k].clone()), L0, &TRUTH_FIXED, &[]);
            for (a, b) in l.steps[0].fits.iter().zip(&s.fits) {
                assert_eq!(a.v, b.v, "{o:?}");
            }
        }
    }

    #[test]
    fn statistics_print_in_full() {
        // a value 4e-5 above a threshold must not print as the threshold
        let r = row("T", ("", ""), vec![("rho".into(), Ok(0.10004))], None, None);
        assert!(outcomes(&[r]).contains("| rho = 0.10004 |"));
    }

    #[test]
    fn three_valued_counts() {
        let (t, f, u) = (Some(true), Some(false), None);
        assert_eq!(least(2, &[t, t, u]), t);
        assert_eq!(least(2, &[t, f, u]), u);
        assert_eq!(least(2, &[f, f, u]), f);
        assert_eq!(
            (all(&[t, u]), all(&[f, u]), any(&[t, u]), any(&[f, u])),
            (u, f, t, u)
        );
    }

    #[test]
    fn sha256_of_known_vectors() {
        let e = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(data::sha256(b""), e);
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(data::sha256(b"abc"), abc);
        // two blocks; and a message whose padding needs a block of its own (56 bytes)
        let two = "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1";
        assert_eq!(
            data::sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            two
        );
        let a64 = "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb";
        assert_eq!(data::sha256(&[b'a'; 64]), a64);
        // the padding boundaries (55 bytes: one block; 63 bytes: two) and a million bytes;
        // digests from sha256sum
        let a55 = "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318";
        assert_eq!(data::sha256(&[b'a'; 55]), a55);
        let a63 = "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34";
        assert_eq!(data::sha256(&[b'a'; 63]), a63);
        let million = "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0";
        assert_eq!(data::sha256(&vec![b'a'; 1_000_000]), million);
    }

    #[test]
    fn provenance_reports_each_file_against_the_readme() {
        let readme =
            "| \x60x.csv\x60 | \x60aa11\x60 | role |\n| \x60y.csv\x60 | \x60bb22\x60 | role |\n";
        let sums = [
            ("x.csv", "aa11".into()),
            ("y.csv", "cc33".into()),
            ("z.csv", "dd44".into()),
        ];
        let p = provenance(
            &sums,
            readme,
            "docs/model-spec.md as amended through Amendment 6 (A6.1–A6.16)",
            (1, 0, 2, 0.004),
        );
        assert!(p.contains("| x.csv | aa11 | matches |"), "{p}");
        assert!(
            p.contains("| y.csv | cc33 | DIFFERS: data/README.md lists bb22 |"),
            "{p}"
        );
        assert!(p.contains("| z.csv | dd44 | not listed |"), "{p}");
        assert!(
            p.contains(&format!("git commit {}", env!("GIT_COMMIT")))
                && !env!("GIT_COMMIT").is_empty()
        );
        assert!(
            p.contains("as amended through Amendment 6 (A6.1–A6.16)\n")
                && p.contains("Seeds: none")
        );
        assert!(
            p.contains("1 voided fits, 2 checked points with no q, largest q 0.0040"),
            "{p}"
        );
        // every file of the dataset is listed in the real README
        let readme = include_str!("../data/README.md");
        for (name, _, _) in data::FILES {
            assert!(
                provenance(&[(name, "0".into())], readme, "s", (0, 0, 0, 0.0)).contains("DIFFERS"),
                "{name}"
            );
        }
    }

    /// Lengths in rows of runs a, b, c, the 0.1 mM and 1 mM ascorbate runs, S2 and S3:
    /// those of the dataset (structural table, Section A).
    pub(crate) const REAL: [usize; 7] = [85_043, 71_170, 62_142, 74_199, 96_583, 63_408, 133_769];

    /// Fenton amplitudes A of files a-l (synthetic truth): 0, 10^7, 10^8, 10^9 cells.
    const FENTON_A: [f64; 4] = [4000.0, 5000.0, 14_000.0, 8000.0];

    /// Synthetic truth of the dataset: the truth of the recovery check (SHAPE, TRUTH_FIXED,
    /// TRUTH_RUNS) for runs a, b, c (k = 0, 1, 2); k = 3, both ascorbate runs, takes the
    /// nuisances of run b.
    const SHAPE: Shape = Shape {
        mu0: 0.4,
        kappa: 0.5,
        c_mu: 0.9,
        beta: 0.0,
    };
    fn truth(k: usize) -> Nuisance {
        TRUTH_RUNS[if k == 3 { 1 } else { k }].0
    }

    /// Ascorbate truth: injection at 10 h; the source is multiplied by `q` from then on.
    const INJ: usize = 36_000;

    /// Mean of the true rate over rows [lo, hi) of run k (3: an ascorbate run with q).
    fn true_mean(k: usize, q: f64, lo: usize, hi: usize) -> f64 {
        let (x, n, mut w) = (TRUTH_FIXED, truth(k), COLD);
        let c = |j: usize, w: &mut (f64, f64, f64)| {
            let src = sigma(0.0, growth(mid(j), &SHAPE, n.t_half, w), &SHAPE, &n);
            x.f + n.a * ell(mid(j), &x) + src * if j >= INJ { q } else { 1.0 }
        };
        (lo..hi).map(|j| c(j, &mut w)).sum::<f64>() / (hi - lo) as f64
    }

    /// Writes a synthetic dataset under dir with the names, dialects and layouts of the
    /// real files (Section 1.1), from known truth; len are the lengths, as in REAL.
    /// Runs a, b, c: `record` with SHAPE and `truth` (Poisson counts, 5 % systematic per
    /// 1 h bin, synthetic pO2), and pH 7.2 − 1.6 u. Ascorbate runs: `truth(3)`, the source
    /// multiplied by 0.25 (0.1 mM) or 0 (1 mM) from INJ, after a zero block of 187 or 285
    /// s; no probe. S2: F + 150 l(t). S3: 45 cps, 135 cps from 17 to 19 h. Fenton: 100
    /// cps, then from bin 40 100 + A (1 + t/2 s)^(-0.8). Counts are Poisson draws.
    pub(crate) fn write_dataset(dir: &str, len: [usize; 7], seed: u64) {
        let rng = &mut StdRng::seed_from_u64(seed);
        let x = TRUTH_FIXED;
        let draw = |c: f64, rng: &mut StdRng| Poisson::new(c).unwrap().sample(rng);
        let put = |i: usize, text: String| {
            let p = format!("{dir}/{}", data::FILES[i].0);
            std::fs::create_dir_all(std::path::Path::new(&p).parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        let lines = |y: &[f64], sep: &str| {
            y.iter()
                .enumerate()
                .map(|(j, c)| format!("{j}{sep}{c}\n"))
                .collect::<String>()
        };
        for k in 0..3 {
            let n = truth(k);
            let (y, pt, pv) = record(&SHAPE, &n, &x, TRUTH_RUNS[k].1, len[k], rng);
            put(k, lines(&y, ";"));
            let mut w = COLD;
            let probe = pt.iter().zip(&pv).map(|(&t, &o)| {
                let ph = 7.2 - 1.6 * growth(t, &SHAPE, n.t_half, &mut w).0;
                format!("{t:.6};{ph:.4};{:.4};178;30\n", 60.0 * o).replace('.', ",")
            });
            put(k + 3, probe.collect());
        }
        for (i, (q, gap)) in [(7, (0.25, 187)), (8, (0.0, 285))] {
            let y: Vec<f64> = (0..len[i - 4])
                .map(|j| match (INJ..INJ + gap).contains(&j) {
                    true => 0.0,
                    false => draw(true_mean(3, q, j, j + 1), rng),
                })
                .collect();
            put(i, lines(&y, ","));
        }
        let s2: Vec<f64> = (0..len[5])
            .map(|j| draw(x.f + 150.0 * ell(mid(j), &x), rng))
            .collect();
        put(9, lines(&s2, ","));
        let s3: Vec<f64> = (0..len[6])
            .map(|j| {
                draw(
                    if (61_200..68_400).contains(&j) {
                        135.0
                    } else {
                        45.0
                    },
                    rng,
                )
            })
            .collect();
        put(10, lines(&s3, "\t"));
        for i in 0..12 {
            let a = FENTON_A[i / 3];
            let y: Vec<String> = (0..600)
                .map(|k| {
                    if k < 40 {
                        100.0
                    } else {
                        100.0 + a * (1.0 + (k - 40) as f64 / 2.0).powf(-0.8)
                    }
                })
                .map(|c| draw(c, rng).to_string())
                .collect();
            let index: Vec<String> = (0..600).map(|k| k.to_string()).collect();
            put(11 + i, format!("{}\n{}\n", index.join(","), y.join(",")));
        }
    }

    /// A fresh directory under the system temporary directory.
    pub(crate) fn temp(tag: &str) -> String {
        let d = std::env::temp_dir().join(format!("ros-photon-sim-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d.to_string_lossy().into_owned()
    }

    /// The cell of table row `id` (the row that starts "| id |") in column col.
    fn cell<'a>(out: &'a str, id: &str, col: usize) -> &'a str {
        let l = out
            .lines()
            .find(|l| l.starts_with(&format!("| {id} |")))
            .unwrap_or_else(|| panic!("{id}"));
        l.split(" | ").nth(col).unwrap()
    }

    /// The number after "name = " in s, where name starts s or follows a space.
    fn number(s: &str, name: &str) -> f64 {
        let pat = format!("{name} = ");
        let (i, _) = s
            .match_indices(&pat)
            .find(|(i, _)| *i == 0 || s[..*i].ends_with(' '))
            .unwrap_or_else(|| panic!("{name} in {s}"));
        s[i + pat.len()..]
            .split([' ', ';', ',', ')'])
            .next()
            .unwrap()
            .parse()
            .unwrap()
    }

    #[test]
    fn run_on_a_synthetic_dataset() {
        let dir = temp("e2e");
        // runs a, b, c as in the recovery check (72,000 rows, to the end of hour 20), the
        // other files at their real lengths
        let len = [72_000, 72_000, 72_000, REAL[3], REAL[4], REAL[5], REAL[6]];
        write_dataset(&dir, len, 7);
        let out = run(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        println!("{out}");
        // S2 calibration: F of the truth; s not raised (Poisson noise only)
        let cal = out.lines().find(|l| l.starts_with("F = ")).unwrap();
        assert!(
            near(number(cal, "F"), 100.0, 0.02) && number(cal, "s for every cell-run fit") == 0.05,
            "{cal}"
        );
        // S2 is Eq. 6, so fit (ii) of T1 is acceptable; whether a single exponential is
        // rejected at s = 0.02 the truth does not say, and the verdict follows (i)
        let t1 = cell(&out, "T1", 1);
        let v = if number(t1, "chi2/dof (i)") > 2.0 {
            "pass"
        } else {
            "fail"
        };
        assert!(
            number(t1, "chi2/dof (ii)") <= 2.0 && cell(&out, "T1", 4) == v,
            "{t1}"
        );
        // T2: R_S2 against the true window means, within the Poisson noise of the window
        // differences (a few per cent). R_c is not fixed by the truth: the 5 % systematic of
        // the 1 h bins 0, 1 and 2 moves it by tens of per cent. The verdict follows the ratio.
        let m = |t: f64| {
            (0..300)
                .map(|i| 100.0 + 150.0 * ell(mid(sec(t) as usize - 150 + i), &TRUTH_FIXED))
                .sum::<f64>()
                / 300.0
        };
        let r_s2 = (m(0.55) - m(2.5)) / (m(1.25) - m(2.5));
        let t2 = cell(&out, "T2", 1);
        let ratio = number(t2, "R_c/R_S2");
        let v = match ratio {
            0.67..=1.5 => "pass",
            0.5..=2.0 => "inconclusive",
            _ => "fail",
        };
        assert!(
            near(number(t2, "R_S2"), r_s2, 0.1) && cell(&out, "T2", 4) == v,
            "{t2} {r_s2}"
        );
        // Fenton truth: q = log10(10000/1000) = 1; one shape for all files, so b = 1; p = 0.8
        assert!(near(number(cell(&out, "T6", 1), "q"), 1.0, 0.02) && cell(&out, "T6", 4) == "pass");
        assert!(
            near(number(cell(&out, "T7", 1), "median p"), 0.8, 0.05)
                && cell(&out, "T7", 4) == "pass"
        );
        assert!(near(number(cell(&out, "T8", 1), "b"), 1.0, 0.05) && cell(&out, "T8", 4) == "pass");
        // ladder truth c_mu 0.9, beta 0
        for id in ["T9 (i)", "T9 (ii)", "T9 (iii)"] {
            assert_eq!(cell(&out, id, 4), "pass", "{id}");
        }
        assert!(near(number(cell(&out, "T9 (ii)", 1), "ĉ_μ"), 0.9, 0.05));
        // 1 mM: the source is removed, so rho is the transient's share of the net rate. The
        // truth puts it near 0.10, a threshold, so the verdict follows the statistic.
        let rho = true_mean(3, 0.0, INJ + 1800, INJ + 3600) - 100.0;
        let rho = rho / (true_mean(3, 1.0, INJ - 1800, INJ) - 100.0);
        let got = number(cell(&out, "T10", 1), "rho");
        let v = match got {
            ..=0.1 => "pass",
            ..=0.2 => "inconclusive",
            _ => "fail",
        };
        assert!(
            (got - rho).abs() < 0.01 && cell(&out, "T10", 4) == v,
            "{got} {rho}"
        );
        // 0.1 mM: the source is scaled down, never up, so E/D is about 0
        assert!(number(cell(&out, "T11", 1), "E/D") < 0.05 && cell(&out, "T11", 4) == "pass");
        assert_eq!(number(cell(&out, "T11", 1), "t_inj (h)"), 10.0);
        // S3 truth: 135/45 = 3 for both t_g
        let t12 = cell(&out, "T12", 1);
        assert!(
            near(number(t12, "ratio, t_g = 16 h"), 3.0, 0.03)
                && near(number(t12, "ratio, t_g = 17 h"), 3.0, 0.03)
        );
        assert_eq!(cell(&out, "T12", 4), "pass");
        // T13 against the true last-hour means (runs a-c: within the 5 % systematic)
        let t13 = cell(&out, "T13", 1);
        for (k, name, q, tol) in [
            (0, "a", 1.0, 0.15),
            (1, "b", 1.0, 0.15),
            (2, "c", 1.0, 0.15),
            (3, "0.1 mM", 0.25, 0.02),
            (3, "1 mM", 0.0, 0.02),
        ] {
            let n = len[if name == "1 mM" { 4 } else { k }];
            let want = true_mean(k, q, n - 3600, n);
            assert!(
                near(
                    number(t13, &format!("ȳ(last hour) (cps), {name}")),
                    want,
                    tol
                ),
                "{name}: {t13} {want}"
            );
        }
        assert_eq!(cell(&out, "T13", 4), "pass");
        // the truth fixes no threshold outcome for T3, T4, T5: they are computable
        for id in ["T3", "T4", "T5"] {
            assert!(
                !cell(&out, id, 1).contains("not computable"),
                "{id}: {}",
                cell(&out, id, 1)
            );
        }
        assert_eq!(out.matches("| DIFFERS: data/README.md lists ").count(), 22);
        assert!(out.contains("0 voided fits, 0 checked points with no q"));
        // A4.8: every fit of the three ladders states its search (27 fits)
        assert_eq!(out.matches("ends within 1e-6, P = ").count(), 27 + 18);
    }

    #[test]
    #[ignore = "time of run at the real file lengths, run twice: cargo test --release -- --ignored --nocapture"]
    fn run_twice_at_real_length() {
        let dir = temp("real-length");
        write_dataset(&dir, REAL, 7);
        let t = std::time::Instant::now();
        let out = run(&dir).unwrap();
        println!("run: {:.1} s", t.elapsed().as_secs_f64());
        assert_eq!(out, run(&dir).unwrap(), "two runs differ");
        println!("{out}\ndataset kept in {dir}");
    }
}
