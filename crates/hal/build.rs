use std::{fs, path::PathBuf};

use uvi_build::{check_mcu, target_cpu};

fn grouped(value: u32) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push('_');
        }

        out.push(digit);
    }

    out
}

fn cpu_hz() -> u32 {
    let value = std::env::var("UVI_F_CPU").unwrap_or_default();

    if value.is_empty() {
        return 16_000_000;
    }

    let Ok(parsed) = value.parse::<u32>() else {
        panic!("UVI_F_CPU must be an integer, got `{value}`");
    };

    assert!(
        (1_000..=20_000_000).contains(&parsed),
        "UVI_F_CPU must be between 1000 and 20000000 Hz, got `{value}`"
    );

    parsed
}

fn main() {
    check_mcu();

    println!("cargo::rustc-check-cfg=cfg(usb16u2)");

    if target_cpu() == "atmega16u2" {
        println!("cargo:rustc-cfg=usb16u2");
    }

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let cpu_hz = cpu_hz();

    let source = format!(
        "/// The configured CPU clock frequency in hertz.\npub const CPU_HZ: u32 = {};\n",
        grouped(cpu_hz)
    );

    fs::write(out_dir.join("cpu.rs"), source).expect("write cpu.rs");

    println!("cargo:rerun-if-env-changed=UVI_F_CPU");
}
