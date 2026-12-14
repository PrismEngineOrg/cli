use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{platform_info, resolve_platform, ALL_PLATFORMS};
use crate::platforms::{build_platform, run_platform};

pub fn cmd_build(platform: &str) {
    let key = platform.to_lowercase();
    if key == "all" {
        for &p in ALL_PLATFORMS {
            let (plat_dir, _) = platform_info(p).unwrap();
            if Path::new("Platforms").join(plat_dir).exists() {
                println!("=== Building {} ===", plat_dir);
                build_platform(p);
            }
        }
        return;
    }

    build_platform(&key);
}

pub fn cmd_run(platform: &str, no_build: bool) {
    let key = platform.to_lowercase();
    if !no_build {
        cmd_build(&key);
    }
    run_platform(&key);
}

pub fn cmd_clean(target: Option<&str>) {
    let key = target.unwrap_or("all").to_lowercase();
    if key == "all" {
        let mut removed = 0;
        if let Ok(entries) = fs::read_dir(".") {
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if entry.path().is_dir() && (name.starts_with("build_") || name == "dist") {
                    fs::remove_dir_all(entry.path()).expect("Failed to remove directory");
                    println!("Removed {}", name);
                    removed += 1;
                }
            }
        }
        if removed == 0 {
            println!("Nothing to clean.");
        }
        return;
    }

    let (plat_dir, _) = resolve_platform(&key);
    let bdir = PathBuf::from(format!("build_{}", key));
    let ddir = PathBuf::from("dist").join(&plat_dir);
    let mut removed = 0;
    for p in [&bdir, &ddir] {
        if p.exists() {
            fs::remove_dir_all(p).expect("Failed to remove directory");
            println!("Removed {}", p.display());
            removed += 1;
        }
    }
    if removed == 0 {
        println!("Nothing to clean for '{}'.", key);
    }
}
