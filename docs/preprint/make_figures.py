"""Draw the preprint figures from the published record of the second run.

Reads only results/2026-12-03-second-run/run.stdout (no dataset file, no fit).
Usage, from the repository root: python3 docs/preprint/make_figures.py
"""
import pathlib, re
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = pathlib.Path(__file__).resolve().parent / "figures"
LINES = (ROOT / "results/2026-12-03-second-run/run.stdout").read_text(encoding="utf-8").splitlines()
COLOR = {"a": "#257de0", "b": "#f47230", "c": "#00b894"}


def row(n, prefix):
    """Cells of table row at 1-based line n, which must start with prefix."""
    line = LINES[n - 1]
    assert line.startswith(prefix), (n, line[:60])
    return [c.strip() for c in line.strip("|").split("|")]


def fig1():
    # Band of Section 2.4: lines 48-103, columns run, bin centre, y, C, y - C, U.
    rows = [row(n, "| ") for n in range(48, 104)]
    fig, axes = plt.subplots(1, 3, figsize=(10, 3.2), sharey=True)
    for ax, run in zip(axes, "abc"):
        r = [[float(x) for x in c[1:]] for c in rows if c[0] == run]
        t, y, m, _, u = zip(*r)
        ax.fill_between(t, [a - b for a, b in zip(m, u)], [a + b for a, b in zip(m, u)],
                        color=COLOR[run], alpha=0.18, lw=0, label="C̄ ± U (Section 2.4)")
        ax.plot(t, m, color=COLOR[run], lw=2, label="C̄, model (L1, run a shape)")
        ax.plot(t, y, "o", ms=4, color="#191919", label="ȳ, data")
        ax.set_title(f"run {run}" + (" (calibration)" if run == "a" else " (held out)"), fontsize=10)
        ax.set_xlabel("file time, bin centre (h)")
    axes[0].set_ylabel("count rate (cps)")
    axes[0].legend(fontsize=7, frameon=False, loc="upper left")
    fig.tight_layout()
    fig.savefig(OUT / "fig1_band.png", dpi=200)


def fig2():
    # Rung scores, primary and secondary ladders: lines 32-40, column "Sum held out".
    fig, ax = plt.subplots(figsize=(6, 3.4))
    for n0, cal in ((32, "a"), (35, "b"), (38, "c")):
        rs = [row(n0 + k, "| " + cal + ", held out") for k in range(3)]
        x = [r[1] for r in rs]
        s = [float(r[5]) for r in rs]
        ax.plot(x, s, "-o", lw=2, ms=8, color=COLOR[cal],
                label=f"calibrated on run {cal}" + (" (primary)" if cal == "a" else " (secondary)"))
        for xi, si, r in zip(x, s, rs):
            if r[6] == "yes":
                ax.annotate("earns", (xi, si), textcoords="offset points", xytext=(6, 4), fontsize=7)
    ax.set_xlim(-0.2, 2.35)  # room for the "earns" labels at L2
    ax.set_yscale("log")
    ax.set_ylabel("sum of held-out χ²\n(two held-out runs)")
    ax.set_xlabel("rung")
    ax.legend(fontsize=7, frameon=False)
    fig.tight_layout()
    fig.savefig(OUT / "fig2_rungs.png", dpi=200)


def fig3():
    # beta-hat: T9 (iv) at F-, F-hat, F+ (lines 118, 22, 138); L2 rows of the secondary ladders (37, 40).
    beta = lambda n: float(re.search(r"β̂ = (\S+)", row(n, "| T9 (iv)")[1]).group(1))
    l2 = lambda n, cal: float(re.search(r"β = (\S+)", row(n, "| " + cal + ", held out")[2]).group(1))
    assert all(row(n, "|")[1] == "L2" for n in (37, 40))
    pts = [("primary, F−", beta(118)), ("primary, F̂", beta(22)), ("primary, F+", beta(138)),
           ("secondary, cal. b", l2(37, "b")), ("secondary, cal. c", l2(40, "c"))]
    fig, ax = plt.subplots(figsize=(6, 2.8))
    ax.axvspan(0, 2, color="#cccccc", alpha=0.5, lw=0, label="pre-specified range [0, 2] (T9 iv)")
    for i, (lab, v) in enumerate(pts):
        ax.plot(v, i, "o", ms=8, color="#191919" if i == 1 else "#666666")
        ax.annotate(f"{v:.4f}", (v, i), textcoords="offset points", xytext=(8, -3), fontsize=7)
    ax.set_yticks(range(len(pts)), [p[0] for p in pts], fontsize=8)
    ax.invert_yaxis()
    ax.axvline(0, color="#666666", lw=0.8)
    ax.set_xlim(-1.2, 2.2)
    ax.set_xlabel("β, fitted oxygen exponent of rung L2")
    ax.legend(fontsize=7, frameon=False, loc="lower right")
    fig.tight_layout()
    fig.savefig(OUT / "fig3_beta.png", dpi=200)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    fig1(); fig2(); fig3()
