#![cfg(feature = "ramp")]

use una_core::{Ramp, Slew};

#[test]
fn ramp_moves_by_one_step() {
    let mut ramp = Ramp::new(3);

    assert_eq!(ramp.update(10), 3);
    assert_eq!(ramp.update(10), 6);
    assert_eq!(ramp.update(10), 9);
    assert_eq!(ramp.update(10), 10);
    assert_eq!(ramp.update(10), 10);
}

#[test]
fn ramp_handles_negative_targets() {
    let mut ramp = Ramp::new(2);

    assert_eq!(ramp.update(-5), -2);
    assert_eq!(ramp.update(-5), -4);
    assert_eq!(ramp.update(-5), -5);
}

#[test]
fn slew_is_time_based() {
    let mut slew = Slew::new(1_000);

    assert_eq!(slew.update(1_000, 100), 100);
    assert_eq!(slew.update(1_000, 100), 200);
    assert_eq!(slew.update(1_000, 0), 200);
    assert_eq!(slew.update(0, 100), 100);
}

#[test]
fn reset_jumps_without_ramping() {
    let mut ramp = Ramp::new(10);
    ramp.reset(42);
    assert_eq!(ramp.value(), 42);
    assert_eq!(ramp.update(42), 42);

    let mut slew = Slew::new(10);
    slew.reset(-7);
    assert_eq!(slew.value(), -7);
}
