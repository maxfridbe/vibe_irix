fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu")
    {
        // Desktop consumes the rlib, but Cargo also produces our Android-style
        // cdylib. It has no Windows C API; MinGW's automatic export of every
        // dependency symbol would overflow PE's export-ordinal limit.
        println!("cargo:rustc-cdylib-link-arg=-Wl,--exclude-all-symbols");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // Oboe links libc++_static; the NDK's separate ABI archive supplies
        // pure virtual handlers, new/delete, RTTI and exception support.
        // Let the NDK linker resolve its sysroot archive (Rust does not
        // search the compiler sysroot when bundling native static libraries).
        println!("cargo:rustc-link-arg=-Wl,-Bstatic,-lc++abi,-Bdynamic");
        // Shared libraries otherwise permit unresolved symbols until dlopen.
        println!("cargo:rustc-link-arg=-Wl,-z,defs");
    }
}
