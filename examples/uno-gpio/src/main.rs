#![no_std]
#![no_main]

use core::panic::PanicInfo;

use una::{Mode, Pin, setup, update};

struct State {
    led: Pin,
}

#[setup]
fn setup() -> State {
    let Ok(led) = Pin::new(13, Mode::Output) else {
        halt();
    };

    State { led }
}

#[update]
fn update(state: &mut State) {
    state.led.toggle();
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
