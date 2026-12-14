//! What differs between the desktop and a browser page: where the saved game is kept.

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::path::PathBuf;

    /// `GALAXY_DATA`, or an IdleGalaxy folder in the user's application data.
    fn dir() -> PathBuf {
        if let Some(d) = std::env::var_os("GALAXY_DATA") {
            return d.into();
        }
        let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME")).unwrap_or_else(|| ".".into());
        PathBuf::from(base).join("IdleGalaxy")
    }

    pub fn load(key: &str) -> Option<String> {
        std::fs::read_to_string(dir().join(key)).ok()
    }

    /// Writes beside the old file and renames over it, so a crash never leaves half a file.
    pub fn save(key: &str, text: &str) {
        let dir = dir();
        let _ = std::fs::create_dir_all(&dir);
        let tmp = dir.join(format!("{key}.tmp"));
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(tmp, dir.join(key));
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn load(key: &str) -> Option<String> {
        storage()?.get_item(&format!("idle-galaxy.{key}")).ok().flatten()
    }

    pub fn save(key: &str, text: &str) {
        if let Some(s) = storage() {
            let _ = s.set_item(&format!("idle-galaxy.{key}"), text);
        }
    }
}

pub use imp::*;
