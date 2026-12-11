// Shared build-script check for the selected MCU.
//
// Each crate includes this file and calls `check_mcu`. The check keeps the
// MCU selection in one place instead of duplicating pairwise `compile_error!`
// guards in every crate.

use std::env;

/// MCU features understood by the framework, in declaration order.
const MCUS: [&str; 10] = [
    "atmega328p",
    "atmega328pb",
    "atmega2560",
    "atmega32u4",
    "atmega16u4",
    "atmega32u2",
    "atmega1284p",
    "attiny85",
    "attiny84",
    "attiny88",
];

/// Returns the feature names that are enabled.
fn selected() -> Vec<&'static str> {
    MCUS.into_iter()
        .filter(|name| env::var(format!("CARGO_FEATURE_{}", name.to_uppercase())).is_ok())
        .collect()
}

/// Returns the `-C target-cpu` value, if one is configured.
#[must_use]
pub fn target_cpu() -> String {
    let direct = env::var("CARGO_CFG_TARGET_CPU").unwrap_or_default();

    if !direct.is_empty() {
        return direct;
    }

    let flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    let mut parts = flags.split('\u{1f}');

    while let Some(part) = parts.next() {
        let value = if part == "-C" {
            parts.next().unwrap_or_default()
        } else {
            part
        };

        if let Some(cpu) = value
            .strip_prefix("-C")
            .unwrap_or(value)
            .strip_prefix("target-cpu=")
        {
            return cpu.to_string();
        }
    }

    String::new()
}

/// Panics when the MCU selection or the `target-cpu` value is inconsistent.
///
/// # Panics
///
/// Panics when an AVR build does not select exactly one MCU feature, or when
/// `-C target-cpu` names a different device than the selected feature.
pub fn check_mcu() {
    let target = env::var("TARGET").unwrap_or_default();
    let selected = selected();

    if !target.starts_with("avr") {
        return;
    }

    assert!(
        selected.len() == 1,
        "select exactly one MCU feature; selected: {selected:?}; available: {MCUS:?}"
    );

    let Some(&feature) = selected.first() else {
        return;
    };
    let cpu = target_cpu();

    if cpu.is_empty() {
        return;
    }

    let accepted: Vec<&str> = match feature {
        "atmega16u4" => vec!["atmega16u4"],
        "atmega32u2" => vec!["atmega16u2", "atmega32u2"],
        other => vec![other],
    };

    assert!(
        accepted.contains(&cpu.as_str()),
        "feature `{feature}` does not match `-C target-cpu={cpu}`; expected one of {accepted:?}"
    );
}
