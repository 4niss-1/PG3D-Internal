use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Selects an eligible index using relative weights. Filtering happens before sampling.
pub(super) fn choose_weighted(weights: [u32; 4], eligible: [bool; 4]) -> Option<usize> {
    let total = total_weight(weights, eligible);
    if total == 0 {
        return None;
    }
    choose_weighted_for_roll(weights, eligible, random_below(total))
}

/// Deterministic sampler used by tests.
pub(super) fn choose_weighted_for_roll(
    weights: [u32; 4],
    eligible: [bool; 4],
    roll: u32,
) -> Option<usize> {
    let total = total_weight(weights, eligible);
    if total == 0 || roll >= total {
        return None;
    }

    let mut ticket = roll;
    for index in 0..4 {
        if !eligible[index] {
            continue;
        }
        let weight = weights[index].min(100);
        if ticket < weight {
            return Some(index);
        }
        ticket -= weight;
    }
    None
}

fn total_weight(weights: [u32; 4], eligible: [bool; 4]) -> u32 {
    (0..4)
        .filter(|index| eligible[*index])
        .map(|index| weights[index].min(100))
        .sum()
}

fn random_below(upper: u32) -> u32 {
    let range = (u32::MAX as u64) + 1;
    let limit = range - (range % upper as u64);
    loop {
        let value = next_random_u32();
        if (value as u64) < limit {
            return value % upper;
        }
    }
}

fn next_random_u32() -> u32 {
    static STATE: OnceLock<AtomicU64> = OnceLock::new();
    let state = STATE.get_or_init(|| {
        let time_seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let seed = time_seed ^ ((std::process::id() as u64) << 32) ^ 0x9E37_79B9_7F4A_7C15;
        AtomicU64::new(seed.max(1))
    });

    let mut current = state.load(Ordering::Relaxed);
    loop {
        let mut next = current;
        next ^= next >> 12;
        next ^= next << 25;
        next ^= next >> 27;
        match state.compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return (next.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32,
            Err(observed) => current = observed,
        }
    }
}
