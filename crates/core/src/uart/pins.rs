//! Pin validation and configuration for the UART driver.

use uvi_hal::uart as hal;

use crate::gpio::{Mode, Pin};
use crate::{Error, Result};

/// The two pins owned by a USART instance.
pub(super) struct Pins {
    _tx: Pin,
    _rx: Pin,
}

impl Pins {
    /// Checks the board pin numbers and configures TX as output, RX as input.
    pub(super) fn new(id: u8, tx: impl Into<Pin>, rx: impl Into<Pin>) -> Result<Self> {
        let mut tx = tx.into();
        let mut rx = rx.into();
        let (tx_number, rx_number) = hal::pins(id).ok_or(Error::InvalidArgument)?;

        if tx.number() != tx_number || rx.number() != rx_number {
            return Err(Error::InvalidArgument);
        }

        tx.mode(Mode::Output)?;
        rx.mode(Mode::Input)?;

        Ok(Self { _tx: tx, _rx: rx })
    }
}
