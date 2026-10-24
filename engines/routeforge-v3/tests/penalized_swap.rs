use routeforge::{Problem, penalized_population as penalty};
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn independent_full_gap_choices_match_cartesian_directed_time_window_oracle() {
    for seed in 0..8 {
        let p:Problem=serde_json::from_value(json!({
            "locations":(0..7).map(|i|i.to_string()).collect::<Vec<_>>(),"resources":["units"],
            "travel":{"kind":"matrix",
                "distances_m":(0..7).map(|a|(0..7).map(|b|if a==b{0.}else{((a*17+b*13+seed*7)%29+1) as f64}).collect::<Vec<_>>()).collect::<Vec<_>>(),
                "durations_s":(0..7).map(|a|(0..7).map(|b|if a==b{0.}else{((a*3+b*11+seed)%9+1) as f64}).collect::<Vec<_>>()).collect::<Vec<_>>()},
            "vehicles":(0..2).map(|v|json!({"id":format!("v{v}"),"start":0,"end":0,"capacity":[3.],"fixed_start":true,"shift":{"start_s":0.,"end_s":70.}})).collect::<Vec<_>>(),
            "jobs":(0..6).map(|j|json!({"id":format!("j{j}"),"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
                "places":[{"location":j+1,"service_s":(j%3) as f64,"windows":[{"start_s":(j*3) as f64,"end_s":(j*3+15) as f64}]}]}]})).collect::<Vec<_>>()
        })).unwrap();
        p.validate().unwrap();
        let weights = penalty::Penalties {
            capacity: vec![2.],
            time_warp: 3.,
        };
        let original = vec![vec![0, 1, 2], vec![3, 4, 5]];
        for jobs in [[0, 3], [1, 5], [2, 4]] {
            let result = penalty::swap_star_candidate(
                &p,
                &original,
                jobs,
                &weights,
                Instant::now() + Duration::from_secs(1),
            )
            .unwrap();
            let actual: f64 = result
                .iter()
                .map(|r| {
                    penalty::score_route(&p, r, &weights)
                        .unwrap()
                        .penalized(&weights)
                })
                .sum();
            let mut left = original[0].clone();
            left.retain(|j| *j != jobs[0]);
            let mut right = original[1].clone();
            right.retain(|j| *j != jobs[1]);
            let mut expected = f64::INFINITY;
            // Cartesian oracle independently explores every pair of placement
            // positions, including gaps invalidated by service/windows.
            for i in 0..=left.len() {
                for j in 0..=right.len() {
                    let mut a = left.clone();
                    a.insert(i, jobs[1]);
                    let mut b = right.clone();
                    b.insert(j, jobs[0]);
                    let cost = penalty::score_route(&p, &a, &weights)
                        .unwrap()
                        .penalized(&weights)
                        + penalty::score_route(&p, &b, &weights)
                            .unwrap()
                            .penalized(&weights);
                    expected = expected.min(cost);
                }
            }
            assert!((actual - expected).abs() < 1e-6, "seed{seed},jobs{jobs:?}");
            let mut selected: Vec<_> = result.into_iter().flatten().collect();
            selected.sort_unstable();
            assert_eq!(selected, vec![0, 1, 2, 3, 4, 5]);
        }
        assert!(
            penalty::swap_star_candidate(&p, &original, [0, 3], &weights, Instant::now()).is_none()
        );
        assert!(
            penalty::swap_star_candidate(
                &p,
                &original,
                [0, 1],
                &weights,
                Instant::now() + Duration::from_secs(1)
            )
            .is_none()
        );
    }
}
