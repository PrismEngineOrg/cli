use std::fs;
use std::path::PathBuf;
use std::process::exit;

use crate::config::{platform_info, ALL_PLATFORMS, PLATFORM_BASE_URL};
use crate::exec::run_cmd;

pub fn cmd_platform_add(platform: &str) {
    let (plat_dir, repo) = platform_info(platform).unwrap_or_else(|| {
        eprintln!(
            "Error: unknown platform '{}'. Available: desktop, wii, 3ds, gamecube, nds, switch, wiiu, ios, android",
            platform
        );
        exit(1);
    });

    let target = PathBuf::from("Platforms").join(plat_dir);
    if target.exists() {
        println!(
            "Platform '{}' already exists at {}",
            plat_dir,
            target.display()
        );
        return;
    }

    fs::create_dir_all("Platforms").expect("Failed to create Platforms directory");
    let url = format!("{}/{}", PLATFORM_BASE_URL, repo);
    run_cmd(
        "git",
        &["clone", "--depth", "1", &url, target.to_str().unwrap()],
        None,
    );
    println!("Added platform '{}' from {}", plat_dir, url);
}

pub fn cmd_platform_list() {
    println!("Supported PrismEngine platforms:");
    for p in ALL_PLATFORMS {
        if let Some((plat_dir, repo)) = platform_info(p) {
            let installed = PathBuf::from("Platforms").join(plat_dir).exists();
            let status = if installed {
                "installed"
            } else {
                "not installed"
            };
            println!("  {:<10} {:<10} [{}] ({})", p, plat_dir, status, repo);
        }
    }
}

pub fn cmd_platform_remove(platform: &str) {
    let (plat_dir, _) = platform_info(platform).unwrap_or_else(|| {
        eprintln!("Error: unknown platform '{}'", platform);
        exit(1);
    });
    let target = PathBuf::from("Platforms").join(plat_dir);
    if !target.exists() {
        println!("Platform '{}' is not installed.", plat_dir);
        return;
    }
    fs::remove_dir_all(&target).expect("Failed to remove platform directory");
    println!("Removed platform '{}' from {}", plat_dir, target.display());
}
