#![no_std]
#![no_main]

use core::panic::PanicInfo;

use uvi::{Mode, OutputPin, StaticPin, Timer, Units, pin, setup, update};

struct State {
    led: OutputPin<StaticPin<13>>,
    timer: Timer,
}

#[setup]
fn setup() -> State {
    State {
        led: OutputPin::new(pin!(13, Mode::Output)),
        timer: Timer::every(500.ms()),
    }
}

#[update]
fn update(state: &mut State) {
    if state.timer.ready() {
        state.led.toggle();
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
