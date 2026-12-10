//! Emission model of docs/model-spec.md, Section 9: file readers, exclusions and binning
//! (module data), the model (Eqs. 1-4, 6), the objective of Section 4.3, a simplex
//! minimiser with the Gauss-Newton polish and convergence standard of Amendment 4, the
//! kappa floor and the certificate fit of Amendment 5, recovery checks on synthetic
//! series, and the driver (module driver).
//! `check <dir>` reads the dataset files and prints structural facts only; `run <dir>`
//! computes every registered test and writes the results with a provenance record.

mod data;
mod driver;

use rand::{SeedableRng, rngs::StdRng};
use rand_distr::{Distribution, Normal, Poisson};
use std::f64::consts::LN_2;

/// Fractional systematic level s of Section 4.3, fixed in the spec at 0.05 (raised only
/// by the S2 calibration, `Fixed::s`).
const S_SYS: f64 = 0.05;
/// Reference time of the transient, Eq. 6 (h).
const T_REF: f64 = 0.5;
/// Rule of Section 4.3: summed held-out chi-square must fall by at least this.
const RULE_DROP: f64 = 9.0;
/// Tolerance of an approximate bin value, Eq. 11 (A2.14), in shot-noise standard deviations.
const ETA: f64 = 0.01;
/// Tolerance of the convergence standard (A4.7), on chi2 in rule (a) and on P in rule (b).
const CONVERGED: f64 = 1e-6;
/// Floor of kappa in every fit of the ladders (A5.4).
const KAPPA_MIN: f64 = 1e-3;
/// Floor of T_e (h) in the S2 calibration (A5.2).
const TE_MIN: f64 = 1e-3;
/// Settings of the polish (Section 9 item 4, A4.5) for the coordinates mu0, kappa, c_mu,
/// beta, A, G, t_half of the ladders, then F, A, T_e, t0 of the S2 calibration (A5.2):
/// closed lower and upper bound, typical size typ_j, and the step limit a_j + b_j |x_j|.
/// Settings of the search, not estimates.
const POLISH: [(f64, f64, f64, f64, f64); 11] = [
    (1e-6, f64::INFINITY, 0.1, 0.1, 0.5),
    (KAPPA_MIN, f64::INFINITY, 0.1, 0.1, 1.0),
    (0.0, 1.0, 0.1, 0.3, 0.0),
    (f64::NEG_INFINITY, f64::INFINITY, 0.1, 1.0, 0.0),
    (0.0, f64::INFINITY, 10.0, 50.0, 0.5),
    (0.0, f64::INFINITY, 100.0, 100.0, 0.5),
    (f64::NEG_INFINITY, f64::INFINITY, 1.0, 1.5, 0.0),
    (0.0, f64::INFINITY, 10.0, 20.0, 0.5),
    (0.0, f64::INFINITY, 10.0, 50.0, 0.5),
    (TE_MIN, f64::INFINITY, 1.0, 1.0, 1.0),
    (0.0, f64::INFINITY, 0.1, 0.1, 1.0),
];

/// Shape parameters shared by all runs (Section 2.3). Labels from the spec:
/// mu0 (h^-1) supported, kappa speculative, c_mu speculative, beta speculative.
#[derive(Clone, Copy, Debug)]
struct Shape {
    mu0: f64,
    kappa: f64,
    c_mu: f64,
    beta: f64,
}

/// Per-run nuisances (Section 4.1): A_r (cps, supported), G_r (cps, supported),
/// t_half (h, no label in the spec).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Nuisance {
    a: f64,
    g: f64,
    t_half: f64,
}

/// Quantities the spec fits on S2 and then fixes (Section 4.2): floor F (cps; its
/// existence established, its split unsupported), T_e (h) and t0 (h) of Eq. 6
/// (both speculative), and the systematic level s of every cell-run fit (Section 4.3).
#[derive(Clone, Copy, Debug)]
struct Fixed {
    f: f64,
    t_e: f64,
    t0: f64,
    s: f64,
}

/// Rung selector (Section 4.1): which of c_mu and beta are free.
/// A pinned parameter takes its null value 0.
#[derive(Clone, Copy, Debug)]
struct Rung {
    c_mu: bool,
    beta: bool,
}
const L0: Rung = Rung {
    c_mu: false,
    beta: false,
};
const L1: Rung = Rung {
    c_mu: true,
    beta: false,
};
const L2: Rung = Rung {
    c_mu: true,
    beta: true,
};

/// Name of the model of a rung (Section 4.1, A1.7).
fn rung_name(r: Rung) -> &'static str {
    match (r.c_mu, r.beta) {
        (false, false) => "L0",
        (true, false) => "L1",
        (false, true) => "L0+β",
        (true, true) => "L2",
    }
}

/// One run on a bin grid: nominal bin centres t (h; search settings only), mean rate y
/// (cps) over the surviving seconds, and per bin the surviving rows (j, ln o_j): row j
/// covers j s to j + 1 s, o_j is the oxygen reading at its centre relative to the 1-2 h
/// reference (Sections 2.3, 5.5), kept as its logarithm for o^beta. approx permits an approximate search (A2.16); only
/// `synth` sets it, so no series read from a file can be fitted with one.
#[derive(Clone)]
struct Series {
    t: Vec<f64>,
    y: Vec<f64>,
    sec: Vec<Vec<(usize, f64)>>,
    approx: bool,
}

/// Splits a free-parameter vector [mu0, kappa, (c_mu), (beta), A, G, t_half]
/// into shape and nuisances, pinning the parameters the rung does not free.
fn split(v: &[f64], r: Rung) -> (Shape, Nuisance) {
    let mut i = 2;
    let mut take = |free: bool| {
        if free {
            i += 1;
            v[i - 1]
        } else {
            0.0
        }
    };
    let s = Shape {
        mu0: v[0],
        kappa: v[1],
        c_mu: take(r.c_mu),
        beta: take(r.beta),
    };
    (
        s,
        Nuisance {
            a: v[i],
            g: v[i + 1],
            t_half: v[i + 2],
        },
    )
}

/// The free vector of rung r for shape s and nuisances n: the inverse of `split`.
fn join(s: &Shape, n: &Nuisance, r: Rung) -> Vec<f64> {
    let shape = [s.mu0, s.kappa].into_iter().chain(r.c_mu.then_some(s.c_mu));
    let shape = shape.chain(r.beta.then_some(s.beta));
    shape.chain([n.a, n.g, n.t_half]).collect()
}

/// Eq. 3: relative density u and relative growth rate phi at time t (h), from the
/// closed form (1+k) ln u - k ln(1-u) = (1+k) mu0 (t - t_c), u(t_half) = 1/2, divided by
/// 1 + k so that nothing overflows: with b = 1/(1+k), a = k b and
/// r = -b ln 2 + mu0 (t - t_half), it reads g(z) = a z - b ln(1 + e^-z) = r in
/// z = ln(u/(1-u)). g is increasing and concave, so Newton's method converges
/// monotonically from any start left of the root, and a last step below 1e-7 leaves an
/// error below 1e-14 in z. The starts used are all left of the root: the tangent step
/// from the previous call's solution w = (z, r, 1 - u) (warm), or a lower bound of the
/// root (cold: r if r < 0; else r/a or the lower bound of the root of a z = (b/2) e^-z).
/// Where the root lies beyond z = +-745, u and phi are 0 or 1 to double precision;
/// k = 0 has the closed form (abrupt arrest, Section 5.5). If neither start converges in
/// 100 steps, the result is NaN, never a value short of the criterion. Below kappa of
/// about 3e-311, 1 - u at arrest is subnormal, and phi carries its quantisation.
fn growth(t: f64, s: &Shape, t_half: f64, w: &mut (f64, f64, f64)) -> (f64, f64) {
    Eq3::new(s, t_half).at(t, w)
}

/// `growth` at one shape and t_half, with what depends on them alone computed once.
struct Eq3 {
    a: f64,
    b: f64,
    r0: f64,
    top: f64,
    mu0: f64,
    t_half: f64,
}

impl Eq3 {
    fn new(s: &Shape, t_half: f64) -> Eq3 {
        let b = 1.0 / (1.0 + s.kappa);
        let a = s.kappa * b;
        let (r0, top, mu0) = (-LN_2 * b, 745.0 * a, s.mu0);
        Eq3 {
            a,
            b,
            r0,
            top,
            mu0,
            t_half,
        }
    }

    /// The lower bound of the root of a z = (b/2) e^-z, out of line.
    #[cold]
    fn lower(&self) -> f64 {
        let lc = (0.5 * self.b).ln() - self.a.ln(); // ln c; c itself can overflow
        if lc > 1.0 { lc - lc.ln() } else { 0.0 }
    }

    #[inline(always)]
    fn at(&self, t: f64, w: &mut (f64, f64, f64)) -> (f64, f64) {
        let (a, b) = (self.a, self.b);
        let r = self.r0 + self.mu0 * (t - self.t_half);
        if r >= self.top || r <= -745.0 {
            *w = COLD;
            return if r > -745.0 { (1.0, 0.0) } else { (0.0, 1.0) };
        }
        if a == 0.0 {
            return (r.exp(), 1.0);
        }
        let cold = || match r < 0.0 {
            true => r,
            false => (r / a).max(self.lower()),
        };
        let warm = w.0 + (r - w.1) / (a + b * w.2);
        for z0 in [warm, f64::NAN] {
            let mut z = if z0.is_finite() { z0 } else { cold() };
            for _ in 0..100 {
                let e = (-z.abs()).exp();
                let (u, v) = if z >= 0.0 { (1.0, e) } else { (e, 1.0) };
                let (u, v) = (u / (1.0 + e), v / (1.0 + e)); // u and 1 - u
                let dz = (a * z - b * ((-z).max(0.0) + e.ln_1p()) - r) / (a + b * v);
                z -= dz;
                if dz.abs() <= 1e-7f64.max(1e-12 * z.abs()) {
                    let (u, v) = (u - u * v * dz, v + u * v * dz); // to first order in dz
                    *w = (z, r, v);
                    return (u, v / (a + b * v));
                }
            }
        }
        *w = COLD;
        (f64::NAN, f64::NAN)
    }
}

/// Start of the solve of Eq. 3 with no previous solution.
const COLD: (f64, f64, f64) = (0.0, f64::NAN, 0.5);

/// Expected count rate C_r(t) in cps, given ln o and (u, phi) of Eq. 3 at t.
fn rate(t: f64, lo: f64, g: (f64, f64), s: &Shape, n: &Nuisance, x: &Fixed) -> f64 {
    x.f + n.a * ell(t, x) + sigma(lo, g, s, n) // Eq. 1, with S_r = sigma_r (Eq. 4)
}

/// sigma_r of Eq. 2 in cps, given ln o and (u, phi) of Eq. 3.
fn sigma(lo: f64, (u, phi): (f64, f64), s: &Shape, n: &Nuisance) -> f64 {
    let o_beta = if s.beta == 0.0 {
        1.0
    } else {
        (s.beta * lo).exp()
    };
    n.g * u * ((1.0 - s.c_mu) + s.c_mu * phi) * o_beta
}

/// The transient shape l(t) of Eq. 6, t in h.
fn ell(t: f64, x: &Fixed) -> f64 {
    (1.0 + x.t_e / (t + x.t0)).ln() / (1.0 + x.t_e / (T_REF + x.t0)).ln()
}

/// Mean of f(row, ln o) over the surviving rows of each bin: Eq. 10 for any function f.
fn means(d: &Series, mut f: impl FnMut(usize, f64) -> f64) -> Vec<f64> {
    let mean =
        |r: &Vec<(usize, f64)>| r.iter().map(|&(j, o)| f(j, o)).sum::<f64>() / r.len() as f64;
    d.sec.iter().map(mean).collect()
}

/// Gauss-Legendre nodes on [-1, 1], in order, with the weights (summing to 1) of the
/// 3-point rule and of the 2-point rule.
const GL: [(f64, f64, f64); 5] = [
    (-0.774_596_669_241_483_4, 5.0 / 18.0, 0.0),
    (-0.577_350_269_189_625_8, 0.0, 0.5),
    (0.0, 8.0 / 18.0, 0.0),
    (0.577_350_269_189_625_8, 0.0, 0.5),
    (0.774_596_669_241_483_4, 5.0 / 18.0, 0.0),
];

/// Model value of each bin. Exact: Eq. 10, the mean of C over the surviving seconds of
/// the bin, each at its centre with its own o (Section 5.5). Approximate (A2.13) only
/// if asked and d.approx, so a series read from a file always gets Eq. 10: every 300 surviving seconds that lie side by side are
/// replaced by 3-point Gauss-Legendre quadrature of C over their 300 s, with ln o
/// interpolated between the two neighbouring seconds, if it agrees with the 2-point rule
/// to 1/100 of the tolerance of Eq. 11; otherwise, and for every other second, C is
/// summed exactly. (The 2-point rule fails first where the rate turns sharply, as at
/// small kappa near the arrest.)
/// None outside the parameter domain of Section 2.3 (mu0 > 0, kappa >= 0,
/// 0 <= c_mu <= 1, A >= 0, G >= 0). A and G are count rates; a negative G would let
/// rung L0 fall, which Section 4.1 excludes.
fn bins(d: &Series, s: &Shape, n: &Nuisance, x: &Fixed, approx: bool) -> Option<Vec<f64>> {
    bins_with(d, s, n, x, approx, &Ell::new(d, x), None)
}

/// l(t) of Eq. 6 at x at the times `bins` evaluates it on d: per bin, at each surviving
/// second, and at the five nodes of each block of 300 seconds, in the order of `bins`.
struct Ell {
    row: Vec<Vec<f64>>,
    node: Vec<Vec<[f64; 5]>>,
}

impl Ell {
    fn new(d: &Series, x: &Fixed) -> Ell {
        let sec = |j: usize| (j as f64 + 0.5) / 3600.0;
        let row = |r: &Vec<(usize, f64)>| r.iter().map(|e| ell(sec(e.0), x)).collect();
        let node = |r: &Vec<(usize, f64)>| {
            let (mut v, mut k) = (vec![], 0);
            while k < r.len() {
                if !(d.approx && r.get(k + 299).is_some_and(|e| e.0 == r[k].0 + 299)) {
                    k += 1;
                    continue;
                }
                v.push(GL.map(|(node, ..)| ell(sec(r[k].0) + (149.5 + 150.0 * node) / 3600.0, x)));
                k += 300;
            }
            v
        };
        let (row, node) = (
            d.sec.iter().map(row).collect(),
            d.sec.iter().map(node).collect(),
        );
        Ell { row, node }
    }
}

/// (u, phi) of Eq. 3 at every surviving second of d, with the bit patterns of the mu0,
/// kappa and t_half they were solved at.
type Grown = std::sync::Arc<([u64; 3], Vec<Vec<(f64, f64)>>)>;

/// The `Grown` of s and t_half, by the chain of solves of an exact `bins`.
fn grown(d: &Series, s: &Shape, t_half: f64) -> Grown {
    let (eq, mut w) = (Eq3::new(s, t_half), COLD);
    let sec = |j: usize| (j as f64 + 0.5) / 3600.0;
    let row = |r: &Vec<(usize, f64)>| r.iter().map(|e| eq.at(sec(e.0), &mut w)).collect();
    let key = [s.mu0, s.kappa, t_half].map(f64::to_bits);
    std::sync::Arc::new((key, d.sec.iter().map(row).collect()))
}

/// `bins` with l(t) from l, and in exact mode (u, phi) from g if given.
fn bins_with(
    d: &Series,
    s: &Shape,
    n: &Nuisance,
    x: &Fixed,
    approx: bool,
    l: &Ell,
    g: Option<&Grown>,
) -> Option<Vec<f64>> {
    if !(s.mu0 > 0.0 && s.kappa >= 0.0 && (0.0..=1.0).contains(&s.c_mu) && n.a >= 0.0 && n.g >= 0.0)
    {
        return None;
    }
    debug_assert!(!(approx && g.is_some()));
    let approx = approx && d.approx; // never on a series read from a file (A2.16)
    let eq = Eq3::new(s, n.t_half);
    let mut w = COLD;
    let mut c = |t: f64, o: f64, l: f64, g: Option<(f64, f64)>| {
        x.f + n.a * l + sigma(o, g.unwrap_or_else(|| eq.at(t, &mut w)), s, n) // `rate`
    };
    let sec = |j: usize| (j as f64 + 0.5) / 3600.0;
    let mean = |(i, r): (usize, &Vec<(usize, f64)>)| {
        let (mut sum, mut k, mut b) = (0.0, 0, 0);
        while k < r.len() {
            if !(approx && r.get(k + 299).is_some_and(|e| e.0 == r[k].0 + 299)) {
                sum += c(sec(r[k].0), r[k].1, l.row[i][k], g.map(|g| g.1[i][k]));
                k += 1;
                continue;
            }
            let (mut g3, mut g2) = (0.0, 0.0);
            for (q, (node, w3, w2)) in GL.into_iter().enumerate() {
                let tau = 149.5 + 150.0 * node; // seconds after the centre of row k
                let (m, f) = (tau as usize, tau.fract());
                let o = r[k + m].1 + f * (r[k + m + 1].1 - r[k + m].1);
                let v = c(sec(r[k].0) + tau / 3600.0, o, l.node[i][b][q], None);
                (g3, g2) = (g3 + w3 * v, g2 + w2 * v);
            }
            sum += match (g3 - g2).abs() <= 0.01 * ETA * (g3 / r.len() as f64).sqrt() {
                true => 300.0 * g3,
                false => (k..k + 300)
                    .map(|j| c(sec(r[j].0), r[j].1, l.row[i][j], None))
                    .sum(),
            };
            k += 300;
            b += 1;
        }
        sum / r.len() as f64
    };
    Some(d.sec.iter().enumerate().map(mean).collect())
}

/// Normalised residuals r_i = (y_i - c_i)/D_i of Section 4.3 on bin values c (A4.5), with
/// var_i = D_i^2 = c_i/live_i + (s c_i)^2 and c_i the model value C-bar_i of Eq. 10, not
/// the observed mean; each formed as a ratio to the sd so that a large c_i cannot
/// overflow. None outside the domain (no c, or some c_i not finite and > 0).
fn resid(d: &Series, c: Option<&[f64]>, s: f64) -> Option<Vec<f64>> {
    let terms = c?.iter().zip(&d.y).zip(&d.sec);
    terms
        .map(|((&c, y), r)| {
            (c.is_finite() && c > 0.0).then(|| (y - c) / (c / r.len() as f64).sqrt().hypot(s * c))
        })
        .collect()
}

/// Weighted chi-square of Section 4.3: the sum of the squared residuals in the order of
/// the bins. Infinite outside the domain, so that the search rejects it.
fn chi2(d: &Series, c: Option<&[f64]>, s: f64) -> f64 {
    resid(d, c, s).map_or(f64::INFINITY, |r| squares(&r))
}

/// Sum of the squares of r, in order.
fn squares(r: &[f64]) -> f64 {
    r.iter().map(|r| r.powi(2)).sum()
}

/// q of A2.15: the largest |a_i - e_i| / sqrt(e_i/live_i) over the bins, a approximate
/// and e exact bin values. NaN where no q can be formed: an exact value missing, not
/// finite or not positive, or an approximate value that is NaN.
fn q(d: &Series, a: Option<&[f64]>, e: Option<&[f64]>) -> f64 {
    let (Some(a), Some(e)) = (a, e) else {
        return f64::NAN;
    };
    let r: Vec<f64> = a
        .iter()
        .zip(e)
        .zip(&d.sec)
        .map(|((a, &e), s)| match e.is_finite() && e > 0.0 {
            true => (a - e).abs() / (e / s.len() as f64).sqrt(),
            false => f64::NAN,
        })
        .collect();
    match r.iter().any(|v| v.is_nan()) {
        true => f64::NAN,
        false => r.into_iter().fold(0.0, f64::max),
    }
}

/// Fit chosen from the starts (Section 9 item 4, A2.15, A4.4), each given as (q, exact
/// chi2) at its returned point: the one with the lowest exact chi2 if every q is at most
/// ETA (NaN fails), else None, which voids the fit. A NaN chi2 ranks last.
fn pick(pts: &[(f64, f64)]) -> Option<usize> {
    let key = |i: usize| {
        if pts[i].1.is_nan() {
            f64::INFINITY
        } else {
            pts[i].1
        }
    };
    let best = (0..pts.len()).min_by(|&a, &b| key(a).total_cmp(&key(b)));
    best.filter(|_| pts.iter().all(|p| p.0 <= ETA))
}

/// A fit: the point, its exact chi2, and for an approximate search, per start, q and the
/// approximate minus the exact chi2 at the returned point (A2.15); void if the control
/// failed and the fit was redone exactly. For a fit of the ladders (A4.5, A4.7): the
/// start reported (0-2 fixed, from 3 nested), the exact chi2 of the end of every start,
/// the certificate P at the reported point (NaN if undefined), and, if the check of
/// Section 4.3 voided it (A4.3), its exact chi2 and that of the fit it started from. The
/// point and P of every end (A5.3, A5.7). For a calibration fit with kappa above 1000
/// (A5.5): the other of the searched fit and the certificate fit, and whether this is the
/// certificate fit.
#[derive(Debug, Default)]
struct Fit {
    v: Vec<f64>,
    chi2: f64,
    checks: Vec<(f64, f64)>,
    void: bool,
    start: usize,
    ends: Vec<f64>,
    p: f64,
    nest: Option<(f64, f64)>,
    xs: Vec<Vec<f64>>,
    ps: Vec<f64>,
    alt: Option<Box<Fit>>,
    certified: bool,
}

impl Fit {
    /// Ends with a finite chi2 at most CONVERGED above the reported one, the reported end
    /// included (A4.7 (a), A4.8).
    fn agree(&self) -> usize {
        let near = |e: &&f64| e.is_finite() && **e - self.chi2 <= CONVERGED;
        self.ends.iter().filter(near).count()
    }

    /// The convergence standard of Section 4.3 (A4.7): rules (a) and (b).
    fn converged(&self) -> bool {
        self.chi2.is_finite() && self.agree() >= 2 && self.p <= CONVERGED
    }

    /// The standard of the S2 fit (A5.3): rule (a), and rule (b) at some end within 1e-6.
    fn s2_converged(&self) -> bool {
        let b = |j: usize| {
            self.ends[j].is_finite()
                && self.ends[j] - self.chi2 <= CONVERGED
                && self.ps[j] <= CONVERGED
        };
        self.chi2.is_finite() && self.agree() >= 2 && (0..self.ends.len()).any(b)
    }

    /// chi2 of the searched fit, which the check of Section 4.3 compares (A5.5).
    fn searched(&self) -> f64 {
        match (&self.alt, self.certified) {
            (Some(a), true) => a.chi2,
            _ => self.chi2,
        }
    }

    /// The listed ends (A5.7), each as (point, chi2, P): ends with a finite chi2 more than
    /// 1e-6 and at most 1 above the reported one and P at most 1e-6; for a certified fit
    /// also the ends of the searched fit with kappa at most 1000, with no lower limit.
    fn listed(&self) -> Vec<(&[f64], f64, f64)> {
        fn ok(f: &Fit, j: usize, rep: f64, lo: f64) -> Option<(&[f64], f64, f64)> {
            let d = f.ends[j] - rep;
            (f.ends[j].is_finite() && d > lo && d <= 1.0 && f.ps[j] <= CONVERGED)
                .then(|| (&f.xs[j][..], f.ends[j], f.ps[j]))
        }
        let own = (0..self.ends.len()).filter_map(|j| ok(self, j, self.chi2, CONVERGED));
        let s = self.alt.as_deref().filter(|_| self.certified).into_iter();
        let s = s.flat_map(|a| (0..a.ends.len()).map(move |j| (a, j)));
        let s = s.filter(|(a, j)| a.xs[*j][1] <= 1000.0);
        own.chain(s.filter_map(|(a, j)| ok(a, j, self.chi2, f64::NEG_INFINITY)))
            .collect()
    }
}

/// Fits Eq. 1 to d from the starting points, p mapping a free vector to the model, with
/// the s of x; k as in `fit_with`. A fit of the ladders: kappa below 1e-3 lies outside
/// its domain (A5.4).
fn fit(
    d: &Series,
    x: &Fixed,
    starts: &[Vec<f64>],
    k: &[usize],
    p: impl Fn(&[f64]) -> (Shape, Nuisance) + Sync,
) -> Fit {
    let l = Ell::new(d, x);
    fit_with(d, x.s, starts, k, |v, approx| {
        let (s, n) = p(v);
        (s.kappa >= KAPPA_MIN).then(|| bins_with(d, &s, &n, x, approx, &l, None))?
    })
}

/// Fits d from the starting points by the chi-square of Section 4.3 at level s, `at`
/// mapping a free vector to the bin values (None outside the domain). From each start,
/// one simplex run; for a fit of the ladders, k names the coordinates of the free vector
/// in POLISH, starts after the three fixed ones are nested (A4.2, A4.6), and the polish
/// follows each run (A4.5); for the S2 calibration, k names F, A, T_e and t0 (A5.2). k is
/// empty for T1 and T7, which keep the registered search. The search is exact throughout
/// unless d.approx (synthetic series only, A2.16); then it uses approximate bin values and the control of A2.15 follows:
/// the end of each start is checked against Eq. 10, and if any fails, or if the reported
/// exact chi2 exceeds that of a nested start (the check of Section 4.3, A4.3, A4.4), the
/// fit is repeated exactly from the same starts. Every reported chi2 is exact.
fn fit_with(
    d: &Series,
    s: f64,
    starts: &[Vec<f64>],
    k: &[usize],
    at: impl Fn(&[f64], bool) -> Option<Vec<f64>> + Sync,
) -> Fit {
    let search = |approx| -> Vec<(Vec<f64>, f64, f64)> {
        let f = |v: &[f64]| chi2(d, at(v, approx).as_deref(), s);
        let r = |v: &[f64]| resid(d, at(v, approx).as_deref(), s);
        par(starts.iter().enumerate().map(|(i, x0)| {
            move || {
                let (v, fv) = minimise(f, x0, if i < 3 { 0.0 } else { 1e-6 });
                match k.is_empty() {
                    true => (v, fv, f64::NAN),
                    false => polish(r, k, &v, fv),
                }
            }
        }))
    };
    let (mut checks, mut nest) = (vec![], None);
    if d.approx {
        let pts = search(true);
        let qe: Vec<(f64, f64)> = pts
            .iter()
            .map(|(v, ..)| {
                let e = at(v, false);
                (
                    q(d, at(v, true).as_deref(), e.as_deref()),
                    chi2(d, e.as_deref(), s),
                )
            })
            .collect();
        checks = pts.iter().zip(&qe).map(|(p, e)| (e.0, p.1 - e.1)).collect();
        // exact chi2 of each nested start: that of the fit it came from (A4.3)
        let below = starts[3.min(starts.len())..].iter();
        let below = below.map(|v| chi2(d, at(v, false).as_deref(), s));
        let below = below.fold(f64::INFINITY, f64::min);
        match pick(&qe) {
            Some(i) if qe[i].1 <= below => {
                return Fit {
                    v: pts[i].0.clone(),
                    chi2: qe[i].1,
                    checks,
                    start: i,
                    ends: qe.iter().map(|e| e.1).collect(),
                    p: pts[i].2,
                    xs: pts.iter().map(|p| p.0.clone()).collect(),
                    ps: pts.iter().map(|p| p.2).collect(),
                    ..Fit::default()
                };
            }
            Some(i) => nest = Some((qe[i].1, below)),
            None => {}
        }
    }
    let pts = search(false);
    let i = pick(&pts.iter().map(|p| (0.0, p.1)).collect::<Vec<_>>()).expect("a start");
    Fit {
        v: pts[i].0.clone(),
        chi2: pts[i].1,
        checks,
        void: d.approx,
        start: i,
        ends: pts.iter().map(|p| p.1).collect(),
        p: pts[i].2,
        nest,
        xs: pts.iter().map(|p| p.0.clone()).collect(),
        ps: pts.iter().map(|p| p.2).collect(),
        ..Fit::default()
    }
}

/// The polish of Section 9 item 4 (A4.5): damped Gauss-Newton on the residuals r (None
/// outside the domain), with the bounds of POLISH as an active set, begun at the simplex
/// end x0 with chi2 f0, coordinate j of x0 being POLISH[k[j]]. Returns its end, the chi2
/// there and the certificate P there (NaN if undefined).
fn polish(
    r: impl Fn(&[f64]) -> Option<Vec<f64>> + Sync,
    k: &[usize],
    x0: &[f64],
    f0: f64,
) -> (Vec<f64>, f64, f64) {
    polish_with(|x, _: Option<&()>| Some((r(x)?, ())), k, x0, f0)
}

/// `polish` with residuals r that also return a value T made at the point, which r is
/// given back when it evaluates a point of the Jacobian or a step from that point.
fn polish_with<T: Sync>(
    r: impl Fn(&[f64], Option<&T>) -> Option<(Vec<f64>, T)> + Sync,
    k: &[usize],
    x0: &[f64],
    f0: f64,
) -> (Vec<f64>, f64, f64) {
    let n = x0.len();
    let set = |j: usize| POLISH[k[j]];
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    // residuals and chi2 at a valid point; None at an invalid one
    let at = |x: &[f64], t: Option<&T>| {
        let (r, t) = r(x, t).filter(|r| r.0.iter().all(|v| v.is_finite()))?;
        let f = squares(&r);
        f.is_finite().then_some((r, f, t))
    };
    // g = J'r and H = J'J at x, forward differences, backward if the forward point is out
    // of bounds or invalid; a column with neither is zero
    let gn = |x: &[f64], r: &[f64], t: &T| {
        let col = |j: usize| {
            let (lo, hi, typ, ..) = set(j);
            let h = 1e-6 * x[j].abs().max(typ);
            for h in [h, -h] {
                let mut y = x.to_vec();
                y[j] += h;
                if let Some((ry, ..)) = (lo..=hi).contains(&y[j]).then(|| at(&y, Some(t))).flatten()
                {
                    return ry.iter().zip(r).map(|(a, b)| (a - b) / h).collect();
                }
            }
            vec![0.0; r.len()]
        };
        let jac = par((0..n).map(|j| move || col(j)));
        let g: Vec<f64> = jac.iter().map(|c| dot(c, r)).collect();
        let hm: Vec<Vec<f64>> = jac
            .iter()
            .map(|a| jac.iter().map(|b| dot(a, b)).collect())
            .collect();
        (g, hm)
    };
    // the step d of (H + lam diag(H)) d = -g in the free coordinates, by Gauss-Jordan
    // elimination with the largest pivot (the last on a tie); None if singular
    let step = |g: &[f64], hm: &[Vec<f64>], free: &[usize], lam: f64| {
        let entries = free
            .iter()
            .flat_map(|&i| free.iter().map(move |&j| hm[i][j]));
        if !entries
            .chain(free.iter().map(|&i| g[i]))
            .all(f64::is_finite)
        {
            return None;
        }
        let m = free.len();
        let mut t: Vec<Vec<f64>> = free
            .iter()
            .map(|&i| {
                let row = free
                    .iter()
                    .map(|&j| hm[i][j] + if i == j { lam * hm[i][i] } else { 0.0 });
                row.chain([-g[i]]).collect()
            })
            .collect();
        for c in 0..m {
            let p = (c..m).max_by(|&a, &b| t[a][c].abs().total_cmp(&t[b][c].abs()))?;
            if !(t[p][c].is_finite() && t[p][c].abs() > 1e-300) {
                return None;
            }
            t.swap(c, p);
            let pivot = t[c].clone();
            for (_, row) in t.iter_mut().enumerate().filter(|(i, _)| *i != c) {
                let f = row[c] / pivot[c];
                for (a, p) in row[c..].iter_mut().zip(&pivot[c..]) {
                    *a -= f * p;
                }
            }
        }
        let mut d = vec![0.0; n];
        for (c, &j) in free.iter().enumerate() {
            d[j] = t[c][m] / t[c][c];
        }
        d.iter().all(|v| v.is_finite()).then_some(d)
    };
    // the polish begins at the simplex end clamped into the bounds (step 1 to 4)
    let mut x: Vec<f64> = (0..n).map(|j| x0[j].clamp(set(j).0, set(j).1)).collect();
    let (mut lam, mut small, mut its) = (1e-3, 0, 0);
    let (f, p) = match at(&x, None) {
        None => (f64::INFINITY, f64::NAN),
        Some((mut res, mut f, mut t)) => {
            let p = 'polish: loop {
                let (g, hm) = gn(&x, &res, &t);
                let free: Vec<usize> = (0..n)
                    .filter(|&j| {
                        let (lo, hi, ..) = set(j);
                        hm[j][j] != 0.0
                            && !(x[j] == lo && g[j] > 0.0)
                            && !(x[j] == hi && g[j] < 0.0)
                    })
                    .collect();
                let p = step(&g, &hm, &free, 1e-9)
                    .map(|d| 0.0 - free.iter().map(|&j| g[j] * d[j]).sum::<f64>())
                    .filter(|p| p.is_finite())
                    .unwrap_or(f64::NAN);
                if small == 3 || p <= 1e-10 || its == 200 {
                    break p;
                }
                its += 1;
                loop {
                    let y = step(&g, &hm, &free, lam).map(|d| {
                        let y = |j: usize| {
                            let (lo, hi, _, a, b) = set(j);
                            let l = a + b * x[j].abs();
                            (x[j] + d[j].clamp(-l, l)).clamp(lo, hi)
                        };
                        (0..n).map(y).collect::<Vec<f64>>()
                    });
                    match y.and_then(|y| Some((at(&y, Some(&t))?, y))) {
                        Some(((ry, fy, ty), y)) if fy < f => {
                            small = if f - fy <= 1e-12 * (1.0 + f) {
                                small + 1
                            } else {
                                0
                            };
                            (x, res, f, lam, t) = (y, ry, fy, (lam / 3.0).max(1e-12), ty);
                            break;
                        }
                        _ => {
                            lam *= 4.0;
                            if lam > 1e12 {
                                break 'polish p;
                            }
                        }
                    }
                }
            };
            (f, p)
        }
    };
    // never above the simplex end (only the clamp of mu0 could cause it)
    match f > f0 {
        true => (x0.to_vec(), f0, f64::NAN),
        false => (x, f, p),
    }
}

/// Runs each job on its own thread and returns the results in the order of the jobs, so
/// that no result depends on the number of threads or on scheduling.
fn par<T: Send>(jobs: impl IntoIterator<Item = impl FnOnce() -> T + Send>) -> Vec<T> {
    std::thread::scope(|sc| {
        let h: Vec<_> = jobs.into_iter().map(|j| sc.spawn(j)).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Derivative-free simplex search (Nelder-Mead) from one starting point; returns the
/// point it ends at and its value. A NaN value is taken as +infinity. The first simplex
/// steps a coordinate of absolute value at most tiny by 0.1, every other by 10 % of
/// itself: tiny is 0 at a fixed start, as merged, and 1e-6 at a nested start (A4.6).
fn minimise(f: impl Fn(&[f64]) -> f64, x0: &[f64], tiny: f64) -> (Vec<f64>, f64) {
    let eval = |x: Vec<f64>| {
        let fx = f(&x);
        (x, if fx.is_nan() { f64::INFINITY } else { fx }) // NaN, of either sign, ranks last
    };
    let n = x0.len();
    let mut p: Vec<_> = (0..=n)
        .map(|i| {
            let mut x = x0.to_vec();
            if i > 0 {
                x[i - 1] += if x[i - 1].abs() <= tiny {
                    0.1
                } else {
                    0.1 * x[i - 1]
                };
            }
            eval(x)
        })
        .collect();
    for _ in 0..20_000 {
        p.sort_by(|a, b| a.1.total_cmp(&b.1));
        if p[n].1 - p[0].1 <= 1e-10 * (1.0 + p[0].1.abs()) {
            break;
        }
        let c: Vec<f64> = (0..n)
            .map(|j| p[..n].iter().map(|q| q.0[j]).sum::<f64>() / n as f64)
            .collect();
        let along = |t: f64| {
            eval(
                c.iter()
                    .zip(&p[n].0)
                    .map(|(c, w)| c + t * (c - w))
                    .collect(),
            )
        };
        let r = along(1.0);
        if r.1 < p[0].1 {
            let e = along(2.0);
            p[n] = if e.1 < r.1 { e } else { r };
        } else if r.1 < p[n - 1].1 {
            p[n] = r;
        } else {
            let k = if r.1 < p[n].1 {
                along(0.5)
            } else {
                along(-0.5)
            };
            if k.1 < r.1.min(p[n].1) {
                p[n] = k;
            } else {
                let b = p[0].0.clone();
                for q in &mut p[1..] {
                    *q = eval(q.0.iter().zip(&b).map(|(x, b)| b + 0.5 * (x - b)).collect());
                }
            }
        }
    }
    p.sort_by(|a, b| a.1.total_cmp(&b.1));
    p.swap_remove(0)
}

/// Three starting points for the nuisances (A, G, t_half), read off the data:
/// A from the first bin, G from the largest bin, t_half at the quartiles of the span.
fn nuisance_starts(d: &Series, x: &Fixed) -> [[f64; 3]; 3] {
    let (t0, t1) = (d.t[0], d.t[d.t.len() - 1]);
    let g = (d.y.iter().cloned().fold(f64::MIN, f64::max) - x.f).max(0.0);
    [0.25, 0.5, 0.75].map(|q| [(d.y[0] - x.f).max(0.0), g, t0 + q * (t1 - t0)])
}

/// Fit of rung r on a calibration run: from the fixed starting points (A1.13), then one
/// nested start from each fit beneath it, given with its rung, in order (A4.2), each with
/// kappa raised to 1e-3 if below it (A5.4); if kappa of the fit is above 1000, the
/// certificate fit follows (A5.5).
fn calibrate(d: &Series, r: Rung, x: &Fixed, below: &[(&Fit, Rung)]) -> Fit {
    // Generic shape start (algorithm setting, not an estimate): mu0 0.5 h^-1, kappa 1, c_mu 0.5, beta 0.5.
    let shape0 = Shape {
        mu0: 0.5,
        kappa: 1.0,
        c_mu: 0.5,
        beta: 0.5,
    };
    let fixed =
        nuisance_starts(d, x).map(|[a, g, t_half]| join(&shape0, &Nuisance { a, g, t_half }, r));
    let nested = below.iter().map(|(f, b)| {
        let (s, n) = split(&f.v, *b);
        join(&s, &n, r)
    });
    let starts = fixed.into_iter().chain(nested).map(|mut v| {
        v[1] = v[1].max(KAPPA_MIN);
        v
    });
    let f = fit(d, x, &starts.collect::<Vec<_>>(), &coords(r), |v| {
        split(v, r)
    });
    match f.v[1] > 1000.0 {
        true => certify(d, r, x, f),
        false => f,
    }
}

/// The certificate fit (A5.5) of the calibration fit f of rung r: kappa held at 1e6, the
/// polish alone from the end of each start of f, the start in place of the simplex end,
/// exact throughout; then `choose`.
fn certify(d: &Series, r: Rung, x: &Fixed, f: Fit) -> Fit {
    let full = |v: &[f64]| [&v[..1], &[1e6], &v[1..]].concat();
    let l = Ell::new(d, x);
    // bin values at v, with (u, phi) from g if made at the same mu0, kappa and t_half;
    // and the (u, phi) used
    let at = |v: &[f64], g: Option<&Grown>| {
        let (s, n) = split(&full(v), r);
        let key = [s.mu0, s.kappa, n.t_half].map(f64::to_bits);
        let g = g.filter(|g| g.0 == key).cloned();
        let g = g.unwrap_or_else(|| grown(d, &s, n.t_half));
        (bins_with(d, &s, &n, x, false, &l, Some(&g)), g)
    };
    let k: Vec<usize> = coords(r).into_iter().filter(|&j| j != 1).collect();
    let pts = par(f.xs.iter().map(|e| {
        let k = &k;
        move || {
            let v = [&e[..1], &e[2..]].concat();
            let r = |v: &[f64], g: Option<&Grown>| {
                let (c, g) = at(v, g);
                Some((resid(d, c.as_deref(), x.s)?, g))
            };
            let (v, c, p) = polish_with(r, k, &v, chi2(d, at(&v, None).0.as_deref(), x.s));
            (full(&v), c, p)
        }
    }));
    let i = pick(&pts.iter().map(|p| (0.0, p.1)).collect::<Vec<_>>()).expect("a start");
    let c = Fit {
        v: pts[i].0.clone(),
        chi2: pts[i].1,
        start: i,
        ends: pts.iter().map(|p| p.1).collect(),
        p: pts[i].2,
        xs: pts.iter().map(|p| p.0.clone()).collect(),
        ps: pts.iter().map(|p| p.2).collect(),
        ..Fit::default()
    };
    choose(f, c)
}

/// The certificate fit c is reported, marked certified, if it is converged (A4.7) and its
/// chi2 is at most 1e-5 above that of the searched fit f; otherwise f stands (A5.5). The
/// reported fit keeps the other.
fn choose(f: Fit, c: Fit) -> Fit {
    let certified = c.converged() && c.chi2 <= f.chi2 + 1e-5;
    let (mut rep, other) = if certified { (c, f) } else { (f, c) };
    (rep.alt, rep.certified) = (Some(Box::new(other)), certified);
    rep
}

/// The coordinates in POLISH of the free vector of a calibration fit of rung r.
fn coords(r: Rung) -> Vec<usize> {
    (0..7)
        .filter(|&j| (j != 2 || r.c_mu) && (j != 3 || r.beta))
        .collect()
}

/// Calibrates rung r on runs[0] (Section 4.2), with nested starts from the fits below,
/// then makes its held-out fits.
fn score(runs: &[Series; 3], r: Rung, x: &Fixed, below: &[(&Fit, Rung)]) -> Step {
    let cal = calibrate(&runs[0], r, x, below);
    let shape = split(&cal.v, r).0;
    let [b, c] = held_out(runs, shape, x);
    Step {
        rung: r,
        shape,
        fits: [cal, b, c],
    }
}

/// The held-out fits on runs[1] and runs[2] of a shape: only the three nuisances fitted,
/// the two in parallel.
fn held_out(runs: &[Series; 3], shape: Shape, x: &Fixed) -> [Fit; 2] {
    let held = par([1, 2].map(|h| {
        move || {
            let starts = nuisance_starts(&runs[h], x).map(Vec::from);
            fit(&runs[h], x, &starts, &[4, 5, 6], |v| {
                let (a, g, t_half) = (v[0], v[1], v[2]);
                (shape, Nuisance { a, g, t_half })
            })
        }
    }));
    <[Fit; 2]>::try_from(held).unwrap()
}

/// Nuisances of a fit: the last three entries of its point.
fn nuisance(f: &Fit) -> Nuisance {
    let v = &f.v[f.v.len() - 3..];
    Nuisance {
        a: v[0],
        g: v[1],
        t_half: v[2],
    }
}

/// A statistic, or why it is not computable (A1.21).
type Stat = Result<f64, String>;

/// Rule of Section 4.3 on the falls of `falls`: the summed held-out chi-square falls by
/// at least 9 and falls in each run; None where that is not computable (A3.2, A4.7).
fn earns(f: &[Stat; 3]) -> Option<bool> {
    let fell = |s: &Stat| is(s, |v| v > 0.0);
    all(&[is(&f[0], |v| v >= RULE_DROP), fell(&f[1]), fell(&f[2])])
}

/// "At least k of v hold", where None is a condition on a statistic that is not
/// computable: Some only if every value that statistic could take gives the same
/// answer (A1.21).
fn least(k: usize, v: &[Option<bool>]) -> Option<bool> {
    let t = v.iter().filter(|b| **b == Some(true)).count();
    let u = v.iter().filter(|b| b.is_none()).count();
    match (t >= k, t + u < k) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => None,
    }
}

fn all(v: &[Option<bool>]) -> Option<bool> {
    least(v.len(), v)
}

fn is(s: &Stat, f: impl Fn(f64) -> bool) -> Option<bool> {
    s.as_ref().ok().map(|&v| f(v))
}

/// One rung scored: its selector, the shape fitted on the calibration run, and the fits
/// on the calibration run and on the two held-out runs.
#[derive(Debug)]
struct Step {
    rung: Rung,
    shape: Shape,
    fits: [Fit; 3],
}

impl Step {
    /// chi2 of fit k (0 the calibration run, 1 and 2 held out), or not computable if it,
    /// or the calibration fit its shape comes from, is not converged (A4.7). runs names
    /// the runs, the calibration run first.
    fn chi2(&self, k: usize, runs: [&str; 3]) -> Stat {
        match [0, k].into_iter().find(|&i| !self.fits[i].converged()) {
            Some(i) => Err(format!(
                "the {} fit to run {} is not converged",
                rung_name(self.rung),
                runs[i]
            )),
            None => Ok(self.fits[k].chi2),
        }
    }
}

/// Falls of chi2_b + chi2_c, chi2_b and chi2_c from step old to step new (Section 4.3).
fn falls(new: &Step, old: &Step, runs: [&str; 3]) -> [Stat; 3] {
    fall(
        [1, 2].map(|k| new.chi2(k, runs)),
        [1, 2].map(|k| old.chi2(k, runs)),
    )
}

/// Falls of the sum and of each of the held-out chi2 from o to n, each not computable if
/// a chi2 it is formed from is not (A3.2 (c)).
fn fall(n: [Stat; 2], o: [Stat; 2]) -> [Stat; 3] {
    let sum = || -> Stat { Ok(o[0].clone()? + o[1].clone()? - n[0].clone()? - n[1].clone()?) };
    let one = |k: usize| -> Stat { Ok(o[k].clone()? - n[k].clone()?) };
    [sum(), one(0), one(1)]
}

/// The ladder of Section 4.1: L0, L1 and beta freed on top of the best accepted rung
/// (L2, or L0+beta if L1 fails, A1.7), with the rule's outcomes, None where not
/// computable. If whether L1 earns its place is not computable, the ladder stops there
/// with two steps (A4.7). iv: in the primary ladder, the fit with c_mu and beta free
/// made for T9 (iv) alone when L1 fails (A1.7). runs names the runs, calibration first.
/// In the primary ladder (A5.7): the held-out fits of the listed ends of the calibration
/// fit of each step, where made, and why (i) and (iii) are not computable when the listed
/// ends disagree; the outcome is then None.
#[derive(Debug, Default)]
struct Ladder {
    runs: [&'static str; 3],
    steps: Vec<Step>,
    l1_earns: Option<bool>,
    l2_earns: Option<bool>,
    iv: Option<Fit>,
    held: [Option<Vec<[Fit; 2]>>; 3],
    split: [Option<String>; 2],
}

impl Ladder {
    /// Whether the rung of step i (1 or 2) earns its place, or why that is not computable:
    /// the listed ends disagree (A5.7), or the first fall that is not computable, which
    /// names the fit (A4.7).
    fn earns(&self, i: usize) -> Result<bool, String> {
        let below = &self.steps[[0, 0, usize::from(self.l1_earns == Some(true))][i]];
        let why = || {
            let f = falls(&self.steps[i], below, self.runs);
            f.into_iter().find_map(Result::err).unwrap_or_default()
        };
        let split = self.split[i - 1].clone();
        [self.l1_earns, self.l2_earns][i - 1].ok_or_else(|| split.unwrap_or_else(why))
    }

    /// The best accepted rung, or why it is not known.
    fn best(&self) -> Result<&Step, String> {
        let l1 = self.earns(1)?;
        let l2 = self.earns(2)?;
        Ok(&self.steps[if l2 { 2 } else { usize::from(l1) }])
    }

    /// A5.7 for part (i) (steps lo 0 and up 1) or (iii) (the base and step 2) in the
    /// primary ladder, where the outcome of the reported pair is known: the held-out fits
    /// of the listed ends of the two calibration fits, made once for each fit, and the
    /// outcome of every pair of ends; if one differs or is undetermined, the outcome
    /// becomes None and split says why.
    fn combine(&mut self, runs: &[Series; 3], x: &Fixed, lo: usize, up: usize) {
        let Some(want) = [self.l1_earns, self.l2_earns][up - 1] else {
            return;
        };
        for i in [lo, up] {
            if self.held[i].is_none() {
                let (f, r) = (&self.steps[i].fits[0], self.steps[i].rung);
                let shapes = f.listed().into_iter().map(|e| split(e.0, r).0);
                self.held[i] = Some(par(shapes.map(|s| move || held_out(runs, s, x))));
            }
        }
        let ends = |i: usize| {
            let (st, n) = (&self.steps[i], rung_name(self.steps[i].rung));
            let held = self.held[i].iter().flatten().enumerate().map(|(j, h)| {
                let c = |k: usize| match h[k].converged() {
                    true => Ok(h[k].chi2),
                    false => Err(format!(
                        "the held-out fit to run {} of listed end {} of the {n} fit is not converged",
                        self.runs[k + 1],
                        j + 1
                    )),
                };
                (format!("listed end {} of {n}", j + 1), [c(0), c(1)])
            });
            let rep = [1, 2].map(|k| st.chi2(k, self.runs));
            let mut v = vec![(format!("the reported end of {n}"), rep)];
            v.extend(held);
            v
        };
        let (a, b) = (ends(lo), ends(up));
        let mut why = vec![];
        for (nl, l) in &a {
            for (nu, u) in &b {
                let f = fall(u.clone(), l.clone());
                why.extend(match earns(&f) {
                    Some(e) if e == want => None,
                    Some(e) => Some(format!("{nl} with {nu}: earns {e}")),
                    None => Some(format!("{nl} with {nu}: undetermined")),
                });
            }
        }
        // where a combination differs or is undetermined, also the held-out fits not converged
        if !why.is_empty() {
            let open = a[1..].iter().chain(&b[1..]).flat_map(|e| e.1.iter());
            why.extend(open.filter_map(|s| s.clone().err()));
            self.split[up - 1] = Some(format!(
                "the listed ends disagree (A5.7): {}",
                why.join("; ")
            ));
            [&mut self.l1_earns, &mut self.l2_earns][up - 1].take();
        }
    }

    /// Every fit of the ladder.
    fn fits(&self) -> impl Iterator<Item = &Fit> + Clone {
        let held = self.held.iter().flatten().flatten().flatten();
        self.steps
            .iter()
            .flat_map(|s| &s.fits)
            .chain(&self.iv)
            .chain(held)
    }

    /// The check of Section 4.3 (A4.3): no calibration fit above a fit it took a nested
    /// start from. An error names the ladder, the two fits and their chi2.
    fn check(&self) -> Result<(), String> {
        let cal = |i: usize| (rung_name(self.steps[i].rung), &self.steps[i].fits[0]);
        let mut pairs = vec![(cal(1), cal(0))];
        if self.steps.len() == 3 {
            pairs.push((cal(2), cal(usize::from(self.l1_earns == Some(true)))));
        }
        if let Some(f) = &self.iv {
            let iv = ("T9 (iv)", f);
            pairs.extend([(iv, cal(1)), (iv, cal(2))]);
        }
        for ((up, u), (down, d)) in pairs {
            if u.searched() > d.chi2 {
                return Err(format!(
                    "check of Section 4.3 failed in the ladder calibrated on run {}: the {up} fit has chi2 {}, above the {} of the {down} fit it took a nested start from",
                    self.runs[0],
                    u.searched(),
                    d.chi2
                ));
            }
        }
        Ok(())
    }
}

/// Fits voided by the control, of them those voided by the check of Section 4.3 (A4.9),
/// checked points at which no q could be formed (an exact bin value not finite or not
/// positive, or an approximate value NaN), and the largest q of the others (0 for exact
/// searches).
fn breaches<'a>(fits: impl Iterator<Item = &'a Fit> + Clone) -> (usize, usize, usize, f64) {
    // the searched fit of a certified one keeps its control record (A5.5)
    let fits = fits.flat_map(|f| std::iter::once(f).chain(f.alt.as_deref()));
    let qs = || fits.clone().flat_map(|f| &f.checks).map(|c| c.0);
    (
        fits.clone().filter(|f| f.void).count(),
        fits.clone().filter(|f| f.nest.is_some()).count(),
        qs().filter(|q| q.is_nan()).count(),
        qs().fold(0.0, f64::max),
    )
}

/// Ladder of Section 4.1: L1 on top of L0, then beta freed on top of the best accepted
/// rung; runs[0] calibrates, runs[1] and runs[2] are held out. Nested starts as A4.2. iv:
/// the primary ladder, which makes the fit for T9 (iv) and applies A5.7.
fn ladder(runs: &[Series; 3], x: &Fixed, names: [&'static str; 3], iv: bool) -> Ladder {
    let s0 = score(runs, L0, x, &[]);
    let s1 = score(runs, L1, x, &[(&s0.fits[0], L0)]);
    let mut l = Ladder {
        runs: names,
        l1_earns: earns(&falls(&s1, &s0, names)),
        steps: vec![s0, s1],
        ..Ladder::default()
    };
    if iv {
        l.combine(runs, x, 0, 1);
    }
    let Some(l1) = l.l1_earns else {
        return l;
    };
    let base = &l.steps[usize::from(l1)];
    let s2 = score(
        runs,
        Rung {
            beta: true,
            ..base.rung
        },
        x,
        &[(&base.fits[0], base.rung)],
    );
    l.l2_earns = earns(&falls(&s2, base, names));
    if iv && !l1 {
        let below = [(&l.steps[1].fits[0], L1), (&s2.fits[0], s2.rung)];
        l.iv = Some(calibrate(&runs[0], L2, x, &below));
    }
    l.steps.push(s2);
    if iv {
        l.combine(runs, x, usize::from(l1), 2);
    }
    l
}

/// AR(1) series on the 1 h grid with standard deviation sd and correlation time 1 h.
fn ar1(len: usize, sd: f64, rng: &mut StdRng) -> Vec<f64> {
    let rho = (-1.0f64).exp(); // lag-1 correlation of 1 h bins at 1 h correlation time
    let innov = Normal::new(0.0, sd * (1.0 - rho * rho).sqrt()).unwrap();
    let mut e = Normal::new(0.0, sd).unwrap().sample(rng);
    (0..len)
        .map(|_| {
            let now = e;
            e = rho * e + innov.sample(rng);
            now
        })
        .collect()
}

/// Synthetic run made as a file is recorded and read as a file is read (Section 4.3,
/// A2.10): rows of 1 s counts from row 0 (72,000 in the check: to the end of hour 20),
/// each a Poisson draw with mean
/// C(t_j) (1 + eps_i), eps = ar1 with sd S_SYS, one value per 1 h bin i. The oxygen
/// series is a synthetic probe (no probe data is read), sampled every 300 s from 300 s
/// to the end:
/// (1 - depth u phi) (1 + w_i), w = ar1 with sd O_SD per 1 h bin for i h < t <= i + 1 h,
/// so that oxygen is not a function of the growth curve alone. Rows before the first
/// sample take its reading (generator only). The series then goes through the
/// exclusions and binning of a bioreactor file. approx permits an approximate search.
fn synth(
    s: &Shape,
    n: &Nuisance,
    x: &Fixed,
    depth: f64,
    rows: usize,
    rng: &mut StdRng,
    approx: bool,
) -> Series {
    let (y, pt, pv) = record(s, n, x, depth, rows, rng);
    let (d, _) = data::bin(&y, 3600, true, Some((&pt, &pv))).expect("synthetic run bins");
    Series { approx, ..d }
}

/// The 1 s counts and the probe series (times in h, pO2) of a synthetic run, as `synth`
/// describes.
fn record(
    s: &Shape,
    n: &Nuisance,
    x: &Fixed,
    depth: f64,
    rows: usize,
    rng: &mut StdRng,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut g = COLD;
    let pt: Vec<f64> = (1..=rows.div_ceil(300)).map(|k| k as f64 / 12.0).collect();
    let w = ar1(rows.div_ceil(3600), O_SD, rng);
    let pv: Vec<f64> = pt
        .iter()
        .map(|&t| {
            let (u, phi) = growth(t, s, n.t_half, &mut g);
            (1.0 - depth * u * phi) * (1.0 + w[t.ceil() as usize - 1])
        })
        .collect();
    let t: Vec<f64> = (0..rows).map(|j| (j as f64 + 0.5) / 3600.0).collect();
    let clamped: Vec<f64> = t.iter().map(|t| t.max(pt[0])).collect(); // rows before 300 s
    let o = data::oxygen(&pt, &pv, &clamped).expect("synthetic probe");
    let eps = ar1(rows.div_ceil(3600), S_SYS, rng);
    let y: Vec<f64> = (0..t.len())
        .map(|j| {
            let c = rate(t[j], o[j].ln(), growth(t[j], s, n.t_half, &mut g), s, n, x);
            Poisson::new(c * (1.0 + eps[j / 3600])).unwrap().sample(rng)
        })
        .collect();
    (y, pt, pv)
}

/// Standard deviation of the synthetic oxygen fluctuation (synthetic choice).
const O_SD: f64 = 0.1;

/// Synthetic truth. c_mu = 0.9 and the beta values are set by the task. The other
/// values were chosen so that magnitudes resemble the summary numbers quoted in spec
/// Section A (floor near 100 cps, net peaks near 1000-1700 cps, start level of run c
/// near 1500 cps, drop near 12-13 h); no dataset file was read and nothing was fitted.
/// T_e, t0, mu0, kappa, the oxygen dip depths and O_SD are arbitrary.
const TRUTH_FIXED: Fixed = Fixed {
    f: 100.0,
    t_e: 2.0,
    t0: 0.25,
    s: S_SYS,
};
const TRUTH_RUNS: [(Nuisance, f64); 3] = [
    (
        Nuisance {
            a: 100.0,
            g: 1000.0,
            t_half: 12.0,
        },
        0.3,
    ),
    (
        Nuisance {
            a: 300.0,
            g: 1300.0,
            t_half: 11.5,
        },
        0.7,
    ),
    (
        Nuisance {
            a: 1500.0,
            g: 1700.0,
            t_half: 12.5,
        },
        0.4,
    ),
];

/// Runs the ladder on reps replicates of three synthetic runs with the given truth beta,
/// one thread per replicate; approx permits approximate searches under the control.
fn recovery(beta: f64, seed: u64, reps: usize, approx: bool) -> Vec<Ladder> {
    let s = Shape {
        mu0: 0.4,
        kappa: 0.5,
        c_mu: 0.9,
        beta,
    };
    let mut rng = StdRng::seed_from_u64(seed);
    let sets: Vec<_> = (0..reps)
        .map(|_| TRUTH_RUNS.map(|(n, d)| synth(&s, &n, &TRUTH_FIXED, d, 72_000, &mut rng, approx)))
        .collect();
    par(sets
        .iter()
        .map(|r| move || ladder(r, &TRUTH_FIXED, ["a", "b", "c"], false)))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match &args[..] {
        [cmd, rest @ ..] if cmd == "study" => return driver::study::main(rest),
        [] => {}
        [cmd, dir] if cmd == "check" => return data::check(dir),
        [cmd, dir] if cmd == "run" => return driver::run(dir).map(|out| print!("{out}")),
        [cmd, dir] if cmd == "exclusion" => {
            let out = driver::program(dir, driver::RECORD);
            return out.map(|out| print!("{out}"));
        }
        _ => {
            return Err("usage: ros-photon-sim [check <dir> | run <dir> | exclusion <dir>]".into());
        }
    }
    println!("approximate search (Gauss-Legendre on 300 s, A2.13) with the control of A2.15;");
    println!("no q: an exact bin value not finite or not positive, or an approximate value NaN");
    println!("nested starts, polish and convergence standard of Amendment 4 (A4.9)");
    println!("kappa >= 1e-3 and the certificate at kappa = 1e6 of Amendment 5 (A5.10)");
    for beta in [0.0, 1.0] {
        let out = recovery(beta, 1, 8, true);
        println!("truth c_mu = 0.9, beta = {beta}");
        for (i, o) in out.iter().enumerate() {
            o.check()?;
            let (voids, nest, no_q, q_max) = breaches(o.fits());
            let third = o
                .steps
                .get(2)
                .map_or("–".into(), |s| format!("{:.3}", s.shape.beta));
            let says =
                |b: Option<bool>| b.map_or("not computable", |b| if b { "yes" } else { "no" });
            let open: Vec<String> = o
                .steps
                .iter()
                .map(|s| {
                    let n = s.fits.iter().filter(|f| !f.converged()).count();
                    format!("{} {n}", rung_name(s.rung))
                })
                .collect();
            println!(
                "  rep {i}: c_mu(L1) = {:.3}  beta(third rung) = {third}  L1 earns: {}  third rung earns: {}  fits not converged: {}  voided fits: {voids} (by the check of Section 4.3: {nest}; points with no q: {no_q})  largest q: {q_max:.1e}",
                o.steps[1].shape.c_mu,
                says(o.l1_earns),
                says(o.l2_earns),
                open.join(", ")
            );
        }
        let n = |f: fn(&Ladder) -> Option<bool>| out.iter().filter(|o| f(o) == Some(true)).count();
        println!(
            "  L1 earns {}/{}, third rung earns {}/{}",
            n(|o| o.l1_earns),
            out.len(),
            n(|o| o.l2_earns),
            out.len()
        );
        // by rung, calibration fits certified at kappa = 1e6 and with a listed end (A5.10)
        let by = |f: fn(&Fit) -> bool| {
            let mut m: Vec<(&str, usize)> = vec![];
            for s in out.iter().flat_map(|o| &o.steps) {
                let (r, c) = (rung_name(s.rung), usize::from(f(&s.fits[0])));
                match m.iter_mut().find(|e| e.0 == r) {
                    Some(e) => e.1 += c,
                    None => m.push((r, c)),
                }
            }
            m.iter()
                .map(|(r, c)| format!("{r} {c}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!(
            "  calibration fits certified at kappa = 1e6: {}; with a listed end: {}",
            by(|f| f.certified),
            by(|f| !f.listed().is_empty())
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rung_selector_pins_null_values() {
        let (s, n) = split(&[0.4, 0.5, 100.0, 1000.0, 12.0], L0);
        assert_eq!((s.c_mu, s.beta), (0.0, 0.0));
        assert_eq!(
            n,
            Nuisance {
                a: 100.0,
                g: 1000.0,
                t_half: 12.0
            }
        );
        let (s, n) = split(&[0.4, 0.5, 0.9, 100.0, 1000.0, 12.0], L1);
        assert_eq!((s.c_mu, s.beta), (0.9, 0.0));
        assert_eq!(n.t_half, 12.0);
        let (s, n) = split(
            &[0.4, 0.5, 0.9, 1.0, 100.0, 1000.0, 12.0],
            Rung { beta: true, ..L1 },
        );
        assert_eq!((s.c_mu, s.beta, n.t_half), (0.9, 1.0, 12.0));
        let (s, n) = split(
            &[0.4, 0.5, 1.0, 100.0, 1000.0, 12.0],
            Rung { beta: true, ..L0 },
        );
        assert_eq!((s.c_mu, s.beta, n.a), (0.0, 1.0, 100.0));
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1.0)
    }

    /// The merged solver of Eq. 3 (bisection, 60 halvings), kept as the oracle.
    fn growth_ref(t: f64, s: &Shape, t_half: f64) -> (f64, f64) {
        let k = s.kappa;
        let rhs = -LN_2 + (1.0 + k) * s.mu0 * (t - t_half);
        if k == 0.0 && rhs >= 0.0 {
            return (1.0, 0.0);
        }
        let (mut lo, mut hi) = (0.0f64, 1.0);
        for _ in 0..60 {
            let u = 0.5 * (lo + hi);
            if (1.0 + k) * u.ln() - k * (1.0 - u).ln() < rhs {
                lo = u;
            } else {
                hi = u;
            }
        }
        let u = 0.5 * (lo + hi);
        (u, (1.0 + k) * (1.0 - u) / (k + (1.0 - u)))
    }

    /// Eq. 10 as written: the mean over the surviving seconds of C at each centre.
    fn bins_ref(d: &Series, s: &Shape, n: &Nuisance, x: &Fixed) -> Vec<f64> {
        let c = |&(j, o): &(usize, f64)| {
            let t = (j as f64 + 0.5) / 3600.0;
            rate(t, o, growth_ref(t, s, n.t_half), s, n, x)
        };
        d.sec
            .iter()
            .map(|r| r.iter().map(c).sum::<f64>() / r.len() as f64)
            .collect()
    }

    #[test]
    fn growth_matches_eq3_by_hand_and_the_bisection() {
        let s = |kappa| split(&[0.4, kappa, 0.0, 0.0, 0.0], L0).0;
        let g = |t, k| growth(t, &s(k), 12.0, &mut { COLD });
        assert!(close(g(12.0, 0.5).0, 0.5));
        let (u, phi) = g(10.0, 0.0); // kappa = 0: exponential before arrest
        assert!(close(u, 0.5 * (-0.8f64).exp()) && close(phi, 1.0));
        assert_eq!(g(14.0, 0.0), (1.0, 0.0));
        assert_eq!(g(14.0, 1e-17), (1.0, 0.0)); // no 0/0 past arrest
        let ((u, phi), h) = (g(12.5, 0.5), 1e-4);
        let du = (g(12.5 + h, 0.5).0 - g(12.5 - h, 0.5).0) / (2.0 * h);
        assert!((du - 0.4 * u * phi).abs() < 1e-7, "{du} {}", 0.4 * u * phi);
        // Newton, cold and warm, against the bisection, across the domain
        for k in [0.0, 1e-17, 1e-6, 1e-3, 0.05, 0.5, 5.0, 1e3] {
            let mut w = COLD;
            for i in 0..=4000 {
                let t = i as f64 * 0.01;
                let (a, b) = (growth(t, &s(k), 12.0, &mut w), growth_ref(t, &s(k), 12.0));
                assert!(close(a.0, b.0) && close(a.1, b.1), "{k} {t} {a:?} {b:?}");
                let c = growth(t, &s(k), 12.0, &mut (3.0, f64::NAN, 0.5)); // cold start
                assert!(close(a.0, c.0) && close(a.1, c.1), "{k} {t} {a:?} {c:?}");
            }
        }
    }

    /// Root z of Eq. 3 divided by 1 + k, a z - b ln(1 + e^-z) = r, by bisection.
    fn root(a: f64, b: f64, r: f64) -> f64 {
        let (mut lo, mut hi) = (-800.0f64, 800.0);
        for _ in 0..200 {
            let z = 0.5 * (lo + hi);
            if a * z - b * (-z).exp().ln_1p() < r {
                lo = z;
            } else {
                hi = z;
            }
        }
        0.5 * (lo + hi)
    }

    #[test]
    fn growth_in_extreme_corners() {
        let rel = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs();
        let g = |t, mu0, kappa, t_half, w: &mut (f64, f64, f64)| {
            let s = Shape {
                mu0,
                kappa,
                c_mu: 0.0,
                beta: 0.0,
            };
            growth(t, &s, t_half, w)
        };
        // Eq. 3 by the root of its closed form in z, without growth or growth_ref
        let eq3 = |t: f64, mu0: f64, k: f64, t_half: f64| {
            let (b, a) = (1.0 / (1.0 + k), k / (1.0 + k));
            let z = root(a, b, -LN_2 * b + mu0 * (t - t_half));
            let (u, v) = (1.0 / (1.0 + (-z).exp()), 1.0 / (1.0 + z.exp()));
            (u, v / (a + b * v))
        };
        // tiny kappa past arrest, where the short-circuit resets the state, then a cold
        // solve backwards
        assert_eq!(g(20.0, 0.4, 1e-308, 12.0, &mut { COLD }), (1.0, 0.0));
        let mut w = COLD;
        assert_eq!(g(14.0, 0.4, 1e-308, 12.0, &mut w), (1.0, 0.0));
        let (u, phi) = g(1.0, 0.4, 1e-308, 12.0, &mut w);
        assert!(rel(u, 0.5 * (-4.4f64).exp()) && rel(phi, 1.0), "{u} {phi}");
        // a warm step backwards from a converged finite state at arrest
        let mut w = COLD;
        let _ = g(12.0, LN_2, 1e-100, 11.0, &mut w);
        assert!(w.1.is_finite(), "{w:?}");
        let ((u, phi), (eu, ephi)) = (
            g(1.0, LN_2, 1e-100, 11.0, &mut w),
            eq3(1.0, LN_2, 1e-100, 11.0),
        );
        assert!(rel(u, eu) && rel(phi, ephi), "{u} {phi} {eu} {ephi}");
        // tiny kappa at arrest (r = 0): phi = z/(1 + z) with z e^z = 1/kappa
        for (k, want) in [
            (1e-310, 0.0),
            (1e-100, 0.99557),
            (1e-50, 0.99103),
            (1e-20, 0.0),
        ] {
            let (u, phi) = g(12.0, LN_2, k, 11.0, &mut { COLD });
            let (eu, ephi) = eq3(12.0, LN_2, k, 11.0);
            assert!(rel(u, eu) && rel(phi, ephi), "{k}: {u} {phi} {eu} {ephi}");
            assert!(want == 0.0 || (phi - want).abs() < 1e-5, "{k}: {phi}");
        }
        // huge kappa: logistic; huge |t_half|: the two tails
        let e = 1.0 / (1.0 + 4.4f64.exp());
        let (u, phi) = g(1.0, 0.4, 1e308, 12.0, &mut { COLD });
        assert!(rel(u, e) && rel(phi, 1.0 - e), "{u} {phi}");
        assert_eq!(g(1.0, 0.4, 1e3, 1e308, &mut { COLD }), (0.0, 1.0));
        assert_eq!(g(1.0, 0.4, 1e3, -1e308, &mut { COLD }), (1.0, 0.0));
    }

    #[test]
    fn eq10_by_hand_on_two_seconds() {
        // rows 7 and 8 of a file: t_j = 7.5 s and 8.5 s, o = 0.5 and 2; F = 100, T_e = 2 h,
        // t0 = 0.25 h; A = 20, G = 300; kappa = 0 before arrest: u = e^(mu0 (t - t_half))/2,
        // phi = 1. Uses neither rate nor bins_ref.
        let sec = vec![vec![(7, 0.5f64.ln()), (8, 2.0f64.ln())]];
        let d = Series {
            t: vec![0.5],
            y: vec![0.0],
            sec,
            approx: false,
        };
        let n = Nuisance {
            a: 20.0,
            g: 300.0,
            t_half: 12.0,
        };
        for beta in [0.0, 2.0] {
            let s = Shape {
                mu0: 0.4,
                kappa: 0.0,
                c_mu: 0.6,
                beta,
            };
            let c = |seconds: f64, o: f64| {
                let t = seconds / 3600.0;
                let ell = (1.0 + 2.0 / (t + 0.25)).ln() / (1.0f64 + 2.0 / 0.75).ln();
                100.0 + 20.0 * ell + 300.0 * 0.5 * (0.4 * (t - 12.0)).exp() * o.powf(beta)
            };
            let want = (c(7.5, 0.5) + c(8.5, 2.0)) / 2.0;
            let got = bins(&d, &s, &n, &TRUTH_FIXED, false).unwrap()[0];
            assert!((got - want).abs() <= 1e-12 * want, "{beta}: {got} {want}");
        }
    }

    #[test]
    fn nan_objective_never_ranks_best() {
        let neg_nan = f64::NAN.copysign(-1.0);
        let f = |v: &[f64]| match v[0] > 2.0 {
            true => neg_nan,
            false => (v[0] - 1.0).powi(2),
        };
        let (x, fx) = minimise(f, &[1.9], 0.0); // the second vertex, 2.09, is NaN
        assert!((x[0] - 1.0).abs() < 1e-3 && fx < 1e-8, "{x:?} {fx}");
        assert_eq!(pick(&[(0.0, 5.0), (0.0, neg_nan), (0.0, 4.0)]), Some(2));
    }

    #[test]
    fn rate_matches_eqs_1_2_6_by_hand() {
        // F = 100, T_e = 2, t0 = 0.25; kappa = 1 at t = t_half gives u = 1/2, phi = 2/3,
        // so sigma = 300 * 0.5 * (0.4 + 0.6 * 2/3) * 0.5^2 = 30 at o = 0.5, beta = 2.
        let v = |t_half| [0.4, 1.0, 0.6, 2.0, 20.0, 300.0, t_half];
        let c = |t: f64| {
            let (s, n) = split(&v(t), Rung { beta: true, ..L1 });
            rate(
                t,
                0.5f64.ln(),
                growth(t, &s, n.t_half, &mut { COLD }),
                &s,
                &n,
                &TRUTH_FIXED,
            )
        };
        assert!(close(c(0.5), 100.0 + 20.0 + 30.0)); // l(t_ref) = 1
        let ell = (1.0f64 + 2.0 / 1.75).ln() / (1.0f64 + 2.0 / 0.75).ln(); // l(1.5 h)
        assert!(close(c(1.5), 100.0 + 20.0 * ell + 30.0));
    }

    #[test]
    fn chi2_and_rule_by_hand() {
        let d = Series {
            t: vec![0.5],
            y: vec![110.0],
            sec: vec![vec![(0, 0.0), (1, 0.0), (2, 0.0), (3, 0.0)]],
            approx: false,
        };
        let (s, n) = split(&[0.4, 1.0, 0.0, 0.0, 0.5], L0); // C = F = 100
        let x = &TRUTH_FIXED;
        let c = |s: &Shape, n: &Nuisance| chi2(&d, bins(&d, s, n, x, false).as_deref(), S_SYS);
        assert!(close(c(&s, &n), 100.0 / 50.0)); // var = 100/4 + (0.05 * 100)^2
        assert!(c(&s, &Nuisance { g: -1.0, ..n }).is_infinite());
        assert!(c(&s, &Nuisance { a: -1.0, ..n }).is_infinite());
        assert!(c(&Shape { c_mu: 1.1, ..s }, &n).is_infinite());
        assert!(close(chi2(&d, Some(&[1e200]), S_SYS), 400.0)); // (y - c)/(s c) -> -1/0.05, no overflow
        assert!(chi2(&d, Some(&[0.0]), S_SYS).is_infinite());
        assert!(chi2(&d, Some(&[f64::NAN]), S_SYS).is_infinite());
        assert!(close(chi2(&d, Some(&[100.0]), 0.1), 100.0 / 125.0)); // s is an argument
        let e = |n: [f64; 2]| earns(&[Ok(100.0 - n[0] - n[1]), Ok(50.0 - n[0]), Ok(50.0 - n[1])]);
        assert!(e([45.5, 45.51]) == Some(false) && e([45.5, 45.5]) == Some(true));
        assert_eq!(e([30.0, 51.0]), Some(false));
        // a fall that is not computable decides the rule only if every value would (A3.2)
        let gone: Stat = Err("not converged".into());
        assert_eq!(earns(&[gone.clone(), Ok(1.0), Ok(-1.0)]), Some(false));
        assert_eq!(earns(&[gone.clone(), Ok(1.0), Ok(1.0)]), None);
    }

    #[test]
    fn polish_gate_and_nested_simplex_by_hand() {
        let nan = |p: f64| p.is_nan();
        // a linear least-squares problem in beta and t_half (no bounds)
        let r = |x: &[f64]| Some(vec![x[0] - 0.5, 2.0 * (x[1] - 1.0)]);
        let (x, f, p) = polish(r, &[3, 6], &[0.0, 0.0], 4.25);
        assert!((x[0] - 0.5).abs() < 1e-6 && (x[1] - 1.0).abs() < 1e-6 && f < 1e-12);
        assert!((0.0..=1e-10).contains(&p), "{p}");
        // bounds as an active set: kappa stops at 1e-3 (A5.4), c_mu at 1, each exactly, with
        // P = 0
        assert_eq!(
            polish(|x| Some(vec![x[0] + 1.0]), &[1], &[0.3], 1.69),
            (vec![1e-3], 1.001f64.powi(2), 0.0)
        );
        let (x, _, p) = polish(|x| Some(vec![x[0] - 2.0]), &[2], &[0.9], 1.21);
        assert_eq!((x, p), (vec![1.0], 0.0));
        // Returned: the clamp of mu0 to 1e-6 raises chi2, so the simplex end comes back
        let (x, f, p) = polish(|x| Some(vec![1e6 * x[0]]), &[0], &[1e-9], 1e-6);
        assert!(x == [1e-9] && f == 1e-6 && nan(p));
        // an invalid start: the simplex end if its chi2 is finite, else the clamped point
        let (x, f, p) = polish(|_| None, &[0], &[0.0], 3.0);
        assert!(x == [0.0] && f == 3.0 && nan(p));
        let (x, f, p) = polish(|_| None, &[0], &[0.0], f64::INFINITY);
        assert!(x == [1e-6] && f.is_infinite() && nan(p));
        // a zero Jacobian column (both difference points invalid): nothing free, P = 0
        let r = |x: &[f64]| (x[0] == 0.5).then(|| vec![1.0]);
        assert_eq!(polish(r, &[3], &[0.5], 1.0), (vec![0.5], 1.0, 0.0));
        // H not finite: singular at every damping, so λ passes 1e12 and P is undefined
        let f0 = (1e160 * 1e-160f64).powi(2);
        let (x, f, p) = polish(|x| Some(vec![1e160 * x[0]]), &[3], &[1e-160], f0);
        assert!(x == [1e-160] && f == f0 && nan(p));
        // rank-deficient: one residual in two coordinates still reaches chi2 = 0
        let (_, f, _) = polish(|x| Some(vec![x[0] + x[1] - 1.0]), &[3, 6], &[0.0, 0.0], 1.0);
        assert!(f < 1e-12, "{f}");
        // each step is clipped to the limit of beta (1), and step 2 is entered 200 times
        let (x, f, p) = polish(|x| Some(vec![x[0] - 1000.0]), &[3], &[0.0], 1e6);
        assert_eq!(x, [200.0]);
        assert!(f == 640000.0 && (p - 640000.0).abs() <= 1.0, "{f} {p}");
        // no step lowers chi2, so λ passes 1e12; P stays defined
        let (x, f, p) = polish(|x| Some(vec![x[0].abs() + 1.0]), &[3], &[0.0], 1.0);
        assert!(x == [0.0] && f == 1.0 && (p - 1.0).abs() <= 1e-6, "{p}");
        // singular through a pivot at most 1e-300
        let r = |x: &[f64]| Some(vec![1e-160 * (x[0] - 1.0)]);
        let f0 = squares(&r(&[0.0]).unwrap());
        let (x, f, p) = polish(r, &[3], &[0.0], f0);
        assert!(x == [0.0] && f == f0 && nan(p));
        // three small steps in a row stop the polish, P formed at the new point
        let r = |x: &[f64]| Some(vec![1e3, 1e-6 * (x[0] - 1000.0)]);
        let (x, _, p) = polish(r, &[3], &[0.0], 1e6 + 1e-6);
        assert!(
            x == [3.0] && (p - 1e-12 * 997f64.powi(2)).abs() <= 1e-9,
            "{x:?} {p}"
        );
        // A4.3 in an approximate search: every end lies above the exact chi2 of the nested
        // start (0), so the fit is void and redone exactly; the two values are kept
        let d = Series {
            t: vec![0.5],
            y: vec![100.0],
            sec: vec![vec![(0, 0.0); 100]],
            approx: true,
        };
        let starts = [90.0, 95.0, 105.0, 100.0].map(|v| vec![v]);
        let at = |v: &[f64], approx: bool| Some(vec![v[0] + if approx { 0.005 } else { 0.0 }]);
        let f = fit_with(&d, 0.0, &starts, &[], at);
        assert!(
            f.void && f.nest.is_some_and(|(a, b)| a > b && b == 0.0),
            "{f:?}"
        );
        assert_eq!((f.chi2, f.start), (0.0, 3));
        assert!(
            f.checks.len() == 4 && f.checks.iter().all(|c| c.0 <= ETA),
            "{f:?}"
        );
        assert!(matches!(breaches([&f].into_iter()), (1, 1, ..)));
        // the standard: rules (a) and (b) at 1e-6
        let fit = |ends: Vec<f64>, p: f64| Fit {
            chi2: ends[0],
            ends,
            p,
            ..Fit::default()
        };
        assert!(fit(vec![0.0, 1e-6, 9.0], 1e-6).converged());
        assert!(!fit(vec![0.0, 2e-6, 9.0], 1e-6).converged());
        for p in [2e-6, f64::NAN] {
            assert!(!fit(vec![0.0, 0.0, 9.0], p).converged());
        }
        assert!(!fit(vec![f64::INFINITY; 3], 0.0).converged());
        // A4.6: a coordinate at most tiny is stepped by 0.1, the others by 10 %
        let seen = std::cell::RefCell::new(vec![]);
        minimise(
            |v| {
                (
                    seen.borrow_mut().push(v.to_vec()),
                    v[0] * v[0] + v[1] * v[1],
                )
                    .1
            },
            &[1e-7, 2.0],
            1e-6,
        );
        assert_eq!(
            seen.borrow()[1..3],
            [vec![1e-7 + 0.1, 2.0], vec![1e-7, 2.0 + 0.1 * 2.0]]
        );
    }

    #[test]
    fn s2_standard_listed_ends_and_certificate_by_hand() {
        // ends at chi2 10, 10 + 5e-7 and 10 + 2e-6, with P at the reported end above 1e-6
        let f = |ps: [f64; 3]| Fit {
            chi2: 10.0,
            ends: vec![10.0, 10.0 + 5e-7, 10.0 + 2e-6],
            p: ps[0],
            ps: ps.to_vec(),
            ..Fit::default()
        };
        // rule (b) of A5.3 is met at another end within 1e-6; A4.7 (b) is not
        assert!(f([1e-3, 1e-7, 1e-3]).s2_converged() && !f([1e-3, 1e-7, 1e-3]).converged());
        // not at an end more than 1e-6 above, nor where P is undefined
        assert!(!f([1e-3, 1e-3, 0.0]).s2_converged() && !f([1e-3, f64::NAN, 1e-3]).s2_converged());
        // rule (a) still asks for two ends within 1e-6
        let mut g = f([0.0; 3]);
        g.ends[1] = 11.0;
        assert!(!g.s2_converged());
        // listed ends (A5.7): more than 1e-6 and at most 1 above the reported chi2, P <= 1e-6
        let pt = |kappa: f64| vec![0.4, kappa, 1.0, 2.0, 3.0];
        let ends = |chi2: &[f64], ps: &[f64], kappa: &[f64]| Fit {
            v: pt(kappa[0]),
            chi2: chi2[0],
            ends: chi2.to_vec(),
            p: ps[0],
            ps: ps.to_vec(),
            xs: kappa.iter().map(|&k| pt(k)).collect(),
            ..Fit::default()
        };
        let chi = |f: &Fit| f.listed().iter().map(|e| e.1).collect::<Vec<_>>();
        let f = ends(
            &[10.0, 10.0 + 5e-7, 10.5, 11.0, 11.5, 10.2],
            &[0.0, 0.0, 1e-6, 0.0, 0.0, 2e-6],
            &[1.0; 6],
        );
        assert_eq!(chi(&f), [10.5, 11.0]);
        // the certificate fit at kappa = 1e6 (A5.5): reported if converged and at most 1e-5
        // above the searched fit
        let searched = || {
            ends(
                &[10.0, 10.0 + 2e-6, 10.5, 10.3],
                &[0.0, 0.0, 0.0, 1e-3],
                &[2000.0, 5.0, 3000.0, 5.0],
            )
        };
        let cert =
            |chi2: f64, p: f64| ends(&[chi2, chi2 + 5e-7, chi2 + 0.4], &[p, 0.0, 0.0], &[1e6; 3]);
        let c = choose(searched(), cert(10.0 + 1e-5, 0.0));
        assert!(c.certified && c.v[1] == 1e6 && c.chi2 == 10.0 + 1e-5 && c.searched() == 10.0);
        // the control record of a searched fit that a certificate fit replaced still counts
        let mut s = searched();
        (s.void, s.checks, s.nest) = (true, vec![(0.5, 0.0); 3], Some((1.0, 2.0)));
        let c = choose(s, cert(10.0, 0.0));
        assert!(c.certified && breaches([&c].into_iter()) == (1, 1, 0, 0.5));
        let c = choose(searched(), cert(10.0 + 1.1e-5, 0.0));
        assert!(!c.certified && c.chi2 == 10.0 && c.alt.unwrap().chi2 == 10.0 + 1.1e-5);
        // not converged (P above 1e-6), though below the searched fit: the searched fit stands
        assert!(!choose(searched(), cert(9.0, 2e-6)).certified);
        // listed ends of a certified fit (A5.7): its own other ends that pass the test, then
        // searched ends with kappa <= 1000, here one 6e-6 below the reported chi2; the
        // searched ends with kappa above 1000 are not
        let c = choose(searched(), cert(10.0 + 8e-6, 0.0));
        assert_eq!(chi(&c), [10.0 + 8e-6 + 0.4, 10.0 + 2e-6]);
        // a searched fit that stands lists its own ends only, whatever their kappa
        let s = choose(searched(), cert(10.0 + 1.1e-5, 0.0));
        assert_eq!(chi(&s), [10.0 + 2e-6, 10.5]);
    }

    #[test]
    fn kappa_floor_and_the_certificate_fit() {
        let (d, x) = (run_a(false), &TRUTH_FIXED);
        // a nested start with kappa 0 is raised to 1e-3 (A5.4): its end is that of a start
        // at 1e-3, to the bit
        let below = |kappa: f64| Fit {
            v: vec![0.4, kappa, 100.0, 1000.0, 12.0],
            ..Fit::default()
        };
        let a = calibrate(&d, L0, x, &[(&below(0.0), L0)]);
        let b = calibrate(&d, L0, x, &[(&below(1e-3), L0)]);
        assert!(a.xs[3] == b.xs[3] && a.ends[3] == b.ends[3]);
        assert!(a.xs.iter().all(|v| v[1] >= KAPPA_MIN));
        // the certificate fit (A5.5), made here although kappa is below 1000: one end per
        // start, kappa held at 1e6, each end no higher than its start; the truth is far from
        // logistic growth, so the certificate lies above and the searched fit stands
        let (searched, ends) = (a.chi2, a.xs.clone());
        let c = certify(&d, L0, x, a);
        let cf = c.alt.as_deref().unwrap();
        assert!(!c.certified && c.chi2 == searched && cf.chi2 > searched + 1e-5);
        assert!(cf.xs.len() == 4 && cf.xs.iter().all(|v| v[1] == 1e6));
        for (e, v) in cf.ends.iter().zip(&ends) {
            let (s, n) = split(&[&v[..1], &[1e6], &v[2..]].concat(), L0);
            assert!(
                *e <= chi2(&d, bins(&d, &s, &n, x, false).as_deref(), x.s),
                "{e}"
            );
        }
    }

    #[test]
    fn minimiser_finds_rosenbrock_minimum() {
        let f = |v: &[f64]| (1.0 - v[0]).powi(2) + 100.0 * (v[1] - v[0] * v[0]).powi(2);
        for x0 in [[-1.2, 1.0], [2.0, 2.0], [0.0, -1.0]] {
            let (x, fx) = minimise(f, &x0, 0.0);
            assert!(
                fx < 1e-8 && (x[0] - 1.0).abs() < 1e-3 && (x[1] - 1.0).abs() < 1e-3,
                "{x:?} {fx}"
            );
        }
    }

    /// 12 h of 1 s counts with a zero block, spikes, the settle period, a partial last
    /// window and a probe series that varies, binned as a bioreactor file.
    fn awkward() -> Series {
        let mut y: Vec<f64> = (0..43_000).map(|j| 500.0 + (j % 7) as f64).collect();
        y[9000..9030].fill(0.0);
        y[20_000] = 5000.0;
        y[20_100] = 5000.0;
        let pt: Vec<f64> = (1..=150)
            .map(|k| k as f64 / 12.0 + 0.0001 * (k % 3) as f64)
            .collect();
        let pv: Vec<f64> = pt.iter().map(|t| 50.0 + 20.0 * (t * 1.3).sin()).collect();
        let pt: Vec<f64> = [0.0].into_iter().chain(pt).collect();
        let pv: Vec<f64> = [pv[0]].into_iter().chain(pv).collect();
        let (d, t) = data::bin(&y, 3600, true, Some((&pt, &pv))).unwrap();
        assert_eq!(
            (t.zero, t.after, t.spike, t.settle, t.kept),
            (30, 60, 2, 1800, 11)
        );
        assert!(d.sec[1].len() < 3600 && d.sec[4].len() < 3600 && d.sec[10].len() < 3600);
        d
    }

    #[test]
    fn exact_bins_match_eq10_as_written() {
        let d = awkward();
        let x = &TRUTH_FIXED;
        for (mu0, kappa, c_mu, beta, t_half) in [
            (0.4, 0.5, 0.9, 0.0, 6.0),
            (0.4, 0.0, 0.9, 1.3, 5.0),
            (0.7, 1e-3, 0.6, -0.8, 7.2),
            (0.2, 40.0, 0.0, 2.0, 9.0),
            (0.4, 1e-9, 0.9, 0.5, 6.3),
        ] {
            let s = Shape {
                mu0,
                kappa,
                c_mu,
                beta,
            };
            let n = Nuisance {
                a: 300.0,
                g: 1200.0,
                t_half,
            };
            let (a, b) = (bins(&d, &s, &n, x, false).unwrap(), bins_ref(&d, &s, &n, x));
            for (a, b) in a.iter().zip(&b) {
                assert!((a - b).abs() <= 1e-9 * b, "{a} {b}");
            }
        }
    }

    /// `growth` as it was before its terms in the shape alone were hoisted.
    fn growth_old(t: f64, s: &Shape, t_half: f64, w: &mut (f64, f64, f64)) -> (f64, f64) {
        let b = 1.0 / (1.0 + s.kappa);
        let a = s.kappa * b;
        let r = -LN_2 * b + s.mu0 * (t - t_half);
        if r >= 745.0 * a || r <= -745.0 {
            *w = COLD;
            return if r > -745.0 { (1.0, 0.0) } else { (0.0, 1.0) };
        }
        if a == 0.0 {
            return (r.exp(), 1.0);
        }
        let cold = || match r < 0.0 {
            true => r,
            false => {
                let lc = (0.5 * b).ln() - a.ln(); // ln c; c itself can overflow
                let lower = if lc > 1.0 { lc - lc.ln() } else { 0.0 };
                (r / a).max(lower)
            }
        };
        let warm = w.0 + (r - w.1) / (a + b * w.2);
        for z0 in [warm, f64::NAN] {
            let mut z = if z0.is_finite() { z0 } else { cold() };
            for _ in 0..100 {
                let e = (-z.abs()).exp();
                let (u, v) = if z >= 0.0 { (1.0, e) } else { (e, 1.0) };
                let (u, v) = (u / (1.0 + e), v / (1.0 + e)); // u and 1 - u
                let dz = (a * z - b * ((-z).max(0.0) + e.ln_1p()) - r) / (a + b * v);
                z -= dz;
                if dz.abs() <= 1e-7f64.max(1e-12 * z.abs()) {
                    let (u, v) = (u - u * v * dz, v + u * v * dz); // to first order in dz
                    *w = (z, r, v);
                    return (u, v / (a + b * v));
                }
            }
        }
        *w = COLD;
        (f64::NAN, f64::NAN)
    }

    /// `bins` as it was before l(t) and (u, phi) were tabulated.
    fn bins_old(d: &Series, s: &Shape, n: &Nuisance, x: &Fixed, approx: bool) -> Option<Vec<f64>> {
        if !(s.mu0 > 0.0
            && s.kappa >= 0.0
            && (0.0..=1.0).contains(&s.c_mu)
            && n.a >= 0.0
            && n.g >= 0.0)
        {
            return None;
        }
        let approx = approx && d.approx; // never on a series read from a file (A2.16)
        let mut w = COLD;
        let mut c = |t: f64, o: f64| rate(t, o, growth_old(t, s, n.t_half, &mut w), s, n, x);
        let sec = |j: usize| (j as f64 + 0.5) / 3600.0;
        let mean = |r: &Vec<(usize, f64)>| {
            let (mut sum, mut k) = (0.0, 0);
            while k < r.len() {
                if !(approx && r.get(k + 299).is_some_and(|e| e.0 == r[k].0 + 299)) {
                    sum += c(sec(r[k].0), r[k].1);
                    k += 1;
                    continue;
                }
                let (mut g3, mut g2) = (0.0, 0.0);
                for (node, w3, w2) in GL {
                    let tau = 149.5 + 150.0 * node; // seconds after the centre of row k
                    let (m, f) = (tau as usize, tau.fract());
                    let o = r[k + m].1 + f * (r[k + m + 1].1 - r[k + m].1);
                    let v = c(sec(r[k].0) + tau / 3600.0, o);
                    (g3, g2) = (g3 + w3 * v, g2 + w2 * v);
                }
                sum += match (g3 - g2).abs() <= 0.01 * ETA * (g3 / r.len() as f64).sqrt() {
                    true => 300.0 * g3,
                    false => r[k..k + 300].iter().map(|e| c(sec(e.0), e.1)).sum(),
                };
                k += 300;
            }
            sum / r.len() as f64
        };
        Some(d.sec.iter().map(mean).collect())
    }

    #[test]
    fn tabulated_bins_equal_the_plain_solve_to_the_bit() {
        let mut d = awkward();
        d.approx = true; // blocks of 300 s beside gaps, some failing at small kappa
        let x = &TRUTH_FIXED;
        for (mu0, kappa, c_mu, beta, t_half) in [
            (0.4, 0.5, 0.9, 0.0, 6.0),
            (0.4, 0.0, 0.9, 1.3, 5.0),
            (0.7, 1e-3, 0.6, -0.8, 7.2),
            (0.2, 40.0, 0.0, 2.0, 9.0),
            (0.4, 1e-9, 0.9, 0.5, 6.3),
            (30.0, 1e6, 0.5, 0.0, 6.0),
        ] {
            let s = Shape {
                mu0,
                kappa,
                c_mu,
                beta,
            };
            let n = Nuisance {
                a: 300.0,
                g: 1200.0,
                t_half,
            };
            let bits =
                |v: Option<Vec<f64>>| v.unwrap().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
            for approx in [true, false] {
                let old = bits(bins_old(&d, &s, &n, x, approx));
                assert_eq!(bits(bins(&d, &s, &n, x, approx)), old);
            }
            let (l, g) = (Ell::new(&d, x), grown(&d, &s, t_half));
            let old = bits(bins_old(&d, &s, &n, x, false));
            assert_eq!(bits(bins_with(&d, &s, &n, x, false, &l, Some(&g))), old);
            // every (u, phi) of the table: one chain from COLD over all bins in file order
            let (mut w, ug) = (COLD, |(u, phi): (f64, f64)| (u.to_bits(), phi.to_bits()));
            let mut old = |j: usize| ug(growth_old((j as f64 + 0.5) / 3600.0, &s, t_half, &mut w));
            let old: Vec<Vec<_>> = d
                .sec
                .iter()
                .map(|r| r.iter().map(|e| old(e.0)).collect())
                .collect();
            let got: Vec<Vec<_>> =
                g.1.iter()
                    .map(|r| r.iter().map(|&e| ug(e)).collect())
                    .collect();
            assert_eq!(got, old);
        }
    }

    #[test]
    fn certify_equals_the_uncached_polish_to_the_bit() {
        let (d, x) = (run_a(false), &TRUTH_FIXED);
        let xs = vec![
            vec![0.5, 1e6, 0.8, 0.2, 120.0, 900.0, 11.0],
            vec![0.3, 50.0, 0.6, -0.1, 80.0, 1100.0, 13.0],
        ];
        let f = Fit {
            xs: xs.clone(),
            chi2: f64::INFINITY,
            ..Fit::default()
        };
        let c = certify(&d, L2, x, f);
        let c = if c.certified { c } else { *c.alt.unwrap() };
        // the certificate fit as it was before (u, phi) were handed on: plain `polish`
        let full = |v: &[f64]| [&v[..1], &[1e6], &v[1..]].concat();
        let at = |v: &[f64]| {
            let (s, n) = split(&full(v), L2);
            bins_old(&d, &s, &n, x, false)
        };
        let k: Vec<usize> = coords(L2).into_iter().filter(|&j| j != 1).collect();
        let bits = |v: &[f64]| v.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        for (i, e) in xs.iter().enumerate() {
            let v = [&e[..1], &e[2..]].concat();
            let r = |v: &[f64]| resid(&d, at(v).as_deref(), x.s);
            let (v, f, p) = polish(r, &k, &v, chi2(&d, at(&v).as_deref(), x.s));
            assert_eq!(bits(&c.xs[i]), bits(&full(&v)));
            assert_eq!(
                (c.ends[i].to_bits(), c.ps[i].to_bits()),
                (f.to_bits(), p.to_bits())
            );
        }
    }

    const TRUTH: Shape = Shape {
        mu0: 0.4,
        kappa: 0.5,
        c_mu: 0.9,
        beta: 0.0,
    };

    /// Run a of the check at seed 2.
    fn run_a(approx: bool) -> Series {
        let (n, depth) = TRUTH_RUNS[0];
        let rng = &mut StdRng::seed_from_u64(2);
        synth(&TRUTH, &n, &TRUTH_FIXED, depth, 72_000, rng, approx)
    }

    /// The fit of the three nuisances of d with the shape frozen, through `fit_with`: kappa
    /// = 0 lies outside the domain of `fit` (A5.4).
    fn held(d: &Series, shape: Shape) -> Fit {
        let starts = nuisance_starts(d, &TRUTH_FIXED).map(Vec::from);
        fit_with(d, TRUTH_FIXED.s, &starts, &[], |v, approx| {
            let (a, g, t_half) = (v[0], v[1], v[2]);
            bins(d, &shape, &Nuisance { a, g, t_half }, &TRUTH_FIXED, approx)
        })
    }

    #[test]
    fn approximate_search_passes_the_control() {
        let d = run_a(true);
        let f = held(&d, TRUTH);
        assert!(!f.void && f.checks.len() == 3, "{f:?}");
        assert!(
            f.checks.iter().all(|c| c.0 <= ETA && c.1.abs() < 0.01),
            "{f:?}"
        );
        let n = Nuisance {
            a: f.v[0],
            g: f.v[1],
            t_half: f.v[2],
        };
        let exact = bins(&d, &TRUTH, &n, &TRUTH_FIXED, false);
        assert_eq!(f.chi2, chi2(&d, exact.as_deref(), S_SYS));
    }

    #[test]
    fn breach_is_voided_and_redone_exactly() {
        // kappa = 0 with c_mu = 0.9: a step in the rate, which the quadrature misses
        let shape = Shape {
            kappa: 0.0,
            ..TRUTH
        };
        let f = held(&run_a(true), shape);
        assert!(
            f.chi2.is_finite() && f.void && f.checks.iter().any(|c| c.0 > ETA || c.0.is_nan()),
            "{f:?}"
        );
        let e = held(&run_a(false), shape);
        assert!(e.checks.is_empty() && !e.void && (e.v.clone(), e.chi2) == (f.v, f.chi2));
    }

    #[test]
    fn breaches_keep_points_with_no_q() {
        let fit = |checks: Vec<(f64, f64)>, void| Fit {
            checks,
            void,
            ..Fit::default()
        };
        let a = fit(vec![(1e-3, 0.0), (f64::NAN, f64::NAN), (2e-3, 0.0)], true);
        let b = fit(vec![(4e-3, 0.0); 3], false);
        let e = fit(vec![], false);
        // voided by the check of Section 4.3: counted among the voided fits (A4.9)
        let n = Fit {
            nest: Some((5.0, 4.0)),
            ..fit(vec![(1e-3, 0.0); 4], true)
        };
        assert_eq!(breaches([&a, &b, &e, &n].into_iter()), (2, 1, 1, 4e-3));
        assert_eq!(breaches([&e].into_iter()), (0, 0, 0, 0.0));
    }

    #[test]
    fn control_needs_every_start_and_a_formable_q() {
        let d = Series {
            t: vec![0.5],
            y: vec![100.0],
            sec: vec![vec![(0, 0.0); 100]],
            approx: true,
        };
        // shot sd of the bin is sqrt(100/100) = 1
        assert!((q(&d, Some(&[100.005]), Some(&[100.0])) - 0.005).abs() < 1e-12);
        for e in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(q(&d, Some(&[100.0]), Some(&[e])).is_nan(), "{e}");
        }
        assert!(q(&d, Some(&[f64::NAN]), Some(&[100.0])).is_nan());
        assert!(q(&d, Some(&[100.0]), None).is_nan());
        // all pass: lowest exact chi2, whatever the approximate one was
        assert_eq!(pick(&[(0.001, 5.0), (0.01, 3.0), (0.0, 4.0)]), Some(1));
        // one start fails or has no q: the fit is void
        assert_eq!(pick(&[(0.001, 5.0), (0.0101, 3.0), (0.0, 4.0)]), None);
        assert_eq!(pick(&[(f64::NAN, 5.0), (0.0, 3.0), (0.0, 4.0)]), None);
    }

    #[test]
    fn fits_on_series_from_a_file_are_exact() {
        // Series from data::bin, as every file of Section 6 is read, never get approximate
        // bin values, whether a fit or any other caller asks for them.
        let (d, _) = data::bin(&vec![900.0; 4 * 3600], 3600, true, None).unwrap();
        assert!(!d.approx);
        let n = Nuisance {
            a: 300.0,
            g: 1200.0,
            t_half: 2.0,
        };
        let b = |d: &Series, approx| bins(d, &TRUTH, &n, &TRUTH_FIXED, approx).unwrap();
        assert_eq!(b(&d, true), b(&d, false));
        let synthetic = Series {
            approx: true,
            ..d.clone()
        };
        assert_ne!(b(&synthetic, true), b(&synthetic, false)); // not vacuous
        let f = held(&d, TRUTH);
        assert!(f.checks.is_empty() && !f.void);
    }

    #[test]
    fn parallel_starts_give_the_serial_result() {
        // each start is searched on its own thread; the result is bit for bit the one
        // of the three searches run one after another
        let (d, x) = (awkward(), &TRUTH_FIXED);
        let s = Shape {
            mu0: 0.4,
            kappa: 0.5,
            c_mu: 0.9,
            beta: 1.0,
        };
        let p = |v: &[f64]| {
            (
                s,
                Nuisance {
                    a: v[0],
                    g: v[1],
                    t_half: v[2],
                },
            )
        };
        let starts: Vec<_> = nuisance_starts(&d, x).into_iter().map(Vec::from).collect();
        let f = fit(&d, x, &starts, &[], p);
        let serial: Vec<_> = starts
            .iter()
            .map(|x0| {
                minimise(
                    |v| chi2(&d, bins(&d, &p(v).0, &p(v).1, x, false).as_deref(), S_SYS),
                    x0,
                    0.0,
                )
            })
            .collect();
        let best = serial.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        assert_eq!((f.v, f.chi2), best.clone());
    }

    #[test]
    #[ignore = "timing table of the PR: cargo test --release -- --ignored --nocapture"]
    fn timings() {
        let truth = Shape {
            mu0: 0.4,
            kappa: 0.5,
            c_mu: 0.9,
            beta: 0.0,
        };
        let mut rng = StdRng::seed_from_u64(1);
        // lengths of runs a, b and c in the dataset (rows; structural table of PR #4)
        let len = [85_043, 71_170, 62_142];
        let runs = [0, 1, 2].map(|i| {
            let (n, d) = TRUTH_RUNS[i];
            synth(&truth, &n, &TRUTH_FIXED, d, len[i], &mut rng, false)
        });
        let (n, x) = (TRUTH_RUNS[0].0, &TRUTH_FIXED);
        let time = |what: &str, reps: u32, f: &dyn Fn()| {
            let t = std::time::Instant::now();
            (0..reps).for_each(|_| f());
            println!("{what}: {:.3e} s", t.elapsed().as_secs_f64() / reps as f64);
        };
        time("evaluation, Eq. 10 as written", 3, &|| {
            let _ = bins_ref(&runs[0], &truth, &n, x);
        });
        time("evaluation, exact", 30, &|| {
            let _ = bins(&runs[0], &truth, &n, x, false);
        });
        time("evaluation, approximate", 300, &|| {
            let _ = bins(
                &Series {
                    approx: true,
                    ..runs[0].clone()
                },
                &truth,
                &n,
                x,
                true,
            );
        });
        for approx in [false, true] {
            let runs = runs.clone().map(|d| Series { approx, ..d });
            time(&format!("L1 calibration fit, approx {approx}"), 1, &|| {
                let _ = calibrate(&runs[0], L1, x, &[]);
            });
            time(&format!("ladder, approx {approx}"), 1, &|| {
                let _ = ladder(&runs, x, ["a", "b", "c"], false);
            });
            for beta in [0.0, 1.0] {
                time(
                    &format!("recovery beta {beta}, approx {approx}"),
                    1,
                    &|| {
                        let out = recovery(beta, 1, 8, approx);
                        out.iter().for_each(|o| println!("  {o:?}"));
                    },
                );
            }
        }
    }

    /// A heavier search than the amended one, for reference: from each start, simplex runs
    /// alternated with the polish until chi2 falls by less than 1e-9, in the domain of the
    /// ladders (kappa >= 1e-3, A5.4).
    fn reference(d: &Series, r: Rung, starts: Vec<Vec<f64>>) -> f64 {
        let at = |v: &[f64]| {
            let (s, n) = split(v, r);
            (s.kappa >= KAPPA_MIN).then(|| bins(d, &s, &n, &TRUTH_FIXED, false))?
        };
        let k = coords(r);
        let chain = |mut v: Vec<f64>| {
            let mut f = f64::INFINITY;
            loop {
                let (w, fw) = minimise(|v| chi2(d, at(v).as_deref(), S_SYS), &v, 1e-6);
                let (w, fw, _) = polish(|v| resid(d, at(v).as_deref(), S_SYS), &k, &w, fw);
                if fw >= f - 1e-9 {
                    return f.min(fw);
                }
                (v, f) = (w, fw);
            }
        };
        let ends = par(starts.into_iter().map(|v| move || chain(v)));
        ends.into_iter().fold(f64::INFINITY, f64::min)
    }

    /// Amendment 4 on truths (kappa, c_mu) of the merged test environment that put c_mu on
    /// a bound, with each run k of ks as the calibration run: chi2(L1) <= chi2(L0),
    /// chi2(L0+β) <= chi2(L0) and chi2(L2) <= both, the fit with c_mu and beta free taking
    /// both nested starts, as the fit for T9 (iv) does (A4.2); and every fit that the standard marks
    /// converged is within its tolerance of a heavier search, begun at the fit, at the
    /// truth and at the fits beneath it. A fit marked not converged decides no test (A4.7);
    /// their number must be `open`, so that the reference clause cannot go vacuous.
    fn on_bounds(truths: &[(f64, f64)], ks: &[usize], expected_open: usize) {
        let x = &TRUTH_FIXED;
        let jobs = truths.iter().flat_map(|&(kappa, c_mu)| {
            let s = Shape {
                mu0: 0.4,
                kappa,
                c_mu,
                beta: 0.0,
            };
            let rng = &mut StdRng::seed_from_u64(1);
            let runs = TRUTH_RUNS.map(|(n, d)| synth(&s, &n, x, d, 72_000, rng, false));
            ks.iter().map(move |&k| (s, k, runs[k].clone()))
        });
        let out = par(jobs.map(|(s, k, d)| {
            move || {
                let rungs = [L0, L1, Rung { beta: true, ..L0 }, L2];
                let below: [&[usize]; 4] = [&[], &[0], &[0], &[1, 2]];
                let f0 = calibrate(&d, L0, x, &[]);
                let f1 = calibrate(&d, L1, x, &[(&f0, L0)]);
                let fb = calibrate(&d, rungs[2], x, &[(&f0, L0)]);
                let f2 = calibrate(&d, L2, x, &[(&f1, L1), (&fb, rungs[2])]);
                let f = [f0, f1, fb, f2];
                let (mut fails, mut open) = (vec![], 0);
                let name = |i: usize| format!("{s:?}, run {k}: {}", rung_name(rungs[i]));
                for (up, down) in [(1, 0), (2, 0), (3, 1), (3, 2)] {
                    if f[up].searched() > f[down].chi2 {
                        fails.push(format!("{} above {}", name(up), rung_name(rungs[down])));
                    }
                }
                for i in 0..4 {
                    if !f[i].converged() {
                        open += 1;
                        continue;
                    }
                    let mut starts = vec![f[i].v.clone(), join(&s, &TRUTH_RUNS[k].0, rungs[i])];
                    for &j in below[i] {
                        let (shape, n) = split(&f[j].v, rungs[j]);
                        starts.push(join(&shape, &n, rungs[i]));
                    }
                    let e = f[i].chi2 - reference(&d, rungs[i], starts);
                    if e > CONVERGED {
                        fails.push(format!(
                            "{} converged, {e:.3e} above the reference",
                            name(i)
                        ));
                    }
                }
                (fails, open)
            }
        }));
        let open: usize = out.iter().map(|o| o.1).sum();
        let fails: Vec<String> = out.into_iter().flat_map(|o| o.0).collect();
        assert_eq!(open, expected_open, "calibration fits not converged");
        assert!(
            fails.is_empty(),
            "{} failed:\n{}",
            fails.len(),
            fails.join("\n")
        );
    }

    /// The case of `on_bounds` that CI can afford: c_mu on its bound at 0, run a. It fails
    /// on a search without nested starts (L2 above L1 and above L0+β). The bound case at
    /// c_mu = 1, with its one fit not converged, is in `on_bounds_every_run`.
    #[test]
    fn nested_fits_reach_the_reference_on_a_bound() {
        on_bounds(&[(0.5, 0.0)], &[0], 0);
    }

    #[test]
    #[ignore = "both truths, every calibration run (about 10 CPU-minutes): cargo test -- --ignored on_bounds"]
    fn on_bounds_every_run() {
        on_bounds(&[(0.05, 1.0), (0.5, 0.0)], &[0, 1, 2], 1);
    }

    #[test]
    fn recovery_with_beta_zero() {
        let out = recovery(0.0, 1, 8, true);
        for o in &out {
            println!("{o:?}");
        }
        assert!(
            out.iter()
                .all(|o| (o.steps[1].shape.c_mu - 0.9).abs() <= 0.05),
            "c_mu not recovered within 0.05"
        );
        assert!(
            out.iter()
                .all(|o| o.l1_earns == Some(true) && o.l2_earns == Some(false)),
            "ladder outcome differs"
        );
        assert!(out.iter().all(|o| o.check().is_ok()));
    }
}
