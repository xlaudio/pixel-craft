//! Application settings, configurable tool shortcuts, and JSON persistence.

use std::collections::BTreeMap;
use std::path::PathBuf;

use eframe::egui::Key;
use serde::{Deserialize, Serialize};

use crate::model::Tool;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Appearance {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Shortcuts,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShortcutConfig {
    pub tool_keys: BTreeMap<String, String>,
    pub toggle_pixel_grid: String,
}

impl Default for ShortcutConfig {
    fn default() -> Self {
        let mut tool_keys = BTreeMap::new();
        for &(tool, key) in DEFAULT_TOOL_SHORTCUTS {
            tool_keys.insert(tool_id(tool).to_string(), key.to_string());
        }
        Self {
            tool_keys,
            toggle_pixel_grid: "Ctrl+G".to_string(),
        }
    }
}

impl ShortcutConfig {
    pub fn key_name_for_tool(&self, tool: Tool) -> &str {
        self.tool_keys
            .get(tool_id(tool))
            .map(String::as_str)
            .unwrap_or("")
    }

    pub fn key_for_tool(&self, tool: Tool) -> Option<Key> {
        parse_single_key(self.key_name_for_tool(tool))
    }

    pub fn set_tool_shortcut(&mut self, tool: Tool, key_name: Option<&str>) {
        let normalized = key_name
            .and_then(parse_single_key)
            .map(format_single_key)
            .unwrap_or_default();

        if !normalized.is_empty() {
            for (existing_id, existing_key) in &mut self.tool_keys {
                if existing_id != tool_id(tool) && existing_key.eq_ignore_ascii_case(&normalized) {
                    existing_key.clear();
                }
            }
        }
        self.tool_keys.insert(tool_id(tool).to_string(), normalized);
    }

    pub fn tool_bindings(&self) -> Vec<(Key, Tool)> {
        ALL_TOOLS
            .iter()
            .filter_map(|&tool| self.key_for_tool(tool).map(|key| (key, tool)))
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub appearance: Appearance,
    pub show_pixel_grid: bool,
    pub pixel_grid_min_zoom: f32,
    pub show_cursor_coordinates: bool,
    pub default_canvas_width: usize,
    pub default_canvas_height: usize,
    pub max_history: usize,
    pub shortcuts: ShortcutConfig,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            appearance: Appearance::System,
            show_pixel_grid: true,
            pixel_grid_min_zoom: 4.0,
            show_cursor_coordinates: true,
            default_canvas_width: 1024,
            default_canvas_height: 768,
            max_history: 25,
            shortcuts: ShortcutConfig::default(),
        }
    }
}

impl AppSettings {
    pub fn config_path() -> Option<PathBuf> {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                return Some(PathBuf::from(xdg).join("pixel_craft").join("settings.json"));
            }
        }
        std::env::var("HOME").ok().map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("pixel_craft")
                .join("settings.json")
        })
    }

    pub fn load_or_default() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(contents) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str::<Self>(&contents)
            .map(Self::sanitized)
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(path) = Self::config_path() else {
            return Err("Percorso configurazione non disponibile".to_string());
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let json = serde_json::to_string_pretty(&self.clone().sanitized())
            .map_err(|err| err.to_string())?;
        std::fs::write(path, json).map_err(|err| err.to_string())
    }

    pub fn sanitized(mut self) -> Self {
        self.pixel_grid_min_zoom = self.pixel_grid_min_zoom.clamp(2.0, 16.0);
        self.default_canvas_width = self.default_canvas_width.clamp(1, 8192);
        self.default_canvas_height = self.default_canvas_height.clamp(1, 8192);
        self.max_history = self.max_history.clamp(1, 200);
        for &(tool, default_key) in DEFAULT_TOOL_SHORTCUTS {
            self.shortcuts
                .tool_keys
                .entry(tool_id(tool).to_string())
                .or_insert_with(|| default_key.to_string());
        }
        self
    }
}

pub const ALL_TOOLS: &[Tool] = &[
    Tool::Select,
    Tool::EllipseSelect,
    Tool::LassoSelect,
    Tool::Move,
    Tool::Brush,
    Tool::Spray,
    Tool::Eraser,
    Tool::Pipette,
    Tool::Bucket,
    Tool::Line,
    Tool::ConnectedLines,
    Tool::Rectangle,
    Tool::Circle,
    Tool::Polygon,
    Tool::Bezier,
    Tool::ColorSelect,
    Tool::CloneStamp,
    Tool::Text,
];

const DEFAULT_TOOL_SHORTCUTS: &[(Tool, &str)] = &[
    (Tool::Select, "S"),
    (Tool::EllipseSelect, ""),
    (Tool::LassoSelect, ""),
    (Tool::Move, "M"),
    (Tool::Brush, "B"),
    (Tool::Spray, "A"),
    (Tool::Eraser, "E"),
    (Tool::Pipette, "I"),
    (Tool::Bucket, "G"),
    (Tool::Line, "L"),
    (Tool::ConnectedLines, "P"),
    (Tool::Rectangle, "R"),
    (Tool::Circle, "C"),
    (Tool::Polygon, "N"),
    (Tool::Bezier, "V"),
    (Tool::ColorSelect, "W"),
    (Tool::CloneStamp, "D"),
    (Tool::Text, "T"),
];

pub fn tool_id(tool: Tool) -> &'static str {
    match tool {
        Tool::Select => "select",
        Tool::EllipseSelect => "ellipse_select",
        Tool::LassoSelect => "lasso_select",
        Tool::Move => "move",
        Tool::Brush => "brush",
        Tool::Spray => "spray",
        Tool::Eraser => "eraser",
        Tool::Pipette => "pipette",
        Tool::Bucket => "bucket",
        Tool::Line => "line",
        Tool::ConnectedLines => "connected_lines",
        Tool::Rectangle => "rectangle",
        Tool::Circle => "circle",
        Tool::Polygon => "polygon",
        Tool::Bezier => "bezier",
        Tool::ColorSelect => "color_select",
        Tool::CloneStamp => "clone_stamp",
        Tool::Text => "text",
    }
}

pub fn tool_label(tool: Tool) -> &'static str {
    match tool {
        Tool::Select => "Selezione rettangolare",
        Tool::EllipseSelect => "Selezione ellittica",
        Tool::LassoSelect => "Selezione libera",
        Tool::Move => "Sposta tela / selezione",
        Tool::Brush => "Pennello",
        Tool::Spray => "Aerografo / Spray",
        Tool::Eraser => "Gomma",
        Tool::Pipette => "Contagocce",
        Tool::Bucket => "Secchiello",
        Tool::Line => "Linea",
        Tool::ConnectedLines => "Linee collegate",
        Tool::Rectangle => "Rettangolo",
        Tool::Circle => "Ellisse / Cerchio",
        Tool::Polygon => "Poligono",
        Tool::Bezier => "Curva di Bézier",
        Tool::ColorSelect => "Selezione per colore",
        Tool::CloneStamp => "Timbro / Clona",
        Tool::Text => "Testo",
    }
}

const KEY_TABLE: &[(Key, &str)] = &[
    (Key::A, "A"),
    (Key::B, "B"),
    (Key::C, "C"),
    (Key::D, "D"),
    (Key::E, "E"),
    (Key::F, "F"),
    (Key::G, "G"),
    (Key::H, "H"),
    (Key::I, "I"),
    (Key::J, "J"),
    (Key::K, "K"),
    (Key::L, "L"),
    (Key::M, "M"),
    (Key::N, "N"),
    (Key::O, "O"),
    (Key::P, "P"),
    (Key::Q, "Q"),
    (Key::R, "R"),
    (Key::S, "S"),
    (Key::T, "T"),
    (Key::U, "U"),
    (Key::V, "V"),
    (Key::W, "W"),
    (Key::X, "X"),
    (Key::Y, "Y"),
    (Key::Z, "Z"),
    (Key::Num0, "0"),
    (Key::Num1, "1"),
    (Key::Num2, "2"),
    (Key::Num3, "3"),
    (Key::Num4, "4"),
    (Key::Num5, "5"),
    (Key::Num6, "6"),
    (Key::Num7, "7"),
    (Key::Num8, "8"),
    (Key::Num9, "9"),
    (Key::F1, "F1"),
    (Key::F2, "F2"),
    (Key::F3, "F3"),
    (Key::F4, "F4"),
    (Key::F5, "F5"),
    (Key::F6, "F6"),
    (Key::F7, "F7"),
    (Key::F8, "F8"),
    (Key::F9, "F9"),
    (Key::F10, "F10"),
    (Key::F11, "F11"),
    (Key::F12, "F12"),
];

pub fn parse_single_key(text: &str) -> Option<Key> {
    let trimmed = text.trim();
    KEY_TABLE
        .iter()
        .find(|(_, label)| label.eq_ignore_ascii_case(trimmed))
        .map(|(key, _)| *key)
}

pub fn format_single_key(key: Key) -> String {
    KEY_TABLE
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_default()
}

pub fn first_pressed_assignable_key(input: &eframe::egui::InputState) -> Option<Key> {
    KEY_TABLE
        .iter()
        .find(|(key, _)| input.key_pressed(*key))
        .map(|(key, _)| *key)
}

#[cfg(test)]
mod tests {
    use super::{AppSettings, ShortcutConfig};
    use crate::model::Tool;
    use eframe::egui::Key;

    #[test]
    fn shortcut_rebind_clears_conflicting_tool_binding() {
        let mut shortcuts = ShortcutConfig::default();
        assert_eq!(shortcuts.key_for_tool(Tool::Brush), Some(Key::B));

        shortcuts.set_tool_shortcut(Tool::Eraser, Some("b"));

        assert_eq!(shortcuts.key_for_tool(Tool::Eraser), Some(Key::B));
        assert_eq!(shortcuts.key_for_tool(Tool::Brush), None);
    }

    #[test]
    fn settings_roundtrip_preserves_values_and_sanitizes_bounds() {
        let mut settings = AppSettings::default();
        settings.show_pixel_grid = false;
        settings.pixel_grid_min_zoom = 1.0;
        settings.max_history = 999;

        let json = serde_json::to_string(&settings).expect("settings should serialize");
        let parsed: AppSettings = serde_json::from_str(&json).expect("settings should deserialize");
        let sanitized = parsed.sanitized();

        assert!(!sanitized.show_pixel_grid);
        assert_eq!(sanitized.pixel_grid_min_zoom, 2.0);
        assert_eq!(sanitized.max_history, 200);
    }
}
