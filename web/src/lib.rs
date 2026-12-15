//! The page's way into the game: it hands over the assets, then starts the game on a canvas.
#![cfg(target_arch = "wasm32")]

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn put_asset(path: &str, bytes: Vec<u8>) {
    fowlr_runtime::web::put_asset(path, bytes);
}

#[wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    let started = fowlr_runtime::web::start(idle_galaxy::fowlr_module, canvas, Default::default()).await;
    // A browser build aborts on a panic, so the runtime's own hook (which records a panic for
    // the frame to report) never gets to speak: say it on the console instead.
    std::panic::set_hook(Box::new(|info| {
        let stack = js_sys::Reflect::get(&js_sys::Error::new(""), &"stack".into()).ok().and_then(|s| s.as_string()).unwrap_or_default();
        web_sys::console::error_1(&format!("idle galaxy: {info}
{stack}").into());
    }));
    fowlr_runtime::web::on_frame(|_, info| FRAMES.with(|f| f.set(info.frames)));
    started.map_err(|e| JsValue::from_str(&e))
}

thread_local! {
    static FRAMES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Frames drawn so far: the page lifts its cover once the first few are up.
#[wasm_bindgen]
pub fn frames() -> u32 {
    FRAMES.with(|f| f.get()) as u32
}
