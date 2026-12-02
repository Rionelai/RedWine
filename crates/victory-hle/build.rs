//! Optional checks compiled from the user's installed Windows GDK. No SDK
//! headers, libraries or redistributables are copied into the source tree.
use std::{env, path::PathBuf, process::Command};

fn run(tool: &str, args: &[&std::ffi::OsStr]) {
    let result = Command::new(tool).args(args).output().unwrap_or_else(|e| {
        panic!("cannot run {tool}: {e}; use scripts/build-gdk.ps1 or an x64 MSVC developer prompt")
    });
    assert!(
        result.status.success(),
        "{tool} failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

fn main() {
    println!("cargo:rerun-if-changed=gdk/abi.cpp");
    for name in [
        "VICTORY_GDK_EDITION_DIR",
        "GameDKCoreLatest",
        "INCLUDE",
        "LIB",
        "PATH",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    if env::var_os("CARGO_FEATURE_GDK_VALIDATION").is_none() {
        return;
    }
    assert_eq!(
        env::var("TARGET").as_deref(),
        Ok("x86_64-pc-windows-msvc"),
        "GDK validation requires the Windows x64 MSVC target"
    );
    let edition = PathBuf::from(env::var_os("VICTORY_GDK_EDITION_DIR")
        .or_else(|| env::var_os("GameDKCoreLatest"))
        .expect("set VICTORY_GDK_EDITION_DIR to the edition folder (for example Microsoft GDK/261000)"));
    let include = edition.join("windows/include");
    assert!(
        include.join("grdk.h").is_file(),
        "missing Windows GDK headers: {}",
        include.display()
    );
    println!("cargo:rerun-if-changed={}", include.display());
    // Header changes must invalidate the native checks even without a Rust edit.
    for name in [
        "grdk.h",
        "XGameRuntime.h",
        "XGameRuntimeTypes.h",
        "XAsync.h",
        "XAsyncProvider.h",
        "XTaskQueue.h",
        "XSystem.h",
        "XGameSave.h",
        "XPackage.h",
        "GameInput.h",
    ] {
        println!("cargo:rerun-if-changed={}", include.join(name).display());
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let obj = out.join("gdk_abi.obj");
    let lib = out.join("victory_gdk_abi.lib");
    let inc = format!("/I{}", include.display());
    let fo = format!("/Fo{}", obj.display());
    run(
        "cl.exe",
        &[
            "/nologo".as_ref(),
            "/std:c++17".as_ref(),
            "/EHsc".as_ref(),
            "/W4".as_ref(),
            "/WX".as_ref(),
            "/MD".as_ref(),
            "/O2".as_ref(),
            "/c".as_ref(),
            "gdk/abi.cpp".as_ref(),
            inc.as_ref(),
            fo.as_ref(),
        ],
    );
    let output = format!("/OUT:{}", lib.display());
    run(
        "lib.exe",
        &["/nologo".as_ref(), output.as_ref(), obj.as_os_str()],
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=victory_gdk_abi");
}
