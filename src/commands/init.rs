use std::fs;
use std::path::PathBuf;
use std::process::exit;

use crate::config::{platform_info, ENGINE_REPO, PLATFORM_BASE_URL, SAMPLE_GAME_REPO};
use crate::exec::run_cmd;

pub fn cmd_init(args: &[String]) {
    if args.is_empty() {
        eprintln!("Usage: prism init <game_name> [--author <author>] [--platforms <p1,p2>]");
        exit(1);
    }
    let name = &args[0];
    let mut author = "PrismEngine".to_string();
    let mut platforms: Vec<String> = Vec::new();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--author" if i + 1 < args.len() => {
                author = args[i + 1].clone();
                i += 2;
            }
            "--platforms" if i + 1 < args.len() => {
                platforms = args[i + 1]
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                i += 2;
            }
            other => {
                eprintln!("Unknown option: {}", other);
                exit(1);
            }
        }
    }

    let game_dir = PathBuf::from(name);
    if game_dir.exists() {
        eprintln!("Error: directory '{}' already exists.", name);
        exit(1);
    }

    run_cmd("git", &["clone", "--depth", "1", ENGINE_REPO, name], None);

    let sandbox_dir = game_dir.join("Sandbox");
    let src_dir = game_dir.join("src");
    if sandbox_dir.exists() && !src_dir.exists() {
        fs::rename(&sandbox_dir, &src_dir).expect("Failed to rename Sandbox to src");
    } else if !src_dir.exists() {
        run_cmd(
            "git",
            &[
                "clone",
                "--depth",
                "1",
                SAMPLE_GAME_REPO,
                src_dir.to_str().unwrap(),
            ],
            None,
        );
    }

    let cmake_path = game_dir.join("CMakeLists.txt");
    if cmake_path.exists() {
        let mut text = fs::read_to_string(&cmake_path).expect("Failed to read CMakeLists.txt");
        text = text.replace(
            "set(PRISM_GAME_NAME \"Sandbox\"",
            &format!("set(PRISM_GAME_NAME \"{}\"", name),
        );
        text = text.replace(
            "set(PRISM_GAME_AUTHOR \"PrismEngine\"",
            &format!("set(PRISM_GAME_AUTHOR \"{}\"", author),
        );
        text = text.replace(
            "${CMAKE_CURRENT_SOURCE_DIR}/Sandbox",
            "${CMAKE_CURRENT_SOURCE_DIR}/src",
        );
        fs::write(&cmake_path, text).expect("Failed to write CMakeLists.txt");
    }

    let meta_path = game_dir.join("meta").join("metadata.json");
    if meta_path.exists() {
        let mut meta = fs::read_to_string(&meta_path).expect("Failed to read metadata.json");
        meta = meta.replace("\"Prism Snake\"", &format!("\"{}\"", name));
        meta = meta.replace("\"PrismSnake\"", &format!("\"{}\"", name));
        meta = meta.replace("\"PrismEngine\"", &format!("\"{}\"", author));
        fs::write(&meta_path, meta).expect("Failed to write metadata.json");
    }

    if platforms.is_empty() {
        platforms.push("desktop".to_string());
    }

    for p in platforms {
        if let Some((plat_dir, repo)) = platform_info(&p) {
            let target = game_dir.join("Platforms").join(plat_dir);
            if !target.exists() {
                let url = format!("{}/{}", PLATFORM_BASE_URL, repo);
                run_cmd(
                    "git",
                    &["clone", "--depth", "1", &url, target.to_str().unwrap()],
                    None,
                );
            }
        } else {
            eprintln!("Warning: unknown platform '{}'", p);
        }
    }

    println!("\nCreated PrismEngine project '{}'", name);
}
