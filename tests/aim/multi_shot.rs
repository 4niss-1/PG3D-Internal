use super::multi_shot::{dispatch_shots, is_repeated_shot, repeat_eligible};
use std::cell::Cell;

#[test]
fn emits_configured_shots_before_returning_and_never_queues_work() {
    let mut shots = 0;
    dispatch_shots(true, 2, || true, || shots += 1);
    assert_eq!(shots, 2);
    dispatch_shots(false, 2, || true, || shots += 1);
    assert_eq!(shots, 3);
}

#[test]
fn nested_emission_paths_do_not_multiply_the_burst() {
    let mut shots = 0;
    dispatch_shots(
        true,
        2,
        || true,
        || {
            dispatch_shots(
                true,
                2,
                || true,
                || {
                    dispatch_shots(true, 2, || true, || shots += 1);
                },
            );
        },
    );
    assert_eq!(shots, 2);
    dispatch_shots(true, 2, || true, || shots += 1);
    assert_eq!(shots, 4);
}

#[test]
fn weapon_change_unload_or_death_can_cancel_second_emission() {
    let live = Cell::new(true);
    let mut shots = 0;
    dispatch_shots(
        true,
        2,
        || live.get(),
        || {
            shots += 1;
            live.set(false);
        },
    );
    assert_eq!(shots, 1);
}

#[test]
fn panic_restores_reentry_guard() {
    let result = std::panic::catch_unwind(|| {
        dispatch_shots(true, 2, || true, || panic!("native fixture failed"));
    });
    assert!(result.is_err());
    let mut shots = 0;
    dispatch_shots(true, 2, || true, || shots += 1);
    assert_eq!(shots, 2);
}

#[test]
fn repeated_shot_flag_is_active_only_during_second_emission() {
    assert!(!is_repeated_shot());
    let mut flags = Vec::new();
    dispatch_shots(true, 2, || true, || flags.push(is_repeated_shot()));
    assert_eq!(flags, vec![false, true]);
    assert!(!is_repeated_shot());
}

#[test]
fn repeat_eligibility_is_independent_of_aim_profile() {
    assert!(repeat_eligible(2, true, true, true, true));
    assert!(repeat_eligible(10, true, true, true, true));
}

#[test]
fn repeat_eligibility_requires_a_live_local_equipped_weapon_with_ammo() {
    assert!(!repeat_eligible(1, true, true, true, true));
    assert!(!repeat_eligible(2, false, true, true, true));
    assert!(!repeat_eligible(2, true, false, true, true));
    assert!(!repeat_eligible(2, true, true, false, true));
    assert!(!repeat_eligible(2, true, true, true, false));
}
