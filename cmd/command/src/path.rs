use std::path::{Path, PathBuf};

pub fn label(path: &Path) -> String {
    path.to_str().map_or_else(
        || {
            path.as_os_str()
                .as_encoded_bytes()
                .iter()
                .flat_map(|byte| std::ascii::escape_default(*byte))
                .map(char::from)
                .collect()
        },
        |text| text.chars().flat_map(char::escape_debug).collect(),
    )
}

pub fn common(paths: &[PathBuf]) -> PathBuf {
    let mut root = paths.first().cloned().unwrap_or_default();
    while paths.iter().any(|path| !path.starts_with(&root)) {
        if !root.pop() {
            break;
        }
    }
    root
}
