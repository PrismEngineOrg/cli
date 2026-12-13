use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

const ENGINE_REPO: &str = "https://git.omgrod.me/PrismEngine/PrismEngine.git";
const SAMPLE_GAME_REPO: &str = "https://git.omgrod.me/PrismEngine/SampleGame.git";
const PLATFORM_BASE_URL: &str = "https://git.omgrod.me/PrismEngine";

fn platform_info(key: &str) -> Option<(&'static str, &'static str)> {
    match key.to_lowercase().as_str() {
        "desktop" => Some(("Desktop", "desktop.git")),
        "wii" => Some(("Wii", "wii.git")),
        "3ds" => Some(("3DS", "3ds.git")),
        "gamecube" => Some(("GameCube", "gamecube.git")),
        "nds" => Some(("NDS", "nds.git")),
        "switch" => Some(("Switch", "switch.git")),
        "wiiu" => Some(("WiiU", "wiiu.git")),
        "ios" => Some(("iOS", "ios.git")),
        "android" => Some(("Android", "android.git")),
        _ => None,
    }
}

fn run_cmd(program: &str, args: &[&str], cwd: Option<&Path>) {
    println!("> {} {}", program, args.join(" "));
    let mut cmd = Command::new(program);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let status = cmd.status().unwrap_or_else(|e| {
        eprintln!("Failed to execute '{}': {}", program, e);
        exit(1);
    });
    if !status.success() {
        exit(status.code().unwrap_or(1));
    }
}

fn cmd_init(args: &[String]) {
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

    // Rename Sandbox -> src, or clone SampleGame into src if Sandbox doesn't exist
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

    // Replace Sandbox defaults in CMakeLists.txt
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

    // Update meta/metadata.json
    let meta_path = game_dir.join("meta").join("metadata.json");
    if meta_path.exists() {
        let mut meta = fs::read_to_string(&meta_path).expect("Failed to read metadata.json");
        meta = meta.replace("\"Prism Snake\"", &format!("\"{}\"", name));
        meta = meta.replace("\"PrismSnake\"", &format!("\"{}\"", name));
        meta = meta.replace("\"PrismEngine\"", &format!("\"{}\"", author));
        fs::write(&meta_path, meta).expect("Failed to write metadata.json");
    }

    // Clone requested platforms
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

fn cmd_platform_add(platform: &str) {
    let (plat_dir, repo) = platform_info(platform).unwrap_or_else(|| {
        eprintln!(
            "Error: unknown platform '{}'. Available: desktop, wii, 3ds, gamecube, nds, switch, wiiu, ios, android",
            platform
        );
        exit(1);
    });

    let target = PathBuf::from("Platforms").join(plat_dir);
    if target.exists() {
        println!("Platform '{}' already exists at {}", plat_dir, target.display());
        return;
    }

    fs::create_dir_all("Platforms").expect("Failed to create Platforms directory");
    let url = format!("{}/{}", PLATFORM_BASE_URL, repo);
    run_cmd("git", &["clone", "--depth", "1", &url, target.to_str().unwrap()], None);
    println!("Added platform '{}' from {}", plat_dir, url);
}

fn cmd_build(platform: &str) {
    let key = platform.to_lowercase();
    if key == "all" {
        if Path::new("build_all.bat").exists() {
            run_cmd("cmd", &["/C", "build_all.bat"], None);
        } else {
            eprintln!("Error: build_all.bat not found in current directory.");
            exit(1);
        }
        return;
    }

    let (plat_dir, _) = platform_info(&key).unwrap_or_else(|| {
        eprintln!("Error: unknown platform '{}'", platform);
        exit(1);
    });

    if key == "desktop" {
        run_cmd("cmake", &["-B", "build_desktop", "-G", "Ninja", "-DENGINE_PLATFORM=Desktop"], None);
        run_cmd("cmake", &["--build", "build_desktop", "--target", "dist"], None);
        return;
    }

    let (tc, env_var, bin_dir) = match key.as_str() {
        "wii" => ("/opt/devkitpro/cmake/Wii.cmake", "DEVKITPPC=/opt/devkitpro/devkitPPC", "/opt/devkitpro/devkitPPC/bin"),
        "gamecube" => ("/opt/devkitpro/cmake/GameCube.cmake", "DEVKITPPC=/opt/devkitpro/devkitPPC", "/opt/devkitpro/devkitPPC/bin"),
        "3ds" => ("/opt/devkitpro/cmake/3DS.cmake", "DEVKITARM=/opt/devkitpro/devkitARM", "/opt/devkitpro/devkitARM/bin"),
        "nds" => ("/opt/devkitpro/cmake/NDS.cmake", "DEVKITARM=/opt/devkitpro/devkitARM", "/opt/devkitpro/devkitARM/bin"),
        "wiiu" => ("/opt/devkitpro/cmake/WiiU.cmake", "DEVKITPPC=/opt/devkitpro/devkitPPC", "/opt/devkitpro/devkitPPC/bin"),
        "switch" => ("/opt/devkitpro/cmake/Switch.cmake", "DEVKITA64=/opt/devkitpro/devkitA64", "/opt/devkitpro/devkitA64/bin"),
        _ => {
            println!("Build for '{}' requires its native SDK (Xcode / Android NDK).", plat_dir);
            return;
        }
    };

    let bdir = format!("build_{}", key);
    let bash = r"C:\devkitPro\msys2\usr\bin\bash.exe";
    let cmd_str = format!(
        "export DEVKITPRO=/opt/devkitpro {} PATH={}:/opt/devkitpro/tools/bin:/usr/bin:$PATH && cmake -B {} -G 'Unix Makefiles' -DCMAKE_TOOLCHAIN_FILE={} -DENGINE_PLATFORM={} && cmake --build {}",
        env_var, bin_dir, bdir, tc, plat_dir, bdir
    );
    run_cmd(bash, &["-c", &cmd_str], None);
}

fn print_help() {
    println!(
        "PrismEngine CLI (prism)\n\n\
         USAGE:\n\
           prism init <game_name> [--author <author>] [--platforms <p1,p2>]\n\
           prism platform add <platform>\n\
           prism build <platform|all>\n\n\
         PLATFORMS:\n\
           desktop, wii, 3ds, gamecube, nds, switch, wiiu, ios, android"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_help();
        return;
    }

    match args[0].as_str() {
        "init" => cmd_init(&args[1..]),
        "platform" if args.len() >= 3 && args[1] == "add" => cmd_platform_add(&args[2]),
        "build" if args.len() >= 2 => cmd_build(&args[1]),
        _ => {
            print_help();
            exit(1);
        }
    }
}
