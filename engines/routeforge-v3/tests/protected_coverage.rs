//! Coverage-first incumbents and kernel order/place recovery (review of
//! 11 Dec 2026). Every case runs in each `ROUTEFORGE_KERNEL` mode of the test
//! suite, and every result is independently verified.
use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};

fn window(start: f64, end: f64) -> Value {
    json!([{"start_s":start,"end_s":end}])
}

fn pair(id: &str, location: usize, load: f64, pick: f64, drop: f64) -> Value {
    json!({"id":id,"activities":[
        {"id":"1","kind":"pickup","load_change":[load],
         "places":[{"location":location,"service_s":0,"windows":window(pick, pick)}]},
        {"id":"2","kind":"delivery","load_change":[-load],
         "places":[{"location":location,"service_s":0,"windows":window(drop, drop)}]}]})
}

/// One truck of capacity two at the origin can be at -10 m (required job R,
/// two units) or at +10 m (optional jobs B and C, one unit each) at second 10,
/// never both. Serving R is the better plan whatever the cost.
fn required_or_two_optional(seed: u64, iterations: usize, workers: usize) -> Problem {
    serde_json::from_value(json!({
        "locations":["n0","n1","n2"],"resources":["load"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[-10,0],[10,0]],"speed_mps":1},
        "vehicles":[{"id":"v","start":0,"end":0,"capacity":[2],"shift":{"start_s":0,"end_s":100}}],
        "jobs":[pair("R", 1, 2., 10., 11.), pair("B", 2, 1., 10., 11.), pair("C", 2, 1., 10., 11.)],
        "required_job_ids":["R"],
        "config":{"time_limit_ms":1000,"max_iterations":iterations,"seed":seed,
                  "parallelism":workers,"allow_partial":true}
    }))
    .unwrap()
}

fn unassigned(s: &Solution) -> Vec<&str> {
    let mut ids: Vec<&str> = s.unassigned.iter().map(|u| u.job_id.as_str()).collect();
    ids.sort_unstable();
    ids
}

#[test]
fn a_required_job_is_never_traded_for_two_optional_ones_at_any_stopping_point() {
    for iterations in [0, 1, 2, 10, 100] {
        for seed in (1..=25).step_by(2) {
            let p = required_or_two_optional(seed, iterations, 1);
            let s = solve(&p).unwrap();
            verify(&p, &s).unwrap();
            assert_eq!(
                unassigned(&s),
                ["B", "C"],
                "seed {seed}, {iterations} iterations"
            );
            assert!(s.dispatchable);
        }
    }
}

#[test]
fn several_workers_keep_the_required_job() {
    for seed in [1, 2, 3, 42, 43] {
        let p = required_or_two_optional(seed, 10, 4);
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert_eq!(unassigned(&s), ["B", "C"], "seed {seed}");
        assert!(s.dispatchable);
    }
}

#[test]
fn higher_unserved_priority_outranks_more_served_jobs() {
    for (iterations, seed) in [(1, 3), (1, 5), (10, 7), (10, 42), (100, 9)] {
        let mut p = required_or_two_optional(seed, iterations, 1);
        p.required_job_ids.clear();
        p.jobs[0].priority = 5;
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert_eq!(unassigned(&s), ["B", "C"], "seed {seed}, {iterations}");
        assert_eq!(s.unassigned_priority, 2);
    }
}

#[test]
fn an_impossible_required_job_stays_explicit_and_the_optional_work_is_served() {
    for seed in [1, 3, 42] {
        let mut p = required_or_two_optional(seed, 10, 1);
        // R's pickup now closes before the truck can reach it.
        p.jobs[0].activities[0].places[0].windows[0].start_s = 5.;
        p.jobs[0].activities[0].places[0].windows[0].end_s = 5.;
        p.jobs[0].activities[1].places[0].windows[0].start_s = 6.;
        p.jobs[0].activities[1].places[0].windows[0].end_s = 6.;
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert_eq!(unassigned(&s), ["R"], "seed {seed}");
        assert!(!s.dispatchable);
    }
}

/// Two pickup places at -1 m and +3 m, one delivery at +5 m by second 6, unit
/// speed from the origin. Only the farther pickup place reaches the delivery.
fn two_pickup_places(iterations: usize) -> Problem {
    serde_json::from_value(json!({
        "locations":["n0","n1","n2","n3"],"resources":["load"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[-1,0],[3,0],[5,0]],"speed_mps":1},
        "vehicles":[{"id":"v","start":0,"end":0,"capacity":[5],"shift":{"start_s":0,"end_s":100}}],
        "jobs":[{"id":"A","activities":[
            {"id":"1","kind":"pickup","load_change":[1],"places":[
                {"location":1,"service_s":0,"windows":window(0., 100.)},
                {"location":2,"service_s":0,"windows":window(0., 100.)}]},
            {"id":"2","kind":"delivery","load_change":[-1],"places":[
                {"location":3,"service_s":0,"windows":window(0., 6.)}]}]}],
        "required_job_ids":["A"],
        "config":{"time_limit_ms":1000,"max_iterations":iterations,"seed":42,
                  "parallelism":1,"allow_partial":false}
    }))
    .unwrap()
}

#[test]
fn a_pickup_place_is_chosen_with_its_delivery_in_view() {
    for iterations in [0, 10, 2000] {
        let p = two_pickup_places(iterations);
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert!(s.unassigned.is_empty(), "{iterations} iterations");
        let route = &s.routes[0];
        let pickup = route
            .visits
            .iter()
            .find(|x| x.kind == "activity" && x.activity_id.as_deref() == Some("1"))
            .unwrap();
        assert_eq!(pickup.place_index, Some(1));
    }
}

/// One job with explicit empty precedence: collections and drops must
/// alternate in time, although grouping pickups first is also load-feasible.
fn alternating(iterations: usize) -> Problem {
    let act = |id: &str, kind: &str, load: f64, at: f64| {
        json!({"id":id,"kind":kind,"load_change":[load],
               "places":[{"location":1,"service_s":0,"windows":window(at, at)}]})
    };
    serde_json::from_value(json!({
        "locations":["n0","n1"],"resources":["load"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[1,0]],"speed_mps":1},
        "vehicles":[{"id":"v","start":0,"end":0,"capacity":[5],"shift":{"start_s":0,"end_s":100}}],
        "jobs":[{"id":"A","precedence":[],"activities":[
            act("1","pickup",1.,10.), act("2","delivery",-1.,20.),
            act("3","pickup",1.,30.), act("4","delivery",-1.,40.)]}],
        "required_job_ids":["A"],
        "config":{"time_limit_ms":1000,"max_iterations":iterations,"seed":42,
                  "parallelism":1,"allow_partial":false}
    }))
    .unwrap()
}

#[test]
fn a_legal_alternating_order_outside_grouped_patterns_is_found() {
    for iterations in [0, 10, 2000] {
        let p = alternating(iterations);
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert!(s.unassigned.is_empty(), "{iterations} iterations");
        let order: Vec<usize> = s.routes[0].stops.iter().map(|x| x.activity).collect();
        assert_eq!(order, [0, 1, 2, 3]);
    }
}

/// Positive control: two jobs whose collections must interleave in time,
/// which existing interleaving repair already serves.
#[test]
fn interleaved_jobs_remain_complete() {
    let act = |id: &str, kind: &str, load: f64, at: f64| {
        json!({"id":id,"kind":kind,"load_change":[load],
               "places":[{"location":1,"service_s":0,"windows":window(at, at)}]})
    };
    let job = |id: &str, first: f64| {
        json!({"id":id,"activities":[act("1","pickup",1.,first), act("2","pickup",1.,first + 20.),
                                     act("3","delivery",-2.,first + 40.)]})
    };
    let p: Problem = serde_json::from_value(json!({
        "locations":["n0","n1"],"resources":["load"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[1,0]],"speed_mps":1},
        "vehicles":[{"id":"v","start":0,"end":0,"capacity":[5],"shift":{"start_s":0,"end_s":100}}],
        "jobs":[job("A", 10.), job("B", 20.)],
        "required_job_ids":["A","B"],
        "config":{"time_limit_ms":1000,"max_iterations":2000,"seed":42,
                  "parallelism":1,"allow_partial":false}
    }))
    .unwrap();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
}

/// A position on the line and its window.
type Spot = (f64, [f64; 2]);

/// One job's activities on a line at unit speed, for `oracle` and the request.
struct TinyJob {
    /// Per activity: load change and its places (position, window).
    acts: Vec<(f64, Vec<Spot>)>,
    precedence: Option<Vec<[usize; 2]>>,
}

/// Independent of the engine: does any precedence-feasible order and place
/// choice let one truck of capacity `cap` serve the job and return by `end`?
fn oracle(job: &TinyJob, cap: f64, end: f64) -> bool {
    fn visit(
        job: &TinyJob,
        edges: &[[usize; 2]],
        cap: f64,
        end: f64,
        (done, at, t, load): (u32, f64, f64, f64),
    ) -> bool {
        let n = job.acts.len();
        if done == (1 << n) - 1 {
            return t + at.abs() <= end + 1e-9;
        }
        for a in 0..n {
            if done >> a & 1 == 1 || edges.iter().any(|[x, y]| *y == a && done >> x & 1 == 0) {
                continue;
            }
            let (change, places) = &job.acts[a];
            let load = load + change;
            if load < -1e-9 || load > cap + 1e-9 {
                continue;
            }
            for &(x, [open, close]) in places {
                let start = (t + (x - at).abs()).max(open);
                if start <= close + 1e-9
                    && visit(job, edges, cap, end, (done | 1 << a, x, start, load))
                {
                    return true;
                }
            }
        }
        false
    }
    let edges = job.precedence.clone().unwrap_or_else(|| {
        let pick = |a: usize| job.acts[a].0 > 0.;
        (0..job.acts.len())
            .filter(|&p| pick(p))
            .flat_map(|p| {
                (0..job.acts.len())
                    .filter(|&d| !pick(d))
                    .map(move |d| [p, d])
            })
            .collect()
    });
    visit(job, &edges, cap, end, (0, 0., 0., 0.))
}

struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

fn tiny_job(rng: &mut Lcg, with_places: bool, with_orders: bool) -> TinyJob {
    let loads = [1., 1., -1., -1.];
    let acts = loads
        .iter()
        .map(|&load| {
            let count = 1 + if with_places { rng.below(2) } else { 0 };
            let places = (0..count)
                .map(|_| {
                    let x = rng.below(21) as f64 - 10.;
                    let open = rng.below(45) as f64;
                    (x, [open, open + rng.below(16) as f64])
                })
                .collect();
            (load, places)
        })
        .collect();
    let precedence = (with_orders && rng.below(2) == 0).then(Vec::new);
    TinyJob { acts, precedence }
}

fn tiny_problem(job: &TinyJob, cap: f64, end: f64) -> Problem {
    let mut coordinates = vec![json!([0, 0])];
    let activities: Vec<Value> = job
        .acts
        .iter()
        .enumerate()
        .map(|(a, (load, places))| {
            let places: Vec<Value> = places
                .iter()
                .map(|&(x, [open, close])| {
                    coordinates.push(json!([x, 0]));
                    json!({"location":coordinates.len() - 1,"service_s":0,"windows":window(open, close)})
                })
                .collect();
            let kind = if *load > 0. { "pickup" } else { "delivery" };
            json!({"id":format!("{a}"),"kind":kind,"load_change":[load],"places":places})
        })
        .collect();
    let mut request = json!({
        "locations":(0..coordinates.len()).map(|i| format!("n{i}")).collect::<Vec<_>>(),
        "resources":["load"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":coordinates,"speed_mps":1},
        "vehicles":[{"id":"v","start":0,"end":0,"capacity":[cap],"shift":{"start_s":0,"end_s":end}}],
        "jobs":[{"id":"A","activities":activities}],
        "required_job_ids":["A"],
        "config":{"time_limit_ms":1000,"max_iterations":20,"seed":42,
                  "parallelism":1,"allow_partial":false}
    });
    if let Some(edges) = &job.precedence {
        request["jobs"][0]["precedence"] = json!(edges);
    }
    serde_json::from_value(request).unwrap()
}

#[test]
fn every_order_and_place_choice_of_one_required_job_is_reachable() {
    let mut rng = Lcg(7);
    let (mut feasible, mut missed) = (0, Vec::new());
    for case in 0..400 {
        let job = tiny_job(&mut rng, case % 2 == 0, case % 4 < 2);
        let expected = oracle(&job, 2., 60.);
        let p = tiny_problem(&job, 2., 60.);
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        let served = s.unassigned.is_empty();
        assert!(
            expected || !served,
            "case {case}: served although infeasible"
        );
        feasible += usize::from(expected);
        if expected && !served {
            missed.push(case);
        }
    }
    assert!(feasible >= 60, "only {feasible} feasible cases");
    assert!(
        missed.is_empty(),
        "{} of {feasible} missed: {missed:?}",
        missed.len()
    );
}
