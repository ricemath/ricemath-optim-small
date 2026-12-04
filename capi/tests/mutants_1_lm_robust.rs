//! Kills the mutants of `rm_optimsmall_lm_robust_work_len` (always 0 or always 1).
use ricemath_optim_small::lm::lm_robust_work_len;
use ricemath_optim_small_capi::rm_optimsmall_lm_robust_work_len;

#[test]
fn robust_work_len_matches_core_for_many_sizes() {
    for m in [0_usize, 1, 2, 3, 4, 8, 100] {
        for n in [0_usize, 1, 2, 5, 9] {
            assert_eq!(
                rm_optimsmall_lm_robust_work_len(m, n),
                lm_robust_work_len(m, n),
                "m={m} n={n}"
            );
        }
    }
}

#[test]
fn robust_work_len_known_nonconstant_values() {
    let a = rm_optimsmall_lm_robust_work_len(3, 2);
    let b = rm_optimsmall_lm_robust_work_len(8, 2);
    assert!(a > 1);
    assert!(b > a);
    assert_eq!(a, lm_robust_work_len(3, 2));
}

#[test]
fn robust_work_len_saturates_like_core() {
    for (m, n) in [
        (usize::MAX, 0),
        (0, usize::MAX),
        (usize::MAX, 2),
        (2, usize::MAX),
        (usize::MAX, usize::MAX),
    ] {
        assert_eq!(
            rm_optimsmall_lm_robust_work_len(m, n),
            lm_robust_work_len(m, n),
            "m={m} n={n}"
        );
        assert_eq!(rm_optimsmall_lm_robust_work_len(m, n), usize::MAX);
    }
}
