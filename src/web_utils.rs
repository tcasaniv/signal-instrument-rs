//! Utilidades de descarga para WebAssembly (no-op en nativo).

#[cfg(target_arch = "wasm32")]
pub fn trigger_browser_download(_filename: &str, _bytes: &[u8], _mime_type: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn trigger_browser_download(_filename: &str, _bytes: &[u8], _mime_type: &str) -> Result<(), String> {
    Ok(())
}
