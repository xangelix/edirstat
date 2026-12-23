//! The frame around the explorer and the visualizers: the header, the toolbar with the filter,
//! the visualizers' tabs and the status bar.

use std::{borrow::Cow, sync::atomic::Ordering};

use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke, vec2};
use fluent_zero::t;

use super::{GuiApp, LayoutMode, PlotType, VisMode, explorer, fonts::semibold, shortcuts, theme};
use crate::arena::FileArenaSnapshot;

/// The height of the header, and of the buttons in it: slim, as it is there all the time.
const HEADER_HEIGHT: f32 = 34.0;
const HEADER_CONTROL_HEIGHT: f32 = 26.0;
/// The height of the toolbar.
pub const BAR_HEIGHT: f32 = 48.0;
/// The height of the buttons and the filter in it.
pub const CONTROL_HEIGHT: f32 = 32.0;
const CONTROL_RADIUS: u8 = 7;
/// The height of the row with the visualizers' tabs.
const TABS_HEIGHT: f32 = 44.0;
const TAB_PADDING: f32 = 11.0;
/// The space at the window's sides.
pub const SIDE: i8 = 14;
/// How many of the folders above the scanned one the header names.
const PARENTS_SHOWN: usize = 3;

/// The frame of a bar across the window.
pub fn bar_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::get_bg_chrome())
        .inner_margin(Margin::symmetric(SIDE, 0))
}

/// Buttons as tall as the bars' others, with nothing around them until the pointer is there.
fn flat_buttons(ui: &mut egui::Ui) {
    ui.spacing_mut().button_padding = vec2(11.0, 4.0);
    ui.spacing_mut().interact_size.y = CONTROL_HEIGHT;
    let outlined = theme::get_current_theme() == theme::AppTheme::HighContrast;
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    widgets.inactive.bg_stroke = Stroke::NONE;
    for widget in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(CONTROL_RADIUS);
        if !outlined {
            widget.bg_stroke = Stroke::NONE;
        }
    }
}

/// [`flat_buttons`] for the header.
fn header_buttons(ui: &mut egui::Ui) {
    flat_buttons(ui);
    ui.spacing_mut().button_padding = vec2(7.0, 2.0);
    ui.spacing_mut().interact_size.y = HEADER_CONTROL_HEIGHT;
}

/// A short line between groups of controls.
fn divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(1.0, 18.0), egui::Sense::hover());
    let stroke = Stroke::new(1.0, theme::get_control_border());
    ui.painter().vline(rect.center().x, rect.y_range(), stroke);
}

/// A choice between a few things side by side, of which `current` is picked: each has its label,
/// and whether it can be picked.
fn segmented<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    current: &mut T,
    options: &[(T, Cow<'_, str>, bool)],
) {
    let track = egui::Frame::new()
        .fill(theme::get_bg_raised())
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(2));
    track.show(ui, |ui| {
        // The row's height, to be level with what is beside it
        ui.spacing_mut().interact_size.y = CONTROL_HEIGHT - 4.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            flat_buttons(ui);
            ui.spacing_mut().button_padding = vec2(TAB_PADDING, 4.0);
            ui.spacing_mut().interact_size.y = CONTROL_HEIGHT - 4.0;
            for (value, label, enabled) in options {
                let picked = value == current;
                let mut button = if picked {
                    let (fill, outline, ink) = theme::get_picked();
                    let text = RichText::new(label.as_ref()).font(semibold(13.0));
                    egui::Button::new(text.color(ink))
                        .fill(fill)
                        .stroke(outline)
                } else {
                    egui::Button::new(label.as_ref())
                };
                button = button
                    .corner_radius(CornerRadius::same(6))
                    .wrap_mode(egui::TextWrapMode::Extend);
                let mut response = ui.add_enabled(*enabled, button);
                if !enabled {
                    response = response.on_disabled_hover_text(t!("web-not-available"));
                }
                if response.clicked() {
                    *current = *value;
                }
            }
        });
    });
}

/// How wide [`segmented`] is with these labels.
fn segmented_width<'a>(ui: &egui::Ui, labels: impl Iterator<Item = &'a str>) -> f32 {
    // The picked one is semibold: a little wider
    labels
        .map(|label| 2.0f32.mul_add(TAB_PADDING, super::text_width(ui, label)) + 2.0)
        .sum::<f32>()
        + 8.0
}

/// The icon a label starts with.
fn icon_of(label: &str) -> &str {
    label.split_once(' ').map_or(label, |(icon, _)| icon)
}

/// A label without the icon it starts with.
fn name_of(label: &str) -> &str {
    label.split_once(' ').map_or(label, |(_, name)| name)
}

/// A folder of the path in the header.
struct Crumb {
    name: String,
    /// Its node, unless it is above the scan's root.
    node: Option<u32>,
}

/// The parts of a path, `/` or `\` between them.
fn path_parts(path: &str) -> Vec<&str> {
    let parts: Vec<&str> = path
        .split(['/', '\\'])
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() { vec![path] } else { parts }
}

/// The last part of a path, which names the scan's root where there's no room for all of it.
pub fn last_part(path: &str) -> &str {
    path_parts(path).pop().unwrap_or(path)
}

impl GuiApp {
    /// The window's top: the logo, the menus, the snapshots' buttons, and what is scanned.
    pub(crate) fn render_header(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
        is_scanning: bool,
    ) {
        let panel = egui::Panel::top("top_panel")
            .frame(bar_frame())
            .exact_size(HEADER_HEIGHT);
        panel.show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some(prefix) = &mut self.top_panel_prefix {
                    prefix(ui);
                    divider(ui);
                }
                ui.add(
                    egui::Image::new(egui::include_image!(
                        "../../assets/img/icon-transparent.png"
                    ))
                    .max_height(20.0),
                );
                // The logo's own lettering; "Dir" is white on dark themes and dark on light
                let wordmark = if theme::get_current_theme() == theme::AppTheme::Light {
                    egui::include_image!("../../assets/img/wordmark-light.png")
                } else {
                    egui::include_image!("../../assets/img/wordmark-dark.png")
                };
                ui.add(
                    egui::Image::new(wordmark)
                        .max_height(15.0)
                        .alt_text("eDirStat"),
                );

                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    header_buttons(ui);
                    self.draw_menus(ui, snapshot);
                });
                divider(ui);

                let (status, status_color) = self.scan_status(is_scanning);
                let status_width = super::text_width(ui, &status) + 24.0;
                self.draw_header_buttons(ui, snapshot, status_width);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(status_color, status.as_ref());
                    if is_scanning {
                        self.draw_scan_spinner(ui);
                    }
                    ui.add_space(6.0);
                    self.draw_scan_path(ui, snapshot);
                });
            });
        });
    }

    /// Starting a scan, and saving and loading snapshots. Those two are only icons when the names
    /// would leave no room for the status, `status_width` wide, and some of the path.
    fn draw_header_buttons(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
        status_width: f32,
    ) {
        let (scan, save, load) = (t!("new-scan"), t!("save-snapshot"), t!("load-snapshot"));
        let names: f32 = [&scan, &save, &load]
            .iter()
            .map(|label| super::text_width(ui, label) + 24.0)
            .sum();
        let with_names = ui.available_width() >= names + status_width + 110.0;

        // Scan initiation requires a native scanner backend
        if self.scanner.is_some() || !crate::HIDE_NA_UI {
            let has_scanner = self.scanner.is_some();
            let res = ui
                .add_enabled_ui(has_scanner, |ui| {
                    ui.spacing_mut().button_padding = vec2(9.0, 2.0);
                    self.draw_scan_button(ui, vec2(0.0, HEADER_CONTROL_HEIGHT));
                })
                .response;
            if !has_scanner {
                res.on_disabled_hover_text(t!("web-not-available"));
            }
        }

        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            header_buttons(ui);
            let button = |label: &str| {
                let label = if with_names { label } else { icon_of(label) };
                egui::Button::new(label.to_owned()).wrap_mode(egui::TextWrapMode::Extend)
            };
            let shortcut = shortcuts::format_shortcut(ui.ctx(), &shortcuts::SHORTCUT_SAVE_SNAPSHOT);
            if ui
                .add_enabled(!snapshot.nodes.is_empty(), button(&save))
                .on_hover_text(format!("{} ({shortcut})", name_of(&save)))
                .clicked()
            {
                self.prompt_save_snapshot(snapshot);
            }
            let load_button = ui.add(button(&load));
            if load_button.on_hover_text(name_of(&load)).clicked() {
                self.prompt_load_snapshot(ui.ctx());
            }
        });
    }

    /// Where the scan stands, and the color to say it in.
    fn scan_status(&self, is_scanning: bool) -> (Cow<'static, str>, Color32) {
        if is_scanning {
            (t!("scanning-disk"), theme::get_color_scanning())
        } else if self.current_scan_path.is_none() {
            (t!("idle"), theme::get_ink_weak())
        } else if self.shared_state.scan_cancel.load(Ordering::SeqCst) {
            (t!("scan-cancelled"), crate::colors::get_warning_red())
        } else {
            (t!("scan-complete"), theme::get_color_scan_complete())
        }
    }

    /// The scan's spinner, which turns into a cross to cancel it under the pointer.
    fn draw_scan_spinner(&self, ui: &mut egui::Ui) {
        let size = egui::Vec2::splat(18.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        if response.hovered() {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "❌",
                egui::FontId::proportional(14.0),
                crate::colors::get_warning_red(),
            );
        } else {
            ui.put(rect, egui::Spinner::new().size(size.x));
        }
        let response = response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(t!("scan-cancel-hover"));
        if response.clicked() {
            self.shared_state.scan_cancel.store(true, Ordering::SeqCst);
        }
    }

    /// The folders down to the scanned one, and on to the one that fills the treemap.
    fn scan_path(&self, snapshot: &FileArenaSnapshot) -> (String, Vec<Crumb>) {
        let mut path = if snapshot.nodes.is_empty() {
            let Some(path) = &self.current_scan_path else {
                return (String::new(), Vec::new());
            };
            crate::arena::clean_unc_path(&path.to_string_lossy()).into_owned()
        } else {
            super::root_path(snapshot)
        };
        let mut crumbs: Vec<Crumb> = path_parts(&path)
            .into_iter()
            .map(|part| Crumb {
                name: part.to_owned(),
                node: None,
            })
            .collect();
        if snapshot.nodes.is_empty() {
            return (path, crumbs);
        }
        if let Some(root) = crumbs.last_mut() {
            root.node = Some(0);
        }
        let zoom_root = self.treemap_chart.zoom_root;
        if self.vis_mode == VisMode::Treemap
            && zoom_root != 0
            && (zoom_root as usize) < snapshot.nodes.len()
        {
            let below_root = crumbs.len();
            let up = |&node: &u32| snapshot.nodes[node as usize].parent_opt();
            for node in std::iter::successors(Some(zoom_root), up).take_while(|&node| node != 0) {
                let name = snapshot.nodes[node as usize].name_id;
                let crumb = Crumb {
                    name: snapshot.string_pool.get(name).unwrap_or("").to_owned(),
                    node: Some(node),
                };
                crumbs.insert(below_root, crumb);
            }
            path = crate::arena::clean_unc_path(&snapshot.get_full_path(zoom_root)).into_owned();
        }
        (path, crumbs)
    }

    /// The path in the header, its last folders if there's no room for all of it. Those in the
    /// scan bring the treemap back to them.
    fn draw_scan_path(&mut self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        const GAP: f32 = 5.0;
        const ARROW: f32 = 11.0;
        let (path, crumbs) = self.scan_path(snapshot);
        let room = ui.available_width() - 16.0;
        if crumbs.is_empty() || room < 60.0 {
            return;
        }
        let current = crumbs.len() - 1;
        let parents = crumbs.iter().filter(|crumb| crumb.node.is_none()).count();
        let last = &crumbs[current].name;
        let mut width = super::text_width_in(ui, last, semibold(13.0)).ceil() + 1.0;
        let mut first = current;
        while first > 0 && first + PARENTS_SHOWN > parents {
            let step = super::text_width(ui, &crumbs[first - 1].name) + ARROW + GAP + GAP;
            // The ellipsis for those left out takes some too
            let rest = if first > 1 { 32.0 } else { 0.0 };
            if width + step + rest > room {
                break;
            }
            width += step;
            first -= 1;
        }
        if first > 0 {
            width += 32.0;
        }

        let size = vec2(width.min(room), ui.available_height());
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let arrow = |ui: &mut egui::Ui| {
                ui.add(egui::Label::new(
                    RichText::new("⏵").size(ARROW - 2.0).weak(),
                ));
            };
            let mut target = None;
            if first > 0 {
                let hidden = &crumbs[..first];
                if hidden.iter().any(|crumb| crumb.node.is_some()) {
                    ui.scope(|ui| {
                        header_buttons(ui);
                        ui.spacing_mut().button_padding.x = 3.0;
                        ui.menu_button("…", |ui| {
                            for crumb in hidden.iter().filter(|crumb| crumb.node.is_some()) {
                                if ui.button(format!("📁 {}", crumb.name)).clicked() {
                                    target = crumb.node;
                                    ui.close_kind(egui::UiKind::Menu);
                                }
                            }
                        });
                    });
                } else {
                    ui.weak("…").on_hover_text(&path);
                }
                arrow(ui);
            }
            for (i, crumb) in crumbs.iter().enumerate().skip(first) {
                if i == current {
                    let name = RichText::new(&crumb.name)
                        .font(semibold(13.0))
                        .color(ui.visuals().strong_text_color());
                    ui.add(egui::Label::new(name).truncate())
                        .on_hover_text(&path);
                    break;
                }
                let name = RichText::new(&crumb.name).weak();
                if crumb.node.is_some() {
                    let link = egui::Label::new(name).sense(egui::Sense::click());
                    let link = ui
                        .add(link.selectable(false))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(t!("zoom-to-dir"));
                    if link.clicked() {
                        target = crumb.node;
                    }
                } else {
                    ui.label(name).on_hover_text(&path);
                }
                arrow(ui);
            }
            if let Some(node) = target {
                self.zoom_treemap(ui.ctx(), snapshot, node);
            }
        });
    }

    /// Fills the treemap with a folder and selects it; the root is only shown.
    fn zoom_treemap(&mut self, ctx: &egui::Context, snapshot: &FileArenaSnapshot, node: u32) {
        self.treemap_chart.zoom_root = node;
        self.zoom_path = (node != 0).then(|| snapshot.get_full_path(node));
        self.table_state.selected_rows.clear();
        if node != 0 {
            self.table_state.selected_rows.insert(node);
        }
        self.scroll_to_selected = true;
        ctx.request_repaint();
    }

    /// The row under the header: what can be done with the selection, and the filter.
    pub(crate) fn render_toolbar(&mut self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        let panel = egui::Panel::top("toolbar")
            .frame(bar_frame())
            .exact_size(BAR_HEIGHT);
        panel.show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                self.draw_custom_operations_toolbar(ui, snapshot, 1.0);
                self.draw_filter(ui);
            });
        });
    }

    /// The filter, across the space that's left: its text, and how it is matched.
    pub(crate) fn draw_filter(&mut self, ui: &mut egui::Ui) {
        let size = vec2(ui.available_width(), CONTROL_HEIGHT);
        let (rect, frame) = ui.allocate_exact_size(size, egui::Sense::click());
        let id = egui::Id::unique("filter_text_edit");
        if self.focus_search || frame.clicked() {
            ui.memory_mut(|memory| memory.request_focus(id));
            self.focus_search = false;
        }
        let outline = if ui.memory(|memory| memory.has_focus(id)) {
            theme::get_accent()
        } else {
            theme::get_control_border()
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(CONTROL_RADIUS),
            theme::get_bg_field(),
            Stroke::new(1.0, outline),
            egui::StrokeKind::Inside,
        );

        let content =
            egui::Rect::from_min_max(rect.min + vec2(10.0, 0.0), rect.max - vec2(5.0, 0.0));
        let builder = egui::UiBuilder::new()
            .max_rect(content)
            .layout(egui::Layout::right_to_left(egui::Align::Center));
        let mut ui = ui.new_child(builder);
        let ui = &mut ui;
        flat_buttons(ui);
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().button_padding = vec2(6.0, 2.0);
        ui.spacing_mut().interact_size.y = 24.0;
        for (on, label, hint) in [
            (&mut self.filter_regex, ".*", t!("search-use-regex")),
            (
                &mut self.filter_case_sensitive,
                "Aa",
                t!("search-match-case"),
            ),
        ] {
            let button = egui::Button::selectable(*on, label).corner_radius(CornerRadius::same(5));
            if ui.add(button).on_hover_text(hint).clicked() {
                *on = !*on;
            }
        }
        if !self.search_query.is_empty() {
            if ui.button("❌").clicked() {
                self.search_query.clear();
            }
        } else if size.x > 300.0 {
            let shortcut = shortcuts::format_shortcut(ui.ctx(), &shortcuts::SHORTCUT_SEARCH);
            ui.label(RichText::new(shortcut).size(12.0).weak());
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(RichText::new("🔍").weak());
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .hint_text(t!("filter-hint").into_owned())
                    .align(egui::Align2::LEFT_CENTER)
                    .desired_width(ui.available_width()),
            );
        });
    }

    /// The visualizers' tabs, and the controls of the one on show: in one row, or in rows of their
    /// own when there's no room for both.
    pub(crate) fn draw_central_panel_header(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
    ) {
        self.treemap_chart.style = *self.treemap_style_mut();
        self.treemap_chart.color_by = self.color_by;

        let tabs = super::visualizer_tabs();
        let current = self.vis_mode;
        let short = |mode: VisMode, label: &str| {
            let short = if mode == current {
                label
            } else {
                icon_of(label)
            };
            short.to_owned()
        };
        let short_tabs: Vec<String> = tabs
            .iter()
            .map(|(mode, label)| short(*mode, label))
            .collect();
        let full_width = segmented_width(ui, tabs.iter().map(|(_, label)| label.as_ref()));
        let short_width = segmented_width(ui, short_tabs.iter().map(String::as_str));
        let controls = self.visualizer_controls_width(ui, snapshot);

        let room = ui.available_width();
        let (named, one_row) = if full_width + controls <= room {
            (true, true)
        } else if short_width + controls <= room {
            (false, true)
        } else {
            (full_width <= room, false)
        };
        let row = |ui: &mut egui::Ui, height: f32, add: &mut dyn FnMut(&mut egui::Ui)| {
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            ui.allocate_ui_with_layout(vec2(room, height), layout, |ui| add(ui));
        };
        row(ui, TABS_HEIGHT, &mut |ui| {
            self.draw_visualizer_tabs(ui, named);
            if one_row && controls > 0.0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // As wide as the controls turned out in the last frame, so that they end at
                    // the edge; `controls` is what they take at most
                    let id = ui.scope_id().with("controls_width");
                    let last = ui.data(|data| data.get_temp::<f32>(id)).unwrap_or(controls);
                    let size = vec2(last.min(ui.available_width()), ui.available_height());
                    let layout = egui::Layout::left_to_right(egui::Align::Center);
                    let drawn = ui
                        .allocate_ui_with_layout(size, layout, |ui| {
                            self.draw_visualizer_controls(ui, snapshot);
                            ui.min_rect().width()
                        })
                        .inner;
                    if (drawn - last).abs() > 0.5 {
                        ui.data_mut(|data| data.insert_temp(id, drawn));
                        ui.ctx().request_repaint();
                    }
                });
            }
        });
        if !one_row {
            row(ui, CONTROL_HEIGHT + 4.0, &mut |ui| {
                self.draw_visualizer_controls(ui, snapshot);
            });
        }
    }

    /// The visualizers' tabs; without `named`, only the one on show has its name.
    fn draw_visualizer_tabs(&mut self, ui: &mut egui::Ui, named: bool) {
        let options: Vec<_> = super::visualizer_tabs()
            .into_iter()
            .map(|(mode, label)| {
                let enabled = crate::IS_NATIVE || !super::needs_files(mode);
                let label = if named || mode == self.vis_mode {
                    label
                } else {
                    Cow::Owned(icon_of(&label).to_owned())
                };
                (mode, label, enabled)
            })
            .collect();
        segmented(ui, &mut self.vis_mode, &options);
    }

    /// How wide [`Self::draw_visualizer_controls`] is; 0 where there are none.
    fn visualizer_controls_width(&self, ui: &egui::Ui, snapshot: &FileArenaSnapshot) -> f32 {
        let button = |label: &str| super::text_width(ui, label) + 30.0;
        match self.vis_mode {
            VisMode::Treemap if snapshot.nodes.is_empty() => 0.0,
            VisMode::Treemap => {
                let mut width = button(&t!("treemap-classic")) + 16.0;
                if !self.classic_treemap {
                    let labels = super::ColorBy::ALL.map(super::ColorBy::label);
                    width += segmented_width(ui, labels.iter().map(AsRef::as_ref))
                        + super::text_width(ui, &t!("color-by"))
                        + 20.0;
                }
                if self.treemap_chart.zoom_root != 0 {
                    width += button(&t!("zoom-up")) + button(&t!("zoom-reset"));
                }
                width
            }
            VisMode::Plots => {
                super::text_width(ui, &t!("select-plot-label"))
                    + super::text_width(ui, &self.plot_type.label())
                    + 70.0
            }
            VisMode::Deduplicator if !self.fully_selected_groups(snapshot).is_empty() => 420.0,
            VisMode::Deduplicator | VisMode::Docker | VisMode::Cleanup => 0.0,
        }
    }

    /// The controls of the visualizer on show.
    fn draw_visualizer_controls(&mut self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        match self.vis_mode {
            VisMode::Treemap if snapshot.nodes.is_empty() => {}
            VisMode::Treemap => self.draw_treemap_controls(ui, snapshot),
            VisMode::Plots => self.draw_plot_controls(ui),
            VisMode::Deduplicator => self.draw_dedup_warning(ui, snapshot),
            VisMode::Docker | VisMode::Cleanup => {}
        }
    }

    /// The treemap's way back out of a folder, what its colors mean, and its classic look.
    fn draw_treemap_controls(&mut self, ui: &mut egui::Ui, snapshot: &FileArenaSnapshot) {
        ui.spacing_mut().item_spacing.x = 8.0;
        let zoom_root = self.treemap_chart.zoom_root;
        if zoom_root != 0 {
            ui.scope(|ui| {
                flat_buttons(ui);
                ui.spacing_mut().item_spacing.x = 2.0;
                if ui
                    .button(t!("zoom-up"))
                    .on_hover_text(format!("{} (Alt+Up / Backspace)", t!("zoom-up-level")))
                    .clicked()
                {
                    let parent = snapshot
                        .nodes
                        .get(zoom_root as usize)
                        .and_then(crate::arena::FileNode::parent_opt);
                    self.zoom_treemap(ui.ctx(), snapshot, parent.unwrap_or(0));
                }
                if ui
                    .button(t!("zoom-reset"))
                    .on_hover_text(format!("{} (Esc)", name_of(&t!("zoom-reset"))))
                    .clicked()
                {
                    self.treemap_chart.zoom_root = 0;
                    self.zoom_path = None;
                    ui.ctx().request_repaint();
                }
            });
        }

        if !self.classic_treemap {
            ui.weak(t!("color-by"));
            let options = super::ColorBy::ALL.map(|by| (by, by.label(), true));
            segmented(ui, &mut self.color_by, &options);
        }
        let classic = egui::Button::selectable(self.classic_treemap, t!("treemap-classic"));
        ui.scope(|ui| {
            flat_buttons(ui);
            if ui.add(classic).clicked() {
                self.classic_treemap = !self.classic_treemap;
            }
        });
        // Parts of the frame already drawn have extensions' colors too
        if self.classic_treemap != theme::is_classic_treemap() {
            theme::set_classic_treemap(self.classic_treemap);
            ui.ctx().request_repaint();
        }
    }

    /// Which plot to show.
    fn draw_plot_controls(&mut self, ui: &mut egui::Ui) {
        ui.weak(t!("select-plot-label"));
        let id = if self.layout_mode == LayoutMode::Classic {
            "plot_type_combo"
        } else {
            "plot_type_combo_windirstat"
        };
        ui.spacing_mut().interact_size.y = CONTROL_HEIGHT - 4.0;
        egui::ComboBox::from_id_salt(id)
            .width(super::text_width(ui, &self.plot_type.label()) + 24.0)
            .selected_text(self.plot_type.label())
            .show_ui(ui, |ui| {
                for plot in PlotType::ALL {
                    ui.selectable_value(&mut self.plot_type, plot, plot.label());
                }
            });
    }

    /// The window's bottom: what the scan found, how fast, and what is selected.
    pub(crate) fn render_status_bar(
        &self,
        ui: &mut egui::Ui,
        snapshot: &FileArenaSnapshot,
        is_scanning: bool,
    ) {
        let format_size = |bytes: u64| {
            prettier_bytes::ByteFormatter::new()
                .format(bytes)
                .to_string()
        };
        let panel = egui::Panel::bottom("bottom_panel")
            .frame(bar_frame())
            .exact_size(30.0);
        panel.show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                let note = |ui: &mut egui::Ui, text: Cow<'_, str>| {
                    let text = RichText::new(text).size(12.0).weak();
                    ui.add(egui::Label::new(text).wrap_mode(egui::TextWrapMode::Extend))
                };

                let stats = &self.shared_state.scan_stats;
                let files = stats.files_scanned.load(Ordering::Relaxed);
                let dirs = stats.dirs_scanned.load(Ordering::Relaxed);
                let bytes = stats.bytes_scanned.load(Ordering::Relaxed);
                note(
                    ui,
                    t!("directories-count", {
                        "n" => dirs,
                        "count" => explorer::format_with_commas(dirs as u64)
                    }),
                );
                note(
                    ui,
                    t!("files-count", {
                        "n" => files,
                        "count" => explorer::format_with_commas(files as u64)
                    }),
                );
                note(ui, t!("total-size", { "size" => format_size(bytes) }));

                let elapsed = if is_scanning {
                    self.scan_start_time.map(|start| start.elapsed())
                } else {
                    self.total_scan_duration
                };
                if let Some(elapsed) = elapsed {
                    let seconds = elapsed.as_secs_f64();
                    note(
                        ui,
                        t!("elapsed-time", { "time" => format!("{seconds:.3}s") }),
                    );
                    #[allow(clippy::cast_precision_loss)]
                    let speed = if seconds > 0.0 {
                        bytes as f64 / seconds
                    } else {
                        0.0
                    };
                    note(
                        ui,
                        t!("scan-speed", { "speed" => format_size(speed as u64) }),
                    );
                }
                if let Some(scanner) = &self.scanner {
                    note(
                        ui,
                        t!("worker-threads", { "count" => scanner.num_threads() }),
                    )
                    .on_hover_text(t!("worker-threads-hover"));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let selected = &self.table_state.selected_rows;
                    // What is selected inside a selected folder is part of it already
                    let all: std::collections::HashSet<u32> = selected.iter().collect();
                    let size: u64 =
                        crate::stats::treemap::get_selection_roots(&snapshot.nodes, &all)
                            .iter()
                            .map(|&idx| snapshot.nodes[idx as usize].size)
                            .sum();
                    let (what, path) = match (selected.len(), selected.min()) {
                        (0, _) | (_, None) => return,
                        (1, Some(idx)) if (idx as usize) >= snapshot.nodes.len() => return,
                        (1, Some(idx)) => {
                            let path = snapshot.get_full_path(idx);
                            let path = crate::arena::clean_unc_path(&path).into_owned();
                            (path_below_root(snapshot, idx), Some(path))
                        }
                        (count, _) => {
                            let count = t!("explorer-selected-items-count", { "count" => count });
                            (count.into_owned(), None)
                        }
                    };
                    let size = t!("status-selected", { "size" => format_size(size) });
                    let text = RichText::new(format!("{what} · {size}")).size(12.0).weak();
                    // A long path gives way to the counts on the left
                    let label = ui.add(egui::Label::new(text).truncate());
                    if let Some(path) = path {
                        label.on_hover_text(path);
                    }
                });
            });
        });
    }
}

/// A node's path from the scan's root, which is named only by itself.
fn path_below_root(snapshot: &FileArenaSnapshot, node: u32) -> String {
    if node == 0 {
        return last_part(&super::root_path(snapshot)).to_owned();
    }
    let up = |&node: &u32| snapshot.nodes.get(node as usize)?.parent_opt();
    let mut names: Vec<&str> = std::iter::successors(Some(node), up)
        .take_while(|&node| node != 0)
        .map(|node| snapshot.nodes[node as usize].name_id)
        .map(|name| snapshot.string_pool.get(name).unwrap_or(""))
        .collect();
    names.reverse();
    names.join(" › ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_split_on_either_separator() {
        assert_eq!(path_parts("/home/tux/x"), ["home", "tux", "x"]);
        assert_eq!(path_parts(r"C:\Users\x"), ["C:", "Users", "x"]);
        assert_eq!(path_parts("/"), ["/"]);
        assert_eq!(last_part("/home/tux/"), "tux");
        assert_eq!(last_part("/"), "/");
    }

    #[test]
    fn labels_split_into_icon_and_name() {
        assert_eq!(icon_of("💾 Save snapshot"), "💾");
        assert_eq!(name_of("💾 Save snapshot"), "Save snapshot");
        assert_eq!(name_of("Docker"), "Docker");
    }
}
