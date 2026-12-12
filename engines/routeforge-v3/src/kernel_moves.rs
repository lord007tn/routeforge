//! Chains of stops, the undo record of search steps, and the steps that stay
//! under trial.

use super::*;

/// The routes a step changed, as they were before it: vehicle, stops, cost.
pub(super) type Touched = Vec<(usize, Vec<Stop>, f64)>;

/// Longest chain of consecutive stops moved as one.
const CHAIN: usize = 3;

/// Steps under trial, named in a comma-separated `ROUTEFORGE_TRIALS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Trials {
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
                "order" => out.order = true,
                "pool" => out.pool = true,
                _ => eprintln!("ROUTEFORGE_TRIALS: unknown trial {name:?} ignored"),
            }
        }
        out
    }
}

/// Most stops `link` puts between two nodes of a route, most unassigned jobs
/// it chooses them from, and most roads it looks at per call.
const LINK: usize = 6;
const LINK_JOBS: usize = 12;
const LINK_ROADS: usize = 4000;

/// The best run of stops `link` found: the jobs it serves as a coverage
/// count, the new route cost less the old, vehicle and new route.
type Link = (Cover, f64, usize, Vec<Stop>);

/// Where `link` is in its walk: node `node` of vehicle `v`'s route, then the
/// stops of `run`, `open` of whose jobs still have a stop to come.
struct Run {
    v: usize,
    node: usize,
    run: Vec<Stop>,
    open: usize,
    roads: usize,
    best: Option<Link>,
}

impl Search<'_> {
    /// Insert several jobs of `bank` together where none fits alone. With
    /// roads missing from the travel matrix a place may be reached from, or
    /// left for, only a few others: its job then has no feasible position
    /// until one of those is on the route as well. Follows existing roads
    /// from a node of a route through unassigned jobs to the next node.
    pub(super) fn link(&mut self, bank: &[usize], touched: &mut Touched) {
        let mut vehicles: Vec<usize> = touched.iter().map(|t| t.0).collect();
        let (all, from) = (self.plan.routes.len(), self.rand() as usize);
        vehicles.extend((0..all).map(|v| (from % all + v) % all));
        loop {
            let pool: Vec<usize> = bank
                .iter()
                .copied()
                .filter(|&j| {
                    self.plan.owner[j] == NONE && self.simple[j] && self.partner[j].is_none()
                })
                .take(LINK_JOBS)
                .collect();
            if pool.len() < 2 {
                return;
            }
            let mut walk = Run {
                v: 0,
                node: 0,
                run: Vec::new(),
                open: 0,
                roads: LINK_ROADS,
                best: None,
            };
            for &v in &vehicles {
                if walk.roads == 0 {
                    break;
                }
                if self.plan.opaque[v] || !self.ctx.vehs[v].screen_exact {
                    continue;
                }
                for node in self.ctx.vehs[v].locked.len()..=self.plan.routes[v].len() {
                    (walk.v, walk.node) = (v, node);
                    let cache = &self.plan.caches[v];
                    let (at, time) = (cache.loc[node], cache.dep[node]);
                    self.extend_run(&pool, at, time, &mut walk);
                }
            }
            let Some((_, _, v, route)) = walk.best else {
                return;
            };
            self.touch(v, touched);
            for s in &route {
                self.plan.owner[s.job as usize] = v as u32;
            }
            self.plan.routes[v] = route;
            let ok = self.refresh(v);
            debug_assert!(ok);
        }
    }

    fn extend_run(&mut self, pool: &[usize], at: usize, time: f64, walk: &mut Run) {
        let (v, node) = (walk.v, walk.node);
        for &j in pool {
            if walk.roads == 0 {
                return;
            }
            walk.roads -= 1;
            let done = walk.run.iter().filter(|s| s.job as usize == j).count();
            let (first, second) = &self.ctx.jobs[j].patterns[0];
            let Some(&act) = first.iter().chain(second).nth(done) else {
                continue;
            };
            let left = first.len() + second.len() - done - 1;
            let others = walk.open - usize::from(done > 0);
            if walk.run.len() + 1 + others + left > LINK
                || done == 0 && !self.uniform && self.ctx.eligible[j].binary_search(&v).is_err()
            {
                continue;
            }
            let a = &self.ctx.jobs[j].acts[act as usize];
            let (loc, service) = (a.loc, a.service);
            let arrival = time + self.ctx.tlb(at, loc);
            let Some(start) = Ctx::window_start(&a.windows, arrival).filter(|x| x.is_finite())
            else {
                continue;
            };
            let leave = start + service;
            let open = std::mem::replace(&mut walk.open, others + usize::from(left > 0));
            walk.run.push(Stop {
                job: j as u32,
                act,
                place: 0,
            });
            let cache = &self.plan.caches[v];
            let back = leave + self.ctx.tlb(loc, cache.loc[node + 1]);
            if walk.open == 0 && walk.run.len() > 1 && back <= cache.latest[node + 1] + EPS {
                self.offer_run(walk);
            }
            self.extend_run(pool, loc, leave, walk);
            walk.run.pop();
            walk.open = open;
        }
    }

    /// Replay the route with `walk`'s run in it and keep the better.
    fn offer_run(&mut self, walk: &mut Run) {
        let mut jobs: Vec<usize> = walk.run.iter().map(|s| s.job as usize).collect();
        jobs.sort_unstable();
        jobs.dedup();
        let serves = self.cover(&jobs);
        if jobs.len() < 2 || walk.best.as_ref().is_some_and(|b| serves < b.0) {
            return;
        }
        let mut route = self.plan.routes[walk.v].clone();
        route.splice(walk.node..walk.node, walk.run.iter().copied());
        // A replay costs about as much as this many looks at a road.
        walk.roads = walk.roads.saturating_sub(40);
        let Some(cost) = self.ctx.eval(walk.v, &route, &mut self.sc) else {
            return;
        };
        let added = cost - self.plan.costs[walk.v];
        if walk
            .best
            .as_ref()
            .is_none_or(|b| serves > b.0 || added < b.1)
        {
            walk.best = Some((serves, added, walk.v, route));
        }
    }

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

    /// The best improving move of the chain of two or three stops that starts
    /// at `u`, forwards or reversed, next to one of `u`'s neighbours on any
    /// route. Distances are compared first; only a cheaper chain is timed.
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
        // Jobs in the order they would be visited, and the chain's load.
        let mut order: Vec<u32> = Vec::new();
        let mut load = ctx.jobs[u].initial;
        for len in 2..=CHAIN {
            let end = ka + len - 1;
            if end > na || !self.ls_job[route[end - 1].job as usize] {
                break;
            }
            let chain = &route[ka - 1..end];
            for (q, x) in load
                .iter_mut()
                .zip(&ctx.jobs[chain[len - 1].job as usize].initial)
            {
                *q += x;
            }
            let (first, last) = (ca.loc[ka], ca.loc[end]);
            let length = ca.cum_d[end] - ca.cum_d[ka];
            let turned: f64 = (ka..end).map(|k| ctx.dist(ca.loc[k + 1], ca.loc[k])).sum();
            // Node `ka - 1` connects to node `end + 1` without the chain.
            let out =
                ctx.dist(ca.loc[ka - 1], ca.loc[end + 1]) - (ca.cum_d[end + 1] - ca.cum_d[ka - 1]);
            let closes = ca.dep[ka - 1] + ctx.tlb(ca.loc[ka - 1], ca.loc[end + 1])
                <= ca.latest[end + 1] + EPS;
            let closed = if na == len && va.locked.is_empty() {
                va.rates.per_vehicle
            } else {
                0.
            };
            for &w in near {
                let w = w as usize;
                let b = plan.owner[w];
                if b == NONE || !self.ls_job[w] || plan.opaque[b as usize] {
                    continue;
                }
                let b = b as usize;
                let (vb, cb) = (&ctx.vehs[b], &plan.caches[b]);
                let kw = plan.pos[w] as usize + 1;
                if b == a && (!plan.plain_route[a] || (ka..=end).contains(&kw)) || b != a && !closes
                {
                    continue;
                }
                for (after, reversed) in
                    [(false, false), (false, true), (true, false), (true, true)]
                {
                    // The chain goes between nodes `k` and `k + 1`.
                    let k = if after { kw } else { kw - 1 };
                    if k < vb.locked.len() || b == a && (ka - 1..=end).contains(&k) {
                        continue;
                    }
                    let (from, to, inner) = if reversed {
                        (last, first, turned)
                    } else {
                        (first, last, length)
                    };
                    let add = ctx.dist(cb.loc[k], from) + inner + ctx.dist(to, cb.loc[k + 1])
                        - cb.edge_d[k];
                    let delta =
                        out * va.rates.per_distance_m + add * vb.rates.per_distance_m - closed;
                    // Also false for a missing road, whose cost may be no number.
                    let improves = delta < best.map_or(-1e-7, |(d, _)| d);
                    if !improves {
                        continue;
                    }
                    order.clear();
                    let jobs = chain.iter().map(|s| s.job);
                    if reversed {
                        order.extend(jobs.rev());
                    } else {
                        order.extend(jobs);
                    }
                    let fits = if b == a {
                        // Re-time the route from the first changed node on.
                        let (from, to) = if k < ka {
                            order.extend(route[k..ka - 1].iter().map(|s| s.job));
                            (k, end + 1)
                        } else {
                            order.splice(0..0, route[end..k].iter().map(|s| s.job));
                            (ka - 1, k + 1)
                        };
                        ca.dist + out + add <= va.max_dist + EPS
                            && ctx.stretch(ca, from, &order, to).is_some()
                    } else {
                        ca.dist + out <= va.max_dist + EPS
                            && cb.dist + add <= vb.max_dist + EPS
                            && plan.routes[b].len() + len <= vb.max_stops
                            && (0..ctx.dims).all(|d| cb.peak[k][d] + load[d] <= vb.cap[d] + EPS)
                            && chain.iter().all(|s| eligible(s.job as usize, b))
                            && ctx.stretch(cb, k, &order, k + 1).is_some()
                    };
                    if fits {
                        let mv = Move::Chain {
                            u,
                            w,
                            len,
                            after,
                            reversed,
                        };
                        best = Some((delta, mv));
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
        let some = Trials::parse(" pool,nonsense");
        assert!(some.pool && !some.order);
    }

    /// On single windows every screened chain replays to its screened cost.
    #[test]
    fn screened_chain_moves_replay_at_their_cost() {
        let mut applied = [0usize; 2];
        for seed in 1..50 {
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
            // Empty one route and drop a job of another: cheaper, but not
            // every job is served any more.
            let used: Vec<usize> = (0..12).filter(|&v| s.plan.routes[v].len() > 4).collect();
            for &v in &used[..2] {
                s.touch(v, mine);
            }
            s.plan.routes[used[0]].clear();
            for job in mine[0].1.iter().map(|x| x.job as usize) {
                s.plan.owner[job] = NONE;
            }
            let gone = s.plan.routes[used[1]][0].job;
            s.plan.routes[used[1]].retain(|x| x.job != gone);
            s.plan.owner[gone as usize] = NONE;
            s.refresh(used[0]) && s.refresh(used[1])
        }));
        assert!(touched.is_empty());
        assert!(image(&search) == before);
    }

    /// Two visits that can only be reached through each other: alone neither
    /// has a position. Linked work is inserted once, whole jobs only, and
    /// never on a vehicle that may not carry one of them.
    #[test]
    fn jobs_behind_missing_roads_are_inserted_together() {
        let at = [[0., 0.], [100., 0.], [200., 0.], [300., 0.]];
        let mut p = plane(&at, &[0, 0], 9., false);
        let mut roads = vec![vec![None; 4]; 4];
        for (a, row) in roads.iter_mut().enumerate() {
            row[a] = Some(0.);
        }
        // Depot 0 to 1 to 2 to 3 and back to the depot, one way.
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            roads[a][b] = Some(100.);
        }
        p.travel = TravelData::Matrix {
            distances_m: roads.clone(),
            durations_s: roads,
        };
        p.validate().unwrap();
        let run = |p: &Problem| {
            let eligible = crate::solver::vehicle_eligibility(p);
            let mut search = loaded(p, &eligible, &[]);
            search.construct(far());
            assert!(search.plan.owner.iter().all(|o| *o == NONE));
            let mut touched = Touched::new();
            search.link(&[2, 0, 1], &mut touched);
            assert_costs(&mut search);
            let order: Vec<Vec<u32>> = search
                .plan
                .routes
                .iter()
                .map(|r| r.iter().map(|s| s.job).collect())
                .collect();
            search.rollback(&touched);
            assert!(search.plan.owner.iter().all(|o| *o == NONE));
            assert_costs(&mut search);
            order
        };
        let mut order = run(&p);
        order.sort();
        assert_eq!(order, vec![vec![], vec![0, 1, 2]]);
        p.jobs[1].allowed_vehicle_ids = Some(vec!["v1".into()]);
        assert_eq!(run(&p), vec![vec![], vec![0, 1, 2]]);
        p.vehicles[1].max_stops = Some(2);
        assert_eq!(run(&p), vec![Vec::<u32>::new(), vec![]]);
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
