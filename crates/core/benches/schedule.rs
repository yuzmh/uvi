#![feature(test)]

extern crate test;

use test::{Bencher, black_box};
use uvi_core::{Schedule, Time};

#[bench]
fn schedule_ready(bench: &mut Bencher) {
    let mut schedule = Schedule::every(0, 1);

    bench.iter(|| {
        black_box(schedule.ready(black_box(1)));
    });
}

#[bench]
fn time_to_milliseconds(bench: &mut Bencher) {
    let time = Time::from_us(123_456);

    bench.iter(|| {
        black_box(black_box(time).as_ms());
    });
}
