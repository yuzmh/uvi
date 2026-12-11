//! General-purpose input and output.

use una_core::Result;

/// The electrical mode of a pin.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Mode {
    /// High-impedance input.
    Input,
    /// Push-pull output.
    Output,
    /// Input with the internal pull-up enabled.
    InputPullup,
}

/// A uniquely owned GPIO pin.
#[derive(Debug)]
pub struct Pin;

impl Pin {
    /// Returns the Arduino-style pin number.
    pub fn number(&self) -> u8 {
        0
    }

    /// Changes the electrical mode.
    pub fn mode(&mut self, _mode: Mode) -> Result<()> {
        Ok(())
    }
}
