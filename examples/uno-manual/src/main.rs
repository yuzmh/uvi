#![no_std]
#![no_main]

use core::panic::PanicInfo;

use una::{Mode, Pin, main};

#[main]
fn run() -> ! {
    let Ok(mut led) = Pin::new(13, Mode::Output) else {
        halt();
    };

    loop {
        led.toggle();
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
