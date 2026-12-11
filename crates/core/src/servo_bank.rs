//! Shared Timer1 state of the servo bank.
//!
//! The public handle lives in [`crate::servo`]. This module owns the channel
//! table, the timer claim, and the two interrupt bodies.

use una_hal::clock::CPU_HZ;
use una_hal::gpio;
use una_hal::irq;
use una_hal::timer_alloc;

use crate::{Error, Result};

use crate::servo::SERVO_CHANNELS;

/// One channel of the bank.
#[derive(Clone, Copy)]
struct Channel {
    hw: gpio::Pin,
    active: bool,
    width: u16,
    _reserved: u8,
}

/// Reset value of a channel.
const EMPTY: Channel = Channel {
    hw: gpio::Pin {
        port: 0,
        mask: 0,
        number: 0,
    },
    active: false,
    width: 0,
    _reserved: 0,
};

/// Channel table shared with the interrupt handlers.
static mut CHANNELS: [Channel; SERVO_CHANNELS] = [EMPTY; SERVO_CHANNELS];

/// Number of live servo handles.
static mut ACTIVE: u8 = 0;

/// Channel whose pulse is currently high.
static mut CURRENT: usize = 0;

/// Compare value that ends the current pulse.
static mut PULSE_AT: u16 = 0;

/// `OCR1A` value of the frame period, or zero when unsupported.
const FRAME_TOP: u16 = frame_top();

/// Timer ticks per microsecond in Q10 fixed point.
const TICKS_PER_US_Q10: u32 = CPU_HZ * 128 / 1_000_000;

/// Keeps the frame handler alive through LTO.
#[used]
static KEEP_FRAME: extern "avr-interrupt" fn() = crate::servo_isr::frame;

/// Keeps the pulse handler alive through LTO.
#[used]
static KEEP_PULSE: extern "avr-interrupt" fn() = crate::servo_isr::pulse;

/// Returns the `OCR1A` value for a 20 ms frame at divide-by-8.
///
/// Returns zero when the CPU clock cannot produce the frame period.
const fn frame_top() -> u16 {
    let ticks = CPU_HZ / 400;

    if ticks < 2 || ticks > 65_536 {
        return 0;
    }

    let bytes = (ticks - 1).to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}

/// Returns `true` when the selected MCU can run the bank.
#[inline]
pub const fn supported() -> bool {
    FRAME_TOP != 0
}

/// Converts a pulse width in microseconds to timer ticks.
#[inline]
pub fn width_ticks(us: u16) -> u16 {
    let ticks = (u32::from(us) * TICKS_PER_US_Q10) >> 10;

    u16::try_from(ticks).unwrap_or(u16::MAX)
}

/// Returns a channel entry.
///
/// # Safety
///
/// `index` must be below [`SERVO_CHANNELS`] and the caller must hold the
/// channel table through a critical section or the Timer1 interrupt.
#[inline]
unsafe fn channel(index: usize) -> &'static mut Channel {
    // SAFETY: forwarded from the caller.
    unsafe {
        &mut *core::ptr::addr_of_mut!(CHANNELS)
            .cast::<Channel>()
            .add(index)
    }
}

/// Claims the timer and adds a channel to the bank.
///
/// The pulse width starts at 1500 µs.
pub fn add(hw: gpio::Pin) -> Result<u8> {
    if !supported() {
        return Err(Error::Unsupported);
    }

    let first = irq::free(|| {
        // SAFETY: ACTIVE is only accessed with interrupts disabled.
        unsafe { ACTIVE == 0 }
    });

    if first && !timer_alloc::claim(1) {
        return Err(Error::Conflict);
    }

    let allocation = irq::free(|| {
        // SAFETY: the channel table and the timer are protected by the critical
        // section; the interrupt handlers only run outside it.
        unsafe {
            let mut slot = None;
            let mut index = 0;

            while index < SERVO_CHANNELS {
                if !channel(index).active {
                    slot = Some(index);
                    break;
                }

                index += 1;
            }

            let Some(slot) = slot else {
                return Err(Error::Conflict);
            };

            let slot = u8::try_from(slot).map_err(|_| Error::OutOfRange)?;

            if first && !una_hal::servo::configure(FRAME_TOP) {
                return Err(Error::Unsupported);
            }

            *channel(usize::from(slot)) = Channel {
                hw,
                active: true,
                width: width_ticks(1_500),
                _reserved: 0,
            };
            ACTIVE = ACTIVE.saturating_add(1);

            Ok(slot)
        }
    });

    if allocation.is_err() && first {
        una_hal::servo::stop();
        timer_alloc::release(1);
    }

    allocation
}

/// Updates the pulse width of a channel.
pub fn set_width(slot: u8, width: u16) {
    irq::free(|| {
        // SAFETY: the slot belongs to a live handle and the table is protected
        // by the critical section.
        unsafe {
            let entry = channel(usize::from(slot));

            if entry.active {
                entry.width = width;
            }
        }
    });
}

/// Removes a channel and releases the timer when it was the last one.
pub fn remove(slot: u8) {
    irq::free(|| {
        // SAFETY: the slot belongs to the handle being dropped and the table is
        // protected by the critical section.
        unsafe {
            let entry = channel(usize::from(slot));

            if entry.active {
                // SAFETY: the handle owns the pin and the interrupt handler is
                // the only other writer; both run with interrupts disabled here.
                gpio::write_pin_unchecked(entry.hw, false);
                entry.active = false;
                entry.width = 0;
            }

            ACTIVE = ACTIVE.saturating_sub(1);

            if ACTIVE == 0 {
                una_hal::servo::stop();
                timer_alloc::release(1);
            }
        }
    });
}

/// Starts a frame: turns on the first active channel and schedules its end.
pub fn frame_tick() {
    // SAFETY: this runs from the Timer1 interrupt and no other code touches the
    // channel table at that time.
    unsafe {
        PULSE_AT = 0;

        let mut index = 0;

        while index < SERVO_CHANNELS {
            let entry = channel(index);

            if entry.active && entry.width != 0 {
                let width = entry.width;

                CURRENT = index;
                turn_on(index);
                PULSE_AT = width;
                una_hal::servo::set_pulse_compare(width);
                una_hal::servo::enable_pulse(true);
                return;
            }

            index += 1;
        }

        una_hal::servo::enable_pulse(false);
    }
}

/// Ends the current pulse and starts the next one.
pub fn pulse_tick() {
    // SAFETY: this runs from the Timer1 interrupt and no other code touches the
    // channel table at that time.
    unsafe {
        turn_off(CURRENT);

        let mut index = CURRENT;

        for _ in 0..SERVO_CHANNELS {
            index += 1;

            if index == SERVO_CHANNELS {
                index = 0;
            }

            let entry = channel(index);

            if !entry.active || entry.width == 0 {
                continue;
            }

            let next = PULSE_AT.saturating_add(entry.width);

            if next >= FRAME_TOP {
                break;
            }

            turn_on(index);
            CURRENT = index;
            PULSE_AT = next;
            una_hal::servo::set_pulse_compare(next);
            return;
        }

        una_hal::servo::enable_pulse(false);
    }
}

/// Drives one channel high.
///
/// # Safety
///
/// The caller must hold the servo table and must not run concurrently with the
/// other pin writers.
#[inline]
unsafe fn turn_on(index: usize) {
    // SAFETY: forwarded from the caller.
    let entry = unsafe { channel(index) };
    // SAFETY: the caller owns the pin and excludes other writers.
    unsafe { gpio::write_pin_unchecked(entry.hw, true) };
}

/// Drives one channel low.
///
/// # Safety
///
/// The caller must hold the servo table and must not run concurrently with the
/// other pin writers.
#[inline]
unsafe fn turn_off(index: usize) {
    // SAFETY: forwarded from the caller.
    let entry = unsafe { channel(index) };
    // SAFETY: the caller owns the pin and excludes other writers.
    unsafe { gpio::write_pin_unchecked(entry.hw, false) };
}
