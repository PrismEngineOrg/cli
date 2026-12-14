use std::path::PathBuf;
use std::process::exit;

use crate::exec::run_cmd;
use crate::platforms::{find_artifact, find_in_path};

pub fn build(key: &str, plat_dir: &str) {
    let (tc, env_var, bin_dir) = match key {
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

pub fn run(key: &str, plat_dir: &str) {
    let (extensions, emulators): (&[&str], &[&str]) = match key {
        "3ds" => (&["3dsx", "cia", "3ds"], &["azahar", "citra", "citra-qt"]),
        "nds" => (&["nds"], &["melonDS", "desmume"]),
        "gamecube" => (&["dol", "elf", "iso"], &["Dolphin", "dolphin-emu"]),
        "wii" => (&["dol", "elf", "wbfs", "iso"], &["Dolphin", "dolphin-emu"]),
        "wiiu" => (&["wuhb", "rpx"], &["Cemu", "cemu"]),
        "switch" => (&["nro", "nsp", "xci"], &["ryujinx", "yuzu", "suyu", "eden"]),
        _ => {
            eprintln!("Error: running '{}' is not supported.", key);
            exit(1);
        }
    };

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
