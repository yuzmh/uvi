#![cfg(feature = "pid")]

use una_core::Pid;

#[test]
fn proportional_gain_uses_q8() {
    let mut pid = Pid::new(256, 0, 0);

    assert_eq!(pid.update(100, 0, 10), 100);
    assert_eq!(pid.update(-100, 0, 10), -100);

    pid.set_gains(128, 0, 0);
    assert_eq!(pid.update(100, 0, 10), 50);
}

#[test]
fn integral_gain_accumulates_over_time() {
    let mut pid = Pid::new(0, 256, 0);

    assert_eq!(pid.update(10, 0, 1_000), 10);
    assert_eq!(pid.integral(), 10);
    assert_eq!(pid.update(10, 0, 1_000), 20);
}

#[test]
fn zero_interval_keeps_the_integral() {
    let mut pid = Pid::new(0, 256, 0);

    assert_eq!(pid.update(10, 0, 1_000), 10);
    assert_eq!(pid.update(10, 0, 0), 10);
    assert_eq!(pid.integral(), 10);
}

#[test]
fn derivative_acts_on_the_measurement() {
    let mut pid = Pid::new(0, 0, 256);

    assert_eq!(pid.update(0, 0, 10), 0);
    assert_eq!(pid.update(0, 10, 10), -1_000);
    assert_eq!(pid.update(0, 10, 10), 0);
}

#[test]
fn output_is_clamped() {
    let mut pid = Pid::new(256, 0, 0);
    pid.set_output_limits(-50, 50);

    assert_eq!(pid.update(1_000, 0, 10), 50);
    assert_eq!(pid.update(-1_000, 0, 10), -50);
}

#[test]
fn integral_is_clamped() {
    let mut pid = Pid::new(0, 256, 0);
    pid.set_integral_limits(-5, 5);

    assert_eq!(pid.update(100, 0, 1_000), 5);
    assert_eq!(pid.integral(), 5);
}

#[test]
fn reset_clears_the_history() {
    let mut pid = Pid::new(0, 256, 0);

    assert_eq!(pid.update(10, 0, 1_000), 10);
    pid.reset();
    assert_eq!(pid.integral(), 0);
}
