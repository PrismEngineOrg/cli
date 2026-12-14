use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use crate::exec::run_cmd;
use crate::platforms::find_cmake_bin;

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

pub fn build() {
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
}

pub fn run() {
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
