#![no_std]
#![no_main]

use core::panic::PanicInfo;

use una::{Mode, Pin, pin, setup, update};

struct State {
    led: Pin,
}

#[setup]
fn setup() -> State {
    let led = pin!(13, Mode::Output);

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
