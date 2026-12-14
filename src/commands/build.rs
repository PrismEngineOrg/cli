use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use crate::config::{platform_info, resolve_platform};
use crate::exec::run_cmd;

#[cfg(unix)]
fn is_unix_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_unix_executable(_path: &Path) -> bool {
    false
}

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

    let (plat_dir, _) = platform_info(&key).unwrap_or_else(|| {
        eprintln!("Error: unknown platform '{}'", platform);
        exit(1);
    });

    if key == "desktop" {
        let cmake_bin = if cfg!(target_os = "windows") {
            let scoop_cmake = env::var("USERPROFILE")
                .ok()
                .map(|p| PathBuf::from(p).join("scoop").join("shims").join("cmake.exe"))
                .filter(|p| p.exists());
            if let Some(p) = scoop_cmake {
                p.to_string_lossy().to_string()
            } else if Path::new(r"C:\Program Files\CMake\bin\cmake.exe").exists() {
                r"C:\Program Files\CMake\bin\cmake.exe".to_string()
            } else {
                "cmake".to_string()
            }
        } else {
            "cmake".to_string()
        };
        run_cmd(
            &cmake_bin,
            &["-B", "build_desktop", "-G", "Ninja", "-DENGINE_PLATFORM=Desktop"],
            None,
        );
        run_cmd(
            &cmake_bin,
            &["--build", "build_desktop", "--target", "dist"],
            None,
        );
        return;
    }

    let (tc, env_var, bin_dir) = match key.as_str() {
        "wii" => (
            "/opt/devkitpro/cmake/Wii.cmake",
            "DEVKITPPC=/opt/devkitpro/devkitPPC",
            "/opt/devkitpro/devkitPPC/bin",
        ),
        "gamecube" => (
            "/opt/devkitpro/cmake/GameCube.cmake",
            "DEVKITPPC=/opt/devkitpro/devkitPPC",
            "/opt/devkitpro/devkitPPC/bin",
        ),
        "3ds" => (
            "/opt/devkitpro/cmake/3DS.cmake",
            "DEVKITARM=/opt/devkitpro/devkitARM",
            "/opt/devkitpro/devkitARM/bin",
        ),
        "nds" => (
            "/opt/devkitpro/cmake/NDS.cmake",
            "DEVKITARM=/opt/devkitpro/devkitARM",
            "/opt/devkitpro/devkitARM/bin",
        ),
        "wiiu" => (
            "/opt/devkitpro/cmake/WiiU.cmake",
            "DEVKITPPC=/opt/devkitpro/devkitPPC",
            "/opt/devkitpro/devkitPPC/bin",
        ),
        "switch" => (
            "/opt/devkitpro/cmake/Switch.cmake",
            "DEVKITA64=/opt/devkitpro/devkitA64",
            "/opt/devkitpro/devkitA64/bin",
        ),
        _ => {
            println!(
                "Build for '{}' requires its native SDK (Xcode / Android NDK).",
                plat_dir
            );
            return;
        }
    };

    let bdir = format!("build_{}", key);
    let bash = if cfg!(target_os = "windows") {
        r"C:\devkitPro\msys2\usr\bin\bash.exe"
    } else {
        "bash"
    };
    let cmd_str = format!(
        "export DEVKITPRO=/opt/devkitpro {} PATH={}:/opt/devkitpro/tools/bin:/usr/bin:$PATH && cmake -B {} -G 'Unix Makefiles' -DCMAKE_TOOLCHAIN_FILE={} -DENGINE_PLATFORM={} && cmake --build {}",
        env_var, bin_dir, bdir, tc, plat_dir, bdir
    );
    run_cmd(bash, &["-c", &cmd_str], None);
}

pub fn cmd_run(args: &[String]) {
    let no_build = args.iter().any(|a| a == "--no-build");
    let platform = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(|s| s.as_str())
        .unwrap_or("desktop");

    if platform.to_lowercase() != "desktop" {
        eprintln!(
            "Error: 'prism run' currently supports 'desktop' only (got '{}').",
            platform
        );
        exit(1);
    }

    if !no_build {
        cmd_build("desktop");
    }

    let dist_dir = PathBuf::from("dist").join("Desktop");
    let exe = fs::read_dir(&dist_dir)
        .ok()
        .and_then(|entries| {
            entries.filter_map(|e| e.ok()).find(|e| {
                let p = e.path();
                if !p.is_file() {
                    return false;
                }
                if cfg!(target_os = "windows") {
                    p.extension().and_then(|s| s.to_str()) == Some("exe")
                } else {
                    is_unix_executable(&p)
                }
            })
        })
        .map(|e| e.path());

    match exe {
        Some(path) => {
            println!("Running {}...", path.display());
            run_cmd(path.to_str().unwrap(), &[], None);
        }
        None => {
            eprintln!(
                "Error: no executable found in {}. Run 'prism build desktop' first.",
                dist_dir.display()
            );
            exit(1);
        }
    }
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

    let bdir = format!("build_{}", key);
    let ddir = PathBuf::from("dist").join(&plat_dir);
    let mut removed = 0;
    if Path::new(&bdir).exists() {
        fs::remove_dir_all(&bdir).expect("Failed to remove build directory");
        println!("Removed {}", bdir);
        removed += 1;
    }
    if ddir.exists() {
        fs::remove_dir_all(&ddir).expect("Failed to remove dist directory");
        println!("Removed {}", ddir.display());
        removed += 1;
    }
    if removed == 0 {
        println!("Nothing to clean for '{}'.", key);
    }
}
