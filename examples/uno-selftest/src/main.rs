#![no_std]
#![no_main]

use core::panic::PanicInfo;

use una::{Clock, Flash, HwTimer, Mode, Pin, Pwm, Timer, Uart, Units, setup, update};

struct State {
    serial: Uart,
    led: Pin,
    open: Pin,
    pull: Pin,
    timer: Timer,
    pwm: Pwm,
    hw_timer: HwTimer,
    finished: bool,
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
    let Ok(led) = Pin::new(13, Mode::Output) else {
        halt();
    };
    let Ok(open) = Pin::new(8, Mode::OutputOpenDrain) else {
        halt();
    };
    let Ok(pull) = Pin::new(7, Mode::OutputOpenDrainPullup) else {
        halt();
    };

    if Pin::new(6, Mode::InputPulldown).is_ok() {
        halt();
    }

    let Ok(_input) = Pin::new(6, Mode::Input) else {
        halt();
    };
    let Ok(_analog) = Pin::new(14, Mode::Analog) else {
        halt();
    };

    let Ok(pwm_pin) = Pin::new(3, Mode::Input) else {
        halt();
    };
    let Ok(pwm) = Pwm::new(pwm_pin, 1_000.hz()) else {
        halt();
    };

    State {
        serial,
        led,
        open,
        pull,
        timer: Timer::after(5.ms()),
        pwm,
        hw_timer: HwTimer::new(),
        finished: false,
    }
}

#[update]
fn update(state: &mut State) {
    if state.finished {
        if state.timer.ready() {
            state.led.toggle();
        }
        return;
    }

    state.finished = true;

    if state.serial.write_all(b"una selftest\r\n").is_err() {
        halt();
    }

    if Clock::cpu().as_hz() != 16_000_000 {
        fail(state, b"clock");
    }

    state.led.high();
    state.led.toggle();
    state.led.low();

    state.open.high();
    state.open.toggle();
    state.open.low();
    state.pull.high();
    state.pull.toggle();
    state.pull.low();

    let _ = una::Instant::now();

    if Flash::new().read(0).is_err() {
        fail(state, b"flash");
    }

    if state.pwm.duty(50.percent()).is_err() || state.pwm.freq(1_000.hz()).is_err() {
        fail(state, b"pwm");
    }

    state.pwm.start();
    state.pwm.stop();

    if state.hw_timer.freq(1_000_000.hz()).is_err() {
        fail(state, b"hw timer");
    }

    state.hw_timer.reset();
    state.hw_timer.start();
    let _ = state.hw_timer.count();
    state.hw_timer.stop();

    if state.serial.write_all(b"SELFTEST OK\r\n").is_err() {
        halt();
    }

    state.timer = Timer::every(500.ms());
}

fn fail(state: &mut State, stage: &[u8]) -> ! {
    let _ = state.serial.write_all(b"FAIL: ");
    let _ = state.serial.write_all(stage);
    let _ = state.serial.write_all(b"\r\n");
    halt()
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
