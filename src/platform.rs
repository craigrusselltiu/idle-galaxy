//! What differs between the desktop and a browser page: where things are kept, the page's
//! address, and randomness.

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
mod imp {
    use std::path::PathBuf;

    /// `COSMOS_DATA`, or a Cosmos folder in the user's application data.
    fn dir() -> PathBuf {
        if let Some(d) = std::env::var_os("COSMOS_DATA") {
            return d.into();
        }
        let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME")).unwrap_or_else(|| ".".into());
        PathBuf::from(base).join("Cosmos")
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

    /// An address to start at, once: `COSMOS_ADDR`.
    pub fn link() -> Option<String> {
        use std::sync::atomic::{AtomicBool, Ordering};
        static TAKEN: AtomicBool = AtomicBool::new(false);
        if TAKEN.swap(true, Ordering::Relaxed) {
            return None;
        }
        std::env::var("COSMOS_ADDR").ok()
    }

    pub fn show(_addr: Option<&str>) {}

    /// What to copy to share a place.
    pub fn share(addr: &str) -> String {
        addr.to_string()
    }

    pub fn param(_name: &str) -> Vec<String> {
        Vec::new()
    }

    pub fn visible() -> bool {
        true
    }

    pub fn random() -> [u8; 32] {
        use std::hash::{BuildHasher, Hasher};
        let mut out = [0u8; 32];
        for chunk in out.chunks_mut(8) {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
            chunk.copy_from_slice(&h.finish().to_le_bytes());
        }
        out
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    fn window() -> web_sys::Window {
        web_sys::window().expect("a page has a window")
    }

    fn storage() -> Option<web_sys::Storage> {
        window().local_storage().ok().flatten()
    }

    pub fn load(key: &str) -> Option<String> {
        storage()?.get_item(&format!("cosmos.{key}")).ok().flatten()
    }

    pub fn save(key: &str, text: &str) {
        if let Some(s) = storage() {
            let _ = s.set_item(&format!("cosmos.{key}"), text);
        }
    }

    /// The address in the page's link: `…/#11YR-021E-01-4`.
    pub fn link() -> Option<String> {
        let hash = window().location().hash().ok()?;
        let addr = hash.trim_start_matches('#').trim();
        (!addr.is_empty()).then(|| addr.to_string())
    }

    /// Keeps the page's link on where you are, so it can be copied from the address bar.
    pub fn show(addr: Option<&str>) {
        let want = addr.map_or(String::new(), |a| format!("#{a}"));
        let location = window().location();
        if location.hash().unwrap_or_default() == want {
            return;
        }
        let url = format!("{}{}{want}", location.pathname().unwrap_or_default(), location.search().unwrap_or_default());
        if let Ok(history) = window().history() {
            let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
        }
    }

    pub fn share(addr: &str) -> String {
        let location = window().location();
        format!("{}{}#{addr}", location.origin().unwrap_or_default(), location.pathname().unwrap_or_default())
    }

    /// Every value of a query parameter in the page's link.
    pub fn param(name: &str) -> Vec<String> {
        let search = window().location().search().unwrap_or_default();
        web_sys::UrlSearchParams::new_with_str(&search)
            .map(|p| p.get_all(name).iter().filter_map(|v| v.as_string()).collect())
            .unwrap_or_default()
    }

    pub fn visible() -> bool {
        window().document().is_none_or(|d| d.visibility_state() == web_sys::VisibilityState::Visible)
    }

    pub fn random() -> [u8; 32] {
        let mut out = [0u8; 32];
        if let Ok(crypto) = window().crypto() {
            let _ = crypto.get_random_values_with_u8_array(&mut out);
        }
        out
    }
}

pub use imp::*;
