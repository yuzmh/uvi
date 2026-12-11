//! Raw program-memory (flash) operations.
//!
//! Flash is organised in pages. Erasing works on one whole page; programming
//! first fills the page buffer one 16-bit word at a time and then commits the
//! buffer to the page. Both operations execute the `spm` instruction, which
//! the hardware only permits in the boot-loader section.
//!
//! [`read`] uses `lpm` on the `ATmega328P` and `elpm` with `RAMPZ` on the
//! `ATmega2560`, so it never changes flash.
//!
//! # Busy waits
//!
//! A command keeps `SPMEN` in `SPMCSR` set until the controller finishes. The
//! functions poll it with a bounded loop, so a stuck controller cannot hang
//! the caller forever. An operation that reaches the bound before starting a
//! command is abandoned and the page is left unchanged.
//!
//! # Endurance
//!
//! Each page is rated for 10,000 erase/write cycles.

use core::arch::asm;

use crate::irq;

/// Number of program-memory bytes on the `ATmega328P` and `ATmega32U4`.
#[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
const CAPACITY: u32 = 32 * 1024;

/// Number of program-memory bytes on the `ATmega2560`.
#[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
const CAPACITY: u32 = 256 * 1024;

/// Flash page size of the `ATmega328P` and `ATmega32U4` in bytes.
#[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
const PAGE_SIZE: u16 = 128;

/// Flash page size of the `ATmega2560` in bytes.
#[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
const PAGE_SIZE: u16 = 256;

/// I/O address of `SPMCSR` on both supported devices.
const SPMCSR: u8 = 0x37;

/// `SPMEN` bit of `SPMCSR`: enables a store-program-memory command.
const SPMEN: u8 = 1 << 0;

/// `PGERS` bit of `SPMCSR`: selects a page erase.
const PGERS: u8 = 1 << 1;

/// `PGWRT` bit of `SPMCSR`: selects a page write.
const PGWRT: u8 = 1 << 2;

/// Number of consecutive busy polls before a wait is reported as timed out.
///
/// A page erase or write completes in about 4.5 ms, so this bound is only
/// reached when the controller is stuck.
const WAIT_LIMIT: u32 = 1_000_000;

/// Returns the total number of program-memory bytes.
#[must_use]
pub const fn capacity() -> u32 {
    CAPACITY
}

/// Returns the program-memory page size in bytes.
#[must_use]
pub const fn page_size() -> u16 {
    PAGE_SIZE
}

/// Reads one byte from program memory.
///
/// The call uses `lpm` on the `ATmega328P` and `elpm` with `RAMPZ` on the
/// `ATmega2560`, and never changes flash. The caller must keep `address` below
/// [`capacity`]; higher addresses alias onto the low address bits in hardware.
///
/// On the `ATmega2560` the function saves and restores `RAMPZ`, but it must
/// not run concurrently with code that changes `RAMPZ` as well.
#[must_use]
pub fn read(address: u32) -> u8 {
    let [z_low, z_high, page, _] = address.to_le_bytes();
    let z = u16::from_le_bytes([z_low, z_high]);
    let value: u8;

    #[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
    let _ = page;

    #[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
    // SAFETY: `lpm` only loads a byte from program memory at `Z`. `Z` is an
    // explicit operand, so the caller keeps `address` inside the device's
    // flash.
    unsafe {
        asm!(
            "lpm {value}, Z",
            value = out(reg) value,
            in("Z") z,
            options(nostack, preserves_flags)
        );
    }

    #[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
    {
        let saved: u8;

        // SAFETY: `elpm` only loads a byte from program memory at `RAMPZ:Z`.
        // `Z` is an explicit operand, `RAMPZ` is saved and restored, and the
        // caller keeps `address` inside the device's flash. An interrupt
        // handler must not change `RAMPZ` at the same time.
        unsafe {
            asm!(
                "in {saved}, 0x3b",
                "out 0x3b, {page}",
                "elpm {value}, Z",
                "out 0x3b, {saved}",
                value = out(reg) value,
                saved = out(reg) saved,
                page = in(reg) page,
                in("Z") z,
                options(nostack, preserves_flags)
            );
        }

        let _ = saved;
    }

    value
}

/// Erases the flash page containing `address`.
///
/// The call blocks until the controller finishes and then returns. It is not
/// reentrant, and section locks (`BLBSET`/`RWWSRE`) are not handled.
///
/// # Safety
///
/// The `spm` instruction is only legal in the boot-loader section. The caller
/// must run this function from the boot-loader section with the boot-loader
/// lock bits configured to allow `spm`, must keep `address` page-aligned and
/// below [`capacity`], and must not execute or read from that page while it is
/// being erased.
pub unsafe fn erase_page(address: u32) {
    if !wait_ready() {
        return;
    }

    irq::free(|| {
        // SAFETY: the caller guarantees boot-section execution, page
        // alignment, and that the page is not in use. Interrupts are disabled
        // so the `SPMCSR` write and `spm` stay within the required window.
        unsafe { command(address, PGERS | SPMEN) };
    });

    let _ = wait_ready();
}

/// Writes one flash page from `data`.
///
/// The page must already be erased: programming can only clear bits. The
/// call fills the page buffer and commits it, blocking until the controller
/// finishes.
///
/// `data.len()` should equal [`page_size`]; the high-level layer validates
/// this. A shorter slice commits a partially filled buffer, and a longer one
/// runs past the page boundary. The function itself never panics on a
/// mismatched length: whole 16-bit words are consumed and a trailing odd byte
/// is ignored.
///
/// # Safety
///
/// The `spm` instruction is only legal in the boot-loader section. The caller
/// must run this function from the boot-loader section with the boot-loader
/// lock bits configured to allow `spm`, must keep `address` page-aligned and
/// below [`capacity`], and must not execute or read from that page while it is
/// being programmed.
pub unsafe fn write_page(address: u32, data: &[u8]) {
    let mut offset = 0;
    let (words, _) = data.as_chunks::<2>();

    for bytes in words {
        if !wait_ready() {
            return;
        }

        let word_address = address.wrapping_add(offset);
        let [low, high] = *bytes;
        let word = u16::from_le_bytes([low, high]);

        irq::free(|| {
            // SAFETY: the caller guarantees boot-section execution, page
            // alignment, and that the page is not in use. Interrupts are
            // disabled so the `SPMCSR` write and `spm` stay within the
            // required window.
            unsafe { fill_word(word_address, word) };
        });

        offset = offset.wrapping_add(2);
    }

    if !wait_ready() {
        return;
    }

    irq::free(|| {
        // SAFETY: the caller guarantees boot-section execution, page
        // alignment, and that the page is not in use. Interrupts are disabled
        // so the `SPMCSR` write and `spm` stay within the required window.
        // The page buffer holds the words loaded above.
        unsafe { command(address, PGWRT | SPMEN) };
    });

    let _ = wait_ready();
}

/// Reads the `SPMCSR` control and status byte.
fn status() -> u8 {
    let value: u8;

    // SAFETY: `in` reads the fixed `SPMCSR` I/O port and has no side effects.
    unsafe {
        asm!(
            "in {value}, {spmcsr}",
            value = out(reg) value,
            spmcsr = const SPMCSR,
            options(nomem, nostack, preserves_flags)
        );
    }

    value
}

/// Polls `SPMEN` until the flash controller is idle.
///
/// Returns `false` when the bounded wait expires with a command still busy.
fn wait_ready() -> bool {
    let mut remaining = WAIT_LIMIT;

    while status() & SPMEN != 0 {
        if remaining == 0 {
            return false;
        }

        remaining -= 1;
    }

    true
}

/// Issues one `spm` command with `Z` set to `address`.
///
/// # Safety
///
/// Must run from the boot-loader section with interrupts disabled, with
/// `address` page-aligned and below [`capacity`], and with the page not in use.
/// The previous command must have completed.
unsafe fn command(address: u32, control: u8) {
    let [z_low, z_high, page, _] = address.to_le_bytes();
    let z = u16::from_le_bytes([z_low, z_high]);

    #[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
    let _ = page;

    #[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
    // SAFETY: the caller guarantees boot-section execution, page alignment,
    // and an idle controller. Only `SPMCSR` and the addressed flash page are
    // affected; `Z` is an explicit input operand.
    unsafe {
        asm!(
            "out {spmcsr}, {control}",
            "spm",
            control = in(reg) control,
            spmcsr = const SPMCSR,
            in("Z") z,
            options(nostack)
        );
    }

    #[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
    {
        let saved: u8;

        // SAFETY: the caller guarantees boot-section execution, page
        // alignment, and an idle controller. Only `RAMPZ`, `SPMCSR`, and the
        // addressed flash page are affected; `Z` is an explicit input operand
        // and `RAMPZ` is restored afterwards.
        unsafe {
            asm!(
                "in {saved}, 0x3b",
                "out 0x3b, {page}",
                "out {spmcsr}, {control}",
                "spm",
                "out 0x3b, {saved}",
                control = in(reg) control,
                page = in(reg) page,
                spmcsr = const SPMCSR,
                saved = out(reg) saved,
                in("Z") z,
                options(nostack)
            );
        }

        let _ = saved;
    }
}

/// Loads one 16-bit word into the page buffer at `address`.
///
/// # Safety
///
/// Must run from the boot-loader section with interrupts disabled, with
/// `address` inside a page that is being programmed, and with the previous
/// command completed.
unsafe fn fill_word(address: u32, word: u16) {
    let [z_low, z_high, page, _] = address.to_le_bytes();
    let z = u16::from_le_bytes([z_low, z_high]);

    #[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
    let _ = page;

    #[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
    // SAFETY: the caller guarantees boot-section execution and an idle
    // controller. `Z` is an explicit input operand, `R0`/`R1` carry the word,
    // and `R1` is cleared again so it keeps its ABI value of zero. `R0` is
    // scratch: LLVM reserves it and never keeps a value there.
    unsafe {
        asm!(
            "movw r0, {word}",
            "out {spmcsr}, {spmen}",
            "spm",
            "clr r1",
            word = in(reg_iw) word,
            spmen = in(reg) SPMEN,
            spmcsr = const SPMCSR,
            in("Z") z,
            options(nostack)
        );
    }

    #[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
    {
        let saved: u8;

        // SAFETY: the caller guarantees boot-section execution and an idle
        // controller. `Z` is an explicit input operand, `RAMPZ` is saved and
        // restored, `R0`/`R1` carry the word, and `R1` is cleared again so it
        // keeps its ABI value of zero. `R0` is scratch: LLVM reserves it and
        // never keeps a value there.
        unsafe {
            asm!(
                "in {saved}, 0x3b",
                "out 0x3b, {page}",
                "movw r0, {word}",
                "out {spmcsr}, {spmen}",
                "spm",
                "clr r1",
                "out 0x3b, {saved}",
                word = in(reg_iw) word,
                spmen = in(reg) SPMEN,
                page = in(reg) page,
                spmcsr = const SPMCSR,
                saved = out(reg) saved,
                in("Z") z,
                options(nostack)
            );
        }

        let _ = saved;
    }
}
