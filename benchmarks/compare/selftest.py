"""Score the repository's reference solutions: they must be feasible at their stated cost."""
import sys
from pathlib import Path

from check import check
from instances import read, read_bks

root = Path(sys.argv[1])
names = sys.argv[2:]
bad = 0
for name in names:
    vrp = next(root.rglob(f"{name}.vrp"))
    inst = read(vrp)
    routes = []
    for line in vrp.with_suffix(".sol").read_text().splitlines():
        if line.lower().startswith("route"):
            routes.append([int(x) for x in line.split(":", 1)[1].split()])
    c = check(inst, routes)
    bks = read_bks(vrp.with_suffix(".sol"), inst.kind)
    ok = c.feasible and abs(c.cost - bks) < 1e-6 * max(1, bks)
    bad += not ok
    print(f"{name:12} {inst.kind} n={inst.n:5} pairs={len(inst.pairs):4} routes={c.routes:3} cost={c.cost:.3f} bks={bks} {'OK' if ok else 'MISMATCH'} {c.errors[:2]}")
sys.exit(1 if bad else 0)
