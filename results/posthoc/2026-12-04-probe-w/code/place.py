"""Summary of the validation (PLAN §6) and, given the output of `probe real`, the
calibration and placement of PLAN §7 as amended by Change 1. Reads no dataset file.
Usage: python3 -I place.py validate.tsv [real.txt]"""
import sys, math

def quant(v, q):  # linear interpolation at q (n - 1) of the sorted values
    v = sorted(v); p = q * (len(v) - 1); i = math.floor(p)
    return v[i] + (p - i) * (v[min(i + 1, len(v) - 1)] - v[i])

rows = [l.rstrip('\n').split('\t') for l in open(sys.argv[1])][1:]
LV = [0.0, 0.015, 0.03, 0.06, 0.1, 0.2]
val = {(r, l): [] for r in 'abc' for l in range(6)}
for x in rows:
    val[(x[1], int(x[0]))].append(tuple(map(float, x[5:8])))

def col(r, l, i): return [v[i] for v in val[(r, l)]]
def mean(v): return sum(v) / len(v)
def sd(v): m = mean(v); return math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1)) if len(v) > 1 else 0.0

print('## Validation summary (SD with n - 1)')
print('run | w | n | W median | W mean | W SD | W q05 | W q95 | sl median | sl mean | sl SD | sl q05 | sl q95 | sl RMS | K median | K q10 | K q90')
for r in 'abc':
    for l in range(6):
        W, K, S = col(r, l, 0), col(r, l, 1), col(r, l, 2)
        f = [quant(W, .5), mean(W), sd(W), quant(W, .05), quant(W, .95), quant(S, .5), mean(S), sd(S), quant(S, .05), quant(S, .95),
             math.sqrt(mean([s * s for s in S])), quant(K, .5), quant(K, .1), quant(K, .9)]
        print(f'{r} | {LV[l]} | {len(W)} | ' + ' | '.join(f'{x:.4f}' for x in f))

print('\n## Checks 4 and 5')
for r in 'abc':
    W0 = col(r, 0, 0)[0]
    print(f'run {r} w = 0: W = {W0:.4f} <= 0.010: {W0 <= 0.010}')
    for l in range(1, 6):
        W, w = col(r, l, 0), LV[l]
        m, a, b = quant(W, .5), quant(W, .05), quant(W, .95)
        print(f'run {r} w = {w}: median/w {m / w:.3f} in [0.95, 1.7]: {0.95 * w <= m <= 1.7 * w}; q05/w {a / w:.3f} >= 0.5: {a >= 0.5 * w}; q95/w {b / w:.3f} <= 2.6: {b <= 2.6 * w}')
    mw = [quant(col(r, l, 0), .5) for l in range(6)]; ms = [quant(col(r, l, 2), .5) for l in range(6)]
    print(f'run {r}: medians of W rising: {all(x < y for x, y in zip(mw, mw[1:]))}; medians of sigma_lin falling: {all(x > y for x, y in zip(ms, ms[1:]))}')

if len(sys.argv) < 3:
    sys.exit()

real = {}
for l in open(sys.argv[2]):
    f = l.split('\t')
    if f[0].startswith('run '):
        real[f[0][4]] = [float(x.split(' ')[1]) for x in f[1:4]]

def curve(r, i, q): return [quant(col(r, l, i), q) for l in range(6)]

def first_equal(c, v):  # smallest w at which the straight-line curve c equals v
    for k in range(5):
        a, b = c[k], c[k + 1]
        if min(a, b) <= v <= max(a, b):
            return LV[k] if a == b else LV[k] + (v - a) / (b - a) * (LV[k + 1] - LV[k])
    return None

def band(lo, hi, v):  # smallest and largest w in [0, 0.2] with lo(w) <= v <= hi(w)
    ws = []
    for k in range(5):
        s, e = 0.0, 1.0  # fraction of segment k; lo and hi are linear on it
        for a, b, sign in ((lo[k], lo[k + 1], 1), (hi[k], hi[k + 1], -1)):
            # need sign (curve - v) <= 0, i.e. sign(a - v) + f sign(b - a) <= 0
            c0, c1 = sign * (a - v), sign * (b - a)
            if c1 == 0:
                if c0 > 0: s, e = 1.0, 0.0
            elif c1 > 0: e = min(e, -c0 / c1)
            else: s = max(s, -c0 / c1)
        if s <= e:
            ws += [LV[k] + s * (LV[k + 1] - LV[k]), LV[k] + e * (LV[k + 1] - LV[k])]
    return (min(ws), max(ws)) if ws else None

print('\n## Placement (PLAN §7, Change 1 item 2)')
for r in 'abc':
    Wr, Kr, Sr = real[r]
    print(f'\nrun {r}: W {Wr}, K {Kr}, sigma_lin {Sr}')
    print('  fraction of synthetic W <= W_r: ' + ', '.join(f'w={LV[l]}: {sum(x <= Wr for x in col(r, l, 0)) / len(col(r, l, 0)):.4f}' for l in range(6)))
    print('  fraction of synthetic sigma_lin <= sigma_lin_r: ' + ', '.join(f'w={LV[l]}: {sum(x <= Sr for x in col(r, l, 2)) / len(col(r, l, 2)):.4f}' for l in range(6)))
    q05, med, q95 = curve(r, 0, .05), curve(r, 0, .5), curve(r, 0, .95)
    if Wr <= med[0]:
        ws, bw = 0.0, (0.0, 0.0)
    else:
        ws, bw = first_equal(med, Wr), band(q05, q95, Wr)
    print(f'  W: w* = {"> 0.2" if ws is None else f"{ws:.5f}"}; [w_lo, w_hi] = ' +
          (f'[{bw[0]:.5f}, {bw[1]:.5f}]' + (' (w_hi at the end of the table: > 0.2 possible)' if bw[1] == 0.2 else '') if bw else
           ('none: above q95 at every level (> 0.2)' if all(Wr > x for x in q95) else 'none: below q05 at every level' if all(Wr < x for x in q05) else 'none: mixed')))
    s05, smed, s95 = curve(r, 2, .05), curve(r, 2, .5), curve(r, 2, .95)
    si = 'less than the w = 0 arm' if Sr > smed[0] else first_equal(smed, Sr)
    bs = band(s05, s95, Sr)
    print(f'  sigma_lin: w^I = {si if isinstance(si, str) else "> 0.2" if si is None else f"{si:.5f}"}; [w^I_lo, w^I_hi] = ' +
          (f'[{bs[0]:.5f}, {bs[1]:.5f}]' if bs else 'less than the w = 0 arm' if Sr > smed[0] else
           ('none: below q05 at every level (> 0.2)' if all(Sr < x for x in s05) else 'none: above q95 at every level' if all(Sr > x for x in s95) else 'none: mixed')))
    arms = []
    if Wr < quant(col(r, 1, 0), .05): arms.append('w = 0 (arms 7, 9)')
    if quant(col(r, 2, 0), .05) <= Wr <= quant(col(r, 2, 0), .95): arms.append('w = 0.03 (arms 6, 8)')
    if quant(col(r, 4, 0), .05) <= Wr <= quant(col(r, 4, 0), .95): arms.append('w = 0.1 (arms 1, 2, 3)')
    print(f'  placement by W: {", ".join(arms) if arms else "close to no arm"}')
    print(f'  thresholds: q05(0.015) {quant(col(r, 1, 0), .05):.5f}; q05(0.03) {quant(col(r, 2, 0), .05):.5f}; q95(0.03) {quant(col(r, 2, 0), .95):.5f}; q05(0.1) {quant(col(r, 4, 0), .05):.5f}; q95(0.1) {quant(col(r, 4, 0), .95):.5f}')
    agree = bool(bw and bs) and bw[0] <= bs[1] and bs[0] <= bw[1]
    print(f'  placements agree (intervals overlap): {agree}')
    if r == 'a':
        print(f'  optional arm (PLAN §8: run a close to no arm, and placements agree): {not arms and agree}')
