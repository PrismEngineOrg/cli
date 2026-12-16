use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use crate::exec::{check_tool, run_cmd};
use crate::platforms::find_artifact;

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

fn resolve_game_name() -> String {
    let game_name = fs::read_to_string("CMakeLists.txt")
        .ok()
        .and_then(|cmake| {
            cmake
                .lines()
                .find(|l| l.contains("set(PRISM_GAME_NAME"))
                .and_then(|l| l.split('"').nth(1))
                .map(str::to_string)
        })
        .unwrap_or_else(|| "PrismEngine".to_string());
    game_name
}

pub fn resolve_app_id() -> String {
    let cmake = fs::read_to_string("CMakeLists.txt").unwrap_or_default();
    let game_name = resolve_game_name();
    let author = cmake
        .lines()
        .find(|l| l.contains("set(PRISM_GAME_AUTHOR"))
        .and_then(|l| l.split('"').nth(1));
    match (author, Some(game_name.as_str())) {
        (Some(a), Some(g)) => format!("com.{}.{}", sanitize_id_part(a), sanitize_id_part(g)),
        (None, Some(g)) => format!("com.prismengine.{}", sanitize_id_part(g)),
        _ => "com.prismengine".to_string(),
    }
}

fn run_gradle_assemble(gradlew: &Path, app_id: &str, game_name: &str) {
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
    let game_prop = format!("-PPRISM_GAME_NAME={}", game_name);
    run_cmd(&cmd, &["assembleDebug", &prop, &game_prop], cwd);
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
    let game_name = resolve_game_name();
    let dist_dir = PathBuf::from("dist").join("Android");
    if fs::create_dir_all(&dist_dir).is_ok() {
        let dest = dist_dir.join(format!("{}.apk", game_name));
        if fs::copy(&apk, &dest).is_ok() {
            println!("Packaged {}", dest.display());
        }
    }
}

pub fn build() {
    let app_id = resolve_app_id();
    let app_id_prop = format!("-PPRISM_APP_ID={}", app_id);
    let game_name = resolve_game_name();
    let game_name_prop = format!("-PPRISM_GAME_NAME={}", game_name);

    if let Some(gradlew) = find_gradlew() {
        run_gradle_assemble(&gradlew, &app_id, &game_name);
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
        run_cmd(
            gradle_bin,
            &["assembleDebug", &app_id_prop, &game_name_prop],
            None,
        );
        copy_apk_to_dist();
        return;
    }

    let android_dir = PathBuf::from("Platforms").join("Android");
    if (android_dir.join("build.gradle").exists() || android_dir.join("build.gradle.kts").exists())
        && check_tool(gradle_bin, &["--version"])
    {
        run_cmd(
            gradle_bin,
            &["assembleDebug", &app_id_prop, &game_name_prop],
            Some(&android_dir),
        );
        copy_apk_to_dist();
        return;
    }

    eprintln!("Error: Android builds require the Android Gradle project and its CMake/NDK integration.");
    exit(1);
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
    let component = format!("{}/com.prismengine.PrismActivity", app_id);
    run_cmd("adb", &["shell", "am", "force-stop", &app_id], None);
    run_cmd(
        "adb",
        &["shell", "am", "start", "-W", "-n", &component],
        None,
    );
}
