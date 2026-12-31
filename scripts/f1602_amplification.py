#!/usr/bin/env python3
"""The amplification of ADR 1687 (F-1602): one row of cells in the coupled solver, large viscosity. A closed form; no solver runs.

Usage: python scripts/f1602_amplification.py CELLS ASPECT [ALPHA_U] [TOLERANCE]
Prints the largest |x| over the modes and the viscosity nu* above which GMRES stops after one step (box 1 m long, SI units).
"""
import cmath
import math
import sys


def modes(n, a, nu, alpha, tol):
    """(x, whether the solve stops after one step) for each mode."""
    height, kappa = a / n, alpha * a * a / (a * a + 2)
    for k in range(1, n):
        t = math.pi * k / n
        row = 1 - kappa * math.cos(t)
        s2 = math.sin(t / 2) ** 2
        g, rho = (1 - s2) / row, (1 - alpha) / row
        sigma = s2 + g
        trace, det = 1 - sigma - rho * g + rho, rho * (1 - sigma)
        root = cmath.sqrt(trace * trace - 4 * det)
        x = max((trace + root) / 2, (trace - root) / 2, key=abs)
        s = (x - rho) / (rho * g)  # the eigenvector, with q = 1
        momentum = nu * (2 * a + 4 / a) / alpha * row / (height * math.sin(t))
        yield abs(x), abs((1 - sigma) * s) <= tol * math.hypot(momentum, abs(s + 1))


def growth(n, a, alpha=0.9):
    return max(x for x, _ in modes(n, a, 1.0, alpha, 1e-3))


def limit_viscosity(n, a, alpha=0.9, tol=1e-3):
    """nu*, or None if no mode grows."""
    if growth(n, a, alpha) <= 1:
        return None
    low, high = 1e-6, 1e12
    for _ in range(200):
        mid = math.sqrt(low * high)
        if any(x > 1 and stops for x, stops in modes(n, a, mid, alpha, tol)):
            high = mid
        else:
            low = mid
    return low


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    n, rest = int(sys.argv[1]), [float(v) for v in sys.argv[2:]]
    print(f"|x| {growth(n, *rest[:2]):.4g}, nu* {limit_viscosity(n, *rest)}")
