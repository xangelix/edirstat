use std::cell::RefCell;

use ahash::HashMap;
use compact_str::CompactString;
use eframe::egui::{self, Color32, FontId, Rect, pos2, vec2};
use fluent_zero::t;
use smallvec::SmallVec;

use super::{StatComponent, StatContext, StatsChart};
use crate::{
    arena::{FileNode, NO_INDEX, StringPool},
    colors,
};

const TRUNCATE_DEPTH: usize = 30000;
const PIXEL_PRECISION_LIMIT: f32 = 0.2;

/// How many levels of folders under the map's root get a strip with their name.
const HEADER_DEPTH: usize = 2;
/// The height of a folder's name strip.
const HEADER_HEIGHT: f32 = 18.0;
/// The space between a named folder's edge and its contents.
const HEADER_INSET: f32 = 2.0;
/// The smallest folder that gets a name strip.
const HEADER_MIN_SIZE: egui::Vec2 = vec2(70.0, 44.0);
/// The smallest block that gets a name and a size.
const LABEL_MIN_SIZE: egui::Vec2 = vec2(78.0, 34.0);
/// The files a folder's main extension is told from: enough to be right, and few enough to look
/// up while the window is resized.
const DOMINANT_SAMPLE: usize = 256;

pub struct TreemapBlock {
    pub rect: Rect,
    /// The file or folder, or the folder that `rest` is of.
    pub node_idx: u32,
    pub color: Color32,
    /// Set where the block stands for the files of a folder that are too small to show.
    rest: Option<Rest>,
}

/// The files in a folder that share one block.
#[derive(Clone, Copy)]
struct Rest {
    files: u64,
    size: u64,
}

impl TreemapBlock {
    const fn new(rect: Rect, node_idx: u32, color: Color32) -> Self {
        Self {
            rect,
            node_idx,
            color,
            rest: None,
        }
    }
}

/// What the colors of the labeled treemap tell apart.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ColorBy {
    /// The largest file extensions.
    #[default]
    Type,
    /// When files last changed.
    Age,
    /// The largest folders at the map's top.
    Folder,
}

impl ColorBy {
    pub const ALL: [Self; 3] = [Self::Type, Self::Age, Self::Folder];

    #[must_use]
    pub fn label(self) -> std::borrow::Cow<'static, str> {
        match self {
            Self::Type => t!("color-by-type"),
            Self::Age => t!("color-by-age"),
            Self::Folder => t!("color-by-folder"),
        }
    }
}

/// A color in the treemap's legend.
pub struct LegendEntry {
    pub name: String,
    pub color: Color32,
    pub size: u64,
    /// The folder it stands for, if it is one.
    pub node_idx: Option<u32>,
}

/// The folders that [`ColorBy::Folder`] gives colors to.
#[derive(Default)]
struct TopFolders {
    /// The folder they are in: the map's root, or the first one below it with more than one entry.
    parent: u32,
    /// The largest, by rank.
    ranked: Vec<u32>,
}

/// The age band of a file changed at `modified`, in days before `now`; `None` without a date.
fn age_band(modified: u32, now: u32) -> Option<usize> {
    const DAY: u32 = 24 * 60 * 60;
    if modified == 0 {
        return None;
    }
    let days = now.saturating_sub(modified) / DAY;
    let band = [31, 183, 365, 730].iter().position(|&limit| days <= limit);
    Some(band.unwrap_or(colors::AGE_BANDS - 1))
}

fn age_band_name(band: Option<usize>) -> std::borrow::Cow<'static, str> {
    match band {
        Some(0) => t!("age-month"),
        Some(1) => t!("age-half-year"),
        Some(2) => t!("age-year"),
        Some(3) => t!("age-two-years"),
        Some(_) => t!("age-older"),
        None => t!("age-unknown"),
    }
}

/// A folder's name strip, above its contents.
struct FolderHeader {
    /// The strip itself, which stands for the folder under the pointer.
    strip: TreemapBlock,
    /// The folder, its strip included.
    full: Rect,
    top_level: bool,
    name: String,
    size: String,
}

/// The text on a block large enough for it.
struct BlockLabel {
    rect: Rect,
    ink: Color32,
    name: String,
    /// The size, and for a folder drawn as one block, how many files it holds.
    lines: SmallVec<[String; 2]>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TreemapStyle {
    /// One color a block, with a thin gap between blocks.
    #[default]
    Flat,
    VerticalGradient,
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
    /// Whether the context menu offers to scan a folder on its own.
    pub can_scan: bool,
    /// The folder picked for that, for the app to take.
    pub scan_request: Option<u32>,
    headers: Vec<FolderHeader>,
    labels: Vec<BlockLabel>,
    /// The folders drawn as one block, whose files are too small to show.
    folder_blocks: Vec<Rect>,
    /// Folders' main extensions, for the snapshot at `last_snapshot_ptr`.
    dominant: RefCell<HashMap<u32, CompactString>>,
    last_color_generation: u64,
    /// What the colors tell apart, outside the classic look.
    pub color_by: ColorBy,
    last_color_by: ColorBy,
    top_folders: TopFolders,
    /// The time ages are told from: when the map was opened.
    now: u32,
    legend: Vec<LegendEntry>,
    /// What `legend` was made from: the snapshot, the zoom, the colors' meaning and generation.
    legend_of: (usize, u32, ColorBy, u64),
}

impl TreemapStyle {
    /// The styles the classic treemap has always had.
    pub const CLASSIC: [Self; 4] = [
        Self::VerticalGradient,
        Self::OffsetVerticalGradient,
        Self::DiagonalGradient,
        Self::Cushion,
    ];
}

impl TreemapChart {
    #[must_use]
    pub fn new() -> Self {
        Self {
            cached_blocks: Vec::new(),
            last_snapshot_ptr: 0,
            last_rect: Rect::NOTHING,
            draw_borders: false,
            style: TreemapStyle::default(),
            zoom_root: 0,
            last_zoom_root: 0,
            context_menu_target: None,
            can_scan: false,
            scan_request: None,
            headers: Vec::new(),
            labels: Vec::new(),
            folder_blocks: Vec::new(),
            dominant: RefCell::default(),
            last_color_generation: 0,
            color_by: ColorBy::default(),
            last_color_by: ColorBy::default(),
            top_folders: TopFolders::default(),
            now: crate::time_utils::unix_timestamp_now(),
            legend: Vec::new(),
            legend_of: (0, 0, ColorBy::default(), 0),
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

        let config = TreemapConfig::new(&snapshot.nodes, &snapshot.string_pool);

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

        self.check_zoom(snapshot);

        let needs_rebuild = self.cached_blocks.is_empty()
            || snapshot_ptr != self.last_snapshot_ptr
            || rect != self.last_rect
            || self.zoom_root != self.last_zoom_root
            || self.last_color_generation != colors::color_generation()
            || self.color_by != self.last_color_by;

        if needs_rebuild {
            if snapshot_ptr != self.last_snapshot_ptr {
                self.dominant.borrow_mut().clear();
                self.now = crate::time_utils::unix_timestamp_now();
            }
            let classic = colors::is_classic_treemap();
            let mut blocks = Vec::new();
            let headers = if snapshot.nodes.is_empty() {
                Vec::new()
            } else {
                self.top_folders = if !classic && self.color_by == ColorBy::Folder {
                    top_folders(&snapshot.nodes, self.zoom_root)
                } else {
                    TopFolders::default()
                };
                let config = TreemapConfig {
                    folders: (!classic).then(|| FolderLooks {
                        headers: RefCell::default(),
                        dominant: &self.dominant,
                        color_by: self.color_by,
                        top: &self.top_folders,
                        now: self.now,
                    }),
                    ..TreemapConfig::new(&snapshot.nodes, &snapshot.string_pool)
                };
                build_treemap(&config, self.zoom_root, rect, 0, &mut blocks);
                config
                    .folders
                    .map_or_default(|folders| folders.headers.into_inner())
            };

            // Safety cap to prevent GPU staging buffer overflows on massive directories
            if blocks.len() > TRUNCATE_DEPTH {
                blocks.truncate(TRUNCATE_DEPTH);
            }

            if classic {
                self.labels.clear();
                self.folder_blocks.clear();
            } else {
                self.labels = block_labels(snapshot, &blocks);
                self.folder_blocks = blocks
                    .iter()
                    .filter(|block| {
                        block.rest.is_some()
                            || snapshot.nodes[block.node_idx as usize].is_directory()
                    })
                    .map(|block| block.rect)
                    .filter(|rect| rect.width() > 24.0 && rect.height() > 24.0)
                    .collect();
            }
            self.headers = headers;
            self.cached_blocks = blocks;
            self.last_color_generation = colors::color_generation();
            self.last_snapshot_ptr = snapshot_ptr;
            self.last_rect = rect;
            self.last_color_by = self.color_by;
            self.last_zoom_root = self.zoom_root;
        }

        let painter = ui.painter_at(rect);
        let background = if colors::is_classic_treemap() {
            Color32::BLACK
        } else {
            colors::get_bg_panel()
        };
        painter.rect_filled(rect, 0.0, background);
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
            // A folder's name strip stands for the folder; the innermost one is the last.
            if hovered_block.is_none() {
                hovered_block = self
                    .headers
                    .iter()
                    .rev()
                    .map(|header| &header.strip)
                    .find(|strip| strip.rect.contains(pos));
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
                TreemapStyle::Flat => {
                    if !draw_border && render_rect.width().min(render_rect.height()) > 4.0 {
                        render_rect = render_rect.shrink(0.5);
                    }
                    combined_mesh.add_colored_rect(render_rect, fill_color);
                }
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
        for rect in &self.folder_blocks {
            hatch(&painter, rect.shrink(1.0));
        }
        self.draw_labels(&painter);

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
            let named = self
                .headers
                .iter()
                .find(|header| std::ptr::eq(&raw const header.strip, block));
            let hover_rect = named.map_or(block.rect, |header| header.full);
            let hover_stroke_color = if colors::get_current_theme() == colors::AppTheme::Light {
                eframe::egui::Color32::BLACK
            } else {
                colors::COLOR_WHITE
            };
            let stroke = eframe::egui::Stroke::new(1.5f32, hover_stroke_color);
            painter.rect(
                hover_rect,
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
                // The folder that fills the map is left alone: a frame around all of it says nothing.
                if let Some(&root_idx) = context.selected_nodes.iter().next()
                    && root_idx != self.zoom_root
                {
                    let mut target_rect: Option<eframe::egui::Rect> = None;

                    for block in &self.cached_blocks {
                        if is_descendant(&snapshot.nodes, block.node_idx, root_idx) {
                            match target_rect {
                                None => target_rect = Some(block.rect),
                                Some(ref mut r) => *r = r.union(block.rect),
                            }
                        }
                    }

                    // A named folder is all of its frame, name included.
                    let named = self.headers.iter().find(|h| h.strip.node_idx == root_idx);
                    if let Some(rect) = named.map(|header| header.full).or(target_rect) {
                        draw_selection_outline(&painter, rect);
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
                    draw_selection_outline(&painter, rect);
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

                        if target != 0
                            && self.can_scan
                            && ui.button(format!("🎯 {}", t!("op-scan-folder"))).clicked()
                        {
                            self.scan_request = Some(target);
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

        // Not over the menu that a right-click has just opened beside the pointer
        if let Some(block) = hovered_block
            && !eframe::egui::Popup::is_any_open(ui.ctx())
        {
            let small_files = block.rest.map(|rest| (files_text(rest.files), rest.size));
            super::hover_card::Hovered::new(snapshot, block.node_idx, small_files, block.color)
                .show(ui);
        }
    }
}

/// Outlines the selection: still, so an idle window has nothing to redraw.
fn draw_selection_outline(painter: &eframe::egui::Painter, rect: eframe::egui::Rect) {
    let (line, edge) = colors::get_selection_outline();
    for (width, color) in [(4.0f32, edge), (2.0f32, line)] {
        painter.rect_stroke(
            rect,
            0.0,
            eframe::egui::Stroke::new(width, color),
            eframe::egui::StrokeKind::Inside,
        );
    }
}

/// The text on a block's `ink`, cut with an ellipsis past `width`.
fn paint_text(
    painter: &egui::Painter,
    pos: egui::Pos2,
    width: f32,
    text: &str,
    font: FontId,
    color: Color32,
) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let galley = painter.layout_job(job);
    painter.galley(pos, galley, color);
}

/// Diagonal lines over a folder drawn as one block: many files, none of them shown.
fn hatch(painter: &egui::Painter, rect: Rect) {
    const STEP: f32 = 7.0;
    let stroke = egui::Stroke::new(1.2, Color32::from_black_alpha(64));
    let lines = ((rect.width() + rect.height()) / STEP) as usize;
    for line in 1..=lines {
        #[allow(clippy::cast_precision_loss)]
        let offset = line as f32 * STEP;
        // From the left or bottom edge up to the top or right one
        let from = if offset < rect.height() {
            pos2(rect.left(), rect.top() + offset)
        } else {
            pos2(rect.left() + offset - rect.height(), rect.bottom())
        };
        let to = if offset < rect.width() {
            pos2(rect.left() + offset, rect.top())
        } else {
            pos2(rect.right(), rect.top() + offset - rect.width())
        };
        painter.line_segment([from, to], stroke);
    }
}

/// "1,234 files", in the interface's language.
fn files_text(count: u64) -> String {
    let text = crate::gui::explorer::format_with_commas(count);
    t!("extensions-hover-files", { "n" => count, "count" => text }).into_owned()
}

fn format_size(bytes: u64) -> String {
    prettier_bytes::ByteFormatter::new()
        .format(bytes)
        .to_string()
}

/// The names and sizes of the blocks that have room for them.
fn block_labels(
    snapshot: &crate::arena::FileArenaSnapshot,
    blocks: &[TreemapBlock],
) -> Vec<BlockLabel> {
    blocks
        .iter()
        .filter(|block| {
            block.rect.width() >= LABEL_MIN_SIZE.x && block.rect.height() >= LABEL_MIN_SIZE.y
        })
        .map(|block| {
            let node = &snapshot.nodes[block.node_idx as usize];
            let mut lines = SmallVec::new();
            if let Some(rest) = block.rest {
                lines.push(format_size(rest.size));
                return BlockLabel {
                    rect: block.rect,
                    ink: colors::ink_on(block.color),
                    name: files_text(rest.files),
                    lines,
                };
            }
            lines.push(format_size(node.size));
            if node.is_directory() && block.rect.height() >= LABEL_MIN_SIZE.y + 14.0 {
                lines.push(files_text(u64::from(node.file_count())));
            }
            BlockLabel {
                rect: block.rect,
                ink: colors::ink_on(block.color),
                name: snapshot
                    .string_pool
                    .get(node.name_id)
                    .unwrap_or("")
                    .to_owned(),
                lines,
            }
        })
        .collect()
}

impl TreemapChart {
    /// Zooms out of a folder that this snapshot doesn't have, or that is empty.
    fn check_zoom(&mut self, snapshot: &crate::arena::FileArenaSnapshot) {
        let zoomed = snapshot.nodes.get(self.zoom_root as usize);
        if !zoomed.is_some_and(|node| node.size > 0 && node.is_directory()) {
            self.zoom_root = 0;
        }
    }

    /// What the map's colors mean, by age or by folder; empty by type, which has the list of
    /// extensions. It can be asked for before the map is drawn.
    pub fn legend(&mut self, snapshot: &crate::arena::FileArenaSnapshot) -> &[LegendEntry] {
        self.check_zoom(snapshot);
        // It only depends on what is on the map, not on its size
        let legend_of = (
            std::sync::Arc::as_ptr(&snapshot.nodes) as usize,
            self.zoom_root,
            self.color_by,
            colors::color_generation(),
        );
        if self.legend_of != legend_of {
            if self.color_by == ColorBy::Folder && !snapshot.nodes.is_empty() {
                self.top_folders = top_folders(&snapshot.nodes, self.zoom_root);
            }
            if self.last_snapshot_ptr != legend_of.0 {
                self.now = crate::time_utils::unix_timestamp_now();
            }
            self.legend = self.build_legend(snapshot);
            self.legend_of = legend_of;
        }
        &self.legend
    }

    fn build_legend(&self, snapshot: &crate::arena::FileArenaSnapshot) -> Vec<LegendEntry> {
        let nodes = &snapshot.nodes;
        let Some(root) = nodes.get(self.zoom_root as usize) else {
            return Vec::new();
        };
        match self.color_by {
            ColorBy::Type => Vec::new(),
            ColorBy::Age => {
                let mut sizes = [0u64; colors::AGE_BANDS + 1];
                let mut add = |node: &FileNode| {
                    if !node.is_directory() {
                        let band = age_band(node.modified_timestamp, self.now);
                        sizes[band.unwrap_or(colors::AGE_BANDS)] += node.size;
                    }
                };
                if self.zoom_root == 0 {
                    nodes.iter().for_each(&mut add);
                } else {
                    let mut stack = vec![self.zoom_root];
                    while let Some(folder) = stack.pop() {
                        for idx in children(nodes, folder) {
                            let node = &nodes[idx as usize];
                            add(node);
                            if node.is_directory() {
                                stack.push(idx);
                            }
                        }
                    }
                }
                (0..sizes.len())
                    .map(|band| (Some(band).filter(|&b| b < colors::AGE_BANDS), sizes[band]))
                    // Files without a date are only worth a mention if there are any
                    .filter(|&(band, size)| band.is_some() || size > 0)
                    .map(|(band, size)| LegendEntry {
                        name: age_band_name(band).into_owned(),
                        color: age_color(band),
                        size,
                        node_idx: None,
                    })
                    .collect()
            }
            ColorBy::Folder => {
                let mut rest = root.size;
                let mut legend: Vec<LegendEntry> = Vec::new();
                for (rank, &idx) in self.top_folders.ranked.iter().enumerate() {
                    let node = &nodes[idx as usize];
                    rest = rest.saturating_sub(node.size);
                    legend.push(LegendEntry {
                        name: snapshot
                            .string_pool
                            .get(node.name_id)
                            .unwrap_or("")
                            .to_owned(),
                        color: colors::get_folder_color(rank),
                        size: node.size,
                        node_idx: Some(idx),
                    });
                }
                if rest > 0 {
                    legend.push(LegendEntry {
                        name: t!("extensions-other").into_owned(),
                        color: colors::get_ext_other_color(),
                        size: rest,
                        node_idx: None,
                    });
                }
                legend
            }
        }
    }

    fn draw_labels(&self, painter: &egui::Painter) {
        use crate::gui::fonts::semibold;

        for label in &self.labels {
            let width = label.rect.width() - 12.0;
            let mut pos = label.rect.min + vec2(6.0, 4.0);
            paint_text(painter, pos, width, &label.name, semibold(11.5), label.ink);
            pos.y += 15.0;
            for line in &label.lines {
                // Half a number says something else, so a line is there in full or not at all
                let font = FontId::proportional(11.0);
                let galley = painter.layout_no_wrap(line.clone(), font, label.ink);
                if galley.size().x > width {
                    continue;
                }
                painter.galley(pos, galley, label.ink);
                pos.y += 14.0;
            }
        }

        let visuals = painter.ctx().global_style().visuals.clone();
        for header in &self.headers {
            let strip = header.strip.rect;
            let mut name_width = strip.width() - 10.0;
            if strip.width() > 140.0 {
                let size = painter.layout_no_wrap(
                    header.size.clone(),
                    FontId::proportional(11.0),
                    visuals.weak_text_color(),
                );
                name_width -= size.size().x + 8.0;
                let at = pos2(strip.right() - 5.0 - size.size().x, strip.top() + 2.0);
                painter.galley(at, size, visuals.weak_text_color());
            }
            let (font, color) = if header.top_level {
                (semibold(11.5), visuals.strong_text_color())
            } else {
                (FontId::proportional(11.5), visuals.text_color())
            };
            let at = strip.min + vec2(5.0, 1.5);
            paint_text(painter, at, name_width, &header.name, font, color);
        }
    }
}

struct TreemapConfig<'a> {
    nodes: &'a [FileNode],
    string_pool: &'a StringPool,
    max_depth: usize,
    /// How folders show, for a map on screen; without it, only blocks are laid out.
    folders: Option<FolderLooks<'a>>,
}

struct FolderLooks<'a> {
    headers: RefCell<Vec<FolderHeader>>,
    dominant: &'a RefCell<HashMap<u32, CompactString>>,
    color_by: ColorBy,
    top: &'a TopFolders,
    now: u32,
}

impl<'a> TreemapConfig<'a> {
    const fn new(nodes: &'a [FileNode], string_pool: &'a StringPool) -> Self {
        Self {
            nodes,
            string_pool,
            max_depth: 20,
            folders: None,
        }
    }

    fn name(&self, node_idx: u32) -> &'a str {
        self.string_pool
            .get(self.nodes[node_idx as usize].name_id)
            .unwrap_or("")
    }

    /// The color of a node drawn as one block: its extension's, or, for a folder, that of the
    /// extension that fills most of it. By age or by folder, the same goes for those.
    fn color(&self, node_idx: u32) -> Color32 {
        let node = &self.nodes[node_idx as usize];
        let Some(folders) = &self.folders else {
            return if node.is_directory() {
                colors::get_treemap_dir_color(self.name(node_idx))
            } else {
                colors::get_color_for_extension(crate::arena::get_ext_slice(self.name(node_idx)))
            };
        };
        match folders.color_by {
            ColorBy::Type if !node.is_directory() => {
                colors::get_color_for_extension(crate::arena::get_ext_slice(self.name(node_idx)))
            }
            ColorBy::Type => {
                let mut dominant = folders.dominant.borrow_mut();
                let ext = dominant
                    .entry(node_idx)
                    .or_insert_with(|| dominant_extension(self, node_idx));
                colors::get_color_for_extension(ext)
            }
            ColorBy::Age if !node.is_directory() => {
                age_color(age_band(node.modified_timestamp, folders.now))
            }
            ColorBy::Age => age_color(dominant_age(self, node_idx, folders.now)),
            ColorBy::Folder => {
                let up = |&idx: &u32| self.nodes.get(idx as usize)?.parent_opt();
                let top = std::iter::successors(Some(node_idx), up)
                    .find(|&idx| self.nodes[idx as usize].parent == folders.top.parent);
                let rank = top.and_then(|top| {
                    let mut ranked = folders.top.ranked.iter();
                    ranked.position(|&folder| folder == top)
                });
                colors::get_folder_color(rank.unwrap_or(usize::MAX))
            }
        }
    }

    /// The only child of a folder, if it has just one with anything in it.
    fn only_child(&self, node_idx: u32) -> Option<u32> {
        let mut only = None;
        let mut curr = self.nodes[node_idx as usize].first_child;
        while let Some(node) = self.nodes.get(curr as usize) {
            if node.size > 0 && only.replace(curr).is_some() {
                return None;
            }
            curr = node.next_sibling;
        }
        only
    }

    /// Gives a folder its name strip if it is near the top and large enough; the rect left for
    /// its contents.
    fn add_header(&self, node_idx: u32, rect: Rect, depth: usize) -> Rect {
        let Some(folders) = &self.folders else {
            return rect;
        };
        let too_small = rect.width() < HEADER_MIN_SIZE.x || rect.height() < HEADER_MIN_SIZE.y;
        if depth == 0 || depth > HEADER_DEPTH || too_small {
            return rect;
        }
        let strip = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER_HEIGHT));
        folders.headers.borrow_mut().push(FolderHeader {
            strip: TreemapBlock::new(strip, node_idx, Color32::TRANSPARENT),
            full: rect,
            top_level: depth == 1,
            name: self.name(node_idx).to_owned(),
            size: format_size(self.nodes[node_idx as usize].size),
        });
        Rect::from_min_max(
            pos2(rect.left() + HEADER_INSET, strip.bottom()),
            pos2(rect.right() - HEADER_INSET, rect.bottom() - HEADER_INSET),
        )
    }
}

/// Calls `visit` with the first [`DOMINANT_SAMPLE`] entries of a folder that are files.
fn sample_files(config: &TreemapConfig, folder: u32, mut visit: impl FnMut(u32, &FileNode)) {
    let mut stack = vec![config.nodes[folder as usize].first_child];
    let mut seen = 0;
    while let Some(idx) = stack.pop() {
        let Some(node) = config.nodes.get(idx as usize) else {
            continue; // NO_INDEX, or a stale index
        };
        seen += 1;
        if seen > DOMINANT_SAMPLE {
            break;
        }
        stack.push(node.next_sibling);
        if node.is_directory() {
            stack.push(node.first_child);
        } else {
            visit(idx, node);
        }
    }
}

/// The extension that takes most of a folder, from its first [`DOMINANT_SAMPLE`] entries.
fn dominant_extension(config: &TreemapConfig, folder: u32) -> CompactString {
    let mut sizes: HashMap<CompactString, u64> = HashMap::default();
    sample_files(config, folder, |idx, node| {
        let ext = crate::arena::get_ext_slice(config.name(idx));
        crate::arena::with_lowercase_ext(ext, |ext| {
            *sizes.entry(CompactString::new(ext)).or_default() += node.size;
        });
    });
    sizes
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map_or_else(
            || CompactString::new(crate::arena::NO_EXTENSION),
            |(ext, _)| ext,
        )
}

/// The age band that takes most of a folder, from its first [`DOMINANT_SAMPLE`] entries.
fn dominant_age(config: &TreemapConfig, folder: u32, now: u32) -> Option<usize> {
    let mut sizes = [0u64; colors::AGE_BANDS + 1];
    sample_files(config, folder, |_, node| {
        let band = age_band(node.modified_timestamp, now).unwrap_or(colors::AGE_BANDS);
        sizes[band] += node.size;
    });
    let most = (0..sizes.len()).rev().max_by_key(|&band| sizes[band])?;
    (most < colors::AGE_BANDS).then_some(most)
}

fn age_color(band: Option<usize>) -> Color32 {
    colors::get_age_color(band.unwrap_or(usize::MAX))
}

/// The entries of a folder.
fn children(nodes: &[FileNode], folder: u32) -> impl Iterator<Item = u32> {
    let known = |idx: u32| ((idx as usize) < nodes.len()).then_some(idx);
    let first = nodes
        .get(folder as usize)
        .map_or(NO_INDEX, |n| n.first_child);
    std::iter::successors(known(first), move |&idx| {
        known(nodes[idx as usize].next_sibling)
    })
}

/// The largest folders under the map's root, or under the first folder below it that holds more
/// than another folder.
fn top_folders(nodes: &[FileNode], root: u32) -> TopFolders {
    let mut parent = root;
    for _ in 0..64 {
        let mut filled = children(nodes, parent).filter(|&idx| nodes[idx as usize].size > 0);
        match (filled.next(), filled.next()) {
            (Some(only), None) if nodes[only as usize].is_directory() => parent = only,
            _ => break,
        }
    }
    let mut ranked: Vec<u32> = children(nodes, parent)
        .filter(|&idx| nodes[idx as usize].is_directory() && nodes[idx as usize].size > 0)
        .collect();
    ranked.sort_by_key(|&idx| std::cmp::Reverse(nodes[idx as usize].size));
    ranked.truncate(colors::RANKED_COLORS);
    TopFolders { parent, ranked }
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
        blocks.push(TreemapBlock::new(
            child_rect,
            child_idx,
            config.color(child_idx),
        ));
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

/// The block that stands for `entries`, the smallest ones of `folder`.
fn rest_block(config: &TreemapConfig, folder: u32, entries: &[u32], rect: Rect) -> TreemapBlock {
    let nodes = entries.iter().map(|&idx| &config.nodes[idx as usize]);
    let (mut files, mut size) = (0, 0);
    for node in nodes {
        files += if node.is_directory() {
            u64::from(node.file_count())
        } else {
            1
        };
        size += node.size;
    }
    // Their color is that of most of them; the first few are as good as any
    let mut colors: SmallVec<[(Color32, u64); 8]> = SmallVec::new();
    for &idx in entries.iter().take(DOMINANT_SAMPLE) {
        let (color, size) = (config.color(idx), config.nodes[idx as usize].size);
        match colors.iter_mut().find(|(known, _)| *known == color) {
            Some((_, total)) => *total += size,
            None => colors.push((color, size)),
        }
    }
    let color = colors
        .iter()
        .max_by_key(|(_, size)| *size)
        .map_or_else(|| config.color(folder), |&(color, _)| color);
    TreemapBlock {
        rest: Some(Rest { files, size }),
        ..TreemapBlock::new(rect, folder, color)
    }
}

fn build_treemap(
    config: &TreemapConfig,
    node_idx: u32,
    rect: Rect,
    depth: usize,
    blocks: &mut Vec<TreemapBlock>,
) {
    const MIN_AVG_CHILD_AREA: f64 = 16.0;
    /// The largest block, and the fewest, that are drawn as one when the rest are smaller yet.
    const REST_AREA: f64 = 28.0;
    const REST_COUNT: usize = 12;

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
        blocks.push(TreemapBlock::new(rect, node_idx, config.color(node_idx)));
        return;
    }

    // Folders that hold nothing but another folder or a file show as one, under the outer name.
    let mut inner = node_idx;
    if config.folders.is_some() {
        for _ in 0..config.max_depth {
            let Some(child) = config.only_child(inner) else {
                break;
            };
            if !config.nodes[child as usize].is_directory() {
                blocks.push(TreemapBlock::new(rect, child, config.color(child)));
                return;
            }
            inner = child;
        }
    }
    let node = &config.nodes[inner as usize];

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
        blocks.push(TreemapBlock::new(rect, node_idx, config.color(node_idx)));
        return;
    }

    let area = (rect.width() * rect.height()) as f64;

    #[allow(clippy::cast_precision_loss)]
    let avg_area_per_child = area / children.len() as f64;

    if avg_area_per_child < MIN_AVG_CHILD_AREA {
        blocks.push(TreemapBlock::new(rect, node_idx, config.color(node_idx)));
        return;
    }

    let rect = config.add_header(node_idx, rect, depth);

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
        // The rest of a folder's files, once they are too small to tell apart, are one block
        if config.folders.is_some()
            && child_areas[i] < REST_AREA
            && active_children.len() - i >= REST_COUNT
        {
            blocks.push(rest_block(
                config,
                node_idx,
                &active_children[i..],
                remaining_rect,
            ));
            break;
        }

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
        let config = TreemapConfig::new(&nodes, &pool);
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
        let config = TreemapConfig::new(&nodes, &pool);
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
        let config = TreemapConfig::new(&nodes, &pool);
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

    /// root/{big/{a.bin, b.bin}, outer/inner/only.txt}
    fn named_tree() -> (Vec<FileNode>, StringPool) {
        let mut pool = StringPool::new();
        let names = [
            "root", "big", "a.bin", "b.bin", "outer", "inner", "only.txt",
        ]
        .map(|name| pool.get_or_insert(name.as_bytes()));
        let node = |i: usize, parent: u32, size: u64, dir: bool, child: u32, next: u32| {
            let parent = (parent != NO_INDEX).then_some(parent);
            let mut node = FileNode::new(names[i], parent, dir, false, 0, 0);
            node.size = size;
            node.first_child = child;
            node.next_sibling = next;
            node
        };
        let nodes = vec![
            node(0, NO_INDEX, 400, true, 1, NO_INDEX),
            node(1, 0, 300, true, 2, 4),
            node(2, 1, 200, false, NO_INDEX, 3),
            node(3, 1, 100, false, NO_INDEX, NO_INDEX),
            node(4, 0, 100, true, 5, NO_INDEX),
            node(5, 4, 100, true, 6, NO_INDEX),
            node(6, 5, 100, false, NO_INDEX, NO_INDEX),
        ];
        (nodes, pool)
    }

    /// The labeled map's config, on a day 1,000 days into the epoch.
    fn config_by<'a>(
        nodes: &'a [FileNode],
        pool: &'a StringPool,
        color_by: ColorBy,
        dominant: &'a RefCell<HashMap<u32, CompactString>>,
        top: &'a TopFolders,
    ) -> TreemapConfig<'a> {
        TreemapConfig {
            folders: Some(FolderLooks {
                headers: RefCell::default(),
                dominant,
                color_by,
                top,
                now: 1000 * 86400,
            }),
            ..TreemapConfig::new(nodes, pool)
        }
    }

    #[test]
    fn folders_get_name_strips_that_their_files_stay_clear_of() {
        let (nodes, pool) = named_tree();
        let (dominant, top) = (RefCell::default(), TopFolders::default());
        let config = config_by(&nodes, &pool, ColorBy::Type, &dominant, &top);
        let rect = Rect::from_min_size(eframe::egui::Pos2::ZERO, vec2(400.0, 200.0));
        let mut blocks = Vec::new();
        build_treemap(&config, 0, rect, 0, &mut blocks);

        let headers = config
            .folders
            .as_ref()
            .map(|folders| folders.headers.borrow());
        let headers = headers.as_deref().map_or(&[][..], Vec::as_slice);
        // The root has none, and a folder with one file in it shows as that file.
        let names: Vec<&str> = headers.iter().map(|header| header.name.as_str()).collect();
        assert_eq!(names, ["big"]);
        let mut shown: Vec<u32> = blocks.iter().map(|block| block.node_idx).collect();
        shown.sort_unstable();
        assert_eq!(shown, [2, 3, 6]);

        for block in blocks.iter().filter(|block| block.node_idx != 6) {
            assert!(headers[0].full.contains_rect(block.rect));
            assert!(block.rect.top() >= headers[0].strip.rect.bottom());
        }
    }

    #[test]
    fn a_folder_drawn_as_one_block_takes_its_main_extension() {
        let (nodes, pool) = named_tree();
        let config = TreemapConfig::new(&nodes, &pool);
        assert_eq!(dominant_extension(&config, 0), "bin");
        assert_eq!(dominant_extension(&config, 4), "txt");
    }

    #[test]
    fn ages_fall_into_bands() {
        let day = 86400;
        let now = 1000 * day;
        let band = |days: u32| age_band(now - days * day, now);
        assert_eq!([0, 31, 32, 183].map(band), [0, 0, 1, 1].map(Some));
        assert_eq!([184, 365, 366, 730].map(band), [2, 2, 3, 3].map(Some));
        assert_eq!(band(731), Some(colors::AGE_BANDS - 1));
        // A clock that was ahead makes a file new; no date is no age
        assert_eq!(age_band(now + day, now), Some(0));
        assert_eq!(age_band(0, now), None);
    }

    #[test]
    fn blocks_take_the_color_of_their_age_or_of_their_folder() {
        let (mut nodes, pool) = named_tree();
        nodes[2].modified_timestamp = 999 * 86400; // the larger file in "big"
        nodes[3].modified_timestamp = 86400;
        let dominant = RefCell::default();
        let top = top_folders(&nodes, 0);
        assert_eq!((top.parent, top.ranked.as_slice()), (0, &[1, 4][..]));

        let by_age = config_by(&nodes, &pool, ColorBy::Age, &dominant, &top);
        assert_eq!(by_age.color(2), colors::get_age_color(0));
        assert_eq!(by_age.color(3), colors::get_age_color(3 + 1));
        assert_eq!(by_age.color(1), colors::get_age_color(0));
        assert_eq!(by_age.color(6), colors::get_ext_other_color());

        let by_folder = config_by(&nodes, &pool, ColorBy::Folder, &dominant, &top);
        assert_eq!(by_folder.color(3), colors::get_folder_color(0));
        assert_eq!(by_folder.color(6), colors::get_folder_color(1));
        assert_eq!(by_folder.color(0), colors::get_ext_other_color());

        // From inside "outer" there is only one folder on the way to its file
        let inside = top_folders(&nodes, 4);
        assert_eq!((inside.parent, inside.ranked.len()), (5, 0));
    }

    /// Before the map is drawn, too: the list beside it comes first.
    #[test]
    fn a_legend_adds_up_to_the_map() {
        let (mut nodes, pool) = named_tree();
        nodes[2].modified_timestamp = u32::MAX;
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::default(),
        };
        let mut chart = TreemapChart::new();
        for color_by in [ColorBy::Age, ColorBy::Folder] {
            for zoom_root in [0, 1] {
                chart.color_by = color_by;
                chart.zoom_root = zoom_root;
                let legend = chart.legend(&snapshot);
                let sum: u64 = legend.iter().map(|entry| entry.size).sum();
                assert_eq!(sum, snapshot.nodes[zoom_root as usize].size, "{color_by:?}");
            }
            // Zoomed into a folder that only the scan before had
            chart.zoom_root = 1_000;
            chart.legend_of.0 = 0;
            assert!(!chart.legend(&snapshot).is_empty(), "{color_by:?}");
            assert_eq!(chart.zoom_root, 0);
        }
    }

    #[test]
    fn files_too_small_to_tell_apart_share_a_block() {
        let mut pool = StringPool::new();
        let root = pool.get_or_insert(b"root");
        let name = pool.get_or_insert(b"a.bin");
        let mut nodes = vec![FileNode::new(root, None, true, false, 0, 0)];
        nodes[0].first_child = 1;
        // One large file and 400 small ones, a hundredth of the map between them
        for i in 1..=401 {
            let mut node = FileNode::new(name, Some(0), false, false, 0, 0);
            node.size = if i == 1 { 39_600 } else { 1 };
            node.next_sibling = if i == 401 { NO_INDEX } else { i + 1 };
            nodes[0].size += node.size;
            nodes.push(node);
        }
        let (dominant, top) = (RefCell::default(), TopFolders::default());
        let config = config_by(&nodes, &pool, ColorBy::Type, &dominant, &top);
        let rect = Rect::from_min_size(eframe::egui::Pos2::ZERO, vec2(400.0, 200.0));
        let mut blocks = Vec::new();
        build_treemap(&config, 0, rect, 0, &mut blocks);

        assert_eq!(blocks.len(), 2);
        let shared = blocks[1].rest.map(|rest| (rest.files, rest.size));
        assert_eq!((blocks[1].node_idx, shared), (0, Some((400, 400))));
        let area = |block: &TreemapBlock| block.rect.area();
        assert!((area(&blocks[1]) / area(&blocks[0]) - 400.0 / 39_600.0).abs() < 1e-3);
    }
}
