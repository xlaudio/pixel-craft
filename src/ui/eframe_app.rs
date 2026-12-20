//! eframe adapter: presentation state, keyboard handling, and GUI composition.

use std::ops::{Deref, DerefMut};

use eframe::egui;
use egui::{Color32, Key, Stroke, TextureHandle, TextureOptions, Vec2};

use crate::{
    app::{Command, save_command_for_path},
    model::{PaintApp, Tool},
};

use super::settings::{
    AppSettings, Appearance, SettingsTab, first_pressed_assignable_key, format_single_key,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ColorDialogTarget {
    Foreground,
    Background,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ColorAdjustmentDialog {
    Threshold,
    Posterize,
    BrightnessContrast,
}

#[derive(Default)]
pub struct UiState {
    pub status_message: Option<(String, std::time::Instant)>,
    pub settings: AppSettings,
    pub applied_dark_theme: bool,
    pub zoom: f32,
    pub pan: Vec2,
    pub hover_canvas_pos: Option<egui::Pos2>,
    pub canvas_texture: Option<TextureHandle>,
    pub textured_document_revision: Option<u64>,
    pub layer_thumbnail_textures: Vec<TextureHandle>,
    pub layer_thumbnail_revision: Option<u64>,
    pub is_drawing: bool,
    pub drag_start_canvas: Option<egui::Pos2>,
    pub last_canvas_pos: Option<egui::Pos2>,
    pub current_canvas_pos: Option<egui::Pos2>,
    pub connected_line_points: Vec<egui::Pos2>,
    pub clone_source: Option<egui::Pos2>,
    pub polygon_sides: usize,
    pub text_content: String,
    pub text_editing: bool,
    pub text_edit_layer: Option<usize>,
    pub text_font_size: f32,
    pub text_font_family: String,
    pub palette: Vec<Color32>,
    pub palette_preset: usize,
    pub recent_colors: Vec<Color32>,
    pub color_hex_input: String,
    pub color_rgb: [u8; 3],
    pub color_alpha: u8,
    pub show_new_image_dialog: bool,
    pub new_image_width: usize,
    pub new_image_height: usize,
    pub show_resize_image_dialog: bool,
    pub resize_image_width: usize,
    pub resize_image_height: usize,
    pub lock_resize_aspect_ratio: bool,
    pub show_rotate_image_dialog: bool,
    pub rotation_angle_mode: u8,
    pub rotation_custom_degrees: u16,
    pub rotation_clockwise: bool,
    pub show_print_dialog: bool,
    pub print_output_path: String,
    pub show_about_dialog: bool,
    pub show_settings_dialog: bool,
    pub settings_tab: SettingsTab,
    pub capturing_shortcut_for: Option<Tool>,
    pub about_system_info: Option<Vec<(String, String)>>,
    pub color_adjustment_dialog: Option<ColorAdjustmentDialog>,
    pub threshold_value: u8,
    pub posterize_levels: u8,
    pub color_brightness: i16,
    pub color_contrast: i16,
    pub color_dialog_target: Option<ColorDialogTarget>,
    pub color_dialog_color: Color32,
}

impl UiState {
    fn for_document(width: usize, height: usize) -> Self {
        let mut state = Self {
            settings: AppSettings::default(),
            zoom: 1.0,
            text_font_size: 20.0,
            text_font_family: "DejaVu Sans".to_string(),
            polygon_sides: 3,
            new_image_width: width,
            new_image_height: height,
            resize_image_width: width,
            resize_image_height: height,
            lock_resize_aspect_ratio: true,
            threshold_value: 128,
            posterize_levels: 4,
            print_output_path: std::env::var("HOME")
                .map(|home| format!("{home}/immagine.pdf"))
                .unwrap_or_else(|_| "immagine.pdf".to_string()),
            color_dialog_color: Color32::WHITE,
            palette_preset: 0,
            color_hex_input: "FFFFFF".to_string(),
            color_rgb: [255, 255, 255],
            color_alpha: 255,
            ..Default::default()
        };
        state.palette = palette_presets()[0].1.clone();
        state
    }
}

pub struct EframeApp {
    pub document: PaintApp,
    pub ui: UiState,
}

impl Deref for EframeApp {
    type Target = PaintApp;

    fn deref(&self) -> &Self::Target {
        &self.document
    }
}

impl DerefMut for EframeApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.document
    }
}

impl EframeApp {
    pub fn commit_text_editor(&mut self) -> bool {
        if !self.ui.text_editing {
            return false;
        }
        self.document.commit_text_edit();
        self.ui.text_editing = false;
        self.ui.text_edit_layer = None;
        self.ui.text_content.clear();
        true
    }

    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = AppSettings::load_or_default();
        let mut document = PaintApp::new_headless();
        document.execute_command(Command::SetMaxHistory(settings.max_history));
        if settings.default_canvas_width != document.width
            || settings.default_canvas_height != document.height
        {
            document.execute_command(Command::NewCanvas {
                width: settings.default_canvas_width,
                height: settings.default_canvas_height,
            });
            document.undo_stack.clear();
            document.redo_stack.clear();
        }
        let mut app = Self::from_document(document);
        app.ui.settings = settings;
        super::setup_icon_fonts(&cc.egui_ctx);
        let theme = resolve_appearance(app.ui.settings.appearance, cc.egui_ctx.system_theme());
        cc.egui_ctx.set_style_of(theme, style_for_theme(theme));
        cc.egui_ctx.set_theme(theme);
        app.ui.applied_dark_theme = theme == egui::Theme::Dark;
        app
    }

    pub fn from_document(document: PaintApp) -> Self {
        let ui = UiState::for_document(document.width, document.height);
        Self { document, ui }
    }

    pub fn execute_command(&mut self, command: Command) {
        if self.ui.text_editing {
            self.commit_text_editor();
        }
        if matches!(&command, Command::SetTool(tool) if *tool != Tool::ConnectedLines)
            || matches!(&command, Command::Undo | Command::Redo)
        {
            self.ui.connected_line_points.clear();
        }
        let reset_view_after = matches!(
            command,
            Command::NewCanvas { .. }
                | Command::LoadPng(_)
                | Command::LoadOpenRaster(_)
                | Command::LoadFile(_)
                | Command::PasteInNewWindow
        );
        let revision_before = self.document.document_revision;
        let track_recent = matches!(
            &command,
            Command::SetForegroundColor(_) | Command::PickColor(_)
        );
        let notices = self.document.execute_command(command);
        if track_recent {
            let color = self.document.brush_color;
            self.ui.recent_colors.retain(|recent| *recent != color);
            self.ui.recent_colors.insert(0, color);
            self.ui.recent_colors.truncate(15);
        }
        if reset_view_after && self.document.document_revision != revision_before {
            self.reset_view();
        }
        for notice in notices {
            self.show_notice(&notice);
        }
    }

    pub fn show_notice(&mut self, message: &str) {
        self.ui.status_message = Some((message.to_string(), std::time::Instant::now()));
    }

    pub fn apply_appearance(&mut self, ctx: &egui::Context, system_theme: Option<egui::Theme>) {
        let theme = resolve_appearance(self.ui.settings.appearance, system_theme);
        let is_dark = theme == egui::Theme::Dark;
        if self.ui.applied_dark_theme != is_dark {
            ctx.set_style_of(theme, style_for_theme(theme));
            ctx.set_theme(theme);
            self.ui.applied_dark_theme = is_dark;
        }
    }

    pub fn update_texture(&mut self, ui: &mut egui::Ui) {
        let revision = self.document.document_revision;
        let document_size = [self.width, self.height];
        let texture_size = self
            .ui
            .canvas_texture
            .as_ref()
            .map(TextureHandle::resolution);
        let needs_update = self.ui.canvas_texture.is_none()
            || self.ui.textured_document_revision != Some(revision)
            || texture_size != Some(document_size);

        if needs_update {
            let image = self.document.composite();
            if texture_size == Some(document_size) {
                if let Some(texture) = &mut self.ui.canvas_texture {
                    texture.set(image, TextureOptions::NEAREST);
                }
            } else {
                self.ui.canvas_texture = Some(ui.ctx().load_texture(
                    "canvas",
                    image,
                    TextureOptions::NEAREST,
                ));
            }
            self.ui.textured_document_revision = Some(revision);
        }
    }
}

impl eframe::App for EframeApp {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();
        self.apply_appearance(&ctx, ctx.system_theme());

        ctx.input(|i| {
            if let Some(target_tool) = self.ui.capturing_shortcut_for {
                if self.ui.show_settings_dialog {
                    if i.key_pressed(Key::Escape) {
                        self.ui.capturing_shortcut_for = None;
                    } else if i.key_pressed(Key::Backspace) || i.key_pressed(Key::Delete) {
                        self.ui
                            .settings
                            .shortcuts
                            .set_tool_shortcut(target_tool, None);
                        let _ = self.ui.settings.save();
                        self.ui.capturing_shortcut_for = None;
                    } else if let Some(key) = first_pressed_assignable_key(i) {
                        let name = format_single_key(key);
                        self.ui
                            .settings
                            .shortcuts
                            .set_tool_shortcut(target_tool, Some(&name));
                        let _ = self.ui.settings.save();
                        self.ui.capturing_shortcut_for = None;
                    }
                    return;
                }
                self.ui.capturing_shortcut_for = None;
            }

            let text_editing = self.ui.text_editing || self.ui.show_settings_dialog;
            if !text_editing && i.modifiers.command && i.key_pressed(Key::Z) && !i.modifiers.shift {
                self.ui.connected_line_points.clear();
                self.execute_command(Command::Undo);
            }
            if !text_editing
                && ((i.modifiers.command && i.key_pressed(Key::Y))
                    || (i.modifiers.command && i.modifiers.shift && i.key_pressed(Key::Z)))
            {
                self.ui.connected_line_points.clear();
                self.execute_command(Command::Redo);
            }
            if !text_editing && i.modifiers.ctrl && i.key_pressed(Key::X) && self.has_selection() {
                self.execute_command(Command::CutSelection);
            }
            if !text_editing && i.modifiers.ctrl && i.key_pressed(Key::C) && self.has_selection() {
                self.execute_command(Command::CopySelection);
            }
            if !text_editing && i.modifiers.ctrl && i.key_pressed(Key::V) && !i.modifiers.shift {
                self.execute_command(if self.clipboard.is_some() {
                    Command::Paste
                } else {
                    Command::PasteFromSystemClipboard
                });
            }
            if !text_editing
                && i.modifiers.ctrl
                && i.modifiers.shift
                && i.key_pressed(Key::V)
                && self.clipboard.is_some()
            {
                self.execute_command(Command::PasteInNewWindow);
            }
            if !text_editing && i.modifiers.command && i.key_pressed(Key::A) && !i.modifiers.shift {
                self.execute_command(Command::SelectAll);
            }
            if !text_editing
                && ((i.modifiers.command && i.modifiers.shift && i.key_pressed(Key::A))
                    || i.key_pressed(Key::Escape))
                && self.has_selection()
            {
                self.execute_command(Command::Deselect);
            }
            if i.key_pressed(Key::Escape) {
                self.ui.connected_line_points.clear();
            }
            if !text_editing && i.key_pressed(Key::Delete) && self.has_selection() {
                self.execute_command(Command::DeleteSelection);
            }
            if !text_editing && i.modifiers.command && i.key_pressed(Key::S) {
                let path = self
                    .current_filepath
                    .clone()
                    .unwrap_or_else(|| "output.png".to_string());
                self.execute_command(save_command_for_path(path));
            }
            if !text_editing && i.modifiers.command && i.key_pressed(Key::Num0) {
                self.reset_view();
            }
            if !text_editing && i.modifiers.command && i.key_pressed(Key::G) {
                self.ui.settings.show_pixel_grid = !self.ui.settings.show_pixel_grid;
                let _ = self.ui.settings.save();
            }
            // While the text editor or settings dialog owns the keyboard,
            // single-key tool shortcuts must not trigger.
            if !text_editing && !i.modifiers.command && !i.modifiers.alt {
                let bindings = self.ui.settings.shortcuts.tool_bindings();
                for (key, tool) in bindings {
                    if i.key_pressed(key) {
                        self.execute_command(Command::SetTool(tool));
                    }
                }
            }
        });

        egui::Panel::top("menu_bar").show(root_ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                super::menu::show_menu_file(self, ui, &ctx);
                super::menu::show_menu_edit(self, ui);
                super::menu::show_menu_view(self, ui);
                super::menu::show_menu_image(self, ui);
                super::menu::show_menu_colors(self, ui);
                super::menu::show_menu_settings(self, ui);
                super::menu::show_menu_help(self, ui);

                ui.separator();

                if ui
                    .add_enabled(!self.undo_stack.is_empty(), egui::Button::new("↶"))
                    .on_hover_text("Undo (Ctrl+Z)")
                    .clicked()
                {
                    self.execute_command(Command::Undo);
                }
                if ui
                    .add_enabled(!self.redo_stack.is_empty(), egui::Button::new("↷"))
                    .on_hover_text("Redo (Ctrl+Shift+Z)")
                    .clicked()
                {
                    self.execute_command(Command::Redo);
                }
                ui.separator();
                if ui.small_button("−").on_hover_text("Riduci zoom").clicked() {
                    self.zoom_by(1.0 / 1.2);
                }
                ui.add_sized(
                    [48.0, 20.0],
                    egui::Label::new(
                        egui::RichText::new(format!("{:.0}%", self.ui.zoom * 100.0)).monospace(),
                    ),
                );
                if ui.small_button("+").on_hover_text("Aumenta zoom").clicked() {
                    self.zoom_by(1.2);
                }
                if ui.small_button("Reset").on_hover_text("Ripristina zoom e posizione").clicked() {
                    self.reset_view();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("Tela: {}x{} px", self.width, self.height));
                    if let Some(selection) = self.selection.as_ref().map(|region| region.bounds()) {
                        ui.label(format!(
                            "| Sel: {}x{} px",
                            selection.width().abs().round(),
                            selection.height().abs().round()
                        ));
                    }
                });
            });
        });

        super::panels::show_tools_panel(self, root_ui);
        super::panels::show_layers_panel(self, root_ui);
        super::panels::show_palette_panel(self, root_ui);
        super::canvas::show_canvas(self, root_ui);
        super::dialogs::show_document_dialogs(self, &ctx);
        super::dialogs::show_color_dialog(self, &ctx);
        super::dialogs::show_color_adjustment_dialog(self, &ctx);
        super::dialogs::show_settings_dialog(self, &ctx);
        super::dialogs::show_about_dialog(self, &ctx);
    }
}

impl EframeApp {
    pub fn reset_view(&mut self) {
        self.ui.zoom = 1.0;
        self.ui.pan = Vec2::ZERO;
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.ui.zoom = (self.ui.zoom * factor).clamp(0.05, 30.0);
    }
}

fn resolve_appearance(appearance: Appearance, system_theme: Option<egui::Theme>) -> egui::Theme {
    match appearance {
        Appearance::System => system_theme.unwrap_or(egui::Theme::Light),
        Appearance::Dark => egui::Theme::Dark,
        Appearance::Light => egui::Theme::Light,
    }
}

fn style_for_theme(theme: egui::Theme) -> egui::Style {
    let mut style = egui::Style::default();
    let mut visuals = match theme {
        egui::Theme::Dark => egui::Visuals::dark(),
        egui::Theme::Light => egui::Visuals::light(),
    };
    let accent = Color32::from_rgb(61, 174, 233);

    if theme == egui::Theme::Light {
        visuals.window_fill = Color32::from_rgb(239, 240, 241);
        visuals.panel_fill = Color32::from_rgb(252, 252, 252);
        visuals.extreme_bg_color = Color32::WHITE;
    }

    visuals.widgets.hovered.bg_fill = accent;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.bg_fill = accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.open.bg_fill = accent;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.selection.bg_fill = accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, accent);
    let square_corners = egui::CornerRadius::ZERO;
    visuals.window_corner_radius = square_corners;
    visuals.menu_corner_radius = square_corners;
    visuals.widgets.noninteractive.corner_radius = square_corners;
    visuals.widgets.inactive.corner_radius = square_corners;
    visuals.widgets.hovered.corner_radius = square_corners;
    visuals.widgets.active.corner_radius = square_corners;
    visuals.widgets.open.corner_radius = square_corners;
    visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.6 };
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;

    style.spacing.item_spacing = Vec2::new(8.0, 4.0);
    style.spacing.window_margin = egui::Margin::same(8);
    style.spacing.menu_margin = egui::Margin::same(4);
    style.spacing.button_padding = Vec2::new(8.0, 4.0);
    style.spacing.interact_size = Vec2::new(40.0, 24.0);
    style.spacing.scroll.bar_width = 12.0;
    style.spacing.scroll.handle_min_length = 24.0;
    style.visuals = visuals;
    style
}

pub(super) fn palette_presets() -> Vec<(&'static str, Vec<Color32>)> {
    vec![
        ("Web", default_palette()),
        ("Krita Default", krita_default_palette()),
        ("GIMP Default", gimp_default_palette()),
        ("Pastello", pastel_palette()),
        ("Pixel 16", pixel_palette()),
        ("Vivace", vibrant_palette()),
    ]
}

fn default_palette() -> Vec<Color32> {
    vec![
        Color32::BLACK,
        Color32::from_rgb(128, 128, 128),
        Color32::WHITE,
        Color32::from_rgb(251, 140, 0),
        Color32::from_rgb(253, 216, 53),
        Color32::from_rgb(255, 255, 0),
        Color32::from_rgb(0, 255, 0),
        Color32::from_rgb(0, 255, 255),
        Color32::from_rgb(0, 0, 255),
        Color32::from_rgb(255, 0, 255),
        Color32::from_rgb(255, 128, 128),
        Color32::from_rgb(128, 255, 128),
        Color32::from_rgb(173, 216, 230),
        Color32::from_rgb(192, 192, 192),
        Color32::from_rgb(128, 0, 0),
        Color32::from_rgb(128, 64, 0),
        Color32::from_rgb(128, 128, 0),
        Color32::from_rgb(0, 128, 0),
        Color32::from_rgb(0, 128, 128),
        Color32::from_rgb(0, 0, 128),
        Color32::from_rgb(128, 0, 128),
        Color32::from_rgb(128, 128, 255),
        Color32::from_rgb(255, 255, 128),
        Color32::from_rgb(255, 0, 0),
        Color32::from_rgb(255, 128, 0),
        Color32::from_rgb(128, 255, 0),
        Color32::from_rgb(0, 128, 255),
        Color32::from_rgb(255, 0, 128),
        Color32::from_rgb(64, 64, 64),
        Color32::from_rgb(192, 128, 64),
    ]
}

fn krita_default_palette() -> Vec<Color32> {
    vec![
        Color32::from_rgb(25, 25, 25),
        Color32::from_rgb(64, 64, 64),
        Color32::from_rgb(96, 96, 96),
        Color32::from_rgb(128, 128, 128),
        Color32::from_rgb(160, 160, 160),
        Color32::from_rgb(192, 192, 192),
        Color32::from_rgb(224, 224, 224),
        Color32::from_rgb(255, 255, 255),
        Color32::from_rgb(255, 205, 210),
        Color32::from_rgb(239, 154, 154),
        Color32::from_rgb(229, 115, 115),
        Color32::from_rgb(244, 67, 54),
        Color32::from_rgb(255, 224, 178),
        Color32::from_rgb(255, 183, 77),
        Color32::from_rgb(255, 152, 0),
        Color32::from_rgb(255, 193, 7),
        Color32::from_rgb(255, 249, 196),
        Color32::from_rgb(255, 245, 157),
        Color32::from_rgb(255, 238, 88),
        Color32::from_rgb(205, 220, 57),
        Color32::from_rgb(200, 230, 201),
        Color32::from_rgb(129, 199, 132),
        Color32::from_rgb(76, 175, 80),
        Color32::from_rgb(0, 150, 136),
        Color32::from_rgb(178, 235, 242),
        Color32::from_rgb(79, 195, 247),
        Color32::from_rgb(33, 150, 243),
        Color32::from_rgb(63, 81, 181),
        Color32::from_rgb(209, 196, 233),
        Color32::from_rgb(156, 39, 176),
    ]
}

fn gimp_default_palette() -> Vec<Color32> {
    vec![
        Color32::from_rgb(0, 0, 0),
        Color32::from_rgb(64, 64, 64),
        Color32::from_rgb(128, 128, 128),
        Color32::from_rgb(192, 192, 192),
        Color32::from_rgb(255, 255, 255),
        Color32::from_rgb(128, 0, 0),
        Color32::from_rgb(255, 0, 0),
        Color32::from_rgb(255, 128, 128),
        Color32::from_rgb(128, 64, 0),
        Color32::from_rgb(255, 128, 0),
        Color32::from_rgb(255, 192, 128),
        Color32::from_rgb(128, 128, 0),
        Color32::from_rgb(255, 255, 0),
        Color32::from_rgb(255, 255, 128),
        Color32::from_rgb(0, 128, 0),
        Color32::from_rgb(0, 255, 0),
        Color32::from_rgb(128, 255, 128),
        Color32::from_rgb(0, 128, 128),
        Color32::from_rgb(0, 255, 255),
        Color32::from_rgb(128, 255, 255),
        Color32::from_rgb(0, 0, 128),
        Color32::from_rgb(0, 0, 255),
        Color32::from_rgb(128, 128, 255),
        Color32::from_rgb(128, 0, 128),
        Color32::from_rgb(255, 0, 255),
        Color32::from_rgb(255, 128, 255),
        Color32::from_rgb(64, 0, 128),
        Color32::from_rgb(128, 64, 255),
        Color32::from_rgb(128, 128, 64),
        Color32::from_rgb(192, 192, 128),
    ]
}

fn pastel_palette() -> Vec<Color32> {
    vec![
        Color32::from_rgb(70, 70, 70),
        Color32::from_rgb(112, 112, 112),
        Color32::from_rgb(158, 158, 158),
        Color32::from_rgb(204, 204, 204),
        Color32::from_rgb(238, 238, 238),
        Color32::from_rgb(255, 255, 255),
        Color32::from_rgb(255, 205, 210),
        Color32::from_rgb(255, 183, 178),
        Color32::from_rgb(244, 143, 177),
        Color32::from_rgb(206, 147, 216),
        Color32::from_rgb(179, 157, 219),
        Color32::from_rgb(159, 168, 218),
        Color32::from_rgb(144, 202, 249),
        Color32::from_rgb(129, 212, 250),
        Color32::from_rgb(128, 203, 196),
        Color32::from_rgb(165, 214, 167),
        Color32::from_rgb(197, 225, 165),
        Color32::from_rgb(230, 238, 156),
        Color32::from_rgb(255, 249, 196),
        Color32::from_rgb(255, 224, 130),
        Color32::from_rgb(255, 204, 128),
        Color32::from_rgb(255, 183, 77),
        Color32::from_rgb(255, 171, 145),
        Color32::from_rgb(188, 170, 164),
        Color32::from_rgb(215, 204, 200),
        Color32::from_rgb(255, 245, 238),
        Color32::from_rgb(227, 242, 253),
        Color32::from_rgb(232, 234, 246),
        Color32::from_rgb(243, 229, 245),
        Color32::from_rgb(252, 228, 236),
    ]
}

fn pixel_palette() -> Vec<Color32> {
    vec![
        Color32::from_rgb(26, 28, 44),
        Color32::from_rgb(93, 39, 93),
        Color32::from_rgb(177, 62, 83),
        Color32::from_rgb(239, 125, 87),
        Color32::from_rgb(255, 205, 117),
        Color32::from_rgb(255, 240, 165),
        Color32::from_rgb(0, 153, 91),
        Color32::from_rgb(22, 143, 178),
        Color32::from_rgb(57, 118, 200),
        Color32::from_rgb(63, 63, 116),
        Color32::from_rgb(155, 173, 183),
        Color32::from_rgb(255, 255, 255),
        Color32::from_rgb(0, 0, 0),
        Color32::from_rgb(76, 76, 76),
        Color32::from_rgb(143, 143, 143),
        Color32::from_rgb(209, 209, 209),
    ]
}

fn vibrant_palette() -> Vec<Color32> {
    vec![
        Color32::from_rgb(255, 59, 48),
        Color32::from_rgb(255, 149, 0),
        Color32::from_rgb(255, 204, 0),
        Color32::from_rgb(52, 199, 89),
        Color32::from_rgb(48, 209, 88),
        Color32::from_rgb(0, 199, 190),
        Color32::from_rgb(0, 122, 255),
        Color32::from_rgb(88, 86, 214),
        Color32::from_rgb(175, 82, 222),
        Color32::from_rgb(255, 45, 85),
        Color32::from_rgb(255, 255, 255),
        Color32::from_rgb(0, 0, 0),
        Color32::from_rgb(255, 220, 220),
        Color32::from_rgb(220, 255, 220),
        Color32::from_rgb(220, 240, 255),
        Color32::from_rgb(235, 220, 255),
    ]
}

#[cfg(test)]
mod tests {
    use super::{Appearance, EframeApp, resolve_appearance, style_for_theme};
    use crate::{app::Command, model::PaintApp};

    #[test]
    fn command_notices_are_stored_by_the_ui_adapter() {
        let mut app = EframeApp::from_document(PaintApp::new_headless());

        app.execute_command(Command::NewCanvas {
            width: 0,
            height: 10,
        });

        assert!(
            app.ui
                .status_message
                .as_ref()
                .is_some_and(|(message, _)| message.contains("Dimensioni immagine non valide"))
        );
    }

    #[test]
    fn theme_selection_respects_system_and_explicit_preferences() {
        assert_eq!(
            resolve_appearance(Appearance::System, Some(egui::Theme::Dark)),
            egui::Theme::Dark
        );
        assert_eq!(
            resolve_appearance(Appearance::System, None),
            egui::Theme::Light
        );
        assert_eq!(
            resolve_appearance(Appearance::Dark, Some(egui::Theme::Light)),
            egui::Theme::Dark
        );
        assert_eq!(
            resolve_appearance(Appearance::Light, Some(egui::Theme::Dark)),
            egui::Theme::Light
        );
    }

    #[test]
    fn themes_keep_square_widget_corners() {
        let square = egui::CornerRadius::ZERO;
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let visuals = style_for_theme(theme).visuals;
            assert_eq!(visuals.window_corner_radius, square);
            assert_eq!(visuals.menu_corner_radius, square);
            assert_eq!(visuals.widgets.noninteractive.corner_radius, square);
            assert_eq!(visuals.widgets.inactive.corner_radius, square);
            assert_eq!(visuals.widgets.hovered.corner_radius, square);
            assert_eq!(visuals.widgets.active.corner_radius, square);
            assert_eq!(visuals.widgets.open.corner_radius, square);
        }
    }
}
