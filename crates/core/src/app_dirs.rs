//! Where Quiet keeps its own files on this computer: settings, the folder list, logs, caches,
//! cloud sync's state. The system's app-data and cache folders, unless the program is portable:
//! a `portable` marker beside it (Windows' ZIP) keeps all of that in a `Data` folder beside the
//! marker instead, and nothing in %APPDATA% / %LOCALAPPDATA%.

use std::path::{Path, PathBuf};

/// The marker that makes the program portable.
pub const MARKER: &str = "portable";

/// `Data` beside the marker. The marker sits beside the program, or one level up when a
/// launcher at the root starts `Program/quiet_md.exe`.
pub fn data_dir_from(exe: Option<&Path>) -> Option<PathBuf> {
    let dir = exe?.parent()?;
    if dir.join(MARKER).is_file() { return Some(dir.join("Data")) }
    let root = dir.parent()?;
    root.join(MARKER).is_file().then(|| root.join("Data"))
}

/// `<marker folder>/Data` when the program is portable.
pub fn portable() -> Option<PathBuf> {
    static DIR: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        if cfg!(test) { return None }
        data_dir_from(std::env::current_exe().ok().as_deref())
    }).clone()
}

/// The system's local app data (`dirs::data_local_dir`), or the portable `Data`.
pub fn data_local() -> Option<PathBuf> { portable().or_else(dirs::data_local_dir) }

/// The system's cache folder (`dirs::cache_dir`), or the portable `Data/cache`.
pub fn cache() -> Option<PathBuf> { portable().map(|d| d.join("cache")).or_else(dirs::cache_dir) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_beside_the_program() {
        let dir = crate::vfs::temp_dir().join(format!("quiet-portable-{}", uuid::Uuid::new_v4()));
        crate::vfs::create_dir_all(&dir).unwrap();
        let exe = dir.join("quiet_md.exe");
        assert_eq!(data_dir_from(Some(&exe)), None);
        crate::vfs::write(dir.join(MARKER), b"").unwrap();
        assert_eq!(data_dir_from(Some(&exe)), Some(dir.join("Data")));
        let _ = crate::vfs::remove_dir_all(&dir);
    }

    #[test]
    fn marker_one_level_up() {
        let root = crate::vfs::temp_dir().join(format!("quiet-portable-up-{}", uuid::Uuid::new_v4()));
        let program = root.join("Program");
        crate::vfs::create_dir_all(&program).unwrap();
        let exe = program.join("quiet_md.exe");
        assert_eq!(data_dir_from(Some(&exe)), None);
        crate::vfs::write(root.join(MARKER), b"").unwrap();
        assert_eq!(data_dir_from(Some(&exe)), Some(root.join("Data")));
        let _ = crate::vfs::remove_dir_all(&root);
    }

    #[test]
    fn no_marker_no_data_dir() {
        let dir = crate::vfs::temp_dir().join(format!("quiet-noportable-{}", uuid::Uuid::new_v4()));
        crate::vfs::create_dir_all(&dir).unwrap();
        assert_eq!(data_dir_from(Some(&dir.join("quiet_md.exe"))), None);
        assert_eq!(data_dir_from(None), None);
        let _ = crate::vfs::remove_dir_all(&dir);
    }
}
