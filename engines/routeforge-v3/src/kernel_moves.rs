//! Search moves of the fleet kernel that are not enabled by default.
//!
//! None of them has a matched benchmark yet, so each runs only when
//! `ROUTEFORGE_TRIALS` names it. Every move changes whole jobs, is kept only
//! after the kernel's full replay of each affected route, and is undone
//! otherwise; published plans still pass the independent verifier.

use super::*;

/// The routes a step changed, as they were before it: vehicle, stops, cost.
pub(super) type Touched = Vec<(usize, Vec<Stop>, f64)>;

/// Longest distance in stops a chain moves within its route.
const CHAIN_WITHIN: usize = 64;
/// Longest chain of consecutive stops moved as one.
const CHAIN: usize = 3;
/// Neighbours a job tries to change places with.
const EXCHANGES: usize = 5;
/// Vehicles whose insertion costs count towards a job's regret.
const REGRET: usize = 3;

/// Steps under trial, named in a comma-separated `ROUTEFORGE_TRIALS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Trials {
    /// `chain`: chains of up to three stops between routes, and moves of up
    /// to 64 stops within one.
    pub chain: bool,
    /// `pairs`: relocate and exchange the jobs local search leaves out.
    pub pairs: bool,
    /// `regret`: recreate by regret, chosen by its yield per second.
    pub regret: bool,
    /// `anneal`: calibrated starting temperature, reheat after a stall.
    pub anneal: bool,
    /// `routes`: close sparse routes and split long ones.
    pub routes: bool,
    /// `order`: a replan also pays for changed successors.
    pub order: bool,
    /// `pool`: combine the routes of several workers.
    pub pool: bool,
}

impl Trials {
    pub(in super::super) fn current() -> Self {
        std::env::var("ROUTEFORGE_TRIALS").map_or_else(|_| Self::default(), |x| Self::parse(&x))
    }
    /// Unknown names are reported, so that a misspelt trial is not measured
    /// as one without effect.
    fn parse(names: &str) -> Self {
        let mut out = Self::default();
        for name in names.split(',').map(str::trim).filter(|x| !x.is_empty()) {
            match name {
                "chain" => out.chain = true,
                "pairs" => out.pairs = true,
                "regret" => out.regret = true,
                "anneal" => out.anneal = true,
                "routes" => out.routes = true,
                "order" => out.order = true,
                "pool" => out.pool = true,
                _ => eprintln!("ROUTEFORGE_TRIALS: unknown trial {name:?} ignored"),
            }
        }
        out
    }
}

/// A run of single-stop jobs as the function of its arrival time `t`:
/// feasible up to `latest`, left at `max(t + duration, ready)`. Two runs join
/// in constant time. A stop with several windows counts as open from its
/// first to its last, so a segment never rejects a feasible run; the replay
/// decides.
#[derive(Clone, Copy, Debug)]
struct Segment {
    first: usize,
    last: usize,
    duration: f64,
    ready: f64,
    latest: f64,
    distance: f64,
}

impl Ctx<'_> {
    fn segment(&self, job: u32) -> Segment {
        let a = &self.jobs[job as usize].acts[0];
        let open = a.windows.first().map_or(0., |w| w.0);
        Segment {
            first: a.loc,
            last: a.loc,
            duration: a.service,
            ready: open + a.service,
            latest: a.windows.last().map_or(f64::NEG_INFINITY, |w| w.1),
            distance: 0.,
        }
    }
    fn join(&self, a: Segment, b: Segment) -> Option<Segment> {
        let travel = self.tlb(a.last, b.first);
        (a.ready + travel <= b.latest + EPS).then(|| Segment {
            first: a.first,
            last: b.last,
            duration: a.duration + travel + b.duration,
            ready: (a.ready + travel + b.duration).max(b.ready),
            latest: a.latest.min(b.latest - travel - a.duration),
            distance: a.distance + self.dist(a.last, b.first) + b.distance,
        })
    }
    /// `stretch` for a segment: the distance from node `from` through it to
    /// node `to` when both are still reached in time.
    fn reach(&self, c: &Cache, from: usize, s: Segment, to: usize) -> Option<f64> {
        let arrival = c.dep[from] + self.tlb(c.loc[from], s.first);
        let leave = (arrival + s.duration).max(s.ready);
        (arrival <= s.latest + EPS && leave + self.tlb(s.last, c.loc[to]) <= c.latest[to] + EPS)
            .then(|| self.dist(c.loc[from], s.first) + s.distance + self.dist(s.last, c.loc[to]))
    }
}

/// Simulated-annealing temperatures over the search budget.
pub(super) struct Cooling {
    start: f64,
    end: f64,
    adaptive: bool,
    uphill: Vec<f64>,
    /// Budget share and schedule level (0 start, 1 end) the cooling last
    /// restarted from.
    from: (f64, f64),
    last_best: f64,
    reheats: usize,
}

impl Cooling {
    const SAMPLES: usize = 101;
    pub(super) fn new(start: f64, end: f64, adaptive: bool) -> Self {
        Self {
            start,
            end,
            adaptive,
            uphill: Vec::new(),
            from: (0., 0.),
            last_best: 0.,
            reheats: 0,
        }
    }
    fn level(&self, progress: f64) -> f64 {
        let (at, level) = self.from;
        level + (progress.min(1.) - at) * (1. - level) / (1. - at)
    }
    pub(super) fn temperature(&self, progress: f64) -> f64 {
        self.start * (self.end / self.start).powf(self.level(progress))
    }
    /// A step changed the cost by `delta` at equal coverage. The first uphill
    /// steps set the starting temperature, at which their median is accepted
    /// one time in four.
    pub(super) fn observe(&mut self, delta: f64) {
        if self.adaptive && delta > 1e-7 && self.uphill.len() < Self::SAMPLES {
            self.uphill.push(delta);
            if self.uphill.len() == Self::SAMPLES {
                self.uphill.sort_by(f64::total_cmp);
                self.start = (self.uphill[Self::SAMPLES / 2] / 4f64.ln()).max(self.end);
            }
        }
    }
    pub(super) fn improved(&mut self, progress: f64) {
        self.last_best = progress;
    }
    /// After a tenth of the budget without a better plan, up to three times,
    /// go back up the schedule; the caller continues from its best plan.
    pub(super) fn reheat(&mut self, progress: f64) -> bool {
        if !self.adaptive || self.reheats >= 3 || progress >= 0.8 || progress - self.last_best < 0.1
        {
            return false;
        }
        self.reheats += 1;
        self.from = (progress, (self.level(progress) - 0.3).max(0.));
        self.last_best = progress;
        true
    }
}

/// Choice between recreate orders by what each gained per second, kept apart
/// for coverage and for cost at equal coverage.
#[derive(Default)]
pub(super) struct Arms {
    gain: [[f64; 2]; 2],
    seconds: [[f64; 2]; 2],
    pulls: [[usize; 2]; 2],
}

impl Arms {
    /// 0: the usual orders, 1: regret. A tenth of the choices explores.
    pub(super) fn choose(&self, missing: bool, random: u64) -> usize {
        let m = usize::from(missing);
        if let Some(arm) = (0..2).find(|&a| self.pulls[m][a] < 20) {
            return arm;
        }
        if random % 10 == 0 {
            return (random / 10 % 2) as usize;
        }
        let rate = |a: usize| self.gain[m][a] / self.seconds[m][a].max(1e-9);
        usize::from(rate(1) > rate(0))
    }
    pub(super) fn record(&mut self, missing: bool, arm: usize, gain: f64, seconds: f64) {
        let m = usize::from(missing);
        self.pulls[m][arm] += 1;
        self.gain[m][arm] = 0.995 * self.gain[m][arm] + gain;
        self.seconds[m][arm] = 0.995 * self.seconds[m][arm] + seconds;
    }
}

impl Search<'_> {
    /// Restore every route in `touched` and the owners of its jobs.
    pub(super) fn rollback(&mut self, touched: &Touched) {
        for (v, stops, _) in touched {
            for s in &self.plan.routes[*v] {
                self.plan.owner[s.job as usize] = NONE;
            }
            self.plan.routes[*v].clone_from(stops);
        }
        for (v, stops, cost) in touched {
            for s in stops {
                self.plan.owner[s.job as usize] = *v as u32;
            }
            let ok = self.refresh(*v);
            debug_assert!(ok);
            self.plan.costs[*v] = *cost;
        }
    }

    pub(super) fn touch(&self, v: usize, touched: &mut Touched) {
        if !touched.iter().any(|t| t.0 == v) {
            touched.push((v, self.plan.routes[v].clone(), self.plan.costs[v]));
        }
    }

    /// Run `step`, which records the routes it changes, and keep it only if
    /// every job of those routes is still served at a lower total cost.
    fn attempt(
        &mut self,
        touched: &mut Touched,
        step: impl FnOnce(&mut Self, &mut Touched) -> bool,
    ) -> bool {
        let mut mine = Touched::new();
        let done = step(self, &mut mine);
        let delta: f64 = mine
            .iter()
            .map(|(v, _, old)| self.plan.costs[*v] - old)
            .sum();
        let kept = done
            && delta < -1e-7
            && mine
                .iter()
                .flat_map(|(_, stops, _)| stops)
                .all(|s| self.plan.owner[s.job as usize] != NONE);
        if !kept {
            self.rollback(&mine);
            return false;
        }
        for t in mine {
            if !touched.iter().any(|x| x.0 == t.0) {
                touched.push(t);
            }
        }
        true
    }

    fn take(&mut self, j: usize, touched: &mut Touched) {
        self.touch(self.plan.owner[j] as usize, touched);
        self.remove(j);
    }

    fn put(&mut self, j: usize, vehicles: &[usize], touched: &mut Touched) -> bool {
        let Some((v, _)) = self.best_insertion(j, vehicles, 2) else {
            return false;
        };
        self.touch(v, touched);
        self.apply_best(j, v);
        self.plan.owner[j] == v as u32
    }

    /// Whether `j` may change places as a whole: on a searched route, not
    /// committed, not half of a synchronized transfer.
    fn free(&self, j: usize) -> bool {
        self.movable(j) && self.partner[j].is_none()
    }

    /// The best improving move of the chain of up to three stops that starts
    /// at `u`, forwards or reversed, next to one of `u`'s neighbours: on
    /// another route, or up to `CHAIN_WITHIN` stops away on its own.
    pub(super) fn best_chain(&mut self, u: usize) -> Option<(f64, Move)> {
        let a = self.plan.owner[u];
        if a == NONE || self.plan.opaque[a as usize] {
            return None;
        }
        let a = a as usize;
        if self.near[u].is_none() {
            self.near[u] = Some(self.proximity_list(u));
        }
        let near = self.near[u].as_deref()?;
        let (ctx, plan) = (&self.ctx, &self.plan);
        let (va, ca, route) = (&ctx.vehs[a], &plan.caches[a], &plan.routes[a]);
        let (na, ka) = (route.len(), plan.pos[u] as usize + 1);
        if ka <= va.locked.len() {
            return None;
        }
        let eligible =
            |j: usize, v: usize| self.uniform || ctx.eligible[j].binary_search(&v).is_ok();
        let mut best: Option<(f64, Move)> = None;
        let mut keep = |delta: f64, mv: Move| {
            if delta < -1e-7 && best.is_none_or(|(d, _)| delta < d) {
                best = Some((delta, mv));
            }
        };
        // Stops between the chain and a target before it, by first node.
        let mut earlier: Vec<Segment> = Vec::new();
        if plan.plain_route[a] {
            let lowest = (va.locked.len() + 1).max(ka.saturating_sub(CHAIN_WITHIN));
            for k in (lowest..ka).rev() {
                let s = ctx.segment(route[k - 1].job);
                let Some(s) = earlier.last().map_or(Some(s), |&rest| ctx.join(s, rest)) else {
                    break;
                };
                earlier.push(s);
            }
        }
        let (mut chain, mut turned): (Option<Segment>, Option<Segment>) = (None, None);
        let mut load = [0f64; MAXD];
        for len in 1..=CHAIN {
            let end = ka + len - 1;
            if end > na || !self.ls_job[route[end - 1].job as usize] {
                break;
            }
            let job = route[end - 1].job;
            let s = ctx.segment(job);
            chain = if len == 1 {
                Some(s)
            } else {
                chain.and_then(|c| ctx.join(c, s))
            };
            turned = if len == 1 {
                None
            } else {
                turned
                    .or(Some(ctx.segment(u as u32)))
                    .and_then(|c| ctx.join(s, c))
            };
            for (d, q) in load.iter_mut().enumerate().take(ctx.dims) {
                *q += ctx.jobs[job as usize].initial[d];
            }
            let mut later: Vec<Segment> = Vec::new();
            if plan.plain_route[a] {
                for k in end + 1..=na.min(end + CHAIN_WITHIN) {
                    let s = ctx.segment(route[k - 1].job);
                    let Some(s) = later.last().map_or(Some(s), |&rest| ctx.join(rest, s)) else {
                        break;
                    };
                    later.push(s);
                }
            }
            // Node `ka - 1` connects to node `end + 1` without the chain.
            let closes = ca.dep[ka - 1] + ctx.tlb(ca.loc[ka - 1], ca.loc[end + 1])
                <= ca.latest[end + 1] + EPS;
            let out =
                ctx.dist(ca.loc[ka - 1], ca.loc[end + 1]) - (ca.cum_d[end + 1] - ca.cum_d[ka - 1]);
            for &w in near {
                let w = w as usize;
                let b = plan.owner[w];
                if b == NONE || !self.ls_job[w] || plan.opaque[b as usize] {
                    continue;
                }
                let b = b as usize;
                let kw = plan.pos[w] as usize + 1;
                for after in [false, true] {
                    // The chain goes between nodes `k` and `k + 1`.
                    let k = if after { kw } else { kw - 1 };
                    for (reversed, s) in [(false, chain), (true, turned)] {
                        let Some(s) = s else { continue };
                        let mv = Move::Chain {
                            u,
                            w,
                            len,
                            after,
                            reversed,
                        };
                        if b == a {
                            if !plan.plain_route[a] || k < va.locked.len() {
                                continue;
                            }
                            let (from, to, whole) = if k + 1 < ka {
                                let Some(&rest) = earlier.get(ka - 1 - (k + 1)) else {
                                    continue;
                                };
                                (k, end + 1, ctx.join(s, rest))
                            } else if k > end {
                                let Some(&rest) = later.get(k - end - 1) else {
                                    continue;
                                };
                                (ka - 1, k + 1, ctx.join(rest, s))
                            } else {
                                continue;
                            };
                            let Some(d) = whole.and_then(|x| ctx.reach(ca, from, x, to)) else {
                                continue;
                            };
                            let delta = d - (ca.cum_d[to] - ca.cum_d[from]);
                            if ca.dist + delta <= va.max_dist + EPS {
                                keep(delta * va.rates.per_distance_m, mv);
                            }
                            continue;
                        }
                        let (vb, cb) = (&ctx.vehs[b], &plan.caches[b]);
                        if !closes
                            || k < vb.locked.len()
                            || plan.routes[b].len() + len > vb.max_stops
                            || (0..ctx.dims).any(|d| cb.peak[k][d] + load[d] > vb.cap[d] + EPS)
                            || !route[ka - 1..end]
                                .iter()
                                .all(|s| eligible(s.job as usize, b))
                        {
                            continue;
                        }
                        let Some(d) = ctx.reach(cb, k, s, k + 1) else {
                            continue;
                        };
                        let add = d - cb.edge_d[k];
                        if ca.dist + out > va.max_dist + EPS || cb.dist + add > vb.max_dist + EPS {
                            continue;
                        }
                        let closed = if na == len && va.locked.is_empty() {
                            va.rates.per_vehicle
                        } else {
                            0.
                        };
                        keep(
                            out * va.rates.per_distance_m + add * vb.rates.per_distance_m - closed,
                            mv,
                        );
                    }
                }
            }
        }
        best
    }

    /// `apply_move` for a chain.
    pub(super) fn apply_chain(&mut self, mv: Move, touched: &mut Touched) -> bool {
        let Move::Chain {
            u,
            w,
            len,
            after,
            reversed,
        } = mv
        else {
            return false;
        };
        let (a, b) = (self.plan.owner[u] as usize, self.plan.owner[w] as usize);
        let (pu, pw) = (self.plan.pos[u] as usize, self.plan.pos[w] as usize);
        let kept = self.attempt(touched, |s, mine| {
            s.touch(a, mine);
            s.touch(b, mine);
            let mut chain: Vec<Stop> = s.plan.routes[a].drain(pu..pu + len).collect();
            if reversed {
                chain.reverse();
            }
            let shift = if a == b && pw > pu { len } else { 0 };
            let at = pw - shift + usize::from(after);
            for x in &chain {
                s.plan.owner[x.job as usize] = b as u32;
            }
            s.plan.routes[b].splice(at..at, chain);
            s.refresh(a) && (a == b || s.refresh(b))
        });
        if kept {
            self.ls_moves += 1;
        } else {
            self.ls_reverts += 1;
        }
        kept
    }

    /// Relocate each job of `seeds` that local search does not move, with all
    /// its activities, to its best replayed place; failing that, let it change
    /// places with a near job of another route.
    pub(super) fn polish_whole(
        &mut self,
        seeds: &[usize],
        touched: &mut Touched,
        deadline: Instant,
    ) -> bool {
        let mut moved = false;
        for &u in seeds {
            if Instant::now() >= deadline {
                break;
            }
            if !self.free(u) || (self.ls && self.ls_job[u]) {
                continue;
            }
            let vehicles = self.ctx.eligible[u].clone();
            if self.attempt(touched, |s, mine| {
                s.take(u, mine);
                s.put(u, &vehicles, mine)
            }) {
                moved = true;
                continue;
            }
            if self.near[u].is_none() {
                self.near[u] = Some(self.proximity_list(u));
            }
            let near: Vec<usize> = self.near[u]
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(|&w| w as usize)
                .filter(|&w| {
                    self.free(w)
                        && self.plan.owner[w] != self.plan.owner[u]
                        && self.ctx.eligible[u].contains(&(self.plan.owner[w] as usize))
                        && self.ctx.eligible[w].contains(&(self.plan.owner[u] as usize))
                })
                .take(EXCHANGES)
                .collect();
            for w in near {
                if Instant::now() >= deadline {
                    break;
                }
                let (a, b) = (self.plan.owner[u] as usize, self.plan.owner[w] as usize);
                if self.attempt(touched, |s, mine| {
                    s.take(u, mine);
                    // Replaying a shortened road route can release more jobs.
                    if s.plan.owner[w] == NONE {
                        return false;
                    }
                    s.take(w, mine);
                    s.put(u, &[b], mine) && s.put(w, &[a], mine)
                }) {
                    moved = true;
                    break;
                }
            }
        }
        moved
    }

    /// `polish_whole` over every assigned job until nothing moves.
    pub(super) fn polish_whole_all(&mut self, deadline: Instant) {
        for _ in 0..4 {
            let mut seeds: Vec<usize> = (0..self.ctx.jobs.len()).collect();
            self.shuffle(&mut seeds);
            if !self.polish_whole(&seeds, &mut Touched::new(), deadline) {
                return;
            }
        }
    }

    /// Insert `bank` by regret. Protected jobs go first, then jobs with the
    /// fewest vehicles (counted up to `REGRET`), then the one that loses most
    /// if its best vehicle is taken. Costs are screened, kept per vehicle and
    /// renewed only for the vehicle just filled; the chosen insertion is
    /// replayed as usual. A job without a screened place is tried last,
    /// since the full insertion looks wider than the screen.
    pub(super) fn recreate_by_regret(
        &mut self,
        bank: &[usize],
        without: Option<usize>,
        touched: &mut Touched,
    ) {
        struct Waiting {
            job: usize,
            vehicles: Vec<usize>,
            costs: Vec<(f64, usize)>,
        }
        let mut waiting: Vec<Waiting> = Vec::with_capacity(bank.len());
        for &job in bank {
            if self.plan.owner[job] != NONE {
                continue;
            }
            let vehicles: Vec<usize> = self.ctx.eligible[job]
                .iter()
                .copied()
                .filter(|&v| Some(v) != without)
                .collect();
            let mut costs = Vec::new();
            for v in self.nearby(job, &vehicles) {
                if let Some(d) = self.screened_cost(job, v) {
                    costs.push((d, v));
                }
            }
            costs.sort_by(|a, b| a.0.total_cmp(&b.0));
            waiting.push(Waiting {
                job,
                vehicles,
                costs,
            });
        }
        while !waiting.is_empty() {
            let rank = |w: &Waiting| {
                let options = match w.costs.len() {
                    0 => usize::MAX,
                    n => n.min(REGRET),
                };
                let regret: f64 = w
                    .costs
                    .iter()
                    .take(REGRET)
                    .map(|c| c.0 - w.costs[0].0)
                    .sum();
                (
                    options == usize::MAX,
                    !self.required[w.job],
                    options,
                    regret,
                )
            };
            let pick = (0..waiting.len())
                .min_by(|&x, &y| {
                    let (a, b) = (rank(&waiting[x]), rank(&waiting[y]));
                    (a.0, a.1, a.2)
                        .cmp(&(b.0, b.1, b.2))
                        .then(b.3.total_cmp(&a.3))
                        .then(waiting[x].job.cmp(&waiting[y].job))
                })
                .expect("some job waits");
            let next = waiting.swap_remove(pick);
            if !self.put(next.job, &next.vehicles, touched) {
                continue;
            }
            let v = self.plan.owner[next.job] as usize;
            for w in waiting.iter_mut() {
                let known = w.costs.len();
                w.costs.retain(|c| c.1 != v);
                if w.costs.len() == known {
                    continue;
                }
                if let Some(d) = self.screened_cost(w.job, v) {
                    let at = w.costs.partition_point(|c| c.0 < d);
                    w.costs.insert(at, (d, v));
                }
            }
        }
    }

    /// The cheapest screened insertion of `j` on vehicle `v`.
    fn screened_cost(&mut self, j: usize, v: usize) -> Option<f64> {
        if self.plan.opaque[v] || self.partner[j].is_some_and(|q| self.plan.owner[q] == v as u32) {
            return None;
        }
        let mut cands = std::mem::take(&mut self.cands);
        cands.clear();
        let (cache, route) = (&self.plan.caches[v], &self.plan.routes[v]);
        self.ctx.candidates(v, cache, route, j, None, &mut cands);
        let best = cands.iter().map(|c| c.delta).min_by(f64::total_cmp);
        self.cands = cands;
        let home = self.ctx.home.get(j).copied().unwrap_or(NONE);
        let moved = home != NONE && home != v as u32;
        best.map(|d| d + if moved { self.ctx.stay } else { 0. })
    }

    /// One attempt to change the number of used vehicles: empty a sparse
    /// route into the others, or move the end of a route to an unused
    /// vehicle. Either is kept only if the plan gets cheaper.
    pub(super) fn change_fleet(&mut self, touched: &mut Touched) -> bool {
        let used: Vec<usize> = (0..self.plan.routes.len())
            .filter(|&v| {
                !self.plan.opaque[v]
                    && !self.plan.routes[v].is_empty()
                    && self.ctx.vehs[v].locked.is_empty()
                    && self.plan.routes[v]
                        .iter()
                        .all(|s| self.free(s.job as usize))
            })
            .collect();
        if used.is_empty() {
            return false;
        }
        let mut sample = [0usize; 3];
        for x in &mut sample {
            *x = used[self.rand() as usize % used.len()];
        }
        if self.rand() % 2 == 0 {
            let v = *sample
                .iter()
                .min_by_key(|&&v| self.plan.routes[v].len())
                .expect("three vehicles");
            self.close_route(v, touched)
        } else {
            let v = *sample
                .iter()
                .max_by_key(|&&v| self.plan.routes[v].len())
                .expect("three vehicles");
            self.split_route(v, touched)
        }
    }

    fn jobs_of(stops: &[Stop]) -> Vec<usize> {
        let mut jobs: Vec<usize> = stops.iter().map(|s| s.job as usize).collect();
        jobs.sort_unstable();
        jobs.dedup();
        jobs
    }

    fn close_route(&mut self, v: usize, touched: &mut Touched) -> bool {
        let jobs = Self::jobs_of(&self.plan.routes[v]);
        self.attempt(touched, |s, mine| {
            s.touch(v, mine);
            s.remove_all(&jobs);
            s.recreate_by_regret(&jobs, Some(v), mine);
            if jobs.iter().any(|&j| s.plan.owner[j] == NONE) {
                return false;
            }
            if s.ls {
                s.polish(&jobs, mine);
            }
            true
        })
    }

    /// Move the stops of `v` after one of its longest inner edges, where no
    /// job is on board between its activities, to an unused vehicle, then
    /// draw near jobs onto the new route.
    fn split_route(&mut self, v: usize, touched: &mut Touched) -> bool {
        let route = &self.plan.routes[v];
        let mut open = 0usize;
        let mut cuts: Vec<(f64, usize)> = Vec::new();
        for (i, s) in route.iter().enumerate() {
            let first = route.iter().position(|x| x.job == s.job) == Some(i);
            let last = route.iter().rposition(|x| x.job == s.job) == Some(i);
            open += usize::from(first);
            open -= usize::from(last);
            if open == 0 && i + 1 < route.len() {
                cuts.push((self.plan.caches[v].edge_d[i + 1], i + 1));
            }
        }
        if cuts.is_empty() {
            return false;
        }
        cuts.sort_by(|a, b| b.0.total_cmp(&a.0));
        let pick = self.rand() as usize % cuts.len().min(3);
        let cut = cuts[pick].1;
        let tail = self.plan.routes[v][cut..].to_vec();
        let jobs = Self::jobs_of(&tail);
        let unused: Vec<usize> = self.ctx.eligible[jobs[0]]
            .iter()
            .copied()
            .filter(|&e| {
                self.plan.routes[e].is_empty()
                    && !self.plan.opaque[e]
                    && self.ctx.vehs[e].locked.is_empty()
                    && jobs.iter().all(|&j| self.ctx.eligible[j].contains(&e))
                    && tail.iter().all(|s| {
                        self.ctx.jobs[s.job as usize].acts[s.act as usize]
                            .alts
                            .get(s.place as usize)
                            .is_none_or(|x| x.allows(e))
                    })
            })
            .collect();
        if unused.is_empty() {
            return false;
        }
        let e = unused[self.rand() as usize % unused.len()];
        self.attempt(touched, |s, mine| {
            s.touch(v, mine);
            s.touch(e, mine);
            s.plan.routes[v].truncate(cut);
            s.plan.routes[e] = tail;
            for &j in &jobs {
                s.plan.owner[j] = e as u32;
            }
            if !s.refresh(v) || !s.refresh(e) {
                return false;
            }
            let mut pulled: Vec<usize> = Vec::new();
            for &j in jobs.iter().take(4) {
                if s.near[j].is_none() {
                    s.near[j] = Some(s.proximity_list(j));
                }
                let list = s.near[j].as_deref().unwrap_or(&[]);
                pulled.extend(list.iter().take(EXCHANGES).map(|&x| x as usize));
            }
            pulled.sort_unstable();
            pulled.dedup();
            for j in pulled {
                if s.free(j) && s.plan.owner[j] != e as u32 && s.ctx.eligible[j].contains(&e) {
                    s.attempt(mine, |s, inner| {
                        s.take(j, inner);
                        s.put(j, &[e], inner)
                    });
                }
            }
            if s.ls {
                s.polish(&jobs, mine);
            }
            true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{assert_consistent, planar_fleet};
    use super::*;
    use serde_json::json;
    use std::time::Duration;

    fn far() -> Instant {
        Instant::now() + Duration::from_secs(120)
    }

    /// Single deliveries from one depot on a directed matrix. Every third
    /// job has two windows when `split` is set.
    fn deliveries(jobs: usize, vehicles: usize, fixed: f64, split: bool, seed: u64) -> Problem {
        let mut rng = rng_stream(seed);
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng >> 11) as f64 / (1u64 << 53) as f64
        };
        let n = jobs + 1;
        let points: Vec<[f64; 2]> = (0..n).map(|_| [1000. * next(), 1000. * next()]).collect();
        let mut distances = vec![vec![0.; n]; n];
        for (a, row) in distances.iter_mut().enumerate() {
            for (b, d) in row.iter_mut().enumerate() {
                if a != b {
                    let line = (points[a][0] - points[b][0]).hypot(points[a][1] - points[b][1]);
                    *d = (line * (1. + 0.2 * next())).round();
                }
            }
        }
        let work: Vec<_> = (1..=jobs)
            .map(|k| {
                let open = (6000. * next()).round();
                let mut windows = vec![json!({"start_s":open,"end_s":open + 4000.})];
                if split && k % 3 == 0 {
                    windows.push(json!({"start_s":open + 5000.,"end_s":open + 7000.}));
                }
                json!({"id":format!("d{k}"),"initial_load":[1.],"activities":[
                {"id":"drop","kind":"delivery","load_change":[-1.],
                 "places":[{"location":k,"service_s":10.,"windows":windows}]}]})
            })
            .collect();
        let fleet: Vec<_> = (0..vehicles)
            .map(|v| {
                json!({"id":format!("v{v}"),"start":0,"end":0,"capacity":[12.],
                "shift":{"start_s":0.,"end_s":40000.}})
            })
            .collect();
        let p: Problem = serde_json::from_value(json!({
            "locations":(0..n).map(|i| format!("l{i}")).collect::<Vec<_>>(),
            "resources":["load"],
            "travel":{"kind":"matrix","distances_m":distances,"durations_s":distances},
            "vehicles":fleet,"jobs":work,
            "objective":{"per_vehicle":fixed,"per_distance_m":1.},
            "config":{"time_limit_ms":60000,"max_iterations":400,"seed":3}}))
        .unwrap();
        p.validate().unwrap();
        p
    }

    /// Visits (or, with `pairs`, pickup-and-delivery jobs of load 1) on a
    /// plane with wide windows, `at[0]` and up to one further start per
    /// vehicle first.
    fn plane(at: &[[f64; 2]], starts: &[usize], capacity: f64, pairs: bool) -> Problem {
        let first = starts.iter().max().unwrap() + 1;
        let places = |at: usize| {
            json!([{"location":at,"service_s":0.,
            "windows":[{"start_s":0.,"end_s":90000.}]}])
        };
        let work: Vec<_> = if pairs {
            (first..at.len())
                .step_by(2)
                .map(|k| {
                    json!([{"id":"p","kind":"pickup","load_change":[1.],"places":places(k)},
                    {"id":"d","kind":"delivery","load_change":[-1.],"places":places(k + 1)}])
                })
                .collect()
        } else {
            (first..at.len())
                .map(|k| json!([{"id":"v","kind":"visit","load_change":[0.],"places":places(k)}]))
                .collect()
        };
        let p: Problem = serde_json::from_value(json!({
            "locations":(0..at.len()).map(|i| format!("l{i}")).collect::<Vec<_>>(),
            "resources":["load"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":at,"speed_mps":1.},
            "vehicles":starts.iter().enumerate().map(|(v, s)| json!({"id":format!("v{v}"),
                "start":s,"end":s,"capacity":[capacity],"max_stops":4,
                "shift":{"start_s":0.,"end_s":90000.}})).collect::<Vec<_>>(),
            "jobs":work.into_iter().enumerate().map(|(j, a)| json!({"id":format!("j{j}"),
                "activities":a})).collect::<Vec<_>>(),
            "objective":{"per_distance_m":1.},"config":{"time_limit_ms":1000,"seed":3}}))
        .unwrap();
        p.validate().unwrap();
        p
    }

    /// A search with the given routes of job indices loaded, each job's
    /// activities in order.
    fn loaded<'a>(
        p: &'a Problem,
        eligible: &'a [Arc<[usize]>],
        routes: &[Vec<usize>],
    ) -> Search<'a> {
        let mut search = prepare(p, eligible, None, 7, false);
        let stops = |jobs: &Vec<usize>| -> Vec<Stop> {
            jobs.iter()
                .flat_map(|&j| {
                    (0..p.jobs[j].activities.len()).map(move |a| Stop {
                        job: j as u32,
                        act: a as u16,
                        place: 0,
                    })
                })
                .collect()
        };
        let routes = (0..p.vehicles.len())
            .map(|v| routes.get(v).map(stops).unwrap_or_default())
            .collect();
        search.load_routes(routes);
        for v in 0..p.vehicles.len() {
            assert!(search.refresh(v));
        }
        search
    }

    fn assert_costs(search: &mut Search<'_>) {
        for (v, kept) in search.plan.costs.clone().into_iter().enumerate() {
            assert!(search.refresh(v));
            assert!((search.plan.costs[v] - kept).abs() <= 1e-6 * (1. + kept.abs()));
        }
        assert_consistent(search);
    }

    #[test]
    fn trial_names_are_read_separately() {
        assert_eq!(Trials::parse(""), Trials::default());
        let some = Trials::parse("chain, pool,nonsense");
        assert!(some.chain && some.pool);
        assert!(!some.pairs && !some.regret && !some.anneal && !some.routes && !some.order);
    }

    /// Joined segments give the time and distance of visiting the stops one
    /// by one, and never reject a feasible run over several windows.
    #[test]
    fn segments_agree_with_visiting_each_stop() {
        for split in [false, true] {
            let p = deliveries(40, 4, 0., split, 5);
            let eligible = crate::solver::vehicle_eligibility(&p);
            let mut search = loaded(&p, &eligible, &[]);
            search.construct(far());
            let mut feasible = 0;
            for round in 0..8000 {
                let v = search.rand() as usize % 4;
                let n = search.plan.routes[v].len();
                let from = search.rand() as usize % (n + 1);
                let to = from + 1 + search.rand() as usize % (n + 1 - from);
                let jobs: Vec<u32> = (0..1 + round % 5)
                    .map(|_| (search.rand() % 40) as u32)
                    .collect();
                let at = search.rand() as usize % jobs.len();
                let fold = |jobs: &[u32]| {
                    let mut parts = jobs.iter().map(|&j| search.ctx.segment(j));
                    let first = parts.next()?;
                    parts.try_fold(first, |a, b| search.ctx.join(a, b))
                };
                // Join the two halves of an arbitrary cut as well.
                let whole = if at == 0 {
                    fold(&jobs)
                } else {
                    fold(&jobs[..at])
                        .zip(fold(&jobs[at..]))
                        .and_then(|(a, b)| search.ctx.join(a, b))
                };
                let cache = &search.plan.caches[v];
                let quick = whole.and_then(|s| search.ctx.reach(cache, from, s, to));
                let exact = search.ctx.stretch(cache, from, &jobs, to);
                if let Some(d) = exact {
                    feasible += 1;
                    assert!((quick.unwrap() - d).abs() < 1e-6);
                } else if !split {
                    assert!(quick.is_none(), "{jobs:?}");
                }
            }
            assert!(feasible > 100, "{feasible}");
        }
    }

    /// On single windows every screened chain replays to its screened cost.
    #[test]
    fn screened_chain_moves_replay_at_their_cost() {
        let mut applied = [0usize; 2];
        for seed in 1..30 {
            let p = deliveries(36, 5, 20., false, seed);
            let eligible = crate::solver::vehicle_eligibility(&p);
            let mut search = loaded(&p, &eligible, &[]);
            search.construct(far());
            assert!(search.ls);
            for u in 0..36 {
                let Some((delta, mv)) = search.best_chain(u) else {
                    continue;
                };
                let (u, w) = mv.jobs();
                let same = search.plan.owner[u] == search.plan.owner[w];
                let before = search.total_cost();
                assert!(search.apply_chain(mv, &mut Touched::new()), "{mv:?}");
                assert!(
                    (search.total_cost() - before - delta).abs() < 1e-6,
                    "{mv:?}"
                );
                applied[usize::from(same)] += 1;
            }
            assert_costs(&mut search);
        }
        assert!(applied.iter().all(|&n| n >= 20), "{applied:?}");
    }

    /// Two neighbouring stops sit on the wrong route. Moving the first alone
    /// leaves its route the same detour; moving both saves it.
    #[test]
    fn a_chain_moves_where_single_stops_do_not() {
        // Depot 0; a far pair (jobs 0, 1) close together, reached on the way
        // to job 3 but not on the way to job 2.
        let at = [
            [0., 0.],
            [1000., 100.],
            [1000., 101.],
            [0., 1000.],
            [2000., 0.],
        ];
        let mut p = plane(&at, &[0, 0], 9., false);
        // Room for both, not for the whole route.
        p.vehicles[1].max_stops = Some(3);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = loaded(&p, &eligible, &[vec![0, 1, 2], vec![3]]);
        assert!(search.ls && search.best_move(0).is_none());
        let (_, mv) = search.best_chain(0).unwrap();
        assert!(matches!(mv, Move::Chain { len: 2, w: 3, .. }), "{mv:?}");
        assert!(search.apply_chain(mv, &mut Touched::new()));
        assert_eq!(search.plan.owner, vec![1, 1, 0, 1]);
        assert_costs(&mut search);
    }

    #[test]
    fn whole_jobs_relocate_with_both_activities() {
        let p = planar_fleet(48, 12, false, 0);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = loaded(&p, &eligible, &[]);
        assert!(!search.ls);
        search.construct(far());
        assert!(search.unassigned().is_empty());
        let before = search.total_cost();
        search.polish_whole_all(far());
        assert!(search.total_cost() < before);
        assert!(search.unassigned().is_empty());
        assert_costs(&mut search);
    }

    /// Both routes are at their stop limit: no pair can relocate, two can
    /// change places.
    #[test]
    fn full_vehicles_exchange_pairs() {
        let at = [
            [0., 0.],
            [100., 0.],
            [110., 0.],
            [-100., 0.],
            [-110., 0.],
            [120., 0.],
            [130., 0.],
            [-120., 0.],
            [-130., 0.],
        ];
        let p = plane(&at, &[0, 0], 1., true);
        let eligible = crate::solver::vehicle_eligibility(&p);
        // Jobs 0 and 2 lie east, 1 and 3 west; each route has one of both.
        let mut search = loaded(&p, &eligible, &[vec![0, 3], vec![1, 2]]);
        assert!(search.polish_whole(&[0], &mut Touched::new(), far()));
        assert_eq!(search.plan.owner[0], search.plan.owner[2]);
        assert_eq!(search.plan.owner[1], search.plan.owner[3]);
        assert_costs(&mut search);
    }

    /// A refused step restores routes, owners, positions and costs exactly.
    #[test]
    fn a_refused_step_leaves_the_plan_unchanged() {
        let p = planar_fleet(48, 12, false, 0);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = loaded(&p, &eligible, &[]);
        search.construct(far());
        let image = |s: &Search<'_>| {
            let routes: Vec<Vec<(u32, u16, u16)>> = s
                .plan
                .routes
                .iter()
                .map(|r| r.iter().map(|x| (x.job, x.act, x.place)).collect())
                .collect();
            (
                routes,
                s.plan.owner.clone(),
                s.plan.costs.clone(),
                s.plan.pos.clone(),
            )
        };
        let before = image(&search);
        let mut touched = Touched::new();
        assert!(!search.attempt(&mut touched, |s, mine| {
            for j in 0..10 {
                s.take(j, mine);
            }
            s.recreate_by_regret(&[0, 1, 2], None, mine);
            true
        }));
        assert!(touched.is_empty());
        assert!(image(&search) == before);
    }

    /// Either job fills a vehicle. Job 0 may ride both and is cheapest on
    /// the first, which is the only vehicle of job 1.
    #[test]
    fn regret_leaves_the_only_vehicle_of_a_job_free() {
        let mut p = plane(
            &[[0., 0.], [500., 0.], [10., 0.], [20., 0.]],
            &[0, 1],
            9.,
            false,
        );
        for v in &mut p.vehicles {
            v.max_stops = Some(1);
        }
        p.jobs[1].allowed_vehicle_ids = serde_json::from_value(json!(["v0"])).unwrap();
        p.validate().unwrap();
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = loaded(&p, &eligible, &[]);
        search.recreate_by_regret(&[0, 1], None, &mut Touched::new());
        assert_eq!(search.plan.owner, vec![1, 0]);
        assert_costs(&mut search);
    }

    #[test]
    fn a_sparse_route_closes_when_its_vehicle_is_dear() {
        let p = deliveries(8, 4, 5000., false, 2);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let open = |j: &usize| p.jobs[*j].activities[0].places[0].windows[0].start_s;
        let mut routes = vec![vec![0, 1], vec![2, 3], vec![4, 5], vec![6, 7]];
        for r in &mut routes {
            r.sort_by(|a, b| open(a).total_cmp(&open(b)));
        }
        let mut search = loaded(&p, &eligible, &routes);
        assert!(search.close_route(0, &mut Touched::new()));
        assert!(search.plan.routes[0].is_empty());
        assert_costs(&mut search);
    }

    #[test]
    fn a_route_splits_only_where_that_is_cheaper() {
        let at = [
            [0., 0.],
            [5000., 0.],
            [10., 0.],
            [20., 0.],
            [4980., 0.],
            [4990., 0.],
        ];
        // The second vehicle starts near the end of the route.
        let p = plane(&at, &[0, 1], 9., false);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = loaded(&p, &eligible, &[vec![0, 1, 2, 3]]);
        assert!((0..20).any(|_| search.split_route(0, &mut Touched::new())));
        assert_eq!(search.plan.owner, vec![0, 0, 1, 1]);
        assert_costs(&mut search);

        // From the same start a second tour is never shorter.
        let mut p = p.clone();
        (p.vehicles[1].start, p.vehicles[1].end) = (0, p.vehicles[0].end);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = loaded(&p, &eligible, &[vec![0, 1, 2, 3]]);
        let before = search.total_cost();
        assert!((0..20).all(|_| !search.split_route(0, &mut Touched::new())));
        assert_eq!(search.total_cost(), before);
        assert_costs(&mut search);
    }

    /// Each trial, and all together, keep every annealing invariant on single
    /// deliveries and on grouped pickup-and-delivery jobs with ride limits.
    #[test]
    fn searches_under_trial_stay_consistent_and_verified() {
        let single = deliveries(60, 12, 100., true, 9);
        let paired = planar_fleet(60, 16, false, 300);
        for p in [&single, &paired] {
            let eligible = crate::solver::vehicle_eligibility(p);
            for names in [
                "",
                "chain",
                "pairs",
                "regret",
                "anneal",
                "routes",
                "chain,pairs,regret,anneal,routes",
            ] {
                let mut search = loaded(p, &eligible, &[]);
                search.trials = Trials::parse(names);
                search.construct(far());
                let before = search.key();
                // A short budget, so that the cooling schedule moves.
                search.lns(Instant::now() + Duration::from_millis(1000));
                assert!(!better(&before, &search.key()), "{names}");
                assert_costs(&mut search);
            }
        }
    }

    #[test]
    fn cooling_calibrates_reheats_and_still_ends_cold() {
        let plain = Cooling::new(100., 1., false);
        assert_eq!(plain.temperature(0.), 100.);
        assert!((plain.temperature(0.5) - 10.).abs() < 1e-9);
        assert!((plain.temperature(1.5) - 1.).abs() < 1e-9);

        let mut cooling = Cooling::new(100., 1., true);
        for n in 0..101 {
            cooling.observe(-5.);
            cooling.observe(f64::from(n % 3 + 9));
        }
        // The median step of 10 is accepted one time in four.
        assert!(((-10. / cooling.temperature(0.)).exp() - 0.25).abs() < 1e-9);
        assert!(!cooling.reheat(0.05));
        let cold = cooling.temperature(0.5);
        assert!(cooling.reheat(0.5));
        assert!(cooling.temperature(0.5) > cold);
        assert!(!cooling.reheat(0.55));
        assert!(!cooling.reheat(0.9));
        assert!((cooling.temperature(1.) - 1.).abs() < 1e-9);
        assert!(!Cooling::new(100., 1., false).reheat(0.5));
    }

    #[test]
    fn recreate_choice_follows_gain_per_second_per_objective() {
        let mut arms = Arms::default();
        for missing in [false, true] {
            for n in 0..40 {
                let arm = arms.choose(missing, 1);
                assert_eq!(arm, usize::from(n >= 20));
                // Regret gains more per step but costs ten times the time,
                // except when it recovers missing work.
                let (gain, seconds) = match (arm, missing) {
                    (0, _) => (1., 0.001),
                    (_, false) => (2., 0.01),
                    (_, true) => (20., 0.01),
                };
                arms.record(missing, arm, gain, seconds);
            }
        }
        assert_eq!(arms.choose(false, 1), 0);
        assert_eq!(arms.choose(true, 1), 1);
        // Exploration reaches both.
        assert_eq!((arms.choose(false, 10), arms.choose(false, 20)), (1, 0));
    }

    #[test]
    fn changed_successors_are_priced_as_the_audit_counts_them() {
        let next = [((0, 0), (1, 0)), ((1, 0), (2, 0)), ((2, 0), ROUTE_END)];
        let order = Order {
            price: 2.,
            next: Arc::new(next.into_iter().collect()),
        };
        let cost = |order: &Order, stops: &[ActivityRef]| order.cost(stops.iter().copied());
        assert_eq!(cost(&order, &[(0, 0), (1, 0), (2, 0)]), 0.);
        // A new stop changes only its predecessor.
        assert_eq!(cost(&order, &[(0, 0), (9, 0), (1, 0), (2, 0)]), 2.);
        assert_eq!(cost(&order, &[(1, 0), (0, 0), (2, 0)]), 4.);
        assert_eq!(cost(&order, &[]), 0.);
        let stay = Stay {
            price: 1.,
            home: vec![0, 0, 0].into(),
            order: Some(order),
        };
        // Job 1 leaves for another part: what follows job 0 is not
        // comparable there, and job 2 still ends its route.
        let part = stay.restricted(&[0, 2], &[0]).order.unwrap();
        assert_eq!(cost(&part, &[(0, 0), (1, 0)]), 0.);
        assert_eq!(cost(&part, &[(1, 0), (0, 0)]), 2.);
    }

    /// The kernel's own cost includes the price of changed successors, and
    /// the published route cost does not.
    #[test]
    fn a_price_on_order_keeps_the_previous_sequence() {
        let at = [[0., 0.], [10., 0.], [30., 0.], [20., 0.], [40., 0.]];
        let p = plane(&at, &[0], 9., false);
        let eligible = crate::solver::vehicle_eligibility(&p);
        // Previous plan 0, 1, 2, 3 runs back once; the shortest does not.
        let next = [
            ((0, 0), (1, 0)),
            ((1, 0), (2, 0)),
            ((2, 0), (3, 0)),
            ((3, 0), ROUTE_END),
        ];
        let run = |price: f64| {
            let stay = Stay {
                price: 1.,
                home: vec![0; 4].into(),
                order: Some(Order {
                    price,
                    next: Arc::new(next.into_iter().collect()),
                }),
            };
            Stay::scoped(Some(stay), || {
                let mut search = loaded(&p, &eligible, &[vec![0, 1, 2, 3]]);
                search.lns(Instant::now() + Duration::from_millis(200));
                let route = search.plan.routes[0].clone();
                let published = search.ctx.emit(0, &route, &mut search.sc).unwrap();
                let order: Vec<u32> = route.iter().map(|s| s.job).collect();
                (order, published.objective_cost, search.total_cost())
            })
        };
        let (order, published, kept) = run(1000.);
        assert_eq!(order, vec![0, 1, 2, 3]);
        assert!((published - 100.).abs() < 1e-6 && (kept - 100.).abs() < 1e-6);
        let (_, published, kept) = run(1.);
        assert!((published - 80.).abs() < 1e-6);
        assert!(kept > published + 0.5);
    }
}
