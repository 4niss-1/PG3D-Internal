use super::hitbox_selection::{choose_weighted, choose_weighted_for_roll};

#[test]
fn configured_default_distribution_is_exact_over_one_hundred_rolls() {
    let mut counts = [0u32; 4];
    for roll in 0..100 {
        let index = choose_weighted_for_roll([2, 80, 10, 8], [true; 4], roll).unwrap();
        counts[index] += 1;
    }
    assert_eq!(counts, [2, 80, 10, 8]);
}

#[test]
fn equal_weights_cover_each_bucket_and_exclude_upper_bound() {
    let weights = [1, 1, 1, 1];
    for index in 0..4 {
        assert_eq!(
            choose_weighted_for_roll(weights, [true; 4], index as u32),
            Some(index)
        );
    }
    assert_eq!(choose_weighted_for_roll(weights, [true; 4], 4), None);
}

#[test]
fn zero_weight_and_ineligible_candidates_are_skipped() {
    for roll in 0..25 {
        assert_eq!(
            choose_weighted_for_roll([100, 0, 25, 0], [false, true, true, true], roll),
            Some(2)
        );
    }
}

#[test]
fn subset_is_renormalized_over_eligible_candidates() {
    let eligible = [false, true, false, true];
    for roll in 0..80 {
        assert_eq!(
            choose_weighted_for_roll([2, 80, 10, 8], eligible, roll),
            Some(1)
        );
    }
    for roll in 80..88 {
        assert_eq!(
            choose_weighted_for_roll([2, 80, 10, 8], eligible, roll),
            Some(3)
        );
    }
}

#[test]
fn zero_total_and_no_candidates_return_none() {
    assert_eq!(choose_weighted_for_roll([0; 4], [true; 4], 0), None);
    assert_eq!(
        choose_weighted_for_roll([2, 80, 10, 8], [false; 4], 0),
        None
    );
}

#[test]
fn weights_are_clamped_to_one_hundred() {
    assert_eq!(
        choose_weighted_for_roll([500, 0, 0, 0], [true; 4], 99),
        Some(0)
    );
    assert_eq!(
        choose_weighted_for_roll([500, 0, 0, 0], [true; 4], 100),
        None
    );
}

#[test]
fn random_sampler_never_returns_disabled_or_zero_weight_candidates() {
    for _ in 0..256 {
        let selected = choose_weighted([0, 5, 0, 7], [true; 4]).unwrap();
        assert!(selected == 1 || selected == 3);
    }
}
