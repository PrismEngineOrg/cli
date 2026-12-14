use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use crate::config::resolve_platform;
use crate::exec::run_cmd;
use crate::platforms::{build_platform, run_platform};

pub fn cmd_build(platform: &str) {
    let key = platform.to_lowercase();
    if key == "all" {
        if cfg!(target_os = "windows") {
            if Path::new("build_all.bat").exists() {
                run_cmd("cmd", &["/C", "build_all.bat"], None);
            } else {
                eprintln!("Error: build_all.bat not found in current directory.");
                exit(1);
            }
        } else if Path::new("build_all.sh").exists() {
            run_cmd("sh", &["build_all.sh"], None);
        } else {
            eprintln!("Error: build_all.sh not found in current directory.");
            exit(1);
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
