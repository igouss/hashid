//! Choosing how much entropy an ID needs.

use crate::domain::config::IdConfig;
use crate::domain::length::HashLength;

/// The shortest hash length whose collision probability, at this `population`,
/// stays under the configured bound.
///
/// This is the birthday problem. With a base36 hash of `len` characters there
/// are `36^len` distinct values, and drawing `n` of them at random collides
/// with probability roughly
///
/// ```text
/// P(collision) ≈ 1 - e^(-n² / 2·36^len)
/// ```
///
/// We walk `min..=max` and return the first length that brings `P` under
/// [`IdConfig::max_collision_prob`], falling back to `max` if none does. At the
/// defaults (3–8 chars, 25% bound) that means a young dataset gets 3-character
/// IDs a human can retype, and a dataset of a million records has silently
/// widened to 8.
///
/// A non-trivial collision probability is *fine* here, and that is the design:
/// the generator checks every candidate against the registry anyway. This
/// function only decides how often that check has to do real work — it is not
/// the thing that guarantees uniqueness.
fn usize_to_f64_lossless(value: usize) -> f64 {
    let hi = u32::try_from(value.checked_shr(32).unwrap_or(0)).unwrap_or(u32::MAX);
    let lo = u32::try_from(value & 0xffff_ffff).unwrap_or(u32::MAX);
    f64::from(hi).mul_add(4_294_967_296.0, f64::from(lo))
}

pub(crate) fn optimal_length(config: &IdConfig, population: usize) -> HashLength {
    let n: f64 = usize_to_f64_lossless(population);

    for length in config.min_hash_length().get()..=config.max_hash_length().get() {
        let exp = i32::from(u8::try_from(length).unwrap_or(u8::MAX));
        let space: f64 = 36_f64.powi(exp);
        let collision_prob: f64 = 1.0 - (-n * n / (2.0 * space)).exp();
        if collision_prob < config.max_collision_prob() {
            return HashLength::clamped(length);
        }
    }

    config.max_hash_length()
}
