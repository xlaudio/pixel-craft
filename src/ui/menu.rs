//! # menu.rs — Barra dei menu dell'applicazione
//!
//! Contiene le voci dei menu a tendina visibili nella barra superiore.
//!
//! ## Funzioni esportate
//! - [`menu_action_button`] — Helper: crea un pulsante da menu con icona,
//!   testo, shortcut e stato abilitato/disabilitato
//! - [`show_menu_file`]     — Menu **File**: Nuovo, Apri, Salva, Salva con nome,
//!   Esci
//! - [`show_menu_edit`]     — Menu **Edit**: Undo/Redo, Cut/Copy/Paste,
//!   Select All, Deselect, Copy/Paste to/from File
//! - [`show_menu_view`]     — Menu **View**: Zoom 100%, Ingrandisci, Rimpicciolisci, Centra
//! - [`show_menu_image`]    — Menu **Image**: Ritaglia, Svuota livello,
//!   Flip, Ruota immagine, Inverti colori, Ridimensiona
//! - [`show_menu_colors`]   — Menu **Colors**: Inverti colori
//! - [`show_menu_settings`] — Menu **Settings**: Appearance, scorciatoie e barre

use eframe::egui;
use egui::Vec2;

use super::eframe_app::{Appearance, ColorAdjustmentDialog, EframeApp};
use super::phosphor::regular as icon;
use crate::app::{ColorAdjustment, Command};

// ============================================================================
// HELPER PER VOCI DEI MENU
// ============================================================================

/// Crea un pulsante da menu con icona, testo, shortcut e stato abilitato/disabilitato.
pub fn menu_action_button(
    ui: &mut egui::Ui,
    enabled: bool,
    icon: &str,
    text: &str,
    shortcut: &str,
) -> egui::Response {
    let mut btn = egui::Button::new(format!("{}  {}", icon, text));
    if !shortcut.is_empty() {
        btn = btn.shortcut_text(shortcut);
    }
    btn = btn.min_size(Vec2::new(235.0, 24.0));
    ui.add_enabled(enabled, btn)
}

fn icon_button(ui: &mut egui::Ui, icon: &str, text: &str) -> egui::Response {
    ui.button(format!("{}  {}", icon, text))
}

// ============================================================================
// MENU FILE
// ============================================================================

pub fn show_menu_file(app: &mut EframeApp, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.menu_button("File", |ui| {
        if icon_button(ui, icon::FILE_PLUS, "Nuovo...").clicked() {
            app.ui.new_image_width = app.width;
            app.ui.new_image_height = app.height;
            app.ui.show_new_image_dialog = true;
            ui.close();
        }
        if icon_button(ui, icon::FOLDER_OPEN, "Apri...").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Documento OpenRaster", &["ora"])
                .add_filter("Immagine PNG", &["png"])
                .add_filter("Immagine JPEG", &["jpg", "jpeg"])
                .add_filter("Immagine BMP", &["bmp"])
                .add_filter("Immagine JPEG", &["jpg", "jpeg"])
                .pick_file()
            {
                if let Some(path_str) = path.to_str() {
                    app.execute_command(open_command_for_path(path_str.to_owned()));
                }
            }
            ui.close();
        }
        ui.separator();
        if icon_button(ui, icon::FLOPPY_DISK, "Salva").clicked() {
            let path = app
                .current_filepath
                .clone()
                .unwrap_or_else(|| "output.png".to_string());
            app.execute_command(save_command_for_path(path));
            ui.close();
        }
        if icon_button(ui, icon::FILE_ARROW_DOWN, "Salva con nome...").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Documento OpenRaster", &["ora"])
                .add_filter("Immagine PNG", &["png"])
                .add_filter("Immagine JPEG", &["jpg", "jpeg"])
                .add_filter("Immagine BMP", &["bmp"])
                .add_filter("Immagine WebP", &["webp"])
                .save_file()
            {
                if let Some(path_str) = path.to_str() {
                    app.execute_command(save_command_for_path(path_str.to_owned()));
                }
            }
            ui.close();
        }
        if icon_button(ui, icon::PRINTER, "Stampa...").clicked() {
            app.ui.show_print_dialog = true;
            ui.close();
        }
        ui.separator();
        if icon_button(ui, icon::SIGN_OUT, "Esci").clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    });
}

fn save_command_for_path(path: String) -> Command {
    let extension = std::path::Path::new(&path)
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("");
    if extension.eq_ignore_ascii_case("ora") {
        Command::SaveOpenRaster(path)
    } else if extension.eq_ignore_ascii_case("jpg") || extension.eq_ignore_ascii_case("jpeg") {
        Command::SaveJpeg(path)
    } else if extension.eq_ignore_ascii_case("bmp") {
        Command::SaveBmp(path)
    } else if extension.eq_ignore_ascii_case("webp") {
        Command::SaveWebP(path)
    } else {
        Command::SavePng(path)
    }
}

fn open_command_for_path(path: String) -> Command {
    if std::path::Path::new(&path)
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ora"))
    {
        Command::LoadOpenRaster(path)
    } else {
        Command::LoadPng(path)
    }
}

// ============================================================================
// MENU EDIT
// ============================================================================

pub fn show_menu_edit(app: &mut EframeApp, ui: &mut egui::Ui) {
    ui.menu_button("Edit", |ui| {
        ui.set_min_width(240.0);

        let can_undo = !app.undo_stack.is_empty();
        let can_redo = !app.redo_stack.is_empty();
        let has_sel = app.has_selection();
        let can_paste = true;
        let can_paste_in_new_window = app.clipboard.is_some();

        if menu_action_button(
            ui,
            can_undo,
            icon::ARROW_COUNTER_CLOCKWISE,
            "Undo",
            "Ctrl+Z",
        )
        .clicked()
        {
            app.execute_command(Command::Undo);
            ui.close();
        }
        if menu_action_button(ui, can_redo, icon::ARROW_CLOCKWISE, "Redo", "Ctrl+Shift+Z").clicked()
        {
            app.execute_command(Command::Redo);
            ui.close();
        }
        ui.separator();
        if menu_action_button(ui, has_sel, icon::SCISSORS, "Cut", "Ctrl+X").clicked() {
            app.execute_command(Command::CutSelection);
            ui.close();
        }
        if menu_action_button(ui, has_sel, icon::COPY, "Copy", "Ctrl+C").clicked() {
            app.execute_command(Command::CopySelection);
            ui.close();
        }
        if menu_action_button(
            ui,
            can_paste,
            icon::CLIPBOARD_TEXT,
            "Paste as New Layer",
            "Ctrl+V",
        )
        .clicked()
        {
            app.execute_command(if app.clipboard.is_some() {
                Command::Paste
            } else {
                Command::PasteFromSystemClipboard
            });
            ui.close();
        }
        if menu_action_button(
            ui,
            can_paste_in_new_window,
            icon::CLIPBOARD_TEXT,
            "Paste in New Window",
            "Ctrl+Shift+V",
        )
        .clicked()
        {
            app.execute_command(Command::PasteInNewWindow);
            ui.close();
        }
        if menu_action_button(ui, has_sel, icon::TRASH, "Delete Selection", "Del").clicked() {
            app.execute_command(Command::DeleteSelection);
            ui.close();
        }
        ui.separator();
        if menu_action_button(ui, true, icon::SELECTION_ALL, "Select All", "Ctrl+A").clicked() {
            app.execute_command(Command::SelectAll);
            ui.close();
        }
        if menu_action_button(
            ui,
            has_sel,
            icon::SELECTION_SLASH,
            "Deselect",
            "Ctrl+Shift+A",
        )
        .clicked()
        {
            app.execute_command(Command::Deselect);
            ui.close();
        }
        ui.separator();
        if menu_action_button(ui, has_sel, icon::FILE_ARROW_DOWN, "Copy to File...", "").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Immagine PNG", &["png"])
                .save_file()
            {
                if let Some(path) = path.to_str() {
                    app.execute_command(Command::CopySelectionToFile(path.to_owned()));
                }
            }
            ui.close();
        }
        if menu_action_button(ui, true, icon::FILE_ARROW_UP, "Paste From File...", "").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Immagini", &["png", "jpg", "jpeg"])
                .pick_file()
            {
                if let Some(path) = path.to_str() {
                    app.execute_command(Command::PasteFromFile(path.to_owned()));
                }
            }
            ui.close();
        }
    });
}

// ============================================================================
// MENU VIEW
// ============================================================================

pub fn show_menu_view(app: &mut EframeApp, ui: &mut egui::Ui) {
    ui.menu_button("View", |ui| {
        if icon_button(ui, icon::MAGNIFYING_GLASS, "Zoom 100% (Ctrl+0)").clicked() {
            app.reset_view();
            ui.close();
        }
        if icon_button(ui, icon::MAGNIFYING_GLASS_PLUS, "Ingrandisci").clicked() {
            app.zoom_by(1.25);
            ui.close();
        }
        if icon_button(ui, icon::MAGNIFYING_GLASS_MINUS, "Rimpicciolisci").clicked() {
            app.zoom_by(1.0 / 1.25);
            ui.close();
        }
        if icon_button(ui, icon::CROSSHAIR, "Centra Vista").clicked() {
            app.reset_view();
            ui.close();
        }
    });
}

// ============================================================================
// MENU IMAGE
// ============================================================================

pub fn show_menu_image(app: &mut EframeApp, ui: &mut egui::Ui) {
    ui.menu_button("Image", |ui| {
        let has_sel = app.has_selection();
        if ui
            .add_enabled(
                has_sel,
                egui::Button::new(format!("{}  Ritaglia alla selezione", icon::CROP)),
            )
            .clicked()
        {
            app.execute_command(Command::CropToSelection);
            ui.close();
        }
        if icon_button(ui, icon::ERASER, "Svuota livello attivo").clicked() {
            app.execute_command(Command::ClearActiveLayer);
            ui.close();
        }
        ui.separator();
        if icon_button(ui, icon::FLIP_HORIZONTAL, "Rifletti orizzontalmente").clicked() {
            app.execute_command(Command::FlipHorizontal);
            ui.close();
        }
        if icon_button(ui, icon::FLIP_VERTICAL, "Rifletti verticalmente").clicked() {
            app.execute_command(Command::FlipVertical);
            ui.close();
        }
        if icon_button(ui, icon::ARROW_CLOCKWISE, "Ruota immagine...").clicked() {
            app.ui.rotation_angle_mode = 0;
            app.ui.rotation_custom_degrees = 2;
            app.ui.rotation_clockwise = true;
            app.ui.show_rotate_image_dialog = true;
            ui.close();
        }
        ui.separator();
        if icon_button(ui, icon::ARROWS_OUT, "Ridimensiona / Scala...").clicked() {
            app.ui.resize_image_width = app.width;
            app.ui.resize_image_height = app.height;
            app.ui.lock_resize_aspect_ratio = true;
            app.ui.show_resize_image_dialog = true;
            ui.close();
        }
    });
}

// ============================================================================
// MENU COLORS
// ============================================================================

pub fn show_menu_colors(app: &mut EframeApp, ui: &mut egui::Ui) {
    ui.menu_button("Colors", |ui| {
        if icon_button(ui, icon::CIRCLE_HALF_TILT, "Inverti colori").clicked() {
            app.execute_command(Command::InvertColors);
            ui.close();
        }
        ui.separator();
        if icon_button(ui, icon::CIRCLE_HALF_TILT, "Scala di grigi").clicked() {
            app.execute_command(Command::ApplyColorAdjustment(ColorAdjustment::Grayscale));
            ui.close();
        }
        if icon_button(ui, icon::CROSSHAIR, "Soglia bianco e nero...").clicked() {
            app.ui.color_adjustment_dialog = Some(ColorAdjustmentDialog::Threshold);
            ui.close();
        }
        if icon_button(ui, icon::STACK, "Posterizza...").clicked() {
            app.ui.color_adjustment_dialog = Some(ColorAdjustmentDialog::Posterize);
            ui.close();
        }
        if icon_button(ui, icon::SLIDERS_HORIZONTAL, "Luminosità e contrasto...").clicked() {
            app.ui.color_adjustment_dialog = Some(ColorAdjustmentDialog::BrightnessContrast);
            ui.close();
        }
    });
}

// ============================================================================
// MENU SETTINGS
// ============================================================================

pub fn show_menu_settings(app: &mut EframeApp, ui: &mut egui::Ui) {
    ui.menu_button("Settings", |ui| {
        ui.menu_button(format!("{} Appearance", icon::MONITOR), |ui| {
            if ui
                .selectable_label(
                    app.ui.appearance == Appearance::System,
                    format!("{} System", icon::MONITOR),
                )
                .on_hover_text(
                    "Segue il tema di sistema quando il sistema operativo lo rende disponibile.",
                )
                .clicked()
            {
                app.ui.appearance = Appearance::System;
            }
            if ui
                .selectable_label(
                    app.ui.appearance == Appearance::Dark,
                    format!("{} Dark", icon::MOON),
                )
                .clicked()
            {
                app.ui.appearance = Appearance::Dark;
            }
            if ui
                .selectable_label(
                    app.ui.appearance == Appearance::Light,
                    format!("{} Light", icon::SUN),
                )
                .clicked()
            {
                app.ui.appearance = Appearance::Light;
            }
        });
        ui.separator();
        if icon_button(ui, icon::KEYBOARD, "Configura scorciatoie...").clicked() {
            app.show_notice("Not yet implemented: Configura scorciatoie");
            ui.close();
        }
        if icon_button(
            ui,
            icon::SLIDERS_HORIZONTAL,
            "Configura barre degli strumenti...",
        )
        .clicked()
        {
            app.show_notice("Not yet implemented: Configura barre degli strumenti");
            ui.close();
        }
    });
}

pub fn show_menu_help(app: &mut EframeApp, ui: &mut egui::Ui) {
    ui.menu_button(format!("{} Help", icon::INFO), |ui| {
        if icon_button(ui, icon::INFO, "About PixelCraft").clicked() {
            app.ui.show_about_dialog = true;
            ui.close();
        }
    });
}
