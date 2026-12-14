pub const ENGINE_REPO: &str = "https://git.omgrod.me/PrismEngine/PrismEngine.git";
pub const SAMPLE_GAME_REPO: &str = "https://git.omgrod.me/PrismEngine/SampleGame.git";
pub const PLATFORM_BASE_URL: &str = "https://git.omgrod.me/PrismEngine";
pub const DOCS_URL: &str = "https://prismdocs.omgrod.me";

pub const ALL_PLATFORMS: &[&str] = &[
    "desktop",
    "wii",
    "3ds",
    "gamecube",
    "nds",
    "switch",
    "wiiu",
    "ios",
    "android",
];

pub fn platform_info(key: &str) -> Option<(&'static str, &'static str)> {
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

pub fn resolve_platform(key: &str) -> (String, String) {
    if let Some((dir, repo)) = platform_info(key) {
        return (dir.to_string(), repo.to_string());
    }
    let dir = if key.chars().any(|c| c.is_uppercase()) {
        key.to_string()
    } else {
        let mut chars = key.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => key.to_string(),
        }
    };
    let repo = format!("{}.git", key.to_lowercase());
    (dir, repo)
}
