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
