#![cfg(feature = "encoder")]

use uvi_core::Encoder;

#[test]
fn forward_quadrature_sequence_counts_four_quarter_steps() {
    let mut encoder = Encoder::new();

    assert_eq!(encoder.update(false, true), 1);
    assert_eq!(encoder.update(true, true), 1);
    assert_eq!(encoder.update(true, false), 1);
    assert_eq!(encoder.update(false, false), 1);
    assert_eq!(encoder.position(), 4);
    assert_eq!(encoder.detents(), 1);
}

#[test]
fn backward_sequence_is_detected() {
    let mut encoder = Encoder::new();

    assert_eq!(encoder.update(true, false), -1);
    assert_eq!(encoder.update(true, true), -1);
    assert_eq!(encoder.update(false, true), -1);
    assert_eq!(encoder.update(false, false), -1);
    assert_eq!(encoder.position(), -4);
}

#[test]
fn invalid_jump_is_ignored() {
    let mut encoder = Encoder::new();

    assert_eq!(encoder.update(true, true), 0);
    assert_eq!(encoder.position(), 0);
    assert_eq!(encoder.update(true, false), 1);
    assert_eq!(encoder.position(), 1);
}

#[test]
fn reverse_flag_inverts_the_direction() {
    let mut encoder = Encoder::new();
    encoder.set_reverse(true);

    assert_eq!(encoder.update(false, true), -1);
    assert_eq!(encoder.position(), 1);
}

#[test]
fn reset_clears_the_position() {
    let mut encoder = Encoder::new();

    encoder.update(false, true);
    encoder.reset();
    assert_eq!(encoder.position(), 0);
}
