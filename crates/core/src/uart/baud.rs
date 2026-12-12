//! Baud divisor for the UART driver.

use uvi_hal::clock::CPU_HZ;

use crate::arith::divmod_u32;
use crate::{Baud, Error, Result};

/// Largest value accepted by the 12-bit `UBRR` register.
const UBRR_MAX: u32 = 0x0FFF;

/// Computes the `UBRR` divisor for a baud rate.
///
/// `U2X` is always zero, so the divisor is `CPU_HZ / (16 * baud) - 1`.
pub fn ubrr_value(baud: Baud) -> Result<u16> {
    let rate = baud.as_baud();
    let scaled = rate.checked_mul(16).ok_or(Error::InvalidBaud)?;

    if scaled == 0 {
        return Err(Error::InvalidBaud);
    }

    let divisor = divmod_u32(CPU_HZ, scaled).0;
    let ubrr = divisor.checked_sub(1).ok_or(Error::InvalidBaud)?;

    if ubrr > UBRR_MAX {
        return Err(Error::InvalidBaud);
    }

    u16::try_from(ubrr).map_err(|_| Error::InvalidBaud)
}
