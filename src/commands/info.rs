use std::fs;
use std::path::Path;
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
