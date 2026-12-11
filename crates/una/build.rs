include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../mcucheck.rs"));

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_ATMEGA328P");
    check_mcu();
}
