#![no_std]
#![no_main]

use core::panic::PanicInfo;

use uvi::{Mode, Timer, Uart, Units, pin, setup, update};

struct State {
    uart: Uart<32, 32>,
    timer: Timer,
}

#[setup]
fn setup() -> State {
    let tx = pin!(1, Mode::Input);
    let rx = pin!(0, Mode::Input);

    State {
        uart: Uart::<32, 32>::new(0, tx, rx, 115_200.baud()).unwrap(),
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
