//! Baud divisor and frame-status decoding for the UART driver.

use una_hal::uart as hal;

use crate::arith::divmod_u32;
use crate::{Baud, Error, Result};

/// Largest value accepted by the 12-bit `UBRR` register.
const UBRR_MAX: u32 = 0x0FFF;

/// Returns the configured CPU clock in hertz.
#[cfg(feature = "clock")]
#[inline]
const fn cpu_hz() -> u32 {
    crate::clock::Clock::cpu().as_hz()
}

/// Returns the configured CPU clock in hertz.
#[cfg(not(feature = "clock"))]
#[inline]
const fn cpu_hz() -> u32 {
    una_hal::clock::CPU_HZ
}

/// Computes the `UBRR` divisor for a baud rate.
///
/// `U2X` is always zero, so the divisor is `CPU_HZ / (16 * baud) - 1`.
pub fn ubrr_value(baud: Baud) -> Result<u16> {
    let rate = baud.as_baud();
    let scaled = rate.checked_mul(16).ok_or(Error::InvalidBaud)?;

    if scaled == 0 {
        return Err(Error::InvalidBaud);
    }

    let divisor = divmod_u32(cpu_hz(), scaled).0;
    let ubrr = divisor.checked_sub(1).ok_or(Error::InvalidBaud)?;

    if ubrr > UBRR_MAX {
        return Err(Error::InvalidBaud);
    }

    u16::try_from(ubrr).map_err(|_| Error::InvalidBaud)
}

/// Converts a captured status byte into a result.
pub const fn frame_result(byte: u8, status: u8) -> Result<u8> {
    if status & hal::DATA_OVERRUN != 0 {
        return Err(Error::Overrun);
    }

    if status & hal::FRAME_ERROR != 0 {
        return Err(Error::Framing);
    }

    if status & hal::PARITY_ERROR != 0 {
        return Err(Error::Parity);
    }

    Ok(byte)
}
