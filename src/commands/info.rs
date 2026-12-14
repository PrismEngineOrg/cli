use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

use crate::config::DOCS_URL;
use crate::exec::check_tool;

pub fn cmd_doctor() {
    println!("PrismEngine Environment Check:");
    let checks: &[(&str, &[&str])] = &[
        ("git", &["--version"]),
        ("cmake", &["--version"]),
        ("ninja", &["--version"]),
        ("g++", &["--version"]),
        ("gcc", &["--version"]),
    ];
    for (tool, args) in checks {
        let ok = check_tool(tool, args);
        println!("  {:<10} {}", tool, if ok { "OK" } else { "MISSING" });
    }
    let devkit_found = if cfg!(target_os = "windows") {
        Path::new(r"C:\devkitPro\msys2\usr\bin\bash.exe").exists()
    } else {
        Path::new("/opt/devkitpro").exists()
    };
    println!(
        "  {:<10} {}",
        "devkitPro",
        if devkit_found {
            "OK"
        } else {
            "NOT FOUND (optional, needed for console targets)"
        }
    );

    let gradle_bin = if cfg!(target_os = "windows") {
        "gradle.cmd"
    } else {
        "gradle"
    };
    let gradle_ok = check_tool(gradle_bin, &["--version"]);
    println!(
        "  {:<10} {}",
        "gradle",
        if gradle_ok {
            "OK"
        } else {
            "NOT FOUND (optional, needed for Android)"
        }
    );
    let adb_ok = check_tool("adb", &["version"]);
    println!(
        "  {:<10} {}",
        "adb",
        if adb_ok {
            "OK"
        } else {
            "NOT FOUND (optional, needed for Android)"
        }
    );

    let sdk_path = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .filter_map(|v| env::var(v).ok().map(PathBuf::from))
        .find(|p| p.exists())
        .or_else(|| {
            if cfg!(target_os = "windows") {
                env::var("LOCALAPPDATA")
                    .ok()
                    .map(|p| PathBuf::from(p).join("Android").join("Sdk"))
                    .filter(|p| p.exists())
            } else {
                None
            }
        });
    match sdk_path {
        Some(sdk) => {
            let has_licenses = fs::read_dir(sdk.join("licenses"))
                .map(|mut d| d.next().is_some())
                .unwrap_or(false);
            if has_licenses {
                println!("  {:<10} OK ({})", "androidSDK", sdk.display());
            } else {
                println!(
                    "  {:<10} MISSING LICENSES (run 'sdkmanager --licenses')",
                    "androidSDK"
                );
            }
        }
        None => {
            println!(
                "  {:<10} NOT FOUND (optional, needed for Android)",
                "androidSDK"
            );
        }
    }
}

pub fn cmd_info() {
    if !Path::new("CMakeLists.txt").exists() {
        eprintln!("Error: not in a PrismEngine project directory (CMakeLists.txt not found).");
        exit(1);
    }
    let cmake = fs::read_to_string("CMakeLists.txt").unwrap_or_default();
    let game_name = cmake
        .lines()
        .find(|l| l.contains("set(PRISM_GAME_NAME"))
        .and_then(|l| l.split('"').nth(1))
        .unwrap_or("unknown");
    let author = cmake
        .lines()
        .find(|l| l.contains("set(PRISM_GAME_AUTHOR"))
        .and_then(|l| l.split('"').nth(1))
        .unwrap_or("unknown");

    println!("Project: {}", game_name);
    println!("Author:  {}", author);
    println!("Platforms installed:");
    if let Ok(entries) = fs::read_dir("Platforms") {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().is_dir() {
                println!("  - {}", entry.file_name().to_string_lossy());
            }
        }
    }
}

pub fn cmd_docs() {
    println!("PrismEngine Documentation: {}", DOCS_URL);
    let _ = if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "start", "", DOCS_URL])
            .spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(DOCS_URL).spawn()
    } else {
        Command::new("xdg-open").arg(DOCS_URL).spawn()
    };
}
