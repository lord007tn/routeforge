#[path = "../src/spatial.rs"]
mod spatial;
use spatial::{ActiveIndex, Grid, KdTree};
fn reference(points: &[[f64; 2]], q: [f64; 2], exclude: Option<usize>, k: usize) -> Vec<usize> {
    let mut x: Vec<_> = (0..points.len()).filter(|&i| exclude != Some(i)).collect();
    let distance = |i: usize| {
        let dx = q[0] - points[i][0];
        let dy = q[1] - points[i][1];
        dx.hypot(dy)
    };
    x.sort_unstable_by(|&a, &b| distance(a).total_cmp(&distance(b)).then_with(|| a.cmp(&b)));
    x.truncate(k);
    x
}
#[test]
fn exact_neighbors_match_full_scan_random_aspect_ratios_and_duplicates() {
    let mut rng = 20261016u64;
    let mut random = || {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        (rng >> 32) as u32
    };
    for scale in [0.001, 1., 10000.] {
        let points: Vec<_> = (0..1000)
            .map(|i| {
                if i % 7 == 0 {
                    [0., 0.]
                } else {
                    [(random() % 1000) as f64 * scale, (random() % 1000) as f64]
                }
            })
            .collect();
        let tree = KdTree::new(&points).unwrap();
        assert!(tree.index_storage_bytes() <= 1000 * 80);
        for i in (0..1000).step_by(17) {
            for k in [0, 1, 3, 32, 64, 1001] {
                assert_eq!(
                    tree.nearest(points[i], Some(i), k),
                    reference(&points, points[i], Some(i), k)
                );
            }
        }
    }
}
#[test]
fn all_coincident_points_keep_deterministic_ids_without_quadratic_tie_visits() {
    let points = vec![[3., 4.]; 10000];
    let tree = KdTree::new(&points).unwrap();
    let (found, visits) = tree.nearest_with_visits([3., 4.], Some(12), 32);
    assert_eq!(found, reference(&points, [3., 4.], Some(12), 32));
    assert!(visits < 256, "{visits}");
}
#[test]
fn elongated_city_bands_recover_neighbors_missing_from_x_rank_pool() {
    let points: Vec<_> = (0..4000)
        .map(|i| [(i % 40) as f64, (i / 40) as f64 * 100.])
        .collect();
    let tree = KdTree::new(&points).unwrap();
    let query = 2010;
    let nearest = tree.nearest(points[query], Some(query), 32);
    assert_eq!(nearest, reference(&points, points[query], Some(query), 32));
    let mut x: Vec<_> = (0..points.len()).collect();
    x.sort_unstable_by(|&a, &b| points[a][0].total_cmp(&points[b][0]));
    let pos = x.iter().position(|&i| i == query).unwrap();
    let pool = &x[pos.saturating_sub(96)..(pos + 97).min(x.len())];
    assert!(nearest.iter().filter(|i| pool.contains(i)).count() < 16);
}
#[test]
fn arbitrary_queries_empty_small_and_nonfinite_inputs_are_handled() {
    let empty = KdTree::new(&[]).unwrap();
    assert!(empty.nearest([0., 0.], None, 8).is_empty());
    let points = [[0., 0.], [1., 2.], [-1., -2.], [1., 2.]];
    let tree = KdTree::new(&points).unwrap();
    for q in [[1., 1.], [-100., 500.], [0., 0.]] {
        assert_eq!(tree.nearest(q, None, 99), reference(&points, q, None, 99));
    }
    assert!(KdTree::new(&[[f64::NAN, 0.]]).is_none());
    assert!(tree.nearest([f64::INFINITY, 0.], None, 2).is_empty());
    let enormous = [[1e200, 0.], [2e200, 0.], [0., 3e200]];
    let safe = KdTree::new(&enormous).unwrap();
    assert_eq!(safe.nearest([0., 0.], None, 3), vec![0, 1, 2]);
}

#[test]
fn deletion_nearest_tour_matches_full_scan_including_late_empty_subtrees() {
    let points: Vec<_> = (0..2000)
        .map(|i| {
            if i % 5 == 0 {
                [0., 0.]
            } else {
                [(i * 139 % 1103) as f64, (i * 47 % 1087) as f64]
            }
        })
        .collect();
    let mut tree = ActiveIndex::new(&points).unwrap();
    let mut remaining = vec![true; points.len()];
    for i in (0..points.len()).step_by(11) {
        assert!(tree.remove(i));
        assert!(!tree.remove(i));
        remaining[i] = false;
    }
    assert!(!tree.remove(points.len()));
    let mut q = [0., 0.];
    for _ in 0..remaining.iter().filter(|&&b| b).count() {
        let expected = (0..points.len())
            .filter(|&i| remaining[i])
            .min_by(|&a, &b| {
                let d = |i: usize| (q[0] - points[i][0]).hypot(q[1] - points[i][1]);
                d(a).total_cmp(&d(b)).then(a.cmp(&b))
            })
            .unwrap();
        assert_eq!(tree.take_nearest(q), Some(expected));
        remaining[expected] = false;
        q = points[expected];
    }
    assert_eq!(tree.take_nearest(q), None);
    assert_eq!(tree.take_nearest([f64::NAN, 0.]), None);
}

#[test]
fn rounded_deletion_matches_full_scan_both_index_tie_policies() {
    let points: Vec<_> = (0..600)
        .map(|i| [(i * 29 % 113) as f64 / 100., (i * 61 % 109) as f64 / 100.])
        .collect();
    for (step, prefer_high) in [0.1, 1., 100.]
        .into_iter()
        .flat_map(|s| [(s, false), (s, true)])
    {
        let mut tree = ActiveIndex::new(&points).unwrap();
        let mut remaining = vec![true; points.len()];
        let mut q = [0., 0.];
        for _ in 0..points.len() {
            let expected = (0..points.len())
                .filter(|&i| remaining[i])
                .min_by(|&a, &b| {
                    let d = |i: usize| {
                        ((q[0] - points[i][0]).hypot(q[1] - points[i][1]) / step).round() * step
                    };
                    d(a).total_cmp(&d(b))
                        .then_with(|| if prefer_high { b.cmp(&a) } else { a.cmp(&b) })
                })
                .unwrap();
            assert_eq!(
                tree.take_nearest_ranked(q, Some(step), prefer_high),
                Some(expected)
            );
            remaining[expected] = false;
            q = points[expected];
        }
    }
}

#[test]
fn grid_rings_visit_every_point_once_and_never_skip_a_nearer_cell() {
    let mut rng = 20261113u64;
    let mut random = || {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        (rng >> 33) as f64 / (1u64 << 31) as f64
    };
    // A square, a thin strip, a line and a single repeated point.
    for (w, h) in [(1000., 1000.), (100000., 3.), (500., 0.), (0., 0.)] {
        let points: Vec<[f64; 2]> = (0..2000)
            .map(|_| [random() * w - 7., random() * h + 11.])
            .collect();
        let grid = Grid::new(&points, 2).unwrap();
        assert!(grid.cells() <= (4 * points.len()).max(16));
        assert!(points.iter().all(|p| grid.index(*p) < grid.cells()));
        for query in [points[17], [-1e9, 1e9], [w / 2., h / 2.]] {
            let cell = grid.cell(query);
            let mut seen = vec![0u32; points.len()];
            let mut radius = 0;
            loop {
                let mut nearest = f64::INFINITY;
                let inside = grid.ring(cell, radius, |i| {
                    seen[i as usize] += 1;
                    let p = points[i as usize];
                    nearest = nearest.min((p[0] - query[0]).hypot(p[1] - query[1]));
                });
                if !inside {
                    break;
                }
                // A query inside the grid: every point of ring r is at least
                // r - 1 whole cells away.
                if query == points[17] && radius > 0 {
                    assert!(nearest + 1e-6 >= (radius as f64 - 1.) * grid.side());
                }
                radius += 1;
            }
            assert!(seen.iter().all(|&n| n == 1), "every point exactly once");
        }
    }
    assert!(Grid::new(&[], 2).is_none());
    assert!(Grid::new(&[[f64::NAN, 0.]], 2).is_none());
}
