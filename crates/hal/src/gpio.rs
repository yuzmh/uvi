//! General-purpose input and output.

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
