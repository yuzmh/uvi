use una_core::{Bytes, Time, Units};

#[test]
fn time_units_are_compact_integers() {
    const DELAY: Time = Time::from_ms(500);

    assert_eq!(500.ms(), DELAY);
    assert_eq!(DELAY.as_us(), 500_000);
    assert_eq!(2.s().as_ms(), 2_000);

    assert_eq!(1.ns(), Time::from_us(1));
    assert_eq!(1_001.ns(), Time::from_us(2));
    assert_eq!(999.us().as_us(), 999);
}

#[test]
fn time_conversions_saturate() {
    assert_eq!(Time::from_secs(u32::MAX).as_us(), u32::MAX);
    assert_eq!(Time::from_ms(u32::MAX).as_us(), u32::MAX);
    assert_eq!(Time::MAX.as_ns(), u32::MAX);
    assert_eq!(Time::ZERO.saturating_sub(1.ms()), Time::ZERO);
    assert_eq!(Time::MAX.saturating_add(1.ms()), Time::MAX);
}

#[test]
fn frequency_and_baud_units() {
    assert_eq!(16.mhz().as_hz(), 16_000_000);
    assert_eq!(16_000.khz().as_hz(), 16_000_000);
    assert_eq!(115_200.baud().as_baud(), 115_200);
    assert_eq!(1_000.hz().period(), 1.ms());
}

#[test]
fn electrical_units() {
    assert_eq!(5.v().as_mv(), 5_000);
    assert_eq!(3_300.mv().as_uv(), 3_300_000);
    assert_eq!(20.ma().as_ua(), 20_000);
    assert_eq!(1.a().as_ma(), 1_000);
    assert_eq!(250.mw().as_uw(), 250_000);
    assert_eq!(2.w().as_mw(), 2_000);
}

#[test]
fn percent_and_bytes() {
    assert_eq!(50.percent().as_percent(), 50);
    assert_eq!(101.percent().as_percent(), 100);
    assert_eq!(100.percent().as_per_mille(), 1_000);
    assert_eq!(2.kib(), Bytes::from_bytes(2_048));
    assert_eq!(1.mib().as_kib(), 1_024);
    assert_eq!(Bytes::from_bytes(1_536).as_kib(), 1);
    assert_eq!(Bytes::from_kib(u32::MAX).as_bytes(), u32::MAX);
}
