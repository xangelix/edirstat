use compact_str::CompactString;
use eframe::egui;
use fluent_zero::t;

use super::{GuiApp, theme};

pub struct ExtensionStat {
    pub ext: CompactString,
    pub total_size: u64,
    pub file_count: u32,
    pub color: egui::Color32,
}

/// An extension as shown: itself, or a note that there's none.
pub(crate) fn extension_name(ext: &str) -> std::borrow::Cow<'_, str> {
    if ext == crate::arena::NO_EXTENSION {
        t!("extensions-none")
    } else {
        ext.into()
    }
}

/// [`extension_name`] with the dot, for the plots.
pub(crate) fn dotted_extension(ext: &str) -> String {
    if ext == crate::arena::NO_EXTENSION {
        t!("extensions-none").into_owned()
    } else {
        format!(".{ext}")
    }
}

/// The height of a row in the list beside the treemap.
const ROW_HEIGHT: f32 = 27.0;

/// A color, what has it, and how much space that takes. The color has an outline where it is
/// faint on the panel.
fn legend_row(
    ui: &mut egui::Ui,
    name: &str,
    (color, outline): (egui::Color32, Option<egui::Color32>),
    size: u64,
    indent: f32,
) -> egui::Response {
    let row = egui::vec2(ui.available_width(), ROW_HEIGHT);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(row, layout, |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        ui.set_min_size(row);
        ui.spacing_mut().item_spacing.x = 9.0;
        ui.add_space(indent);
        let (mark, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
        let outline = outline.map_or(egui::Stroke::NONE, |color| egui::Stroke::new(1.0, color));
        ui.painter()
            .rect(mark, 3.0, color, outline, egui::StrokeKind::Inside);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let size = prettier_bytes::ByteFormatter::new()
                .format(size)
                .to_string();
            ui.weak(size);
            ui.with_layout(layout, |ui| {
                ui.add(egui::Label::new(name).truncate());
            });
        });
    })
    .response
}

impl GuiApp {
    pub fn draw_extensions_contents(&mut self, ui: &mut egui::Ui) {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        ui.vertical(|ui| {
            // As wide as the panel was made, whatever the names in it
            ui.set_min_width(ui.available_width());
            let colors_are_types = self.classic_treemap
                || self.color_by == super::ColorBy::Type
                || self.vis_mode != super::VisMode::Treemap;
            ui.add_space(2.0);
            let title = if colors_are_types {
                t!("extensions-header")
            } else {
                self.color_by.label()
            };
            ui.label(
                egui::RichText::new(title)
                    .font(super::fonts::semibold(13.0))
                    .color(ui.visuals().strong_text_color()),
            );
            ui.add_space(4.0);
            if !colors_are_types {
                self.draw_legend(ui);
                return;
            }

            // 1. O(1) Pointer Cache Check: Only map and allocate when stats actually change
            let shared_ext_stats = self.shared_state.extension_stats.load();
            let current_ptr = std::sync::Arc::as_ptr(&shared_ext_stats) as usize;

            let colors = theme::color_generation();
            if self.last_extension_stats_ptr != current_ptr || self.last_extension_colors != colors
            {
                self.extension_stats = shared_ext_stats
                    .iter()
                    .map(|(ext, total_size, file_count)| ExtensionStat {
                        ext: ext.clone(),
                        total_size: *total_size,
                        file_count: *file_count,
                        color: theme::get_color_for_extension(ext),
                    })
                    .collect();
                self.last_extension_stats_ptr = current_ptr;
                self.last_extension_colors = colors;
            }

            if self.extension_stats.is_empty() {
                ui.label(t!("extensions-empty"));
            } else {
                // The extensions with a color of their own, then the rest as one, which opens to
                // show them. The classic treemap has a color for each.
                let other = theme::get_ext_other_color();
                let colored = if self.classic_treemap {
                    self.extension_stats.len()
                } else {
                    self.extension_stats
                        .iter()
                        .filter(|stat| stat.color != other)
                        .count()
                };
                let (own, rest): (Vec<_>, Vec<_>) = self
                    .extension_stats
                    .iter()
                    .partition(|stat| self.classic_treemap || stat.color != other);
                let more = usize::from(!rest.is_empty());
                let shown = if self.other_extensions_open {
                    rest.len()
                } else {
                    0
                };
                let mut toggled = false;
                ui.spacing_mut().item_spacing.y = 0.0;

                // Lazy Viewport Rendering: Render only the rows visible on screen
                egui::ScrollArea::vertical().show_rows(
                    ui,
                    ROW_HEIGHT,
                    colored + more + shown,
                    |ui, row_range| {
                        for row in row_range {
                            if row == colored && more > 0 {
                                let size = rest.iter().map(|stat| stat.total_size).sum();
                                let arrow = if self.other_extensions_open {
                                    "⏷"
                                } else {
                                    "⏵"
                                };
                                let name = format!("{} {arrow}", t!("extensions-other"));
                                let row = legend_row(ui, &name, (other, None), size, 0.0);
                                let row = row.interact(egui::Sense::click());
                                toggled = row
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked();
                                continue;
                            }
                            let stat = if row < colored {
                                own[row]
                            } else {
                                rest[row - colored - more]
                            };
                            let color = (stat.color, theme::get_extension_outline(&stat.ext));
                            let indent = if row < colored { 0.0 } else { 12.0 };
                            let name = extension_name(&stat.ext);
                            legend_row(ui, &name, color, stat.total_size, indent).on_hover_text(
                                t!("extensions-hover-files", {
                                    "n" => stat.file_count,
                                    "count" => super::explorer::format_with_commas(
                                        u64::from(stat.file_count)
                                    )
                                }),
                            );
                        }
                    },
                );
                if toggled {
                    self.other_extensions_open = !self.other_extensions_open;
                }
            }
        });
    }

    /// What the treemap's colors mean, by age or by folder. A folder selects itself.
    fn draw_legend(&mut self, ui: &mut egui::Ui) {
        let mut picked = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for entry in self.treemap_chart.legend() {
                let row = legend_row(ui, &entry.name, (entry.color, None), entry.size, 0.0);
                if let Some(node) = entry.node_idx
                    && row
                        .interact(egui::Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                {
                    picked = Some(node);
                }
            }
        });
        if let Some(node) = picked {
            self.table_state.selected_rows.clear();
            self.table_state.selected_rows.insert(node);
            self.scroll_to_selected = true;
        }
    }

    pub fn render_extension_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("right_panel")
            .resizable(true)
            .size_range(100.0..=320.0)
            .default_size(236.0)
            .show(ui, |ui| {
                self.draw_extensions_contents(ui);
            });
    }
}
