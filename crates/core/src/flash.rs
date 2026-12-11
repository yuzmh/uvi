//! Program-memory (flash) access.
//!
//! Reading uses `LPM`/`ELPM` and is always available. Erasing and writing use
//! `SPM`, which classic AVR only permits while executing from the boot-loader
//! section. The write/erase functions are therefore `unsafe`: the caller must
//! guarantee the boot-section requirement and must not execute code from the
//! page being modified.
//!
//! Page sizes are 128 bytes on the `ATmega328P` and 256 bytes on the
//! `ATmega2560`. Both erase and write operate on a complete page.

use una_hal::flash as hw;

use crate::{Error, Result};

/// Blocking access to the on-chip flash.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flash;

impl Flash {
    /// Creates a flash accessor.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Returns the total number of flash bytes.
    #[must_use]
    pub const fn len(&self) -> u32 {
        hw::capacity()
    }

    /// Returns `false`; the flash always has a non-zero capacity.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        hw::capacity() == 0
    }

    /// Returns the page size in bytes.
    #[must_use]
    pub const fn page_size(&self) -> u16 {
        hw::page_size()
    }

    /// Reads one byte from program memory.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when `address` is at or above
    /// [`Flash::len`].
    pub fn read(&self, address: u32) -> Result<u8> {
        if address >= hw::capacity() {
            return Err(Error::OutOfRange);
        }

        Ok(hw::read(address))
    }

    /// Erases one flash page.
    ///
    /// # Safety
    ///
    /// The caller must execute this from the boot-loader section, must not be
    /// running code from the target page, and must ensure interrupts do not
    /// execute code from that page during the operation. `address` must be
    /// page-aligned.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for an unaligned address and
    /// [`Error::OutOfRange`] when the page is outside the flash.
    pub unsafe fn erase_page(&mut self, address: u32) -> Result<()> {
        Self::check_page(address)?;

        // SAFETY: the caller guarantees boot-section execution and ownership
        // of the target page; the address was validated above.
        unsafe { hw::erase_page(address) };

        Ok(())
    }

    /// Writes one complete flash page.
    ///
    /// `data` must contain exactly [`Flash::page_size`] bytes; the array length
    /// is known at compile time and checked against the page size.
    ///
    /// # Safety
    ///
    /// The caller must execute this from the boot-loader section, must not be
    /// running code from the target page, and must ensure interrupts do not
    /// execute code from that page during the operation. `address` must be
    /// page-aligned.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for an unaligned address or a slice
    /// length other than the page size, and [`Error::OutOfRange`] when the page
    /// is outside the flash.
    pub unsafe fn write_page<const N: usize>(
        &mut self,
        address: u32,
        data: &[u8; N],
    ) -> Result<()> {
        if N != usize::from(hw::page_size()) {
            return Err(Error::InvalidArgument);
        }

        Self::check_page(address)?;

        // SAFETY: the caller guarantees boot-section execution and ownership
        // of the target page; the address and length were validated above.
        unsafe { hw::write_page(address, data) };

        Ok(())
    }

    /// Erases one flash page. Alias for [`Flash::erase_page`].
    ///
    /// # Safety
    ///
    /// See [`Flash::erase_page`].
    ///
    /// # Errors
    ///
    /// See [`Flash::erase_page`].
    pub unsafe fn erase(&mut self, address: u32) -> Result<()> {
        // SAFETY: forwarded from the caller.
        unsafe { self.erase_page(address) }
    }

    /// Writes one complete flash page. Alias for [`Flash::write_page`].
    ///
    /// # Safety
    ///
    /// See [`Flash::write_page`].
    ///
    /// # Errors
    ///
    /// See [`Flash::write_page`].
    pub unsafe fn write<const N: usize>(&mut self, address: u32, data: &[u8; N]) -> Result<()> {
        // SAFETY: forwarded from the caller.
        unsafe { self.write_page(address, data) }
    }

    /// Validates a page-aligned address inside the flash.
    fn check_page(address: u32) -> Result<()> {
        let size = u32::from(hw::page_size());

        if size == 0 {
            return Err(Error::Unsupported);
        }

        if !address.is_multiple_of(size) {
            return Err(Error::InvalidArgument);
        }

        let end = address.checked_add(size).ok_or(Error::OutOfRange)?;

        if end > hw::capacity() {
            return Err(Error::OutOfRange);
        }

        Ok(())
    }
}
