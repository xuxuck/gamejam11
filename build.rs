fn main() {
    // Rebuild when anything under assets/ changes, so newly added files get embedded
    println!("cargo:rerun-if-changed=assets");
}
