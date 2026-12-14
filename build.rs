use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=dialog.rc");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let rc = out.join("matrix.rc");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    let template = std::fs::read_to_string("dialog.rc").unwrap();
    std::fs::write(
        &rc,
        template
            .replace("@VERSION@", version)
            .replace("@NUMBERS@", &numbers),
    )
    .unwrap();
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let file = out.join(if msvc { "dialog.res" } else { "dialog.o" });
    let result = if msvc {
        Command::new("rc.exe")
            .arg("/fo")
            .arg(&file)
            .arg(&rc)
            .status()
    } else {
        Command::new(if cfg!(windows) {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        })
        .args(["-O", "coff"])
        .arg(&rc)
        .arg(&file)
        .status()
    };
    assert!(result
        .expect("Windows resource compiler required")
        .success());
    println!("cargo:rustc-link-arg={}", file.display());
}
