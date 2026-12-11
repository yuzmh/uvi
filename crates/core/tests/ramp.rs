#![cfg(feature = "ramp")]

use una_core::Ramp;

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
