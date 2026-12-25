#[cfg(not(target_family = "wasm"))]
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[cfg(not(target_family = "wasm"))]
use directories::ProjectDirs;

use crate::{
    arena::SizeMetric,
    gui::{Locale, theme::ThemePreference},
    stats::treemap::{ColorBy, TreemapStyle},
    time_utils::TimeFormat,
};

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserPreferences {
    #[serde(default)]
    pub monospace_paths: bool,
    #[serde(default)]
    pub highlight_duplicates: bool,
    #[serde(default)]
    pub time_format: TimeFormat,
    #[serde(default = "default_true")]
    pub deletion_confirmation: bool,
    #[serde(default = "default_true")]
    pub trash_confirmation: bool,
    #[serde(default)]
    pub treemap_borders: bool,
    #[serde(default)]
    pub theme: ThemePreference,
    /// Whether the treemap has its classic look: no names, and a color for each extension.
    #[serde(default)]
    pub classic_treemap: bool,
    /// The classic treemap's style, under the name every earlier version saved it with.
    #[serde(
        rename = "treemap_style",
        default = "default_classic_style",
        deserialize_with = "classic_style"
    )]
    pub classic_treemap_style: TreemapStyle,
    #[serde(default)]
    pub labeled_treemap_style: TreemapStyle,
    /// What the labeled treemap's colors tell apart.
    #[serde(default)]
    pub treemap_color_by: ColorBy,
    /// Which size of a file counts, everywhere.
    #[serde(default)]
    pub size_metric: SizeMetric,
    #[serde(default)]
    pub locale: Option<Locale>,
}

const fn default_true() -> bool {
    true
}

const fn default_classic_style() -> TreemapStyle {
    TreemapStyle::OffsetVerticalGradient
}

/// The classic treemap has no flat style.
fn classic_style<'de, D: serde::Deserializer<'de>>(from: D) -> Result<TreemapStyle, D::Error> {
    let style = TreemapStyle::deserialize(from)?;
    Ok(if TreemapStyle::CLASSIC.contains(&style) {
        style
    } else {
        default_classic_style()
    })
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            monospace_paths: false,
            highlight_duplicates: false,
            time_format: TimeFormat::default(),
            deletion_confirmation: true,
            trash_confirmation: true,
            treemap_borders: false,
            theme: ThemePreference::default(),
            classic_treemap: false,
            classic_treemap_style: default_classic_style(),
            labeled_treemap_style: TreemapStyle::default(),
            treemap_color_by: ColorBy::default(),
            size_metric: SizeMetric::default(),
            locale: None,
        }
    }
}

#[cfg(not(target_family = "wasm"))]
fn get_config_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", "eDirStat").map(|dirs| dirs.config_dir().join("config.toml"))
}

#[cfg(not(target_family = "wasm"))]
#[must_use]
pub fn load_preferences() -> UserPreferences {
    if let Some(path) = get_config_path()
        && let Ok(contents) = std::fs::read_to_string(&path)
        && let Ok(prefs) = toml::from_str(&contents)
    {
        return prefs;
    }
    UserPreferences::default() // Continue with default settings safely if unreadable/absent
}

/// On wasm there is no filesystem config; browser storage (localStorage)
/// support is a planned follow-up, but defaults always win for now.
#[cfg(target_family = "wasm")]
#[must_use]
pub fn load_preferences() -> UserPreferences {
    UserPreferences::default()
}

#[cfg(not(target_family = "wasm"))]
pub fn save_preferences(prefs: &UserPreferences) {
    if let Some(path) = get_config_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(contents) = toml::to_string_pretty(prefs) {
            let _ = std::fs::write(path, contents);
        }
    }
}

/// On wasm there is no filesystem config; saving is a no-op until browser
/// storage (localStorage) support lands.
#[cfg(target_family = "wasm")]
pub fn save_preferences(_prefs: &UserPreferences) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_preferences_default() {
        let prefs = UserPreferences::default();
        assert!(prefs.deletion_confirmation);
        assert!(prefs.trash_confirmation);
        assert!(!prefs.monospace_paths);
        assert!(!prefs.highlight_duplicates);
        assert!(!prefs.treemap_borders);
        assert_eq!(prefs.theme, ThemePreference::System);
        assert!(!prefs.classic_treemap);
        assert_eq!(prefs.labeled_treemap_style, TreemapStyle::Flat);
        assert_eq!(
            prefs.classic_treemap_style,
            TreemapStyle::OffsetVerticalGradient
        );
        assert_eq!(prefs.locale, None);
    }

    #[test]
    fn test_deserialize_legacy_config() -> Result<(), toml::de::Error> {
        // Legacy config missing the confirmation fields should default to true,
        // missing treemap_borders should default to false, and missing locale to None
        let legacy_toml = r"
            monospace_paths = true
            highlight_duplicates = false
        ";
        let prefs: UserPreferences = toml::from_str(legacy_toml)?;
        assert!(prefs.monospace_paths);
        assert!(!prefs.highlight_duplicates);
        assert!(prefs.deletion_confirmation);
        assert!(prefs.trash_confirmation);
        assert!(!prefs.treemap_borders);
        assert_eq!(prefs.theme, ThemePreference::System);
        assert!(!prefs.classic_treemap);
        assert_eq!(prefs.labeled_treemap_style, TreemapStyle::Flat);
        assert_eq!(
            prefs.classic_treemap_style,
            TreemapStyle::OffsetVerticalGradient
        );
        assert_eq!(prefs.size_metric, SizeMetric::OnDisk);
        assert_eq!(prefs.locale, None);

        Ok(())
    }

    /// A style saved before the treemap had names is the classic one's; the new one starts flat.
    #[test]
    fn test_treemap_styles_of_earlier_versions() -> Result<(), toml::de::Error> {
        let prefs: UserPreferences = toml::from_str("treemap_style = \"Cushion\"")?;
        assert_eq!(prefs.classic_treemap_style, TreemapStyle::Cushion);
        assert_eq!(prefs.labeled_treemap_style, TreemapStyle::Flat);

        let prefs: UserPreferences = toml::from_str("treemap_style = \"Flat\"")?;
        assert_eq!(
            prefs.classic_treemap_style,
            TreemapStyle::OffsetVerticalGradient
        );
        Ok(())
    }

    #[test]
    fn test_roundtrip_config() -> anyhow::Result<()> {
        let prefs = UserPreferences {
            deletion_confirmation: false,
            trash_confirmation: false,
            monospace_paths: true,
            theme: ThemePreference::Light,
            classic_treemap: true,
            classic_treemap_style: TreemapStyle::Cushion,
            labeled_treemap_style: TreemapStyle::DiagonalGradient,
            size_metric: SizeMetric::Logical,
            locale: Some(Locale::TrTr),
            ..Default::default()
        };

        let serialized = toml::to_string(&prefs)?;
        let deserialized: UserPreferences = toml::from_str(&serialized)?;
        assert_eq!(prefs, deserialized);

        Ok(())
    }
}
