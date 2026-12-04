//! probe-w study module (PLAN.md). Post hoc: chosen after the second run's output was seen.
//! A child module of driver, so it calls the merged reader, grid, bins and generator
//! unchanged. record_sd and collinearity are those of beta-check/code/study.rs (reuse.rs,
//! cut from it unchanged by prepare.sh).
use super::*;

include!("reuse.rs");

/// Rows of the photon files of runs a, b, c; fitted 1 h bins 1..H; probe depths (PLAN §3, §6).
const LEN: [usize; 3] = [85_043, 71_170, 62_142];
const H: [usize; 3] = [22, 18, 16];
const DEPTH: [f64; 3] = [0.3, 0.7, 0.4];
const LEVELS: [f64; 6] = [0.0, 0.015, 0.03, 0.06, 0.1, 0.2];
const N: usize = 2000;
/// Φ⁻¹(0.75)·√(6 − 8ρ + 2ρ²), ρ = e⁻¹ (PLAN §4).
const CW: f64 = 1.2303911496863134;
/// Truth T0 (PLAN §3).
const SHAPE: Shape = Shape { mu0: 0.2996, kappa: 0.0687, c_mu: 0.9771, beta: 0.0 };
const T0N: [[f64; 3]; 3] = [
    [18.6933, 1545.0255, 9.9968],
    [57.2064, 2030.5179, 10.3512],
    [504.0382, 1919.5976, 10.5894],
];
const X: Fixed = Fixed { f: 76.87937116815307, t_e: 9.637668169384948, t0: 0.0, s: 0.05 };

fn nu(r: usize) -> Nuisance {
    let [a, g, t_half] = T0N[r];
    Nuisance { a, g, t_half }
}

/// Ŵ (PLAN §4): median |second difference| of the hourly means of ln p over hours 1..h, / CW.
fn w_hat(p: &[f64], h: usize) -> f64 {
    let m: Vec<f64> = (1..=h).map(|i| p[12 * i..12 * i + 12].iter().map(|v| v.ln()).sum::<f64>() / 12.0).collect();
    let mut d: Vec<f64> = m.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).collect();
    d.sort_by(f64::total_cmp);
    let n = d.len();
    (if n % 2 == 1 { d[n / 2] } else { (d[n / 2 - 1] + d[n / 2]) / 2.0 }) / CW
}

/// Solves a x = b by Gaussian elimination with partial pivoting.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap();
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            for k in c..n {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        x[c] = (b[c] - (c + 1..n).map(|k| a[c][k] * x[k]).sum::<f64>()) / a[c][c];
    }
    x
}

/// σ_lin (PLAN §5.2) of run r on the series d.
fn sigma_lin(d: &Series, r: usize) -> f64 {
    let n = nu(r);
    let th = [SHAPE.mu0, SHAPE.kappa, SHAPE.c_mu, SHAPE.beta, n.a, n.g, n.t_half];
    let c = |v: &[f64; 7]| {
        let s = Shape { mu0: v[0], kappa: v[1], c_mu: v[2], beta: v[3] };
        bins(d, &s, &Nuisance { a: v[4], g: v[5], t_half: v[6] }, &X, false).expect("in the domain")
    };
    let c0 = c(&th);
    let jac: Vec<Vec<f64>> = (0..7)
        .map(|j| {
            let h = 1e-6 * th[j].abs().max(0.1);
            let (mut a, mut b) = (th, th);
            a[j] += h;
            b[j] -= h;
            c(&a).iter().zip(c(&b)).map(|(p, q)| (p - q) / (2.0 * h)).collect()
        })
        .collect();
    let wt: Vec<f64> = c0.iter().map(|c| 1.0 / (c / 3600.0 + (0.05 * c).powi(2))).collect();
    let a: Vec<Vec<f64>> = (0..7)
        .map(|j| (0..7).map(|l| (0..c0.len()).map(|i| jac[j][i] * wt[i] * jac[l][i]).sum()).collect())
        .collect();
    let x = solve(a, (0..7).map(|j| (j == 3) as u8 as f64).collect());
    // row β of M = (JᵀWJ)⁻¹JᵀW
    let k: Vec<f64> = (0..c0.len()).map(|i| wt[i] * (0..7).map(|j| x[j] * jac[j][i]).sum::<f64>()).collect();
    let mut v = 0.0;
    for i in 0..c0.len() {
        for l in 0..c0.len() {
            let s = if i == l { c0[i] / 3600.0 } else { 0.0 } + 0.0025 * c0[i] * c0[l] * (-(i.abs_diff(l) as f64)).exp();
            v += k[i] * s * k[l];
        }
    }
    v.sqrt()
}

/// (Ŵ, K, σ_lin) of run r from a probe series (times h, pO₂).
fn stats(r: usize, t: &[f64], p: &[f64]) -> Result<[f64; 3], String> {
    let out: Vec<bool> = (0..LEN[r]).map(|j| j < 1800).collect();
    let d = data::grid(&vec![0.0; LEN[r]], &out, 3600, Some((t, p)))?;
    if d.t != (1..=H[r]).map(|i| i as f64 + 0.5).collect::<Vec<_>>() {
        return Err(format!("run {}: kept bins are not 1..{}", "abc".as_bytes()[r] as char, H[r]));
    }
    Ok([w_hat(p, H[r]), collinearity(&d, &SHAPE, &nu(r)), sigma_lin(&d, r)])
}

/// Layout check of PLAN §3 with Change 1 item 3: which check failed, never a value.
fn layout(rows: &[Vec<f64>], r: usize) -> Result<(), &'static str> {
    let k = 12 * (H[r] + 1);
    if rows[0].len() < 3 {
        return Err("fewer than 3 columns");
    }
    if !rows.iter().enumerate().all(|(i, row)| (12.0 * row[0] - (i + 1) as f64).abs() <= 0.01) {
        return Err("|12 t_k - k| <= 0.01");
    }
    if rows.len() < k {
        return Err("at least 12 (H + 1) samples");
    }
    if !rows[11..k].iter().all(|row| row[2].is_finite() && row[2] > 0.0) {
        return Err("p_k finite and positive for 12 <= k <= 12 (H + 1)");
    }
    Ok(())
}

/// Probe series (t, p) of level l, run r, replicate j (PLAN §6 seeds), from record_sd.
fn synthetic(l: usize, r: usize, j: usize) -> (u64, Vec<f64>, Vec<f64>) {
    let seed = 20_000_000 + 1_000_000 * l as u64 + 100_000 * r as u64 + j as u64;
    let rng = &mut StdRng::seed_from_u64(seed);
    let (_, t, p) = record_sd(&SHAPE, &nu(r), &X, DEPTH[r], LEN[r], rng, (0.05, LEVELS[l]));
    (seed, t, p)
}

pub fn main(args: &[String]) -> Result<(), String> {
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        // PLAN §6 check 1: ln p = a + b i + c i², i the hour of sample k
        ["hand"] => {
            let (a, b, c) = (4.2, -0.031, 0.0047);
            let p: Vec<f64> = (1..=284).map(|k| ((k - 1) / 12) as f64).map(|i| (a + b * i + c * i * i).exp()).collect();
            println!("W {} 2|c|/CW {}", w_hat(&p, 22), 2.0 * c / CW);
        }
        ["validate"] => {
            println!("level\trun\trep\tseed\tw\tW\tK\tsigma_lin");
            let jobs: Vec<(usize, usize, usize)> = (0..6)
                .flat_map(|l| (0..3).flat_map(move |r| (0..if l == 0 { 1 } else { N }).map(move |j| (l, r, j))))
                .collect();
            for chunk in jobs.chunks(48) {
                for line in par(chunk.iter().map(|&(l, r, j)| {
                    move || {
                        let (seed, t, p) = synthetic(l, r, j);
                        let [w, k, s] = stats(r, &t, &p).expect("synthetic series");
                        format!("{l}\t{}\t{j}\t{seed}\t{}\t{w}\t{k}\t{s}", "abc".as_bytes()[r] as char, LEVELS[l])
                    }
                })) {
                    println!("{line}");
                }
            }
        }
        // PLAN §6 check 6: level 0.03, replicate 0 of each run, in the dialect of a real
        // probe file (';', decimal comma, five columns, t to 1e-6 h, p in full precision)
        ["write", dir] => {
            for r in 0..3 {
                let (_, t, p) = synthetic(2, r, 0);
                let path = format!("{dir}/{}", data::FILES[3 + r].0);
                std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).map_err(|e| e.to_string())?;
                let text: String = t.iter().zip(&p).map(|(t, p)| format!("{t:.6};5.0;{p};400;30.0\n").replace('.', ",")).collect();
                std::fs::write(&path, text).map_err(|e| e.to_string())?;
            }
        }
        // PLAN §7: the measurement. hashes is a file with the table rows of data/README.md.
        ["real", dir, hashes] => {
            let table = std::fs::read_to_string(hashes).map_err(|e| format!("{hashes}: {e}"))?;
            let mut series = vec![];
            for r in 0..3 {
                let name = data::FILES[3 + r].0;
                let (rows, sha) = data::load(dir, 3 + r).map_err(|_| format!("reader failed on {name}; stopped"))?;
                let want = table.lines().find(|l| l.contains(&format!("`{name}`"))).and_then(|l| l.split('`').nth(3));
                let ok = want == Some(sha.as_str());
                println!("{name}\tsha256 {sha}\tmatch {}", yes(ok));
                if !ok {
                    return Err(format!("SHA-256 of {name} does not match; stopped"));
                }
                layout(&rows, r).map_err(|c| format!("run {}: layout check failed: {c}; stopped", "abc".as_bytes()[r] as char))?;
                println!("{name}\trows {}\tlayout ok", rows.len());
                series.push((data::col(&rows, 0), data::col(&rows, 2)));
            }
            for (r, (t, p)) in series.iter().enumerate() {
                let [w, k, s] = stats(r, t, p).map_err(|_| format!("run {}: series not formed; stopped", "abc".as_bytes()[r] as char))?;
                println!("run {}\tW {w}\tK {k}\tsigma_lin {s}", "abc".as_bytes()[r] as char);
            }
        }
        _ => return Err("usage: probe-w probe (hand | validate | write <dir> | real <dir> <hashes>)".into()),
    }
    Ok(())
}
