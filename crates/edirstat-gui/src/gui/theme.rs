use std::cell::RefCell;

use eframe::egui::{self, Color32};

use crate::arena::with_lowercase_ext;

// --- Custom Theme Palette Constants ---

// UI Status Indicators
pub const COLOR_SCANNING: Color32 = Color32::from_rgb(167, 139, 250); // The brand's violet, light enough to read
pub const COLOR_SCAN_COMPLETE: Color32 = Color32::from_rgb(111, 211, 154); // Green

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

const DARK_INK_WEAK: Color32 = Color32::from_rgb(154, 160, 180);

/// The outline of controls in the dark theme, which has to be seen on its own (3:1 on its panels).
const DARK_OUTLINE: Color32 = Color32::from_rgb(98, 106, 130);

// The brand's accent, the orange of the logo's "Stat": the main action and the selected row.
pub const ACCENT: Color32 = Color32::from_rgb(245, 158, 11);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(251, 180, 60);
/// Text on [`ACCENT`].
pub const ON_ACCENT: Color32 = Color32::from_rgb(26, 18, 4);

// The light theme: white for content, gray for the bars around it.
const LIGHT_PANEL: Color32 = Color32::from_rgb(255, 255, 255);
const LIGHT_CHROME: Color32 = Color32::from_rgb(238, 240, 245);
const LIGHT_STRIPE: Color32 = Color32::from_rgb(246, 247, 250);
/// Lines between areas.
const LIGHT_BORDER: Color32 = Color32::from_rgb(208, 212, 222);
/// The outline of controls, which has to be seen on its own (3:1 on white).
const LIGHT_OUTLINE: Color32 = Color32::from_rgb(134, 141, 160);
const LIGHT_INK: Color32 = Color32::from_rgb(22, 25, 34);
const LIGHT_INK_WEAK: Color32 = Color32::from_rgb(78, 85, 104);

/// An extension's color where it fills an area in dark and in light themes, and where it draws
/// lines and small marks in light ones, which need more contrast.
struct ExtensionColor {
    dark: Color32,
    light: Color32,
    light_mark: Color32,
}

impl ExtensionColor {
    const fn new(dark: [u8; 3], light: [u8; 3], light_mark: [u8; 3]) -> Self {
        const fn rgb([r, g, b]: [u8; 3]) -> Color32 {
            Color32::from_rgb(r, g, b)
        }
        Self {
            dark: rgb(dark),
            light: rgb(light),
            light_mark: rgb(light_mark),
        }
    }
}

/// The colors of the scan's largest extensions, by rank. Any two differ, and those close in rank
/// stay apart for color-blind readers too, best among the first six (`OKLab` ΔE of 14 or more,
/// simulated). Names in the treemap and in the list beside it tell the rest.
const EXTENSION_COLORS: [ExtensionColor; 30] = [
    // Blue
    ExtensionColor::new([59, 130, 246], [127, 169, 247], [47, 111, 228]),
    // Amber
    ExtensionColor::new([217, 119, 6], [240, 169, 63], [180, 83, 9]),
    // Cyan
    ExtensionColor::new([14, 159, 181], [95, 192, 208], [10, 138, 163]),
    // Lime
    ExtensionColor::new([111, 160, 25], [168, 201, 90], [95, 144, 18]),
    // The brand's violet
    ExtensionColor::new([139, 92, 246], [180, 151, 246], [124, 77, 235]),
    // Rust
    ExtensionColor::new([194, 87, 12], [233, 138, 98], [180, 72, 10]),
    // As far from the ones before as they can be, in both themes
    ExtensionColor::new([103, 216, 151], [152, 240, 186], [42, 147, 93]),
    ExtensionColor::new([205, 62, 133], [250, 130, 182], [162, 36, 102]),
    ExtensionColor::new([225, 185, 66], [247, 214, 125], [149, 122, 44]),
    ExtensionColor::new([88, 209, 229], [143, 234, 250], [17, 141, 158]),
    ExtensionColor::new([194, 120, 201], [230, 168, 235], [143, 80, 148]),
    ExtensionColor::new([222, 132, 135], [253, 176, 177], [162, 87, 90]),
    ExtensionColor::new([0, 120, 52], [102, 178, 120], [31, 98, 51]),
    ExtensionColor::new([56, 184, 172], [126, 219, 208], [45, 127, 119]),
    ExtensionColor::new([225, 165, 230], [248, 198, 252], [154, 104, 159]),
    ExtensionColor::new([130, 118, 22], [181, 172, 104], [102, 92, 0]),
    ExtensionColor::new([167, 105, 113], [214, 159, 165], [130, 77, 84]),
    ExtensionColor::new([100, 168, 226], [150, 206, 255], [58, 117, 166]),
    ExtensionColor::new([158, 196, 91], [193, 225, 141], [102, 133, 39]),
    ExtensionColor::new([192, 35, 78], [245, 118, 138], [159, 19, 61]),
    ExtensionColor::new([121, 130, 183], [170, 179, 224], [88, 96, 140]),
    ExtensionColor::new([157, 201, 187], [191, 227, 215], [97, 134, 123]),
    ExtensionColor::new([188, 160, 27], [221, 199, 108], [130, 111, 29]),
    ExtensionColor::new([139, 84, 144], [193, 145, 196], [113, 66, 118]),
    ExtensionColor::new([93, 126, 104], [150, 178, 159], [70, 99, 80]),
    ExtensionColor::new([160, 167, 109], [198, 205, 156], [111, 117, 66]),
    ExtensionColor::new([215, 183, 158], [239, 212, 191], [146, 119, 99]),
    ExtensionColor::new([14, 106, 155], [104, 166, 209], [4, 88, 131]),
    ExtensionColor::new([144, 95, 62], [197, 154, 126], [118, 75, 46]),
    ExtensionColor::new([15, 169, 116], [112, 211, 165], [31, 121, 85]),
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

    /// [`COLOR_CACHE`] for the light theme's fills ([`unranked_fill`]), whose lines and marks
    /// have darker colors.
    static LIGHT_FILL_CACHE: RefCell<ahash::HashMap<String, egui::Color32>> =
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
    LIGHT_FILL_CACHE.with(|cache| cache.borrow_mut().clear());
    COLOR_GENERATION.with(|generation| generation.set(generation.get().wrapping_add(1)));
}

#[must_use]
pub fn get_bg_panel() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => BG_PANEL_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(0, 0, 0),
        AppTheme::Light => LIGHT_PANEL,
    }
}

#[must_use]
pub fn get_bg_window() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => BG_WINDOW_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(0, 0, 0),
        AppTheme::Light => LIGHT_PANEL,
    }
}

/// Quiet controls on a panel or a bar: the toolbar's buttons, the tabs' background.
#[must_use]
pub fn get_bg_raised() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => BG_WINDOW_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(0, 0, 0),
        AppTheme::Light => LIGHT_CHROME,
    }
}

/// The filter's field.
#[must_use]
pub fn get_bg_field() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => BG_WINDOW_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(45, 45, 45),
        AppTheme::Light => LIGHT_PANEL,
    }
}

/// The outline of controls whose icon or text shows where they are by itself.
#[must_use]
pub fn get_control_border() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => Color32::from_rgb(44, 49, 66),
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235),
        AppTheme::Light => LIGHT_OUTLINE,
    }
}

/// The picked one of a few choices side by side: its fill, outline and text.
#[must_use]
pub fn get_picked() -> (Color32, egui::Stroke, Color32) {
    match get_current_theme() {
        AppTheme::Dark => (
            Color32::from_rgb(52, 59, 79),
            egui::Stroke::NONE,
            COLOR_WHITE,
        ),
        AppTheme::HighContrast => {
            let yellow = Color32::from_rgb(255, 255, 0);
            let fill = Color32::from_rgb(80, 80, 0);
            (fill, egui::Stroke::new(1.0, yellow), yellow)
        }
        AppTheme::Light => (
            LIGHT_PANEL,
            egui::Stroke::new(1.0, LIGHT_OUTLINE),
            LIGHT_INK,
        ),
    }
}

/// Text that steps back: labels, notes, column titles.
#[must_use]
pub fn get_ink_weak() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => DARK_INK_WEAK,
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235),
        AppTheme::Light => LIGHT_INK_WEAK,
    }
}

/// The bars at the window's top and bottom.
#[must_use]
pub fn get_bg_chrome() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark | AppTheme::HighContrast => get_bg_panel(),
        AppTheme::Light => LIGHT_CHROME,
    }
}

#[must_use]
pub fn get_stroke_border() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => STROKE_BORDER_SLATE,
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235), // Soft off-white
        AppTheme::Light => LIGHT_BORDER,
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
        AppTheme::Dark => COLOR_SCANNING,
        AppTheme::Light => Color32::from_rgb(109, 40, 217),
    }
}

#[must_use]
pub fn get_color_scan_complete() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(0, 255, 0),
        AppTheme::Dark => COLOR_SCAN_COMPLETE,
        AppTheme::Light => Color32::from_rgb(22, 101, 52),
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
    // Both inks contrast alike with a luminance of 0.18.
    if luminance(fill.into()) > 0.18 {
        Color32::from_rgb(11, 12, 17)
    } else {
        COLOR_WHITE
    }
}

/// A table row's fill under the pointer, fainter than a selected row's.
#[must_use]
pub fn get_row_hover() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => Color32::from_rgb(27, 31, 42),
        AppTheme::HighContrast => Color32::from_rgb(65, 65, 65),
        AppTheme::Light => Color32::from_rgb(238, 240, 247),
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

/// Leaves out the lines between a table's columns, which then only show under the pointer, where
/// they can be dragged. High contrast keeps them.
pub fn hide_column_lines(ui: &mut egui::Ui) {
    if get_current_theme() != AppTheme::HighContrast {
        ui.visuals_mut().widgets.noninteractive.bg_stroke.color = Color32::TRANSPARENT;
    }
}

/// The share bar of a folder's row in the explorer.
#[must_use]
pub fn get_folder_bar() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => Color32::from_rgb(119, 128, 154),
        AppTheme::HighContrast => Color32::from_gray(200),
        AppTheme::Light => Color32::from_rgb(92, 100, 124),
    }
}

/// Draws a checkbox or a radio button in a menu with the outline it has elsewhere: menus take the
/// outlines off their buttons, and an empty box is nothing without one.
pub fn outlined_in_menu<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let outline = ui.ctx().global_style().visuals.widgets.inactive.bg_stroke;
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.bg_stroke = outline;
        ui.visuals_mut().widgets.hovered.bg_stroke = outline;
        add(ui)
    })
    .inner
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
        AppTheme::Dark => DELETION_WARNING,
        AppTheme::Light => Color32::from_rgb(185, 28, 28),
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
        AppTheme::Dark => TRASH_WARNING,
        AppTheme::Light => Color32::from_rgb(29, 78, 216),
    }
}

#[must_use]
pub fn get_warning_red() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(255, 0, 0),
        AppTheme::Dark => WARNING_RED,
        AppTheme::Light => Color32::from_rgb(185, 28, 28),
    }
}

/// Text that warns without being an error.
#[must_use]
pub fn get_warning_yellow() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark | AppTheme::HighContrast => COLOR_WARNING_YELLOW,
        AppTheme::Light => Color32::from_rgb(133, 77, 14),
    }
}

/// The name of a duplicate, and other notes in orange.
#[must_use]
pub fn get_duplicate_orange() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark | AppTheme::HighContrast => COLOR_DUPLICATE_ORANGE,
        AppTheme::Light => Color32::from_rgb(154, 72, 0),
    }
}

/// What a single duplicate would free.
#[must_use]
pub fn get_light_green() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark | AppTheme::HighContrast => COLOR_LIGHT_GREEN,
        AppTheme::Light => get_color_scan_complete(),
    }
}

/// Selected duplicates' names in the explorer, and the second line of the timelines.
#[must_use]
pub fn get_light_red() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark | AppTheme::HighContrast => GLOW_INNER_CORE,
        AppTheme::Light => Color32::from_rgb(190, 18, 60),
    }
}

/// The plots' data, where it has no colors of its own.
#[must_use]
pub fn get_plot_data() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => EXTENSION_COLORS[0].dark,
        AppTheme::HighContrast => Color32::from_rgb(0, 255, 255),
        AppTheme::Light => EXTENSION_COLORS[0].light_mark,
    }
}

/// The plots' grid, at its strongest.
#[must_use]
pub fn get_plot_grid(visuals: &egui::Visuals) -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => DARK_OUTLINE,
        AppTheme::HighContrast => visuals.text_color(),
        AppTheme::Light => LIGHT_OUTLINE,
    }
}

/// `color` as text or an icon on the theme's panels: in the light theme, darkened until it reads
/// (5.2:1 on white, so still 4.5:1 on the gray bars).
#[must_use]
pub fn readable(color: Color32) -> Color32 {
    if get_current_theme() != AppTheme::Light {
        return color;
    }
    let mut readable = egui::Rgba::from(color);
    for _ in 0..40 {
        if 1.05 / (luminance(readable) + 0.05) >= 5.2 {
            break;
        }
        readable = egui::Rgba::from_rgb(
            readable.r() * 0.92,
            readable.g() * 0.92,
            readable.b() * 0.92,
        );
    }
    readable.into()
}

/// WCAG's relative luminance.
fn luminance(color: egui::Rgba) -> f32 {
    0.0722f32.mul_add(color.b(), 0.2126f32.mul_add(color.r(), 0.7152 * color.g()))
}

/// Text on a button filled with one of the theme's button colors.
#[must_use]
pub fn on_button(fill: Color32) -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => ink_on(fill),
        AppTheme::Dark | AppTheme::Light => COLOR_WHITE,
    }
}

#[must_use]
pub fn get_button_blue() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(0, 255, 255),
        AppTheme::Dark => BUTTON_BLUE,
        AppTheme::Light => Color32::from_rgb(37, 99, 235),
    }
}

#[must_use]
pub fn get_button_blue_hover() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235), // Soft off-white
        AppTheme::Dark => BUTTON_BLUE_HOVER,
        AppTheme::Light => Color32::from_rgb(29, 78, 216),
    }
}

#[must_use]
pub fn get_button_orange() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(255, 165, 0),
        AppTheme::Dark => BUTTON_ORANGE,
        AppTheme::Light => Color32::from_rgb(180, 83, 9),
    }
}

#[must_use]
pub fn get_button_orange_hover() -> Color32 {
    match get_current_theme() {
        AppTheme::HighContrast => Color32::from_rgb(235, 235, 235), // Soft off-white
        AppTheme::Dark => BUTTON_ORANGE_HOVER,
        AppTheme::Light => Color32::from_rgb(154, 72, 0),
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
        _ => hashed_color(&COLOR_CACHE, ext, 0.75, 0.55),
    }
}

/// A muted color for a lowercase extension outside the ranked ones, as lines and small marks.
fn unranked_mark(ext: &str) -> Color32 {
    let light = get_current_theme() == AppTheme::Light;
    match ext {
        crate::arena::NO_EXTENSION if light => LIGHT_OUTLINE,
        crate::arena::NO_EXTENSION => get_ext_other_color(),
        // Values are linear light
        _ if light => hashed_color(&COLOR_CACHE, ext, 0.6, 0.25),
        _ => hashed_color(&COLOR_CACHE, ext, 0.45, 0.45),
    }
}

/// [`unranked_mark`]'s color where it fills an area.
fn unranked_fill(ext: &str) -> Color32 {
    if ext == crate::arena::NO_EXTENSION {
        get_ext_other_color()
    } else if get_current_theme() == AppTheme::Light {
        hashed_color(&LIGHT_FILL_CACHE, ext, 0.38, 0.68)
    } else {
        unranked_mark(ext)
    }
}

/// Colors by extension, kept between frames.
type ColorCache = std::thread::LocalKey<RefCell<ahash::HashMap<String, Color32>>>;

/// A stable color for a lowercase extension, its hue from the name's hash. Each `cache` has one
/// `saturation` and `value` at a time.
fn hashed_color(cache: &'static ColorCache, ext: &str, saturation: f32, value: f32) -> Color32 {
    cache.with(|cache| {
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

/// The gray of what has no color of its own: files without an extension, the rest of the folders.
#[must_use]
pub fn get_ext_other_color() -> Color32 {
    match get_current_theme() {
        AppTheme::Dark => Color32::from_rgb(89, 96, 117),
        AppTheme::HighContrast => Color32::from_gray(120),
        AppTheme::Light => Color32::from_rgb(196, 201, 214),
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
fn ranked_color(ext: &str) -> Option<&'static ExtensionColor> {
    let slot = EXTENSION_RANKS.with(|ranks| {
        ranks
            .borrow()
            .iter()
            .position(|ranked| ranked.as_deref() == Some(ext))
    })?;
    EXTENSION_COLORS.get(slot)
}

/// The color of an extension's files in the explorer, the treemap and the list beside it.
///
/// The scan's largest extensions ([`rank_extensions`]) have clear ones and each of the others a
/// muted one; files without an extension are gray.
#[must_use]
pub fn get_color_for_extension(ext: &str) -> Color32 {
    if is_classic_treemap() {
        return with_lowercase_ext(ext, classic_color);
    }
    let light = get_current_theme() == AppTheme::Light;
    with_lowercase_ext(ext, |ext| match ranked_color(ext) {
        Some(color) if light => color.light,
        Some(color) => color.dark,
        None => unranked_fill(ext),
    })
}

/// The outline of an extension's dot in the list beside the treemap, whose light fills are faint
/// on white; `None` where the fill stands out by itself.
#[must_use]
pub fn get_extension_outline(ext: &str) -> Option<Color32> {
    if get_current_theme() != AppTheme::Light || is_classic_treemap() {
        return None;
    }
    Some(with_lowercase_ext(ext, |ext| {
        ranked_color(ext).map_or_else(|| unranked_mark(ext), |color| color.light_mark)
    }))
}

/// How many ranks have a color of their own.
pub const RANKED_COLORS: usize = EXTENSION_COLORS.len();

/// The color of the `rank`th largest of the folders the treemap tells apart, or of the rest.
#[must_use]
pub fn get_folder_color(rank: usize) -> Color32 {
    EXTENSION_COLORS
        .get(rank)
        .map_or_else(get_ext_other_color, |color| {
            if get_current_theme() == AppTheme::Light {
                color.light
            } else {
                color.dark
            }
        })
}

/// The colors of files by when they changed, the newest first: one blue, further from the
/// background the newer the files are.
const AGE_COLORS: [[[u8; 3]; 2]; 5] = [
    // Dark themes, light themes
    [[196, 221, 254], [27, 58, 158]],
    [[138, 184, 252], [42, 87, 208]],
    [[82, 144, 246], [76, 123, 234]],
    [[53, 112, 216], [114, 153, 242]],
    [[42, 84, 159], [152, 182, 246]],
];

/// How many ages [`get_age_color`] tells apart.
pub const AGE_BANDS: usize = AGE_COLORS.len();

/// The color of the files in an age band, 0 the newest, or of those with no date.
#[must_use]
pub fn get_age_color(band: usize) -> Color32 {
    AGE_COLORS
        .get(band)
        .map_or_else(get_ext_other_color, |&[dark, light]| {
            let [r, g, b] = if get_current_theme() == AppTheme::Light {
                light
            } else {
                dark
            };
            Color32::from_rgb(r, g, b)
        })
}

/// [`get_color_for_extension`] for plots, whose lines and marks need more contrast in light themes.
#[must_use]
pub fn get_plot_color_for_extension(ext: &str) -> Color32 {
    with_lowercase_ext(ext, |ext| {
        if is_classic_treemap() {
            return classic_color(ext);
        }
        let light = get_current_theme() == AppTheme::Light;
        match ranked_color(ext) {
            Some(color) if light => color.light_mark,
            Some(color) => color.dark,
            None => unranked_mark(ext),
        }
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
            v.weak_text_color = Some(DARK_INK_WEAK);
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
            v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, DARK_OUTLINE);
            v.widgets.open.bg_stroke = egui::Stroke::new(1.0, DARK_OUTLINE);
            v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(133, 142, 170));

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
            v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_gray(150));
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
            v.panel_fill = LIGHT_PANEL;
            v.window_fill = LIGHT_PANEL;
            v.extreme_bg_color = LIGHT_PANEL; // Text fields: white, told apart by their outline
            v.faint_bg_color = LIGHT_STRIPE;
            v.weak_text_color = Some(LIGHT_INK_WEAK);
            v.hyperlink_color = Color32::from_rgb(29, 78, 216);
            v.warn_fg_color = Color32::from_rgb(154, 72, 0);
            v.error_fg_color = Color32::from_rgb(185, 28, 28);
            // Dark text on white looks thinner than its weight; this fills its edges out a little
            v.text_options.color_transfer_function =
                egui::epaint::FontColorTransferFunction::Gamma(0.7);

            v.widgets.noninteractive.bg_fill = LIGHT_PANEL;
            v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LIGHT_BORDER);
            v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, LIGHT_INK);

            // Every control has an outline: a fill alone can't be told from the white around it
            let hover_outline = Color32::from_rgb(92, 100, 122);
            for (widget, fill, outline, ink) in [
                (
                    &mut v.widgets.inactive,
                    Color32::from_rgb(244, 245, 249),
                    LIGHT_OUTLINE,
                    LIGHT_INK,
                ),
                (
                    &mut v.widgets.hovered,
                    Color32::from_rgb(230, 233, 241),
                    hover_outline,
                    LIGHT_INK,
                ),
                (
                    &mut v.widgets.active,
                    Color32::from_rgb(214, 218, 230),
                    hover_outline,
                    Color32::BLACK,
                ),
                (
                    &mut v.widgets.open,
                    Color32::from_rgb(230, 233, 241),
                    LIGHT_OUTLINE,
                    LIGHT_INK,
                ),
            ] {
                widget.bg_fill = fill;
                widget.weak_bg_fill = fill;
                widget.bg_stroke = egui::Stroke::new(1.0, outline);
                widget.fg_stroke = egui::Stroke::new(1.2, ink);
            }

            v.selection.bg_fill = Color32::from_rgb(219, 227, 244);
            v.selection.stroke = egui::Stroke::new(1.0, LIGHT_INK);

            v
        }
    };

    // Eliminate widget expansion/scaling on hover or click to prevent layout shift and visual jitter
    visuals.widgets.noninteractive.expansion = 0.0;
    visuals.widgets.inactive.expansion = 0.0;
    visuals.widgets.hovered.expansion = 0.0;
    visuals.widgets.active.expansion = 0.0;
    visuals.widgets.open.expansion = 0.0;
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(4);
    }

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
        // Outside the largest, a color all the same
        let txt = get_color_for_extension("txt");
        assert!(txt != other && txt != pak && txt != get_color_for_extension("md"));

        // mp4 overtakes pak: neither is repainted. zip takes the next color.
        let before = color_generation();
        rank_extensions(["mp4", "pak", "zip"].into_iter(), true);
        assert_eq!(get_color_for_extension("pak"), pak);
        assert_eq!(get_color_for_extension("mp4"), mp4);
        let zip = EXTENSION_COLORS[2].dark;
        assert_eq!(get_color_for_extension("zip"), zip);
        assert_ne!(color_generation(), before);

        // Without keeping, colors follow the ranking.
        rank_extensions(["mp4", "pak"].into_iter(), false);
        assert_eq!(get_color_for_extension("mp4"), pak);
        rank_extensions(std::iter::empty(), false);
        assert_ne!(get_color_for_extension("mp4"), pak);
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
        let classic_txt = get_color_for_extension("txt");
        assert_ne!(get_color_for_extension("pak"), ranked);
        set_classic_treemap(false);
        assert_eq!(get_color_for_extension("pak"), ranked);
        assert_ne!(get_color_for_extension("txt"), classic_txt);
        rank_extensions(std::iter::empty(), false);
    }

    /// Extensions outside the largest have fills for the treemap's text, marks to be seen, and
    /// the two don't take each other's place, whichever is asked for first.
    #[test]
    fn unranked_extensions_have_fills_and_marks() {
        for theme in [AppTheme::Dark, AppTheme::HighContrast, AppTheme::Light] {
            set_current_theme(theme);
            for ext in (0..400).map(|n| format!("x{n}")) {
                let fill = get_color_for_extension(&ext);
                let mark = get_plot_color_for_extension(&ext);
                assert_eq!(fill != mark, theme == AppTheme::Light);
                assert!(contrast(fill, ink_on(fill)) >= 4.0, "{fill:?}");
                assert_eq!(fill, get_color_for_extension(&ext));
                if theme == AppTheme::Light {
                    assert_eq!(get_extension_outline(&ext), Some(mark));
                    assert!(contrast(mark, LIGHT_PANEL) >= 3.0, "{mark:?}");
                }
            }
        }
        set_current_theme(AppTheme::Dark);
    }

    #[test]
    fn no_two_ranks_look_alike() {
        let distance = |a: Color32, b: Color32| {
            let [a, b] = [a, b].map(|c| [c.r(), c.g(), c.b()].map(f32::from));
            a.iter()
                .zip(b)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f32>()
                .sqrt()
        };
        for (rank, color) in EXTENSION_COLORS.iter().enumerate() {
            for (other, against) in EXTENSION_COLORS.iter().enumerate().skip(rank + 1) {
                for (a, b) in [(color.dark, against.dark), (color.light, against.light)] {
                    let distance = distance(a, b);
                    assert!(distance >= 20.0, "{rank} and {other}: {distance}");
                }
            }
        }
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a.into()), luminance(b.into()));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn ink_contrasts_with_every_block() {
        for color in &EXTENSION_COLORS {
            for fill in [color.dark, color.light] {
                let contrast = contrast(fill, ink_on(fill));
                assert!(contrast >= 4.0, "{fill:?}: {contrast}");
            }
        }
    }

    /// Everything the light theme writes or draws with, on white and on the gray bars.
    #[test]
    fn the_light_theme_reads() {
        set_current_theme(AppTheme::Light);
        for text in [
            LIGHT_INK,
            LIGHT_INK_WEAK,
            get_color_scanning(),
            get_color_scan_complete(),
            get_deletion_warning(),
            get_trash_warning(),
            get_warning_red(),
            get_warning_yellow(),
            get_duplicate_orange(),
            get_light_green(),
            get_light_red(),
            get_button_orange_hover(),
            readable(COLOR_WARNING_YELLOW),
            readable(BUTTON_BLUE),
            readable(COLOR_SCAN_COMPLETE),
        ] {
            for background in [LIGHT_PANEL, LIGHT_CHROME, LIGHT_STRIPE] {
                let contrast = contrast(text, background);
                assert!(contrast >= 4.5, "{text:?} on {background:?}: {contrast}");
            }
        }
        for fill in [
            get_button_blue(),
            get_button_blue_hover(),
            get_button_orange(),
            get_button_orange_hover(),
            get_deletion_border(),
            get_trash_border(),
            get_color_scanning(),
        ] {
            let contrast = contrast(fill, on_button(fill));
            assert!(contrast >= 4.5, "white on {fill:?}: {contrast}");
        }
        let marks = EXTENSION_COLORS.iter().map(|color| color.light_mark);
        for mark in marks.chain([LIGHT_OUTLINE, get_accent(), get_folder_bar()]) {
            let contrast = contrast(mark, LIGHT_PANEL);
            assert!(contrast >= 3.0, "{mark:?}: {contrast}");
        }
        set_current_theme(AppTheme::Dark);
        assert_eq!(readable(COLOR_WARNING_YELLOW), COLOR_WARNING_YELLOW);
    }

    #[test]
    fn the_dark_theme_reads() {
        set_current_theme(AppTheme::Dark);
        for background in [BG_PANEL_SLATE, BG_WINDOW_SLATE] {
            for text in [get_color_scanning(), get_color_scan_complete()] {
                let contrast = contrast(text, background);
                assert!(contrast >= 4.5, "{text:?} on {background:?}: {contrast}");
            }
            for mark in [DARK_OUTLINE, get_accent(), get_plot_data()] {
                let contrast = contrast(mark, background);
                assert!(contrast >= 3.0, "{mark:?} on {background:?}: {contrast}");
            }
        }
    }
}
