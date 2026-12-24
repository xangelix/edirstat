use std::{collections::HashMap, sync::Arc};

use compact_str::CompactString;
use eframe::egui;
use fluent_zero::t;

use super::{GuiApp, theme};
use crate::state::SharedState;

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

/// Files added up by extension: their size, and how many there are.
#[derive(Default)]
pub(crate) struct ExtensionTotals(HashMap<CompactString, (u64, u32), ahash::RandomState>);

impl ExtensionTotals {
    /// Adds a file.
    pub fn add(&mut self, name: &str, size: u64) {
        crate::arena::with_lowercase_ext(crate::arena::get_ext_slice(name), |ext| {
            let total = self.0.entry(CompactString::new(ext)).or_default();
            total.0 += size;
            total.1 += 1;
        });
    }

    /// The totals of `stats`, less the files `removed` from them, plus these.
    fn changing(mut self, stats: &[(CompactString, u64, u32)], removed: &Self) -> Self {
        for (ext, size, files) in stats {
            let gone = removed.0.get(ext).copied().unwrap_or_default();
            let total = self.0.entry(ext.clone()).or_default();
            total.0 += size.saturating_sub(gone.0);
            total.1 += files.saturating_sub(gone.1);
        }
        self.0.retain(|_, (_, files)| *files > 0);
        self
    }

    /// Makes these the scan's totals, the largest first.
    pub fn publish(self, shared: &SharedState) {
        let mut stats: Vec<(CompactString, u64, u32)> = self
            .0
            .into_iter()
            .map(|(ext, (size, files))| (ext, size, files))
            .collect();
        stats.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        shared.extension_stats.store(Arc::new(stats));
    }
}

/// Updates the scan's totals after files left the tree and others came in.
pub(crate) fn change_extension_totals(
    shared: &SharedState,
    removed: &ExtensionTotals,
    added: ExtensionTotals,
) {
    let stats = shared.extension_stats.load();
    added.changing(&stats, removed).publish(shared);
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
) -> egui::Response {
    let row = egui::vec2(ui.available_width(), ROW_HEIGHT);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(row, layout, |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        ui.set_min_size(row);
        ui.spacing_mut().item_spacing.x = 9.0;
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
                ui.spacing_mut().item_spacing.y = 0.0;

                // Lazy Viewport Rendering: Render only the rows visible on screen
                let count = self.extension_stats.len();
                egui::ScrollArea::vertical().show_rows(ui, ROW_HEIGHT, count, |ui, row_range| {
                    for stat in &self.extension_stats[row_range] {
                        let color = (stat.color, theme::get_extension_outline(&stat.ext));
                        let name = extension_name(&stat.ext);
                        legend_row(ui, &name, color, stat.total_size).on_hover_text(t!(
                            "extensions-hover-files",
                            {
                                "n" => stat.file_count,
                                "count" => super::explorer::format_with_commas(
                                    u64::from(stat.file_count)
                                )
                            }
                        ));
                    }
                });
            }
        });
    }

    /// What the treemap's colors mean, by age or by folder. A folder selects itself.
    fn draw_legend(&mut self, ui: &mut egui::Ui) {
        let mut picked = None;
        let snapshot = self.shared_state.current_snapshot.load();
        let legend = self.treemap_chart.legend(&snapshot);
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for entry in legend {
                let row = legend_row(ui, &entry.name, (entry.color, None), entry.size);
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
