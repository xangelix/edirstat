//! The app's fonts.
//!
//! - Text is [Inter](https://rsms.me/inter/), the logo's typeface: one variable
//!   font, subsetted by `scripts/subset_fonts.py` to the Latin, Greek and
//!   Cyrillic scripts and the weights from regular to bold, with figures of one
//!   width, so that numbers line up down a column.
//! - Icons are [Phosphor](https://phosphoricons.com)'s thin lines, tinted like
//!   text. The app writes them as the emoji they are closest to, and
//!   `scripts/subset_fonts.py` maps those to the icons, so any text can have
//!   them, translations included.
//! - Code is Hack, and symbols that aren't among the icons come from egui's
//!   emoji fonts and a subset of Noto's.
//! - Other scripts (Arabic, Bengali, Chinese, Devanagari, Japanese, Korean) come
//!   from the operating system on native: eframe's `system_fonts` finds a font
//!   for whatever a file name holds. A web page can't read those, so the web
//!   build embeds Noto subsets that cover the translations.

use std::sync::Arc;

use eframe::egui::epaint::text::VariationCoords;
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, FontTweak, TextStyle};

/// Inter, variable from 400 to 700 (`wght`).
const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter-Variable.ttf");

/// Phosphor's icons, under the characters the app writes them as.
const ICONS: &[u8] = include_bytes!("../../assets/fonts/Phosphor-Regular.ttf");
/// How far down they sit, as a share of their size, to be level with the text around them.
const ICON_DROP: f32 = 0.16;

/// Noto's symbols, subsetted to the app's own: key names (⌘, ⏎) and a few icons.
const SYMBOLS: &[u8] = include_bytes!("../../assets/fonts/NotoSansSymbols2-Regular.ttf");

/// Inter's weight for titles.
const SEMIBOLD: f32 = 600.0;
/// Its font's and its family's name.
const SEMIBOLD_NAME: &str = "Inter-SemiBold";

/// The web build's fallback fonts; the tests check them on every platform.
#[cfg(any(target_family = "wasm", test))]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/subset_fonts.rs"));
}

/// Semibold text, for titles and labels that lead. (egui's `strong` only changes the color.)
#[must_use]
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD_NAME.into()))
}

/// Installs the app's fonts and text styles, once per context.
///
/// Text laid out before this has no font: call it where the app is created.
pub fn install(ctx: &egui::Context) {
    let done = egui::Id::unique("edirstat_fonts_installed");
    if ctx.data(|data| data.get_temp(done).unwrap_or(false)) {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(done, true));
    ctx.set_fonts(definitions());
    ctx.all_styles_mut(|style| {
        style.text_styles.insert(TextStyle::Heading, semibold(16.0));
        // egui's 9 points are hard to read in Inter
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(10.5));
    });
}

/// The app's font definitions.
fn definitions() -> FontDefinitions {
    use epaint_default_fonts::{EGUI_ICONS, EMOJI_ICON, HACK_REGULAR, NOTO_EMOJI_REGULAR};

    let mut fonts = FontDefinitions::empty();
    let semibold = FontData::from_static(INTER).tweak(FontTweak {
        coords: VariationCoords::new([(b"wght", SEMIBOLD)]),
        ..FontTweak::default()
    });
    fonts
        .font_data
        .insert(SEMIBOLD_NAME.to_owned(), Arc::new(semibold));
    fonts.font_data.insert(
        "Phosphor-Regular".to_owned(),
        Arc::new(FontData::from_static(ICONS).tweak(FontTweak {
            y_offset_factor: ICON_DROP,
            ..FontTweak::default()
        })),
    );
    // The scales are egui's own, which bring the icons to the size of the text around them.
    for (name, bytes, scale) in [
        ("Inter", INTER, 1.0),
        ("Hack", HACK_REGULAR, 1.0),
        ("egui-icons", EGUI_ICONS, 0.90),
        ("NotoEmoji-Regular", NOTO_EMOJI_REGULAR, 0.81),
        ("emoji-icon-font", EMOJI_ICON, 0.90),
        ("NotoSansSymbols2-Regular", SYMBOLS, 1.0),
    ] {
        let data = FontData::from_static(bytes).tweak(FontTweak {
            scale,
            ..FontTweak::default()
        });
        fonts.font_data.insert(name.to_owned(), Arc::new(data));
    }

    let icons = [
        "Phosphor-Regular",
        "egui-icons",
        "NotoEmoji-Regular",
        "emoji-icon-font",
        "NotoSansSymbols2-Regular",
    ];
    for (family, text) in [
        (FontFamily::Proportional, &["Inter"][..]),
        (FontFamily::Monospace, &["Hack", "Inter"][..]),
        (FontFamily::Name(SEMIBOLD_NAME.into()), &[SEMIBOLD_NAME][..]),
    ] {
        let names = text.iter().chain(&icons).map(|&name| name.to_owned());
        fonts.families.insert(family, names.collect());
    }

    #[cfg(target_family = "wasm")]
    add_noto_subsets(&mut fonts);

    fonts
}

/// Adds the Noto subsets at the end of the text families: egui falls through a
/// family glyph by glyph, so they only draw what the others lack.
#[cfg(any(target_family = "wasm", test))]
fn add_noto_subsets(fonts: &mut FontDefinitions) {
    for &(name, bytes) in generated::SUBSET_FONTS {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        for (family, names) in &mut fonts.families {
            if *family != FontFamily::Monospace {
                names.push(name.to_owned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(fonts: FontDefinitions) -> egui::Context {
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts);
        let mut output = ctx.run_ui(egui::RawInput::default(), |_ui| {});
        output.textures_delta.clear(); // no renderer here to apply them
        ctx
    }

    /// Every built subset must parse through the same stack egui renders with
    /// (skrifa) and cover the corpus' printable ASCII, which all six Noto
    /// sources include.
    #[test]
    fn subset_fonts_parse_and_cover_corpus() {
        assert!(
            !generated::SUBSET_FONTS.is_empty(),
            "Fallback fonts must be embedded — run scripts/update_fonts.sh"
        );
        for &(name, bytes) in generated::SUBSET_FONTS {
            let mut defs = FontDefinitions::empty();
            defs.font_data
                .insert(name.to_owned(), FontData::from_static(bytes).into());
            defs.families
                .insert(FontFamily::Proportional, vec![name.to_owned()]);

            context(defs).fonts_mut(|fonts| {
                let font_id = egui::FontId::proportional(14.0);
                for c in crate::CHARSET.chars().filter(char::is_ascii) {
                    assert!(
                        fonts.glyph_width(&font_id, c) > 0.0,
                        "{name} failed to parse or lost corpus char {c:?}"
                    );
                }
            });
        }
    }

    /// What `egui-table-kit`'s own translations need beyond the app's, as in
    /// `scripts/subset_fonts.py`.
    const TABLE_KIT_CHARS: &str = "\u{9dc}切冪剛增擱昇欄游滑若順須鼠순야텍";

    /// Verifies that all characters in the Fluent translation corpus are covered
    /// by the web build's fonts, which can't fall back on the system's.
    /// If a PR adds new characters to translations without updating the font subsets,
    /// this test will fail.
    ///
    /// A char counts as covered when *either* probe succeeds, because each has a
    /// blind spot: `glyph_width` is 0 for legitimately zero-advance combining
    /// marks (Arabic harakat, Indic viramas/vowel signs), while `has_glyph`
    /// false-negatives for chars owned by the family's replacement face itself
    /// (egui quirk, e.g. `ℹ` in the primary face).
    #[test]
    fn web_fonts_cover_fluent_corpus() {
        let mut fonts = definitions();
        add_noto_subsets(&mut fonts);
        context(fonts).fonts_mut(|fonts| {
            let font_id = egui::FontId::proportional(14.0);
            let corpus = crate::CHARSET.chars().chain(TABLE_KIT_CHARS.chars());
            for c in corpus.filter(|c| !c.is_whitespace()) {
                assert!(
                    fonts.has_glyph(&font_id, c) || fonts.glyph_width(&font_id, c) > 0.0,
                    "Missing glyph in installed fonts for char {c:?} (U+{:04X}) from Fluent corpus! Run scripts/update_fonts.sh to update font subsets.",
                    c as u32
                );
            }
        });
    }

    /// Phosphor draws every icon in the translations: one it lacks would come from another font,
    /// in another style. It goes in `ICONS` in `scripts/subset_fonts.py`.
    #[test]
    fn icons_are_all_phosphor() {
        let mut fonts = FontDefinitions::empty();
        let data = FontData::from_static(ICONS);
        fonts.font_data.insert("icons".to_owned(), data.into());
        let family = FontFamily::Proportional;
        fonts.families.insert(family, vec!["icons".to_owned()]);
        context(fonts).fonts_mut(|fonts| {
            let font_id = egui::FontId::proportional(14.0);
            let is_icon = |c: &char| matches!(*c, 'ℹ' | '\u{2300}'..='\u{2bff}' | '\u{1f000}'..);
            for c in crate::CHARSET.chars().filter(is_icon) {
                assert!(fonts.has_glyph(&font_id, c), "{c:?} (U+{:04X})", c as u32);
            }
        });
    }

    /// The numbers in the explorer's columns line up only if every figure is as
    /// wide as the others.
    #[test]
    fn inter_has_figures_of_one_width_and_a_weight_axis() {
        context(definitions()).fonts_mut(|fonts| {
            let font_id = egui::FontId::proportional(14.0);
            let zero = fonts.glyph_width(&font_id, '0');
            for c in '1'..='9' {
                assert!((fonts.glyph_width(&font_id, c) - zero).abs() < 0.01, "{c}");
            }
        });
        let axes = FontData::from_static(INTER).variation_axes();
        assert!(
            axes.iter()
                .any(|axis| axis.range.min <= 400.0 && axis.range.max >= SEMIBOLD),
            "{axes:?}"
        );
    }
}
