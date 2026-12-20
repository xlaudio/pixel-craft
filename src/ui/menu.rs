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

use super::eframe_app::{ColorAdjustmentDialog, EframeApp};
use super::phosphor::regular as icon;
use super::settings::{Appearance, SettingsTab};
use crate::app::{ColorAdjustment, Command, load_command_for_path, save_command_for_path};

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
                .add_filter("Tutti i file", &["*"])
                .pick_file()
            {
                if let Some(path_str) = path.to_str() {
                    app.execute_command(load_command_for_path(path_str.to_owned()));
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
        ui.separator();
        if ui
            .checkbox(
                &mut app.ui.settings.show_pixel_grid,
                "Griglia pixel (Ctrl+G)",
            )
            .on_hover_text(format!(
                "Mostra la griglia dei pixel quando lo zoom è almeno {:.0}%",
                app.ui.settings.pixel_grid_min_zoom * 100.0
            ))
            .changed()
        {
            let _ = app.ui.settings.save();
            ui.close();
        }
        if ui
            .checkbox(
                &mut app.ui.settings.show_cursor_coordinates,
                "Coordinate cursore in barra di stato",
            )
            .changed()
        {
            let _ = app.ui.settings.save();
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
                    app.ui.settings.appearance == Appearance::System,
                    format!("{} System", icon::MONITOR),
                )
                .on_hover_text(
                    "Segue il tema di sistema quando il sistema operativo lo rende disponibile.",
                )
                .clicked()
            {
                app.ui.settings.appearance = Appearance::System;
                let _ = app.ui.settings.save();
            }
            if ui
                .selectable_label(
                    app.ui.settings.appearance == Appearance::Dark,
                    format!("{} Dark", icon::MOON),
                )
                .clicked()
            {
                app.ui.settings.appearance = Appearance::Dark;
                let _ = app.ui.settings.save();
            }
            if ui
                .selectable_label(
                    app.ui.settings.appearance == Appearance::Light,
                    format!("{} Light", icon::SUN),
                )
                .clicked()
            {
                app.ui.settings.appearance = Appearance::Light;
                let _ = app.ui.settings.save();
            }
        });
        ui.separator();
        if icon_button(ui, icon::GEAR, "Impostazioni...").clicked() {
            app.ui.settings_tab = SettingsTab::General;
            app.ui.capturing_shortcut_for = None;
            app.ui.show_settings_dialog = true;
            ui.close();
        }
    });
}

const WELCOME_PAGE_URL: &str = "https://github.com/xlaudio/pixel-craft";

pub fn show_menu_help(app: &mut EframeApp, ui: &mut egui::Ui) {
    ui.menu_button(format!("{} Help", icon::INFO), |ui| {
        if icon_button(ui, icon::MONITOR, "Welcome Page")
            .on_hover_text(WELCOME_PAGE_URL)
            .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(WELCOME_PAGE_URL));
            ui.close();
        }
        ui.separator();
        if icon_button(ui, icon::INFO, "About PixelCraft").clicked() {
            app.ui.show_about_dialog = true;
            ui.close();
        }
    });
}
