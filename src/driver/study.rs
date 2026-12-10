//! The synthetic study of docs/exclusion-study/PLAN.md, step 3 of Section 5 of
//! docs/exclusion-tests-spec.md. Post hoc: chosen after the second run's output was seen.
//! Synthetic series only; no file of the dataset is read. The generator (plan §2), the
//! settings and arms (plan §3), Ŵ, K and σ_lin of Appendix B (from probe-w, unchanged in
//! what they compute), the passes (plan §5) and the tabulation (plan §7).

use super::exclusion::*;
use super::*;
use rand::Rng;
use std::f64::consts::{PI, TAU};
use std::time::Instant;

/// Rows of the photon files, probe samples and fitted 1 h bins of runs a, b, c.
const LEN: [usize; 3] = [85_043, 71_170, 62_142];
const K: [usize; 3] = [284, 238, 208];
const H: [usize; 3] = [22, 18, 16];
const S2_LEN: usize = 63_408;
/// Base truth (post hoc): μ₀, c_μ and (A, G, t_½) per run, the L1 row of the record (line
/// 33); F, A, T_e of S2 (line 5); κ_r = 0.0687 × (1, 1.5, 0.4) and the T_e factors (1, 1,
/// 0.2) are settings, unsupported (plan §2.1, §2.2).
const MU0: f64 = 0.2996;
const C_MU: f64 = 0.9771;
const NU: [[f64; 3]; 3] = [
    [18.6933, 1545.0255, 9.9968],
    [57.2064, 2030.5179, 10.3512],
    [504.0382, 1919.5976, 10.5894],
];
const KAPPA: [f64; 3] = [0.0687, 0.10305, 0.02748];
const T_E: f64 = 9.637668169384948;
const T_E_FACTOR: [f64; 3] = [1.0, 1.0, 0.2];
const F: f64 = 76.87937116815307;
const A_S2: f64 = 76.48772084640001;
/// SD of the floor error b (post hoc, line 107) and the recorded exponent (C150).
const SD_B: f64 = 21.0;
const BETA: f64 = -0.4576264673839577;
/// Saturation reading p* (setting; no statistic depends on it).
const P_STAR: f64 = 100.0;

/// The cell term of P1 (plan §2.2) at a row with (u, φ), ρ and ln o, in arm variant v
/// ('0', 'b' or 'Q'). Arms Q (plan §2.2 and §10 item 1, confirmed by the owner): spec Eq. 2
/// with c_μ = 0 and β = −1, ρ in the reading only; this match is the one place to change.
fn cell(v: char, g: f64, (u, phi): (f64, f64), rho: f64, lo: f64) -> f64 {
    let level = C_MU * phi + (1.0 - C_MU) * rho;
    match v {
        'Q' => g * u * (-lo).exp(),
        '0' => g * u * level,
        _ => g * u * level * (BETA * lo).exp(),
    }
}

/// A setting of plan §3: its name (the first letter its kind), a_E, h (the half-width of v of
/// P5, plan Change 3), w_H, σ_n, τ_O (h), Γ_r, χ, s_D, ℓ_D (h) and τ_ρ (h). All settings, unsupported, with the labels of plan §3.
#[derive(Clone, Copy)]
struct Setting {
    name: &'static str,
    a_e: f64,
    h: f64,
    w_h: f64,
    sig_n: f64,
    tau_o: f64,
    gamma: [f64; 3],
    chi: f64,
    s_d: f64,
    l_d: f64,
    tau_rho: f64,
}
const COMMON: Setting = Setting {
    name: "",
    a_e: 0.3,
    h: 0.5,
    w_h: 0.03,
    sig_n: 0.01,
    tau_o: 0.05,
    gamma: [0.11, 0.30, 0.36],
    chi: 2.5,
    s_d: 0.25,
    l_d: 4.0,
    tau_rho: 5.0,
};
/// The 13 settings in the order of plan §3, then the grid of plan Change 3 (s = 14 to 37) and
/// its counterparts at U9, the first probe-admissible U grid point (s = 38 to 40);
/// s = index + 1 in the seeds.
const SETTINGS: [Setting; 40] = [
    Setting {
        name: "U1",
        ..COMMON
    },
    Setting {
        name: "U2",
        sig_n: 0.0,
        ..COMMON
    },
    Setting {
        name: "U3",
        sig_n: 0.03,
        ..COMMON
    },
    Setting {
        name: "U4",
        tau_o: 0.25,
        ..COMMON
    },
    Setting {
        name: "U5",
        gamma: [0.055, 0.15, 0.18],
        chi: 5.0,
        ..COMMON
    },
    Setting {
        name: "U6",
        a_e: 0.15,
        w_h: 0.015,
        ..COMMON
    },
    Setting {
        name: "D1",
        ..COMMON
    },
    Setting {
        name: "D2",
        l_d: 8.0,
        ..COMMON
    },
    Setting {
        name: "D3",
        sig_n: 0.03,
        ..COMMON
    },
    Setting {
        name: "M1",
        ..COMMON
    },
    Setting {
        name: "M2",
        sig_n: 0.03,
        ..COMMON
    },
    Setting {
        name: "U7",
        tau_rho: 10.0,
        ..COMMON
    },
    Setting {
        name: "D4",
        s_d: 0.1,
        ..COMMON
    },
    Setting {
        name: "U8",
        a_e: 0.35,
        h: 0.75,
        gamma: [0.11, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U9",
        a_e: 0.35,
        h: 0.9,
        gamma: [0.11, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U10",
        a_e: 0.40,
        h: 0.75,
        gamma: [0.11, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U11",
        a_e: 0.40,
        h: 0.9,
        gamma: [0.11, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U12",
        a_e: 0.45,
        h: 0.75,
        gamma: [0.11, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U13",
        a_e: 0.45,
        h: 0.9,
        gamma: [0.11, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U14",
        a_e: 0.35,
        h: 0.75,
        gamma: [0.2, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U15",
        a_e: 0.35,
        h: 0.9,
        gamma: [0.2, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U16",
        a_e: 0.40,
        h: 0.75,
        gamma: [0.2, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U17",
        a_e: 0.40,
        h: 0.9,
        gamma: [0.2, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U18",
        a_e: 0.45,
        h: 0.75,
        gamma: [0.2, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U19",
        a_e: 0.45,
        h: 0.9,
        gamma: [0.2, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U20",
        a_e: 0.35,
        h: 0.75,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U21",
        a_e: 0.35,
        h: 0.9,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U22",
        a_e: 0.40,
        h: 0.75,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U23",
        a_e: 0.40,
        h: 0.9,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U24",
        a_e: 0.45,
        h: 0.75,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U25",
        a_e: 0.45,
        h: 0.9,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "M3",
        s_d: 0.25,
        h: 0.5,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "M4",
        s_d: 0.25,
        h: 0.75,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "M5",
        s_d: 0.375,
        h: 0.5,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "M6",
        s_d: 0.375,
        h: 0.75,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "M7",
        s_d: 0.5,
        h: 0.5,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "M8",
        s_d: 0.5,
        h: 0.75,
        gamma: [0.316, 0.30, 0.36],
        ..COMMON
    },
    Setting {
        name: "U26",
        a_e: 0.35,
        h: 0.9,
        gamma: [0.11, 0.30, 0.36],
        sig_n: 0.0,
        ..COMMON
    },
    Setting {
        name: "U27",
        a_e: 0.35,
        h: 0.9,
        gamma: [0.11, 0.30, 0.36],
        sig_n: 0.03,
        ..COMMON
    },
    Setting {
        name: "U28",
        a_e: 0.35,
        h: 0.9,
        gamma: [0.11, 0.30, 0.36],
        tau_o: 0.25,
        ..COMMON
    },
];

/// An arm: the index of its setting and its variant, '0' (β = 0), 'b' (β recorded) or 'Q'.
#[derive(Clone, Copy)]
struct Arm {
    s: usize,
    v: char,
}

impl Arm {
    fn parse(name: &str) -> Result<Arm, String> {
        let (set, v) = match name.strip_prefix('Q') {
            Some(n) => (format!("U{n}"), 'Q'),
            None => match name.split_once('-') {
                Some((s, "0")) => (s.to_string(), '0'),
                Some((s, "b")) => (s.to_string(), 'b'),
                _ => return Err(format!("no arm {name}")),
            },
        };
        let s = SETTINGS
            .iter()
            .position(|x| x.name == set)
            .ok_or(format!("no arm {name}"))?;
        Ok(Arm { s, v })
    }

    fn name(&self) -> String {
        match self.v {
            'Q' => format!("Q{}", &SETTINGS[self.s].name[1..]),
            v => format!("{}-{v}", SETTINGS[self.s].name),
        }
    }

    /// Kind and exponent, as the roles of a rule name them: U0, Ub, D0, …, Q.
    fn code(&self) -> String {
        match self.v {
            'Q' => "Q".into(),
            v => format!("{}{v}", &SETTINGS[self.s].name[..1]),
        }
    }
}

/// The exact update over each second of τ dx/dt = g − x for g constant over the second
/// (plan §2.1, P3): x at the start of every row and at the end, held at floor or above.
fn relax(x0: f64, g: impl Iterator<Item = f64>, tau_h: f64, floor: f64) -> Vec<f64> {
    let e = (-1.0 / (3600.0 * tau_h)).exp();
    let mut x = x0.max(floor);
    let mut v = vec![x];
    for g in g {
        x = (x * e + g * (1.0 - e)).max(floor);
        v.push(x);
    }
    v
}

/// The latent state of a run (plan §2.1) on its rows j < 300 K_r, which reach the last
/// probe sample: (u, φ) of Eq. 3 at the row centres, ρ at the row starts and the end, and
/// (u, φ) at t = 0.
struct Latent {
    g: Vec<(f64, f64)>,
    rho: Vec<f64>,
    g0: (f64, f64),
}

fn latent(r: usize, tau_rho: f64) -> Latent {
    let s = Shape {
        mu0: MU0,
        kappa: KAPPA[r],
        c_mu: C_MU,
        beta: 0.0,
    };
    let mut w = COLD;
    let g0 = growth(0.0, &s, NU[r][2], &mut w);
    let g: Vec<(f64, f64)> = (0..300 * K[r])
        .map(|j| growth(mid(j), &s, NU[r][2], &mut w))
        .collect();
    let rho = relax(0.0, g.iter().map(|g| 1.0 - g.1), tau_rho, f64::NEG_INFINITY);
    Latent { g, rho, g0 }
}

/// The early course E_r of P5 at t (h), depth a, minimum at t_m (h).
fn early(t: f64, a: f64, t_m: f64) -> f64 {
    if t <= t_m {
        -a * (1.0 - (PI * t / t_m).cos()) / 2.0
    } else if t <= t_m + 3.5 {
        -a * (1.0 + (PI * (t - t_m) / 3.5).cos()) / 2.0
    } else {
        0.0
    }
}

/// The reading of run r (plan §2.3, P2 to P5) in setting set (s its index), replicate j,
/// from the probe stream of plan §2.4.
fn reading(set: &Setting, s: usize, r: usize, j: usize, lat: &Latent) -> Probe {
    let seed = 70_000_000 + 1_000_000 * (s as u64 + 1) + 100_000 * r as u64 + j as u64;
    let rng = &mut StdRng::seed_from_u64(seed);
    let v: f64 = rng.random_range(1.0 - set.h..1.0 + set.h);
    let t_m: f64 = rng.random_range(6.5..8.5);
    let omega = Normal::new(0.0, 1.0 / set.l_d).unwrap();
    let waves: Vec<(f64, f64)> = (0..50)
        .map(|_| (omega.sample(rng), rng.random_range(0.0..TAU)))
        .collect();
    let w = ar1(LEN[r].div_ceil(3600) + 1, set.w_h, rng);
    let noise = Normal::new(0.0, set.sig_n).unwrap();
    let n: Vec<f64> = (0..K[r]).map(|_| noise.sample(rng)).collect();
    let t: Vec<f64> = (1..=K[r]).map(|k| k as f64 / 12.0).collect();
    // P of P3 at every second, for kinds U and M
    let p = (&set.name[..1] != "D").then(|| {
        let q = |(u, phi): (f64, f64), rho: f64| set.gamma[r] * u * (phi + set.chi * rho);
        let g = lat.g.iter().zip(&lat.rho).map(|(&g, &rho)| 1.0 - q(g, rho));
        relax(1.0 - q(lat.g0, 0.0), g, set.tau_o, 0.02)
    });
    let ln_p = |k: usize| p.as_ref().expect("kind U or M")[300 * k].ln();
    let drift = |t: f64| {
        let sum: f64 = waves.iter().map(|(o, th)| (o * t + th).cos()).sum();
        set.s_d * (2.0f64 / 50.0).sqrt() * sum
    };
    let po2 = (0..K[r]).map(|k| {
        let tk = t[k];
        let slow = match &set.name[..1] {
            "U" => ln_p(k + 1),
            "D" => drift(tk),
            _ => 0.5 * ln_p(k + 1) + 0.5 * drift(tk),
        };
        let i = tk.floor() as usize;
        let wt = w[i] + (tk - i as f64) * (w[i + 1] - w[i]);
        P_STAR * (slow + early(tk, set.a_e * v, t_m) + wt + n[k]).exp()
    });
    Probe {
        po2: po2.collect(),
        ph: vec![],
        t,
    }
}

/// 1 s counts of a file of len rows: Poisson with mean rate(j) (1 + ε_i), ε = ar1 with sd.
fn counts(rate: impl Fn(usize) -> f64, len: usize, sd: f64, rng: &mut StdRng) -> Vec<f64> {
    let eps = ar1(len.div_ceil(3600), sd, rng);
    let c = |j: usize| rate(j) * (1.0 + eps[j / 3600]);
    (0..len)
        .map(|j| Poisson::new(c(j)).unwrap().sample(rng))
        .collect()
}

/// The synthetic files of replicate j of arm a (plan §2, §4): S2, the photon files of runs a,
/// b and c and their probes, and the seed of the photon stream.
fn synth(a: Arm, j: usize, lat: &[Latent; 3]) -> (Rec, [Rec; 3], [Probe; 3], u64) {
    let (set, s) = (&SETTINGS[a.s], a.s as u64 + 1);
    let probes: [Probe; 3] = std::array::from_fn(|r| reading(set, a.s, r, j, &lat[r]));
    let seed = 200_000_000 + 1_000_000 * s + j as u64;
    let rng = &mut StdRng::seed_from_u64(seed);
    let x2 = Fixed {
        f: F,
        t_e: T_E,
        t0: 0.0,
        s: S_SYS,
    };
    let s2 = Rec::new(
        counts(|k| F + A_S2 * ell(mid(k), &x2), S2_LEN, 0.0057, rng),
        true,
    );
    let b = Normal::new(0.0, SD_B).unwrap();
    let fc = loop {
        let f = F + b.sample(rng);
        if f >= 0.0 {
            break f;
        }
    };
    let recs = [0, 1, 2].map(|r| {
        // β acts on the sampled reading, sample noise included (plan §10 item 2)
        let p = &probes[r];
        let t: Vec<f64> = (0..LEN[r]).map(|k| mid(k).max(p.t[0])).collect();
        let o = data::oxygen(&p.t, &p.po2, &t).expect("a synthetic probe");
        let xr = Fixed {
            f: fc,
            t_e: T_E * T_E_FACTOR[r],
            t0: 0.0,
            s: S_SYS,
        };
        let (l, [a_r, g_r, _]) = (&lat[r], NU[r]);
        let c =
            |k: usize| fc + a_r * ell(mid(k), &xr) + cell(a.v, g_r, l.g[k], l.rho[k], o[k].ln());
        Rec::new(counts(c, LEN[r], S_SYS, rng), true)
    });
    (s2, recs, probes, seed)
}

/// One replicate of an arm (plan §4), as (column, value): the S2 calibration, t_d and the
/// base fits; with full also every statistic of Section 3. An error only for a fault.
fn replicate(
    a: Arm,
    j: usize,
    full: bool,
    lat: &[Latent; 3],
) -> Result<Vec<(String, String)>, String> {
    let s = a.s as u64 + 1;
    let (s2, recs, probes, seed) = synth(a, j, lat);
    let series: [Series; 3] = std::array::from_fn(|r| {
        let p = &probes[r];
        let d = data::grid(&recs[r].y, &recs[r].out, 3600, Some((&p.t, &p.po2)));
        Series {
            approx: true,
            ..d.expect("a synthetic series")
        }
    });
    let (cal, rms, x, _) = calibrate_s2(&s2)?;
    let fx = match cal.s2_converged() {
        true => Ok(x),
        false => Err(S2_OPEN.to_string()),
    };
    let tds = recs.each_ref().map(|r| r.t_d(sec(6.0)));
    let base = fx.as_ref().ok().map(|x| {
        let s0 = score(&series, L0, x, &[]);
        let s1 = score(&series, L1, x, &[(&s0.fits[0], L0)]);
        (s0, s1)
    });
    let mut c: Vec<(String, String)> = vec![];
    let mut put = |k: String, v: String| c.push((k, v));
    put("arm".into(), a.name());
    put("rep".into(), j.to_string());
    put(
        "probe_seed_a".into(),
        (70_000_000 + 1_000_000 * s + j as u64).to_string(),
    );
    put("photon_seed".into(), seed.to_string());
    for (k, v) in ["F", "T_e", "t0", "s", "rms"]
        .iter()
        .zip([x.f, x.t_e, x.t0, x.s, rms])
    {
        put(format!("S2_{k}"), v.to_string());
    }
    put("S2_converged".into(), yes(cal.s2_converged()).into());
    for (r, n) in RUNS.iter().enumerate() {
        put(
            format!("t_d_{n}"),
            text(&tds[r].clone().map(|t| t / 3600.0)),
        );
    }
    for (i, l) in ["L0", "L1"].iter().enumerate() {
        for (r, n) in RUNS.iter().enumerate() {
            let st = base.as_ref().map(|b| [&b.0, &b.1][i].chi2(r, RUNS));
            put(
                format!("chi2_{l}_{n}"),
                text(&st.unwrap_or(Err(S2_OPEN.into()))),
            );
        }
    }
    let mut fits: Vec<&Fit> = base
        .iter()
        .flat_map(|b| b.0.fits.iter().chain(&b.1.fits))
        .collect();
    put(
        "open_S2".into(),
        usize::from(!cal.s2_converged()).to_string(),
    );
    put(
        "open_base".into(),
        fits.iter().filter(|f| !f.converged()).count().to_string(),
    );
    let (pa, ex);
    if full {
        let (series, tds, fx) = (&series, &tds, &fx);
        let pr = probes.each_ref();
        pa = par([0, 1, 2].map(|r| move || p_a(series, pr, tds, fx, r)));
        let b = |r: usize| {
            let b = base.as_ref().zip(fx.as_ref().ok());
            let b = b
                .map(|((s0, s1), x)| (s0, s1, x))
                .ok_or(S2_OPEN.to_string());
            move || exponents(&series[r], &tds[r], b, r)
        };
        ex = par([0, 1, 2].map(b))
            .into_iter()
            .collect::<Result<Vec<_>, String>>()?;
        let f_hat: Stat = fx.as_ref().map(|x| x.f).map_err(String::clone);
        let pcd: Vec<[Stat; 6]> = (0..3)
            .map(|r| p_cd(&recs[r], &probes[r], &tds[r], &f_hat))
            .collect();
        for (k, v) in section3(&pa, &ex, &pcd) {
            put(k, v);
        }
        let open = |f: &[&Fit]| f.iter().filter(|f| !f.converged()).count().to_string();
        let pf: Vec<&Fit> = pa
            .iter()
            .flat_map(|p| p.fits.iter().map(|f| &f.1))
            .collect();
        let wf: Vec<&Fit> = ex.iter().flat_map(|e| e.2.iter().map(|f| &f.1)).collect();
        put("open_PA".into(), open(&pf));
        put("open_window".into(), open(&wf));
        fits.extend(pf.into_iter().chain(wf));
    }
    let (voids, nest, no_q, q_max) = breaches(fits.into_iter());
    for (k, v) in ["voided", "voided_by_check", "no_q"]
        .iter()
        .zip([voids, nest, no_q])
    {
        put(format!("ctl_{k}"), v.to_string());
    }
    put("ctl_q_max".into(), q_max.to_string());
    Ok(c)
}

/// Ŵ, K and σ_lin of Appendix B: the constants of truth T0 (κ = 0.0687 in every run).
const CW: f64 = 1.2303911496863134;
const T0: Shape = Shape {
    mu0: MU0,
    kappa: 0.0687,
    c_mu: C_MU,
    beta: 0.0,
};
const X0: Fixed = Fixed {
    f: F,
    t_e: T_E,
    t0: 0.0,
    s: 0.05,
};
/// The measured values of Appendix B, by statistic (Ŵ, K, σ_lin), then run.
const MEASURED: [[f64; 3]; 3] = [
    [
        0.020419481981526395,
        0.03463453819479337,
        0.028907625465885035,
    ],
    [
        -0.4711016109778703,
        -0.36101763559115013,
        -0.6062348387135365,
    ],
    [0.19375329196470498, 0.2638685267417447, 0.3551481481910997],
];
const PROBE_STATS: [&str; 3] = ["W", "K", "sigma_lin"];

fn nu0(r: usize) -> Nuisance {
    let [a, g, t_half] = NU[r];
    Nuisance { a, g, t_half }
}

/// Ŵ: median |second difference| of the hourly means of ln p over hours 1..h, / CW.
fn w_hat(p: &[f64], h: usize) -> f64 {
    let m: Vec<f64> = (1..=h)
        .map(|i| p[12 * i..12 * i + 12].iter().map(|v| v.ln()).sum::<f64>() / 12.0)
        .collect();
    let mut d: Vec<f64> = m
        .windows(3)
        .map(|w| (w[0] - 2.0 * w[1] + w[2]).abs())
        .collect();
    d.sort_by(f64::total_cmp);
    let n = d.len();
    (if n % 2 == 1 {
        d[n / 2]
    } else {
        (d[n / 2 - 1] + d[n / 2]) / 2.0
    }) / CW
}

/// K: the correlation of u_i with u_i z_i over the kept 1 h bins of d.
fn collinearity(d: &Series, s: &Shape, n: &Nuisance) -> f64 {
    let u: Vec<f64> =
        d.t.iter()
            .map(|&t| growth(t, s, n.t_half, &mut COLD.clone()).0)
            .collect();
    let o = means(d, |_, lo| lo.exp());
    let m = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let sd =
        |v: &[f64]| (v.iter().map(|x| (x - m(v)).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
    let z: Vec<f64> = o.iter().map(|x| (x - m(&o)) / sd(&o)).collect();
    let uz: Vec<f64> = u.iter().zip(&z).map(|(u, z)| u * z).collect();
    let cov = u
        .iter()
        .zip(&uz)
        .map(|(a, b)| (a - m(&u)) * (b - m(&uz)))
        .sum::<f64>()
        / u.len() as f64;
    cov / (sd(&u) * sd(&uz))
}

/// Solves a x = b by Gaussian elimination with partial pivoting (probe-w's, unchanged).
#[allow(clippy::needless_range_loop)]
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .unwrap();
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

/// σ_lin of run r on the series d.
fn sigma_lin(d: &Series, r: usize) -> f64 {
    let n = nu0(r);
    let th = [T0.mu0, T0.kappa, T0.c_mu, T0.beta, n.a, n.g, n.t_half];
    let c = |v: &[f64; 7]| {
        let s = Shape {
            mu0: v[0],
            kappa: v[1],
            c_mu: v[2],
            beta: v[3],
        };
        bins(
            d,
            &s,
            &Nuisance {
                a: v[4],
                g: v[5],
                t_half: v[6],
            },
            &X0,
            false,
        )
        .expect("in the domain")
    };
    let c0 = c(&th);
    let jac: Vec<Vec<f64>> = (0..7)
        .map(|j| {
            let h = 1e-6 * th[j].abs().max(0.1);
            let (mut a, mut b) = (th, th);
            a[j] += h;
            b[j] -= h;
            c(&a)
                .iter()
                .zip(c(&b))
                .map(|(p, q)| (p - q) / (2.0 * h))
                .collect()
        })
        .collect();
    let wt: Vec<f64> = c0
        .iter()
        .map(|c| 1.0 / (c / 3600.0 + (0.05 * c).powi(2)))
        .collect();
    let a: Vec<Vec<f64>> = (0..7)
        .map(|j| {
            (0..7)
                .map(|l| (0..c0.len()).map(|i| jac[j][i] * wt[i] * jac[l][i]).sum())
                .collect()
        })
        .collect();
    let x = solve(a, (0..7).map(|j| f64::from(u8::from(j == 3))).collect());
    // row β of M = (JᵀWJ)⁻¹JᵀW
    let k: Vec<f64> = (0..c0.len())
        .map(|i| wt[i] * (0..7).map(|j| x[j] * jac[j][i]).sum::<f64>())
        .collect();
    let mut v = 0.0;
    for i in 0..c0.len() {
        for l in 0..c0.len() {
            let s = if i == l { c0[i] / 3600.0 } else { 0.0 }
                + 0.0025 * c0[i] * c0[l] * (-(i.abs_diff(l) as f64)).exp();
            v += k[i] * s * k[l];
        }
    }
    v.sqrt()
}

/// (Ŵ, K, σ_lin) of run r from a probe, or why they are not computable.
fn probe_stats(r: usize, p: &Probe) -> [Stat; 3] {
    let fin = |v: f64| match v.is_finite() {
        true => Ok(v),
        false => Err(format!("{v} is not finite")),
    };
    let out: Vec<bool> = (0..LEN[r]).map(|j| j < 1800).collect();
    let d = data::grid(&vec![0.0; LEN[r]], &out, 3600, Some((&p.t, &p.po2)));
    let d = d.and_then(
        |d| match d.t == (1..=H[r]).map(|i| i as f64 + 0.5).collect::<Vec<_>>() {
            true => Ok(d),
            false => Err(format!("the kept bins are not 1..{}", H[r])),
        },
    );
    let k = d.as_ref().map_err(String::clone);
    [
        fin(w_hat(&p.po2, H[r])),
        k.clone().and_then(|d| fin(collinearity(d, &T0, &nu0(r)))),
        k.and_then(|d| fin(sigma_lin(d, r))),
    ]
}

/// One replicate of the probe pass (plan §1 step 2): Ŵ, K and σ_lin of each run.
fn probe_line(s: usize, j: usize, lat: &[Latent; 3]) -> Vec<(String, String)> {
    let mut c = vec![
        ("setting".into(), SETTINGS[s].name.into()),
        ("rep".into(), j.to_string()),
    ];
    for (r, n) in RUNS.iter().enumerate() {
        let st = probe_stats(r, &reading(&SETTINGS[s], s, r, j, &lat[r]));
        for (k, v) in PROBE_STATS.iter().zip(&st) {
            c.push((format!("{k}_{n}"), text(v)));
        }
    }
    c
}

/// Replicates from..to in parallel batches of 12, one TSV line each in replicate order with a
/// header first; the wall time of each batch to standard error.
fn batches(
    what: &str,
    (from, to): (usize, usize),
    line: impl Fn(usize) -> Result<Vec<(String, String)>, String> + Sync,
) -> Result<(), String> {
    for lo in (from..to).step_by(12) {
        let hi = (lo + 12).min(to);
        let t0 = Instant::now();
        let lines = par((lo..hi).map(|j| {
            let line = &line;
            move || line(j)
        }));
        for (j, l) in (lo..).zip(lines) {
            let l = l?;
            if j == from {
                println!(
                    "{}",
                    l.iter()
                        .map(|c| c.0.as_str())
                        .collect::<Vec<_>>()
                        .join("\t")
                );
            }
            println!(
                "{}",
                l.iter()
                    .map(|c| c.1.as_str())
                    .collect::<Vec<_>>()
                    .join("\t")
            );
        }
        eprintln!(
            "{what} replicates {lo}-{}: {:.1} s",
            hi - 1,
            t0.elapsed().as_secs_f64()
        );
    }
    Ok(())
}

/// A TSV of the study, by column name.
struct Table {
    head: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn read(path: &str) -> Result<Table, String> {
        let t = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let mut l = t
            .lines()
            .map(|l| l.split('\t').map(String::from).collect::<Vec<_>>());
        let head = l.next().ok_or(format!("{path}: empty"))?;
        let rows: Vec<Vec<String>> = l.collect();
        // every count is out of N = 300 (plan §7): a pass that stopped part-way is refused
        match rows.len() {
            300 => Ok(Table { head, rows }),
            n => Err(format!("{path}: {n} replicates, not 300")),
        }
    }

    fn raw(&self, name: &str) -> Result<Vec<&str>, String> {
        let i = self
            .head
            .iter()
            .position(|h| h == name)
            .ok_or(format!("no column {name}"))?;
        Ok(self.rows.iter().map(|r| r[i].as_str()).collect())
    }

    fn col(&self, name: &str) -> Result<Vec<Stat>, String> {
        let parse = |s: &str| match s.strip_prefix("nc: ") {
            Some(e) => Err(e.to_string()),
            None => s.parse::<f64>().map_err(|_| format!("not a number: {s}")),
        };
        Ok(self.raw(name)?.into_iter().map(parse).collect())
    }
}

/// The median; of an even number of values the mean of the two middle ones.
fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    (n > 0).then(|| {
        if n % 2 == 1 {
            v[n / 2]
        } else {
            (v[n / 2 - 1] + v[n / 2]) / 2.0
        }
    })
}

/// The first cells of the rows of a table of admit.md or check.md whose last cell is "yes".
fn admitted(path: &str) -> Result<Vec<String>, String> {
    let t = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let yes = t.lines().filter(|l| l.ends_with("| yes |"));
    Ok(yes
        .filter_map(|l| l.split('|').nth(1))
        .map(|s| s.trim().to_string())
        .collect())
}

/// The names of plan §5: the settings; the arms 0 and β of the probe-admissible settings;
/// those that check.md admits, then Q of each probe-admissible U setting.
fn arms(dir: &str, which: &str) -> Result<Vec<String>, String> {
    let names = SETTINGS.map(|s| s.name);
    if which == "settings" {
        return Ok(names.map(String::from).to_vec());
    }
    let ok = admitted(&format!("{dir}/admit.md"))?;
    let ok: Vec<&str> = names
        .into_iter()
        .filter(|n| ok.iter().any(|o| o == n))
        .collect();
    let base = ok.iter().flat_map(|n| [format!("{n}-0"), format!("{n}-b")]);
    match which {
        "base" => Ok(base.collect()),
        "test" => {
            let ck = admitted(&format!("{dir}/check.md"))?;
            let q = ok
                .iter()
                .filter(|n| n.starts_with('U'))
                .map(|n| format!("Q{}", &n[1..]));
            Ok(base.filter(|a| ck.contains(a)).chain(q).collect())
        }
        _ => Err(format!("study arms: no list {which}")),
    }
}

/// Probe-admissibility (Section 6.3, E5): per setting the nine counts on each side.
fn admit(dir: &str) -> Result<String, String> {
    let mut out = String::from("| Setting |");
    for k in PROBE_STATS {
        RUNS.iter()
            .for_each(|r| out += &format!(" {k}_{r}: ≤ m, ≥ m |"));
    }
    out += " Probe-admissible |\n|---|";
    out += &"---|".repeat(10);
    for s in SETTINGS {
        let t = Table::read(&format!("{dir}/probe-{}.tsv", s.name))?;
        out += &format!("\n| {} |", s.name);
        let mut all = true;
        for (i, k) in PROBE_STATS.iter().enumerate() {
            for (r, rn) in RUNS.iter().enumerate() {
                let (m, v) = (MEASURED[i][r], t.col(&format!("{k}_{rn}"))?);
                let lo = v.iter().filter(|v| is(v, |v| v <= m) == Some(true)).count();
                let hi = v.iter().filter(|v| is(v, |v| v >= m) == Some(true)).count();
                all &= lo >= 15 && hi >= 15;
                out += &format!(" {lo}, {hi} |");
            }
        }
        out += &format!(" {} |", yes(all));
    }
    Ok(out + "\n")
}

/// The check of Section 6.1 per arm of the base pass: the medians of the three L1 chi2 over
/// the replicates whose three L1 fits are converged, against a factor 2 of the record.
fn check(dir: &str) -> Result<String, String> {
    const RECORD: [f64; 3] = [31.9972, 27.5163, 103.6423];
    let mut out = String::from(
        "| Arm | Replicates | median chi2_a (calibration) | median chi2_b (held out) | median chi2_c (held out) | Admissible |\n|---|---|---|---|---|---|\n",
    );
    for a in arms(dir, "base")? {
        let t = Table::read(&format!("{dir}/base-{a}.tsv"))?;
        let [ca, cb, cc] = RUNS.map(|r| t.col(&format!("chi2_L1_{r}")));
        let (ca, cb, cc) = (ca?, cb?, cc?);
        let ok: Vec<[f64; 3]> = (0..t.rows.len())
            .filter_map(|k| {
                Some([
                    ca.get(k)?.clone().ok()?,
                    cb.get(k)?.clone().ok()?,
                    cc.get(k)?.clone().ok()?,
                ])
            })
            .collect();
        let m: [Option<f64>; 3] =
            std::array::from_fn(|r| median(ok.iter().map(|v| v[r]).collect()));
        let inside =
            (0..3).all(|r| m[r].is_some_and(|m| (RECORD[r] / 2.0..=2.0 * RECORD[r]).contains(&m)));
        let m = m.map(|m| m.map_or("none".into(), |m| m.to_string()));
        out += &format!(
            "| {a} | {} | {} | {} | {} | {} |\n",
            ok.len(),
            m[0],
            m[1],
            m[2],
            yes(inside)
        );
    }
    Ok(out)
}

/// Null ('n') and designated ('d') arms of each rule (Section 5), by arm code.
const ROLES: [(&str, &str); 7] = [
    ("U0 D0 M0", "Db"),
    ("U0 D0 M0", "Ub Db Mb"),
    ("Ub Db Mb", "U0 D0 M0"),
    ("U0 D0 M0", "Ub Db Mb"),
    ("U0 Ub M0 Mb", "D0 Db"),
    ("D0 Db", "U0 Ub"),
    ("Q", "U0 Ub D0 Db M0 Mb"),
];

fn role(i: usize, a: &Arm) -> &'static str {
    let has = |s: &str| s.split(' ').any(|c| c == a.code());
    match (has(ROLES[i].0), has(ROLES[i].1)) {
        (true, _) => "n",
        (_, true) => "d",
        _ => "",
    }
}

/// The replicates of an arm that fire for rule i at cut c.
fn fired(i: usize, a: &[Vec<Stat>], c: f64) -> usize {
    a.iter().filter(|s| event(i, s, c) == Some(true)).count()
}

/// The replicates of an arm that can fire for rule i (Section 5): those with the per-run
/// statistics of k runs computable.
fn fireable(i: usize, a: &[Vec<Stat>]) -> usize {
    a.iter()
        .filter(|s| s.iter().filter(|s| s.is_ok()).count() >= RULES[i].3)
        .count()
}

/// The 15-of-300 value of rule i (plan §7.3) over the null arms, each given per replicate as
/// its per-run statistics: the smallest candidate c at which at most 15 replicates fire in
/// every null arm; the candidates are 0 to 24 for C-1, else every z of the null arms.
fn cut_value(i: usize, null: &[&Vec<Vec<Stat>>]) -> Option<f64> {
    let mut c: Vec<f64> = match RULES[i].0 {
        "C-1" => (0..=24).map(f64::from).collect(),
        _ => null
            .iter()
            .flat_map(|a| a.iter().flatten())
            .filter_map(|s| s.clone().ok().map(RULES[i].2))
            .collect(),
    };
    c.retain(|c| c.is_finite());
    c.sort_by(f64::total_cmp);
    c.into_iter()
        .find(|&c| null.iter().all(|a| fired(i, a, c) <= 15))
}

/// A rate k of n, with its SE, or the one-sided 95 % bound at 0 and at n.
fn rate(k: usize, n: usize) -> String {
    let p = k as f64 / n as f64;
    let b = 1.0 - 0.05f64.powf(1.0 / n as f64);
    match k {
        0 => format!("0/{n} (≤ {b:.4})"),
        _ if k == n => format!("{n}/{n} (≥ {:.4})", 1.0 - b),
        _ => format!(
            "{k}/{n} = {p:.4} (SE {:.4})",
            (p * (1.0 - p) / n as f64).sqrt()
        ),
    }
}

const POST_HOC: &str = "Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1).\n\n";

/// The tabulation of plan §7, from admit.md, check.md and the TSVs of the test and base passes.
fn tab(dir: &str) -> Result<String, String> {
    let read =
        |f: &str| std::fs::read_to_string(format!("{dir}/{f}")).map_err(|e| format!("{f}: {e}"));
    let names = arms(dir, "test")?;
    let arms: Vec<Arm> = names
        .iter()
        .map(|n| Arm::parse(n))
        .collect::<Result<_, _>>()?;
    let tables: Vec<Table> = names
        .iter()
        .map(|n| Table::read(&format!("{dir}/run-{n}.tsv")))
        .collect::<Result<_, _>>()?;
    // per rule, per arm, per replicate: the per-run statistics
    let mut st: Vec<Vec<Vec<Vec<Stat>>>> = vec![];
    for (_, col, ..) in RULES {
        let per = |t: &Table| -> Result<Vec<Vec<Stat>>, String> {
            let c = match col {
                "S_A" => vec![t.col("S_A")?],
                _ => RUNS
                    .iter()
                    .map(|r| t.col(&format!("{col}_{r}")))
                    .collect::<Result<Vec<_>, String>>()?,
            };
            Ok((0..t.rows.len())
                .map(|k| c.iter().map(|c| c[k].clone()).collect())
                .collect())
        };
        st.push(tables.iter().map(per).collect::<Result<_, _>>()?);
    }
    let mut out = format!(
        "# Tables of the synthetic study (plan §7)\n\nMade by study tab from admit.md, check.md and the run-*.tsv and base-*.tsv files. Arms of the test pass, all admissible (arms Q: probe-admissible): {}.\n\n## 1. Admissibility\n\n### Probe-admissibility (Section 6.3): per setting, statistic and run, the replicates at or below and at or above the measured value\n\n{}\n### The check of Section 6.1\n\n{}\n## 2. Fireability (Section 5)\n\nReplicates that can fire, per rule and arm (n null, d designated).\n\n| Arm |{}\n|---|{}\n",
        names.join(", "),
        read("admit.md")?,
        read("check.md")?,
        RULES.map(|r| format!(" {} |", r.0)).concat(),
        "---|".repeat(7)
    );
    for (a, arm) in arms.iter().enumerate() {
        out += &format!("| {} |", names[a]);
        for (i, s) in st.iter().enumerate() {
            out += &format!(" {} {} |", fireable(i, &s[a]), role(i, arm));
        }
        out += "\n";
    }
    // cuts and demotions
    let mut cuts: Vec<Option<(f64, f64)>> = vec![];
    let mut why: Vec<Vec<String>> = vec![];
    let mut c_c = None;
    for (i, s) in st.iter().enumerate() {
        let null: Vec<usize> = (0..arms.len())
            .filter(|&a| role(i, &arms[a]) == "n")
            .collect();
        let des: Vec<usize> = (0..arms.len())
            .filter(|&a| role(i, &arms[a]) == "d")
            .collect();
        let mut w = vec![];
        if null.is_empty() || des.is_empty() {
            w.push("no admissible null arm or no admissible designated arm".to_string());
        }
        let low: Vec<String> = null
            .iter()
            .filter(|&&a| fireable(i, &s[a]) < 16)
            .map(|&a| names[a].clone())
            .collect();
        if !low.is_empty() {
            w.push(format!(
                "fewer than 16 replicates can fire in {}",
                low.join(", ")
            ));
        }
        let v = match RULES[i].0 {
            _ if !w.is_empty() => None,
            "C-2" => c_c,
            _ => cut_value(i, &null.iter().map(|&a| &s[a]).collect::<Vec<_>>()),
        };
        let cut = v.map(|v| match RULES[i].0 {
            "G-1" | "C-1" | "C-2" => (v, v),
            _ => (v, v.max(0.0)),
        });
        if RULES[i].0 == "C-1" {
            c_c = v;
        }
        if w.is_empty() && cut.is_none() {
            w.push(match RULES[i].0 {
                "C-2" => "no c_C was formed".into(),
                _ => "no candidate meets the limit".into(),
            });
        }
        if let Some((_, c)) = cut {
            for &a in &null {
                let p = fired(i, &s[a], c) as f64 / s[a].len() as f64;
                if p > 0.05 {
                    w.push(format!("false-positive rate {p:.4} in {}", names[a]));
                }
            }
            for &a in &des {
                let p = 1.0 - fired(i, &s[a], c) as f64 / s[a].len() as f64;
                if p > 0.20 {
                    w.push(format!("false-negative rate {p:.4} in {}", names[a]));
                }
            }
        }
        cuts.push(cut);
        why.push(w);
    }
    out += &format!(
        "\n## 3. Cuts (plan §7.3)\n\n{POST_HOC}| Rule | 15-of-300 value | Cut |\n|---|---|---|\n"
    );
    for (r, cut) in RULES.iter().zip(&cuts) {
        let (v, c) = cut.map_or(("none".into(), "none".into()), |(v, c)| {
            (v.to_string(), c.to_string())
        });
        out += &format!("| {} | {v} | {c} |\n", r.0);
    }
    out += &format!(
        "\n## 4. Rates at the cut (plan §7.4)\n\n{POST_HOC}Replicates that fire; n: a null arm, whose rate is the false-positive rate; d: a designated arm, whose false-negative rate is 1 minus it.\n\n| Arm |{}\n|---|{}\n",
        RULES.map(|r| format!(" {} |", r.0)).concat(),
        "---|".repeat(7)
    );
    for (a, arm) in arms.iter().enumerate() {
        out += &format!("| {} |", names[a]);
        for (i, s) in st.iter().enumerate() {
            out += &match cuts[i] {
                None => " no cut |".into(),
                Some((_, c)) => format!(
                    " {} {} |",
                    rate(fired(i, &s[a], c), s[a].len()),
                    role(i, arm)
                ),
            };
        }
        out += "\n";
    }
    out += &format!(
        "\n## 5. Demotions (Section 5, plan §7.5)\n\n{POST_HOC}| Rule | Demoted | Why |\n|---|---|---|\n"
    );
    for (r, w) in RULES.iter().zip(&why) {
        out += &format!("| {} | {} | {} |\n", r.0, yes(!w.is_empty()), w.join("; "));
    }
    // reported, deciding nothing
    out += "\n## 6. Reported, deciding nothing (plan §7.6)\n\n### The columns of the base pass against the test pass\n\n";
    for (a, t) in tables.iter().enumerate().filter(|(a, _)| arms[*a].v != 'Q') {
        let b = Table::read(&format!("{dir}/base-{}.tsv", names[a]))?;
        let mut diff = 0;
        for h in t
            .head
            .iter()
            .filter(|h| b.head.contains(h) && !h.starts_with("ctl_"))
        {
            let (x, y) = (t.raw(h)?, b.raw(h)?);
            diff += (0..x.len().max(y.len()))
                .filter(|&k| x.get(k) != y.get(k))
                .count();
        }
        let d = if diff == 0 {
            "equal".into()
        } else {
            format!("{diff} values differ")
        };
        out += &format!("- {}: {d}\n", names[a]);
    }
    out += "\n### Fits not converged, the control of the approximate search, and wall time, per arm\n\n| Arm | open S2 | open base | open P-A | open window | voided | voided by the check | no q | largest q | wall time (s) |\n|---|---|---|---|---|---|---|---|---|---|\n";
    for (a, t) in tables.iter().enumerate() {
        let sum = |c: &str| {
            t.col(c).map(|v| {
                v.iter()
                    .filter_map(|v| v.clone().ok())
                    .sum::<f64>()
                    .to_string()
            })
        };
        let q = t
            .col("ctl_q_max")?
            .into_iter()
            .filter_map(Result::ok)
            .fold(0.0, f64::max);
        let wall: f64 = read(&format!("run-{}.stderr", names[a]))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| {
                l.rsplit(": ")
                    .next()?
                    .strip_suffix(" s")?
                    .parse::<f64>()
                    .ok()
            })
            .sum();
        let c = [
            "open_S2",
            "open_base",
            "open_PA",
            "open_window",
            "ctl_voided",
            "ctl_voided_by_check",
            "ctl_no_q",
        ];
        let s = c.map(sum).into_iter().collect::<Result<Vec<_>, _>>()?;
        out += &format!("| {} | {} | {q} | {wall:.1} |\n", names[a], s.join(" | "));
    }
    out += "\n### K_r and σ_lin,r together, per probe-admissible U and M setting and run (plan Change 5)\n\nFrom the probe files: the replicates with K_r at or below (≤) or at or above (≥) its measured value, crossed with σ_lin,r likewise, each side counted as E5 counts it. A description; it decides nothing.\n\n| Setting | Run | K ≤, σ_lin ≤ | K ≤, σ_lin ≥ | K ≥, σ_lin ≤ | K ≥, σ_lin ≥ |\n|---|---|---|---|---|---|\n";
    for n in admitted(&format!("{dir}/admit.md"))?
        .iter()
        .filter(|n| n.starts_with(['U', 'M']))
    {
        let t = Table::read(&format!("{dir}/probe-{n}.tsv"))?;
        for (r, rn) in RUNS.iter().enumerate() {
            let side =
                |v: &Stat, m: f64| [is(v, |v| v <= m), is(v, |v| v >= m)].map(|b| b == Some(true));
            let mut c = [0; 4];
            for (k, s) in t
                .col(&format!("K_{rn}"))?
                .iter()
                .zip(&t.col(&format!("sigma_lin_{rn}"))?)
            {
                let (a, b) = (side(k, MEASURED[1][r]), side(s, MEASURED[2][r]));
                for (i, x) in a.iter().enumerate() {
                    for (j, y) in b.iter().enumerate() {
                        c[2 * i + j] += (*x && *y) as usize;
                    }
                }
            }
            out += &format!(
                "| {n} | {rn} | {} | {} | {} | {} |\n",
                c[0], c[1], c[2], c[3]
            );
        }
    }
    out += "\n### Points of every statistic and every Z, per arm\n\nThe 5, 25, 50, 75 and 95 % points are the values of rank ⌈p n⌉ among the n computable values. The medians of A_r(X) per placebo are the 50 % points of the columns A_X_r.\n";
    let skip = ["arm", "rep", "probe_seed_a", "photon_seed", "S2_converged"];
    for (a, t) in tables.iter().enumerate() {
        out += &format!(
            "\n#### {}\n\n| Statistic | computable | not computable | 5 % | 25 % | 50 % | 75 % | 95 % |\n|---|---|---|---|---|---|---|---|\n",
            names[a]
        );
        let mut rows: Vec<(String, Vec<Stat>)> = vec![];
        for h in t
            .head
            .iter()
            .filter(|h| !skip.contains(&h.as_str()) && !h.starts_with("B_"))
        {
            rows.push((h.clone(), t.col(h)?));
        }
        for (i, s) in st.iter().enumerate() {
            rows.push((
                format!("Z of {}", RULES[i].0),
                s[a].iter().map(|s| z(i, s)).collect(),
            ));
        }
        let mut reasons: Vec<(String, String, usize)> = vec![];
        for (h, v) in rows {
            let mut ok: Vec<f64> = v.iter().filter_map(|v| v.clone().ok()).collect();
            ok.sort_by(f64::total_cmp);
            let pt = |p: f64| {
                let k = ((p * ok.len() as f64).ceil() as usize).max(1) - 1;
                ok.get(k).map_or("–".into(), f64::to_string)
            };
            let pts = [0.05, 0.25, 0.5, 0.75, 0.95].map(pt).join(" | ");
            out += &format!("| {h} | {} | {} | {pts} |\n", ok.len(), v.len() - ok.len());
            for e in v.iter().filter_map(|v| v.clone().err()) {
                match reasons.iter_mut().find(|r| r.0 == h && r.1 == e) {
                    Some(r) => r.2 += 1,
                    None => reasons.push((h.clone(), e, 1)),
                }
            }
        }
        out += "\nNot computable, with the reasons:\n\n| Statistic | Reason | Replicates |\n|---|---|---|\n";
        for (h, e, n) in reasons {
            out += &format!("| {h} | {e} | {n} |\n");
        }
    }
    Ok(out)
}

/// Appends to dir/RUNLOG.md the time, the command, the binary's SHA-256 and the commit.
fn log(dir: &str, args: &[String]) -> Result<(), String> {
    use std::io::Write;
    let exe = std::env::current_exe()
        .and_then(std::fs::read)
        .map_err(|e| e.to_string())?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let line = format!(
        "- {} s (Unix time): study {}; binary SHA-256 {}; commit {}\n",
        now.map_err(|e| e.to_string())?.as_secs(),
        args.join(" "),
        data::sha256(&exe),
        env!("GIT_COMMIT")
    );
    let f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{dir}/RUNLOG.md"));
    f.and_then(|mut f| f.write_all(line.as_bytes()))
        .map_err(|e| e.to_string())
}

/// The commands of plan §5.
pub fn main(args: &[String]) -> Result<(), String> {
    let n = |s: &str| s.parse::<usize>().map_err(|_| format!("not a number: {s}"));
    let lat = |tau_rho: f64| [0, 1, 2].map(|r| latent(r, tau_rho));
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["arms", dir, which] => {
            log(dir, args)?;
            arms(dir, which)?.iter().for_each(|a| println!("{a}"));
        }
        ["probe", s] => {
            let s = SETTINGS.iter().position(|x| x.name == s).ok_or(format!("no setting {s}"))?;
            let l = lat(SETTINGS[s].tau_rho);
            batches(SETTINGS[s].name, (0, 300), |j| Ok(probe_line(s, j, &l)))?;
        }
        [cmd @ ("base" | "run"), a, ref range @ ..] if range.is_empty() || (cmd == "run" && range.len() == 2) => {
            let arm = Arm::parse(a)?;
            let span = match range {
                [f, t] => (n(f)?, n(t)?),
                _ => (0, 300),
            };
            let l = lat(SETTINGS[arm.s].tau_rho);
            batches(a, span, |j| replicate(arm, j, cmd == "run", &l))?;
        }
        [cmd @ ("admit" | "check" | "tab"), dir] => {
            log(dir, args)?;
            let f = match cmd {
                "admit" => admit,
                "check" => check,
                _ => tab,
            };
            print!("{}", f(dir)?);
        }
        _ => return Err("usage: ros-photon-sim study (arms <dir> settings|base|test | probe <setting> | base <arm> | run <arm> [from to] | admit <dir> | check <dir> | tab <dir>)".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::tests::{REAL, temp, write_dataset};

    /// Replicate j of arm as files laid out as the dataset (data::FILES) in a fresh directory:
    /// S2, the photon files of runs a, b and c and their probe files from synth, the readings
    /// and times in shortest round-trip form and pH 7; the ascorbate, S3 and Fenton files by
    /// the recipe of the end-to-end test of src/driver.rs. Returns the directory and every
    /// reading written.
    fn dataset(arm: &str, j: usize) -> (String, Vec<f64>) {
        let a = Arm::parse(arm).unwrap();
        let lat = [0, 1, 2].map(|r| latent(r, SETTINGS[a.s].tau_rho));
        let (s2, recs, probes, _) = synth(a, j, &lat);
        let dir = temp(&format!("{arm}-{j}"));
        write_dataset(&dir, [7200, 7200, 7200, REAL[3], REAL[4], 7200, REAL[6]], 7);
        let put = |i: usize, t: String| std::fs::write(format!("{dir}/{}", data::FILES[i].0), t);
        let rows = |y: &[f64], sep: char| -> String {
            y.iter()
                .enumerate()
                .map(|(j, c)| format!("{j}{sep}{c}\n"))
                .collect()
        };
        for (r, p) in probes.iter().enumerate() {
            put(r, rows(&recs[r].y, ';')).unwrap();
            let line = |(t, p): (&f64, &f64)| format!("{t};7;{p};178;30\n").replace('.', ",");
            put(r + 3, p.t.iter().zip(&p.po2).map(line).collect()).unwrap();
        }
        put(9, rows(&s2.y, ',')).unwrap();
        (dir, probes.into_iter().flat_map(|p| p.po2).collect())
    }

    /// The cells after the first of the row of out that starts "| name |".
    fn printed<'a>(out: &'a str, name: &str) -> Vec<&'a str> {
        let l = out.lines().find(|l| l.starts_with(&format!("| {name} |")));
        let l = l.unwrap_or_else(|| panic!("no row {name}"));
        l.trim_end_matches(" |").split(" | ").skip(1).collect()
    }

    /// The recovery check of step 5 (Section 5): the program of Section 7, as the command line
    /// calls it, on replicates of the study's generator written as files, with the record
    /// that `run` makes of the same files; what it prints against the committed row of the
    /// replicate (docs/exclusion-study/out), made by the study's code on the same series.
    #[test]
    fn recovery_on_the_study_series() {
        for (arm, j) in [("D1-b", 0), ("U14-0", 0)] {
            let (dir, readings) = dataset(arm, j);
            let record = run(&dir).unwrap();
            // the committed record against these files: a stop at line 5, before the base fits
            let stop = program(&dir, RECORD).unwrap_err();
            assert!(
                stop.starts_with(STOP) && stop.contains("line 5: F: computed"),
                "{stop}"
            );
            let out = program(&dir, &record).unwrap();
            let path = format!(
                "{}/docs/exclusion-study/out/run-{arm}.tsv",
                env!("CARGO_MANIFEST_DIR")
            );
            let tsv = std::fs::read_to_string(path).unwrap();
            let mut lines = tsv.lines().map(|l| l.split('\t').collect::<Vec<_>>());
            let head = lines.next().unwrap();
            let row = lines.nth(j).unwrap();
            assert_eq!(row[1], j.to_string());
            // (a) exact where no fit is involved; (a') 1e-6 where only the S2 fit is, whose
            // exact search ends a few bits apart on other machines; (b) a tolerance where a
            // fit's search ends, the study's approximate, the program's exact (R-5)
            let exact = [
                "S2_t0", "S2_s", "t_d_", "B_", "t_up_", "delta_", "n_", "Om_",
            ];
            let s2 = ["S2_F", "S2_T_e", "S2_rms", "D_", "T_D_"];
            let skip = [
                "arm",
                "rep",
                "probe_seed_a",
                "photon_seed",
                "S2_converged",
                "open_",
                "ctl_",
            ];
            let mut bad = vec![];
            for (n, want) in head.iter().zip(&row) {
                if skip.iter().any(|s| n.starts_with(s)) {
                    continue;
                }
                let got = printed(&out, n)[0];
                let tol = match (s2.iter().any(|p| n.starts_with(p)), n.contains("chi2")) {
                    (true, _) => 1e-6,
                    (_, true) => 1e-4,
                    _ => 1e-3,
                };
                let ok = match (
                    exact.iter().any(|p| n.starts_with(p)),
                    got.parse::<f64>(),
                    want.parse::<f64>(),
                ) {
                    (true, ..) => got == *want,
                    (_, Ok(g), Ok(w)) => (g - w).abs() <= tol * w.abs().max(1.0),
                    (_, Err(_), Err(_)) => got.starts_with("nc: ") && want.starts_with("nc: "),
                    _ => false,
                };
                if !ok {
                    bad.push(format!("{n}: program {got}, study {want}"));
                }
            }
            assert!(bad.is_empty(), "{arm} {j}: {bad:#?}");
            // (c) the rules: Z of the row's statistics; D-1's outcome at its cut; the demoted six
            let stat = |n: &str| -> Stat {
                let v = row[head.iter().position(|h| *h == n).unwrap()];
                v.parse()
                    .map_err(|_| v.trim_start_matches("nc: ").to_string())
            };
            for (i, rule) in RULES.iter().enumerate() {
                let s: Vec<Stat> = match rule.1 {
                    "S_A" => vec![stat("S_A")],
                    p => RUNS.iter().map(|r| stat(&format!("{p}_{r}"))).collect(),
                };
                let (c, zw) = (printed(&out, rule.0), z(i, &s));
                let z_ok = match (c[2].parse::<f64>(), &zw) {
                    (Ok(g), Ok(w)) if i < 4 => (g - w).abs() <= 1e-3 * w.abs().max(1.0),
                    (Ok(g), Ok(w)) if i == 6 => (g - w).abs() <= 1e-6 * w.abs().max(1.0),
                    _ => c[2] == text(&zw),
                };
                assert!(z_ok, "{}: Z {} against {zw:?}", rule.0, c[2]);
                let demoted = if CUTS[i].1 { "yes" } else { "no" };
                assert_eq!(c[..2], [CUTS[i].0.to_string(), demoted.to_string()]);
                if CUTS[i].1 {
                    assert_eq!(c[3..], ["demoted (reported, decides nothing)", "–", "–"]);
                } else {
                    let want = match event(i, &s, CUTS[i].0) {
                        Some(true) => "fired",
                        Some(false) => "not fired",
                        None => "not computable",
                    };
                    assert!(
                        c[3].starts_with(want),
                        "{}: {} against {want}",
                        rule.0,
                        c[3]
                    );
                }
            }
            // D-1 at F− and F+, from the T_D the output prints at each floor: its outcome and
            // Z, flagged where the outcome differs from that at F̂
            let t_d = |k: usize| -> Vec<Stat> {
                let v = RUNS.map(|r| printed(&out, &format!("T_D_{r}"))[k]);
                let f = |v: &str| {
                    v.parse()
                        .map_err(|_| v.trim_start_matches("nc: ").to_string())
                };
                v.iter().map(|v| f(v)).collect()
            };
            for k in 1..3 {
                let s = t_d(k);
                let why: Vec<&str> = s
                    .iter()
                    .filter_map(|s| s.as_ref().err().map(|e| &e[..]))
                    .collect();
                let mut want = match event(6, &s, 0.0) {
                    Some(true) => "fired".to_string(),
                    Some(false) => "not fired".to_string(),
                    None => format!("not computable: {}", why.join("; ")),
                };
                want += &format!(", Z = {}", text(&z(6, &s)));
                if event(6, &s, 0.0) != event(6, &t_d(0), 0.0) {
                    want += "; FLAG: differs from F̂";
                }
                assert_eq!(printed(&out, "D-1")[3 + k], want, "D-1 at floor {k}");
            }
            let fires = event(6, &RUNS.map(|r| stat(&format!("T_D_{r}"))), 0.0) == Some(true);
            assert!(out.contains(A1) && out.contains(D1) == fires);
            // (d) the truth of S2 and the band of F from the row of the fractional RMS (A5.8)
            let v = |n: &str, k: usize| printed(&out, n)[k].parse::<f64>().unwrap();
            let (f, rms) = (v("S2_F", 0), v("S2_rms", 0));
            assert!((f - 76.87937116815307).abs() < 8.0, "{f}");
            let sd = if rms <= 0.005 { 9.3 } else { 21.0 };
            let band = format!(
                "F− = {} cps, F+ = {} cps",
                (f - 2.0 * sd).max(0.0),
                f + 2.0 * sd
            );
            assert!(out.contains(&band), "{band}");
            // (e) D_b and D_c at the three floors equal those of T3 in run's record; D_a
            // rises with F; what does not rest on F is printed once
            let t3: Vec<&str> = record.lines().filter(|l| l.starts_with("| T3 |")).collect();
            for (k, t3) in t3.iter().enumerate() {
                for r in ["b", "c"] {
                    let d = t3
                        .split(&format!("D_{r} = "))
                        .nth(1)
                        .unwrap()
                        .split(';')
                        .next();
                    assert_eq!(d, Some(printed(&out, &format!("D_{r}"))[k]), "D_{r} at {k}");
                }
            }
            assert!(v("D_a", 1) < v("D_a", 0) && v("D_a", 0) < v("D_a", 2));
            let once = [
                "B",
                "t_up",
                "delta",
                "n",
                "Om",
                "window_pre",
                "window_post",
                "window_early",
            ];
            for n in once.iter().flat_map(|n| RUNS.map(|r| format!("{n}_{r}"))) {
                assert_eq!(printed(&out, &n)[1..], ["–", "–"], "{n}");
            }
            // the probe files: no reading is printed (Section 7.2)
            // in full precision or as num prints it
            let words: Vec<&str> = out
                .split([' ', '|', ',', ';', '(', ')', '[', ']', '\n'])
                .collect();
            let shown: Vec<f64> = words.iter().filter_map(|t| t.parse().ok()).collect();
            let hits: Vec<f64> = (readings.iter().copied())
                .filter(|p| shown.contains(p) || words.contains(&num(*p).as_str()))
                .collect();
            assert!(hits.is_empty(), "readings printed: {hits:?}");
            assert!(out.contains("## What was printed about the probe files"));
            if arm == "D1-b" {
                // a recorded digit of line 40 changed: a stop after the base comparison that
                // names the item and the recorded text, not the computed statistic (A1)
                let l40 = record
                    .lines()
                    .find(|l| l.starts_with("| c, held out a and b | L2 |"));
                let l40 = l40.unwrap();
                let chi = l40.split(" | ").nth(3).unwrap();
                let last = chi.chars().last().unwrap().to_digit(10).unwrap();
                let bumped = format!("{}{}", &chi[..chi.len() - 1], (last + 1) % 10);
                let changed = l40.replacen(&format!(" {chi} "), &format!(" {bumped} "), 1);
                let stop = program(&dir, &record.replacen(l40, &changed, 1)).unwrap_err();
                let want = format!(
                    "{STOP}: differs from the record: line 40, L2: chi2, calibration: recorded {bumped}"
                );
                assert_eq!(stop, want);
            }
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn u_reading_against_the_closed_form_of_p3() {
        // q = 0.5 at t = 0 and 0.2 after: P relaxes from 1 − 0.5 Γ to 1 − 0.2 Γ with τ_O;
        // no early course, no hourly fluctuation, no sample noise, so p = p* P at the samples
        let n = 300 * K[0];
        let lat = Latent {
            g: vec![(1.0, 0.2); n],
            rho: vec![0.0; n + 1],
            g0: (0.5, 1.0),
        };
        let set = Setting {
            a_e: 0.0,
            w_h: 0.0,
            sig_n: 0.0,
            ..SETTINGS[0]
        };
        let p = reading(&set, 0, 0, 0, &lat);
        let (g, tau) = (set.gamma[0], set.tau_o);
        for (t, p) in p.t.iter().zip(&p.po2) {
            let want = 1.0 - 0.2 * g + (0.2 - 0.5) * g * (-t / tau).exp();
            assert!((p / P_STAR - want).abs() < 1e-12, "{t}: {p} {want}");
        }
    }

    #[test]
    fn arms_and_roles() {
        let a = Arm::parse("U7-b").unwrap();
        assert_eq!((a.s, a.name(), a.code()), (11, "U7-b".into(), "Ub".into()));
        let q = Arm::parse("Q7").unwrap();
        assert_eq!(
            (q.s, q.name(), role(6, &q), role(0, &q)),
            (11, "Q7".into(), "n", "")
        );
        assert_eq!(role(4, &Arm::parse("M2-0").unwrap()), "n");
        assert_eq!(role(5, &Arm::parse("M2-0").unwrap()), "");
        assert!(Arm::parse("X1-0").is_err() && Arm::parse("U1").is_err());
    }

    #[test]
    fn cut_search_on_a_small_table() {
        // G-1 (β̂_early > c in at least two runs): replicate k has middle value k; one
        // replicate has two runs not computable and can never fire
        let arm = |off: f64| -> Vec<Vec<Stat>> {
            let mut a: Vec<Vec<Stat>> = (1..=20)
                .map(|k| vec![Ok(k as f64 + off), Ok(-9.0), Ok(99.0)])
                .collect();
            a.push(vec![Ok(50.0), Err("nc".into()), Err("nc".into())]);
            a
        };
        let (a, b) = (arm(0.0), arm(0.5));
        // in a, k > c fires for k = 6..20 (15) at c = 5; in b at c = 5.5
        assert_eq!(fired(2, &a, 5.0), 15);
        assert_eq!(fireable(2, &a), 20);
        assert_eq!(cut_value(2, &[&a]), Some(5.0));
        assert_eq!(cut_value(2, &[&a, &b]), Some(5.5));
        // C-1 takes whole numbers: |n| of 1..20 in two runs
        let c: Vec<Vec<Stat>> = (1..=20)
            .map(|k| vec![Ok(k as f64), Ok(-(k as f64)), Err("nc".into())])
            .collect();
        assert_eq!(cut_value(4, &[&c]), Some(5.0));
        assert_eq!(fireable(5, &c), 0);
    }
}
