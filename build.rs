#[path = "src/brand.rs"]
mod brand;

use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/brand.rs");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RC");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("studio-icon.rgba"), brand::rgba(128)).unwrap();
    fs::write(out.join("studio.ico"), brand::ico()).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let rc = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| {
            let root = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
            let mut dirs: Vec<_> = fs::read_dir(root)
                .ok()?
                .filter_map(Result::ok)
                .map(|e| e.path().join("x64/rc.exe"))
                .filter(|p| p.is_file())
                .collect();
            dirs.sort();
            dirs.pop()
        })
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    fs::write(out.join("app.rc"), "1 ICON \"studio.ico\"\n").unwrap();
    let status = Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "/fo", "app.res", "app.rc"])
        .status()
        .expect("Windows SDK resource compiler rc.exe is required");
    assert!(status.success(), "Resource compilation failed");
    println!(
        "cargo:rustc-link-arg-bin=diskcare={}",
        out.join("app.res").display()
    );
}
