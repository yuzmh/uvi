use uvi_core::Schedule;

#[test]
fn periodic_schedule_fires_on_deadline() {
    let mut schedule = Schedule::every(1_000, 500);

    assert!(!schedule.ready(1_499));
    assert!(schedule.ready(1_500));
    assert!(!schedule.ready(1_999));
    assert!(schedule.ready(2_000));
}

#[test]
fn periodic_schedule_resynchronizes_after_a_long_stall() {
    let mut schedule = Schedule::every(0, 100);

    assert!(schedule.ready(1_000));
    assert_eq!(schedule.deadline(), 1_100);
    assert!(!schedule.ready(1_099));
}

#[test]
fn one_shot_schedule_fires_once() {
    let mut schedule = Schedule::after(100, 50);

    assert!(!schedule.ready(149));
    assert!(schedule.ready(150));
    assert!(!schedule.is_active());
    assert!(!schedule.ready(1_000));
}

#[test]
fn zero_delay_is_ready_immediately() {
    let mut schedule = Schedule::after(42, 0);

    assert!(schedule.ready(42));
    assert!(!schedule.ready(43));
}

#[test]
fn reset_restarts_both_kinds() {
    let mut one_shot = Schedule::after(0, 10);
    assert!(one_shot.ready(10));

    one_shot.reset(100);
    assert!(!one_shot.ready(109));
    assert!(one_shot.ready(110));

    let mut periodic = Schedule::every(0, 10);
    assert!(periodic.ready(10));

    periodic.reset(100);
    assert!(!periodic.ready(109));
    assert!(periodic.ready(110));
}

#[test]
fn stop_prevents_firing_until_reset() {
    let mut schedule = Schedule::every(0, 10);

    schedule.stop();
    assert!(!schedule.ready(1_000));
    schedule.reset(1_000);
    assert!(!schedule.ready(1_009));
    assert!(schedule.ready(1_010));
}

#[test]
fn period_changes_preserve_the_kind() {
    let mut schedule = Schedule::every(0, 10);

    schedule.set_period(100, 20);
    assert!(schedule.is_periodic());
    assert_eq!(schedule.period_ms(), 20);
    assert!(schedule.ready(120));
}

#[test]
fn clock_wraparound_is_handled() {
    let start = u32::MAX - 100;
    let mut schedule = Schedule::after(start, 200);

    assert!(!schedule.ready(u32::MAX));
    assert!(schedule.ready(99));

    let mut periodic = Schedule::every(u32::MAX - 10, 20);
    assert!(periodic.ready(9));
    assert!(periodic.ready(29));
}
