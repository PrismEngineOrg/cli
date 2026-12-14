use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use crate::exec::{check_tool, run_cmd};
use crate::platforms::{find_artifact, find_cmake_bin};

fn find_ndk() -> Option<PathBuf> {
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

fn sanitize_id_part(s: &str) -> String {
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

pub fn resolve_app_id() -> String {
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
        (Some(a), Some(g)) => format!("com.{}.{}", sanitize_id_part(a), sanitize_id_part(g)),
        (None, Some(g)) => format!("com.prismengine.{}", sanitize_id_part(g)),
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

fn copy_apk_to_dist() {
    let apk_dirs = [
        PathBuf::from("Platforms")
            .join("Android")
            .join("app")
            .join("build")
            .join("outputs")
            .join("apk"),
        PathBuf::from("app").join("build").join("outputs").join("apk"),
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

pub fn build() {
    let mut built_native = false;

    if let Some(ndk) = find_ndk() {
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

    let app_id = resolve_app_id();
    let app_id_prop = format!("-PPRISM_APP_ID={}", app_id);

    if let Some(gradlew) = find_gradlew() {
        run_gradle_assemble(&gradlew, &app_id);
        copy_apk_to_dist();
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
        copy_apk_to_dist();
        return;
    }

    let android_dir = PathBuf::from("Platforms").join("Android");
    if (android_dir.join("build.gradle").exists() || android_dir.join("build.gradle.kts").exists())
        && check_tool(gradle_bin, &["--version"])
    {
        run_cmd(gradle_bin, &["assembleDebug", &app_id_prop], Some(&android_dir));
        copy_apk_to_dist();
        return;
    }

    if !built_native {
        eprintln!(
            "Error: Android build requires a Gradle wrapper (gradlew) or ANDROID_NDK_HOME / ANDROID_HOME."
        );
        exit(1);
    }
}

pub fn run() {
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
    let app_id = resolve_app_id();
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
