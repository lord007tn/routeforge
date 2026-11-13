//! Original exact planar nearest-neighbor index with linear storage.
//! Euclidean distances preserve the ordering of geometric arc lengths;
//! this is not an index for arbitrary directed road/time matrices.
use std::{cmp::Ordering, collections::BinaryHeap};

const NONE: usize = usize::MAX;
#[derive(Clone, Copy)]
struct Node {
    point: usize,
    left: usize,
    right: usize,
    low: [f64; 2],
    high: [f64; 2],
    min_index: usize,
}
#[derive(Clone, Copy, Debug)]
struct Candidate {
    distance: f64,
    index: usize,
}
impl PartialEq for Candidate {
    fn eq(&self, rhs: &Self) -> bool {
        self.cmp(rhs) == Ordering::Equal
    }
}
impl Eq for Candidate {}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}
impl Ord for Candidate {
    fn cmp(&self, rhs: &Self) -> Ordering {
        self.distance
            .total_cmp(&rhs.distance)
            .then_with(|| self.index.cmp(&rhs.index))
    }
}

pub struct KdTree<'a> {
    points: &'a [[f64; 2]],
    nodes: Vec<Node>,
    root: usize,
}
impl<'a> KdTree<'a> {
    /// Finite planar points only. Input is borrowed and never duplicated.
    pub fn new(points: &'a [[f64; 2]]) -> Option<Self> {
        if points.iter().flatten().any(|x| !x.is_finite()) {
            return None;
        }
        let mut ids: Vec<_> = (0..points.len()).collect();
        let mut nodes = Vec::with_capacity(points.len());
        let root = Self::build(points, &mut ids, &mut nodes);
        Some(Self {
            points,
            nodes,
            root,
        })
    }
    fn build(points: &[[f64; 2]], ids: &mut [usize], nodes: &mut Vec<Node>) -> usize {
        if ids.is_empty() {
            return NONE;
        }
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        let mut min_index = NONE;
        for &i in ids.iter() {
            for d in 0..2 {
                low[d] = low[d].min(points[i][d]);
                high[d] = high[d].max(points[i][d]);
            }
            min_index = min_index.min(i);
        }
        let axis = usize::from(high[1] - low[1] > high[0] - low[0]);
        let mid = ids.len() / 2;
        ids.select_nth_unstable_by(mid, |&a, &b| {
            points[a][axis]
                .total_cmp(&points[b][axis])
                .then_with(|| points[a][1 - axis].total_cmp(&points[b][1 - axis]))
                .then_with(|| a.cmp(&b))
        });
        let point = ids[mid];
        let index = nodes.len();
        nodes.push(Node {
            point,
            left: NONE,
            right: NONE,
            low,
            high,
            min_index,
        });
        let (left, pivot_right) = ids.split_at_mut(mid);
        let left = Self::build(points, left, nodes);
        let right = Self::build(points, &mut pivot_right[1..], nodes);
        nodes[index].left = left;
        nodes[index].right = right;
        index
    }
    pub fn nearest(&self, query: [f64; 2], exclude: Option<usize>, k: usize) -> Vec<usize> {
        self.nearest_with_visits(query, exclude, k).0
    }
    /// Exact deterministic distance/index ordering. Equal-distance subtrees are
    /// pruned only when their minimum ID cannot improve the current tie break.
    pub fn nearest_with_visits(
        &self,
        query: [f64; 2],
        exclude: Option<usize>,
        k: usize,
    ) -> (Vec<usize>, usize) {
        let k = k.min(
            self.points
                .len()
                .saturating_sub(usize::from(exclude.is_some_and(|i| i < self.points.len()))),
        );
        if k == 0 || query.iter().any(|x| !x.is_finite()) {
            return (vec![], 0);
        }
        let mut heap = BinaryHeap::with_capacity(k + 1);
        let mut visits = 0;
        self.search(self.root, query, exclude, k, &mut heap, &mut visits);
        let result = heap
            .into_sorted_vec()
            .into_iter()
            .map(|c| c.index)
            .collect();
        (result, visits)
    }
    fn search(
        &self,
        index: usize,
        query: [f64; 2],
        exclude: Option<usize>,
        k: usize,
        heap: &mut BinaryHeap<Candidate>,
        visits: &mut usize,
    ) {
        if index == NONE {
            return;
        }
        let n = self.nodes[index];
        let bound = Self::box_distance(query, n.low, n.high);
        if heap.len() == k
            && heap.peek().is_some_and(|worst| {
                bound > worst.distance || (bound == worst.distance && n.min_index >= worst.index)
            })
        {
            return;
        }
        *visits += 1;
        if exclude != Some(n.point) {
            let p = self.points[n.point];
            let dx = query[0] - p[0];
            let dy = query[1] - p[1];
            let candidate = Candidate {
                distance: dx.hypot(dy),
                index: n.point,
            };
            if heap.len() < k {
                heap.push(candidate);
            } else if heap.peek().is_some_and(|worst| candidate < *worst) {
                heap.pop();
                heap.push(candidate);
            }
        }
        let child_distance = |child: usize| {
            if child == NONE {
                f64::INFINITY
            } else {
                let c = self.nodes[child];
                Self::box_distance(query, c.low, c.high)
            }
        };
        let (first, second) = if child_distance(n.left) <= child_distance(n.right) {
            (n.left, n.right)
        } else {
            (n.right, n.left)
        };
        self.search(first, query, exclude, k, heap, visits);
        self.search(second, query, exclude, k, heap, visits);
    }
    fn box_distance(query: [f64; 2], low: [f64; 2], high: [f64; 2]) -> f64 {
        let gap = |d: usize| {
            if query[d] < low[d] {
                low[d] - query[d]
            } else if query[d] > high[d] {
                query[d] - high[d]
            } else {
                0.
            }
        };
        gap(0).hypot(gap(1))
    }
    /// Index allocation only; excludes borrowed points, caller output and the
    /// temporary linear ID vector used while constructing the balanced tree.
    #[allow(dead_code)] // Standalone diagnostic counter, not needed by search.
    pub fn index_storage_bytes(&self) -> usize {
        self.nodes.capacity() * std::mem::size_of::<Node>()
    }
}

/// A deletion-only nearest-neighbor index. Empty subtrees are skipped, so a
/// nearly completed giant tour does not repeatedly scan already visited jobs.
/// Four additional linear arrays avoid rebuilding the balanced spatial tree.
pub struct ActiveIndex<'a> {
    tree: KdTree<'a>,
    counts: Vec<usize>,
    parent: Vec<usize>,
    by_point: Vec<usize>,
    live: Vec<bool>,
}
impl<'a> ActiveIndex<'a> {
    pub fn new(points: &'a [[f64; 2]]) -> Option<Self> {
        let tree = KdTree::new(points)?;
        let n = points.len();
        let mut counts = vec![0; n];
        let mut parent = vec![NONE; n];
        let mut by_point = vec![NONE; n];
        for i in (0..n).rev() {
            let node = tree.nodes[i];
            let mut count = 1;
            for child in [node.left, node.right] {
                if child != NONE {
                    count += counts[child];
                    parent[child] = i;
                }
            }
            counts[i] = count;
            by_point[node.point] = i;
        }
        Some(Self {
            tree,
            counts,
            parent,
            by_point,
            live: vec![true; n],
        })
    }
    pub fn remove(&mut self, point: usize) -> bool {
        if point >= self.live.len() || !self.live[point] {
            return false;
        }
        self.live[point] = false;
        let mut node = self.by_point[point];
        while node != NONE {
            self.counts[node] -= 1;
            node = self.parent[node];
        }
        true
    }
    /// Takes the exact closest unused point; smallest point ID breaks distance
    /// ties. The input coordinates are borrowed, never an arc matrix.
    pub fn take_nearest(&mut self, query: [f64; 2]) -> Option<usize> {
        self.take_nearest_ranked(query, None, false)
    }
    /// Monotone benchmark rounding preserves bounding-box pruning. Reversed
    /// index ties can reproduce a preexisting full-scan tour exactly.
    pub fn take_nearest_ranked(
        &mut self,
        query: [f64; 2],
        rounding: Option<f64>,
        prefer_high: bool,
    ) -> Option<usize> {
        if query.iter().any(|v| !v.is_finite()) {
            return None;
        }
        if rounding.is_some_and(|r| !r.is_finite() || r <= 0.) {
            return None;
        }
        let mut best = None;
        self.find(self.tree.root, query, rounding, prefer_high, &mut best);
        let point = best?.index;
        self.remove(point);
        Some(point)
    }
    fn find(
        &self,
        index: usize,
        query: [f64; 2],
        rounding: Option<f64>,
        prefer_high: bool,
        best: &mut Option<Candidate>,
    ) {
        if index == NONE || self.counts[index] == 0 {
            return;
        }
        let ranked = |d: f64| rounding.map_or(d, |r| (d / r).round() * r);
        let node = self.tree.nodes[index];
        let bound = ranked(KdTree::box_distance(query, node.low, node.high));
        if best.is_some_and(|b| {
            bound > b.distance || (bound == b.distance && !prefer_high && node.min_index >= b.index)
        }) {
            return;
        }
        if self.live[node.point] {
            let p = self.tree.points[node.point];
            let candidate = Candidate {
                distance: ranked((query[0] - p[0]).hypot(query[1] - p[1])),
                index: node.point,
            };
            if best.is_none_or(|b| {
                candidate.distance < b.distance
                    || (candidate.distance == b.distance
                        && if prefer_high {
                            candidate.index > b.index
                        } else {
                            candidate.index < b.index
                        })
            }) {
                *best = Some(candidate);
            }
        }
        let lower = |child: usize| {
            if child == NONE || self.counts[child] == 0 {
                f64::INFINITY
            } else {
                let n = self.tree.nodes[child];
                KdTree::box_distance(query, n.low, n.high)
            }
        };
        let (a, b) = if lower(node.left) <= lower(node.right) {
            (node.left, node.right)
        } else {
            (node.right, node.left)
        };
        self.find(a, query, rounding, prefer_high, best);
        self.find(b, query, rounding, prefer_high, best);
    }
}

/// Uniform bucket grid over planar points for bounded neighbourhood scans.
/// A search that walks square rings outwards from a cell visits points in
/// roughly increasing distance without touching the rest of the plane.
pub struct Grid {
    low: [f64; 2],
    /// Cells per metre.
    scale: f64,
    nx: usize,
    ny: usize,
    /// Per cell, the offset of its first point in `items` (one extra at the end).
    start: Vec<u32>,
    items: Vec<u32>,
}
impl Grid {
    /// About `per_cell` points per cell on average. `None` for no points, a
    /// non-finite coordinate or more points than a `u32` can index.
    pub fn new(points: &[[f64; 2]], per_cell: usize) -> Option<Self> {
        if points.is_empty()
            || points.len() >= u32::MAX as usize
            || points.iter().flatten().any(|x| !x.is_finite())
        {
            return None;
        }
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for p in points {
            for d in 0..2 {
                low[d] = low[d].min(p[d]);
                high[d] = high[d].max(p[d]);
            }
        }
        let (w, h) = (high[0] - low[0], high[1] - low[1]);
        let cells = (points.len() / per_cell.max(1)).max(1) as f64;
        // Square cells; a degenerate extent (a line or one point) keeps one row.
        let side = if w > 0. && h > 0. {
            (w * h / cells).sqrt()
        } else {
            w.max(h) / cells
        };
        let (nx, ny, scale) = if side > 0. && side.is_finite() {
            let limit = (4 * points.len()).max(16) as f64;
            let mut side = side;
            // A thin extent would otherwise need more columns than points.
            while ((w / side).floor() + 1.) * ((h / side).floor() + 1.) > limit {
                side *= 2.;
            }
            (
                (w / side).floor() as usize + 1,
                (h / side).floor() as usize + 1,
                1. / side,
            )
        } else {
            (1, 1, 0.)
        };
        let mut grid = Self {
            low,
            scale,
            nx,
            ny,
            start: vec![0; nx * ny + 1],
            items: vec![0; points.len()],
        };
        for p in points {
            let (x, y) = grid.cell(*p);
            grid.start[y * nx + x + 1] += 1;
        }
        for c in 0..nx * ny {
            grid.start[c + 1] += grid.start[c];
        }
        let mut next = grid.start.clone();
        for (i, p) in points.iter().enumerate() {
            let (x, y) = grid.cell(*p);
            let slot = &mut next[y * nx + x];
            grid.items[*slot as usize] = i as u32;
            *slot += 1;
        }
        Some(grid)
    }
    /// The cell holding `point`, clamped to the grid for outside queries.
    pub fn cell(&self, point: [f64; 2]) -> (usize, usize) {
        let index = |d: usize, n: usize| {
            let x = ((point[d] - self.low[d]) * self.scale).floor();
            if x.is_nan() || x <= 0. {
                0
            } else {
                (x as usize).min(n - 1)
            }
        };
        (index(0, self.nx), index(1, self.ny))
    }
    /// Side of a cell in metres (zero when every point is the same).
    pub fn side(&self) -> f64 {
        if self.scale > 0. { 1. / self.scale } else { 0. }
    }
    /// Number of cells; cell indices are below it.
    pub fn cells(&self) -> usize {
        self.nx * self.ny
    }
    /// Index of the cell holding `point` (clamped as in `cell`).
    pub fn index(&self, point: [f64; 2]) -> usize {
        let (x, y) = self.cell(point);
        y * self.nx + x
    }
    /// Calls `visit` with every run of consecutive cell indices of the square
    /// ring `radius` cells away from `cell`. Returns false once the ring lies
    /// wholly outside the grid: the smaller rings have then covered it all.
    pub fn ring_cells(
        &self,
        cell: (usize, usize),
        radius: usize,
        mut visit: impl FnMut(std::ops::Range<usize>),
    ) -> bool {
        let (cx, cy) = (cell.0 as isize, cell.1 as isize);
        let r = radius as isize;
        let (nx, ny) = (self.nx as isize, self.ny as isize);
        if cx - r < 0 && cy - r < 0 && cx + r >= nx && cy + r >= ny {
            return false;
        }
        let mut row = |y: isize, from: isize, to: isize| {
            if y < 0 || y >= ny {
                return;
            }
            let (from, to) = (from.max(0), to.min(nx - 1));
            if from <= to {
                visit((y * nx + from) as usize..(y * nx + to) as usize + 1);
            }
        };
        if r == 0 {
            row(cy, cx, cx);
            return true;
        }
        row(cy - r, cx - r, cx + r);
        row(cy + r, cx - r, cx + r);
        for y in cy - r + 1..cy + r {
            row(y, cx - r, cx - r);
            row(y, cx + r, cx + r);
        }
        true
    }
    /// As `ring_cells`, for every point in those cells.
    pub fn ring(&self, cell: (usize, usize), radius: usize, mut visit: impl FnMut(u32)) -> bool {
        self.ring_cells(cell, radius, |cells| {
            let lo = self.start[cells.start] as usize;
            let hi = self.start[cells.end] as usize;
            for &i in &self.items[lo..hi] {
                visit(i);
            }
        })
    }
}
