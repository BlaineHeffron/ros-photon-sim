//! The statistics of Section 3 of docs/exclusion-tests-spec.md and the events of its rules
//! (docs/exclusion-study/PLAN.md, §6 and §8). Written once: the synthetic study calls these
//! functions, and the run on the real files is to call them unchanged.

use super::*;

pub(crate) const RUNS: [&str; 3] = ["a", "b", "c"];

/// The chi2 of a fit, or why it is not computable (R-7).
fn conv(f: &Fit, what: &str) -> Stat {
    match f.converged() {
        true => Ok(f.chi2),
        false => Err(format!("the {what} fit is not converged")),
    }
}

/// The bins of d whose index i (bin i covers i h to i + 1 h) keep admits.
fn subset(d: &Series, keep: impl Fn(f64) -> bool) -> Series {
    let k: Vec<usize> = (0..d.t.len()).filter(|&k| keep(d.t[k].floor())).collect();
    Series {
        t: k.iter().map(|&k| d.t[k]).collect(),
        y: k.iter().map(|&k| d.y[k]).collect(),
        sec: k.iter().map(|&k| d.sec[k].clone()).collect(),
        approx: d.approx,
    }
}

/// d with ln X in place of ln o at every surviving second; lnx gives ln X at the times (h).
fn regress(
    d: &Series,
    lnx: impl FnOnce(&[f64]) -> Result<Vec<f64>, String>,
) -> Result<Series, String> {
    let t: Vec<f64> = d.sec.iter().flatten().map(|&(j, _)| mid(j)).collect();
    let mut v = lnx(&t)?.into_iter();
    let sec = d.sec.iter().map(|r| {
        let row = r
            .iter()
            .map(|&(j, _)| (j, v.next().expect("one per second")));
        row.collect()
    });
    Ok(Series {
        sec: sec.collect(),
        ..d.clone()
    })
}

/// B_r of Section 3.1, as bin indices: the kept 1 h bins of d (run r, its drop at td s) in
/// which every surviving second, moved to the clock of each donor (t + t_d,r′ − t_d,r),
/// lies between the first and the last sample time of the donor's probe file.
pub(crate) fn placebo_bins(d: &Series, td: f64, donors: [(&Probe, f64); 2]) -> Vec<f64> {
    let inside = |t: f64, (p, td2): (&Probe, f64)| {
        let t = t + (td2 - td) / 3600.0;
        p.t[0] <= t && t <= p.t[p.t.len() - 1]
    };
    let ok = |k: usize| {
        let (a, b) = (mid(d.sec[k][0].0), mid(d.sec[k][d.sec[k].len() - 1].0));
        donors.iter().all(|&p| inside(a, p) && inside(b, p))
    };
    (0..d.t.len())
        .filter(|&k| ok(k))
        .map(|k| d.t[k].floor())
        .collect()
}

/// E1: d with ln X_(r←r′) of the donor (its probe, its t_d in s) in place of ln o, run r
/// dropping at td s; the reference of o_r′ is that of run r′ on its own clock (R-4).
pub(crate) fn donor(d: &Series, td: f64, (p, td2): (&Probe, f64)) -> Result<Series, String> {
    regress(d, |t| {
        let t: Vec<f64> = t.iter().map(|t| t + (td2 - td) / 3600.0).collect();
        Ok(data::oxygen(&p.t, &p.po2, &t)?
            .iter()
            .map(|o| o.ln())
            .collect())
    })
}

/// The unweighted least-squares cubic c0 + c1 x + c2 x² + c3 x³ through (x, y), by
/// Householder QR; None if the columns are dependent or a coefficient is not finite.
pub(crate) fn cubic(x: &[f64], y: &[f64]) -> Option<[f64; 4]> {
    let mut a: Vec<Vec<f64>> = (0..4)
        .map(|p| x.iter().map(|x| x.powi(p)).collect())
        .collect();
    a.push(y.to_vec());
    for j in 0..4 {
        let norm = a[j].get(j..)?.iter().map(|v| v * v).sum::<f64>().sqrt();
        if norm == 0.0 {
            return None;
        }
        let alpha = if a[j][j] > 0.0 { -norm } else { norm };
        let mut v = a[j][j..].to_vec();
        v[0] -= alpha;
        let vv: f64 = v.iter().map(|v| v * v).sum();
        for col in &mut a[j..] {
            let s = 2.0 * v.iter().zip(&col[j..]).map(|(v, c)| v * c).sum::<f64>() / vv;
            col[j..].iter_mut().zip(&v).for_each(|(c, v)| *c -= s * v);
        }
    }
    let mut c = [0.0; 4];
    for j in (0..4).rev() {
        c[j] = (a[4][j] - (j + 1..4).map(|k| a[k][j] * c[k]).sum::<f64>()) / a[j][j];
    }
    c.iter().all(|v| v.is_finite()).then_some(c)
}

/// E2: ln X_(r,cub) = q_r(t) − q̄_r as a function of t (h), from the probe of run r and T_r
/// (h), or why it is not computable.
fn cubic_regressor(p: &Probe, t_end: f64) -> Result<impl Fn(f64) -> f64, String> {
    let ks = samples(p, 1.0, t_end);
    if t_end <= 1.0 || ks.len() < 4 {
        return Err(format!(
            "the cubic: {} samples in [1 h, T_r], T_r = {t_end} h",
            ks.len()
        ));
    }
    if ks.iter().any(|&k| p.po2[k] <= 0.0) {
        return Err("the cubic: a sample with p <= 0".into());
    }
    let x = move |t: f64| (t - 1.0) / (t_end - 1.0);
    let xs: Vec<f64> = ks.iter().map(|&k| x(p.t[k])).collect();
    let ys: Vec<f64> = ks.iter().map(|&k| p.po2[k].ln()).collect();
    let c = cubic(&xs, &ys).ok_or("the cubic: no unique least-squares polynomial")?;
    let q = move |t: f64| c[0] + x(t) * (c[1] + x(t) * (c[2] + x(t) * c[3]));
    let r = samples(p, 1.0, 2.0);
    if r.is_empty() {
        return Err("the cubic: no sample in [1 h, 2 h]".into());
    }
    let qbar = r.iter().map(|&k| q(p.t[k])).sum::<f64>() / r.len() as f64;
    Ok(move |t: f64| q(t) - qbar)
}

/// P-A on one run (Section 3.1): B_r; chi2 of L1; chi2 and β̂ of L2 with the regressors
/// own, the two donors (in run order) and the cubic; A_r(X) of the three placebos; A_r; and
/// every fit made, named by its rung or, for L2, by its regressor.
pub(crate) struct Pa {
    pub bins: Result<Vec<f64>, String>,
    pub chi2_l1: Stat,
    pub chi2: [Stat; 4],
    pub beta: [Stat; 4],
    pub adv: [Stat; 3],
    pub a: Stat,
    pub fits: Vec<(&'static str, Fit)>,
}

/// P-A on run r of the three runs (their series, probes and t_d in s), at the S2 quantities.
pub(crate) fn p_a(
    series: &[Series; 3],
    probes: [&Probe; 3],
    tds: &[Stat; 3],
    x: &Result<Fixed, String>,
    r: usize,
) -> Pa {
    let fail = |e: String| Pa {
        bins: Err(e.clone()),
        chi2_l1: Err(e.clone()),
        chi2: [0; 4].map(|_| Err(e.clone())),
        beta: [0; 4].map(|_| Err(e.clone())),
        adv: [0; 3].map(|_| Err(e.clone())),
        a: Err(e),
        fits: vec![],
    };
    let (x, td) = match (x, &tds[r]) {
        (Ok(x), Ok(td)) => (x, *td),
        (Err(e), _) | (_, Err(e)) => return fail(e.clone()),
    };
    let mut donors = vec![];
    for k in (0..3).filter(|&k| k != r) {
        match &tds[k] {
            Ok(t) => donors.push((probes[k], *t)),
            Err(e) => return fail(format!("t_d of a donor: {e}")),
        }
    }
    let bins = placebo_bins(&series[r], td, [donors[0], donors[1]]);
    if bins.len() < 8 {
        return fail(format!("B_r has {} bins, fewer than 8", bins.len()));
    }
    let d = subset(&series[r], |i| bins.contains(&i));
    let t_end = bins[bins.len() - 1] + 1.0;
    let regs = [
        Ok(d.clone()),
        donor(&d, td, donors[0]),
        donor(&d, td, donors[1]),
        cubic_regressor(probes[r], t_end)
            .and_then(|q| regress(&d, |t| Ok(t.iter().map(|&t| q(t)).collect()))),
    ];
    let l0 = calibrate(&d, L0, x, &[]);
    let l1 = calibrate(&d, L1, x, &[(&l0, L0)]);
    let l2 = par(regs.iter().map(|g| {
        let l1 = &l1;
        move || g.as_ref().ok().map(|g| calibrate(g, L2, x, &[(l1, L1)]))
    }));
    let names = ["own", "first donor", "second donor", "cubic"];
    let chi2: [Stat; 4] = std::array::from_fn(|i| match (&regs[i], &l2[i]) {
        (Ok(_), Some(f)) => conv(f, &format!("P-A L2 with the {} regressor", names[i])),
        (Err(e), _) => Err(e.clone()),
        _ => unreachable!("a fit for every computable regressor"),
    });
    let beta = std::array::from_fn(|i| {
        let b = l2[i].as_ref().map(|f| split(&f.v, L2).0.beta);
        chi2[i].clone().map(|_| b.expect("a converged fit"))
    });
    let adv: [Stat; 3] = std::array::from_fn(|i| {
        conv(&l0, "P-A L0")?;
        conv(&l1, "P-A L1")?;
        let own = chi2[0].clone()?;
        Ok(chi2[i + 1].clone()? - own)
    });
    let a = adv
        .iter()
        .try_fold(f64::INFINITY, |m, s| Ok(m.min(s.clone()?)));
    Pa {
        bins: Ok(bins),
        chi2_l1: conv(&l1, "P-A L1"),
        chi2,
        beta,
        adv,
        a,
        fits: [("L0", l0), ("L1", l1)]
            .into_iter()
            .chain(names.into_iter().zip(l2).filter_map(|(n, f)| Some((n, f?))))
            .collect(),
    }
}

/// S_A = A_a + A_b + A_c, not computable if any A_r is (A3.2 (c)).
pub(crate) fn s_a(a: [&Stat; 3]) -> Stat {
    a.iter().try_fold(0.0, |s, a| Ok(s + (*a).clone()?))
}

/// The window fit of Section 3.2 on the bins of d that keep admits (by bin index): β free
/// with no bound and G >= 0, from (0.5, Ĝ_r), (0, Ĝ_r), (−0.5, Ĝ_r), everything else frozen
/// at the base shape and nuisances and at x. Returns β̂, Ĝ and chi2, each not computable if
/// the window has fewer than 3 bins or the fit is not converged (A4.7), and the fit; an
/// error if the chi2 of an exact fit lies above that of the base point on the window (A4.3),
/// a fault.
pub(crate) fn window(
    d: &Series,
    keep: impl Fn(f64) -> bool,
    shape: Shape,
    n: Nuisance,
    x: &Fixed,
) -> Result<([Stat; 3], Option<Fit>), String> {
    let d = subset(d, keep);
    if d.t.len() < 3 {
        let e: Stat = Err(format!("the window has {} bins, fewer than 3", d.t.len()));
        return Ok(([e.clone(), e.clone(), e], None));
    }
    let starts = [0.5, 0.0, -0.5].map(|b| vec![b, n.g]);
    let at = |v: &[f64]| {
        let s = Shape {
            beta: v[0],
            ..shape
        };
        (s, Nuisance { g: v[1], ..n })
    };
    let mut f = fit(&d, x, &starts, &[3, 5], at);
    let base = Shape { beta: 0.0, ..shape };
    let base = chi2(&d, bins(&d, &base, &n, x, false).as_deref(), x.s);
    // a breach under the approximate search voids the fit, which is repeated exactly from
    // the same starts and recorded (A4.3, A4.4); a breach in an exact fit is a fault
    if d.approx && !f.void && f.chi2 > base {
        let exact = Series {
            approx: false,
            ..d.clone()
        };
        f = Fit {
            void: true,
            nest: Some((f.chi2, base)),
            checks: f.checks,
            ..fit(&exact, x, &starts, &[3, 5], at)
        };
    }
    if f.chi2 > base {
        return Err(format!(
            "a window fit has chi2 {} above the {base} of the base point (A4.3)",
            f.chi2
        ));
    }
    let c = conv(&f, "window");
    Ok((
        [c.clone().map(|_| f.v[0]), c.clone().map(|_| f.v[1]), c],
        Some(f),
    ))
}

/// The windows of P-B and P-G (Sections 3.2, 3.3) as bin indices of the kept bins of d, its
/// drop at td s: before the drop, after it, and bins 1 to 9.
pub(crate) fn windows(d: &Series, td: &Stat) -> [Result<Vec<f64>, String>; 3] {
    let pick = |keep: &dyn Fn(f64) -> bool| -> Vec<f64> {
        d.t.iter().map(|t| t.floor()).filter(|&i| keep(i)).collect()
    };
    [
        td.clone()
            .map(|td| pick(&|i| (i + 1.0) * 3600.0 <= td - sec(0.25))),
        td.clone().map(|td| pick(&|i| i * 3600.0 >= td + sec(0.5))),
        Ok(pick(&|i| i + 1.0 <= 10.0)),
    ]
}

/// P-B and P-G (Sections 3.2, 3.3) on run r (its series and t_d in s): [β̂, Ĝ, chi2] of the
/// window fits before the drop, after it and on bins 1 to 9; d_r; and the fits made, named
/// by their window. base:
/// the L0 and L1 steps of the base fits and the S2 quantities, or why there are none. An
/// error only for a fault (A4.3).
pub(crate) type Exponents = ([[Stat; 3]; 3], Stat, Vec<(&'static str, Fit)>);
pub(crate) fn exponents(
    d: &Series,
    td: &Stat,
    base: Result<(&Step, &Step, &Fixed), String>,
    r: usize,
) -> Result<Exponents, String> {
    let at = || -> Result<(Shape, Nuisance, &Fixed), String> {
        let (s0, s1, x) = base.clone()?;
        if !(s0.fits[0].converged() && s1.fits[0].converged()) {
            return Err("the base L0 or L1 calibration fit on run a is not converged".into());
        }
        conv(&s1.fits[r], "base L1")?;
        Ok((s1.shape, nuisance(&s1.fits[r]), x))
    };
    let mut fits = vec![];
    let mut one = |name, w: Result<Vec<f64>, String>| match (at(), w) {
        (Err(e), _) | (_, Err(e)) => Ok([0; 3].map(|_| Err(e.clone()))),
        (Ok((s, n, x)), Ok(w)) => window(d, |i| w.contains(&i), s, n, x).map(|(v, f)| {
            fits.extend(f.map(|f| (name, f)));
            v
        }),
    };
    let [pre, post, early] = windows(d, td);
    let pre = one("pre", pre)?;
    let post = one("post", post)?;
    let early = one("early", early)?;
    let dr = (|| Ok(post[0].clone()? - pre[0].clone()?))();
    Ok(([pre, post, early], dr, fits))
}

/// P-C (Section 3.4) on a run (its probe, t_d in s): t_up (h), δ (h) and n.
pub(crate) fn p_c(p: &Probe, td: &Stat) -> [Stat; 3] {
    let t_up = td.clone().and_then(|td| {
        let mut best: Option<(f64, usize)> = None;
        for k in samples(p, td / 3600.0 - 1.0, td / 3600.0 + 1.0) {
            if k >= 4 && k + 4 < p.t.len() && best.is_none_or(|b| slope(&p.po2, k) > b.0) {
                best = Some((slope(&p.po2, k), k));
            }
        }
        let k = best
            .ok_or("t_up: no sample in the window with samples k − 4 to k + 4")?
            .1;
        Ok(p.t[k])
    });
    let delta = t_up.clone().and_then(|t| Ok(t - td.clone()? / 3600.0));
    let n = delta.clone().map(|d| (12.0 * d).round());
    [t_up, delta, n]
}

/// P-D (Section 3.5) on a run (its counts, probe, t_d in s, F̂): D_r, Ω⁺_r and T_D,r.
pub(crate) fn p_d(r: &Rec, p: &Probe, td: &Stat, f: &Stat) -> [Stat; 3] {
    let d = td.clone().and_then(|td| d_r(r, td, f.clone()?));
    let om = td.clone().and_then(|td| {
        let k = samples(p, (td - sec(0.25)) / 3600.0, (td + sec(0.5)) / 3600.0);
        if k.len() < 2 {
            return Err("Ω⁺: fewer than two samples in [t_d − 0.25 h, t_d + 0.5 h]".into());
        }
        let mut om = 0.0f64;
        for (a, &i) in k.iter().enumerate() {
            for &j in &k[a + 1..] {
                om = om.max(div(p.po2[j], p.po2[i], "the reading at a sample")? - 1.0);
            }
        }
        Ok(om)
    });
    let t = d
        .clone()
        .and_then(|d| Ok(d - om.clone()? / (1.0 + om.clone()?)));
    [d, om, t]
}

/// A statistic as the TSV writes it: shortest round-trip form, or "nc: " and the reason.
pub(crate) fn text(s: &Stat) -> String {
    match s {
        Ok(v) => v.to_string(),
        Err(e) => format!("nc: {}", e.replace(['\t', '\n'], " ")),
    }
}

/// Every statistic of Section 3 on the three runs as (name, text), with the names and in the
/// order of the columns of the study's tables (plan §7): P-A and S_A, the window fits and d_r,
/// and t_up, δ, n, D, Ω⁺ and T_D of each run (pcd, from `p_cd`).
pub(crate) fn section3(pa: &[Pa], ex: &[Exponents], pcd: &[[Stat; 6]]) -> Vec<(String, String)> {
    let mut c = vec![];
    let mut put = |k: String, v: String| c.push((k, v));
    for (r, n) in RUNS.iter().enumerate() {
        let p = &pa[r];
        let bins = p
            .bins
            .as_ref()
            .map(|b| b.iter().map(|i| i.to_string()).collect::<Vec<_>>());
        put(
            format!("B_{n}"),
            bins.map_or_else(|e| text(&Err(e.clone())), |b| b.join(" ")),
        );
        put(format!("PA_chi2_L1_{n}"), text(&p.chi2_l1));
        let xs: Vec<&str> = ["own"]
            .into_iter()
            .chain(RUNS.iter().copied().filter(|m| m != n))
            .chain(["cub"])
            .collect();
        for (i, xn) in xs.iter().enumerate() {
            put(format!("PA_chi2_{xn}_{n}"), text(&p.chi2[i]));
            put(format!("PA_beta_{xn}_{n}"), text(&p.beta[i]));
        }
        for (i, xn) in xs[1..].iter().enumerate() {
            put(format!("A_{xn}_{n}"), text(&p.adv[i]));
        }
        put(format!("A_{n}"), text(&p.a));
    }
    put("S_A".into(), text(&s_a([&pa[0].a, &pa[1].a, &pa[2].a])));
    for (r, n) in RUNS.iter().enumerate() {
        let (w, dr, _) = &ex[r];
        for (i, win) in ["pre", "post", "early"].iter().enumerate() {
            for (k, q) in ["beta", "G", "chi2"].iter().enumerate() {
                put(format!("{q}_{win}_{n}"), text(&w[i][k]));
            }
        }
        put(format!("d_{n}"), text(dr));
    }
    for (r, n) in RUNS.iter().enumerate() {
        for (k, v) in ["t_up", "delta", "n", "D", "Om", "T_D"].iter().zip(&pcd[r]) {
            put(format!("{k}_{n}"), text(v));
        }
    }
    c
}

/// P-C and P-D on a run (its counts, probe, t_d in s, F̂): t_up, δ, n, D, Ω⁺ and T_D.
pub(crate) fn p_cd(r: &Rec, p: &Probe, td: &Stat, f: &Stat) -> [Stat; 6] {
    let [t_up, delta, n] = p_c(p, td);
    let [d, om, t] = p_d(r, p, td, f);
    [t_up, delta, n, d, om, t]
}

/// The seven rules of plan §6: name; per-run statistic; its transform z; k, how many runs
/// must hold (1 for A-1, whose one statistic is S_A); and whether the event is z <= c (C-2)
/// rather than z > c.
pub(crate) type Rule = (&'static str, &'static str, fn(f64) -> f64, usize, bool);
pub(crate) const RULES: [Rule; 7] = [
    ("A-1", "S_A", |v| v, 1, false),
    ("B-1", "beta_pre", |v| -v, 2, false),
    ("G-1", "beta_early", |v| v, 2, false),
    ("G-2", "beta_early", |v| -v, 2, false),
    ("C-1", "n", f64::abs, 2, false),
    ("C-2", "n", f64::abs, 3, true),
    ("D-1", "T_D", |v| v, 3, false),
];

/// The event of rule i at cut c on its per-run statistics, three-valued (R-13, A3.2).
pub(crate) fn event(i: usize, s: &[Stat], c: f64) -> Option<bool> {
    let (_, _, z, k, le) = RULES[i];
    let v: Vec<Option<bool>> = s.iter().map(|s| is(s, |v| (z(v) <= c) == le)).collect();
    least(k, &v)
}

/// Z of rule i (Section 3): S_A; the middle value of z; the largest (C-2); the smallest
/// (D-1). Not computable if a per-run statistic is not.
pub(crate) fn z(i: usize, s: &[Stat]) -> Stat {
    let mut v: Vec<f64> = s
        .iter()
        .map(|s| s.clone().map(RULES[i].2))
        .collect::<Result<_, _>>()?;
    v.sort_by(f64::total_cmp);
    Ok(match RULES[i].0 {
        "C-2" => v[v.len() - 1],
        "D-1" => v[0],
        _ => v[v.len() / 2],
    })
}

/// The record of the second real-data run (results/2026-12-03-second-run), with which the
/// run of Section 7 compares its S2 calibration, t_d and base fits (Section 7.1).
pub const RECORD: &str = include_str!("../../results/2026-12-03-second-run/run.stdout");

/// The cut of each rule of RULES and whether it is demoted: Amendment 1 of
/// docs/exclusion-tests-spec.md (2026-12-09), table "Cuts and demotions".
pub(crate) const CUTS: [(f64, bool); 7] = [
    (1.406654293807824, true),
    (0.352129449558022, true),
    (0.3119651051998407, true),
    (0.31359825941422603, true),
    (9.0, true),
    (9.0, true),
    (0.0, false),
];

/// The statement of D-1 (Section 3.5) and the sentence of Section 7.3 for A-1, which
/// Amendment 1 demotes; every other rule is demoted there and yields no statement.
pub(crate) const D1: &str = "In all three runs the drop of net emission exceeds what a quench by oxygen allows for the rise of the reading at the drop, with the probe zero as the spec assumes it. Quenching can only modulate a signal whose drop has another cause.";
pub(crate) const A1: &str = "The oxygen exponent of the registered model is not interpretable in these files: nothing computed here separates it from the regression of a structured misfit on a slow course of the reading.";

const FLOORS: [&str; 3] = ["F̂", "F−", "F+"];
pub(crate) const STOP: &str = "stopped before any statistic of Section 3 (Section 7.1)";

/// The line of the record that starts with p, the n-th such (from 0).
fn find<'a>(record: &'a str, p: &str, n: usize) -> Result<&'a str, String> {
    let mut l = record.lines().filter(|l| l.starts_with(p));
    l.nth(n).ok_or(format!(
        "the record has no line {} that starts {p:?}",
        n + 1
    ))
}

/// The lines of a record that Section 7.1 compares with, found by content: the S2 line
/// (line 5 of the record), the T5 row (15), the L1 rows of the primary ladder at F̂, F− and
/// F+ (33, 126, 146) and the L0, L1 and L2 rows of the ladder calibrated on run c (38-40).
fn recorded(r: &str) -> Result<[&str; 8], String> {
    let (a, c) = ("| a, held out b and c | L1 |", "| c, held out a and b | L");
    Ok([
        find(r, "F = ", 0)?,
        find(r, "| T5 |", 0)?,
        find(r, a, 0)?,
        find(r, a, 1)?,
        find(r, a, 2)?,
        find(r, &format!("{c}0 |"), 0)?,
        find(r, &format!("{c}1 |"), 0)?,
        find(r, &format!("{c}2 |"), 0)?,
    ])
}

/// The text after key in line, to ", ", ";" or " |"; key at the start or after " " or "(".
fn item<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let at = |i: &usize| *i == 0 || line[..*i].ends_with([' ', '(']);
    let (i, _) = line.match_indices(key).find(|(i, _)| at(i))?;
    let rest = &line[i + key.len()..];
    let end = [", ", ";", " |"].iter().filter_map(|d| rest.find(d)).min();
    Some(&rest[..end.unwrap_or(rest.len())])
}

/// A compared item: its name, the computed text and the recorded one.
type Item<'a> = (String, Option<String>, Option<&'a str>);

/// The items of keys in a line of the program and a line of the record.
fn items<'a>(what: &str, ours: &str, rec: &'a str, keys: &[&str]) -> Vec<Item<'a>> {
    let name = |k: &str| format!("{what}: {}", k.trim_end_matches(" = "));
    let pair = |k: &&str| (name(k), item(ours, k).map(String::from), item(rec, k));
    keys.iter().map(pair).collect()
}

/// Adds the items to the table t; the program stops if any differs. show: the stop names the
/// computed text too, which it must not where that is a statistic of Section 3.
fn compare(t: &mut String, v: Vec<Item>, show: bool) -> Result<(), String> {
    let mut bad = vec![];
    for (name, ours, rec) in v {
        let same = ours.is_some() && ours.as_deref() == rec;
        let ours = ours.unwrap_or("not computable".into());
        let rec = rec.unwrap_or("not in the record");
        *t += &format!("| {name} | {ours} | {rec} | {} |\n", yes(same));
        if !same {
            bad.push(match show {
                true => format!("{name}: computed {ours}, recorded {rec}"),
                false => format!("{name}: recorded {rec}"),
            });
        }
    }
    match bad.is_empty() {
        true => Ok(()),
        false => Err(format!(
            "{STOP}: differs from the record: {}",
            bad.join("; ")
        )),
    }
}

/// Every base fit at F̂, F− and F+ is converged, or the program stops (Section 7.1).
fn gate(base: &[(Step, Step)]) -> Result<(), String> {
    for (k, s) in base.iter().enumerate() {
        for s in [&s.0, &s.1] {
            if let Some(j) = (0..3).find(|&j| !s.fits[j].converged()) {
                let (r, f) = (rung_name(s.rung), FLOORS[k]);
                return Err(format!(
                    "{STOP}: the base {r} fit on run {} at {f} is not converged",
                    RUNS[j]
                ));
            }
        }
    }
    Ok(())
}

/// The check of Section 4.3 (A4.3) on exact calibration fits, as Ladder::check makes it: the
/// second fit took its nested start from the first, every later one from the second; a fit
/// above the one it started from is a fault of the program and ends it (A4.3).
fn nested(what: &str, fits: &[(&str, &Fit)]) -> Result<(), String> {
    for (i, (up, u)) in fits.iter().enumerate().skip(1) {
        let (down, d) = fits[usize::from(i > 1)];
        if u.searched() > d.chi2 {
            let up = if i > 1 {
                format!("L2 {up}")
            } else {
                up.to_string()
            };
            return Err(format!(
                "the check of Section 4.3 failed, {what}: the {up} fit has chi2 {}, above the {} of the {down} fit it took a nested start from",
                u.searched(),
                d.chi2
            ));
        }
    }
    Ok(())
}

/// The per-run statistics of rule i (Section 3), or its one statistic S_A.
fn rule_stats(i: usize, pa: &[Pa], ex: &[Exponents], pcd: &[[Stat; 6]]) -> Vec<Stat> {
    match RULES[i].1 {
        "S_A" => vec![s_a([&pa[0].a, &pa[1].a, &pa[2].a])],
        "beta_pre" => ex.iter().map(|e| e.0[0][0].clone()).collect(),
        "beta_early" => ex.iter().map(|e| e.0[2][0].clone()).collect(),
        "n" => pcd.iter().map(|p| p[2].clone()).collect(),
        _ => pcd.iter().map(|p| p[5].clone()).collect(),
    }
}

/// The row of rule i (Section 7.2) on its statistics at F̂, F− and F+ (empty where not
/// formed again): cut, demotion, Z and outcome; a rule not demoted is also evaluated at F−
/// and F+, flagged where its outcome differs from that at F̂.
fn rule_row(i: usize, at: [&[Stat]; 3]) -> String {
    let ((name, ..), (cut, demoted)) = (RULES[i], CUTS[i]);
    let ev = |s: &[Stat]| event(i, s, cut);
    let out = |s: &[Stat]| match ev(s) {
        Some(true) => "fired".into(),
        Some(false) => "not fired".into(),
        None => {
            let why: Vec<&str> = s
                .iter()
                .filter_map(|s| s.as_ref().err().map(|e| &e[..]))
                .collect();
            format!("not computable: {}", why.join("; "))
        }
    };
    let zt = |s: &[Stat]| text(&z(i, s));
    if demoted {
        return format!(
            "| {name} | {cut} | yes | {} | demoted (reported, decides nothing) | – | – |\n",
            zt(at[0])
        );
    }
    let band = |s: &[Stat]| match s.is_empty() {
        true => "not formed again".into(),
        false if ev(s) != ev(at[0]) => format!("{}, Z = {}; FLAG: differs from F̂", out(s), zt(s)),
        false => format!("{}, Z = {}", out(s), zt(s)),
    };
    format!(
        "| {name} | {cut} | no | {} | {} | {} | {} |\n",
        zt(at[0]),
        out(at[0]),
        band(at[1]),
        band(at[2])
    )
}

/// The run of Section 7 on the files under dir, laid out as the dataset: its record
/// (Section 7.2), or why it stopped before any statistic of Section 3 was written. record
/// is the text the comparisons of Section 7.1 read: RECORD on the real files.
pub fn program(dir: &str, record: &str) -> Result<String, String> {
    let rec = recorded(record)?;
    let read = [0, 1, 2, 3, 4, 5, 9];
    let files = (read.iter().map(|&i| data::load(dir, i))).collect::<Result<Vec<_>, _>>()?;
    let runs: [Rec; 3] = std::array::from_fn(|r| Rec::new(data::col(&files[r].0, 1), true));
    let probes: [Probe; 3] = std::array::from_fn(|r| {
        let f = &files[r + 3].0;
        let (t, po2) = (data::col(f, 0), data::col(f, 2));
        // pH, column 2, is not used (Section 4, item 3)
        Probe { t, ph: vec![], po2 }
    });
    let s2 = Rec::new(data::col(&files[6].0, 1), true);
    let mut cmp = String::from("| Item | Computed | Recorded | Same |\n|---|---|---|---|\n");

    // the S2 calibration and t_d, each compared as soon as it is formed
    let (cal, rms, x, nb) = calibrate_s2(&s2)?;
    if !cal.s2_converged() {
        return Err(format!("{STOP}: {S2_OPEN}"));
    }
    let ours = medium_params(&cal, TE_MIN);
    compare(
        &mut cmp,
        items("line 5", &ours, rec[0], &["F = ", "T_e = ", "t0 = "]),
        true,
    )?;
    let tds = runs.each_ref().map(|r| r.t_d(sec(6.0)));
    let t_5 = t5(runs.each_ref(), &tds, &Ok(x)).note;
    let keys = ["t_d,a = ", "t_d,b = ", "t_d,c = "];
    compare(&mut cmp, items("line 15", &t_5, rec[1], &keys), true)?;
    let (row, sd, fs) = f_band(rms, &Ok(x)).map_err(|e| format!("{STOP}: no band of F: {e}"))?;
    let xs = [x, Fixed { f: fs[0], ..x }, Fixed { f: fs[1], ..x }];

    // the base fits at the three floors (A5.8), then their comparison
    let mut series = vec![];
    for (r, p) in runs.iter().zip(&probes) {
        series.push(data::grid(&r.y, &r.out, 3600, Some((&p.t, &p.po2)))?);
    }
    let Ok(series): Result<[Series; 3], _> = series.try_into() else {
        unreachable!("three runs")
    };
    let s = &series;
    let base = par(xs.map(|x| {
        move || {
            let s0 = score(s, L0, &x, &[]);
            let s1 = score(s, L1, &x, &[(&s0.fits[0], L0)]);
            (s0, s1)
        }
    }));
    gate(&base)?;
    for (k, (s0, s1)) in base.iter().enumerate() {
        let what = format!("base fits at {}", FLOORS[k]);
        nested(&what, &[("L0", &s0.fits[0]), ("L1", &s1.fits[0])])?;
    }
    for (k, line) in ["line 33", "line 126", "line 146"].iter().enumerate() {
        let (st, f) = (&base[k].1, &base[k].1.fits);
        let ours = [
            shape_text(L1, &st.shape),
            num(f[0].chi2),
            format!("{}; {}", num(f[1].chi2), num(f[2].chi2)),
            f.iter().map(nuisance_text).collect::<Vec<_>>().join("; "),
        ];
        let cols = [
            (2, "shape"),
            (3, "chi2, calibration"),
            (4, "chi2, held out"),
            (8, "A, G, t_half"),
        ];
        let v = cols.iter().zip(ours).map(|(&(i, n), o)| {
            (
                format!("{line}, L1 at {}: {n}", FLOORS[k]),
                Some(o),
                rec[2 + k].split(" | ").nth(i),
            )
        });
        compare(&mut cmp, v.collect(), true)?;
    }

    // P-A on run c, the first statistics of Section 3, against the ladder calibrated on c
    let (pr, fx) = (probes.each_ref(), xs.map(Ok::<Fixed, String>));
    let pa_c = p_a(s, pr, &tds, &fx[0], 2);
    let check = |p: &Pa, r: usize, k: usize| {
        let what = format!("P-A on run {} at {}", RUNS[r], FLOORS[k]);
        nested(
            &what,
            &p.fits.iter().map(|(n, f)| (*n, f)).collect::<Vec<_>>(),
        )
    };
    let all_c: Vec<f64> = s[2].t.iter().map(|t| t.floor()).collect();
    if pa_c.bins.as_ref().ok() != Some(&all_c) {
        return Err(format!(
            "{STOP}: B_c is not every kept bin of run c, so the fits of P-A on run c are not those of the ladder calibrated on run c"
        ));
    }
    let ok = |f: &Fit| f.converged().then(|| num(f.chi2));
    let cell = |l: usize, i: usize| rec[l].split(" | ").nth(i);
    let v = vec![
        (
            "line 38, L0: chi2, calibration".into(),
            ok(&pa_c.fits[0].1),
            cell(5, 3),
        ),
        (
            "line 39, L1: chi2, calibration".into(),
            ok(&pa_c.fits[1].1),
            cell(6, 3),
        ),
        (
            "line 40, L2: chi2, calibration".into(),
            pa_c.chi2[0].as_ref().ok().map(|v| num(*v)),
            cell(7, 3),
        ),
        (
            "line 40, L2: β".into(),
            pa_c.beta[0].as_ref().ok().map(|v| num(*v)),
            cell(7, 2).and_then(|c| item(c, "β = ")),
        ),
    ];
    compare(&mut cmp, v, false)?;

    // every statistic of Section 3 at F̂, then P-A, P-B, P-G and P-D at F− and F+
    let mut first = Some(pa_c);
    let mut at = vec![];
    for k in 0..3 {
        let (t, x) = (&tds, &fx[k]);
        let mut pa = par((0..3)
            .filter(|&r| k > 0 || r < 2)
            .map(|r| move || p_a(s, pr, t, x, r)));
        pa.extend(first.take());
        for (r, p) in pa.iter().enumerate() {
            check(p, r, k)?;
        }
        let (s0, s1) = &base[k];
        let b = |r: usize| move || exponents(&s[r], &t[r], Ok((s0, s1, &xs[k])), r);
        let ex = par([0, 1, 2].map(b))
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
        let f = Ok(xs[k].f);
        let pcd: Vec<[Stat; 6]> = (0..3)
            .map(|r| p_cd(&runs[r], &probes[r], &tds[r], &f))
            .collect();
        at.push((pa, ex, pcd));
    }
    let (mut cols, mut rules, mut fits) = (vec![], vec![], String::new());
    let bins = |b: &[f64]| {
        b.iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    };
    for (k, (pa, ex, pcd)) in at.iter().enumerate() {
        let (s0, s1) = &base[k];
        let mut c = vec![];
        for (i, st) in [s0, s1].iter().enumerate() {
            for (r, n) in RUNS.iter().enumerate() {
                c.push((format!("chi2_L{i}_{n}"), text(&st.chi2(r, RUNS))));
            }
        }
        c.extend(section3(pa, ex, pcd));
        cols.push(c);
        rules.push(
            (0..7)
                .map(|i| rule_stats(i, pa, ex, pcd))
                .collect::<Vec<_>>(),
        );
        // every fit (A4.8): its bins, point, chi2 and search
        let mut put = |what: String, r: usize, b: &[f64], f: &Fit, nested: &[&str]| {
            let (p, c, w) = (point(&f.v), f.chi2, search_text(f, nested));
            fits += &format!(
                "| {what} | {} | {} | {} | {p} | {c} | {w} |\n",
                FLOORS[k],
                RUNS[r],
                bins(b)
            );
        };
        for (st, below) in [(s0, &[][..]), (s1, &["L0"][..])] {
            for (j, f) in st.fits.iter().enumerate() {
                let all: Vec<f64> = s[j].t.iter().map(|t| t.floor()).collect();
                let (role, nested) = if j == 0 {
                    ("calibration", below)
                } else {
                    ("held out", &[][..])
                };
                put(
                    format!("base {} {role}", rung_name(st.rung)),
                    j,
                    &all,
                    f,
                    nested,
                );
            }
        }
        for (r, p) in pa.iter().enumerate() {
            for (n, f) in &p.fits {
                let below: &[&str] = match *n {
                    "L0" => &[],
                    "L1" => &["L0"],
                    _ => &["L1"],
                };
                put(
                    format!("P-A {n}"),
                    r,
                    p.bins.as_ref().expect("a fit made"),
                    f,
                    below,
                );
            }
        }
        for (r, e) in ex.iter().enumerate() {
            let w = windows(&s[r], &tds[r]);
            for (n, f) in &e.2 {
                let i = ["pre", "post", "early"]
                    .iter()
                    .position(|w| w == n)
                    .expect("a window");
                put(
                    format!("window {n}"),
                    r,
                    w[i].as_ref().expect("a fit made"),
                    f,
                    &[],
                );
            }
        }
    }

    // the record (Section 7.2)
    let once = ["B_", "t_up_", "delta_", "n_", "Om_"];
    let mut tab = String::from("| Statistic | at F̂ | at F− | at F+ |\n|---|---|---|---|\n");
    let mut put =
        |n: &str, v: &str, f1: &str, f2: &str| tab += &format!("| {n} | {v} | {f1} | {f2} |\n");
    for (n, v) in ["S2_F", "S2_T_e", "S2_t0", "S2_s", "S2_rms"]
        .iter()
        .zip([x.f, x.t_e, x.t0, x.s, rms])
    {
        put(n, &v.to_string(), "–", "–");
    }
    for (r, n) in RUNS.iter().enumerate() {
        put(
            &format!("t_d_{n}"),
            &text(&tds[r].clone().map(|t| t / 3600.0)),
            "–",
            "–",
        );
        for (w, b) in ["pre", "post", "early"].iter().zip(windows(&s[r], &tds[r])) {
            let b = b.map_or_else(|e| text(&Err(e)), |b| bins(&b));
            put(&format!("window_{w}_{n}"), &b, "–", "–");
        }
    }
    for (i, (n, v)) in cols[0].iter().enumerate() {
        let f = |k: usize| match once.iter().any(|p| n.starts_with(p)) {
            true => "–".to_string(),
            false => cols[k][i].1.clone(),
        };
        put(n, v, &f(1), &f(2));
    }
    let mut rows = String::from(
        "| Rule | Cut | Demoted | Z at F̂ | Outcome at F̂ | At F− | At F+ |\n|---|---|---|---|---|---|---|\n",
    );
    for i in 0..7 {
        let again = |k: usize| match RULES[i].1 {
            "n" => &[][..],
            _ => &rules[k][i][..],
        };
        rows += &rule_row(i, [&rules[0][i][..], again(1), again(2)]);
    }
    let mut says = format!("- {A1}\n");
    if !CUTS[6].1 && event(6, &rules[0][6], CUTS[6].0) == Some(true) {
        says +=
            &format!("- D-1 fires: \"{D1}\" Candidate (g) is removed as the cause of the drop.\n");
    }
    let sums: Vec<(&str, String)> = read
        .iter()
        .zip(&files)
        .map(|(&i, f)| (data::FILES[i].0, f.1.clone()))
        .collect();
    let ends: Vec<String> = (0..cal.ends.len())
        .map(|j| format!("({}, {})", cal.ends[j], p_text(cal.ps[j])))
        .collect();
    let all = base.iter().flat_map(|b| b.0.fits.iter().chain(&b.1.fits));
    let pf = at.iter().flat_map(|a| a.0.iter().flat_map(|p| &p.fits));
    let wf = at.iter().flat_map(|a| a.1.iter().flat_map(|e| &e.2));
    Ok(format!(
        "# The run of Section 7 of docs/exclusion-tests-spec.md\n\n\
         ## S2 calibration\n\n{ours}; chi2 = {} on {nb} bins of 1 h; fractional RMS of the residuals = {rms}; s = {}; search (A5.2): fixed start {}, ends (chi2, P) {}, converged (A5.3); band of F (A5.8): row {row}, SD = {sd} cps, F− = {} cps, F+ = {} cps\n\n\
         ## Comparison with the record (Section 7.1)\n\n{cmp}\n\
         ## Statistics of Section 3\n\nFull precision; \"nc\": not computable, with the reason. Each row is a statistic of Section 3, by its section, named as in the study's tables: the run it is formed on last (_a, _b, _c); chi2_L0 and chi2_L1, the base fits; B, PA_chi2, PA_beta, A and S_A, P-A (Section 3.1), with the regressor before the run (own, the donor run, cub the cubic: PA_beta_b_a is β̂_a with the reading of run b, A_cub_c is A_c(cubic)); beta, G and chi2 with pre, post or early, and d, the window fits of P-B and P-G (Sections 3.2, 3.3); t_up, delta and n, P-C (Section 3.4); D, Om (Ω⁺) and T_D, P-D (Section 3.5). At F− and F+, P-A, P-B, P-G and P-D are formed again with the base fits there; \"–\": does not depend on F and not formed again.\n\n{tab}\n\
         ## Rules\n\nCuts and demotions of Amendment 1 (2026-12-09). The outcome at F− and F+ decides nothing; a flag is not an outcome.\n\n{rows}\n\
         ## Statements (Section 7.3)\n\n{says}\n\
         ## Fits\n\n| Fit | Floor | Run | Bins | Point | chi2 | Search (A4.8, A5.5) |\n|---|---|---|---|---|---|---|\n{fits}\n\
         ## What was printed about the probe files\n\nTheir SHA-256; t_up,r, δ_r and n_r (P-C); Ω⁺_r and T_D,r (P-D); the statistics, points and chi2 of the fits of P-A, P-B and P-G, whose regressors are made from the readings; B_r and the windows as bin lists. No reading, no sample time other than t_up,r, and no series.\n\n\
         ## Exposure\n\nEvery statistic of Section 3 was computed and printed in this record, whatever the outcome of its rule, and is seen from the date of the run, so that any later specification declares it. No fitted value of this run is a finding: the exponents of P-A, P-B and P-G are statistics of tests, and none is an estimate of an effect of oxygen.\n\n{}",
        num(cal.chi2),
        num(x.s),
        cal.start + 1,
        ends.join(", "),
        fs[0],
        fs[1],
        provenance(
            &sums,
            include_str!("../../data/README.md"),
            "docs/exclusion-tests-spec.md with Amendment 1 (2026-12-09) in force",
            breaches(all.chain(pf.chain(wf).map(|f| &f.1))),
        )
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(t: Vec<f64>, p: impl Fn(f64) -> f64) -> Probe {
        Probe {
            po2: t.iter().map(|&t| p(t)).collect(),
            ph: vec![],
            t,
        }
    }

    #[test]
    fn cubic_on_an_exact_cubic() {
        let x: Vec<f64> = (0..=20).map(|k| f64::from(k) / 20.0).collect();
        let y: Vec<f64> = x
            .iter()
            .map(|x| 1.0 - 2.0 * x + 0.5 * x * x + 3.0 * x.powi(3))
            .collect();
        let c = cubic(&x, &y).unwrap();
        for (c, w) in c.iter().zip([1.0, -2.0, 0.5, 3.0]) {
            assert!((c - w).abs() < 1e-9, "{c} {w}");
        }
        assert!(cubic(&x[..3], &y[..3]).is_none());
    }

    #[test]
    fn donor_regressor_and_placebo_bins() {
        // run r: rows to 6 h, the first half hour removed: bins 1 to 5; t_d at 3 h
        let n = 6 * 3600;
        let out: Vec<bool> = (0..n).map(|j| j < 1800).collect();
        let d = data::grid(&vec![1.0; n], &out, 3600, None).unwrap();
        // donor 1 sampled 1/12 h to 5 h, its drop at 4 h: moved by +1 h, bins 1 to 3 fit
        let p1 = probe((1..=60).map(|k| f64::from(k) / 12.0).collect(), |t| {
            10.0 + t
        });
        // donor 2 sampled 0.5 h to 8 h, its drop at 1.5 h: moved by −1.5 h, bins 2 to 5 fit
        let p2 = probe((6..=96).map(|k| f64::from(k) / 12.0).collect(), |t| {
            10.0 + t
        });
        let b = placebo_bins(&d, 3.0 * 3600.0, [(&p1, 4.0 * 3600.0), (&p2, 1.5 * 3600.0)]);
        assert_eq!(b, [2.0, 3.0]);
        // E1: o_r′(t + 1 h), the reference the mean of 10 + t over the samples in [1 h, 2 h]
        let x = subset(&d, |i| b.contains(&i));
        let x = donor(&x, 3.0 * 3600.0, (&p1, 4.0 * 3600.0)).unwrap();
        assert_eq!(x.t, [2.5, 3.5]);
        for &(j, lo) in x.sec.iter().flatten() {
            assert!((lo - ((11.0 + mid(j)) / 11.5).ln()).abs() < 1e-12);
        }
    }

    #[test]
    fn t_up_and_n_at_one_steepest_rise() {
        let p = probe((1..=60).map(|k| f64::from(k) / 12.0).collect(), |t| {
            50.0 + 10.0 * ((t - 37.0 / 12.0) / 0.2).tanh()
        });
        let [t, d, n] = p_c(&p, &Ok(3.0 * 3600.0));
        assert_eq!(t.unwrap(), 37.0 / 12.0);
        assert!((d.unwrap() - 1.0 / 12.0).abs() < 1e-12);
        assert_eq!(n.unwrap(), 1.0);
        // t_d at 5.9 h: no sample of [4.9 h, 6.9 h] has four samples after it
        assert!(p_c(&p, &Ok(5.9 * 3600.0))[0].is_err());
    }

    #[test]
    fn omega_plus_and_t_d_on_three_samples() {
        // samples at 2.75, 3.1 and 3.5 h lie in [t_d − 0.25 h, t_d + 0.5 h], t_d = 3 h
        let p = Probe {
            t: vec![2.0, 2.75, 3.1, 3.5, 4.0],
            ph: vec![],
            po2: vec![99.0, 50.0, 40.0, 60.0, 1.0],
        };
        let y: Vec<f64> = (0..5 * 3600)
            .map(|j| if j < 3 * 3600 { 1000.0 } else { 200.0 })
            .collect();
        let [d, om, t] = p_d(&Rec::new(y, false), &p, &Ok(3.0 * 3600.0), &Ok(100.0));
        assert!((d.unwrap() - (1.0 - 100.0 / 900.0)).abs() < 1e-12);
        assert!((om.unwrap() - 0.5).abs() < 1e-12);
        assert!((t.unwrap() - (1.0 - 100.0 / 900.0 - 0.5 / 1.5)).abs() < 1e-12);
    }

    #[test]
    fn window_fit_recovers_beta_without_noise() {
        let s = Shape {
            mu0: 0.3,
            kappa: 0.07,
            c_mu: 0.9,
            beta: -0.5,
        };
        let n = Nuisance {
            a: 50.0,
            g: 1500.0,
            t_half: 10.0,
        };
        let x = Fixed {
            f: 77.0,
            t_e: 9.6,
            t0: 0.0,
            s: 0.05,
        };
        let sec = (1..=6).map(|i| {
            (i * 3600..(i + 1) * 3600)
                .map(|j| (j, 0.3 * mid(j).sin()))
                .collect()
        });
        let mut d = Series {
            t: (1..=6).map(|i| f64::from(i) + 0.5).collect(),
            y: vec![],
            sec: sec.collect(),
            approx: false,
        };
        d.y = bins(&d, &s, &n, &x, false).unwrap();
        let s0 = Shape { beta: 0.0, ..s };
        let ([b, g, c], _) = window(&d, |i| i <= 5.0, s0, Nuisance { g: 1200.0, ..n }, &x).unwrap();
        assert!((b.unwrap() + 0.5).abs() < 1e-4 && (g.unwrap() - 1500.0).abs() < 1e-1);
        assert!(c.unwrap() < 1e-8);
        let (v, f) = window(&d, |i| i <= 2.0, s0, n, &x).unwrap();
        assert!(v[0].is_err() && f.is_none());
    }

    #[test]
    fn record_rows_by_content() {
        let r = recorded(RECORD).unwrap();
        let line = |s: &str| RECORD.lines().position(|l| l == s).unwrap() + 1;
        assert_eq!(r.map(line), [5, 15, 33, 126, 146, 38, 39, 40]);
        assert_eq!(item(r[0], "F = "), Some("76.87937116815307"));
        assert_eq!(item(r[0], "T_e = "), Some("9.637668169384948 h"));
        assert_eq!(item(r[0], "t0 = "), Some("0 (on bound) h"));
        assert_eq!(item(r[1], "t_d,c = "), Some("13.333333333333334 h"));
        let cell = |l: usize, i: usize| r[l].split(" | ").nth(i).unwrap();
        assert_eq!([cell(2, 3), cell(2, 4)], ["31.9972", "27.5163; 103.6423"]);
        assert_eq!([cell(6, 3), cell(7, 3)], ["34.6639", "34.6103"]);
        assert_eq!(item(cell(7, 2), "β = "), Some("-0.0973"));
    }

    #[test]
    fn a_base_fit_not_converged_stops_at_each_floor() {
        let fit = |ok: bool| Fit {
            ends: if ok { vec![0.0; 3] } else { vec![] },
            ..Fit::default()
        };
        let shape = Shape {
            mu0: 0.3,
            kappa: 0.07,
            c_mu: 0.9,
            beta: 0.0,
        };
        let step = |rung, bad: Option<usize>| Step {
            rung,
            shape,
            fits: std::array::from_fn(|j| fit(bad != Some(j))),
        };
        let base = |k: usize| -> Vec<_> {
            (0..3)
                .map(|i| (step(L0, None), step(L1, (i == k).then_some(2))))
                .collect()
        };
        assert!(gate(&base(3)).is_ok());
        for (k, f) in FLOORS.iter().enumerate() {
            let e = gate(&base(k)).unwrap_err();
            let want = format!("{STOP}: the base L1 fit on run c at {f} is not converged");
            assert_eq!(e, want);
        }
    }

    #[test]
    fn a_nested_fit_above_its_start_stops() {
        let fit = |chi2: f64| Fit {
            chi2,
            ..Fit::default()
        };
        let (l0, l1, own, cub) = (fit(10.0), fit(9.0), fit(9.0), fit(9.5));
        let fits = [("L0", &l0), ("L1", &l1), ("own", &own)];
        assert!(nested("x", &fits).is_ok());
        let e = nested("x", &[fits[0], fits[1], fits[2], ("cubic", &cub)]).unwrap_err();
        let want = "the check of Section 4.3 failed, x: the L2 cubic fit has chi2 9.5, above the 9 of the L1 fit it took a nested start from";
        assert_eq!(e, want);
        let e = nested("x", &[("L0", &l1), ("L1", &l0)]).unwrap_err();
        assert!(e.ends_with(
            "the L1 fit has chi2 10, above the 9 of the L0 fit it took a nested start from"
        ));
    }

    #[test]
    fn rule_rows_by_hand() {
        let nc: Stat = Err("why".into());
        // D-1, not demoted, cut 0: fired at F̂; not computable at F− and not fired at F+,
        // each flagged
        let r = rule_row(
            6,
            [
                &[Ok(0.2), Ok(0.1), Ok(0.3)],
                &[Ok(0.2), nc.clone(), Ok(0.3)],
                &[Ok(0.2), Ok(-0.1), Ok(0.3)],
            ],
        );
        let f = "FLAG: differs from F̂";
        let want = format!(
            "| D-1 | 0 | no | 0.1 | fired | not computable: why, Z = nc: why; {f} | not fired, Z = -0.1; {f} |\n"
        );
        assert_eq!(r, want);
        // the same outcome: no flag; not formed again: not evaluated
        let s = [Ok(0.2), Ok(-0.1), Ok(0.3)];
        let r = rule_row(6, [&s, &s, &[]]);
        let want = "| D-1 | 0 | no | -0.1 | not fired | not fired, Z = -0.1 | not formed again |\n";
        assert_eq!(r, want);
        // a demoted rule: its cut and Z, no outcome and no flag, even where it would fire
        let s = [Ok(-0.9), Ok(-0.9), Ok(-0.9)];
        let r = rule_row(1, [&s, &[], &[]]);
        let want = "| B-1 | 0.352129449558022 | yes | 0.9 | demoted (reported, decides nothing) | – | – |\n";
        assert_eq!(r, want);
    }

    #[test]
    fn events_and_z_with_a_run_not_computable() {
        let nc: Stat = Err("nc".into());
        // C-1: |n| > c in at least two runs
        let s = [Ok(3.0), nc.clone(), Ok(-5.0)];
        assert_eq!(event(4, &s, 2.0), Some(true));
        assert_eq!(event(4, &s, 4.0), None);
        assert_eq!(event(4, &s, 5.0), Some(false));
        // C-2: |n| <= c in all three; D-1: T_D > c in all three
        assert_eq!(event(5, &s, 9.0), None);
        assert_eq!(event(5, &s, 4.0), Some(false));
        assert_eq!(event(6, &[Ok(0.2), Ok(-0.1), nc.clone()], 0.0), Some(false));
        // B-1: β̂_pre < −c in at least two runs
        assert_eq!(event(1, &[Ok(-0.6), Ok(-0.7), Ok(0.1)], 0.5), Some(true));
        assert_eq!(z(1, &[Ok(-0.6), Ok(-0.7), Ok(0.1)]), Ok(0.6));
        assert_eq!(z(5, &[Ok(1.0), Ok(-4.0), Ok(2.0)]), Ok(4.0));
        assert_eq!(z(6, &[Ok(0.3), Ok(-0.1), Ok(0.2)]), Ok(-0.1));
        assert!(z(4, &s).is_err());
        assert_eq!(event(0, &[Ok(5.0)], 4.9), Some(true));
    }
}
