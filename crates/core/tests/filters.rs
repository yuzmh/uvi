#![cfg(feature = "filter")]

use uvi_core::filter::{Ema, Hysteresis, Median, MovingAverage};

#[test]
fn ema_converges_toward_the_sample() {
    let mut filter = Ema::new(1);

    assert_eq!(filter.update(100), 50);
    assert_eq!(filter.update(100), 75);
    assert_eq!(filter.value(), 75);
}

#[test]
fn ema_reset_jumps_to_the_value() {
    let mut filter = Ema::new(4);

    filter.reset(50);
    assert_eq!(filter.value(), 50);
}

#[test]
fn moving_average_uses_the_filled_window() {
    let mut filter = MovingAverage::<4>::new();

    assert_eq!(filter.len(), 0);
    assert_eq!(filter.update(10), 10);
    assert_eq!(filter.update(20), 15);
    assert_eq!(filter.update(30), 20);
    assert_eq!(filter.update(40), 25);
    assert_eq!(filter.update(50), 35);
    assert_eq!(filter.len(), 4);
}

#[test]
fn moving_average_handles_a_zero_window() {
    let mut filter = MovingAverage::<0>::new();

    assert_eq!(filter.update(10), 0);
    assert!(filter.is_empty());
}

#[test]
fn median_rejects_an_outlier() {
    let mut filter = Median::<5>::new();

    for sample in [10, 11, 9, 10, 1_000] {
        filter.update(sample);
    }

    assert_eq!(filter.update(10), 10);
}

#[test]
fn hysteresis_uses_both_thresholds() {
    let mut switch = Hysteresis::new(40, 60);

    assert!(!switch.update(50));
    assert!(switch.update(61));
    assert!(switch.update(50));
    assert!(!switch.update(39));
}

#[test]
fn hysteresis_swaps_reversed_bounds() {
    let mut switch = Hysteresis::new(60, 40);

    assert!(switch.update(61));
    assert!(!switch.update(39));
}
