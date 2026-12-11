#![no_std]
#![no_main]

use core::panic::PanicInfo;

use una::{setup, update, Mode, Pin, Timer, Units, Uart};

struct State {
    serial: Uart,
    timer: Timer,
}

#[setup]
fn setup() -> State {
    let Ok(tx) = Pin::new(1, Mode::Input) else {
        halt();
    };
    let Ok(rx) = Pin::new(0, Mode::Input) else {
        halt();
    };
    let Ok(mut serial) = Uart::new(0, (tx, rx), 9_600.baud()) else {
        halt();
    };
    let _ = serial.write_all(b"una mega\r\n");

    State {
        serial,
        timer: Timer::every(1.s()),
    }
}

#[update]
fn update(state: &mut State) {
    if state.timer.ready() {
        let _ = state.serial.write_all(b"una mega\r\n");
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
