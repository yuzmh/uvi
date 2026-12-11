#![cfg(feature = "math")]

use una_core::math::{abs, clamp, deadband, lerp, map, map_clamped, sign, wrap};

#[test]
fn clamp_handles_reversed_bounds() {
    assert_eq!(clamp(5, 0, 10), 5);
    assert_eq!(clamp(-5, 0, 10), 0);
    assert_eq!(clamp(15, 0, 10), 10);
    assert_eq!(clamp(5, 10, 0), 5);
}

#[test]
fn map_scales_and_extrapolates() {
    assert_eq!(map(512, 0, 1_023, 0, 255), 127);
    assert_eq!(map(0, 0, 10, 100, 200), 100);
    assert_eq!(map(20, 0, 10, 100, 200), 300);
    assert_eq!(map(5, 5, 5, 42, 100), 42);
}

#[test]
fn map_clamped_stays_inside_the_output_range() {
    assert_eq!(map_clamped(-10, 0, 10, 0, 100), 0);
    assert_eq!(map_clamped(30, 0, 10, 0, 100), 100);
    assert_eq!(map_clamped(5, 0, 10, 0, 100), 50);
}

#[test]
fn lerp_interpolates_and_rejects_a_zero_denominator() {
    assert_eq!(lerp(0, 100, 1, 4), 25);
    assert_eq!(lerp(100, 0, 3, 4), 25);
    assert_eq!(lerp(7, 9, 1, 0), 7);
}

#[test]
fn deadband_removes_small_values() {
    assert_eq!(deadband(3, 5), 0);
    assert_eq!(deadband(-5, 5), 0);
    assert_eq!(deadband(12, 5), 7);
    assert_eq!(deadband(-12, 5), -7);
}

#[test]
fn wrap_handles_negative_values() {
    assert_eq!(wrap(7, 4), 3);
    assert_eq!(wrap(-1, 4), 3);
    assert_eq!(wrap(-5, 4), 3);
    assert_eq!(wrap(3, 0), 0);
}

#[test]
fn sign_and_abs_are_saturating() {
    assert_eq!(sign(-2), -1);
    assert_eq!(sign(0), 0);
    assert_eq!(sign(9), 1);
    assert_eq!(abs(-9), 9);
    assert_eq!(abs(i32::MIN), i32::MAX);
}
