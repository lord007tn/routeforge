"""Rebuild the benchmark report from retained, verified evidence."""
import runpy
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
bench = root / 'benchmarks'
if not (bench / 'build_report.py').exists():
    bench = root.parent / 'routeforge-bench'
sys.path.insert(0, str(bench))
runpy.run_path(str(bench / 'build_report.py'), run_name='__main__')
