use eframe::egui::{Color32, Rect, pos2};
use fluent_zero::t;
use smallvec::SmallVec;

use super::{StatComponent, StatContext, StatsChart};
use crate::{
    arena::{FileNode, NO_INDEX, StringPool},
    colors,
};

const TRUNCATE_DEPTH: usize = 30000;
const PIXEL_PRECISION_LIMIT: f32 = 0.2;

pub struct TreemapBlock {
    pub rect: Rect,
    pub node_idx: u32,
    pub color: Color32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TreemapStyle {
    VerticalGradient,
    #[default]
    OffsetVerticalGradient,
    DiagonalGradient,
    Cushion,
}

pub struct TreemapChart {
    pub cached_blocks: Vec<TreemapBlock>,
    pub last_snapshot_ptr: usize,
    pub last_rect: Rect,
    pub draw_borders: bool,
    pub style: TreemapStyle,
    pub zoom_root: u32,
    pub last_zoom_root: u32,
    pub context_menu_target: Option<u32>,
}

impl TreemapChart {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cached_blocks: Vec::new(),
            last_snapshot_ptr: 0,
            last_rect: Rect::NOTHING,
            draw_borders: false,
            style: TreemapStyle::VerticalGradient,
            zoom_root: 0,
            last_zoom_root: 0,
            context_menu_target: None,
        }
    }
}

impl Default for TreemapChart {
    fn default() -> Self {
        Self::new()
    }
}

impl StatsChart for TreemapChart {
    type Output = Vec<TreemapBlock>;

    fn compute(&mut self, snapshot: &crate::arena::FileArenaSnapshot) -> Self::Output {
        let mut blocks = Vec::new();
        if snapshot.nodes.is_empty() {
            return blocks;
        }

        if (self.zoom_root as usize) >= snapshot.nodes.len()
            || snapshot.nodes[self.zoom_root as usize].size == 0
            || (self.zoom_root != 0 && !snapshot.nodes[self.zoom_root as usize].is_directory())
        {
            self.zoom_root = 0;
        }

        let config = TreemapConfig {
            nodes: &snapshot.nodes,
            string_pool: &snapshot.string_pool,
            max_depth: 20,
        };

        build_treemap(&config, self.zoom_root, self.last_rect, 0, &mut blocks);

        // Enforce safe memory boundary to protect the GPU staging buffer limits
        if blocks.len() > TRUNCATE_DEPTH {
            blocks.truncate(TRUNCATE_DEPTH);
        }
        blocks
    }
}

#[must_use]
pub fn get_selection_roots<S: ::std::hash::BuildHasher + Default>(
    nodes: &[FileNode],
    selected_nodes: &std::collections::HashSet<u32, S>,
) -> std::collections::HashSet<u32> {
    let mut roots = std::collections::HashSet::new();
    for &idx in selected_nodes {
        if idx as usize >= nodes.len() {
            continue;
        }
        let mut curr = nodes[idx as usize].parent;
        let mut ancestor_selected = false;
        while curr != crate::arena::NO_INDEX {
            if selected_nodes.contains(&curr) {
                ancestor_selected = true;
                break;
            }
            if curr as usize >= nodes.len() {
                break;
            }
            curr = nodes[curr as usize].parent;
        }
        if !ancestor_selected {
            roots.insert(idx);
        }
    }
    roots
}

fn scale_rgb(color: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_premultiplied(
        (color.r() as f32 * factor).clamp(0.0, 255.0) as u8,
        (color.g() as f32 * factor).clamp(0.0, 255.0) as u8,
        (color.b() as f32 * factor).clamp(0.0, 255.0) as u8,
        color.a(),
    )
}

impl StatComponent for TreemapChart {
    fn render(
        &mut self,
        ui: &mut eframe::egui::Ui,
        snapshot: &crate::arena::FileArenaSnapshot,
        context: &mut StatContext,
    ) {
        let available_rect = ui.available_rect_before_wrap();
        let (rect, response) = ui.allocate_exact_size(
            eframe::egui::vec2(available_rect.width() - 4.0, available_rect.height()),
            eframe::egui::Sense::click_and_drag(),
        );

        // --- Layout Cache Check ---
        // Race-free (the pointer and the snapshot it identifies are the same value).
        // The rescan path always publishes a fresh `Arc`, so every content change
        // invalidates this cache.
        let snapshot_ptr = std::sync::Arc::as_ptr(&snapshot.nodes) as usize;

        if (self.zoom_root as usize) >= snapshot.nodes.len()
            || snapshot.nodes[self.zoom_root as usize].size == 0
            || (self.zoom_root != 0 && !snapshot.nodes[self.zoom_root as usize].is_directory())
        {
            self.zoom_root = 0;
        }

        let needs_rebuild = self.cached_blocks.is_empty()
            || snapshot_ptr != self.last_snapshot_ptr
            || rect != self.last_rect
            || self.zoom_root != self.last_zoom_root;

        if needs_rebuild {
            let mut blocks = Vec::new();
            if !snapshot.nodes.is_empty() {
                let config = TreemapConfig {
                    nodes: &snapshot.nodes,
                    string_pool: &snapshot.string_pool,
                    max_depth: 20,
                };
                build_treemap(&config, self.zoom_root, rect, 0, &mut blocks);
            }

            // Safety cap to prevent GPU staging buffer overflows on massive directories
            if blocks.len() > TRUNCATE_DEPTH {
                blocks.truncate(TRUNCATE_DEPTH);
            }

            self.cached_blocks = blocks;
            self.last_snapshot_ptr = snapshot_ptr;
            self.last_rect = rect;
            self.last_zoom_root = self.zoom_root;
        }

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, eframe::egui::Color32::BLACK);
        let mut hovered_block = None;
        let hover_pos = response.hover_pos();

        // Look up hovered block (O(M) linear search is fast on layout blocks in Rust)
        if let Some(pos) = hover_pos {
            for block in &self.cached_blocks {
                if block.rect.contains(pos) {
                    hovered_block = Some(block);
                    break;
                }
            }
        }

        // GPU Batching: Consolidate static blocks into exactly ONE single mesh submission to the GPU
        let mut combined_mesh = eframe::egui::Mesh::default();
        for block in &self.cached_blocks {
            let mut render_rect = block.rect;
            let mut draw_border = false;

            if self.draw_borders && block.rect.width() > 2.0 && block.rect.height() > 2.0 {
                draw_border = true;
                render_rect = block.rect.shrink(1.0);
            }

            if draw_border {
                let border_color = colors::get_treemap_border_color();
                let base_vertex_idx = combined_mesh.vertices.len() as u32;

                combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                    pos: block.rect.left_top(),
                    uv: eframe::egui::epaint::WHITE_UV,
                    color: border_color,
                });
                combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                    pos: block.rect.right_top(),
                    uv: eframe::egui::epaint::WHITE_UV,
                    color: border_color,
                });
                combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                    pos: block.rect.right_bottom(),
                    uv: eframe::egui::epaint::WHITE_UV,
                    color: border_color,
                });
                combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                    pos: block.rect.left_bottom(),
                    uv: eframe::egui::epaint::WHITE_UV,
                    color: border_color,
                });

                combined_mesh.add_triangle(
                    base_vertex_idx,
                    base_vertex_idx + 1,
                    base_vertex_idx + 2,
                );
                combined_mesh.add_triangle(
                    base_vertex_idx,
                    base_vertex_idx + 2,
                    base_vertex_idx + 3,
                );
            }

            let fill_color = block.color;
            let color_light = scale_rgb(fill_color, 1.15);
            let color_dark = scale_rgb(fill_color, 0.75);

            let base_vertex_idx = combined_mesh.vertices.len() as u32;

            match self.style {
                TreemapStyle::VerticalGradient => {
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_light,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_light,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_dark,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_dark,
                    });

                    combined_mesh.add_triangle(
                        base_vertex_idx,
                        base_vertex_idx + 1,
                        base_vertex_idx + 2,
                    );
                    combined_mesh.add_triangle(
                        base_vertex_idx,
                        base_vertex_idx + 2,
                        base_vertex_idx + 3,
                    );
                }
                TreemapStyle::OffsetVerticalGradient => {
                    let left_light = color_light;
                    let right_light = scale_rgb(color_light, 0.92);
                    let left_dark = scale_rgb(color_dark, 1.08);
                    let right_dark = color_dark;

                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: left_light,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: right_light,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: right_dark,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: left_dark,
                    });

                    combined_mesh.add_triangle(
                        base_vertex_idx,
                        base_vertex_idx + 1,
                        base_vertex_idx + 2,
                    );
                    combined_mesh.add_triangle(
                        base_vertex_idx,
                        base_vertex_idx + 2,
                        base_vertex_idx + 3,
                    );
                }
                TreemapStyle::DiagonalGradient => {
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_light,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: fill_color,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_dark,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: fill_color,
                    });

                    combined_mesh.add_triangle(
                        base_vertex_idx,
                        base_vertex_idx + 1,
                        base_vertex_idx + 2,
                    );
                    combined_mesh.add_triangle(
                        base_vertex_idx,
                        base_vertex_idx + 2,
                        base_vertex_idx + 3,
                    );
                }
                TreemapStyle::Cushion => {
                    let center = pos2(
                        render_rect.width().mul_add(0.4, render_rect.left()),
                        render_rect.height().mul_add(0.4, render_rect.top()),
                    );

                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_dark,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_top(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_dark,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.right_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_dark,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: render_rect.left_bottom(),
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_dark,
                    });
                    combined_mesh.vertices.push(eframe::egui::epaint::Vertex {
                        pos: center,
                        uv: eframe::egui::epaint::WHITE_UV,
                        color: color_light,
                    });

                    combined_mesh.add_triangle(
                        base_vertex_idx,
                        base_vertex_idx + 1,
                        base_vertex_idx + 4,
                    );
                    combined_mesh.add_triangle(
                        base_vertex_idx + 1,
                        base_vertex_idx + 2,
                        base_vertex_idx + 4,
                    );
                    combined_mesh.add_triangle(
                        base_vertex_idx + 2,
                        base_vertex_idx + 3,
                        base_vertex_idx + 4,
                    );
                    combined_mesh.add_triangle(
                        base_vertex_idx + 3,
                        base_vertex_idx,
                        base_vertex_idx + 4,
                    );
                }
            }
        }

        painter.add(combined_mesh);

        // Empty directory indicator when zoomed into an empty folder
        if self.cached_blocks.is_empty()
            && self.zoom_root != 0
            && (self.zoom_root as usize) < snapshot.nodes.len()
        {
            let name = snapshot
                .string_pool
                .get(snapshot.nodes[self.zoom_root as usize].name_id)
                .unwrap_or("");
            painter.text(
                rect.center(),
                eframe::egui::Align2::CENTER_CENTER,
                format!("📁 {name} ({})", t!("zoom-empty-dir")),
                eframe::egui::FontId::proportional(15.0),
                eframe::egui::Color32::GRAY,
            );
        }

        // Dynamic overlays for highlights
        if let Some(block) = hovered_block {
            let hover_stroke_color = if colors::get_current_theme() == colors::AppTheme::Light {
                eframe::egui::Color32::BLACK
            } else {
                colors::COLOR_WHITE
            };
            let stroke = eframe::egui::Stroke::new(1.5f32, hover_stroke_color);
            painter.rect(
                block.rect,
                0.0,
                colors::COLOR_TRANSPARENT,
                stroke,
                eframe::egui::StrokeKind::Inside,
            );
        }

        if !context.selected_nodes.is_empty() {
            if context.selected_nodes.len() == 1 {
                // Fast-path: Skip get_selection_roots entirely.
                // A single selected node is guaranteed to be its own selection root.
                if let Some(&root_idx) = context.selected_nodes.iter().next() {
                    let mut target_rect: Option<eframe::egui::Rect> = None;

                    for block in &self.cached_blocks {
                        if is_descendant(&snapshot.nodes, block.node_idx, root_idx) {
                            match target_rect {
                                None => target_rect = Some(block.rect),
                                Some(ref mut r) => *r = r.union(block.rect),
                            }
                        }
                    }

                    if let Some(rect) = target_rect {
                        draw_glow(ui, &painter, rect);
                    }
                }
            } else {
                // Slow-path: Multiple selections.
                let roots = get_selection_roots(&snapshot.nodes, context.selected_nodes);
                let mut root_rects: std::collections::HashMap<
                    u32,
                    eframe::egui::Rect,
                    ahash::RandomState,
                > = std::collections::HashMap::with_hasher(ahash::RandomState::new());

                for block in &self.cached_blocks {
                    let mut curr = Some(block.node_idx);
                    while let Some(idx) = curr {
                        if roots.contains(&idx) {
                            root_rects
                                .entry(idx)
                                .and_modify(|r| *r = r.union(block.rect))
                                .or_insert(block.rect);
                            break;
                        }
                        curr = snapshot
                            .nodes
                            .get(idx as usize)
                            .and_then(crate::arena::FileNode::parent_opt);
                    }
                }

                for (&_root_idx, &rect) in &root_rects {
                    draw_glow(ui, &painter, rect);
                }
            }
        }

        // Click event to select node
        if response.clicked()
            && let Some(block) = hovered_block
        {
            let modifiers = ui.input(|i| i.modifiers);
            if modifiers.command || modifiers.ctrl {
                if context.selected_nodes.contains(&block.node_idx) {
                    context.selected_nodes.remove(&block.node_idx);
                } else {
                    context.selected_nodes.insert(block.node_idx);
                }
            } else {
                // Normal click: toggle selection if already selected singly
                if context.selected_nodes.len() == 1
                    && context.selected_nodes.contains(&block.node_idx)
                {
                    context.selected_nodes.clear();
                } else {
                    context.selected_nodes.clear();
                    context.selected_nodes.insert(block.node_idx);
                }
            }
            *context.scroll_to_selected = true; // Raise scroll trigger

            // Auto expand parents so it shows up in tree view
            let mut curr = Some(block.node_idx);
            while let Some(idx) = curr {
                if let Some(node) = snapshot.nodes.get(idx as usize) {
                    if node.is_directory() {
                        context.expanded_nodes.insert(idx);
                    }
                    curr = node.parent_opt();
                } else {
                    break;
                }
            }
        }

        // Double-click event to zoom into directory
        if response.double_clicked()
            && let Some(block) = hovered_block
            && (block.node_idx as usize) < snapshot.nodes.len()
        {
            let clicked_node = &snapshot.nodes[block.node_idx as usize];
            let target = if clicked_node.is_directory() {
                block.node_idx
            } else {
                clicked_node.parent
            };
            if target != NO_INDEX && target != self.zoom_root {
                self.zoom_root = target;
                context.selected_nodes.clear();
                context.selected_nodes.insert(target);
                *context.scroll_to_selected = true;

                let mut curr = Some(target);
                while let Some(idx) = curr {
                    if let Some(node) = snapshot.nodes.get(idx as usize) {
                        if node.is_directory() {
                            context.expanded_nodes.insert(idx);
                        }
                        curr = node.parent_opt();
                    } else {
                        break;
                    }
                }
                ui.ctx().request_repaint();
            }
        }

        // Capture clicked block and sync selection on right-click
        if response.secondary_clicked() {
            if let Some(block) = hovered_block {
                self.context_menu_target = Some(block.node_idx);
                context.selected_nodes.clear();
                context.selected_nodes.insert(block.node_idx);
                *context.scroll_to_selected = true;
            } else {
                self.context_menu_target = None;
            }
        }

        // Context menu on right-click (only open if an item is targeted or we are zoomed in)
        let has_context_menu = self.context_menu_target.is_some() || self.zoom_root != 0;
        if has_context_menu {
            let menu_response = response.context_menu(|ui| {
                ui.style_mut().wrap_mode = Some(eframe::egui::TextWrapMode::Extend);
                ui.set_min_width(180.0);

                if let Some(node_idx) = self.context_menu_target
                    && (node_idx as usize) < snapshot.nodes.len()
                {
                    let clicked_node = &snapshot.nodes[node_idx as usize];
                    let target = if clicked_node.is_directory() {
                        node_idx
                    } else {
                        clicked_node.parent
                    };

                    if target != NO_INDEX {
                        let is_current = target == self.zoom_root;
                        let btn = eframe::egui::Button::new(t!("zoom-to-dir"));
                        if is_current {
                            ui.add_enabled(false, btn)
                                .on_disabled_hover_text(t!("toast-already-root"));
                        } else if ui.add(btn).clicked() {
                            self.zoom_root = target;
                            context.selected_nodes.clear();
                            context.selected_nodes.insert(target);
                            *context.scroll_to_selected = true;
                            ui.ctx().request_repaint();
                            ui.close_kind(eframe::egui::UiKind::Menu);
                        }
                    }
                }

                if self.zoom_root != 0 {
                    if ui.button(t!("zoom-up-level")).clicked() {
                        let parent = snapshot
                            .nodes
                            .get(self.zoom_root as usize)
                            .map_or(NO_INDEX, |n| n.parent);
                        self.zoom_root = if parent == NO_INDEX { 0 } else { parent };
                        context.selected_nodes.clear();
                        if self.zoom_root != 0 {
                            context.selected_nodes.insert(self.zoom_root);
                        }
                        *context.scroll_to_selected = true;
                        ui.ctx().request_repaint();
                        ui.close_kind(eframe::egui::UiKind::Menu);
                    }

                    if ui.button(t!("zoom-reset")).clicked() {
                        self.zoom_root = 0;
                        ui.ctx().request_repaint();
                        ui.close_kind(eframe::egui::UiKind::Menu);
                    }
                }
            });

            if menu_response.is_none() && !response.secondary_clicked() {
                self.context_menu_target = None;
            }
        }

        // Keyboard navigation shortcuts
        if (response.hovered() || response.has_focus()) && self.zoom_root != 0 {
            if ui.input(|i| i.key_pressed(eframe::egui::Key::Escape)) {
                self.zoom_root = 0;
                ui.ctx().request_repaint();
            } else if ui.input(|i| {
                i.key_pressed(eframe::egui::Key::Backspace)
                    || (i.modifiers.alt && i.key_pressed(eframe::egui::Key::ArrowUp))
            }) {
                let parent = snapshot
                    .nodes
                    .get(self.zoom_root as usize)
                    .map_or(NO_INDEX, |n| n.parent);
                self.zoom_root = if parent == NO_INDEX { 0 } else { parent };
                ui.ctx().request_repaint();
            }
        }

        // Draw tooltip
        if let Some(block) = hovered_block {
            let path_str = snapshot.get_full_path(block.node_idx);
            let size_str = prettier_bytes::ByteFormatter::new()
                .format(snapshot.nodes[block.node_idx as usize].size)
                .to_string();
            eframe::egui::Tooltip::always_open(
                ui.ctx().clone(),
                ui.layer_id(),
                eframe::egui::Id::unique("treemap_tooltip"),
                eframe::egui::PopupAnchor::Pointer,
            )
            .show(|ui| {
                ui.style_mut().wrap_mode = Some(eframe::egui::TextWrapMode::Extend);
                let cleaned_path = crate::arena::clean_unc_path(&path_str);
                ui.label(format!("📁 {cleaned_path}"));
                ui.label(format!("💾 Size: {size_str}"));
            });
        }
    }
}

fn draw_glow(ui: &eframe::egui::Ui, painter: &eframe::egui::Painter, rect: eframe::egui::Rect) {
    let time = ui.input(|i| i.time);
    let pulse = 0.5f64.mul_add((time * 6.0).sin(), 0.5);

    // 1. Draw Outer Expanding Glow (grows and fades)
    let glow_alpha = 0.20f64.mul_add(pulse, 0.1);
    let glow_color = colors::get_glow_outer_base().gamma_multiply(glow_alpha as f32);
    let glow_thickness = 6.0f32.mul_add(pulse as f32, 4.0); // Oscillates thickness
    painter.rect(
        rect,
        0.0,
        colors::COLOR_TRANSPARENT,
        eframe::egui::Stroke::new(glow_thickness, glow_color),
        eframe::egui::StrokeKind::Outside,
    );

    // 2. Draw Inner Sharp Contrast Core (stays crisp)
    let core_color = colors::get_glow_inner_core();
    let core_thickness = 1.0f32.mul_add(pulse as f32, 1.5);
    painter.rect(
        rect,
        0.0,
        colors::COLOR_TRANSPARENT,
        eframe::egui::Stroke::new(core_thickness, core_color),
        eframe::egui::StrokeKind::Inside,
    );
}

struct TreemapConfig<'a> {
    nodes: &'a [FileNode],
    string_pool: &'a StringPool,
    max_depth: usize,
}

fn worst_aspect_ratio(row: &[f64], w: f64) -> f64 {
    if row.is_empty() || w <= 0.0 {
        return f64::INFINITY;
    }
    let sum: f64 = row.iter().sum();
    if sum <= 0.0 {
        return f64::INFINITY;
    }
    let sum_sq = sum * sum;
    let w_sq = w * w;

    let mut max_ratio = 0.0;
    for &area in row {
        if area <= 0.0 {
            continue;
        }
        let ratio1 = (w_sq * area) / sum_sq;
        let ratio2 = sum_sq / (w_sq * area);
        let ratio = ratio1.max(ratio2);
        if ratio > max_ratio {
            max_ratio = ratio;
        }
    }
    max_ratio
}

fn recurse_child(
    config: &TreemapConfig,
    child_idx: u32,
    child_rect: Rect,
    depth: usize,
    blocks: &mut Vec<TreemapBlock>,
) {
    const MIN_PIXEL_DIM: f32 = 12.0;

    if child_rect.width() < PIXEL_PRECISION_LIMIT || child_rect.height() < PIXEL_PRECISION_LIMIT {
        return; // Discard sub-pixel visual artifacts early
    }

    let child = &config.nodes[child_idx as usize];

    let is_leaf_or_too_small = !child.is_directory()
        || depth >= config.max_depth
        || child_rect.width() < MIN_PIXEL_DIM
        || child_rect.height() < MIN_PIXEL_DIM;

    if is_leaf_or_too_small {
        let name = config.string_pool.get(child.name_id).unwrap_or("");
        let color = if child.is_directory() {
            colors::get_treemap_dir_color(name)
        } else {
            let ext = crate::arena::get_ext_slice(name);
            colors::get_color_for_extension(ext)
        };
        blocks.push(TreemapBlock {
            rect: child_rect,
            node_idx: child_idx,
            color,
        });
        return;
    }

    build_treemap(config, child_idx, child_rect, depth + 1, blocks);
}

/// Walks up the parent chain of a node to determine if it is a descendant of a target ancestor.
#[must_use]
pub fn is_descendant(nodes: &[FileNode], child_idx: u32, ancestor_idx: u32) -> bool {
    let mut curr = Some(child_idx);
    while let Some(idx) = curr {
        if idx == ancestor_idx {
            return true;
        }
        if let Some(node) = nodes.get(idx as usize) {
            curr = node.parent_opt();
        } else {
            break;
        }
    }
    false
}

fn build_treemap(
    config: &TreemapConfig,
    node_idx: u32,
    rect: Rect,
    depth: usize,
    blocks: &mut Vec<TreemapBlock>,
) {
    const MIN_AVG_CHILD_AREA: f64 = 16.0;

    // A stale or corrupt index (e.g. a cached layout referencing indices
    // from a snapshot that shrank after a full re-scan) must never panic
    // the render loop — bail out of this branch instead.
    if node_idx as usize >= config.nodes.len() {
        return;
    }

    let node = &config.nodes[node_idx as usize];
    if node.size == 0
        || rect.width() < PIXEL_PRECISION_LIMIT
        || rect.height() < PIXEL_PRECISION_LIMIT
    {
        return;
    }

    if !node.is_directory() || depth >= config.max_depth {
        let name = config.string_pool.get(node.name_id).unwrap_or("");
        let color = if node.is_directory() {
            colors::get_treemap_dir_color(name)
        } else {
            let ext = crate::arena::get_ext_slice(name);
            colors::get_color_for_extension(ext)
        };

        blocks.push(TreemapBlock {
            rect,
            node_idx,
            color,
        });
        return;
    }

    let mut children = SmallVec::<[u32; 16]>::new();
    let mut curr = node.first_child;
    while curr != NO_INDEX {
        // Stop walking a sibling chain that references an index outside
        // the arena (corrupt/stale linkage) instead of panicking.
        if curr as usize >= config.nodes.len() {
            break;
        }
        children.push(curr);
        curr = config.nodes[curr as usize].next_sibling;
    }

    if children.is_empty() {
        let name = config.string_pool.get(node.name_id).unwrap_or("");
        let color = colors::get_treemap_dir_color(name);
        blocks.push(TreemapBlock {
            rect,
            node_idx,
            color,
        });
        return;
    }

    let area = (rect.width() * rect.height()) as f64;

    #[allow(clippy::cast_precision_loss)]
    let avg_area_per_child = area / children.len() as f64;

    if avg_area_per_child < MIN_AVG_CHILD_AREA {
        let name = config.string_pool.get(node.name_id).unwrap_or("");
        let color = colors::get_treemap_dir_color(name);
        blocks.push(TreemapBlock {
            rect,
            node_idx,
            color,
        });
        return;
    }

    children.sort_by(|&a, &b| {
        config.nodes[b as usize]
            .size
            .cmp(&config.nodes[a as usize].size)
    });

    let active_children: Vec<u32> = children
        .into_iter()
        .filter(|&idx| config.nodes[idx as usize].size > 0)
        .collect();

    if active_children.is_empty() {
        return;
    }

    #[allow(clippy::cast_precision_loss)]
    let total_size = active_children
        .iter()
        .map(|&idx| config.nodes[idx as usize].size)
        .sum::<u64>() as f64;

    if total_size == 0.0 {
        return;
    }

    let total_area = (rect.width() * rect.height()) as f64;
    let child_areas: Vec<f64> = active_children
        .iter()
        .map(|&idx| {
            #[allow(clippy::cast_precision_loss)]
            let size = config.nodes[idx as usize].size as f64;
            (size / total_size) * total_area
        })
        .collect();

    let mut remaining_rect = rect;
    let mut i = 0;

    while i < active_children.len() {
        let w = (remaining_rect.width().min(remaining_rect.height())) as f64;
        if w <= 0.0 {
            break;
        }

        // zero-allocation index bounds tracking
        let mut j = i + 1;
        let mut worst_before = worst_aspect_ratio(&child_areas[i..j], w);

        while j < active_children.len() {
            // Evaluate aspect ratio with next sibling using contiguous slice indexing
            let worst_after = worst_aspect_ratio(&child_areas[i..=j], w);

            if worst_after <= worst_before {
                worst_before = worst_after;
                j += 1;
            } else {
                break;
            }
        }

        // Sum and iterate over child_areas[i..j] slice boundaries
        let row_sum: f64 = child_areas[i..j].iter().sum();
        let vertical_layout = remaining_rect.width() >= remaining_rect.height();

        if vertical_layout {
            let h = remaining_rect.height() as f64;
            let thickness = if h > 0.0 { row_sum / h } else { 0.0 };
            let mut current_y = remaining_rect.min.y;

            for (k, &area) in child_areas[i..j].iter().enumerate() {
                let child_idx = active_children[i + k];
                let item_height = if row_sum > 0.0 {
                    h * (area / row_sum)
                } else {
                    0.0
                };

                let child_rect = Rect::from_min_max(
                    pos2(remaining_rect.min.x, current_y),
                    pos2(
                        (remaining_rect.min.x + thickness as f32).min(remaining_rect.max.x),
                        (current_y + item_height as f32).min(remaining_rect.max.y),
                    ),
                );

                recurse_child(config, child_idx, child_rect, depth, blocks);
                current_y += item_height as f32;
            }

            remaining_rect.min.x =
                (remaining_rect.min.x + thickness as f32).min(remaining_rect.max.x);
        } else {
            let width = remaining_rect.width() as f64;
            let thickness = if width > 0.0 { row_sum / width } else { 0.0 };
            let mut current_x = remaining_rect.min.x;

            for (k, &area) in child_areas[i..j].iter().enumerate() {
                let child_idx = active_children[i + k];
                let item_width = if row_sum > 0.0 {
                    width * (area / row_sum)
                } else {
                    0.0
                };

                let child_rect = Rect::from_min_max(
                    pos2(current_x, remaining_rect.min.y),
                    pos2(
                        (current_x + item_width as f32).min(remaining_rect.max.x),
                        (remaining_rect.min.y + thickness as f32).min(remaining_rect.max.y),
                    ),
                );

                recurse_child(config, child_idx, child_rect, depth, blocks);
                current_x += item_width as f32;
            }

            remaining_rect.min.y =
                (remaining_rect.min.y + thickness as f32).min(remaining_rect.max.y);
        }

        i = j;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use eframe::egui::Rect;

    use super::*;
    use crate::{
        arena::{FileArenaSnapshot, FileNode, NodeStorage, StringPool, precompute_dir_counts},
        stats::StatsChart,
    };

    #[test]
    fn test_is_descendant() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let d_id = pool.get_or_insert(b"dir");
        let f_id = pool.get_or_insert(b"file");
        let nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(d_id, Some(0), true, false, 0, 0),
            FileNode::new(f_id, Some(1), false, false, 0, 0),
        ];

        assert!(is_descendant(&nodes, 2, 1));
        assert!(is_descendant(&nodes, 2, 0));
        assert!(is_descendant(&nodes, 1, 0));
        assert!(is_descendant(&nodes, 2, 2));
        assert!(!is_descendant(&nodes, 1, 2));
    }

    #[test]
    fn test_get_selection_roots() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let d_id = pool.get_or_insert(b"dir");
        let f_id = pool.get_or_insert(b"file");
        let nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(d_id, Some(0), true, false, 0, 0),
            FileNode::new(f_id, Some(1), false, false, 0, 0),
        ];

        let mut selected = std::collections::HashSet::new();
        selected.insert(1);
        selected.insert(2);

        let roots = get_selection_roots(&nodes, &selected);
        assert_eq!(roots.len(), 1);
        assert!(roots.contains(&1));
    }

    #[allow(clippy::float_cmp)]
    #[test]
    fn test_worst_aspect_ratio() {
        assert_eq!(worst_aspect_ratio(&[], 10.0), f64::INFINITY);
        assert_eq!(worst_aspect_ratio(&[10.0], 0.0), f64::INFINITY);

        let ratio = worst_aspect_ratio(&[10.0], 5.0);
        assert_eq!(ratio, 2.5);
    }

    #[test]
    fn test_treemap_compute_empty() {
        let pool = StringPool::new();
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(vec![])),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(vec![]),
        };
        let mut chart = TreemapChart::new();
        let blocks = chart.compute(&snapshot);
        assert!(blocks.is_empty());
    }

    #[allow(clippy::float_cmp)]
    #[test]
    fn test_treemap_compute_standard() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let f1_id = pool.get_or_insert(b"f1.png");

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[0].size = 1000;
        nodes[1].size = 1000;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = TreemapChart::new();
        chart.last_rect =
            Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::vec2(100.0, 100.0));
        let blocks = chart.compute(&snapshot);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].node_idx, 1);
        assert_eq!(blocks[0].rect.width(), 100.0);
        assert_eq!(blocks[0].rect.height(), 100.0);
    }

    #[allow(clippy::float_cmp)]
    #[test]
    fn test_treemap_zoom_subfolder() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let d1_id = pool.get_or_insert(b"dir1");
        let d2_id = pool.get_or_insert(b"dir2");
        let f1_id = pool.get_or_insert(b"f1.txt");
        let f2_id = pool.get_or_insert(b"f2.txt");

        // root -> dir1, dir2
        // dir1 -> f1.txt
        // dir2 -> f2.txt
        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(d1_id, Some(0), true, false, 0, 0),
            FileNode::new(d2_id, Some(0), true, false, 0, 0),
            FileNode::new(f1_id, Some(1), false, false, 0, 0),
            FileNode::new(f2_id, Some(2), false, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[1].first_child = 3;
        nodes[2].first_child = 4;
        nodes[0].size = 1000;
        nodes[1].size = 600;
        nodes[2].size = 400;
        nodes[3].size = 600;
        nodes[4].size = 400;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        // When zoomed to dir1 (index 1), only f1.txt (index 3) should be laid out, taking 100% of the canvas
        let mut chart = TreemapChart::new();
        chart.zoom_root = 1;
        chart.last_rect =
            Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::vec2(200.0, 200.0));
        let blocks = chart.compute(&snapshot);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].node_idx, 3);
        assert_eq!(blocks[0].rect.width(), 200.0);
        assert_eq!(blocks[0].rect.height(), 200.0);
    }

    #[test]
    fn test_treemap_zoom_invalid_bounds_fallback() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let f_id = pool.get_or_insert(b"file.txt");

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f_id, Some(0), false, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[0].size = 500;
        nodes[1].size = 500;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = TreemapChart::new();
        chart.zoom_root = 9999; // Out-of-bounds index
        chart.last_rect =
            Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::vec2(100.0, 100.0));
        let blocks = chart.compute(&snapshot);

        // Safely falls back to root (index 0)
        assert_eq!(chart.zoom_root, 0);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].node_idx, 1);
    }

    #[test]
    fn test_treemap_context_menu_target_resolution() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let d1_id = pool.get_or_insert(b"dir1");
        let f1_id = pool.get_or_insert(b"root_file.txt");
        let f2_id = pool.get_or_insert(b"sub_file.txt");

        // root(0) -> dir1(1), root_file.txt(2)
        // dir1(1) -> sub_file.txt(3)
        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(d1_id, Some(0), true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 0, 0),
            FileNode::new(f2_id, Some(1), false, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[1].first_child = 3;
        nodes[0].size = 1000;
        nodes[1].size = 500;
        nodes[2].size = 500;
        nodes[3].size = 500;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = TreemapChart::new();
        assert_eq!(chart.zoom_root, 0);
        assert_eq!(chart.context_menu_target, None);

        // If context_menu_target is a root file (node 2), target is its parent (0 == zoom_root)
        chart.context_menu_target = Some(2);
        let node = &snapshot.nodes[2];
        let target = if node.is_directory() { 2 } else { node.parent };
        assert_eq!(target, 0);
        assert_eq!(target, chart.zoom_root); // Disabled when already at root

        // If context_menu_target is a directory in root (node 1), target is node 1
        chart.context_menu_target = Some(1);
        let node = &snapshot.nodes[1];
        let target = if node.is_directory() { 1 } else { node.parent };
        assert_eq!(target, 1);
        assert_ne!(target, chart.zoom_root); // Enabled to zoom into dir1
    }

    #[test]
    fn test_build_treemap_out_of_bounds_root_no_panic() {
        let pool = StringPool::new();
        let nodes: Vec<FileNode> = vec![];
        let config = TreemapConfig {
            nodes: &nodes,
            string_pool: &pool,
            max_depth: 20,
        };
        let mut blocks = Vec::new();
        // A stale node_idx into an empty arena must bail out, not panic.
        build_treemap(&config, 5, Rect::NOTHING, 0, &mut blocks);
        assert!(blocks.is_empty());
    }

    #[test]
    fn test_build_treemap_corrupt_child_index_no_panic() {
        let mut pool = StringPool::new();
        let r = pool.get_or_insert(b"r");
        let mut nodes = vec![FileNode::new(r, None, true, false, 0, 0)];
        nodes[0].size = 1000;
        nodes[0].first_child = 999_999; // out-of-bounds sibling — must not panic
        let config = TreemapConfig {
            nodes: &nodes,
            string_pool: &pool,
            max_depth: 20,
        };
        let mut blocks = Vec::new();
        let rect = Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::vec2(100.0, 100.0));
        build_treemap(&config, 0, rect, 0, &mut blocks);
        // No valid children reachable → root rendered as a single fallback block.
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].node_idx, 0);
    }

    #[test]
    fn test_build_treemap_happy_path_unchanged() {
        let mut pool = StringPool::new();
        let r = pool.get_or_insert(b"r");
        let f = pool.get_or_insert(b"f.png");
        let mut nodes = vec![
            FileNode::new(r, None, true, false, 0, 0),
            FileNode::new(f, Some(0), false, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[0].size = 1000;
        nodes[1].size = 1000;
        let config = TreemapConfig {
            nodes: &nodes,
            string_pool: &pool,
            max_depth: 20,
        };
        let mut blocks = Vec::new();
        let rect = Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::vec2(100.0, 100.0));
        build_treemap(&config, 0, rect, 0, &mut blocks);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].node_idx, 1);
    }

    #[test]
    fn test_treemap_area_proportional_to_size() {
        // Child areas scale with size: 300 vs 100 in a 400x400 rect → ~3:1 block areas.
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let f1_id = pool.get_or_insert(b"big.bin");
        let f2_id = pool.get_or_insert(b"small.bin");

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 0, 0),
            FileNode::new(f2_id, Some(0), false, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[0].size = 400;
        nodes[1].size = 300;
        nodes[2].size = 100;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = TreemapChart::new();
        chart.last_rect =
            Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::vec2(400.0, 400.0));
        let blocks = chart.compute(&snapshot);

        assert_eq!(blocks.len(), 2);
        let area_of = |idx: u32| -> f32 {
            blocks
                .iter()
                .find(|b| b.node_idx == idx)
                .map_or(0.0, |b| b.rect.width() * b.rect.height())
        };
        let big = area_of(1);
        let small = area_of(2);
        assert!(big > 0.0 && small > 0.0);
        let ratio = big / small;
        assert!(
            (ratio - 3.0).abs() / 3.0 < 0.05,
            "area ratio {ratio} deviates from 3:1"
        );
    }

    #[test]
    fn test_treemap_zero_size_child_gets_no_block() {
        // Zero-size children are excluded from the layout entirely.
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let f1_id = pool.get_or_insert(b"f1.png");
        let f2_id = pool.get_or_insert(b"f2.png");

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 0, 0),
            FileNode::new(f2_id, Some(0), false, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[0].size = 100;
        nodes[1].size = 100;
        nodes[2].size = 0;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = TreemapChart::new();
        chart.last_rect =
            Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::vec2(100.0, 100.0));
        let blocks = chart.compute(&snapshot);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].node_idx, 1);
        assert!(blocks.iter().all(|b| b.node_idx != 2));
    }

    #[allow(clippy::float_cmp)]
    #[test]
    fn test_worst_aspect_ratio_degenerate_inputs() {
        assert_eq!(worst_aspect_ratio(&[], 10.0), f64::INFINITY);
        assert_eq!(worst_aspect_ratio(&[10.0], 0.0), f64::INFINITY);
        assert_eq!(worst_aspect_ratio(&[10.0], -5.0), f64::INFINITY);
        assert_eq!(worst_aspect_ratio(&[0.0, 0.0], 5.0), f64::INFINITY);
    }

    #[test]
    fn test_get_selection_roots_oob_and_disjoint() {
        // root(0) → dir_a(1) → file(3); root(0) → dir_b(2).
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let a_id = pool.get_or_insert(b"dir_a");
        let b_id = pool.get_or_insert(b"dir_b");
        let f_id = pool.get_or_insert(b"file");
        let nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(a_id, Some(0), true, false, 0, 0),
            FileNode::new(b_id, Some(0), true, false, 0, 0),
            FileNode::new(f_id, Some(1), false, false, 0, 0),
        ];

        let mut selected = std::collections::HashSet::new();
        selected.insert(1);
        selected.insert(2);
        selected.insert(3);
        selected.insert(999_999); // out of bounds — must be skipped, not panic

        let roots = get_selection_roots(&nodes, &selected);
        assert_eq!(roots.len(), 2);
        assert!(roots.contains(&1));
        assert!(roots.contains(&2));
        // Node 3 sits under selected node 1, so it is not a root.
        assert!(!roots.contains(&3));
    }

    #[test]
    fn test_is_descendant_edge_cases() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let a_id = pool.get_or_insert(b"dir_a");
        let b_id = pool.get_or_insert(b"dir_b");
        let nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(a_id, Some(0), true, false, 0, 0),
            FileNode::new(b_id, Some(0), true, false, 0, 0),
        ];

        assert!(is_descendant(&nodes, 1, 1)); // reflexive
        assert!(!is_descendant(&nodes, 1, 2)); // not a descendant of its own sibling
        assert!(!is_descendant(&nodes, 2, 1));
        assert!(!is_descendant(&nodes, 999_999, 0)); // out-of-bounds child → false
    }
}
