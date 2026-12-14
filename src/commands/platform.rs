use std::fs;
use std::path::PathBuf;
use std::process::exit;

use crate::config::{platform_info, resolve_platform, ALL_PLATFORMS, PLATFORM_BASE_URL};
use crate::exec::run_cmd;
use crate::platforms::android::resolve_app_id as resolve_android_app_id;

pub fn cmd_platform_add(args: &[String]) {
    if args.is_empty() {
        eprintln!("Usage: prism platform add <platform> [--url <git_url>]");
        exit(1);
    }

    let platform = &args[0];
    let mut custom_url: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--url" if i + 1 < args.len() => {
                custom_url = Some(args[i + 1].clone());
                i += 2;
            }
            other => {
                eprintln!("Unknown option: {}", other);
                eprintln!("Usage: prism platform add <platform> [--url <git_url>]");
                exit(1);
            }
        }
    }

    let (plat_dir, repo) = resolve_platform(platform);
    let target = PathBuf::from("Platforms").join(&plat_dir);
    if target.exists() {
        println!(
            "Platform '{}' already exists at {}",
            plat_dir,
            target.display()
        );
        return;
    }

    fs::create_dir_all("Platforms").expect("Failed to create Platforms directory");
    let url = custom_url.unwrap_or_else(|| format!("{}/{}", PLATFORM_BASE_URL, repo));
    run_cmd(
        "git",
        &["clone", "--depth", "1", &url, target.to_str().unwrap()],
        None,
    );
    if plat_dir == "Android" {
        let app_gradle = target.join("app").join("build.gradle");
        if let Ok(contents) = fs::read_to_string(&app_gradle) {
            let app_id = resolve_android_app_id();
            let updated = contents.replace(
                "applicationId \"com.prismengine\"",
                &format!("applicationId project.findProperty('PRISM_APP_ID') ?: \"{}\"", app_id),
            );
            if updated != contents {
                let _ = fs::write(&app_gradle, updated);
            }
        }
    }
    println!("Added platform '{}' from {}", plat_dir, url);
}

pub fn cmd_platform_list() {
    println!("Supported PrismEngine platforms:");
    let mut known_dirs = Vec::new();
    for p in ALL_PLATFORMS {
        if let Some((plat_dir, repo)) = platform_info(p) {
            known_dirs.push(plat_dir);
            let installed = PathBuf::from("Platforms").join(plat_dir).exists();
            let status = if installed {
                "installed"
            } else {
                "not installed"
            };
            println!("  {:<10} {:<10} [{}] ({})", p, plat_dir, status, repo);
        }
    }

    if let Ok(entries) = fs::read_dir("Platforms") {
        let mut custom = Vec::new();
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !known_dirs.iter().any(|d| d.eq_ignore_ascii_case(&name)) {
                    custom.push(name);
                }
            }
        }
        if !custom.is_empty() {
            println!("\nCustom platforms:");
            for name in custom {
                println!("  {:<10} {:<10} [installed] (custom)", name.to_lowercase(), name);
            }
        }
    }
}

pub fn cmd_platform_remove(platform: &str) {
    let (plat_dir, _) = resolve_platform(platform);
    let target = PathBuf::from("Platforms").join(&plat_dir);
    if !target.exists() {
        println!("Platform '{}' is not installed.", plat_dir);
        return;
    }
    fs::remove_dir_all(&target).expect("Failed to remove platform directory");
    println!("Removed platform '{}' from {}", plat_dir, target.display());
}
