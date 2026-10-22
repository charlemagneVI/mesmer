use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_resource_compiler() -> Option<PathBuf> {
    let root = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut candidates = fs::read_dir(root)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("x64").join("rc.exe"))
        .filter(|path| path.is_file())
        .collect::<Vec<_>>();
    candidates.sort();
    candidates.pop()
}

fn main() {
    println!("cargo:rerun-if-changed=mesmer.rc");
    println!("cargo:rerun-if-changed=mesmer.ico");

    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }

    let rc = find_resource_compiler().expect("Windows SDK rc.exe was not found");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("mesmer.res");
    let status = Command::new(rc)
        .args(["/nologo", "/fo"])
        .arg(&output)
        .arg("mesmer.rc")
        .status()
        .expect("failed to run rc.exe");
    assert!(status.success(), "rc.exe failed to compile the Mesmer icon");
    println!("cargo:rustc-link-arg-bin=mesmer={}", output.display());
}
