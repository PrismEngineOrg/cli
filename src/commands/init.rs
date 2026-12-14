use std::fs;
use std::path::PathBuf;
use std::process::exit;

use crate::config::{resolve_platform, ENGINE_REPO, PLATFORM_BASE_URL, SAMPLE_GAME_REPO};
use crate::exec::{prompt_input, run_cmd};

struct InitMetadata {
    name: String,
    version: String,
    author: String,
    publisher: String,
    description: String,
    short_description: String,
    long_description: String,
    id: String,
    website: String,
    license: String,
}

fn sanitize_cmake_name(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' || c == '+' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "PrismGame".to_string()
    } else {
        cleaned
    }
}

fn sanitize_id_part(input: &str) -> String {
    let cleaned: String = input
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if cleaned.is_empty() {
        "app".to_string()
    } else {
        cleaned
    }
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn build_metadata_json(meta: &InitMetadata, platforms: &[String]) -> String {
    let mut platform_entries = Vec::new();
    for p in platforms {
        let key = json_escape(&p.to_lowercase());
        platform_entries.push(format!("    \"{}\": {{\n      \"icons\": {{}}\n    }}", key));
    }

    format!(
        "{{\n  \"general\": {{\n    \"name\": \"{}\",\n    \"version\": \"{}\",\n    \"author\": \"{}\",\n    \"publisher\": \"{}\",\n    \"description\": \"{}\",\n    \"short_description\": \"{}\",\n    \"long_description\": \"{}\",\n    \"id\": \"{}\",\n    \"website\": \"{}\",\n    \"license\": \"{}\"\n  }},\n  \"platforms\": {{\n{}\n  }}\n}}\n",
        json_escape(&meta.name),
        json_escape(&meta.version),
        json_escape(&meta.author),
        json_escape(&meta.publisher),
        json_escape(&meta.description),
        json_escape(&meta.short_description),
        json_escape(&meta.long_description),
        json_escape(&meta.id),
        json_escape(&meta.website),
        json_escape(&meta.license),
        platform_entries.join(",\n")
    )
}

fn interactive_setup() -> (InitMetadata, Vec<String>) {
    println!("PrismEngine Interactive Project Setup\n");

    let mut name = String::new();
    while name.is_empty() {
        name = prompt_input("Game name", None);
        if name.is_empty() {
            println!("Game name cannot be empty.");
        }
    }

    let author = prompt_input("Author", Some("PrismEngine"));
    let version = prompt_input("Version", Some("1.0.0"));
    let publisher = prompt_input("Publisher", Some(""));
    let description = prompt_input("Description", Some(&name));
    let short_description = prompt_input("Short description", Some(&description));
    let long_description = prompt_input("Long description", Some(&description));

    let default_id = format!(
        "com.{}.{}",
        sanitize_id_part(&author),
        sanitize_id_part(&name)
    );
    let id = prompt_input("Bundle/Application ID", Some(&default_id));
    let website = prompt_input("Website", Some(""));
    let license = prompt_input("License (e.g. MIT)", Some(""));
    let platforms_raw = prompt_input("Platforms (comma-separated)", Some("desktop"));

    let platforms: Vec<String> = platforms_raw
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let meta = InitMetadata {
        name,
        version,
        author,
        publisher,
        description,
        short_description,
        long_description,
        id,
        website,
        license,
    };

    (meta, platforms)
}

pub fn cmd_init(args: &[String]) {
    let (interactive, name, author, mut platforms, custom_meta) = if args.is_empty() {
        let (meta, plats) = interactive_setup();
        (true, meta.name.clone(), meta.author.clone(), plats, Some(meta))
    } else {
        let name = args[0].clone();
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
        (false, name, author, platforms, None)
    };

    let game_dir = PathBuf::from(&name);
    if game_dir.exists() {
        eprintln!("Error: directory '{}' already exists.", name);
        exit(1);
    }

    run_cmd("git", &["clone", "--depth", "1", ENGINE_REPO, &name], None);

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
        let cmake_name = sanitize_cmake_name(&name);
        let mut text = fs::read_to_string(&cmake_path).expect("Failed to read CMakeLists.txt");
        text = text.replace(
            "set(PRISM_GAME_NAME \"Sandbox\"",
            &format!("set(PRISM_GAME_NAME \"{}\"", cmake_name),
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

    if platforms.is_empty() {
        platforms.push("desktop".to_string());
    }

    let meta_dir = game_dir.join("meta");
    let meta_path = meta_dir.join("metadata.json");
    if interactive {
        if let Some(meta) = custom_meta {
            fs::create_dir_all(&meta_dir).expect("Failed to create meta directory");
            let json = build_metadata_json(&meta, &platforms);
            fs::write(&meta_path, json).expect("Failed to write metadata.json");
        }
    } else if meta_path.exists() {
        let mut meta = fs::read_to_string(&meta_path).expect("Failed to read metadata.json");
        meta = meta.replace("\"Prism Snake\"", &format!("\"{}\"", name));
        meta = meta.replace("\"PrismSnake\"", &format!("\"{}\"", name));
        meta = meta.replace("\"PrismEngine\"", &format!("\"{}\"", author));
        fs::write(&meta_path, meta).expect("Failed to write metadata.json");
    }

    for p in platforms {
        let (plat_dir, repo) = resolve_platform(&p);
        let target = game_dir.join("Platforms").join(&plat_dir);
        if !target.exists() {
            let url = format!("{}/{}", PLATFORM_BASE_URL, repo);
            run_cmd(
                "git",
                &["clone", "--depth", "1", &url, target.to_str().unwrap()],
                None,
            );
        }
    }

    println!("\nCreated PrismEngine project '{}'", name);
}
