//! beta-check study harness. Post hoc: chosen after the second run's output was seen.
//! Synthetic series only. A child module of driver, so it calls the merged S2 calibration
//! and ladders unchanged; the only study-only code is the generator's two sd arguments.
use super::*;
use std::time::Instant;

/// Rows of runs a, b, c and of S2 (driver.rs REAL).
const LEN: [usize; 3] = [85_043, 71_170, 62_142];
const S2_LEN: usize = 63_408;

/// `record` of main.rs with the sd of ε (s_sys) and of w (o_sd) as arguments; same
/// draws in the same order.
fn record_sd(
    s: &Shape,
    n: &Nuisance,
    x: &Fixed,
    depth: f64,
    rows: usize,
    rng: &mut StdRng,
    (s_sys, o_sd): (f64, f64),
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut g = COLD;
    let pt: Vec<f64> = (1..=rows.div_ceil(300)).map(|k| k as f64 / 12.0).collect();
    let w = ar1(rows.div_ceil(3600), o_sd, rng);
    let pv: Vec<f64> = pt
        .iter()
        .map(|&t| {
            let (u, phi) = growth(t, s, n.t_half, &mut g);
            (1.0 - depth * u * phi) * (1.0 + w[t.ceil() as usize - 1])
        })
        .collect();
    let t: Vec<f64> = (0..rows).map(|j| (j as f64 + 0.5) / 3600.0).collect();
    let clamped: Vec<f64> = t.iter().map(|t| t.max(pt[0])).collect();
    let o = data::oxygen(&pt, &pv, &clamped).expect("synthetic probe");
    let eps = ar1(rows.div_ceil(3600), s_sys, rng);
    let y: Vec<f64> = (0..t.len())
        .map(|j| {
            let c = rate(t[j], o[j].ln(), growth(t[j], s, n.t_half, &mut g), s, n, x);
            Poisson::new(c * (1.0 + eps[j / 3600])).unwrap().sample(rng)
        })
        .collect();
    (y, pt, pv)
}

/// A synthetic truth: shape, per run (nuisances, probe depth), S2 (F, A, T_e, t0), and the
/// sd of ε in runs a-c, of w, and of ε in S2.
struct Truth {
    shape: Shape,
    runs: [(Nuisance, f64); 3],
    s2: Fixed,
    s2_a: f64,
    sd: (f64, f64),
    s2_sd: f64,
}

/// A truth of PLAN Section 3: shape, then (A, G, t_half) of runs a, b, c.
fn truth(mu0: f64, kappa: f64, c_mu: f64, beta: f64, n: [[f64; 3]; 3]) -> (Shape, [Nuisance; 3]) {
    let s = Shape { mu0, kappa, c_mu, beta };
    (s, n.map(|[a, g, t_half]| Nuisance { a, g, t_half }))
}
const OBS: f64 = -0.4576264673839577;
const T0N: [[f64; 3]; 3] = [
    [18.6933, 1545.0255, 9.9968],
    [57.2064, 2030.5179, 10.3512],
    [504.0382, 1919.5976, 10.5894],
];
const T2N: [[f64; 3]; 3] = [
    [51.1847, 1477.5007, 10.1771],
    [74.4753, 2266.0894, 10.5207],
    [543.3741, 1722.5312, 10.7351],
];

/// Arm k of PLAN Section 4 (1-9): truth, (sd of ε, sd of w), N, all three ladders.
fn arm(k: u64) -> (Truth, usize, bool) {
    let (t0, t2, t0b) = (
        truth(0.2996, 0.0687, 0.9771, 0.0, T0N),
        truth(0.3225, 0.0769, 0.9864, OBS, T2N),
        truth(0.2996, 0.0687, 0.9771, OBS, T0N),
    );
    let (t, sd) = match k {
        1 => (t0, (0.05, 0.1)),
        2 => (t2, (0.05, 0.1)),
        3 => (t0b, (0.05, 0.1)),
        4 => (t0, (0.02, 0.1)),
        5 => (t0, (0.08, 0.1)),
        6 => (t0, (0.05, 0.03)),
        7 => (t0, (0.05, 0.0)),
        8 => (t2, (0.05, 0.03)),
        _ => (t2, (0.05, 0.0)),
    };
    let s2 = Fixed { f: 76.87937116815307, t_e: 9.637668169384948, t0: 0.0, s: S_SYS };
    let runs = [0, 1, 2].map(|i| (t.1[i], [0.3, 0.7, 0.4][i]));
    let tr = Truth { shape: t.0, runs, s2, s2_a: 76.48772084640001, sd, s2_sd: 0.0057 };
    (tr, if k <= 2 { 300 } else { 100 }, k <= 2)
}

/// Correlation of u_i with u_i z_i over the kept 1 h bins of d (PLAN Section 6).
fn collinearity(d: &Series, s: &Shape, n: &Nuisance) -> f64 {
    let u: Vec<f64> = d.t.iter().map(|&t| growth(t, s, n.t_half, &mut COLD.clone()).0).collect();
    let o = means(d, |_, lo| lo.exp());
    let m = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let sd = |v: &[f64]| (v.iter().map(|x| (x - m(v)).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
    let z: Vec<f64> = o.iter().map(|x| (x - m(&o)) / sd(&o)).collect();
    let uz: Vec<f64> = u.iter().zip(&z).map(|(u, z)| u * z).collect();
    let cov = u.iter().zip(&uz).map(|(a, b)| (a - m(&u)) * (b - m(&uz))).sum::<f64>() / u.len() as f64;
    cov / (sd(&u) * sd(&uz))
}

fn says(b: Option<bool>) -> &'static str {
    b.map_or("nc", yes)
}

/// β that T9 (iv) reads, at the reported end whatever its mark (PLAN Section 6): the fit
/// made for (iv) alone if any, else the third rung when L1 earns its place.
fn beta_iv(l: &Ladder) -> Option<f64> {
    match (&l.iv, l.l1_earns) {
        (Some(f), _) => Some(split(&f.v, L2).0.beta),
        (None, Some(true)) => l.steps.get(2).map(|s| s.shape.beta),
        _ => None,
    }
}

/// Fields of one ladder: L1 earns, third rung earns, third rung, its β, β̂ of (iv), the
/// calibration chi2 and held-out sums of the rungs, fits not converged, check.
fn ladder_fields(l: Option<&Ladder>) -> Vec<String> {
    let Some(l) = l else { return vec!["-".into(); 13] };
    let f = |v: Option<f64>| v.map_or("-".into(), |v| v.to_string());
    let step = |i: usize, g: fn(&Step) -> f64| f(l.steps.get(i).map(g));
    let open = l.fits().filter(|f| !f.converged()).count();
    let mut v = vec![says(l.l1_earns).into(), says(l.l2_earns).into()];
    v.push(l.steps.get(2).map_or("-", |s| rung_name(s.rung)).into());
    v.push(step(2, |s| s.shape.beta));
    v.push(f(beta_iv(l)));
    for i in 0..3 {
        v.push(step(i, |s| s.fits[0].chi2));
    }
    for i in 0..3 {
        v.push(step(i, |s| s.fits[1].chi2 + s.fits[2].chi2));
    }
    v.push(open.to_string());
    v.push(match l.check() {
        Ok(()) => "ok".into(),
        Err(e) => format!("fail: {e}"),
    });
    v
}

const LADDERS: [&str; 5] = ["a", "b", "c", "aFm", "aFp"];

fn header() -> String {
    let mut h: Vec<String> = "arm rep seed status F T_e t0 s R s2_conv band_row Fm Fp"
        .split(' ').map(String::from).collect();
    for l in LADDERS {
        let f = "l1 l2 rung3 beta3 beta_iv chi2_L0 chi2_L1 chi2_3 held_L0 held_L1 held_3 open check";
        h.extend(f.split(' ').map(|c| format!("{l}_{c}")));
    }
    h.extend(["t9_i", "t9_ii", "t9_iii", "t9_iv", "t9_iv_beta"].map(String::from));
    h.extend(["coll_a", "coll_b", "coll_c"].map(String::from));
    h.join("\t")
}

/// One replicate of arm k made and fitted as `run` does (PLAN Section 2): runs a, b, c,
/// then S2, from one seed; the S2 calibration; the band of F; the ladders; check; t9.
fn replicate(k: u64, rep: usize) -> String {
    let (t, _, three) = arm(k);
    let seed = k * 1_000_000 + rep as u64;
    let rng = &mut StdRng::seed_from_u64(seed);
    let mut series = vec![];
    for (i, (n, depth)) in t.runs.iter().enumerate() {
        let (y, pt, pv) = record_sd(&t.shape, n, &t.s2, *depth, LEN[i], rng, t.sd);
        let r = Rec::new(y, true);
        series.push(data::grid(&r.y, &r.out, 3600, Some((&pt, &pv))).expect("bins"));
    }
    let eps = ar1(S2_LEN.div_ceil(3600), t.s2_sd, rng);
    let s2: Vec<f64> = (0..S2_LEN)
        .map(|j| {
            let c = (t.s2.f + t.s2_a * ell(mid(j), &t.s2)) * (1.0 + eps[j / 3600]);
            Poisson::new(c).unwrap().sample(rng)
        })
        .collect();
    let mut v: Vec<String> = vec![k.to_string(), rep.to_string(), seed.to_string()];
    let ls: Vec<Ladder>;
    match calibrate_s2(&Rec::new(s2, true)) {
        Err(e) => {
            v.push(format!("s2 error: {e}"));
            ls = vec![];
            v.extend(["-"; 9].map(String::from));
        }
        Ok((cal, rms, x, _)) => {
            let band = f_band(rms, &Ok(x));
            let conv = cal.s2_converged();
            v.push(match (conv, &band) {
                (false, _) => "s2_open".into(),
                (true, Err(e)) => format!("no band: {e}"),
                _ => "ok".into(),
            });
            v.extend([x.f, x.t_e, x.t0, x.s, rms].map(|n| n.to_string()));
            v.push(yes(conv).into());
            match &band {
                Ok((row, _, [m, p])) => v.extend([row, m, p].map(|n| n.to_string())),
                Err(_) => v.extend(["-"; 3].map(String::from)),
            }
            let mut xs = vec![x];
            if three && rep < 100 {
                xs.extend(band.iter().flat_map(|b| b.2.map(|f| Fixed { f, ..x })));
            }
            let runs: [Series; 3] = [0, 1, 2].map(|i| series[i].clone());
            ls = match (conv, three) {
                (false, _) => vec![],
                (true, true) => ladders(&series, &xs),
                (true, false) => vec![ladder(&runs, &x, ["a", "b", "c"], true)],
            };
        }
    }
    // ladders() returns a, b, c at F̂, then a at F− and F+; the one-ladder arms give a only
    let at = |i: usize| match (three, i) {
        (false, 0) => ls.first(),
        (false, _) => None,
        _ => ls.get(i),
    };
    for i in 0..5 {
        v.extend(ladder_fields(at(i)));
    }
    match ls.first() {
        Some(l) => {
            let rows = t9(Ok(l));
            v.extend(rows.iter().map(|r| verdict_text(r.v).to_string()));
            v.push(match &rows[3].stats[0].1 {
                Ok(b) => b.to_string(),
                Err(e) => format!("nc: {e}"),
            });
        }
        None => v.extend(["-"; 5].map(String::from)),
    }
    for (i, d) in series.iter().enumerate() {
        v.push(collinearity(d, &t.shape, &t.runs[i].0).to_string());
    }
    for f in &mut v {
        *f = f.replace(['\t', '\n'], " ");
    }
    v.join("\t")
}

/// The merged recovery truth (main.rs), for the test of record_sd.
fn merged_truth() -> Truth {
    Truth {
        shape: Shape { mu0: 0.4, kappa: 0.5, c_mu: 0.9, beta: 0.0 },
        runs: TRUTH_RUNS,
        s2: TRUTH_FIXED,
        s2_a: 150.0,
        sd: (S_SYS, O_SD),
        s2_sd: S_SYS,
    }
}

pub fn main(args: &[String]) -> Result<(), String> {
    let n = |s: &str| s.parse::<usize>().map_err(|_| format!("not a number: {s}"));
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        // record_sd at (S_SYS, O_SD) against record, seed 1, each run of the merged truth
        ["test"] => {
            let t = merged_truth();
            for (k, (nu, d)) in t.runs.iter().enumerate() {
                let a = record(&t.shape, nu, &t.s2, *d, LEN[k], &mut StdRng::seed_from_u64(1));
                let b = record_sd(&t.shape, nu, &t.s2, *d, LEN[k], &mut StdRng::seed_from_u64(1), t.sd);
                println!("run {k}: record_sd == record: {}", a == b);
            }
        }
        ["header"] => println!("{}", header()),
        // replicates [from, to) of arm k, `at_once` at a time, one line each, in order
        ["run", k, from, to, at_once] => {
            let (k, to, w) = (n(k)? as u64, n(to)?, n(at_once)?);
            let to = to.min(arm(k).1);
            let mut r = n(from)?;
            while r < to {
                let hi = (r + w).min(to);
                let t0 = Instant::now();
                for line in par((r..hi).map(|i| move || replicate(k, i))) {
                    println!("{line}");
                }
                eprintln!("arm {k} replicates {r}-{}: {:.1} s", hi - 1, t0.elapsed().as_secs_f64());
                r = hi;
            }
        }
        _ => return Err("usage: beta-check beta (test | header | run <arm> <from> <to> <at_once>)".into()),
    }
    Ok(())
}
