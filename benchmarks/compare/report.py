"""Summarise comparison results as Markdown tables and a per-instance CSV.

usage: report.py OUT_DIR RESULTS.jsonl [MORE.jsonl ...]

Later files override earlier ones for the same (instance, solver, seed), so a
re-run of one solver arm can be layered over a full run. Writes
``OUT_DIR/summary.md`` and ``OUT_DIR/instances.csv``.

Every number comes from the shared checker (``check.py``): a run counts as
solved only if its routes are feasible and visit every customer; gaps are to
the best-known solution under the same rounding convention.
"""
from __future__ import annotations

import csv
import json
import re
import statistics
import sys
from pathlib import Path

SOLVERS = ["routeforge", "pyvrp", "ortools", "vroom"]
NAMES = {"routeforge": "RouteForge", "pyvrp": "PyVRP", "ortools": "OR-Tools", "vroom": "VROOM"}
AT_BKS = 0.005  # percent; costs are rounded to the convention's precision


def instance_set(name: str) -> str:
    """vrptw100 / pdptw400 ... from Solomon, Gehring-Homberger and Li-Lim names."""
    kind = "pdptw" if name[0].islower() else "vrptw"
    m = re.match(r"^[A-Za-z]+\d?_(\d+)_\d+$", name)
    size = 100 * int(m.group(1)) if m else 100
    return f"{kind}{size}"


def load(paths: list[Path]) -> dict[tuple[str, str, int], dict]:
    runs: dict[tuple[str, str, int], dict] = {}
    for path in paths:
        for line in path.read_text().splitlines():
            if line.strip():
                r = json.loads(line)
                runs[(r["instance"], r["solver"], int(r.get("seed", 1)))] = r
    return runs


def solved(r: dict | None) -> bool:
    return bool(r) and bool(r.get("feasible"))


def fmt(x: float | None, digits: int = 2) -> str:
    return "–" if x is None else f"{x:.{digits}f}"


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    runs = load([Path(p) for p in sys.argv[2:]])
    seeds = sorted({k[2] for k in runs})
    solvers = [s for s in SOLVERS if any(k[1] == s for k in runs)]
    instances = sorted({k[0] for k in runs}, key=lambda n: (instance_set(n), n))
    sets = sorted({instance_set(n) for n in instances}, key=lambda s: (s[:5], int(s[5:])))

    lines = ["# Classic benchmark comparison", ""]
    lines.append(f"Seeds: {', '.join(map(str, seeds))}. Instances: {len(instances)}. "
                 "Gap: percent above the best-known solution (BKS), feasible runs only. "
                 f"At BKS: gap at most {AT_BKS}%.")
    lines.append("")
    header = "| Set | n | " + " | ".join(
        f"{NAMES[s]} solved | {NAMES[s]} mean gap | {NAMES[s]} at BKS" for s in solvers) + " |"
    lines.append(header)
    lines.append("|" + "---|" * (2 + 3 * len(solvers)))
    totals = {s: {"solved": 0, "gaps": [], "bks": 0, "runs": 0} for s in solvers}
    missing = 0
    for st in sets:
        names = [n for n in instances if instance_set(n) == st]
        row = [st, str(len(names))]
        for s in solvers:
            rs = [r for n in names for seed in seeds if (r := runs.get((n, s, seed)))]
            missing += len(names) * len(seeds) - len(rs)
            ok = [r for r in rs if solved(r)]
            gaps = [r["gap_pct"] for r in ok if r.get("gap_pct") is not None]
            at = sum(1 for g in gaps if g <= AT_BKS)
            totals[s]["solved"] += len(ok)
            totals[s]["gaps"] += gaps
            totals[s]["bks"] += at
            totals[s]["runs"] += len(rs)
            row += [f"{len(ok)}/{len(rs)}", fmt(statistics.mean(gaps)) if gaps else "–", str(at)]
        lines.append("| " + " | ".join(row) + " |")
    row = ["**all**", str(len(instances))]
    for s in solvers:
        t = totals[s]
        row += [f"**{t['solved']}/{t['runs']}**", f"**{fmt(statistics.mean(t['gaps']))}**" if t["gaps"] else "–",
                f"**{t['bks']}**"]
    lines.append("| " + " | ".join(row) + " |")
    lines.append("")
    if missing:
        lines += [f"{missing} instance runs have no record yet and are excluded above.", ""]

    # Head to head: lower checked cost wins; an unsolved run loses to a solved one.
    if "routeforge" in solvers:
        lines += ["## RouteForge head to head", "",
                  "Per instance and seed: RouteForge cost lower (win), equal within 0.005% (tie), or higher (loss). "
                  "An unsolved run loses to a solved one; two unsolved runs tie.", "",
                  "| Opponent | Set | Wins | Ties | Losses |", "|---|---|---|---|---|"]
        for other in solvers:
            if other == "routeforge":
                continue
            for st in sets + ["all"]:
                names = [n for n in instances if st == "all" or instance_set(n) == st]
                w = t_ = l = 0
                for n in names:
                    for seed in seeds:
                        a, b = runs.get((n, "routeforge", seed)), runs.get((n, other, seed))
                        if a is None or b is None:
                            continue
                        if not solved(a) and not solved(b):
                            t_ += 1
                        elif not solved(b):
                            w += 1
                        elif not solved(a):
                            l += 1
                        elif abs(a["cost"] - b["cost"]) <= AT_BKS / 100 * b["cost"]:
                            t_ += 1
                        elif a["cost"] < b["cost"]:
                            w += 1
                        else:
                            l += 1
                label = f"**{st}**" if st == "all" else st
                lines.append(f"| {NAMES[other]} | {label} | {w} | {t_} | {l} |")
        lines.append("")

    # Wall time: budget adherence.
    lines += ["## Wall time", "", "Mean wall seconds per run (budget: max(10, customers/10) s).", "",
              "| Set | budget s | " + " | ".join(NAMES[s] for s in solvers) + " |",
              "|" + "---|" * (2 + len(solvers))]
    for st in sets:
        names = [n for n in instances if instance_set(n) == st]
        budget = max(10, int(st[5:]) // 10)
        row = [st, str(budget)]
        for s in solvers:
            walls = [r["wall_s"] for n in names for seed in seeds
                     if (r := runs.get((n, s, seed))) and r.get("wall_s")]
            row.append(fmt(statistics.mean(walls), 1) if walls else "–")
        lines.append("| " + " | ".join(row) + " |")
    lines.append("")

    failures = [(k, r) for k, r in sorted(runs.items()) if not solved(r)]
    if failures:
        lines += ["## Unsolved runs", "", "| Instance | Solver | Seed | Reason |", "|---|---|---|---|"]
        for (n, s, seed), r in failures:
            reason = r.get("error") or "; ".join(r.get("errors", [])[:2]) or "infeasible"
            lines.append(f"| {n} | {NAMES.get(s, s)} | {seed} | {str(reason)[:120].replace('|', '/')} |")
        lines.append("")
    (out / "summary.md").write_text("\n".join(lines))

    with (out / "instances.csv").open("w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["instance", "set", "seed", "bks"] + [f"{s}_{c}" for s in solvers for c in ("cost", "gap_pct", "wall_s")])
        for n in instances:
            for seed in seeds:
                bks = next((r.get("bks") for s in solvers if (r := runs.get((n, s, seed))) and r.get("bks")), None)
                row = [n, instance_set(n), seed, bks]
                for s in solvers:
                    r = runs.get((n, s, seed))
                    row += ([r["cost"], r.get("gap_pct"), r.get("wall_s")] if solved(r)
                            else ["", "", r.get("wall_s", "") if r else ""])
                w.writerow(row)
    print((out / "summary.md").read_text())


if __name__ == "__main__":
    main()
