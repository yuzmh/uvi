#![no_std]
#![no_main]

use core::panic::PanicInfo;

use uvi::{Timer, Uart, Units, setup, uart, update};

struct State {
    uart: Uart<32>,
    timer: Timer,
}

#[setup]
fn setup() -> State {
    State {
        uart: uart!(0, 115_200.baud()),
        timer: Timer::every(1.s()),
    }
}

#[update]
fn update(state: &mut State) {
    if state.timer.ready() {
        state.uart.write_all(b"hello from uvi\r\n").unwrap();
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
