//! Assembles WGSL. Fowlr loads one self-contained file per shader, so a source in `shaders/`
//! names the libraries it uses with `#include "name"` lines (from `shaders/lib/name.wgsl`),
//! and this writes the joined file to `assets/shaders/`, where the engine reloads it.
//!
//! Development builds rebuild changed shaders twice a second while the game runs. Release
//! builds use the committed output and skip this entirely.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Rebuilds every shader whose source or libraries are newer than its output.
/// Returns the names written, for the log.
pub fn build_changed() -> Vec<String> {
    let src = Path::new(ROOT).join("shaders");
    let out = Path::new(ROOT).join("assets").join("shaders");
    let mut written = Vec::new();
    let Ok(entries) = std::fs::read_dir(&src) else {
        return written;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "wgsl") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let target = out.join(&name);
        match assemble(&path, &src.join("lib")) {
            Ok((text, newest)) => {
                let stale = modified(&target).is_none_or(|t| t < newest);
                let differs = std::fs::read_to_string(&target).map_or(true, |old| old != text);
                if stale && differs {
                    let _ = std::fs::create_dir_all(&out);
                    if std::fs::write(&target, text).is_ok() {
                        written.push(name);
                    }
                }
            }
            Err(e) => written.push(format!("{name}: {e}")),
        }
    }
    written
}

/// The joined text and the newest modification time among the file and its libraries.
pub fn assemble(path: &Path, lib: &Path) -> Result<(String, SystemTime), String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut newest = modified(path).unwrap_or(SystemTime::UNIX_EPOCH);
    let mut included: Vec<String> = Vec::new();
    let mut body = String::new();
    let mut libs = String::new();
    for line in source.lines() {
        if let Some(name) = include_name(line) {
            include(&lib.to_path_buf(), name, &mut included, &mut libs, &mut newest)?;
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    let rel = path.file_name().unwrap().to_string_lossy();
    let text = format!(
        "// Generated from shaders/{rel} by src/shaderpp.rs. Edit the source, not this file.\n{libs}{body}"
    );
    Ok((text, newest))
}

fn include(
    lib: &PathBuf,
    name: &str,
    included: &mut Vec<String>,
    out: &mut String,
    newest: &mut SystemTime,
) -> Result<(), String> {
    if included.iter().any(|n| n == name) {
        return Ok(());
    }
    included.push(name.to_string());
    let path = lib.join(format!("{name}.wgsl"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("#include \"{name}\": {e}"))?;
    if let Some(t) = modified(&path) {
        *newest = (*newest).max(t);
    }
    // Libraries may include other libraries; those come first.
    let mut own = String::new();
    for line in text.lines() {
        if let Some(dep) = include_name(line) {
            include(lib, dep, included, out, newest)?;
        } else {
            own.push_str(line);
            own.push('\n');
        }
    }
    out.push_str(&format!("// ---- lib/{name}.wgsl\n"));
    out.push_str(&own);
    Ok(())
}

fn include_name(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("#include")?;
    Some(rest.trim().trim_matches('"'))
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}
