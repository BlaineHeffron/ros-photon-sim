//! The statistics of Section 3 of docs/exclusion-tests-spec.md and the events of its rules
//! (docs/exclusion-study/PLAN.md, §6 and §8). Written once: the synthetic study calls these
//! functions, and the run on the real files is to call them unchanged.

use super::*;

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
/// every fit made.
pub(crate) struct Pa {
    pub bins: Result<Vec<f64>, String>,
    pub chi2_l1: Stat,
    pub chi2: [Stat; 4],
    pub beta: [Stat; 4],
    pub adv: [Stat; 3],
    pub a: Stat,
    pub fits: Vec<Fit>,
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
        fits: [l0, l1]
            .into_iter()
            .chain(l2.into_iter().flatten())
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

/// P-B and P-G (Sections 3.2, 3.3) on run r (its series and t_d in s): [β̂, Ĝ, chi2] of the
/// window fits before the drop, after it and on bins 1 to 9; d_r; and the fits made. base:
/// the L0 and L1 steps of the base fits and the S2 quantities, or why there are none. An
/// error only for a fault (A4.3).
pub(crate) type Exponents = ([[Stat; 3]; 3], Stat, Vec<Fit>);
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
    let mut one = |keep: Result<Box<dyn Fn(f64) -> bool>, String>| match (at(), keep) {
        (Err(e), _) | (_, Err(e)) => Ok([0; 3].map(|_| Err(e.clone()))),
        (Ok((s, n, x)), Ok(k)) => window(d, k, s, n, x).map(|(v, f)| {
            fits.extend(f);
            v
        }),
    };
    let td = td.clone();
    let pre = one(td.clone().map(|td| {
        Box::new(move |i: f64| (i + 1.0) * 3600.0 <= td - sec(0.25)) as Box<dyn Fn(f64) -> bool>
    }))?;
    let post = one(td.map(|td| Box::new(move |i: f64| i * 3600.0 >= td + sec(0.5)) as _))?;
    let early = one(Ok(Box::new(|i: f64| i + 1.0 <= 10.0)))?;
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
