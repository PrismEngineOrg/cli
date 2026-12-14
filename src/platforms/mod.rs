pub mod android;
pub mod desktop;
pub mod devkitpro;
pub mod ios;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

use crate::config::platform_info;
use crate::exec::check_tool;

pub fn find_cmake_bin() -> String {
    if cfg!(target_os = "windows") {
        let scoop_cmake = env::var("USERPROFILE")
            .ok()
            .map(|p| PathBuf::from(p).join("scoop").join("shims").join("cmake.exe"))
            .filter(|p| p.exists());
        if let Some(p) = scoop_cmake {
            return p.to_string_lossy().to_string();
        }
        if PathBuf::from(r"C:\Program Files\CMake\bin\cmake.exe").exists() {
            return r"C:\Program Files\CMake\bin\cmake.exe".to_string();
        }
    }
    "cmake".to_string()
}

pub fn find_artifact(dirs: &[PathBuf], extensions: &[&str]) -> Option<PathBuf> {
    for dir in dirs {
        if !dir.exists() {
            continue;
        }
        let mut stack = vec![dir.clone()];
        while let Some(current) = stack.pop() {
            let Ok(entries) = fs::read_dir(&current) else {
                continue;
            };
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() {
                    if path.extension().and_then(|s| s.to_str()) == Some("app")
                        && extensions.contains(&"app")
                    {
                        return Some(path);
                    }
                    stack.push(path);
                } else if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                    if extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)) {
                        return Some(path);
                    }
                }
            }
        }
    }
    None
}

pub fn find_in_path(candidates: &[&str]) -> Option<String> {
    for &bin in candidates {
        if check_tool(bin, &["--version"]) || check_tool(bin, &["-v"]) || check_tool(bin, &["--help"]) {
            return Some(bin.to_string());
        }
    }
    None
}

pub fn build_platform(key: &str) {
    let (plat_dir, _) = platform_info(key).unwrap_or_else(|| {
        eprintln!("Error: unknown platform '{}'", key);
        exit(1);
    });

    match key {
        "desktop" => desktop::build(),
        "android" => android::build(),
        "ios" => ios::build(),
        _ => devkitpro::build(key, plat_dir),
    }
}

pub fn run_platform(key: &str) {
    let (plat_dir, _) = platform_info(key).unwrap_or_else(|| {
        eprintln!("Error: unknown platform '{}'", key);
        exit(1);
    });

    match key {
        "desktop" => desktop::run(),
        "android" => android::run(),
        "ios" => ios::run(),
        _ => devkitpro::run(key, plat_dir),
    }
}
