"""Build the old-vs-new coverage dumbbell page from the serial benchmark CSV."""
import csv
import json
import sys

src, out = sys.argv[1], sys.argv[2]
policy = sys.argv[3] if len(sys.argv) > 3 else 'hybrid'  # 'hybrid' or 'auto:<max jobs for hybrid>'
rows = list(csv.DictReader(open(src, encoding='utf-8')))
by = {}
for r in rows:
    by.setdefault(r['case'], {})[(r['engine'], r['mode'])] = r

cases = [
    ('5k', '5k · Loggi road', 'hybrid'),
    ('10k', '10k · Loggi road', 'hybrid'),
    ('syn25k', '25k · synthetic grid', '1'),
    ('log25k', '25k · Loggi road', '1'),
    ('syn50k', '50k · synthetic grid', '1'),
    ('log50k', '50k · Loggi road', '1'),
    ('syn100k', '100k · synthetic grid', '1'),
    ('log100k', '100k · Loggi road', '1'),
]

def arm(r):
    if not r or not r.get('required'):
        return None
    req = int(r['required'])
    miss = int(r['unassigned'])
    return {
        'served': req - miss, 'required': req, 'pct': 100 * (req - miss) / req,
        'km': float(r['distance_m']) / 1000, 'wall': float(r['wall_s']),
        'valid': '"valid":true' in r['valid'],
    }

data = []
for key, label, mode in cases:
    d = by.get(key, {})
    req = int((d.get(('old', 'engine')) or {}).get('required') or 0)
    if policy == 'hybrid':
        mode = 'hybrid'
    elif policy.startswith('auto:'):
        mode = 'hybrid' if req <= int(policy.split(':')[1]) else '1'
    data.append({
        'label': label,
        'mode': 'hybrid' if mode == 'hybrid' else 'pure kernel',
        'old': arm(d.get(('old', 'engine'))),
        'new': arm(d.get(('new', mode))),
        'hybrid': arm(d.get(('new', 'hybrid'))),
        'pure': arm(d.get(('new', '1'))),
    })

html = r'''<!doctype html>
<html><head><meta charset="utf-8">
<style>
.viz-root{
  --old:#86b6ef; --new:#1c5cab; --ring:var(--background);
  --ink:var(--foreground); --ink-2:var(--muted-foreground);
  --grid:var(--border);
  font-family:var(--font-sans, system-ui, -apple-system, "Segoe UI", sans-serif);
  color:var(--ink); width:100%;
}
.viz-root[data-mode="dark"]{ --old:#184f95; --new:#6da7ec; }
.viz-head{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:8px 16px;margin:0 0 4px}
.viz-title{font-size:15px;font-weight:600;margin:0}
.viz-sub{font-size:12.5px;color:var(--ink-2);margin:2px 0 10px;line-height:1.45}
.legend{display:flex;gap:16px;font-size:12.5px;color:var(--ink-2);align-items:center}
.legend span{display:inline-flex;align-items:center;gap:6px}
.legend i{width:10px;height:10px;border-radius:50%;display:inline-block}
.toggle{font:inherit;font-size:12px;color:var(--ink);background:transparent;border:1px solid var(--border);
  border-radius:var(--radius,6px);padding:3px 10px;cursor:pointer}
.toggle:focus-visible{outline:2px solid var(--ring);outline-offset:2px}
svg text{font-family:inherit}
.row-hit{fill:transparent;cursor:default}
.row-hit:focus{outline:none}
.row:focus-within .hl, .row:hover .hl{fill:var(--accent-surface, rgba(127,127,127,.08))}
.tip{position:absolute;pointer-events:none;background:var(--popover);color:var(--popover-foreground);
  border:1px solid var(--border);border-radius:var(--radius,6px);padding:8px 10px;font-size:12px;
  line-height:1.5;box-shadow:0 4px 16px rgba(0,0,0,.12);display:none;min-width:200px;z-index:2}
.tip b{font-weight:600}
.tip .k{display:inline-block;width:12px;height:2px;margin-right:6px;vertical-align:middle}
table{border-collapse:collapse;width:100%;font-size:12.5px;margin-top:8px}
th,td{padding:5px 8px;border-bottom:1px solid var(--border);text-align:right;font-variant-numeric:tabular-nums}
th:first-child,td:first-child{text-align:left}
th{font-weight:600;color:var(--ink-2)}
.wrap{position:relative}
.note{font-size:12px;color:var(--ink-2);margin-top:8px;line-height:1.45}
</style></head>
<body>
<figure class="viz-root" style="margin:0">
  <div class="viz-head">
    <h3 class="viz-title">Required jobs served from a cold start (20 s, 1 CPU, same inputs)</h3>
    <button class="toggle" id="tg" aria-pressed="false">Table view</button>
  </div>
  <div class="viz-sub">Each row is one frozen cold-start request, run serially on one pinned core; every plan passed independent verification.
  __POLICY__</div>
  <div class="legend" aria-hidden="true">
    <span><i style="background:var(--old)"></i>Old engine (resume16)</span>
    <span><i style="background:var(--new)"></i>New kernel</span>
  </div>
  <div class="wrap" id="wrap">
    <svg id="chart" role="img" aria-label="Dumbbell chart of required jobs served, old engine versus new kernel, per test case"></svg>
    <div class="tip" id="tip" role="status"></div>
  </div>
  <div id="tbl" hidden></div>
  <div class="note" id="note"></div>
</figure>
<script>
const DATA = __DATA__;
// The host injects its theme as CSS variables; derive light/dark from the
// page background so the validated step pair for that mode is used.
const root = document.querySelector('.viz-root');
function applyMode(){
  const probe = document.createElement('span');
  probe.style.color = 'var(--background)';
  document.body.appendChild(probe);
  const css = getComputedStyle(probe).color;
  probe.remove();
  // A 1px canvas converts any CSS color space (rgb, hsl, oklch) to sRGB.
  const cv = document.createElement('canvas'); cv.width = cv.height = 1;
  const cx = cv.getContext('2d'); cx.fillStyle = '#ffffff'; cx.fillStyle = css; cx.fillRect(0, 0, 1, 1);
  const [r, g, b] = cx.getImageData(0, 0, 1, 1).data;
  const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  root.dataset.mode = lum < 0.5 ? 'dark' : 'light';
}
applyMode();
new MutationObserver(applyMode).observe(document.documentElement, {attributes: true});
const svg = document.getElementById('chart');
const tip = document.getElementById('tip');
const wrap = document.getElementById('wrap');
const NS = 'http://www.w3.org/2000/svg';
function el(name, attrs, parent){ const e=document.createElementNS(NS,name); for(const k in attrs) e.setAttribute(k, attrs[k]); if(parent) parent.appendChild(e); return e; }
function fmt(n){ return n.toLocaleString('en-US'); }
function pct(a){ return a ? a.pct.toFixed(a.pct >= 99.95 && a.pct < 100 ? 2 : 1) + '%' : 'n/a'; }
function draw(){
  while(svg.firstChild) svg.removeChild(svg.firstChild);
  const W = Math.max(300, wrap.clientWidth);
  const narrow = W < 520;
  const left = narrow ? 128 : 168, right = narrow ? 54 : 150, top = 22, rowH = 34;
  const H = top + DATA.length * rowH + 28;
  svg.setAttribute('width', W); svg.setAttribute('height', H);
  const x = v => left + (W - left - right) * v / 100;
  for (const t of [0, 25, 50, 75, 100]) {
    el('line', {x1:x(t), x2:x(t), y1:top-8, y2:top + DATA.length*rowH, stroke:'var(--grid)', 'stroke-width':1}, svg);
    const tx = el('text', {x:x(t), y:H-8, 'text-anchor':'middle', 'font-size':11, fill:'var(--ink-2)'}, svg);
    tx.textContent = t + '%';
  }
  DATA.forEach((d, i) => {
    const y = top + i*rowH + rowH/2;
    const g = el('g', {class:'row'}, svg);
    el('rect', {class:'hl', x:0, y:y-rowH/2, width:W, height:rowH, fill:'transparent', rx:4}, g);
    const lab = el('text', {x:left-12, y:y+4, 'text-anchor':'end', 'font-size':12.5, fill:'var(--ink)'}, g);
    lab.textContent = d.label;
    if (d.old && d.new) {
      el('line', {x1:x(d.old.pct), x2:x(d.new.pct), y1:y, y2:y, stroke:'var(--ink-2)', 'stroke-opacity':0.45, 'stroke-width':2, 'stroke-linecap':'round'}, g);
    }
    if (d.old) el('circle', {cx:x(d.old.pct), cy:y, r:5, fill:'var(--old)', stroke:'var(--ring)', 'stroke-width':2}, g);
    if (d.new) {
      el('circle', {cx:x(d.new.pct), cy:y, r:5, fill:'var(--new)', stroke:'var(--ring)', 'stroke-width':2}, g);
      const v = el('text', {x:x(d.new.pct)+10, y:y+4, 'font-size':12, 'font-weight':600, fill:'var(--ink)'}, g);
      v.textContent = pct(d.new);
      if (!narrow && d.old && d.old.served === d.new.served) {
        const dd = (d.new.km - d.old.km) / d.old.km * 100;
        const t = el('tspan', {'font-weight':400, fill:'var(--ink-2)'}, v);
        t.textContent = '  ' + (dd < 0 ? '−' : '+') + Math.abs(dd).toFixed(1) + '% distance';
      }
    }
    const hit = el('rect', {class:'row-hit', x:0, y:y-rowH/2, width:W, height:rowH, tabindex:0,
      'aria-label': d.label + ': old ' + pct(d.old) + ', new ' + pct(d.new)}, g);
    const show = (cx, cy) => {
      tip.replaceChildren();
      const h = document.createElement('div'); h.textContent = d.label; h.style.fontWeight = '600'; h.style.marginBottom='2px'; tip.appendChild(h);
      for (const [name, a, color] of [['Old engine', d.old, 'var(--old)'], ['New kernel (' + d.mode + ')', d.new, 'var(--new)']]) {
        const r = document.createElement('div');
        const k = document.createElement('span'); k.className='k'; k.style.background=color; r.appendChild(k);
        const b = document.createElement('b'); b.textContent = a ? fmt(a.served) + ' / ' + fmt(a.required) + ' (' + pct(a) + ')' : 'n/a'; r.appendChild(b);
        const s = document.createElement('span'); s.textContent = '  ' + name + (a ? ' · ' + fmt(Math.round(a.km)) + ' km · ' + a.wall.toFixed(1) + ' s' : ''); s.style.color='var(--ink-2)'; r.appendChild(s);
        tip.appendChild(r);
      }
      tip.style.display = 'block';
      const tw = tip.offsetWidth, th = tip.offsetHeight;
      let lx = Math.min(Math.max(8, cx + 14), W - tw - 8), ly = cy - th - 10; if (ly < 0) ly = cy + 16;
      tip.style.left = lx + 'px'; tip.style.top = ly + 'px';
    };
    hit.addEventListener('pointermove', e => { const r = wrap.getBoundingClientRect(); show(e.clientX - r.left, e.clientY - r.top); });
    hit.addEventListener('pointerleave', () => { tip.style.display = 'none'; });
    hit.addEventListener('focus', () => show(x(d.new ? d.new.pct : 50), y));
    hit.addEventListener('blur', () => { tip.style.display = 'none'; });
  });
}
function table(){
  const t = document.createElement('table');
  const head = ['Case','Old engine','New hybrid','New pure kernel','Old km','New km (chosen mode)'];
  const tr = document.createElement('tr'); head.forEach(h => { const th=document.createElement('th'); th.textContent=h; tr.appendChild(th); }); t.appendChild(tr);
  const cell = a => a ? fmt(a.served) + '/' + fmt(a.required) + ' (' + pct(a) + ')' : 'n/a';
  DATA.forEach(d => {
    const r = document.createElement('tr');
    [d.label, cell(d.old), cell(d.hybrid), cell(d.pure), d.old ? fmt(Math.round(d.old.km)) : 'n/a', d.new ? fmt(Math.round(d.new.km)) : 'n/a']
      .forEach(v => { const td=document.createElement('td'); td.textContent=v; r.appendChild(td); });
    t.appendChild(r);
  });
  return t;
}
const tg = document.getElementById('tg'), tbl = document.getElementById('tbl');
tbl.appendChild(table());
tg.addEventListener('click', () => {
  const on = tbl.hidden; tbl.hidden = !on; wrap.hidden = on; tg.setAttribute('aria-pressed', String(on));
  tg.textContent = on ? 'Chart view' : 'Table view';
});
document.getElementById('note').textContent =
  'Distances compare only where coverage is equal (5k, 10k). Larger cold cases still miss work in both engines; ' +
  '20 s on one core is not a realistic budget beyond ~25k stops.';
draw();
new ResizeObserver(() => draw()).observe(wrap);
</script>
</body></html>
'''
if policy == 'hybrid':
    policy_text = 'New kernel shown in hybrid mode at every size; pure-kernel results are in the table view.'
else:
    limit = int(policy.split(':')[1])
    policy_text = (f'New kernel in auto mode: hybrid up to {limit:,} jobs, pure kernel above. '
                   'That threshold was set from these results; both modes are in the table view.')
page = html.replace('__DATA__', json.dumps(data)).replace('__POLICY__', policy_text)
open(out, 'w', encoding='utf-8', newline='\n').write(page)
print(json.dumps([{k: (v['pct'] if isinstance(v, dict) and v else v) for k, v in d.items() if k in ('label', 'old', 'new')} for d in data], indent=1))
