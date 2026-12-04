//! A face with Chinese glyphs for the overlay's text.
//!
//! egui is built with `default_fonts`, which holds Latin faces only: a translated
//! label would draw as nothing. The face is taken from the user's own Windows
//! fonts (nothing is embedded, so no font is redistributed with this project);
//! `VICTORY_OVERLAY_FONT` names one explicitly, a `.ttf` or `.otf` file (a
//! `.ttc` collection is not read by the rasteriser, so it is not offered here).
//!
//! Without a usable face the overlay keeps its Latin default and draws the
//! untranslated text, which is why this only warns once.

use std::sync::{Arc, OnceLock};

/// Installs the face on `ctx`. Called once, where the context is made
/// (`crate::host::panel`).
pub(crate) fn install(ctx: &egui::Context) {
    let Some(face) = FACE.get_or_init(load).clone() else { return };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(NAME.to_owned(), face);
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        let list = fonts.families.entry(family).or_default();
        if !list.iter().any(|f| f.as_str() == NAME) {
            list.insert(0, NAME.to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

const NAME: &str = "victory-cjk";

static FACE: OnceLock<Option<Arc<egui::FontData>>> = OnceLock::new();

fn load() -> Option<Arc<egui::FontData>> {
    for path in candidates() {
        match std::fs::read(&path) {
            Ok(bytes) if !bytes.is_empty() => {
                tracing::info!(font = %path.display(), bytes = bytes.len(), "overlay: Chinese face loaded");
                return Some(Arc::new(egui::FontData::from_owned(bytes)));
            }
            Ok(_) => tracing::warn!(font = %path.display(), "overlay: font file is empty"),
            Err(_) => {}
        }
    }
    tracing::warn!(
        "overlay: no Chinese face found (set VICTORY_OVERLAY_FONT to a .ttf): menu text stays as shipped"
    );
    None
}

fn candidates() -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Some(p) = std::env::var_os("VICTORY_OVERLAY_FONT") {
        let p = std::path::PathBuf::from(p);
        if !p.as_os_str().is_empty() {
            out.push(p);
        }
    }
    let windir = std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".to_owned(), |w| w.to_string_lossy().into_owned());
    for name in ["Deng.ttf", "simhei.ttf", "msyh.ttf", "simkai.ttf", "simfang.ttf"] {
        out.push(std::path::PathBuf::from(format!("{windir}\\Fonts\\{name}")));
    }
    out
}
