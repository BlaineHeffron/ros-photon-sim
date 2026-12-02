//! Emission model core of docs/model-spec.md, Section 9 items 1, 2, 3, 4 and 6:
//! file readers, exclusions and binning (module data), the model (Eqs. 1-4, 6), the
//! objective of Section 4.3, a simplex minimiser, and recovery checks on synthetic
//! series. The model is not run on real data; `check <dir>` reads the dataset files
//! and prints structural facts only.

mod data;

use rand::{SeedableRng, rngs::StdRng};
use rand_distr::{Distribution, Normal, Poisson};
use std::f64::consts::LN_2;

/// Fractional systematic level s of Section 4.3, fixed in the spec at 0.05.
const S_SYS: f64 = 0.05;
/// Reference time of the transient, Eq. 6 (h).
const T_REF: f64 = 0.5;
/// Rule of Section 4.3: summed held-out chi-square must fall by at least this.
const RULE_DROP: f64 = 9.0;

/// Shape parameters shared by all runs (Section 2.3). Labels from the spec:
/// mu0 (h^-1) supported, kappa speculative, c_mu speculative, beta speculative.
#[derive(Clone, Copy)]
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
/// (both speculative). Here they are set to the synthetic truth.
struct Fixed {
    f: f64,
    t_e: f64,
    t0: f64,
}

/// Rung selector (Section 4.1): which of c_mu and beta are free.
/// A pinned parameter takes its null value 0.
#[derive(Clone, Copy)]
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

/// One run on the 1 h bin grid: bin centres t (h), mean rate y (cps),
/// live seconds per bin, oxygen reading relative to its 1-2 h mean, o.
struct Series {
    t: Vec<f64>,
    y: Vec<f64>,
    live: Vec<f64>,
    o: Vec<f64>,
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

/// Eq. 3: relative density u and relative growth rate phi at time t (h), from the
/// closed form (1+k) ln u - k ln(1-u) = (1+k) mu0 (t - t_c), u(t_half) = 1/2,
/// solved for u by bisection.
fn growth(t: f64, s: &Shape, t_half: f64) -> (f64, f64) {
    let k = s.kappa;
    let rhs = -LN_2 + (1.0 + k) * s.mu0 * (t - t_half);
    if k == 0.0 && rhs >= 0.0 {
        return (1.0, 0.0); // abrupt arrest: growth has stopped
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

/// Expected count rate C_r(t) in cps.
fn rate(t: f64, o: f64, s: &Shape, n: &Nuisance, x: &Fixed) -> f64 {
    let (u, phi) = growth(t, s, n.t_half);
    let sigma = n.g * u * ((1.0 - s.c_mu) + s.c_mu * phi) * o.powf(s.beta); // Eq. 2
    let ell = (1.0 + x.t_e / (t + x.t0)).ln() / (1.0 + x.t_e / (T_REF + x.t0)).ln(); // Eq. 6
    x.f + n.a * ell + sigma // Eq. 1, with S_r = sigma_r (Eq. 4)
}

/// Weighted chi-square of Section 4.3, var_i = C_i/live_i + (s C_i)^2, with C_i the
/// model rate. Infinite outside the parameter domain (mu0 > 0, kappa >= 0,
/// 0 <= c_mu <= 1, A >= 0, G >= 0, C finite and > 0) so that the simplex search
/// rejects the point. A and G are count rates (Section 2.3); a negative G would
/// let rung L0 fall, which Section 4.1 excludes.
fn chi2(d: &Series, s: &Shape, n: &Nuisance, x: &Fixed) -> f64 {
    if !(s.mu0 > 0.0 && s.kappa >= 0.0 && (0.0..=1.0).contains(&s.c_mu) && n.a >= 0.0 && n.g >= 0.0)
    {
        return f64::INFINITY;
    }
    let mut sum = 0.0;
    for i in 0..d.t.len() {
        let c = rate(d.t[i], d.o[i], s, n, x);
        if !c.is_finite() || c <= 0.0 {
            return f64::INFINITY;
        }
        sum += (d.y[i] - c).powi(2) / (c / d.live[i] + (S_SYS * c).powi(2));
    }
    sum
}

/// Derivative-free simplex search (Nelder-Mead), run from each starting point;
/// returns the best point and its value.
fn minimise(f: impl Fn(&[f64]) -> f64, starts: &[Vec<f64>]) -> (Vec<f64>, f64) {
    let eval = |x: Vec<f64>| {
        let fx = f(&x);
        (x, fx)
    };
    let mut best: Option<(Vec<f64>, f64)> = None;
    for x0 in starts {
        let n = x0.len();
        let mut p: Vec<_> = (0..=n)
            .map(|i| {
                let mut x = x0.clone();
                if i > 0 {
                    x[i - 1] += if x[i - 1] == 0.0 { 0.1 } else { 0.1 * x[i - 1] };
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
        if best.as_ref().is_none_or(|b| p[0].1 < b.1) {
            best = Some(p.swap_remove(0));
        }
    }
    best.expect("at least one starting point")
}

/// Three starting points for the nuisances (A, G, t_half), read off the data:
/// A from the first bin, G from the largest bin, t_half at the quartiles of the span.
fn nuisance_starts(d: &Series, x: &Fixed) -> Vec<[f64; 3]> {
    let (t0, t1) = (d.t[0], d.t[d.t.len() - 1]);
    let g = (d.y.iter().cloned().fold(f64::MIN, f64::max) - x.f).max(0.0);
    [0.25, 0.5, 0.75]
        .map(|q| [(d.y[0] - x.f).max(0.0), g, t0 + q * (t1 - t0)])
        .to_vec()
}

/// Calibrates rung r on run a (Section 4.2), then fits only the three nuisances on
/// runs b and c with the shape frozen. Returns the shape and [chi2_b, chi2_c].
fn score(runs: &[Series; 3], r: Rung, x: &Fixed) -> (Shape, [f64; 2]) {
    // Generic shape start (algorithm setting, not an estimate): mu0 0.5 h^-1, kappa 1, c_mu 0.5, beta 0.5.
    let mut shape0 = vec![0.5, 1.0];
    shape0.extend(
        r.c_mu
            .then_some(0.5)
            .into_iter()
            .chain(r.beta.then_some(0.5)),
    );
    let starts: Vec<_> = nuisance_starts(&runs[0], x)
        .iter()
        .map(|n| [shape0.as_slice(), n].concat())
        .collect();
    let (v, _) = minimise(
        |v| {
            let (s, n) = split(v, r);
            chi2(&runs[0], &s, &n, x)
        },
        &starts,
    );
    let shape = split(&v, r).0;
    let held = [1, 2].map(|h| {
        let starts: Vec<_> = nuisance_starts(&runs[h], x)
            .into_iter()
            .map(Vec::from)
            .collect();
        let nuis = |v: &[f64]| Nuisance {
            a: v[0],
            g: v[1],
            t_half: v[2],
        };
        minimise(|v| chi2(&runs[h], &shape, &nuis(v), x), &starts).1
    });
    (shape, held)
}

/// Rule of Section 4.3: the summed held-out chi-square falls by at least 9 and falls in each run.
fn earns(new: [f64; 2], old: [f64; 2]) -> bool {
    old[0] + old[1] - new[0] - new[1] >= RULE_DROP && new[0] < old[0] && new[1] < old[1]
}

/// Outcome of the ladder on one replicate.
#[derive(Debug)]
struct Outcome {
    c_mu_l1: f64,
    beta_l2: f64,
    l1_earns: bool,
    l2_earns: bool,
}

/// Ladder of Section 4.1: L1 on top of L0, then beta freed on top of the best accepted rung.
fn ladder(runs: &[Series; 3], x: &Fixed) -> Outcome {
    let (_, chi_l0) = score(runs, L0, x);
    let (s1, chi_l1) = score(runs, L1, x);
    let l1_earns = earns(chi_l1, chi_l0);
    let (base, chi_base) = if l1_earns { (L1, chi_l1) } else { (L0, chi_l0) };
    let (s2, chi_l2) = score(runs, Rung { beta: true, ..base }, x);
    Outcome {
        c_mu_l1: s1.c_mu,
        beta_l2: s2.beta,
        l1_earns,
        l2_earns: earns(chi_l2, chi_base),
    }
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

/// Synthetic run from the model function on 1 h bins centred at 1.5, ..., 19.5 h:
/// Poisson counts of the rate times (1 + eps), eps = ar1 with sd S_SYS.
/// The oxygen reading is synthetic (no probe data is read): a dip that follows
/// the growth rate, (1 - depth u phi), times (1 + w), w = ar1 with sd O_SD, so that
/// oxygen is not a function of the growth curve alone.
fn synth(s: &Shape, n: &Nuisance, x: &Fixed, depth: f64, rng: &mut StdRng) -> Series {
    let t: Vec<f64> = (1..20).map(|h| h as f64 + 0.5).collect();
    let w = ar1(t.len(), O_SD, rng);
    let raw: Vec<f64> = t
        .iter()
        .zip(&w)
        .map(|(&t, w)| {
            let (u, phi) = growth(t, s, n.t_half);
            (1.0 - depth * u * phi) * (1.0 + w)
        })
        .collect();
    let o: Vec<f64> = raw.iter().map(|v| v / raw[0]).collect(); // relative to the 1-2 h bin
    let eps = ar1(t.len(), S_SYS, rng);
    let y = (0..t.len())
        .map(|i| {
            let mean = rate(t[i], o[i], s, n, x) * (1.0 + eps[i]) * 3600.0;
            Poisson::new(mean).unwrap().sample(rng) / 3600.0
        })
        .collect();
    Series {
        live: vec![3600.0; t.len()],
        t,
        y,
        o,
    }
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

/// Runs the ladder on reps replicates of three synthetic runs with the given truth beta.
fn recovery(beta: f64, seed: u64, reps: usize) -> Vec<Outcome> {
    let s = Shape {
        mu0: 0.4,
        kappa: 0.5,
        c_mu: 0.9,
        beta,
    };
    let mut rng = StdRng::seed_from_u64(seed);
    (0..reps)
        .map(|_| {
            let runs = TRUTH_RUNS.map(|(n, depth)| synth(&s, &n, &TRUTH_FIXED, depth, &mut rng));
            ladder(&runs, &TRUTH_FIXED)
        })
        .collect()
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match &args[..] {
        [] => {}
        [cmd, dir] if cmd == "check" => return data::check(dir),
        _ => return Err("usage: ros-photon-sim [check <dir>]".into()),
    }
    for beta in [0.0, 1.0] {
        let out = recovery(beta, 1, 8);
        println!("truth c_mu = 0.9, beta = {beta}");
        for (i, o) in out.iter().enumerate() {
            println!(
                "  rep {i}: c_mu(L1) = {:.3}  beta(L2) = {:.3}  L1 earns: {}  L2 earns: {}",
                o.c_mu_l1, o.beta_l2, o.l1_earns, o.l2_earns
            );
        }
        let n = |f: fn(&Outcome) -> bool| out.iter().filter(|o| f(o)).count();
        println!(
            "  L1 earns {}/{}, L2 earns {}/{}",
            n(|o| o.l1_earns),
            out.len(),
            n(|o| o.l2_earns),
            out.len()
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

    #[test]
    fn growth_matches_eq3_by_hand() {
        let s = |kappa| split(&[0.4, kappa, 0.0, 0.0, 0.0], L0).0;
        assert!(close(growth(12.0, &s(0.5), 12.0).0, 0.5));
        let (u, phi) = growth(10.0, &s(0.0), 12.0); // kappa = 0: exponential before arrest
        assert!(close(u, 0.5 * (-0.8f64).exp()) && close(phi, 1.0));
        assert_eq!(growth(14.0, &s(0.0), 12.0), (1.0, 0.0));
        assert_eq!(growth(14.0, &s(1e-17), 12.0), (1.0, 0.0)); // no 0/0 past arrest
        let ((u, phi), h) = (growth(12.5, &s(0.5), 12.0), 1e-4);
        let du =
            (growth(12.5 + h, &s(0.5), 12.0).0 - growth(12.5 - h, &s(0.5), 12.0).0) / (2.0 * h);
        assert!((du - 0.4 * u * phi).abs() < 1e-7, "{du} {}", 0.4 * u * phi);
    }

    #[test]
    fn rate_matches_eqs_1_2_6_by_hand() {
        // F = 100, T_e = 2, t0 = 0.25; kappa = 1 at t = t_half gives u = 1/2, phi = 2/3,
        // so sigma = 300 * 0.5 * (0.4 + 0.6 * 2/3) * 0.5^2 = 30 at o = 0.5, beta = 2.
        let v = |t_half| [0.4, 1.0, 0.6, 2.0, 20.0, 300.0, t_half];
        let c = |t: f64| {
            let (s, n) = split(&v(t), Rung { beta: true, ..L1 });
            rate(t, 0.5, &s, &n, &TRUTH_FIXED)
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
            live: vec![4.0],
            o: vec![1.0],
        };
        let (s, n) = split(&[0.4, 1.0, 0.0, 0.0, 0.5], L0); // C = F = 100
        let x = &TRUTH_FIXED;
        assert!(close(chi2(&d, &s, &n, x), 100.0 / 50.0)); // var = 100/4 + (0.05 * 100)^2
        assert!(chi2(&d, &s, &Nuisance { g: -1.0, ..n }, x).is_infinite());
        assert!(chi2(&d, &s, &Nuisance { a: -1.0, ..n }, x).is_infinite());
        assert!(chi2(&d, &Shape { c_mu: 1.1, ..s }, &n, x).is_infinite());
        assert!(!earns([45.5, 45.51], [50.0, 50.0]) && earns([45.5, 45.5], [50.0, 50.0]));
        assert!(!earns([30.0, 51.0], [50.0, 50.0]));
    }

    #[test]
    fn minimiser_finds_rosenbrock_minimum() {
        let f = |v: &[f64]| (1.0 - v[0]).powi(2) + 100.0 * (v[1] - v[0] * v[0]).powi(2);
        let (x, fx) = minimise(f, &[vec![-1.2, 1.0], vec![2.0, 2.0], vec![0.0, -1.0]]);
        assert!(
            fx < 1e-8 && (x[0] - 1.0).abs() < 1e-3 && (x[1] - 1.0).abs() < 1e-3,
            "{x:?} {fx}"
        );
    }

    #[test]
    fn recovery_with_beta_zero() {
        let out = recovery(0.0, 1, 8);
        for o in &out {
            println!("{o:?}");
        }
        assert!(
            out.iter().all(|o| (o.c_mu_l1 - 0.9).abs() <= 0.05),
            "c_mu not recovered within 0.05"
        );
        assert!(
            out.iter().all(|o| o.l1_earns && !o.l2_earns),
            "ladder outcome differs"
        );
    }
}
