use std::path::PathBuf;
use std::process::exit;

use crate::exec::run_cmd;
use crate::platforms::{find_artifact, find_cmake_bin};

pub fn build() {
    if !cfg!(target_os = "macos") {
        eprintln!("Error: building for iOS requires macOS and Xcode.");
        exit(1);
    }
    let cmake_bin = find_cmake_bin();
    run_cmd(
        &cmake_bin,
        &[
            "-B",
            "build_ios",
            "-G",
            "Xcode",
            "-DCMAKE_SYSTEM_NAME=iOS",
            "-DENGINE_PLATFORM=iOS",
        ],
        None,
    );
    run_cmd(&cmake_bin, &["--build", "build_ios"], None);
}

pub fn run() {
    if !cfg!(target_os = "macos") {
        eprintln!("Error: running iOS apps requires macOS and Xcode Simulator.");
        exit(1);
    }
    let search_dirs = [PathBuf::from("dist").join("iOS"), PathBuf::from("build_ios")];
    let Some(app) = find_artifact(&search_dirs, &["app"]) else {
        eprintln!("Error: no .app bundle found in dist/iOS or build_ios. Run 'prism build ios' first.");
        exit(1);
    };
    println!("Installing {} on booted iOS Simulator...", app.display());
    run_cmd("xcrun", &["simctl", "install", "booted", app.to_str().unwrap()], None);
    println!("Launching com.prismengine...");
    run_cmd("xcrun", &["simctl", "launch", "booted", "com.prismengine"], None);
}
