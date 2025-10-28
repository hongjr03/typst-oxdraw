use anyhow::Result;
use oxdraw::{Diagram, LayoutOverrides};
use serde_json;
use typst_wasm_protocol::wasm_export;

#[wasm_export]
pub fn render_svg(
    definition: Vec<u8>,
    background: Vec<u8>,
    overrides_json: Vec<u8>,
) -> Result<Vec<u8>, String> {
    let definition_str =
        String::from_utf8(definition).map_err(|e| format!("Invalid UTF-8 in definition: {}", e))?;

    let background_str =
        String::from_utf8(background).map_err(|e| format!("Invalid UTF-8 in background: {}", e))?;

    let overrides_str = String::from_utf8(overrides_json)
        .map_err(|e| format!("Invalid UTF-8 in overrides: {}", e))?;

    let diagram =
        Diagram::parse(&definition_str).map_err(|e| format!("Failed to parse diagram: {}", e))?;

    let bg_color = if background_str.is_empty() {
        "white"
    } else {
        &background_str
    };

    let overrides = if overrides_str.trim().is_empty() {
        None
    } else {
        Some(
            serde_json::from_str::<LayoutOverrides>(&overrides_str)
                .map_err(|e| format!("Failed to parse layout overrides: {}", e))?,
        )
    };

    let svg = diagram
        .render_svg(bg_color, overrides.as_ref())
        .map_err(|e| format!("Failed to render SVG: {}", e))?;

    Ok(svg.into_bytes())
}
