#!/usr/bin/env bash
# Serial matched benchmark: one native run at a time on one pinned CPU, using each
# request's own configured budget (the frozen fleet requests use 20 s, one worker).
#
#   OLD_BIN   baseline routeforge binary (default engine path, kernel unset)
#   NEW_BIN   candidate routeforge binary
#   REQUESTS  directory holding the request files listed in CASES
#   OUT       output directory (default ./bench-<timestamp>)
#   CPU       pinned CPU (default 4)
#   CASES     space-separated name:file pairs
#
# Every output is re-checked with `validate-replan` from the baseline binary.
set -u
: "${OLD_BIN:?set OLD_BIN}" "${NEW_BIN:?set NEW_BIN}" "${REQUESTS:?set REQUESTS}"
CPU=${CPU:-4}
OUT=${OUT:-$PWD/bench-$(date +%Y%m%dT%H%M%S)}
CASES=${CASES:-"5k:req5k.json 10k:req10k.json syn25k:req-syn25k.json log25k:req-log25k.json syn50k:req-synthetic-rich-50000.json log50k:req-loggi-rich-50000.json syn100k:req-synthetic-rich-100000.json log100k:req-loggi-rich-100000.json"}
mkdir -p "$OUT"
CSV=$OUT/results.csv
echo "case,engine,mode,required,unassigned,distance_m,wall_s,peak_rss_kb,valid" > "$CSV"

run() { # case request engine mode
  local c=$1 req=$2 eng=$3 mode=$4 bin tag=$1-$3-$4
  if [ "$eng" = old ]; then bin=$OLD_BIN; else bin=$NEW_BIN; fi
  if [ "$eng" = old ]; then
    RAYON_NUM_THREADS=1 /usr/bin/time -f "%e %M" -o "$OUT/$tag.time" taskset -c "$CPU" "$bin" replan "$req" "$OUT/$tag.json" 2> "$OUT/$tag.err"
  else
    env ROUTEFORGE_KERNEL="$mode" RAYON_NUM_THREADS=1 /usr/bin/time -f "%e %M" -o "$OUT/$tag.time" taskset -c "$CPU" "$bin" replan "$req" "$OUT/$tag.json" 2> "$OUT/$tag.err"
  fi
  local valid=error
  if [ -f "$OUT/$tag.json" ]; then
    valid=$(taskset -c "$CPU" "$OLD_BIN" validate-replan "$req" "$OUT/$tag.json" 2>&1 | head -c 40 | tr ',' ';')
  fi
  python3 - "$c" "$eng" "$mode" "$OUT/$tag.json" "$OUT/$tag.time" "$valid" >> "$CSV" <<'PY'
import json, os, sys
c, eng, mode, res, tm, valid = sys.argv[1:]
wall, rss = open(tm).read().split()[-2:]
if os.path.exists(res):
    r = json.load(open(res)); s = r["solution"]; req = len(r["residual_problem"]["required_job_ids"])
    print(f'{c},{eng},{mode},{req},{len(s["unassigned"])},{s["total_distance_m"]:.0f},{wall},{rss},{valid}')
else:
    print(f'{c},{eng},{mode},,,,{wall},{rss},{valid}')
PY
  tail -1 "$CSV"
}

for spec in $CASES; do
  c=${spec%%:*}; req=$REQUESTS/${spec#*:}
  run "$c" "$req" old engine
  run "$c" "$req" new hybrid
  run "$c" "$req" new 1
done
echo "results in $CSV"
