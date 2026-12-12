//! Hand-made cases for the search module's pure parts and the path-node pool (cargo test, on the host). The
//! expected values are worked out from the C++ by hand; the comparison against the C++ itself is the replay harness
//! (tools/pathfinding-replay.mjs) and the check mode.

use super::*;
use std::sync::Mutex;

// The functions write the C++-style globals: one test at a time.
static LOCK: Mutex<()> = Mutex::new(());

/// ai_path_pool_init (C++, not ported): threads the pool backwards, peak 500.
unsafe fn pool_init() {
    let nodes = addr_of_mut!(ai_path_nodes) as *mut ai_path;
    let mut prev: *mut ai_path = null_mut();
    for i in 0..AI_PATH_MAX_NODES {
        (*nodes.add(i)).next = prev;
        prev = nodes.add(i);
    }
    ai_path_free_list = prev;
    ai_path_used = 0;
    ai_path_peak_used = 500;
}

#[test]
fn pool_alloc_free() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        pool_init();
        let nodes = addr_of_mut!(ai_path_nodes) as *mut ai_path;
        let a = rs_ai_path_alloc_node();
        assert_eq!(a, nodes.add(AI_PATH_MAX_NODES - 1)); // the last node heads the free list
        assert!((*a).next.is_null());
        assert_eq!(ai_path_used, 1);
        assert_eq!(ai_path_peak_used, 500);
        let b = rs_ai_path_alloc_node();
        assert_eq!(b, nodes.add(AI_PATH_MAX_NODES - 2));
        (*a).next = b;
        rs_ai_path_free(a);
        assert_eq!(ai_path_used, 0);
        // freed in list order: b ends on top
        assert_eq!(ai_path_free_list, b);
        assert_eq!(rs_ai_path_pop_node(null_mut()), null_mut());
        // exhaust: 1000 nodes, then the message and NULL; the peak follows
        let before = POOL_EMPTY_CALLS;
        for _ in 0..AI_PATH_MAX_NODES {
            assert!(!rs_ai_path_alloc_node().is_null());
        }
        assert!(rs_ai_path_alloc_node().is_null());
        assert_eq!(POOL_EMPTY_CALLS, before + 1);
        assert_eq!(ai_path_peak_used, 1000);
    }
}

#[test]
fn node_create_costs() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        pool_init();
        let goal = vector3 { x: 10.0, y: 2.0, z: 0.0 };
        let g = rs_ai_path_node_create_b(&goal, 3, null_mut());
        assert_eq!((*g).cost, 0.0);
        assert_eq!((*g).pos.y, 2.0);
        // length_quick of (10, 0, 0) is 10; of (3, 0, 4): 4 + 1.5 * (3 / 4) = 5.125
        (*g).cost = 1.0;
        let p = vector2 { x: 7.0, y: -4.0 };
        (*ai_path_free_list).pos.y = 99.0; // the stale height node_create keeps
        let n = rs_ai_path_node_create(&p, 1, g);
        assert_eq!((*n).cost, 5.125 + 1.0);
        assert_eq!((*n).pos.y, 99.0);
        assert_eq!((*n).pos.x, 7.0);
        assert_eq!((*n).pos.z, -4.0);
        assert_eq!((*n).next, g);
        assert_eq!((*n).layer, 1);
    }
}

#[test]
fn vector_helpers() {
    // length_quick sorts the absolute components
    assert_eq!(v3_length_quick(&vector3 { x: -1.0, y: 8.0, z: 2.0 }), 8.0 + 1.5 * (2.0 / 4.0 + 1.0 / 8.0));
    // normalize_safe of zero is (1, 0, 0)
    let mut z = vector3::default();
    v3_normalize_safe(&mut z);
    assert_eq!((z.x, z.y, z.z), (1.0, 0.0, 0.0));
    unsafe {
        // the closest point to (2, 5) on (0, 0)-(4, 0) is (2, 0), distance^2 25; past the end it clamps
        let (a, b) = (v2(0.0, 0.0), v2(4.0, 0.0));
        let mut out = v2(-1.0, -1.0);
        assert_eq!(closest_point_on_segment(&v2(2.0, 5.0), &a, &b, &mut out), 25.0);
        assert_eq!((out.x, out.y), (2.0, 0.0));
        assert_eq!(closest_point_on_segment(&v2(9.0, 0.0), &a, &b, &mut out), 25.0);
        assert_eq!((out.x, out.y), (4.0, 0.0));
        // a segment from (-2, 0) to (2, 0) against a circle of radius 1 round the origin: t = 0.25
        let mut t = -1.0;
        assert!(segment_circle_intersect(&v2(-2.0, 0.0), &v2(2.0, 0.0), &v2(0.0, 0.0), 1.0, &mut t));
        assert_eq!(t, 0.25);
        // starting inside: t = 0
        assert!(segment_circle_intersect(&v2(0.5, 0.0), &v2(2.0, 0.0), &v2(0.0, 0.0), 1.0, &mut t));
        assert_eq!(t, 0.0);
        // missing it
        assert!(!segment_circle_intersect(&v2(-2.0, 3.0), &v2(2.0, 3.0), &v2(0.0, 0.0), 1.0, &mut t));
    }
}

#[test]
fn node_index_and_search_id() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        let mut pts = [vector2::default(); 8];
        pf_nodes = pts.as_mut_ptr();
        assert_eq!(rs_pf_node_index(pts.as_ptr().add(5)), 5);
        pf_nodes = null_mut();
        pf_search_id = 41;
        assert_eq!(rs_pf_next_search_id(), 42);
        assert_eq!(pf_search_id, 42);
    }
}
