//! # ui — Interfaccia grafica
//!
//! Raggruppa i componenti egui dell'applicazione:
//! - [`canvas`] — area di disegno, input, zoom e anteprime
//! - [`menu`] — barra dei menu e relative azioni
//! - [`dialogs`] — dialoghi per le operazioni sui documenti
//! - [`panels`] — pannelli strumenti, livelli e tavolozza

pub mod canvas;
pub mod dialogs;
pub mod eframe_app;
pub mod menu;
pub mod panels;
pub mod selection_renderer;
pub mod settings;

pub use eframe_app::{ColorDialogTarget, EframeApp, UiState};
pub use settings::{AppSettings, Appearance, SettingsTab, ShortcutConfig};

use eframe::egui;

egui_phosphor::subset! {
    pub mod phosphor {
        use regular::{
            ARROW_CLOCKWISE,
            ARROW_COUNTER_CLOCKWISE,
            ARROW_DOWN,
            ARROW_UP,
            ARROWS_OUT,
            ARROWS_OUT_CARDINAL,
            CIRCLE,
            CIRCLE_DASHED,
            CIRCLE_HALF_TILT,
            CLIPBOARD_TEXT,
            COPY,
            CROSSHAIR,
            CROP,
            ERASER,
            EYE,
            EYE_SLASH,
            EYEDROPPER,
            FILE_ARROW_DOWN,
            FILE_ARROW_UP,
            FILE_PLUS,
            FLIP_HORIZONTAL,
            FLIP_VERTICAL,
            FLOPPY_DISK,
            FOLDER_OPEN,
            GEAR,
            INFO,
            KEYBOARD,
            LASSO,
            LINE_SEGMENT,
            LINE_SEGMENTS,
            MAGNIFYING_GLASS,
            MAGNIFYING_GLASS_MINUS,
            MAGNIFYING_GLASS_PLUS,
            MINUS,
            MONITOR,
            MOON,
            PAINT_BRUSH,
            PAINT_BUCKET,
            PLUS,
            PRINTER,
            RECTANGLE,
            SCISSORS,
            SELECTION,
            SELECTION_ALL,
            SELECTION_SLASH,
            SIGN_OUT,
            SLIDERS_HORIZONTAL,
            SPRAY_BOTTLE,
            STACK,
            SUN,
            TEXT_T,
            TRASH,
        };
    }
}

pub(super) fn setup_icon_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    phosphor::regular::add_to_fonts(&mut fonts);
    ctx.set_fonts(fonts);
}
