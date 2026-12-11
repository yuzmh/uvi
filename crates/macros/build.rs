include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../mcu_check.rs"));

fn main() {
    println!("cargo:rerun-if-changed=../mcu_check.rs");
    check_mcu();
}
