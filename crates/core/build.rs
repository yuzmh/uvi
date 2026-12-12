use std::{env, fs, path::PathBuf};

fn uart_slots() -> u8 {
    let value = env::var("UVI_UART_SLOTS").unwrap_or_else(|_| String::from("1"));
    let slots = value
        .parse::<u8>()
        .unwrap_or_else(|_| panic!("UVI_UART_SLOTS must be an integer, got `{value}`"));

    assert!(
        (1..=4).contains(&slots),
        "UVI_UART_SLOTS must be between 1 and 4, got `{value}`"
    );

    slots
}

fn main() {
    uvi_build::check_mcu();

    let Some(out_dir) = env::var_os("OUT_DIR") else {
        panic!("OUT_DIR is set");
    };
    let source = format!(
        "/// Maximum number of UART slots compiled into this firmware.\npub const UART_SLOTS: usize = {};\n",
        uart_slots()
    );

    fs::write(PathBuf::from(out_dir).join("uart_slots.rs"), source).expect("write uart_slots.rs");

    println!("cargo:rerun-if-env-changed=UVI_UART_SLOTS");
}
