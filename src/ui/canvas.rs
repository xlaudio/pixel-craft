//! # canvas.rs — Area di disegno centrale
//!
//! Contiene la funzione [`show_canvas`] che gestisce tutto il pannello
//! centrale della finestra: rendering, input mouse e overlay grafici.
//!
//! ## Responsabilità
//! 1. **Pan** — trascinamento con tasto centrale/destro, Spazio+Sinistro o tool Sposta
//! 2. **Zoom** — scroll della rotellina, centrato sul puntatore
//! 3. **Scrollbar** — barre orizzontale e verticale quando la tela supera l'area visibile
//! 4. **Texture** — aggiornamento GPU tramite `app.update_texture()`
//!    (aggiornata quando cambia la revisione del documento)
//! 5. **Input mouse** — ciclo drag_started → dragged → drag_stopped
//!    per tutti gli strumenti (Select, Brush, Eraser, Pipette, Bucket,
//!    Move, Line, Rectangle, Circle)
//! 6. **Live preview** — anteprima vettoriale durante il trascinamento
//!    per selezione, linea, rettangolo ed ellisse
//! 7. **Overlay selezione** — contorno statico tratteggiato
//! 8. **Toast** — notifica flottante temporanea in basso al centro

use eframe::egui;
use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2};

use super::eframe_app::EframeApp;
use super::selection_renderer;
use crate::app::Command;
use crate::model::Tool;

pub fn show_canvas(app: &mut EframeApp, parent_ui: &mut egui::Ui) {
    let ctx = parent_ui.ctx().clone();
    egui::CentralPanel::default().show(parent_ui, |ui| {
        const SCROLLBAR_SIZE: f32 = 14.0;
        let panel_rect = ui.available_rect_before_wrap();
        let canvas_size = Vec2::new(
            app.width as f32 * app.ui.zoom,
            app.height as f32 * app.ui.zoom,
        );
        let mut show_horizontal = canvas_size.x > panel_rect.width();
        let mut show_vertical = canvas_size.y > panel_rect.height();
        for _ in 0..2 {
            let viewport_width =
                panel_rect.width() - if show_vertical { SCROLLBAR_SIZE } else { 0.0 };
            let viewport_height =
                panel_rect.height() - if show_horizontal { SCROLLBAR_SIZE } else { 0.0 };
            show_horizontal |= canvas_size.x > viewport_width;
            show_vertical |= canvas_size.y > viewport_height;
        }
        let viewport_size = Vec2::new(
            panel_rect.width() - if show_vertical { SCROLLBAR_SIZE } else { 0.0 },
            panel_rect.height() - if show_horizontal { SCROLLBAR_SIZE } else { 0.0 },
        );
        let (response, painter) = ui.allocate_painter(viewport_size, Sense::click_and_drag());
        let workspace_color = if ui.visuals().dark_mode {
            Color32::from_gray(48)
        } else {
            Color32::from_gray(224)
        };
        painter.rect_filled(response.rect, 0.0, workspace_color);

        let mut max_pan = Vec2::new(
            ((canvas_size.x - viewport_size.x) / 2.0).max(0.0),
            ((canvas_size.y - viewport_size.y) / 2.0).max(0.0),
        );
        let mut pan_x = app.ui.pan.x;
        let mut pan_y = app.ui.pan.y;
        if show_horizontal {
            let bar_rect = Rect::from_min_size(
                Pos2::new(panel_rect.left(), panel_rect.bottom() - SCROLLBAR_SIZE),
                Vec2::new(panel_rect.width(), SCROLLBAR_SIZE),
            );
            paint_scrollbar(
                ui,
                bar_rect,
                canvas_size.x,
                viewport_size.x,
                max_pan.x,
                &mut pan_x,
                false,
            );
        }
        if show_vertical {
            let bar_rect = Rect::from_min_size(
                Pos2::new(panel_rect.right() - SCROLLBAR_SIZE, panel_rect.top()),
                Vec2::new(SCROLLBAR_SIZE, panel_rect.height()),
            );
            paint_scrollbar(
                ui,
                bar_rect,
                canvas_size.y,
                viewport_size.y,
                max_pan.y,
                &mut pan_y,
                true,
            );
        }
        let scrollbar_pan = Vec2::new(pan_x, pan_y);
        if app.ui.pan != scrollbar_pan {
            app.ui.pan = scrollbar_pan;
        }
        let clamped_pan = Vec2::new(
            app.ui.pan.x.clamp(-max_pan.x, max_pan.x),
            app.ui.pan.y.clamp(-max_pan.y, max_pan.y),
        );
        if app.ui.pan != clamped_pan {
            app.ui.pan = clamped_pan;
        }

        // 1. Gestione Pan con drag tasto centrale/destro o Spazio + Sinistro
        let space_pressed = ctx.input(|i| i.key_down(egui::Key::Space));
        let move_selection_hit = response
            .interact_pointer_pos()
            .and_then(|pos| {
                let canvas_center = response.rect.center() + app.ui.pan;
                let canvas_rect = Rect::from_center_size(canvas_center, canvas_size);
                app.selection.as_ref().filter(|selection| {
                    canvas_rect.contains(pos)
                        && selection.contains(Pos2::new(
                            (pos.x - canvas_rect.left()) / app.ui.zoom,
                            (pos.y - canvas_rect.top()) / app.ui.zoom,
                        ))
                })
            })
            .is_some();
        let is_panning = response.dragged_by(egui::PointerButton::Middle)
            || response.dragged_by(egui::PointerButton::Secondary)
            || (space_pressed && response.dragged_by(egui::PointerButton::Primary))
            || (app.current_tool == Tool::Move
                && response.dragged_by(egui::PointerButton::Primary)
                && app.moving_selection.is_none()
                && !move_selection_hit);

        if is_panning {
            app.ui.pan += response.drag_delta();
        }

        // 2. egui converts Ctrl+wheel into a Zoom event; normal wheel stays a Scroll event.
        let (scroll_delta, zoom_delta, ctrl_pressed) =
            ctx.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.modifiers.ctrl));
        if response.hovered() {
            if ctrl_pressed && zoom_delta != 1.0 {
                let old_zoom = app.ui.zoom;
                let new_zoom = (old_zoom * zoom_delta).clamp(0.05, 30.0);

                if let Some(hover_pos) = response.hover_pos() {
                    let old_canvas_center = response.rect.center() + app.ui.pan;
                    let to_pointer = hover_pos - old_canvas_center;
                    let scale_ratio = new_zoom / old_zoom;
                    app.ui.pan += to_pointer * (1.0 - scale_ratio);
                }
                app.ui.zoom = new_zoom;
            }
            let vertical_pan = if ctrl_pressed { 0.0 } else { scroll_delta.y };
            if scroll_delta.x != 0.0 || vertical_pan != 0.0 {
                app.ui.pan += Vec2::new(scroll_delta.x, vertical_pan);
            }
        }
        max_pan = Vec2::new(
            ((app.width as f32 * app.ui.zoom - viewport_size.x) / 2.0).max(0.0),
            ((app.height as f32 * app.ui.zoom - viewport_size.y) / 2.0).max(0.0),
        );
        let clamped_pan = Vec2::new(
            app.ui.pan.x.clamp(-max_pan.x, max_pan.x),
            app.ui.pan.y.clamp(-max_pan.y, max_pan.y),
        );
        if app.ui.pan != clamped_pan {
            app.ui.pan = clamped_pan;
        }

        // 3. Calcolo del rettangolo dello schermo occupato dalla tela
        let canvas_center = response.rect.center() + app.ui.pan;
        let canvas_screen_size = canvas_size;
        let canvas_screen_rect = Rect::from_center_size(canvas_center, canvas_screen_size);

        // 4. Aggiornamento texture
        app.update_texture(ui);

        let texture_id = if let Some(tex) = &app.ui.canvas_texture {
            tex.id()
        } else {
            return;
        };

        // Disegna ombra/bordo esterno tela
        painter.rect_filled(
            canvas_screen_rect.expand(1.0),
            0.0,
            Color32::from_black_alpha(90),
        );

        // Disegna l'immagine della tela
        painter.image(
            texture_id,
            canvas_screen_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );

        // Griglia pixel (visibile quando attiva e zoom >= soglia configurata)
        if app.ui.settings.show_pixel_grid && app.ui.zoom >= app.ui.settings.pixel_grid_min_zoom {
            paint_pixel_grid(
                &painter,
                canvas_screen_rect,
                response.rect,
                app.width,
                app.height,
                app.ui.zoom,
            );
        }

        // Contorno tela
        painter.rect_stroke(
            canvas_screen_rect,
            0.0,
            Stroke::new(0.5_f32, Color32::from_gray(120)),
            egui::StrokeKind::Inside,
        );

        let canvas_w = app.width as f32;
        let canvas_h = app.height as f32;

        let screen_to_canvas = move |screen_pos: Pos2| -> Pos2 {
            let norm_x = (screen_pos.x - canvas_screen_rect.min.x) / canvas_screen_rect.width();
            let norm_y = (screen_pos.y - canvas_screen_rect.min.y) / canvas_screen_rect.height();
            Pos2::new(norm_x * canvas_w, norm_y * canvas_h)
        };

        let canvas_to_screen = move |canvas_pos: Pos2| -> Pos2 {
            Pos2::new(
                canvas_screen_rect.min.x + (canvas_pos.x / canvas_w) * canvas_screen_rect.width(),
                canvas_screen_rect.min.y + (canvas_pos.y / canvas_h) * canvas_screen_rect.height(),
            )
        };

        app.ui.hover_canvas_pos = response
            .hover_pos()
            .filter(|pos| canvas_screen_rect.contains(*pos))
            .map(|pos| {
                let c_pos = screen_to_canvas(pos);
                Pos2::new(
                    c_pos
                        .x
                        .floor()
                        .clamp(0.0, app.width.saturating_sub(1) as f32),
                    c_pos
                        .y
                        .floor()
                        .clamp(0.0, app.height.saturating_sub(1) as f32),
                )
            });

        // 5. Interazione di Disegno
        if !is_panning {
            let pointer_pos_opt = response.interact_pointer_pos();

            let primary_started = response.drag_started_by(egui::PointerButton::Primary)
                || response.clicked_by(egui::PointerButton::Primary);
            let bucket_background_clicked = app.current_tool == Tool::Bucket
                && response.clicked_by(egui::PointerButton::Secondary);
            let clone_source_clicked = app.current_tool == Tool::CloneStamp
                && response.clicked_by(egui::PointerButton::Secondary);

            if primary_started || bucket_background_clicked || clone_source_clicked {
                if let Some(pointer_pos) = pointer_pos_opt {
                    if canvas_screen_rect.contains(pointer_pos) {
                        let c_pos = screen_to_canvas(pointer_pos);

                        match app.current_tool {
                            Tool::Select | Tool::EllipseSelect | Tool::LassoSelect => {
                                app.ui.is_drawing = true;
                                app.ui.drag_start_canvas = Some(c_pos);
                                app.ui.current_canvas_pos = Some(c_pos);
                                app.ui.last_canvas_pos = None;
                                app.execute_command(Command::BeginSelection(c_pos.into()));
                            }
                            Tool::Move => {
                                if response.drag_started_by(egui::PointerButton::Primary) && {
                                    app.execute_command(Command::BeginSelectionMove(c_pos.into()));
                                    app.moving_selection.is_some()
                                } {
                                    app.ui.is_drawing = true;
                                    app.ui.drag_start_canvas = Some(c_pos);
                                    app.ui.current_canvas_pos = Some(c_pos);
                                    app.ui.last_canvas_pos = None;
                                }
                            }
                            Tool::Pipette => {
                                app.execute_command(Command::PickColor(c_pos.into()));
                            }
                            Tool::ColorSelect => {
                                app.execute_command(Command::SelectByColor(c_pos.into()));
                            }
                            Tool::CloneStamp => {
                                if response.clicked_by(egui::PointerButton::Secondary) {
                                    app.ui.clone_source = Some(c_pos);
                                } else if let Some(source) = app.ui.clone_source {
                                    app.execute_command(Command::PushUndoSnapshot);
                                    app.ui.is_drawing = true;
                                    app.ui.drag_start_canvas = Some(c_pos);
                                    app.ui.current_canvas_pos = Some(c_pos);
                                    app.execute_command(Command::CloneStamp {
                                        source: source.into(),
                                        target: c_pos.into(),
                                    });
                                }
                            }
                            Tool::Bucket => {
                                app.execute_command(Command::PushUndoSnapshot);
                                let fill_color =
                                    if response.clicked_by(egui::PointerButton::Secondary) {
                                        app.background_color
                                    } else {
                                        app.brush_color
                                    };
                                app.execute_command(Command::FloodFill {
                                    point: c_pos.into(),
                                    color: fill_color.into(),
                                });
                            }
                            Tool::Text => {
                                if app.ui.text_editing {
                                    app.commit_text_editor();
                                } else {
                                    let font_size = app.ui.text_font_size;
                                    let font_family = app.ui.text_font_family.clone();
                                    let index = app.begin_text_edit(c_pos, font_size, &font_family);
                                    app.ui.text_edit_layer = Some(index);
                                    app.ui.text_editing = true;
                                    app.ui.text_content = app
                                        .layers
                                        .get(index)
                                        .and_then(|layer| layer.text_data.as_ref())
                                        .map(|data| data.content.clone())
                                        .unwrap_or_default();
                                }
                            }
                            Tool::Brush | Tool::Eraser | Tool::Spray => {
                                app.execute_command(Command::PushUndoSnapshot);
                                app.ui.is_drawing = true;
                                app.ui.drag_start_canvas = None;
                                app.ui.current_canvas_pos = None;
                                app.ui.last_canvas_pos = Some(c_pos);
                                if app.current_tool == Tool::Spray {
                                    app.execute_command(Command::SprayPoint(c_pos.into()));
                                } else {
                                    app.execute_command(Command::DrawPoint(c_pos.into()));
                                }
                            }
                            Tool::ConnectedLines => {
                                if response.clicked_by(egui::PointerButton::Primary) {
                                    app.ui.connected_line_points.push(c_pos);
                                    if response.double_clicked_by(egui::PointerButton::Primary) {
                                        let points =
                                            std::mem::take(&mut app.ui.connected_line_points)
                                                .into_iter()
                                                .map(Into::into)
                                                .collect();
                                        app.execute_command(Command::DrawConnectedLines(points));
                                    }
                                }
                            }
                            Tool::Bezier => {
                                if response.clicked_by(egui::PointerButton::Primary) {
                                    app.ui.connected_line_points.push(c_pos);
                                    if app.ui.connected_line_points.len() == 4 {
                                        let points = std::mem::take(&mut app.ui.connected_line_points);
                                        app.execute_command(Command::PushUndoSnapshot);
                                        app.draw_bezier(&points);
                                    }
                                }
                            }
                            Tool::Line | Tool::Rectangle | Tool::Circle | Tool::Polygon => {
                                app.execute_command(Command::PushUndoSnapshot);
                                app.ui.is_drawing = true;
                                app.ui.drag_start_canvas = Some(c_pos);
                                app.ui.current_canvas_pos = Some(c_pos);
                                app.ui.last_canvas_pos = None;
                            }
                        }
                    }
                }
            } else if response.dragged_by(egui::PointerButton::Primary) && app.ui.is_drawing {
                if let Some(pointer_pos) = pointer_pos_opt {
                    let c_pos = screen_to_canvas(pointer_pos);
                    let c_pos = Pos2::new(
                        c_pos.x.clamp(0.0, app.width as f32),
                        c_pos.y.clamp(0.0, app.height as f32),
                    );

                    match app.current_tool {
                        Tool::Brush | Tool::Eraser | Tool::Spray => {
                            if let Some(last_pos) = app.ui.last_canvas_pos {
                                if app.current_tool == Tool::Spray {
                                    app.execute_command(Command::SprayPoint(c_pos.into()));
                                } else {
                                    app.execute_command(Command::DrawLine {
                                        from: last_pos.into(),
                                        to: c_pos.into(),
                                    });
                                }
                            } else {
                                app.execute_command(Command::DrawPoint(c_pos.into()));
                            }
                            app.ui.last_canvas_pos = Some(c_pos);
                        }
                        Tool::CloneStamp => {
                            if let (Some(source), Some(start)) =
                                (app.ui.clone_source, app.ui.drag_start_canvas)
                            {
                                app.execute_command(Command::CloneStamp {
                                    source: (source + (c_pos - start)).into(),
                                    target: c_pos.into(),
                                });
                            }
                            app.ui.current_canvas_pos = Some(c_pos);
                        }
                        Tool::Move => {
                            app.ui.current_canvas_pos = Some(c_pos);
                        }
                        Tool::Select
                        | Tool::EllipseSelect
                        | Tool::LassoSelect
                        | Tool::Line
                        | Tool::ConnectedLines
                        | Tool::Rectangle
                        | Tool::Circle
                        | Tool::Polygon => {
                            app.ui.current_canvas_pos = Some(c_pos);
                            if matches!(
                                app.current_tool,
                                Tool::Select | Tool::EllipseSelect | Tool::LassoSelect
                            ) {
                                app.execute_command(Command::UpdateSelection(c_pos.into()));
                            }
                        }
                        _ => {}
                    }
                }
            } else if (response.drag_stopped() || (!response.dragged() && app.ui.is_drawing))
                && app.ui.is_drawing
            {
                if matches!(
                    app.current_tool,
                    Tool::Select | Tool::EllipseSelect | Tool::LassoSelect | Tool::Move
                ) {
                    if let Some(pointer_pos) = pointer_pos_opt {
                        let c_pos = screen_to_canvas(pointer_pos);
                        let c_pos = Pos2::new(
                            c_pos.x.clamp(0.0, app.width as f32),
                            c_pos.y.clamp(0.0, app.height as f32),
                        );
                        app.ui.current_canvas_pos = Some(c_pos);
                        if matches!(
                            app.current_tool,
                            Tool::Select | Tool::EllipseSelect | Tool::LassoSelect
                        ) {
                            app.execute_command(Command::UpdateSelection(c_pos.into()));
                        }
                    }
                }
                match (
                    app.current_tool,
                    app.ui.drag_start_canvas,
                    app.ui.current_canvas_pos,
                ) {
                    (
                        Tool::Select | Tool::EllipseSelect | Tool::LassoSelect,
                        Some(_),
                        Some(end),
                    ) => app.execute_command(Command::FinishSelection(end.into())),
                    (Tool::Move, Some(start), Some(end)) => {
                        app.execute_command(Command::FinishSelectionMove((end - start).into()));
                    }
                    (Tool::Line | Tool::Rectangle | Tool::Circle, Some(p0), Some(p1)) => {
                        app.execute_command(Command::BakeShape {
                            from: p0.into(),
                            to: p1.into(),
                        });
                    }
                    (Tool::Polygon, Some(center), Some(vertex)) => {
                        let sides = app.ui.polygon_sides;
                        app.draw_regular_polygon(center, vertex, sides);
                    }
                    _ => {}
                }
                app.ui.is_drawing = false;
                app.ui.drag_start_canvas = None;
                app.ui.last_canvas_pos = None;
                app.ui.current_canvas_pos = None;
            }
        }

        if matches!(app.current_tool, Tool::ConnectedLines | Tool::Bezier)
            && !app.ui.connected_line_points.is_empty()
        {
            let points = &app.ui.connected_line_points;
            for pair in points.windows(2) {
                painter.line_segment(
                    [canvas_to_screen(pair[0]), canvas_to_screen(pair[1])],
                    Stroke::new((app.brush_size * app.ui.zoom).max(1.0), app.brush_color),
                );
            }
            if let (Some(last), Some(pointer)) = (points.last(), response.hover_pos()) {
                if canvas_screen_rect.contains(pointer) {
                    painter.line_segment(
                        [canvas_to_screen(*last), pointer],
                        Stroke::new((app.brush_size * app.ui.zoom).max(1.0), app.brush_color),
                    );
                }
            }
        }

        // 6. Live Preview forme geometriche / selezione
        if app.ui.is_drawing {
            if let (Some(c0), Some(c1)) = (app.ui.drag_start_canvas, app.ui.current_canvas_pos) {
                let s0 = canvas_to_screen(c0);
                let s1 = canvas_to_screen(c1);
                let preview_stroke_width = (app.brush_size * app.ui.zoom).max(1.0);
                let preview_color = app.brush_color;
                let preview_fill_color = app.background_color;

                match app.current_tool {
                    Tool::Select | Tool::EllipseSelect | Tool::LassoSelect => {
                        if let Some(region) = app.selection_gesture_preview(c1) {
                            selection_renderer::render(&painter, &region, canvas_to_screen);
                        }
                    }
                    Tool::Line => {
                        painter.line_segment(
                            [s0, s1],
                            Stroke::new(preview_stroke_width, preview_color),
                        );
                    }
                    Tool::Rectangle => {
                        let rect = Rect::from_two_pos(s0, s1);
                        if app.fill_shapes {
                            painter.rect_filled(rect, 0.0, preview_fill_color);
                            painter.rect_stroke(
                                rect,
                                0.0,
                                Stroke::new(preview_stroke_width, preview_color),
                                egui::StrokeKind::Inside,
                            );
                        } else {
                            painter.rect_stroke(
                                rect,
                                0.0,
                                Stroke::new(preview_stroke_width, preview_color),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                    Tool::Circle => {
                        let rect = Rect::from_two_pos(s0, s1);
                        let rx = rect.width() / 2.0;
                        let ry = rect.height() / 2.0;
                        let center = rect.center();

                        let points: Vec<Pos2> = (0..36)
                            .map(|i| {
                                let angle = (i as f32) * (std::f32::consts::TAU / 36.0);
                                Pos2::new(center.x + angle.cos() * rx, center.y + angle.sin() * ry)
                            })
                            .collect();

                        if app.fill_shapes {
                            painter.add(egui::Shape::convex_polygon(
                                points.clone(),
                                preview_fill_color,
                                Stroke::NONE,
                            ));
                            painter.add(egui::Shape::closed_line(
                                points,
                                Stroke::new(preview_stroke_width, preview_color),
                            ));
                        } else {
                            painter.add(egui::Shape::closed_line(
                                points,
                                Stroke::new(preview_stroke_width, preview_color),
                            ));
                        }
                    }
                    Tool::Polygon => {
                        let center = c0;
                        let radius = (c1 - c0).length();
                        let sides = app.ui.polygon_sides.clamp(3, 6);
                        if radius > 0.5 {
                            let start_angle = (c1.y - c0.y).atan2(c1.x - c0.x);
                            let points = (0..sides)
                                .map(|index| {
                                    let angle = start_angle
                                        + index as f32 * std::f32::consts::TAU / sides as f32;
                                    canvas_to_screen(Pos2::new(
                                        center.x + angle.cos() * radius,
                                        center.y + angle.sin() * radius,
                                    ))
                                })
                                .collect::<Vec<_>>();
                            if app.fill_shapes {
                                painter.add(egui::Shape::convex_polygon(
                                    points.clone(),
                                    preview_fill_color,
                                    Stroke::NONE,
                                ));
                            }
                            painter.add(egui::Shape::closed_line(
                                points,
                                Stroke::new(preview_stroke_width, preview_color),
                            ));
                        }
                    }
                    Tool::Text => {}
                    _ => {}
                }
            }
        }

        // 7. Editor testo
        if app.ui.text_editing {
            let text_edit_state = app.ui.text_edit_layer.and_then(|index| {
                app.layers
                    .get(index)
                    .and_then(|layer| layer.text_data.clone())
            });
            if let Some(data) = text_edit_state {
                let screen_pos = canvas_to_screen(data.pos);
                let esc_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                let font_size = (data.font_size * app.ui.zoom).clamp(6.0, 400.0);
                egui::Area::new(egui::Id::unique("text_tool_editor"))
                    .fixed_pos(screen_pos)
                    .order(egui::Order::Foreground)
                    .show(&ctx, |ui| {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::same(2))
                            .show(ui, |ui| {
                                let response = ui.add(
                                    egui::TextEdit::multiline(&mut app.ui.text_content)
                                        .frame(egui::Frame::NONE)
                                        .text_color(data.color)
                                        .desired_width((font_size * 12.0).max(120.0))
                                        .desired_rows(3)
                                        .font(egui::FontId::proportional(font_size)),
                                );
                                response.request_focus();

                                if response.changed() {
                                    let content = app.ui.text_content.clone();
                                    app.update_text_edit(
                                        &content,
                                        data.font_size,
                                        &data.font_family,
                                        data.color,
                                    );
                                }

                                let edit_rect = response.rect.expand(3.0);
                                paint_dashed_rect(
                                    &painter,
                                    edit_rect,
                                    Stroke::new(
                                        1.0_f32,
                                        Color32::from_rgba_unmultiplied(80, 160, 220, 180),
                                    ),
                                );

                                let commit_pressed = ctx.input(|input| {
                                    input.key_pressed(egui::Key::Enter) && input.modifiers.command
                                });
                                if esc_pressed || commit_pressed {
                                    app.commit_text_editor();
                                    ctx.memory_mut(|memory| {
                                        memory.surrender_focus(response.id);
                                    });
                                }
                            });
                    });
            }
        }

        // 8. Overlay selezione attiva
        let display_selection = app
            .moving_selection
            .as_ref()
            .map(|moving| {
                let delta = match (app.ui.drag_start_canvas, app.ui.current_canvas_pos) {
                    (Some(start), Some(current)) => {
                        let max_x = app.width as f32 - moving.width as f32;
                        let max_y = app.height as f32 - moving.height as f32;
                        Vec2::new(
                            (moving.x as f32 + current.x - start.x).clamp(0.0, max_x)
                                - moving.x as f32,
                            (moving.y as f32 + current.y - start.y).clamp(0.0, max_y)
                                - moving.y as f32,
                        )
                    }
                    _ => Vec2::ZERO,
                };
                moving.origin.translated(delta)
            })
            .or_else(|| app.selection.clone());
        if let Some(selection) = display_selection {
            selection_renderer::render(&painter, &selection, canvas_to_screen);
        }

        // 8. Notifica Toast
        if let Some((msg, time)) = &app.ui.status_message {
            if time.elapsed().as_secs_f32() < 3.0 {
                egui::Area::new(egui::Id::unique("notice_toast"))
                    .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -30.0))
                    .show(&ctx, |ui| {
                        egui::Frame::popup(ui.style())
                            .fill(Color32::from_rgb(35, 38, 41))
                            .stroke(Stroke::new(1.5_f32, Color32::from_rgb(61, 174, 233)))
                            .corner_radius(egui::CornerRadius::ZERO)
                            .inner_margin(egui::Margin::symmetric(16, 8))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(format!("ℹ  {}", msg))
                                        .color(Color32::WHITE)
                                        .strong(),
                                );
                            });
                    });
                ctx.request_repaint();
            }
        }
    });
}

fn paint_dashed_rect(painter: &egui::Painter, rect: Rect, stroke: Stroke) {
    let dash = 6.0_f32;
    let gap = 4.0_f32;
    let draw_dashed_line = |from: Pos2, to: Pos2| {
        let delta = to - from;
        let length = delta.length();
        if length <= 0.0 {
            return;
        }
        let direction = delta / length;
        let mut distance = 0.0_f32;
        while distance < length {
            let end = (distance + dash).min(length);
            painter.line_segment(
                [from + direction * distance, from + direction * end],
                stroke,
            );
            distance += dash + gap;
        }
    };
    draw_dashed_line(rect.left_top(), rect.right_top());
    draw_dashed_line(rect.right_top(), rect.right_bottom());
    draw_dashed_line(rect.right_bottom(), rect.left_bottom());
    draw_dashed_line(rect.left_bottom(), rect.left_top());
}

fn paint_pixel_grid(
    painter: &egui::Painter,
    canvas_screen_rect: Rect,
    viewport_rect: Rect,
    width: usize,
    height: usize,
    zoom: f32,
) {
    let visible = canvas_screen_rect.intersect(viewport_rect);
    if !visible.is_positive() || width == 0 || height == 0 || zoom <= 1.0 {
        return;
    }

    let stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(128, 128, 128, 80));
    let start_x =
        (((visible.left() - canvas_screen_rect.left()) / zoom).floor() as isize).max(1) as usize;
    let end_x = (((visible.right() - canvas_screen_rect.left()) / zoom).ceil() as isize)
        .min(width.saturating_sub(1) as isize)
        .max(0) as usize;
    for x in start_x..=end_x {
        let sx = canvas_screen_rect.left() + x as f32 * zoom;
        painter.line_segment(
            [
                Pos2::new(sx, visible.top()),
                Pos2::new(sx, visible.bottom()),
            ],
            stroke,
        );
    }

    let start_y =
        (((visible.top() - canvas_screen_rect.top()) / zoom).floor() as isize).max(1) as usize;
    let end_y = (((visible.bottom() - canvas_screen_rect.top()) / zoom).ceil() as isize)
        .min(height.saturating_sub(1) as isize)
        .max(0) as usize;
    for y in start_y..=end_y {
        let sy = canvas_screen_rect.top() + y as f32 * zoom;
        painter.line_segment(
            [
                Pos2::new(visible.left(), sy),
                Pos2::new(visible.right(), sy),
            ],
            stroke,
        );
    }
}

fn paint_scrollbar(
    ui: &mut egui::Ui,
    bar_rect: Rect,
    content_length: f32,
    viewport_length: f32,
    max_pan: f32,
    pan: &mut f32,
    vertical: bool,
) {
    let id = if vertical {
        egui::Id::unique("canvas_vertical_scrollbar")
    } else {
        egui::Id::unique("canvas_horizontal_scrollbar")
    };
    let response = ui.interact(bar_rect, id, Sense::click_and_drag());
    let track_length = if vertical {
        bar_rect.height()
    } else {
        bar_rect.width()
    };
    let thumb_length = (track_length * viewport_length / content_length)
        .clamp(24.0_f32.min(track_length), track_length);
    let thumb_travel = track_length - thumb_length;
    let fraction = if max_pan > 0.0 {
        ((max_pan - *pan) / (2.0 * max_pan)).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let thumb_start = if vertical {
        bar_rect.top() + thumb_travel * fraction
    } else {
        bar_rect.left() + thumb_travel * fraction
    };
    let thumb_rect = if vertical {
        Rect::from_min_size(
            Pos2::new(bar_rect.center().x - 3.0, thumb_start),
            Vec2::new(6.0, thumb_length),
        )
    } else {
        Rect::from_min_size(
            Pos2::new(thumb_start, bar_rect.center().y - 3.0),
            Vec2::new(thumb_length, 6.0),
        )
    };

    let visuals = ui.style().interact(&response);
    let track_rect = if vertical {
        Rect::from_center_size(bar_rect.center(), Vec2::new(2.0, track_length))
    } else {
        Rect::from_center_size(bar_rect.center(), Vec2::new(track_length, 2.0))
    };
    ui.painter().rect_filled(track_rect, 0.0, visuals.bg_fill);
    ui.painter()
        .rect_filled(thumb_rect, 0.0, visuals.fg_stroke.color);

    if response.dragged() && thumb_travel > 0.0 {
        let delta = if vertical {
            response.drag_delta().y
        } else {
            response.drag_delta().x
        };
        *pan = (*pan - delta * (2.0 * max_pan / thumb_travel)).clamp(-max_pan, max_pan);
    } else if response.clicked() && thumb_travel > 0.0 {
        if let Some(pointer) = response.interact_pointer_pos() {
            let pointer_position = if vertical { pointer.y } else { pointer.x };
            let bar_start = if vertical {
                bar_rect.top()
            } else {
                bar_rect.left()
            };
            let fraction = ((pointer_position - bar_start - thumb_length / 2.0) / thumb_travel)
                .clamp(0.0, 1.0);
            *pan = max_pan - fraction * 2.0 * max_pan;
        }
    }
}
