include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../mcucheck.rs"));

fn main() {
    println!("cargo:rerun-if-changed=../mcucheck.rs");
    check_mcu();
}
