//! Dialoghi per la creazione, il ridimensionamento e la stampa dei documenti.

use eframe::egui;
use egui::{Color32, Vec2};

use super::eframe_app::{ColorAdjustmentDialog, ColorDialogTarget, EframeApp};
use super::phosphor::regular as icon;
use super::settings::{
    ALL_TOOLS, AppSettings, Appearance, SettingsTab, ShortcutConfig, tool_label,
};
use crate::app::{ColorAdjustment, Command};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

pub fn show_document_dialogs(app: &mut EframeApp, ctx: &egui::Context) {
    const MAX_DIMENSION: usize = 16_384;
    const MAX_PIXELS: usize = 100_000_000;
    const NEW_IMAGE_PRESETS: &[(&str, usize, usize)] = &[
        ("1024×768 px", 1024, 768),
        ("HD · 1920×1080 px", 1920, 1080),
        ("Quadrata · 2048×2048 px", 2048, 2048),
        ("Social · 1080×1080 px", 1080, 1080),
        // TODO(revisione): riattivare A0, A1 e A2 dopo aver verificato memoria,
        // prestazioni e comportamento della cronologia su tele molto grandi.
        // ("A0 · 6622×9354 px · 200 dpi", 6622, 9354),
        // ("A1 · 4677×6622 px · 200 dpi", 4677, 6622),
        // ("A2 · 4961×7016 px · 300 dpi", 4961, 7016),
        ("A3 · 3508×4961 px · 300 dpi", 3508, 4961),
        ("A4 · 2480×3508 px · 300 dpi", 2480, 3508),
        ("A5 · 1748×2480 px · 300 dpi", 1748, 2480),
    ];

    if app.ui.show_new_image_dialog {
        let mut open = app.ui.show_new_image_dialog;
        let mut create_requested = false;
        let mut cancel_requested = false;
        egui::Window::new("Nuova immagine")
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(390.0, 270.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.weak("Dimensioni della tela in pixel");
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.button("?").on_hover_text(
                                "Inserisci larghezza e altezza in pixel. Puoi usare la rotellina del mouse sopra un campo.",
                            );
                        },
                    );
                });
                ui.add_space(6.0);
                let selected_preset = NEW_IMAGE_PRESETS
                    .iter()
                    .find(|(_, width, height)| {
                        *width == app.ui.new_image_width && *height == app.ui.new_image_height
                    })
                    .map(|(name, _, _)| *name)
                    .unwrap_or("Personalizzato");
                ui.horizontal(|ui| {
                    ui.add_sized([82.0, 28.0], egui::Label::new("Preset:"));
                    egui::ComboBox::from_id_salt("new_image_preset")
                        .selected_text(selected_preset)
                        .width(190.0)
                        .show_ui(ui, |ui| {
                            for &(name, width, height) in NEW_IMAGE_PRESETS {
                                if ui
                                    .add_sized([190.0, 24.0], egui::Button::new(name))
                                    .clicked()
                                {
                                    app.ui.new_image_width = width;
                                    app.ui.new_image_height = height;
                                }
                            }
                        });
                });
                ui.add_space(4.0);
                dimension_input(ui, "Larghezza:", &mut app.ui.new_image_width, MAX_DIMENSION);
                dimension_input(ui, "Altezza:", &mut app.ui.new_image_height, MAX_DIMENSION);
                let dimensions_valid = app
                    .ui
                    .new_image_width
                    .checked_mul(app.ui.new_image_height)
                    .is_some_and(|pixels| pixels <= MAX_PIXELS);
                if !dimensions_valid {
                    ui.colored_label(Color32::RED, "La tela non può superare 100 megapixel.");
                }
                ui.add_space(8.0);
                ui.separator();
                (create_requested, cancel_requested) =
                    dialog_actions(ui, "Crea", dimensions_valid);
            });
        app.ui.show_new_image_dialog = open && !cancel_requested && !create_requested;
        if create_requested {
            app.execute_command(Command::NewCanvas {
                width: app.ui.new_image_width,
                height: app.ui.new_image_height,
            });
        }
    }

    if app.ui.show_resize_image_dialog {
        let mut open = app.ui.show_resize_image_dialog;
        let original_ratio = app.width as f64 / app.height as f64;
        let mut resize_requested = false;
        let mut cancel_requested = false;
        egui::Window::new("Ridimensiona immagine")
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(360.0, 230.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.weak(format!(
                        "Dimensioni attuali: {} x {} px",
                        app.width, app.height
                    ));
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.button("?").on_hover_text(
                                "Modifica le dimensioni in pixel. Attiva Mantieni proporzioni per conservare il rapporto originale.",
                            );
                        },
                    );
                });
                ui.add_space(6.0);
                let width_changed =
                    dimension_input(ui, "Larghezza:", &mut app.ui.resize_image_width, MAX_DIMENSION);
                if width_changed && app.ui.lock_resize_aspect_ratio {
                    app.ui.resize_image_height = ((app.ui.resize_image_width as f64 / original_ratio)
                        .round() as usize)
                        .clamp(1, MAX_DIMENSION);
                }
                let height_changed =
                    dimension_input(ui, "Altezza:", &mut app.ui.resize_image_height, MAX_DIMENSION);
                if height_changed && app.ui.lock_resize_aspect_ratio {
                    app.ui.resize_image_width = ((app.ui.resize_image_height as f64 * original_ratio)
                        .round() as usize)
                        .clamp(1, MAX_DIMENSION);
                }
                ui.add_space(4.0);
                ui.checkbox(&mut app.ui.lock_resize_aspect_ratio, "Mantieni proporzioni");
                let dimensions_valid = app
                    .ui
                    .resize_image_width
                    .checked_mul(app.ui.resize_image_height)
                    .is_some_and(|pixels| pixels <= MAX_PIXELS);
                if !dimensions_valid {
                    ui.colored_label(Color32::RED, "La tela non può superare 100 megapixel.");
                }
                ui.add_space(8.0);
                ui.separator();
                (resize_requested, cancel_requested) =
                    dialog_actions(ui, "Ridimensiona", dimensions_valid);
            });
        app.ui.show_resize_image_dialog = open && !cancel_requested && !resize_requested;
        if resize_requested {
            app.execute_command(Command::ResizeCanvas {
                width: app.ui.resize_image_width,
                height: app.ui.resize_image_height,
            });
        }
    }

    if app.ui.show_rotate_image_dialog {
        let mut open = app.ui.show_rotate_image_dialog;
        let angle_degrees = match app.ui.rotation_angle_mode {
            0 => 90,
            1 => 180,
            2 => 270,
            _ => app.ui.rotation_custom_degrees,
        };
        let dimensions = app.dimensions_after_rotation(angle_degrees, app.ui.rotation_clockwise);
        let mut rotate_requested = false;
        let mut cancel_requested = false;
        egui::Window::new("Ruota immagine")
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(390.0, 360.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("Dimensioni")
                                .strong()
                                .color(ui.visuals().text_color()),
                        );
                    });
                    ui.add_space(6.0);
                    ui.label(format!("Originale: {} x {} px", app.width, app.height));
                    if let Some((width, height)) = dimensions {
                        ui.label(format!("Dopo la rotazione: {} x {} px", width, height));
                    } else {
                        ui.colored_label(
                            Color32::RED,
                            "Le dimensioni risultanti superano il limite consentito.",
                        );
                    }
                });

                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("Direzione")
                                .strong()
                                .color(ui.visuals().text_color()),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut app.ui.rotation_clockwise, false, "↺ Antioraria");
                        ui.radio_value(&mut app.ui.rotation_clockwise, true, "↻ Oraria");
                    });
                });

                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("Angolo")
                                .strong()
                                .color(ui.visuals().text_color()),
                        );
                    });
                    ui.radio_value(&mut app.ui.rotation_angle_mode, 0, "90 gradi");
                    ui.radio_value(&mut app.ui.rotation_angle_mode, 1, "180 gradi");
                    ui.radio_value(&mut app.ui.rotation_angle_mode, 2, "270 gradi");
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut app.ui.rotation_angle_mode, 3, "Personalizzato:");
                        ui.add_enabled(
                            app.ui.rotation_angle_mode == 3,
                            egui::DragValue::new(&mut app.ui.rotation_custom_degrees)
                                .range(0..=360)
                                .suffix(" gradi"),
                        );
                    });
                });

                ui.add_space(6.0);
                ui.separator();
                (rotate_requested, cancel_requested) =
                    dialog_actions(ui, "Ruota", dimensions.is_some());
            });
        app.ui.show_rotate_image_dialog = open && !cancel_requested && !rotate_requested;
        if rotate_requested {
            app.execute_command(Command::RotateImage {
                angle_degrees,
                clockwise: app.ui.rotation_clockwise,
            });
        }
    }

    if app.ui.show_print_dialog {
        let mut open = app.ui.show_print_dialog;
        let mut print_requested = false;
        let mut cancel_requested = false;
        egui::Window::new("Stampa immagine")
            .collapsible(false)
            .resizable(false)
            .default_width(470.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Stampante")
                            .strong()
                            .color(ui.visuals().text_color()),
                    );
                });
                ui.add_space(8.0);
                egui::Grid::new("print_dialog_details")
                    .num_columns(3)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Nome:");
                        egui::ComboBox::from_id_salt("print_dialog_printer")
                            .selected_text("Stampa su file (PDF)")
                            .show_ui(ui, |ui| {
                                let _ = ui.selectable_label(true, "Stampa su file (PDF)");
                            });
                        ui.add_enabled(false, egui::Button::new("Proprietà"));
                        ui.end_row();

                        ui.label("Posizione:");
                        ui.label("File locale");
                        ui.label("");
                        ui.end_row();

                        ui.label("Tipo:");
                        ui.label("Documento PDF");
                        ui.label("");
                        ui.end_row();
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("File di output:");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.ui.print_output_path)
                            .desired_width(310.0),
                    );
                    if ui.button("Sfoglia...").clicked() {
                        let mut dialog = rfd::FileDialog::new()
                            .add_filter("Documento PDF", &["pdf"])
                            .set_file_name("immagine.pdf");
                        if let Some(parent) =
                            std::path::Path::new(&app.ui.print_output_path).parent()
                        {
                            dialog = dialog.set_directory(parent);
                        }
                        if let Some(path) = dialog.save_file() {
                            app.ui.print_output_path = path.to_string_lossy().into_owned();
                        }
                    }
                });
                ui.add_space(8.0);
                ui.separator();
                (print_requested, cancel_requested) = dialog_actions(ui, "Stampa", true);
            });
        app.ui.show_print_dialog = open && !cancel_requested && !print_requested;
        if print_requested {
            if app.ui.print_output_path.trim().is_empty() {
                app.show_notice("Specifica il percorso del file PDF.");
                app.ui.show_print_dialog = true;
            } else {
                let path = app.ui.print_output_path.clone();
                app.execute_command(Command::SavePdf(path));
            }
        }
    }
}

pub fn show_color_dialog(app: &mut EframeApp, ctx: &egui::Context) {
    let Some(target) = app.ui.color_dialog_target else {
        return;
    };

    let title = match target {
        ColorDialogTarget::Foreground => "Colore primo piano",
        ColorDialogTarget::Background => "Colore sfondo",
    };
    let mut open = true;
    let mut accept_requested = false;
    let mut cancel_requested = false;
    egui::Window::new(title)
        .id(egui::Id::unique("custom_color_dialog"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            let mut hex_changed = false;
            let mut rgb_changed = false;

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label("Colori base");
                    egui::Grid::new("color_dialog_palette")
                        .num_columns(6)
                        .spacing([3.0, 3.0])
                        .show(ui, |ui| {
                            for (index, color) in app.ui.palette.iter().copied().enumerate() {
                                if ui
                                    .add_sized([22.0, 22.0], egui::Button::new("").fill(color))
                                    .clicked()
                                {
                                    app.ui.color_dialog_color = color;
                                }
                                if index % 6 == 5 {
                                    ui.end_row();
                                }
                            }
                        });
                    ui.add_space(12.0);
                    ui.label("Anteprima");
                    egui::color_picker::show_color(
                        ui,
                        app.ui.color_dialog_color,
                        Vec2::new(150.0, 48.0),
                    );
                });

                ui.separator();
                ui.vertical(|ui| {
                    egui::color_picker::color_picker_color32(
                        ui,
                        &mut app.ui.color_dialog_color,
                        egui::color_picker::Alpha::OnlyBlend,
                    );

                    ui.separator();
                    egui::Grid::new("color_rgba_fields")
                        .num_columns(2)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("HEX");
                            let hex_response = ui.add_sized(
                                [95.0, 22.0],
                                egui::TextEdit::singleline(&mut app.ui.color_hex_input),
                            );
                            if hex_response.changed() {
                                let hex = app.ui.color_hex_input.trim_start_matches('#').trim();
                                if hex.len() == 6 || hex.len() == 8 {
                                    if let Ok(value) = u32::from_str_radix(hex, 16) {
                                        let (r, g, b, a) = if hex.len() == 6 {
                                            (
                                                (value >> 16) as u8,
                                                (value >> 8) as u8,
                                                value as u8,
                                                255,
                                            )
                                        } else {
                                            (
                                                (value >> 24) as u8,
                                                ((value >> 16) & 0xFF) as u8,
                                                ((value >> 8) & 0xFF) as u8,
                                                value as u8,
                                            )
                                        };
                                        app.ui.color_dialog_color =
                                            Color32::from_rgba_unmultiplied(r, g, b, a);
                                        app.ui.color_rgb = [r, g, b];
                                        app.ui.color_alpha = a;
                                        hex_changed = true;
                                    }
                                }
                            }
                            ui.end_row();

                            ui.label("R");
                            rgb_changed |= ui
                                .add(egui::DragValue::new(&mut app.ui.color_rgb[0]).range(0..=255))
                                .changed();
                            ui.end_row();
                            ui.label("G");
                            rgb_changed |= ui
                                .add(egui::DragValue::new(&mut app.ui.color_rgb[1]).range(0..=255))
                                .changed();
                            ui.end_row();
                            ui.label("B");
                            rgb_changed |= ui
                                .add(egui::DragValue::new(&mut app.ui.color_rgb[2]).range(0..=255))
                                .changed();
                            ui.end_row();
                            ui.label("A");
                            let alpha_changed = ui
                                .add(egui::DragValue::new(&mut app.ui.color_alpha).range(0..=255))
                                .changed();
                            rgb_changed |= alpha_changed;
                            ui.end_row();
                        });
                    if rgb_changed {
                        app.ui.color_dialog_color = Color32::from_rgba_unmultiplied(
                            app.ui.color_rgb[0],
                            app.ui.color_rgb[1],
                            app.ui.color_rgb[2],
                            app.ui.color_alpha,
                        );
                    }
                });
            });

            if !hex_changed && !rgb_changed {
                let [r, g, b, a] = app.ui.color_dialog_color.to_srgba_unmultiplied();
                app.ui.color_rgb = [r, g, b];
                app.ui.color_alpha = a;
                app.ui.color_hex_input = format!("{r:02X}{g:02X}{b:02X}{a:02X}");
            } else if rgb_changed {
                let [r, g, b, a] = app.ui.color_dialog_color.to_srgba_unmultiplied();
                app.ui.color_hex_input = format!("{r:02X}{g:02X}{b:02X}{a:02X}");
            }

            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                cancel_requested = ui.button("Annulla").clicked();
                accept_requested = ui.button("OK").clicked();
            });
        });

    if accept_requested {
        match target {
            ColorDialogTarget::Foreground => app.execute_command(Command::SetForegroundColor(
                app.ui.color_dialog_color.into(),
            )),
            ColorDialogTarget::Background => app.execute_command(Command::SetBackgroundColor(
                app.ui.color_dialog_color.into(),
            )),
        }
        app.ui.color_dialog_target = None;
    } else if cancel_requested || !open {
        app.ui.color_dialog_target = None;
    }
}

pub fn show_color_adjustment_dialog(app: &mut EframeApp, ctx: &egui::Context) {
    let Some(kind) = app.ui.color_adjustment_dialog else {
        return;
    };

    let title = match kind {
        ColorAdjustmentDialog::Threshold => "Soglia bianco e nero",
        ColorAdjustmentDialog::Posterize => "Posterizzazione",
        ColorAdjustmentDialog::BrightnessContrast => "Luminosità e contrasto",
    };
    let mut open = true;
    let mut apply_requested = false;
    let mut cancel_requested = false;

    egui::Window::new(title)
        .id(egui::Id::unique("color_adjustment_dialog"))
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(380.0, 190.0))
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            match kind {
                ColorAdjustmentDialog::Threshold => {
                    ui.add(
                        egui::Slider::new(&mut app.ui.threshold_value, 0..=255)
                            .text("Soglia")
                            .show_value(true),
                    );
                }
                ColorAdjustmentDialog::Posterize => {
                    ui.add(
                        egui::Slider::new(&mut app.ui.posterize_levels, 2..=16)
                            .text("Livelli per canale")
                            .show_value(true),
                    );
                }
                ColorAdjustmentDialog::BrightnessContrast => {
                    ui.add(
                        egui::Slider::new(&mut app.ui.color_brightness, -100..=100)
                            .text("Luminosità")
                            .show_value(true),
                    );
                    ui.add(
                        egui::Slider::new(&mut app.ui.color_contrast, -100..=100)
                            .text("Contrasto")
                            .show_value(true),
                    );
                }
            }
            ui.add_space(8.0);
            ui.separator();
            (apply_requested, cancel_requested) = dialog_actions(ui, "Applica", true);
        });

    if apply_requested {
        let adjustment = match kind {
            ColorAdjustmentDialog::Threshold => ColorAdjustment::Threshold {
                value: app.ui.threshold_value,
            },
            ColorAdjustmentDialog::Posterize => ColorAdjustment::Posterize {
                levels: app.ui.posterize_levels,
            },
            ColorAdjustmentDialog::BrightnessContrast => ColorAdjustment::BrightnessContrast {
                brightness: app.ui.color_brightness,
                contrast: app.ui.color_contrast,
            },
        };
        app.execute_command(Command::ApplyColorAdjustment(adjustment));
        app.ui.color_adjustment_dialog = None;
    } else if cancel_requested || !open {
        app.ui.color_adjustment_dialog = None;
    }
}

pub fn show_about_dialog(app: &mut EframeApp, ctx: &egui::Context) {
    if !app.ui.show_about_dialog {
        return;
    }

    let system_info = app
        .ui
        .about_system_info
        .get_or_insert_with(collect_system_configuration)
        .clone();
    let mut open = app.ui.show_about_dialog;
    let mut close_requested = false;

    egui::Window::new(format!("{} About PixelCraft", icon::INFO))
        .id(egui::Id::unique("about_dialog"))
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(440.0, 330.0))
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("PixelCraft");
                ui.label(format!("Versione {}", env!("CARGO_PKG_VERSION")));
                ui.label("Editor di pixel art e immagini raster");
            });
            ui.add_space(12.0);
            ui.separator();
            ui.label(
                egui::RichText::new("Configurazione di sistema")
                    .strong()
                    .color(ui.visuals().text_color()),
            );
            ui.add_space(4.0);
            egui::Grid::new("about_system_configuration")
                .num_columns(2)
                .spacing([16.0, 6.0])
                .show(ui, |ui| {
                    for (label, value) in &system_info {
                        ui.weak(label);
                        ui.label(value);
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close_requested = ui.button("Chiudi").clicked();
            });
        });

    app.ui.show_about_dialog = open && !close_requested;
}

pub fn show_settings_dialog(app: &mut EframeApp, ctx: &egui::Context) {
    if !app.ui.show_settings_dialog {
        return;
    }

    let mut open = app.ui.show_settings_dialog;
    let mut close_requested = false;
    let mut changed = false;

    egui::Window::new(format!("{} Impostazioni", icon::GEAR))
        .id(egui::Id::unique("settings_dialog"))
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(520.0, 440.0))
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if settings_choice_button(
                    ui,
                    app.ui.settings_tab == SettingsTab::General,
                    format!("{} Generale", icon::SLIDERS_HORIZONTAL),
                )
                .clicked() {
                    app.ui.settings_tab = SettingsTab::General;
                    app.ui.capturing_shortcut_for = None;
                }
                if settings_choice_button(
                    ui,
                    app.ui.settings_tab == SettingsTab::Shortcuts,
                    format!("{} Configura scorciatoie", icon::KEYBOARD),
                )
                .clicked() {
                    app.ui.settings_tab = SettingsTab::Shortcuts;
                }
            });
            ui.separator();

            match app.ui.settings_tab {
                SettingsTab::General => {
                    egui::ScrollArea::vertical()
                        .max_height(335.0)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Aspetto").strong());
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                for (mode, label) in [
                                    (Appearance::System, "Sistema"),
                                    (Appearance::Dark, "Scuro (Dark)"),
                                    (Appearance::Light, "Chiaro (Light)"),
                                ] {
                                    if settings_choice_button(
                                        ui,
                                        app.ui.settings.appearance == mode,
                                        label,
                                    )
                                    .clicked() {
                                        app.ui.settings.appearance = mode;
                                        changed = true;
                                    }
                                }
                            });

                            ui.add_space(10.0);
                            ui.separator();
                            ui.label(egui::RichText::new("Griglia pixel e barra di stato").strong());
                            ui.add_space(4.0);
                            if ui
                                .checkbox(
                                    &mut app.ui.settings.show_pixel_grid,
                                    "Mostra griglia pixel ad alto zoom (Ctrl+G)",
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            ui.horizontal(|ui| {
                                ui.label("Zoom minimo griglia:");
                                let mut min_zoom_pct =
                                    (app.ui.settings.pixel_grid_min_zoom * 100.0).round() as u32;
                                if ui
                                    .add(
                                        egui::Slider::new(&mut min_zoom_pct, 200..=1600)
                                            .step_by(50.0)
                                            .suffix("%"),
                                    )
                                    .changed()
                                {
                                    app.ui.settings.pixel_grid_min_zoom = min_zoom_pct as f32 / 100.0;
                                    changed = true;
                                }
                            });
                            if ui
                                .checkbox(
                                    &mut app.ui.settings.show_cursor_coordinates,
                                    "Mostra coordinate cursore nella barra di stato",
                                )
                                .changed()
                            {
                                changed = true;
                            }

                            ui.add_space(10.0);
                            ui.separator();
                            ui.label(
                                egui::RichText::new("Nuova tela predefinita e cronologia").strong(),
                            );
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("Larghezza:");
                                if ui
                                    .add(
                                        egui::DragValue::new(
                                            &mut app.ui.settings.default_canvas_width,
                                        )
                                        .range(1..=8192)
                                        .suffix(" px"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                ui.add_space(12.0);
                                ui.label("Altezza:");
                                if ui
                                    .add(
                                        egui::DragValue::new(
                                            &mut app.ui.settings.default_canvas_height,
                                        )
                                        .range(1..=8192)
                                        .suffix(" px"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("Limite passi Undo:");
                                if ui
                                    .add(
                                        egui::Slider::new(
                                            &mut app.ui.settings.max_history,
                                            1..=200,
                                        ),
                                    )
                                    .changed()
                                {
                                    let max_history = app.ui.settings.max_history;
                                    app.execute_command(Command::SetMaxHistory(max_history));
                                    changed = true;
                                }
                            });
                            ui.add_space(8.0);
                            if ui.button("Ripristina impostazioni generali").clicked() {
                                let shortcuts = app.ui.settings.shortcuts.clone();
                                app.ui.settings = AppSettings {
                                    shortcuts,
                                    ..AppSettings::default()
                                };
                                app.execute_command(Command::SetMaxHistory(
                                    app.ui.settings.max_history,
                                ));
                                changed = true;
                            }
                        });
                }
                SettingsTab::Shortcuts => {
                    ui.weak(
                        "Clicca su Modifica e premi un tasto (A–Z, 0–9, F1–F12). Canc rimuove, Esc annulla.",
                    );
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .max_height(290.0)
                        .show(ui, |ui| {
                            egui::Grid::new("settings_shortcuts_grid")
                                .num_columns(4)
                                .spacing([12.0, 6.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    for &tool in ALL_TOOLS {
                                        let is_capturing =
                                            app.ui.capturing_shortcut_for == Some(tool);
                                        let current_key =
                                            app.ui.settings.shortcuts.key_name_for_tool(tool);
                                        ui.label(tool_label(tool));
                                        let badge = if current_key.is_empty() {
                                            "—"
                                        } else {
                                            current_key
                                        };
                                        ui.monospace(badge);
                                        let btn_label = if is_capturing {
                                            "Premi un tasto..."
                                        } else {
                                            "Modifica"
                                        };
                                        if settings_choice_button(ui, is_capturing, btn_label).clicked() {
                                            app.ui.capturing_shortcut_for = if is_capturing {
                                                None
                                            } else {
                                                Some(tool)
                                            };
                                        }
                                        if ui
                                            .add_enabled(
                                                !current_key.is_empty(),
                                                egui::Button::new("Rimuovi").small(),
                                            )
                                            .clicked()
                                        {
                                            app.ui
                                                .settings
                                                .shortcuts
                                                .set_tool_shortcut(tool, None);
                                            app.ui.capturing_shortcut_for = None;
                                            changed = true;
                                        }
                                        ui.end_row();
                                    }
                                });

                            ui.add_space(10.0);
                            ui.separator();
                            ui.label(egui::RichText::new("Scorciatoie fisse").strong());
                            ui.add_space(4.0);
                            egui::Grid::new("fixed_shortcuts_grid")
                                .num_columns(2)
                                .spacing([18.0, 4.0])
                                .show(ui, |ui| {
                                    for (keys, desc) in [
                                        ("Ctrl+Z / Ctrl+Shift+Z", "Undo / Redo"),
                                        ("Ctrl+C / Ctrl+X / Ctrl+V", "Copia / Taglia / Incolla"),
                                        ("Ctrl+A / Ctrl+Shift+A", "Seleziona tutto / Deseleziona"),
                                        ("Canc", "Elimina selezione"),
                                        ("Ctrl+S", "Salva"),
                                        ("Ctrl+0", "Zoom 100% / Centra vista"),
                                        ("Ctrl+G", "Attiva/disattiva griglia pixel"),
                                    ] {
                                        ui.monospace(keys);
                                        ui.label(desc);
                                        ui.end_row();
                                    }
                                });
                        });

                    ui.add_space(4.0);
                    if ui.button("Ripristina scorciatoie predefinite").clicked() {
                        app.ui.settings.shortcuts = ShortcutConfig::default();
                        app.ui.capturing_shortcut_for = None;
                        changed = true;
                    }
                }
            }

            ui.add_space(8.0);
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close_requested = ui.add_sized([96.0, 32.0], egui::Button::new("Chiudi")).clicked();
            });
        });

    if changed {
        let _ = app.ui.settings.save();
    }

    if !open || close_requested {
        app.ui.show_settings_dialog = false;
        app.ui.capturing_shortcut_for = None;
    }
}

fn collect_system_configuration() -> Vec<(String, String)> {
    let refresh = RefreshKind::nothing()
        .with_cpu(
            CpuRefreshKind::everything()
                .without_usage()
                .without_frequency(),
        )
        .with_memory(MemoryRefreshKind::nothing().with_ram());
    let system = System::new_with_specifics(refresh).ok();

    let operating_system = System::long_os_version()
        .or_else(|_| System::os_version())
        .unwrap_or_else(|_| System::name().unwrap_or_else(|_| "Non disponibile".to_owned()));
    let kernel = System::kernel_version().unwrap_or_else(|_| "Non disponibile".to_owned());
    let processor = system
        .as_ref()
        .and_then(|system| system.cpus().first())
        .map(|cpu| cpu.brand().trim())
        .filter(|brand| !brand.is_empty())
        .unwrap_or("Non disponibile")
        .to_owned();
    let logical_cores = system
        .as_ref()
        .map(|system| system.cpus().len())
        .filter(|count| *count > 0)
        .map(|count| count.to_string())
        .unwrap_or_else(|| "Non disponibile".to_owned());
    let physical_cores = System::physical_core_count()
        .map(|count| count.to_string())
        .unwrap_or_else(|_| "Non disponibile".to_owned());
    let memory = system
        .as_ref()
        .map(|system| system.total_memory())
        .filter(|bytes| *bytes > 0)
        .map(|bytes| format!("{:.1} GiB", bytes as f64 / 1_073_741_824.0))
        .unwrap_or_else(|| "Non disponibile".to_owned());

    vec![
        (
            "Sistema operativo".to_owned(),
            format!("{operating_system} ({})", std::env::consts::OS),
        ),
        ("Kernel".to_owned(), kernel),
        ("Architettura".to_owned(), std::env::consts::ARCH.to_owned()),
        ("Processore".to_owned(), processor),
        (
            "Core".to_owned(),
            format!("{physical_cores} fisici · {logical_cores} logici"),
        ),
        ("Memoria RAM".to_owned(), memory),
    ]
}

fn settings_choice_button(
    ui: &mut egui::Ui,
    selected: bool,
    label: impl Into<String>,
) -> egui::Response {
    let text_color = if selected {
        Color32::WHITE
    } else {
        ui.visuals().text_color()
    };
    let mut button = egui::Button::new(egui::RichText::new(label.into()).color(text_color));
    if selected {
        button = button.fill(ui.visuals().selection.bg_fill);
    }
    ui.add(button)
}

fn dimension_input(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut usize,
    max_dimension: usize,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_sized([82.0, 28.0], egui::Label::new(label).truncate());
        let input_response = ui.add_sized(
            [190.0, 28.0],
            egui::DragValue::new(value)
                .speed(1.0)
                .range(1..=max_dimension),
        );
        changed |= input_response.changed();

        let spinner_id = ui.make_persistent_id(("dimension_spinner", label));
        let (spinner_rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 28.0), egui::Sense::hover());
        let up_rect = egui::Rect::from_min_size(spinner_rect.min, Vec2::new(18.0, 14.0));
        let down_rect = egui::Rect::from_min_size(
            egui::pos2(spinner_rect.min.x, spinner_rect.min.y + 14.0),
            Vec2::new(18.0, 14.0),
        );
        let up_response = ui.interact(up_rect, spinner_id.with("up"), egui::Sense::click());
        let down_response = ui.interact(down_rect, spinner_id.with("down"), egui::Sense::click());
        paint_spinner_arrow(ui, up_rect, &up_response, true);
        paint_spinner_arrow(ui, down_rect, &down_response, false);
        if up_response.clicked() {
            *value = value.saturating_add(1).min(max_dimension);
            changed = true;
        } else if down_response.clicked() {
            *value = value.saturating_sub(1).max(1);
            changed = true;
        }

        if input_response.hovered() || up_response.hovered() || down_response.hovered() {
            let scroll_y = ui.input_mut(|input| {
                let delta = input.smooth_scroll_delta.y;
                if delta != 0.0 {
                    input.smooth_scroll_delta.y = 0.0;
                    input.smooth_scroll_delta.y = 0.0;
                }
                delta
            });
            if scroll_y != 0.0 {
                if scroll_y > 0.0 {
                    *value = value.saturating_add(1).min(max_dimension);
                } else {
                    *value = value.saturating_sub(1).max(1);
                }
                changed = true;
            }
        }
    });
    changed
}

fn paint_spinner_arrow(ui: &egui::Ui, rect: egui::Rect, response: &egui::Response, up: bool) {
    let visuals = ui.style().interact(response);
    ui.painter().rect_filled(rect, 0.0, visuals.bg_fill);
    ui.painter()
        .rect_stroke(rect, 0.0, visuals.bg_stroke, egui::StrokeKind::Inside);
    let center = rect.center();
    let points = if up {
        [
            egui::pos2(center.x - 4.0, center.y + 2.0),
            egui::pos2(center.x + 4.0, center.y + 2.0),
            egui::pos2(center.x, center.y - 2.0),
        ]
    } else {
        [
            egui::pos2(center.x - 4.0, center.y - 2.0),
            egui::pos2(center.x + 4.0, center.y - 2.0),
            egui::pos2(center.x, center.y + 2.0),
        ]
    };
    ui.painter().add(egui::Shape::convex_polygon(
        points.to_vec(),
        visuals.fg_stroke.color,
        egui::Stroke::NONE,
    ));
}

fn dialog_actions(ui: &mut egui::Ui, primary_label: &str, valid: bool) -> (bool, bool) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let cancel = ui
            .add_sized([96.0, 34.0], egui::Button::new("Annulla"))
            .clicked();
        let primary = ui
            .add_enabled_ui(valid, |ui| {
                ui.add_sized([112.0, 34.0], egui::Button::new(primary_label))
            })
            .inner
            .clicked();
        (primary, cancel)
    })
    .inner
}
