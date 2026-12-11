use std::{env, fs, path::PathBuf};

fn main() {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let cpu_hz = env::var("UNA_F_CPU")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|value| (1_000..=20_000_000).contains(value))
        .unwrap_or(16_000_000);

    let source = format!(
        "/// The configured CPU clock frequency in hertz.\npub const CPU_HZ: u32 = {cpu_hz};\n"
    );

    fs::write(out_dir.join("cpu.rs"), source).expect("write cpu.rs");

    println!("cargo:rerun-if-env-changed=UNA_F_CPU");
}
