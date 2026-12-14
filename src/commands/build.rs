use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use crate::config::{platform_info, resolve_platform};
use crate::exec::{check_tool, run_cmd};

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
        let cmake_bin = find_cmake_bin();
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

    if key == "android" {
        build_android();
        return;
    }

    if key == "ios" {
        build_ios();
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
            eprintln!("Error: unsupported build platform '{}'.", plat_dir);
            exit(1);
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

    let key = platform.to_lowercase();
    let (plat_dir, _) = platform_info(&key).unwrap_or_else(|| {
        eprintln!("Error: unknown platform '{}'", platform);
        exit(1);
    });

    if !no_build {
        cmd_build(&key);
    }

    match key.as_str() {
        "desktop" => run_desktop(),
        "android" => run_android(),
        "ios" => run_ios(),
        "3ds" => run_emulator(&key, plat_dir, &["3dsx", "cia", "3ds"], &["azahar", "citra", "citra-qt"]),
        "nds" => run_emulator(&key, plat_dir, &["nds"], &["melonDS", "desmume"]),
        "gamecube" => run_emulator(&key, plat_dir, &["dol", "elf", "iso"], &["Dolphin", "dolphin-emu"]),
        "wii" => run_emulator(&key, plat_dir, &["dol", "elf", "wbfs", "iso"], &["Dolphin", "dolphin-emu"]),
        "wiiu" => run_emulator(&key, plat_dir, &["wuhb", "rpx"], &["Cemu", "cemu"]),
        "switch" => run_emulator(&key, plat_dir, &["nro", "nsp", "xci"], &["ryujinx", "yuzu", "suyu", "eden"]),
        _ => {
            eprintln!("Error: running '{}' is not supported.", platform);
            exit(1);
        }
    }
}

fn find_cmake_bin() -> String {
    if cfg!(target_os = "windows") {
        let scoop_cmake = env::var("USERPROFILE")
            .ok()
            .map(|p| PathBuf::from(p).join("scoop").join("shims").join("cmake.exe"))
            .filter(|p| p.exists());
        if let Some(p) = scoop_cmake {
            return p.to_string_lossy().to_string();
        }
        if Path::new(r"C:\Program Files\CMake\bin\cmake.exe").exists() {
            return r"C:\Program Files\CMake\bin\cmake.exe".to_string();
        }
    }
    "cmake".to_string()
}

fn find_android_ndk() -> Option<PathBuf> {
    for var in ["ANDROID_NDK_HOME", "ANDROID_NDK", "NDK_HOME"] {
        if let Ok(val) = env::var(var) {
            let p = PathBuf::from(val);
            if p.exists() {
                return Some(p);
            }
        }
    }
    let mut sdk_roots: Vec<PathBuf> = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .filter_map(|var| env::var(var).ok().map(PathBuf::from))
        .collect();
    if cfg!(target_os = "windows") {
        if let Ok(local_app_data) = env::var("LOCALAPPDATA") {
            sdk_roots.push(PathBuf::from(local_app_data).join("Android").join("Sdk"));
        }
        sdk_roots.push(PathBuf::from(r"C:\Android\Sdk"));
    } else if let Ok(home) = env::var("HOME") {
        if cfg!(target_os = "macos") {
            sdk_roots.push(PathBuf::from(&home).join("Library").join("Android").join("sdk"));
        } else {
            sdk_roots.push(PathBuf::from(&home).join("Android").join("Sdk"));
        }
    }
    for sdk in sdk_roots {
        let ndk_dir = sdk.join("ndk");
        if let Ok(entries) = fs::read_dir(&ndk_dir) {
            let mut versions: Vec<PathBuf> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            versions.sort();
            if let Some(latest) = versions.pop() {
                return Some(latest);
            }
        }
    }
    None
}

fn find_gradlew() -> Option<PathBuf> {
    let gradlew_name = if cfg!(target_os = "windows") {
        "gradlew.bat"
    } else {
        "gradlew"
    };
    [
        PathBuf::from(gradlew_name),
        PathBuf::from("Platforms").join("Android").join(gradlew_name),
    ]
    .into_iter()
    .find(|p| p.exists())
}

fn sanitize_android_id_part(s: &str) -> String {
    let cleaned: String = s
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if cleaned.is_empty() {
        "app".to_string()
    } else if cleaned.chars().next().unwrap().is_ascii_digit() {
        format!("p{}", cleaned)
    } else {
        cleaned
    }
}

pub(crate) fn resolve_android_app_id() -> String {
    let cmake = fs::read_to_string("CMakeLists.txt").unwrap_or_default();
    let game_name = cmake
        .lines()
        .find(|l| l.contains("set(PRISM_GAME_NAME"))
        .and_then(|l| l.split('"').nth(1));
    let author = cmake
        .lines()
        .find(|l| l.contains("set(PRISM_GAME_AUTHOR"))
        .and_then(|l| l.split('"').nth(1));
    match (author, game_name) {
        (Some(a), Some(g)) => format!(
            "com.{}.{}",
            sanitize_android_id_part(a),
            sanitize_android_id_part(g)
        ),
        (None, Some(g)) => format!("com.prismengine.{}", sanitize_android_id_part(g)),
        _ => "com.prismengine".to_string(),
    }
}

fn run_gradle_assemble(gradlew: &Path, app_id: &str) {
    let cwd = gradlew.parent().filter(|p| !p.as_os_str().is_empty());
    let cmd = if cfg!(target_os = "windows") {
        gradlew
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("gradlew.bat")
            .to_string()
    } else {
        format!(
            "./{}",
            gradlew
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("gradlew")
        )
    };
    let prop = format!("-PPRISM_APP_ID={}", app_id);
    run_cmd(&cmd, &["assembleDebug", &prop], cwd);
}

fn copy_android_apk_to_dist() {
    let apk_dirs = [
        PathBuf::from("Platforms")
            .join("Android")
            .join("app")
            .join("build")
            .join("outputs")
            .join("apk"),
        PathBuf::from("app")
            .join("build")
            .join("outputs")
            .join("apk"),
    ];
    let Some(apk) = find_artifact(&apk_dirs, &["apk"]) else {
        return;
    };
    let game_name = fs::read_to_string("CMakeLists.txt")
        .ok()
        .and_then(|cmake| {
            cmake
                .lines()
                .find(|l| l.contains("set(PRISM_GAME_NAME"))
                .and_then(|l| l.split('"').nth(1))
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "PrismEngine".to_string());
    let dist_dir = PathBuf::from("dist").join("Android");
    if fs::create_dir_all(&dist_dir).is_ok() {
        let dest = dist_dir.join(format!("{}.apk", game_name));
        if fs::copy(&apk, &dest).is_ok() {
            println!("Packaged {}", dest.display());
        }
    }
}

fn build_android() {
    let mut built_native = false;

    if let Some(ndk) = find_android_ndk() {
        let toolchain = ndk.join("build").join("cmake").join("android.toolchain.cmake");
        if !toolchain.exists() {
            eprintln!(
                "Error: Android NDK toolchain file not found at {}",
                toolchain.display()
            );
            exit(1);
        }
        let cmake_bin = find_cmake_bin();
        let tc_arg = format!("-DCMAKE_TOOLCHAIN_FILE={}", toolchain.display());
        run_cmd(
            &cmake_bin,
            &[
                "-B",
                "build_android",
                "-G",
                "Ninja",
                &tc_arg,
                "-DANDROID_ABI=arm64-v8a",
                "-DANDROID_PLATFORM=android-26",
                "-DENGINE_PLATFORM=Android",
            ],
            None,
        );
        run_cmd(&cmake_bin, &["--build", "build_android"], None);
        built_native = true;
    }

    let app_id = resolve_android_app_id();
    let app_id_prop = format!("-PPRISM_APP_ID={}", app_id);

    if let Some(gradlew) = find_gradlew() {
        run_gradle_assemble(&gradlew, &app_id);
        copy_android_apk_to_dist();
        return;
    }

    let gradle_bin = if cfg!(target_os = "windows") {
        "gradle.cmd"
    } else {
        "gradle"
    };

    if (Path::new("build.gradle").exists() || Path::new("build.gradle.kts").exists())
        && check_tool(gradle_bin, &["--version"])
    {
        run_cmd(gradle_bin, &["assembleDebug", &app_id_prop], None);
        copy_android_apk_to_dist();
        return;
    }

    let android_dir = PathBuf::from("Platforms").join("Android");
    if (android_dir.join("build.gradle").exists() || android_dir.join("build.gradle.kts").exists())
        && check_tool(gradle_bin, &["--version"])
    {
        run_cmd(gradle_bin, &["assembleDebug", &app_id_prop], Some(&android_dir));
        copy_android_apk_to_dist();
        return;
    }

    if !built_native {
        eprintln!(
            "Error: Android build requires a Gradle wrapper (gradlew) or ANDROID_NDK_HOME / ANDROID_HOME."
        );
        exit(1);
    }
}

fn build_ios() {
    if !cfg!(target_os = "macos") {
        eprintln!("Error: building for iOS requires macOS and Xcode.");
        exit(1);
    }
    let cmake_bin = find_cmake_bin();
    run_cmd(
        &cmake_bin,
        &[
            "-B",
            "build_ios",
            "-G",
            "Xcode",
            "-DCMAKE_SYSTEM_NAME=iOS",
            "-DENGINE_PLATFORM=iOS",
        ],
        None,
    );
    run_cmd(&cmake_bin, &["--build", "build_ios"], None);
}

fn find_artifact(dirs: &[PathBuf], extensions: &[&str]) -> Option<PathBuf> {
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

fn find_in_path(candidates: &[&str]) -> Option<String> {
    for &bin in candidates {
        if check_tool(bin, &["--version"]) || check_tool(bin, &["-v"]) || check_tool(bin, &["--help"]) {
            return Some(bin.to_string());
        }
    }
    None
}

fn run_desktop() {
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

fn run_android() {
    let search_dirs = [
        PathBuf::from("dist").join("Android"),
        PathBuf::from("build_android"),
        PathBuf::from("Platforms")
            .join("Android")
            .join("app")
            .join("build")
            .join("outputs")
            .join("apk"),
    ];
    let Some(apk) = find_artifact(&search_dirs, &["apk"]) else {
        eprintln!(
            "Error: no .apk found in dist/Android, build_android, or Platforms/Android/app/build/outputs/apk.\nNote: CMake NDK builds only compile native libraries; an Android Gradle project (gradlew) is required to package an .apk."
        );
        exit(1);
    };
    if !check_tool("adb", &["version"]) {
        eprintln!(
            "Error: 'adb' not found in PATH. Built APK is at {}",
            apk.display()
        );
        exit(1);
    }
    let app_id = resolve_android_app_id();
    println!("Installing {}...", apk.display());
    run_cmd("adb", &["install", "-r", apk.to_str().unwrap()], None);
    println!("Launching {}...", app_id);
    run_cmd(
        "adb",
        &[
            "shell",
            "monkey",
            "-p",
            &app_id,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ],
        None,
    );
}

fn run_ios() {
    if !cfg!(target_os = "macos") {
        eprintln!("Error: running iOS apps requires macOS and Xcode Simulator.");
        exit(1);
    }
    let search_dirs = [PathBuf::from("dist").join("iOS"), PathBuf::from("build_ios")];
    let Some(app) = find_artifact(&search_dirs, &["app"]) else {
        eprintln!("Error: no .app bundle found in dist/iOS or build_ios. Run 'prism build ios' first.");
        exit(1);
    };
    println!("Installing {} on booted iOS Simulator...", app.display());
    run_cmd("xcrun", &["simctl", "install", "booted", app.to_str().unwrap()], None);
    println!("Launching com.prismengine...");
    run_cmd("xcrun", &["simctl", "launch", "booted", "com.prismengine"], None);
}

fn run_emulator(key: &str, plat_dir: &str, extensions: &[&str], emulators: &[&str]) {
    let search_dirs = [
        PathBuf::from("dist").join(plat_dir),
        PathBuf::from(format!("build_{}", key)),
    ];
    let Some(artifact) = find_artifact(&search_dirs, extensions) else {
        eprintln!(
            "Error: no runnable artifact ({}) found in dist/{} or build_{}. Run 'prism build {}' first.",
            extensions.join(", "),
            plat_dir,
            key,
            key
        );
        exit(1);
    };
    let Some(emu) = find_in_path(emulators) else {
        eprintln!(
            "Error: no emulator found in PATH for {} (tried: {}). Built artifact is at {}",
            key,
            emulators.join(", "),
            artifact.display()
        );
        exit(1);
    };
    println!("Running {} with {}...", artifact.display(), emu);
    run_cmd(&emu, &[artifact.to_str().unwrap()], None);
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
