use std::cell::RefCell;

use eframe::egui::{self, Color32};

use crate::arena::with_lowercase_ext;

// --- Custom Theme Palette Constants ---

// UI Status Indicators
pub const COLOR_SCANNING: Color32 = Color32::from_rgb(139, 92, 246); // Purple/violet
pub const COLOR_SCAN_COMPLETE: Color32 = Color32::from_rgb(34, 197, 94); // Green

// Names of selected duplicates in the explorer, and the newest line of the timelines
pub const GLOW_INNER_CORE: Color32 = Color32::from_rgb(253, 181, 181); // Light red
pub const TREEMAP_DIR_FALLBACK: Color32 = Color32::from_rgb(97, 78, 56); // Warm wood brown fallback
pub const TREEMAP_BORDER_COLOR: Color32 = Color32::from_rgb(22, 24, 28);

// Deletion Modal
pub const DELETION_BORDER: Color32 = Color32::from_rgb(220, 38, 38); // Dark red
pub const DELETION_WARNING: Color32 = Color32::from_rgb(239, 68, 68); // Bright red

// Trash Modal
pub const TRASH_BORDER: Color32 = Color32::from_rgb(37, 99, 235); // Dark blue/indigo
pub const TRASH_WARNING: Color32 = Color32::from_rgb(96, 165, 250); // Light blue

// Directory Tree Guidelines
pub const INDENT_GUIDELINE: Color32 = Color32::from_gray(65);

// Glassmorphic Custom Canvas Styling
pub const BG_PANEL_SLATE: Color32 = Color32::from_rgb(17, 19, 26);
pub const BG_WINDOW_SLATE: Color32 = Color32::from_rgb(24, 27, 37);
pub const STROKE_BORDER_SLATE: Color32 = Color32::from_rgb(38, 42, 56);

// The brand's accent, the orange of the logo's "Stat": the main action and the selected row.
pub const ACCENT: Color32 = Color32::from_rgb(245, 158, 11);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(251, 180, 60);
/// Text on [`ACCENT`].
pub const ON_ACCENT: Color32 = Color32::from_rgb(26, 18, 4);

/// The colors of the scan's largest extensions, by rank, for dark and for light themes. Neighbors
/// stay apart for color-blind readers too (`OKLab` ΔE of 17 or more, simulated).
const EXTENSION_COLORS: [[Color32; 2]; 6] = [
    [
        Color32::from_rgb(59, 130, 246),
        Color32::from_rgb(47, 111, 228),
    ], // Blue
    [
        Color32::from_rgb(217, 119, 6),
        Color32::from_rgb(217, 119, 6),
    ], // Amber
    [
        Color32::from_rgb(14, 159, 181),
        Color32::from_rgb(10, 138, 163),
    ], // Cyan
    [
        Color32::from_rgb(194, 87, 12),
        Color32::from_rgb(180, 72, 10),
    ], // Rust
    [
        Color32::from_rgb(139, 92, 246),
        Color32::from_rgb(124, 77, 235),
    ], // The brand's violet
    [
        Color32::from_rgb(111, 160, 25),
        Color32::from_rgb(95, 144, 18),
    ], // Lime
];

// Bright blue button styling (for select items button)
pub const BUTTON_BLUE: Color32 = Color32::from_rgb(59, 130, 246); // Toml blue / bright blue
pub const BUTTON_BLUE_HOVER: Color32 = Color32::from_rgb(96, 165, 250); // Light blue for hover

// Orange button styling (for hardlink button)
pub const BUTTON_ORANGE: Color32 = Color32::from_rgb(217, 119, 6); // Amber-600
pub const BUTTON_ORANGE_HOVER: Color32 = Color32::from_rgb(245, 158, 11); // Amber-500

// General warnings & indicators
pub const WARNING_RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const COLOR_WARNING_YELLOW: Color32 = Color32::YELLOW;
pub const COLOR_DUPLICATE_ORANGE: Color32 = Color32::from_rgb(245, 158, 11);
pub const COLOR_LIGHT_GREEN: Color32 = Color32::from_rgb(134, 239, 172);

// Standard utility colors to avoid direct egui::Color32 references
pub const COLOR_WHITE: Color32 = Color32::WHITE;
pub const COLOR_TRANSPARENT: Color32 = Color32::TRANSPARENT;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AppTheme {
    #[default]
    Dark,
    HighContrast,
    Light,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ThemePreference {
    #[default]
    System,
    Dark,
    HighContrast,
    Light,
}

thread_local! {
    static CURRENT_THEME: std::cell::Cell<AppTheme> = const { std::cell::Cell::new(AppTheme::Dark) };

    /// Caches calculated colors for custom extensions to avoid expensive
    /// Hsva -> Rgba -> Color32 (powf) conversions in the render loop.
    static COLOR_CACHE: RefCell<ahash::HashMap<String, egui::Color32>> =
        RefCell::new(ahash::HashMap::default());

    /// The extension that has each of [`EXTENSION_COLORS`].
    static EXTENSION_RANKS: RefCell<[Option<String>; EXTENSION_COLORS.len()]> =
        const { RefCell::new([const { None }; EXTENSION_COLORS.len()]) };

    /// Whether extensions have the classic treemap's colors ([`set_classic_treemap`]).
    static CLASSIC_TREEMAP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };

    /// Counts the changes to the colors of extensions and folders.
    static COLOR_GENERATION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A number that changes whenever the colors of extensions and folders do, for what keeps them
/// between frames.
#[must_use]
pub fn color_generation() -> u64 {
    COLOR_GENERATION.with(std::cell::Cell::get)
}

pub fn get_current_theme() -> AppTheme {
    CURRENT_THEME.with(std::cell::Cell::get)
}

pub fn set_current_theme(theme: AppTheme) {
    if CURRENT_THEME.with(|t| t.replace(theme)) != theme {
        clear_color_cache();
    }
}

pub fn clear_color_cache() {
    COLOR_CACHE.with(|cache| cache.borrow_mut().clear());
    COLOR_GENERATION.with(|generation| generation.set(generation.get().wrapping_add(1)));
}

#[must_use]
pub fn get_bg_panel() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => BG_PANEL_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(0, 0, 0),
        AppTheme::Light => Color32::from_rgb(245, 245, 247),
    }
}

#[must_use]
pub fn get_bg_window() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => BG_WINDOW_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(0, 0, 0),
        AppTheme::Light => Color32::from_rgb(255, 255, 255),
    }
}

#[must_use]
pub fn get_stroke_border() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => STROKE_BORDER_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235), // Soft off-white
        AppTheme::Light => Color32::from_rgb(220, 220, 224),
    }
}

#[must_use]
pub fn get_indent_guideline() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => INDENT_GUIDELINE,
        AppTheme::HighContrast => Color32::from_gray(180),
        AppTheme::Light => Color32::from_gray(200),
    }
}

#[must_use]
pub fn get_color_scanning() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(255, 0, 255),
        _ => COLOR_SCANNING,
    }
}

#[must_use]
pub fn get_color_scan_complete() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(0, 255, 0),
        AppTheme::Dark => COLOR_SCAN_COMPLETE,
        AppTheme::Light => Color32::from_rgb(21, 128, 61), // Dark enough to read on near-white
    }
}

/// The accent where it marks something (a bar, a row's edge) rather than fills a button.
#[must_use]
pub fn get_accent() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => ACCENT,
        AppTheme::HighContrast => Color32::from_rgb(255, 255, 0),
        AppTheme::Light => Color32::from_rgb(217, 119, 6),
    }
}

/// Text on a `fill` of any color: near-black or white, whichever contrasts more.
#[must_use]
pub fn ink_on(fill: Color32) -> Color32 {
    let [r, g, b, _] = egui::Rgba::from(fill).to_array();
    let luminance = 0.0722f32.mul_add(b, 0.2126f32.mul_add(r, 0.7152 * g));
    // Both inks contrast alike with a luminance of 0.18.
    if luminance > 0.18 {
        Color32::from_rgb(11, 12, 17)
    } else {
        COLOR_WHITE
    }
}

/// The fill behind the tables' column titles.
#[must_use]
pub fn get_table_header() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(60, 60, 60),
        AppTheme::Dark | AppTheme::Light => get_bg_panel(),
    }
}

/// The share bar of a folder's row in the explorer.
#[must_use]
pub fn get_folder_bar() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => Color32::from_rgb(119, 128, 154),
        AppTheme::HighContrast => Color32::from_gray(200),
        AppTheme::Light => Color32::from_rgb(120, 128, 150),
    }
}

/// The outline of the treemap's selection: a line, and the edge around it that keeps the line
/// apart from blocks of any color.
#[must_use]
pub fn get_selection_outline() -> (Color32, Color32) {
    match get_current_theme() {
        AppTheme::Dark | AppTheme::HighContrast => (COLOR_WHITE, Color32::from_rgb(11, 12, 17)),
        AppTheme::Light => (Color32::from_rgb(11, 12, 17), COLOR_WHITE),
    }
}

#[must_use]
pub fn get_treemap_border_color() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark | AppTheme::HighContrast => TREEMAP_BORDER_COLOR,
        AppTheme::Light => Color32::BLACK, // Black borders for Light theme
    }
}

#[must_use]
pub fn get_deletion_border() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(255, 0, 0),
        _ => DELETION_BORDER,
    }
}

#[must_use]
pub fn get_deletion_warning() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(255, 50, 50),
        _ => DELETION_WARNING,
    }
}

#[must_use]
pub fn get_trash_border() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(0, 0, 255),
        _ => TRASH_BORDER,
    }
}

#[must_use]
pub fn get_trash_warning() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(100, 150, 255),
        _ => TRASH_WARNING,
    }
}

#[must_use]
pub fn get_warning_red() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(255, 0, 0),
        _ => WARNING_RED,
    }
}

#[must_use]
pub fn get_button_blue() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(0, 255, 255),
        _ => BUTTON_BLUE,
    }
}

#[must_use]
pub fn get_button_blue_hover() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235), // Soft off-white
        _ => BUTTON_BLUE_HOVER,
    }
}

#[must_use]
pub fn get_button_orange() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(255, 165, 0),
        _ => BUTTON_ORANGE,
    }
}

#[must_use]
pub fn get_button_orange_hover() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235), // Soft off-white
        _ => BUTTON_ORANGE_HOVER,
    }
}

#[must_use]
pub fn get_treemap_dir_color(name: &str) -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_gray(120),
        AppTheme::Dark => {
            // Hash the directory name to get a stable color in a warm folder-like palette (amber/yellow/orange/brown)
            let mut hash: u32 = 5381;
            for b in name.bytes() {
                hash = ((hash << 5).wrapping_add(hash)).wrapping_add(b as u32);
            }
            // Hue mapped to warm folder/earthy colors (approx 25 to 50 degrees)
            // 25 / 360 = 0.069, 50 / 360 = 0.139
            let hue_min = 0.07_f32;
            let hue_max = 0.14_f32;
            #[allow(clippy::cast_precision_loss)]
            let hue = ((hash % 1000) as f32 / 1000.0).mul_add(hue_max - hue_min, hue_min);

            // Saturation ~ 35% (warm, earthy, subtle)
            // Lightness/Value ~ 26% (subtle dark mahogany tone that acts as background)
            let color = egui::epaint::Hsva::new(hue, 0.35, 0.26, 1.0);
            Color32::from(color)
        }
        AppTheme::Light => {
            let mut hash: u32 = 5381;
            for b in name.bytes() {
                hash = ((hash << 5).wrapping_add(hash)).wrapping_add(b as u32);
            }
            let hue_min = 0.07_f32;
            let hue_max = 0.14_f32;
            #[allow(clippy::cast_precision_loss)]
            let hue = ((hash % 1000) as f32 / 1000.0).mul_add(hue_max - hue_min, hue_min);

            // Rich camel brown with strong contrast against light background
            let color = egui::epaint::Hsva::new(hue, 0.48, 0.48, 1.0);
            Color32::from(color)
        }
    }
}

/// Switches the treemap, and the colors of extensions everywhere, to the classic look or back:
/// a color for each extension, folders in browns, no names and no ranking.
pub fn set_classic_treemap(classic: bool) {
    if CLASSIC_TREEMAP.with(|c| c.replace(classic)) != classic {
        clear_color_cache();
    }
}

/// Whether the treemap has its classic look.
#[must_use]
pub fn is_classic_treemap() -> bool {
    CLASSIC_TREEMAP.with(std::cell::Cell::get)
}

/// A lowercase extension's color in the classic treemap.
fn classic_color(ext: &str) -> Color32 {
    match ext {
        "rs" => Color32::from_rgb(239, 68, 68),
        "toml" => Color32::from_rgb(59, 130, 246),
        "git" | "gitignore" => Color32::from_rgb(107, 114, 128),
        "js" | "ts" => Color32::from_rgb(234, 179, 8),
        "json" | "yaml" => Color32::from_rgb(168, 85, 247),
        "html" | "css" => Color32::from_rgb(249, 115, 22),
        "py" => Color32::from_rgb(16, 185, 129),
        "c" | "cpp" | "h" => Color32::from_rgb(6, 182, 212),
        "zip" | "tar" | "gz" => Color32::from_rgb(236, 72, 153),
        "mp3" | "wav" | "flac" => Color32::from_rgb(14, 165, 233),
        "mp4" | "mkv" | "avi" => Color32::from_rgb(20, 184, 166),
        crate::arena::NO_EXTENSION => match get_current_theme() {
            AppTheme::Dark => Color32::from_rgb(80, 90, 125),
            AppTheme::HighContrast => Color32::from_gray(180),
            AppTheme::Light => Color32::from_rgb(70, 80, 115),
        },
        _ => hashed_color(ext, 0.75, 0.55),
    }
}

/// A stable color for a lowercase extension, its hue from the name's hash.
fn hashed_color(ext: &str, saturation: f32, value: f32) -> Color32 {
    COLOR_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(&color) = cache.get(ext) {
            return color;
        }
        let hash = ext.bytes().fold(5381u32, |hash, b| {
            (hash << 5).wrapping_add(hash).wrapping_add(u32::from(b))
        });
        #[allow(clippy::cast_precision_loss)]
        let hue = (hash % 360) as f32 / 360.0;
        let color = Color32::from(egui::epaint::Hsva::new(hue, saturation, value, 1.0));
        cache.insert(ext.to_owned(), color);
        color
    })
}

/// The color of every extension outside the ranked ones.
#[must_use]
pub fn get_ext_other_color() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => Color32::from_rgb(89, 96, 117),
        AppTheme::HighContrast => Color32::from_gray(120),
        AppTheme::Light => Color32::from_rgb(128, 135, 155),
    }
}

/// Gives the largest extensions their colors: `by_size` lists the scan's, largest first.
///
/// With `keep`, those that stay among the largest keep the color they have, so that a file
/// deleted or a scan under way doesn't repaint everything else.
pub fn rank_extensions<'a>(by_size: impl Iterator<Item = &'a str>, keep: bool) {
    let largest: Vec<&str> = by_size
        .filter(|ext| *ext != crate::arena::NO_EXTENSION)
        .take(EXTENSION_COLORS.len())
        .collect();
    let changed = EXTENSION_RANKS.with(|ranks| {
        let mut ranks = ranks.borrow_mut();
        let mut next: [Option<String>; EXTENSION_COLORS.len()] = std::array::from_fn(|slot| {
            ranks[slot]
                .take()
                .filter(|ext| keep && largest.contains(&ext.as_str()))
        });
        for ext in largest {
            if !next.iter().flatten().any(|kept| kept == ext)
                && let Some(free) = next.iter_mut().find(|slot| slot.is_none())
            {
                *free = Some(ext.to_owned());
            }
        }
        let changed = *ranks != next;
        *ranks = next;
        changed
    });
    if changed {
        clear_color_cache();
    }
}

/// The ranked color of a lowercase extension, if it has one.
fn ranked_color(ext: &str) -> Option<Color32> {
    let slot = EXTENSION_RANKS.with(|ranks| {
        ranks
            .borrow()
            .iter()
            .position(|ranked| ranked.as_deref() == Some(ext))
    })?;
    let light = get_current_theme() == AppTheme::Light;
    Some(EXTENSION_COLORS[slot][usize::from(light)])
}

/// The color of an extension's files in the explorer, the treemap and the list beside it: its own
/// for the scan's largest extensions ([`rank_extensions`]), one gray for all others.
#[must_use]
pub fn get_color_for_extension(ext: &str) -> Color32 {
    if is_classic_treemap() {
        return with_lowercase_ext(ext, classic_color);
    }
    with_lowercase_ext(ext, ranked_color).unwrap_or_else(get_ext_other_color)
}

/// [`get_color_for_extension`] for plots, whose legends name each extension they show: outside the
/// largest, a muted color of its own.
#[must_use]
pub fn get_plot_color_for_extension(ext: &str) -> Color32 {
    with_lowercase_ext(ext, |ext| {
        if is_classic_treemap() {
            return classic_color(ext);
        }
        ranked_color(ext).unwrap_or_else(|| {
            if ext == crate::arena::NO_EXTENSION {
                get_ext_other_color()
            } else {
                hashed_color(ext, 0.45, 0.45)
            }
        })
    })
}

// Custom Glassmorphic styling settings for multiple themes
pub fn setup_custom_style(ctx: &egui::Context, theme_pref: ThemePreference) {
    let resolved_theme = match theme_pref {
        ThemePreference::System => {
            match ctx.system_theme() {
                Some(egui::Theme::Light) => AppTheme::Light,
                Some(egui::Theme::Dark) | None => AppTheme::Dark, // Fallback to Dark if system theme is not queryable
            }
        }
        ThemePreference::Dark => AppTheme::Dark,
        ThemePreference::HighContrast => AppTheme::HighContrast,
        ThemePreference::Light => AppTheme::Light,
    };
    set_current_theme(resolved_theme);
    super::fonts::install(ctx);
    let mut visuals = match resolved_theme {
        AppTheme::Dark => {
            let mut v = egui::Visuals::dark();
            v.panel_fill = BG_PANEL_SLATE;
            v.window_fill = BG_WINDOW_SLATE;
            v.widgets.noninteractive.bg_fill = BG_WINDOW_SLATE;
            v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0f32, STROKE_BORDER_SLATE);
            v.extreme_bg_color = Color32::from_rgb(12, 14, 20);
            v.faint_bg_color = Color32::from_rgb(22, 25, 34);
            v.weak_text_color = Some(Color32::from_rgb(154, 160, 180));
            // Brighter table text in Dark theme
            v.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(222, 224, 232);
            v.widgets.inactive.fg_stroke.color = Color32::from_rgb(201, 204, 218);

            // Slate controls, in place of egui's neutral grays
            for (widget, fill) in [
                (&mut v.widgets.inactive, Color32::from_rgb(35, 40, 54)),
                (&mut v.widgets.hovered, Color32::from_rgb(45, 51, 69)),
                (&mut v.widgets.active, Color32::from_rgb(56, 63, 85)),
                (&mut v.widgets.open, Color32::from_rgb(35, 40, 54)),
            ] {
                widget.bg_fill = fill;
                widget.weak_bg_fill = fill;
            }
            v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(70, 78, 103));

            // Selection: a raised slate with white text; the accent marks it where there's room
            v.selection.bg_fill = Color32::from_rgb(45, 52, 70);
            v.selection.stroke = egui::Stroke::new(1.0, COLOR_WHITE);
            v
        }
        AppTheme::HighContrast => {
            let mut v = egui::Visuals::dark();
            v.panel_fill = Color32::from_rgb(0, 0, 0);
            v.window_fill = Color32::from_rgb(0, 0, 0);
            v.extreme_bg_color = Color32::from_rgb(45, 45, 45); // Clear gray background for checkbox boxes/inputs
            v.faint_bg_color = Color32::from_rgb(25, 25, 25); // Prominent alternating row striping

            let soft_white = Color32::from_rgb(235, 235, 235);
            let bright_yellow = Color32::from_rgb(255, 255, 0);

            // High contrast noninteractive elements
            v.widgets.noninteractive.bg_fill = Color32::from_rgb(0, 0, 0);
            // noninteractive.bg_stroke.color is used by egui-table-kit to draw column header backgrounds!
            v.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, Color32::from_rgb(60, 60, 60)); // dark gray header row bg
            v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, soft_white);

            // High contrast interactive elements
            v.widgets.inactive.bg_fill = Color32::from_rgb(45, 45, 45); // Visible background for checkboxes and buttons
            v.widgets.inactive.bg_stroke = egui::Stroke::new(0.0, Color32::TRANSPARENT);
            v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, soft_white);

            // Extreme hover colors (Yellow border/text, slightly lighter gray background)
            v.widgets.hovered.bg_fill = Color32::from_rgb(65, 65, 65);
            v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, bright_yellow);
            v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, bright_yellow);

            // Extreme active colors (White text/border, dark blue background to keep strong_text_color bright)
            v.widgets.active.bg_fill = Color32::from_rgb(0, 0, 180);
            v.widgets.active.bg_stroke = egui::Stroke::new(1.0, soft_white);
            v.widgets.active.fg_stroke = egui::Stroke::new(1.0, soft_white);

            v.widgets.open.bg_fill = Color32::from_rgb(0, 0, 0);
            v.widgets.open.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0, 255, 255));
            v.widgets.open.fg_stroke = egui::Stroke::new(1.0, soft_white);

            v.selection.bg_fill = Color32::from_rgb(80, 80, 0); // dark yellow row bg
            v.selection.stroke = egui::Stroke::new(1.0, bright_yellow); // bright yellow selected text

            v
        }
        AppTheme::Light => {
            let mut v = egui::Visuals::light();
            v.panel_fill = Color32::from_rgb(245, 245, 247);
            v.window_fill = Color32::from_rgb(255, 255, 255);
            v.extreme_bg_color = Color32::from_rgb(250, 250, 250);
            v.faint_bg_color = Color32::from_rgb(225, 225, 230); // More visible light striping

            v.widgets.noninteractive.bg_fill = Color32::from_rgb(255, 255, 255);
            v.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, Color32::from_rgb(220, 220, 224));
            v.widgets.noninteractive.fg_stroke =
                egui::Stroke::new(1.0, Color32::from_rgb(28, 28, 30));

            v.widgets.inactive.bg_fill = Color32::from_rgb(240, 240, 243);
            v.widgets.inactive.bg_stroke = egui::Stroke::new(0.0, Color32::TRANSPARENT);
            v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(28, 28, 30));

            // Menu hover highlights the text in the brand's orange, dark enough to read
            v.widgets.hovered.bg_fill = Color32::from_rgb(230, 230, 235);
            v.widgets.hovered.bg_stroke = egui::Stroke::new(0.0, Color32::TRANSPARENT);
            v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(180, 83, 9));

            v.widgets.active.bg_fill = Color32::from_rgb(209, 209, 214);
            v.widgets.active.bg_stroke = egui::Stroke::new(0.0, Color32::TRANSPARENT);
            v.widgets.active.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0, 0, 0));

            v.widgets.open.bg_fill = Color32::from_rgb(245, 245, 247);
            v.widgets.open.bg_stroke = egui::Stroke::new(0.0, Color32::TRANSPARENT);
            v.widgets.open.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(28, 28, 30));

            v.selection.bg_fill = Color32::from_rgb(226, 229, 238);
            v.selection.stroke = egui::Stroke::new(0.0, Color32::from_rgb(28, 28, 30)); // Keep text color with 0 width border

            v
        }
    };

    // Eliminate widget expansion/scaling on hover or click to prevent layout shift and visual jitter
    visuals.widgets.noninteractive.expansion = 0.0;
    visuals.widgets.inactive.expansion = 0.0;
    visuals.widgets.hovered.expansion = 0.0;
    visuals.widgets.active.expansion = 0.0;
    visuals.widgets.open.expansion = 0.0;

    ctx.set_visuals(visuals);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_extensions_get_colors_of_their_own_and_keep_them() {
        let other = get_ext_other_color();
        rank_extensions(["pak", "(no extension)", "mp4"].into_iter(), false);
        let (pak, mp4) = (
            get_color_for_extension("PAK"),
            get_color_for_extension("mp4"),
        );
        assert!(pak != mp4 && pak != other && mp4 != other);
        assert_eq!(get_color_for_extension("(no extension)"), other);
        assert_eq!(get_color_for_extension("txt"), other);

        // mp4 overtakes pak: neither is repainted. zip takes the next color.
        let before = color_generation();
        rank_extensions(["mp4", "pak", "zip"].into_iter(), true);
        assert_eq!(get_color_for_extension("pak"), pak);
        assert_eq!(get_color_for_extension("mp4"), mp4);
        assert_ne!(get_color_for_extension("zip"), other);
        assert_ne!(color_generation(), before);

        // Without keeping, colors follow the ranking.
        rank_extensions(["mp4", "pak"].into_iter(), false);
        assert_eq!(get_color_for_extension("mp4"), pak);
        rank_extensions(std::iter::empty(), false);
        assert_eq!(get_color_for_extension("mp4"), other);
    }

    #[test]
    fn the_classic_treemap_has_its_old_colors_back() {
        rank_extensions(["pak"].into_iter(), false);
        let ranked = get_color_for_extension("pak");
        let before = color_generation();
        set_classic_treemap(true);
        assert_ne!(color_generation(), before);
        assert_eq!(
            get_color_for_extension("RS"),
            Color32::from_rgb(239, 68, 68)
        );
        // Every extension has its own, not only the largest.
        assert_ne!(get_color_for_extension("txt"), get_ext_other_color());
        assert_ne!(get_color_for_extension("pak"), ranked);
        set_classic_treemap(false);
        assert_eq!(get_color_for_extension("pak"), ranked);
        assert_eq!(get_color_for_extension("txt"), get_ext_other_color());
        rank_extensions(std::iter::empty(), false);
    }

    #[test]
    fn ink_contrasts_with_every_block() {
        let luminance = |color: Color32| {
            let [r, g, b, _] = egui::Rgba::from(color).to_array();
            0.0722f32.mul_add(b, 0.2126f32.mul_add(r, 0.7152 * g))
        };
        for fill in EXTENSION_COLORS.into_iter().flatten() {
            let (a, b) = (luminance(fill), luminance(ink_on(fill)));
            let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(contrast >= 4.0, "{fill:?}: {contrast}");
        }
    }
}
