#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

use core::panic::PanicInfo;

use una::{Mode, Pin, Uart, Units, irq, setup, update};

static mut TICKS: u16 = 0;

struct State {
    serial: Uart,
    last: u16,
}

#[irq(TIMER1_COMPA)]
fn timer_tick() {
    // SAFETY: the update loop reads TICKS inside a critical section and the
    // 16-bit write is not atomic on AVR, so the raw access keeps the read and
    // write in one expression without creating a `static mut` reference.
    unsafe {
        let ticks = &raw mut TICKS;
        ticks.write(ticks.read().wrapping_add(1));
    }
}

#[setup]
fn setup() -> State {
    let Ok(tx) = Pin::new(1, Mode::Input) else {
        halt();
    };
    let Ok(rx) = Pin::new(0, Mode::Input) else {
        halt();
    };
    let Ok(serial) = Uart::new(0, (tx, rx), 9_600.baud()) else {
        halt();
    };
    let mut serial = serial;
    let _ = serial.write_all(b"irq ready\r\n");

    let timer = unsafe { &*una::pac::TC1::ptr() };
    timer.tccr1a().write(|w| unsafe { w.bits(0) });
    timer.tccr1b().write(|w| unsafe { w.bits(0x0C) });
    timer.ocr1a().write(|w| unsafe { w.bits(15_624) });
    timer.timsk1().write(|w| unsafe { w.bits(0x02) });

    State { serial, last: 0 }
}

#[update]
fn update(state: &mut State) {
    let ticks = irq::free(|| unsafe { (&raw const TICKS).read() });

    if ticks != state.last {
        state.last = ticks;
        let _ = state.serial.write_all(b"IRQ\r\n");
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
