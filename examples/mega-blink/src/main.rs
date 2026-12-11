#![no_std]
#![no_main]

use core::panic::PanicInfo;

use una::{Mode, Pin, Timer, Units, setup, update};

struct State {
    led: Pin,
    timer: Timer,
}

#[setup]
fn setup() -> State {
    let Ok(led) = Pin::new(13, Mode::Output) else {
        halt();
    };

    State {
        led,
        timer: Timer::every(500.ms()),
    }
}

#[update]
fn update(state: &mut State) {
    if state.timer.ready() {
        state.led.toggle();
    }
}

fn halt() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    halt()
}
