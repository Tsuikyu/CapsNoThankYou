use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/CapsNoThankYou.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let assets_dir = manifest_dir.join("assets");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("CapsNoThankYou.res");

    // The tray icon is also loaded from the embedded ICO bytes at runtime.
    // This resource gives the executable the same icon in Explorer and Task Manager.
    let compiler = find_resource_compiler();
    let Some(compiler) = compiler else {
        println!("cargo:warning=No rc.exe or llvm-rc.exe found; the tray icon still works, but the EXE file icon will be generic.");
        return;
    };

    let result = Command::new(&compiler)
        .current_dir(&assets_dir)
        .arg("/fo")
        .arg(&output)
        .arg("app.rc")
        .status()
        .unwrap_or_else(|error| panic!("failed to run {}: {error}", compiler.display()));

    if !result.success() {
        panic!("resource compiler failed with status {result}");
    }

    println!("cargo:rustc-link-arg={}", output.display());
}

fn find_resource_compiler() -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for directory in env::split_paths(&path) {
        for name in ["rc.exe", "llvm-rc.exe", "rc", "llvm-rc"] {
            let candidate = directory.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
