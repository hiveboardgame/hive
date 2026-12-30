const REDESIGNED: [&str; 6] = [
    "/",
    "/account",
    "/community",
    "/config",
    "/learn",
    "/notifications",
];

pub fn is_redesigned(path: &str) -> bool {
    REDESIGNED.contains(&path)
        || ["/@/", "/message"]
            .iter()
            .any(|prefix| path.starts_with(prefix))
}

/// Game, analysis and tutorial pages, which are redesigned on phones only.
pub fn has_phone_board(path: &str) -> bool {
    path == "/analysis"
        || path == "/tutorial"
        || path.starts_with("/analysis/")
        || path.starts_with("/game/")
}
