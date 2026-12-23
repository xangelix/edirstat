#![allow(clippy::cast_precision_loss)]

use std::{sync::Arc, sync::atomic::Ordering};

use eframe::egui;
use egui_extras::{Column, TableBuilder};
use fluent_zero::t;

use super::theme;
use crate::arena::FileArenaSnapshot;

#[cfg(not(target_family = "wasm"))]
use crate::stats::deduplicator::run_deduplication;

/// Sizes line up at the right.
fn number_cell(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> egui::Response) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
}

impl super::GuiApp {
    /// The duplicate groups selected whole, the original included: a file's name and its copies.
    pub(crate) fn fully_selected_groups(
        &self,
        snapshot: &FileArenaSnapshot,
    ) -> Vec<(String, Vec<u32>)> {
        if self.selected_duplicates.is_empty() {
            return Vec::new();
        }
        let results = self.deduplicator_results.read();
        let whole = |nodes: &[u32]| {
            nodes
                .iter()
                .all(|idx| self.selected_duplicates.contains(idx))
        };
        results
            .groups
            .iter()
            .filter(|group| whole(&group.nodes))
            .filter_map(|group| {
                let node = snapshot.nodes.get(*group.nodes.first()? as usize)?;
                let name = snapshot.string_pool.get(node.name_id).unwrap_or("unknown");
                Some((name.to_owned(), group.nodes.clone()))
            })
            .collect()
    }

    /// Warns that groups are selected with no copy left out.
    pub(crate) fn draw_dedup_warning(&self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        let fully_selected_groups_info = self.fully_selected_groups(snapshot);
        if fully_selected_groups_info.is_empty() {
            return;
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));

        let time = ui.input(|i| i.time);
        #[allow(clippy::cast_possible_truncation)]
        let pulse = 0.5f64.mul_add((time * 6.0).sin(), 0.5) as f32;
        let alpha = 0.6f32.mul_add(pulse, 0.4);
        let warning_red = theme::get_warning_red();
        let glow_color = warning_red.linear_multiply(alpha * 0.15);
        let text_color = warning_red.linear_multiply(0.4f32.mul_add(pulse, 0.6));

        let frame = egui::Frame::new()
            .fill(glow_color)
            .stroke(egui::Stroke::new(
                1.0f32,
                warning_red.linear_multiply(alpha * 0.4),
            ))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .corner_radius(4.0);

        let response = frame
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(t!("dedup-warning-title"))
                            .strong()
                            .color(text_color),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(t!(
                            "dedup-warning-desc",
                            { "count" => fully_selected_groups_info.len() }
                        ))
                        .color(ui.visuals().text_color()),
                    );
                });
            })
            .response;

        response.on_hover_ui(|ui| {
            ui.set_max_width(450.0);
            ui.heading(
                egui::RichText::new(t!("dedup-warning-no-original"))
                    .color(theme::get_warning_red())
                    .strong(),
            );
            ui.label(t!("dedup-warning-details"));
            ui.separator();

            egui::ScrollArea::vertical()
                .max_height(250.0)
                .show(ui, |ui| {
                    for (filename, nodes) in &fully_selected_groups_info {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(theme::get_warning_red(), "🔥");
                                ui.strong(filename);
                                ui.weak(t!(
                                    "dedup-copies-selected",
                                    { "count" => nodes.len() }
                                ));
                            });
                            for &idx in nodes {
                                let path = snapshot.get_full_path(idx);
                                let cleaned_path = crate::arena::clean_unc_path(&path);
                                ui.small(format!("  - {cleaned_path}"));
                            }
                            ui.add_space(4.0);
                        });
                    }
                });
        });
    }

    pub(crate) fn render_deduplicator_tab(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
    ) {
        let progress_snap = self.deduplicator_progress.snapshot();
        let is_running = !progress_snap.finished && progress_snap.elapsed.is_some();

        if is_running {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
        }

        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(5.0);
                if ui.button(t!("dedup-how-it-works")).clicked() {
                    self.active_modal = Some(crate::gui::ActiveModal::HowItWorks);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(t!("dedup-desc")).truncate());
                });
            });
        });
        ui.separator();

        self.draw_deduplicator_controls(ui, snapshot);
        ui.separator();

        self.draw_deduplicator_results(ui, snapshot);
    }

    fn draw_deduplicator_controls(&mut self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        let progress_snap = self.deduplicator_progress.snapshot();
        let is_running = !progress_snap.finished && progress_snap.elapsed.is_some();

        if is_running {
            ui.horizontal_wrapped(|ui| {
                // Interactive Spinner: turns into a red cancel X on hover with zero size shift
                let spinner_size = 18.0;
                let (rect, mut response) = ui.allocate_exact_size(
                    egui::vec2(spinner_size, spinner_size),
                    egui::Sense::click(),
                );

                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    response = response.on_hover_text(t!("dedup-cancel-hover"));

                    let stroke = egui::Stroke::new(2.0f32, crate::colors::get_warning_red());
                    let inset = 4.0;
                    ui.painter().line_segment(
                        [
                            rect.left_top() + egui::vec2(inset, inset),
                            rect.right_bottom() - egui::vec2(inset, inset),
                        ],
                        stroke,
                    );
                    ui.painter().line_segment(
                        [
                            rect.right_top() + egui::vec2(-inset, inset),
                            rect.left_bottom() - egui::vec2(-inset, inset),
                        ],
                        stroke,
                    );

                    if response.clicked() {
                        self.deduplicator_cancel.store(true, Ordering::SeqCst);
                    }
                } else {
                    ui.put(rect, egui::Spinner::new().size(spinner_size));
                }

                ui.label(progress_snap.name.as_str());

                if progress_snap.total > 0 {
                    let progress_val =
                        (progress_snap.position as f64 / progress_snap.total.max(1) as f64) as f32;
                    ui.add(egui::ProgressBar::new(progress_val).text(format!(
                        "{}/{}",
                        progress_snap.position, progress_snap.total
                    )));
                }

                if !progress_snap.item.is_empty() {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                    ui.weak(format!(
                        "{}: {}",
                        t!("dedup-current-label"),
                        progress_snap.item
                    ));
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(t!("dedup-min-size"));
                let mut min_kb = self.deduplicator_config.min_size / 1024;
                if ui
                    .add(
                        egui::DragValue::new(&mut min_kb)
                            .range(0..=1024 * 1024)
                            .suffix(" KB"),
                    )
                    .changed()
                {
                    self.deduplicator_config.min_size = min_kb * 1024;
                }

                ui.separator();
                ui.checkbox(
                    &mut self.deduplicator_config.ignore_system,
                    t!("dedup-ignore-system"),
                );
                ui.checkbox(
                    &mut self.deduplicator_config.ignore_hidden,
                    t!("dedup-ignore-hidden"),
                );

                let can_scan = !snapshot.nodes.is_empty() && crate::IS_NATIVE;
                let scan_btn = ui.add_enabled(can_scan, egui::Button::new(t!("dedup-start-scan")));
                let scan_btn = if crate::IS_NATIVE {
                    scan_btn
                } else {
                    scan_btn.on_disabled_hover_text(t!("web-not-available"))
                };

                if scan_btn.clicked() {
                    self.selected_duplicates.clear();
                    self.deduplicator_cancel.store(false, Ordering::SeqCst);

                    // Hashing runs on a background thread against the live
                    // filesystem — native-only (tab itself is hidden on wasm).
                    #[cfg(not(target_family = "wasm"))]
                    {
                        let snapshot_clone = Arc::new(FileArenaSnapshot {
                            nodes: snapshot.nodes.clone(),
                            string_pool: snapshot.string_pool.clone(),
                            dir_counts: snapshot.dir_counts.clone(),
                            extensions: snapshot.extensions.clone(),
                        });

                        self.deduplicator_progress =
                            atomic_progress::ProgressBuilder::new_spinner(t!("dedup-phase1-size"))
                                .with_start_time_now()
                                .build();

                        *self.deduplicator_results.write() =
                            crate::stats::deduplicator::DeduplicationResults::default();

                        let progress_clone = self.deduplicator_progress.clone();
                        let results_clone = self.deduplicator_results.clone();
                        let cancel_clone = self.deduplicator_cancel.clone();
                        let config_clone = self.deduplicator_config;

                        std::thread::spawn(move || {
                            run_deduplication(
                                snapshot_clone,
                                progress_clone,
                                results_clone,
                                cancel_clone,
                                config_clone,
                            );
                        });
                    }
                }

                if !can_scan {
                    ui.small(t!("dedup-scan-first"));
                }
            });

            if progress_snap.finished {
                if let Some(err) = &progress_snap.error {
                    ui.colored_label(
                        crate::colors::get_warning_yellow(),
                        t!("dedup-scan-cancelled-with-error", { "error" => err.as_str() }),
                    );
                } else if !progress_snap.name.is_empty() && progress_snap.name != "Deduplicator" {
                    ui.colored_label(
                        crate::colors::get_color_scan_complete(),
                        progress_snap.name.as_str(),
                    );
                }
            }
        }
    }

    fn draw_deduplicator_results(&mut self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        let progress_snap = self.deduplicator_progress.snapshot();
        let is_running = !progress_snap.finished && progress_snap.elapsed.is_some();
        let is_cancelled = progress_snap.error.is_some();

        if is_cancelled {
            ui.centered_and_justified(|ui| {
                ui.label(t!("dedup-cancelled-msg"));
            });
            return;
        }

        let results_lock = Arc::clone(&self.deduplicator_results);

        {
            let results_guard = results_lock.read();

            if results_guard.groups.is_empty() && results_guard.flat_rows.is_empty() {
                ui.centered_and_justified(|ui| {
                    if is_running {
                        ui.label(t!("dedup-analyzing"));
                    } else if progress_snap.finished {
                        ui.label(t!("dedup-no-duplicates"));
                    }
                });
                return;
            }
        }

        ui.add_enabled_ui(!is_running, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.scope(|ui| {
                    ui.style_mut().visuals.widgets.inactive.weak_bg_fill =
                        crate::colors::get_button_blue();
                    ui.style_mut().visuals.widgets.hovered.weak_bg_fill =
                        crate::colors::get_button_blue_hover();
                    ui.style_mut().visuals.widgets.active.weak_bg_fill =
                        crate::colors::get_button_blue();
                    ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                    ui.style_mut().visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                    ui.style_mut().visuals.widgets.active.bg_stroke = egui::Stroke::NONE;

                    let select_label = egui::RichText::new(t!("dedup-select-items"))
                        .color(crate::colors::on_button(crate::colors::get_button_blue()))
                        .strong();

                    let menu_config = egui::containers::menu::MenuConfig::default()
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);

                    egui::containers::menu::MenuButton::new(select_label)
                        .config(menu_config)
                        .ui(ui, |ui| {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            ui.style_mut().visuals.widgets =
                                ui.ctx().global_style().visuals.widgets.clone();

                            if ui.button(t!("dedup-select-all-but-oldest")).clicked() {
                                self.selected_duplicates.clear();
                                for group in &results_lock.read().groups {
                                    let mut oldest_node: Option<(u32, u32)> = None;
                                    for &idx in &group.nodes {
                                        let mod_time =
                                            snapshot.nodes[idx as usize].modified_timestamp;
                                        match oldest_node {
                                            None => oldest_node = Some((idx, mod_time)),
                                            Some((_, oldest_time)) => {
                                                if mod_time < oldest_time {
                                                    oldest_node = Some((idx, mod_time));
                                                }
                                            }
                                        }
                                    }
                                    if let Some((oldest_idx, _)) = oldest_node {
                                        for &idx in &group.nodes {
                                            if idx != oldest_idx {
                                                self.selected_duplicates.insert(idx);
                                            }
                                        }
                                    }
                                }
                                ui.close_kind(egui::UiKind::Menu);
                            }

                            if ui.button(t!("dedup-select-all-but-newest")).clicked() {
                                self.selected_duplicates.clear();
                                for group in &results_lock.read().groups {
                                    let mut newest_node: Option<(u32, u32)> = None;
                                    for &idx in &group.nodes {
                                        let mod_time =
                                            snapshot.nodes[idx as usize].modified_timestamp;
                                        match newest_node {
                                            None => newest_node = Some((idx, mod_time)),
                                            Some((_, newest_time)) => {
                                                if mod_time > newest_time {
                                                    newest_node = Some((idx, mod_time));
                                                }
                                            }
                                        }
                                    }
                                    if let Some((newest_idx, _)) = newest_node {
                                        for &idx in &group.nodes {
                                            if idx != newest_idx {
                                                self.selected_duplicates.insert(idx);
                                            }
                                        }
                                    }
                                }
                                ui.close_kind(egui::UiKind::Menu);
                            }

                            if ui.button(t!("dedup-select-all-but-shortest")).clicked() {
                                self.selected_duplicates.clear();
                                for group in &results_lock.read().groups {
                                    let mut best_node: Option<(u32, usize)> = None;
                                    for &idx in &group.nodes {
                                        let path_len = snapshot.get_full_path(idx).len();
                                        match best_node {
                                            None => best_node = Some((idx, path_len)),
                                            Some((_, best_len)) => {
                                                if path_len < best_len {
                                                    best_node = Some((idx, path_len));
                                                }
                                            }
                                        }
                                    }
                                    if let Some((kept_idx, _)) = best_node {
                                        for &idx in &group.nodes {
                                            if idx != kept_idx {
                                                self.selected_duplicates.insert(idx);
                                            }
                                        }
                                    }
                                }
                                ui.close_kind(egui::UiKind::Menu);
                            }

                            if ui.button(t!("dedup-select-all-but-rootmost")).clicked() {
                                self.selected_duplicates.clear();
                                for group in &results_lock.read().groups {
                                    let mut best_node: Option<(u32, usize)> = None;
                                    for &idx in &group.nodes {
                                        let mut depth = 0;
                                        let mut curr = idx;
                                        while let Some(parent) = snapshot
                                            .nodes
                                            .get(curr as usize)
                                            .and_then(crate::arena::FileNode::parent_opt)
                                        {
                                            depth += 1;
                                            curr = parent;
                                        }
                                        match best_node {
                                            None => best_node = Some((idx, depth)),
                                            Some((_, best_depth)) => {
                                                if depth < best_depth {
                                                    best_node = Some((idx, depth));
                                                }
                                            }
                                        }
                                    }
                                    if let Some((kept_idx, _)) = best_node {
                                        for &idx in &group.nodes {
                                            if idx != kept_idx {
                                                self.selected_duplicates.insert(idx);
                                            }
                                        }
                                    }
                                }
                                ui.close_kind(egui::UiKind::Menu);
                            }

                            if ui.button(t!("dedup-select-all-but-longest")).clicked() {
                                self.selected_duplicates.clear();
                                for group in &results_lock.read().groups {
                                    let mut best_node: Option<(u32, usize)> = None;
                                    for &idx in &group.nodes {
                                        let path_len = snapshot.get_full_path(idx).len();
                                        match best_node {
                                            None => best_node = Some((idx, path_len)),
                                            Some((_, max_len)) => {
                                                if path_len > max_len {
                                                    best_node = Some((idx, path_len));
                                                }
                                            }
                                        }
                                    }
                                    if let Some((kept_idx, _)) = best_node {
                                        for &idx in &group.nodes {
                                            if idx != kept_idx {
                                                self.selected_duplicates.insert(idx);
                                            }
                                        }
                                    }
                                }
                                ui.close_kind(egui::UiKind::Menu);
                            }

                            ui.separator();

                            ui.horizontal(|ui| {
                                ui.label(t!("dedup-pref-dir-pattern"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.deduplicator_dir_filter)
                                        .hint_text(t!("dedup-pref-dir-hint"))
                                        .desired_width(200.0),
                                );
                            });

                            if ui.button(t!("dedup-select-all-but-pref")).clicked() {
                                self.selected_duplicates.clear();
                                for group in &results_lock.read().groups {
                                    let mut preferred_idx: Option<u32> = None;
                                    for &idx in &group.nodes {
                                        let path_str = snapshot.get_full_path(idx);
                                        if !self.deduplicator_dir_filter.is_empty()
                                            && path_str.contains(&self.deduplicator_dir_filter)
                                        {
                                            preferred_idx = Some(idx);
                                            break;
                                        }
                                    }
                                    let kept_idx = preferred_idx.unwrap_or_else(|| {
                                        group.nodes.first().copied().unwrap_or(0)
                                    });
                                    for &idx in &group.nodes {
                                        if idx != kept_idx {
                                            self.selected_duplicates.insert(idx);
                                        }
                                    }
                                }
                                ui.close_kind(egui::UiKind::Menu);
                            }

                            ui.separator();

                            if ui.button(t!("dedup-clear-selection")).clicked() {
                                self.selected_duplicates.clear();
                                ui.close_kind(egui::UiKind::Menu);
                            }
                        });
                });

                ui.separator();

                let has_selection = !self.selected_duplicates.is_empty();
                let total_selected_size = results_lock
                    .read()
                    .reclaimable_for(|idx| self.selected_duplicates.contains(&idx));
                let reclaim_str = prettier_bytes::ByteFormatter::new()
                    .format(total_selected_size)
                    .to_string();

                let res_link = ui
                    .add_enabled_ui(has_selection && crate::IS_NATIVE, |ui| {
                        ui.scope(|ui| {
                            ui.style_mut().visuals.widgets.inactive.weak_bg_fill =
                                crate::colors::get_button_orange();
                            ui.style_mut().visuals.widgets.hovered.weak_bg_fill =
                                crate::colors::get_button_orange_hover();
                            ui.style_mut().visuals.widgets.active.weak_bg_fill =
                                crate::colors::get_button_orange();
                            ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                            ui.style_mut().visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                            ui.style_mut().visuals.widgets.active.bg_stroke = egui::Stroke::NONE;

                            let link_button_text = if has_selection {
                                t!("dedup-link-menu", {
                                    "count" => self.selected_duplicates.len()
                                })
                                .into_owned()
                            } else {
                                t!("dedup-link-menu-disabled").into_owned()
                            };

                            let link_label = egui::RichText::new(link_button_text)
                                .color(crate::colors::on_button(crate::colors::get_button_orange()))
                                .strong();
                            ui.menu_button(link_label, |ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

                                if ui.button(t!("dedup-link-hardlinks")).clicked() {
                                    self.delete_duplicates_indices =
                                        self.selected_duplicates.iter().copied().collect();
                                    self.delete_confirm_checked = false;
                                    self.active_modal =
                                        Some(crate::gui::ActiveModal::HardlinkDuplicates);
                                    ui.close_kind(egui::UiKind::Menu);
                                }

                                if ui.button(t!("dedup-link-softlinks")).clicked() {
                                    self.delete_duplicates_indices =
                                        self.selected_duplicates.iter().copied().collect();
                                    self.delete_confirm_checked = false;
                                    self.active_modal =
                                        Some(crate::gui::ActiveModal::SoftlinkDuplicates);
                                    ui.close_kind(egui::UiKind::Menu);
                                }
                            });
                        });
                    })
                    .response;
                if !crate::IS_NATIVE {
                    res_link.on_disabled_hover_text(t!("web-not-available"));
                }

                // Combined drop-down menu button styled with deletion red hues
                let res_remove = ui
                    .add_enabled_ui(has_selection && crate::IS_NATIVE, |ui| {
                        ui.scope(|ui| {
                            // Custom styles to make the dropdown host button look prominently Red (Deletion)
                            ui.style_mut().visuals.widgets.inactive.weak_bg_fill =
                                crate::colors::get_deletion_border();
                            ui.style_mut().visuals.widgets.hovered.weak_bg_fill =
                                crate::colors::get_deletion_warning();
                            ui.style_mut().visuals.widgets.active.weak_bg_fill =
                                crate::colors::get_deletion_border();
                            ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                            ui.style_mut().visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                            ui.style_mut().visuals.widgets.active.bg_stroke = egui::Stroke::NONE;

                            let button_text = if has_selection {
                                t!("dedup-remove-menu", {
                                    "count" => self.selected_duplicates.len(),
                                    "size" => reclaim_str.as_str()
                                })
                                .into_owned()
                            } else {
                                t!("dedup-remove-menu-disabled").into_owned()
                            };

                            let remove_label = egui::RichText::new(button_text)
                                .color(crate::colors::on_button(
                                    crate::colors::get_deletion_border(),
                                ))
                                .strong();
                            ui.menu_button(remove_label, |ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

                                if ui.button(t!("dedup-remove-trash")).clicked() {
                                    self.delete_duplicates_indices =
                                        self.selected_duplicates.iter().copied().collect();
                                    self.delete_confirm_checked = false;
                                    self.active_modal =
                                        Some(crate::gui::ActiveModal::TrashDuplicates);
                                    ui.close_kind(egui::UiKind::Menu);
                                }

                                if ui.button(t!("dedup-remove-delete")).clicked() {
                                    self.delete_duplicates_indices =
                                        self.selected_duplicates.iter().copied().collect();
                                    self.delete_confirm_checked = false;
                                    self.active_modal =
                                        Some(crate::gui::ActiveModal::DeleteDuplicates);
                                    ui.close_kind(egui::UiKind::Menu);
                                }
                            });
                        });
                    })
                    .response;
                if !crate::IS_NATIVE {
                    res_remove.on_disabled_hover_text(t!("web-not-available"));
                }
            });
        });

        ui.add_space(6.0);

        let toggled_node = std::cell::Cell::new(None);
        let selected = &self.selected_duplicates;
        let monospace_paths = self.monospace_paths;
        let is_scan_running = is_running;
        let time_fmt = &self.time_format;

        let max_width = ui.available_width();
        // What the other columns, and the gaps between them, leave
        let folder_width = (max_width - 892.0).max(360.0);
        let row_len = results_lock.read().flat_rows.len();
        egui::ScrollArea::horizontal()
            .auto_shrink([false, false])
            .max_width(max_width)
            .show(ui, |ui| {
                let available_height = ui.available_height();
                TableBuilder::new(ui)
                    .id_salt("deduplicator_table")
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(30.0)) // Checkbox
                    .column(Column::initial(320.0).range(100.0..=500.0).clip(true)) // Filename
                    .column(
                        Column::initial(folder_width)
                            .range(100.0..=f32::INFINITY)
                            .clip(true),
                    ) // Folder Path
                    .column(Column::initial(80.0)) // Size
                    .column(Column::initial(90.0)) // Reclaimable Space
                    .column(Column::initial(152.0)) // Created Time
                    .column(Column::initial(152.0)) // Modified Time
                    .min_scrolled_height(0.0)
                    .max_scroll_height(available_height)
                    .header(24.0, |mut header| {
                        header.col(|_| {});
                        header.col(|ui| {
                            ui.weak(t!("dedup-hdr-filename"));
                        });
                        header.col(|ui| {
                            ui.strong(t!("dedup-hdr-directory"));
                        });
                        header.col(|ui| {
                            number_cell(ui, |ui| ui.strong(t!("dedup-hdr-size")));
                        });
                        header.col(|ui| {
                            number_cell(ui, |ui| ui.strong(t!("dedup-hdr-reclaimable")));
                        });
                        header.col(|ui| {
                            ui.strong(t!("dedup-hdr-created"));
                        });
                        header.col(|ui| {
                            ui.strong(t!("dedup-hdr-modified"));
                        });
                    })
                    .body(|body| {
                        body.rows(22.0, row_len, |mut row| {
                            let r_idx = row.index();
                            // The dedup thread republishes results after every phase, so
                            // the rows can shrink between `row_len` above and this row.
                            let Some(row_data) = results_lock.read().flat_rows.get(r_idx).cloned()
                            else {
                                return;
                            };
                            let node_idx = row_data.node_idx;
                            let is_original = row_data.is_original;
                            let is_hardlink = row_data.is_hardlink;
                            let size_str = row_data.size_str.clone();
                            let reclaimable_str = row_data.reclaimable_str.clone();
                            let filename = row_data.filename.clone();
                            let parent_path = row_data.parent_path.clone();
                            // Format timestamps at render-time so we respect the user's chosen format.
                            let has_no_perm = snapshot.nodes[node_idx as usize].has_no_permission();
                            let created_str = if has_no_perm {
                                t!("no-permission").into_owned()
                            } else {
                                crate::time_utils::format_epoch(
                                    row_data.created_timestamp,
                                    time_fmt,
                                )
                            };
                            let modified_str = if has_no_perm {
                                t!("no-permission").into_owned()
                            } else {
                                crate::time_utils::format_epoch(
                                    row_data.modified_timestamp,
                                    time_fmt,
                                )
                            };

                            row.col(|ui| {
                                ui.add_enabled_ui(!is_scan_running, |ui| {
                                    let mut is_checked = selected.contains(&node_idx);
                                    if ui.checkbox(&mut is_checked, "").changed() {
                                        toggled_node.set(Some((node_idx, is_checked)));
                                    }
                                });
                            });

                            row.col(|ui| {
                                let column_width = ui.available_width();
                                ui.with_layout(
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.style_mut().wrap_mode =
                                            Some(egui::TextWrapMode::Truncate);
                                        ui.set_max_width(column_width);
                                        if !is_original {
                                            ui.add_space(20.0); // Under the name after the star
                                        }
                                        let name_rich = if is_original {
                                            egui::RichText::new(format!("⭐ {filename}"))
                                                .color(ui.visuals().text_color())
                                        } else {
                                            egui::RichText::new(&filename)
                                                .strong()
                                                .color(crate::colors::get_duplicate_orange()) // Orange for duplicate
                                        };
                                        let name_response = if is_scan_running {
                                            ui.label(name_rich).on_hover_text(&filename)
                                        } else {
                                            let r = ui
                                                .add(
                                                    egui::Label::new(name_rich)
                                                        .sense(egui::Sense::click()),
                                                )
                                                .on_hover_text(&filename);
                                            if r.hovered() {
                                                ui.ctx().set_cursor_icon(
                                                    egui::CursorIcon::PointingHand,
                                                );
                                            }
                                            r
                                        };
                                        if !is_scan_running && name_response.clicked() {
                                            #[cfg(not(target_family = "wasm"))]
                                            {
                                                let full_file_path =
                                                    std::path::Path::new(&parent_path)
                                                        .join(&filename);
                                                let _ =
                                                    crate::gui::reveal::open_file(&full_file_path);
                                            }
                                        }
                                        if is_hardlink {
                                            ui.add_space(4.0);
                                            let frame = egui::Frame::new()
                                                .fill(
                                                    ui.visuals()
                                                        .selection
                                                        .bg_fill
                                                        .linear_multiply(0.15),
                                                )
                                                .stroke(egui::Stroke::new(
                                                    1.0f32,
                                                    ui.visuals()
                                                        .selection
                                                        .stroke
                                                        .color
                                                        .linear_multiply(0.5),
                                                ))
                                                .inner_margin(egui::Margin::symmetric(4, 2))
                                                .corner_radius(3.0);
                                            frame.show(ui, |ui| {
                                                ui.label(
                                                    egui::RichText::new(t!("hardlink-badge"))
                                                        .size(10.0)
                                                        .strong()
                                                        .color(ui.visuals().selection.stroke.color),
                                                );
                                            });
                                        }
                                    },
                                );
                            });

                            row.col(|ui| {
                                let column_width = ui.available_width();
                                ui.with_layout(
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.style_mut().wrap_mode =
                                            Some(egui::TextWrapMode::Truncate);
                                        ui.set_max_width(column_width);
                                        let mut path_rich =
                                            egui::RichText::new(&parent_path).weak();
                                        if monospace_paths {
                                            path_rich = path_rich.monospace();
                                        }

                                        // Make folder label clickable to open in file explorer (only when scan is not running)
                                        let response = if is_scan_running {
                                            ui.add(egui::Label::new(path_rich))
                                        } else {
                                            let r = ui.add(
                                                egui::Label::new(path_rich)
                                                    .sense(egui::Sense::click()),
                                            );
                                            if r.hovered() {
                                                ui.ctx().set_cursor_icon(
                                                    egui::CursorIcon::PointingHand,
                                                );
                                            }
                                            r
                                        };
                                        if !is_scan_running && response.clicked() {
                                            #[cfg(not(target_family = "wasm"))]
                                            let _ = crate::gui::reveal::reveal_in_file_manager(
                                                std::path::Path::new(&parent_path),
                                            );
                                        }
                                    },
                                );
                            });

                            row.col(|ui| {
                                number_cell(ui, |ui| ui.label(&size_str));
                            });

                            row.col(|ui| {
                                // The whole group's in green, a single duplicate's in a lighter one
                                let color = if is_original {
                                    crate::colors::get_color_scan_complete()
                                } else {
                                    crate::colors::get_light_green()
                                };
                                number_cell(ui, |ui| ui.colored_label(color, &reclaimable_str));
                            });

                            row.col(|ui| {
                                ui.label(&created_str);
                            });

                            row.col(|ui| {
                                ui.label(&modified_str);
                            });
                        });
                    });
            });

        if let Some((node_idx, is_checked)) = toggled_node.get() {
            if is_checked {
                self.selected_duplicates.insert(node_idx);
            } else {
                self.selected_duplicates.remove(&node_idx);
            }
        }
    }
}
