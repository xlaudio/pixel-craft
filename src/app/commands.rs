//! Application commands shared by the GUI and non-GUI adapters.
//!
//! Adapters translate their input into [`Command`] values and execute them
//! against the same application state through [`CommandEngine`].

use egui::{Color32, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::app::{ExportFormat, ExportManager, ExportOptions};
use crate::model::{PaintApp, SelectionRegion, SelectionTool, Tool};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CanvasPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CanvasVector {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CanvasRect {
    pub min: CanvasPoint,
    pub max: CanvasPoint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorAdjustment {
    Grayscale,
    Threshold { value: u8 },
    Posterize { levels: u8 },
    BrightnessContrast { brightness: i16, contrast: i16 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayerSnapshot {
    pub index: usize,
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub is_active: bool,
    pub is_text_editing: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentSnapshot {
    pub width: usize,
    pub height: usize,
    pub document_revision: u64,
    pub current_filepath: Option<String>,
    pub active_layer_idx: usize,
    pub layers: Vec<LayerSnapshot>,
    pub current_tool: Tool,
    pub brush_size: f32,
    pub fill_shapes: bool,
    pub foreground_color: RgbaColor,
    pub background_color: RgbaColor,
    pub selection: Option<CanvasRect>,
    pub has_clipboard: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub max_history: usize,
}

impl From<Pos2> for CanvasPoint {
    fn from(point: Pos2) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

impl From<CanvasPoint> for Pos2 {
    fn from(point: CanvasPoint) -> Self {
        Self::new(point.x, point.y)
    }
}

impl From<Vec2> for CanvasVector {
    fn from(vector: Vec2) -> Self {
        Self {
            x: vector.x,
            y: vector.y,
        }
    }
}

impl From<Color32> for RgbaColor {
    fn from(color: Color32) -> Self {
        let [red, green, blue, alpha] = color.to_srgba_unmultiplied();
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }
}

impl From<RgbaColor> for Color32 {
    fn from(color: RgbaColor) -> Self {
        Color32::from_rgba_unmultiplied(color.red, color.green, color.blue, color.alpha)
    }
}

impl From<Rect> for CanvasRect {
    fn from(rect: Rect) -> Self {
        Self {
            min: rect.min.into(),
            max: rect.max.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Command {
    Undo,
    Redo,
    PushUndoSnapshot,
    SetMaxHistory(usize),
    NewCanvas {
        width: usize,
        height: usize,
    },
    ResizeCanvas {
        width: usize,
        height: usize,
    },
    SelectAll,
    SetSelection(Option<CanvasRect>),
    SelectEllipse(CanvasRect),
    SelectPolygon(Vec<CanvasPoint>),
    BeginSelection(CanvasPoint),
    UpdateSelection(CanvasPoint),
    FinishSelection(CanvasPoint),
    Deselect,
    CopySelection,
    CutSelection,
    DeleteSelection,
    Paste,
    PasteFromSystemClipboard,
    PasteInNewWindow,
    CropToSelection,
    FlipHorizontal,
    FlipVertical,
    RotateClockwise,
    RotateCounterClockwise,
    RotateImage {
        angle_degrees: u16,
        clockwise: bool,
    },
    InvertColors,
    ApplyColorAdjustment(ColorAdjustment),
    ClearActiveLayer,
    FillLayer {
        index: usize,
        color: RgbaColor,
    },
    CreateLayer,
    DuplicateActiveLayer,
    RenameLayer {
        index: usize,
        name: String,
    },
    MergeLayersDown(usize),
    FlattenImage,
    DeleteLayer(usize),
    MoveLayerUp(usize),
    MoveLayerDown(usize),
    SetActiveLayer(usize),
    SetLayerVisible {
        index: usize,
        visible: bool,
    },
    SetLayerOpacity {
        index: usize,
        opacity: f32,
    },
    SetTool(Tool),
    SetBrushSize(f32),
    SetFillShapes(bool),
    SwapColors,
    DrawPoint(CanvasPoint),
    SprayPoint(CanvasPoint),
    DrawLine {
        from: CanvasPoint,
        to: CanvasPoint,
    },
    DrawConnectedLines(Vec<CanvasPoint>),
    DrawStroke {
        tool: Option<Tool>,
        points: Vec<CanvasPoint>,
    },
    DrawShape {
        tool: Tool,
        from: CanvasPoint,
        to: CanvasPoint,
    },
    FloodFill {
        point: CanvasPoint,
        color: RgbaColor,
    },
    PickColor(CanvasPoint),
    SelectByColor(CanvasPoint),
    CloneStamp {
        source: CanvasPoint,
        target: CanvasPoint,
    },
    BakeShape {
        from: CanvasPoint,
        to: CanvasPoint,
    },
    BeginTextEdit {
        pos: CanvasPoint,
        font_size: f32,
        font_family: String,
    },
    UpdateTextEdit {
        content: String,
        font_size: f32,
        font_family: String,
        color: RgbaColor,
    },
    CommitTextEdit,
    AddTextLayer {
        text: String,
        pos: CanvasPoint,
        font_size: f32,
        font_family: String,
        color: RgbaColor,
    },
    BeginSelectionMove(CanvasPoint),
    FinishSelectionMove(CanvasVector),
    MoveSelection(CanvasVector),
    SetForegroundColor(RgbaColor),
    SetBackgroundColor(RgbaColor),
    SaveFile(String),
    LoadFile(String),
    SavePng(String),
    SaveJpeg(String),
    SaveBmp(String),
    SaveWebP(String),
    SaveOpenRaster(String),
    LoadPng(String),
    LoadOpenRaster(String),
    SavePdf(String),
    CopySelectionToFile(String),
    PasteFromFile(String),
    GetDocumentInfo,
    GetPixel {
        x: usize,
        y: usize,
        layer_index: Option<usize>,
    },
    ExportPngBytes,
    Batch(Vec<Command>),
}

/// Structured outcome returned by [`CommandEngine::execute_with_result`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub success: bool,
    pub notices: Vec<String>,
    pub document_revision: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_layer_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picked_color: Option<RgbaColor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<DocumentSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub png_bytes: Option<Vec<u8>>,
}

/// Dispatches user intent to the existing document, history, tool and file
/// operations. The engine is deliberately independent of egui widgets.
#[derive(Default)]
pub struct CommandEngine;

impl CommandEngine {
    pub fn execute(&mut self, app: &mut PaintApp, command: Command) -> Vec<String> {
        self.execute_with_result(app, command).notices
    }

    pub fn execute_json(
        &mut self,
        app: &mut PaintApp,
        json_command: &str,
    ) -> Result<CommandResult, String> {
        let command: Command =
            serde_json::from_str(json_command).map_err(|err| format!("JSON non valido: {err}"))?;
        Ok(self.execute_with_result(app, command))
    }

    pub fn execute_with_result(&mut self, app: &mut PaintApp, command: Command) -> CommandResult {
        let mut notices = Vec::new();
        let mut success = true;
        let mut active_layer_index = None;
        let mut picked_color = None;
        let mut document = None;
        let mut png_bytes = None;

        match command {
            Command::Undo => {
                if !app.can_undo() {
                    success = false;
                }
                app.undo();
            }
            Command::Redo => {
                if !app.can_redo() {
                    success = false;
                }
                app.redo();
            }
            Command::PushUndoSnapshot => app.push_undo_snapshot(),
            Command::SetMaxHistory(limit) => {
                app.max_history = limit.clamp(1, 200);
            }
            Command::NewCanvas { width, height } => {
                let rev_before = app.document_revision;
                app.new_canvas(width, height, &mut notices);
                if app.document_revision == rev_before && !notices.is_empty() {
                    success = false;
                }
            }
            Command::ResizeCanvas { width, height } => {
                let rev_before = app.document_revision;
                app.resize_canvas(width, height, &mut notices);
                if (app.width != width || app.height != height)
                    && app.document_revision == rev_before
                    && !notices.is_empty()
                {
                    success = false;
                }
            }
            Command::SelectAll => app.select_all(),
            Command::SetSelection(selection) => {
                let selection = selection.map(|rect| {
                    SelectionRegion::Rectangle(Rect::from_min_max(rect.min.into(), rect.max.into()))
                });
                if app.selection != selection {
                    app.push_undo_snapshot();
                    app.selection = selection;
                    app.mark_document_changed();
                }
            }
            Command::SelectEllipse(rect) => {
                let selection = Some(SelectionRegion::Ellipse(Rect::from_min_max(
                    rect.min.into(),
                    rect.max.into(),
                )));
                if app.selection != selection {
                    app.push_undo_snapshot();
                    app.selection = selection;
                    app.mark_document_changed();
                }
            }
            Command::SelectPolygon(points) => {
                let mut poly: Vec<Pos2> = points.into_iter().map(Into::into).collect();
                if let (Some(first), Some(last)) = (poly.first().copied(), poly.last().copied()) {
                    if first != last {
                        poly.push(first);
                    }
                }
                let region = SelectionRegion::Polygon(poly);
                if region.is_valid() {
                    app.push_undo_snapshot();
                    app.selection = Some(region);
                    app.mark_document_changed();
                } else {
                    success = false;
                    notices.push("Selezione poligonale non valida".to_string());
                }
            }
            Command::BeginSelection(point) => {
                if let Some(tool) = SelectionTool::from_tool(app.current_tool) {
                    app.begin_selection_gesture(tool, point.into());
                } else {
                    success = false;
                }
            }
            Command::UpdateSelection(point) => app.update_selection_gesture(point.into()),
            Command::FinishSelection(point) => app.finish_selection_gesture(point.into()),
            Command::Deselect => app.deselect(),
            Command::CopySelection => {
                if !app.has_selection() {
                    success = false;
                }
                app.copy_selection(&mut notices);
            }
            Command::CutSelection => {
                if !app.has_selection() {
                    success = false;
                }
                app.cut_selection(&mut notices);
            }
            Command::DeleteSelection => {
                if !app.has_selection() {
                    success = false;
                }
                app.delete_selection();
            }
            Command::Paste => {
                if app.clipboard.is_none() {
                    success = false;
                }
                app.paste(&mut notices);
            }
            Command::PasteFromSystemClipboard => app.paste_from_system_clipboard(&mut notices),
            Command::PasteInNewWindow => {
                if app.clipboard.is_none() {
                    success = false;
                }
                app.paste_in_new_window(&mut notices);
            }
            Command::CropToSelection => {
                if app.get_selection_bounds().is_none() {
                    success = false;
                }
                app.crop_to_selection();
            }
            Command::FlipHorizontal => app.flip_horizontal(),
            Command::FlipVertical => app.flip_vertical(),
            Command::RotateClockwise => app.rotate_clockwise(),
            Command::RotateCounterClockwise => app.rotate_counter_clockwise(),
            Command::RotateImage {
                angle_degrees,
                clockwise,
            } => {
                let rev_before = app.document_revision;
                app.rotate_image(angle_degrees, clockwise, &mut notices);
                if app.document_revision == rev_before && !notices.is_empty() {
                    success = false;
                }
            }
            Command::InvertColors => app.invert_colors(),
            Command::ApplyColorAdjustment(adjustment) => app.apply_color_adjustment(adjustment),
            Command::ClearActiveLayer => {
                if app.active_layer_idx < app.layers.len() {
                    app.push_undo_snapshot();
                    app.layers[app.active_layer_idx].clear(Color32::TRANSPARENT);
                    app.mark_document_changed();
                } else {
                    success = false;
                }
            }
            Command::FillLayer { index, color } => {
                if index < app.layers.len() {
                    app.push_undo_snapshot();
                    app.layers[index].clear(color.into());
                    app.mark_document_changed();
                } else {
                    success = false;
                    notices.push(format!("Indice livello non valido: {index}"));
                }
            }
            Command::CreateLayer => {
                app.push_undo_snapshot();
                let name = format!("Livello {}", app.layers.len());
                app.layers
                    .push(crate::model::Layer::new(&name, app.width, app.height));
                app.active_layer_idx = app.layers.len() - 1;
                active_layer_index = Some(app.active_layer_idx);
                app.mark_document_changed();
            }
            Command::DuplicateActiveLayer => {
                if let Some(active) = app.layers.get(app.active_layer_idx).cloned() {
                    app.push_undo_snapshot();
                    let mut duplicate = active;
                    duplicate.name = format!("{} (Copia)", duplicate.name);
                    app.layers.insert(app.active_layer_idx + 1, duplicate);
                    app.active_layer_idx += 1;
                    active_layer_index = Some(app.active_layer_idx);
                    app.mark_document_changed();
                } else {
                    success = false;
                }
            }
            Command::RenameLayer { index, name } => {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    success = false;
                    notices.push("Il nome del livello non può essere vuoto".to_string());
                } else if index < app.layers.len() {
                    if app.layers[index].name != trimmed {
                        app.push_undo_snapshot();
                        app.layers[index].name = trimmed.to_string();
                        app.mark_document_changed();
                    }
                } else {
                    success = false;
                    notices.push(format!("Indice livello non valido: {index}"));
                }
            }
            Command::MergeLayersDown(index) => {
                if index == 0 || index >= app.layers.len() {
                    success = false;
                }
                app.merge_layers_down(index, &mut notices);
            }
            Command::FlattenImage => {
                if app.layers.len() > 1 {
                    app.push_undo_snapshot();
                    let composited = app.composite();
                    let mut flat = crate::model::Layer::new("Sfondo", app.width, app.height);
                    flat.pixels = composited.pixels().to_vec();
                    app.layers = vec![flat];
                    app.active_layer_idx = 0;
                    active_layer_index = Some(0);
                    app.mark_document_changed();
                    notices.push("Tutti i livelli uniti in un unico livello".to_string());
                }
            }
            Command::DeleteLayer(index) => {
                if app.layers.len() > 1 && index < app.layers.len() {
                    app.push_undo_snapshot();
                    app.layers.remove(index);
                    if app.active_layer_idx >= app.layers.len() {
                        app.active_layer_idx = app.layers.len() - 1;
                    }
                    active_layer_index = Some(app.active_layer_idx);
                    app.mark_document_changed();
                } else {
                    success = false;
                }
            }
            Command::MoveLayerUp(index) => {
                if index + 1 < app.layers.len() {
                    app.push_undo_snapshot();
                    app.layers.swap(index, index + 1);
                    app.active_layer_idx = index + 1;
                    active_layer_index = Some(app.active_layer_idx);
                    app.mark_document_changed();
                } else {
                    success = false;
                }
            }
            Command::MoveLayerDown(index) => {
                if index > 0 && index < app.layers.len() {
                    app.push_undo_snapshot();
                    app.layers.swap(index, index - 1);
                    app.active_layer_idx = index - 1;
                    active_layer_index = Some(app.active_layer_idx);
                    app.mark_document_changed();
                } else {
                    success = false;
                }
            }
            Command::SetActiveLayer(index) => {
                if index < app.layers.len() {
                    app.active_layer_idx = index;
                    active_layer_index = Some(index);
                } else {
                    success = false;
                    notices.push(format!("Indice livello non valido: {index}"));
                }
            }
            Command::SetLayerVisible { index, visible } => {
                if let Some(layer) = app.layers.get_mut(index) {
                    layer.visible = visible;
                    app.mark_document_changed();
                } else {
                    success = false;
                }
            }
            Command::SetLayerOpacity { index, opacity } => {
                if let Some(layer) = app.layers.get_mut(index) {
                    layer.opacity = opacity.clamp(0.0, 1.0);
                    app.mark_document_changed();
                } else {
                    success = false;
                }
            }
            Command::SetTool(tool) => {
                app.current_tool = tool;
                app.selection_tools.gesture = None;
            }
            Command::SetBrushSize(size) => app.brush_size = size.clamp(1.0, 80.0),
            Command::SetFillShapes(fill) => app.fill_shapes = fill,
            Command::SwapColors => {
                std::mem::swap(&mut app.brush_color, &mut app.background_color);
            }
            Command::SetForegroundColor(color) => {
                app.brush_color = color.into();
                let text_update = app
                    .layers
                    .get(app.active_layer_idx)
                    .and_then(|layer| layer.text_data.as_ref())
                    .map(|data| {
                        (
                            data.content.clone(),
                            data.font_size,
                            data.font_family.clone(),
                        )
                    });
                if let Some((content, font_size, font_family)) = text_update {
                    app.update_text_edit(&content, font_size, &font_family, app.brush_color);
                }
            }
            Command::SetBackgroundColor(color) => {
                app.background_color = color.into();
            }
            Command::DrawPoint(point) => app.draw_point_on_active(point.x, point.y),
            Command::SprayPoint(point) => app.spray_point_on_active(point.x, point.y),
            Command::DrawLine { from, to } => app.draw_continuous_line(from.into(), to.into()),
            Command::DrawConnectedLines(points) => {
                if points.len() >= 2 {
                    app.push_undo_snapshot();
                    for pair in points.windows(2) {
                        app.draw_continuous_line(pair[0].into(), pair[1].into());
                    }
                } else {
                    success = false;
                }
            }
            Command::DrawStroke { tool, points } => {
                if points.is_empty() {
                    success = false;
                    notices.push("Un tratto richiede almeno un punto".to_string());
                } else {
                    if let Some(target_tool) = tool {
                        if matches!(target_tool, Tool::Brush | Tool::Eraser | Tool::Spray) {
                            app.current_tool = target_tool;
                        } else {
                            success = false;
                            notices
                                .push("DrawStroke supporta solo Brush, Eraser o Spray".to_string());
                        }
                    } else if !matches!(app.current_tool, Tool::Brush | Tool::Eraser | Tool::Spray)
                    {
                        app.current_tool = Tool::Brush;
                    }
                    if success {
                        app.push_undo_snapshot();
                        if app.current_tool == Tool::Spray {
                            for point in points {
                                app.spray_point_on_active(point.x, point.y);
                            }
                        } else if points.len() == 1 {
                            app.draw_point_on_active(points[0].x, points[0].y);
                        } else {
                            for pair in points.windows(2) {
                                app.draw_continuous_line(pair[0].into(), pair[1].into());
                            }
                        }
                    }
                }
            }
            Command::DrawShape { tool, from, to } => {
                if matches!(tool, Tool::Line | Tool::Rectangle | Tool::Circle) {
                    app.current_tool = tool;
                    app.push_undo_snapshot();
                    app.bake_shape(from.into(), to.into());
                } else {
                    success = false;
                    notices.push("DrawShape supporta solo Line, Rectangle o Circle".to_string());
                }
            }
            Command::FloodFill { point, color } => {
                app.flood_fill(point.x as i32, point.y as i32, color.into());
            }
            Command::PickColor(point) => {
                app.pick_color(point.x as i32, point.y as i32);
                picked_color = Some(app.brush_color.into());
            }
            Command::SelectByColor(point) => app.select_by_color(point.x as i32, point.y as i32),
            Command::CloneStamp { source, target } => {
                app.clone_stamp(source.into(), target.into());
            }
            Command::BakeShape { from, to } => app.bake_shape(from.into(), to.into()),
            Command::BeginTextEdit {
                pos,
                font_size,
                font_family,
            } => {
                let family = if font_family.trim().is_empty() {
                    "DejaVu Sans"
                } else {
                    font_family.as_str()
                };
                let idx = app.begin_text_edit(pos.into(), font_size.clamp(6.0, 400.0), family);
                active_layer_index = Some(idx);
            }
            Command::UpdateTextEdit {
                content,
                font_size,
                font_family,
                color,
            } => {
                let family = if font_family.trim().is_empty() {
                    "DejaVu Sans"
                } else {
                    font_family.as_str()
                };
                app.update_text_edit(&content, font_size.clamp(6.0, 400.0), family, color.into());
            }
            Command::CommitTextEdit => {
                if !app.commit_text_edit() {
                    success = false;
                }
                active_layer_index = Some(app.active_layer_idx);
            }
            Command::AddTextLayer {
                text,
                pos,
                font_size,
                font_family,
                color,
            } => {
                if text.trim().is_empty() {
                    success = false;
                    notices.push("Il testo non può essere vuoto".to_string());
                } else {
                    let family = if font_family.trim().is_empty() {
                        "DejaVu Sans"
                    } else {
                        font_family.as_str()
                    };
                    let size = font_size.clamp(6.0, 400.0);
                    app.begin_text_edit(pos.into(), size, family);
                    app.update_text_edit(&text, size, family, color.into());
                    app.commit_text_edit();
                    active_layer_index = Some(app.active_layer_idx);
                }
            }
            Command::BeginSelectionMove(position) => {
                if !app.begin_selection_move(position.into()) {
                    success = false;
                }
            }
            Command::FinishSelectionMove(delta) => {
                app.finish_selection_move(Vec2::new(delta.x, delta.y));
            }
            Command::MoveSelection(delta) => {
                if let Some((x0, y0, _, _)) = app.get_selection_bounds() {
                    app.begin_selection_move(Pos2::new(x0 as f32, y0 as f32));
                    app.finish_selection_move(Vec2::new(delta.x, delta.y));
                } else {
                    success = false;
                    notices.push("Nessuna selezione attiva da spostare".to_string());
                }
            }
            Command::SaveFile(path) => {
                let dispatched = save_command_for_path(path);
                return self.execute_with_result(app, dispatched);
            }
            Command::LoadFile(path) => {
                let dispatched = load_command_for_path(path);
                return self.execute_with_result(app, dispatched);
            }
            Command::SavePng(path) => app.save_to_png(&path, &mut notices),
            Command::SaveJpeg(path) => app.save_to_jpeg(&path, &mut notices),
            Command::SaveBmp(path) => app.save_to_bmp(&path, &mut notices),
            Command::SaveWebP(path) => app.save_to_webp(&path, &mut notices),
            Command::SaveOpenRaster(path) => app.save_to_openraster(&path, &mut notices),
            Command::LoadPng(path) => {
                let rev_before = app.document_revision;
                app.load_from_png(&path, &mut notices);
                if app.document_revision == rev_before {
                    success = false;
                }
            }
            Command::LoadOpenRaster(path) => {
                let rev_before = app.document_revision;
                app.load_from_openraster(&path, &mut notices);
                if app.document_revision == rev_before {
                    success = false;
                }
            }
            Command::SavePdf(path) => app.save_to_pdf(&path, &mut notices),
            Command::CopySelectionToFile(path) => {
                if !app.has_selection() {
                    success = false;
                }
                app.copy_to_file(&path, &mut notices);
            }
            Command::PasteFromFile(path) => {
                let rev_before = app.document_revision;
                app.paste_from_file(&path, &mut notices);
                if app.document_revision == rev_before {
                    success = false;
                }
            }
            Command::GetDocumentInfo => {
                document = Some(snapshot_document(app));
            }
            Command::GetPixel { x, y, layer_index } => {
                if x >= app.width || y >= app.height {
                    success = false;
                    notices.push(format!(
                        "Coordinate ({x}, {y}) fuori dalla tela ({}x{})",
                        app.width, app.height
                    ));
                } else {
                    let offset = y * app.width + x;
                    if let Some(idx) = layer_index {
                        if let Some(layer) = app.layers.get(idx) {
                            picked_color = Some(layer.pixels[offset].into());
                        } else {
                            success = false;
                            notices.push(format!("Indice livello non valido: {idx}"));
                        }
                    } else {
                        let composited = app.composite();
                        picked_color = Some(composited.pixels()[offset].into());
                    }
                }
            }
            Command::ExportPngBytes => {
                let composited = app.composite();
                match ExportManager::new().export(
                    app.width,
                    app.height,
                    composited.pixels(),
                    ExportOptions::new(ExportFormat::Png),
                ) {
                    Ok(bytes) => png_bytes = Some(bytes),
                    Err(err) => {
                        success = false;
                        notices.push(err);
                    }
                }
            }
            Command::Batch(commands) => {
                for item in commands {
                    let item_result = self.execute_with_result(app, item);
                    success &= item_result.success;
                    notices.extend(item_result.notices);
                    if item_result.active_layer_index.is_some() {
                        active_layer_index = item_result.active_layer_index;
                    }
                    if item_result.picked_color.is_some() {
                        picked_color = item_result.picked_color;
                    }
                    if item_result.document.is_some() {
                        document = item_result.document;
                    }
                    if item_result.png_bytes.is_some() {
                        png_bytes = item_result.png_bytes;
                    }
                }
            }
        }

        CommandResult {
            success,
            notices,
            document_revision: app.document_revision,
            active_layer_index,
            picked_color,
            document,
            png_bytes,
        }
    }
}

pub fn save_command_for_path(path: String) -> Command {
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
    } else if extension.eq_ignore_ascii_case("pdf") {
        Command::SavePdf(path)
    } else {
        Command::SavePng(path)
    }
}

pub fn load_command_for_path(path: String) -> Command {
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

pub fn snapshot_document(app: &PaintApp) -> DocumentSnapshot {
    let layers = app
        .layers()
        .iter()
        .enumerate()
        .map(|(index, layer)| LayerSnapshot {
            index,
            name: layer.name.clone(),
            visible: layer.visible,
            opacity: layer.opacity,
            is_active: index == app.active_layer_index(),
            is_text_editing: layer.text_data.is_some(),
        })
        .collect();

    DocumentSnapshot {
        width: app.width,
        height: app.height,
        document_revision: app.document_revision(),
        current_filepath: app.current_filepath().map(str::to_string),
        active_layer_idx: app.active_layer_index(),
        layers,
        current_tool: app.current_tool(),
        brush_size: app.brush_size(),
        fill_shapes: app.fill_shapes(),
        foreground_color: app.brush_color().into(),
        background_color: app.background_color().into(),
        selection: app.selection().map(Into::into),
        has_clipboard: app.clipboard().is_some(),
        can_undo: app.can_undo(),
        can_redo: app.can_redo(),
        max_history: app.max_history(),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CanvasPoint, CanvasRect, CanvasVector, ColorAdjustment, Command, CommandEngine, RgbaColor,
    };
    use crate::model::{PaintApp, SelectionRegion, Tool};
    use egui::Color32;

    #[test]
    fn headless_state_accepts_commands_without_an_egui_window() {
        let mut app = PaintApp::new_headless();
        let mut engine = CommandEngine;

        engine.execute(&mut app, Command::SetTool(Tool::Eraser));
        engine.execute(&mut app, Command::CreateLayer);
        engine.execute(&mut app, Command::SetBrushSize(20.0));

        assert_eq!(app.current_tool, Tool::Eraser);
        assert_eq!(app.layers.len(), 3);
        assert_eq!(app.active_layer_idx, 2);
        assert_eq!(app.brush_size, 20.0);
    }

    #[test]
    fn invalid_canvas_command_returns_a_notice_without_changing_revision() {
        let mut app = PaintApp::new_headless();
        let result = CommandEngine.execute_with_result(
            &mut app,
            Command::NewCanvas {
                width: 0,
                height: 100,
            },
        );

        assert!(!result.success);
        assert_eq!(result.notices.len(), 1);
        assert!(result.notices[0].contains("Dimensioni immagine non valide"));
        assert_eq!(app.document_revision, 0);
    }

    #[test]
    fn raster_edits_and_undo_advance_the_document_revision() {
        let mut app = PaintApp::new_headless();
        let mut engine = CommandEngine;
        engine.execute(&mut app, Command::PushUndoSnapshot);
        engine.execute(&mut app, Command::DrawPoint(CanvasPoint { x: 8.0, y: 8.0 }));
        let drawn_revision = app.document_revision;

        engine.execute(&mut app, Command::Undo);

        assert!(drawn_revision > 0);
        assert!(app.document_revision > drawn_revision);
    }

    #[test]
    fn color_adjustment_command_is_undoable_on_the_active_layer() {
        let mut app = PaintApp::new_headless();
        let original = Color32::from_rgb(255, 0, 0);
        app.layers[1].pixels = vec![original];

        CommandEngine.execute(
            &mut app,
            Command::ApplyColorAdjustment(ColorAdjustment::Grayscale),
        );
        assert_eq!(app.layers[1].pixels, vec![Color32::from_rgb(54, 54, 54)]);
        assert_eq!(app.layers[0].pixels[0], Color32::WHITE);

        CommandEngine.execute(&mut app, Command::Undo);
        assert_eq!(app.layers[1].pixels, vec![original]);
    }

    #[test]
    fn rgba_command_colors_preserve_unmultiplied_alpha_channels() {
        let color = Color32::from_rgba_unmultiplied(128, 64, 32, 128);
        let command_color = RgbaColor::from(color);
        let restored = Color32::from(command_color);

        assert_eq!(restored, color);
    }

    #[test]
    fn spray_command_adds_droplets_to_the_active_layer() {
        let mut app = PaintApp::new_headless();
        app.width = 128;
        app.height = 128;
        app.layers[1].pixels = vec![Color32::TRANSPARENT; 128 * 128];
        app.brush_size = 40.0;

        CommandEngine.execute(
            &mut app,
            Command::SprayPoint(CanvasPoint { x: 64.0, y: 64.0 }),
        );

        let sprayed_pixels: Vec<_> = app.layers[1]
            .pixels
            .iter()
            .enumerate()
            .filter(|(_, pixel)| **pixel == app.brush_color)
            .map(|(index, _)| (index % app.width, index / app.width))
            .collect();
        assert!(sprayed_pixels.len() > 10);
        assert!(sprayed_pixels.iter().any(|(x, y)| {
            let dx = *x as isize - 64;
            let dy = *y as isize - 64;
            dx * dx + dy * dy > 10 * 10
        }));
    }

    #[test]
    fn connected_lines_draw_a_polyline_and_undo_as_one_action() {
        let mut app = PaintApp::new_headless();
        app.width = 16;
        app.height = 16;
        app.layers[1].pixels = vec![Color32::TRANSPARENT; 16 * 16];
        let mut engine = CommandEngine;

        engine.execute(
            &mut app,
            Command::DrawConnectedLines(vec![
                CanvasPoint { x: 2.0, y: 2.0 },
                CanvasPoint { x: 10.0, y: 2.0 },
                CanvasPoint { x: 10.0, y: 10.0 },
            ]),
        );

        assert_eq!(app.layers[1].pixels[2 * 16 + 6], app.brush_color);
        assert_eq!(app.layers[1].pixels[6 * 16 + 10], app.brush_color);
        engine.execute(&mut app, Command::Undo);
        assert!(
            app.layers[1]
                .pixels
                .iter()
                .all(|pixel| *pixel == Color32::TRANSPARENT)
        );
    }

    #[test]
    fn selection_commands_create_ellipse_and_lasso_regions_and_history_restores_them() {
        let mut app = PaintApp::new_headless();
        let mut engine = CommandEngine;
        engine.execute(&mut app, Command::SetTool(Tool::Select));
        engine.execute(
            &mut app,
            Command::BeginSelection(CanvasPoint { x: 1.0, y: 1.0 }),
        );
        engine.execute(
            &mut app,
            Command::FinishSelection(CanvasPoint { x: 10.0, y: 10.0 }),
        );
        assert!(matches!(app.selection, Some(SelectionRegion::Rectangle(_))));

        engine.execute(&mut app, Command::SetTool(Tool::EllipseSelect));
        engine.execute(
            &mut app,
            Command::BeginSelection(CanvasPoint { x: 2.0, y: 3.0 }),
        );
        engine.execute(
            &mut app,
            Command::FinishSelection(CanvasPoint { x: 12.0, y: 13.0 }),
        );
        assert!(matches!(app.selection, Some(SelectionRegion::Ellipse(_))));

        engine.execute(&mut app, Command::Undo);
        assert!(matches!(app.selection, Some(SelectionRegion::Rectangle(_))));
        engine.execute(&mut app, Command::Redo);
        assert!(matches!(app.selection, Some(SelectionRegion::Ellipse(_))));

        engine.execute(&mut app, Command::SetTool(Tool::LassoSelect));
        engine.execute(
            &mut app,
            Command::BeginSelection(CanvasPoint { x: 20.0, y: 20.0 }),
        );
        engine.execute(
            &mut app,
            Command::UpdateSelection(CanvasPoint { x: 30.0, y: 20.0 }),
        );
        engine.execute(
            &mut app,
            Command::UpdateSelection(CanvasPoint { x: 30.0, y: 30.0 }),
        );
        engine.execute(
            &mut app,
            Command::FinishSelection(CanvasPoint { x: 20.0, y: 30.0 }),
        );
        let Some(SelectionRegion::Polygon(points)) = app.selection.as_ref() else {
            panic!("lasso should produce a polygon selection");
        };
        assert_eq!(points.len(), 5);
        assert_eq!(points.first(), points.last());
        assert!(app.selection_contains(egui::pos2(25.0, 25.0)));
        assert!(!app.selection_contains(egui::pos2(35.0, 25.0)));
        engine.execute(&mut app, Command::Undo);
        assert!(matches!(app.selection, Some(SelectionRegion::Ellipse(_))));
        engine.execute(&mut app, Command::Redo);
        assert!(matches!(app.selection, Some(SelectionRegion::Polygon(_))));
    }

    #[test]
    fn atomic_stroke_shape_text_layer_and_query_commands_work() {
        let mut app = PaintApp::new_headless();
        let mut engine = CommandEngine;

        let res = engine.execute_with_result(
            &mut app,
            Command::NewCanvas {
                width: 64,
                height: 64,
            },
        );
        assert!(res.success);

        let batch = engine.execute_with_result(
            &mut app,
            Command::Batch(vec![
                Command::SetForegroundColor(RgbaColor {
                    red: 10,
                    green: 200,
                    blue: 30,
                    alpha: 255,
                }),
                Command::SetFillShapes(true),
                Command::SetBackgroundColor(RgbaColor {
                    red: 20,
                    green: 40,
                    blue: 220,
                    alpha: 255,
                }),
                Command::DrawShape {
                    tool: Tool::Rectangle,
                    from: CanvasPoint { x: 8.0, y: 8.0 },
                    to: CanvasPoint { x: 24.0, y: 24.0 },
                },
                Command::DrawStroke {
                    tool: Some(Tool::Brush),
                    points: vec![
                        CanvasPoint { x: 30.0, y: 30.0 },
                        CanvasPoint { x: 40.0, y: 30.0 },
                    ],
                },
                Command::RenameLayer {
                    index: 1,
                    name: "Disegno".to_string(),
                },
                Command::GetPixel {
                    x: 16,
                    y: 16,
                    layer_index: None,
                },
                Command::GetDocumentInfo,
                Command::ExportPngBytes,
            ]),
        );

        assert!(batch.success);
        assert_eq!(
            batch.picked_color,
            Some(RgbaColor {
                red: 20,
                green: 40,
                blue: 220,
                alpha: 255,
            })
        );
        let doc = batch.document.expect("document snapshot should be present");
        assert_eq!(doc.width, 64);
        assert_eq!(doc.layers[1].name, "Disegno");
        assert!(
            batch
                .png_bytes
                .is_some_and(|bytes| bytes.starts_with(b"\x89PNG"))
        );
    }

    #[test]
    fn selection_move_flatten_swap_and_json_execution_work() {
        let mut app = PaintApp::new_headless();
        let mut engine = CommandEngine;

        engine.execute(
            &mut app,
            Command::NewCanvas {
                width: 32,
                height: 32,
            },
        );
        engine.execute(
            &mut app,
            Command::AddTextLayer {
                text: "Hi".to_string(),
                pos: CanvasPoint { x: 2.0, y: 2.0 },
                font_size: 16.0,
                font_family: "DejaVu Sans".to_string(),
                color: RgbaColor {
                    red: 0,
                    green: 0,
                    blue: 0,
                    alpha: 255,
                },
            },
        );
        assert_eq!(app.layers.len(), 3);

        engine.execute(&mut app, Command::FlattenImage);
        assert_eq!(app.layers.len(), 1);

        let before_fg = app.brush_color;
        let before_bg = app.background_color;
        engine.execute(&mut app, Command::SwapColors);
        assert_eq!(app.brush_color, before_bg);
        assert_eq!(app.background_color, before_fg);

        let sel_res = engine.execute_with_result(
            &mut app,
            Command::SetSelection(Some(CanvasRect {
                min: CanvasPoint { x: 2.0, y: 2.0 },
                max: CanvasPoint { x: 10.0, y: 10.0 },
            })),
        );
        assert!(sel_res.success);
        let move_res = engine.execute_with_result(
            &mut app,
            Command::MoveSelection(CanvasVector { x: 4.0, y: 4.0 }),
        );
        assert!(move_res.success);

        let json_res = engine
            .execute_json(&mut app, r#"{"SetBrushSize": 18.0}"#)
            .expect("valid command json");
        assert!(json_res.success);
        assert_eq!(app.brush_size, 18.0);
    }
}
