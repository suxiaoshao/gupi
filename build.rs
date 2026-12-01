fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        // The helper starts in a staging directory. Resolve its startup imports only in System32.
        println!("cargo:rustc-link-arg-bin=gupi-update-helper=/DEPENDENTLOADFLAG:0x800");
    }
}
