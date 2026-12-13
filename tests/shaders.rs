//! Every shader assembles, matches its committed output, and compiles as the engine wraps it.
//! The engine reports a broken shader only when it is first drawn.

use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn runtime_source(name: &str) -> String {
    let path = Path::new(ROOT).join("fowlr/crates/fowlr_runtime/src").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn validate(name: &str, source: &str) {
    let module = naga::front::wgsl::parse_str(source)
        .unwrap_or_else(|e| panic!("{name}:\n{}", e.emit_to_string(source)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"));
}

/// Post-processing materials (the final pass); every other `material` file draws on quads.
const POST: &[&str] = &["final.wgsl"];

#[test]
fn shaders_assemble_and_compile() {
    let src: PathBuf = Path::new(ROOT).join("shaders");
    let mut checked = 0;
    for entry in std::fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "wgsl") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let (text, _) = cosmos::shaderpp::assemble(&path, &src.join("lib")).unwrap();
        if std::env::var_os("COSMOS_WRITE_SHADERS").is_some() {
            std::fs::create_dir_all(Path::new(ROOT).join("assets/shaders")).unwrap();
            std::fs::write(Path::new(ROOT).join("assets/shaders").join(&name), &text).unwrap();
        }
        let committed = std::fs::read_to_string(Path::new(ROOT).join("assets/shaders").join(&name))
            .unwrap_or_default();
        assert_eq!(committed, text, "assets/shaders/{name} is stale: run the game once in development");
        let source = if text.contains("fn mesh(") {
            [runtime_source("color_space.wgsl"), runtime_source("meshes.wgsl"), text, runtime_source("meshes_fragment.wgsl")]
                .join("\n")
        } else if POST.contains(&name.as_str()) {
            [runtime_source("material_input.wgsl"), runtime_source("material_post.wgsl"), text, runtime_source("material_post_fragment.wgsl")]
                .join("\n")
        } else {
            [runtime_source("material_input.wgsl"), runtime_source("material_quad.wgsl"), text, runtime_source("material_quad_fragment.wgsl")]
                .join("\n")
        };
        validate(&name, &source);
        checked += 1;
    }
    assert!(checked > 0);
}
