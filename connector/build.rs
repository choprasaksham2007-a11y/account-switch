use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    if env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-gnu") {
        return;
    }
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("account-switch.o");
    let mut compiler = Command::new("windres");
    if env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        compiler.arg("-DACCOUNT_SWITCH_DESKTOP");
    }
    let status = compiler
        .args(["-i", "app.rc", "-O", "coff", "-o"])
        .arg(&dest)
        .status()
        .expect("Install MinGW windres to embed the Windows icon and application version");
    assert!(status.success(), "Could not compile Windows resources");
    println!("cargo:rustc-link-arg={}", dest.display());
}
