use std::sync::{Arc, atomic::Ordering};

use eframe::egui;
use egui_table_kit::{
    error::TableError,
    filter::Filter,
    operations::{HeaderIter, RowCallback, RowHierarchy},
    state::TableState,
};
use fluent_zero::t;

use super::{ActiveModal, GuiApp, theme};
use crate::{
    arena::{FileArenaSnapshot, FileNode, NO_INDEX},
    colors::{AppTheme, get_current_theme},
};

/// How much further in each level of the classic layout's tree begins.
const INDENT: f32 = 22.0;
/// The room of a row's expand arrow, which rows without one leave empty.
const ARROW_SIZE: egui::Vec2 = egui::Vec2::splat(14.0);

/// Resolves the primary icon badge and localized tooltip for a file node.
///
/// `docker` optionally classifies the node's full path against the probed
/// Docker environment (data roots, VM disks, and their direct
/// overlay2/volumes/containers/buildkit children).
#[must_use]
pub(crate) fn node_badge(
    node: &FileNode,
    docker: Option<&crate::gui::docker::DockerBadgeContext>,
    full_path: &str,
) -> (&'static str, Option<std::borrow::Cow<'static, str>>) {
    if node.has_no_permission() {
        ("🔒", Some(t!("badge-permission-denied")))
    } else if node.is_dataless() {
        ("☁", Some(t!("badge-dataless-cloud")))
    } else if node.is_symlink() {
        ("🔗", Some(t!("badge-symlink")))
    } else if node.is_special() {
        ("⚙", Some(t!("badge-special-file")))
    } else if let Some((icon, tooltip)) = docker.and_then(|ctx| ctx.badge_for(full_path)) {
        (icon, Some(tooltip))
    } else if node.is_directory() {
        ("📁", None)
    } else {
        ("📄", None)
    }
}

/// Reconstructs a node's full path from arena components, mirroring
/// [`FileArenaSnapshot::get_full_path`] for callers (table cell closures)
/// that only hold the node and string-pool arcs.
#[must_use]
fn arena_node_full_path(
    nodes: &crate::arena::NodeStorage,
    string_pool: &crate::arena::StringPool,
    node_idx: u32,
) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let mut curr = Some(node_idx);
    while let Some(idx) = curr {
        let Some(node) = nodes.get(idx as usize) else {
            break;
        };
        if let Some(name) = string_pool.get(node.name_id)
            && !name.is_empty()
        {
            parts.push(name);
        }
        curr = node.parent_opt();
    }
    parts.reverse();

    let Some(first) = parts.first() else {
        return String::new();
    };
    if first.starts_with('/') || first.contains(':') {
        let separator = if first.contains('\\') { '\\' } else { '/' };
        let mut path = first.to_string();
        for part in &parts[1..] {
            if !path.ends_with('/') && !path.ends_with('\\') {
                path.push(separator);
            }
            path.push_str(part);
        }
        path
    } else {
        parts.join("/")
    }
}

pub struct TableProviderWrapper<'a> {
    snapshot: &'a FileArenaSnapshot,
    time_format: crate::time_utils::TimeFormat,
}

impl<'a> TableProviderWrapper<'a> {
    #[must_use]
    pub const fn new(
        snapshot: &'a FileArenaSnapshot,
        time_format: crate::time_utils::TimeFormat,
    ) -> Self {
        Self {
            snapshot,
            time_format,
        }
    }
}

impl egui_table_kit::operations::TableProvider for TableProviderWrapper<'_> {
    fn column_count(&self) -> usize {
        8
    }

    fn header(&self, index: usize) -> Option<std::borrow::Cow<'_, str>> {
        let key = match index {
            0 => "explorer-hdr-name",
            1 => "explorer-hdr-percentage",
            2 => "explorer-hdr-size",
            3 => "explorer-hdr-items",
            4 => "explorer-hdr-files",
            5 => "explorer-hdr-subdirs",
            6 => "explorer-hdr-created",
            7 => "explorer-hdr-modified",
            _ => return None,
        };
        Some(t!(key))
    }

    /// Everything but the name is a number, a size or a date: right-aligned, to compare down
    /// the column.
    fn column_halign(&self, index: usize) -> egui::Align {
        if index == 0 {
            egui::Align::Min
        } else {
            egui::Align::Max
        }
    }

    fn headers(&self) -> HeaderIter<'_> {
        HeaderIter::new(self)
    }

    fn row_count(&self) -> usize {
        self.snapshot.nodes.len()
    }

    fn cell_at(
        &self,
        row_index: usize,
        col_index: usize,
    ) -> Result<Option<egui_table_kit::operations::TableCell<'_>>, TableError> {
        if row_index >= self.snapshot.nodes.len() {
            return Ok(None);
        }
        let node = &self.snapshot.nodes[row_index];
        let name = self.snapshot.string_pool.get(node.name_id).unwrap_or("");

        let val = match col_index {
            0 => {
                if node.parent_opt().is_none() {
                    crate::arena::clean_unc_path(name)
                } else {
                    std::borrow::Cow::Borrowed(name)
                }
            }
            1 => {
                let parent_idx = node.parent;
                let parent_size = if parent_idx == crate::arena::NO_INDEX {
                    node.size.max(1)
                } else {
                    self.snapshot.nodes[parent_idx as usize].size.max(1)
                };
                #[allow(clippy::cast_precision_loss)]
                let pct = (node.size as f32 / parent_size as f32).clamp(0.0, 1.0);
                std::borrow::Cow::Owned(format!("{:.1}%", pct * 100.0))
            }
            2 => std::borrow::Cow::Owned(
                prettier_bytes::ByteFormatter::new()
                    .format(node.size)
                    .to_string(),
            ),
            3 => {
                if node.is_directory() {
                    let files_count = node.file_count();
                    let subdirs_count = *self.snapshot.dir_counts.get(row_index).unwrap_or(&0);
                    std::borrow::Cow::Owned(format!("{}", files_count + subdirs_count))
                } else {
                    std::borrow::Cow::Borrowed("-")
                }
            }
            4 => {
                if node.is_directory() {
                    std::borrow::Cow::Owned(format!("{}", node.file_count()))
                } else {
                    std::borrow::Cow::Borrowed("-")
                }
            }
            5 => {
                if node.is_directory() {
                    let subdirs_count = *self.snapshot.dir_counts.get(row_index).unwrap_or(&0);
                    std::borrow::Cow::Owned(format!("{subdirs_count}"))
                } else {
                    std::borrow::Cow::Borrowed("-")
                }
            }
            6 => {
                if node.has_no_permission() {
                    std::borrow::Cow::Owned(t!("no-permission").into_owned())
                } else {
                    std::borrow::Cow::Owned(crate::time_utils::format_epoch(
                        node.created_timestamp,
                        &self.time_format,
                    ))
                }
            }
            7 => {
                if node.has_no_permission() {
                    std::borrow::Cow::Owned(t!("no-permission").into_owned())
                } else {
                    std::borrow::Cow::Owned(crate::time_utils::format_epoch(
                        node.modified_timestamp,
                        &self.time_format,
                    ))
                }
            }
            _ => return Ok(None),
        };

        Ok(Some((val, None)))
    }

    fn row_at(
        &self,
        index: usize,
    ) -> Result<Option<egui_table_kit::operations::OwnedRow>, TableError> {
        if index >= self.snapshot.nodes.len() {
            return Ok(None);
        }
        let mut cells = Vec::with_capacity(8);
        for col_idx in 0..8 {
            if let Some((val, hover)) = self.cell_at(index, col_idx)? {
                cells.push((
                    compact_str::CompactString::from(val.as_ref()),
                    hover.map(|h| compact_str::CompactString::from(h.as_ref())),
                ));
            } else {
                cells.push((compact_str::CompactString::default(), None));
            }
        }
        Ok(Some(egui_table_kit::operations::OwnedRow { cells }))
    }

    fn for_selected_rows(
        &self,
        state: &TableState,
        f: &mut RowCallback<'_>,
    ) -> Result<(), TableError> {
        for row_idx in &state.selected_rows {
            if (row_idx as usize) < self.snapshot.nodes.len() {
                let row = egui_table_kit::operations::BorrowedRow {
                    provider: self,
                    row_index: row_idx as usize,
                };
                f(&row)?;
            }
        }
        Ok(())
    }

    fn for_all_rows(&self, f: &mut RowCallback<'_>) -> Result<(), TableError> {
        for row_idx in 0..self.snapshot.nodes.len() {
            let row = egui_table_kit::operations::BorrowedRow {
                provider: self,
                row_index: row_idx,
            };
            f(&row)?;
        }
        Ok(())
    }

    fn row_hierarchy(&self, state: &TableState, row_index: usize) -> Option<RowHierarchy> {
        let node = &self.snapshot.nodes[row_index];
        let has_children = node.is_directory() && node.first_child != NO_INDEX;
        let is_expanded = state.expanded_rows.contains(row_index as u32);

        let mut indent_level = 0;
        let mut curr = node.parent;
        while curr != NO_INDEX {
            indent_level += 1;
            curr = self.snapshot.nodes[curr as usize].parent;
        }

        Some(RowHierarchy {
            indent_level,
            has_children,
            is_expanded,
        })
    }

    fn is_tree(&self) -> bool {
        true
    }

    // Resolve parent global index
    fn row_parent(&self, row_index: usize) -> Option<usize> {
        let parent = self.snapshot.nodes[row_index].parent;
        if parent == NO_INDEX {
            None
        } else {
            Some(parent as usize)
        }
    }

    // Resolve immediate directory child indices
    fn row_children(&self, row_index: usize) -> Vec<usize> {
        let node = &self.snapshot.nodes[row_index];
        let mut children = Vec::new();
        let mut curr = node.first_child;
        while curr != NO_INDEX {
            children.push(curr as usize);
            curr = self.snapshot.nodes[curr as usize].next_sibling;
        }

        // Sort initial list by size descending (matching classic Windirstat visual default)
        children.sort_by(|&a, &b| {
            self.snapshot.nodes[b]
                .size
                .cmp(&self.snapshot.nodes[a].size)
        });

        children
    }

    // Match string names against active filters
    fn row_matches(
        &self,
        _state: &TableState,
        row_index: usize,
        filters: &[(usize, Filter)],
        highlight: Option<u8>,
    ) -> bool {
        let node = &self.snapshot.nodes[row_index];
        let name = self.snapshot.string_pool.get(node.name_id).unwrap_or("");

        for &(col_idx, ref filter) in filters {
            let cell_text = match col_idx {
                0 => {
                    let cleaned_name = if node.parent_opt().is_none() {
                        crate::arena::clean_unc_path(name)
                    } else {
                        std::borrow::Cow::Borrowed(name)
                    };
                    cleaned_name.into_owned()
                }
                1 => {
                    // Percentage
                    let parent_idx = node.parent;
                    let parent_size = if parent_idx == crate::arena::NO_INDEX {
                        node.size.max(1)
                    } else {
                        self.snapshot.nodes[parent_idx as usize].size.max(1)
                    };
                    #[allow(clippy::cast_precision_loss)]
                    let pct = (node.size as f32 / parent_size as f32).clamp(0.0, 1.0);
                    format!("{:.1}%", pct * 100.0)
                }
                2 => {
                    // Size (e.g. "1.2 GB" or "4.5 MB")
                    prettier_bytes::ByteFormatter::new()
                        .format(node.size)
                        .to_string()
                }
                3 => {
                    // Items count
                    if node.is_directory() {
                        let files_count = node.file_count();
                        let subdirs_count = *self.snapshot.dir_counts.get(row_index).unwrap_or(&0);
                        format!("{}", files_count + subdirs_count)
                    } else {
                        "-".to_string()
                    }
                }
                4 => {
                    // Files count
                    if node.is_directory() {
                        format!("{}", node.file_count())
                    } else {
                        "-".to_string()
                    }
                }
                5 => {
                    // Subdirectories count
                    if node.is_directory() {
                        let subdirs_count = *self.snapshot.dir_counts.get(row_index).unwrap_or(&0);
                        format!("{subdirs_count}")
                    } else {
                        "-".to_string()
                    }
                }
                6 => {
                    // Created date string
                    if node.has_no_permission() {
                        t!("no-permission").into_owned()
                    } else {
                        crate::time_utils::format_epoch(node.created_timestamp, &self.time_format)
                    }
                }
                7 => {
                    // Last Modified date string
                    if node.has_no_permission() {
                        t!("no-permission").into_owned()
                    } else {
                        crate::time_utils::format_epoch(node.modified_timestamp, &self.time_format)
                    }
                }
                _ => String::new(),
            };

            if !filter.matches(&cell_text, highlight) {
                return false;
            }
        }
        true
    }

    fn sort_active_rows(
        &self,
        active_rows: &mut Vec<usize>,
        col_index: usize,
        ascending: bool,
    ) -> Result<(), TableError> {
        active_rows.sort_by(|&a, &b| {
            let cmp = compare_nodes_by_column(self.snapshot, col_index, a, b);
            if ascending { cmp } else { cmp.reverse() }
        });

        Ok(())
    }
}

impl GuiApp {
    /// Closes every folder but the scan's own.
    pub(crate) fn collapse_all(&mut self) {
        self.table_state.collapse_all();
        self.root_closed = false;
    }

    /// Brings the explorer's rows up to date with the filter and the expanded folders.
    pub(crate) fn update_explorer_rows(&mut self, snapshot: &FileArenaSnapshot) {
        use egui_table_kit::filter::search::SearchOptions;

        // With nothing open the root opens, as after a scan, unless it was closed by hand
        if self.table_state.expanded_rows.contains(0) {
            self.root_closed = false;
        } else if self.table_state.expanded_rows.is_empty() && !self.root_closed {
            self.table_state.expanded_rows.insert(0);
        }

        // The filter above the explorer is the name column's
        if self.table_state.columns.len() < 8 {
            self.table_state
                .columns
                .resize_with(8, egui_table_kit::header::ColumnState::default);
            // A folder's entries come sorted by size, the largest first
            self.table_state.columns[2].sort_up = Some(false);
        }
        let mut options = SearchOptions::empty();
        options.set(SearchOptions::CASE_INSENSITIVE, !self.filter_case_sensitive);
        options.set(SearchOptions::REGEX, self.filter_regex);
        let search = &mut self.table_state.columns[0].response.filtering.search;
        if search.text() != self.search_query || search.options() != options {
            search.set_options(options);
            if self.search_query.is_empty() {
                search.clear();
            } else {
                search.set_text(self.search_query.clone());
                search.open();
            }
            self.table_state.filter_cache_dirty = true;
        }

        // Neither filtering nor flattening is free with a million rows, so only on a change
        let provider = TableProviderWrapper::new(snapshot, self.time_format.clone());
        if self.table_state.filter_cache_dirty {
            let _ = self.table_state.refresh_view(&provider);
        } else if self.table_state.expanded_rows != self.shown_expansion {
            let _ = self.table_state.flatten_tree(&provider);
        } else {
            return;
        }
        self.shown_expansion
            .clone_from(&self.table_state.expanded_rows);
    }

    pub fn render_tree_node_row(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
        node_idx: u32,
        indent_level: usize,
    ) {
        let is_duplicate =
            self.highlight_duplicates && self.selected_duplicates.contains(&node_idx);

        let node = &snapshot.nodes[node_idx as usize];
        let name = snapshot.string_pool.get(node.name_id).unwrap_or("unknown");

        let is_expanded = self.table_state.expanded_rows.contains(node_idx);
        let has_children = node.is_directory() && node.first_child != NO_INDEX;
        let is_selected = self.table_state.selected_rows.contains(node_idx);
        let docker_badge = self.docker_badge_context();

        // The exact rect of the expand/collapse arrow, captured during row layout
        // so the row hitbox below can carve out just the arrow (egui gives the
        // click to the last-registered overlapping widget, so overlap is fatal).
        let mut arrow_rect = None;

        // Reserve the row background's paint slot before laying out the row, so the
        // selection/hover fill (only known after layout) lands beneath the contents.
        // The Light and High Contrast fills are opaque and would otherwise hide them.
        let bg_idx = ui.painter().add(egui::Shape::Noop);

        let horizontal_res = ui.horizontal(|ui| {
            // Indent padding
            #[allow(clippy::cast_precision_loss)]
            ui.add_space(indent_level as f32 * INDENT);

            // Icon & Expand Arrow
            let full_path = snapshot.get_full_path(node_idx);
            let (icon_text, badge_tooltip) = node_badge(node, docker_badge.as_deref(), &full_path);

            ui.scope(|ui| {
                ui.spacing_mut().interact_size.x = 0.0;
                ui.spacing_mut().item_spacing.x = 4.0;

                if has_children {
                    let arrow = if is_expanded { "⏷" } else { "⏵" };

                    // Allocate an exact interactive rectangle
                    let (rect, response) = ui.allocate_exact_size(ARROW_SIZE, egui::Sense::click());
                    arrow_rect = Some(rect);

                    // Resolve responsive colors based on interaction states
                    let arrow_color = if response.hovered() {
                        if is_expanded {
                            ui.visuals().warn_fg_color.linear_multiply(0.9)
                        } else {
                            ui.visuals().widgets.hovered.text_color()
                        }
                    } else if is_expanded {
                        ui.visuals().widgets.active.text_color()
                    } else {
                        ui.visuals()
                            .widgets
                            .inactive
                            .text_color()
                            .linear_multiply(0.5)
                    };

                    // Draw the glyph centered inside the allocated rectangle
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        arrow,
                        egui::FontId::proportional(11.0),
                        arrow_color,
                    );

                    if response.clicked() {
                        if is_expanded {
                            self.table_state.expanded_rows.remove(node_idx);
                        } else {
                            self.table_state.expanded_rows.insert(node_idx);
                        }
                    }
                } else {
                    // The arrow's room, so that files are in line with the folders beside them
                    ui.allocate_exact_size(ARROW_SIZE, egui::Sense::hover());
                }
            });

            let icon_label = ui.label(icon_text);
            if let Some(tooltip) = badge_tooltip {
                icon_label.on_hover_text(tooltip);
            }

            // Node Name / Label with automatic left-aligned truncation
            let cleaned_name = if node.parent_opt().is_none() {
                crate::arena::clean_unc_path(name)
            } else {
                std::borrow::Cow::Borrowed(name)
            };
            let mut rich_name = egui::RichText::new(&*cleaned_name);
            if self.monospace_paths {
                rich_name = rich_name.monospace();
            }
            if is_selected {
                rich_name = rich_name
                    .strong()
                    .color(ui.visuals().selection.stroke.color);
            } else if is_duplicate {
                rich_name = rich_name.color(crate::colors::get_light_red());
            }

            // The name takes what the size at the right leaves. Far down the tree there isn't room
            // for both, and the size gives way rather than cover the name.
            let size = prettier_bytes::ByteFormatter::new()
                .format(node.size)
                .to_string();
            let room = ui.available_width();
            let sized = room >= 78.0 + 50.0;
            let name_width = if sized { room - 78.0 } else { room.max(20.0) };

            ui.allocate_ui(egui::vec2(name_width, ui.spacing().interact_size.y), |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                let name = ui.label(rich_name);
                if !sized {
                    name.on_hover_text(format!("{cleaned_name}\n{size}"));
                }
            });

            if sized {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Off the end of the row's fill
                    ui.add_space(6.0);
                    ui.label(size);
                });
            }
        });

        // Get the bounding box of the whole row
        let rect = horizontal_res.response.rect;

        // Carve out only the expand arrow's hit zone from the row hitbox; the
        // indent strip left of it gets its own interact zone so clicks there
        // still select the row. Rows without children have a disabled
        // placeholder arrow, so no carve-out is needed.
        let (main_rect, strip_rect) = arrow_rect.map_or((rect, None), |arrow_rect| {
            let strip = (arrow_rect.min.x > rect.min.x).then(|| {
                egui::Rect::from_min_max(rect.min, egui::pos2(arrow_rect.min.x, rect.max.y))
            });
            let main = egui::Rect::from_min_max(
                egui::pos2((arrow_rect.max.x + 4.0).min(rect.max.x), rect.min.y),
                rect.max,
            );
            (main, strip)
        });

        let row_id = ui.scope_id().with(("tree_row", node_idx));
        let response = ui.interact(main_rect, row_id, egui::Sense::click());
        let strip_response = strip_rect
            .map(|strip| ui.interact(strip, row_id.with("indent_strip"), egui::Sense::click()));

        let hovered =
            response.hovered() || strip_response.as_ref().is_some_and(egui::Response::hovered);
        let clicked =
            response.clicked() || strip_response.as_ref().is_some_and(egui::Response::clicked);
        let secondary_clicked = response.secondary_clicked()
            || strip_response
                .as_ref()
                .is_some_and(egui::Response::secondary_clicked);

        if is_selected {
            let fill_color = match get_current_theme() {
                AppTheme::HighContrast => egui::Color32::from_rgb(80, 80, 0),
                AppTheme::Light | AppTheme::Dark => ui.visuals().selection.bg_fill,
            };
            ui.painter()
                .set(bg_idx, egui::Shape::rect_filled(rect, 4.0, fill_color));
        } else if hovered {
            ui.painter().set(
                bg_idx,
                egui::Shape::rect_filled(rect, 4.0, theme::get_row_hover()),
            );
        }

        let double_clicked = response.double_clicked()
            || strip_response
                .as_ref()
                .is_some_and(egui::Response::double_clicked);

        // Handle double-click, selection on Left-Click or Right-Click
        if double_clicked {
            if node.is_directory() {
                if is_expanded {
                    self.table_state.expanded_rows.remove(node_idx);
                } else {
                    self.table_state.expanded_rows.insert(node_idx);
                }
            } else {
                #[cfg(not(target_family = "wasm"))]
                {
                    let full_path = snapshot.get_full_path(node_idx);
                    let _ = crate::gui::reveal::open_file(std::path::Path::new(&full_path));
                }
            }
        } else if clicked {
            let modifiers = ui.input(|i| i.modifiers);
            self.table_state
                .handle_row_selection(modifiers, node_idx as usize);
        } else if secondary_clicked && !self.table_state.selected_rows.contains(node_idx) {
            self.table_state.selected_rows.clear();
            self.table_state.selected_rows.insert(node_idx);
            self.focus_node_idx = Some(node_idx);
        }

        // Render the context menu on Right-Click
        response.context_menu(|ui| {
            self.draw_context_menu_contents(ui, snapshot);
        });

        // Draw vertical indentation guidelines to visually track nested guidelines
        let painter = ui.painter();
        let stroke = egui::Stroke::new(1.0f32, theme::get_indent_guideline());
        for i in 0..indent_level {
            #[allow(clippy::cast_precision_loss)]
            let x = (i as f32).mul_add(INDENT, rect.min.x) + ARROW_SIZE.x / 2.0;

            // Draw a dashed vertical line
            let dash_length = 2.0;
            let gap_length = 2.0;
            let step = dash_length + gap_length;
            let total_height = rect.max.y - rect.min.y;
            if total_height > 0.0 {
                let num_steps = (total_height / step).ceil() as usize;
                for step_idx in 0..num_steps {
                    #[allow(clippy::cast_precision_loss)]
                    let segment_y = (step_idx as f32).mul_add(step, rect.min.y);

                    let next_y = (segment_y + dash_length).min(rect.max.y);
                    painter.line_segment([egui::pos2(x, segment_y), egui::pos2(x, next_y)], stroke);
                }
            }
        }
    }

    /// Selects `node_idx` in the primary explorer table, expands its ancestor
    /// chain so the flattened tree actually contains the row, and scrolls it
    /// into view. Deliberately does NOT touch `vis_mode` — used by the
    /// cleanup tab's click-to-jump location links, where the explorer panel
    /// stays visible alongside the tab.
    pub(crate) fn reveal_node_in_explorer(&mut self, snapshot: &FileArenaSnapshot, node_idx: u32) {
        if (node_idx as usize) >= snapshot.nodes.len() {
            return;
        }
        let mut curr = snapshot.nodes[node_idx as usize].parent_opt();
        while let Some(ancestor) = curr {
            self.table_state.expanded_rows.insert(ancestor);
            curr = snapshot
                .nodes
                .get(ancestor as usize)
                .and_then(crate::arena::FileNode::parent_opt);
        }
        self.table_state.selected_rows.clear();
        self.table_state.selected_rows.insert(node_idx);
        self.focus_node_idx = Some(node_idx);
        self.scroll_to_selected = true;
    }

    pub fn render_hierarchical_table(&mut self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        use egui_table_kit::filter::search::SearchOptions;

        if snapshot.nodes.is_empty() {
            self.render_start_screen(ui);
            return;
        }

        self.update_explorer_rows(snapshot);
        let root_was_open = self.table_state.expanded_rows.contains(0);

        // Selectable text takes the clicks that are meant for its row
        ui.style_mut().interaction.selectable_labels = false;

        let row_height = 28.0;
        // Dates fit whatever their format, at 13 digits a side
        let sample = crate::time_utils::format_epoch(1_999_999_999, &self.time_format);
        let date_width = (super::text_width(ui, &sample) + 24.0).clamp(100.0, 300.0);

        let provider = TableProviderWrapper::new(snapshot, self.time_format.clone());

        let mut columns = vec![
            // The name takes the width the other columns leave, as panels open and close
            egui_table_kit::layout::Column::new(320.0)
                .range(180.0..=f32::INFINITY)
                .resizable(true)
                .remainder(true)
                .shrinks(true),
            egui_table_kit::layout::Column::new(148.0)
                .range(80.0..=400.0)
                .resizable(true),
            egui_table_kit::layout::Column::new(92.0)
                .range(60.0..=200.0)
                .resizable(true),
            egui_table_kit::layout::Column::new(88.0)
                .range(40.0..=150.0)
                .resizable(true),
            egui_table_kit::layout::Column::new(88.0)
                .range(40.0..=150.0)
                .resizable(true),
            egui_table_kit::layout::Column::new(88.0)
                .range(40.0..=150.0)
                .resizable(true),
            egui_table_kit::layout::Column::new(date_width)
                .range(100.0..=300.0)
                .resizable(true),
            egui_table_kit::layout::Column::new(date_width)
                .range(100.0..=300.0)
                .resizable(true),
        ];

        super::fit_headers(ui, &provider, &mut columns);

        let mut table = egui_table_kit::layout::Table::new()
            .id_salt(super::table_id("hierarchical_file_table"))
            // Without a limit it makes room for ten rows, whatever the pane's height
            .max_height(ui.available_height())
            .num_rows(self.table_state.active_rows.len() as u64)
            .columns(columns)
            .auto_size_mode(egui_table_kit::layout::AutoSizeMode::OnParentResize)
            .headers([egui_table_kit::layout::HeaderRow::new(row_height)]); // Aligned header row to 28.0

        if self.scroll_to_selected {
            if let Some(selected_idx) = self.selected_node_idx()
                && let Some(row_index) =
                    self.table_state.active_rows.position(selected_idx as usize)
            {
                table = table.scroll_to_row(row_index as u64, Some(egui::Align::Center));
            }
            self.scroll_to_selected = false;
        }

        // After a resort, bring the top-most selected row (in the new ordering)
        // back into view; active_rows were just rebuilt by flatten_tree above.
        if self.scroll_to_top_selected {
            if let Some(row_index) = self
                .table_state
                .active_rows
                .iter()
                .position(|node_idx| self.table_state.selected_rows.contains(node_idx as u32))
            {
                table = table.scroll_to_row(row_index as u64, Some(egui::Align::Center));
            }
            self.scroll_to_top_selected = false;
        }

        // Capture the sort state before the headers are shown so a resort can
        // be detected once process_responses has applied it below.
        let sort_state_before = self.table_state.get_sort_state();

        let snapshot_nodes = Arc::clone(&snapshot.nodes);
        let snapshot_string_pool = Arc::clone(&snapshot.string_pool);
        let active_rows = self.table_state.active_rows.clone();
        let selected_rows = self.table_state.selected_rows.clone();
        let highlight_duplicates = self.highlight_duplicates;
        let selected_duplicates = self.selected_duplicates.clone();
        let monospace_paths = self.monospace_paths;
        let current_theme = get_current_theme();
        let docker_badge = self.docker_badge_context();

        let active_rows_count = active_rows.len();

        let custom_cell_ui = Box::new(
            move |ui: &mut egui::Ui,
                  cell_info: &egui_table_kit::layout::CellInfo,
                  row_data: &dyn egui_table_kit::operations::Row,
                  text_color: egui::Color32| {
                if cell_info.col_nr == 0 {
                    let row_idx = active_rows.get(cell_info.row_nr as usize)?;
                    let node = &snapshot_nodes[row_idx];
                    let name = snapshot_string_pool.get(node.name_id).unwrap_or("unknown");

                    let is_duplicate =
                        highlight_duplicates && selected_duplicates.contains(&(row_idx as u32));
                    let is_selected = selected_rows.contains(row_idx as u32);

                    let (icon_text, badge_tooltip) = node_badge(
                        node,
                        docker_badge.as_deref(),
                        &arena_node_full_path(
                            &snapshot_nodes,
                            &snapshot_string_pool,
                            row_idx as u32,
                        ),
                    );

                    // The root's name is its whole path, which the header has already
                    let is_root = node.parent_opt().is_none();
                    let cleaned_name = if is_root {
                        crate::arena::clean_unc_path(name)
                    } else {
                        std::borrow::Cow::Borrowed(name)
                    };
                    let shown_name = if is_root {
                        super::chrome::last_part(&cleaned_name)
                    } else {
                        &cleaned_name
                    };
                    let mut rich_name = egui::RichText::new(shown_name);
                    if monospace_paths {
                        rich_name = rich_name.monospace();
                    } else if is_root || is_selected {
                        rich_name = rich_name.font(super::fonts::semibold(13.0));
                    }
                    if is_selected {
                        rich_name = rich_name.color(text_color);
                    } else if is_duplicate {
                        rich_name = rich_name.color(theme::get_light_red());
                    } else if node.is_dataless() {
                        rich_name = rich_name.color(ui.visuals().weak_text_color());
                    }

                    let response = ui
                        .horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let icon_label = ui.label(icon_text);
                            if let Some(tooltip) = badge_tooltip {
                                icon_label.on_hover_text(tooltip);
                            }
                            let name_width = ui.available_width().max(50.0);
                            ui.allocate_ui(
                                egui::vec2(name_width, ui.spacing().interact_size.y),
                                |ui| {
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                                    let label = ui.label(rich_name);
                                    if is_root {
                                        label.on_hover_text(&*cleaned_name);
                                    }
                                },
                            );
                        })
                        .response;

                    return Some(response);
                }

                if cell_info.col_nr == 1 {
                    let row_idx = active_rows.get(cell_info.row_nr as usize)?;
                    let node = &snapshot_nodes[row_idx];

                    let parent_idx = node.parent;
                    let parent_size = if parent_idx == crate::arena::NO_INDEX {
                        node.size.max(1)
                    } else {
                        snapshot_nodes[parent_idx as usize].size.max(1)
                    };
                    #[allow(clippy::cast_precision_loss)]
                    let pct = (node.size as f32 / parent_size as f32).clamp(0.0, 1.0);

                    // Get the actual full cell rect directly from the cell's Ui
                    let cell_rect = ui.max_rect();

                    // The figure on the right, the bar in what's left of it
                    let figure_width = 56.0;
                    let is_selected = selected_rows.contains(row_idx as u32);
                    let mut bar_rect = cell_rect;
                    bar_rect.max.x = (cell_rect.max.x - figure_width).max(cell_rect.min.x);
                    let bar_height = 6.0;
                    bar_rect.min.y = (cell_rect.center().y - bar_height / 2.0).round();
                    bar_rect.max.y = bar_rect.min.y + bar_height;
                    let rounding = bar_height / 2.0;

                    if current_theme == AppTheme::HighContrast {
                        ui.painter().rect(
                            bar_rect,
                            rounding,
                            egui::Color32::from_rgb(45, 45, 45),
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(235, 235, 235)),
                            egui::StrokeKind::Outside,
                        );
                    } else {
                        ui.painter().rect_filled(
                            bar_rect,
                            rounding,
                            ui.visuals().widgets.inactive.bg_fill,
                        );
                    }

                    if pct > 0.0 {
                        let color = if is_selected {
                            theme::get_accent()
                        } else if node.is_directory() {
                            theme::get_folder_bar()
                        } else {
                            let name = snapshot_string_pool.get(node.name_id).unwrap_or("unknown");
                            let ext = std::path::Path::new(name)
                                .extension()
                                .map_or_else(String::new, |s| {
                                    s.to_string_lossy().to_ascii_lowercase()
                                });
                            theme::get_color_for_extension(&ext)
                        };
                        let mut filled = bar_rect;
                        filled.max.x = bar_rect.width().mul_add(pct, bar_rect.min.x);
                        // At least a sliver, so that a small share isn't an empty bar
                        filled.max.x = filled.max.x.max(bar_rect.min.x + 2.0).min(bar_rect.max.x);
                        ui.painter().rect_filled(filled, rounding, color);
                    }

                    ui.painter().text(
                        cell_rect.right_center(),
                        egui::Align2::RIGHT_CENTER,
                        format!("{:.1}%", pct * 100.0),
                        egui::TextStyle::Body.resolve(ui.style()),
                        text_color,
                    );

                    // Allocate the rect to let egui know we used the area and support hover tooltips
                    let response = ui.allocate_rect(cell_rect, egui::Sense::hover());

                    return Some(response);
                }

                if cell_info.col_nr >= 2
                    && let Some((val, _)) = row_data.cell(cell_info.col_nr)
                {
                    let is_selected = active_rows
                        .get(cell_info.row_nr as usize)
                        .is_some_and(|row| selected_rows.contains(row as u32));
                    // Sizes lead; dates and "nothing to count" step back
                    let color = if cell_info.col_nr == 2 {
                        ui.visuals().strong_text_color()
                    } else if !is_selected && (cell_info.col_nr >= 6 || val.as_ref() == "-") {
                        ui.visuals().weak_text_color()
                    } else {
                        text_color
                    };
                    // Separators are for reading only: copied and filtered cells keep plain digits
                    let text = match val.parse::<u64>() {
                        Ok(count) if (3..=5).contains(&cell_info.col_nr) => {
                            format_with_commas(count)
                        }
                        _ => val.to_string(),
                    };
                    let mut text = egui::RichText::new(text);
                    if cell_info.col_nr == 2 {
                        text = text.font(super::fonts::semibold(13.0));
                    }
                    let response = ui
                        .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(text.color(color))
                                    .selectable(false)
                                    .wrap_mode(egui::TextWrapMode::Truncate),
                            );
                        })
                        .response;

                    return Some(response);
                }

                None
            },
        );

        let org_colors = &[];
        let user_colors = &mut [];
        let mut collected_responses = Vec::new();
        let mut halt_error = None;
        let mut item_clicked = None;
        let mut secondary_clicked = None;

        let mut delegate = egui_table_kit::delegate::TableKitDelegate::new(
            &provider,
            &mut self.table_state,
            org_colors,
            user_colors,
            &mut collected_responses,
            &mut halt_error,
            Some(custom_cell_ui),
            &mut item_clicked,
            &mut secondary_clicked,
        );

        delegate.header_menu_anchor = egui_table_kit::header::HeaderMenuAnchor::Cursor;
        let high_contrast = current_theme == AppTheme::HighContrast;
        delegate.striped = high_contrast;
        delegate.striping_color = Some(egui::Color32::from_rgb(30, 30, 30));
        delegate.header_bg_color = Some(theme::get_table_header());
        delegate.header_text_color = Some(theme::get_ink_weak());
        // The selected row's edge and fill mark it already. The outline stays on the row last
        // clicked, wherever the selection has gone since (from the treemap, say).
        delegate.focus_outline = high_contrast;
        delegate.hover_color = Some(theme::get_row_hover());
        delegate.selected_edge = Some(egui::Stroke::new(3.0, theme::get_accent()));

        // The lines between columns only show under the pointer, where they can be dragged; high
        // contrast has them all.
        theme::hide_column_lines(ui);
        if high_contrast {
            ui.visuals_mut().widgets.noninteractive.bg_stroke.color =
                egui::Color32::from_rgb(180, 180, 180);
        }

        delegate.row_height = row_height;

        #[allow(clippy::pedantic)]
        let total_height = (active_rows_count + 1) as f32 * delegate.row_height;
        let table_height = total_height.min(ui.available_height());

        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), table_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let header = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(ui.available_width(), row_height),
                );
                table.show(ui, &mut delegate);
                ui.painter().hline(
                    header.x_range(),
                    header.bottom(),
                    egui::Stroke::new(1.0, theme::get_stroke_border()),
                );
            },
        );

        drop(delegate);

        // Under the header, which stays: its own filters may be what hides everything
        if active_rows_count == 0 && !self.search_query.is_empty() {
            ui.centered_and_justified(|ui| ui.weak(self.no_matches_text()));
        }

        if let Some(row_idx) = item_clicked {
            self.focus_node_idx = Some(row_idx as u32);
        }

        let mut show_menu = false;
        let mut menu_pos = egui::Pos2::ZERO;
        if let Some(row_idx) = secondary_clicked {
            if !self.table_state.selected_rows.contains(row_idx as u32) {
                self.table_state.selected_rows.clear();
                self.table_state.selected_rows.insert(row_idx as u32);
                self.focus_node_idx = Some(row_idx as u32);
            }
            if let Some(pos) = ui.ctx().pointer_latest_pos() {
                menu_pos = pos;
                show_menu = true;
            }
        }

        let popup_id = ui.make_persistent_id("row_context_menu");
        if show_menu {
            ui.data_mut(|d| d.insert_temp(popup_id.with("pos"), menu_pos));
            egui::Popup::toggle_id(ui.ctx(), popup_id);
        }

        let saved_pos = ui.data(|d| d.get_temp::<egui::Pos2>(popup_id.with("pos")));
        if let Some(pos) = saved_pos {
            let anchor_rect = egui::Rect::from_center_size(pos, egui::Vec2::splat(1.0));
            let dummy_response = ui.interact(
                anchor_rect,
                popup_id.with("dummy_anchor"),
                egui::Sense::hover(),
            );

            egui::Popup::menu(&dummy_response)
                .id(popup_id)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    self.draw_context_menu_contents(ui, snapshot);
                });
        }

        let popup_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
        if !popup_open {
            ui.data_mut(|d| {
                d.remove::<egui::Pos2>(popup_id.with("pos"));
            });
        }

        self.root_closed |= root_was_open && !self.table_state.expanded_rows.contains(0);

        let was_dirty = self.table_state.filter_cache_dirty;
        let _ = self
            .table_state
            .process_responses(&provider, collected_responses);
        if was_dirty && !self.table_state.filter_cache_dirty {
            // That laid the rows out anew
            self.shown_expansion
                .clone_from(&self.table_state.expanded_rows);
        }

        // A resort reorders rows out from under the current scroll offset, which can
        // leave the selection far off-screen. Trigger a scroll to the top-most selected
        // row next frame, once flatten_tree has rebuilt active_rows in the new order.
        if self.table_state.get_sort_state() != sort_state_before
            && !self.table_state.selected_rows.is_empty()
        {
            self.scroll_to_top_selected = true;
        }

        // The column's own menu can change the filter too
        let search = &self.table_state.columns[0].response.filtering.search;
        if search.text() != self.search_query {
            self.search_query = search.text().to_owned();
        }
        let options = search.options();
        self.filter_case_sensitive = !options.contains(SearchOptions::CASE_INSENSITIVE);
        self.filter_regex = options.contains(SearchOptions::REGEX);
    }

    pub fn render_multi_file_detail_list(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
    ) {
        let count = self.table_state.selected_rows.len();

        let selected_set: std::collections::HashSet<u32> =
            self.table_state.selected_rows.iter().collect();
        let roots = crate::stats::treemap::get_selection_roots(&snapshot.nodes, &selected_set);

        let mut total_size = 0u64;
        for &root_idx in &roots {
            if (root_idx as usize) < snapshot.nodes.len() {
                total_size += snapshot.nodes[root_idx as usize].size;
            }
        }

        let mut files = 0u64;
        let mut directories = 0u64;
        let mut stack = Vec::new();
        for &root_idx in &roots {
            stack.push(root_idx);
        }

        while let Some(idx) = stack.pop() {
            if (idx as usize) < snapshot.nodes.len() {
                let node = &snapshot.nodes[idx as usize];
                if node.is_directory() {
                    directories += 1;
                    let mut curr = node.first_child;
                    while curr != crate::arena::NO_INDEX {
                        stack.push(curr);
                        curr = snapshot.nodes[curr as usize].next_sibling;
                    }
                } else {
                    files += 1;
                }
            }
        }

        let title = t!("explorer-selected-items-count", { "count" => count });
        ui.vertical(|ui| {
            if details_header(ui, "☑", None, &title, &title) {
                self.table_state.selected_rows.clear();
                self.focus_node_idx = None;
            }

            ui.vertical(|ui| {
                ui.set_max_width(ui.available_width() - 8.0);
                details_size(ui, total_size, snapshot.nodes[0].size);
                for (name, count) in [
                    (t!("explorer-grid-files"), files),
                    (t!("explorer-grid-subdirs"), directories),
                ] {
                    details_field(ui, &name, &format_with_commas(count));
                }
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                ui.strong(t!("explorer-actions-title"));
                ui.add_space(4.0);

                // Filesystem-mutating operations are native-only
                if crate::IS_NATIVE || !crate::HIDE_NA_UI {
                    let res = ui
                        .add_enabled_ui(crate::IS_NATIVE, |ui| {
                            ui.weak(t!("explorer-actions-operations"));
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                let is_scanning =
                                    self.shared_state.is_scanning.load(Ordering::SeqCst);
                                let is_dir_selected = directories > 0 && !is_scanning;

                                let refresh_btn = draw_action_button(
                                    ui,
                                    &t!("explorer-action-refresh-directory"),
                                    egui::Color32::from_rgb(34, 197, 94), // Green
                                    is_dir_selected,
                                )
                                .on_hover_text(t!("explorer-action-refresh-hover"));
                                if refresh_btn.clicked() {
                                    let dirs: Vec<u32> = self
                                        .table_state
                                        .selected_rows
                                        .iter()
                                        .filter(|&idx| {
                                            (idx as usize) < snapshot.nodes.len()
                                                && snapshot.nodes[idx as usize].is_directory()
                                        })
                                        .collect();
                                    self.refresh_directory_subtrees(&dirs);
                                }
                                ui.add_space(4.0);

                                let trash_btn = draw_action_button(
                                    ui,
                                    &t!("explorer-action-move-trash"),
                                    egui::Color32::from_rgb(234, 179, 8), // Yellow/Orange
                                    !is_scanning,
                                );
                                if trash_btn.clicked() {
                                    self.delete_node_indices =
                                        self.table_state.selected_rows.iter().collect();
                                    if self.trash_confirmation {
                                        self.active_modal = Some(ActiveModal::Trash);
                                        self.delete_confirm_checked = false;
                                        self.remember_confirmation = false;
                                    } else {
                                        self.execute_deletion(
                                            &self.delete_node_indices.clone(),
                                            true,
                                            ui.ctx(),
                                        );
                                        self.delete_node_indices.clear();
                                    }
                                }
                                ui.add_space(4.0);

                                let delete_btn = draw_action_button(
                                    ui,
                                    &format!("🗑 {}", t!("op-permanently-delete")),
                                    egui::Color32::from_rgb(239, 68, 68), // Red
                                    !is_scanning,
                                );
                                if delete_btn.clicked() {
                                    self.delete_node_indices =
                                        self.table_state.selected_rows.iter().collect();
                                    if self.deletion_confirmation {
                                        self.active_modal = Some(ActiveModal::Delete);
                                        self.delete_confirm_checked = false;
                                        self.remember_confirmation = false;
                                    } else {
                                        self.execute_deletion(
                                            &self.delete_node_indices.clone(),
                                            false,
                                            ui.ctx(),
                                        );
                                        self.delete_node_indices.clear();
                                    }
                                }
                            });
                        })
                        .response;
                    if !crate::IS_NATIVE {
                        res.on_disabled_hover_text(t!("web-not-available"));
                    }
                }
            });
        });
    }

    pub fn render_file_detail_list(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
        node_idx: u32,
    ) {
        if node_idx as usize >= snapshot.nodes.len() {
            return;
        }
        let node = &snapshot.nodes[node_idx as usize];
        let name = snapshot.string_pool.get(node.name_id).unwrap_or("unknown");
        let is_dir = node.is_directory();
        let is_sym = node.is_symlink();

        let cleaned_name = if node.parent_opt().is_none() {
            crate::arena::clean_unc_path(name)
        } else {
            std::borrow::Cow::Borrowed(name)
        };

        ui.vertical(|ui| {
            // The name, and the button that closes the panel
            let docker_badge = self.docker_badge_context();
            let full_path = snapshot.get_full_path(node_idx);
            let (icon, badge_tooltip) = node_badge(node, docker_badge.as_deref(), &full_path);
            let title = if node.parent_opt().is_none() {
                super::chrome::last_part(&cleaned_name)
            } else {
                &cleaned_name
            };
            if details_header(ui, icon, badge_tooltip, title, &cleaned_name) {
                self.table_state.selected_rows.clear();
                self.focus_node_idx = None;
            }

            egui::ScrollArea::vertical().show(ui, |ui| {
                // Room for the scroll bar
                ui.set_max_width(ui.available_width() - 8.0);
                ui.vertical(|ui| {
                    let whole = snapshot.nodes[0].size;
                    details_size(ui, node.size, whole);

                    let files_count = if is_dir { node.file_count() } else { 0 };
                    let subdirs_count = if is_dir {
                        *snapshot.dir_counts.get(node_idx as usize).unwrap_or(&0)
                    } else {
                        0
                    };
                    let items_count = files_count + subdirs_count;

                    let type_str = if node.has_no_permission() {
                        t!("badge-permission-denied")
                    } else if node.is_dataless() {
                        t!("badge-dataless-cloud")
                    } else if is_sym {
                        t!("type-symlink")
                    } else if node.is_special() {
                        t!("badge-special-file")
                    } else if is_dir {
                        t!("type-directory")
                    } else {
                        t!("type-file")
                    };

                    let field = |ui: &mut egui::Ui, name: &str, value: &str| {
                        details_field(ui, name, value);
                    };
                    // A plain folder's icon says what it is
                    if !is_dir || node.has_no_permission() || is_sym {
                        field(ui, &t!("explorer-grid-type"), &type_str);
                    }
                    if let Some(other) = node.other_size() {
                        let name = match node.size_metric() {
                            crate::arena::SizeMetric::OnDisk => t!("size-logical"),
                            crate::arena::SizeMetric::Logical => t!("size-on-disk"),
                        };
                        let size = prettier_bytes::ByteFormatter::new().format(other);
                        field(ui, &name, &size.to_string());
                    }
                    if is_dir {
                        for (name, count) in [
                            (t!("explorer-grid-items"), items_count),
                            (t!("explorer-grid-files"), files_count),
                            (t!("explorer-grid-subdirs"), subdirs_count),
                        ] {
                            field(ui, &name, &format_with_commas(u64::from(count)));
                        }
                    }
                    let modified =
                        crate::time_utils::format_epoch(node.modified_timestamp, &self.time_format);
                    field(ui, &t!("explorer-hdr-modified"), &modified);

                    // Unix-only details (User, Group, Permissions)
                    #[cfg(unix)]
                    {
                        // Retrieve or populate cache
                        let needs_update = self
                            .unix_metadata_cache
                            .as_ref()
                            .is_none_or(|(cached_idx, _, _, _)| *cached_idx != node_idx);

                        if needs_update {
                            let full_path = snapshot.get_full_path(node_idx);
                            if let Some((user, group, perm)) = get_unix_metadata(&full_path) {
                                self.unix_metadata_cache = Some((node_idx, user, group, perm));
                            } else {
                                self.unix_metadata_cache = None;
                            }
                        }

                        if let Some((_, user, group, permissions)) = &self.unix_metadata_cache {
                            field(ui, &t!("explorer-grid-user"), user);
                            field(ui, &t!("explorer-grid-group"), group);
                            field(ui, &t!("explorer-grid-permissions"), permissions);
                        }
                    }

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);

                    // Actions
                    ui.strong(t!("explorer-actions-title"));
                    ui.add_space(4.0);

                    // Full Path display and copy
                    ui.weak(t!("explorer-grid-path"));
                    let full_path = snapshot.get_full_path(node_idx);
                    let cleaned_path = crate::arena::clean_unc_path(&full_path);
                    ui.horizontal(|ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        ui.label(
                            egui::RichText::new(&*cleaned_path)
                                .monospace()
                                .weak()
                                .size(10.0),
                        );
                    });
                    ui.add_space(4.0);

                    // Wrapped, or the buttons would widen the panel at the table's expense
                    ui.horizontal_wrapped(|ui| {
                        // Lines as far apart as the buttons below
                        ui.spacing_mut().item_spacing.y = 8.0;
                        let copy_btn = draw_action_button(
                            ui,
                            &t!("explorer-action-copy-path"),
                            egui::Color32::from_rgb(139, 92, 246), // Violet/Purple
                            true,
                        );
                        if copy_btn.clicked() {
                            ui.ctx().copy_text(cleaned_path.into_owned());
                        }

                        // Opening the file directly in system default application is native-only
                        if !is_dir && (crate::IS_NATIVE || !crate::HIDE_NA_UI) {
                            let mut open_file_btn = draw_action_button(
                                ui,
                                &t!("explorer-action-open-file"),
                                egui::Color32::from_rgb(59, 130, 246), // Blue
                                crate::IS_NATIVE,
                            );
                            if !crate::IS_NATIVE {
                                open_file_btn =
                                    open_file_btn.on_disabled_hover_text(t!("web-not-available"));
                            }
                            if open_file_btn.clicked() {
                                #[cfg(not(target_family = "wasm"))]
                                {
                                    let path = std::path::Path::new(&full_path);
                                    let _ = crate::gui::reveal::open_file(path);
                                }
                            }
                        }

                        // Opening the system file manager is native-only
                        if crate::IS_NATIVE || !crate::HIDE_NA_UI {
                            let mut open_btn = draw_action_button(
                                ui,
                                &t!("explorer-action-open-manager"),
                                egui::Color32::from_rgb(245, 158, 11), // Amber/Orange
                                crate::IS_NATIVE,
                            );
                            if !crate::IS_NATIVE {
                                open_btn = open_btn.on_disabled_hover_text(t!("web-not-available"));
                            }
                            if open_btn.clicked() {
                                #[cfg(not(target_family = "wasm"))]
                                {
                                    let path = std::path::Path::new(&full_path);
                                    let _ = crate::gui::reveal::reveal_in_file_manager(path);
                                }
                            }
                        }
                    });

                    ui.add_space(12.0);

                    // File operations (native-only: need a live filesystem)
                    if crate::IS_NATIVE || !crate::HIDE_NA_UI {
                        let res = ui
                            .add_enabled_ui(crate::IS_NATIVE, |ui| {
                                ui.weak(t!("explorer-actions-operations"));
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    let is_dir_selected = is_dir
                                        && !self
                                            .shared_state
                                            .is_scanning
                                            .load(std::sync::atomic::Ordering::SeqCst);
                                    let refresh_btn = draw_action_button(
                                        ui,
                                        &t!("explorer-action-refresh-subtree"),
                                        egui::Color32::from_rgb(34, 197, 94), // Green
                                        is_dir_selected,
                                    );
                                    if refresh_btn.clicked() {
                                        self.refresh_directory_subtree(node_idx);
                                    }
                                    ui.add_space(4.0);

                                    let trash_btn = draw_action_button(
                                        ui,
                                        &t!("explorer-action-move-trash"),
                                        egui::Color32::from_rgb(234, 179, 8), // Yellow/Orange
                                        true,
                                    );
                                    if trash_btn.clicked() {
                                        self.delete_node_indices = vec![node_idx];
                                        if self.trash_confirmation {
                                            self.active_modal = Some(ActiveModal::Trash);
                                            self.delete_confirm_checked = false;
                                            self.remember_confirmation = false;
                                        } else {
                                            self.execute_deletion(
                                                &self.delete_node_indices.clone(),
                                                true,
                                                ui.ctx(),
                                            );
                                            self.delete_node_indices.clear();
                                        }
                                    }
                                    ui.add_space(4.0);

                                    let delete_btn = draw_action_button(
                                        ui,
                                        &t!("explorer-action-delete-permanently"),
                                        egui::Color32::from_rgb(239, 68, 68), // Red
                                        true,
                                    );
                                    if delete_btn.clicked() {
                                        self.delete_node_indices = vec![node_idx];
                                        if self.deletion_confirmation {
                                            self.active_modal = Some(ActiveModal::Delete);
                                            self.delete_confirm_checked = false;
                                            self.remember_confirmation = false;
                                        } else {
                                            self.execute_deletion(
                                                &self.delete_node_indices.clone(),
                                                false,
                                                ui.ctx(),
                                            );
                                            self.delete_node_indices.clear();
                                        }
                                    }
                                });
                            })
                            .response;
                        if !crate::IS_NATIVE {
                            res.on_disabled_hover_text(t!("web-not-available"));
                        }
                    }
                });
            });
        });
    }
}

#[cfg(unix)]
fn get_unix_metadata(path_str: &str) -> Option<(String, String, String)> {
    use std::{fs, os::unix::fs::MetadataExt as _};

    let metadata = fs::symlink_metadata(path_str).ok()?;
    let uid = metadata.uid();
    let gid = metadata.gid();
    let mode = metadata.mode();

    // Query UID natively and safely
    let user = uzers::get_user_by_uid(uid).map_or_else(
        || uid.to_string(),
        |u| u.name().to_string_lossy().into_owned(),
    );

    // Query GID natively and safely
    let group = uzers::get_group_by_gid(gid).map_or_else(
        || gid.to_string(),
        |g| g.name().to_string_lossy().into_owned(),
    );

    #[cfg(unix)]
    let file_type_char = {
        use std::os::unix::fs::FileTypeExt as _;
        if metadata.is_dir() {
            'd'
        } else if metadata.file_type().is_symlink() {
            'l'
        } else if metadata.file_type().is_fifo() {
            'p'
        } else if metadata.file_type().is_socket() {
            's'
        } else if metadata.file_type().is_block_device() {
            'b'
        } else if metadata.file_type().is_char_device() {
            'c'
        } else {
            '-'
        }
    };
    #[cfg(not(unix))]
    let file_type_char = if metadata.is_dir() {
        'd'
    } else if metadata.file_type().is_symlink() {
        'l'
    } else {
        '-'
    };

    let rwx = |val: u32| {
        let r = if val & 4 != 0 { 'r' } else { '-' };
        let w = if val & 2 != 0 { 'w' } else { '-' };
        let x = if val & 1 != 0 { 'x' } else { '-' };
        format!("{r}{w}{x}")
    };

    let u_perm = rwx((mode >> 6) & 7);
    let g_perm = rwx((mode >> 3) & 7);
    let o_perm = rwx(mode & 7);
    let perm_str = format!("{file_type_char}{u_perm}{g_perm}{o_perm}");

    Some((user, group, perm_str))
}

pub(crate) fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    let len = s.len();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            result.push(',');
        }
        result.push(c);
    }
    result
}

/// The top of the details: what is selected, and a button that ends that; whether it was clicked.
fn details_header(
    ui: &mut egui::Ui,
    icon: &str,
    icon_hint: Option<std::borrow::Cow<'static, str>>,
    title: &str,
    full_title: &str,
) -> bool {
    let row = ui.horizontal(|ui| {
        let icon = ui.label(egui::RichText::new(icon).size(17.0).weak());
        if let Some(hint) = icon_hint {
            icon.on_hover_text(hint);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close = ui
                .scope(|ui| {
                    ui.style_mut().visuals.button_frame = false;
                    ui.style_mut().visuals.widgets.hovered.fg_stroke.color =
                        theme::get_warning_red();
                    ui.button("❌")
                })
                .inner
                .on_hover_text(t!("explorer-deselect-hover"))
                .clicked();
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let title = egui::RichText::new(title)
                    .font(super::fonts::semibold(15.0))
                    .color(ui.visuals().strong_text_color());
                ui.add(egui::Label::new(title).truncate())
                    .on_hover_text(full_title);
            });
            close
        })
        .inner
    });
    ui.add_space(6.0);
    row.inner
}

/// The size of the selection, and its share of the scan's `whole`.
fn details_size(ui: &mut egui::Ui, size: u64, whole: u64) {
    ui.spacing_mut().item_spacing.y = 4.0;
    let formatted = prettier_bytes::ByteFormatter::new()
        .format(size)
        .to_string();
    ui.add(
        egui::Label::new(
            egui::RichText::new(formatted)
                .font(super::fonts::semibold(27.0))
                .color(ui.visuals().strong_text_color()),
        )
        .truncate(),
    );
    ui.weak(t!("details-bytes", { "count" => format_with_commas(size) }));
    ui.add_space(6.0);

    #[allow(clippy::cast_precision_loss)]
    let share = (size as f32 / whole.max(1) as f32).clamp(0.0, 1.0);
    let (bar, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
    let track = ui.visuals().widgets.inactive.bg_fill;
    ui.painter().rect_filled(bar, 3.0, track);
    let mut filled = bar;
    filled.max.x = (bar.width().mul_add(share, bar.min.x)).max(bar.min.x + 2.0);
    ui.painter().rect_filled(filled, 3.0, theme::get_accent());
    ui.add_space(2.0);
    let share = format!("{:.1}%", share * 100.0);
    ui.weak(t!("details-share", { "share" => share }));
    ui.add_space(8.0);
}

/// A line of the details: its name on the left, its value on the right.
fn details_field(ui: &mut egui::Ui, name: &str, value: &str) {
    // The names end in a colon in some languages' style, which the two sides don't need
    let name = name.trim_end_matches([':', '：', ' ', '\u{a0}', '\u{202f}']);
    let size = egui::vec2(ui.available_width(), 21.0);
    ui.allocate_ui_with_layout(
        size,
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.weak(name);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(value).truncate());
            });
        },
    );
}

fn draw_action_button(
    ui: &mut egui::Ui,
    label: &str,
    color: egui::Color32,
    enabled: bool,
) -> egui::Response {
    // Its style is set on `ui` itself and put back after: in a scope of its own, the button
    // wouldn't go on to the next line when a wrapped row is full
    let style = Arc::clone(ui.style());
    let color = theme::readable(color);
    let visuals = ui.visuals_mut();
    visuals.button_frame = true;
    let widgets = &mut visuals.widgets;

    // Inactive (transparent/very subtle background border; the light theme's own outline)
    if get_current_theme() != AppTheme::Light {
        widgets.inactive.weak_bg_fill = color.linear_multiply(0.04);
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0f32, color.linear_multiply(0.2));
    }
    widgets.inactive.fg_stroke = egui::Stroke::new(1.0f32, widgets.inactive.text_color());

    // Hovered (soft fill, solid border)
    widgets.hovered.weak_bg_fill = color.linear_multiply(0.12);
    widgets.hovered.bg_stroke = egui::Stroke::new(1.0f32, color.linear_multiply(0.45));
    widgets.hovered.fg_stroke = egui::Stroke::new(1.0f32, color);

    // Active (pressed)
    widgets.active.weak_bg_fill = color.linear_multiply(0.22);
    widgets.active.bg_stroke = egui::Stroke::new(1.0f32, color.linear_multiply(0.65));
    widgets.active.fg_stroke = egui::Stroke::new(1.0f32, color);

    let button = ui.add_enabled(enabled, egui::Button::new(label));
    ui.set_style(style);
    button
}

/// Compares two arena nodes based on the selected column index and metadata.
#[inline]
#[must_use]
pub fn compare_nodes_by_column(
    snapshot: &FileArenaSnapshot,
    col_index: usize,
    a: usize,
    b: usize,
) -> std::cmp::Ordering {
    let node_a = &snapshot.nodes[a];
    let node_b = &snapshot.nodes[b];

    match col_index {
        0 => {
            // Sort by Name
            let name_a = snapshot.string_pool.get(node_a.name_id).unwrap_or("");
            let name_b = snapshot.string_pool.get(node_b.name_id).unwrap_or("");
            name_a.cmp(name_b)
        }
        2 => {
            // Sort by Size
            node_a.size.cmp(&node_b.size)
        }
        3 => {
            // Sort by Items (Files + Subdirectories)
            let items_a = if node_a.is_directory() {
                node_a.file_count() + *snapshot.dir_counts.get(a).unwrap_or(&0)
            } else {
                0
            };
            let items_b = if node_b.is_directory() {
                node_b.file_count() + *snapshot.dir_counts.get(b).unwrap_or(&0)
            } else {
                0
            };
            items_a.cmp(&items_b)
        }
        4 => {
            // Sort by Files count
            let files_a = if node_a.is_directory() {
                node_a.file_count()
            } else {
                0
            };
            let files_b = if node_b.is_directory() {
                node_b.file_count()
            } else {
                0
            };
            files_a.cmp(&files_b)
        }
        5 => {
            // Sort by Subdirectories count
            let subdirs_a = if node_a.is_directory() {
                *snapshot.dir_counts.get(a).unwrap_or(&0)
            } else {
                0
            };
            let subdirs_b = if node_b.is_directory() {
                *snapshot.dir_counts.get(b).unwrap_or(&0)
            } else {
                0
            };
            subdirs_a.cmp(&subdirs_b)
        }
        6 => {
            // Sort by Created timestamp
            node_a.created_timestamp.cmp(&node_b.created_timestamp)
        }
        7 => {
            // Sort by Last Modified timestamp
            node_a.modified_timestamp.cmp(&node_b.modified_timestamp)
        }
        _ => {
            // Fallback (Percentage, etc.)
            node_a.size.cmp(&node_b.size)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cmp::Ordering, sync::Arc};

    use super::{compare_nodes_by_column, node_badge};
    use crate::GuiApp;
    use crate::arena::{FileArenaSnapshot, FileNode, NodeStorage, StringPool};

    #[test]
    fn test_compare_nodes_by_column() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"/");
        let alpha_id = pool.get_or_insert(b"alpha");
        let beta_id = pool.get_or_insert(b"Beta");
        let gamma_id = pool.get_or_insert(b"gamma.txt");

        let mut alpha = FileNode::new(alpha_id, Some(0), true, false, 1000, 10);
        alpha.size = 100;
        alpha.set_file_count(5);
        let mut beta = FileNode::new(beta_id, Some(0), true, false, 500, 20);
        beta.size = 200;
        beta.set_file_count(3);
        let mut gamma = FileNode::new(gamma_id, Some(0), false, false, 2000, 30);
        gamma.size = 300;

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            alpha,
            beta,
            gamma,
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[2].next_sibling = 3;

        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(vec![]),
        };

        // Column 0: name ordering is case-sensitive (byte-wise), so "Beta"
        // sorts before "alpha".
        assert_eq!(compare_nodes_by_column(&snapshot, 0, 2, 1), Ordering::Less);
        assert_eq!(
            compare_nodes_by_column(&snapshot, 0, 1, 2),
            Ordering::Greater
        );

        // Column 2: size.
        assert_eq!(compare_nodes_by_column(&snapshot, 2, 1, 2), Ordering::Less);
        assert_eq!(
            compare_nodes_by_column(&snapshot, 2, 3, 2),
            Ordering::Greater
        );

        // Column 7: modified timestamp.
        assert_eq!(
            compare_nodes_by_column(&snapshot, 7, 1, 2),
            Ordering::Greater
        );
        assert_eq!(compare_nodes_by_column(&snapshot, 7, 2, 3), Ordering::Less);

        // Column 4: file count; non-directories count as 0.
        assert_eq!(
            compare_nodes_by_column(&snapshot, 4, 1, 2),
            Ordering::Greater
        );
        assert_eq!(compare_nodes_by_column(&snapshot, 4, 3, 1), Ordering::Less);

        // Out-of-range column index falls back to size ordering.
        assert_eq!(compare_nodes_by_column(&snapshot, 99, 1, 2), Ordering::Less);
        assert_eq!(
            compare_nodes_by_column(&snapshot, 99, 2, 1),
            Ordering::Greater
        );
    }

    #[test]
    fn test_node_badge_resolution() {
        let regular = FileNode::new(crate::arena::StringId(0), None, false, false, 0, 0);
        let dir = FileNode::new(crate::arena::StringId(0), None, true, false, 0, 0);
        let symlink = FileNode::new(crate::arena::StringId(0), None, false, true, 0, 0);
        let mut dataless = FileNode::new(crate::arena::StringId(0), None, false, false, 0, 0);
        dataless.flags |= FileNode::FLAG_DATALESS;
        let mut special = FileNode::new(crate::arena::StringId(0), None, false, false, 0, 0);
        special.flags |= FileNode::FLAG_SPECIAL;
        let mut noperm = FileNode::new(crate::arena::StringId(0), None, false, false, 0, 0);
        noperm.flags |= FileNode::FLAG_NO_PERMISSION;

        assert_eq!(node_badge(&regular, None, "").0, "📄");
        assert_eq!(node_badge(&regular, None, "").1, None);

        assert_eq!(node_badge(&dir, None, "").0, "📁");
        assert_eq!(node_badge(&dir, None, "").1, None);

        assert_eq!(node_badge(&symlink, None, "").0, "🔗");
        assert!(node_badge(&symlink, None, "").1.is_some());

        assert_eq!(node_badge(&dataless, None, "").0, "☁");
        assert!(node_badge(&dataless, None, "").1.is_some());

        assert_eq!(node_badge(&special, None, "").0, "⚙");
        assert!(node_badge(&special, None, "").1.is_some());

        assert_eq!(node_badge(&noperm, None, "").0, "🔒");
        assert!(node_badge(&noperm, None, "").1.is_some());
    }

    #[test]
    fn test_node_badge_docker_paths() {
        let environment = crate::docker::DockerEnvironment {
            data_roots: vec![crate::docker::DataRoot {
                path: std::path::PathBuf::from("/var/lib/docker"),
                kind: crate::docker::StorageKind::Overlay2,
                scope: crate::docker::RootScope::System,
                accessible: true,
            }],
            vm_disks: Vec::new(),
            daemon_socket: None,
        };
        let ctx = crate::gui::docker::DockerBadgeContext::from_environment(&environment);
        let dir = FileNode::new(crate::arena::StringId(0), None, true, false, 0, 0);

        // Data root and direct children get the docker badge.
        let (icon, tooltip) = node_badge(&dir, Some(&ctx), "/var/lib/docker");
        assert_eq!(icon, "📦");
        assert!(tooltip.is_some());
        let (icon, tooltip) = node_badge(&dir, Some(&ctx), "/var/lib/docker/volumes");
        assert_eq!(icon, "📦");
        assert!(tooltip.is_some());

        // Unrelated paths and a missing context keep the plain folder badge.
        let (icon, tooltip) = node_badge(&dir, Some(&ctx), "/var/lib/other");
        assert_eq!(icon, "📁");
        assert!(tooltip.is_none());
        let (icon, tooltip) = node_badge(&dir, None, "/var/lib/docker");
        assert_eq!(icon, "📁");
        assert!(tooltip.is_none());

        // A permission-denied Docker root still shows the lock badge.
        let mut noperm_dir = FileNode::new(crate::arena::StringId(0), None, true, false, 0, 0);
        noperm_dir.flags |= FileNode::FLAG_NO_PERMISSION;
        let (icon, tooltip) = node_badge(&noperm_dir, Some(&ctx), "/var/lib/docker");
        assert_eq!(icon, "🔒");
        assert!(tooltip.is_some());
    }

    #[test]
    fn test_arena_node_full_path() {
        let mut pool = StringPool::new();
        let root_id = pool.get_or_insert(b"/scan");
        let child_id = pool.get_or_insert(b"child");

        let mut root = FileNode::new(root_id, None, true, false, 0, 0);
        root.first_child = 1;
        let child = FileNode::new(child_id, Some(0), true, false, 0, 0);
        let nodes = Arc::new(NodeStorage::Owned(vec![root, child]));
        let pool = Arc::new(pool);

        assert_eq!(super::arena_node_full_path(&nodes, &pool, 1), "/scan/child");
        assert_eq!(super::arena_node_full_path(&nodes, &pool, 0), "/scan");
        assert_eq!(super::arena_node_full_path(&nodes, &pool, 99), "");
    }

    /// A root with folders "Alpha" (holding "notes.TXT") and "beta" (holding "data.bin").
    fn filter_snapshot() -> FileArenaSnapshot {
        let mut pool = crate::arena::StringPool::new();
        let mut node = |name: &str, parent: Option<u32>, dir: bool| {
            crate::arena::FileNode::new(
                pool.get_or_insert(name.as_bytes()),
                parent,
                dir,
                false,
                0,
                0,
            )
        };
        let mut nodes = vec![
            node("root", None, true),
            node("Alpha", Some(0), true),
            node("beta", Some(0), true),
            node("notes.TXT", Some(1), false),
            node("data.bin", Some(2), false),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[1].first_child = 3;
        nodes[2].first_child = 4;
        let dir_counts = crate::arena::precompute_dir_counts(&nodes);
        FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(crate::arena::NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        }
    }

    #[test]
    fn the_filter_opens_folders_with_matches_and_heeds_its_buttons() {
        let snapshot = filter_snapshot();
        let state = Arc::new(crate::state::SharedState::new());
        let mut app = GuiApp::new(state, None, None, false);
        let rows = |app: &mut GuiApp, query: &str, case: bool, regex: bool| -> Vec<usize> {
            app.search_query = query.to_owned();
            app.filter_case_sensitive = case;
            app.filter_regex = regex;
            app.update_explorer_rows(&snapshot);
            app.table_state.active_rows.iter().collect()
        };
        assert_eq!(rows(&mut app, "", false, false), [0, 1, 2]);
        assert_eq!(rows(&mut app, "txt", false, false), [0, 1, 3]);
        assert_eq!(rows(&mut app, "txt", true, false), [0; 0]);
        assert_eq!(rows(&mut app, "TXT", true, false), [0, 1, 3]);
        assert_eq!(rows(&mut app, "^data", false, false), [0; 0]);
        assert_eq!(rows(&mut app, "^DATA", false, true), [0, 2, 4]);

        // A folder closed by hand stays closed, and all are as before once the filter is gone
        app.table_state.expanded_rows.remove(2);
        assert_eq!(rows(&mut app, "^DATA", false, true), [0, 2]);
        assert_eq!(rows(&mut app, "", false, true), [0, 1, 2]);
    }

    /// Closes and opens the scan's folder with its arrow, by the pointer, in `layout`.
    fn root_opens_after_closing(layout: super::super::LayoutMode) {
        let snapshot = filter_snapshot();
        let state = Arc::new(crate::state::SharedState::new());
        let mut app = GuiApp::new(state, None, None, false);
        let ctx = egui::Context::default();
        crate::colors::setup_custom_style(&ctx, crate::colors::ThemePreference::Dark);
        let classic = layout == super::super::LayoutMode::Classic;
        // On the first row's arrow, below the header the default layout has
        let arrow = egui::pos2(12.0, if classic { 14.0 } else { 42.0 });

        let mut time = 0.0;
        let mut frame = |app: &mut GuiApp, events: Vec<egui::Event>| -> Vec<usize> {
            time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 400.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                if classic {
                    app.render_classic_tree(ui, &snapshot);
                } else {
                    app.render_hierarchical_table(ui, &snapshot);
                }
            });
            output.textures_delta.clear();
            app.table_state.active_rows.iter().collect()
        };
        let mut click = |app: &mut GuiApp| {
            let button = |pressed| egui::Event::PointerButton {
                pos: arrow,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(app, vec![egui::Event::PointerMoved(arrow)]);
            frame(app, vec![button(true)]);
            frame(app, vec![button(false)]);
            for _ in 0..10 {
                frame(app, vec![]);
            }
            frame(app, vec![])
        };

        for _ in 0..3 {
            assert_eq!(click(&mut app), [0], "closes");
            assert_eq!(click(&mut app), [0, 1, 2], "opens");
        }

        // Collapsing everything leaves the scan's folder open, closed by hand or not
        assert_eq!(click(&mut app), [0]);
        app.collapse_all();
        app.update_explorer_rows(&snapshot);
        assert_eq!(app.table_state.active_rows, [0, 1, 2]);
    }

    #[test]
    fn the_root_opens_after_closing() {
        root_opens_after_closing(super::super::LayoutMode::WinDirStat);
    }

    #[test]
    fn the_root_opens_after_closing_in_the_classic_layout() {
        root_opens_after_closing(super::super::LayoutMode::Classic);
    }
}
